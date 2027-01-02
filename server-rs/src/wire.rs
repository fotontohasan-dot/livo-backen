//! মালিকের Telegram-এ বার্তা (services/telegramNotify.js, telegramConfig.js, telegramNotifications.js, gameAlerts.js)।
//! টোকেন ঠিকানায় থাকে, তাই ঠিকানা কখনো লগে যায় না।
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use crate::db::{Db, Noted};
use crate::pg::first;
use crate::settings::opened;
use crate::vendor::{self, How};
use crate::web::Call;

pub fn html(v: &str) -> String {
    v.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
/// JS-এর দৈর্ঘ্যে (UTF-16) কাটা, শেষে …
pub fn clip(s: &str, most: usize) -> String {
    if livo_core::js::len16(s) <= most {
        return s.into();
    }
    let mut n = 0;
    s.chars().take_while(|c| { n += c.len_utf16(); n <= most }).chain(['…']).collect()
}

/// সহকর্মীদের গ্রুপ: শুধু ডিপোজিট ও উইথড্রর অনুরোধ আর সাপোর্টের বার্তা যায়। খালি = সব মালিকের চ্যাটে, আগের মতো
pub fn team() -> Option<String> {
    std::env::var("TELEGRAM_TEAM_CHAT_ID").ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

#[derive(Clone)]
pub struct Bot {
    pub on: bool,
    pub token: Option<String>,
    pub chat: Option<String>,
    kinds: Value,
}
impl Bot {
    pub async fn read(db: &Db) -> Option<Bot> {
        let r = first(&**db.get().await?, "SELECT enabled, bot_token_enc, chat_id, categories FROM telegram_settings WHERE id = 1", &[]).await?;
        let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        let text = |k: &str| r[k].as_str().filter(|v| !v.is_empty());
        // খোলা (এনক্রিপ্ট না করা) মান এখানে গণ্য হয় না
        let own = text("bot_token_enc").and_then(opened).filter(|(_, key)| key.is_some()).map(|(v, _)| v).filter(|v| !v.is_empty());
        let bot = Bot { on: r["enabled"] != false, token: own.or_else(|| env("TELEGRAM_BOT_TOKEN")), chat: text("chat_id").map(String::from).or_else(|| env("TELEGRAM_ADMIN_CHAT_ID")).or_else(|| env("TELEGRAM_CHAT_ID")), kinds: r["categories"].clone() };
        if let Ok(mut l) = LAST.lock() {
            *l = Some(bot.clone());
        }
        Some(bot)
    }
    /// কেন পাঠানো হবে না; None = হবে
    fn silent(&self, kind: &str) -> Option<&'static str> {
        if !self.on {
            Some("disabled")
        } else if self.token.is_none() || self.chat.is_none() {
            Some("not_configured")
        } else {
            (self.kinds[kind] == false).then_some("category_disabled")
        }
    }
}
/// শেষবার পড়া সেটিং; ডাটাবেস বন্ধ থাকলেও খবর দিতে লাগে
static LAST: Mutex<Option<Bot>> = Mutex::new(None);
/// ডাটাবেস ছাড়াই মালিকের চ্যাটে। false = যায়নি, যে ডাকে সে আবার ডাকবে
pub async fn alarm(text: &str) -> bool {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let last = LAST.lock().ok().and_then(|l| l.clone());
    let bot = last.unwrap_or_else(|| Bot { on: true, token: env("TELEGRAM_BOT_TOKEN"), chat: env("TELEGRAM_ADMIN_CHAT_ID").or_else(|| env("TELEGRAM_CHAT_ID")), kinds: Value::Null });
    // বন্ধ রাখা বা বসানো নেই: পাঠানোর কিছু নেই, বারবার চেষ্টাও নয়
    if bot.silent("system").is_some() {
        return true;
    }
    let (Some(token), Some(chat)) = (&bot.token, &bot.chat) else { return true };
    let host = crate::web::fake("TELEGRAM_FAKE_PORT").map_or_else(|| "https://api.telegram.org".into(), |p| format!("http://127.0.0.1:{p}"));
    let body = json!({ "chat_id": chat, "text": text, "parse_mode": "HTML" }).to_string();
    let c = Call { method: "POST", url: format!("{host}/bot{token}/sendMessage"), headers: vec![("content-type", "application/json".into())], body: Some(body) };
    matches!(tokio::time::timeout(Duration::from_secs(20), c.send(None)).await, Ok(Ok((200..=299, _))))
}
/// Bot API-তে একটা কল: (HTTP অবস্থা, উত্তর)
pub async fn call(db: &Arc<Db>, token: &str, method: &str, body: &Value) -> Result<(u16, Value), vendor::Fault> {
    let host = crate::web::fake("TELEGRAM_FAKE_PORT").map_or_else(|| "https://api.telegram.org".into(), |p| format!("http://127.0.0.1:{p}"));
    let c = Call { method: "POST", url: format!("{host}/bot{token}/{method}"), headers: vec![("content-type", "application/json".into()), ("accept", "application/json".into())], body: Some(body.to_string()) };
    let (status, raw) = vendor::call(db, How { name: "telegram", breaker: true, wait_ms: vendor::wait_ms("telegram") }, c).await?;
    Ok((status, serde_json::from_slice(&raw).unwrap_or_default()))
}

#[derive(Default)]
pub struct Letter<'a> {
    pub text: String,
    /// deposit, withdraw, support, security, system, games
    pub kind: &'a str,
    pub buttons: Value,
    pub preview: bool,
    /// নিরাপত্তা ও সিস্টেমের খবরে: medium, high, critical। খালি = 🚨 থাকলে high, নইলে medium
    pub level: &'a str,
    /// সহকর্মীদের গ্রুপে; বাকি সব মালিকের চ্যাটে
    pub team: bool,
}
/// Ok = গেছে; Err = কেন যায়নি (services/telegramNotify.js reason)।
/// নিরাপত্তা ও সিস্টেমের খবরে গুরুত্ব, সময় ও ঘটনার নম্বর বসে, খাতায় ওঠে, আর না গেলে কিউ আবার পাঠায়
pub async fn send(db: &Arc<Db>, mut l: Letter<'_>) -> Result<(), &'static str> {
    if !matches!(l.kind, "security" | "system") {
        return put(db, l).await;
    }
    let level = if matches!(l.level, "medium" | "high" | "critical") { l.level } else if l.text.starts_with("🚨") { "high" } else { "medium" };
    let code = format!("SEC-{}", crate::accounts::random_hex(4).unwrap_or_default().to_uppercase());
    let title = l.text.lines().next().unwrap_or("").replace("<b>", "").replace("</b>", "");
    let time = if l.text.contains("সময়: ") { String::new() } else { format!("\nসময়: {}", now_iso()) };
    l.text += &format!("\n{time}\nগুরুত্ব: {} · ঘটনা: <code>{code}</code>", match level { "critical" => "🔴 Critical", "medium" => "🟡 Medium", _ => "🟠 High" });
    let again = json!({ "text": l.text, "kind": l.kind, "ref": code, "title": title, "level": level });
    let out = put(db, l).await;
    let failed = matches!(out, Err("api_error" | "network_error"));
    if out.is_ok() || failed {
        audit(db, "alerts", "SECURITY_ALERT", "security", failed, level, &json!({ "ref": code, "title": title, "delivered": !failed, "why": out.err() })).await;
    }
    if failed && !crate::queue::add(db, "alert", &again, 30).await {
        eprintln!("❌ সতর্কবার্তা পাঠানো গেল না, কিউতেও উঠল না: {code}");
    }
    out
}
/// কিউ থেকে আবার পাঠানো; tries = এটা কততম চেষ্টা। Telegram বারবার না নিলে সুপার অ্যাডমিনের ইমেইলে
pub async fn retry(db: &Arc<Db>, p: &Value, tries: i64) -> Result<(), String> {
    let text = |k: &str| p[k].as_str().unwrap_or("").to_string();
    let (kind, code) = (text("kind"), text("ref"));
    let sent = match put(db, Letter { text: text("text"), kind: &kind, ..Letter::default() }).await {
        Err(why) if tries >= 2 => match mail(db, &text("title"), &text("text")).await {
            Ok(()) => Ok("email"),
            Err(e) => Err(format!("Telegram: {why}; email: {e}")),
        },
        r => r.map(|()| "telegram").map_err(String::from),
    };
    if let Ok(way) = sent {
        audit(db, "alerts", "SECURITY_ALERT_DELIVERED_LATE", "security", false, "low", &json!({ "ref": code, "via": way })).await;
    }
    sent.map(|_| ())
}
async fn mail(db: &Arc<Db>, title: &str, text: &str) -> Result<(), String> {
    let ask = async { first(&**db.get().await?, "SELECT email FROM users WHERE role = 'admin' AND role_key = 'super_admin' AND email LIKE '%@%' AND deleted_at IS NULL ORDER BY id LIMIT 1", &[]).await };
    let to = ask.await.unwrap_or_default()["email"].as_str().map(String::from).ok_or("সুপার অ্যাডমিনের ইমেইল নেই")?;
    crate::mail::out(db, &to, &format!("নিরাপত্তা: {title}"), &text.replace('\n', "<br>")).await
}
async fn put(db: &Arc<Db>, l: Letter<'_>) -> Result<(), &'static str> {
    let bot = Bot::read(db).await.ok_or("config_error")?;
    if let Some(why) = bot.silent(l.kind) {
        return Err(why);
    }
    let (Some(token), Some(chat)) = (&bot.token, &bot.chat) else { return Err("not_configured") };
    let mut body = json!({ "chat_id": chat, "text": l.text, "parse_mode": "HTML" });
    if !l.buttons.is_null() {
        body["reply_markup"] = l.buttons;
    }
    if !l.preview {
        body["link_preview_options"] = json!({ "is_disabled": true });
    }
    let mut sent = None;
    if let Some(room) = team().filter(|_| l.team) {
        body["chat_id"] = room.into();
        let first = call(db, token, "sendMessage", &body).await;
        // গ্রুপ নিল না (বট বাদ, ঠিকানা ভুল): অনুরোধ যেন হারিয়ে না যায়, মালিকের চ্যাটে। উত্তরই না এলে নয়, তখন হয়তো গেছে
        if let Ok((s @ 400..=499, v)) = &first {
            eprintln!("[telegram] সহকর্মীদের গ্রুপে যায়নি: {s} {}; মালিকের চ্যাটে পাঠানো হচ্ছে", v["description"].as_str().unwrap_or(""));
            body["chat_id"] = json!(chat);
        } else {
            sent = Some(first);
        }
    }
    let sent = match sent {
        Some(r) => r,
        None => call(db, token, "sendMessage", &body).await,
    };
    match sent {
        Ok((s, _)) if (200..300).contains(&s) => Ok(()),
        Ok((s, v)) => {
            eprintln!("[telegram] sendMessage ব্যর্থ: {s} {}", v["description"].as_str().unwrap_or(""));
            Err("api_error")
        }
        Err(f) => {
            eprintln!("[telegram] {}", f.text);
            Err("network_error")
        }
    }
}
/// ফাইল মালিকের চ্যাটে। বিষয়বস্তু আগেই এনক্রিপ্ট করা হতে হবে। ভুলে দ্বিতীয় মান: আবার চেষ্টা করে লাভ আছে কি না
pub async fn file(db: &Arc<Db>, name: &str, bytes: &[u8], caption: &str) -> Result<(), (String, bool)> {
    let bot = Bot::read(db).await.ok_or(("config_error".to_string(), true))?;
    let (Some(token), Some(chat), true) = (&bot.token, &bot.chat, bot.on) else { return Err(("not_configured".into(), false)) };
    let line = format!("livo{}", crate::accounts::random_hex(12).ok_or(("random".to_string(), true))?);
    let mut body = Vec::with_capacity(bytes.len() + 1024);
    for (k, v) in [("chat_id", chat.as_str()), ("caption", caption)] {
        body.extend_from_slice(format!("--{line}\r\nContent-Disposition: form-data; name=\"{k}\"\r\n\r\n{v}\r\n").as_bytes());
    }
    body.extend_from_slice(format!("--{line}\r\nContent-Disposition: form-data; name=\"document\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes());
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{line}--\r\n").as_bytes());
    let host = crate::web::fake("TELEGRAM_FAKE_PORT").map_or_else(|| "https://api.telegram.org".into(), |p| format!("http://127.0.0.1:{p}"));
    let c = Call { method: "POST", url: format!("{host}/bot{token}/sendDocument"), headers: vec![("content-type", format!("multipart/form-data; boundary={line}"))], body: None };
    // সাধারণত ১৫ সেকেন্ডের কম লাগে; উত্তর আটকে গেলে বসে না থেকে আবার চেষ্টা
    let most = std::env::var("BACKUP_SEND_TIMEOUT_SECONDS").ok().and_then(|v| v.parse().ok()).unwrap_or(180);
    match tokio::time::timeout(Duration::from_secs(most), c.send_bytes(None, body.into())).await {
        Ok(Ok((200, _))) => Ok(()),
        Ok(Ok((s, _))) => Err((format!("Telegram {s}"), s == 429 || s >= 500)),
        // ঠিকানায় টোকেন থাকে, তাই ভুলের লেখা বাইরে যায় না
        _ => Err(("network_error".into(), true)),
    }
}
/// না গেলেও কাজ আটকায় না
pub fn post(db: &Arc<Db>, kind: &'static str, text: String, preview: bool) {
    let db = db.clone();
    tokio::spawn(async move { send(&db, Letter { text, kind, preview, ..Letter::default() }).await });
}

/// webhook বসাতে গিয়ে শেষ যে সমস্যা; বোতামে চাপ দিলে কাজ হবে না বলে বার্তায় লেখা থাকে
pub static HOOK: Mutex<Option<String>> = Mutex::new(None);
/// env-এর যে ভুলে webhook কাজই করে না
pub fn hook_problem() -> Option<&'static str> {
    let s = std::env::var("TELEGRAM_WEBHOOK_SECRET").unwrap_or_default();
    let good = (1..=256).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    (!good).then_some("TELEGRAM_WEBHOOK_SECRET নেই বা অবৈধ (শুধু A-Z, a-z, 0-9, _, -)")
}
pub const REQUESTS: &str = "SELECT pr.id, pr.user_id, pr.type, pr.amount, pr.fee_amount, pr.method, pr.account_number, pr.transaction_id, pr.want_bonus, pr.status, u.username FROM payment_requests pr JOIN users u ON u.id = pr.user_id";
/// অপেক্ষমাণ টাকার অনুরোধের বার্তা ও বোতাম (telegramNotifications.js buildPaymentMessage)
pub fn request(p: &Value, note: &str) -> (String, Value) {
    let text = |k: &str| p[k].as_str().unwrap_or("");
    let deposit = p["type"] == "deposit";
    let (icon, name, english) = if deposit { ("💰", "ডিপোজিট", "Deposit") } else { ("🏧", "উইথড্র", "Withdraw") };
    let amount = text("amount");
    let mut l = vec![
        format!("{icon} <b>নতুন {name} রিকোয়েস্ট</b>"),
        format!("রেফারেন্স: <code>#{}</code>", p["id"]),
        format!("ইউজার: {} (user_id: {})", html(text("username")), p["user_id"]),
        format!("পরিমাণ: {} টাকা{}", html(amount), if deposit { in_words(amount) } else { String::new() }),
    ];
    let n = |k: &str| text(k).parse::<f64>().unwrap_or(0.0);
    if n("fee_amount") > 0.0 {
        l.push(format!("কমিশন: {} টাকা — পাঠাতে হবে {:.2} টাকা", text("fee_amount"), n("amount") - n("fee_amount")));
    }
    l.push(format!("মেথড: {}", html(text("method"))));
    if !text("account_number").is_empty() {
        l.push(format!("অ্যাকাউন্ট: <code>{}</code>", html(&clip(text("account_number"), 100))));
    }
    let trx = text("transaction_id");
    if deposit || !trx.is_empty() {
        l.push(format!("ট্রানজ্যাকশন আইডি: {}", if trx.is_empty() { "নেই".into() } else { format!("<code>{}</code>", html(&clip(trx, 100))) }));
    }
    if p["want_bonus"] == true {
        l.push("বোনাস: নিতে চায়".into());
    }
    if !note.is_empty() {
        l.push(format!("📩 SMS: {}", html(&clip(note, 600))));
    }
    if let Some(why) = hook_problem() {
        l.extend([String::new(), format!("⚠️ বাটন বন্ধ: {}", html(why))]);
        return (l.join("\n"), Value::Null);
    }
    if let Some(why) = HOOK.lock().ok().and_then(|h| h.clone()) {
        l.extend([String::new(), format!("⚠️ Webhook রেজিস্টার হয়নি: {}", html(&why))]);
    }
    let kind = text("type");
    (l.join("\n"), json!({ "inline_keyboard": [[{ "text": format!("✅ Approve {english}"), "callback_data": format!("pay:approve:{kind}:{}", p["id"]) }, { "text": format!("❌ Reject {english}"), "callback_data": format!("pay:reject:{kind}:{}", p["id"]) }]] }))
}
pub async fn ask(db: &Arc<Db>, id: i32, note: &str) -> Result<(), &'static str> {
    let row = first(&**db.get().await.ok_or("error")?, &format!("{REQUESTS} WHERE pr.id = $1"), &[&id]).await.ok_or("error")?;
    let kind = row["type"].as_str().filter(|k| ["deposit", "withdraw"].contains(k));
    let (Some(kind), true) = (kind, row["status"] == "pending") else { return Err("not_pending") };
    let (text, buttons) = request(&row, note);
    send(db, Letter { text, kind, buttons, preview: true, team: true, ..Letter::default() }).await
}

/// সাপোর্টে ইউজারের বার্তা মালিকের কাছে (telegramNotifications.js sendSupportText); lines আগেই html() করা।
/// প্রথম লাইনে শুধু আমাদের লেখা: সেখান থেকেই বট চেনে উত্তরটা কার জন্য
pub fn support(db: &Arc<Db>, user: i32, name: &str, message: Option<i64>, lines: Vec<String>) {
    let head = message.map(|m| format!(" #M{m}")).unwrap_or_default();
    let name = html(&clip(if name.is_empty() { "ইউজার" } else { name }, 100));
    let mut l = vec![format!("🎫 SUPPORT #U{user}{head}"), format!("ইউজার: {name} (user_id: {user})"), String::new()];
    l.extend(lines);
    l.extend([String::new(), format!("↩️ এই মেসেজে Reply দিন, অথবা <code>/reply {user} আপনার উত্তর</code>")]);
    let (db, text) = (db.clone(), l.join("\n"));
    tokio::spawn(async move { send(&db, Letter { text, kind: "support", team: true, ..Letter::default() }).await });
}

/// নিরাপত্তার খবর (telegramNotifications.js buildSecurityEventMessage)
#[derive(Default)]
pub struct Event<'a> {
    pub icon: &'a str,
    pub title: &'a str,
    pub fields: Vec<(String, String)>,
    /// (নাম, id)
    pub who: Option<(&'a str, i32)>,
    pub ip: &'a str,
    pub level: &'a str,
}
pub fn now_iso() -> String {
    crate::admin::js_date(crate::session::now_ms() as i64)
}
impl Event<'_> {
    pub fn text(&self) -> String {
        let mut l = vec![format!("{} <b>{}</b>", if self.icon.is_empty() { "🛡️" } else { self.icon }, html(&clip(self.title, 120)))];
        l.extend(self.fields.iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| format!("{}: {}", html(&clip(k, 40)), html(&clip(v, 200)))));
        if let Some((name, id)) = self.who {
            l.push(format!("অ্যাডমিন: {} (user_id: {id})", html(&clip(name, 60))));
        }
        if !self.ip.is_empty() {
            l.push(format!("IP: <code>{}</code>", html(&clip(self.ip, 64))));
        }
        l.extend([format!("সময়: {}", now_iso()), String::new(), "⚠️ এটা আপনি না করে থাকলে এখনই অ্যাডমিন পাসওয়ার্ড ও 2FA রিসেট করুন।".into()]);
        l.join("\n")
    }
    pub async fn send(&self, db: &Arc<Db>) -> Result<(), &'static str> {
        send(db, Letter { text: self.text(), kind: "security", level: self.level, ..Letter::default() }).await
    }
}

/// গেমের সমস্যা: (কী, শিরোনাম, কী করতে হবে)
const TROUBLES: [(&str, &str, &str); 9] = [
    ("launch_failed", "গেম চালু হয়নি", "প্রোভাইডারের API উত্তর দিচ্ছে না, key ভুল, বা আমাদের সার্ভারের IP প্রোভাইডারের API whitelist-এ নেই। Render লগে প্রোভাইডারের নাম লিখে খুঁজুন।"),
    ("sync_failed", "লবিতে গেম আনা যায়নি", "/admin/games/providers পাতায় Sync history-র Error দেখুন। ১০ মিনিট পরপর আবার চেষ্টা হবে।"),
    ("callback_ip_blocked", "প্রোভাইডারের কলব্যাক আটকে গেছে (IP whitelist)", "এই IP প্রোভাইডারের হলে টাকা কাটা/যোগ হচ্ছে না — প্রোভাইডারের কাছে নিশ্চিত হয়ে Render-এ WALLET_ALLOWED_IPS_<PROVIDER>-এ যোগ করুন। অচেনা IP হলে উপেক্ষা করুন।"),
    ("callback_sign", "কলব্যাকের signature মিলছে না", "Render-এর key আর প্রোভাইডারের ব্যাকঅফিসের key একই কিনা মিলিয়ে দেখুন। key না মিললে কোনো বেট হবে না।"),
    ("callback_error", "কলব্যাকে সার্ভার error", "প্রোভাইডার টাকা কাটা/যোগ করতে পারছে না। Render লগে প্রোভাইডারের wallet লগ দেখুন।"),
    ("money_mismatch", "টাকার হিসাবে গরমিল", "অ্যাডমিন প্যানেলে এই ইউজারের লেনদেন হাতে মিলিয়ে দেখুন।"),
    ("bet_sync_failed", "বেট রেকর্ড আনা যাচ্ছে না", "প্রোভাইডারের pull/bet-info API সাড়া দিচ্ছে না বা whitelist নেই। টাকা নিরাপদ (Single Wallet), শুধু রিপোর্ট/turnover পিছিয়ে আছে।"),
    ("api_error", "প্রোভাইডারের API error", "প্রোভাইডারের API উত্তর দিচ্ছে না বা আমাদের অনুরোধ ফিরিয়ে দিচ্ছে। Render লগে প্রোভাইডারের নাম লিখে খুঁজুন।"),
    ("job_failed", "গেম-সংক্রান্ত cron ব্যর্থ", "/admin-এর Cron Jobs পাতায় শেষ message দেখুন।"),
];
fn trouble(kind: &str, provider: &str, details: &Value, hidden: u32, at: &str) -> String {
    let (_, title, hint) = TROUBLES.iter().find(|t| t.0 == kind).copied().unwrap_or(("", kind, ""));
    let mut l = vec![format!("🎮⚠️ <b>{}</b>", html(title))];
    if !provider.is_empty() {
        l.push(format!("প্রোভাইডার: <b>{}</b>", html(provider)));
    }
    for (k, v) in details.as_object().into_iter().flatten() {
        let v = if v.is_null() { String::new() } else { livo_core::js::string(v) };
        if !v.is_empty() {
            l.push(format!("{}: <code>{}</code>", html(k), html(&v.chars().take(300).collect::<String>())));
        }
    }
    if hidden > 0 {
        l.push(format!("(গত বার্তার পর একই সমস্যা আরও {hidden} বার)"));
    }
    if !hint.is_empty() {
        l.push(format!("👉 {}", html(hint)));
    }
    l.push(format!("🕒 {at}"));
    l.join("\n")
}
/// একই সমস্যা ১৫ মিনিটে একবার (GAME_ALERT_THROTTLE_MINUTES)
pub fn game(db: &Arc<Db>, kind: &str, provider: &str, details: Value) {
    let key = if kind == "job_failed" { format!("job:{}", details["job"].as_str().unwrap_or("")) } else { format!("{kind}:{provider}") };
    game_as(db, kind, provider, details, key);
}
/// key: এটা একই হলে আবার জানানোর আগে বিরতি
pub fn game_as(db: &Arc<Db>, kind: &str, provider: &str, details: Value, key: String) {
    static STATE: LazyLock<Mutex<HashMap<String, (Instant, u32)>>> = LazyLock::new(Mutex::default);
    if std::env::var("GAME_ALERTS_ENABLED").as_deref() == Ok("false") {
        return;
    }
    let gap = std::env::var("GAME_ALERT_THROTTLE_MINUTES").ok().and_then(|v| v.trim().parse::<f64>().ok()).filter(|n| *n > 0.0).unwrap_or(15.0).max(1.0);
    let hidden = {
        let Ok(mut s) = STATE.lock() else { return };
        if let Some((at, n)) = s.get_mut(&key).filter(|(at, _)| at.elapsed() < Duration::from_secs_f64(gap * 60.0)) {
            let _ = at;
            *n += 1;
            return;
        }
        s.insert(key, (Instant::now(), 0)).map_or(0, |(_, n)| n)
    };
    let (db, kind, provider) = (db.clone(), kind.to_string(), provider.to_string());
    tokio::spawn(async move {
        let zone = std::env::var("ALERT_TZ").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "Asia/Dhaka".into());
        let at = local(&db, &zone).await;
        send(&db, Letter { text: trouble(&kind, &provider, &details, hidden, &at), kind: "games", ..Letter::default() }).await
    });
}
/// এখন, "27/12/2026, 08:05:01" আকারে
async fn local(db: &Db, zone: &str) -> String {
    let work = async { db.get().await?.query_one("SELECT to_char(NOW() AT TIME ZONE $1::text, 'DD/MM/YYYY, HH24:MI:SS')", &[&zone]).await.noted()?.try_get(0).noted() };
    work.await.unwrap_or_else(now_iso)
}

/// নিরাপত্তার খাতা, সিস্টেমের নামে (services/auditLog.js logEvent)
pub async fn audit(db: &Db, name: &str, action: &str, category: &str, failed: bool, risk: &str, details: &Value) {
    let Some(db) = db.get().await else { return };
    db.execute(
        "INSERT INTO audit_logs (actor_type, actor_username, action, category, status, risk_level, details) VALUES ('system', $1, $2, $3, $4, $5, $6)",
        &[&name, &action, &category, &if failed { "failure" } else { "success" }, &risk, &crate::redact::details(details)],
    )
    .await
    .noted();
}

const SMALL: [&str; 100] = [
    "শূন্য", "এক", "দুই", "তিন", "চার", "পাঁচ", "ছয়", "সাত", "আট", "নয়", "দশ", "এগারো", "বারো", "তেরো", "চৌদ্দ", "পনেরো", "ষোলো", "সতেরো", "আঠারো", "উনিশ", "বিশ", "একুশ", "বাইশ", "তেইশ", "চব্বিশ", "পঁচিশ", "ছাব্বিশ", "সাতাশ", "আটাশ", "ঊনত্রিশ", "ত্রিশ", "একত্রিশ", "বত্রিশ",
    "তেত্রিশ", "চৌত্রিশ", "পঁয়ত্রিশ", "ছত্রিশ", "সাঁইত্রিশ", "আটত্রিশ", "ঊনচল্লিশ", "চল্লিশ", "একচল্লিশ", "বিয়াল্লিশ", "তেতাল্লিশ", "চুয়াল্লিশ", "পঁয়তাল্লিশ", "ছেচল্লিশ", "সাতচল্লিশ", "আটচল্লিশ", "ঊনপঞ্চাশ", "পঞ্চাশ", "একান্ন", "বায়ান্ন", "তিপ্পান্ন", "চুয়ান্ন", "পঞ্চান্ন", "ছাপ্পান্ন", "সাতান্ন", "আটান্ন",
    "ঊনষাট", "ষাট", "একষট্টি", "বাষট্টি", "তেষট্টি", "চৌষট্টি", "পঁয়ষট্টি", "ছেষট্টি", "সাতষট্টি", "আটষট্টি", "ঊনসত্তর", "সত্তর", "একাত্তর", "বাহাত্তর", "তিয়াত্তর", "চুয়াত্তর", "পঁচাত্তর", "ছিয়াত্তর", "সাতাত্তর", "আটাত্তর", "ঊনআশি", "আশি", "একাশি", "বিরাশি", "তিরাশি", "চুরাশি", "পঁচাশি", "ছিয়াশি",
    "সাতাশি", "আটাশি", "ঊননব্বই", "নব্বই", "একানব্বই", "বিরানব্বই", "তিরানব্বই", "চুরানব্বই", "পঁচানব্বই", "ছিয়ানব্বই", "সাতানব্বই", "আটানব্বই", "নিরানব্বই",
];
fn words(n: u64) -> String {
    if n < 100 {
        return SMALL[n as usize].into();
    }
    let (size, name) = if n >= 10_000_000 { (10_000_000, " কোটি") } else if n >= 100_000 { (100_000, " লক্ষ") } else if n >= 1000 { (1000, " হাজার") } else { (100, "শত") };
    let rest = if n % size > 0 { format!(" {}", words(n % size)) } else { String::new() };
    format!("{}{name}{rest}", words(n / size))
}
/// " (দুইশত টাকা)" (utils/takaWords.js); অঙ্ক না বোঝা গেলে খালি
pub fn in_words(amount: &str) -> String {
    let Some(paisa) = amount.trim().parse::<f64>().ok().map(|n| (n * 100.0 + 0.5).floor()).filter(|n| (0.0..9e15).contains(n)).map(|n| n as u64) else { return String::new() };
    let small = if paisa % 100 > 0 { format!(" {} পয়সা", words(paisa % 100)) } else { String::new() };
    format!(" ({} টাকা{small})", words(paisa / 100))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters() {
        assert_eq!((in_words("200.00"), in_words("12345678.5"), in_words("x")), (" (দুইশত টাকা)".into(), " (এক কোটি তেইশ লক্ষ পঁয়তাল্লিশ হাজার ছয়শত আটাত্তর টাকা পঞ্চাশ পয়সা)".into(), String::new()));
        assert_eq!((clip("abcdef", 3), clip("abc", 3), clip("কখ😀গ", 3)), ("abc…".into(), "abc".into(), "কখ…".into()));
        let t = trouble("launch_failed", "scorpio", &json!({ "game": "a<b", "user": null, "n": 5 }), 2, "এখন");
        assert!(t.starts_with("🎮⚠️ <b>গেম চালু হয়নি</b>\nপ্রোভাইডার: <b>scorpio</b>\ngame: <code>a&lt;b</code>\nn: <code>5</code>\n(গত বার্তার পর একই সমস্যা আরও 2 বার)\n👉 "), "{t}");
        let e = Event { title: "শিরোনাম", fields: vec![("ক".into(), "১".into()), ("খ".into(), String::new())], ip: "1.1.1.1", ..Event::default() }.text();
        assert!(e.starts_with("🛡️ <b>শিরোনাম</b>\nক: ১\nIP: <code>1.1.1.1</code>\nসময়: 20") && e.contains("\n\n⚠️"), "{e}");
    }
}
