//! অ্যাডমিন প্যানেলের লেখার কাজ (routes/admin.js-এর POST): কনটেন্ট, রোল, ফ্ল্যাগ, পপ-আপ, ঘোষণা, বাজার চালু-বন্ধ ইত্যাদি।
//!
//! শুধু সফলটা Rust মেটায়; ভুল মান, অনুমতি নেই, 2FA লাগে বা অস্বাভাবিক কিছু হলে None: কিছুই বদলায় না, একই অনুরোধ Node-এ যায় আর বার্তা সে-ই দেয়।
//! Node-এর নিজের ক্যাশ, সকেট, অডিট ও Telegram-এর কাজ jobs দিয়ে যায় (middleware/gatewayBans.js CHORES.admin)।
use hyper::http::request::Parts;
use hyper::{header, Response, StatusCode};
use livo_core::{js, money};
use serde_json::{json, Map, Value};
use std::net::IpAddr;
use std::sync::Arc;
use tokio_postgres::types::ToSql;
use tokio_postgres::Transaction;

use crate::accounts::{unescape, Tally};
use crate::admin::{int, Viewer, PERMISSIONS};
use crate::db::Noted;
use crate::limits::{Limit, Who, ADMIN, USER};
use crate::pages::host_of;
use crate::panel::{normal_popup, SUPER_ONLY};
use crate::pg::{first, rows};
use crate::proxy::Node;
use crate::assets::accepted;
use crate::reads::{broken, request_id, Reads, Reply};
use crate::session::{is_english, User};
use crate::settle::back;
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

pub fn find(path: &str) -> Option<Deed> {
    let p = path.strip_prefix("/admin/")?;
    let deed = |name, permission| Some(Deed { name, permission, ..Deed::default() });
    let step = |d: Option<Deed>| d.map(|d| Deed { recent: true, ..d });
    let twice = |d: Option<Deed>| d.map(|d| Deed { twice: true, ..d });
    let parts: Vec<&str> = p.split('/').collect();
    let id = |s: &str| s.parse::<i32>().ok().filter(|n| *n > 0 && n.to_string() == s);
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
            ip.parse::<IpAddr>().ok()?;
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
pub struct Fields(Map<String, Value>, Option<(String, Vec<u8>)>);
impl Fields {
    pub fn read(kind: &str, body: &[u8]) -> Option<Fields> {
        let mut out: Map<String, Value> = Map::new();
        let mut file = None;
        match kind.split(';').next()?.trim() {
            "application/x-www-form-urlencoded" => {
                for pair in std::str::from_utf8(body).ok()?.split('&').filter(|p| !p.is_empty()) {
                    let (k, v) = pair.split_once('=')?;
                    let (k, v) = (unescape(k)?, unescape(v)?);
                    (plain_name(&k) && !v.contains('\0')).then_some(())?;
                    match out.get_mut(&k) {
                        None => {
                            out.insert(k, v.into());
                        }
                        Some(Value::Array(a)) => a.push(v.into()),
                        Some(one) => *one = json!([one.take(), v]),
                    }
                }
                // qs-এ তালিকা ২০টার বেশি হলে অন্য রূপ নেয়
                out.values().all(|v| v.as_array().is_none_or(|a| a.len() <= 20)).then_some(())?;
            }
            "application/json" => {
                out = serde_json::from_slice(body).ok()?;
                let ok = |v: &Value| !v.is_object() && v.as_str().is_none_or(|s| !s.contains('\0'));
                out.iter().all(|(k, v)| plain_name(k) && ok(v) && v.as_array().is_none_or(|a| a.iter().all(|x| ok(x) && !x.is_array()))).then_some(())?;
            }
            "" if body.is_empty() => {}
            "multipart/form-data" => {
                let (fields, one) = crate::words::parts(kind, body)?;
                for (k, v) in fields {
                    // টোকেন এখানে শুধু হেডারে চলে: Node বডি পড়ার আগেই সেটা দেখে
                    (plain_name(&k) && !v.contains('\0') && k != "_csrf" && out.insert(k, v.into()).is_none()).then_some(())?;
                }
                file = one;
            }
            _ => return None,
        }
        Some(Fields(out, file))
    }
    pub fn whole(self) -> Value {
        self.0.into()
    }
    /// লেখা; না থাকলে ফাঁকা। লেখা ছাড়া অন্য কিছু হলে None
    pub fn text(&self, k: &str) -> Option<&str> {
        match self.0.get(k) {
            None => Some(""),
            Some(v) => v.as_str(),
        }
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
            Some(Value::Array(a)) => a.iter().map(|v| v.as_str().map(String::from)).collect(),
            Some(_) => None,
        }
    }
    /// middleware/validate.js sanitizeText
    pub fn clean(&self, k: &str, max: usize) -> Option<String> {
        sanitize(self.text(k)?, max)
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
/// isSafeUrl: Some(None) = ঠিকানা দেওয়া হয়নি বা চলবে না; সন্দেহ হলে None (Node দেখবে)
fn link(s: &str) -> Option<Option<String>> {
    let t = js::trim(s);
    if t.is_empty() {
        return Some(None);
    }
    let low = t.to_ascii_lowercase();
    let sound = (low.starts_with("https://") || low.starts_with("http://")) && t.is_ascii() && t.bytes().all(|b| b > b' ' && b != 0x7f && !b"\"<>\\^`{|}".contains(&b)) && host_of(t).is_some();
    sound.then(|| Some(t.to_string()))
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
}
/// কাজের ফল
#[derive(Default)]
pub struct Done {
    /// যেখানে যাবে; ফাঁকা হলে JSON
    pub to: String,
    pub flash: Option<(&'static str, String)>,
    pub json: Value,
    /// উত্তরে এই ঠিকানার পাতা, সাথে এই ঘরগুলো (একবারই দেখানোর গোপন মান)
    pub page: Option<(&'static str, Value)>,
    /// খাতায় (admin_logs, activity_logs)
    pub log: Vec<Line>,
    pub jobs: Vec<Value>,
    /// COMMIT-এর পরে যা চলে (ব্যাকআপ); তার ফলটাই তখন উত্তর
    pub later: Option<Later>,
    /// JSON উত্তরের অবস্থা; ০ = ২০০
    pub code: u16,
    /// উত্তরে ফাইল: (নাম, ভেতরটা)
    pub file: Option<(String, Vec<u8>)>,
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
}

pub struct Desk<'a> {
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
    pub node: Option<(&'a Arc<Node>, &'a str, Value)>,
    /// নিয়মিত কাজের সংযোগ
    pub jobs: Option<&'a std::sync::Arc<crate::db::Db>>,
}
type Args<'a> = &'a [&'a (dyn ToSql + Sync)];
impl Desk<'_> {
    pub async fn run(&self, sql: &str, args: Args<'_>) -> Option<u64> {
        self.tx.execute(sql, args).await.noted()
    }
    /// COMMIT-এর আগেই Node-এর কাজ
    pub async fn ahead(&self, jobs: Value) -> Option<()> {
        let (node, token, who) = self.node.as_ref()?;
        let mut what = who.clone();
        what["jobs"] = jobs;
        node.account(token, what).await.map(|_| ())
    }
    /// প্রথম সারি; না থাকলে Null
    pub async fn row(&self, sql: &str, args: Args<'_>) -> Option<Value> {
        first(self.tx, sql, args).await
    }
    pub fn audit(&self, action: &str, category: &str, risk: &str, details: Value) -> Value {
        json!(["audit", { "action": action, "category": category, "status": "success", "riskLevel": risk, "details": details }])
    }
    /// কর্মী-অ্যাকাউন্টে হাত দিতে roles_manage লাগে (staffTargetDenied)
    pub async fn may_touch(&self, user: i32) -> Option<()> {
        let u = self.row("SELECT role, COALESCE(role_key, '') AS k FROM users WHERE id = $1", &[&user]).await?;
        (u.is_null() || (u["role"] != "admin" && u["k"] == "") || self.who.can("roles_manage")).then_some(())
    }
    /// নিজের ক্ষমতার বাইরের অনুমতি দেওয়া যায় না (refuseBeyondCaller)
    fn within(&self, asked: &Map<String, Value>) -> Option<()> {
        (self.who.boss || asked.iter().all(|(k, v)| *v != true || self.who.permissions[k] == true)).then_some(())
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
        (!key.is_empty()).then_some(())?;
        let kept: Map<String, Value> = permissions.iter().filter(|(k, _)| key == "super_admin" || !SUPER_ONLY.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
        // একই নামের রোল থাকলে UNIQUE ভাঙে, তখন Node বার্তা দেয়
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
                let message = f.clean("message", 2000).filter(|m| !m.is_empty())?;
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
                self.may_touch(id).await?;
                let r = self.row("UPDATE users SET is_banned = NOT COALESCE(is_banned, false), banned_by_agent = false WHERE id = $1 RETURNING is_banned, username", &[&id]).await?;
                r.is_object().then_some(())?;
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
                (!title.is_empty() && !message.is_empty()).then_some(())?;
                let r = self.row("INSERT INTO notifications (user_id, title, message, type, category) VALUES ($1,$2,$3,'info','message') RETURNING id", &[&id, &title, &message]).await?;
                Done::to(format!("/admin/users/{id}")).say(say("aud_notify_sent")).log("USER_NOTIFIED", format!("ইউজার #{id}-কে নোটিফিকেশন: \"{title}\"")).job(json!(["notice", r["id"]]))
            }
            "match-delete" => {
                self.run("DELETE FROM matches WHERE id = $1", &[&id]).await?;
                Done::to("/admin/matches").say(say("admin_match_deleted"))
            }
            "market-update" => {
                let game = f.text("match_id")?.parse::<i32>().ok().filter(|n| *n > 0)?;
                let odd = odd(f.text("odds")?)?;
                let (name, kind) = (cut(js::trim(f.text("name")?), 200)?, cut(js::trim(f.text("type")?), 50)?);
                (!name.is_empty() && !kind.is_empty()).then_some(())?;
                let status = ["open", "suspended"].into_iter().find(|s| f.text("status") == Some(*s));
                let odds = if kind == "bookmaker" { json!({ "0": odd, "1": odd }) } else { json!({ "yes": odd }) };
                let n = self.run("UPDATE markets SET odds = $4, status = COALESCE($5, status), updated_at = NOW() WHERE match_id = $1 AND type = $2 AND name = $3 AND COALESCE(status, '') NOT IN ('settled', 'void')", &[&game, &kind, &name, &odds, &status]).await?;
                if n == 0 {
                    // মীমাংসা হয়ে যাওয়াটা Node জানায়
                    let made = self
                        .run(
                            "INSERT INTO markets (match_id, type, name, odds, status) SELECT $1::int, $2::text, $3::text, $4::jsonb, $5::text WHERE NOT EXISTS (SELECT 1 FROM markets WHERE match_id = $1 AND type = $2::text AND name = $3::text AND status IN ('settled', 'void'))",
                            &[&game, &kind, &name, &odds, &status.unwrap_or("open")],
                        )
                        .await?;
                    (made == 1).then_some(())?;
                }
                Done::to(format!("/admin/markets/{game}")).say(say("admin_market_updated")).job(json!(["match", game]))
            }
            "market-toggle" => {
                let to = self.back.clone()?;
                let asked = if f.has("status") { Some(f.text("status")?) } else { None };
                asked.is_none_or(|s| s == "open" || s == "suspended").then_some(())?;
                let m = self
                    .row(
                        "SELECT mk.odds, mk.status AS market_status, LOWER(COALESCE(m.status, '')) AS status, COALESCE(m.provider IS NULL AND m.start_time IS NOT NULL AND m.start_time <= (NOW() AT TIME ZONE 'UTC'), false) AS started
                           FROM markets mk JOIN matches m ON m.id = mk.match_id WHERE mk.id = $1 FOR UPDATE OF mk",
                        &[&id],
                    )
                    .await?;
                m.is_object().then_some(())?;
                let next = asked.unwrap_or(if m["market_status"] == "open" { "suspended" } else { "open" });
                // খোলার আগে ম্যাচ শেষ কি না আর অডস চলে কি না: স্পষ্ট হলে তবেই
                if next == "open" {
                    let fine = m["started"] == false && matches!(m["status"].as_str()?, "upcoming" | "live") && m["odds"].as_object().is_some_and(|o| !o.is_empty() && o.values().all(|v| v.as_f64().is_some_and(|n| n > 1.0 && n <= 1000.0)));
                    fine.then_some(())?;
                }
                let r = self.row("UPDATE markets SET status = $2, updated_at = NOW() WHERE id = $1 AND COALESCE(status, '') NOT IN ('settled', 'void') RETURNING match_id", &[&id, &next]).await?;
                r.is_object().then_some(())?;
                Done::to(to).say(say("admin_market_updated")).log("MARKET_STATUS", format!("Market #{id} status={next}")).job(json!(["match", r["match_id"]])).job(json!(["market", r["match_id"], id, next]))
            }
            "market-odds" => {
                let to = match self.back.clone()? {
                    b if b == "/admin" => return None,
                    b => b,
                };
                let m = self.row("SELECT mk.type, mk.odds, mk.match_id, m.provider FROM markets mk JOIN matches m ON m.id = mk.match_id WHERE mk.id = $1", &[&id]).await?;
                (m.is_object() && m["provider"].as_str().is_none_or(str::is_empty)).then_some(())?;
                let keys: Vec<String> = m["odds"].as_object().filter(|o| !o.is_empty())?.keys().cloned().collect();
                let mut odds = Map::new();
                for k in keys {
                    plain_name(&k).then_some(())?;
                    odds.insert(k.clone(), odd(f.text(&format!("odd_{k}"))?)?.into());
                }
                let n = self.run("UPDATE markets SET odds = $2, updated_at = NOW() WHERE id = $1 AND COALESCE(status, '') NOT IN ('settled', 'void')", &[&id, &Value::from(odds.clone())]).await?;
                (n == 1).then_some(())?;
                let text = cut(&format!("Market #{id} odds={}", Value::from(odds)), 900)?;
                Done::to(to).say(say("admin_market_updated")).log("MARKET_ODDS", text).job(json!(["match", m["match_id"]]))
            }
            "runner" => {
                let runner = cut(js::trim(f.text("runner")?), 40).filter(|r| !r.is_empty())?;
                let status = Some(f.text("status")?).filter(|s| *s == "open" || *s == "suspended")?;
                let r = self
                    .row(
                        "UPDATE markets SET runner_status = jsonb_set(COALESCE(runner_status, '{}'::jsonb), ARRAY[$2]::text[], to_jsonb($3::text)), updated_at = NOW() WHERE id = $1 AND status IS DISTINCT FROM 'settled' RETURNING match_id",
                        &[&id, &runner, &status],
                    )
                    .await?;
                r.is_object().then_some(())?;
                Done::json(json!({ "success": true, "marketId": id, "runner": runner, "status": status }))
                    .log("RUNNER_STATUS", format!("Market #{id} runner={runner} status={status}"))
                    .job(json!(["match", r["match_id"]]))
                    .job(json!(["runner", r["match_id"], id, runner, status]))
            }
            "bonus-add" => {
                let name = f.text("username")?;
                let whole = |k: &str| match f.text(k)? {
                    "" => Some(0),
                    s if s.len() <= 9 && s.bytes().all(|b| b.is_ascii_digit()) => s.parse::<i32>().ok(),
                    _ => None,
                };
                let amount = Some(whole("bonus_amount")?).filter(|n| (1..=1_000_000).contains(n))?;
                let u = self.row("SELECT id FROM users WHERE username = $1", &[&name]).await?;
                u.is_object().then_some(())?;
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
                let (image, target) = (link(f.text("image_url")?)??, link(f.text("link_url")?)?);
                let raw = f.text("position")?;
                let position: i32 = if raw.is_empty() { 0 } else { Some(raw).filter(|s| s.len() <= 6 && s.bytes().all(|b| b.is_ascii_digit()))?.parse().ok()? };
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
                let name = text("name", 200).filter(|n| !n.is_empty())?;
                let seats = if f.text("max_participants")?.is_empty() { 100.0 } else { self.number("max_participants", 100_000, 0).filter(|n| *n >= 1.0)? };
                let day = |k: &str| {
                    let v = f.text(k)?;
                    let b = v.as_bytes();
                    let shape = |i: usize, c: u8| match i { 4 | 7 => c == b'-', 10 => c == b'T' || c == b' ', 13 | 16 => c == b':', _ => c.is_ascii_digit() };
                    (matches!(b.len(), 0 | 10 | 16 | 19) && b.iter().enumerate().all(|(i, c)| shape(i, *c))).then(|| some(v))
                };
                let (start, end) = (day("start_date")?, day("end_date")?);
                let (sport, about) = (text("sport", 30)?, text("description", 2000)?);
                let n = self
                    .run(
                        "INSERT INTO tournaments (name, sport, description, entry_fee, prize_pool, max_participants, start_date, end_date, status)
                         SELECT $1, $2, $3, $4::float8::numeric, $5::float8::numeric, $6::float8::int, ($7::text)::timestamp, ($8::text)::timestamp, 'upcoming' WHERE COALESCE(($8::text)::timestamp >= ($7::text)::timestamp, true)",
                        &[&name, &some(&sport), &some(&about), &self.number("entry_fee", 1_000_000, 0)?, &self.number("prize_pool", 100_000_000, 0)?, &seats, &start, &end],
                    )
                    .await?;
                (n == 1).then_some(())?;
                Done::to("/admin/tournaments").log("TOURNAMENT_ADD", format!("নতুন টুর্নামেন্ট যোগ করা হয়েছে: {name}"))
            }
            "tournament-delete" => {
                let n = self.run("DELETE FROM tournaments t WHERE id = $1 AND (t.settled_at IS NOT NULL OR t.refunded_at IS NOT NULL OR NOT EXISTS (SELECT 1 FROM tournament_participants WHERE tournament_id = t.id))", &[&id]).await?;
                (n == 1).then_some(())?;
                Done::to("/admin/tournaments").log("TOURNAMENT_DELETE", format!("টুর্নামেন্ট #{id} মুছে ফেলা হয়েছে"))
            }
            "news-add" => {
                let title = f.clean("title", 200).filter(|t| !t.is_empty())?;
                let (content, sport) = (f.clean("content", 20_000)?, f.clean("sport", 50)?);
                self.run("INSERT INTO news (title, content, image_url, sport, author_id) VALUES ($1, $2, $3, $4, $5)", &[&title, &some(&content), &link(f.text("image_url")?)?, &some(&sport), &me]).await?;
                Done::to("/admin/news").log("NEWS_ADD", format!("নতুন নিউজ যোগ করা হয়েছে: {title}")).job(json!(["hosts"]))
            }
            "news-delete" => {
                self.run("DELETE FROM news WHERE id = $1", &[&id]).await?;
                Done::to("/admin/news").log("NEWS_DELETE", format!("নিউজ #{id} মুছে ফেলা হয়েছে"))
            }
            "role-add" | "role-edit" | "role-bulk" | "role-clone" | "role-delete" | "role-assign" => self.roles(d).await?,
            "ip-add" => {
                let ip = js::trim(f.text("ip")?);
                ip.parse::<IpAddr>().ok()?;
                (ip == f.text("ip")?).then_some(())?;
                let kind = Some(f.text("type")?).filter(|k| *k == "block" || *k == "whitelist")?;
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
                (!name.is_empty() && !body.is_empty()).then_some(())?;
                let (names, active) = (json!(variables(subject, body)), on(f.text("is_active")?));
                let r = if d.name == "template-add" {
                    let (key, channel, lang) = (f.text("template_key")?, f.text("channel")?, f.text("lang")?);
                    (!key.is_empty() && ["email", "sms", "in_app"].contains(&channel) && ["bn", "en"].contains(&lang)).then_some(())?;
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
                let list = [("support_telegram_url", get("support_telegram_url", telegram)?), ("support_whatsapp", get("support_whatsapp", abroad)?), ("support_messenger", get("support_messenger", messenger)?), ("support_phone", get("support_phone", abroad)?)];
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
                r.is_object().then_some(())?;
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
                r.is_object().then_some(())?;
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
                r.is_object().then_some(())?;
                let key = r["key"].as_str()?;
                // সাইটের নিজের ফিচারের ফ্ল্যাগ মোছা যায় না
                (!OWN_FEATURES.contains(&key)).then_some(())?;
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
                let image = text("image_url", 1000)?.filter(|i| path(i))?;
                let target = text("link_url", 1000)?;
                target.as_ref().is_none_or(|t| path(t) || (t.starts_with("https://") && !t.contains('\'') && link(t).flatten().is_some())).then_some(())?;
                let raw = js::trim(f.text("duration_seconds")?);
                let secs = if raw.is_empty() { None } else { Some(js::number(raw)).filter(|n| n.is_finite()).map(|n| round(n.clamp(1.0, 120.0)) as i32) };
                // অ্যাডমিন ঢাকার সময় লেখেন (+06:00)
                let when = |k: &str| {
                    let v = js::trim(f.text(k)?);
                    let b = v.as_bytes();
                    let shape = |i: usize, c: u8| match i { 4 | 7 => c == b'-', 10 => c == b'T', 13 => c == b':', _ => c.is_ascii_digit() };
                    (b.is_empty() || (b.len() == 16 && b.iter().enumerate().all(|(i, c)| shape(i, *c)))).then(|| some(v))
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
                let kind = f.text("type").filter(|k| !k.is_empty())?;
                let message = f.text("message_bn")?;
                (!js::trim(message).is_empty()).then_some(())?;
                let target = some(f.text("target_type")?).unwrap_or("all");
                let role = some(f.text("target_role")?).filter(|_| target == "role");
                let user = match f.text("target_user_id")? {
                    v if target == "user" && !v.is_empty() => Some(v.parse::<i32>().ok().filter(|n| *n > 0)?),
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
                self.within(&asked)?;
                let about = f.clean("description", 2000)?;
                let r = self.add_role(f.text("name")?, some(&about), &asked).await?;
                let (name, key) = (r["name"].as_str()?, r["key"].as_str()?);
                Done::to("/admin/roles").say(say("admin_role_created", name)).log("ROLE_CREATED", format!("নতুন Role: {name} ({key})")).job(json!(["role", key]))
            }
            "role-edit" => {
                let old = self.role(&id.to_string()).await?;
                let key = old["key"].as_str()?;
                let asked = ticked(key == "super_admin")?;
                self.within(&asked)?;
                let given = if old["is_system"] == true { old["name"].as_str()? } else { some(f.text("name")?).or(old["name"].as_str())? };
                let kept: Map<String, Value> = asked.into_iter().filter(|(k, _)| key == "super_admin" || !SUPER_ONLY.contains(&k.as_str())).collect();
                self.run("UPDATE roles SET name=$2, description=$3, permissions=$4, updated_at=NOW() WHERE id=$1", &[&(int(&old["id"])? as i32), &given, &f.clean("description", 2000)?, &Value::from(kept)]).await?;
                Done::to("/admin/roles").say(say("admin_role_updated", given)).log("PERMISSION_CHANGED", format!("Role \"{given}\"-এর permission আপডেট করা হয়েছে")).job(json!(["role", key]))
            }
            "role-bulk" => {
                let (ids, key, value) = (f.list("role_ids")?, f.text("perm_key")?, f.text("perm_value")? == "true");
                (!ids.is_empty() && PERMISSIONS.iter().any(|(k, _, _)| *k == key)).then_some(())?;
                self.within(&Map::from_iter([(key.to_string(), Value::from(value))]))?;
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
                let old = self.role(&id.to_string()).await?;
                let asked = old["permissions"].as_object()?;
                self.within(asked)?;
                let name = some(f.text("name")?).map_or_else(|| format!("{} (Copy)", old["name"].as_str().unwrap_or("")), String::from);
                let r = self.add_role(&name, old["description"].as_str().and_then(some), asked).await?;
                let name = r["name"].as_str()?;
                Done::to(format!("/admin/roles/{}/edit", int(&r["id"])?)).say(say("admin_role_cloned", name)).log("ROLE_CLONED", format!("\"{id}\" থেকে ক্লোন করে নতুন Role: {name}")).job(json!(["role", r["key"]]))
            }
            "role-delete" => {
                let r = self.row("DELETE FROM roles r WHERE r.id = $1 AND NOT r.is_system AND NOT EXISTS (SELECT 1 FROM users WHERE role_key = r.key) RETURNING key, name", &[&id]).await?;
                r.is_object().then_some(())?;
                Done::to("/admin/roles").say(self.say.get("admin_role_deleted")).log("ROLE_DELETED", format!("Role ডিলিট করা হয়েছে: {}", r["name"].as_str()?)).job(json!(["role", r["key"]]))
            }
            _ => {
                let key = some(f.text("role_key")?)?;
                let u = self.row("SELECT u.username, u.role, u.role_key FROM users u WHERE u.id = $1 FOR UPDATE", &[&id]).await?;
                (u["role"] == "admin").then_some(())?;
                let r = self.role(key).await?;
                if !self.who.boss {
                    // super_admin-এর ভূমিকা সে ছাড়া কেউ দেয় না বা নেয় না
                    (key != "super_admin" && r["key"] != "super_admin" && u["role_key"] != "super_admin").then_some(())?;
                    r["permissions"].as_object().is_none_or(|p| self.within(p).is_some()).then_some(())?;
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
    pub async fn desk(&self, d: Deed, req: &Parts, body: &[u8], ip: IpAddr, node: &Arc<Node>, gateway: &str) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let origin = self.same_origin(h)?;
        let f = Fields::read(text("content-type")?, body)?;
        // ফাইল-ফর্মের জায়গায় Node ঠিকানাটা JSON-এ দেয়
        let xhr = matches!(d.name, "roles-import" | "vault-upload") && text("x-requested-with")?.eq_ignore_ascii_case("xmlhttprequest");
        (xhr || text("x-requested-with")?.is_empty()).then_some(())?;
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
        (ip.is_ipv4() && self.accounts.shared_tally() && self.accounts.on()).then_some(())?;
        // সীমাগুলো Node-এর ক্রমে; হেডারে শেষেরটা
        let mut limits: Vec<(String, &'static Limit)> = Vec::new();
        if !d.side {
            limits.push((format!("rl:adminaction:{ip}"), &ADMIN));
        }
        if d.twice {
            limits.push((format!("rl:adminaction:{ip}"), &ADMIN));
        }
        if d.money || matches!(d.name, "coins-add" | "coins-remove" | "freebet") {
            limits.push((format!("rl:adminfinancial:{ip}"), &MONEY));
        }
        if matches!(d.name, "house-test" | "house-notice") {
            limits.push((format!("rl:tgtest:{ip}"), &TESTS));
        }
        if d.saves {
            limits.push((format!("rl:tgsave:{ip}"), &MONEY));
        }
        if !d.code.is_empty() {
            limits.push((format!("rl:admin2fastepup:u:{}", user.id), &STEP));
        }
        let mut tallies = Vec::new();
        let mut quota = general;
        let mut over = false;
        for (key, limit) in limits {
            let t = Tally::add(&db, vec![key]).await;
            let Some(used) = t.as_ref().and_then(|t| t.hits.first().copied()) else {
                over = true;
                break;
            };
            over |= used.0 > limit.max as i32;
            quota = (limit, ((limit.max as i32 - used.0).max(0) as u32, used.1));
            tallies.extend(t);
        }
        let name = user.raw["username"].as_str().unwrap_or("");
        let id = request_id()?;
        let proto = text("x-forwarded-proto")?.split(',').next().map(str::trim).filter(|p| !p.is_empty()).unwrap_or("http");
        let host = text("host")?;
        let caller = json!({ "kind": "edited", "what": "admin", "request": id.to_str().ok(), "admin": { "id": user.id, "username": name }, "ip": ip.to_string(), "agent": text("user-agent").unwrap_or("") });
        let done = async {
            (!over).then_some(())?;
            let tx = db.transaction().await.noted()?;
            if !d.code.is_empty() {
                // কোডের ঘর কাজে যায় না; ভুল হলে গোনা ও অডিট Node করে
                crate::totp::spend(&tx, "users", user.id, f.text("twofa_code")?).await?;
                tx.execute("UPDATE users SET admin_2fa_verified_at = NOW() WHERE id = $1", &[&user.id]).await.noted()?;
            }
            let desk = Desk { tx: &tx, me: user.id, name, who: &who, f: &f, say: &say, back: back(text("referer")?, text("host")?), html: prefers_html(text("accept")?), site: self.base_url(proto, host), tz: &self.business_tz, ip: ip.to_string(), accounts: &self.accounts, languages: &self.texts, node: Some((node, gateway, caller.clone())), jobs: Some(&self.jobs) };
            let done = desk.go(&d).await?;
            Some((done, tx.commit().await.noted().is_some()))
        }
        .await;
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
                let (jobs, me, who, say, here, from) = (self.jobs.clone(), user.id, name.to_string(), say.clone(), tokio::runtime::Handle::current(), ip.to_string());
                let work = async move {
                    match act {
                        Later::Vault(a) => crate::vault::act(&jobs, a, me, &who, &say).await,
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
        let step = if d.code.is_empty() {
            Value::Null
        } else {
            // ঠিক কোড সীমায় গোনা হয় না
            if let Some(t) = tallies.last() {
                t.undo(&db).await;
            }
            json!({ "adminStepUp": { "id": user.id, "at": crate::session::now_ms() as i64 } })
        };
        for l in &done.log {
            let own = l.system.is_none();
            crate::panel::log(&db, own.then_some(user.id), l.system.as_deref().unwrap_or(name), l.action, &l.details, (own && !l.far).then(|| ip.to_string()).as_deref(), l.only).await;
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
            if node.account(gateway, what.clone()).await.is_none() {
                node.told(gateway, what);
            }
        }
        let flash = done.flash.as_ref().map(|(k, m)| (*k, m.as_str()));
        self.sessions.remember_admin_and(&admin, flash, &step, &db).await;
        if let Some((path, more)) = done.page {
            // COMMIT হয়ে গেছে: পাতা না বানানো গেলে আবার চেষ্টা নয়
            let address = ip.to_string();
            let none = Default::default();
            let ask = crate::pages::Asked { db: &db, user: Some(user), say: &say, tz: &self.business_tz, query: &none, sid: Some(admin.session.sid()), base_url: None, max_age_ms: self.max_age_ms, english: is_english(Some(&admin.session), h), in_app: false, referrer: "", lobby: &self.lobby, languages: &self.texts, node: Some((node, gateway)), path, from: (&address, "") };
            let page = async {
                let spot = crate::admin::find(path).or_else(|| crate::watch::find(path))?;
                let (view, mut own) = match spot.load(&ask, &who, None).await? {
                    crate::admin::Out::Page(view, own) | crate::admin::Out::Part(view, own) => (view, own),
                    _ => return None,
                };
                own.as_object_mut()?.extend(more.as_object()?.clone());
                let (html, csp) = self.admin_html(view, &own, &admin, &who, req.uri.path(), &none, ask.english, &say, (proto, host), &db).await?;
                let reply = Reply { origin, id: Some(id), content_type: "text/html; charset=utf-8", cache: Some("no-store, private"), csp: Some(csp), ..Reply::json(html.into()) };
                self.reply(h, reply, encoding, Some(&admin.session), quota)
            };
            return Some(page.await.unwrap_or_else(broken));
        }
        let mut done = done;
        if let Some((file, body)) = done.file {
            let reply = Reply { origin, id: Some(id), content_type: "application/octet-stream", cache: Some("no-store, private"), download: Some(format!("attachment; filename=\"{file}\"")), ..Reply::json(body.into()) };
            return Some(self.reply(h, reply, None, Some(&admin.session), quota).unwrap_or_else(broken));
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

    #[test]
    fn addresses() {
        assert_eq!(find("/admin/roles/7").map(|d| (d.name, d.id, d.recent)), Some(("role-edit", 7, true)));
        assert_eq!(find("/admin/bot-monitoring/ip-rules/2001%3Adb8%3A%3A1/remove").map(|d| d.key), Some("2001:db8::1".into()));
        for p in ["/admin/roles/07", "/admin/news/0/delete", "/admin/users/5/delete", "/admin/bot-monitoring/ip-rules/x/remove", "/roles", "/admin/popups/slides/create/x"] {
            assert_eq!(find(p), None, "{p}");
        }
    }
    #[test]
    fn own_features() {
        let file = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../services/featureRegistry.js")).unwrap();
        let list = &file[file.find("const FEATURES = [").unwrap()..file.find("const BY_KEY").unwrap()];
        let keys: Vec<&str> = list.split("key: '").skip(1).map(|p| &p[..p.find('\'').unwrap()]).collect();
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
        assert_eq!((f.text("a"), f.text("b"), f.text("zz"), f.list("b").unwrap().len()), (Some("1"), None, Some(""), 2));
        for bad in ["a[b]=1", "__proto__=1", "a=%00", "a"] {
            assert!(Fields::read("application/x-www-form-urlencoded", bad.as_bytes()).is_none(), "{bad}");
        }
        assert_eq!((odd("1.555"), odd("1"), odd("1e2"), odd("1001")), (Some(json!(1.56)), None, None, None));
    }
}
