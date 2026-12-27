//! বট চেনা ও CAPTCHA (services/botDetection.js, services/turnstile.js): লগইন, রেজিস্ট্রেশন ও নতুন পাসওয়ার্ডের পাতায়।
//! নিজে কাউকে আটকায় না, শুধু সন্দেহ হলে প্রশ্ন করে।
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::IpAddr;
use std::time::Duration;
use tokio_postgres::Client;

use crate::claims::below;
use crate::db::Noted;
use crate::session::now_ms;

/// ১০ সেকেন্ডে এতগুলো হলে সন্দেহ
const BURST: usize = 20;
/// এর চেয়ে তাড়াতাড়ি ফর্ম ভরা মানুষের কাজ নয়
const MIN_FILL_MS: f64 = 1200.0;
const BOTS: [&str; 22] = [
    "curl", "wget", "python-requests", "python-urllib", "scrapy", "headlesschrome", "phantomjs", "selenium", "puppeteer", "playwright", "libwww", "httpclient", "okhttp", "axios/", "node-fetch",
    "go-http-client", "java/", "ruby", "perl", "bot", "spider", "crawler",
];

pub struct Look {
    /// (ধরন, বর্ণনা)
    signs: Vec<(&'static str, String)>,
    pub risk: Option<&'static str>,
}
impl Look {
    pub fn calm() -> Look {
        Look { signs: Vec::new(), risk: None }
    }
    /// অ্যাডমিন যে ঠিকানা বন্ধ করেছে
    pub fn listed() -> Look {
        Look { signs: vec![("ip_blocklisted", "অ্যাডমিন কর্তৃক ব্লকলিস্টেড IP".into())], risk: Some("high") }
    }
    pub fn suspect(&self) -> bool {
        self.risk.is_some()
    }
}
/// form = (ফাঁদের ঘর ভরা কি না, ফর্ম কখন দেখানো হয়েছিল)
pub fn look(agent: &str, place: &str, seen: usize, form: Option<(bool, &str)>) -> Look {
    let mut signs = Vec::new();
    let trapped = form.is_some_and(|f| f.0);
    if trapped {
        signs.push(("honeypot_triggered", format!("হানিপট ফিল্ড পূরণ করা হয়েছে ({place}) — নিশ্চিতভাবে স্বয়ংক্রিয় স্ক্রিপ্ট")));
    }
    let low = agent.to_lowercase();
    if livo_core::js::trim(agent).is_empty() {
        signs.push(("suspicious_user_agent", "ইউজার-এজেন্ট হেডার নেই".into()));
    } else if BOTS.iter().any(|b| low.contains(b)) {
        signs.push(("suspicious_user_agent", format!("বট/স্ক্রিপ্ট-সদৃশ ইউজার-এজেন্ট: {}", agent.chars().take(80).collect::<String>())));
    }
    if seen >= BURST {
        signs.push(("rate_limit_exceeded", format!("10 সেকেন্ডে {seen}+ রিকোয়েস্ট — অতিরিক্ত API Request/Automation সন্দেহ")));
    }
    if let Some((_, at)) = form.filter(|f| !f.1.is_empty()) {
        let gone = now_ms() - livo_core::js::number(at);
        if (0.0..MIN_FILL_MS).contains(&gone) {
            signs.push(("too_fast_submission", format!("ফর্ম রেন্ডারের {}ms পরেই সাবমিট হয়েছে — মানুষের পক্ষে অস্বাভাবিক দ্রুত", livo_core::js::num_str(gone))));
        }
    }
    let risk = if trapped || signs.len() >= 2 { Some("high") } else if signs.len() == 1 { Some("medium") } else { None };
    Look { signs, risk }
}
/// অ্যাডমিনের IP নিয়ম: block বা whitelist
pub async fn ip_rule(db: &Client, ip: IpAddr) -> Option<Option<String>> {
    match db.query_opt("SELECT type::text FROM ip_rules WHERE ip = $1", &[&ip.to_string()]).await.noted()? {
        Some(r) => r.try_get(0).noted(),
        None => Some(None),
    }
}

/// (পাতায় দেখানো, সেশনে রাখা উত্তর)
pub fn ask(action: &str) -> (Value, Value) {
    if turnstile() { (json!({ "siteKey": var("TURNSTILE_SITE_KEY"), "action": action }), Value::Null) } else { sum() }
}
/// ছোট যোগ বা বিয়োগ
pub fn sum() -> (Value, Value) {
    let pick = || below(8).unwrap_or(0) as i64 + 1;
    let (a, b) = (pick(), pick());
    let plus = below(2).unwrap_or(0) == 0;
    let (question, answer) = if plus { (format!("{a} + {b} = ?"), a + b) } else { (format!("{} - {} = ?", a.max(b), a.min(b)), (a - b).abs()) };
    let c = json!({ "question": question, "answer": answer.to_string() });
    (c.clone(), c)
}
pub enum Verdict {
    Right,
    Wrong,
    /// Cloudflare-এর সাথে যোগাযোগ হয়নি
    Lost,
}
/// kept = সেশনের প্রশ্ন; একবারই চলে
pub async fn check(kept: &Value, f: &HashMap<String, String>, action: &str, plain_only: bool) -> Verdict {
    if turnstile() && !plain_only {
        return cloudflare(f.get("cf-turnstile-response").map_or("", String::as_str), action).await;
    }
    let given = livo_core::js::trim(f.get("captcha_answer").map_or("", String::as_str)).to_string();
    let right = match &kept["answer"] {
        Value::String(s) => *s == given,
        Value::Number(n) => n.to_string() == given,
        _ => false,
    };
    if right { Verdict::Right } else { Verdict::Wrong }
}
fn var(k: &str) -> String {
    std::env::var(k).unwrap_or_default().trim().to_string()
}
pub fn turnstile() -> bool {
    !var("TURNSTILE_SITE_KEY").is_empty() && !var("TURNSTILE_SECRET_KEY").is_empty()
}
async fn cloudflare(token: &str, action: &str) -> Verdict {
    if token.is_empty() || token.len() > 2048 {
        return Verdict::Wrong;
    }
    let body = format!("secret={}&response={}", crate::desk::encode(&var("TURNSTILE_SECRET_KEY")), crate::desk::encode(token));
    let ask = crate::web::Ask { host: "challenges.cloudflare.com", path: "/turnstile/v0/siteverify", body: Some(("application/x-www-form-urlencoded", body)), wait: Duration::from_secs(5), fake: crate::web::fake("TURNSTILE_FAKE_PORT") };
    let r = match ask.send().await {
        Ok((status, raw)) if status < 500 => serde_json::from_slice::<Value>(&raw).ok(),
        _ => None,
    };
    let Some(r) = r else {
        eprintln!("[turnstile] যাচাই করা যায়নি");
        return Verdict::Lost;
    };
    if r["success"] != true {
        let codes: Vec<&str> = r["error-codes"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        eprintln!("[turnstile] rejected: {}", codes.join(","));
        return if codes.contains(&"internal-error") { Verdict::Lost } else { Verdict::Wrong };
    }
    let own: Vec<String> = var("TURNSTILE_HOSTNAMES").to_lowercase().split(',').map(|h| h.trim().to_string()).filter(|h| !h.is_empty()).collect();
    let own = if own.is_empty() { crate::web::Url::read(&var("PUBLIC_APP_URL")).map(|u| u.host.to_lowercase()).into_iter().collect() } else { own };
    let host = r["hostname"].as_str().unwrap_or("").to_lowercase();
    if r["action"] == action && own.contains(&host) { Verdict::Right } else { Verdict::Wrong }
}

/// বটের খাতা, অডিট ও অ্যাডমিনের খাতা; পেছনে
pub fn log(ip: IpAddr, place: &'static str, l: &Look, agent: &str, blocked: bool) {
    let Some(risk) = l.risk else { return };
    let (kinds, why): (Vec<String>, Vec<String>) = l.signs.iter().map(|(k, w)| (k.to_string(), w.clone())).unzip();
    crate::after::bot_seen(ip.to_string(), place, kinds, why.join("; "), risk, agent.to_string(), blocked);
}
/// রেফারেল লিংকে চাপা (services/referralClicks.js)
pub async fn clicked(db: &Client, code: &str, ip: IpAddr, agent: &str, viewer: Option<i32>) {
    let low = agent.to_lowercase();
    const MORE: [&str; 13] = ["crawl", "slurp", "facebookexternalhit", "facebot", "preview", "python", "headless", "phantom", "axios", "lighthouse", "pingdom", "uptime", "monitor"];
    let plain = (1..=64).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    if !plain || livo_core::js::trim(agent).is_empty() || BOTS.iter().chain(&MORE).any(|b| low.contains(b)) {
        return;
    }
    let secret = [var("REFERRAL_CLICK_SECRET"), var("SESSION_SECRET")].into_iter().find(|s| !s.is_empty()).unwrap_or_default();
    let Some(mark) = crate::recover::sign(secret.as_bytes(), &format!("{ip}|{agent}")) else { return };
    crate::db::within(db, "job", async {
        db.execute(
            "INSERT INTO referral_clicks (referrer_user_id, visitor_hash, click_day) SELECT id, $2, (NOW() AT TIME ZONE 'Asia/Dhaka')::date FROM users WHERE referral_code = $1 AND id IS DISTINCT FROM $3
             ON CONFLICT (referrer_user_id, visitor_hash, click_day) DO NOTHING",
            &[&code, &mark, &viewer],
        )
        .await
        .noted()
    })
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signs() {
        let phone = "Mozilla/5.0 (Linux; Android 14) Chrome/120.0";
        assert!(!look(phone, "/login", 1, Some((false, "0"))).suspect() && !look(phone, "/login", 19, None).suspect());
        assert_eq!(look("curl/8", "/login", 1, None).risk, Some("medium"));
        assert_eq!(look("", "/login", 20, None).risk, Some("high"));
        assert_eq!(look(phone, "/login", 1, Some((true, ""))).risk, Some("high"));
        assert_eq!(look(phone, "/login", 1, Some((false, &(now_ms() as i64).to_string()))).risk, Some("medium"));
    }
}
