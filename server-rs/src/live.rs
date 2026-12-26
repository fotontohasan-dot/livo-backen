//! DB Live ক্যাসিনোর ওয়ালেট কলব্যাক (services/dbLiveSeamless.js): ব্যালেন্স, বাজি, বাতিল, জয়, টিপ ও পুরস্কার।
//!
//! বাজির রেকর্ড (playerbetting) ও রিবেট Node-এ; সই না মিললে বা জয় ফেরত নিতে ব্যালেন্সে না কুলালেও Node (সতর্কবার্তা যায়)।
use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyInit};
use base64::prelude::{Engine, BASE64_STANDARD};
use livo_core::{js, money};
use serde_json::{json, Map, Value};
use tokio_postgres::Client;

use crate::db::Noted;
use crate::seamless::{digest, same, Book, Row};
use crate::settings::Settings;

/// ১৬+ অঙ্কের নম্বর: চিহ্নসহ লেখা হিসেবে রাখা, পাঠানোর সময় আবার খালি অঙ্ক
const BIG: &str = "~#BIGINT#~";

pub struct Live {
    merchants: Vec<String>,
    aes: String,
    keys: Vec<String>,
    currency: String,
    rate: f64,
}
impl Live {
    pub fn read(s: &Settings) -> Option<Live> {
        let one = |a: &str, b: &str| Some(s.get(a)).filter(|v| !v.is_empty()).unwrap_or_else(|| s.get(b));
        let merchant = one("DB_LIVE_MERCHANT_CODE", "LIVE_MERCHANT_CODE");
        let md5 = one("DB_LIVE_MD5_KEY", "LIVE_MD5_KEY");
        let sw = Some(s.get("DB_LIVE_SW_MD5_KEY")).filter(|v| !v.is_empty()).unwrap_or_else(|| md5.clone());
        let currency = one("DB_LIVE_CURRENCY", "LIVE_CURRENCY").to_uppercase();
        let rate = match s.get("DB_LIVE_RATE") {
            r if !r.is_empty() => r.parse().ok()?,
            _ if currency.is_empty() || currency == "BDT" => 1.0,
            _ => return None,
        };
        let aes = one("DB_LIVE_SECRET_KEY", "LIVE_AES_KEY");
        let parent = ["9JENAA".to_string(), s.get("DB_LIVE_PARENT_CODE")].iter().any(|p| !p.is_empty() && p.eq_ignore_ascii_case(&merchant));
        let good = !merchant.is_empty() && !parent && !md5.is_empty() && [16, 24, 32].contains(&aes.len()) && rate > 0.0 && f64::is_finite(rate) && s.or("DB_LIVE_AES_MODE", "ecb").eq_ignore_ascii_case("ecb");
        good.then_some(())?;
        let mut merchants = vec![merchant];
        merchants.extend(s.get("DB_LIVE_CALLBACK_MERCHANT_CODES").split(',').map(|m| js::trim(m).to_string()).filter(|m| !m.is_empty()));
        let mut keys = vec![sw];
        if keys[0] != md5 {
            keys.push(md5);
        }
        Some(Live { merchants, aes, keys, currency: if currency.is_empty() { "BDT".into() } else { currency }, rate })
    }
    fn decrypt(&self, text: &str) -> Option<String> {
        let (key, data) = (self.aes.as_bytes(), BASE64_STANDARD.decode(text).ok()?);
        let out = match key.len() {
            16 => ecb::Decryptor::<aes::Aes128>::new_from_slice(key).ok()?.decrypt_padded_vec_mut::<Pkcs7>(&data),
            24 => ecb::Decryptor::<aes::Aes192>::new_from_slice(key).ok()?.decrypt_padded_vec_mut::<Pkcs7>(&data),
            _ => ecb::Decryptor::<aes::Aes256>::new_from_slice(key).ok()?.decrypt_padded_vec_mut::<Pkcs7>(&data),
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
/// সংখ্যাগুলো JS যেভাবে লেখে; JS-এ ক্রম বা লেখা আলাদা হতে পারে এমন কিছু থাকলে None
fn tidy(v: &Value) -> Option<Value> {
    Some(match v {
        Value::Number(n) => {
            let f = n.as_f64()?;
            (f == 0.0 || (1e-6..1e15).contains(&f.abs())).then_some(())?;
            js::num(f)
        }
        Value::Array(a) => Value::Array(a.iter().map(tidy).collect::<Option<_>>()?),
        Value::Object(o) => {
            let index = |k: &str| k.len() <= 10 && !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit());
            (!o.keys().any(|k| index(k) || k == "__proto__")).then_some(())?;
            Value::Object(o.iter().map(|(k, v)| Some((k.clone(), tidy(v)?))).collect::<Option<Map<_, _>>>()?)
        }
        v => v.clone(),
    })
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
/// idStr: না থাকলে ভেতরের None; ভেতরে বস্তু থাকলে বাইরের None
fn id(v: Option<&Value>) -> Option<Option<String>> {
    match v {
        None | Some(Value::Null) => Some(None),
        Some(Value::Array(_) | Value::Object(_)) => None,
        Some(v) => {
            let s = js::string(v);
            Some(Some(s.strip_prefix(BIG).map(String::from).unwrap_or(s)).filter(|s| !s.is_empty()))
        }
    }
}
/// `/^-?\d+(\.\d+)?$/`; বাকি সব Node-এ
fn amount(v: Option<&Value>) -> Option<f64> {
    let s = id(v)??;
    let s = js::trim(&s);
    let n = s.strip_prefix('-').unwrap_or(s);
    let (whole, part) = n.split_once('.').map_or((n, None), |(a, b)| (a, Some(b)));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    (digits(whole) && part.is_none_or(digits)).then(|| s.parse().ok())?.filter(|n: &f64| n.is_finite())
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
    coins: f64,
    blocked: bool,
}
const BLOCKED: &str = "a.status = 'suspended' OR COALESCE(u.is_banned, false) OR COALESCE(u.self_exclude_until > NOW(), false)";

/// কাজের ফল
enum Out {
    Data(Value),
    /// আগে পাঠানো উত্তর, হুবহু
    Again(String),
    No(i32, String),
}
fn replay(seen: &Value) -> Option<Out> {
    seen["raw_payload"]["responseText"].as_str().map(|t| Out::Again(t.into()))
}

struct Ask<'a> {
    c: &'a Live,
    p: &'a Map<String, Value>,
    outer: &'a Map<String, Value>,
}
impl Ask<'_> {
    fn login(&self) -> Option<String> {
        id(self.p.get("loginName"))?
    }
    async fn player(&self, db: &Client) -> Option<Option<Player>> {
        let row = db
            .query_opt(&format!("SELECT u.id, u.coins::text, {BLOCKED} FROM live_casino_accounts a JOIN users u ON u.id = a.user_id WHERE LOWER(a.login_name) = LOWER($1)"), &[&self.login()?])
            .await
            .noted()?;
        let Some(r) = row else { return Some(None) };
        Some(Some(Player { id: r.try_get(0).noted()?, coins: r.try_get::<_, String>(1).noted()?.parse().ok()?, blocked: r.try_get::<_, Option<bool>>(2).noted()?.unwrap_or(false) }))
    }
    fn currency(&self) -> Option<()> {
        let c = id(self.p.get("currency"))?.unwrap_or_default();
        (c.is_empty() || c == "--" || c.to_uppercase() == self.c.currency).then_some(())
    }
    /// first-এ না থাকলে then-এ
    fn transfer(first: &Map<String, Value>, then: &Map<String, Value>) -> Option<String> {
        id(first.get("transferNo").or_else(|| then.get("transferNo")))?
    }
    fn note(&self, game: &Option<String>, what: &str) -> String {
        js::trim(&format!("db_live {} {what}", game.as_deref().unwrap_or(""))).to_string()
    }

    async fn confirm(&self, db: &mut Client) -> Option<Out> {
        let no = Self::transfer(self.p, self.outer)?;
        let bets = self.p.get("betInfo")?.as_array().filter(|b| !b.is_empty())?;
        self.currency()?;
        struct Item {
            original: Value,
            id: String,
            given: f64,
            taka: f64,
        }
        let mut items = Vec::new();
        for b in bets {
            let given = amount(b.get("betAmount")).filter(|a| *a > 0.0)?;
            items.push(Item { original: tidy(b)?, id: id(b.get("betId"))??, given, taka: self.c.debit(given) });
        }
        if id(self.p.get("betTotalAmount"))?.is_some() {
            let total = amount(self.p.get("betTotalAmount")).filter(|t| *t >= 0.0)?;
            ((r4(items.iter().fold(0.0, |s, i| s + i.given)) - total).abs() <= 0.00005).then_some(())?;
        }
        let name = self.login()?;
        let Some(u) = self.player(db).await? else { return Some(Out::No(1000, "会员不存在".into())) };
        let (round, game) = (id(self.p.get("roundNo"))?, id(self.p.get("gameTypeId"))?);
        let key = format!("confirm:{no}");
        let mut b = Book::open(db, "db_live", u.id).await?;
        let seen = b.find(&key).await?;
        if seen.is_object() {
            return replay(&seen);
        }
        if b.find(&format!("cancel:{no}")).await?.is_object() {
            return Some(Out::No(90004, "bet already cancelled".into()));
        }
        if u.blocked {
            return Some(Out::No(90003, "account is suspended".into()));
        }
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
        if items.is_empty() {
            return Some(Out::No(1002, "余额不足".into()));
        }
        let start = b.balance;
        for i in &items {
            if b.find(&format!("cancel-bet:{}", i.id)).await?.is_object() {
                return Some(Out::No(90004, format!("bet {} already cancelled", i.id)));
            }
            b.before = b.balance;
            if i.taka > 0.0 {
                b.ledger(-i.taka, "casino_bet", &self.note(&game, "বাজি")).await?;
            }
            let mut raw = json!({ "transferNo": no, "betId": i.id, "betAmount": js::num(i.given) });
            if let Some(v) = i.original.get("betPointId") {
                raw["betPointId"] = v.clone();
            }
            b.write(Row { id: &format!("bet:{}", i.id), round: round.as_deref(), game: game.as_deref(), kind: "bet", amount: i.taka, raw }).await?;
        }
        let out = json!({ "balance": self.c.shown(b.balance), "loginName": name, "realBetAmount": js::num(r4(items.iter().fold(0.0, |s, i| s + i.given))), "realBetInfo": items.iter().map(|i| i.original.clone()).collect::<Vec<_>>() });
        let list: Vec<Value> = items.iter().map(|i| json!({ "betId": i.id, "prov": js::num(i.given), "bdt": js::num(i.taka) })).collect();
        b.before = start;
        let raw = json!({ "transferNo": no, "bets": list, "response": out, "responseText": stringify(&out) });
        b.write(Row { id: &key, round: round.as_deref(), game: game.as_deref(), kind: "bet_confirm", amount: items.iter().fold(0.0, |s, i| s + i.taka), raw }).await?;
        b.done().await?;
        Some(Out::Data(out))
    }

    async fn cancel(&self, db: &mut Client) -> Option<Out> {
        let no = Self::transfer(self.p, self.outer)?;
        let given = match self.p.get("betPayoutMap") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) if s.is_empty() => None,
            Some(Value::String(s)) => Some(parse(s)?),
            Some(v) => Some(v.clone()),
        };
        let mut targets: Vec<(String, Option<f64>)> = Vec::new();
        if let Some(m) = given {
            // ছোট পূর্ণ সংখ্যার নাম JS আগে সাজায়; সেটা Node-এ
            for (k, v) in tidy(&m)?.as_object()? {
                targets.push((k.clone(), Some(amount(Some(v)).filter(|a| *a >= 0.0)?)));
            }
        }
        let name = self.login()?;
        let Some(u) = self.player(db).await? else { return Some(Out::No(1000, "会员不存在".into())) };
        let (round, game) = (id(self.p.get("roundNo"))?, id(self.p.get("gameTypeId"))?);
        let (round, game) = (round.as_deref(), game.as_deref());
        let map: Vec<Value> = targets.iter().map(|(k, a)| json!({ "betId": k, "prov": js::num(a.unwrap_or(0.0)) })).collect();
        let mut b = Book::open(db, "db_live", u.id).await?;
        let head = b.find(&format!("confirm:{no}")).await?;
        let (mut back, mut done) = (0.0, Vec::new());
        if head.is_null() {
            let mark = format!("cancel:{no}");
            if b.find(&mark).await?.is_null() {
                let map = if map.is_empty() { Value::Null } else { map.into() };
                b.write(Row { id: &mark, round, game, kind: "cancel_marker", amount: 0.0, raw: json!({ "transferNo": no, "tombstone": true, "betPayoutMap": map }) }).await?;
            }
        } else {
            let bets = head["raw_payload"]["bets"].as_array().cloned().unwrap_or_default();
            let find = |k: &str| bets.iter().rev().find(|b| b["betId"] == *k).and_then(|b| b["prov"].as_f64());
            if targets.is_empty() {
                for x in &bets {
                    let k = x["betId"].as_str()?.to_string();
                    if !targets.iter().any(|t| t.0 == k) {
                        targets.push((k, None));
                    }
                }
            }
            for (k, want) in &targets {
                let mark = format!("cancel-bet:{k}");
                let prior = b.find(&mark).await?;
                if prior.is_object() {
                    back = r4(back + prior["raw_payload"]["prov"].as_f64().unwrap_or(0.0));
                    continue;
                }
                let row = if find(k).is_some() { b.find(&format!("bet:{k}")).await? } else { Value::Null };
                b.before = b.balance;
                let (Some(full), true) = (find(k), row["status"] == "completed") else {
                    b.write(Row { id: &mark, round, game, kind: "cancel_marker", amount: 0.0, raw: json!({ "transferNo": no, "betId": k, "prov": 0, "tombstone": true }) }).await?;
                    continue;
                };
                let paid: f64 = row["amount"].as_str()?.parse().ok()?;
                let prov = want.map_or(full, |w| w.min(full));
                let taka = if prov >= full { paid } else { self.c.credit(prov).min(paid) };
                if taka > 0.0 {
                    b.ledger(taka, "casino_rollback", &self.note(&game.map(String::from), "বাজি ফেরত")).await?;
                }
                b.write(Row { id: &mark, round, game, kind: "rollback", amount: taka, raw: json!({ "transferNo": no, "betId": k, "prov": js::num(prov) }) }).await?;
                b.mark(&format!("bet:{k}"), "rolled_back").await?;
                back = r4(back + prov);
                done.push(k.clone());
            }
        }
        if !done.is_empty() {
            b.tx.execute("UPDATE live_bet_records SET is_void = true, is_settled = false, updated_at = NOW() WHERE bet_id = ANY($1::text[])", &[&done]).await.noted()?;
        }
        let left = b.balance;
        b.done().await?;
        Some(Out::Data(json!({ "balance": self.c.shown(left), "rollbackAmount": js::num(back), "loginName": name })))
    }

    async fn payout(&self, db: &mut Client) -> Option<Out> {
        let no = Self::transfer(self.outer, self.p)?;
        let given = amount(self.p.get("payoutAmount"))?;
        let kind = id(self.p.get("transferType"))?.unwrap_or_else(|| "PAYOUT".into()).to_uppercase();
        self.currency()?;
        let name = self.login()?;
        let Some(u) = self.player(db).await? else { return Some(Out::No(1000, "会员不存在".into())) };
        let (round, game) = (id(self.p.get("roundNo"))?, id(self.p.get("gameTypeId"))?);
        let key = format!("payout:{no}");
        let mut b = Book::open(db, "db_live", u.id).await?;
        let seen = b.find(&key).await?;
        if seen.is_object() {
            return replay(&seen);
        }
        let taka = if given >= 0.0 { self.c.credit(given) } else { self.c.debit(given.abs()) };
        if given >= 0.0 {
            if taka > 0.0 {
                b.ledger(taka, "game_play", &self.note(&game, &format!("জয় ({kind})"))).await?;
            }
        } else {
            // ব্যালেন্সে কুলায় না: বাকি টাকার খাতা আর সতর্কবার্তা Node-এ
            (taka <= b.balance).then_some(())?;
            if taka > 0.0 {
                b.ledger(-taka, "casino_adjust", &self.note(&game, &format!("{kind} সমন্বয়"))).await?;
            }
        }
        let real = if given >= 0.0 { r4(given) } else { -r4(given.abs()) };
        let out = json!({ "realAmount": js::num(real), "balance": self.c.shown(b.balance), "loginName": name, "badAmount": 0 });
        let known = ["PAYOUT", "DISCARD", "CANCEL", "REPAYOUT", "CLEAR", "SURRENDER_PAYOUT"].contains(&kind.as_str());
        let map = self.p.get("betPayoutMap").map_or(Some(Value::Null), |m| if m.is_object() { Some(m.as_object()?.iter().map(|(k, v)| Some((k.clone(), tidy(v)?))).collect::<Option<Map<_, _>>>()?.into()) } else { tidy(m) })?;
        let raw = json!({ "transferNo": no, "transferType": kind, "payoutAmount": js::num(given), "betPayoutMap": map, "knownType": known, "response": out, "responseText": stringify(&out) });
        b.write(Row { id: &key, round: round.as_deref(), game: game.as_deref(), kind: if given >= 0.0 { "win" } else { "adjust" }, amount: taka, raw }).await?;
        b.done().await?;
        Some(Out::Data(out))
    }

    async fn activity(&self, db: &mut Client) -> Option<Out> {
        let no = Self::transfer(self.outer, self.p)?;
        let given = amount(self.p.get("payoutAmount"))?;
        let what = id(self.p.get("payoutType"))?.unwrap_or_else(|| if given < 0.0 { "DEDUCTION" } else { "PAYOUT" }.into()).to_uppercase();
        let kind = id(self.p.get("transferType"))?;
        self.currency()?;
        let name = self.login()?;
        let rollback = what == "ROLLBACK";
        matches!(what.as_str(), "DEDUCTION" | "PAYOUT" | "ROLLBACK").then_some(())?;
        let Some(u) = self.player(db).await? else { return Some(Out::No(1000, "会员不存在".into())) };
        let (own, other) = (format!("act:{no}"), format!("act-rb:{no}"));
        let key = if rollback { &other } else { &own };
        let mut b = Book::open(db, "db_live", u.id).await?;
        let seen = b.find(key).await?;
        if seen.is_object() {
            return replay(&seen);
        }
        let note = format!("db_live {}", kind.as_deref().unwrap_or(&what));
        let (mut taka, mut real) = (0.0, 0.0);
        let row = match what.as_str() {
            "DEDUCTION" => {
                if b.find(&other).await?.is_object() {
                    return Some(Out::No(90004, "deduction already rolled back".into()));
                }
                if u.blocked {
                    return Some(Out::No(90003, "account is suspended".into()));
                }
                taka = self.c.debit(given.abs());
                if taka > b.balance {
                    return Some(Out::No(1002, "余额不足".into()));
                }
                if taka > 0.0 {
                    b.ledger(-taka, "casino_tip", &note).await?;
                }
                real = -r4(given.abs());
                "tip"
            }
            "PAYOUT" => {
                taka = self.c.credit(given.abs());
                if taka > 0.0 {
                    b.ledger(taka, "casino_reward", &note).await?;
                }
                real = r4(given.abs());
                "activity"
            }
            _ => {
                let first = b.find(&own).await?;
                if first["type"] == "tip" && first["status"] == "completed" {
                    taka = first["amount"].as_str()?.parse().ok()?;
                    if taka > 0.0 {
                        b.ledger(taka, "casino_rollback", &note).await?;
                    }
                    b.mark(&own, "rolled_back").await?;
                    real = r4(first["raw_payload"]["payoutAmount"].as_f64().unwrap_or(0.0).abs());
                }
                if first.is_object() { "rollback" } else { "cancel_marker" }
            }
        };
        let out = json!({ "balance": self.c.shown(b.balance), "realAmount": js::num(real), "badAmount": 0, "loginName": name });
        let raw = json!({ "transferNo": no, "payoutType": what, "transferType": kind, "payoutAmount": js::num(given), "response": out, "responseText": stringify(&out) });
        b.write(Row { id: key, round: None, game: None, kind: row, amount: taka, raw }).await?;
        b.done().await?;
        Some(Out::Data(out))
    }
}

/// ফেরত: উত্তর ও লগের লাইন
pub async fn answer(db: &mut Client, c: &Live, named: Option<&'static str>, body: &str) -> Option<(Value, Value)> {
    let Value::Object(outer) = parse(body.strip_prefix('\u{feff}').unwrap_or(body))? else { return None };
    if let Some(m) = outer.get("merchantCode") {
        let m = id(Some(m))??;
        c.merchants.contains(&m).then_some(())?;
    }
    let given = outer.get("signature")?.as_str()?;
    let sent = outer.get("params")?;
    let text = match sent {
        Value::String(s) if js::trim(s).starts_with(['{', '[']) => s.clone(),
        Value::String(s) => c.decrypt(s)?,
        v => stringify(&tidy(v)?),
    };
    let key = c.keys.iter().find(|k| same(&digest(&format!("{text}{k}")), given) || sent.as_str().is_some_and(|s| same(&digest(&format!("{s}{k}")), given)))?;
    let Value::Object(p) = parse(&text)? else { return None };
    let action = named.or_else(|| infer(&p))?;
    let a = Ask { c, p: &p, outer: &outer };
    let out = match action {
        "getBalance" => {
            let name = a.login()?;
            match a.player(db).await? {
                Some(u) => Out::Data(json!({ "loginName": name, "balance": c.shown(u.coins) })),
                None => Out::No(1000, "会员不存在".into()),
            }
        }
        "getBatchBalance" => {
            let names = p.get("loginNames")?.as_array().filter(|n| n.len() <= 7)?.iter().map(|n| id(Some(n))?).collect::<Option<Vec<String>>>()?;
            let rows = db
                .query(&format!("SELECT a.login_name, u.coins::text, {BLOCKED} FROM live_casino_accounts a JOIN users u ON u.id = a.user_id WHERE LOWER(a.login_name) = ANY($1::text[])"), &[&names])
                .await
                .noted()?;
            let mut list = Vec::new();
            for n in &names {
                let mut balance = json!(0);
                for r in &rows {
                    let (login, coins, blocked): (String, String, Option<bool>) = (r.try_get(0).noted()?, r.try_get(1).noted()?, r.try_get(2).noted()?);
                    if login.to_lowercase() == n.to_lowercase() && blocked != Some(true) {
                        balance = c.shown(coins.parse().ok()?);
                    }
                }
                list.push(json!({ "loginName": n, "balance": balance }));
            }
            Out::Data(list.into())
        }
        "betConfirm" => a.confirm(db).await?,
        "betCancel" => a.cancel(db).await?,
        "gamePayout" => a.payout(db).await?,
        "activityPayout" => a.activity(db).await?,
        _ => return None,
    };
    let v = match out {
        Out::No(code, message) => json!({ "code": code, "message": message }),
        out => {
            let text = if let Out::Again(t) = out { t } else if let Out::Data(d) = out { stringify(&d) } else { return None };
            let sign = digest(&format!("{text}{key}")).to_uppercase();
            json!({ "code": 200, "message": "Success", "data": text, "signature": sign })
        }
    };
    let no = id(p.get("transferNo").or_else(|| outer.get("transferNo")))?;
    Some((v, json!({ "action": action, "transferNo": no })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_numbers_stay_exact() {
        let text = r#"{"a":1234567890123456789,"b":[-1234567890123456,"1234567890123456789","x\"12345678901234567"],"c":10.50,"d":123}"#;
        let v = parse(text).unwrap();
        assert_eq!(v["a"], "~#BIGINT#~1234567890123456789");
        assert_eq!(stringify(&tidy(&v).unwrap()), text.replace("10.50", "10.5"));
        assert_eq!(id(v.get("a")), Some(Some("1234567890123456789".into())));
        assert_eq!((amount(Some(&json!("-3.50"))), amount(Some(&json!("1e3"))), amount(None)), (Some(-3.5), None, None));
        assert_eq!((action("bet-confirm"), action("x")), (Some("betConfirm"), None));
        assert_eq!(tidy(&json!({ "12": 1, "a": 2 })), None);
    }
}
