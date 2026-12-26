//! bKash, Nagad, Rocket, Upay-এর কলব্যাক (routes/walletCallback.js, services/walletCallback.js): সই মিললে অপেক্ষমাণ ডিপোজিট জমা।
//!
//! শুধু ডিফল্ট নিয়মে; সই, ঘর বা সময়ের নিয়ম env-এ বদলানো থাকলে, সই না মিললে বা কিছু অবৈধ হলে None, অর্থাৎ Node।
use base64::prelude::{Engine, BASE64_STANDARD};
use hmac::{Hmac, Mac};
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
pub fn find(path: &str) -> Option<&'static Kind> {
    let name = path.strip_prefix("/wallet-callback/")?;
    WALLETS.iter().find(|w| w.name == name)
}

impl Kind {
    /// চাবি; None = বসানো নেই, নিশ্চিত করা নেই বা নিয়ম বদলানো
    fn key(&self) -> Option<String> {
        let start = format!("WALLET_CALLBACK_{}_", self.name.to_uppercase());
        let get = |k: &str| var(format!("{start}{k}")).ok().filter(|v| !v.trim().is_empty());
        let known = ["SECRET", "PUBLIC_KEY", "IPS", "DOC_CONFIRMED"];
        let changed = std::env::vars_os().any(|(k, v)| k.to_str().and_then(|k| k.strip_prefix(&start)).is_some_and(|k| !known.contains(&k)) && !v.is_empty());
        let production = !matches!(var("NODE_ENV").unwrap_or_default().trim().to_lowercase().as_str(), "development" | "test");
        (!changed && (!production || get("DOC_CONFIRMED").is_some_and(|v| v.trim() == "true"))).then_some(())?;
        get(if self.name == "nagad" { "PUBLIC_KEY" } else { "SECRET" })
    }
    fn allows(&self, ip: IpAddr) -> bool {
        let list = var(format!("WALLET_CALLBACK_{}_IPS", self.name.to_uppercase())).unwrap_or_default();
        let mut list = list.split(',').map(str::trim).filter(|s| !s.is_empty()).peekable();
        list.peek().is_none() || list.any(|i| i == ip.to_string())
    }
    fn signed(&self, key: &str, body: &[u8], given: &str) -> Option<()> {
        if self.name == "nagad" {
            let pem = key.replace("\\n", "\n");
            let der = SubjectPublicKeyInfoDer::from_pem_slice(pem.as_bytes()).ok()?;
            return UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA256, rsa(der.as_ref())?).verify(body, &BASE64_STANDARD.decode(given).ok()?).ok();
        }
        let hex = given.len() == 64 && given.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        let given: Vec<u8> = (0..32).map(|i| given.get(i * 2..i * 2 + 2).and_then(|h| u8::from_str_radix(h, 16).ok())).collect::<Option<_>>()?;
        let mut mac = Hmac::<Sha256>::new_from_slice(key.as_bytes()).ok()?;
        mac.update(body);
        (hex && mac.verify_slice(&given).is_ok()).then_some(())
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
fn read(w: &Kind, b: &Map<String, Value>) -> Option<Notice> {
    // না থাকলে ভেতরের None; ভেতরে বস্তু বা অন্য ভাষার লেখা হলে Node
    let pick = |keys: &[&str]| -> Option<Option<String>> {
        match keys.iter().find_map(|k| b.get(*k).filter(|v| !v.is_null() && *v != "")) {
            None => Some(None),
            Some(v @ (Value::String(_) | Value::Number(_))) => Some(js::string(v)).filter(|s| s.is_ascii() && !s.contains('\0')).map(Some),
            Some(_) => None,
        }
    };
    let trx = js::trim(&pick(w.trx)??).to_string();
    let good = (1..=64).contains(&trx.len()) && trx.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    let amount = js::trim(&pick(&["amount"])??).to_string();
    let (whole, part) = amount.split_once('.').map_or((amount.as_str(), None), |(a, b)| (a, Some(b)));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let amount: f64 = amount.parse().ok()?;
    (good && digits(whole) && part.is_none_or(|p| digits(p) && p.len() <= 2) && amount > 0.0 && amount.is_finite()).then_some(())?;
    let (currency, payer, payment) = (pick(&["currency"])?, pick(w.payer)?, pick(w.payment)?);
    let missing = [("payer", payer.is_none()), ("currency", currency.is_none()), ("payment_id", payment.is_none())].into_iter().filter(|m| m.1).map(|m| m.0).collect();
    let cut = |v: Option<String>, n: usize| v.map(|s| s.chars().take(n).collect::<String>());
    Some(Notice { trx, amount, currency: currency.unwrap_or_else(|| "BDT".into()).to_uppercase(), status: pick(w.status)?.unwrap_or_default().to_lowercase(), payer: cut(payer, 32), payment: cut(payment, 128), missing })
}
/// শুধু অঙ্ক, 880 → 0
fn digits(v: &str) -> String {
    let d: String = v.chars().filter(char::is_ascii_digit).collect();
    d.strip_prefix("880").map_or(d.clone(), |r| format!("0{r}"))
}

impl Reads {
    /// দ্বিতীয় মান: Node-এর ভাগ (রেফারেল, অডিট)
    pub async fn ewallet(&self, w: &'static Kind, req: &Parts, body: &[u8], ip: IpAddr) -> Option<(Response<Body>, Option<Value>)> {
        let key = w.key()?;
        w.allows(ip).then_some(())?;
        w.signed(&key, body, req.headers.get(w.header)?.to_str().ok()?)?;
        let Value::Object(b) = serde_json::from_slice(body).ok()? else { return None };
        let n = read(w, &b)?;
        let place = WALLETS.iter().position(|x| x.name == w.name)?;
        let (left, reset) = self.wallets[place].hit(Who::ip(ip), &WALLET)?;
        let mut db = self.db.get().await?;
        let (outcome, id) = self.match_wallet(&mut db, w, &n).await?;
        let paid = outcome == "credited";
        println!("{}", json!({ "svc": "wallet-callback", "wallet": w.name, "outcome": outcome, "request": id, "ip": ip.to_string() }));
        let told = paid.then(|| json!({ "kind": "walletpaid", "request": id, "wallet": w.name, "trx": n.trx, "ip": ip.to_string(), "ua": crate::reads::agent_of(&req.headers) }));
        let shown = json!({ "success": true, "outcome": outcome }).to_string();
        let r = Response::builder()
            .header("ratelimit-policy", format!("{};w=60", WALLET.max))
            .header("ratelimit-limit", WALLET.max)
            .header("ratelimit-remaining", left)
            .header("ratelimit-reset", reset)
            .header("content-type", "application/json; charset=utf-8")
            .header("content-length", shown.len())
            .header("etag", weak_etag(shown.as_bytes()))
            .header("vary", "Accept-Encoding")
            .body(full(shown))
            .unwrap_or_else(|_| broken());
        Some((r, told))
    }
    async fn match_wallet(&self, db: &mut tokio_postgres::Client, w: &Kind, n: &Notice) -> Option<(&'static str, Option<i32>)> {
        let tx = db.transaction().await.noted()?;
        let row = tx
            .query_opt("SELECT id, status = 'pending', COALESCE(account_number, '') FROM payment_requests WHERE type = 'deposit' AND method = $1 AND transaction_id = $2 AND trx_key = UPPER(BTRIM($2)) FOR UPDATE", &[&w.name, &n.trx])
            .await
            .noted()?;
        let Some(r) = row else { return Some(("unmatched", None)) };
        let (id, pending, account): (i32, Option<bool>, String) = (r.try_get(0).noted()?, r.try_get(1).noted()?, r.try_get(2).noted()?);
        let desk = Desk { tx: &tx, tz: &self.business_tz };
        let asked = if pending == Some(true) { desk.locked(id).await? } else { None };
        let Some(a) = asked else { return Some(("already_processed", Some(id))) };
        let mut note = json!({ "source": "wallet_callback", "wallet": w.name, "status": n.status });
        let mut add = |k: &str, v: Value| note[k] = v;
        let bad = if !w.good.contains(&n.status.as_str()) {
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
        let v = |x: Value| read(w, x.as_object().unwrap());
        let n = v(json!({ "trxID": "AB1", "amount": "500.00", "currency": "bdt", "customerMsisdn": "8801711111111", "paymentID": "P1", "transactionStatus": "Completed" })).unwrap();
        assert_eq!((n.trx.as_str(), n.amount, n.currency.as_str(), n.status.as_str(), n.missing.len()), ("AB1", 500.0, "BDT", "completed", 0));
        assert_eq!(v(json!({ "trxID": "AB1", "amount": 500 })).unwrap().missing, ["payer", "currency", "payment_id"]);
        for bad in [json!({ "trxID": "A B", "amount": "5" }), json!({ "trxID": "AB", "amount": "5.001" }), json!({ "trxID": "AB", "amount": "-5" }), json!({ "trxID": { "a": 1 }, "amount": "5" }), json!({ "amount": "5" })] {
            assert!(v(bad.clone()).is_none(), "{bad}");
        }
        assert_eq!((digits("+880 1711"), digits("01711")), ("01711".into(), "01711".into()));
        assert!(find("/wallet-callback/Bkash").is_none());
    }
}
