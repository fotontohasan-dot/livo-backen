//! DB Slots, DB eSports ও Panda Sports-এর ওয়ালেট কলব্যাক (services/dbGaming/{slots,esports,panda}Seamless.js), আর সব গেম
//! কলব্যাকের দরজা: ঠিকানার তালিকা, বসানো আছে কি না, সই।
//!
//! প্রতিটা কাজ একটা ট্রানজেকশন, ইউজারের সারি লক করে। মাঝপথে কিছু না মিললে সব বাতিল; প্রোভাইডার আবার পাঠায়, আর
//! provider_transactions-এর অনন্য চিহ্নে একই লেনদেন দুবার চলে না।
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

use crate::casino::reply;
use crate::db::Noted;
use crate::guard::Rule;
use crate::live::{self, Live};
use crate::dbg;
use crate::matches::to_number;
use crate::news;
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
            "db-esports/transfer" => Door::Esports("transfer"),
            "db-esports/balance" => Door::Esports("balance"),
            "db-live" => Door::Live(None),
            path => {
                if let Some(rest) = path.strip_prefix("db-slots/") {
                    return Some(Door::Slots(["balanceChange", "queryBalance", "queryOrderStatus"].into_iter().find(|a| *a == rest).unwrap_or("")));
                }
                // অচেনা ঠিকানায় এলেও ঘর দেখে কাজ চেনা যায়
                if path == "panda-sports" || path.starts_with("panda-sports/") {
                    return Some(Door::Panda(["transfer", "status", "balance"].into_iter().find(|a| path.strip_prefix("panda-sports/") == Some(*a)).unwrap_or("")));
                }
                Door::Live(live::action(path.strip_prefix("db-live/").filter(|a| !a.is_empty() && !a.contains('/'))?))
            }
        })
    }
}

/// প্রোভাইডারের ঠিকানার তালিকা (middleware/walletIpWhitelist.js)
fn allowed(id: &str, ip: IpAddr) -> bool {
    let (names, usual): ([&str; 2], &[&str]) = match id {
        "panda-sports" => (["WALLET_ALLOWED_IPS_PANDA_SPORTS", "WALLET_ALLOWED_IPS"], &["16.163.151.167", "34.150.27.205"]),
        "db-live" => (["DB_LIVE_ALLOWED_IPS", "WALLET_ALLOWED_IPS_DB_LIVE"], &["18.166.41.182", "43.198.147.84", "34.92.128.142", "34.150.113.151"]),
        "db-esports" => (["DB_ESPORTS_ALLOWED_IPS", "WALLET_ALLOWED_IPS_DB_ESPORTS"], &["18.166.217.100", "18.167.182.10", "34.80.167.252", "34.81.70.114"]),
        "db-slots" => (["DB_SLOTS_ALLOWED_IPS", "WALLET_ALLOWED_IPS_DB_SLOTS"], &["34.92.22.180", "18.167.201.126"]),
        _ => return true,
    };
    let own = names.iter().filter_map(|k| std::env::var(k).ok()).map(|v| rules(&v)).find(|r| !r.is_empty());
    // Panda-র ডিফল্ট ঠিকানা টেস্ট পরিবেশের: আসল সাইটে তালিকা না দিলে কেউ ঢোকে না
    let production = !matches!(std::env::var("NODE_ENV").unwrap_or_default().trim().to_lowercase().as_str(), "development" | "test");
    if id == "panda-sports" && production && own.is_none() {
        return false;
    }
    own.unwrap_or_else(|| rules(&usual.join(","))).iter().any(|r| r.matches(ip))
}
/// ভুল লেখা বাদ দিয়ে বাকিগুলো
pub fn rules(list: &str) -> Vec<Rule> {
    list.split(',').map(|e| js::trim(js::trim(e).trim_matches(['"', '\'', '`']))).filter(|e| !e.is_empty()).filter_map(Rule::list).flatten().collect()
}

/// কেন হলো না: প্রোভাইডারকে বলার কোড ও লেখা, বা ডাটাবেসের সমস্যা (কিছুই লেখা হয়নি)
pub enum Why<C> {
    Say(C, String),
    Lost,
}
pub type Done<T, C> = Result<T, Why<C>>;
pub fn no<T, C>(code: C, text: impl Into<String>) -> Done<T, C> {
    Err(Why::Say(code, text.into()))
}
pub trait Got<T> {
    /// ডাটাবেসের কাজ
    fn kept<C>(self) -> Done<T, C>;
    fn or_say<C>(self, code: C, text: &str) -> Done<T, C>;
}
impl<T> Got<T> for Option<T> {
    fn kept<C>(self) -> Done<T, C> {
        self.ok_or(Why::Lost)
    }
    fn or_say<C>(self, code: C, text: &str) -> Done<T, C> {
        self.ok_or_else(|| Why::Say(code, text.into()))
    }
}

/// একটা প্রোভাইডারের চাবি
struct House {
    id: &'static str,
    /// provider_transactions.provider
    name: &'static str,
    merchant: String,
    secret: String,
    md5_key: String,
    iv: String,
    currency: String,
    plain: bool,
}
impl House {
    /// বাইরের None = ডাটাবেস; ভেতরের None = বসানো নেই বা এক-ওয়ালেট নয়
    async fn open(db: &Client, id: &'static str) -> Option<Option<House>> {
        let (name, p) = match id {
            "db-slots" => ("db_slots", "DB_SLOTS"),
            "db-esports" => ("db_esports", "DB_ESPORTS"),
            _ => ("panda_sports", "PANDA_SPORTS"),
        };
        let s = Settings::load(db, p).await?;
        let Some(c) = dbg::Config::read(&s, id, "").filter(|c| c.single && c.problems().is_empty()) else { return Some(None) };
        let own = s.get(&format!("{p}_MD5_KEY"));
        Some(Some(House { id, name, md5_key: if own.is_empty() { c.secret.clone() } else { own }, iv: s.get(&format!("{p}_AES_IV")), plain: s.get(&format!("{p}_CALLBACK_RESPONSE")) == "plain", currency: c.currency, merchant: c.merchant, secret: c.secret }))
    }
    fn seal(&self, v: &Value) -> Option<Response<Body>> {
        let text = v.to_string();
        let packed = if self.id != "db-slots" || self.plain {
            None
        } else {
            cbc::Encryptor::<aes::Aes128>::new_from_slices(self.secret.as_bytes(), self.iv.as_bytes()).ok().map(|c| BASE64_STANDARD.encode(c.encrypt_padded_vec_mut::<Pkcs7>(text.as_bytes())))
        };
        match packed {
            Some(p) => reply("text/plain; charset=utf-8", p),
            None => reply("application/json; charset=utf-8", text),
        }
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

/// `k=v&...`; একই ঘর আবার এলে শেষেরটা, ভাঙা % যেমন আছে তেমন
pub fn form(text: &str) -> Map<String, Value> {
    let word = |s: &str| crate::accounts::lenient(s);
    text.split('&').filter(|p| !p.is_empty()).map(|p| p.split_once('=').unwrap_or((p, ""))).map(|(k, v)| (word(k), word(v).into())).collect()
}
/// ১৬ বা তার বেশি অঙ্কের পূর্ণ সংখ্যা উদ্ধৃতির ভেতরে: `/([:\[,]\s*)(-?\d{16,})(?=\s*[,}\]])/g`
fn big_json(text: &str) -> Option<Value> {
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
    serde_json::from_str(&out).ok()
}
/// str(v): না থাকলে বা null হলে খালি
fn text(p: &Map<String, Value>, k: &str) -> String {
    p.get(k).filter(|v| !v.is_null()).map(js::string).unwrap_or_default()
}
pub fn cut(s: &str, max: usize) -> String {
    let mut left = max;
    s.chars().take_while(|c| { let n = c.len_utf16(); let ok = n <= left; left = left.saturating_sub(n); ok }).collect()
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
/// প্রতিটা কাজের নিজস্ব কোড: (ইউজার, সই, ভেতরের ভুল)
fn slot_codes(action: &str) -> (i32, i32, i32) {
    match action {
        "queryBalance" => (10101, 10102, 10103),
        "queryOrderStatus" => (10203, 10202, 10203),
        _ => (10001, 10003, 10004),
    }
}
/// তৃতীয় মান: সতর্কবার্তার ধরন
async fn slots(db: &mut Client, h: &House, named: &str, query: &str, body: &str) -> (Value, Value, Option<&'static str>) {
    let mut action = named.to_string();
    let mut p = Map::new();
    let out = async {
        let sign_code = slot_codes(&action).1;
        let q = form(query);
        let (agent, at, sign) = (text(&q, "agent"), text(&q, "timestamp"), text(&q, "sign"));
        (agent == h.merchant).then_some(()).or_say(sign_code, "merchant mismatch")?;
        let core = if sign.len() == 40 && sign.is_ascii() { format!("{}{}{}", &sign[2..11], &sign[13..21], &sign[23..38]) } else { String::new() };
        same(&digest(&format!("{agent}{at}{}", h.secret)), &core).then_some(()).or_say(sign_code, "sign error")?;
        fresh(&at).then_some(()).or_say(sign_code, "stale timestamp")?;
        let plain = (|| {
            let c = cbc::Decryptor::<aes::Aes128>::new_from_slices(h.secret.as_bytes(), h.iv.as_bytes()).ok()?;
            c.decrypt_padded_vec_mut::<Pkcs7>(&BASE64_STANDARD.decode(js::trim(body)).ok()?).ok()
        })()
        .or_say(sign_code, "body could not be decrypted")?;
        p = match big_json(&String::from_utf8_lossy(&plain)).or_say(sign_code, "body is not JSON")? {
            Value::Object(m) => m,
            _ => Map::new(),
        };
        // ভুল ঠিকানায় এলেও ঘর দেখে আসল কাজ
        let has = |k: &str| p.get(k).is_some_and(|v| !v.is_null() && v != "");
        if let Some(real) = if has("tradeAmount") && has("tradeType") { Some("balanceChange") } else if has("tradeId") { Some("queryOrderStatus") } else if has("memberId") { Some("queryBalance") } else { None } {
            action = real.into();
        }
        slot(db, h, &action, &p).await
    }
    .await;
    let (_, sign, inner) = slot_codes(&action);
    let (v, alert) = match out {
        Ok(v) => (v, None),
        Err(Why::Say(code, text)) => (json!({ "code": code, "msg": text }), if code == sign { Some("callback_sign") } else if code == inner { Some("callback_error") } else { None }),
        Err(Why::Lost) => (json!({ "code": inner, "msg": "internal error" }), Some("callback_error")),
    };
    (v, json!({ "action": action, "tradeId": p.get("tradeId"), "tradeType": p.get("tradeType"), "amount": p.get("tradeAmount") }), alert)
}
async fn slot(db: &mut Client, h: &House, action: &str, p: &Map<String, Value>) -> Done<Value, i32> {
    let (stranger, _, _) = slot_codes(action);
    let member = || text(p, "memberId");
    match action {
        "queryBalance" => {
            (!member().is_empty()).then_some(()).or_say(stranger, "memberId required")?;
            let u = player(db, h, &member()).await.kept()?.or_say(stranger, "player does not exist")?;
            Ok(json!({ "code": 1000, "msg": "操作成功", "data": { "balance": js::num(cents(u.coins)) } }))
        }
        "queryOrderStatus" => {
            let id = js::trim(&text(p, "tradeId")).to_string();
            let row = first(
                db,
                "SELECT t.raw_payload, a.login_name FROM provider_transactions t LEFT JOIN dbg_accounts a ON a.user_id = t.user_id AND a.provider = $3 WHERE t.provider = $1 AND t.provider_tx_id = $2",
                &[&h.name, &format!("sl:{id}"), &h.id],
            )
            .await
            .kept()?;
            if row.is_null() {
                return no(10201, "交易订单不存在");
            }
            let raw = &row["raw_payload"];
            let kind = Some(&raw["tradeType"]).filter(|t| js::truthy(t)).or_else(|| p.get("tradeType")).map_or(f64::NAN, |t| js::number(&js::string(t)));
            Ok(json!({ "code": 1000, "msg": "操作成功", "data": { "status": 1, "memberId": row["login_name"], "tradeAmount": raw.get("amountCents").cloned().unwrap_or(json!(0)), "tradeId": id, "tradeType": js::num(kind) } }))
        }
        _ => change(db, h, p).await,
    }
}
async fn change(db: &mut Client, h: &House, p: &Map<String, Value>) -> Done<Value, i32> {
    const BAD: i32 = 10004;
    let id = js::trim(&text(p, "tradeId")).to_string();
    let kind = to_number(p.get("tradeType")).unwrap_or(f64::NAN);
    let amount = to_number(p.get("tradeAmount")).unwrap_or(f64::NAN);
    (!id.is_empty() && [1.0, 2.0, 3.0, 4.0].contains(&kind)).then_some(()).or_say(BAD, "parameter error")?;
    (amount.fract() == 0.0 && amount >= 0.0).then_some(()).or_say(BAD, "tradeAmount must be a whole number ≥ 0")?;
    let currency = or_null(p, "currency");
    (currency.is_null() || js::string(&currency).to_uppercase() == h.currency).then_some(()).or_say(BAD, "currency mismatch")?;
    let name = text(p, "memberId");
    (!name.is_empty()).then_some(()).or_say(10001, "memberId required")?;
    let u = player(db, h, &name).await.kept()?.or_say(10001, "player does not exist")?;
    let reply = |code: Value, balance: f64| json!({ "code": code, "msg": "操作成功", "data": { "tradeType": js::num(kind), "tradeAmount": js::num(amount), "balance": js::num(cents(balance)) } });
    let key = format!("sl:{id}");
    let mut b = Book::open(db, h.name, u.id).await.kept()?;
    let seen = b.find(&key).await.kept()?;
    if seen.is_object() {
        let code = seen["raw_payload"].get("code").filter(|c| js::truthy(c)).cloned().unwrap_or(json!(1000));
        return Ok(reply(code, b.balance));
    }
    let bet = or_null(p, "betId");
    let round = (!bet.is_null()).then(|| cut(&js::string(&bet), 200));
    let game = or_null(p, "gameId");
    let game = if game.is_null() { "slots".to_string() } else { js::string(&game) };
    if kind == 3.0 {
        let of = js::trim(&text(p, "refTradeId")).to_string();
        let original = if of.is_empty() { Value::Null } else { b.find(&format!("sl:{of}")).await.kept()? };
        let (mut back, mut short) = (0.0, 0.0);
        if original.is_object() {
            let was: f64 = original["amount"].as_str().and_then(|a| a.parse().ok()).kept()?;
            if original["status"] != "cancelled" && was > 0.0 {
                match original["raw_payload"]["dir"].as_str() {
                    Some("debit") => {
                        back = was;
                        b.ledger(back, "casino_rollback", "DB Slots বাজি বাতিল ফেরত").await.kept()?;
                    }
                    Some("credit") => {
                        // যতটুকু আছে ততটুকুই ফেরে; ব্যালেন্স শূন্যের নিচে নামে না, ঘাটতি মালিককে জানানো হয়
                        back = was.min(b.balance);
                        short = money::money_round2(was - back);
                        if back != 0.0 {
                            b.ledger(-back, "casino_adjust", "DB Slots জয় বাতিল").await.kept()?;
                        }
                    }
                    _ => {}
                }
                b.mark(&format!("sl:{of}"), "cancelled").await.kept()?;
            }
        } else if !of.is_empty() {
            b.write(Row { id: &format!("sl-void:{of}"), round: round.as_deref(), game: Some(&game), kind: "void_marker", amount: 0.0, raw: json!({ "refTradeId": of, "cancelTradeId": id }) }).await.kept()?;
        }
        let shown = if of.is_empty() { Value::Null } else { of.clone().into() };
        b.write(Row { id: &key, round: round.as_deref(), game: Some(&game), kind: "cancel", amount: back, raw: json!({ "tradeId": id, "tradeType": 3, "refTradeId": shown, "dir": "cancel", "code": 1000 }) }).await.kept()?;
        let left = b.balance;
        b.done().await.kept()?;
        if short > 0.0 {
            news::mismatch(&format!("slots:{of}"), "db-slots", json!({ "reason": "cancel shortfall", "tradeId": of, "userId": u.id, "shortfall": js::num(short) }));
        }
        return Ok(reply(json!(1000), left));
    }
    // আগেই বাতিল হওয়া বাজি দেরিতে এসেছে
    b.find(&format!("sl-void:{id}")).await.kept()?.is_null().then_some(()).or_say(BAD, "trade already cancelled")?;
    let taka = amount / 100.0;
    let dir = if kind == 1.0 { "debit" } else { "credit" };
    if dir == "debit" {
        (!u.blocked).then_some(()).or_say(10001, "player account abnormal")?;
        (taka <= b.balance).then_some(()).or_say(10002, "余额不足")?;
    }
    let (kept, label) = if kind == 1.0 { ("casino_bet", "বাজি") } else if kind == 2.0 { ("game_play", "জয়") } else { ("casino_reward", "অ্যাক্টিভিটি") };
    if taka > 0.0 {
        b.ledger(if dir == "debit" { -taka } else { taka }, kept, &format!("DB Slots {label}")).await.kept()?;
    }
    b.write(Row { id: &key, round: round.as_deref(), game: Some(&game), kind: dir, amount: taka, raw: json!({ "tradeId": id, "tradeType": js::num(kind), "betId": bet, "dir": dir, "amountCents": js::num(amount), "code": 1000 }) }).await.kept()?;
    let left = b.balance;
    b.done().await.kept()?;
    Ok(reply(json!(1000), left))
}

// ==================== DB eSports ====================

async fn esports(db: &mut Client, h: &House, action: &str, query: &str, body: &str) -> (Value, Value, Option<&'static str>) {
    let mut p = Map::new();
    let mut action = action;
    let out = async {
        // ঠিকানায় একই ঘর আবার এলে প্রথমটা
        for (k, v) in query.split('&').map(form).flatten() {
            p.entry(k).or_insert(v);
        }
        let body = js::trim(body);
        if body.starts_with('{') {
            for (k, v) in big_json(body).as_ref().and_then(Value::as_object).or_say(400, "body is not JSON")? {
                let v = if v.is_null() { String::new() } else if v.is_object() || v.is_array() { v.to_string() } else { js::string(v) };
                p.insert(k.clone(), v.into());
            }
        } else {
            p.extend(form(body));
        }
        let get = |k: &str| p.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        // ব্যালেন্সের প্রশ্ন টাকার ঠিকানায় এলে: কোনো টাকা নড়ে না
        if action == "transfer" && ["merOrderId", "type", "amount"].iter().all(|k| get(k).is_empty()) {
            action = "balance";
        }
        let mut all: Vec<(&str, &str)> = p.iter().filter(|(k, _)| *k != "sign" && *k != "key").map(|(k, v)| (k.as_str(), v.as_str().unwrap_or(""))).filter(|(_, v)| !v.is_empty()).collect();
        all.push(("key", &h.secret));
        all.sort_unstable();
        let base = all.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("&");
        let (sign, user, merchant) = (get("sign"), get("username"), get("merchant"));
        (!sign.is_empty()).then_some(()).or_say(101, "missing sign")?;
        same(&digest(&base), &sign).then_some(()).or_say(101, "wrong signature")?;
        (!p.contains_key("time") || fresh(&get("time"))).then_some(()).or_say(101, "stale timestamp")?;
        (merchant.is_empty() || merchant == h.merchant).then_some(()).or_say(403, "illegal merchant")?;
        (!user.is_empty()).then_some(()).or_say(400, "illegal username")?;
        if action == "balance" {
            let u = player(db, h, &user).await.kept()?.or_say(601, "username not exist")?;
            return Ok(json!({ "status": "true", "data": js::num(money::money_floor2(u.coins)), "message": "success" }));
        }
        esport(db, h, &p).await
    }
    .await;
    let (v, alert) = match out {
        Ok(v) => (v, None),
        Err(why) => {
            let (code, text, retry) = match why {
                Why::Say(c, t) => (c, t, 0),
                Why::Lost => (500, "failed".to_string(), 1),
            };
            // ব্যালেন্সের উত্তরে কোড থাকে না
            let alert = if action == "balance" { None } else if code == 101 { Some("callback_sign") } else if matches!(code, 500 | 403) { Some("callback_error") } else { None };
            (if action == "balance" { json!({ "status": "false", "data": 0, "message": text }) } else { json!({ "status": "false", "code": code, "message": text, "retry": retry, "account_balance": 0 }) }, alert)
        }
    };
    (v, json!({ "action": action, "merOrderId": p.get("merOrderId"), "type": p.get("type"), "amount": p.get("amount") }), alert)
}
async fn esport(db: &mut Client, h: &House, p: &Map<String, Value>) -> Done<Value, i32> {
    let get = |k: &str| p.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let (order, kind, given) = (js::trim(&get("merOrderId")).to_string(), get("type"), js::trim(&get("amount")).to_string());
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    ((12..=32).contains(&order.len()) && digits(&order)).then_some(()).or_say(400, "illegal merOrderId")?;
    let of = |k: &str, usual: &str| dbg::csv(&std::env::var(k).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| usual.into())).contains(&kind);
    let dir = if of("DB_ESPORTS_SW_DEBIT_TYPES", "1,3,8") { "debit" } else if of("DB_ESPORTS_SW_CREDIT_TYPES", "2,9") { "credit" } else { return no(400, "illegal type") };
    matches!(get("currency_code").as_str(), "" | "44").then_some(()).or_say(400, "unsupported currency")?;
    let (whole, part) = given.split_once('.').map_or((given.as_str(), None), |(a, b)| (a, Some(b)));
    let amount = given.parse::<f64>().ok().filter(|a| digits(whole) && part.is_none_or(|p| digits(p) && p.len() <= 3) && *a >= 0.001 && a.is_finite()).or_say(400, "illegal amount")?;
    // কাটার সময় উপরে, যোগের সময় নিচে
    let taka = if dir == "debit" { money::money_ceil2(amount) } else { money::money_floor2(amount) };
    let u = player(db, h, &get("username")).await.kept()?.or_say(601, "username not exist")?;
    let key = format!("es:{order}");
    let mut b = Book::open(db, h.name, u.id).await.kept()?;
    let seen = b.find(&key).await.kept()?;
    if seen.is_object() {
        return seen["raw_payload"].get("response").filter(|r| js::truthy(r)).cloned().or_say(409, "merOrderId duplicate");
    }
    if dir == "debit" {
        (kind != "1" || !u.blocked).then_some(()).or_say(403, "login prohibited")?;
        (taka <= b.balance).then_some(()).or_say(600, "insufficient balance")?;
    }
    let (kept, label) = match kind.as_str() {
        "1" => ("casino_bet", "বাজি"),
        "2" => ("game_play", "জয়"),
        "3" => ("casino_adjust", "সেটেলমেন্ট রোলব্যাক"),
        "8" => ("casino_adjust", "অন্যান্য কাটা"),
        "9" => ("casino_reward", "অন্যান্য জমা"),
        _ if dir == "debit" => ("casino_adjust", "কাটা"),
        _ => ("casino_reward", "জমা"),
    };
    b.ledger(if dir == "debit" { -taka } else { taka }, kept, &format!("DB eSports {label}")).await.kept()?;
    let v = json!({ "status": "true", "code": 0, "message": "", "retry": 0, "account_balance": js::num(b.balance) });
    b.write(Row { id: &key, round: None, game: Some("esports"), kind: dir, amount: taka, raw: json!({ "merOrderId": order, "type": kind, "amount": given, "dir": dir, "bdt": js::num(taka), "response": v }) }).await.kept()?;
    b.done().await.kept()?;
    Ok(v)
}

// ==================== Panda Sports ====================

/// orderStr-এর একমাত্র বাজির নম্বর; একাধিক হলে নেই
fn sole_order(text: &str) -> Option<String> {
    let v = serde_json::from_str::<Value>(text).ok()?;
    let list = if let Value::Array(a) = v { a } else { vec![v] };
    let mut ids: Vec<String> = Vec::new();
    for id in list.iter().filter_map(|o| o.get("orderNo")).filter(|v| js::truthy(v)).map(js::string) {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    (ids.len() == 1).then(|| cut(&ids[0], 100))
}
fn time() -> String {
    format!("{}", now_ms())
}
async fn panda(db: &mut Client, h: &House, named: &str, body: &str, ip: IpAddr) -> (Value, Value, Option<&'static str>) {
    let p = form(body);
    let get = |k: &str| p.get(k).and_then(Value::as_str).unwrap_or("");
    let action = match named {
        "" if !get("transferType").is_empty() => "transfer",
        "" if !get("transferId").is_empty() && !get("status").is_empty() => "status",
        "" if !get("userName").is_empty() => "balance",
        a => a,
    };
    let out = match action {
        "transfer" => pandas(db, h, &p).await,
        "status" => trade(db, h, &p, ip).await,
        "balance" => async {
            merchant(h, &p)?;
            let (user, at) = (get("userName"), get("timestamp"));
            (!user.is_empty() && !at.is_empty() && !get("signature").is_empty()).then_some(()).or_say("1001", "parm illegal")?;
            same(&signed(h, &[&h.merchant, user, at]), get("signature")).then_some(()).or_say("1003", "sign fail")?;
            fresh(at).then_some(()).or_say("1003", "stale timestamp")?;
            let u = player(db, h, user).await.kept()?.or_say("2002", "no player")?;
            Ok(json!({ "code": "0000", "msg": "success", "data": format!("{:.2}", money::money_round2(u.coins)), "serverTime": time(), "status": true }))
        }
        .await,
        // কোন কাজ তা চেনা যায়নি
        _ => return (json!({ "code": "1001", "msg": "parm illegal", "data": null }), json!({ "action": "" }), None),
    };
    let (v, alert) = match out {
        Ok(v) => (v, None),
        Err(why) => {
            let (code, msg) = match why {
                Why::Say(c, t) => (c, t),
                Why::Lost => ("9001", "system error".into()),
            };
            let v = match action {
                "balance" => json!({ "code": code, "msg": msg, "data": null, "serverTime": time(), "status": false }),
                "status" => json!({ "code": code, "msg": msg, "serverTime": time() }),
                _ => json!({ "code": code, "msg": msg, "data": null }),
            };
            (v, if code == "1003" { Some("callback_sign") } else if matches!(code, "9001" | "2001") { Some("callback_error") } else { None })
        }
    };
    (v, json!({ "action": action, "transferId": p.get("transferId"), "transferType": p.get("transferType"), "bizType": p.get("bizType"), "amount": p.get("amount"), "status": p.get("status").filter(|_| action == "status") }), alert)
}
fn signed(h: &House, fields: &[&str]) -> String {
    digest(&format!("{}&{}", digest(&fields.join("&")), h.md5_key))
}
fn merchant(h: &House, p: &Map<String, Value>) -> Done<(), &'static str> {
    let m = p.get("merchantCode").and_then(Value::as_str).unwrap_or("");
    (!m.is_empty()).then_some(()).or_say("1001", "merchantCode is required")?;
    (m == h.merchant).then_some(()).or_say("2001", "no merchant")
}
fn transfer_id(p: &Map<String, Value>, odd: &str) -> Done<String, &'static str> {
    let id = js::trim(p.get("transferId").and_then(Value::as_str).unwrap_or("")).to_string();
    (!id.is_empty()).then_some(()).or_say("9003", "ID can't null")?;
    (id.len() <= 19 && id.bytes().all(|b| b.is_ascii_digit())).then_some(()).or_say("1001", odd)?;
    Ok(id)
}
/// একই লেনদেনের /transfer আর /status একসাথে চলে না
const LOCK: &str = "SELECT pg_advisory_xact_lock(hashtext('panda-transfer:' || $1::text))";

/// প্রোভাইডার জানায় লেনদেনটা তার কাছে সফল (1) না ব্যর্থ (0); ব্যর্থ হলে টাকা ফেরে
async fn trade(db: &mut Client, h: &House, p: &Map<String, Value>, ip: IpAddr) -> Done<Value, &'static str> {
    merchant(h, p)?;
    let id = transfer_id(p, "transferId must be digits")?;
    let status = p.get("status").and_then(Value::as_str).unwrap_or("");
    matches!(status, "0" | "1").then_some(()).or_say("1001", "status must be 0 or 1")?;
    let ok = json!({ "msg": "success", "code": "0000", "serverTime": time() });
    let key = format!("pt:{id}");
    let seen = {
        let tx = db.transaction().await.noted().kept()?;
        tx.execute(LOCK, &[&id]).await.noted().kept()?;
        let seen = first(&tx, "SELECT user_id, status, raw_payload, EXTRACT(EPOCH FROM (NOW() - created_at))::float8 / 3600 AS hours FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2", &[&h.name, &key]).await.kept()?;
        if seen.is_null() && status == "0" {
            // আমাদের কাছে আসার আগেই ব্যর্থ: মনে রাখা, দেরিতে এলে যেন না বসে
            tx.execute("INSERT INTO panda_wallet_closed (transfer_id, status) VALUES ($1, $2) ON CONFLICT (transfer_id) DO NOTHING", &[&id, &status]).await.noted().kept()?;
        }
        tx.commit().await.noted().kept()?;
        seen
    };
    if seen.is_null() {
        if status == "1" {
            // তারা বলে সফল, আমরা কখনো পাইনি: মানুষকে দেখতে হয়
            news::mismatch(&format!("panda:{id}"), h.id, json!({ "reason": "status=1 for a transfer we never saw", "transferId": id }));
            return no("6004", "transact no. unexist");
        }
        return Ok(ok);
    }
    let user = seen["user_id"].as_i64().kept()? as i32;
    let back = status == "0";
    if back && seen["status"] == "reversed" {
        return Ok(ok);
    }
    if back && seen["status"] != "completed" {
        news::mismatch(&format!("panda-state:{id}"), h.id, json!({ "reason": format!("status=0 for transfer in non-reversible state {}", seen["status"].as_str().unwrap_or("")), "transferId": id, "userId": user }));
        return no("6004", "transfer not in a reversible state");
    }
    let hours = seen["hours"].as_f64().unwrap_or(0.0);
    if back && hours > 72.0 {
        news::mismatch(&format!("panda-late:{id}"), h.id, json!({ "reason": "late status=0 reversal (>72h)", "transferId": id, "userId": user, "ageHours": js::num(hours.round()) }));
    }
    let raw = &seen["raw_payload"];
    let (dir, taka) = (raw["dir"].as_str().unwrap_or("").to_string(), raw["bdt"].as_f64().unwrap_or(0.0));
    let mark = format!("pt-status:{id}");
    let (mut moved, mut short) = (0.0, 0.0);
    {
        let mut b = Book::open(db, h.name, user).await.kept()?;
        if !b.find(&mark).await.kept()?.is_null() {
            return Ok(ok);
        }
        if back {
            if dir == "debit" {
                moved = taka;
                if moved > 0.0 {
                    b.ledger(moved, "casino_rollback", "Panda Sports ব্যর্থ লেনদেন ফেরত").await.kept()?;
                }
            } else if dir == "credit" {
                moved = taka.min(b.balance);
                short = money::money_round2(taka - moved);
                if moved != 0.0 {
                    b.ledger(-moved, "casino_adjust", "Panda Sports ব্যর্থ লেনদেন বাতিল").await.kept()?;
                }
            }
            b.mark(&key, "reversed").await.kept()?;
        }
        let raw = json!({ "transferId": id, "status": status, "msg": or_null(p, "msg"), "reversed": js::num(moved), "shortfall": js::num(short), "ip": ip.to_string() });
        b.write(Row { id: &mark, round: None, game: Some("sports"), kind: if back { "status_fail" } else { "status_ok" }, amount: moved, raw }).await.kept()?;
        if back {
            b.mark(&mark, "reversed").await.kept()?;
        }
        b.done().await.kept()?;
    }
    if back {
        if short > 0.0 {
            news::mismatch(&format!("panda:{id}"), h.id, json!({ "reason": "credit reversal shortfall", "transferId": id, "userId": user, "shortfall": js::num(short) }));
        }
        news::mismatch(&format!("panda-rev:{id}"), h.id, json!({ "reason": "status=0 reversal applied", "transferId": id, "userId": user, "reversed": js::num(moved), "shortfall": js::num(short), "ip": ip.to_string() }));
        let said = format!("transferId={id} userId={user} dir={dir} reversed={} shortfall={}", js::num_str(moved), js::num_str(short));
        crate::panel::log(db, None, "SYSTEM", "PANDA_STATUS_REVERSAL", &said, Some(&ip.to_string()), false).await;
    }
    Ok(ok)
}
async fn pandas(db: &mut Client, h: &House, p: &Map<String, Value>) -> Done<Value, &'static str> {
    let get = |k: &str| p.get(k).and_then(Value::as_str).unwrap_or("");
    merchant(h, p)?;
    let id = transfer_id(p, "transferId must be ≤ 19 digits")?;
    let (user, biz, side, at, given) = (get("userName"), get("bizType"), get("transferType"), get("timestamp"), get("amount"));
    let sign = if get("signature").is_empty() { get("siganature") } else { get("signature") };
    (![user, biz, side, at, sign].iter().any(|v| v.is_empty())).then_some(()).or_say("1001", "parm illegal")?;
    same(&signed(h, &[user, biz, &h.merchant, &id, given, side, at]), sign).then_some(()).or_say("1003", "sign fail")?;
    fresh(at).then_some(()).or_say("1003", "stale timestamp")?;
    let dir = match side {
        "1" => "credit",
        "2" => "debit",
        _ => return no("6002", "transferType must be 1 or 2"),
    };
    let trimmed = js::trim(given);
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (whole, part) = trimmed.split_once('.').map_or((trimmed, None), |(a, b)| (a, Some(b)));
    let amount = trimmed.parse::<f64>().ok().filter(|a| digits(whole) && part.is_none_or(digits) && a.is_finite() && *a > 0.0).or_say("6001", "invalid amount")?;
    let taka = if dir == "debit" { money::money_ceil2(amount) } else { money::money_floor2(amount) };
    let u = player(db, h, user).await.kept()?.or_say("2002", "no player")?;
    let (kept, label) = match (dir, biz) {
        ("debit", "1") => ("casino_bet", "বাজি".to_string()),
        ("debit", "5") => ("casino_adjust", "সেটেলমেন্ট রোলব্যাক".into()),
        ("credit", "2") => ("game_play", "জয়".into()),
        ("credit", "3") => ("casino_rollback", "বাজি বাতিল ফেরত".into()),
        ("debit", b) => ("casino_adjust", format!("সমন্বয় (bizType {b})")),
        (_, b) => ("casino_reward", format!("জমা (bizType {b})")),
    };
    let order = get("orderStr");
    let round = Some(get("ticketId").to_string()).filter(|t| !t.is_empty()).or_else(|| sole_order(order));
    let key = format!("pt:{id}");
    let mut b = Book::open(db, h.name, u.id).await.kept()?;
    b.tx.execute(LOCK, &[&id]).await.noted().kept()?;
    let seen = b.find(&key).await.kept()?;
    if seen.is_object() {
        return seen["raw_payload"].get("response").filter(|r| js::truthy(r)).cloned().or_say("6002", "duplicate transferId");
    }
    // প্রোভাইডার আগেই এটাকে ব্যর্থ বলে দিয়েছে
    b.tx.query_opt("SELECT 1 FROM panda_wallet_closed WHERE transfer_id = $1", &[&id]).await.noted().kept()?.is_none().then_some(()).or_say("6002", "transfer already closed")?;
    if dir == "debit" {
        (biz != "1" || !u.blocked).then_some(()).or_say("2004", "player restricted")?;
        (taka <= b.balance).then_some(()).or_say("3001", "player lack fund")?;
    }
    if taka > 0.0 {
        b.ledger(if dir == "debit" { -taka } else { taka }, kept, &format!("Panda Sports {label}")).await.kept()?;
    }
    let v = json!({ "code": "0000", "msg": if dir == "debit" { "deduct success" } else { "add success" }, "data": { "balance": js::num(money::money_round2(b.balance)) } });
    let shown = if order.is_empty() { Value::Null } else { cut(order, 4000).into() };
    let raw = json!({ "transferId": id, "bizType": biz, "transferType": side, "amount": given, "dir": dir, "bdt": js::num(taka), "secondSettleFlag": or_null(p, "secondSettleFlag"), "ticketId": or_null(p, "ticketId"), "orderStr": shown, "response": v });
    b.write(Row { id: &key, round: round.as_deref(), game: Some("sports"), kind: dir, amount: taka, raw }).await.kept()?;
    b.done().await.kept()?;
    Ok(v)
}

fn note(id: &str, v: &Value, mut log: Value, started: Instant, ip: IpAddr) {
    log["svc"] = id.into();
    log["code"] = v.get("code").cloned().unwrap_or_default();
    log["ms"] = (started.elapsed().as_millis() as u64).into();
    log["ip"] = ip.to_string().into();
    if let Some(m) = ["msg", "message"].iter().find_map(|k| v[*k].as_str()).filter(|m| !matches!(*m, "" | "Success" | "success" | "操作成功")) {
        log["message"] = m.into();
    }
    println!("{log}");
}
fn with(r: Option<Response<Body>>, status: u16) -> Response<Body> {
    let mut r = r.unwrap_or_else(crate::reads::broken);
    if let Ok(s) = hyper::StatusCode::from_u16(status) {
        *r.status_mut() = s;
    }
    r
}
fn nothing(status: u16) -> Response<Body> {
    with(Response::builder().header("content-length", 0).body(crate::full("")).ok(), status)
}

impl Door {
    fn id(self) -> &'static str {
        match self {
            Door::Scorpio => "plexaris",
            Door::Slots(_) => "db-slots",
            Door::Esports(_) => "db-esports",
            Door::Panda(_) => "panda-sports",
            Door::Live(_) => "db-live",
        }
    }
    /// বডি এর চেয়ে বড় হলে পড়া হয় না
    pub fn most(self) -> usize {
        if self == Door::Scorpio { 64 * 1024 } else { 1024 * 1024 }
    }
}
impl Reads {
    /// body: None = পড়া যায়নি বা বেশি বড়
    pub async fn casino(&self, door: Door, req: &Parts, body: Option<&[u8]>, ip: IpAddr) -> Response<Body> {
        let (id, started) = (door.id(), Instant::now());
        let path = req.uri.path();
        if !allowed(id, ip) {
            eprintln!("{}", json!({ "svc": "wallet-ip-whitelist", "blocked": true, "provider": id, "ip": ip.to_string(), "path": path }));
            news::game("callback_ip_blocked", id, json!({ "ip": ip.to_string(), "path": path }));
            // কারণ বলা হয় না
            return if std::env::var("WALLET_IP_DENY_STATUS").is_ok_and(|v| v.trim() == "404") { nothing(404) } else { with(reply("application/json; charset=utf-8", json!({ "success": false, "error": "FORBIDDEN" }).to_string()), 403) };
        }
        let json = |v: &Value| with(reply("application/json; charset=utf-8", v.to_string()), 200);
        let mut db = self.money.get().await;
        let (v, log, alert) = match door {
            Door::Scorpio => return self.scorpio(db, req, body, ip).await.unwrap_or_else(|closed| if closed { nothing(404) } else { json(&json!({ "statusCode": "ERR_UNKNOWN" })) }),
            Door::Live(named) => {
                let Some(db) = db.as_mut() else { return json(&json!({ "code": 99999, "message": "system error" })) };
                let Some(s) = Settings::load(db, "").await else { return json(&json!({ "code": 99999, "message": "system error" })) };
                let Some(c) = Live::read(&s) else { return nothing(404) };
                let Some(body) = body else {
                    eprintln!("{}", json!({ "svc": "db-live-callback", "code": 90000, "ip": ip.to_string(), "message": "request body could not be read" }));
                    return json(&json!({ "code": 90000, "message": "request body could not be read" }));
                };
                // বাড়তি তালিকা; লেখা হুবহু মিলতে হয়
                let more = std::env::var("DB_LIVE_CALLBACK_IPS").ok().filter(|_| s.raw("DB_LIVE_CALLBACK_IPS").is_none()).or_else(|| s.raw("DB_LIVE_CALLBACK_IPS")).unwrap_or_default();
                let more = dbg::csv(&more);
                if more.is_empty() || more.contains(&ip.to_string()) {
                    live::answer(db, &self.jobs, &c, named, &opened(body, req)).await
                } else {
                    (json!({ "code": 90007, "message": "access denied" }), json!({ "action": named }), Some("callback_error"))
                }
            }
            _ => {
                let house = match db.as_mut() {
                    Some(db) => House::open(db, id).await,
                    None => None,
                };
                let (h, db) = match (house, db.as_mut()) {
                    (Some(Some(h)), Some(db)) => (h, db),
                    (Some(None), _) => return nothing(404),
                    _ => {
                        return json(&match door {
                            Door::Slots(a) => json!({ "code": slot_codes(a).2, "msg": "internal error" }),
                            Door::Esports(_) => json!({ "status": "false", "code": 500, "message": "failed", "retry": 1, "account_balance": 0 }),
                            _ => json!({ "code": "9001", "msg": "system error", "data": null }),
                        });
                    }
                };
                let query = req.uri.query().unwrap_or("");
                let body = body.map(String::from_utf8_lossy);
                let (v, log, alert) = match (door, &body) {
                    (Door::Slots(_), None) => return h.seal(&json!({ "code": 1002, "msg": "参数解析异常" })).unwrap_or_else(crate::reads::broken),
                    (Door::Esports(_), None) => return json(&json!({ "status": "false", "code": 400, "message": "data error", "retry": 0, "account_balance": 0 })),
                    (_, None) => return json(&json!({ "code": "1001", "msg": "parm illegal", "data": null })),
                    (Door::Slots(""), Some(_)) => (json!({ "code": 1002, "msg": "unknown callback path" }), json!({ "path": path }), None),
                    (Door::Slots(a), Some(b)) => slots(db, &h, a, query, b).await,
                    (Door::Esports(a), Some(b)) => esports(db, &h, a, query, b).await,
                    (Door::Panda(a), Some(b)) => panda(db, &h, a, b, ip).await,
                    _ => return nothing(404),
                };
                note(id, &v, log.clone(), started, ip);
                if let Some(kind) = alert {
                    tell(kind, id, &v, &log, ip);
                }
                return h.seal(&v).unwrap_or_else(crate::reads::broken);
            }
        };
        note(id, &v, log.clone(), started, ip);
        if let Some(kind) = alert {
            tell(kind, id, &v, &log, ip);
        }
        json(&v)
    }
}
/// টাকা কম বা ইউজার নেই: স্বাভাবিক, জানানো হয় না। সই বা সার্ভারের সমস্যা হলে মালিককে (services/gameAlerts.js callbackResult)
fn tell(kind: &'static str, id: &str, v: &Value, log: &Value, ip: IpAddr) {
    let said = ["msg", "message"].iter().find_map(|k| v[*k].as_str());
    news::game(kind, id, json!({ "action": log["action"], "code": v["code"], "ip": ip.to_string(), "message": said }));
}
/// DB-র সার্ভার যে হেডারই দিক, বডি UTF-8 JSON; সংকুচিত হলে খোলা
fn opened(body: &[u8], req: &Parts) -> String {
    use std::io::Read;
    const MOST: u64 = 1024 * 1024;
    let kind = req.headers.get("content-encoding").and_then(|v| v.to_str().ok()).unwrap_or("").trim().to_ascii_lowercase();
    let all = |r: &mut dyn Read| {
        let mut out = Vec::new();
        r.take(MOST).read_to_end(&mut out).ok().map(|_| out)
    };
    let plain = match kind.as_str() {
        "gzip" | "x-gzip" => all(&mut flate2::read::GzDecoder::new(body)),
        "deflate" => all(&mut flate2::read::ZlibDecoder::new(body)).or_else(|| all(&mut flate2::read::DeflateDecoder::new(body))),
        "br" => all(&mut brotli::Decompressor::new(body, 4096)),
        _ => None,
    };
    String::from_utf8_lossy(plain.as_deref().unwrap_or(body)).trim_start_matches('\u{feff}').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts() {
        assert_eq!(Value::Object(form("a=1+2&b=%E0%A6%95&c&a=3")), json!({ "a": "3", "b": "ক", "c": "" }));
        assert_eq!((rules("1.2.3.4, x ,\"5.6.7.0/24\"").len(), rules("").len()), (2, 0));
        let v = big_json(r#"{"id": 12345678901234567890 ,"n":-1234567890123456,"s":"x","short":123456789012345,"d":1234567890123456.5}"#).unwrap();
        assert_eq!((v["id"].as_str(), v["n"].as_str(), v["short"].as_i64(), v["d"].is_number()), (Some("12345678901234567890"), Some("-1234567890123456"), Some(123456789012345), true));
        assert_eq!(cents(100.1), 10010.0);
        assert_eq!(digest("a"), "0cc175b9c0f1b6a831c399e269772661");
        assert_eq!((sole_order(r#"[{"orderNo":"7"},{"orderNo":7}]"#), sole_order("x"), sole_order(r#"{"orderNo":"7"}"#)), (Some("7".into()), None, Some("7".into())));
        assert_eq!([Door::find("/wallet-callback/db-slots/other"), Door::find("/wallet-callback/panda-sports"), Door::find("/wallet-callback/db-live/a/b")], [Some(Door::Slots("")), Some(Door::Panda("")), None]);
    }
}
