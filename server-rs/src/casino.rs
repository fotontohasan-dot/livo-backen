//! ক্যাসিনোর ওয়ালেট কলব্যাক: Scorpio (services/scorpio/wallet.js, signature.js)। বাজি, জয় ও বাতিলের টাকা এখানেই নড়ে।
//!
//! প্রতিটা অনুরোধ একটা ট্রানজেকশন, ইউজারের সারি লক করে; provider_transactions-এর অনন্য চিহ্নে একই লেনদেন দুবার চলে না।
//! None = ডাটাবেসের সমস্যা, উত্তর ERR_UNKNOWN; আবার পাঠালে চিহ্ন থাকলে শুধু আগের উত্তরটাই যায়।
use base64::prelude::{Engine, BASE64_STANDARD};
use hmac::{Hmac, KeyInit, Mac};
use hyper::http::request::Parts;
use hyper::Response;
use livo_core::{js, money};
use serde_json::{json, Map, Value};
use sha2::Sha512;
use std::net::IpAddr;
use std::time::Instant;
use tokio_postgres::{Client, Transaction};

use crate::db::Noted;
use crate::guard::Rule;
use crate::matches::to_number;
use crate::pg::first;
use crate::reads::{weak_etag, Reads};
use crate::settings::Settings;
use crate::{full, Body};

const OK: &str = "OK";
const AUTH: &str = "ERR_NOT_AUTHENTICATED";
const UNKNOWN: &str = "ERR_UNKNOWN";
const ROLLED_BACK: &str = "ERR_TRANSACTION_ROLLED_BACK";
const NOT_EXIST: &str = "ERR_TRANSACTION_DOES_NOT_EXIST";
const PROVIDER: &str = "scorpio";

pub struct Scorpio {
    token: String,
    currency: String,
    prefix: String,
    /// খালি = সব ঠিকানা
    ips: Vec<Rule>,
    delay: i64,
    attempts: i32,
}
/// http(s) ঠিকানা, ভেতরে ফাঁকা নেই
pub fn is_url(url: &str) -> bool {
    url.split_once("://").is_some_and(|(s, rest)| matches!(s, "http" | "https") && !rest.is_empty() && !rest.contains(js::is_ws))
}
impl Scorpio {
    /// None = বসানো নেই
    fn read(s: &Settings) -> Option<Scorpio> {
        let token = s.get("SCORPIO_API_TOKEN");
        let (currency, prefix) = (s.or("SCORPIO_CURRENCY", "BDT").to_uppercase(), s.or("SCORPIO_PLAYER_PREFIX", "b420u"));
        let good = is_url(&s.get("SCORPIO_API_URL"))
            && !token.is_empty()
            && (3..=5).contains(&currency.len())
            && currency.bytes().all(|b| b.is_ascii_uppercase())
            && (1..=12).contains(&prefix.len())
            && prefix.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        good.then_some(())?;
        let ips = crate::seamless::rules(&s.get("SCORPIO_CALLBACK_IPS"));
        let number = |k: &str| std::env::var(k).ok()?.trim().parse::<i64>().ok().filter(|n| *n > 0);
        Some(Scorpio { token, currency, prefix, ips, delay: number("SCORPIO_BET_EFFECT_DELAY_SECONDS").unwrap_or(120), attempts: number("QUEUE_MAX_ATTEMPTS").unwrap_or(3) as i32 })
    }
    fn user<'a>(&self, player: &'a str) -> Option<&'a str> {
        player.strip_prefix(&self.prefix).filter(|r| (1..=10).contains(&r.len()) && r.bytes().all(|b| b.is_ascii_digit()) && !r.starts_with('0'))
    }
}

/// প্রতিটা ঘরের মান, বডিতে যেভাবে লেখা (10.50 → "10.50")। ভেতরে বস্তু বা তালিকা থাকলে None
fn raw_values(text: &str) -> Option<Vec<(String, String)>> {
    let b = text.trim().as_bytes();
    let mut i = 1;
    (b.first() == Some(&b'{')).then_some(())?;
    let skip = |i: &mut usize| while b.get(*i).is_some_and(u8::is_ascii_whitespace) { *i += 1 };
    let string = |i: &mut usize| {
        let start = *i;
        *i += 1;
        while *b.get(*i)? != b'"' {
            *i += if b[*i] == b'\\' { 2 } else { 1 };
        }
        *i += 1;
        serde_json::from_slice::<String>(b.get(start..*i)?).ok()
    };
    let mut out: Vec<(String, String)> = Vec::new();
    skip(&mut i);
    if b.get(i) == Some(&b'}') {
        return Some(out);
    }
    loop {
        skip(&mut i);
        (b.get(i) == Some(&b'"')).then_some(())?;
        let key = string(&mut i)?;
        skip(&mut i);
        (b.get(i) == Some(&b':')).then_some(())?;
        i += 1;
        skip(&mut i);
        let value = match b.get(i)? {
            b'"' => string(&mut i)?,
            b'{' | b'[' => return None,
            _ => {
                let start = i;
                while b.get(i).is_some_and(|c| *c != b',' && *c != b'}' && !c.is_ascii_whitespace()) {
                    i += 1;
                }
                let word = std::str::from_utf8(&b[start..i]).ok()?;
                if word == "null" { String::new() } else { word.to_string() }
            }
        };
        // একই ঘর দুবার থাকলে শেষেরটা
        out.retain(|(k, _)| *k != key);
        out.push((key, value));
        skip(&mut i);
        match b.get(i)? {
            b',' => i += 1,
            b'}' => return Some(out),
            _ => return None,
        }
    }
}
/// Base64(HMAC-SHA512(মানগুলো, ঘরের নামের বর্ণক্রমে, কমা দিয়ে)); সংখ্যা JS যেভাবে লেখে বা বডিতে যেভাবে আছে, যেকোনোটা
fn signed(text: &str, body: &Map<String, Value>, given: &str, token: &str) -> bool {
    let mut keys: Vec<&String> = body.keys().collect();
    keys.sort();
    let shown = |k: &String| match &body[k] {
        Value::Null => String::new(),
        v @ (Value::Object(_) | Value::Array(_)) => v.to_string(),
        v => js::string(v),
    };
    let mut ways = vec![keys.iter().map(|k| shown(k)).collect::<Vec<_>>().join(",")];
    if let Some(raw) = raw_values(text) {
        ways.push(keys.iter().map(|k| raw.iter().find(|r| r.0 == **k).map_or_else(|| shown(k), |r| r.1.clone())).collect::<Vec<_>>().join(","));
    }
    let Ok(given) = BASE64_STANDARD.decode(given.trim()) else { return false };
    ways.iter().any(|d| {
        Hmac::<Sha512>::new_from_slice(token.as_bytes()).is_ok_and(|mut m| {
            m.update(d.as_bytes());
            m.verify_slice(&given).is_ok()
        })
    })
}

/// ফল: চিহ্ন, আর জানা থাকলে ব্যালেন্স
type Answer = (&'static str, Option<f64>);

struct Move<'a> {
    tx: &'a Transaction<'a>,
    c: &'a Scorpio,
    b: &'a Map<String, Value>,
    user: i32,
    before: f64,
    balance: f64,
}
impl Move<'_> {
    fn field(&self, k: &str) -> Option<String> {
        self.b.get(k).filter(|v| js::truthy(v)).map(js::string)
    }
    fn cut(s: &str, max: usize) -> Option<String> {
        Some(crate::seamless::cut(s, max))
    }
    fn game(&self) -> Option<Option<String>> {
        Some(match self.field("gameCode") {
            Some(g) => Some(format!("{}:{}", self.field("providerId").unwrap_or_default(), Self::cut(&g, 100)?)),
            None => None,
        })
    }
    async fn find(&self, id: &str) -> Option<Value> {
        first(self.tx, "SELECT type, amount, status, balance_after FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2", &[&PROVIDER, &id]).await
    }
    async fn ledger(&mut self, delta: f64, kind: &str, label: &str) -> Option<()> {
        let d = money::money_round2(delta);
        if d == 0.0 {
            return Some(());
        }
        self.balance = money::money_round2(self.balance + d);
        self.tx.execute("UPDATE users SET coins = $1::text::numeric WHERE id = $2", &[&js::num_str(self.balance), &self.user]).await.noted()?;
        let game = match self.field("gameName") {
            Some(g) => format!(" — {}", Self::cut(&g, 80)?),
            None => String::new(),
        };
        self.tx
            .execute("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::text::numeric, $3, $4)", &[&self.user, &js::num_str(d), &kind, &format!("Scorpio {label}{game}")])
            .await
            .noted()
            .map(|_| ())
    }
    async fn write(&self, id: &str, kind: &str, amount: f64, raw: &Value) -> Option<()> {
        let round = match self.field("roundId") {
            Some(r) => Some(Self::cut(&r, 200)?),
            None => None,
        };
        self.tx
            .execute(
                "INSERT INTO provider_transactions (provider, provider_tx_id, round_id, user_id, game_id, type, amount, currency, balance_before, balance_after, status, raw_payload)
                 VALUES ($1, $2, $3, $4, $5, $6, $7::text::numeric, $8, $9::text::numeric, $10::text::numeric, 'completed', $11)",
                &[&PROVIDER, &id, &round, &self.user, &self.game()?, &kind, &js::num_str(money::money_round2(amount)), &self.c.currency, &js::num_str(self.before), &js::num_str(self.balance), raw],
            )
            .await
            .noted()
            .map(|_| ())
    }
    /// পরের হিসাব (টার্নওভার, VIP, ক্যাশব্যাক ...) সারিতে; টাকার সাথে একই ট্রানজেকশনে, তাই হারায় না
    async fn later(&self, kind: &str, id: &str, amount: f64) -> Option<()> {
        if amount <= 0.0 {
            return Some(());
        }
        let (job, delay) = match kind {
            "bet" => ("casino_bet_effects", self.c.delay),
            "cancel" => ("casino_bet_reversal", 30),
            _ => ("provider_wallet_effects", 0),
        };
        let payload = json!({ "kind": kind, "userId": self.user, "provider": PROVIDER, "gameId": self.game()?, "amount": js::num(money::money_round2(amount)), "providerTxId": id });
        self.tx
            .execute("INSERT INTO job_queue (type, payload, max_attempts, available_at) VALUES ($1, $2, $3, NOW() + $4::float8 * INTERVAL '1 second')", &[&job, &payload, &self.c.attempts, &(delay as f64)])
            .await
            .noted()
            .map(|_| ())
    }

    /// ফেরত: উত্তর, আর লেখাগুলো রাখা হবে কি না
    async fn run(&mut self, command: &str, tx_id: &str, reference: &str, amount: f64, blocked: bool) -> Option<(Answer, bool)> {
        let mut raw = Map::new();
        raw.insert("command".into(), command.into());
        raw.insert("transactionId".into(), tx_id.into());
        if !reference.is_empty() {
            raw.insert("referenceId".into(), reference.into());
        }
        for k in ["roundId", "providerId", "providerName", "gameCode"] {
            if let Some(v) = self.b.get(k) {
                raw.insert(k.into(), v.clone());
            }
        }
        raw.insert("amount".into(), js::num(amount));
        for k in ["isRoundFinished", "isCall"] {
            if let Some(v) = self.b.get(k) {
                raw.insert(k.into(), v.clone());
            }
        }
        let mut raw = Value::Object(raw);
        let key = format!("{}{tx_id}", match command { "bet" => "sc:", "win" => "sc-win:", _ => "sc-cancel:" });
        let bet = format!("sc:{reference}");
        let original = if command == "cancel" { self.find(&bet).await? } else { Value::Null };
        if original["type"] == "debit" && original["status"] == "cancelled" {
            return Some(((ROLLED_BACK, Some(self.balance)), false));
        }
        // একই লেনদেন আবার: প্রথমবারের উত্তরটাই
        let seen = self.find(&key).await?;
        if seen.is_object() {
            let kept = seen["balance_after"].as_str().and_then(|s| s.parse::<f64>().ok());
            return Some(((OK, Some(money::money_round2(kept.unwrap_or(self.balance)))), false));
        }
        match command {
            "cancel" => {
                if original["type"] != "debit" {
                    // বাজিটা আমরা পাইনি: মনে রাখা, দেরিতে এলে যেন না বসে
                    let mark = format!("sc-void:{reference}");
                    if original.is_null() && self.find(&mark).await?.is_null() {
                        raw["marker"] = true.into();
                        self.write(&mark, "void_marker", 0.0, &raw).await?;
                    }
                    return Some(((NOT_EXIST, Some(self.balance)), true));
                }
                let back: f64 = original["amount"].as_str()?.parse().ok()?;
                self.ledger(back, "casino_rollback", "বাজি বাতিল ফেরত").await?;
                self.tx.execute("UPDATE provider_transactions SET status = 'cancelled' WHERE provider = $1 AND provider_tx_id = $2", &[&PROVIDER, &bet]).await.noted()?;
                self.write(&key, "cancel", back, &raw).await?;
                self.later("cancel", &bet, if back > 0.0 { back } else { amount }).await?;
            }
            "bet" => {
                if self.find(&format!("sc-void:{tx_id}")).await?.is_object() {
                    return Some(((UNKNOWN, Some(self.balance)), false));
                }
                if blocked {
                    return Some(((AUTH, Some(self.balance)), false));
                }
                if amount > self.balance {
                    return Some((("ERR_NOT_ENOUGH_MONEY", Some(self.balance)), false));
                }
                self.ledger(-amount, "casino_bet", "বাজি").await?;
                self.write(&key, "debit", amount, &raw).await?;
                self.later("bet", &key, amount).await?;
            }
            _ => {
                self.ledger(amount, "game_play", "জয়").await?;
                self.write(&key, "credit", amount, &raw).await?;
                self.later("win", &key, amount).await?;
            }
        }
        Some(((OK, Some(self.balance)), true))
    }
}

/// ফেরত: উত্তর, আর লেনদেনটা লেখা হয়েছে কি না
async fn answer(c: &Scorpio, b: &Map<String, Value>, db: &mut Client) -> Option<(Answer, bool)> {
    let plain = |a: Answer| Some((a, false));
    let text = |k: &str| Some(b.get(k).filter(|v| !v.is_null()).map(js::string).unwrap_or_default());
    let command = text("command")?.to_lowercase();
    if !matches!(command.as_str(), "balance" | "bet" | "win" | "cancel") {
        return plain((UNKNOWN, None));
    }
    let asks = command == "balance";
    let stranger = if asks { "ERR_INVALID_PLAYER_ID" } else { AUTH };
    let player = text("playerId")?;
    let Some(user) = c.user(&player) else { return plain((stranger, None)) };
    let Ok(user) = user.parse::<i32>() else { return plain((stranger, None)) };
    let row = db
        .query_opt("SELECT coins::text, COALESCE(is_banned, false) OR COALESCE(self_exclude_until > NOW(), false) FROM users WHERE id = $1", &[&user])
        .await
        .noted()?;
    let Some(row) = row else { return plain((stranger, None)) };
    let coins = money::money_round2(row.try_get::<_, Option<String>>(0).noted()?.unwrap_or_default().parse().unwrap_or(0.0));
    let blocked: bool = row.try_get(1).noted()?;
    let currency = b.get("currency").filter(|v| js::truthy(v)).map(js::string);
    let foreign = currency.is_some_and(|v| v.to_uppercase() != c.currency);
    if asks {
        return plain(if blocked { (AUTH, None) } else if foreign { ("ERR_INVALID_ACCOUNT", None) } else { (OK, Some(coins)) });
    }
    let id = js::trim(&text("transactionId")?).to_string();
    if id.is_empty() || js::len16(&id) > 180 {
        return plain((UNKNOWN, Some(coins)));
    }
    let amount = to_number(b.get("amount")).unwrap_or(f64::NAN);
    if !amount.is_finite() || amount < 0.0 || foreign {
        return plain((UNKNOWN, Some(coins)));
    }
    let reference = js::trim(&text("referenceId")?).to_string();
    if command == "cancel" && reference.is_empty() {
        return plain((NOT_EXIST, Some(coins)));
    }
    let tx = db.transaction().await.noted()?;
    let before: f64 = tx.query_one("SELECT coins::text FROM users WHERE id = $1 FOR UPDATE", &[&user]).await.noted()?.try_get::<_, String>(0).noted()?.parse().ok()?;
    let mut m = Move { tx: &tx, c, b, user, before, balance: before };
    let (out, keep) = m.run(&command, &id, &reference, amount, blocked).await?;
    if keep {
        tx.commit().await.noted()?;
    } else {
        tx.rollback().await.noted();
    }
    Some(((out.0, out.1.map(|v| money::money_round2(v))), keep))
}

pub fn reply(kind: &str, body: String) -> Option<Response<Body>> {
    Response::builder()
        .header("content-type", kind)
        .header("content-length", body.len())
        .header("etag", weak_etag(body.as_bytes()))
        .header("vary", "Accept-Encoding")
        .body(full(body))
        .ok()
}

impl Reads {
    /// Err(true) = বসানো নেই, Err(false) = মেটানো গেল না
    pub async fn scorpio(&self, db: Option<deadpool_postgres::Object>, req: &Parts, body: Option<&[u8]>, ip: IpAddr) -> Result<Response<Body>, bool> {
        let started = Instant::now();
        let mut db = db.ok_or(false)?;
        let c = &Scorpio::read(&Settings::load(&db, "SCORPIO_").await.ok_or(false)?).ok_or(true)?;
        let text = String::from_utf8_lossy(body.ok_or(false)?);
        if !c.ips.is_empty() && !c.ips.iter().any(|r| r.matches(ip)) {
            eprintln!("{}", json!({ "svc": "scorpio-wallet", "warn": "ip_not_allowed", "ip": ip.to_string() }));
            let mut r = reply("application/json; charset=utf-8", json!({ "statusCode": AUTH }).to_string()).ok_or(false)?;
            *r.status_mut() = hyper::StatusCode::FORBIDDEN;
            return Ok(r);
        }
        let Ok(Value::Object(b)) = serde_json::from_str(&text) else { return Err(false) };
        let given = req.headers.get("x-request-signature").and_then(|v| v.to_str().ok()).unwrap_or("");
        let ((code, balance), kept) = if signed(&text, &b, given, &c.token) { answer(c, &b, &mut db).await.unwrap_or(((UNKNOWN, None), false)) } else { (("ERR_INTEGRITY_CHECK_FAILED", None), false) };
        let shown = match balance {
            // ঘরের ক্রম আগের মতোই
            Some(v) if kept || code == OK => json!({ "balance": js::num(v), "statusCode": code }),
            Some(v) => json!({ "statusCode": code, "balance": js::num(v) }),
            None => json!({ "statusCode": code }),
        }
        .to_string();
        let short = |k: &str| b.get(k).filter(|v| !v.is_object() && !v.is_array()).cloned();
        let line = json!({ "svc": "scorpio-wallet", "command": short("command"), "code": code, "ms": started.elapsed().as_millis() as u64, "ip": ip.to_string(), "tx": short("transactionId"), "ref": short("referenceId"), "amount": short("amount"), "game": short("gameCode") });
        if code == OK { println!("{line}") } else { eprintln!("{line}") }
        reply("application/json; charset=utf-8", shown).ok_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures() {
        let text = r#"{ "command":"bet", "amount": 10.50, "b":null, "a":"x,y" }"#;
        let Value::Object(b) = serde_json::from_str(text).unwrap() else { panic!() };
        let sign = |d: &str| {
            let mut m = Hmac::<Sha512>::new_from_slice(b"k").unwrap();
            m.update(d.as_bytes());
            BASE64_STANDARD.encode(m.finalize().into_bytes())
        };
        for d in ["x,y,10.5,,bet", "x,y,10.50,,bet"] {
            assert!(signed(text, &b, &sign(d), "k"), "{d}");
        }
        assert_eq!((signed(text, &b, &sign("x,y,10.5,,win"), "k"), signed(text, &b, "?", "k"), signed(text, &b, "", "k")), (false, false, false));
        assert_eq!(raw_values(r#"{"a":{"b":1}}"#), None);
    }
}
