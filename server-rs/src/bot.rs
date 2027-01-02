//! Telegram বট (routes/telegramWebhook.js, services/telegramAdmin.js, telegramAccess.js, telegramWebhookSetup.js, telegram-bot.js):
//! ডিপোজিট ও উইথড্র অনুমোদনের বোতাম, অপেক্ষমাণ তালিকা, সাপোর্টের উত্তর, আর মালিকের AI সহকারী।
//!
//! Telegram-এর পাঠানো কিছুই বিশ্বাস করা হয় না গোপন টোকেন মেলার আগে; তারপরও টাকার কাজে লাগে যুক্ত অ্যাডমিন, তার অনুমতি ও 2FA।
use hyper::{Response, StatusCode};
use livo_core::js;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, LazyLock, Mutex};
use subtle::ConstantTimeEq;

use crate::approve::Desk;
use crate::db::{Db, Noted};
use crate::hub;
use crate::pg::{first, rows};
use crate::vendor::{self, How};
use crate::web::Call;
use crate::wire::{self, clip, html, Bot, Event, HOOK};
use crate::{full, Body};

pub const PATHS: [&str; 2] = ["/api/telegram/webhook", "/telegram-webhook"];
const LONGEST: usize = 2000;

fn env(k: &str) -> String {
    std::env::var(k).unwrap_or_default()
}
/// Render-এ বসাতে গিয়ে স্পেস বা কোট চলে এলেও মেলে
fn bare(v: &str) -> String {
    v.chars().filter(|c| !c.is_whitespace() && *c != '"' && *c != '\'').collect()
}
fn owners() -> HashSet<String> {
    env("TELEGRAM_ADMIN_USER_IDS").split([',', ';']).map(bare).filter(|v| !v.is_empty()).collect()
}
/// সেটিং-এর পরামর্শ লেখা যায় কি না: গ্রুপে শুধু বটকে দেওয়া কমান্ডে, নিজেদের কথা, ভয়েস বা ছবি বদলে নয়
fn asks(m: &Value) -> bool {
    !matches!(m["chat"]["type"].as_str(), Some("group" | "supergroup")) || m["text"].as_str().is_some_and(|t| js::trim(t).starts_with('/'))
}
fn in_team(chat: &Value) -> bool {
    wire::team().is_some_and(|t| bare(&t) == id_of(chat))
}
fn id_of(v: &Value) -> String {
    if v["id"].is_null() { String::new() } else { js::string(&v["id"]) }
}

/// webhook বসানো; না বসলে কারণটা মনে থাকে, বার্তায় লেখা যায়
pub async fn register(db: &Arc<Db>) -> Result<String, String> {
    let out = hook(db).await;
    if let Err(why) = &out {
        eprintln!("⚠️ Telegram webhook রেজিস্টার হয়নি: {why}");
    }
    if let Ok(mut h) = HOOK.lock() {
        *h = out.as_ref().err().cloned();
    }
    out
}
async fn hook(db: &Arc<Db>) -> Result<String, String> {
    let token = Bot::read(db).await.and_then(|b| b.token).ok_or("TELEGRAM_BOT_TOKEN সেট করা নেই")?;
    if let Some(why) = wire::hook_problem() {
        return Err(why.into());
    }
    let site = ["PUBLIC_APP_URL", "RENDER_EXTERNAL_URL"].iter().map(|k| env(k).trim().trim_end_matches('/').to_string()).find(|u| u.starts_with("https://")).ok_or("PUBLIC_APP_URL (https://...) সেট করা নেই")?;
    let url = format!("{site}{}", PATHS[0]);
    let body = json!({ "url": url, "secret_token": env("TELEGRAM_WEBHOOK_SECRET"), "allowed_updates": ["message", "callback_query"] });
    match wire::call(db, &token, "setWebhook", &body).await {
        Ok((_, v)) if v["ok"] == true => {
            println!("🔗 Telegram Webhook set: {url}");
            Ok(url)
        }
        Ok((s, v)) => Err(v["description"].as_str().map_or_else(|| format!("HTTP {s}"), String::from)),
        Err(_) => Err("network_error".into()),
    }
}

/// Telegram-এর একটা খবর; উত্তর সাথে সাথে, কাজ পেছনে
pub fn hear(path: &str, secret: &str, body: &[u8], db: &Arc<Db>, tz: &str) -> Option<Response<Body>> {
    let ours = env("TELEGRAM_WEBHOOK_SECRET");
    let answer = |s: StatusCode, t: &'static str| Response::builder().status(s).header("content-type", "text/plain; charset=utf-8").body(full(t)).ok();
    if ours.is_empty() || secret.len() != ours.len() || !bool::from(secret.as_bytes().ct_eq(ours.as_bytes())) {
        eprintln!("⚠️ {path}: অবৈধ বা অনুপস্থিত secret token — request বাতিল।");
        return if path == PATHS[0] { answer(StatusCode::FORBIDDEN, "Forbidden") } else { answer(StatusCode::UNAUTHORIZED, "Unauthorized") };
    }
    let update: Value = serde_json::from_slice(body).ok().filter(Value::is_object)?;
    if !again(&update["update_id"]) {
        let (db, tz, here) = (db.clone(), tz.to_string(), tokio::runtime::Handle::current());
        tokio::task::spawn_blocking(move || here.block_on(async move { Talk { db, tz }.turn(&update).await }));
    }
    answer(StatusCode::OK, "OK")
}
/// Telegram একই খবর কয়েকবার পাঠাতে পারে
fn again(id: &Value) -> bool {
    static SEEN: LazyLock<Mutex<(HashSet<String>, VecDeque<String>)>> = LazyLock::new(Mutex::default);
    let Ok(mut s) = SEEN.lock() else { return true };
    if id.is_null() {
        return false;
    }
    let k = js::string(id);
    if !s.0.insert(k.clone()) {
        return true;
    }
    s.1.push_back(k);
    if s.1.len() > 1000 {
        if let Some(old) = s.1.pop_front() {
            s.0.remove(&old);
        }
    }
    false
}

/// pay:approve:deposit:12 → (অনুমোদন কি না, ধরন, id)
fn button(data: &str) -> Option<(bool, &str, i32)> {
    let p: Vec<&str> = data.split(':').collect();
    let ["pay", what @ ("approve" | "reject"), kind @ ("deposit" | "withdraw"), id] = p[..] else { return None };
    let good = (1..=9).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit());
    good.then(|| Some((what == "approve", kind, id.parse().ok()?)))?
}
/// "/reply@bot 12 লেখা" → (12, লেখা)
fn reply_of(text: &str) -> Option<(i32, &str)> {
    let rest = command(text, "/reply")?;
    let (id, said) = rest.split_once(char::is_whitespace)?;
    let good = (1..=9).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit());
    let said = said.trim_start();
    (good && !said.is_empty()).then(|| Some((id.parse().ok()?, said)))?
}
/// নির্দেশের পরের লেখা; নির্দেশটা না হলে None
fn command<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let rest = text.strip_prefix(name)?;
    let rest = match rest.strip_prefix('@') {
        Some(r) => r.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_'),
        None => rest,
    };
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| rest.trim_start())
}
/// আমাদের বটের সাপোর্ট-বার্তার প্রথম লাইন থেকে ইউজার
fn target(replied: &Value, token: &str) -> Option<i32> {
    let bot = token.split(':').next().filter(|b| !b.is_empty())?;
    (id_of(&replied["from"]) == bot).then_some(())?;
    let line = replied["text"].as_str()?.lines().next()?.strip_prefix("🎫 SUPPORT #U")?;
    let id = line.split(' ').next()?;
    let tail = &line[id.len()..];
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    (digits(id) && id.len() <= 9 && (tail.is_empty() || tail.strip_prefix(" #M").is_some_and(digits))).then(|| id.parse().ok())?
}
/// HTML চিহ্ন ও javascript: বাদ (middleware/validate.js sanitizeText)
fn plain(s: &str) -> String {
    crate::desk::sanitize(s, LONGEST).unwrap_or_default()
}

struct Talk {
    db: Arc<Db>,
    tz: String,
}
impl Talk {
    async fn row(&self, sql: &str, args: &crate::pg::Args<'_>) -> Option<Value> {
        first(&**self.db.get().await?, sql, args).await
    }
    /// Bot API-র উত্তর; ব্যর্থ হলে None
    async fn api(&self, method: &str, body: Value) -> Option<Value> {
        let token = Bot::read(&self.db).await?.token?;
        match wire::call(&self.db, &token, method, &body).await {
            Ok((_, v)) if v["ok"] == true => Some(v),
            Ok((s, v)) => {
                eprintln!("[telegram] {method} ব্যর্থ: {}", v["description"].as_str().map_or_else(|| format!("HTTP {s}"), String::from));
                None
            }
            Err(f) => {
                eprintln!("[telegram] {method}: {}", f.text);
                None
            }
        }
    }
    async fn say(&self, chat: &Value, text: &str) -> bool {
        self.api("sendMessage", json!({ "chat_id": chat, "text": text, "parse_mode": "HTML" })).await.is_some()
    }
    /// বোতাম, /pending ও উত্তর কে ব্যবহার করতে পারে। env-এ কোনো id না থাকলে তবেই প্যানেলের chat id ধরা হয়,
    /// নইলে শুধু সেটিংসের অনুমতি দিয়ে টাকা অনুমোদনের ক্ষমতা নেওয়া যেত
    async fn owner(&self, chat: &Value, from: &Value) -> bool {
        let (c, f) = (id_of(chat), id_of(from));
        if c.is_empty() || f.is_empty() || js::truthy(&from["is_bot"]) {
            return false;
        }
        let users = owners();
        let mut room = ["TELEGRAM_ADMIN_CHAT_ID", "TELEGRAM_CHAT_ID"].iter().map(|k| bare(&env(k))).find(|v| !v.is_empty()).unwrap_or_default();
        if room.is_empty() && users.is_empty() {
            room = Bot::read(&self.db).await.and_then(|b| b.chat).map(|v| bare(&v)).unwrap_or_default();
        }
        if c == f { users.contains(&f) || f == room } else { users.contains(&f) && ((!room.is_empty() && c == room) || in_team(chat)) }
    }
    /// যে চ্যাটে খবর যায় শুধু সেখানেই কারণ বলা হয়; অন্যখানে চুপ
    async fn hint(&self, chat: &Value, from: &Value) -> Option<String> {
        let ours = Bot::read(&self.db).await?.chat?;
        (!from.is_null() && (id_of(chat) == bare(&ours) || in_team(chat))).then(|| format!("⛔ অনুমতি নেই। Render-এ TELEGRAM_ADMIN_USER_IDS={} বসিয়ে redeploy দিন।", id_of(from)))
    }
    async fn audit(&self, from: &str, admin: Option<(i32, &str)>, action: &str, category: &str, failed: bool, risk: &str, details: Value) {
        let guest = format!("TELEGRAM:{from}");
        let (id, name) = admin.map_or((None, guest.as_str()), |(id, n)| (Some(id), n));
        let put = async {
            self.db
                .get()
                .await?
                .execute(
                    "INSERT INTO audit_logs (actor_type, actor_id, actor_username, action, category, status, risk_level, details) VALUES ('admin', $1, $2, $3, $4, $5, $6, $7)",
                    &[&id, &name, &action, &category, &if failed { "failure" } else { "success" }, &risk, &crate::redact::details(&details)],
                )
                .await
                .noted()
        };
        put.await;
    }

    async fn turn(&self, u: &Value) {
        if u["callback_query"].is_object() {
            return self.pressed(&u["callback_query"]).await;
        }
        let m = &u["message"];
        if !m.is_object() {
            return;
        }
        let (chat, from) = (&m["chat"], &m["from"]);
        if !self.owner(chat, from).await {
            if !asks(m) && in_team(chat) {
                return;
            }
            if asks(m) {
                if let Some(h) = self.hint(chat, from).await {
                    self.say(&chat["id"], &h).await;
                }
            }
            return self.assistant(m).await;
        }
        let text = js::trim(m["text"].as_str().unwrap_or(""));
        if command(text, "/pending").is_some_and(str::is_empty) {
            return self.pending(&chat["id"]).await;
        }
        if command(text, "/reply").is_some() {
            match reply_of(text) {
                Some((user, said)) => self.answer(m, user, said).await,
                None => {
                    self.say(&chat["id"], "ব্যবহার: <code>/reply userId আপনার উত্তর</code>").await;
                }
            }
            return;
        }
        if m["reply_to_message"].is_object() && !text.starts_with('/') {
            let token = Bot::read(&self.db).await.and_then(|b| b.token).unwrap_or_default();
            if let Some(user) = target(&m["reply_to_message"], &token) {
                if text.is_empty() {
                    self.say(&chat["id"], "শুধু টেক্সট উত্তর পাঠানো যায়।").await;
                } else {
                    self.answer(m, user, text).await;
                }
                return;
            }
        }
        if !trusted(m) {
            if !asks(m) {
                return;
            }
            if in_team(chat) {
                self.say(&chat["id"], "/pending = অপেক্ষমাণ ডিপোজিট ও উইথড্র\nসাপোর্টের মেসেজে Reply দিলে উত্তর ইউজারের কাছে যায়").await;
                return;
            }
            self.say(&chat["id"], &format!("ℹ️ AI assistant চালু করতে Render-এ TELEGRAM_ADMIN_CHAT_ID={} ও TELEGRAM_ADMIN_USER_IDS={} দুটোই লাগবে।\n/pending ও সাপোর্ট রিপ্লাই কাজ করবে।", id_of(chat), id_of(from))).await;
            return;
        }
        self.assistant(m).await;
    }
    async fn pending(&self, chat: &Value) {
        let read = async { rows(&**self.db.get().await?, &format!("{} WHERE pr.status = 'pending' AND pr.type IN ('deposit','withdraw') AND pr.gateway IS NULL ORDER BY pr.created_at ASC, pr.id ASC LIMIT 10", wire::REQUESTS), &[]).await };
        let Some(list) = read.await else {
            self.say(chat, "❌ তালিকা আনা যায়নি।").await;
            return;
        };
        if list.is_empty() {
            self.say(chat, "✅ কোনো অপেক্ষমাণ ডিপোজিট/উইথড্র নেই।").await;
            return;
        }
        for p in &list {
            let (text, buttons) = wire::request(p, "");
            let mut b = json!({ "chat_id": chat, "text": text, "parse_mode": "HTML" });
            if !buttons.is_null() {
                b["reply_markup"] = buttons;
            }
            self.api("sendMessage", b).await;
        }
        self.say(chat, &format!("মোট দেখানো হলো: {}টি (একবারে সর্বোচ্চ ১০টি, পুরনোটা আগে)।", list.len())).await;
    }

    // ---------- বোতাম ----------
    async fn reply(&self, q: &Value, text: &str, loud: bool) {
        self.api("answerCallbackQuery", json!({ "callback_query_id": q["id"], "text": text, "show_alert": loud })).await;
    }
    /// বার্তার শেষে ফল লেখা, বোতাম সরিয়ে
    async fn finish(&self, m: &Value, line: &str) {
        let had: String = clip(m["text"].as_str().unwrap_or(""), 3500).trim_end_matches('…').into();
        let text = format!("{}\n\n<b>{}</b>", html(&had), html(line));
        if self.api("editMessageText", json!({ "chat_id": m["chat"]["id"], "message_id": m["message_id"], "text": text, "parse_mode": "HTML" })).await.is_none() {
            self.say(&m["chat"]["id"], &text).await;
        }
    }
    async fn pressed(&self, q: &Value) {
        let (from, m) = (&q["from"], &q["message"]);
        let who = if from.is_object() { id_of(from) } else { "unknown".into() };
        if !self.owner(&m["chat"], from).await {
            eprintln!("⚠️ অননুমোদিত Telegram callback (chat={}, user={who})", id_of(&m["chat"]));
            self.audit(&who, None, "TELEGRAM_CALLBACK_UNAUTHORIZED", "security", true, "high", json!({})).await;
            let say = self.hint(&m["chat"], from).await.unwrap_or_else(|| "অনুমতি নেই।".into());
            return self.reply(q, &say, true).await;
        }
        let Some((yes, kind, id)) = q["data"].as_str().and_then(button) else { return self.reply(q, "অচেনা অ্যাকশন।", true).await };
        let action = if yes { "approve" } else { "reject" };
        let sql = "SELECT u.id, u.username, u.totp_enabled, COALESCE(u.role = 'admin' AND NOT COALESCE(u.is_banned, false) AND u.deleted_at IS NULL AND (r.key = 'super_admin' OR (r.permissions::jsonb->$2) = 'true'::jsonb), false) AS may
                     FROM users u LEFT JOIN roles r ON r.key = u.role_key WHERE u.telegram_user_id::text = $1";
        let Some(a) = self.row(sql, &[&who, &if yes { "payments_approve" } else { "payments_reject" }]).await else { return self.reply(q, "অনুমতি যাচাই করা যায়নি, কিছুই বদলায়নি।", true).await };
        let admin = a["id"].as_i64().map(|n| (n as i32, a["username"].as_str().unwrap_or("")));
        let refused = if admin.is_none() {
            Some(("not_linked", "এই Telegram অ্যাকাউন্ট কোনো অ্যাডমিনের সাথে যুক্ত নয়। অ্যাডমিন প্যানেল → Telegram → \"আমার Telegram যুক্ত করুন\"।"))
        } else if a["may"] != true {
            Some(("no_permission", "যুক্ত অ্যাডমিন অ্যাকাউন্টের এই কাজের অনুমতি নেই।"))
        } else if a["totp_enabled"] != true {
            Some(("no_2fa", "যুক্ত অ্যাডমিন অ্যাকাউন্টে 2FA চালু নেই। আগে অ্যাডমিন প্যানেলে 2FA চালু করুন।"))
        } else {
            None
        };
        let f = |k: &str, v: String| (k.to_string(), v);
        if let Some((why, says)) = refused {
            self.audit(&who, admin, "TELEGRAM_PAYMENT_DENIED", "security", true, "high", json!({ "requestId": id, "type": kind, "action": action, "reason": why, "telegramUserId": who })).await;
            let fields = vec![f("রিকোয়েস্ট", format!("#{id}")), f("কাজ", action.into()), f("কারণ", why.into()), f("Telegram ID", who.clone())];
            wire::post(&self.db, "security", Event { icon: "⛔", title: "Telegram থেকে পেমেন্ট অ্যাকশন আটকানো হয়েছে", who: admin.map(|(i, n)| (n, i)), fields, ip: "", ..crate::wire::Event::default() }.text(), false);
            return self.reply(q, says, true).await;
        }
        let Some((admin_id, name)) = admin else { return };
        self.reply(q, "⏳ প্রসেস হচ্ছে…", false).await;
        let Some(now) = self.row("SELECT type, status, user_id, amount FROM payment_requests WHERE id = $1", &[&id]).await else {
            self.say(&m["chat"]["id"], &format!("❌ রিকোয়েস্ট #{id}: সার্ভার ত্রুটি। অ্যাডমিন প্যানেলে স্ট্যাটাস যাচাই করুন।")).await;
            return;
        };
        if now["type"] != kind {
            return self.finish(m, &format!("⚠️ রিকোয়েস্ট #{id} পাওয়া যায়নি।")).await;
        }
        let user = now["user_id"].as_i64().unwrap_or(0) as i32;
        let notice = match self.settle(yes, id).await {
            Some(Some(n)) => n,
            Some(None) => {
                let s = self.row("SELECT status FROM payment_requests WHERE id = $1", &[&id]).await.unwrap_or_default();
                return self.finish(m, &format!("ℹ️ রিকোয়েস্ট #{id} আগেই প্রসেস হয়েছে (status: {})।", s["status"].as_str().unwrap_or("unknown"))).await;
            }
            None => {
                self.say(&m["chat"]["id"], &format!("❌ রিকোয়েস্ট #{id} প্রসেস করা যায়নি, কিছুই বদলায়নি। আবার চেষ্টা করুন।")).await;
                return;
            }
        };
        if yes && kind == "deposit" {
            crate::referral::after_deposit(&self.db, user, id).await;
        }
        hub::notice(&self.db, notice).await;
        let amount = now["amount"].as_str().unwrap_or("");
        self.audit(&who, admin, if yes { "PAYMENT_APPROVED" } else { "PAYMENT_REJECTED" }, "financial", false, "high", json!({ "requestId": id, "userId": user, "type": kind, "amount": amount, "telegramUserId": who })).await;
        let log = async {
            self.db.get().await?.execute("INSERT INTO admin_logs (admin_id, admin_username, action_type, details) VALUES ($1, $2, $3, $4)", &[&admin_id, &name, &format!("{kind}_{action}"), &format!("{kind} #{id} {} via Telegram", if yes { "approved" } else { "rejected" })]).await.noted()
        };
        log.await;
        let sum = if kind == "deposit" { format!("{amount} টাকা{}", wire::in_words(amount)) } else { amount.into() };
        let title = format!("Telegram থেকে {kind} {} করা হয়েছে", if yes { "অনুমোদন" } else { "বাতিল" });
        let fields = vec![f("রিকোয়েস্ট", format!("#{id}")), f("পরিমাণ", sum), f("Telegram ID", who.clone())];
        wire::post(&self.db, "security", Event { icon: if yes { "✅" } else { "❌" }, title: &title, who: Some((name, admin_id)), fields, ip: "", ..crate::wire::Event::default() }.text(), false);
        let by = from["username"].as_str().filter(|u| !u.is_empty()).map_or_else(|| format!("user {who}"), |u| format!("@{u}"));
        let back = if !yes && kind == "withdraw" { " — টাকা ইউজারকে ফেরত দেওয়া হয়েছে" } else { "" };
        self.finish(m, &format!("{} #{id} ({by}){back}", if yes { "✅ Approved" } else { "❌ Rejected" })).await;
    }
    /// Some(None) = আগেই মেটানো; None = কিছুই বদলায়নি
    async fn settle(&self, yes: bool, id: i32) -> Option<Option<i32>> {
        let mut db = self.db.get().await?;
        let tx = db.transaction().await.noted()?;
        let desk = Desk { tx: &tx, tz: &self.tz };
        let Some(a) = desk.locked(id).await? else { return Some(None) };
        let notice = if yes { desk.credit(&a).await? } else { desk.refuse(&a).await? };
        tx.commit().await.noted()?;
        Some(Some(notice))
    }

    // ---------- সাপোর্টের উত্তর ----------
    async fn answer(&self, m: &Value, user: i32, said: &str) {
        let chat = &m["chat"]["id"];
        let text = plain(said);
        if js::len16(said) > LONGEST || text.is_empty() {
            let why = if text.is_empty() { "উত্তর খালি।".into() } else { format!("উত্তর {LONGEST} অক্ষরের বেশি।") };
            self.say(chat, &format!("❌ পাঠানো যায়নি: {why}")).await;
            return;
        }
        let work = async {
            let u = self.row("SELECT username, role FROM users WHERE id = $1", &[&user]).await?;
            if !u.is_object() || u["role"] == "admin" {
                return Some(None);
            }
            let mut r = self.row("INSERT INTO chat_messages (sender_id, receiver_id, message, is_admin, is_read, created_at) VALUES (NULL, $1, $2, true, false, NOW()) RETURNING id, created_at", &[&user, &text]).await.filter(Value::is_object)?;
            crate::admin::stamps(&mut r);
            self.db.get().await?.execute("UPDATE chat_messages SET is_read = true WHERE sender_id = $1 AND is_admin = false AND is_read = false", &[&user]).await.noted();
            hub::chat(user, None, Some(user), &text, true, r["created_at"].as_str().unwrap_or(""));
            hub::seen_by_admin(user);
            hub::advance(&self.db, user, true).await;
            hub::tell(&self.db, user, "সাপোর্ট থেকে নতুন উত্তর", &text.chars().take(200).collect::<String>(), "info", "message").await;
            Some(Some((r["id"].clone(), u["username"].as_str().unwrap_or("").to_string())))
        };
        match work.await {
            Some(Some((id, name))) => {
                self.audit(&id_of(&m["from"]), None, "TELEGRAM_SUPPORT_REPLY", "security", false, "low", json!({ "userId": user, "messageId": id })).await;
                self.say(chat, &format!("✅ {} (user_id: {user})-কে উত্তর পাঠানো হয়েছে।", html(&name))).await;
            }
            Some(None) => {
                self.say(chat, &format!("❌ পাঠানো যায়নি: ইউজার #{user} পাওয়া যায়নি।")).await;
            }
            None => {
                self.say(chat, "❌ উত্তর পাঠানো যায়নি (সার্ভার ত্রুটি)। অ্যাডমিন প্যানেল যাচাই করুন।").await;
            }
        }
    }

    // ---------- মালিকের AI সহকারী (শুধু কথা; কোড, সার্ভার বা ডাটাবেসে হাত নেই) ----------
    async fn assistant(&self, m: &Value) {
        static KEPT: LazyLock<Mutex<HashMap<String, Vec<Value>>>> = LazyLock::new(Mutex::default);
        let Some(text) = m["text"].as_str().filter(|t| !t.is_empty()) else { return };
        let chat = id_of(&m["chat"]);
        if !trusted(m) {
            let some = |v: String| if v.is_empty() { Value::Null } else { v.into() };
            wire::audit(&self.db, "TELEGRAM_BOT", "TELEGRAM_BOT_UNAUTHORIZED", "security", true, "high", &json!({ "chatId": some(chat), "fromId": some(id_of(&m["from"])) })).await;
            return;
        }
        let to = &m["chat"]["id"];
        let send = async |text: &str| self.api("sendMessage", json!({ "chat_id": to, "text": text })).await.is_some();
        if text == "/start" || text == "/clear" {
            if let Ok(mut k) = KEPT.lock() {
                k.remove(&chat);
            }
            if text == "/clear" {
                send("✅ কথোপকথন মুছে ফেলা হয়েছে!").await;
            } else {
                let hello = "🎮 *Bet420 AI Assistant*\n\nআমি তোমার Bet420 প্ল্যাটফর্মের AI Assistant!\n\n/pending - অপেক্ষমাণ ডিপোজিট/উইথড্র\n/reply userId উত্তর - সাপোর্ট রিপ্লাই\n/clear - কথোপকথন মুছো";
                self.api("sendMessage", json!({ "chat_id": to, "text": hello, "parse_mode": "Markdown" })).await;
            }
            return;
        }
        self.api("sendChatAction", json!({ "chat_id": to, "action": "typing" })).await;
        let mut talk = KEPT.lock().ok().and_then(|k| k.get(&chat).cloned()).unwrap_or_default();
        talk.push(json!({ "role": "user", "content": text }));
        // কথা সবসময় ইউজারের দিক থেকে শুরু
        while talk.len() > 9 || talk.first().is_some_and(|t| t["role"] != "user") {
            talk.remove(0);
        }
        let Ok(said) = self.think(&talk).await else {
            send("❌ সমস্যা হয়েছে, আবার চেষ্টা করো।").await;
            return;
        };
        if said.is_empty() {
            send("❌ কোনো উত্তর পাওয়া যায়নি, আবার চেষ্টা করো।").await;
            return;
        }
        for part in pieces(&said) {
            if !send(&part).await {
                break;
            }
        }
        talk.push(json!({ "role": "assistant", "content": said }));
        if let Ok(mut k) = KEPT.lock() {
            k.insert(chat, talk);
        }
    }
    async fn think(&self, talk: &[Value]) -> Result<String, ()> {
        const WHO: &str = "তুমি Bet420-র AI Assistant। Bet420 একটি অনলাইন গেমিং প্ল্যাটফর্ম, Rust ও PostgreSQL দিয়ে তৈরি।\nতুমি বাংলায় কথা বলবে এবং Bet420-র admin Mahmud-কে সাহায্য করবে।\n\nতুমি করতে পারবে:\n- Bet420-র কোড সম্পর্কে সাহায্য করা\n- Bug fix করতে সাহায্য করা\n- নতুন feature এর পরামর্শ দেওয়া\n\nতোমার কাছে কোড, সার্ভার বা ডাটাবেসের কোনো প্রবেশাধিকার নেই; কোনো ফাইল পড়তে বা বদলাতে পারো না। শুধু পরামর্শ দাও।\n\nসবসময় বাংলায় উত্তর দাও।";
        let model = Some(env("ANTHROPIC_MODEL")).filter(|m| !m.is_empty()).unwrap_or_else(|| "claude-opus-4-6".into());
        let host = crate::web::fake("TELEGRAM_FAKE_PORT").map_or_else(|| "https://api.anthropic.com".into(), |p| format!("http://127.0.0.1:{p}"));
        let headers = vec![("x-api-key", env("ANTHROPIC_API_KEY")), ("anthropic-version", "2023-06-01".into()), ("content-type", "application/json".into())];
        let c = Call { method: "POST", url: format!("{host}/v1/messages"), headers, body: Some(json!({ "model": model, "max_tokens": 2048, "system": WHO, "messages": talk }).to_string()) };
        let (status, raw) = vendor::call(&self.db, How { name: "ai", breaker: false, wait_ms: 60_000 }, c).await.map_err(|_| ())?;
        if status != 200 {
            eprintln!("[telegram] AI: HTTP {status}");
            return Err(());
        }
        let v: Value = serde_json::from_slice(&raw).map_err(|_| ())?;
        let parts: Vec<&str> = v["content"].as_array().into_iter().flatten().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect();
        Ok(js::trim(&parts.join("\n")).to_string())
    }
}
/// চ্যাট ও মানুষ দুটোই তালিকায় (telegram-bot.js isAuthorizedSender)
fn trusted(m: &Value) -> bool {
    let room = env("TELEGRAM_ADMIN_CHAT_ID");
    let users: HashSet<String> = env("TELEGRAM_ADMIN_USER_IDS").split(',').map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).collect();
    !js::truthy(&m["from"]["is_bot"]) && !room.is_empty() && id_of(&m["chat"]) == room && users.contains(&id_of(&m["from"]))
}
/// ৪০০০ অক্ষরের টুকরো, পারলে লাইনের শেষে
fn pieces(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest: Vec<char> = s.chars().collect();
    while !rest.is_empty() {
        let cut = if rest.len() <= 3000 { rest.len() } else { rest[..3000].iter().rposition(|c| *c == '\n').filter(|i| *i >= 1500).unwrap_or(3000) };
        let tail = rest.split_off(cut);
        out.push(rest.into_iter().collect());
        rest = tail;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading() {
        assert_eq!(button("pay:approve:deposit:12"), Some((true, "deposit", 12)));
        for bad in ["pay:approve:deposit:", "pay:approve:bonus:1", "pay:ok:deposit:1", "pay:approve:deposit:1:2", "pay:approve:deposit:1234567890", "x"] {
            assert_eq!(button(bad), None, "{bad}");
        }
        assert_eq!((reply_of("/reply 7 হ্যালো ভাই"), reply_of("/reply@livo_bot 7  x\ny"), reply_of("/reply 7"), reply_of("/reply x y"), reply_of("/replyall 7 x")), (Some((7, "হ্যালো ভাই")), Some((7, "x\ny")), None, None, None));
        assert_eq!((command("/pending", "/pending"), command("/pending@b", "/pending"), command("/pendingx", "/pending")), (Some(""), Some(""), None));
        let r = |t: &str, id: i64| json!({ "from": { "id": id }, "text": t });
        assert_eq!(target(&r("🎫 SUPPORT #U15 #M9\nx", 42), "42:abc"), Some(15));
        assert_eq!(target(&r("🎫 SUPPORT #U15", 42), "42:abc"), Some(15));
        for (t, id) in [("🎫 SUPPORT #U15 #M9\nx", 43), ("x\n🎫 SUPPORT #U15", 42), ("🎫 SUPPORT #U15 hi", 42), ("🎫 SUPPORT #Ux", 42)] {
            assert_eq!(target(&r(t, id), "42:abc"), None, "{t}");
        }
        let m = |kind: &str, text: Value| asks(&json!({ "chat": { "id": -100, "type": kind }, "text": text }));
        assert!(m("supergroup", "/start".into()) && m("private", "হ্যালো".into()) && m("private", Value::Null));
        assert!(!m("supergroup", "হ্যালো".into()) && !m("group", Value::Null) && !m("supergroup", Value::Null));
        assert_eq!(pieces(&"ক".repeat(7000)).iter().map(|p| p.chars().count()).collect::<Vec<_>>(), [3000, 3000, 1000]);
    }
}
