//! SSLCommerz-এর IPN (routes/payment.js /sslcommerz/ipn): গেটওয়ের কাছে যাচাই করে ডিপোজিট জমা।
//!
//! যাচাই আগে, তারপর সারি লক করে আবার দেখা হয় pending আছে কি না; তাই ধীর গেটওয়ে ডাটাবেস আটকে রাখে না আর একই টাকা দুবার জমা হয় না।
//! টাকা দেওয়া শুরু (payments.rs Pay::Gateway) ও ব্রাউজারের ফেরাও এখানে। None = কিছুই হয়নি, কারণটা turned.rs জানায়।
use http_body_util::{BodyExt, Limited};
use hyper::http::request::Parts;
use hyper::{Request, Response, StatusCode};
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
use crate::limits::{Who, GUEST, USER};
use crate::matches::to_number;
use crate::reads::{broken, Reads, Reply};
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
    /// আটকে থাকা ডিপোজিটের ফল (services/gatewayReconcile.js): খোঁজ না পাওয়া আর শেষ না করা চেষ্টাও বাতিল
    pub fn settled(&self, v: &Value, amount: f64) -> Verdict {
        let status = v["status"].as_str().unwrap_or("").to_uppercase();
        let round = |n: f64| (n + 0.5).floor();
        let same = paid_amount(v).is_some_and(|g| round(g) == round(amount));
        let currency = v["currency"].as_str().map_or_else(|| var("NODE_ENV").as_deref() != Ok("production"), |c| c.to_uppercase() == "BDT");
        match status.as_str() {
            "VALID" | "VALIDATED" if same && currency => Verdict::Paid,
            "NOT_FOUND" | "FAILED" | "EXPIRED" | "CANCELLED" | "UNATTEMPTED" => Verdict::Failed,
            _ => Verdict::Unsure,
        }
    }
    /// লগে শুধু কারণ, ঠিকানা নয়: ঠিকানায় স্টোরের পাসওয়ার্ড থাকে
    async fn validate(&self, val_id: &str) -> Option<Value> {
        self.ask(&format!("/validator/api/validationserverAPI.php?val_id={}&store_id={}&store_passwd={}&format=json", encode(val_id), encode(&self.id), encode(&self.password)), None).await
    }
    /// sslcommerz.js validateByTransactionId
    pub async fn by_transaction(&self, tran: &str) -> Option<Value> {
        let raw = self.ask(&format!("/validator/api/merchantTransIDvalidationAPI.php?tran_id={}&store_id={}&store_passwd={}&format=json", encode(tran), encode(&self.id), encode(&self.password)), None).await?;
        let Some(e) = raw["element"].as_array().and_then(|l| l.first()).filter(|e| e.is_object()) else { return Some(json!({ "status": "NOT_FOUND", "amount": null, "raw": raw })) };
        let word = |k: &str| e.get(k).filter(|v| livo_core::js::truthy(v)).cloned();
        let mut out = json!({ "amount": paid_amount(e).map(livo_core::js::num), "currency": word("currency_type").or_else(|| word("currency")), "raw": raw });
        if let Some(s) = e.get("status") {
            out["status"] = s.clone();
        }
        Some(out)
    }
    /// sslcommerz.js initPayment; ফেরত: যে পাতায় ইউজার টাকা দেবে
    pub async fn begin(&self, base: &str, tran: &str, amount: i64, user: &Value) -> Option<String> {
        let who = |k: &str, usual: &str| user[k].as_str().filter(|v| !v.is_empty()).unwrap_or(usual).to_string();
        let back = |p: &str| format!("{base}/payment/sslcommerz/{p}");
        let list = [
            ("store_id", self.id.clone()), ("store_passwd", self.password.clone()), ("total_amount", amount.to_string()), ("currency", "BDT".into()), ("tran_id", tran.into()),
            ("success_url", back("success")), ("fail_url", back("fail")), ("cancel_url", back("cancel")), ("ipn_url", back("ipn")), ("shipping_method", "NO".into()),
            ("product_name", "Bet420 BDT".into()), ("product_category", "Gaming".into()), ("product_profile", "general".into()), ("cus_name", who("username", "Bet420 User")),
            ("cus_email", who("email", "user@bet420.app")), ("cus_add1", "Dhaka".into()), ("cus_city", "Dhaka".into()), ("cus_postcode", "1000".into()), ("cus_country", "Bangladesh".into()),
            ("cus_phone", who("phone", "01700000000")), ("num_of_item", "1".into()),
        ];
        let body = list.iter().map(|(k, v)| format!("{k}={}", encode(v))).collect::<Vec<_>>().join("&");
        let v = self.ask("/gwprocess/v4/api.php", Some(body)).await?;
        if v["status"] != "SUCCESS" {
            eprintln!("[gateway] sslcommerz init: {}", v["failedreason"].as_str().unwrap_or("সেশন শুরু করা যায়নি"));
            return None;
        }
        let url = v["GatewayPageURL"].as_str()?;
        let safe = (url.starts_with("https://") || (self.fake.is_some() && url.starts_with("http://"))) && url.bytes().all(|b| (0x21..0x7f).contains(&b) && !b"<>\"'`\\".contains(&b));
        safe.then(|| url.to_string())
    }
    async fn ask(&self, path: &str, form: Option<String>) -> Option<Value> {
        let ask = async {
            let bad = |e: &dyn std::fmt::Display| e.to_string();
            if let Some(port) = self.fake {
                let tcp = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.map_err(|e| bad(&e))?;
                return self.fetch(tcp, path, form).await;
            }
            let tcp = tokio::net::TcpStream::connect((self.host, 443)).await.map_err(|e| bad(&e))?;
            let name = ServerName::try_from(self.host).map_err(|e| bad(&e))?;
            let tls = tokio_rustls::TlsConnector::from(self.tls.clone()).connect(name, tcp).await.map_err(|e| bad(&e))?;
            self.fetch(tls, path, form).await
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
    async fn fetch(&self, io: impl tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static, path: &str, form: Option<String>) -> Result<Value, String> {
        let (mut send, line) = hyper::client::conn::http1::handshake(TokioIo::new(io)).await.map_err(|e| e.to_string())?;
        tokio::spawn(line);
        let mut req = Request::builder().method(if form.is_some() { "POST" } else { "GET" }).uri(path).header("host", self.host).header("accept", "*/*").header("user-agent", "node");
        if form.is_some() {
            req = req.header("content-type", "application/x-www-form-urlencoded");
        }
        let req = req.body(full(form.unwrap_or_default())).map_err(|_| "ঠিকানা".to_string())?;
        let res = send.send_request(req).await.map_err(|e| e.to_string())?;
        if !res.status().is_success() {
            return Err(format!("HTTP {}", res.status().as_u16()));
        }
        let body = Limited::new(res.into_body(), 256 * 1024).collect().await.map_err(|e| e.to_string())?.to_bytes();
        serde_json::from_slice(&body).map_err(|_| "উত্তর JSON নয়".into())
    }
}

#[derive(PartialEq, Debug)]
pub enum Verdict {
    Paid,
    Failed,
    /// অমিল বা অস্পষ্ট: pending থাকে
    Unsure,
}
/// services/paymentVerification.js storeAmountOf
fn paid_amount(v: &Value) -> Option<f64> {
    let raw = v.get("amount").filter(|a| !a.is_null()).or_else(|| v.get("currency_amount"));
    raw.filter(|a| !a.is_null() && *a != "").and_then(|a| to_number(Some(a))).filter(|n| n.is_finite())
}
/// services/paymentVerification.js; amount = অনুরোধের টাকা
fn judge(v: &Value, tran: &str, amount: f64, production: bool) -> Verdict {
    let word = |k: &str| v.get(k).filter(|x| livo_core::js::truthy(x)).map(livo_core::js::string);
    let ours = word("tran_id").or_else(|| word("tranId")).is_some_and(|t| t == tran);
    let given = paid_amount(v);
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
    /// দ্বিতীয় মান: পরের ভাগ (রেফারেল)। যাচাই না হলে ৫০০, তখন গেটওয়ে আবার পাঠায়
    pub async fn ipn(&self, req: &Parts, body: &[u8], ip: IpAddr) -> Option<(Response<Body>, Option<Value>)> {
        let h = &req.headers;
        let quota = (&GUEST, self.general.hit(Who::ip(ip), &GUEST)?);
        let p = given(h, body);
        let text = |k: &str| p[k].as_str().filter(|v| !v.is_empty());
        let work = async {
            let Some(tran) = text("tran_id") else { return Some(None) };
            let find = "SELECT id, amount::text FROM payment_requests WHERE gateway_tran_id = $1 AND type = 'deposit' AND status = 'pending'";
            let Some(r) = self.money.get().await?.query_opt(find, &[&tran]).await.noted()? else { return Some(None) };
            let (id, amount): (i32, String) = (r.try_get(0).noted()?, r.try_get(1).noted()?);
            let val = text("val_id")?;
            let v = self.store.as_ref()?.validate(val).await?;
            let verdict = judge(&v, tran, amount.parse().ok()?, self.production);
            if verdict == Verdict::Unsure {
                return Some(None);
            }
            let mut db = self.money.get().await?;
            let tx = db.transaction().await.noted()?;
            let desk = Desk { tx: &tx, tz: &self.business_tz };
            let Some(a) = desk.locked(id).await? else { return Some(None) };
            let failed = verdict == Verdict::Failed;
            let sql = "UPDATE payment_requests SET gateway_val_id = $1, gateway_response = $2, status = CASE WHEN $4 THEN 'rejected' ELSE status END, updated_at = CASE WHEN $4 THEN NOW() ELSE updated_at END WHERE id = $3";
            tx.execute(sql, &[&val, &v, &id, &failed]).await.noted()?;
            if !failed {
                desk.credit(&a).await?;
            }
            tx.commit().await.noted()?;
            Some((!failed).then(|| json!({ "kind": "gateway", "id": id })))
        };
        let done = work.await;
        let (code, line) = if done.is_some() { (200, "OK") } else { (500, "Internal Server Error") };
        let r = Reply { status: hyper::StatusCode::from_u16(code).ok()?, content_type: "text/plain; charset=utf-8", ..Reply::json(line.into()) };
        let mut r = self.reply(h, r, None, None, quota).unwrap_or_else(broken);
        if h.get("origin").is_some_and(|o| !self.origins.iter().any(|x| o == x.as_str())) {
            foreign(&mut r);
        }
        Some((r, done.flatten()))
    }
}
/// গেটওয়ের পাঠানো ঘরগুলো; অন্য রকম কিছু এলে ফাঁকা
fn given(h: &hyper::HeaderMap, body: &[u8]) -> Value {
    let kind = h.get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("");
    crate::desk::Fields::read(kind, body).map_or_else(|| json!({}), crate::desk::Fields::whole)
}

/// অচেনা সাইট থেকে আসা অনুরোধের উত্তরে Node-এর cors কিছু বসায় না
pub fn foreign(r: &mut Response<Body>) {
    r.headers_mut().remove("access-control-allow-credentials");
    let vary = if r.headers().contains_key("location") { "Accept, Accept-Encoding" } else { "Accept-Encoding" };
    r.headers_mut().insert("vary", hyper::header::HeaderValue::from_static(vary));
}

/// গেটওয়ে থেকে ইউজারের ব্রাউজার যে তিন ঠিকানায় ফেরে
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Return {
    Success,
    Fail,
    Cancel,
}
impl Return {
    pub fn find(path: &str) -> Option<Return> {
        Some(match path.strip_prefix("/payment/sslcommerz/")? {
            "success" => Return::Success,
            "fail" => Return::Fail,
            "cancel" => Return::Cancel,
            _ => return None,
        })
    }
}

impl Reads {
    /// অন্য সাইট থেকে POST, তাই ব্রাউজার লগইনের কুকি পাঠায় না (SameSite=Lax); পাঠালে সেই সেশনেই বার্তা।
    /// "ব্যর্থ" বললেও গেটওয়েকে জিজ্ঞেস করে নিশ্চিত হওয়ার পরেই বাতিল।
    pub async fn returned(&self, what: Return, req: &Parts, body: &[u8], ip: IpAddr) -> Option<(Response<Body>, Option<Value>)> {
        let h = &req.headers;
        let away = h.get("origin").is_some_and(|o| !self.origins.iter().any(|x| o == x.as_str()));
        let p = given(h, body);
        let text = |k: &str| p[k].as_str().filter(|v| !v.is_empty());
        // গেটওয়ে ধীর হলে ডাটাবেস সংযোগ আটকে থাকে না, তাই প্রতিবার আলাদা
        let session = self.sessions.load(h, &*self.db.get().await?).await?;
        let says = self.texts.get(crate::session::is_english(session.as_ref(), h))?;
        let accept = h.get("accept").and_then(|v| v.to_str().ok()).unwrap_or("");
        let user = session.as_ref().and_then(|s| s.user.as_ref()).map(|u| u.id);
        let (who, limit) = user.map_or_else(|| (Who::ip(ip), &GUEST), |id| (Who::User(id), &USER));
        // বাকি সব পথে turned.rs ৪২৯ দেয়, এই ঠিকানাগুলো সে ধরে না
        let quota = match self.general.count(who, limit)? {
            Ok(q) => (limit, q),
            Err(reset) => {
                let r = Reply { status: StatusCode::TOO_MANY_REQUESTS, content_type: "text/html; charset=utf-8", ..Reply::json("Too many requests, please try again later.".into()) };
                return Some((self.reply(h, r, crate::assets::accepted(h).flatten(), None, (limit, (0, reset)))?, None));
            }
        };
        let mut told = None;
        let (deposit, history) = ("/payment/deposit", "/payment/history");
        let work = async {
            let Some(tran) = text("tran_id") else { return Some(Err((deposit, "payment_transaction_not_found"))) };
            let row = self.db.get().await?.query_opt("SELECT id, amount::text, status = 'pending' AND type = 'deposit' FROM payment_requests WHERE gateway_tran_id = $1", &[&tran]).await.noted()?;
            let row = match row {
                Some(r) => Some((r.try_get::<_, i32>(0).noted()?, r.try_get::<_, String>(1).noted()?, r.try_get::<_, Option<bool>>(2).noted()? == Some(true))),
                None => None,
            };
            if what != Return::Success {
                if let (Some((id, _, true)), Some(store)) = (row, &self.store) {
                    if let Some(v) = store.by_transaction(tran).await.filter(|v| v["status"] != "VALID" && v["status"] != "VALIDATED") {
                        self.db.get().await?.execute("UPDATE payment_requests SET status = 'rejected', gateway_response = $2, updated_at = NOW() WHERE id = $1 AND status = 'pending'", &[&id, &v]).await.noted();
                    }
                }
                return Some(Ok((deposit, None)));
            }
            let (id, amount) = match row {
                None => return Some(Err((deposit, "payment_transaction_not_found"))),
                Some((_, _, false)) => return Some(Ok((history, None))),
                Some((id, amount, true)) => (id, amount),
            };
            let val = text("val_id")?;
            let v = self.store.as_ref()?.validate(val).await?;
            let verdict = judge(&v, tran, amount.parse().ok()?, self.production);
            let mut db = self.db.get().await?;
            let tx = db.transaction().await.noted()?;
            let desk = Desk { tx: &tx, tz: &self.business_tz };
            // এর মধ্যে IPN মিটিয়ে দিয়ে থাকলে শুধু ইতিহাসের পাতা
            let Some(a) = desk.locked(id).await? else { return Some(Ok((history, None))) };
            let paid = verdict == Verdict::Paid;
            let sql = "UPDATE payment_requests SET gateway_val_id = $1, gateway_response = $2, status = CASE WHEN $4 THEN 'rejected' ELSE status END, updated_at = CASE WHEN $5 THEN updated_at ELSE NOW() END WHERE id = $3";
            tx.execute(sql, &[&val, &v, &id, &(verdict == Verdict::Failed), &paid]).await.noted()?;
            if paid {
                desk.credit(&a).await?;
            }
            tx.commit().await.noted()?;
            Some(match verdict {
                Verdict::Paid => {
                    told = Some(json!({ "kind": "gateway", "id": id }));
                    Ok((history, Some(says.with("payment_deposit_success_amount", &a.amount))))
                }
                Verdict::Failed => Err((deposit, "payment_failed")),
                Verdict::Unsure => Ok((history, Some(says.get("payment_verification_pending")))),
            })
        };
        // ফল জানা না গেলে সারি pending-ই থাকে; IPN বা নিয়মিত যাচাই পরে মেটায়
        let (to, flash): (&str, Option<(&str, String)>) = match (work.await, what) {
            (_, Return::Fail) => (deposit, Some(("error", says.get("payment_failed")))),
            (_, Return::Cancel) => (deposit, Some(("error", says.get("payment_cancelled")))),
            (Some(Ok((to, say))), _) => (to, say.map(|s| ("success", s))),
            (Some(Err((to, key))), _) => (to, Some(("error", says.get(key)))),
            (None, _) => (deposit, Some(("error", says.get("payment_error_contact_support")))),
        };
        let flash = flash.as_ref().map(|(k, m)| (*k, m.as_str()));
        let Some(db) = self.db.get().await else { return Some((broken(), told)) };
        // টাকা মিটে গেছে; সেশন না বানানো গেলে শুধু বার্তাটা দেখা যায় না
        let session = match (session, flash) {
            (Some(s), _) => {
                let coins: Option<String> = match (user, &told) {
                    (Some(id), Some(_)) => db.query_opt("SELECT coins::text FROM users WHERE id = $1", &[&id]).await.noted().flatten().and_then(|r| r.try_get(0).ok()),
                    _ => None,
                };
                self.sessions.remember(&s, flash, coins.as_deref(), &db).await;
                Some(s)
            }
            (None, Some((kind, say))) => self.sessions.guest(&db, None, &json!({ "flash": { kind: [say] } })).await,
            _ => None,
        };
        let mut r = self.reply(h, Reply::found(to.into(), accept), None, session.as_ref(), quota).unwrap_or_else(broken);
        if away {
            foreign(&mut r);
        }
        Some((r, told))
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
