//! কাজ শেষ হওয়ার পরের ভাগ: খাতা, খোলা পাতায় খবর, রেফারেল, Telegram, ইমেইল, ডিভাইস চেনা (আগে middleware/gatewayBans.js-এ)।
//!
//! take() সব করে; যা চেনে না তা ফেরত দেয়, back.rs লগে লেখে।
use livo_core::js;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{Read, Seek, SeekFrom};
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use crate::db::{Db, Noted};
use crate::hub;
use crate::pg::{first, rows};
use crate::texts::{Languages, Texts};
use crate::wire::{self, clip, html, Event, Letter};

pub struct Side {
    pub pool: Arc<Db>,
    pub tz: String,
    pub words: Arc<Languages>,
    pub root: PathBuf,
}
static SIDE: OnceLock<Side> = OnceLock::new();
pub fn start(s: Side) {
    SIDE.set(s).ok();
}
fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn num(v: &Value) -> i32 {
    v.as_i64().or_else(|| v.as_str()?.parse().ok()).unwrap_or(0) as i32
}

// ---------- কোন যন্ত্র, কোথা থেকে ----------
pub struct Device {
    pub browser: &'static str,
    pub os: &'static str,
    pub kind: &'static str,
}
impl Device {
    pub fn of(agent: &str) -> Device {
        let a = agent.to_lowercase();
        let has = |w: &str| a.contains(w);
        let os = if has("windows nt 10") {
            "Windows 10/11"
        } else if has("windows nt") {
            "Windows"
        } else if has("mac os x") && !has("iphone") && !has("ipad") {
            "macOS"
        } else if has("iphone") {
            "iOS"
        } else if has("ipad") {
            "iPadOS"
        } else if has("android") {
            "Android"
        } else if has("linux") {
            "Linux"
        } else {
            "Unknown OS"
        };
        let browser = if has("edg/") {
            "Edge"
        } else if has("opr/") || has("opera") {
            "Opera"
        } else if has("samsungbrowser") {
            "Samsung Internet"
        } else if has("chrome/") {
            "Chrome"
        } else if has("crios/") {
            "Chrome (iOS)"
        } else if has("fxios/") {
            "Firefox (iOS)"
        } else if has("firefox/") {
            "Firefox"
        } else if has("safari/") && has("version/") {
            "Safari"
        } else {
            "Unknown Browser"
        };
        let kind = if has("ipad") || has("tablet") { "Tablet" } else if has("mobile") || has("iphone") || has("android") { "Mobile" } else { "Desktop" };
        Device { browser, os, kind }
    }
    pub fn name(&self) -> String {
        format!("{} · {}{}", self.browser, self.os, if self.kind == "Desktop" { String::new() } else { format!(" ({})", self.kind) })
    }
}
/// আনুমানিক জায়গা, geoip-lite-এর ফাইল থেকে; পুরো ফাইল মেমরিতে না তুলে কয়েক জায়গায় পড়া
fn place(root: &std::path::Path, ip: &str) -> Option<String> {
    let addr: IpAddr = ip.parse::<IpAddr>().ok()?.to_canonical();
    let dir = ["build/geoip", "node_modules/geoip-lite/data"].iter().map(|d| root.join(d)).find(|d| d.exists())?;
    let (file, size, key): (_, u64, Vec<u8>) = match addr {
        IpAddr::V4(a) => {
            if a.is_private() {
                return None;
            }
            ("geoip-city.dat", 24, a.octets().to_vec())
        }
        IpAddr::V6(a) => ("geoip-city6.dat", 48, a.octets().to_vec()),
    };
    let wide = key.len();
    let mut f = std::fs::File::open(dir.join(file)).ok()?;
    let (mut low, mut high) = (0, f.metadata().ok()?.len() / size);
    let mut b = vec![0u8; size as usize];
    let at = loop {
        if low >= high {
            return None;
        }
        let mid = (low + high) / 2;
        f.seek(SeekFrom::Start(mid * size)).ok()?;
        f.read_exact(&mut b).ok()?;
        if b[..wide] > key[..] {
            high = mid;
        } else if b[wide..wide * 2] < key[..] {
            low = mid + 1;
        } else {
            break u32::from_be_bytes(b[wide * 2..wide * 2 + 4].try_into().ok()?);
        }
    };
    let mut names = std::fs::File::open(dir.join("geoip-city-names.dat")).ok()?;
    let mut n = [0u8; 88];
    names.seek(SeekFrom::Start(u64::from(at) * 88)).ok()?;
    names.read_exact(&mut n).ok()?;
    let part = |a: usize, z: usize| String::from_utf8_lossy(&n[a..z]).trim_end_matches('\0').split('\0').next().unwrap_or("").to_string();
    let all: Vec<String> = [part(42, 88), part(2, 5), part(0, 2)].into_iter().filter(|p| !p.is_empty()).collect();
    (!all.is_empty()).then(|| all.join(", "))
}
pub fn location(ip: &str) -> String {
    if ip.is_empty() || ip == "127.0.0.1" || ip == "::1" || ip.starts_with("192.168.") || ip.starts_with("10.") {
        return "Local/Unknown".into();
    }
    SIDE.get().and_then(|s| place(&s.root, ip)).unwrap_or_else(|| "Unknown".into())
}

/// যার অনুরোধ
#[derive(Default, Clone)]
struct From {
    ip: String,
    agent: String,
    request: Option<String>,
}
struct Entry<'a> {
    /// user, admin, system
    side: &'a str,
    id: Option<i32>,
    name: &'a str,
    action: &'a str,
    category: &'a str,
    failed: bool,
    risk: &'a str,
    details: Value,
}
impl Side {
    async fn row(&self, sql: &str, args: &crate::pg::Args<'_>) -> Option<Value> {
        first(&**self.pool.get().await?, sql, args).await
    }
    async fn run(&self, sql: &str, args: &crate::pg::Args<'_>) -> Option<u64> {
        self.pool.get().await?.execute(sql, args).await.noted()
    }
    async fn audit(&self, f: &From, e: Entry<'_>) {
        let d = Device::of(&f.agent);
        let ip = (!f.ip.is_empty()).then_some(f.ip.as_str());
        self.run(
            "INSERT INTO audit_logs (actor_type, actor_id, actor_username, action, category, status, risk_level, details, ip_address, device_name, browser, os, location, request_id) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14)",
            &[&e.side, &e.id, &e.name, &e.action, &e.category, &if e.failed { "failure" } else { "success" }, &e.risk, &crate::redact::details(&e.details), &ip.unwrap_or(""), &d.name(), &d.browser, &d.os, &location(&f.ip), &f.request],
        )
        .await;
    }
    /// অ্যাডমিন খাতা ও কাজের খাতা (services/auditLog.js logAdminAction)
    pub async fn admin_log(&self, id: Option<i32>, name: &str, action: &str, details: &str, ip: Option<&str>) {
        let details = crate::redact::text(details);
        self.run(
            "WITH a AS (INSERT INTO admin_logs (admin_id, admin_username, action_type, details, ip_address) VALUES ($1, $2, $3, $4, $5)) INSERT INTO activity_logs (user_id, username, action_type, details, ip_address) VALUES ($1, $2, $3, $4, $5)",
            &[&id, &name, &action, &details, &ip],
        )
        .await;
    }
    /// শুধু অ্যাডমিন খাতা (routes/auth.js logSystemEvent)
    async fn plain_log(&self, id: i32, name: &str, action: &str, details: &str, ip: Option<&str>) {
        self.run("INSERT INTO admin_logs (admin_id, admin_username, action_type, details, ip_address) VALUES ($1, $2, $3, $4, $5)", &[&id, &name, &action, &details, &ip]).await;
    }
    async fn says(&self, user: i32) -> Option<Arc<Texts>> {
        let r = self.row("SELECT preferred_language AS l FROM users WHERE id = $1", &[&user]).await.unwrap_or_default();
        self.words.get(text(&r, "l").to_lowercase().starts_with("en"))
    }
    /// নিরাপত্তার নোটিশ, ইউজারের নিজের ভাষায়
    async fn security(&self, user: i32, key: &str, fill: &[(&str, &Value)]) {
        let Some(t) = self.says(user).await else { return };
        let say = |k: String| fill.iter().fold(t.get(&k), |s, (n, v)| s.replace(&format!("{{{n}}}"), &js::string(v)));
        hub::tell(&self.pool, user, &say(format!("{key}_title")), &say(format!("{key}_message")), "warning", "general").await;
    }
    async fn pin(&self, user: i32, event: &str, ip: &str) {
        let ip = (!ip.is_empty()).then_some(ip);
        let Some(r) = self.row("INSERT INTO withdraw_pin_logs (user_id, action_type, actor_type, ip_address) VALUES ($1, $2, 'user', $3) RETURNING id", &[&user, &event, &ip]).await else { return };
        // এখানে যন্ত্র বা ঠিকানা লেখা হয় না
        self.run(
            "INSERT INTO audit_logs (actor_type, actor_username, action, category, status, risk_level, details) VALUES ('user', NULL, $1, 'security', 'success', 'low', $2)",
            &[&format!("withdraw_pin_{event}"), &json!({ "userId": user, "actionType": event, "legacyId": r["id"] })],
        )
        .await;
    }
    /// সেশন মোছা ও তার খোলা সংযোগ বন্ধ
    async fn end(&self, sids: &[String]) {
        if !sids.is_empty() {
            self.run("DELETE FROM user_sessions WHERE sid = ANY($1::text[])", &[&sids]).await;
            sids.iter().for_each(|s| hub::kick(&format!("sid:{s}")));
        }
    }
    async fn end_others(&self, user: i32, keep: &str, deep: bool) {
        self.run("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL AND family_id NOT IN (SELECT family_id FROM refresh_tokens WHERE user_id = $1 AND sid = $2 AND revoked_at IS NULL)", &[&user, &keep]).await;
        let read = async { rows(&**self.pool.get().await?, "UPDATE device_sessions SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL AND sid != $2 RETURNING sid", &[&user, &keep]).await };
        let sids: Vec<String> = read.await.unwrap_or_default().iter().map(|r| text(r, "sid").into()).collect();
        self.end(&sids).await;
        if deep {
            // অ্যাডমিন লগইনের device_sessions সারি থাকে না
            let read = async { rows(&**self.pool.get().await?, "SELECT sid FROM user_sessions WHERE sess->'user'->>'id' = $1::int::text AND sid <> $2", &[&user, &keep]).await };
            let more: Vec<String> = read.await.unwrap_or_default().iter().map(|r| text(r, "sid").into()).collect();
            self.end(&more).await;
        }
        if !sids.is_empty() {
            self.admin_log(None, "PASSWORD_CHANGE", "ALL_OTHER_SESSIONS_REVOKED", &format!("ইউজার #{user} — {}টি অন্য ডিভাইস থেকে লগআউট করা হয়েছে", sids.len()), None).await;
        }
    }
    async fn end_all(&self, user: i32) {
        self.run("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL", &[&user]).await;
        let sql = "SELECT sid FROM device_sessions WHERE user_id = $1 AND revoked_at IS NULL AND COALESCE(sid, '') <> '' UNION SELECT sid FROM user_sessions WHERE sess->'user'->>'id' = $1::int::text";
        let read = async { rows(&**self.pool.get().await?, sql, &[&user]).await };
        let sids: Vec<String> = read.await.unwrap_or_default().iter().map(|r| text(r, "sid").into()).collect();
        self.end(&sids).await;
        self.run("UPDATE device_sessions SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL", &[&user]).await;
        if !sids.is_empty() {
            self.admin_log(None, "PASSWORD_RESET", "ALL_SESSIONS_REVOKED", &format!("ইউজার #{user} — সব সেশন বাতিল করা হয়েছে ({}টি)", sids.len()), None).await;
        }
    }

    /// লগইনের যন্ত্র লেখা, নতুন হলে ইমেইল (services/deviceTracking.js recordDeviceLogin): (ছাপ, নতুন কি না, জায়গা)
    async fn device(&self, b: &Value, f: &From) -> (String, bool, String) {
        let user = num(&b["user"]);
        let mark = Some(text(b, "fingerprint")).filter(|s| !s.is_empty()).or(Some(f.agent.as_str()).filter(|s| !s.is_empty())).unwrap_or("unknown");
        let mark: String = Sha256::digest(mark.as_bytes()).iter().take(16).map(|b| format!("{b:02x}")).collect();
        let (d, at, log) = (Device::of(&f.agent), location(&f.ip), num(&b["log"]));
        let new = self.row("SELECT 1 AS x FROM login_logs WHERE user_id = $1 AND device_signature = $2 AND id != $3 LIMIT 1", &[&user, &mark, &log]).await.is_some_and(|r| !r.is_object());
        if log > 0 {
            self.run("UPDATE login_logs SET device_signature = $1, is_new_device = $2, location = $3 WHERE id = $4", &[&mark, &new, &at, &log]).await;
        }
        let sid = text(b, "sid");
        if !sid.is_empty() {
            self.run(
                "INSERT INTO device_sessions (user_id, sid, device_signature, device_name, browser, os, device_type, ip, user_agent, is_new_device, location, created_at, last_activity) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,NOW(),NOW())
                 ON CONFLICT (sid) DO UPDATE SET user_id = EXCLUDED.user_id, device_signature = EXCLUDED.device_signature, device_name = EXCLUDED.device_name, browser = EXCLUDED.browser, os = EXCLUDED.os,
                   device_type = EXCLUDED.device_type, ip = EXCLUDED.ip, user_agent = EXCLUDED.user_agent, location = EXCLUDED.location, last_activity = NOW(), revoked_at = NULL",
                &[&user, &sid, &mark, &d.name(), &d.browser, &d.os, &d.kind, &f.ip, &f.agent, &new, &at],
            )
            .await;
        }
        if new {
            crate::sentinel::entered(&self.pool, user, &f.ip, &d.name()).await;
            self.admin_log(None, "SYSTEM", "NEW_DEVICE_LOGIN", &format!("ইউজার #{user} — নতুন ডিভাইস থেকে লগইন: {} — IP {} — {at}", d.name(), f.ip), None).await;
            let u = self.row("SELECT email, username FROM users WHERE id = $1", &[&user]).await.unwrap_or_default();
            if !text(&u, "email").is_empty() {
                crate::mail::post(&self.pool, &self.tz, "new_device", text(&u, "email").into(), json!({ "username": u["username"], "deviceName": d.name(), "ip": f.ip, "location": at, "time": wire::now_iso() }));
            }
        }
        (mark, new, at)
    }
    async fn scan(&self, what: Value) {
        if !crate::queue::add(&self.pool, "fraud_scan", &what, 0).await {
            eprintln!("[after] fraud_scan কিউতে ওঠেনি");
        }
    }
    /// নতুন অ্যাকাউন্ট: জালিয়াতি ও একই মানুষের আরেকটা অ্যাকাউন্ট খোঁজা
    async fn fresh(&self, b: &Value, f: &From, mark: Option<&str>) {
        let user = num(&b["user"]);
        let print = Some(text(b, "fingerprint")).filter(|s| !s.is_empty());
        self.scan(json!({ "kind": "registration", "userId": user, "args": { "ip": f.ip, "deviceFingerprint": print, "email": b["email"], "phone": b["phone"] } })).await;
        crate::fraud::twin(&self.pool, user, &f.ip, print, mark, &Device::of(&f.agent)).await;
    }
    async fn logs_in(&self, b: &Value, f: &From, joined: bool) {
        let user = num(&b["user"]);
        let mut mark = None;
        if joined {
            let (m, new, at) = self.device(b, f).await;
            self.scan(json!({ "kind": "login", "userId": user, "args": { "ip": f.ip, "isNewDevice": new, "location": at } })).await;
            mark = Some(m);
        }
        let note = &b["note"];
        if js::truthy(&note["linked"]) {
            self.security(user, "auth_google_linked", &[]).await;
        }
        if js::truthy(&note["fresh"]) {
            let mut b = b.clone();
            b["email"] = note["email"].clone();
            self.fresh(&b, f, mark.as_deref()).await;
        }
    }
    async fn registered(&self, b: &Value, f: &From) {
        let (mark, _, _) = self.device(b, f).await;
        let (user, mail) = (num(&b["user"]), text(b, "email"));
        if !mail.is_empty() {
            if let Some(token) = crate::accounts::random_hex(32) {
                let hash: String = Sha256::digest(token.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
                self.run("UPDATE users SET verification_token = $1, verification_token_expiry = NOW() + INTERVAL '24 hours', last_verification_sent_at = NOW() WHERE id = $2", &[&hash, &user]).await;
                crate::mail::post(&self.pool, &self.tz, "verification", mail.into(), json!({ "verifyUrl": format!("{}/verify-email/{token}", crate::sync::site()) }));
                self.plain_log(user, text(b, "username"), "EMAIL_VERIFICATION_SENT", &format!("রেজিস্ট্রেশনের সময় ভেরিফিকেশন ইমেইল পাঠানো হয়েছে: {mail}"), Some(&f.ip)).await;
            }
        }
        self.fresh(b, f, Some(&mark)).await;
    }
    async fn password_reset(&self, b: &Value, f: &From) {
        let user = num(&b["user"]);
        let e = Entry { side: "user", id: Some(user), name: text(b, "username"), action: "PASSWORD_RESET_COMPLETED", category: "auth", failed: false, risk: "high", details: json!({ "sessionsRevoked": true, "via": b["via"] }) };
        self.audit(f, e).await;
        self.end_all(user).await;
        if let Some(t) = self.words.get(b["english"] == true) {
            hub::tell(&self.pool, user, &t.get("notif_password_reset_title"), &t.get("notif_password_reset_body"), "security", "general").await;
        }
        let u = self.row("SELECT email FROM users WHERE id = $1 AND email_verified", &[&user]).await.unwrap_or_default();
        if !text(&u, "email").is_empty() {
            crate::mail::post(&self.pool, &self.tz, "password_changed", text(&u, "email").into(), json!({}));
        }
    }
    /// অ্যাডমিন টাকার অনুরোধ অনুমোদন বা বাতিল করেছে
    async fn reviewed(&self, b: &Value, f: &From) {
        let ids: Vec<i32> = b["done"].as_array().into_iter().flatten().map(num).collect();
        let yes = b["approve"] == true;
        let read = async { rows(&**self.pool.get().await?, "SELECT id, user_id, type, amount FROM payment_requests WHERE id = ANY($1::int[]) ORDER BY id", &[&ids]).await };
        let list = read.await.unwrap_or_default();
        if yes && b["sure"] == true {
            for r in list.iter().filter(|r| r["type"] == "deposit") {
                crate::referral::after_deposit(&self.pool, num(&r["user_id"]), num(&r["id"])).await;
            }
        }
        let why: String = text(b, "reason").chars().map(|c| if c < ' ' || c == '\u{7f}' { ' ' } else { c }).collect();
        let why: String = js::trim(&why).chars().take(500).collect();
        let (admin, name) = (num(&b["admin"]), text(b, "username"));
        if let Some(k) = b["bulk"].as_object() {
            let label = if yes { "বাল্ক পেমেন্ট অনুমোদন".into() } else { format!("বাল্ক পেমেন্ট বাতিল{}", if why.is_empty() { String::new() } else { format!(" (কারণ: {why})") }) };
            let ids: Vec<String> = k["ids"].as_array().into_iter().flatten().map(js::string).collect();
            let says = format!("{label}: {}টা সফল, {}টা ব্যর্থ (আইডি: {})", k["succeeded"], k["failed"], ids.join(","));
            self.plain_log(admin, name, if yes { "BULK_PAYMENT_APPROVE" } else { "BULK_PAYMENT_REJECT" }, &says, Some(&f.ip)).await;
            return;
        }
        for r in &list {
            let mut details = json!({ "requestId": r["id"], "userId": r["user_id"], "type": r["type"], "amount": r["amount"] });
            if !yes {
                details["reason"] = if why.is_empty() { Value::Null } else { why.as_str().into() };
            }
            let e = Entry { side: "admin", id: Some(admin), name, action: if yes { "PAYMENT_APPROVED" } else { "PAYMENT_REJECTED" }, category: "financial", failed: b["sure"] != true, risk: if yes { "high" } else { "medium" }, details };
            self.audit(f, e).await;
        }
    }
    /// ফেরত: যা চেনা নয়
    async fn settled(&self, b: &Value, f: &From) -> Option<Value> {
        let sure = b["sure"] == true;
        let market = num(&b["market"]);
        let mut left = None;
        if sure {
            for n in b["notices"].as_array().into_iter().flatten().map(num) {
                hub::notice(&self.pool, n).await;
                let r = self.row("SELECT user_id FROM notifications WHERE id = $1", &[&n]).await.unwrap_or_default();
                hub::bets_changed(num(&r["user_id"]), "settled");
            }
            let m = self.row("SELECT match_id FROM markets WHERE id = $1", &[&market]).await.unwrap_or_default();
            left = m.is_object().then(|| json!({ "kind": "edited", "what": "admin", "jobs": [["match", m["match_id"]]] }));
        }
        let (admin, name) = (num(&b["admin"]), text(b, "username"));
        let says = format!("Market #{market} settled — winning_runner={}, {} bets, {} winners{}", js::string(&b["winner"]), b["bets"], b["winners"], if sure { "" } else { " (COMMIT-এর ফল জানা যায়নি, যাচাই করুন)" });
        self.admin_log(Some(admin), name, "MARKET_SETTLED", &says, Some(&f.ip)).await;
        let details = json!({ "marketId": market.to_string(), "winningRunner": b["winner"], "betsSettled": b["bets"], "winnersCount": b["winners"] });
        self.audit(f, Entry { side: "admin", id: Some(admin), name, action: "MARKET_SETTLED", category: "financial", failed: !sure, risk: "high", details }).await;
        left
    }
    async fn edited(&self, b: &Value, f: &From) {
        let user = num(&b["user"]);
        match text(b, "what") {
            "card_added" => self.security(user, "card_added", &[("name", &b["name"]), ("last", &b["last"])]).await,
            "password" => self.end_others(user, text(b, "sid"), b["deep"] == true).await,
            what => {
                let (event, action, verb) = match what {
                    "pin_created" => ("created", "WITHDRAW_PIN_CREATED", "created"),
                    "pin_changed" => ("changed", "WITHDRAW_PIN_CHANGED", "changed"),
                    _ => ("reset", "WITHDRAW_PIN_RESET", "reset"),
                };
                if what == "pin_changed" {
                    self.pin(user, "verify_success", &f.ip).await;
                }
                self.pin(user, event, &f.ip).await;
                self.admin_log(Some(user), text(b, "username"), action, &format!("User #{user} {verb} their Withdraw PIN"), Some(&f.ip)).await;
                if what == "pin_reset" {
                    self.security(user, "pin_reset", &[]).await;
                }
            }
        }
    }
    async fn support(&self, b: &Value) {
        let (user, name, c) = (num(&b["user"]), text(b, "username"), &b["chat"]);
        if c.is_object() {
            hub::chat(user, Some(user), None, text(c, "message"), false, text(c, "createdAt"));
            hub::alert("chat", "নতুন সাপোর্ট মেসেজ", text(c, "message"));
        }
        if !text(b, "status").is_empty() {
            hub::support_status(user, text(b, "status"));
        }
        if b["alert"] == true {
            let title = self.words.get(b["english"] == true).map(|t| t.get("admin_chat_live_request_title")).unwrap_or_default();
            hub::alert("chat", &title, name);
        }
        let message = c["id"].as_i64();
        if !b["report"].is_null() && b["report"] != false {
            let d = &b["data"];
            let v = |k: &str| if text(d, k).is_empty() { "দেওয়া হয়নি".to_string() } else { format!("<code>{}</code>", html(text(d, k))) };
            let (icon, title) = if text(b, "category") == "withdraw" { ("💵", "উত্তোলনের সমস্যা") } else { ("💳", "জমার সমস্যা") };
            let when = if text(d, "occurredAt").is_empty() { "দেওয়া হয়নি".into() } else { html(text(d, "occurredAt")) };
            let lines = vec![
                format!("{icon} <b>{title}</b> — রিপোর্ট <code>#R{}</code>", js::string(&b["report"])),
                format!("প্রেরকের নম্বর: {}", v("senderNumber")),
                format!("রিসিভার নম্বর: {}", v("receiverNumber")),
                format!("ট্রানজ্যাকশন আইডি: {}", v("transactionId")),
                format!("সময়: {when}"),
            ];
            wire::support(&self.pool, user, name, message, lines);
        } else if b["live"] == true {
            let topic = text(b, "topic");
            wire::support(&self.pool, user, name, message, vec![format!("🙋 লাইভ এজেন্ট রিকোয়েস্ট{}", if topic.is_empty() { String::new() } else { format!("\nবিষয়: {}", html(topic)) })]);
        }
    }
    /// অ্যাডমিনের কাজের পরের তালিকা; যা এখানে হয় না তা ফেরত
    async fn desk(&self, b: &Value, f: &From) -> Option<Value> {
        let (admin, name) = (&b["admin"]["id"], text(&b["admin"], "username"));
        let who = admin.as_i64().map(|n| n as i32);
        let event = |e: &Value| {
            let fields = e["fields"].as_array().into_iter().flatten().map(|f| (js::string(&f[0]), if f[1].is_null() { String::new() } else { js::string(&f[1]) })).collect::<Vec<_>>();
            Event { icon: text(e, "icon"), title: text(e, "title"), fields, who: who.map(|id| (name, id)), ip: &f.ip, ..Event::default() }.text()
        };
        let mut left = Vec::new();
        for j in b["jobs"].as_array().into_iter().flatten() {
            let (user, v) = (num(&j[1]), &j[1]);
            match j[0].as_str().unwrap_or("") {
                "socket" => hub::forget(user),
                "ticker" => hub::emit(&[], "new_notice", json!({ "updatedAt": crate::session::now_ms() as i64, "id": v["id"], "type": v["type"] })),
                "notice" => hub::notice(&self.pool, user).await,
                "push" => {
                    hub::push(&self.pool, user).await;
                }
                "support" => hub::support_status(user, j[2].as_str().unwrap_or("")),
                "bets" => hub::bets_changed(user, j[2].as_str().unwrap_or("update")),
                "broadcast" => {
                    hub::emit(&[], "notification", json!({ "id": null, "title": v["title"], "message": v["message"], "type": v["type"], "category": v["category"], "is_read": false, "created_at": wire::now_iso(), "broadcast": true }));
                    hub::emit(&[], "badges:refresh", json!({ "category": v["category"] }));
                }
                "referral" => {
                    crate::referral::after_deposit(&self.pool, user, num(&j[2])).await;
                }
                "gone" => {
                    let sids: Vec<String> = v.as_array().into_iter().flatten().filter_map(|s| s.as_str().map(String::from)).collect();
                    self.end(&sids).await;
                }
                "method" => wire::post(&self.pool, "security", account_changed(v, name, who, &f.ip), false),
                "audit" | "quiet" => {
                    let e = Entry { side: "admin", id: who, name, action: text(v, "action"), category: text(v, "category"), failed: v["status"] == "failure", risk: Some(text(v, "riskLevel")).filter(|r| !r.is_empty()).unwrap_or("low"), details: if v["details"].is_null() { json!({}) } else { v["details"].clone() } };
                    if j[0] == "audit" {
                        let wrong = matches!(e.action, "ADMIN_LOGIN_FAILED" | "ADMIN_2FA_FAILED" | "ADMIN_2FA_STEPUP_FAILED");
                        self.audit(f, e).await;
                        if wrong {
                            crate::sentinel::soon(&self.pool);
                        }
                    } else {
                        self.run("INSERT INTO audit_logs (actor_type, actor_id, actor_username, action, category, status, risk_level, details) VALUES ($1,$2,$3,$4,$5,$6,$7,$8)", &[&e.side, &e.id, &e.name, &e.action, &e.category, &if e.failed { "failure" } else { "success" }, &e.risk, &crate::redact::details(&e.details)]).await;
                    }
                }
                "alert" => wire::post(&self.pool, "security", event(v), false),
                // সন্দেহজনক চেষ্টা গোনা; কয়েকবার হলে ঠিকানা ব্লক
                "strike" => {
                    if let Ok(ip) = f.ip.parse() {
                        let who = crate::shield::Who { path: text(v, "path").into(), agent: f.agent.clone(), request: f.request.clone() };
                        crate::shield::report(ip, &who, text(v, "reason"), crate::shield::Weight::of(text(v, "severity")), text(v, "detail"));
                    }
                }
                // কাজের আগেই পুরনো চ্যাটে; ৩ সেকেন্ডের বেশি অপেক্ষা নয়
                "warn" => {
                    let l = Letter { text: event(v), kind: "security", ..Letter::default() };
                    tokio::time::timeout(std::time::Duration::from_secs(3), wire::send(&self.pool, l)).await.ok();
                }
                "telegram" if js::truthy(v) => {
                    let pool = self.pool.clone();
                    tokio::spawn(async move { crate::bot::register(&pool).await });
                }
                "market" => crate::feed::market(v, &j[2], j[3].as_str().unwrap_or("")),
                "runner" => crate::feed::runner(v, &j[2], j[3].as_str().unwrap_or(""), j[4].as_str().unwrap_or("")),
                // এই সার্ভার এগুলো হয় ডাটাবেস থেকে, নয়তো কয়েক সেকেন্ডের মেমরি থেকে পড়ে
                "telegram" | "cache" | "active" | "settings" | "words" | "flags" | "providers" | "popup" | "hosts" | "role" | "match" | "forget" | "suspend" => {}
                _ => left.push(j.clone()),
            }
        }
        if left.is_empty() {
            return None;
        }
        let mut b = b.clone();
        b["jobs"] = left.into();
        Some(b)
    }
    /// প্রতিটা অ্যাডমিনের নোটিফিকেশনে
    async fn staff(&self, title: &str, message: &str) {
        self.run("INSERT INTO notifications (user_id, title, message, type) SELECT id, $1, $2, 'info' FROM users WHERE role = 'admin'", &[&title, &message]).await;
    }
    async fn deposit(&self, user: i32, id: i32) -> bool {
        let sql = "SELECT p.method, p.amount, u.username FROM payment_requests p JOIN users u ON u.id = p.user_id WHERE p.id = $1 AND p.user_id = $2 AND p.type = 'deposit'";
        let Some(d) = self.row(sql, &[&id, &user]).await.filter(Value::is_object) else { return false };
        let (done, note) = crate::phones::asked(&self.pool, &self.tz, id, text(&d, "method")).await;
        if !done {
            self.staff("নতুন ডিপোজিট রিকোয়েস্ট", &format!("{} {} টাকা ডিপোজিট চেয়েছে ({})।", text(&d, "username"), js::num_str(crate::purse::num(&d["amount"])), text(&d, "method"))).await;
            let pool = self.pool.clone();
            tokio::spawn(async move { wire::ask(&pool, id, &note).await });
        }
        done
    }
}
/// ডিপোজিট নাম্বার বদলের বার্তা (telegramNotifications.js buildPaymentMethodChangeMessage)
fn account_changed(v: &Value, name: &str, who: Option<i32>, ip: &str) -> String {
    let show = |m: &Value| {
        if !m.is_object() {
            return "—".to_string();
        }
        let owner = if text(m, "account_name").is_empty() { String::new() } else { format!(" ({})", html(&clip(text(m, "account_name"), 60))) };
        let kind = if text(m, "account_type").is_empty() { "personal" } else { text(m, "account_type") };
        format!("{} <code>{}</code>{owner} — {}, {}", html(&text(m, "method").to_uppercase()), html(&clip(text(m, "account_number"), 40)), html(kind), if m["status"] == "active" { "চালু" } else { "বন্ধ" })
    };
    let action = text(v, "action");
    let title = match action {
        "created" => "🆕 <b>নতুন ডিপোজিট নাম্বার যোগ হয়েছে</b>",
        "status" => "🔁 <b>ডিপোজিট নাম্বারের স্ট্যাটাস পরিবর্তন হয়েছে</b>",
        "deleted" => "🗑️ <b>ডিপোজিট নাম্বার ডিলিট হয়েছে</b>",
        _ => "✏️ <b>ডিপোজিট নাম্বার পরিবর্তন হয়েছে</b>",
    };
    let (before, now) = (&v["before"], &v["after"]);
    let id = if now.is_object() { &now["id"] } else { &before["id"] };
    let mut l = vec![title.to_string()];
    if js::truthy(id) {
        l.push(format!("রেফারেন্স: <code>#PM{}</code>", js::string(id)));
    }
    match action {
        "created" => l.push(format!("নাম্বার: {}", show(now))),
        "deleted" => l.push(format!("নাম্বার: {}", show(before))),
        _ => l.extend([format!("আগে: {}", show(before)), format!("এখন: {}", show(now))]),
    }
    l.push(format!("অ্যাডমিন: {}{}", if name.is_empty() { "অজানা".into() } else { html(&clip(name, 60)) }, who.map(|n| format!(" (user_id: {n})")).unwrap_or_default()));
    let factor = text(v, "secondFactor");
    l.push(format!("2FA: {}", if factor.is_empty() { "—".into() } else { format!("✅ যাচাই হয়েছে ({})", match factor { "totp" => "অথেন্টিকেটর কোড".into(), "backup_code" => "ব্যাকআপ কোড".into(), o => html(o) }) }));
    if !ip.is_empty() {
        l.push(format!("IP: <code>{}</code>", html(&clip(ip, 64))));
    }
    l.extend([format!("সময়: {}", wire::now_iso()), String::new(), "⚠️ এই পরিবর্তন আপনি না করে থাকলে এখনই অ্যাডমিন পাসওয়ার্ড ও 2FA রিসেট করুন।".into()]);
    l.join("\n")
}

/// Ok(উত্তর); Err = যা চেনা যায়নি
/// সন্দেহজনক লগইন-চেষ্টার খাতা (services/botDetection.js logBotEvent), পেছনে
pub fn bot_seen(ip: String, place: &'static str, kinds: Vec<String>, why: String, risk: &'static str, agent: String, blocked: bool) {
    let Some(s) = SIDE.get() else { return };
    tokio::spawn(async move {
        let sql = "INSERT INTO bot_activity_logs (ip, user_id, endpoint, signal_types, risk_level, reason, user_agent, blocked) VALUES ($1, NULL, $2, $3, $4, $5, $6, $7) RETURNING id";
        let Some(r) = s.row(sql, &[&ip, &place, &kinds, &risk, &why, &agent, &blocked]).await else { return };
        let details = json!({ "ip": ip, "endpoint": place, "reason": why, "userAgent": agent, "blocked": blocked, "signalTypes": kinds, "legacyId": r["id"] });
        s.audit(&From::default(), Entry { side: "system", id: None, name: "", action: "BOT_ACTIVITY_DETECTED", category: "security", failed: blocked, risk, details }).await;
        let line = format!("[{place}] IP: {ip} — ঝুঁকি: {} — {why}{}", risk.to_uppercase(), if blocked { " (CAPTCHA আটকানো হয়েছে)" } else { "" });
        s.admin_log(None, "SYSTEM", "BOT_ACTIVITY_DETECTED", &line, Some(&ip)).await;
    });
}
/// PIN-এর খাতা, পেছনে
pub fn pin_event(user: i32, event: &'static str, ip: IpAddr) {
    if let Some(s) = SIDE.get() {
        tokio::spawn(async move { s.pin(user, event, &ip.to_string()).await });
    }
}
/// ঠিকানা ব্লকের খাতা (services/securityShield.js ban)
pub async fn firewall(ip: &str, agent: &str, request: Option<&str>, critical: bool, details: Value) {
    let Some(s) = SIDE.get() else { return };
    let f = From { ip: ip.into(), agent: agent.into(), request: request.map(String::from) };
    s.audit(&f, Entry { side: "system", id: None, name: "firewall", action: "FIREWALL_IP_BANNED", category: "security", failed: false, risk: if critical { "critical" } else { "high" }, details }).await;
}
pub async fn take(b: &Value) -> Result<Value, Value> {
    let Some(s) = SIDE.get() else { return Err(b.clone()) };
    let f = From { ip: text(b, "ip").into(), agent: Some(text(b, "ua")).filter(|a| !a.is_empty()).unwrap_or_else(|| text(b, "agent")).into(), request: b["request"].as_str().map(String::from) };
    let user = num(&b["user"]);
    let done = Ok(json!({}));
    match text(b, "kind") {
        "logout" => hub::kick(&format!("sid:{}", text(b, "sid"))),
        "failed" => s.scan(json!({ "kind": "failed_login", "identifier": b["identifier"], "userId": b["user"], "ip": f.ip, "userAgent": f.agent })).await,
        "login" => s.logs_in(b, &f, true).await,
        "google" => s.logs_in(b, &f, false).await,
        "registered" => s.registered(b, &f).await,
        "reset" => {
            s.password_reset(b, &f).await;
        }
        "resetlink" => {
            let (user, sent) = crate::recover::link(&s.pool, &s.tz, text(b, "identifier")).await;
            let (action, failed, risk, why) = match sent {
                Ok(()) => ("PASSWORD_RESET_REQUESTED", false, "medium", None),
                Err("not_found") => ("PASSWORD_RESET_FAILED", true, "medium", Some("not_found")),
                Err("database") => return Err(b.clone()),
                Err(why) => ("PASSWORD_RESET_REFUSED", true, if matches!(why, "no_verified_email" | "too_many") { "medium" } else { "high" }, Some(why)),
            };
            let details = json!({ "via": "email_link", "reason": why, "targetUserId": user });
            s.audit(&f, Entry { side: "system", id: None, name: "forgot-password", action, category: "security", failed, risk, details }).await;
        }
        "resetnote" => {
            crate::recover::noted(&s.pool, text(b, "identifier"), text(b, "note"), &f.ip, &f.agent).await;
        }
        "deposit" => return Ok(json!({ "approved": s.deposit(user, num(&b["id"])).await })),
        "gateway" => {
            let d = s.row("SELECT user_id FROM payment_requests WHERE id = $1 AND type = 'deposit' AND status = 'approved'", &[&num(&b["id"])]).await.unwrap_or_default();
            if d.is_object() {
                crate::referral::after_deposit(&s.pool, num(&d["user_id"]), num(&b["id"])).await;
            }
            crate::vendor::note(&s.pool, "payment:sslcommerz", None).await;
        }
        "walletpaid" => {
            let d = s.row("SELECT id, user_id, amount FROM payment_requests WHERE id = $1 AND type = 'deposit' AND status = 'approved'", &[&num(&b["request"])]).await.unwrap_or_default();
            if d.is_object() {
                crate::referral::after_deposit(&s.pool, num(&d["user_id"]), num(&d["id"])).await;
                let details = json!({ "requestId": d["id"], "userId": d["user_id"], "amount": d["amount"], "wallet": b["wallet"], "trxId": b["trx"] });
                s.audit(&f, Entry { side: "system", id: None, name: &format!("wallet:{}", text(b, "wallet")), action: "PAYMENT_AUTO_APPROVED", category: "financial", failed: false, risk: "high", details }).await;
            }
        }
        "smspaid" => crate::phones::paid(&s.pool, num(&b["request"]), num(&b["record"]), num(&b["notice"])).await,
        "sms" => {
            let linked: Vec<i32> = b["linked"].as_array().into_iter().flatten().map(num).collect();
            crate::phones::after_sms(&s.pool, &s.tz, &linked, num(&b["record"])).await;
        }
        // ইউজার বা অ্যাডমিন নয়, সাইটের নিজের কাজ
        "system" => s.audit(&f, Entry { side: "system", id: None, name: text(b, "name"), action: text(b, "action"), category: text(b, "category"), failed: false, risk: text(b, "risk"), details: b["details"].clone() }).await,
        "reviewed" => s.reviewed(b, &f).await,
        "settled" => return s.settled(b, &f).await.map_or(done, Err),
        "edited" => match text(b, "what") {
            "admin" => return s.desk(b, &f).await.map_or(done, Err),
            "seen" => hub::seen_by_admin(user),
            "support" => s.support(b).await,
            "ticket" => {
                crate::queue::add(&s.pool, "ticket_issue", &json!({ "orderId": js::string(&b["order"]) }), 0).await;
            }
            w @ ("device" | "devices") => {
                let sids: Vec<String> = b["gone"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
                s.end(&sids).await;
                let name = if text(b, "username").is_empty() { "SYSTEM" } else { text(b, "username") };
                let (action, says) = if w == "device" { ("DEVICE_SESSION_REVOKED", format!("ইউজার #{user} — ডিভাইস লগআউট করা হয়েছে: {}", js::string(&b["name"]))) } else { ("ALL_OTHER_SESSIONS_REVOKED", format!("ইউজার #{user} — {}টি অন্য ডিভাইস থেকে লগআউট করা হয়েছে", sids.len())) };
                s.admin_log(None, name, action, &says, None).await;
            }
            "excluded" => {}
            "verify" => {
                crate::mail::post(&s.pool, &s.tz, "verification", text(b, "email").into(), json!({ "verifyUrl": format!("{}{}", crate::sync::site(), text(b, "link")) }));
                s.plain_log(user, text(b, "username"), "EMAIL_VERIFICATION_RESEND", text(b, "line"), Some(&f.ip)).await;
            }
            "limited" => limited(s, text(b, "limiter"), user, text(b, "ip"), text(b, "path"), text(b, "method"), text(b, "agent")).await,
            _ => {
                s.edited(b, &f).await;
            }
        },
        _ => return Err(b.clone()),
    }
    done
}
/// একই জনের একই সীমায় মিনিটে একটাই সারি
async fn limited(s: &Side, name: &str, user: i32, ip: &str, path: &str, method: &str, agent: &str) {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};
    use std::time::{Duration, Instant};
    static SEEN: LazyLock<Mutex<HashMap<String, Instant>>> = LazyLock::new(Mutex::default);
    let key = format!("{name}:{}", if user > 0 { user.to_string() } else { ip.into() });
    {
        let Ok(mut m) = SEEN.lock() else { return };
        if m.get(&key).is_some_and(|at| at.elapsed() < Duration::from_secs(60)) {
            return;
        }
        if m.len() >= 5000 {
            m.clear();
        }
        m.insert(key, Instant::now());
    }
    let some = |v: &str| (!v.is_empty()).then(|| Value::from(v)).unwrap_or_default();
    let details = json!({ "ip": some(ip), "path": path, "method": method, "limiter": name, "userAgent": some(&agent.chars().take(200).collect::<String>()) });
    let who = (user > 0).then_some(user);
    s.run(
        "INSERT INTO audit_logs (actor_type, actor_id, actor_username, action, category, status, risk_level, details) VALUES ($1, $2, $3, 'RATE_LIMIT_EXCEEDED', 'security', 'failure', 'medium', $4)",
        &[&if user > 0 { "user" } else { "system" }, &who, &if user > 0 { format!("user:{user}") } else { "SYSTEM".into() }, &details],
    )
    .await;
}
/// টাকার কাজ COMMIT হওয়ার পরে; false = হয়নি
pub async fn paid(kind: &str, user: i32, id: i32, ip: Option<IpAddr>) -> bool {
    let Some(s) = SIDE.get() else { return false };
    let ip = ip.map(|i| i.to_string()).unwrap_or_default();
    match kind {
        "notice" => hub::notice(&s.pool, id).await,
        "bet" | "acca" => {
            let acca = kind == "acca";
            let sql = if acca { "SELECT stake AS risk FROM accumulators WHERE id = $1 AND user_id = $2" } else { "SELECT (CASE WHEN bet_type = 'lay' THEN liability ELSE stake END)::text AS risk FROM bets WHERE id = $1 AND user_id = $2" };
            let Some(b) = s.row(sql, &[&id, &user]).await.filter(Value::is_object) else { return true };
            if !acca {
                hub::bets_changed(user, "placed");
                hub::totals(&s.pool).await;
            }
            let (job, payload) = crate::effects::placed(acca, id, user, text(&b, "risk"));
            // কিউ চালানোর কেউ না থাকলে এখনই; আবার চললেও প্রতিটা ধাপ একবারই
            let now = !crate::queue::alive(&s.pool).await && crate::effects::handle(&s.pool, &s.tz, job, &payload, 0).await.is_some_and(|r| r.is_ok());
            if !now {
                crate::queue::add(&s.pool, job, &payload, 0).await;
            }
        }
        "deposit" => {
            s.deposit(user, id).await;
        }
        "withdraw" => {
            let sql = "SELECT p.method, p.amount, u.username FROM payment_requests p JOIN users u ON u.id = p.user_id WHERE p.id = $1 AND p.user_id = $2 AND p.type = 'withdraw'";
            let Some(w) = s.row(sql, &[&id, &user]).await.filter(Value::is_object) else { return true };
            s.pin(user, "verify_success", &ip).await;
            s.staff("নতুন উইথড্র রিকোয়েস্ট", &format!("{} {} টাকা উইথড্র চেয়েছে ({})।", text(&w, "username"), js::num_str(crate::purse::num(&w["amount"])), text(&w, "method"))).await;
            wire::ask(&s.pool, id, "").await.ok();
            let most = std::env::var("LARGE_WITHDRAW_ALERT").ok().map(|v| js::number(&v)).filter(|n| n.is_finite() && *n > 0.0).unwrap_or(20_000.0);
            let amount = crate::purse::num(&w["amount"]);
            if amount >= most {
                let fields = [("রিকোয়েস্ট", format!("#{id}")), ("ইউজার", format!("#{user}")), ("পরিমাণ", format!("{} টাকা", js::num_str(amount)))].map(|(k, v)| (k.to_string(), v)).to_vec();
                Event { icon: "💸", title: "বড় উইথড্র রিকোয়েস্ট", fields, ..Event::default() }.send(&s.pool).await.ok();
            }
        }
        "limited" => limited(s, if id != 0 { "match-bet" } else { "acca-bet" }, user, "", &if id != 0 { format!("/matches/{id}/bet") } else { "/accumulator/place".into() }, "POST", "").await,
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn devices() {
        let n = |a: &str| Device::of(a).name();
        assert_eq!(n("Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/120.0"), "Chrome · Windows 10/11");
        assert_eq!(n("Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) Version/17.0 Mobile Safari/604.1"), "Safari · iOS (Mobile)");
        assert_eq!(n("Mozilla/5.0 (iPad; CPU OS 17 like Mac OS X) CriOS/120"), "Chrome (iOS) · iPadOS (Tablet)");
        assert_eq!(n(""), "Unknown Browser · Unknown OS");
    }
    #[test]
    fn places() {
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));
        if root.join("node_modules/geoip-lite/data/geoip-city.dat").exists() {
            assert!(place(root, "8.8.8.8").is_some_and(|p| p.ends_with("US")), "{:?}", place(root, "8.8.8.8"));
            assert!(place(root, "2001:4860:4860::8888").is_some_and(|p| p.ends_with("US")));
        }
        assert_eq!(place(root, "192.168.1.1"), None);
    }
    #[test]
    fn changed_number() {
        let t = account_changed(&json!({ "action": "updated", "before": { "id": 3, "method": "bkash", "account_number": "017", "status": "active" }, "after": { "id": 3, "method": "bkash", "account_number": "018", "account_type": "agent", "account_name": "A<b", "status": "inactive" }, "secondFactor": "totp" }), "boss", Some(4), "1.1.1.1");
        assert!(t.contains("আগে: BKASH <code>017</code> — personal, চালু\nএখন: BKASH <code>018</code> (A&lt;b) — agent, বন্ধ\nঅ্যাডমিন: boss (user_id: 4)\n2FA: ✅ যাচাই হয়েছে (অথেন্টিকেটর কোড)\nIP: <code>1.1.1.1</code>"));
    }
}
