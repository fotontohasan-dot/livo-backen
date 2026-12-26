//! SSLCommerz-এর IPN (routes/payment.js /sslcommerz/ipn): গেটওয়ের কাছে যাচাই করে ডিপোজিট জমা।
//!
//! যাচাই আগে, তারপর সারি লক করে আবার দেখা হয় pending আছে কি না; তাই ধীর গেটওয়ে ডাটাবেস আটকে রাখে না আর একই টাকা দুবার জমা হয় না।
//! ব্রাউজারের success/fail/cancel ও init Node-এ। None = কিছুই হয়নি, Node মেটাবে।
use http_body_util::{BodyExt, Limited};
use hyper::http::request::Parts;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, RootCertStore};
use serde_json::{json, Value};
use std::env::var;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use crate::approve::Desk;
use crate::db::Noted;
use crate::limits::{Who, GUEST};
use crate::matches::to_number;
use crate::reads::{broken, Reads, Reply};
use crate::seamless::pairs;
use crate::{full, Body};

pub const PATH: &str = "/payment/sslcommerz/ipn";

pub struct Store {
    id: String,
    password: String,
    host: &'static str,
    /// শুধু ডেভেলপমেন্টের পরীক্ষায়: নিজের কম্পিউটারের নকল গেটওয়ের পোর্ট
    fake: Option<u16>,
    wait: Duration,
    tls: Arc<ClientConfig>,
}

/// URLSearchParams-এর লেখা
fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"*-._".contains(&b) { char::from(b).to_string() } else if b == b' ' { "+".into() } else { format!("%{b:02X}") }).collect()
}

impl Store {
    pub fn from_env() -> Option<Store> {
        let get = |k: &str| var(k).ok().filter(|v| !v.is_empty());
        let staging = ["APP_ENV", "NODE_ENV"].iter().any(|k| get(k).is_some_and(|v| v.trim().eq_ignore_ascii_case("staging")));
        // staging-এ আসল গেটওয়ে কখনো নয় (utils/stagingGuard.js)
        let live = get("SSLCZ_IS_LIVE").as_deref() == Some("true") && !staging;
        let mut roots = RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let tls = ClientConfig::builder_with_provider(provider).with_safe_default_protocol_versions().ok()?.with_root_certificates(roots).with_no_client_auth();
        Some(Store {
            id: get("SSLCZ_STORE_ID")?,
            password: get("SSLCZ_STORE_PASSWD")?,
            host: if live { "securepay.sslcommerz.com" } else { "sandbox.sslcommerz.com" },
            fake: get("SSLCZ_FAKE_PORT").filter(|_| get("NODE_ENV").as_deref() == Some("development")).and_then(|p| p.parse().ok()),
            wait: Duration::from_millis(get("SSLCZ_TIMEOUT_MS").and_then(|v| v.trim().parse().ok()).filter(|n| *n > 0).unwrap_or(15000)),
            tls: Arc::new(tls),
        })
    }
    /// লগে শুধু কারণ, ঠিকানা নয়: ঠিকানায় স্টোরের পাসওয়ার্ড থাকে
    async fn validate(&self, val_id: &str) -> Option<Value> {
        let path = format!("/validator/api/validationserverAPI.php?val_id={}&store_id={}&store_passwd={}&format=json", encode(val_id), encode(&self.id), encode(&self.password));
        let ask = async {
            let bad = |e: &dyn std::fmt::Display| e.to_string();
            if let Some(port) = self.fake {
                let tcp = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.map_err(|e| bad(&e))?;
                return self.fetch(tcp, &path).await;
            }
            let tcp = tokio::net::TcpStream::connect((self.host, 443)).await.map_err(|e| bad(&e))?;
            let name = ServerName::try_from(self.host).map_err(|e| bad(&e))?;
            let tls = tokio_rustls::TlsConnector::from(self.tls.clone()).connect(name, tcp).await.map_err(|e| bad(&e))?;
            self.fetch(tls, &path).await
        };
        match tokio::time::timeout(self.wait, ask).await {
            Ok(Ok(v)) => Some(v),
            Ok(Err(e)) => {
                eprintln!("[gateway] sslcommerz: {e}");
                None
            }
            Err(_) => {
                eprintln!("[gateway] sslcommerz: সময়মতো সাড়া দেয়নি");
                None
            }
        }
    }
    async fn fetch(&self, io: impl tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static, path: &str) -> Result<Value, String> {
        let (mut send, line) = hyper::client::conn::http1::handshake(TokioIo::new(io)).await.map_err(|e| e.to_string())?;
        tokio::spawn(line);
        let req = Request::get(path).header("host", self.host).header("accept", "*/*").header("user-agent", "node").body(full("")).map_err(|_| "ঠিকানা".to_string())?;
        let res = send.send_request(req).await.map_err(|e| e.to_string())?;
        if !res.status().is_success() {
            return Err(format!("HTTP {}", res.status().as_u16()));
        }
        let body = Limited::new(res.into_body(), 256 * 1024).collect().await.map_err(|e| e.to_string())?.to_bytes();
        serde_json::from_slice(&body).map_err(|_| "উত্তর JSON নয়".into())
    }
}

#[derive(PartialEq, Debug)]
enum Verdict {
    Paid,
    Failed,
    /// অমিল বা অস্পষ্ট: pending থাকে
    Unsure,
}
/// services/paymentVerification.js; amount = অনুরোধের টাকা
fn judge(v: &Value, tran: &str, amount: f64, production: bool) -> Verdict {
    let word = |k: &str| v.get(k).filter(|x| livo_core::js::truthy(x)).map(livo_core::js::string);
    let ours = word("tran_id").or_else(|| word("tranId")).is_some_and(|t| t == tran);
    let raw = v.get("amount").filter(|a| !a.is_null()).or_else(|| v.get("currency_amount"));
    let given = raw.filter(|a| !a.is_null() && *a != "").and_then(|a| to_number(Some(a))).filter(|n| n.is_finite());
    let round = |n: f64| (n + 0.5).floor();
    let same = given.is_some_and(|g| amount.is_finite() && round(g) == round(amount));
    let currency = word("currency_type").or_else(|| word("currency")).map_or(!production, |c| c.to_uppercase() == "BDT");
    let status = v["status"].as_str().unwrap_or("");
    if matches!(status, "VALID" | "VALIDATED") && same && ours && currency {
        Verdict::Paid
    } else if ours && matches!(status.to_uppercase().as_str(), "FAILED" | "CANCELLED" | "EXPIRED") {
        Verdict::Failed
    } else {
        Verdict::Unsure
    }
}

impl Reads {
    /// দ্বিতীয় মান: Node-এর ভাগ (রেফারেল)
    pub async fn ipn(&self, req: &Parts, body: &[u8], ip: IpAddr) -> Option<(Response<Body>, Option<Value>)> {
        let store = self.store.as_ref()?;
        let h = &req.headers;
        // গেটওয়ের সার্ভার কুকি বা Origin পাঠায় না
        (!h.contains_key("cookie") && !h.contains_key("origin")).then_some(())?;
        (h.get("content-type")?.to_str().ok()?.split(';').next()?.trim() == "application/x-www-form-urlencoded").then_some(())?;
        let p = pairs(std::str::from_utf8(body).ok()?)?;
        let text = |k: &str| p.get(k).and_then(Value::as_str).filter(|v| !v.is_empty());
        let tran = text("tran_id")?;
        let find = "SELECT id, amount::text FROM payment_requests WHERE gateway_tran_id = $1 AND type = 'deposit' AND status = 'pending'";
        let row = self.db.get().await?.query_opt(find, &[&tran]).await.noted()?;
        let quota = (&GUEST, self.general.hit(Who::ip(ip), &GUEST)?);
        let mut told = None;
        let mut sure = true;
        if let Some(r) = row {
            let (id, amount): (i32, String) = (r.try_get(0).noted()?, r.try_get(1).noted()?);
            let val = text("val_id")?;
            let v = store.validate(val).await?;
            let verdict = judge(&v, tran, amount.parse().ok()?, self.production);
            if verdict != Verdict::Unsure {
                let mut db = self.db.get().await?;
                let tx = db.transaction().await.noted()?;
                let desk = Desk { tx: &tx, tz: &self.business_tz };
                if let Some(a) = desk.locked(id).await? {
                    let failed = verdict == Verdict::Failed;
                    let sql = "UPDATE payment_requests SET gateway_val_id = $1, gateway_response = $2, status = CASE WHEN $4 THEN 'rejected' ELSE status END, updated_at = CASE WHEN $4 THEN NOW() ELSE updated_at END WHERE id = $3";
                    tx.execute(sql, &[&val, &v, &id, &failed]).await.noted()?;
                    if !failed {
                        desk.credit(&a).await?;
                        told = Some(json!({ "kind": "gateway", "id": id }));
                    }
                    // ফল জানা না গেলে ৫০০: গেটওয়ে আবার পাঠায়, তখন সারি দেখে ঠিক হয়
                    sure = tx.commit().await.noted().is_some();
                }
            }
        }
        if !sure {
            return Some((broken(), None));
        }
        let r = Reply { content_type: "text/plain; charset=utf-8", ..Reply::json("OK".into()) };
        Some((self.reply(h, r, None, None, quota).unwrap_or_else(broken), told))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdicts() {
        let v = |x: Value| judge(&x, "T1", 500.0, true);
        assert_eq!(v(json!({ "status": "VALID", "tran_id": "T1", "amount": "500.00", "currency_type": "BDT" })), Verdict::Paid);
        for bad in [
            json!({ "status": "VALID", "tran_id": "T1", "amount": "50.00", "currency_type": "BDT" }),
            json!({ "status": "VALID", "tran_id": "T2", "amount": "500.00", "currency_type": "BDT" }),
            json!({ "status": "VALID", "tran_id": "T1", "amount": "500.00", "currency_type": "USD" }),
            json!({ "status": "VALID", "tran_id": "T1", "amount": "500.00" }),
            json!({ "status": "valid", "tran_id": "T1", "amount": "500.00", "currency": "BDT" }),
            json!({ "status": "FAILED", "tran_id": "T2" }),
            json!({ "status": "INVALID_TRANSACTION" }),
        ] {
            assert_eq!(v(bad.clone()), Verdict::Unsure, "{bad}");
        }
        assert_eq!(v(json!({ "status": "failed", "tran_id": "T1" })), Verdict::Failed);
        assert_eq!(encode("a b&ক*"), "a+b%26%E0%A6%95*");
    }
}
