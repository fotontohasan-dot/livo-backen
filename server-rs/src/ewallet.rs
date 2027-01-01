//! bKash, Nagad, Rocket, Upay-এর কলব্যাক (routes/walletCallback.js, services/walletCallback.js): সই মিললে অপেক্ষমাণ ডিপোজিট জমা।
//!
//! সই, ঘর ও সময়ের নিয়ম env-এ বদলানো যায় (docs/WALLET_CALLBACKS.md); কোনো মান ভুল হলে সেই ওয়ালেটের দরজা বন্ধ।
use base64::prelude::{Engine, BASE64_STANDARD};
use hmac::{Hmac, KeyInit, Mac};
use hyper::http::request::Parts;
use hyper::Response;
use livo_core::js;
use ring::signature::{UnparsedPublicKey, RSA_PKCS1_2048_8192_SHA256};
use rustls::pki_types::{pem::PemObject, SubjectPublicKeyInfoDer};
use serde_json::{json, Map, Value};
use sha2::Sha256;
use std::env::var;
use std::net::IpAddr;

use crate::approve::Desk;
use crate::db::Noted;
use crate::limits::{Who, WALLET};
use crate::reads::{broken, weak_etag, Reads};
use crate::{full, Body};

/// একটাই অংশ: /wallet-callback/<নাম>
pub fn named(path: &str) -> Option<&str> {
    path.strip_prefix("/wallet-callback/").filter(|n| !n.is_empty() && !n.contains('/'))
}

pub struct Kind {
    name: &'static str,
    header: &'static str,
    trx: &'static [&'static str],
    status: &'static [&'static str],
    payer: &'static [&'static str],
    payment: &'static [&'static str],
    good: &'static [&'static str],
}
const WALLETS: [Kind; 4] = [
    Kind { name: "bkash", header: "x-bkash-signature", trx: &["trxID", "trxId", "transactionId"], status: &["transactionStatus", "status"], payer: &["customerMsisdn", "payerAccount"], payment: &["paymentID", "paymentId"], good: &["completed"] },
    Kind { name: "nagad", header: "x-nd-signature", trx: &["issuerPaymentRefNo", "merchantOrderId", "orderId"], status: &["status"], payer: &["clientMobileNo"], payment: &["paymentRefId"], good: &["success"] },
    Kind { name: "rocket", header: "x-rocket-signature", trx: &["txnId", "trx_id", "transactionId"], status: &["status"], payer: &["sender"], payment: &["reference"], good: &["success", "completed", "successful"] },
    Kind { name: "upay", header: "x-upay-signature", trx: &["transactionId", "trx_id", "txn_id"], status: &["status"], payer: &["sender"], payment: &["merchantTxnId"], good: &["success", "completed", "successful"] },
];
#[cfg(test)]
pub fn find(path: &str) -> Option<&'static Kind> {
    let name = path.strip_prefix("/wallet-callback/")?.to_lowercase();
    WALLETS.iter().find(|w| w.name == name)
}

/// env-এ বসানো নিয়ম
struct Rules {
    header: String,
    /// সময়ের হেডার; থাকলে সইয়ে সময়ও থাকে
    clock: Option<String>,
    seconds: f64,
    rsa: bool,
    base64: bool,
    with_time: bool,
    trx: Vec<String>,
    amount: Vec<String>,
    status: Vec<String>,
    currency: Vec<String>,
    payer: Vec<String>,
    payment: Vec<String>,
    good: Vec<String>,
    /// ওয়ালেট যেগুলো কখনো পাঠায় না
    optional: Vec<String>,
}
impl Kind {
    fn var(&self, k: &str) -> Option<String> {
        var(format!("WALLET_CALLBACK_{}_{k}", self.name.to_uppercase())).ok().map(|v| js::trim(&v).to_string()).filter(|v| !v.is_empty())
    }
    /// None = কোনো মান ভুল
    fn rules(&self) -> Option<Rules> {
        let one = |k: &str, usual: &str, of: &[&str]| match self.var(k) {
            None => Some(usual.to_string()),
            Some(v) => Some(v.to_lowercase()).filter(|v| of.contains(&v.as_str())),
        };
        let header = |k: &str| self.var(k).map(|v| ((1..=64).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')).then_some(v)).transpose_all();
        let list = |k: &str, usual: &[&str], low: bool| match self.var(k) {
            None => Some(usual.iter().map(|s| s.to_string()).collect::<Vec<_>>()),
            Some(v) => Some(v.split(',').map(js::trim).filter(|x| !x.is_empty()).map(|x| if low { x.to_lowercase() } else { x.into() }).collect::<Vec<String>>()).filter(|l| !l.is_empty() && l.iter().all(|x| x.len() <= 64 && x.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')))),
        };
        let nagad = self.name == "nagad";
        let clock = header("TS_HEADER")?;
        let with_time = one("SIGNED_FORMAT", "body", &["body", "ts+body"])? == "ts+body";
        // সইয়ের বাইরের সময় যে কেউ বদলাতে পারে
        (clock.is_none() || with_time).then_some(())?;
        let seconds = match self.var("WINDOW_SECONDS").or_else(|| var("WALLET_CALLBACK_WINDOW_SECONDS").ok().filter(|v| !v.trim().is_empty())) {
            None => 300.0,
            Some(v) => Some(js::number(&v)).filter(|n| *n > 0.0 && *n <= 86_400.0)?,
        };
        let optional = list("OPTIONAL_FIELDS", &[], true)?;
        optional.iter().all(|x| ["payer", "currency", "payment_id"].contains(&x.as_str())).then_some(())?;
        Some(Rules {
            header: header("SIG_HEADER")?.unwrap_or_else(|| self.header.into()),
            clock,
            seconds,
            rsa: one("ALGO", if nagad { "rsa-sha256" } else { "hmac-sha256" }, &["hmac-sha256", "rsa-sha256"])? == "rsa-sha256",
            base64: one("ENCODING", if nagad { "base64" } else { "hex" }, &["hex", "base64"])? == "base64",
            with_time,
            trx: list("FIELD_TRX_ID", self.trx, false)?,
            amount: list("FIELD_AMOUNT", &["amount"], false)?,
            status: list("FIELD_STATUS", self.status, false)?,
            currency: list("FIELD_CURRENCY", &["currency"], false)?,
            payer: list("FIELD_PAYER", self.payer, false)?,
            payment: list("FIELD_PAYMENT_ID", self.payment, false)?,
            good: list("SUCCESS_VALUES", self.good, true)?,
            optional,
        })
    }
    fn key(&self, rsa: bool) -> Option<String> {
        var(format!("WALLET_CALLBACK_{}_{}", self.name.to_uppercase(), if rsa { "PUBLIC_KEY" } else { "SECRET" })).ok().filter(|v| !v.is_empty())
    }
    /// দরজা কেন বন্ধ; None = চালু। নিয়ম ভুল থাকলে বা প্রোডাকশনে মালিক ডক মিলিয়ে নিশ্চিত না করলে বন্ধ
    pub fn closed(&self) -> Option<&'static str> {
        let Some(r) = self.rules() else { return Some("invalid_config") };
        if self.key(r.rsa).is_none() {
            return Some("not_configured");
        }
        (production() && self.var("DOC_CONFIRMED").as_deref() != Some("true")).then_some("not_confirmed")
    }
    fn allows(&self, ip: IpAddr) -> bool {
        let list = var(format!("WALLET_CALLBACK_{}_IPS", self.name.to_uppercase())).unwrap_or_default();
        let mut list = list.split(',').map(str::trim).filter(|s| !s.is_empty()).peekable();
        list.peek().is_none() || list.any(|i| i == ip.to_string())
    }
    fn signed(&self, r: &Rules, body: &[u8], head: &hyper::HeaderMap) -> Result<(), &'static str> {
        let given = |k: &str| head.get(k).and_then(|v| v.to_str().ok()).filter(|v| !v.is_empty());
        (!body.is_empty()).then_some(()).ok_or("missing_raw_body")?;
        let sig = given(&r.header).ok_or("missing_signature")?;
        let mut text = Vec::new();
        if let Some(clock) = &r.clock {
            let at = given(clock).unwrap_or("");
            let n = js::number(at);
            let ms = if n.abs() < 1e11 { n * 1000.0 } else { n };
            (!at.is_empty() && (crate::session::now_ms() - ms).abs() <= r.seconds * 1000.0).then_some(()).ok_or("stale_timestamp")?;
            if r.with_time {
                text.extend_from_slice(at.as_bytes());
            }
        }
        text.extend_from_slice(body);
        let key = self.key(r.rsa).ok_or("no_key_configured")?;
        let good = if r.rsa {
            (|| {
                let pem = key.replace("\\n", "\n");
                let der = SubjectPublicKeyInfoDer::from_pem_slice(pem.as_bytes()).ok()?;
                UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA256, rsa(der.as_ref())?).verify(&text, &BASE64_STANDARD.decode(sig).ok()?).ok()
            })()
        } else {
            (|| {
                let given: Vec<u8> = if r.base64 {
                    BASE64_STANDARD.decode(sig).ok()?
                } else {
                    (sig.len() == 64 && sig.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))).then_some(())?;
                    (0..32).map(|i| u8::from_str_radix(&sig[i * 2..i * 2 + 2], 16).ok()).collect::<Option<_>>()?
                };
                let mut mac = Hmac::<Sha256>::new_from_slice(key.as_bytes()).ok()?;
                mac.update(&text);
                mac.verify_slice(&given).ok()
            })()
        };
        good.ok_or("bad_signature")
    }
}
/// (নাম, দরজা কেন বন্ধ) নিরাপত্তার পাতার জন্য
pub fn doors() -> [(&'static str, Option<&'static str>); 4] {
    [0, 1, 2, 3].map(|i| (WALLETS[i].name, WALLETS[i].closed()))
}
fn production() -> bool {
    !matches!(var("NODE_ENV").unwrap_or_default().trim().to_lowercase().as_str(), "development" | "test")
}
trait All<T> {
    /// বসানো নেই = Some(None), ভুল = None
    fn transpose_all(self) -> Option<Option<T>>;
}
impl<T> All<T> for Option<Option<T>> {
    fn transpose_all(self) -> Option<Option<T>> {
        match self {
            None => Some(None),
            Some(None) => None,
            Some(v) => Some(v),
        }
    }
}
/// SubjectPublicKeyInfo-র ভেতরের RSAPublicKey
fn rsa(spki: &[u8]) -> Option<&[u8]> {
    const RSA: [u8; 15] = [0x30, 0x0d, 0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01, 0x05, 0x00];
    let at = spki.windows(15).take(8).position(|w| w == RSA)? + 15;
    let rest = &spki[at..];
    // BIT STRING, দুই বাইটের দৈর্ঘ্য, বাড়তি বিট ০
    (rest.first() == Some(&0x03) && rest.get(1) == Some(&0x82) && rest.get(4) == Some(&0)).then(|| &rest[5..])
}

struct Notice {
    trx: String,
    amount: f64,
    currency: String,
    status: String,
    payer: Option<String>,
    payment: Option<String>,
    missing: Vec<&'static str>,
}
/// Err = কারণ
fn read(r: &Rules, b: &Map<String, Value>) -> Result<Notice, &'static str> {
    let pick = |keys: &[String]| keys.iter().find_map(|k| b.get(k).filter(|v| !v.is_null() && *v != ""));
    let basic = |v: Option<&Value>| v.filter(|v| v.is_string() || v.is_number()).map(js::string);
    // String(v || ''): বস্তু "[object Object]" হয়, কিছুর সাথেই মেলে না
    let loose = |v: Option<&Value>| v.filter(|v| js::truthy(v)).map(|v| if v.is_object() { "[object Object]".to_string() } else { js::string(v) }.replace('\0', ""));
    let trx = js::trim(&basic(pick(&r.trx)).ok_or("missing_trx_id")?).to_string();
    ((1..=64).contains(&trx.len()) && trx.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')).then_some(()).ok_or("invalid_trx_id")?;
    let amount = js::trim(&basic(pick(&r.amount)).ok_or("invalid_amount")?).to_string();
    let (whole, part) = amount.split_once('.').map_or((amount.as_str(), None), |(a, b)| (a, Some(b)));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let shaped = digits(whole) && part.is_none_or(|p| digits(p) && p.len() <= 2);
    let amount = amount.parse::<f64>().ok().filter(|a| shaped && *a > 0.0 && a.is_finite()).ok_or("invalid_amount")?;
    let (currency, payer, payment) = (pick(&r.currency), pick(&r.payer), pick(&r.payment));
    let missing = [("payer", payer), ("currency", currency), ("payment_id", payment)].into_iter().filter(|(k, v)| v.is_none_or(|v| v.is_object() || v.is_array()) && !r.optional.iter().any(|o| o == k)).map(|m| m.0).collect();
    let cut = |v: Option<String>, n: usize| v.map(|s| s.chars().take(n).collect::<String>());
    Ok(Notice { trx, amount, currency: loose(currency).unwrap_or_else(|| "BDT".into()).to_uppercase(), status: loose(pick(&r.status)).unwrap_or_default().to_lowercase(), payer: cut(loose(payer), 32), payment: cut(loose(payment), 128), missing })
}
/// শুধু অঙ্ক, 880 → 0
fn digits(v: &str) -> String {
    let d: String = v.chars().filter(char::is_ascii_digit).collect();
    d.strip_prefix("880").map_or(d.clone(), |r| format!("0{r}"))
}

impl Reads {
    /// দ্বিতীয় মান: পরের কাজ (রেফারেল, অডিট)। name = ঠিকানার শেষ অংশ
    pub async fn ewallet(&self, name: &str, req: &Parts, body: &[u8], ip: IpAddr) -> (Response<Body>, Value) {
        let place = WALLETS.iter().position(|x| x.name == name.to_lowercase());
        let (over, left, reset) = match self.wallets[place.unwrap_or(WALLETS.len())].count(Who::ip(ip), &WALLET) {
            Some(Ok((left, reset))) => (false, left, reset),
            Some(Err(reset)) => (true, 0, reset),
            None => (true, 0, 60),
        };
        let say = |status: u16, v: Value| {
            let empty = v.is_null();
            let shown = if empty { String::new() } else { v.to_string() };
            let mut r = Response::builder()
                .status(status)
                .header("ratelimit-policy", format!("{};w=60", WALLET.max))
                .header("ratelimit-limit", WALLET.max)
                .header("ratelimit-remaining", left)
                .header("ratelimit-reset", reset);
            if status == 429 {
                r = r.header("retry-after", reset);
            }
            if !empty {
                r = r.header("content-type", "application/json; charset=utf-8").header("etag", weak_etag(shown.as_bytes())).header("vary", "Accept-Encoding");
            }
            r.header("content-length", shown.len()).body(full(shown)).unwrap_or_else(|_| broken())
        };
        let no = |status: u16, code: &str| (say(status, json!({ "success": false, "error": code })), Value::Null);
        if over {
            return no(429, "RATE_LIMITED");
        }
        let Some(w) = place.map(|i| &WALLETS[i]) else { return no(404, "UNKNOWN_PROVIDER") };
        let Some(rules) = w.rules().filter(|_| w.closed().is_none()) else { return (say(404, Value::Null), Value::Null) };
        if !w.allows(ip) {
            eprintln!("[walletCallback] {}: allow-list-বহির্ভূত IP {ip}", w.name);
            return no(403, "IP_NOT_ALLOWED");
        }
        if let Err(why) = w.signed(&rules, body, &req.headers) {
            eprintln!("[walletCallback] {}: স্বাক্ষর ব্যর্থ ({why}) ip={ip}", w.name);
            return no(401, "INVALID_SIGNATURE");
        }
        let Ok(b) = serde_json::from_str::<Value>(&String::from_utf8_lossy(body)) else { return no(400, "INVALID_JSON") };
        let n = match b.as_object().ok_or("invalid_body").and_then(|b| read(&rules, b)) {
            Ok(n) => n,
            Err(why) => {
                eprintln!("[walletCallback] {}: payload অবৈধ ({why})", w.name);
                return no(400, "INVALID_PAYLOAD");
            }
        };
        let work = async { self.match_wallet(&mut *self.money.get().await?, w, &rules, &n).await };
        // ব্যর্থ হলে কিছু জমা হয়নি; ওয়ালেট আবার পাঠায়, আর মেটানো সারি দুবার জমা হয় না
        let Some((outcome, id)) = work.await else { return no(500, "INTERNAL_ERROR") };
        println!("{}", json!({ "svc": "wallet-callback", "wallet": w.name, "outcome": outcome, "request": id, "ip": ip.to_string() }));
        let told = if outcome == "credited" { json!({ "kind": "walletpaid", "request": id, "wallet": w.name, "trx": n.trx, "ip": ip.to_string(), "ua": crate::reads::agent_of(&req.headers) }) } else { Value::Null };
        (say(200, json!({ "success": true, "outcome": outcome })), told)
    }
    async fn match_wallet(&self, db: &mut tokio_postgres::Client, w: &Kind, r: &Rules, n: &Notice) -> Option<(&'static str, Option<i32>)> {
        let tx = db.transaction().await.noted()?;
        let row = tx
            .query_opt("SELECT id, status = 'pending', COALESCE(account_number, '') FROM payment_requests WHERE type = 'deposit' AND method = $1 AND transaction_id = $2 AND trx_key = UPPER(BTRIM($2)) FOR UPDATE", &[&w.name, &n.trx])
            .await
            .noted()?;
        let Some(found) = row else { return Some(("unmatched", None)) };
        let (id, pending, account): (i32, Option<bool>, String) = (found.try_get(0).noted()?, found.try_get(1).noted()?, found.try_get(2).noted()?);
        let desk = Desk { tx: &tx, tz: &self.business_tz };
        let asked = if pending == Some(true) { desk.locked(id).await? } else { None };
        let Some(a) = asked else { return Some(("already_processed", Some(id))) };
        let mut note = json!({ "source": "wallet_callback", "wallet": w.name, "status": n.status });
        let mut add = |k: &str, v: Value| note[k] = v;
        let bad = if !r.good.contains(&n.status) {
            Some("not_successful")
        } else if !n.missing.is_empty() {
            add("mismatch", true.into());
            add("missing", json!(n.missing));
            Some("missing_fields")
        } else if n.payer.as_deref().is_some_and(|p| digits(p) != digits(&account)) {
            add("mismatch", true.into());
            add("payerMismatch", true.into());
            Some("payer_mismatch")
        } else {
            let used = tx.query_opt("SELECT 1 FROM payment_requests WHERE method = $1 AND gateway_val_id = $2 AND id <> $3 AND status = 'approved' LIMIT 1", &[&w.name, &n.payment, &id]).await.noted()?;
            if used.is_some() {
                return Some(("already_processed", Some(id)));
            }
            if (a.amount.parse::<f64>().ok()? - n.amount).abs() >= 0.005 || n.currency != "BDT" {
                add("mismatch", true.into());
                add("callbackAmount", js::num(n.amount));
                add("currency", n.currency.clone().into());
                Some("amount_mismatch")
            } else {
                add("payer", json!(n.payer));
                None
            }
        };
        let at = "to_char(NOW() AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')";
        if let Some(outcome) = bad {
            tx.execute(&format!("UPDATE payment_requests SET gateway_response = $1::jsonb || jsonb_build_object('at', {at}), updated_at = NOW() WHERE id = $2"), &[&note, &id]).await.noted()?;
            tx.commit().await.noted()?;
            return Some((outcome, Some(id)));
        }
        tx.execute(&format!("UPDATE payment_requests SET gateway_val_id = $1, gateway_response = $2::jsonb || jsonb_build_object('at', {at}) WHERE id = $3"), &[&n.payment, &note, &id]).await.noted()?;
        desk.credit(&a).await?;
        // ফল জানা না গেলে Node সারি দেখে "আগেই মেটানো" বলে, দুবার জমা হয় না
        tx.commit().await.noted()?;
        Some(("credited", Some(id)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading() {
        let w = find("/wallet-callback/bkash").unwrap();
        let v = |x: Value| read(&w.rules().unwrap(), x.as_object().unwrap());
        let n = v(json!({ "trxID": "AB1", "amount": "500.00", "currency": "bdt", "customerMsisdn": "8801711111111", "paymentID": "P1", "transactionStatus": "Completed" })).unwrap();
        assert_eq!((n.trx.as_str(), n.amount, n.currency.as_str(), n.status.as_str(), n.missing.len()), ("AB1", 500.0, "BDT", "completed", 0));
        assert_eq!(v(json!({ "trxID": "AB1", "amount": 500 })).unwrap().missing, ["payer", "currency", "payment_id"]);
        for bad in [json!({ "trxID": "A B", "amount": "5" }), json!({ "trxID": "AB", "amount": "5.001" }), json!({ "trxID": "AB", "amount": "-5" }), json!({ "trxID": { "a": 1 }, "amount": "5" }), json!({ "amount": "5" })] {
            assert!(v(bad.clone()).is_err(), "{bad}");
        }
        assert_eq!((digits("+880 1711"), digits("01711")), ("01711".into(), "01711".into()));
        assert!(find("/wallet-callback/Bkash").is_some() && find("/wallet-callback/x").is_none());
    }
}
