//! অ্যাডমিন প্যানেলের লেখার কাজ (routes/admin.js-এর POST): কনটেন্ট, রোল, ফ্ল্যাগ, পপ-আপ, ঘোষণা, বাজার চালু-বন্ধ ইত্যাদি।
//!
//! ভুল মান বা না-পাওয়া জিনিসে কিছুই বদলায় না, কারণটা Desk::no-তে থাকে আর উত্তরে যায়; অনুমতি, সীমা ও 2FA-র উত্তর turned.rs দেয়।
//! সকেট, অডিট ও Telegram-এর কাজ jobs দিয়ে after.rs desk()-এ যায়।
use hyper::http::request::Parts;
use hyper::{header, Response, StatusCode};
use livo_core::{js, money};
use serde_json::{json, Map, Value};
use std::net::IpAddr;
use tokio_postgres::types::ToSql;
use tokio_postgres::Transaction;

use crate::accounts::{unescape, Tally};
use crate::admin::{int, Viewer, PERMISSIONS};
use crate::db::Noted;
use crate::limits::{Limit, Who, ADMIN, USER};
use crate::pages::host_of;
use crate::panel::{normal_popup, SUPER_ONLY};
use crate::pg::{first, rows};
use crate::assets::accepted;
use crate::reads::{broken, request_id, Reads, Reply};
use crate::session::{is_english, User};
use crate::texts::Texts;
use crate::Body;

/// adminFinancialLimiter ও admin2FAStepUpLimiter
const MONEY: Limit = Limit { max: 40, window: std::time::Duration::from_secs(900) };
const TESTS: Limit = Limit { max: 20, window: std::time::Duration::from_secs(900) };
pub const STEP: Limit = Limit { max: 8, window: std::time::Duration::from_secs(900) };
/// services/featureRegistry.js-এর ফিচারগুলো; এদের ফ্ল্যাগ মোছা যায় না
const OWN_FEATURES: &[&str] = &["games", "provider_wallet", "tickets", "sports", "sports_betting", "accumulator", "tournaments", "deposit", "withdrawal", "vip", "cashback", "referral", "missions", "lucky_wheel", "daily_rewards", "free_bet", "leaderboard", "promotions", "live_chat", "news", "notifications"];

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Deed {
    pub name: &'static str,
    /// "super_admin" = শুধু সুপার অ্যাডমিন
    pub permission: &'static str,
    pub id: i32,
    /// ঠিকানার লেখা অংশ (IP, ভাষা)
    pub key: String,
    /// ৫ মিনিটের মধ্যে 2FA কোড দেওয়া থাকতে হবে
    pub recent: bool,
    /// adminActionLimiter রুটে আরেকবার বসানো
    pub twice: bool,
    /// প্রতিবার নতুন 2FA কোড লাগে; কাজের নাম
    pub code: &'static str,
    /// টাকার কাজের আলাদা সীমা (adminFinancialLimiter)
    pub money: bool,
    /// /admin-এর বাইরে: adminActionLimiter নেই
    pub side: bool,
    /// telegramSaveLimiter
    pub saves: bool,
}

/// ঠিকানার :id (middleware/validate.js parsePositiveInt); বড় হলে এমন একটা যেটা কারো নয়
pub fn number(s: &str) -> Option<i32> {
    let n = js::number(&crate::accounts::lenient(&s.replace('+', "%2B")));
    (!s.is_empty() && n > 0.0 && n.fract() == 0.0 && n.is_finite()).then_some(n.min(f64::from(i32::MAX)) as i32)
}

pub fn find(path: &str) -> Option<Deed> {
    let p = path.strip_prefix("/admin/")?;
    let deed = |name, permission| Some(Deed { name, permission, ..Deed::default() });
    let step = |d: Option<Deed>| d.map(|d| Deed { recent: true, ..d });
    let twice = |d: Option<Deed>| d.map(|d| Deed { twice: true, ..d });
    let parts: Vec<&str> = p.split('/').collect();
    let id = number;
    let with = |n: &str, d: Option<Deed>| id(n).and_then(|id| d.map(|d| Deed { id, ..d }));
    match parts.as_slice() {
        ["api", "support", n, "reply"] => with(n, deed("reply", "support_reply")),
        ["api", "support", n, "resolve"] => with(n, deed("resolve", "support_reply")),
        ["users", n, "ban"] => with(n, deed("ban", "users_ban")),
        ["users", n, "note"] => with(n, deed("note", "users_edit")),
        ["users", n, "notify"] => with(n, twice(deed("notify", "settings_edit"))),
        ["matches", n, "delete"] => with(n, deed("match-delete", "matches_manage")),
        ["markets", "update"] => deed("market-update", "matches_manage"),
        ["markets", n, "toggle"] => with(n, deed("market-toggle", "matches_manage")),
        ["markets", n, "odds"] => with(n, deed("market-odds", "matches_manage")),
        ["markets", n, "runner-status"] => with(n, deed("runner", "matches_manage")),
        ["bonuses", "add"] => step(deed("bonus-add", "bonus_manage")),
        ["bonuses", n, "cancel"] => with(n, step(deed("bonus-cancel", "bonus_manage"))),
        ["vip", "save"] => twice(deed("vip-save", "vip_manage")),
        ["vip", n, "toggle"] => with(n, twice(deed("vip-toggle", "vip_manage"))),
        ["promotions", "add"] => deed("promotion-add", "content_manage"),
        ["promotions", n, "toggle"] => with(n, deed("promotion-toggle", "content_manage")),
        ["promotions", n, "delete"] => with(n, deed("promotion-delete", "content_manage")),
        ["tournaments", "add"] => deed("tournament-add", "matches_manage"),
        ["tournaments", n, "delete"] => with(n, deed("tournament-delete", "matches_manage")),
        ["news", "add"] => deed("news-add", "content_manage"),
        ["news", n, "delete"] => with(n, deed("news-delete", "content_manage")),
        ["roles"] => step(deed("role-add", "roles_manage")),
        ["roles", "bulk-permission-update"] => step(deed("role-bulk", "roles_manage")),
        ["roles", n] => with(n, step(deed("role-edit", "roles_manage"))),
        ["roles", n, "clone"] => with(n, step(deed("role-clone", "roles_manage"))),
        ["roles", n, "delete"] => with(n, step(deed("role-delete", "roles_manage"))),
        ["user-roles", n, "assign"] => with(n, step(deed("role-assign", "roles_manage"))),
        ["bot-monitoring", "ip-rules"] => deed("ip-add", "bot_monitoring_manage"),
        ["bot-monitoring", "ip-rules", ip, "remove"] => {
            let ip = unescape(&ip.replace('+', "%2B"))?;
            deed("ip-remove", "bot_monitoring_manage").map(|d| Deed { key: ip, ..d })
        }
        ["notification-templates"] => deed("template-add", "settings_edit"),
        ["notification-templates", n] => with(n, deed("template-edit", "settings_edit")),
        ["notification-templates", n, "delete"] => with(n, deed("template-delete", "settings_edit")),
        ["fraud-logs", n, "review"] => with(n, deed("fraud-review", "bot_monitoring_manage")),
        ["duplicate-accounts", n, "review"] => with(n, deed("duplicate-review", "bot_monitoring_manage")),
        ["password-resets", "support"] => deed("support-contact", "settings_edit"),
        ["password-resets", n, "cancel"] => with(n, deed("reset-cancel", "users_edit")),
        ["api-keys", n, "toggle"] => with(n, step(deed("key-toggle", "settings_edit"))),
        ["api-keys", n, "revoke"] => with(n, step(deed("key-revoke", "settings_edit"))),
        ["feature-flags", "create"] => deed("flag-add", "settings_edit"),
        ["feature-flags", n, "toggle"] => with(n, deed("flag-toggle", "settings_edit")),
        ["feature-flags", n, "delete"] => with(n, deed("flag-delete", "settings_edit")),
        ["popups", "settings"] => deed("popup-settings", "settings_edit"),
        ["popups", "reset-views"] => deed("popup-reset", "settings_edit"),
        ["popups", "slides", "create"] => deed("slide-add", "settings_edit"),
        ["popups", "slides", n, "update"] => with(n, deed("slide-edit", "settings_edit")),
        ["popups", "slides", n, "toggle"] => with(n, deed("slide-toggle", "settings_edit")),
        ["popups", "slides", n, "delete"] => with(n, deed("slide-delete", "settings_edit")),
        ["popups", "slides", n, "move"] => with(n, deed("slide-move", "settings_edit")),
        ["announcements", "create"] => deed("notice-add", "content_manage"),
        ["announcements", n, "update"] => with(n, deed("notice-edit", "content_manage")),
        ["announcements", n, "toggle"] => with(n, deed("notice-toggle", "content_manage")),
        ["announcements", n, "expire-now"] => with(n, deed("notice-expire", "content_manage")),
        ["announcements", n, "delete"] => with(n, deed("notice-delete", "content_manage")),
        _ => None,
    }
}

/// ফর্ম বা JSON-এর ঘরগুলো; একই নাম বারবার এলে তালিকা (qs-এর মতো)
/// ঘরগুলো, ফাইল, আর JSON-এর সংখ্যা ও হ্যাঁ/না লেখা হিসেবে
pub struct Fields(Map<String, Value>, Option<(String, Vec<u8>)>, std::collections::HashMap<String, String>);
impl Fields {
    pub fn read(kind: &str, body: &[u8]) -> Option<Fields> {
        let mut out: Map<String, Value> = Map::new();
        let mut file = None;
        match kind.split(';').next()?.trim() {
            "application/x-www-form-urlencoded" => {
                for pair in std::str::from_utf8(body).ok()?.split('&').filter(|p| !p.is_empty()) {
                    let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
                    let (k, v) = (crate::accounts::lenient(k), crate::accounts::lenient(v).replace('\0', ""));
                    // [] দেওয়া নামও তালিকা (qs)
                    let k = k.strip_suffix("[]").map(String::from).unwrap_or(k);
                    if !plain_name(&k) {
                        continue;
                    }
                    match out.get_mut(&k) {
                        None => {
                            out.insert(k, v.into());
                        }
                        Some(Value::Array(a)) => a.push(v.into()),
                        Some(one) => *one = json!([one.take(), v]),
                    }
                }
            }
            "application/json" => {
                out = serde_json::from_slice(body).ok()?;
                out.retain(|k, _| plain_name(k));
                out.values_mut().for_each(no_nul);
            }
            "multipart/form-data" => {
                let (fields, one) = crate::words::parts(kind, body)?;
                for (k, v) in fields {
                    // টোকেন এখানে শুধু হেডারে চলে: বডি পড়ার আগেই সেটা দেখা হয়
                    (plain_name(&k) && !v.contains('\0') && k != "_csrf" && out.insert(k, v.into()).is_none()).then_some(())?;
                }
                file = one;
            }
            // অন্য ধরনের বডি কেউ পড়ে না
            _ => {}
        }
        let texts = out.iter().filter(|(_, v)| v.is_number() || v.is_boolean()).map(|(k, v)| (k.clone(), js::string(v))).collect();
        Some(Fields(out, file, texts))
    }
    pub fn whole(self) -> Value {
        self.0.into()
    }
    /// লেখা; না থাকলে, বা তালিকা কি বস্তু হলে ফাঁকা
    pub fn text(&self, k: &str) -> Option<&str> {
        Some(self.0.get(k).and_then(Value::as_str).or_else(|| self.2.get(k).map(String::as_str)).unwrap_or(""))
    }
    pub fn file(&self, k: &str) -> Option<&[u8]> {
        self.1.as_ref().filter(|(n, _)| n == k).map(|(_, b)| b.as_slice())
    }
    pub fn raw(&self, k: &str) -> &Value {
        self.0.get(k).unwrap_or(&Value::Null)
    }
    pub fn has(&self, k: &str) -> bool {
        self.0.contains_key(k)
    }
    pub fn list(&self, k: &str) -> Option<Vec<String>> {
        match self.0.get(k) {
            None => Some(Vec::new()),
            Some(Value::String(s)) => Some(if s.is_empty() { Vec::new() } else { vec![s.clone()] }),
            Some(Value::Array(a)) => Some(a.iter().filter(|v| !v.is_null() && !v.is_object() && !v.is_array()).map(js::string).collect()),
            Some(Value::Object(_) | Value::Null) => Some(Vec::new()),
            Some(v) => Some(vec![js::string(v)]),
        }
    }
    /// middleware/validate.js sanitizeText
    pub fn clean(&self, k: &str, max: usize) -> Option<String> {
        sanitize(self.text(k)?, max)
    }
}
/// শূন্য-অক্ষর ডাটাবেস নেয় না (middleware/queryNormalize.js stripNull)
pub fn no_nul(v: &mut Value) {
    match v {
        Value::String(s) if s.contains('\0') => *s = s.replace('\0', ""),
        Value::Array(a) => a.iter_mut().for_each(no_nul),
        Value::Object(m) => m.values_mut().for_each(no_nul),
        _ => {}
    }
}
fn plain_name(k: &str) -> bool {
    // Telegram সেটিংয়ের টিক-ঘর; qs এটাকে ভেতরের ঘর বানায়
    let k = k.strip_prefix("categories[").and_then(|k| k.strip_suffix(']')).unwrap_or(k);
    !k.is_empty() && !matches!(k, "__proto__" | "constructor" | "prototype" | "hasOwnProperty" | "toString" | "valueOf") && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// HTML ট্যাগ ও javascript: বাদ, ছাঁটা, দৈর্ঘ্যের সীমা
pub fn sanitize(s: &str, max: usize) -> Option<String> {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('<') {
        let Some(j) = rest[i..].find('>') else { break };
        out.push_str(&rest[..i]);
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    let (low, mut kept, mut at) = (out.to_ascii_lowercase(), String::new(), 0);
    for (i, m) in low.match_indices("javascript:") {
        kept.push_str(&out[at..i]);
        at = i + m.len();
    }
    kept.push_str(&out[at..]);
    cut(js::trim(&kept), max)
}
/// s.slice(0, max), UTF-16 এককে; মাঝখানে অক্ষর কাটলে None
pub fn cut(s: &str, max: usize) -> Option<String> {
    let mut n = 0;
    for (i, c) in s.char_indices() {
        if n == max {
            return Some(s[..i].into());
        }
        n += c.len_utf16();
        if n > max {
            return None;
        }
    }
    Some(s.into())
}
/// isSafeUrl: http(s) ঠিকানা, নইলে None
pub fn link(s: &str) -> Option<String> {
    let t = js::trim(s);
    let low = t.to_ascii_lowercase();
    let sound = (low.starts_with("https://") || low.starts_with("http://")) && !t.chars().any(|c| c.is_whitespace() || c.is_control() || "\"<>\\^`{|}".contains(c)) && host_of(t).is_some();
    sound.then(|| t.to_string())
}
/// বাজারের রানারগুলো (services/oddsResolver.js runnerKeys)
fn runners(m: &Value) -> Vec<String> {
    let keys: Vec<String> = m["odds"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    if keys.is_empty() && m["type"] == "bookmaker" { vec!["0".into(), "1".into()] } else { keys }
}
/// খোলার আগে: প্রতিটা রানারের বৈধ অডস আছে কি না (hasUsableOdds)
fn usable(m: &Value) -> bool {
    let good = |v: &Value| {
        let n = match v {
            Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
            Value::String(s) => js::trim(s).parse().unwrap_or(f64::NAN),
            _ => f64::NAN,
        };
        !money::money_valid_odd(n).is_nan()
    };
    let keys = runners(m);
    good(&m["odds"]) || (!keys.is_empty() && keys.iter().all(|k| good(&m["odds"][k])))
}
fn trim_start(s: &str) -> &str {
    s.trim_start_matches(js::is_ws)
}
/// Math.round
pub fn round(n: f64) -> f64 {
    let low = n.floor();
    if n - low >= 0.5 { low + 1.0 } else { low }
}
pub fn some(s: &str) -> Option<&str> {
    Some(s).filter(|s| !s.is_empty())
}
fn on(s: &str) -> bool {
    s == "on" || s == "true"
}
/// encodeURIComponent
pub fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect()
}
/// {{ নাম }} ঘরগুলো, একবার করে (services/templates.js extractVariableNames)
fn variables(subject: &str, body: &str) -> Vec<String> {
    let text = format!("{subject} {body}");
    let mut out: Vec<String> = Vec::new();
    let mut rest = text.as_str();
    while let Some(i) = rest.find("{{") {
        rest = &rest[i + 2..];
        // "{{{{ক}}": শেষ জোড়াটাই ধরা হয়
        let inner = trim_start(rest);
        let n = inner.bytes().take_while(|b| b.is_ascii_alphanumeric() || *b == b'_').count();
        if n > 0 && trim_start(&inner[n..]).starts_with("}}") {
            let name = inner[..n].to_string();
            if !out.contains(&name) {
                out.push(name);
            }
            rest = &inner[n..];
        } else if rest.starts_with('{') {
            // এক ঘর এগিয়ে আবার
            let start = text.len() - rest.len() - 1;
            rest = &text[start..];
        }
    }
    out
}

/// খাতার এক লাইন
pub struct Line {
    pub action: &'static str,
    pub details: String,
    /// অ্যাডমিনের বদলে এই নামে
    pub system: Option<String>,
    /// শুধু admin_logs-এ
    pub only: bool,
    pub far: bool,
}
fn prefers_html(accept: &str) -> Option<bool> {
    match (accept.contains("text/html"), accept.contains("json")) {
        (true, true) => None,
        (html, _) => Some(html),
    }
}
/// COMMIT-এর পরের কাজ
pub enum Later {
    Vault(crate::vault::Act),
    House(crate::houses::Act),
    /// SIM-এর সাথে নাম্বার জোড়া: ফোন, SIM, পেমেন্ট মেথড, দ্বিতীয় ধাপ কী দিয়ে
    Sms(i32, String, i32, &'static str),
}
/// কাজের ফল
#[derive(Default)]
pub struct Done {
    /// যেখানে যাবে; ফাঁকা হলে JSON
    pub to: String,
    pub flash: Option<(&'static str, String)>,
    pub json: Value,
    /// উত্তরে এই ঠিকানার পাতা, সাথে এই ঘরগুলো (একবারই দেখানোর গোপন মান)
    pub page: Option<(String, Value)>,
    /// খাতায় (admin_logs, activity_logs)
    pub log: Vec<Line>,
    pub jobs: Vec<Value>,
    /// COMMIT-এর পরে যা চলে (ব্যাকআপ); তার ফলটাই তখন উত্তর
    pub later: Option<Later>,
    /// JSON উত্তরের অবস্থা; ০ = ২০০
    pub code: u16,
    /// উত্তরে ফাইল: (নাম, কোথায়, আকার)
    pub file: Option<(String, std::path::PathBuf, u64)>,
    /// শুধু এক লাইন লেখা, code অবস্থায়
    pub plain: Option<String>,
    /// লেখাটা HTML নয়, সাদামাটা
    pub bare: bool,
}
impl Done {
    pub fn to(path: impl Into<String>) -> Done {
        Done { to: path.into(), ..Done::default() }
    }
    pub fn say(self, message: String) -> Done {
        Done { flash: Some(("success", message)), ..self }
    }
    pub fn fail(self, message: String) -> Done {
        Done { flash: Some(("error", message)), ..self }
    }
    pub fn log(mut self, action: &'static str, details: String) -> Done {
        self.log.push(Line { action, details, system: None, only: false, far: false });
        self
    }
    pub fn only(mut self, action: &'static str, details: String) -> Done {
        self.log.push(Line { action, details, system: None, only: true, far: false });
        self
    }
    pub fn system(mut self, name: &str, action: &'static str, details: String) -> Done {
        self.log.push(Line { action, details, system: Some(name.into()), only: false, far: false });
        self
    }
    /// নিজের নামে, কিন্তু ঠিকানা (IP) ছাড়া
    pub fn far(mut self, action: &'static str, details: String) -> Done {
        self.log.push(Line { action, details, system: None, only: false, far: true });
        self
    }
    pub fn job(mut self, job: Value) -> Done {
        self.jobs.push(job);
        self
    }
    pub fn json(v: Value) -> Done {
        Done { json: v, ..Done::default() }
    }
    pub fn coded(code: u16, v: Value) -> Done {
        Done { json: v, code, ..Done::default() }
    }
}

pub struct Desk<'a> {
    /// হয়নি: কারণ, উত্তর হিসেবে
    pub no: &'a std::sync::OnceLock<Done>,
    /// কোন কোডে অনুমতি মিলেছে: totp, backup_code বা ফাঁকা
    pub factor: &'static str,
    /// (আগের পাতা, এই সাইট)
    pub came: (&'a str, &'a str),
    pub tx: &'a Transaction<'a>,
    pub me: i32,
    pub name: &'a str,
    pub who: &'a Viewer,
    pub f: &'a Fields,
    pub say: &'a Texts,
    /// আগের পাতা, শুধু নিজের সাইটের (utils/redirectBack.js)
    pub back: Option<String>,
    /// উত্তর পাতা চায়, না JSON (req.accepts); স্পষ্ট না হলে None
    pub html: Option<bool>,
    /// সাইটের মূল ঠিকানা (utils/publicUrl.js)
    pub site: Option<String>,
    pub tz: &'a str,
    pub ip: String,
    pub accounts: &'a crate::accounts::Accounts,
    pub languages: &'a crate::texts::Languages,
    /// Node, তার টোকেন আর অনুরোধের পরিচয় (কাজের আগেই কিছু জানাতে হলে)
    /// কে করছে, পরের কাজে লেখার জন্য
    pub caller: Option<Value>,
    /// নিয়মিত কাজের সংযোগ
    pub jobs: Option<&'a std::sync::Arc<crate::db::Db>>,
}
type Args<'a> = &'a [&'a (dyn ToSql + Sync)];
impl Desk<'_> {
    /// সবসময় None, যাতে `?` দিয়ে বেরোনো যায়
    pub fn stop<T>(&self, d: Done) -> Option<T> {
        self.no.set(d).ok();
        None
    }
    /// পাতায় ফেরত, ভুল-বার্তাসহ
    pub fn deny<T>(&self, to: impl Into<String>, key: &str) -> Option<T> {
        self.stop(Done::to(to).fail(self.say.get(key)))
    }
    pub fn tell<T>(&self, to: impl Into<String>, message: impl Into<String>) -> Option<T> {
        self.stop(Done::to(to).fail(message.into()))
    }
    pub fn refuse<T>(&self, code: u16, v: Value) -> Option<T> {
        self.stop(Done::coded(code, v))
    }
    /// আগের পাতা, শুধু নিজের সাইটের (utils/redirectBack.js)
    pub fn from(&self, other: &str) -> String {
        crate::turned::came_from(self.came.0, self.came.1, other)
    }
    pub async fn run(&self, sql: &str, args: Args<'_>) -> Option<u64> {
        self.tx.execute(sql, args).await.noted()
    }
    /// COMMIT-এর আগেই করার কাজ
    pub async fn ahead(&self, jobs: Value) -> Option<()> {
        let mut what = self.caller.clone()?;
        what["jobs"] = jobs;
        crate::back::account(what).await.map(|_| ())
    }
    /// প্রথম সারি; না থাকলে Null
    pub async fn row(&self, sql: &str, args: Args<'_>) -> Option<Value> {
        first(self.tx, sql, args).await
    }
    pub fn audit(&self, action: &str, category: &str, risk: &str, details: Value) -> Value {
        json!(["audit", { "action": action, "category": category, "status": "success", "riskLevel": risk, "details": details }])
    }
    /// কর্মী-অ্যাকাউন্টে হাত দিতে roles_manage লাগে (staffTargetDenied)
    pub async fn may_touch(&self, user: i32, to: String) -> Option<()> {
        if self.not_mine(user).await? {
            return self.deny(to, "admin_owner_protected");
        }
        let u = self.row("SELECT role, COALESCE(role_key, '') AS k FROM users WHERE id = $1", &[&user]).await?;
        (u.is_null() || (u["role"] != "admin" && u["k"] == "") || self.who.can("roles_manage")).then_some(()).or_else(|| self.deny(to, "admin_staff_edit_denied"))
    }
    /// সাইটের মালিক (owner.rs); null = এখনো বসানো হয়নি
    pub async fn owner(&self) -> Option<Option<i32>> {
        let r = self.row("SELECT user_id FROM owner_account", &[]).await?;
        Some(r["user_id"].as_i64().and_then(|n| i32::try_from(n).ok()))
    }
    /// মালিকের অ্যাকাউন্টে অন্য কারো হাত
    pub async fn not_mine(&self, user: i32) -> Option<bool> {
        Some(user != self.me && self.owner().await? == Some(user))
    }
    /// মালিক বসানো থাকলে সুপার অ্যাডমিন বানানো বা সরানো শুধু তাঁর কাজ
    pub async fn only_owner(&self) -> Option<bool> {
        Some(self.owner().await?.is_some_and(|o| o != self.me))
    }
    /// নিজের ক্ষমতার বাইরের অনুমতি দেওয়া যায় না (refuseBeyondCaller)
    pub fn within(&self, asked: &Map<String, Value>, what: &str, to: &str) -> Option<()> {
        let beyond: Vec<&str> = asked.iter().filter(|(k, v)| !self.who.boss && **v == true && self.who.permissions[*k] != true).map(|(k, _)| k.as_str()).collect();
        if beyond.is_empty() {
            return Some(());
        }
        let line = format!("{what}: নিজের ক্ষমতার বাইরের permission দেওয়ার চেষ্টা: {}", beyond.join(", "));
        self.stop(Done::to(to).fail(self.say.get("admin_permission_escalation_blocked")).log("PERMISSION_ESCALATION_BLOCKED", line.chars().take(900).collect()))
    }
    async fn role(&self, id: &str) -> Option<Value> {
        self.row("SELECT * FROM roles WHERE id::text = $1 OR key = $1", &[&id]).await.filter(Value::is_object)
    }
    async fn add_role(&self, name: &str, about: Option<&str>, permissions: &Map<String, Value>) -> Option<Value> {
        let mut key = String::new();
        for c in js::trim(name).to_lowercase().chars() {
            if c.is_ascii_lowercase() || c.is_ascii_digit() {
                key.push(c);
            } else if !key.ends_with('_') {
                key.push('_');
            }
        }
        let key: String = key.trim_matches('_').chars().take(50).collect();
        if key.is_empty() {
            return self.tell("/admin/roles", "সঠিক Role নাম দিন।");
        }
        if self.row("SELECT 1 AS x FROM roles WHERE key = $1", &[&key]).await?.is_object() {
            return self.tell("/admin/roles", "এই নামে ইতিমধ্যে একটা Role আছে।");
        }
        let kept: Map<String, Value> = permissions.iter().filter(|(k, _)| key == "super_admin" || !SUPER_ONLY.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
        self.row("INSERT INTO roles (key, name, description, is_system, permissions) VALUES ($1, $2, $3, false, $4) RETURNING *", &[&key, &js::trim(name), &about, &Value::from(kept)]).await
    }
    fn number(&self, k: &str, max: i64, decimals: i64) -> Option<f64> {
        match self.f.text(k)? {
            "" => Some(0.0),
            raw => money::parse_number(&json!({ "raw": raw, "min": 0, "max": max, "decimals": decimals })).as_f64(),
        }
    }
    /// datetime-local ঘর, ব্যবসায়িক সময়ে → UTC-র সময় (annTime); ফাঁকা হলে None-ই মান
    pub async fn moment(&self, k: &str) -> Option<Option<String>> {
        let raw = js::trim(self.f.text(k)?);
        if raw.is_empty() {
            return Some(None);
        }
        let b = raw.as_bytes();
        let shape = |i: usize, c: u8| match i { 4 | 7 => c == b'-', 10 => c == b'T', 13 | 16 => c == b':', _ => c.is_ascii_digit() };
        ((b.len() == 16 || b.len() == 19) && b.iter().enumerate().all(|(i, c)| shape(i, *c))).then_some(())?;
        // সেকেন্ড গোনা হয় না
        let r = self.row("SELECT to_char((($1::text)::timestamp AT TIME ZONE $2::text) AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS') AS t", &[&&raw[..16], &self.tz]).await?;
        Some(Some(r["t"].as_str()?.into()))
    }

    async fn go(&self, d: &Deed) -> Option<Done> {
        let (f, id, me) = (self.f, d.id, self.me);
        let say = |k: &str| self.say.get(k);
        Some(match d.name {
            "reply" => {
                let message = f.clean("message", 2000).filter(|m| !m.is_empty()).or_else(|| self.refuse(400, json!({ "success": false, "error": say("admin_write_a_message") })))?;
                if self.row("SELECT 1 AS x FROM users WHERE id = $1", &[&id]).await?.is_null() {
                    return self.refuse(404, json!({ "success": false, "error": say("common_user_not_found") }));
                }
                self.run("INSERT INTO chat_messages (sender_id, receiver_id, message, is_admin, is_read, created_at) VALUES ($1,$2,$3,true,true,NOW())", &[&me, &id, &message]).await?;
                self.run("UPDATE chat_messages SET is_read=true WHERE sender_id=$1 AND is_admin=false", &[&id]).await?;
                Done::json(json!({ "success": true }))
            }
            "resolve" => {
                self.run("UPDATE chat_messages SET is_read=true WHERE sender_id=$1 AND is_admin=false", &[&id]).await?;
                Done::json(json!({ "success": true }))
            }
            "ban" => {
                let to = self.back.clone()?;
                self.may_touch(id, to.clone()).await?;
                let r = self.row("UPDATE users SET is_banned = NOT COALESCE(is_banned, false), banned_by_agent = false WHERE id = $1 RETURNING is_banned, username", &[&id]).await?;
                if r.is_null() {
                    return Some(Done::to(to).say(say("admin_status_updated")));
                }
                let (banned, name) = (r["is_banned"] == true, r["username"].as_str()?);
                Done::to(to)
                    .say(say("admin_status_updated"))
                    .log(if banned { "USER_BAN" } else { "USER_UNBAN" }, format!("{name} (#{id}) কে {} করা হয়েছে", if banned { "ব্যান" } else { "আনব্যান" }))
                    .job(json!(["socket", id]))
                    .job(json!(["active", id]))
                    .job(self.audit(if banned { "USER_BANNED" } else { "USER_UNBANNED" }, "security", if banned { "high" } else { "medium" }, json!({ "targetUserId": id, "targetUsername": name })))
            }
            "note" => {
                let note = f.clean("note", 2000)?;
                self.run("UPDATE users SET admin_note = $1 WHERE id = $2", &[&some(&note), &id]).await?;
                Done::to(format!("/admin/users/{id}?tab=notes")).say(say("aud_note_saved")).log("USER_NOTE_UPDATED", format!("ইউজার #{id}-এর অ্যাডমিন নোট বদলানো হয়েছে"))
            }
            "notify" => {
                let (title, message) = (f.clean("title", 150)?, f.clean("message", 500)?);
                (!title.is_empty() && !message.is_empty()).then_some(()).or_else(|| self.deny(format!("/admin/users/{id}"), "admin_title_and_message_required"))?;
                let r = self.row("INSERT INTO notifications (user_id, title, message, type, category) VALUES ($1,$2,$3,'info','message') RETURNING id", &[&id, &title, &message]).await?;
                Done::to(format!("/admin/users/{id}")).say(say("aud_notify_sent")).log("USER_NOTIFIED", format!("ইউজার #{id}-কে নোটিফিকেশন: \"{title}\"")).job(json!(["notice", r["id"]]))
            }
            "match-delete" => {
                self.run("DELETE FROM matches WHERE id = $1", &[&id]).await?;
                Done::to("/admin/matches").say(say("admin_match_deleted"))
            }
            "market-update" => {
                let Some(game) = crate::reads::parse_int(f.text("match_id")?).and_then(|n| i32::try_from(n).ok()).filter(|n| *n > 0) else { return self.deny("/admin/matches", "admin_something_went_wrong_x") };
                let page = format!("/admin/markets/{game}");
                let odd = odd(f.text("odds")?).or_else(|| self.deny(page.clone(), "admin_something_went_wrong_x"))?;
                let (name, kind) = (cut(js::trim(f.text("name")?), 200)?, cut(js::trim(f.text("type")?), 50)?);
                (!name.is_empty() && !kind.is_empty()).then_some(()).or_else(|| self.deny(page.clone(), "admin_something_went_wrong_x"))?;
                let status = ["open", "suspended"].into_iter().find(|s| f.text("status") == Some(*s));
                let odds = if kind == "bookmaker" { json!({ "0": odd, "1": odd }) } else { json!({ "yes": odd }) };
                let n = self.run("UPDATE markets SET odds = $4, status = COALESCE($5, status), updated_at = NOW() WHERE match_id = $1 AND type = $2 AND name = $3 AND COALESCE(status, '') NOT IN ('settled', 'void')", &[&game, &kind, &name, &odds, &status]).await?;
                if n == 0 {
                    let made = self
                        .run(
                            "INSERT INTO markets (match_id, type, name, odds, status) SELECT $1::int, $2::text, $3::text, $4::jsonb, $5::text WHERE NOT EXISTS (SELECT 1 FROM markets WHERE match_id = $1 AND type = $2::text AND name = $3::text AND status IN ('settled', 'void'))",
                            &[&game, &kind, &name, &odds, &status.unwrap_or("open")],
                        )
                        .await?;
                    (made == 1).then_some(()).or_else(|| self.deny(page, "admin_market_already_settled"))?;
                }
                Done::to(format!("/admin/markets/{game}")).say(say("admin_market_updated")).job(json!(["match", game]))
            }
            "market-toggle" => {
                let to = self.back.clone()?;
                let asked = if f.has("status") { Some(f.text("status")?) } else { None };
                asked.is_none_or(|s| s == "open" || s == "suspended").then_some(()).or_else(|| self.deny(to.clone(), "admin_market_invalid_status"))?;
                let m = self
                    .row(
                        "SELECT mk.type, mk.odds, mk.status AS market_status, LOWER(COALESCE(m.status, '')) AS status, COALESCE(m.provider IS NULL AND m.start_time IS NOT NULL AND m.start_time <= (NOW() AT TIME ZONE 'UTC'), false) AS started
                           FROM markets mk JOIN matches m ON m.id = mk.match_id WHERE mk.id = $1 FOR UPDATE OF mk",
                        &[&id],
                    )
                    .await?;
                if m.is_null() || matches!(m["market_status"].as_str(), Some("settled" | "void")) {
                    return self.deny(to, "admin_market_settled_or_missing");
                }
                let next = asked.unwrap_or(if m["market_status"] == "open" { "suspended" } else { "open" });
                if next == "open" {
                    // খোলার আগে ম্যাচ শেষ কি না আর অডস চলে কি না
                    if m["started"] == true || matches!(m["status"].as_str(), Some("finished" | "completed" | "cancelled" | "canceled" | "abandoned")) {
                        return self.deny(to, "admin_market_match_over");
                    }
                    if !usable(&m) {
                        return self.deny(to, "admin_market_odds_needed");
                    }
                }
                let r = self.row("UPDATE markets SET status = $2, updated_at = NOW() WHERE id = $1 RETURNING match_id", &[&id, &next]).await?;
                Done::to(to).say(say("admin_market_updated")).log("MARKET_STATUS", format!("Market #{id} status={next}")).job(json!(["match", r["match_id"]])).job(json!(["market", r["match_id"], id, next]))
            }
            "market-odds" => {
                let to = self.from("/admin/matches");
                let m = self.row("SELECT mk.type, mk.odds, mk.match_id, m.provider FROM markets mk JOIN matches m ON m.id = mk.match_id WHERE mk.id = $1", &[&id]).await?;
                if m.is_null() {
                    return self.deny(to, "admin_market_not_found");
                }
                if m["provider"].as_str().is_some_and(|p| !p.is_empty()) {
                    return self.deny(to, "admin_market_feed_odds");
                }
                let keys = if matches!(m["odds"], Value::Number(_) | Value::String(_)) { vec![String::new()] } else { runners(&m) };
                let mut odds = Map::new();
                for k in &keys {
                    odds.insert(k.clone(), f.text(&format!("odd_{k}")).and_then(odd).or_else(|| self.deny(to.clone(), "admin_market_odds_needed"))?);
                }
                if keys.is_empty() {
                    return self.deny(to, "admin_market_odds_needed");
                }
                let stored = if keys[0].is_empty() { odds[""].clone() } else { Value::from(odds.clone()) };
                let n = self.run("UPDATE markets SET odds = $2, updated_at = NOW() WHERE id = $1 AND COALESCE(status, '') NOT IN ('settled', 'void')", &[&id, &stored]).await?;
                (n == 1).then_some(()).or_else(|| self.deny(to.clone(), "admin_market_already_settled"))?;
                let text = cut(&format!("Market #{id} odds={}", Value::from(odds)), 900)?;
                Done::to(to).say(say("admin_market_updated")).log("MARKET_ODDS", text).job(json!(["match", m["match_id"]]))
            }
            "runner" => {
                let wrong = || self.refuse(400, json!({ "success": false, "message": "marketId, runner and status (open|suspended) required" }));
                let runner = f.text("runner").and_then(|r| cut(js::trim(r), 40)).filter(|r| !r.is_empty()).or_else(wrong)?;
                let status = f.text("status").and_then(|s| ["open", "suspended"].into_iter().find(|x| *x == s)).or_else(|| self.refuse(400, json!({ "success": false, "message": "marketId, runner and status (open|suspended) required" })))?;
                let r = self
                    .row(
                        "UPDATE markets SET runner_status = jsonb_set(COALESCE(runner_status, '{}'::jsonb), ARRAY[$2]::text[], to_jsonb($3::text)), updated_at = NOW() WHERE id = $1 AND status IS DISTINCT FROM 'settled' RETURNING match_id",
                        &[&id, &runner, &status],
                    )
                    .await?;
                r.is_object().then_some(()).or_else(|| self.refuse(404, json!({ "success": false, "message": "Market not found or already settled" })))?;
                Done::json(json!({ "success": true, "marketId": id, "runner": runner, "status": status }))
                    .log("RUNNER_STATUS", format!("Market #{id} runner={runner} status={status}"))
                    .job(json!(["match", r["match_id"]]))
                    .job(json!(["runner", r["match_id"], id, runner, status]))
            }
            "bonus-add" => {
                let name = f.text("username")?;
                // parseInt || 0, ঋণাত্মক নয়
                let whole = |k: &str| f.text(k).map(|t| if js::number(t).is_finite() { crate::reads::parse_int(t).unwrap_or(0).clamp(0, i64::from(i32::MAX)) as i32 } else { 0 });
                let amount = f.text("bonus_amount").map(js::number).filter(|n| n.fract() == 0.0 && (1.0..=1_000_000.0).contains(n)).or_else(|| self.deny("/admin/bonuses", "admin_valid_bonus_amount"))? as i32;
                let u = self.row("SELECT id FROM users WHERE username = $1", &[&name]).await?;
                if u.is_null() {
                    return Some(Done::to("/admin/bonuses"));
                }
                let user = int(&u["id"])? as i32;
                self.run("INSERT INTO bonuses (user_id, bonus_type, bonus_amount, sports_required, casino_required, status) VALUES ($1, $2, $3::int, $4::int, $5::int, 'active')", &[&user, &f.clean("bonus_type", 50)?, &amount, &whole("sports_required")?, &whole("casino_required")?]).await?;
                Done::to("/admin/bonuses").log("BONUS_ADD", format!("{name} কে {amount} টাকা বোনাস দেওয়া হয়েছে"))
            }
            "bonus-cancel" => {
                self.run("UPDATE bonuses SET status = 'cancelled', updated_at = NOW() WHERE id = $1", &[&id]).await?;
                Done::to("/admin/bonuses").log("BONUS_CANCEL", format!("বোনাস #{id} বাতিল করা হয়েছে"))
            }
            "vip-save" => self.vip().await?,
            "vip-toggle" => {
                let active = matches!(f.text("is_active")?, "true" | "1");
                self.run("UPDATE vip_levels SET is_active = $1, updated_at = NOW() WHERE level = $2", &[&active, &id]).await?;
                Done::to("/admin/vip").log("VIP_LEVEL_TOGGLE", format!("VIP লেভেল {id} {} করা হয়েছে", if active { "সক্রিয়" } else { "নিষ্ক্রিয়" })).job(self.audit("VIP_LEVEL_TOGGLE", "settings", "low", json!({ "level": id, "isActive": active })))
            }
            "promotion-add" => {
                let title = f.clean("title", 200)?;
                let raw = f.text("position").unwrap_or("");
                let position = if js::number(raw).is_finite() { i32::try_from(crate::reads::parse_int(raw).unwrap_or(0)).ok()? } else { 0 };
                let image = link(f.text("image_url")?).or_else(|| self.deny("/admin/promotions", "admin_valid_image_url"))?;
                let target = link(f.text("link_url")?);
                self.run("INSERT INTO promotions (title, image_url, link_url, position, active) VALUES ($1, $2, $3, $4, true)", &[&some(&title), &image, &target, &position]).await?;
                Done::to("/admin/promotions").log("PROMOTION_ADD", format!("নতুন প্রমোশন ব্যানার যোগ করা হয়েছে: {title}")).job(json!(["hosts"]))
            }
            "promotion-toggle" => {
                self.run("UPDATE promotions SET active = NOT active WHERE id = $1", &[&id]).await?;
                Done::to("/admin/promotions")
            }
            "promotion-delete" => {
                self.run("DELETE FROM promotions WHERE id = $1", &[&id]).await?;
                Done::to("/admin/promotions").log("PROMOTION_DELETE", format!("প্রমোশন #{id} মুছে ফেলা হয়েছে"))
            }
            "tournament-add" => {
                let text = |k: &str, max| cut(js::trim(f.text(k)?), max);
                let wrong = || self.deny::<()>("/admin/tournaments", "admin_number_invalid");
                let name = text("name", 200)?;
                let seats = if f.text("max_participants")?.is_empty() { Some(100.0) } else { self.number("max_participants", 100_000, 0).filter(|n| *n >= 1.0) };
                let (fee, prize) = (self.number("entry_fee", 1_000_000, 0), self.number("prize_pool", 100_000_000, 0));
                let day = |k: &str| {
                    let v = f.text(k)?;
                    let b = v.as_bytes();
                    let shape = |i: usize, c: u8| match i { 4 | 7 => c == b'-', 10 => c == b'T' || c == b' ', 13 | 16 => c == b':', _ => c.is_ascii_digit() };
                    (matches!(b.len(), 0 | 10 | 16 | 19) && b.iter().enumerate().all(|(i, c)| shape(i, *c))).then(|| some(v))
                };
                let real = async |v: Option<Option<&str>>| match v {
                    Some(Some(d)) => self.row("SELECT pg_input_is_valid($1, 'timestamp') AS ok", &[&d]).await.map(|r| r["ok"] == true),
                    v => Some(v.is_some()),
                };
                if name.is_empty() || seats.is_none() || fee.is_none() || prize.is_none() || !real(day("start_date")).await? || !real(day("end_date")).await? {
                    wrong()?;
                }
                let (start, end) = (day("start_date")?, day("end_date")?);
                let (sport, about) = (text("sport", 30)?, text("description", 2000)?);
                let n = self
                    .run(
                        "INSERT INTO tournaments (name, sport, description, entry_fee, prize_pool, max_participants, start_date, end_date, status)
                         SELECT $1, $2, $3, $4::float8::numeric, $5::float8::numeric, $6::float8::int, ($7::text)::timestamp, ($8::text)::timestamp, 'upcoming' WHERE COALESCE(($8::text)::timestamp >= ($7::text)::timestamp, true)",
                        &[&name, &some(&sport), &some(&about), &fee?, &prize?, &seats?, &start, &end],
                    )
                    .await?;
                if n != 1 {
                    wrong()?;
                }
                Done::to("/admin/tournaments").log("TOURNAMENT_ADD", format!("নতুন টুর্নামেন্ট যোগ করা হয়েছে: {name}"))
            }
            "tournament-delete" => {
                let n = self.run("DELETE FROM tournaments t WHERE id = $1 AND (t.settled_at IS NOT NULL OR t.refunded_at IS NOT NULL OR NOT EXISTS (SELECT 1 FROM tournament_participants WHERE tournament_id = t.id))", &[&id]).await?;
                if n != 1 {
                    let there = self.row("SELECT 1 AS x FROM tournaments WHERE id = $1", &[&id]).await?.is_object();
                    return if there { self.deny("/admin/tournaments", "tournaments_delete_blocked") } else { Some(Done::to("/admin/tournaments")) };
                }
                Done::to("/admin/tournaments").log("TOURNAMENT_DELETE", format!("টুর্নামেন্ট #{id} মুছে ফেলা হয়েছে"))
            }
            "news-add" => {
                let title = f.clean("title", 200).filter(|t| !t.is_empty()).or_else(|| self.deny("/admin/news", "admin_title_required"))?;
                let (content, sport) = (f.clean("content", 20_000)?, f.clean("sport", 50)?);
                self.run("INSERT INTO news (title, content, image_url, sport, author_id) VALUES ($1, $2, $3, $4, $5)", &[&title, &some(&content), &link(f.text("image_url")?), &some(&sport), &me]).await?;
                Done::to("/admin/news").log("NEWS_ADD", format!("নতুন নিউজ যোগ করা হয়েছে: {title}")).job(json!(["hosts"]))
            }
            "news-delete" => {
                self.run("DELETE FROM news WHERE id = $1", &[&id]).await?;
                Done::to("/admin/news").log("NEWS_DELETE", format!("নিউজ #{id} মুছে ফেলা হয়েছে"))
            }
            "role-add" | "role-edit" | "role-bulk" | "role-clone" | "role-delete" | "role-assign" => self.roles(d).await?,
            "ip-add" => {
                let ip = js::trim(f.text("ip")?);
                let kind = f.text("type").and_then(|k| ["block", "whitelist"].into_iter().find(|x| *x == k)).filter(|_| ip.parse::<IpAddr>().is_ok()).or_else(|| self.deny("/admin/bot-monitoring/ip-rules", "admin_valid_ip_and_type"))?;
                let raw = f.text("reason")?;
                let reason = sanitize(raw, 2000)?;
                self.run("INSERT INTO ip_rules (ip, type, reason, created_by) VALUES ($1, $2, $3, $4) ON CONFLICT (ip) DO UPDATE SET type = $2, reason = $3, created_by = $4, created_at = NOW()", &[&ip, &kind, &some(&reason), &self.name]).await?;
                let word = say(if kind == "block" { "admin_word_blocked" } else { "admin_word_whitelisted" });
                Done::to("/admin/bot-monitoring/ip-rules")
                    .say(say("admin_ip_rule_added").replacen("{value1}", ip, 1).replacen("{value2}", &word, 1))
                    .log(if kind == "block" { "IP_BLOCKED" } else { "IP_WHITELISTED" }, format!("IP: {ip} — কারণ: {}", some(raw).unwrap_or("-")))
                    .job(json!(["cache", format!("ip_rule:{ip}")]))
            }
            "ip-remove" => {
                self.run("DELETE FROM ip_rules WHERE ip = $1", &[&d.key]).await?;
                Done::to("/admin/bot-monitoring/ip-rules").say(say("admin_ip_rule_removed").replacen("{value}", &d.key, 1)).log("IP_RULE_REMOVED", format!("IP: {}", d.key)).job(json!(["cache", format!("ip_rule:{}", d.key)]))
            }
            "template-add" | "template-edit" => {
                let (name, subject, body) = (f.text("name")?, f.text("subject")?, f.text("body")?);
                let lost = d.name == "template-edit" && !self.row("SELECT 1 AS x FROM notification_templates WHERE id = $1", &[&id]).await?.is_object();
                let form = |message: &str| {
                    let mut tmpl = f.0.clone();
                    let own = d.name == "template-add" || lost;
                    let path = if d.name == "template-add" {
                        "/admin/notification-templates/new".to_string()
                    } else {
                        tmpl.insert("id".into(), id.to_string().into());
                        if lost { "/admin/notification-templates/new".into() } else { format!("/admin/notification-templates/{id}/edit") }
                    };
                    self.stop::<()>(Done { page: Some((path, json!({ "tmpl": if own { Value::from(tmpl) } else { Value::Null }, "error": message }))), ..Done::default() })
                };
                if lost {
                    form("টেমপ্লেট পাওয়া যায়নি")?;
                }
                let (names, active) = (json!(variables(subject, body)), on(f.text("is_active")?));
                let r = if d.name == "template-add" {
                    let (key, channel, lang) = (f.text("template_key")?, f.text("channel")?, f.text("lang")?);
                    if !["email", "sms", "in_app"].contains(&channel) {
                        form("অবৈধ চ্যানেল")?;
                    }
                    if !["bn", "en"].contains(&lang) {
                        form("অবৈধ ভাষা")?;
                    }
                    if key.is_empty() || name.is_empty() || body.is_empty() {
                        form("টেমপ্লেট key, নাম ও body আবশ্যক")?;
                    }
                    if self.row("SELECT 1 AS x FROM notification_templates WHERE template_key = $1 AND channel = $2 AND lang = $3", &[&js::trim(key), &channel, &lang]).await?.is_object() {
                        form(&say("admin_template_create_failed"))?;
                    }
                    self.row(
                        "INSERT INTO notification_templates (template_key, channel, lang, name, subject, body, variables, is_active, created_by_id, created_by_username, updated_by_id, updated_by_username) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$9,$10) RETURNING template_key, channel, lang",
                        &[&js::trim(key), &channel, &lang, &js::trim(name), &some(subject), &body, &names, &active, &me, &self.name],
                    )
                    .await?
                } else {
                    self.row(
                        "UPDATE notification_templates SET name = $1, subject = $2, body = $3, variables = $4, is_active = $5, updated_by_id = $6, updated_by_username = $7, updated_at = NOW() WHERE id = $8 RETURNING template_key, channel, lang",
                        &[&js::trim(name), &some(subject), &body, &names, &active, &me, &self.name, &id],
                    )
                    .await?
                };
                let what = format!("{} ({}/{})", r["template_key"].as_str()?, r["channel"].as_str()?, r["lang"].as_str()?);
                let out = Done::to("/admin/notification-templates");
                if d.name == "template-add" { out.say(say("admin_template_created")).log("TEMPLATE_CREATE", format!("নতুন নোটিফিকেশন টেমপ্লেট তৈরি: {what}")) } else { out.log("TEMPLATE_UPDATE", format!("নোটিফিকেশন টেমপ্লেট আপডেট: {what}")) }
            }
            "template-delete" => {
                let r = self.row("DELETE FROM notification_templates WHERE id = $1 RETURNING template_key, channel, lang", &[&id]).await?;
                let out = Done::to("/admin/notification-templates");
                match r.is_object() {
                    true => out.log("TEMPLATE_DELETE", format!("নোটিফিকেশন টেমপ্লেট ডিলিট: {} ({}/{})", r["template_key"].as_str()?, r["channel"].as_str()?, r["lang"].as_str()?)),
                    false => out,
                }
            }
            "fraud-review" | "duplicate-review" => {
                let to = self.back.clone()?;
                let action = if f.text("action")? == "dismiss" { "dismissed" } else { "reviewed" };
                let fraud = d.name == "fraud-review";
                let table = if fraud { "fraud_flags" } else { "duplicate_account_flags" };
                let r = self.row(&format!("UPDATE {table} SET status = $1, reviewed_by = $2, reviewed_at = NOW() WHERE id = $3 RETURNING user_id"), &[&action, &me, &id]).await?;
                let out = Done::to(to).say(say(if fraud { "admin_fraud_flag_updated" } else { "admin_duplicate_flag_updated" }));
                let user = int(&r["user_id"]).map_or("null".into(), |n| n.to_string());
                match (r.is_object(), fraud) {
                    (false, _) => out,
                    (_, true) => out.log("FRAUD_FLAG_REVIEWED", format!("ফ্রড ফ্ল্যাগ #{id} (ইউজার #{user}) কে \"{action}\" হিসেবে চিহ্নিত করা হয়েছে")),
                    _ => out.log("DUPLICATE_ACCOUNT_REVIEWED", format!("ডুপ্লিকেট ফ্ল্যাগ #{id} (ইউজার #{user}) কে \"{action}\" হিসেবে চিহ্নিত করা হয়েছে")),
                }
            }
            "support-contact" => {
                let get = |k: &str, read: fn(&str) -> Option<String>| match js::trim(f.text(k)?) {
                    "" => Some(String::new()),
                    v => read(v),
                };
                let got = [("support_telegram_url", get("support_telegram_url", telegram)), ("support_whatsapp", get("support_whatsapp", abroad)), ("support_messenger", get("support_messenger", messenger)), ("support_phone", get("support_phone", abroad))];
                let mut list = Vec::new();
                for (k, v) in got {
                    list.push((k, v.or_else(|| self.stop(Done::to("/admin/password-resets?support=invalid")))?));
                }
                for (k, v) in &list {
                    self.run("INSERT INTO site_settings (key, value, updated_at) VALUES ($1, $2, NOW()) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()", &[k, v]).await?;
                }
                let v = |i: usize| some(&list[i].1).unwrap_or("(খালি)");
                Done::to("/admin/password-resets?support=saved").log("SUPPORT_CONTACT_UPDATED", format!("সাপোর্ট যোগাযোগ: টেলিগ্রাম {} · হোয়াটসঅ্যাপ {} · মেসেঞ্জার {} · ফোন {}", v(0), v(1), v(2), v(3))).job(json!(["settings"]))
            }
            "reset-cancel" => {
                let r = self.row("UPDATE password_reset_requests SET status = 'cancelled', cancelled_by = $2, cancelled_at = NOW() WHERE id = $1 AND status = 'pending' RETURNING user_id", &[&id, &me]).await?;
                let out = Done::to("/admin/password-resets");
                if r.is_object() { out.log("PASSWORD_RESET_CODE_CANCELLED", format!("রিসেট কোড বাতিল — ইউজার #{}, অনুরোধ #{id}", int(&r["user_id"])?)) } else { out }
            }
            "key-toggle" | "key-revoke" => {
                let toggle = d.name == "key-toggle";
                let r = self.row(if toggle { "UPDATE api_keys SET enabled = NOT enabled WHERE id = $1 RETURNING name, enabled" } else { "UPDATE api_keys SET enabled = false WHERE id = $1 RETURNING name, enabled" }, &[&id]).await?;
                if r.is_null() {
                    return Some(Done::to("/admin/api-keys"));
                }
                let (name, live) = (r["name"].as_str()?, r["enabled"] == true);
                let out = Done::to("/admin/api-keys");
                if toggle {
                    out.say(say("admin_api_key_toggled").replacen("{value}", &say(if live { "admin_word_enabled" } else { "admin_word_disabled" }), 1))
                        .log("API_KEY_TOGGLED", format!("API key \"{name}\" {} করা হয়েছে", if live { "চালু" } else { "বন্ধ" }))
                        .job(self.audit("API_KEY_TOGGLED", "api", "medium", json!({ "keyId": id, "name": name, "enabled": live })))
                } else {
                    out.say(say("admin_api_key_revoked")).log("API_KEY_REVOKED", format!("API key \"{name}\" revoke করা হয়েছে")).job(self.audit("API_KEY_REVOKED", "api", "medium", json!({ "keyId": id, "name": name })))
                }
            }
            "flag-toggle" => {
                let r = self.row("UPDATE feature_flags SET enabled = NOT enabled, updated_by_id = $2, updated_by_username = $3, updated_at = NOW() WHERE id = $1 RETURNING key, label, enabled", &[&id, &me, &self.name]).await?;
                r.is_object().then_some(()).or_else(|| self.stop(Done::to("/admin/features?error=not_found")))?;
                let (key, live) = (r["key"].as_str()?, r["enabled"] == true);
                let word = |b| if b { "ON" } else { "OFF" };
                Done::to(format!("/admin/features?toggled={}", encode(key))).log("FEATURE_FLAG_TOGGLED", format!("\"{}\" ({key}): {} → {}", r["label"].as_str()?, word(!live), word(live))).job(json!(["flags"]))
            }
            "flag-add" => {
                let (key, label, category) = (js::trim(f.text("key")?), js::trim(f.text("label")?), f.text("category")?);
                let known = ["gaming", "sports", "wallet", "rewards", "communication", "feature", "maintenance", "beta", "security", "api"];
                (known.contains(&category) && (3..=60).contains(&key.len()) && key.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')).then_some(())?;
                self.run("INSERT INTO feature_flags (key, label, category, enabled, description, updated_by_id, updated_by_username) VALUES ($1,$2,$3,false,$4,$5,$6)", &[&key, &label, &category, &some(f.text("description")?), &me, &self.name]).await?;
                Done::to("/admin/features?created=1").log("FEATURE_FLAG_CREATED", format!("নতুন ফ্ল্যাগ তৈরি হয়েছে: \"{label}\" ({key}, {category})")).job(json!(["flags"]))
            }
            "flag-delete" => {
                let r = self.row("DELETE FROM feature_flags WHERE id = $1 RETURNING key, label", &[&id]).await?;
                if r.is_null() {
                    return Some(Done::to("/admin/features"));
                }
                let key = r["key"].as_str()?;
                // সাইটের নিজের ফিচারের ফ্ল্যাগ মোছা যায় না
                (!OWN_FEATURES.contains(&key)).then_some(()).or_else(|| self.stop(Done::to("/admin/features?error=feature_protected")))?;
                Done::to("/admin/features").log("FEATURE_FLAG_DELETED", format!("\"{}\" ({key}) ডিলিট করা হয়েছে", r["label"].as_str()?)).job(json!(["flags"]))
            }
            "popup-settings" | "popup-reset" => {
                let now = normal_popup(&self.row("SELECT settings FROM promo_popup_settings WHERE id = 1", &[]).await?["settings"])?;
                let mut next = now.as_object()?.clone();
                let out = if d.name == "popup-reset" {
                    next.insert("resetVersion".into(), (int(&now["resetVersion"])? + 1).into());
                    ("POPUP_RESET_VIEWS", "Popup will show again to all visitors")
                } else {
                    for (k, v) in &f.0 {
                        if next.contains_key(k) {
                            next.insert(k.clone(), v.clone());
                        }
                    }
                    for k in ["enabled", "autoAdvance", "autoClose", "showCaption", "showDots", "showNav"] {
                        next.insert(k.into(), matches!(f.text(k)?, "true" | "on" | "1").into());
                    }
                    next.insert("resetVersion".into(), now["resetVersion"].clone());
                    ("POPUP_SETTINGS_UPDATED", "Homepage popup settings updated")
                };
                let next = normal_popup(&next.into())?;
                self.run("INSERT INTO promo_popup_settings (id, settings, updated_at) VALUES (1, $1, NOW()) ON CONFLICT (id) DO UPDATE SET settings = EXCLUDED.settings, updated_at = NOW()", &[&next]).await?;
                Done::to("/admin/popups?saved=1").log(out.0, out.1.into()).job(json!(["popup"]))
            }
            "slide-add" | "slide-edit" => {
                let path = |s: &str| s.starts_with('/') && !s.starts_with("//") && !s.chars().any(|c| c.is_whitespace() || c == '\u{feff}' || "\"'<>\\".contains(c));
                let text = |k: &str, max| Some(some(js::trim(f.text(k)?)).map(|s| cut(s, max)).map_or(Some(None), |s| s.map(Some))?);
                let bad = |key: &str| self.stop::<()>(Done::to(format!("/admin/popups?error={key}")));
                let Some(image) = text("image_url", 1000).flatten().filter(|i| path(i)) else { return bad("admin_popup_err_image").and(None) };
                let target = text("link_url", 1000)?;
                target.as_ref().is_none_or(|t| path(t) || (t.starts_with("https://") && !t.contains('\'') && link(t).is_some())).then_some(()).or_else(|| bad("admin_popup_err_link"))?;
                let raw = js::trim(f.text("duration_seconds")?);
                let secs = if raw.is_empty() { None } else { Some(js::number(raw)).filter(|n| n.is_finite()).map(|n| round(n.clamp(1.0, 120.0)) as i32) };
                // অ্যাডমিন ঢাকার সময় লেখেন (+06:00)
                let when = |k: &str| {
                    let v = js::trim(f.text(k)?);
                    let b = v.as_bytes();
                    let shape = |i: usize, c: u8| match i { 4 | 7 => c == b'-', 10 => c == b'T', 13 => c == b':', _ => c.is_ascii_digit() };
                    // অন্য রকম লেখা হলে সময় বসে না
                    Some(some(v).filter(|_| b.len() == 16 && b.iter().enumerate().all(|(i, c)| shape(i, *c))))
                };
                let args: [&(dyn ToSql + Sync); 10] = [&image, &text("title_bn", 200)?, &text("title_en", 200)?, &text("text_bn", 600)?, &text("text_en", 600)?, &target, &secs, &when("starts_at")?, &when("expires_at")?, &id];
                if d.name == "slide-add" {
                    let r = self
                        .row(
                            "INSERT INTO promo_popup_slides (image_url, title_bn, title_en, text_bn, text_en, link_url, duration_seconds, starts_at, expires_at, sort_order)
                             VALUES ($1,$2,$3,$4,$5,$6,$7,($8::text)::timestamp - INTERVAL '6 hours',($9::text)::timestamp - INTERVAL '6 hours',(SELECT COALESCE(MAX(sort_order), 0) + 1 FROM promo_popup_slides) + 0 * $10::int) RETURNING id",
                            &args,
                        )
                        .await?;
                    Done::to("/admin/popups?saved=1").log("POPUP_SLIDE_CREATED", format!("Popup slide #{} created", int(&r["id"])?)).job(json!(["popup"]))
                } else {
                    self.run("UPDATE promo_popup_slides SET image_url=$1, title_bn=$2, title_en=$3, text_bn=$4, text_en=$5, link_url=$6, duration_seconds=$7, starts_at=($8::text)::timestamp - INTERVAL '6 hours', expires_at=($9::text)::timestamp - INTERVAL '6 hours', updated_at=NOW() WHERE id=$10", &args).await?;
                    Done::to("/admin/popups?saved=1").log("POPUP_SLIDE_UPDATED", format!("Popup slide #{id} updated")).job(json!(["popup"]))
                }
            }
            "slide-toggle" => {
                self.run("UPDATE promo_popup_slides SET active = NOT active, updated_at = NOW() WHERE id = $1", &[&id]).await?;
                Done::to("/admin/popups?saved=1").job(json!(["popup"]))
            }
            "slide-delete" => {
                self.run("DELETE FROM promo_popup_slides WHERE id = $1", &[&id]).await?;
                Done::to("/admin/popups?saved=1").log("POPUP_SLIDE_DELETED", format!("Popup slide #{id} deleted")).job(json!(["popup"]))
            }
            "slide-move" => {
                let up = f.text("dir")? == "up";
                let mut all: Vec<i64> = rows(self.tx, "SELECT id FROM promo_popup_slides ORDER BY sort_order ASC, id ASC FOR UPDATE", &[]).await?.iter().map(|r| int(&r["id"])).collect::<Option<_>>()?;
                let at = all.iter().position(|n| *n == i64::from(id));
                let next = at.and_then(|i| if up { i.checked_sub(1) } else { Some(i + 1).filter(|j| *j < all.len()) });
                if let (Some(i), Some(j)) = (at, next) {
                    all.swap(i, j);
                    let ids: Vec<i32> = all.iter().map(|n| *n as i32).collect();
                    self.run("UPDATE promo_popup_slides s SET sort_order = o.n FROM unnest($1::int[]) WITH ORDINALITY AS o(id, n) WHERE s.id = o.id", &[&ids]).await?;
                }
                Done::to("/admin/popups").job(json!(["popup"]))
            }
            "notice-add" | "notice-edit" => {
                let kind = some(f.text("type")?).unwrap_or("banner");
                let message = f.text("message_bn")?;
                if d.name == "notice-add" && js::trim(message).is_empty() {
                    return self.stop(Done::to(format!("/admin/announcements?error={}", encode(&say("admin_bengali_message_required")))));
                }
                let target = some(f.text("target_type")?).unwrap_or("all");
                let role = some(f.text("target_role")?).filter(|_| target == "role");
                let user = match f.text("target_user_id")? {
                    v if target == "user" => crate::reads::parse_int(v).and_then(|n| i32::try_from(n).ok()).filter(|n| *n != 0),
                    _ => None,
                };
                let (start, end) = (self.moment("starts_at").await?, self.moment("expires_at").await?);
                let (t1, t2, m2) = (some(f.text("title_bn")?), some(f.text("title_en")?), some(f.text("message_en")?));
                if d.name == "notice-add" {
                    let r = self
                        .row(
                            "INSERT INTO announcements (type, title_bn, title_en, message_bn, message_en, target_type, target_role, target_user_id, starts_at, expires_at, created_by, created_by_username)
                             VALUES ($1,$2,$3,$4,$5,$6,$7,$8, COALESCE(($9::text)::timestamp, NOW()), ($10::text)::timestamp, $11, $12) RETURNING id",
                            &[&kind, &t1, &t2, &message, &m2, &target, &role, &user, &start, &end, &me, &self.name],
                        )
                        .await?;
                    let made = int(&r["id"])?;
                    Done::to("/admin/announcements?created=1").log("ANNOUNCEMENT_CREATED", format!("নতুন {kind} announcement তৈরি হয়েছে (#{made})")).job(json!(["ticker", { "id": made, "type": kind }]))
                } else {
                    self.run(
                        "UPDATE announcements SET type=$1, title_bn=$2, title_en=$3, message_bn=$4, message_en=$5, target_type=$6, target_role=$7, target_user_id=$8, starts_at=COALESCE(($9::text)::timestamp, starts_at), expires_at=($10::text)::timestamp, updated_at=NOW() WHERE id=$11",
                        &[&kind, &t1, &t2, &message, &m2, &target, &role, &user, &start, &end, &id],
                    )
                    .await?;
                    Done::to("/admin/announcements?created=1").log("ANNOUNCEMENT_UPDATED", format!("Announcement আপডেট হয়েছে (#{id})")).job(json!(["ticker", { "id": id.to_string(), "type": kind }]))
                }
            }
            "notice-toggle" => {
                let r = self.row("UPDATE announcements SET active = NOT active, updated_at = NOW() WHERE id = $1 RETURNING active", &[&id]).await?;
                r.is_object().then_some(())?;
                Done::to("/admin/announcements").log("ANNOUNCEMENT_TOGGLED", format!("Announcement #{id} {} করা হয়েছে", if r["active"] == true { "সক্রিয়" } else { "নিষ্ক্রিয়" })).job(json!(["ticker", { "id": id.to_string() }]))
            }
            "notice-expire" => {
                self.run("UPDATE announcements SET expires_at = NOW(), updated_at = NOW() WHERE id = $1", &[&id]).await?;
                Done::to("/admin/announcements").log("ANNOUNCEMENT_EXPIRED", format!("Announcement #{id} এখনই expire করা হয়েছে"))
            }
            "notice-delete" => {
                self.run("DELETE FROM announcements WHERE id = $1", &[&id]).await?;
                Done::to("/admin/announcements").log("ANNOUNCEMENT_DELETED", format!("Announcement #{id} ডিলিট করা হয়েছে")).job(json!(["ticker", { "id": id.to_string() }]))
            }
            _ => return self.cash(d).await,
        })
    }

    /// কারণ জানা না থাকলে (ডাটাবেসের সমস্যা) উত্তর: প্রতিটা রুটের নিজের catch
    fn trouble(&self, d: &Deed) -> Done {
        const X: &str = "admin_something_went_wrong_x";
        const OOPS: &str = "common_something_went_wrong";
        let (id, say) = (d.id, |k: &str| self.say.get(k));
        let page = |to: &str| Done::to(to);
        let fail = |to: String, key: &str| Done::to(to).fail(say(key));
        let json500 = |v: Value| Done::coded(500, v);
        let retry = || json500(json!({ "success": false, "error": say("admin_server_error_retry") }));
        let query = |to: &str, key: &str| Done::to(format!("{to}?error={key}"));
        match d.name {
            "reply" | "resolve" | "deposit-yes" | "deposit-no" | "withdraw-yes" | "withdraw-no" => retry(),
            "ban" | "market-toggle" | "pin-reset" | "coins-add" | "coins-remove" | "freebet" | "fraud-review" | "duplicate-review" => fail(self.from("/admin"), X),
            "note" => fail(format!("/admin/users/{id}?tab=notes"), "aud_note_failed"),
            "notify" => fail(format!("/admin/users/{id}"), "admin_broadcast_failed"),
            "user-edit" | "hold-clear" => fail(format!("/admin/users/{id}"), X),
            "user-delete" => fail("/admin/users".into(), "admin_delete_failed"),
            "match-delete" | "match-add" | "market-update" => fail("/admin/matches".into(), X),
            "market-odds" => fail(self.from("/admin/matches"), X),
            "cricket" => fail(format!("/admin/markets/{id}"), X),
            "runner" => json500(json!({ "success": false, "message": "Server error" })),
            "bonus-add" | "bonus-cancel" => page("/admin/bonuses"),
            "vip-save" => fail("/admin/vip".into(), "admin_vip_level_save_failed"),
            "vip-toggle" => page("/admin/vip"),
            "promotion-add" | "promotion-toggle" | "promotion-delete" => page("/admin/promotions"),
            "tournament-add" | "tournament-delete" | "tournament-status" => page("/admin/tournaments"),
            "news-add" | "news-delete" => page("/admin/news"),
            "role-add" | "role-edit" | "role-clone" | "role-delete" => fail("/admin/roles".into(), "admin_request_failed_db"),
            "role-bulk" => fail("/admin/roles/matrix".into(), "admin_bulk_update_failed"),
            "role-assign" => fail("/admin/user-roles".into(), "admin_user_role_update_failed"),
            "roles-import" => Done::to("/admin/roles").fail(format!("{}{}", say("admin_import_failed_prefix"), say("admin_file_unreadable"))),
            "ip-add" | "ip-remove" => fail("/admin/bot-monitoring/ip-rules".into(), OOPS),
            "template-add" | "template-edit" | "template-delete" => page("/admin/notification-templates"),
            "support-contact" => page("/admin/password-resets?support=invalid"),
            "reset-cancel" => page("/admin/password-resets"),
            "key-toggle" | "key-revoke" => fail("/admin/api-keys".into(), OOPS),
            "key-add" => fail("/admin/api-keys".into(), "admin_api_key_create_failed"),
            "flag-toggle" => query("/admin/features", "toggle_failed"),
            "flag-add" => query("/admin/features", "create_failed"),
            "flag-delete" => query("/admin/features", "delete_failed"),
            "slide-add" => query("/admin/popups", "admin_create_failed"),
            "slide-delete" => query("/admin/popups", "admin_delete_failed"),
            n if n.starts_with("popup-") || n.starts_with("slide-") => query("/admin/popups", "admin_update_failed"),
            "notice-add" => query("/admin/announcements", &encode(&say("admin_create_failed"))),
            "notice-edit" => query("/admin/announcements", &encode(&say("admin_update_failed"))),
            "notice-toggle" => query("/admin/announcements", "toggle_failed"),
            "notice-expire" => query("/admin/announcements", "expire_failed"),
            "notice-delete" => query("/admin/announcements", "delete_failed"),
            "broadcast" => fail("/admin/notifications".into(), "admin_broadcast_failed"),
            "hold-policy" | "commission" => fail("/admin/settings".into(), "adms_save_error"),
            "promote" | "demote" => page("/admin/settings"),
            "method-add" => fail("/payment/admin/payment-methods".into(), "payment_method_create_failed"),
            "method-edit" => fail("/payment/admin/payment-methods".into(), "payment_method_update_failed"),
            "method-status" => fail("/payment/admin/payment-methods".into(), "common_status_change_failed"),
            "method-delete" => fail("/payment/admin/payment-methods".into(), "common_delete_failed"),
            "window-save" => fail("/payment/admin/withdrawal-window".into(), "common_save_failed"),
            "agent-add" | "agent-delete" => fail("/admin/agents".into(), X),
            n if n.starts_with("agent-") => {
                let view = if matches!(n, "agent-credit" | "agent-debit") { "balance" } else { "settings" };
                fail(if self.f.text("back") == Some("list") { "/admin/agents".into() } else { format!("/admin/agents/{id}?view={view}") }, X)
            }
            "event-add" => fail("/admin/tickets".into(), "admin_ticket_event_create_failed"),
            "event-seats" => fail("/admin/tickets".into(), "admin_ticket_category_add_failed"),
            "event-status" => fail("/admin/tickets".into(), "admin_ticket_status_change_failed"),
            "ticket-refund" => fail("/admin/tickets".into(), "admin_ticket_refund_failed"),
            _ => self.trouble_more(d),
        }
    }

    /// judge, shelf, till, words, tele, keep, houses, moves-এর কাজগুলোর
    fn trouble_more(&self, d: &Deed) -> Done {
        let (id, say) = (d.id, |k: &str| self.say.get(k));
        let fail = |to: &str, key: &str| Done::to(to).fail(say(key));
        let json500 = |v: Value| Done::coded(500, v);
        let error = |key: &str| json500(json!({ "success": false, "error": say(key) }));
        const GAMES: &str = "/admin/games";
        match d.name {
            "settings" => fail(if self.f.text("redirect_to") == Some("system-settings") { "/admin/system-settings" } else { "/admin/settings" }, "adms_save_error"),
            "reverse" => error("admin_server_error_retry"),
            "referral-approve" | "referral-reject" => fail("/admin/referrals?status=held", "admin_request_failed_db"),
            "bulk-ban" => error("admin_server_error_short"),
            "market-void" | "match-cancel" => {
                if self.html.unwrap_or(false) {
                    Done::to(self.from(if d.name == "market-void" { "/admin/markets" } else { "/admin/matches" })).fail("Server error".into())
                } else {
                    json500(json!({ "success": false, "message": "Server error" }))
                }
            }
            "bet-settle" => fail("/admin/bets", "admin_something_went_wrong_x"),
            "game-add" => fail(GAMES, "admin_game_add_failed"),
            "game-edit" => fail(GAMES, "admin_game_update_failed"),
            "game-toggle" => Done::to(self.from(GAMES)).fail(say("admin_status_change_failed_db")),
            "game-delete" => fail(GAMES, "admin_game_delete_failed"),
            "game-bulk" => fail(GAMES, "admin_bulk_toggle_failed"),
            "game-sort" => json500(json!({ "ok": false, "error": say("admin_sort_order_save_failed") })),
            "game-disable" => json500(json!({ "ok": false })),
            "chat-accept" | "chat-resolve" => json500(json!({ "error": say("common_server_error_short") })),
            "reveal" => Done { page: Some(("/admin/password-resets".into(), json!({ "actionError": "failed" }))), ..Done::default() },
            "template-preview" => error("admin_preview_failed"),
            "template-send" => error("admin_test_send_failed"),
            "dead-delete" => Done::json(json!({ "success": false, "error": say("admin_job_delete_failed") })),
            "telegram-link" => fail("/admin/telegram/my-link", "common_server_error_short"),
            "telegram-settings" => Done::to(format!("/admin/telegram?error={}", encode(&say("admin_settings_save_failed")))),
            "telegram-token" => Done::to(format!("/admin/telegram?error={}", encode(&say("admin_token_save_failed")))),
            n if n.starts_with("sms-") => fail("/payment/admin/sms-deposit", "payment_generic_error"),
            "word-add" => fail("/admin/localization", "admin_key_create_failed"),
            "word-edit" => fail("/admin/localization", "admin_key_update_failed"),
            "word-delete" => fail("/admin/localization", "admin_key_delete_failed"),
            "words-refresh" => fail("/admin/localization", "admin_cache_refresh_failed"),
            "words-bn" | "words-en" => fail("/admin/localization", "admin_import_failed"),
            "keep-cron" => fail("/admin/cron-jobs", "admin_job_toggle_failed"),
            "keep-run" => fail("/admin/cron-jobs", "admin_job_run_failed"),
            "keep-suspend" | "keep-resume" => fail("/admin/integrations", "common_server_error_short"),
            "keep-reseal" => fail("/admin/security-status", "common_server_error_short"),
            "keep-scan" => fail("/admin/duplicate-accounts", "admin_scan_failed"),
            "vault-create" => Done::to("/admin/backups?error=1"),
            "vault-upload" => fail("/admin/backups", "abk_upload_failed"),
            "vault-download" => Done { plain: Some(say("admin_download_failed")), code: 500, ..Done::default() },
            "vault-restore" => Done::to("/admin/backups?error=restore_failed"),
            "vault-delete" => Done::to("/admin/backups?error=delete_failed"),
            "house-setup" => Done::to("/admin/games/providers/setup").fail("Could not save provider settings".into()),
            "house-sync" => fail("/admin/games/providers", "admin_casino_sync_failed"),
            "house-popular" => Done::to("/admin/games/providers").fail("Popular games check failed: failed (ERROR) — see server log".into()),
            "house-test" => error("admin_test_run_failed"),
            "house-notice" => error("admin_test_notification_failed"),
            "moves-game" => json500(json!({ "success": false, "code": "SERVER_ERROR", "error": "Something went wrong. Please try again." })),
            "moves-live" | "moves-debt" => json500(json!({ "success": false, "code": "INTERNAL", "error": "Live casino is temporarily unavailable. Please try again shortly." })),
            n => {
                eprintln!("[desk] {n} #{id}: ভুলের উত্তর লেখা নেই");
                error("common_something_went_wrong")
            }
        }
    }

    async fn vip(&self) -> Option<Done> {
        let f = self.f;
        let level = money::parse_number(&json!({ "raw": f.text("level")?, "min": 0, "max": 10_000, "decimals": 0 })).as_f64()? as i32;
        let (name, events) = (f.clean("name", 40)?, f.clean("exclusive_events", 500)?);
        let icon = sanitize(some(f.text("icon")?).unwrap_or("👑"), 10)?;
        let shown = if name.is_empty() { format!("Level {level}") } else { name.clone() };
        let fields = [("min_turnover", 1_000_000_000_000, 2), ("upgrade_bonus", 10_000_000, 0), ("daily_bonus", 10_000_000, 2), ("weekly_bonus", 10_000_000, 0), ("monthly_bonus", 10_000_000, 2), ("cashback_percent", 100, 2), ("withdrawal_limit", 100_000_000_000, 2), ("deposit_bonus_percent", 100, 2), ("birthday_bonus", 10_000_000, 2)];
        let mut nums = Vec::new();
        let mut details = json!({ "level": f.text("level")?, "name": name, "priority_support": on(f.text("priority_support")?), "exclusive_events": events, "icon": icon, "is_active": on(f.text("is_active")?) });
        for (k, max, decimals) in fields {
            nums.push(self.number(k, max, decimals)?);
            if f.has(k) {
                details[k] = f.text(k)?.into();
            }
        }
        let (help, live) = (on(f.text("priority_support")?), on(f.text("is_active")?));
        let icon = if icon.is_empty() { "👑".to_string() } else { icon };
        let args: Vec<&(dyn ToSql + Sync)> = vec![&shown, &nums[0], &nums[1], &nums[2], &nums[3], &nums[4], &nums[5], &nums[6], &nums[7], &nums[8], &help, &events, &icon, &live, &level];
        let n = self
            .run(
                "UPDATE vip_levels SET name=$1, min_turnover=$2::float8::numeric, upgrade_bonus=$3::float8::numeric, daily_bonus=$4::float8::numeric, weekly_bonus=$5::float8::numeric, monthly_bonus=$6::float8::numeric, cashback_percent=$7::float8::numeric, withdrawal_limit=$8::float8::numeric,
                   deposit_bonus_percent=$9::float8::numeric, birthday_bonus=$10::float8::numeric, priority_support=$11, exclusive_events=$12, icon=$13, is_active=$14, updated_at=NOW() WHERE level = $15",
                &args,
            )
            .await?;
        let made = n == 0;
        if made {
            self.run(
                "INSERT INTO vip_levels (name, min_turnover, upgrade_bonus, daily_bonus, weekly_bonus, monthly_bonus, cashback_percent, withdrawal_limit, deposit_bonus_percent, birthday_bonus, priority_support, exclusive_events, icon, is_active, level)
                 VALUES ($1,$2::float8::numeric,$3::float8::numeric,$4::float8::numeric,$5::float8::numeric,$6::float8::numeric,$7::float8::numeric,$8::float8::numeric,$9::float8::numeric,$10::float8::numeric,$11,$12,$13,$14,$15)",
                &args,
            )
            .await?;
        }
        let action = if made { "VIP_LEVEL_CREATE" } else { "VIP_LEVEL_UPDATE" };
        Some(
            Done::to("/admin/vip")
                .say(self.say.get("admin_vip_level_saved").replacen("{value}", &level.to_string(), 1))
                .log(action, format!("VIP লেভেল {level} ({}) {} করা হয়েছে", details["name"].as_str()?, if made { "তৈরি" } else { "আপডেট" }))
                .job(self.audit(action, "settings", "medium", details)),
        )
    }

    async fn roles(&self, d: &Deed) -> Option<Done> {
        let (f, id) = (self.f, d.id);
        let say = |k: &str, v: &str| self.say.get(k).replacen("{value}", v, 1);
        let ticked = |all: bool| PERMISSIONS.iter().map(|(k, _, _)| Some((k.to_string(), Value::from(all || f.text(&format!("perm_{k}"))? == "on")))).collect::<Option<Map<_, _>>>();
        Some(match d.name {
            "role-add" => {
                let asked = ticked(false)?;
                self.within(&asked, "নতুন role", "/admin/roles")?;
                let about = f.clean("description", 2000)?;
                let r = self.add_role(f.text("name")?, some(&about), &asked).await?;
                let (name, key) = (r["name"].as_str()?, r["key"].as_str()?);
                Done::to("/admin/roles").say(say("admin_role_created", name)).log("ROLE_CREATED", format!("নতুন Role: {name} ({key})")).job(json!(["role", key]))
            }
            "role-edit" => {
                let Some(old) = self.role(&id.to_string()).await else { return self.deny("/admin/roles", "admin_role_not_found") };
                let key = old["key"].as_str()?;
                let asked = ticked(key == "super_admin")?;
                self.within(&asked, &format!("Role #{id}"), "/admin/roles")?;
                let given = if old["is_system"] == true { old["name"].as_str()? } else { some(f.text("name")?).or(old["name"].as_str())? };
                let kept: Map<String, Value> = asked.into_iter().filter(|(k, _)| key == "super_admin" || !SUPER_ONLY.contains(&k.as_str())).collect();
                self.run("UPDATE roles SET name=$2, description=$3, permissions=$4, updated_at=NOW() WHERE id=$1", &[&(int(&old["id"])? as i32), &given, &f.clean("description", 2000)?, &Value::from(kept)]).await?;
                Done::to("/admin/roles").say(say("admin_role_updated", given)).log("PERMISSION_CHANGED", format!("Role \"{given}\"-এর permission আপডেট করা হয়েছে")).job(json!(["role", key]))
            }
            "role-bulk" => {
                let (ids, key, value) = (f.list("role_ids")?, f.text("perm_key")?, f.text("perm_value")? == "true");
                (!ids.is_empty() && PERMISSIONS.iter().any(|(k, _, _)| *k == key)).then_some(()).or_else(|| self.deny("/admin/roles/matrix", "admin_select_role_and_permission"))?;
                self.within(&Map::from_iter([(key.to_string(), Value::from(value))]), "বাল্ক আপডেট", "/admin/roles/matrix")?;
                let mut out = Done::to("/admin/roles/matrix");
                let mut names = Vec::new();
                for i in ids {
                    let r = self.row("SELECT * FROM roles WHERE id::text = $1 OR key = $1", &[&i]).await?;
                    if r.is_null() || r["key"] == "super_admin" || SUPER_ONLY.contains(&key) {
                        continue;
                    }
                    self.run("UPDATE roles SET permissions = (COALESCE(permissions::jsonb, '{}'::jsonb) || jsonb_build_object($2::text, $3::bool)), updated_at=NOW() WHERE id=$1", &[&(int(&r["id"])? as i32), &key, &value]).await?;
                    out = out.job(json!(["role", r["key"]]));
                    names.push(r["name"].as_str()?.to_string());
                }
                out.say(say("admin_roles_updated_count", &names.len().to_string())).log("PERMISSION_CHANGED", format!("বাল্ক আপডেট — \"{key}\" = {value} এই Role-গুলোতে: {}", names.join(", ")))
            }
            "role-clone" => {
                let Some(old) = self.role(&id.to_string()).await else { return self.tell("/admin/roles", "Role পাওয়া যায়নি।") };
                let none = Map::new();
                let asked = old["permissions"].as_object().unwrap_or(&none);
                self.within(asked, &format!("Role \"{}\" ক্লোন", old["name"].as_str().unwrap_or("")), "/admin/roles")?;
                let name = some(f.text("name")?).map_or_else(|| format!("{} (Copy)", old["name"].as_str().unwrap_or("")), String::from);
                let r = self.add_role(&name, old["description"].as_str().and_then(some), asked).await?;
                let name = r["name"].as_str()?;
                Done::to(format!("/admin/roles/{}/edit", int(&r["id"])?)).say(say("admin_role_cloned", name)).log("ROLE_CLONED", format!("\"{id}\" থেকে ক্লোন করে নতুন Role: {name}")).job(json!(["role", r["key"]]))
            }
            "role-delete" => {
                let old = self.row("SELECT is_system, (SELECT COUNT(*)::int FROM users WHERE role_key = roles.key) AS n FROM roles WHERE id = $1 FOR UPDATE", &[&id]).await?;
                if old.is_null() {
                    return self.tell("/admin/roles", "Role পাওয়া যায়নি।");
                }
                if old["is_system"] == true {
                    return self.tell("/admin/roles", "সিস্টেম Role (Super Admin/Admin/Moderator/Support/Finance) ডিলিট করা যাবে না।");
                }
                if int(&old["n"])? > 0 {
                    return self.tell("/admin/roles", format!("এই Role-এ {} জন ইউজার আছে — আগে তাদের অন্য Role-এ সরান।", old["n"]));
                }
                let r = self.row("DELETE FROM roles r WHERE r.id = $1 AND NOT r.is_system AND NOT EXISTS (SELECT 1 FROM users WHERE role_key = r.key) RETURNING key, name", &[&id]).await?;
                r.is_object().then_some(())?;
                Done::to("/admin/roles").say(self.say.get("admin_role_deleted")).log("ROLE_DELETED", format!("Role ডিলিট করা হয়েছে: {}", r["name"].as_str()?)).job(json!(["role", r["key"]]))
            }
            _ => {
                const PAGE: &str = "/admin/user-roles";
                let u = self.row("SELECT u.username, u.role, u.role_key FROM users u WHERE u.id = $1 FOR UPDATE", &[&id]).await?;
                (u["role"] == "admin").then_some(()).or_else(|| self.deny(PAGE, "admin_user_not_found_dot"))?;
                let above = || self.deny::<()>(PAGE, "admin_only_super_admin_can_grant");
                if self.owner().await? == Some(id) {
                    return self.deny(PAGE, "admin_owner_protected");
                }
                let Some(key) = some(f.text("role_key")?) else {
                    if !self.who.boss {
                        above()?;
                    }
                    return self.deny(PAGE, "admin_role_required");
                };
                let Some(r) = self.role(key).await else {
                    if !self.who.boss {
                        above()?;
                    }
                    return self.tell(PAGE, "Role পাওয়া যায়নি।");
                };
                if !self.who.boss {
                    // super_admin-এর ভূমিকা সে ছাড়া কেউ দেয় না বা নেয় না
                    (key != "super_admin" && r["key"] != "super_admin" && u["role_key"] != "super_admin").then_some(()).or_else(above)?;
                    r["permissions"].as_object().is_none_or(|p| p.iter().all(|(k, v)| *v != true || self.who.permissions[k] == true)).then_some(()).or_else(above)?;
                }
                if (r["key"] == "super_admin" || u["role_key"] == "super_admin") && self.only_owner().await? {
                    return self.deny(PAGE, "admin_owner_only");
                }
                self.run("UPDATE users SET role_key = $2 WHERE id = $1", &[&id, &key]).await?;
                let name = u["username"].as_str()?;
                Done::to("/admin/user-roles")
                    .say(self.say.get("admin_user_role_updated"))
                    .log("ROLE_CHANGED", format!("\"{name}\"-কে Role দেওয়া হয়েছে: {key}"))
                    .job(json!(["role", u["role_key"]]))
                    .job(json!(["role", key]))
                    .job(json!(["socket", id]))
                    .job(json!(["alert", { "icon": "👑", "title": "অ্যাডমিনের ভূমিকা বদলেছে", "fields": [["ইউজার", name], ["ভূমিকা", key]] }]))
            }
        })
    }
}

/// services/cricketMarketTemplate.js parseOdd: ১-এর বেশি, ১০০০ পর্যন্ত, দুই ঘর
fn odd(raw: &str) -> Option<Value> {
    let raw = js::trim(raw);
    (!raw.is_empty() && raw.len() <= 12 && raw.bytes().all(|b| b.is_ascii_digit() || b == b'.')).then_some(())?;
    let n = js::number(raw);
    (n.is_finite() && n > 1.0 && n <= 1000.0).then(|| js::num(round(n * 100.0) / 100.0))
}
/// services/passwordResetCodes.js normalizeTelegramUrl
fn telegram(v: &str) -> Option<String> {
    let good = |s: &str, plus: bool| (3..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || (plus && b == b'+'));
    if let Some(n) = v.strip_prefix('@') {
        return good(n, false).then(|| format!("https://t.me/{n}"));
    }
    let n = tail(v, &["t.me/", "telegram.me/"], &[""])?;
    good(n, true).then(|| format!("https://t.me/{n}"))
}
fn messenger(v: &str) -> Option<String> {
    let good = |s: &str| (3..=80).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b));
    let n = tail(v, &["m.me/", "messenger.com/t/", "facebook.com/", "m.facebook.com/", "web.facebook.com/"], &["", "www."]).filter(|n| good(n)).or(Some(v).filter(|v| good(v)))?;
    Some(format!("https://m.me/{n}"))
}
/// "https://<www><জায়গা>/<নাম>/" → নাম
fn tail<'a>(v: &'a str, places: &[&str], fronts: &[&str]) -> Option<&'a str> {
    let low = v.to_ascii_lowercase();
    let skip = ["https://", "http://", ""].into_iter().find(|p| low.starts_with(p))?.len();
    for front in fronts.iter().rev() {
        for place in places {
            if low[skip..].strip_prefix(front).is_some_and(|r| r.starts_with(place)) {
                let n = &v[skip + front.len() + place.len()..];
                return Some(n.strip_suffix('/').unwrap_or(n));
            }
        }
    }
    None
}
/// toIntlPhone
fn abroad(v: &str) -> Option<String> {
    let d: String = v.chars().filter(char::is_ascii_digit).collect();
    let mobile = |s: &str| s.len() == 10 && s.starts_with('1') && matches!(s.as_bytes()[1], b'3'..=b'9');
    let d = if d.strip_prefix('0').is_some_and(mobile) {
        format!("88{d}")
    } else if mobile(&d) {
        format!("880{d}")
    } else {
        d.strip_prefix("00").unwrap_or(&d).to_string()
    };
    (8..=15).contains(&d.len()).then_some(d)
}

impl Reads {
    pub async fn desk(&self, d: Deed, req: &Parts, body: &[u8], ip: IpAddr) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let origin = self.same_origin(h)?;
        let f = Fields::read(text("content-type")?, body)?;
        // ফাইল-ফর্মের জায়গায় Node ঠিকানাটা JSON-এ দেয়
        let xhr = matches!(d.name, "roles-import" | "vault-upload") && text("x-requested-with")?.eq_ignore_ascii_case("xmlhttprequest");
        (f.1.is_none() || matches!(d.name, "roles-import" | "vault-upload")).then_some(())?;
        let mut db = self.db.get().await?;
        let admin = self.sessions.load_admin(h, &db).await?;
        let user: &User = admin.session.user.as_ref()?;
        let who = self.viewer(user.id, &db).await?;
        let given = some(f.text("_csrf")?).unwrap_or(text("x-csrf-token")?);
        let allowed = if d.permission == "super_admin" { who.boss } else { d.permission.is_empty() || who.can(d.permission) || (d.name == "settings" && who.can("bonus_manage")) };
        (allowed && self.sessions.csrf_ok(&admin.session, given) && (admin.confirmed || !d.recent)).then_some(())?;
        let encoding = accepted(h)?;
        let say = self.texts.get(is_english(Some(&admin.session), h))?;
        let mut general = (&USER, self.general.hit(Who::User(user.id), &USER)?);
        if req.uri.path().contains("/api/") {
            general = (&crate::limits::API, self.api.hit(Who::User(user.id), &crate::limits::API)?);
        }
        // সীমাগুলো আগের ক্রমে; হেডারে শেষেরটা
        let place = crate::accounts::ip_key(ip)?.replacen("ip:", "", 1);
        let mut limits: Vec<(String, &'static Limit)> = Vec::new();
        if !d.side {
            limits.push((format!("rl:adminaction:{place}"), &ADMIN));
        }
        if d.twice {
            limits.push((format!("rl:adminaction:{place}"), &ADMIN));
        }
        if d.money || matches!(d.name, "coins-add" | "coins-remove" | "freebet") {
            limits.push((format!("rl:adminfinancial:{place}"), &MONEY));
        }
        if matches!(d.name, "house-test" | "house-notice") {
            limits.push((format!("rl:tgtest:{place}"), &TESTS));
        }
        if d.saves {
            limits.push((format!("rl:tgsave:{place}"), &MONEY));
        }
        // অঙ্ক ভুল হলে কোড দেখার আগেই ফেরত (middleware/validate.js requireAmount)
        let amount = match f.raw("amount") {
            Value::Null => f64::NAN,
            v => js::number(&js::string(v)),
        };
        let bad = matches!(d.name, "coins-add" | "coins-remove" | "freebet") && (amount.fract() != 0.0 || !(1.0..=if d.name == "freebet" { 1_000_000.0 } else { 10_000_000.0 }).contains(&amount));
        if !d.code.is_empty() && !bad {
            limits.push((format!("rl:admin2fastepup:u:{}", user.id), &STEP));
        }
        let mut tallies = Vec::new();
        let mut quota = general;
        let mut over = false;
        for (key, limit) in limits {
            let second = key.starts_with("rl:admin2fastepup:");
            let t = Tally::add(&db, vec![key]).await;
            let Some(used) = t.as_ref().and_then(|t| t.hits.first().copied()) else {
                over = true;
                break;
            };
            // মালিকের শুধু 2FA-র ভুল চেষ্টা গোনা হয়
            over |= used.0 > limit.max as i32 && (!who.top || second);
            quota = (limit, ((limit.max as i32 - used.0).max(0) as u32, used.1));
            tallies.extend(t);
        }
        let name = user.raw["username"].as_str().unwrap_or("");
        let id = request_id()?;
        let proto = text("x-forwarded-proto")?.split(',').next().map(str::trim).filter(|p| !p.is_empty()).unwrap_or("http");
        let host = text("host")?;
        let caller = json!({ "kind": "edited", "what": "admin", "request": id.to_str().ok(), "admin": { "id": user.id, "username": name }, "ip": ip.to_string(), "agent": text("user-agent").unwrap_or("") });
        let (no, early, acted) = (std::sync::OnceLock::new(), std::sync::atomic::AtomicBool::new(false), std::sync::atomic::AtomicBool::new(false));
        let done = async {
            (!over).then_some(())?;
            if bad {
                no.set(Done::to(crate::turned::came_from(text("referer")?, host, "/admin")).fail(say.get("validate_invalid_amount"))).ok();
                early.store(true, std::sync::atomic::Ordering::Relaxed);
                return Some((Done::default(), true));
            }
            let tx = db.transaction().await.noted()?;
            let mut factor = "";
            if !d.code.is_empty() {
                // কোডের ঘর কাজে যায় না; ভুল হলে গোনা, অডিট ও বার্তা turned.rs-এ
                factor = crate::totp::second(&tx, user.id, f.text("twofa_code")?).await?;
                tx.execute("UPDATE users SET admin_2fa_verified_at = NOW() WHERE id = $1", &[&user.id]).await.noted()?;
            }
            if !d.code.is_empty() {
                // কাজ না হলেও খরচ হওয়া কোড আর চলে না
                tx.batch_execute("SAVEPOINT deed").await.noted()?;
            }
            let referer = text("referer")?;
            let desk = Desk { no: &no, factor, came: (referer, host), tx: &tx, me: user.id, name, who: &who, f: &f, say: &say, back: Some(crate::turned::came_from(referer, host, "/admin")), html: prefers_html(text("accept")?), site: self.base_url(proto, host), tz: &self.business_tz, ip: ip.to_string(), accounts: &self.accounts, languages: &self.texts, caller: Some(caller.clone()), jobs: Some(&self.jobs) };
            if let Some(done) = desk.go(&d).await {
                acted.store(true, std::sync::atomic::Ordering::Relaxed);
                return Some((done, tx.commit().await.noted().is_some()));
            }
            let usual = desk.trouble(&d);
            if d.code.is_empty() {
                tx.rollback().await.noted();
            } else {
                tx.batch_execute("ROLLBACK TO SAVEPOINT deed").await.noted()?;
                tx.commit().await.noted()?;
            }
            Some((usual, true)).filter(|_| no.get().is_none()).or_else(|| Some((Done::default(), true)))
        }
        .await
        .map(|(d, saved)| (no.into_inner().unwrap_or(d), saved));
        let Some((done, saved)) = done else {
            for t in &tallies {
                t.undo(&db).await;
            }
            return None;
        };
        if !saved {
            // COMMIT-এর ফল জানা নেই: আবার করলে দুবার হতে পারে
            return Some(broken());
        }
        let done = match done.later {
            Some(act) => {
                // যে চাইল সে চলে গেলেও শেষ হয়
                let (tz, jobs, me, who, say, here, from) = (self.business_tz.clone(), self.jobs.clone(), user.id, name.to_string(), say.clone(), tokio::runtime::Handle::current(), ip.to_string());
                let work = async move {
                    match act {
                        Later::Vault(a) => crate::vault::act(&jobs, a, me, &who, &say).await,
                        Later::Sms(device, sim, method, factor) => crate::till::attach(&jobs, &tz, (device, &sim, method), me, factor, &say).await,
                        Later::House(a) => crate::houses::act(&jobs, a, me, &who, &from, &say).await,
                    }
                };
                match tokio::task::spawn_blocking(move || here.block_on(work)).await {
                    Ok(d) => d,
                    Err(_) => return Some(broken()),
                }
            }
            None => done,
        };
        // ফোনের ব্রাউজার ডাউনলোডের সময় একই URL আবার GET করে; 2FA-র পর ২ মিনিটের অনুমতি রেখে GET থেকে ফাইল
        let grant = d.name == "vault-download" && done.file.is_some();
        let done = if grant { Done { to: format!("/admin/backups/{}/download", d.id), log: done.log, ..Done::default() } } else { done };
        let mut step = if d.code.is_empty() || early.into_inner() {
            Value::Null
        } else {
            // ঠিক কোড সীমায় গোনা হয় না
            if let Some(t) = tallies.last() {
                t.undo(&db).await;
            }
            json!({ "adminStepUp": { "id": user.id, "at": crate::session::now_ms() as i64 } })
        };
        if grant {
            if step.is_null() { step = json!({}); }
            step["backupGrant"] = json!({ "id": d.id.to_string(), "until": crate::session::now_ms() + 120_000.0 });
        }
        // যে কাজ নিজে কিছু লেখে না সেটাও খাতায় থাকে: কে, কখন, কোথা থেকে, কোন কাজ
        let mut done = done;
        if acted.into_inner() && done.log.is_empty() && !done.jobs.iter().any(|j| j[0] == "audit") && done.flash.as_ref().is_none_or(|(k, _)| *k != "error") && done.code < 400 {
            done = done.log("ADMIN_ACTION", format!("{} ({})", d.name, req.uri.path().chars().take(200).collect::<String>()));
        }
        for l in &done.log {
            let own = l.system.is_none();
            crate::panel::log(&db, own.then_some(user.id), l.system.as_deref().unwrap_or(name), l.action, &l.details, (own && !l.far).then(|| ip.to_string()).as_deref(), l.only).await;
        }
        if done.log.iter().any(|l| l.action == "PERMISSION_ESCALATION_BLOCKED") {
            crate::sentinel::denied(&self.jobs, user.id, name, ip);
        }
        if d.name.starts_with("ip-") {
            crate::shield::reload();
        }
        if done.jobs.iter().any(|j| j[0] == "hosts") {
            crate::pages::NEW_HOST.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        if !done.jobs.is_empty() {
            let mut what = caller;
            what["jobs"] = done.jobs.clone().into();
            // Node-এর ক্যাশ মোছার আগে উত্তর গেলে পরের পাতায় পুরনোটা দেখাতে পারে
            if crate::back::account(what.clone()).await.is_none() {
                crate::back::told(what);
            }
        }
        let flash = done.flash.as_ref().map(|(k, m)| (*k, m.as_str()));
        self.sessions.remember_admin_and(&admin, flash, &step, &db).await;
        if let Some((path, more)) = done.page {
            // COMMIT হয়ে গেছে: পাতা না বানানো গেলে আবার চেষ্টা নয়
            let address = ip.to_string();
            let none = Default::default();
            let ask = crate::pages::Asked { db: &db, user: Some(user), say: &say, tz: &self.business_tz, query: &none, sid: Some(admin.session.sid()), base_url: None, max_age_ms: self.max_age_ms, english: is_english(Some(&admin.session), h), in_app: false, referrer: "", captcha: Value::Null, lobby: &self.lobby, languages: &self.texts, path: &path, from: (&address, ""), away: Default::default() };
            let page = async {
                let spot = crate::admin::find(&path).or_else(|| crate::watch::find(&path)).or_else(|| crate::panel::find(&path))?;
                let (view, mut own) = match spot.load(&ask, &who, None).await? {
                    crate::admin::Out::Page(view, own) | crate::admin::Out::Part(view, own) => (view, own),
                    _ => return None,
                };
                // একবারই দেখানোর মান
                let secret = ["revealed", "newKey", "pairCode"].iter().any(|k| !more[*k].is_null());
                own.as_object_mut()?.extend(more.as_object()?.clone());
                let (html, csp) = self.admin_html(view, &own, &admin, &who, req.uri.path(), &none, ask.english, &say, (proto, host), &db).await?;
                let reply = Reply { origin, id: Some(id), content_type: "text/html; charset=utf-8", cache: secret.then_some("no-store"), csp: Some(csp), ..Reply::json(html.into()) };
                self.reply(h, reply, encoding, Some(&admin.session), quota)
            };
            return Some(page.await.unwrap_or_else(broken));
        }
        let mut done = done;
        if let Some(line) = done.plain {
            let reply = Reply { origin, id: Some(id), status: StatusCode::from_u16(done.code).unwrap_or(StatusCode::OK), content_type: if done.bare { "text/plain; charset=utf-8" } else { "text/html; charset=utf-8" }, ..Reply::json(line.into()) };
            return Some(self.reply(h, reply, encoding, Some(&admin.session), quota).unwrap_or_else(broken));
        }
        if let Some((file, path, size)) = done.file {
            let Ok(open) = tokio::fs::File::open(path).await else { return Some(broken()) };
            let reply = Reply { origin, id: Some(id), content_type: "application/octet-stream", cache: Some("no-store, private"), download: Some(format!("attachment; filename=\"{file}\"")), ..Reply::json("".into()) };
            // পড়তে পড়তে পাঠানো: বড় ফাইল মেমোরিতে ওঠে না
            let sent = self.reply(h, reply, None, Some(&admin.session), quota).map(|mut r| {
                r.headers_mut().remove(header::ETAG);
                r.headers_mut().insert(header::CONTENT_LENGTH, size.into());
                r.map(|_| crate::file_body(open, size))
            });
            return Some(sent.unwrap_or_else(broken));
        }
        if xhr {
            done.json = json!({ "redirect": std::mem::take(&mut done.to) });
        }
        let reply = if done.to.is_empty() { Reply { origin, id: Some(id), status: StatusCode::from_u16(done.code).unwrap_or(StatusCode::OK), ..Reply::json(done.json.to_string().into()) } } else { Reply { origin, id: Some(id), ..Reply::found(done.to, h.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or("")) } };
        Some(self.reply(h, reply, encoding, Some(&admin.session), quota).unwrap_or_else(broken))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // নিজে লেখে: entry.rs (লগইন, 2FA), leaf.rs, settle.rs ও approve.rs (after.rs দিয়ে); বন্ধ আপলোড আর feed-update-এ (যন্ত্রের চাবি) অ্যাডমিনের কাজ নেই
    const ELSEWHERE: &[&str] = &["/admin/2fa/backup-codes/acknowledge", "/admin/2fa/confirm", "/admin/2fa/disable", "/admin/2fa/mandatory-setup/verify", "/admin/2fa/setup/verify", "/admin/cache/clear", "/admin/games/:id/thumbnail", "/admin/games/thumbnails/bulk", "/admin/login", "/admin/login/2fa", "/admin/logout", "/admin/markets/:marketId/settle", "/admin/popups/upload", "/admin/queues/dead-letter/:id/retry", "/admin/queues/fraud-scan/:userId", "/admin/sentry-status/test-error", "/api/admin/db-gaming/transfers/:id/check", "/api/admin/feed-update", "/api/admin/scorpio/sync", "/api/live-casino/admin/sync-now", "/api/live-casino/admin/transfers/:id/recheck", "/api/live-casino/admin/users/:userId/bet-limit", "/api/live-casino/admin/users/:userId/bet-status", "/api/live-casino/admin/users/:userId/kick", "/payment/admin/approve/:id", "/payment/admin/payments/bulk-approve", "/payment/admin/payments/bulk-reject", "/payment/admin/reject/:id"];

    #[test]
    fn addresses() {
        assert_eq!(find("/admin/roles/7").map(|d| (d.name, d.id, d.recent)), Some(("role-edit", 7, true)));
        assert_eq!(find("/admin/bot-monitoring/ip-rules/2001%3Adb8%3A%3A1/remove").map(|d| d.key), Some("2001:db8::1".into()));
        for p in ["/admin/roles/7x", "/admin/news/0/delete", "/admin/users/5/delete", "/roles", "/admin/popups/slides/create/x"] {
            assert_eq!(find(p), None, "{p}");
        }
    }
    /// অ্যাডমিনের প্রতিটা POST হয় এই ফাইলের পথ দিয়ে যায় (যেখানে খাতায় লেখা বাধ্যতামূলক), নয় নিচের তালিকায় থাকে
    #[test]
    fn every_admin_action_is_written_down() {
        let table: Value = serde_json::from_str(include_str!("../assets/routes.json")).unwrap();
        let mut others = Vec::new();
        for e in table["then"].as_array().unwrap().iter().filter(|e| e["m"] == "post") {
            for p in e["p"].as_array().unwrap().iter().filter_map(Value::as_str) {
                if !["/admin/", "/payment/admin/", "/chat/admin/", "/api/admin/", "/api/live-casino/admin/"].iter().any(|b| p.starts_with(b)) {
                    continue;
                }
                let real: Vec<&str> = p.split('/').map(|s| if s == ":lang" { "bn" } else if s == ":ip" { "10.0.0.1" } else if s == ":key" || s == ":name" { "x" } else if s.starts_with(':') { "7" } else { s }).collect();
                let q = real.join("/");
                let q = q.as_str();
                let here = find(q).or_else(|| crate::cash::find(q)).or_else(|| crate::judge::find(q)).or_else(|| crate::shelf::find(q)).or_else(|| crate::till::find(q)).or_else(|| crate::words::find(q)).or_else(|| crate::tele::find(q)).or_else(|| crate::keep::find(q)).or_else(|| crate::houses::find(q)).or_else(|| crate::moves::find(q));
                if here.is_none() {
                    others.push(p);
                }
            }
        }
        others.sort_unstable();
        assert_eq!(others, ELSEWHERE);
    }
    #[test]
    fn own_features() {
        let keys: Vec<&str> = crate::features::FEATURES.iter().map(|f| f.key).collect();
        assert_eq!(keys, OWN_FEATURES);
    }
    #[test]
    fn cleaning() {
        assert_eq!(sanitize("  <b>ক</b> JavaScript:x <", 50).unwrap(), "ক x <");
        assert_eq!((cut("কখগ", 2).unwrap(), cut("a😀", 2), cut("a😀", 3).unwrap()), ("কখ".into(), None, "a😀".into()));
        assert_eq!(variables("{{ a }} {{b}}", "{{a}} {{ c d }} {{{e}}} {{f }}"), ["a", "b", "e", "f"]);
    }
    #[test]
    fn contacts() {
        assert_eq!(telegram("HTTPS://T.me/bet_420/").unwrap(), "https://t.me/bet_420");
        assert_eq!((telegram("@ab"), telegram("evil.test/x"), telegram("@bet420").unwrap()), (None, None, "https://t.me/bet420".into()));
        assert_eq!(messenger("https://www.facebook.com/bet.420/").unwrap(), "https://m.me/bet.420");
        assert_eq!((messenger("bet-420").unwrap(), messenger("https://evil.test/x")), ("https://m.me/bet-420".into(), None));
        assert_eq!((abroad("01711-111111").unwrap(), abroad("1711111111").unwrap(), abroad("0044 7911 123456").unwrap(), abroad("12")), ("8801711111111".into(), "8801711111111".into(), "447911123456".into(), None));
    }
    #[test]
    fn forms() {
        let f = Fields::read("application/x-www-form-urlencoded", b"a=1&b=x+y&b=z&c=").unwrap();
        assert_eq!((f.text("a"), f.text("b"), f.text("zz"), f.list("b").unwrap().len()), (Some("1"), Some(""), Some(""), 2));
        // ভেতরের ঘর ও বিপজ্জনক নাম বাদ; শূন্য-অক্ষর বাদ; মান ছাড়া নাম ফাঁকা
        assert_eq!(Fields::read("application/x-www-form-urlencoded", b"a[b]=1&__proto__=1&c=%00x&d&e[]=5").unwrap().whole(), json!({ "c": "x", "d": "", "e": "5" }));
        assert_eq!((odd("1.555"), odd("1"), odd("1e2"), odd("1001")), (Some(json!(1.56)), None, None, None));
    }
}
