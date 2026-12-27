//! DB Live ক্যাসিনোর ওয়ালেট কলব্যাক (services/dbLiveSeamless.js): ব্যালেন্স, বাজি, বাতিল, জয়, টিপ, পুরস্কার, বাজির রেকর্ড ও রিবেট।
use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyInit, KeyIvInit};
use base64::prelude::{Engine, BASE64_STANDARD};
use livo_core::{js, money};
use serde_json::{json, Map, Value};
use std::sync::Arc;
use tokio_postgres::Client;

use crate::db::{Db, Noted};
use crate::pg::rows;
use crate::seamless::{digest, no, same, Book, Done, Got, Row, Why};
use crate::{dbg, dock, news};
use crate::settings::Settings;

/// ১৬+ অঙ্কের নম্বর: চিহ্নসহ লেখা হিসেবে রাখা, পাঠানোর সময় আবার খালি অঙ্ক
const BIG: &str = "~#BIGINT#~";

pub struct Live {
    c: dock::Config,
    merchants: Vec<String>,
    keys: Vec<String>,
    currency: String,
    rate: f64,
}
impl Live {
    /// None = বসানো নেই
    pub fn read(s: &Settings) -> Option<Live> {
        let c = dock::Config::read(s, "");
        c.ready().then_some(())?;
        let mut merchants = vec![c.merchant.clone()];
        merchants.extend(dbg::csv(&s.get("DB_LIVE_CALLBACK_MERCHANT_CODES")));
        // এক-ওয়ালেটের আলাদা চাবি থাকলে আগে সেটা
        let mut keys: Vec<String> = [s.get("DB_LIVE_SW_MD5_KEY"), c.md5.clone()].into_iter().filter(|k| !k.is_empty()).collect();
        keys.dedup();
        Some(Live { merchants, keys, currency: if c.currency.is_empty() { "BDT".into() } else { c.currency.clone() }, rate: c.rate, c })
    }
    fn decrypt(&self, text: &str) -> Option<String> {
        let (key, iv, data) = (self.c.aes.as_bytes(), self.c.iv.as_bytes(), BASE64_STANDARD.decode(text).ok()?);
        macro_rules! open {
            ($kind:ty) => {
                if self.c.cbc { cbc::Decryptor::<$kind>::new_from_slices(key, iv).ok()?.decrypt_padded_vec_mut::<Pkcs7>(&data) } else { ecb::Decryptor::<$kind>::new_from_slice(key).ok()?.decrypt_padded_vec_mut::<Pkcs7>(&data) }
            };
        }
        let out = match key.len() {
            16 => open!(aes::Aes128),
            24 => open!(aes::Aes192),
            _ => open!(aes::Aes256),
        };
        String::from_utf8(out.ok()?).ok()
    }
    /// প্রোভাইডারের টাকা → আমাদের: কাটার সময় উপরে, যোগের সময় নিচে
    fn debit(&self, x: f64) -> f64 {
        money::money_ceil2(x / self.rate)
    }
    fn credit(&self, x: f64) -> f64 {
        money::money_floor2(x / self.rate)
    }
    fn shown(&self, taka: f64) -> Value {
        js::num(r4(taka * self.rate))
    }
}
fn r4(n: f64) -> f64 {
    (n * 10000.0 + 0.5).floor() / 10000.0
}

/// উদ্ধৃতির বাইরের ১৬+ অঙ্কের পূর্ণ সংখ্যা চিহ্নিত করে পড়া
fn parse(text: &str) -> Option<Value> {
    let b = text.as_bytes();
    let (mut out, mut i, mut inside) = (Vec::with_capacity(b.len() + 32), 0, false);
    while i < b.len() {
        let c = b[i];
        if inside {
            out.push(c);
            if c == b'\\' {
                out.extend(b.get(i + 1));
                i += 1;
            } else if c == b'"' {
                inside = false;
            }
        } else if c == b'-' || c.is_ascii_digit() {
            let mut j = i + 1;
            while b.get(j).is_some_and(|c| matches!(c, b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-')) {
                j += 1;
            }
            let word = &b[i..j];
            let digits = word.strip_prefix(b"-").unwrap_or(word);
            if digits.len() >= 16 && digits.iter().all(u8::is_ascii_digit) {
                out.extend_from_slice(format!("\"{BIG}").as_bytes());
                out.extend_from_slice(word);
                out.push(b'"');
            } else {
                out.extend_from_slice(word);
            }
            i = j;
            continue;
        } else {
            inside = c == b'"';
            out.push(c);
        }
        i += 1;
    }
    serde_json::from_slice(&out).ok()
}
/// সংখ্যাগুলো JS যেভাবে লেখে (10.50 → 10.5); ঘরের ক্রম যেমন এসেছে
fn tidy(v: &Value) -> Value {
    match v {
        Value::Number(n) => n.as_f64().map_or(Value::Null, js::num),
        Value::Array(a) => a.iter().map(tidy).collect(),
        Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), tidy(v))).collect::<Map<_, _>>().into(),
        v => v.clone(),
    }
}
/// চিহ্ন দেওয়া নম্বর আবার খালি অঙ্ক
fn stringify(v: &Value) -> String {
    let text = v.to_string();
    let mark = format!("\"{BIG}");
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(i) = rest.find(&mark) {
        let tail = &rest[i + mark.len()..];
        let end = tail.find('"').unwrap_or(0);
        let digits = tail[..end].strip_prefix('-').unwrap_or(&tail[..end]);
        if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
            out.push_str(&rest[..i]);
            out.push_str(&tail[..end]);
            rest = &tail[end + 1..];
        } else {
            out.push_str(&rest[..i + mark.len()]);
            rest = tail;
        }
    }
    out + rest
}
/// idStr: না থাকলে বা খালি হলে None
fn id(v: Option<&Value>) -> Option<String> {
    let s = js::string(v.filter(|v| !v.is_null())?);
    Some(s.strip_prefix(BIG).map(String::from).unwrap_or(s)).filter(|s| !s.is_empty())
}
type Reply<T> = Done<T, i32>;
const PARAM: i32 = 90000;
/// `/^-?\d+(\.\d+)?$/`
fn amount(v: Option<&Value>, name: &str, below: bool) -> Reply<f64> {
    let s = id(v).or_say(PARAM, &format!("{name} is required"))?;
    let s = js::trim(&s);
    let n = s.strip_prefix('-').unwrap_or(s);
    let (whole, part) = n.split_once('.').map_or((n, None), |(a, b)| (a, Some(b)));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    (digits(whole) && part.is_none_or(digits)).then_some(()).or_say(PARAM, &format!("{name} is not a number"))?;
    s.parse().ok().filter(|n: &f64| n.is_finite() && (below || *n >= 0.0)).or_say(PARAM, &format!("{name} is invalid"))
}

/// interface-এর নাম, Node-এর ALIASES
pub fn action(name: &str) -> Option<&'static str> {
    let n: String = name.to_ascii_lowercase().chars().filter(char::is_ascii_lowercase).collect();
    Some(match n.as_str() {
        "getbalance" | "balance" => "getBalance",
        "getbatchbalance" | "batchbalance" => "getBatchBalance",
        "betconfirm" | "bet" => "betConfirm",
        "betcancel" | "cancel" => "betCancel",
        "gamepayout" | "payout" | "settle" => "gamePayout",
        "activitypayout" | "tip" => "activityPayout",
        "playerbetting" | "betting" => "playerbetting",
        "activityrebate" | "rebate" => "activityRebate",
        _ => return None,
    })
}
fn infer(p: &Map<String, Value>) -> Option<&'static str> {
    let has = |k: &str| p.contains_key(k);
    let list = |k: &str| p.get(k).is_some_and(Value::is_array);
    let some = |k: &str| p.get(k).is_some_and(js::truthy);
    Some(if list("loginNames") {
        "getBatchBalance"
    } else if list("betInfo") {
        "betConfirm"
    } else if some("bettingRecordList") || some("gamePayout") {
        "playerbetting"
    } else if has("cancelTime") {
        "betCancel"
    } else if has("payoutType") {
        "activityPayout"
    } else if has("payoutAmount") {
        "gamePayout"
    } else if has("detailId") {
        "activityRebate"
    } else if has("loginName") {
        "getBalance"
    } else {
        return None;
    })
}

struct Player {
    id: i32,
    /// আমাদের খাতায় লেখা নাম
    login: String,
    coins: f64,
    blocked: bool,
}
const BLOCKED: &str = "a.status = 'suspended' OR COALESCE(u.is_banned, false) OR COALESCE(u.self_exclude_until > NOW(), false)";

/// কাজের ফল
enum Out {
    Data(Value),
    /// আগে পাঠানো উত্তর, হুবহু
    Again(String),
}
fn replay(seen: &Value) -> Reply<Out> {
    let raw = &seen["raw_payload"];
    raw["responseText"].as_str().map(String::from).or_else(|| Some(&raw["response"]).filter(|r| !r.is_null()).map(stringify)).map(Out::Again).kept()
}

struct Ask<'a> {
    c: &'a Live,
    p: &'a Map<String, Value>,
    outer: &'a Map<String, Value>,
}
impl Ask<'_> {
    fn text(&self, k: &str) -> Option<String> {
        id(self.p.get(k))
    }
    /// ইউজার, আর নামটা যেভাবে এসেছে
    async fn player(&self, db: &Client) -> Reply<(Player, String)> {
        let name = self.text("loginName").or_say(PARAM, "loginName is required")?;
        let row = db
            .query_opt(&format!("SELECT u.id, u.coins::text, {BLOCKED}, a.login_name FROM live_casino_accounts a JOIN users u ON u.id = a.user_id WHERE LOWER(a.login_name) = LOWER($1)"), &[&name])
            .await
            .noted()
            .kept()?;
        let r = row.or_say(1000, "会员不存在")?;
        let u = (|| Some(Player { id: r.try_get(0).noted()?, coins: r.try_get::<_, String>(1).noted()?.parse().ok()?, blocked: r.try_get::<_, Option<bool>>(2).noted()?.unwrap_or(false), login: r.try_get(3).noted()? }))();
        Ok((u.kept()?, name))
    }
    fn currency(&self) -> Reply<()> {
        let c = self.text("currency").unwrap_or_default();
        (c.is_empty() || c == "--" || c.to_uppercase() == self.c.currency).then_some(()).or_say(90005, &format!("currency {c} does not match merchant currency"))
    }
    /// first-এ না থাকলে then-এ
    fn transfer(first: &Map<String, Value>, then: &Map<String, Value>) -> Reply<String> {
        id(first.get("transferNo").or_else(|| then.get("transferNo"))).or_say(PARAM, "transferNo is required")
    }
    fn note(&self, game: Option<&str>, what: &str) -> String {
        js::trim(&format!("db_live {} {what}", game.unwrap_or(""))).to_string()
    }

    async fn confirm(&self, db: &mut Client) -> Reply<Out> {
        let key_no = Self::transfer(self.p, self.outer)?;
        let bets = self.p.get("betInfo").and_then(Value::as_array).filter(|b| !b.is_empty()).or_say(PARAM, "betInfo is required")?;
        self.currency()?;
        struct Item {
            original: Value,
            id: String,
            given: f64,
            taka: f64,
        }
        let mut items = Vec::new();
        for b in bets {
            let id = id(b.get("betId")).or_say(PARAM, "betId is required")?;
            let given = amount(b.get("betAmount"), "betAmount", false)?;
            (given > 0.0).then_some(()).or_say(PARAM, "betAmount must be positive")?;
            items.push(Item { original: tidy(b), id, given, taka: self.c.debit(given) });
        }
        if self.text("betTotalAmount").is_some() {
            let total = amount(self.p.get("betTotalAmount"), "betTotalAmount", false)?;
            ((r4(items.iter().fold(0.0, |s, i| s + i.given)) - total).abs() <= 0.00005).then_some(()).or_say(PARAM, "betTotalAmount does not match betInfo")?;
        }
        let (u, name) = self.player(db).await?;
        let (round, game) = (self.text("roundNo"), self.text("gameTypeId"));
        let key = format!("confirm:{key_no}");
        let mut b = Book::open(db, "db_live", u.id).await.kept()?;
        let seen = b.find(&key).await.kept()?;
        if seen.is_object() {
            return replay(&seen);
        }
        b.find(&format!("cancel:{key_no}")).await.kept()?.is_null().then_some(()).or_say(90004, "bet already cancelled")?;
        (!u.blocked).then_some(()).or_say(90003, "account is suspended")?;
        let total = money::money_round2(items.iter().fold(0.0, |s, i| s + i.taka));
        if total > b.balance {
            // কয়েকটা বাজির মধ্যে যেগুলোয় টাকা কুলায় শুধু সেগুলো
            let (many, mut left) = (items.len() > 1, b.balance);
            items.retain(|i| {
                let fits = many && i.taka <= left;
                if fits {
                    left = money::money_round2(left - i.taka);
                }
                fits
            });
        }
        (!items.is_empty()).then_some(()).or_say(1002, "余额不足")?;
        let start = b.balance;
        for i in &items {
            b.find(&format!("cancel-bet:{}", i.id)).await.kept()?.is_null().then_some(()).or_say(90004, &format!("bet {} already cancelled", i.id))?;
            b.before = b.balance;
            if i.taka > 0.0 {
                b.ledger(-i.taka, "casino_bet", &self.note(game.as_deref(), "বাজি")).await.kept()?;
            }
            let mut raw = json!({ "transferNo": key_no, "betId": i.id, "betAmount": js::num(i.given) });
            if let Some(v) = i.original.get("betPointId") {
                raw["betPointId"] = v.clone();
            }
            b.write(Row { id: &format!("bet:{}", i.id), round: round.as_deref(), game: game.as_deref(), kind: "bet", amount: i.taka, raw }).await.kept()?;
        }
        let out = json!({ "balance": self.c.shown(b.balance), "loginName": name, "realBetAmount": js::num(r4(items.iter().fold(0.0, |s, i| s + i.given))), "realBetInfo": items.iter().map(|i| i.original.clone()).collect::<Vec<_>>() });
        let list: Vec<Value> = items.iter().map(|i| json!({ "betId": i.id, "prov": js::num(i.given), "bdt": js::num(i.taka) })).collect();
        b.before = start;
        let raw = json!({ "transferNo": key_no, "bets": list, "response": out, "responseText": stringify(&out) });
        b.write(Row { id: &key, round: round.as_deref(), game: game.as_deref(), kind: "bet_confirm", amount: items.iter().fold(0.0, |s, i| s + i.taka), raw }).await.kept()?;
        b.done().await.kept()?;
        Ok(Out::Data(out))
    }

    async fn cancel(&self, db: &mut Client) -> Reply<Out> {
        let key_no = Self::transfer(self.p, self.outer)?;
        let given = match self.p.get("betPayoutMap") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) if s.is_empty() => None,
            Some(Value::String(s)) => Some(parse(s).or_say(PARAM, "betPayoutMap is not JSON")?),
            Some(v) => Some(v.clone()),
        };
        let mut targets: Vec<(String, Option<f64>)> = Vec::new();
        if let Some(m) = given {
            for (k, v) in m.as_object().or_say(PARAM, "betPayoutMap must be an object")? {
                targets.push((k.clone(), Some(amount(Some(v), "betPayoutMap amount", false)?)));
            }
        }
        let (u, name) = self.player(db).await?;
        let (round, game) = (self.text("roundNo"), self.text("gameTypeId"));
        let (round, game) = (round.as_deref(), game.as_deref());
        let map: Vec<Value> = targets.iter().map(|(k, a)| json!({ "betId": k, "prov": js::num(a.unwrap_or(0.0)) })).collect();
        let mut b = Book::open(db, "db_live", u.id).await.kept()?;
        let head = b.find(&format!("confirm:{key_no}")).await.kept()?;
        let (mut back, mut done) = (0.0, Vec::new());
        if head.is_null() {
            // এই লেনদেনে কিছু কাটা হয়নি: মনে রাখা, দেরিতে বাজি এলে যেন না বসে
            let mark = format!("cancel:{key_no}");
            if b.find(&mark).await.kept()?.is_null() {
                let map = if map.is_empty() { Value::Null } else { map.into() };
                b.write(Row { id: &mark, round, game, kind: "cancel_marker", amount: 0.0, raw: json!({ "transferNo": key_no, "tombstone": true, "betPayoutMap": map }) }).await.kept()?;
            }
        } else {
            let bets = head["raw_payload"]["bets"].as_array().cloned().unwrap_or_default();
            let find = |k: &str| bets.iter().rev().find(|b| b["betId"] == *k).and_then(|b| b["prov"].as_f64());
            if targets.is_empty() {
                for x in &bets {
                    let k = js::string(&x["betId"]);
                    if !targets.iter().any(|t| t.0 == k) {
                        targets.push((k, None));
                    }
                }
            }
            for (k, want) in &targets {
                let mark = format!("cancel-bet:{k}");
                let prior = b.find(&mark).await.kept()?;
                if prior.is_object() {
                    back = r4(back + prior["raw_payload"]["prov"].as_f64().unwrap_or(0.0));
                    continue;
                }
                let row = if find(k).is_some() { b.find(&format!("bet:{k}")).await.kept()? } else { Value::Null };
                b.before = b.balance;
                let (Some(full), true) = (find(k), row["status"] == "completed") else {
                    b.write(Row { id: &mark, round, game, kind: "cancel_marker", amount: 0.0, raw: json!({ "transferNo": key_no, "betId": k, "prov": 0, "tombstone": true }) }).await.kept()?;
                    continue;
                };
                let paid: f64 = row["amount"].as_str().and_then(|a| a.parse().ok()).kept()?;
                let prov = want.map_or(full, |w| w.min(full));
                let taka = if prov >= full { paid } else { self.c.credit(prov).min(paid) };
                if taka > 0.0 {
                    b.ledger(taka, "casino_rollback", &self.note(game, "বাজি ফেরত")).await.kept()?;
                }
                b.write(Row { id: &mark, round, game, kind: "rollback", amount: taka, raw: json!({ "transferNo": key_no, "betId": k, "prov": js::num(prov) }) }).await.kept()?;
                b.mark(&format!("bet:{k}"), "rolled_back").await.kept()?;
                back = r4(back + prov);
                done.push(k.clone());
            }
        }
        if !done.is_empty() {
            b.tx.execute("UPDATE live_bet_records SET is_void = true, is_settled = false, updated_at = NOW() WHERE bet_id = ANY($1::text[])", &[&done]).await.noted().kept()?;
        }
        let left = b.balance;
        b.done().await.kept()?;
        Ok(Out::Data(json!({ "balance": self.c.shown(left), "rollbackAmount": js::num(back), "loginName": name })))
    }

    async fn payout(&self, db: &mut Client) -> Reply<Out> {
        let key_no = Self::transfer(self.outer, self.p)?;
        let given = amount(self.p.get("payoutAmount"), "payoutAmount", true)?;
        let kind = self.text("transferType").unwrap_or_else(|| "PAYOUT".into()).to_uppercase();
        self.currency()?;
        let (u, name) = self.player(db).await?;
        let (round, game) = (self.text("roundNo"), self.text("gameTypeId"));
        let key = format!("payout:{key_no}");
        let mut b = Book::open(db, "db_live", u.id).await.kept()?;
        let seen = b.find(&key).await.kept()?;
        if seen.is_object() {
            return replay(&seen);
        }
        let need = given.abs();
        let (mut taka, mut real, mut bad) = (self.c.credit(given), r4(given), 0.0);
        if given >= 0.0 {
            if taka > 0.0 {
                b.ledger(taka, "game_play", &self.note(game.as_deref(), &format!("জয় ({kind})"))).await.kept()?;
            }
        } else {
            // জয় ফেরত নেওয়া: যতটুকু আছে ততটুকুই, বাকিটা পাওনার খাতায়
            let all = self.c.debit(need);
            taka = all.min(b.balance.max(0.0));
            if taka > 0.0 {
                b.ledger(-taka, "casino_adjust", &self.note(game.as_deref(), &format!("{kind} সমন্বয়"))).await.kept()?;
            }
            let taken = if taka >= all { need } else { need.min(r4(taka * self.c.rate)) };
            real = -r4(taken);
            bad = r4(need - taken);
            if bad > 0.0 {
                b.tx.execute(
                    "INSERT INTO live_bad_debts (user_id, login_name, transfer_no, transfer_type, round_no, payout_amount, deducted, bad_amount, bad_amount_bdt)
                     VALUES ($1, $2, $3, $4, $5, $6::text::numeric, $7::text::numeric, $8::text::numeric, $9::text::numeric) ON CONFLICT (transfer_no) DO NOTHING",
                    &[&u.id, &u.login, &key_no, &kind, &round, &js::num_str(given), &js::num_str(taken), &js::num_str(bad), &js::num_str(money::money_round2(all - taka))],
                )
                .await
                .noted()
                .kept()?;
            }
        }
        let out = json!({ "realAmount": js::num(real), "balance": self.c.shown(b.balance), "loginName": name, "badAmount": js::num(bad) });
        let known = ["PAYOUT", "DISCARD", "CANCEL", "REPAYOUT", "CLEAR", "SURRENDER_PAYOUT"].contains(&kind.as_str());
        let map = self.p.get("betPayoutMap").map_or(Value::Null, tidy);
        let raw = json!({ "transferNo": key_no, "transferType": kind, "payoutAmount": js::num(given), "betPayoutMap": map, "knownType": known, "response": out, "responseText": stringify(&out) });
        b.write(Row { id: &key, round: round.as_deref(), game: game.as_deref(), kind: if given >= 0.0 { "win" } else { "adjust" }, amount: taka, raw }).await.kept()?;
        b.done().await.kept()?;
        if bad > 0.0 {
            news::mismatch(&format!("live:{key_no}"), "db-live", json!({ "reason": "bad debt (payout reversal larger than balance)", "user": mask(&u.login), "transferNo": key_no, "badAmount": js::num(bad) }));
            news::owner("live-debt", &key_no, &format!("⚠️ DB Live bad debt: {} {kind} #{key_no} owes {}", u.login, js::num_str(bad)));
        }
        Ok(Out::Data(out))
    }

    async fn activity(&self, db: &mut Client) -> Reply<Out> {
        let key_no = Self::transfer(self.outer, self.p)?;
        let given = amount(self.p.get("payoutAmount"), "payoutAmount", true)?;
        let what = self.text("payoutType").unwrap_or_else(|| if given < 0.0 { "DEDUCTION" } else { "PAYOUT" }.into()).to_uppercase();
        matches!(what.as_str(), "DEDUCTION" | "PAYOUT" | "ROLLBACK").then_some(()).or_say(PARAM, "unknown payoutType")?;
        let kind = self.text("transferType");
        self.currency()?;
        let (u, name) = self.player(db).await?;
        let (own, other) = (format!("act:{key_no}"), format!("act-rb:{key_no}"));
        let key = if what == "ROLLBACK" { &other } else { &own };
        let mut b = Book::open(db, "db_live", u.id).await.kept()?;
        let seen = b.find(key).await.kept()?;
        if seen.is_object() {
            return replay(&seen);
        }
        let note = format!("db_live {}", kind.as_deref().unwrap_or(&what));
        let (mut taka, mut real) = (0.0, 0.0);
        let row = match what.as_str() {
            "DEDUCTION" => {
                b.find(&other).await.kept()?.is_null().then_some(()).or_say(90004, "deduction already rolled back")?;
                (!u.blocked).then_some(()).or_say(90003, "account is suspended")?;
                taka = self.c.debit(given.abs());
                (taka <= b.balance).then_some(()).or_say(1002, "余额不足")?;
                if taka > 0.0 {
                    b.ledger(-taka, "casino_tip", &note).await.kept()?;
                }
                real = -r4(given.abs());
                "tip"
            }
            "PAYOUT" => {
                taka = self.c.credit(given.abs());
                if taka > 0.0 {
                    b.ledger(taka, "casino_reward", &note).await.kept()?;
                }
                real = r4(given.abs());
                "activity"
            }
            _ => {
                let first = b.find(&own).await.kept()?;
                if first["type"] == "tip" && first["status"] == "completed" {
                    taka = first["amount"].as_str().and_then(|a| a.parse().ok()).kept()?;
                    if taka > 0.0 {
                        b.ledger(taka, "casino_rollback", &note).await.kept()?;
                    }
                    b.mark(&own, "rolled_back").await.kept()?;
                    real = r4(first["raw_payload"]["payoutAmount"].as_f64().unwrap_or(0.0).abs());
                }
                if first.is_object() { "rollback" } else { "cancel_marker" }
            }
        };
        let out = json!({ "balance": self.c.shown(b.balance), "realAmount": js::num(real), "badAmount": 0, "loginName": name });
        let raw = json!({ "transferNo": key_no, "payoutType": what, "transferType": kind, "payoutAmount": js::num(given), "response": out, "responseText": stringify(&out) });
        b.write(Row { id: key, round: None, game: None, kind: row, amount: taka, raw }).await.kept()?;
        b.done().await.kept()?;
        Ok(Out::Data(out))
    }

    async fn batch(&self, db: &Client) -> Reply<Out> {
        let names: Vec<String> = self.p.get("loginNames").and_then(Value::as_array).or_say(PARAM, "loginNames must be an array")?.iter().map(|n| id(Some(n)).unwrap_or_default()).collect();
        (names.len() <= 7).then_some(()).or_say(PARAM, "at most 7 loginNames")?;
        let list = rows(db, &format!("SELECT LOWER(a.login_name) AS name, u.coins, {BLOCKED} AS off FROM live_casino_accounts a JOIN users u ON u.id = a.user_id WHERE LOWER(a.login_name) = ANY($1::text[])"), &[&names]).await.kept()?;
        // অচেনা বা বন্ধ অ্যাকাউন্টে ০
        let one = |n: &String| {
            let row = list.iter().find(|r| r["name"] == n.to_lowercase().as_str() && r["off"] != true);
            json!({ "loginName": n, "balance": row.and_then(|r| r["coins"].as_str()?.parse().ok()).map_or(json!(0), |c| self.c.shown(c)) })
        };
        Ok(Out::Data(names.iter().map(one).collect()))
    }

    /// বাজির রেকর্ড: জমা, তারপর মেটা বাজির টার্নওভার ও VIP একবার করে
    async fn records(&self, jobs: &Arc<Db>) -> Reply<Out> {
        let head = ["gamePayout", "payout"].iter().filter_map(|k| self.p.get(*k)).find(|v| js::truthy(v));
        let list = self.p.get("bettingRecordList").filter(|l| l.is_array()).or_else(|| head?.get("bettingRecordList")).and_then(Value::as_array);
        let login = head.map_or_else(|| self.p.get("loginName"), |h| h.get("loginName"));
        let mut ids = Vec::new();
        for r in list.into_iter().flatten() {
            let mut rec = Map::new();
            rec.insert("loginName".into(), login.map(clean).unwrap_or_default());
            rec.extend(clean(r).as_object().cloned().unwrap_or_default());
            rec.insert("id".into(), id(r.get("id")).or_else(|| id(r.get("betId"))).into());
            ids.extend(crate::sync::keep_live(jobs, &self.c.c, &rec.into(), false).await.ok().kept()?.map(|r| r.0));
        }
        for id in &ids {
            // রেকর্ড জমা আছে; না হলে বাজির sync পরে করে
            if let Err(e) = crate::sync::effects(jobs, true, Some(id)).await {
                eprintln!("[db-live callback] applyBetEffects failed: {e}");
            }
        }
        Ok(Out::Data(json!({ "merchantCode": self.c.c.merchant })))
    }
}
/// চিহ্ন দেওয়া নম্বর সাধারণ লেখা হয়ে
fn clean(v: &Value) -> Value {
    match v {
        Value::String(s) => s.strip_prefix(BIG).unwrap_or(s).into(),
        Value::Array(a) => a.iter().map(clean).collect(),
        Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), clean(v))).collect::<Map<_, _>>().into(),
        v => tidy(v),
    }
}
fn mask(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    if c.len() > 4 { format!("{}***{}", c[..2].iter().collect::<String>(), c[c.len() - 2..].iter().collect::<String>()) } else { s.into() }
}
/// কার্যক্রমের রিবেট: শুধু খাতায়, টাকা নড়ে না
async fn rebates(db: &Client, c: &Live, p: &Value) -> Reply<Out> {
    let one = [p.clone()];
    for r in p.as_array().or_else(|| p["list"].as_array()).map_or(&one[..], |l| l) {
        let Some(detail) = id(r.get("detailId")) else { continue };
        let number = |k: &str| r.get(k).map(|v| js::number(&js::string(&clean(v)))).filter(|n| n.is_finite()).map(js::num_str);
        let name = r.get("activityName").filter(|v| js::truthy(v)).map(|v| js::string(v).chars().take(100).collect::<String>());
        let raw: Value = serde_json::from_str(&stringify(&tidy(r))).unwrap_or_default();
        db.execute(
            "INSERT INTO live_activity_rebates (detail_id, user_id, login_name, activity_type, activity_id, activity_name, reward_amount, created_time, raw)
             VALUES ($1, (SELECT user_id FROM live_casino_accounts WHERE LOWER(login_name) = LOWER($2)), $2, $3::text::int, $4, $5, $6::text::numeric, $7, $8) ON CONFLICT (detail_id) DO NOTHING",
            &[&detail, &id(r.get("loginName")), &number("activityType"), &id(r.get("activityId")), &name, &number("rewardAmount"), &id(r.get("createdTime")), &raw],
        )
        .await
        .noted()
        .kept()?;
    }
    Ok(Out::Data(json!({ "merchantCode": c.c.merchant })))
}

struct Letter {
    outer: Map<String, Value>,
    params: Value,
    key: String,
}
/// খাম খোলা: কার কাছ থেকে, সই ঠিক কি না। কোন চাবিতে মিলল সেটাতেই উত্তর সই হয়
fn open(c: &Live, body: &str) -> Reply<Letter> {
    let Value::Object(outer) = parse(body).or_say(PARAM, "body is not JSON")? else { return no(PARAM, "body must be a JSON object") };
    let sent = outer.get("params").filter(|p| !p.is_null());
    let given = outer.get("signature").filter(|s| js::truthy(s)).map(js::string);
    let (Some(sent), Some(given)) = (sent, given) else { return no(PARAM, "params and signature are required") };
    if let Some(m) = outer.get("merchantCode") {
        c.merchants.contains(&id(Some(m)).unwrap_or_default()).then_some(()).or_say(90002, "merchant mismatch")?;
    }
    let text = match sent {
        Value::String(s) if js::trim(s).starts_with(['{', '[']) => s.clone(),
        Value::String(s) => c.decrypt(s).or_say(PARAM, "params is not JSON")?,
        v => stringify(&tidy(v)),
    };
    let good = |s: &str, k: &str| same(&digest(&format!("{s}{k}")), &given);
    let key = c.keys.iter().find(|k| good(&text, k) || sent.as_str().is_some_and(|s| good(s, k)));
    let Some(key) = key.cloned() else {
        // কী পাঠিয়েছিল, যাতে নিয়মটা মেলানো যায়; সইটা একমুখী, এতে গোপন কিছু নেই
        eprintln!("{}", json!({ "svc": "db-live-callback", "warn": "signature_mismatch", "paramsLength": text.len(), "signature": given.chars().take(64).collect::<String>(), "keysConfigured": c.keys.len(), "timestamp": id(outer.get("timestamp")), "transferNo": id(outer.get("transferNo")), "params": text.chars().take(300).collect::<String>(), "outerKeys": outer.keys().collect::<Vec<_>>() }));
        return no(90001, "signature verification failed");
    };
    let params = parse(&text).or_say(PARAM, "params is not JSON")?;
    (params.is_object() || params.is_array()).then_some(()).or_say(PARAM, "params must be JSON")?;
    Ok(Letter { outer, params, key })
}
/// ফেরত: উত্তর, লগের লাইন, আর মালিককে জানানোর ধরন
/// একক ওয়ালেটে প্রোভাইডারের যত কলব্যাক (services/dbLiveSeamless.js INTERFACES)
pub const NAMES: [&str; 8] = ["getBalance", "getBatchBalance", "betConfirm", "betCancel", "gamePayout", "activityPayout", "playerbetting", "activityRebate"];
pub async fn answer(db: &mut Client, jobs: &Arc<Db>, c: &Live, named: Option<&'static str>, body: &str) -> (Value, Value, Option<&'static str>) {
    let fail = |why: Why<i32>, log: Value| {
        let (code, text) = match why {
            Why::Say(c, t) => (c, t),
            Why::Lost => (99999, "system error".into()),
        };
        (json!({ "code": code, "message": text }), log, match code {
            90001 => Some("callback_sign"),
            99999 | 90002 | 90006 | 90007 => Some("callback_error"),
            _ => None,
        })
    };
    let l = match open(c, body) {
        Ok(l) => l,
        Err(why) => return fail(why, json!({ "action": named })),
    };
    let none = Map::new();
    let p = l.params.as_object().unwrap_or(&none);
    let Some(action) = named.or_else(|| if l.params.is_array() { Some("activityRebate") } else { infer(p) }) else {
        return fail(Why::Say(PARAM, "unknown interface".into()), json!({ "action": null }));
    };
    let log = json!({ "action": action, "transferNo": id(p.get("transferNo").or_else(|| l.outer.get("transferNo"))), "loginName": id(p.get("loginName")).map(|n| mask(&n)) });
    let a = Ask { c, p, outer: &l.outer };
    let out = match action {
        "getBalance" => a.player(db).await.map(|(u, name)| Out::Data(json!({ "loginName": name, "balance": c.shown(u.coins) }))),
        "getBatchBalance" => a.batch(db).await,
        "betConfirm" => a.confirm(db).await,
        "betCancel" => a.cancel(db).await,
        "gamePayout" => a.payout(db).await,
        "activityPayout" => a.activity(db).await,
        "playerbetting" => a.records(jobs).await,
        _ => rebates(db, c, &l.params).await,
    };
    let text = match out {
        Ok(Out::Again(t)) => t,
        Ok(Out::Data(d)) => stringify(&d),
        Err(why) => return fail(why, log),
    };
    let sign = digest(&format!("{text}{}", l.key)).to_uppercase();
    (json!({ "code": 200, "message": "Success", "data": text, "signature": sign }), log, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_numbers_stay_exact() {
        let text = r#"{"a":1234567890123456789,"b":[-1234567890123456,"1234567890123456789","x\"12345678901234567"],"c":10.50,"d":123}"#;
        let v = parse(text).unwrap();
        assert_eq!(v["a"], "~#BIGINT#~1234567890123456789");
        assert_eq!(stringify(&tidy(&v)), text.replace("10.50", "10.5"));
        assert_eq!(id(v.get("a")), Some("1234567890123456789".into()));
        let of = |v: Option<&Value>, below| amount(v, "x", below).ok();
        assert_eq!((of(Some(&json!("-3.50")), true), of(Some(&json!("-3.50")), false), of(Some(&json!("1e3")), true), of(None, true)), (Some(-3.5), None, None, None));
        assert_eq!((action("bet-confirm"), action("x")), (Some("betConfirm"), None));
        assert_eq!((mask("GL6H8A03"), clean(&json!({ "a": "~#BIGINT#~12", "b": [1.50] }))), ("GL***03".into(), json!({ "a": "12", "b": [1.5] })));
    }
}
