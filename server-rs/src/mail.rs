//! ইমেইল পাঠানো (services/email.js): Brevo-র চাবি থাকলে তাদের API, নইলে SMTP (৫৮৭-এ STARTTLS ছাড়া পাসওয়ার্ড যায় না)।
use lettre::message::{header::ContentType, Mailbox};
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::{Tls, TlsParameters};
use lettre::{Address, AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use livo_core::js;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;

use crate::db::Db;
use crate::pg::first;
use crate::vendor::{self, How};
use crate::web::Call;

fn env(k: &str) -> Option<String> {
    std::env::var(k).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}
fn wait(usual: u64) -> Duration {
    Duration::from_millis(env("EMAIL_TIMEOUT_MS").and_then(|v| v.parse().ok()).filter(|n| *n > 0).unwrap_or(usual))
}
fn user() -> Option<String> {
    env("SMTP_USER").or_else(|| env("EMAIL_USER"))
}
fn from() -> Option<String> {
    env("MAIL_FROM").or_else(user)
}
/// যে ভাবেই বসানো থাকুক, Brevo-র API চাবি
fn brevo() -> Option<String> {
    env("BREVO_API_KEY").or_else(|| env("SMTP_PASS").filter(|p| p.starts_with("xkeysib-")))
}

fn frame(wide: u32, body: &str) -> String {
    format!("\n      <div style=\"font-family:sans-serif;max-width:{wide}px;margin:auto;padding:20px;border:1px solid #eee;border-radius:10px\">\n        <h2 style=\"color:#e53e3e\">BET420</h2>\n{body}      </div>\n    ")
}
fn button(url: &str, text: &str) -> String {
    format!("        <p style=\"text-align:center;margin:24px 0\">\n          <a href=\"{url}\" style=\"background:#e53e3e;color:#fff;text-decoration:none;padding:12px 28px;border-radius:8px;font-weight:bold;display:inline-block\">{text}</a>\n        </p>\n")
}
pub fn bangla(s: &str) -> String {
    s.chars().map(|c| c.to_digit(10).and_then(|d| char::from_u32('০' as u32 + d)).unwrap_or(c)).collect()
}
/// "৭ জানু, ২০২৬, ৭:০৫ AM"; ব্যবসার সময়ে
fn moment(at: &str) -> String {
    const MONTHS: [&str; 12] = ["জানু", "ফেব", "মার্চ", "এপ্রি", "মে", "জুন", "জুল", "আগ", "সেপ", "অক্টো", "নভে", "ডিসে"];
    let p: Vec<&str> = at.split(' ').collect();
    let [day, month, year, clock, half] = p[..] else { return String::new() };
    let month = month.parse::<usize>().ok().and_then(|m| MONTHS.get(m.wrapping_sub(1))).unwrap_or(&"");
    format!("{} {month}, {}, {} {half}", bangla(day), bangla(year), bangla(clock))
}
/// (বিষয়, HTML)
fn letter(p: &Value, at: &str) -> Result<(&'static str, String), String> {
    let text = |k: &str| if p[k].is_null() { "undefined".to_string() } else { js::string(&p[k]) };
    let or = |k: &str, usual: &str| p[k].as_str().filter(|v| !v.is_empty()).unwrap_or(usual).to_string();
    Ok(match p["kind"].as_str().unwrap_or("") {
        "otp" => (
            "BET420 - আপনার OTP কোড",
            frame(400, &format!("        <p>আপনার OTP কোড:</p>\n        <h1 style=\"color:#e53e3e;letter-spacing:10px\">{}</h1>\n        <p>এই কোড ৫ মিনিটের মধ্যে ব্যবহার করুন।</p>\n", text("otp"))),
        ),
        "password_reset" => {
            let given = crate::purse::num(&p["ttlMinutes"]);
            let minutes = if given > 0.0 { given.floor() } else { f64::from(crate::recover::link_minutes()) };
            let body = format!(
                "        <p>আপনার অ্যাকাউন্টের পাসওয়ার্ড রিসেট করার অনুরোধ পাওয়া গেছে।</p>\n        <p>নিচের বাটনে ক্লিক করে নতুন পাসওয়ার্ড সেট করুন:</p>\n{}        <p style=\"font-size:13px;color:#666\">এই লিঙ্কটি মাত্র {} মিনিট কার্যকর থাকবে এবং একবারই ব্যবহার করা যাবে। আপনি যদি এই অনুরোধ না করে থাকেন, তাহলে এই ইমেইলটি উপেক্ষা করুন — আপনার পাসওয়ার্ড অপরিবর্তিত থাকবে।</p>\n",
                button(&text("resetUrl"), "পাসওয়ার্ড রিসেট করুন"),
                bangla(&js::num_str(minutes))
            );
            ("BET420 - পাসওয়ার্ড রিসেট", frame(420, &body))
        }
        "password_changed" => (
            "BET420 - পাসওয়ার্ড পরিবর্তন হয়েছে",
            "<div style=\"font-family:sans-serif;max-width:420px;margin:auto;padding:20px;border:1px solid #eee;border-radius:10px\"><h2 style=\"color:#e53e3e\">BET420</h2><p>আপনার অ্যাকাউন্টের পাসওয়ার্ড পরিবর্তন করা হয়েছে এবং আগের সব সেশন বন্ধ করা হয়েছে।</p><p style=\"font-size:13px;color:#666\">আপনি যদি এটা না করে থাকেন, সঙ্গে সঙ্গে সাপোর্টে যোগাযোগ করুন।</p></div>".into(),
        ),
        "verification" => {
            let body = format!("        <p>আপনার অ্যাকাউন্টের ইমেইল ভেরিফাই করতে নিচের বাটনে ক্লিক করুন:</p>\n{}        <p style=\"font-size:13px;color:#666\">এই লিঙ্কটি ২৪ ঘণ্টার জন্য কার্যকর থাকবে। আপনি যদি এই অ্যাকাউন্ট না খুলে থাকেন, তাহলে এই ইমেইলটি উপেক্ষা করুন।</p>\n", button(&text("verifyUrl"), "ইমেইল ভেরিফাই করুন"));
            ("BET420 - আপনার ইমেইল ভেরিফাই করুন", frame(420, &body))
        }
        "new_device" => {
            let row = |k: &str, v: &str| format!("          <tr><td style=\"padding:4px 0;color:#888\">{k}</td><td style=\"padding:4px 0;font-weight:bold\">{v}</td></tr>\n");
            let table: String = [row("ডিভাইস", &or("deviceName", "অজানা")), row("IP ঠিকানা", &or("ip", "অজানা")), row("আনুমানিক স্থান", &or("location", "অজানা")), row("সময়", &moment(at))].concat();
            let body = format!(
                "        <p>প্রিয় {},</p>\n        <p>আপনার অ্যাকাউন্টে একটা নতুন ডিভাইস থেকে লগইন হয়েছে:</p>\n        <table style=\"width:100%;font-size:14px;color:#333;margin:16px 0;border-collapse:collapse\">\n{table}        </table>\n        <p style=\"font-size:13px;color:#666\">এটা যদি আপনি না করে থাকেন, অবিলম্বে আপনার পাসওয়ার্ড পরিবর্তন করুন এবং 2FA চালু করুন।</p>\n",
                or("username", "")
            );
            ("BET420 - নতুন ডিভাইস থেকে লগইন শনাক্ত হয়েছে", frame(440, &body))
        }
        k => return Err(format!("অজানা email job kind: \"{k}\"")),
    })
}

/// কিউর একটা মেইল সত্যিই পাঠানো
pub async fn deliver(db: &Arc<Db>, tz: &str, p: &Value) -> Result<(), String> {
    let to = p["to"].as_str().filter(|t| !t.is_empty()).ok_or("email job payload-এ \"to\" নেই")?.to_string();
    let at = if p["kind"] == "new_device" {
        let read = async { first(&**db.get().await?, "SELECT to_char($1::text::timestamptz AT TIME ZONE $2::text, 'FMDD FMMM YYYY FMHH12:MI AM') AS at", &[&p["time"].as_str()?, &tz]).await };
        read.await.unwrap_or_default()["at"].as_str().unwrap_or("").to_string()
    } else {
        String::new()
    };
    let mut p = std::borrow::Cow::Borrowed(p);
    if let (Some("password_reset"), Some(user)) = (p["kind"].as_str(), p["user"].as_i64()) {
        let Some(url) = crate::recover::mint(db, user as i32, &to, p["asked"].as_i64().unwrap_or(0)).await? else { return Ok(()) };
        p.to_mut()["resetUrl"] = url.into();
    }
    let (subject, html) = letter(&p, &at)?;
    out(db, &to, subject, &html).await
}
/// তৈরি একটা মেইল পাঠানো
pub async fn out(db: &Arc<Db>, to: &str, subject: &str, html: &str) -> Result<(), String> {
    let api = service();
    let (way, least) = if let Some(s) = &api { (format!("{}-api", s.name), wait(10_000)) } else { ("smtp".into(), wait(5000) * 3) };
    let how = How { name: "email", breaker: true, wait_ms: vendor::wait_ms("email").max(least.as_millis() as u64) };
    if api.is_none() && env("EMAIL_API").is_some() {
        return Err("EMAIL_API দেওয়া, কিন্তু নামটা অচেনা, বা EMAIL_API_KEY/EMAIL_API_URL নেই বা ভুল (docs/EMAIL.md)".into());
    }
    let sent = vendor::guarded(db, how, async { if let Some(s) = &api { s.send(to, subject, html).await } else { smtp(to, subject, html.to_string()).await } }).await;
    match sent {
        Ok(_) => {
            println!("[email] sent via {way}: \"{subject}\"");
            Ok(())
        }
        Err(f) => {
            eprintln!("[email] send failed via {way}: {} {}", f.code, f.text);
            Err(f.text)
        }
    }
}
/// SMS (services/sms.js); গেটওয়ে বসানো না থাকলে "পাঠানো হয়েছে" বলা হয় না
pub async fn text(db: &Arc<Db>, to: &str, message: &str) -> Value {
    let no = |more: Value, why: String| {
        let mut v = json!({ "ok": false, "simulated": false, "message": why, "success": false });
        if let (Some(v), Some(m)) = (v.as_object_mut(), more.as_object()) {
            v.extend(m.clone());
        }
        v
    };
    let (Some(url), Some(key)) = (env("SMS_API_URL"), env("SMS_API_KEY")) else {
        return no(json!({ "simulated": true, "code": "SMS_NOT_CONFIGURED" }), "SMS গেটওয়ে কনফিগার করা নেই — বার্তা পাঠানো হয়নি (SMS_API_URL/SMS_API_KEY সেট করুন)".into());
    };
    let how = How { name: "sms", breaker: true, wait_ms: vendor::wait_ms("sms") };
    let c = Call { method: "POST", url, headers: vec![("content-type", "application/json".into()), ("authorization", format!("Bearer {key}"))], body: Some(json!({ "to": to, "message": message }).to_string()) };
    match vendor::guarded(db, how, async { c.send(None).await.map_err(|e| e.to_string()) }).await {
        Ok((status, _)) if (200..300).contains(&status) => json!({ "ok": true, "simulated": false, "message": "SMS পাঠানো হয়েছে", "success": true }),
        Ok((status, raw)) => no(json!({}), format!("SMS গেটওয়ে এরর ({status}): {}", String::from_utf8_lossy(&raw).chars().take(200).collect::<String>())),
        Err(f) if f.code == "CIRCUIT_OPEN" => no(json!({ "code": "SMS_CIRCUIT_OPEN" }), "SMS গেটওয়ে সাময়িকভাবে বন্ধ (circuit open) — কিছুক্ষণ পরে আবার চেষ্টা করুন".into()),
        Err(f) => no(json!({}), f.text),
    }
}
/// কোন সেবার API (EMAIL_API): brevo, resend, sendgrid বা google (নিজের Google Apps Script)। না দিলে আগের মতো Brevo-র চাবি দেখে
#[derive(Clone, PartialEq, Debug)]
struct Service {
    name: &'static str,
    key: String,
    /// শুধু google-এ: স্ক্রিপ্টের ঠিকানা
    url: String,
}
fn service() -> Option<Service> {
    let Some(name) = env("EMAIL_API") else { return brevo().map(|key| Service { name: "brevo", key, url: String::new() }) };
    let name = ["brevo", "resend", "sendgrid", "google"].into_iter().find(|n| name.eq_ignore_ascii_case(n))?;
    let key = env("EMAIL_API_KEY").or_else(|| brevo().filter(|_| name == "brevo"))?;
    let url = env("EMAIL_API_URL").unwrap_or_default();
    // চাবিটা যেন Google ছাড়া আর কোথাও না যায়
    (name != "google" || url.starts_with("https://script.google.com/macros/s/")).then_some(Service { name, key, url })
}
/// "নাম <ঠিকানা>" বা শুধু ঠিকানা → (নাম, ঠিকানা)
fn sender() -> Result<(String, String), String> {
    let given = from().ok_or("MAIL_FROM (যাচাই করা প্রেরক) সেট নেই")?;
    let name = env("MAIL_FROM_NAME").unwrap_or_else(|| "BET420".into());
    Ok((name, given.split_once('<').map_or(given.as_str(), |(_, r)| r.trim_end_matches('>')).trim().to_string()))
}
impl Service {
    fn host(&self, real: &str) -> String {
        crate::web::fake("BREVO_FAKE_PORT").map_or_else(|| real.into(), |p| format!("http://127.0.0.1:{p}"))
    }
    fn letter(&self, to: &str, subject: &str, html: &str) -> Result<Call, String> {
        let to: Vec<&str> = to.split(',').map(str::trim).filter(|e| !e.is_empty()).collect();
        let each = || to.iter().map(|e| json!({ "email": e })).collect::<Vec<_>>();
        let bearer = ("authorization", format!("Bearer {}", self.key));
        let (url, auth, body) = match self.name {
            "brevo" => {
                let (name, email) = sender()?;
                (format!("{}/v3/smtp/email", self.host("https://api.brevo.com")), ("api-key", self.key.clone()), json!({ "sender": { "name": name, "email": email }, "to": each(), "subject": subject, "htmlContent": html }))
            }
            "resend" => {
                let (name, email) = sender()?;
                (format!("{}/emails", self.host("https://api.resend.com")), bearer, json!({ "from": format!("{name} <{email}>"), "to": to, "subject": subject, "html": html }))
            }
            "sendgrid" => {
                let (name, email) = sender()?;
                (format!("{}/v3/mail/send", self.host("https://api.sendgrid.com")), bearer, json!({ "personalizations": [{ "to": each() }], "from": { "email": email, "name": name }, "subject": subject, "content": [{ "type": "text/html", "value": html }] }))
            }
            // Apps Script হেডার দেখে না, তাই চাবি বডিতে
            _ => (crate::web::fake("BREVO_FAKE_PORT").map_or_else(|| self.url.clone(), |p| format!("http://127.0.0.1:{p}/macros/s/x/exec")), ("x-livo", "1".into()), json!({ "key": self.key, "to": to.join(","), "subject": subject, "html": html, "name": env("MAIL_FROM_NAME").unwrap_or_else(|| "BET420".into()) })),
        };
        Ok(Call { method: "POST", url, headers: vec![auth, ("content-type", "application/json".into()), ("accept", "application/json".into())], body: Some(body.to_string()) })
    }
    async fn send(&self, to: &str, subject: &str, html: &str) -> Result<(u16, Vec<u8>), String> {
        let fail = |e: String| format!("{} API: {e}", self.label());
        let mut c = self.letter(to, subject, html)?;
        let body = c.body.take().unwrap_or_default();
        let (mut status, next, mut raw) = c.full(None, body.into()).await.map_err(fail)?;
        if self.name == "google" {
            // স্ক্রিপ্ট চলার পর ফলটা আরেক ঠিকানায় রাখা থাকে
            if let (302, Some(n)) = (status, next) {
                if !n.starts_with("https://script.googleusercontent.com/") && crate::web::fake("BREVO_FAKE_PORT").is_none() {
                    return Err(fail("অচেনা ঠিকানায় পাঠাচ্ছে; স্ক্রিপ্টের Deploy-এ \"Anyone\" আছে কি না দেখুন".into()));
                }
                (status, raw) = Call { method: "GET", url: n, headers: vec![("accept", "application/json".into())], body: None }.send(None).await.map_err(fail)?;
            }
            // ভুল হলেও স্ক্রিপ্ট ২০০ দেয়, আসল ফল ভেতরে
            let said = serde_json::from_slice::<Value>(&raw).unwrap_or_default();
            if said["ok"] != true {
                return Err(fail(format!("{status} {}", said["error"].as_str().unwrap_or("উত্তর বোঝা যায়নি")).chars().take(300).collect()));
            }
        }
        if (200..300).contains(&status) {
            return Ok((status, raw));
        }
        let said = serde_json::from_slice::<Value>(&raw).map_or_else(
            |_| String::from_utf8_lossy(&raw).into_owned(),
            |v| format!("{} {}", v["code"].as_str().or_else(|| v["name"].as_str()).unwrap_or(""), v["message"].as_str().or_else(|| v["errors"][0]["message"].as_str()).unwrap_or("")).trim().to_string(),
        );
        Err(format!("{} API {status}: {}", self.label(), said.chars().take(300).collect::<String>()))
    }
    fn label(&self) -> &'static str {
        match self.name {
            "brevo" => "Brevo",
            "resend" => "Resend",
            "sendgrid" => "SendGrid",
            _ => "Google",
        }
    }
    /// কিছু না পাঠিয়ে চাবিটা চলে কি না
    async fn reach(&self) -> Result<String, String> {
        let (url, auth) = match self.name {
            "brevo" => (format!("{}/v3/account", self.host("https://api.brevo.com")), ("api-key", self.key.clone())),
            "resend" => (format!("{}/domains", self.host("https://api.resend.com")), ("authorization", format!("Bearer {}", self.key))),
            "sendgrid" => (format!("{}/v3/scopes", self.host("https://api.sendgrid.com")), ("authorization", format!("Bearer {}", self.key))),
            _ => return Ok("script.google.com".into()),
        };
        match (Call { method: "GET", url, headers: vec![auth, ("accept", "application/json".into())], body: None }).send(None).await {
            Ok((s, _)) if (200..300).contains(&s) => Ok(format!("api.{}.com", self.name)),
            // Resend-এর শুধু-পাঠানোর চাবি আর কিছু দেখতে পারে না, কিন্তু চাবি ঠিক
            Ok((_, b)) if self.name == "resend" && String::from_utf8_lossy(&b).contains("restricted_api_key") => Ok("api.resend.com".into()),
            Ok((s, _)) => Err(format!("{} API {s}", self.label())),
            Err(e) => Err(format!("{} API: {e}", self.label())),
        }
    }
}
/// ইমেইল পাঠানোর পথ খোলা কি না, কিছু না পাঠিয়ে। None = বসানো নেই
pub async fn reach() -> Option<Result<String, String>> {
    if let Some(s) = service() {
        return Some(s.reach().await);
    }
    user().and(env("SMTP_PASS").or_else(|| env("EMAIL_PASS")))?;
    Some(async {
        let good = line()?.test_connection().await.map_err(|e| e.to_string())?;
        good.then(|| env("SMTP_HOST").unwrap_or_else(|| "smtp.gmail.com".into())).ok_or_else(|| "সংযোগ হয়নি".to_string())
    }.await)
}
async fn smtp(to: &str, subject: &str, html: String) -> Result<(u16, Vec<u8>), String> {
    let sender: Address = from().ok_or("MAIL_FROM সেট নেই")?.parse().map_err(|e| format!("MAIL_FROM: {e}"))?;
    let mut m = Message::builder().from(Mailbox::new(Some("BET420".into()), sender)).subject(subject);
    for t in to.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        m = m.to(t.parse().map_err(|e| format!("প্রাপক: {e}"))?);
    }
    let m = m.header(ContentType::TEXT_HTML).body(html).map_err(|e| e.to_string())?;
    line()?.send(m).await.map_err(|e| e.to_string())?;
    Ok((200, Vec::new()))
}
fn line() -> Result<AsyncSmtpTransport<Tokio1Executor>, String> {
    let port: u16 = env("SMTP_PORT").and_then(|v| v.parse().ok()).filter(|p| *p > 0).unwrap_or(587);
    let secure = env("SMTP_SECURE").map_or(port == 465, |v| v.eq_ignore_ascii_case("true"));
    let host = env("SMTP_HOST").unwrap_or_else(|| "smtp.gmail.com".into());
    let (Some(user), Some(pass)) = (user(), env("SMTP_PASS").or_else(|| env("EMAIL_PASS"))) else { return Err("Missing credentials for \"PLAIN\"".into()) };
    // যাচাই ছাড়া TLS শুধু নিজের কম্পিউটারের পরীক্ষায়
    let loose = std::env::var("NODE_ENV").as_deref() != Ok("production") && env("SMTP_TLS_REJECT_UNAUTHORIZED").is_some_and(|v| v.eq_ignore_ascii_case("false"));
    let tls = TlsParameters::builder(host.clone()).dangerous_accept_invalid_certs(loose).build().map_err(|e| e.to_string())?;
    Ok(AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&host)
        .port(port)
        .tls(if secure { Tls::Wrapper(tls) } else { Tls::Required(tls) })
        .credentials(Credentials::new(user, pass))
        .timeout(Some(wait(5000)))
        .build())
}
/// কিউতে, আর কিউ চালানোর কেউ না থাকলে সরাসরি (EMAIL_DELIVERY: auto, queue, inline)
pub async fn send(db: &Arc<Db>, tz: &str, kind: &str, to: &str, more: Value) {
    let mut p = json!({ "kind": kind, "to": to });
    if let (Some(a), Some(b)) = (p.as_object_mut(), more.as_object()) {
        a.extend(b.clone());
    }
    let inline = match env("EMAIL_DELIVERY").unwrap_or_default().to_lowercase().as_str() {
        "inline" => true,
        "queue" => false,
        _ => !crate::queue::alive(db).await,
    };
    if inline && deliver(db, tz, &p).await.is_ok() {
        return;
    }
    crate::queue::add(db, "email", &p, 0).await;
}

/// ফল জানা দরকার নেই এমন কলের জন্য
pub fn post(db: &Arc<Db>, tz: &str, kind: &'static str, to: String, more: Value) {
    let (db, tz) = (db.clone(), tz.to_string());
    tokio::spawn(async move { send(&db, &tz, kind, &to, more).await });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_service_gets_its_own_shape() {
        // একসাথে চলা আর কোনো টেস্ট এই নামগুলো দেখে না
        let set = |k: &str, v: &str| unsafe { std::env::set_var(k, v) };
        set("MAIL_FROM", "Kono Nam <no-reply@example.com>");
        let of = |name| Service { name, key: "K".into(), url: "https://script.google.com/macros/s/a/exec".into() }.letter("a@b.c, d@e.f", "বিষয়", "<b>x</b>").unwrap();
        for (name, url, auth) in [("brevo", "https://api.brevo.com/v3/smtp/email", ("api-key", "K")), ("resend", "https://api.resend.com/emails", ("authorization", "Bearer K")), ("sendgrid", "https://api.sendgrid.com/v3/mail/send", ("authorization", "Bearer K")), ("google", "https://script.google.com/macros/s/a/exec", ("x-livo", "1"))] {
            let c = of(name);
            assert_eq!((c.url.as_str(), (c.headers[0].0, c.headers[0].1.as_str())), (url, auth));
            let b = c.body.unwrap();
            assert!(b.contains("a@b.c") && b.contains("d@e.f") && b.contains("<b>x</b>") && !b.contains("Kono"), "{b}");
        }
        set("EMAIL_API", "google");
        set("EMAIL_API_KEY", "K");
        for (u, good) in [("https://script.google.com/macros/s/a/exec", true), ("https://script.google.com.evil.test/macros/s/a", false), ("http://127.0.0.1/", false), ("", false)] {
            set("EMAIL_API_URL", u);
            assert_eq!(service().is_some(), good, "{u}");
        }
        for k in ["EMAIL_API", "EMAIL_API_KEY", "EMAIL_API_URL", "MAIL_FROM"] {
            unsafe { std::env::remove_var(k) };
        }
        assert_eq!(service(), None);
    }
    #[test]
    fn letters() {
        assert_eq!(moment("7 1 2026 7:05 AM"), "৭ জানু, ২০২৬, ৭:০৫ AM");
        for k in ["otp", "password_reset", "password_changed", "verification", "new_device"] {
            assert!(letter(&json!({ "kind": k, "otp": 123456, "resetUrl": "u", "verifyUrl": "v", "ttlMinutes": 15 }), "").is_ok_and(|l| l.1.contains("BET420")), "{k}");
        }
        assert!(letter(&json!({ "kind": "x" }), "").is_err());
    }
}
