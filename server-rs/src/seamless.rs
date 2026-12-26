//! DB Slots, DB eSports ও Panda Sports-এর ওয়ালেট কলব্যাক (services/dbGaming/{slots,esports,panda}Seamless.js)।
//!
//! Rust শুধু সফল লেনদেন আর সাধারণ "না" (টাকা কম, ইউজার নেই) মেটায়। সই না মিললে, টাকা ফেরাতে ঘাটতি হলে বা অচেনা
//! কিছু এলে None: লেখা সব বাতিল, একই অনুরোধ Node মেটায় ও দরকারে সতর্কবার্তা পাঠায়।
use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use base64::prelude::{Engine, BASE64_STANDARD};
use hyper::http::request::Parts;
use hyper::Response;
use livo_core::{js, money};
use md5::{Digest, Md5};
use serde_json::{json, Map, Value};
use std::net::IpAddr;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use subtle::ConstantTimeEq;
use tokio_postgres::{Client, Transaction};

use crate::casino::{is_url, reply};
use crate::db::Noted;
use crate::guard::Rule;
use crate::live::{self, Live};
use crate::matches::to_number;
use crate::pg::first;
use crate::reads::Reads;
use crate::settings::Settings;
use crate::Body;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Door {
    Scorpio,
    Slots(&'static str),
    Esports(&'static str),
    Panda(&'static str),
    /// None = ঘর দেখে বোঝা
    Live(Option<&'static str>),
}
impl Door {
    pub fn find(path: &str) -> Option<Door> {
        Some(match path.strip_prefix("/wallet-callback/")? {
            "plexaris" => Door::Scorpio,
            "db-slots/balanceChange" => Door::Slots("balanceChange"),
            "db-slots/queryBalance" => Door::Slots("queryBalance"),
            "db-slots/queryOrderStatus" => Door::Slots("queryOrderStatus"),
            "db-esports/transfer" => Door::Esports("transfer"),
            "db-esports/balance" => Door::Esports("balance"),
            "panda-sports/transfer" => Door::Panda("transfer"),
            "panda-sports/status" => Door::Panda("status"),
            "panda-sports/balance" => Door::Panda("balance"),
            "db-live" => Door::Live(None),
            path => Door::Live(live::action(path.strip_prefix("db-live/").filter(|a| !a.is_empty() && a.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')))?)),
        })
    }
}

/// প্রোভাইডারের ঠিকানার তালিকা (middleware/walletIpWhitelist.js); বাইরের কেউ হলে None, Node আটকায় ও জানায়
fn allowed(id: &str, names: &[&str], usual: &[&str], ip: IpAddr) -> Option<()> {
    let list = names.iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.trim().is_empty()).unwrap_or_else(|| usual.join(","));
    let ok = Rule::list(&list).is_some_and(|l| l.iter().any(|r| r.matches(ip)));
    if !ok {
        eprintln!("{}", json!({ "svc": id, "warn": "ip_to_node", "ip": ip.to_string() }));
    }
    ok.then_some(())
}

/// একটা প্রোভাইডারের চাবি; শুধু ডিফল্ট নিয়মের (1:1 টাকা, এক ওয়ালেট, নিজের সই) কনফিগ
struct House {
    id: &'static str,
    /// provider_transactions.provider
    name: &'static str,
    merchant: String,
    secret: String,
    md5_key: String,
    iv: String,
    plain: bool,
}
impl House {
    async fn open(db: &Client, id: &'static str, ip: IpAddr) -> Option<House> {
        let (name, p, sign, parent, ips): (_, _, _, _, &[&str]) = match id {
            "db-slots" => ("db_slots", "DB_SLOTS", "slots-aes", "l1e44n01u80wzs2u5y", &["34.92.22.180", "18.167.201.126"]),
            "db-esports" => ("db_esports", "DB_ESPORTS", "md5-sorted-inline", "", &["18.166.217.100", "18.167.182.10", "34.80.167.252", "34.81.70.114"]),
            // ডিফল্ট ঠিকানা টেস্ট পরিবেশের, তাই env-এ তালিকা না থাকলে Node
            _ => ("panda_sports", "PANDA_SPORTS", "md5-double", "V266", &[]),
        };
        match id {
            "panda-sports" => allowed(id, &["WALLET_ALLOWED_IPS_PANDA_SPORTS", "WALLET_ALLOWED_IPS"], ips, ip)?,
            _ => allowed(id, &[&format!("{p}_ALLOWED_IPS"), &format!("WALLET_ALLOWED_IPS_{p}")], ips, ip)?,
        }
        // অচেনা কিছু বদলানো থাকলে Node
        let odd = |k: &str| k.strip_prefix(p).is_some_and(|k| ["_PATH_", "_SIGN_FIELD", "_SW_"].iter().any(|o| k.starts_with(o)));
        (!std::env::vars_os().any(|(k, _)| k.to_str().is_some_and(odd))).then_some(())?;
        let s = Settings::load(db, p).await?;
        let get = |k: &str| s.get(&format!("{p}_{k}"));
        let or = |k: &str, usual: &str| s.or(&format!("{p}_{k}"), usual);
        let rate = get("RATE");
        let secret = Some(get("SECRET_KEY")).filter(|v| !v.is_empty()).unwrap_or_else(|| get("MD5_KEY"));
        let h = House { id, name, merchant: get("MERCHANT_CODE"), md5_key: Some(get("MD5_KEY")).filter(|v| !v.is_empty()).unwrap_or_else(|| secret.clone()), secret, iv: get("AES_IV"), plain: get("CALLBACK_RESPONSE") == "plain" };
        let good = is_url(&get("API_URL"))
            && !h.merchant.is_empty()
            && h.merchant != parent
            && !h.secret.is_empty()
            && or("SIGN_MODE", sign).to_lowercase() == sign
            && or("CURRENCY", "BDT").to_uppercase() == "BDT"
            && (rate.is_empty() || rate.parse::<f64>().is_ok_and(|r| r.is_finite() && r > 0.0))
            && or("WALLET_MODE", "single") == "single"
            && or("PREFIX", "livo").len() <= 10
            && or("PREFIX", "livo").bytes().all(|b| b.is_ascii_alphanumeric())
            && (id != "db-slots" || h.secret.len() == 16 && h.iv.len() == 16);
        good.then_some(h)
    }
    fn seal(&self, v: &Value) -> Option<Response<Body>> {
        if self.id != "db-slots" || self.plain {
            return reply("application/json; charset=utf-8", v.to_string());
        }
        let c = cbc::Encryptor::<aes::Aes128>::new_from_slices(self.secret.as_bytes(), self.iv.as_bytes()).ok()?;
        reply("text/plain; charset=utf-8", BASE64_STANDARD.encode(c.encrypt_padded_vec_mut::<Pkcs7>(v.to_string().as_bytes())))
    }
}

/// MD5, ছোট হাতের hex
pub fn digest(data: &str) -> String {
    Md5::digest(data.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}
pub fn same(a: &str, b: &str) -> bool {
    bool::from(a.as_bytes().ct_eq(b.to_ascii_lowercase().as_bytes()))
}
fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64)
}
/// PROVIDER_CALLBACK_MAX_AGE_SECONDS বসানো থাকলে পুরনো সময়ের অনুরোধ নয়
fn fresh(at: &str) -> bool {
    let limit = std::env::var("PROVIDER_CALLBACK_MAX_AGE_SECONDS").ok().and_then(|v| v.trim().parse::<f64>().ok()).filter(|n| n.is_finite() && *n > 0.0);
    limit.is_none_or(|limit| at.trim().parse::<f64>().is_ok_and(|n| n > 0.0 && (now_ms() - if n > 1e12 { n } else { n * 1000.0 }).abs() <= limit * 1000.0))
}

/// `k=v&...`; একই ঘর দুবার, বন্ধনী বা ভাঙা লেখা থাকলে None
pub fn pairs(text: &str) -> Option<Map<String, Value>> {
    let word = |s: &str| {
        let b = s.as_bytes();
        let (mut out, mut i) = (Vec::with_capacity(b.len()), 0);
        while i < b.len() {
            match b[i] {
                b'%' => {
                    let h = b.get(i + 1..i + 3).filter(|h| h.iter().all(u8::is_ascii_hexdigit))?;
                    out.push(u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok()?);
                    i += 2;
                }
                b'+' => out.push(b' '),
                c => out.push(c),
            }
            i += 1;
        }
        String::from_utf8(out).ok()
    };
    let mut out = Map::new();
    for part in text.split('&').filter(|p| !p.is_empty()) {
        let (k, v) = part.split_once('=').unwrap_or((part, ""));
        let k = word(k)?;
        (!k.contains(['[', ']', '.']) && k != "__proto__").then_some(())?;
        out.insert(k, word(v)?.into()).is_none().then_some(())?;
    }
    Some(out)
}
/// ১৬ বা তার বেশি অঙ্কের পূর্ণ সংখ্যা উদ্ধৃতির ভেতরে: `/([:\[,]\s*)(-?\d{16,})(?=\s*[,}\]])/g`
fn big_json(text: &str) -> Option<Map<String, Value>> {
    let c: Vec<char> = text.chars().collect();
    let (mut out, mut i) = (String::with_capacity(text.len() + 16), 0);
    let ws = |mut i: usize| {
        while c.get(i).is_some_and(|c| js::is_ws(*c)) {
            i += 1;
        }
        i
    };
    while i < c.len() {
        if matches!(c[i], ':' | '[' | ',') {
            let from = ws(i + 1);
            let digits = from + usize::from(c.get(from) == Some(&'-'));
            let mut to = digits;
            while c.get(to).is_some_and(char::is_ascii_digit) {
                to += 1;
            }
            if to - digits >= 16 && matches!(c.get(ws(to)), Some(',' | '}' | ']')) {
                out.extend(&c[i..from]);
                out.push('"');
                out.extend(&c[from..to]);
                out.push('"');
                i = to;
                continue;
            }
        }
        out.push(c[i]);
        i += 1;
    }
    match serde_json::from_str(&out).ok()? {
        Value::Object(m) => Some(m),
        _ => None,
    }
}
/// str(v): না থাকলে বা null হলে খালি; ভেতরে বস্তু থাকলে None
fn text(p: &Map<String, Value>, k: &str) -> Option<String> {
    match p.get(k) {
        None | Some(Value::Null) => Some(String::new()),
        Some(Value::Array(_) | Value::Object(_)) => None,
        Some(v) => Some(js::string(v)),
    }
}
/// slice(0, max); জোড়া অক্ষর ভাগ হতে পারলে None
fn cut(s: &str, max: usize) -> Option<String> {
    if js::len16(s) <= max {
        return Some(s.into());
    }
    s.chars().all(|c| c.len_utf16() == 1).then(|| s.chars().take(max).collect())
}
/// `p.x || null`
fn or_null(p: &Map<String, Value>, k: &str) -> Value {
    p.get(k).filter(|v| js::truthy(v)).cloned().unwrap_or_default()
}

struct Player {
    id: i32,
    coins: f64,
    blocked: bool,
}
/// বাইরের None = পড়া যায়নি, ভেতরের None = এমন ইউজার নেই
async fn player(db: &Client, h: &House, name: &str) -> Option<Option<Player>> {
    let row = db
        .query_opt(
            "SELECT u.id, u.coins::text, a.status = 'suspended' OR COALESCE(u.is_banned, false) OR COALESCE(u.self_exclude_until > NOW(), false)
               FROM dbg_accounts a JOIN users u ON u.id = a.user_id WHERE a.provider = $1 AND a.login_name = $2",
            &[&h.id, &name],
        )
        .await
        .noted()?;
    let Some(r) = row else { return Some(None) };
    Some(Some(Player { id: r.try_get(0).noted()?, coins: r.try_get::<_, String>(1).noted()?.parse().ok()?, blocked: r.try_get(2).noted()? }))
}

pub struct Row<'r> {
    pub id: &'r str,
    pub round: Option<&'r str>,
    pub game: Option<&'r str>,
    pub kind: &'r str,
    pub amount: f64,
    pub raw: Value,
}
/// একটা ট্রানজেকশন, ইউজারের সারি লক করে
pub struct Book<'a> {
    pub tx: Transaction<'a>,
    name: &'static str,
    user: i32,
    pub before: f64,
    pub balance: f64,
}
impl<'a> Book<'a> {
    pub async fn open(db: &'a mut Client, name: &'static str, user: i32) -> Option<Book<'a>> {
        let tx = db.transaction().await.noted()?;
        let balance = tx.query_one("SELECT coins::text FROM users WHERE id = $1 FOR UPDATE", &[&user]).await.noted()?.try_get::<_, String>(0).noted()?.parse().ok()?;
        Some(Book { tx, name, user, before: balance, balance })
    }
    pub async fn find(&self, id: &str) -> Option<Value> {
        first(&self.tx, "SELECT type, amount, status, raw_payload FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2", &[&self.name, &id]).await
    }
    pub async fn ledger(&mut self, delta: f64, kind: &str, note: &str) -> Option<()> {
        let d = money::money_round2(delta);
        self.balance = money::money_round2(self.balance + d);
        self.tx.execute("UPDATE users SET coins = $1::text::numeric WHERE id = $2", &[&js::num_str(self.balance), &self.user]).await.noted()?;
        self.tx.execute("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::text::numeric, $3, $4)", &[&self.user, &js::num_str(d), &kind, &note]).await.noted().map(|_| ())
    }
    pub async fn write(&self, r: Row<'_>) -> Option<()> {
        self.tx
            .execute(
                "INSERT INTO provider_transactions (provider, provider_tx_id, round_id, user_id, game_id, type, amount, currency, balance_before, balance_after, status, raw_payload)
                 VALUES ($1, $2, $3, $4, $5, $6, $7::text::numeric, 'BDT', $8::text::numeric, $9::text::numeric, 'completed', $10)",
                &[&self.name, &r.id, &r.round, &self.user, &r.game, &r.kind, &js::num_str(money::money_round2(r.amount)), &js::num_str(self.before), &js::num_str(self.balance), &r.raw],
            )
            .await
            .noted()
            .map(|_| ())
    }
    pub async fn mark(&self, id: &str, status: &str) -> Option<()> {
        self.tx.execute("UPDATE provider_transactions SET status = $3 WHERE provider = $1 AND provider_tx_id = $2", &[&self.name, &id, &status]).await.noted().map(|_| ())
    }
    pub async fn done(self) -> Option<()> {
        self.tx.commit().await.noted()
    }
}

// ==================== DB Slots ====================

/// টাকা → পয়সা (নিচের দিকে)
fn cents(taka: f64) -> f64 {
    ((taka * 1000.0 + 0.5).floor() / 10.0).floor()
}
async fn slots(db: &mut Client, h: &House, action: &str, query: &str, body: &str) -> Option<(Value, Value)> {
    let q = pairs(query)?;
    let (agent, at, sign) = (text(&q, "agent")?, text(&q, "timestamp")?, text(&q, "sign")?);
    (agent == h.merchant && sign.len() == 40 && sign.is_ascii()).then_some(())?;
    let core = format!("{}{}{}", &sign[2..11], &sign[13..21], &sign[23..38]);
    (same(&digest(&format!("{agent}{at}{}", h.secret)), &core) && fresh(&at)).then_some(())?;
    let c = cbc::Decryptor::<aes::Aes128>::new_from_slices(h.secret.as_bytes(), h.iv.as_bytes()).ok()?;
    let plain = c.decrypt_padded_vec_mut::<Pkcs7>(&BASE64_STANDARD.decode(js::trim(body)).ok()?).ok()?;
    let p = &big_json(std::str::from_utf8(&plain).ok()?)?;
    // ভুল ঠিকানায় এলেও ঘর দেখে আসল কাজ
    let has = |k: &str| p.get(k).is_some_and(|v| !v.is_null() && v != "");
    let action = if has("tradeAmount") && has("tradeType") { "balanceChange" } else if has("tradeId") { "queryOrderStatus" } else if has("memberId") { "queryBalance" } else { action };
    let v = match action {
        "queryBalance" => match player(db, h, &text(p, "memberId")?).await? {
            Some(u) => json!({ "code": 1000, "msg": "操作成功", "data": { "balance": js::num(cents(u.coins)) } }),
            None if has("memberId") => json!({ "code": 10101, "msg": "player does not exist" }),
            None => return None,
        },
        "queryOrderStatus" => {
            let id = js::trim(&text(p, "tradeId")?).to_string();
            let row = first(
                db,
                "SELECT t.raw_payload, a.login_name FROM provider_transactions t LEFT JOIN dbg_accounts a ON a.user_id = t.user_id AND a.provider = $3 WHERE t.provider = $1 AND t.provider_tx_id = $2",
                &[&h.name, &format!("sl:{id}"), &h.id],
            )
            .await?;
            if row.is_null() {
                json!({ "code": 10201, "msg": "交易订单不存在" })
            } else {
                let raw = &row["raw_payload"];
                let amount = raw.get("amountCents").cloned().unwrap_or(json!(0));
                json!({ "code": 1000, "msg": "操作成功", "data": { "status": 1, "memberId": row["login_name"], "tradeAmount": amount, "tradeId": id, "tradeType": js::num(raw["tradeType"].as_f64().filter(|t| *t > 0.0)?) } })
            }
        }
        _ => change(db, h, p).await?,
    };
    Some((v, json!({ "action": action, "tradeId": p.get("tradeId"), "tradeType": p.get("tradeType"), "amount": p.get("tradeAmount") })))
}
async fn change(db: &mut Client, h: &House, p: &Map<String, Value>) -> Option<Value> {
    let id = js::trim(&text(p, "tradeId")?).to_string();
    let kind = to_number(p.get("tradeType"))?;
    let amount = to_number(p.get("tradeAmount"))?;
    let currency = text(p, "currency")?;
    (!id.is_empty() && [1.0, 2.0, 3.0, 4.0].contains(&kind) && amount.fract() == 0.0 && amount >= 0.0 && (currency.is_empty() || currency.to_uppercase() == "BDT")).then_some(())?;
    let name = text(p, "memberId")?;
    (!name.is_empty()).then_some(())?;
    let Some(u) = player(db, h, &name).await? else { return Some(json!({ "code": 10001, "msg": "player does not exist" })) };
    let reply = |code: Value, balance: f64| json!({ "code": code, "msg": "操作成功", "data": { "tradeType": js::num(kind), "tradeAmount": js::num(amount), "balance": js::num(cents(balance)) } });
    let key = format!("sl:{id}");
    let mut b = Book::open(db, h.name, u.id).await?;
    let seen = b.find(&key).await?;
    if seen.is_object() {
        let code = seen["raw_payload"].get("code").filter(|c| js::truthy(c)).cloned().unwrap_or(json!(1000));
        return Some(reply(code, b.balance));
    }
    let bet = or_null(p, "betId");
    let round = if bet.is_null() { None } else { Some(cut(&js::string(&bet), 200)?) };
    let game = or_null(p, "gameId");
    let game = if game.is_null() { "slots".to_string() } else { js::string(&game) };
    (!bet.is_object() && !bet.is_array()).then_some(())?;
    if kind == 3.0 {
        let of = js::trim(&text(p, "refTradeId")?).to_string();
        let original = if of.is_empty() { Value::Null } else { b.find(&format!("sl:{of}")).await? };
        let mut back = 0.0;
        if original.is_object() {
            let was: f64 = original["amount"].as_str()?.parse().ok()?;
            if original["status"] != "cancelled" && was > 0.0 {
                match original["raw_payload"]["dir"].as_str() {
                    Some("debit") => {
                        back = was;
                        b.ledger(back, "casino_rollback", "DB Slots বাজি বাতিল ফেরত").await?;
                    }
                    Some("credit") => {
                        // ব্যালেন্সে কুলায় না: ঘাটতি আর সতর্কবার্তা Node-এ
                        (was <= b.balance).then_some(())?;
                        back = was;
                        b.ledger(-back, "casino_adjust", "DB Slots জয় বাতিল").await?;
                    }
                    _ => {}
                }
                b.mark(&format!("sl:{of}"), "cancelled").await?;
            }
        } else if !of.is_empty() {
            b.write(Row { id: &format!("sl-void:{of}"), round: round.as_deref(), game: Some(&game), kind: "void_marker", amount: 0.0, raw: json!({ "refTradeId": of, "cancelTradeId": id }) }).await?;
        }
        let of = if of.is_empty() { Value::Null } else { of.into() };
        b.write(Row { id: &key, round: round.as_deref(), game: Some(&game), kind: "cancel", amount: back, raw: json!({ "tradeId": id, "tradeType": 3, "refTradeId": of, "dir": "cancel", "code": 1000 }) }).await?;
        let left = b.balance;
        b.done().await?;
        return Some(reply(json!(1000), left));
    }
    // আগেই বাতিল হওয়া বাজি দেরিতে এসেছে
    b.find(&format!("sl-void:{id}")).await?.is_null().then_some(())?;
    let taka = amount / 100.0;
    let dir = if kind == 1.0 { "debit" } else { "credit" };
    if dir == "debit" {
        if u.blocked {
            return Some(json!({ "code": 10001, "msg": "player account abnormal" }));
        }
        if taka > b.balance {
            return Some(json!({ "code": 10002, "msg": "余额不足" }));
        }
    }
    let (kept, label) = if kind == 1.0 { ("casino_bet", "বাজি") } else if kind == 2.0 { ("game_play", "জয়") } else { ("casino_reward", "অ্যাক্টিভিটি") };
    if taka > 0.0 {
        b.ledger(if dir == "debit" { -taka } else { taka }, kept, &format!("DB Slots {label}")).await?;
    }
    b.write(Row { id: &key, round: round.as_deref(), game: Some(&game), kind: dir, amount: taka, raw: json!({ "tradeId": id, "tradeType": js::num(kind), "betId": bet, "dir": dir, "amountCents": js::num(amount), "code": 1000 }) }).await?;
    let left = b.balance;
    b.done().await?;
    Some(reply(json!(1000), left))
}

// ==================== DB eSports ====================

async fn esports(db: &mut Client, h: &House, action: &str, query: &str, body: &str) -> Option<(Value, Value)> {
    let mut p = pairs(query)?;
    let body = js::trim(body);
    for (k, v) in if body.starts_with('{') { big_json(body)? } else { pairs(body)? } {
        let v = p_text(&v)?;
        p.insert(k, v.into());
    }
    let get = |k: &str| p.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let mut all: Vec<(&str, &str)> = p.iter().filter(|(k, _)| *k != "sign" && *k != "key").map(|(k, v)| (k.as_str(), v.as_str().unwrap_or(""))).filter(|(_, v)| !v.is_empty()).collect();
    // ASCII-র বাইরের নামে JS-এর ক্রম আলাদা হতে পারে
    all.iter().all(|(k, _)| k.is_ascii()).then_some(())?;
    all.push(("key", &h.secret));
    all.sort_unstable();
    let base = all.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("&");
    let (sign, user, merchant) = (get("sign"), get("username"), get("merchant"));
    (!sign.is_empty() && same(&digest(&base), &sign) && (!p.contains_key("time") || fresh(&get("time"))) && (merchant.is_empty() || merchant == h.merchant) && !user.is_empty()).then_some(())?;
    let order = js::trim(&get("merOrderId")).to_string();
    let (kind, given) = (get("type"), js::trim(&get("amount")).to_string());
    let action = if action == "transfer" && get("merOrderId").is_empty() && kind.is_empty() && get("amount").is_empty() { "balance" } else { action };
    let log = json!({ "action": action, "merOrderId": order, "type": kind, "amount": given });
    if action == "balance" {
        let v = match player(db, h, &user).await? {
            Some(u) => json!({ "status": "true", "data": js::num(money::money_floor2(u.coins)), "message": "success" }),
            None => json!({ "status": "false", "data": 0, "message": "username not exist" }),
        };
        return Some((v, log));
    }
    let no = |code: i32, message: &str| json!({ "status": "false", "code": code, "message": message, "retry": 0, "account_balance": 0 });
    let (dir, kept, label) = match kind.as_str() {
        "1" => ("debit", "casino_bet", "বাজি"),
        "2" => ("credit", "game_play", "জয়"),
        "3" => ("debit", "casino_adjust", "সেটেলমেন্ট রোলব্যাক"),
        "8" => ("debit", "casino_adjust", "অন্যান্য কাটা"),
        "9" => ("credit", "casino_reward", "অন্যান্য জমা"),
        _ => return None,
    };
    let (whole, part) = given.split_once('.').map_or((given.as_str(), None), |(a, b)| (a, Some(b)));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let amount: f64 = given.parse().ok()?;
    let good = (12..=32).contains(&order.len())
        && digits(&order)
        && matches!(get("currency_code").as_str(), "" | "44")
        && digits(whole)
        && part.is_none_or(|p| digits(p) && p.len() <= 3)
        && amount >= 0.001;
    good.then_some(())?;
    let taka = if dir == "debit" { money::money_ceil2(amount) } else { money::money_floor2(amount) };
    let Some(u) = player(db, h, &user).await? else { return Some((no(601, "username not exist"), log)) };
    let key = format!("es:{order}");
    let mut b = Book::open(db, h.name, u.id).await?;
    let seen = b.find(&key).await?;
    if seen.is_object() {
        return Some((seen["raw_payload"].get("response").filter(|r| r.is_object())?.clone(), log));
    }
    if dir == "debit" {
        // বন্ধ অ্যাকাউন্টের বাজি: Node সতর্কবার্তা দেয়
        (kind != "1" || !u.blocked).then_some(())?;
        if taka > b.balance {
            return Some((no(600, "insufficient balance"), log));
        }
    }
    b.ledger(if dir == "debit" { -taka } else { taka }, kept, &format!("DB eSports {label}")).await?;
    let v = json!({ "status": "true", "code": 0, "message": "", "retry": 0, "account_balance": js::num(b.balance) });
    b.write(Row { id: &key, round: None, game: Some("esports"), kind: dir, amount: taka, raw: json!({ "merOrderId": order, "type": kind, "amount": given, "dir": dir, "bdt": js::num(taka), "response": v }) }).await?;
    b.done().await?;
    Some((v, log))
}
fn p_text(v: &Value) -> Option<String> {
    match v {
        Value::Null => Some(String::new()),
        Value::Array(_) | Value::Object(_) => None,
        v => Some(js::string(v)),
    }
}

// ==================== Panda Sports ====================

/// orderStr-এর একমাত্র বাজির নম্বর; একাধিক হলে নেই
fn sole_order(text: &str) -> Option<Option<String>> {
    let Ok(v) = serde_json::from_str::<Value>(text) else { return Some(None) };
    let list = if let Value::Array(a) = v { a } else { vec![v] };
    let mut ids: Vec<String> = Vec::new();
    for o in &list {
        let Some(id) = o.get("orderNo").filter(|v| js::truthy(v)) else { continue };
        let id = p_text(id)?;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    Some(if ids.len() == 1 { Some(cut(&ids[0], 100)?) } else { None })
}
async fn panda(db: &mut Client, h: &House, action: &str, body: &str, ip: IpAddr) -> Option<(Value, Value)> {
    let p = &pairs(body)?;
    let get = |k: &str| p.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let signed = |fields: &[&str]| digest(&format!("{}&{}", digest(&fields.join("&")), h.md5_key));
    let time = || format!("{}", now_ms());
    let (merchant, user, at) = (get("merchantCode"), get("userName"), get("timestamp"));
    (merchant == h.merchant).then_some(())?;
    if action == "balance" {
        (!user.is_empty() && !at.is_empty() && same(&signed(&[&merchant, &user, &at]), &get("signature")) && fresh(&at)).then_some(())?;
        let v = match player(db, h, &user).await? {
            Some(u) => json!({ "code": "0000", "msg": "success", "data": format!("{:.2}", money::money_round2(u.coins)), "serverTime": time(), "status": true }),
            None => json!({ "code": "2002", "msg": "no player", "data": null, "serverTime": time(), "status": false }),
        };
        return Some((v, json!({ "action": action })));
    }
    let id = js::trim(&get("transferId")).to_string();
    ((1..=19).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit())).then_some(())?;
    let key = format!("pt:{id}");
    const LOCK: &str = "SELECT pg_advisory_xact_lock(hashtext('panda-transfer:' || $1::text))";
    if action == "status" {
        let status = get("status");
        matches!(status.as_str(), "0" | "1").then_some(())?;
        let log = json!({ "action": action, "transferId": id, "status": status });
        let ok = json!({ "msg": "success", "code": "0000", "serverTime": time() });
        let tx = db.transaction().await.noted()?;
        tx.execute(LOCK, &[&id]).await.noted()?;
        let seen = first(&tx, "SELECT user_id, status FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2", &[&h.name, &key]).await?;
        if seen.is_null() {
            // না-দেখা লেনদেন "সফল" বললে Node সতর্ক করে; "ব্যর্থ" বললে মনে রাখা, দেরিতে এলে যেন না বসে
            (status == "0").then_some(())?;
            tx.execute("INSERT INTO panda_wallet_closed (transfer_id, status) VALUES ($1, $2) ON CONFLICT (transfer_id) DO NOTHING", &[&id, &status]).await.noted()?;
            tx.commit().await.noted()?;
            return Some((ok, log));
        }
        tx.commit().await.noted()?;
        if status == "0" {
            // টাকা ফেরানো হলে মালিককে জানাতে হয়: Node
            return (seen["status"] == "reversed").then_some((ok, log));
        }
        let b = Book::open(db, h.name, seen["user_id"].as_i64()? as i32).await?;
        let mark = format!("pt-status:{id}");
        if b.find(&mark).await?.is_null() {
            b.write(Row { id: &mark, round: None, game: Some("sports"), kind: "status_ok", amount: 0.0, raw: json!({ "transferId": id, "status": status, "msg": or_null(p, "msg"), "reversed": 0, "shortfall": 0, "ip": ip.to_string() }) }).await?;
            b.done().await?;
        }
        return Some((ok, log));
    }
    let (biz, side, given) = (get("bizType"), get("transferType"), get("amount"));
    let sign = Some(get("signature")).filter(|s| !s.is_empty()).unwrap_or_else(|| get("siganature"));
    (![&user, &biz, &side, &at, &sign].iter().any(|v| v.is_empty()) && same(&signed(&[&user, &biz, &merchant, &id, &given, &side, &at]), &sign) && fresh(&at)).then_some(())?;
    let dir = match side.as_str() {
        "1" => "credit",
        "2" => "debit",
        _ => return None,
    };
    let trimmed = js::trim(&given);
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (whole, part) = trimmed.split_once('.').map_or((trimmed, None), |(a, b)| (a, Some(b)));
    let amount: f64 = trimmed.parse().ok()?;
    (digits(whole) && part.is_none_or(digits) && amount.is_finite() && amount > 0.0).then_some(())?;
    let taka = if dir == "debit" { money::money_ceil2(amount) } else { money::money_floor2(amount) };
    let log = json!({ "action": action, "transferId": id, "transferType": side, "bizType": biz, "amount": given });
    let no = |code: &str, msg: &str| json!({ "code": code, "msg": msg, "data": null });
    let Some(u) = player(db, h, &user).await? else { return Some((no("2002", "no player"), log)) };
    let (kept, label) = match (dir, biz.as_str()) {
        ("debit", "1") => ("casino_bet", "বাজি".to_string()),
        ("debit", "5") => ("casino_adjust", "সেটেলমেন্ট রোলব্যাক".into()),
        ("credit", "2") => ("game_play", "জয়".into()),
        ("credit", "3") => ("casino_rollback", "বাজি বাতিল ফেরত".into()),
        ("debit", b) => ("casino_adjust", format!("সমন্বয় (bizType {b})")),
        (_, b) => ("casino_reward", format!("জমা (bizType {b})")),
    };
    let order = get("orderStr");
    let round = match get("ticketId") {
        t if !t.is_empty() => Some(t),
        _ => sole_order(&order)?,
    };
    let mut b = Book::open(db, h.name, u.id).await?;
    b.tx.execute(LOCK, &[&id]).await.noted()?;
    let seen = b.find(&key).await?;
    if seen.is_object() {
        return Some((seen["raw_payload"].get("response").filter(|r| r.is_object())?.clone(), log));
    }
    if b.tx.query_opt("SELECT 1 FROM panda_wallet_closed WHERE transfer_id = $1", &[&id]).await.noted()?.is_some() {
        return Some((no("6002", "transfer already closed"), log));
    }
    if dir == "debit" {
        if biz == "1" && u.blocked {
            return Some((no("2004", "player restricted"), log));
        }
        if taka > b.balance {
            return Some((no("3001", "player lack fund"), log));
        }
    }
    if taka > 0.0 {
        b.ledger(if dir == "debit" { -taka } else { taka }, kept, &format!("Panda Sports {label}")).await?;
    }
    let v = json!({ "code": "0000", "msg": if dir == "debit" { "deduct success" } else { "add success" }, "data": { "balance": js::num(money::money_round2(b.balance)) } });
    let shown = if order.is_empty() { Value::Null } else { cut(&order, 4000)?.into() };
    let raw = json!({ "transferId": id, "bizType": biz, "transferType": side, "amount": given, "dir": dir, "bdt": js::num(taka), "secondSettleFlag": or_null(p, "secondSettleFlag"), "ticketId": or_null(p, "ticketId"), "orderStr": shown, "response": v });
    b.write(Row { id: &key, round: round.as_deref(), game: Some("sports"), kind: dir, amount: taka, raw }).await?;
    b.done().await?;
    Some((v, log))
}

fn note(id: &str, v: &Value, mut log: Value, started: Instant, ip: IpAddr) {
    log["svc"] = id.into();
    log["code"] = v.get("code").cloned().unwrap_or_default();
    log["ms"] = (started.elapsed().as_millis() as u64).into();
    log["ip"] = ip.to_string().into();
    println!("{log}");
}

impl Reads {
    pub async fn casino(&self, door: Door, req: &Parts, body: &[u8], ip: IpAddr) -> Option<Response<Body>> {
        let id = match door {
            Door::Scorpio => return self.scorpio(req, body, ip).await,
            Door::Slots(_) => "db-slots",
            Door::Esports(_) => "db-esports",
            Door::Panda(_) => "panda-sports",
            Door::Live(_) => "db-live",
        };
        let started = Instant::now();
        let body = std::str::from_utf8(body).ok()?;
        let query = req.uri.query().unwrap_or("");
        let mut db = self.db.get().await?;
        if let Door::Live(named) = door {
            allowed("db-live", &["DB_LIVE_ALLOWED_IPS", "WALLET_ALLOWED_IPS_DB_LIVE"], &["18.166.41.182", "43.198.147.84", "34.92.128.142", "34.150.113.151"], ip)?;
            let s = Settings::load(&db, "DB_LIVE_").await?;
            // বাড়তি তালিকা; লেখা হুবহু মিলতে হয়
            let more = s.get("DB_LIVE_CALLBACK_IPS");
            (more.is_empty() || more.split(',').any(|i| js::trim(i) == ip.to_string())).then_some(())?;
            let (v, log) = live::answer(&mut db, &Live::read(&s)?, named, body).await?;
            note(id, &v, log, started, ip);
            return reply("application/json; charset=utf-8", v.to_string());
        }
        let h = House::open(&db, id, ip).await?;
        let (v, log) = match door {
            Door::Slots(a) => slots(&mut db, &h, a, query, body).await?,
            Door::Esports(a) => esports(&mut db, &h, a, query, body).await?,
            Door::Panda(a) => panda(&mut db, &h, a, body, ip).await?,
            Door::Scorpio | Door::Live(_) => return None,
        };
        note(id, &v, log, started, ip);
        h.seal(&v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts() {
        assert_eq!(pairs("a=1+2&b=%E0%A6%95&c").map(Value::Object), Some(json!({ "a": "1 2", "b": "ক", "c": "" })));
        for bad in ["a=1&a=2", "a[]=1", "a=%G1", "a=%ff"] {
            assert_eq!(pairs(bad), None, "{bad}");
        }
        let v = big_json(r#"{"id": 12345678901234567890 ,"n":-1234567890123456,"s":"x","short":123456789012345,"d":1234567890123456.5}"#).unwrap();
        assert_eq!((v["id"].as_str(), v["n"].as_str(), v["short"].as_i64(), v["d"].is_number()), (Some("12345678901234567890"), Some("-1234567890123456"), Some(123456789012345), true));
        assert_eq!(cents(100.1), 10010.0);
        assert_eq!(digest("a"), "0cc175b9c0f1b6a831c399e269772661");
        assert_eq!((sole_order(r#"[{"orderNo":"7"},{"orderNo":7}]"#), sole_order("x"), sole_order(r#"{"orderNo":"7"}"#)), (Some(Some("7".into())), Some(None), Some(Some("7".into()))));
        assert_eq!(Door::find("/wallet-callback/db-slots/other"), None);
    }
}
