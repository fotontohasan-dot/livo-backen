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
            let minutes = if given > 0.0 { given.floor() } else { env("RESET_TOKEN_TTL_MINUTES").map(|v| js::number(&v).floor()).filter(|n| n.is_finite() && *n > 0.0).map_or(15.0, |n| n.clamp(5.0, 30.0)) };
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
    let (subject, html) = letter(p, &at)?;
    out(db, &to, subject, &html).await
}
/// তৈরি একটা মেইল পাঠানো
pub async fn out(db: &Arc<Db>, to: &str, subject: &str, html: &str) -> Result<(), String> {
    let (way, least) = if brevo().is_some() { ("brevo-api", wait(10_000)) } else { ("smtp", wait(5000) * 3) };
    let how = How { name: "email", breaker: true, wait_ms: vendor::wait_ms("email").max(least.as_millis() as u64) };
    let sent = vendor::guarded(db, how, async { if let Some(key) = brevo() { api(&key, to, subject, html).await } else { smtp(to, subject, html.to_string()).await } }).await;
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
async fn api(key: &str, to: &str, subject: &str, html: &str) -> Result<(u16, Vec<u8>), String> {
    let given = from().ok_or("Brevo: MAIL_FROM (verified sender) সেট নেই")?;
    let mut sender = json!({ "name": env("MAIL_FROM_NAME").unwrap_or_else(|| "BET420".into()), "email": given });
    // MAIL_FROM-এ পুরো "নাম <ঠিকানা>" থাকলে
    if let Some((_, rest)) = given.split_once('<') {
        sender["email"] = rest.trim_end_matches('>').trim().into();
    }
    let to: Vec<Value> = to.split(',').map(str::trim).filter(|e| !e.is_empty()).map(|e| json!({ "email": e })).collect();
    let url = crate::web::fake("BREVO_FAKE_PORT").map_or_else(|| "https://api.brevo.com/v3/smtp/email".into(), |p| format!("http://127.0.0.1:{p}/v3/smtp/email"));
    let body = json!({ "sender": sender, "to": to, "subject": subject, "htmlContent": html }).to_string();
    let c = Call { method: "POST", url, headers: vec![("api-key", key.into()), ("content-type", "application/json".into()), ("accept", "application/json".into())], body: Some(body) };
    let (status, raw) = c.send(None).await.map_err(|e| format!("Brevo API: {e}"))?;
    if (200..300).contains(&status) {
        return Ok((status, raw));
    }
    let said = serde_json::from_slice::<Value>(&raw).map_or_else(|_| String::from_utf8_lossy(&raw).into_owned(), |v| format!("{} {}", v["code"].as_str().unwrap_or(""), v["message"].as_str().unwrap_or("")).trim().to_string());
    Err(format!("Brevo API {status}: {}", said.chars().take(300).collect::<String>()))
}
/// ইমেইল পাঠানোর পথ খোলা কি না, কিছু না পাঠিয়ে। None = বসানো নেই
pub async fn reach() -> Option<Result<String, String>> {
    if let Some(key) = brevo() {
        let url = crate::web::fake("BREVO_FAKE_PORT").map_or_else(|| "https://api.brevo.com/v3/account".into(), |p| format!("http://127.0.0.1:{p}/v3/account"));
        let c = Call { method: "GET", url, headers: vec![("api-key", key), ("accept", "application/json".into())], body: None };
        return Some(match c.send(None).await {
            Ok((s, _)) if (200..300).contains(&s) => Ok("api.brevo.com".into()),
            Ok((s, _)) => Err(format!("Brevo API {s}")),
            Err(e) => Err(format!("Brevo API: {e}")),
        });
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
    fn letters() {
        assert_eq!(moment("7 1 2026 7:05 AM"), "৭ জানু, ২০২৬, ৭:০৫ AM");
        for k in ["otp", "password_reset", "password_changed", "verification", "new_device"] {
            assert!(letter(&json!({ "kind": k, "otp": 123456, "resetUrl": "u", "verifyUrl": "v", "ttlMinutes": 15 }), "").is_ok_and(|l| l.1.contains("BET420")), "{k}");
        }
        assert!(letter(&json!({ "kind": "x" }), "").is_err());
    }
}
