//! যে অনুরোধ ফেরাতে হয়: ভুল টোকেন, লগইন নেই, অনুমতি নেই, বন্ধ ফিচার, রক্ষণাবেক্ষণ, সীমা শেষ, অচেনা পাতা।
//!
//! প্রতিটা ঠিকানার পাহারাদার ও তাদের ক্রম assets/routes.json-এ (নতুন রুট সেখানে যোগ করতে হয়)।
//! স্বাভাবিক অনুরোধ আগেই মিটে গেছে; এখানে সব পাহারাদার পেরিয়ে গেলে None, অর্থাৎ কাজটা নিজে যা বলবে।
use base64::prelude::{Engine, BASE64_STANDARD};
use hyper::header::{self, HeaderMap, HeaderName, HeaderValue};
use hyper::http::request::Parts;
use hyper::{Method, Response, StatusCode};
use livo_core::js;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;
use subtle::ConstantTimeEq;
use tokio_postgres::Client;

use crate::accounts::{ip_key, Tally};
use crate::assets::accepted;
use crate::db::Noted;
use crate::desk::Fields;
use crate::limits::{Counter, Limit, Who, API, GUEST, USER};
use crate::pages::policies;
use crate::pg::first;
use crate::reads::{closed_to_agents, wants_json, Reads, Reply};
use crate::session::{now_ms, Whole};
use crate::Body;

static TABLE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../assets/routes.json")).unwrap_or_default());

/// ঠিকানা মিললে তার ঘরগুলো; whole না হলে শুরুটা মিললেই হয়
fn fits(pattern: &str, path: &str, whole: bool) -> Option<Vec<(String, String)>> {
    if pattern == "/" && !whole {
        return Some(Vec::new());
    }
    let (pattern, extra) = pattern.split_once("{/:").map_or((pattern, None), |(p, x)| (p, x.strip_suffix('}')));
    let parts = |s: &str| s.trim_matches('/').split('/').filter(|p| !p.is_empty()).map(String::from).collect::<Vec<_>>();
    let (want, given) = (parts(pattern), parts(path));
    let most = want.len() + usize::from(extra.is_some());
    if given.len() < want.len() || (whole && given.len() > most) || path.contains("//") {
        return None;
    }
    let mut out = Vec::new();
    for (i, g) in given.iter().take(most).enumerate() {
        let name = want.get(i).map_or(extra, |w| w.strip_prefix(':'));
        match name {
            // ":id.json" এর মতো নামের পরে লেজ
            Some(n) => {
                let (n, tail) = n.find('.').map_or((n, ""), |at| n.split_at(at));
                out.push((n.to_string(), crate::accounts::unescape(&g.strip_suffix(tail)?.replace('+', "%2B"))?));
            }
            None if want[i].eq_ignore_ascii_case(g) => {}
            None => return None,
        }
    }
    Some(out)
}
/// {key} → ভাষার লেখা; JSON-এর ভেতরেও
fn told(v: &Value, say: &crate::texts::Texts) -> Value {
    match v {
        Value::String(s) => match s.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            Some(k) => say.get(k).into(),
            None => v.clone(),
        },
        Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), told(v, say))).collect::<Map<_, _>>().into(),
        _ => v.clone(),
    }
}

/// শেষে কী উত্তর
pub enum End {
    Go(String),
    Json(u16, Value),
    Text(u16, String),
    Page(u16, &'static str, Value),
}
const OWN: [&str; 14] = ["fileForm", "multerMiddleware", "fn:e688cc45", "fn:660c0772", "requireAmountField", "requirePending", "validatePagination", "requireConfigured", "requireLobbyEnabled", "requireNotMaintenance", "apiDocsGate", "receiveTextForm", "withdrawalWindowGate", "fn:32891d19"];
/// এই ঠিকানার নম্বর আগেই যাচাই হয় কি না (middleware/validate.js requireIntParam)
pub fn counted(method: &str, path: &str) -> bool {
    TABLE["then"].as_array().into_iter().flatten().any(|e| e["m"] == method && e["g"].as_array().into_iter().flatten().any(|g| !g["int"].is_null()) && e["p"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|p| fits(p, path, true).is_some()))
}
struct Out {
    end: End,
    /// সেশন মুছে ফেলা
    gone: bool,
}
impl From<End> for Out {
    fn from(end: End) -> Out {
        Out { end, gone: false }
    }
}
fn text<'a>(h: &'a HeaderMap, k: &str) -> &'a str {
    h.get(k).and_then(|v| v.to_str().ok()).unwrap_or("")
}

/// যে পাতা থেকে এসেছে, শুধু নিজের সাইটের (utils/redirectBack.js)
pub fn came_from(r: &str, host: &str, other: &str) -> String {
    if r.is_empty() || r.starts_with("//") || r.contains('\\') {
        return other.into();
    }
    if r.starts_with('/') {
        return r.into();
    }
    match r.split_once("://").filter(|(s, _)| matches!(*s, "http" | "https")).and_then(|(_, rest)| rest.strip_prefix(host)) {
        Some("") => "/".into(),
        Some(p) if p.starts_with('/') && !p.starts_with("//") && !host.is_empty() => p.into(),
        _ => other.into(),
    }
}

pub struct Case<'a> {
    pub r: &'a Reads,
    pub db: &'a Client,
    pub h: &'a HeaderMap,
    pub method: &'a str,
    pub path: &'a str,
    /// প্রশ্নসহ
    pub full: &'a str,
    pub ip: IpAddr,
    pub say: &'a crate::texts::Texts,
    pub form: &'a Value,
    pub s: &'a mut Whole,
    pub headers: Vec<(HeaderName, HeaderValue)>,
    quota: (Limit, (u32, u64)),
    /// সব পাহারাদার পার হয়েছে; তার আগে ছোট কাজ (leaf.rs) কখনো চলে না
    clear: bool,
    /// ব্যর্থ না হলে ফেরত দেওয়ার গোনা
    tallies: Vec<Tally>,
    pub told: Vec<Value>,
    tied: bool,
    pub id: &'a HeaderValue,
}

impl Case<'_> {
    pub fn user(&self) -> Option<i32> {
        i32::try_from(self.s.sess["user"]["id"].as_i64()?).ok()
    }
    fn html_wanted(&self) -> bool {
        text(self.h, "accept").contains("text/html")
    }
    fn ajax(&self) -> bool {
        text(self.h, "x-requested-with").eq_ignore_ascii_case("xmlhttprequest") || text(self.h, "accept").contains("application/json") || text(self.h, "content-type").contains("application/json")
    }
    pub fn flash(&mut self, kind: &str, message: String) {
        if !self.s.sess["flash"].is_object() {
            self.s.sess["flash"] = json!({});
        }
        match &mut self.s.sess["flash"][kind] {
            Value::Array(a) => a.push(message.into()),
            v => *v = json!([message]),
        }
    }
    fn back(&self, other: &str) -> String {
        came_from(text(self.h, "referer"), text(self.h, "host"), other)
    }

    /// কোনো ঠিকানার নিজের অংশ (Express-এর req.path, মাউন্টের পরে)
    fn rest(&self, base: &str) -> String {
        let cut = self.path.get(base.len()..).filter(|_| base != "/").unwrap_or(self.path);
        if cut.is_empty() { "/".into() } else { cut.into() }
    }

    /// Ok(true) = এগোও; Err = এখানেই শেষ; None = জানা নেই, Node
    async fn guard(&mut self, g: &Value, base: &str, params: &[(String, String)]) -> Option<Result<(), Out>> {
        let api = self.rest(base).contains("/api/");
        let kind = g.as_object()?.keys().next()?.as_str();
        let v = &g[kind];
        let go = |to: &str| Some(Err(End::Go(to.into()).into()));
        Some(match kind {
            "set" => {
                for (k, v) in v.as_object()? {
                    self.headers.push((k.parse().ok()?, v.as_str()?.parse().ok()?));
                }
                Ok(())
            }
            "auth" => return self.auth(v.as_str()?, api).await,
            "missing" => {
                self.headers.push((header::CACHE_CONTROL, HeaderValue::from_static("no-store")));
                Err(End::Text(404, String::new()).into())
            }
            // গোপন লিংকের কোড অচেনা হলে সাধারণ ৪০৪
            "odd" if v == "loadLinkAgent" || v == "loadLink" => {
                let col = if v == "loadLink" { "user_link_code" } else { "link_code" };
                let code = &params.iter().find(|(k, _)| k == "code")?.1;
                let known = self.db.query_opt(&format!("SELECT 1 FROM agents WHERE {col} = $1 AND deleted_at IS NULL"), &[code]).await.noted()?.is_some();
                if known {
                    return Some(Ok(()));
                }
                Err(self.nowhere().into())
            }
            // routes/chat.js isAdmin
            "odd" if v == "isAdmin" => {
                let staff = match self.user() {
                    None => false,
                    Some(id) => first(self.db, "SELECT role = 'admin' AND NOT COALESCE(is_banned, false) AND deleted_at IS NULL AS fine FROM users WHERE id = $1", &[&id]).await?["fine"] == true,
                };
                if staff {
                    crate::db::of_staff(self.db).await?;
                    return Some(Ok(()));
                }
                Err(End::Text(403, "Access denied".into()).into())
            }
            "odd" if v == "isAuth" => {
                if self.user().is_none() {
                    return go("/login");
                }
                Ok(())
            }
            // কাজটা নিজেই এগুলো দেখে
            "odd" if v.as_str().is_some_and(|v| OWN.contains(&v)) => Ok(()),
            "odd" if v == "requireAgent" || v == "requireUid" => {
                let home = format!("/ag/{}", params.iter().find(|(k, _)| k == "code")?.1);
                if self.s.sess["agent"].is_null() {
                    return go(&home);
                }
                if v == "requireUid" {
                    let n = js::number(&params.iter().find(|(k, _)| k == "uid")?.1);
                    if n.fract() != 0.0 || !(1.0..=f64::from(i32::MAX)).contains(&n) {
                        return go(&format!("{home}/panel"));
                    }
                }
                Ok(())
            }
            "feature" => {
                let mut on = self.r.switches(self.db).await?;
                if self.tied {
                    on = on.for_agent();
                }
                if on.features.get(v.as_str()?) == Some(&true) {
                    return Some(Ok(()));
                }
                let why = self.say.get("feature_currently_disabled");
                let rel = self.rest(base);
                Err(if wants_json(&rel, self.h) {
                    End::Json(403, json!({ "ok": false, "success": false, "error": why, "message": why }))
                } else if self.method != "GET" {
                    self.flash("error", why);
                    End::Go("/".into())
                } else {
                    End::Page(403, "error", json!({ "message": why }))
                }
                .into())
            }
            "permission" => {
                let Some(id) = self.user() else { return go("/admin/login") };
                return self.may(id, v.as_str()?, api).await;
            }
            "odd" if v == "requirePermissionSettingsOrBonus" => {
                let Some(id) = self.user() else { return go("/admin/login") };
                if self.r.viewer(id, self.db).await.is_some_and(|w| w.can("settings_edit") || w.can("bonus_manage")) {
                    return Some(Ok(()));
                }
                return self.may(id, "settings_edit", api).await;
            }
            "int" => {
                let n = js::number(&params.iter().find(|(k, _)| v == k.as_str())?.1);
                if n > 0.0 && n.fract() == 0.0 && n.is_finite() {
                    return Some(Ok(()));
                }
                let m = self.say.get("validate_invalid_id");
                self.flash("error", m);
                Err(End::Go(if g["to"] == "back" { self.back("/admin") } else { g["to"].as_str()?.into() }).into())
            }
            "amount" => {
                let given = &self.form[v.as_str()?];
                let n = match given {
                    Value::Null => f64::NAN,
                    Value::String(s) => js::number(s),
                    Value::Number(n) => n.as_f64()?,
                    _ => return None,
                };
                if n.fract() == 0.0 && n >= 1.0 && n <= g["max"].as_f64()? {
                    return Some(Ok(()));
                }
                let m = self.say.get("validate_invalid_amount");
                self.flash("error", m);
                Err(End::Go(if g["to"] == "back" { self.back("/admin") } else { g["to"].as_str()?.into() }).into())
            }
            "recent" => {
                let step = &self.s.sess["adminStepUp"];
                let age = now_ms() - step["at"].as_f64().unwrap_or(f64::NEG_INFINITY);
                if step["id"].as_i64().is_some() && step["id"].as_i64() == self.user().map(i64::from) && (0.0..300_000.0).contains(&age) {
                    return Some(Ok(()));
                }
                Err(if self.html_wanted() && !self.full.contains("/api/") {
                    End::Go(format!("/admin/2fa/confirm?next={}", crate::desk::encode(&self.back("/admin"))))
                } else {
                    End::Json(403, json!({ "success": false, "code": "STEP_UP_REQUIRED", "error": self.say.get("admin_2fa_confirm_required"), "confirmUrl": "/admin/2fa/confirm" }))
                }
                .into())
            }
            "limit" => return self.limit(v).await,
            "twofa" => return self.code(g, params).await,
            _ => return None,
        })
    }

    /// services/rbac.js requirePermission, requireSuperAdmin
    async fn may(&mut self, id: i32, key: &str, api: bool) -> Option<Result<(), Out>> {
        let who = self.r.viewer(id, self.db).await;
        if who.as_ref().is_some_and(|w| if key == "super_admin" { w.boss } else { w.can(key) }) {
            return Some(Ok(()));
        }
        let (short, long) = if key == "super_admin" { ("rbac_super_admin_required", "rbac_super_admin_required_x") } else { ("rbac_permission_denied", "rbac_permission_denied_x") };
        let name = self.s.sess["user"]["username"].as_str().unwrap_or("").to_string();
        let missing = if key == "super_admin" { "super_admin ছাড়া অ্যাক্সেসের চেষ্টা:".to_string() } else { format!("প্রয়োজনীয় permission ছাড়া অ্যাক্সেসের চেষ্টা: {key}") };
        let details = format!("{missing} ({} {})", self.method, crate::redact::url(self.full));
        self.db.execute("INSERT INTO admin_logs (admin_id, admin_username, action_type, details, ip_address) VALUES ($1, $2, 'UNAUTHORIZED_ACCESS', $3, $4)", &[&id, &name, &details, &self.ip.to_string()]).await.noted();
        crate::sentinel::denied(&self.r.jobs, id, &name, self.ip);
        Some(Err(if api || key != "super_admin" && self.full.starts_with("/payment/admin/") {
            End::Json(403, json!({ "success": false, "error": self.say.get(short) }))
        } else {
            let m = self.say.get(long);
            self.flash("error", m);
            End::Go("/admin".into())
        }
        .into()))
    }
    async fn auth(&mut self, kind: &str, api: bool) -> Option<Result<(), Out>> {
        let sorry = |s: &Self, k: &str| s.say.get(k);
        if kind == "isAuth" {
            let Some(id) = self.user() else { return Some(Err(End::Go("/login".into()).into())) };
            let row = first(self.db, "SELECT (COALESCE(u.is_banned, false) OR COALESCE(a.is_blocked, false)) AS banned, COALESCE(u.self_exclude_until > NOW(), false) AS out, COALESCE(u.must_reset_password, false) AS reset FROM users u LEFT JOIN agents a ON a.id = u.agent_id WHERE u.id = $1", &[&id]).await?;
            if row.is_null() || row["banned"] == true || row["out"] == true {
                let end = if api { End::Json(401, json!({ "success": false, "error": sorry(self, "auth_session_invalid") })) } else { End::Go("/login".into()) };
                return Some(Err(Out { end, gone: true }));
            }
            let path = self.full.split('?').next().unwrap_or("").trim_end_matches('/');
            if row["reset"] == true && !["/profile/security/login-password", "/profile/change-password", "/logout"].contains(&path) {
                return Some(Err(self.must_reset(api || self.full.contains("/api/")).into()));
            }
            return Some(Ok(()));
        }
        let denied = |s: &Self, gone| Out {
            end: match kind {
                "isAdminOrNotFound" => End::Json(404, json!({ "success": false, "error": "Not found" })),
                "isAdminForbidden" => End::Json(403, json!({ "success": false, "error": s.say.get("auth_admin_required") })),
                _ if api => End::Json(403, json!({ "success": false, "error": s.say.get("auth_admin_required") })),
                _ => End::Go("/admin/login".into()),
            },
            gone,
        };
        if kind == "requireVerifiedEmail" {
            let Some(id) = self.user() else { return Some(Err(End::Go("/login".into()).into())) };
            let r = first(self.db, "SELECT email IS NULL OR email = '' OR COALESCE(email_verified, false) AS fine FROM users WHERE id = $1", &[&id]).await?;
            if r.is_null() || r["fine"] == true {
                return Some(Ok(()));
            }
            if api {
                return Some(Err(End::Json(403, json!({ "success": false, "error": sorry(self, "auth_email_verify_required") })).into()));
            }
            let m = sorry(self, "auth_email_verify_required_detail");
            self.flash("error", m);
            return Some(Err(End::Go("/profile".into()).into()));
        }
        ["isAdmin", "isAdminOrNotFound", "isAdminForbidden"].contains(&kind).then_some(())?;
        let Some(id) = self.user() else { return Some(Err(denied(self, false))) };
        let row = first(self.db, "SELECT COALESCE(role, '') AS role, COALESCE(is_banned, false) OR deleted_at IS NOT NULL AS shut, COALESCE(must_reset_password, false) AS reset FROM users WHERE id = $1", &[&id]).await?;
        if row["shut"] == true || row["role"] != "admin" {
            return Some(Err(denied(self, true)));
        }
        if row["reset"] == true {
            return Some(Err(self.must_reset(self.full.contains("/api/")).into()));
        }
        crate::db::of_staff(self.db).await?;
        Some(Ok(()))
    }
    fn must_reset(&mut self, json: bool) -> End {
        let m = self.say.get("auth_password_reset_required");
        if json {
            return End::Json(403, json!({ "success": false, "code": "MUST_RESET_PASSWORD", "error": m, "redirect": "/profile/security/login-password" }));
        }
        self.flash("error", m);
        End::Go("/profile/security/login-password".into())
    }

    /// লগইন ও নতুন পাসওয়ার্ডের সীমা যে অ্যাকাউন্টের নামে (middleware/rateLimitPolicy.js)। ভেতরের None = সাধারণ নিয়ম
    async fn account_key(&self, store: &str) -> Option<Option<String>> {
        use crate::accounts::{hex, Id};
        let ip = ip_key(self.ip)?;
        let field = |k: &str| self.form[k].as_str().unwrap_or("");
        let cut = |s: &str| js::trim(s).chars().take(254).collect::<String>();
        let short = |s: &str| hex(s)[..32].to_string();
        let given = if js::trim(field("identifier")).is_empty() { field("email") } else { field("identifier") };
        let of_reset = || match self.path.strip_prefix("/reset-password/").filter(|t| *t != "code") {
            Some(t) => format!("tok:{}", short(&crate::accounts::unescape(t).unwrap_or_else(|| t.into()))),
            None => Id::of(given).map(|i| i.key()).or_else(|| Some(cut(given)).filter(|g| !g.is_empty()).map(|g| format!("acct:{}", short(&g)))).unwrap_or_else(|| ip.clone()),
        };
        let with_ip = |k: String| if k.starts_with("acct:") { format!("{k}|{ip}") } else { k };
        Some(match store {
            "rl:login:acctip:" | "rl:adminlogin:acctip:" | "rl:login:acctceil:" | "rl:login:acctsoft:" => {
                let raw = ["identifier", "username", "phone", "email"].iter().map(|k| field(k)).find(|v| !v.is_empty()).unwrap_or("");
                let key = Id::of(raw).map_or_else(|| ip.clone(), |i| i.key());
                Some(if store.ends_with("acctip:") { with_ip(key) } else { key })
            }
            "rl:reset:acct:" => Some(of_reset()),
            "rl:reset:acctip:" => Some(with_ip(of_reset())),
            "rl:directreset:acct:" => {
                let raw = cut(self.form["identifier"].as_str().unwrap_or_else(|| field("email")));
                let id = Id::of(&raw);
                let found = match &id {
                    Some(i) => self.db.query_opt(&format!("SELECT id FROM users WHERE {} LIMIT 1", i.parts().2), &[&i.parts().1]).await.noted()?,
                    None => None,
                };
                Some(match (found, id) {
                    (Some(r), _) => format!("uid:{}", r.try_get::<_, i32>(0).noted()?),
                    (None, Some(i)) => i.key(),
                    (None, None) if !raw.is_empty() => format!("acct:{}", short(&raw)),
                    _ => ip,
                })
            }
            _ => None,
        })
    }
    async fn limit(&mut self, l: &Value) -> Option<Result<(), Out>> {
        static SMALL: LazyLock<Mutex<HashMap<String, &'static Counter>>> = LazyLock::new(Mutex::default);
        let user = self.user();
        let store = l["store"].as_str().unwrap_or("");
        let key = match self.account_key(store).await? {
            Some(k) => k,
            None => {
                let ip = ip_key(self.ip)?;
                let plan = if user.is_some() { &l["user"] } else { &l["guest"] }.as_str()?;
                plan.replace("{user}", &user.map(|u| u.to_string()).unwrap_or_default()).replace("{ip}", ip.strip_prefix("ip:")?)
            }
        };
        let (max, win) = (l["max"].as_u64()? as u32, l["win"].as_u64()?);
        let busy = ["rl:api:ip:", "rl:api:key:", "rl:wallet-callback:", "rl:provider-wallet:"].contains(&store);
        // টাকার কাজের সীমা; এই অনুরোধে আগেই গোনা হয়ে থাকলে আর নয়
        let money = ["rl:live_casino_money:", "rl:db_gaming_money:", "rl:match-bet:", "rl:acca-bet:"].contains(&store);
        let limit = Limit { max, window: Duration::from_secs(win) };
        let who = user.map_or_else(|| Who::ip(self.ip), Who::User);
        let before = if money { crate::limits::counted(&who, &limit) } else { None };
        let (hits, reset) = if let Some(was) = before {
            was.map_or_else(|reset| (max + 1, reset), |(left, reset)| (max - left, reset))
        } else if store.is_empty() || busy {
            let c = *SMALL.lock().ok()?.entry(format!("{store}{max}/{win}")).or_insert_with(|| Box::leak(Box::default()));
            let known = crate::limits::counted(&who, &limit);
            match known.or_else(|| c.count(who, &limit))? {
                Ok((left, reset)) => (max - left, reset),
                Err(reset) => (max + 1, reset),
            }
        } else {
            let t = Tally::within(self.db, vec![format!("{store}{key}")], win as i32).await?;
            let h = *t.hits.first()?;
            self.tallies.push(t);
            (h.0.max(0) as u32, h.1)
        };
        let end = &l[if self.ajax() { "json" } else { "html" }];
        // পেরোলেও কোথায় ফেরত যাবে তা পরের ধাপ জানে (code)
        if store == "rl:admin2fastepup:" {
            self.quota = (limit, (max.saturating_sub(hits), reset));
            return Some(Ok(()));
        }
        // শুধু দেরি করায়, আটকায় না; হেডারেও আসে না
        if end["soft"] == true {
            return Some(Ok(()));
        }
        self.quota = (limit, (max.saturating_sub(hits), reset));
        if hits <= max {
            return Some(Ok(()));
        }
        if let Some(name) = l["name"].as_str() {
            self.told.push(json!({ "kind": "limited", "limiter": name, "user": user, "ip": self.ip.to_string(), "path": crate::redact::url(self.full), "method": self.method, "agent": text(self.h, "user-agent") }));
        }
        let own = match store {
            "rl:adminlogin:acctip:" => "common_rate_limited_15m",
            "rl:adminaction:" => "admin_rate_limited_action",
            "rl:adminfinancial:" => "admin_rate_limited_financial",
            _ => "",
        };
        if !own.is_empty() {
            return Some(Err(End::Text(429, self.say.get(own)).into()));
        }
        (end["odd"] != true).then_some(())?;
        if let Some(view) = end["view"].as_str() {
            // এজেন্টের লগইনের পাতা (/ag/<কোড>/…, /p/<কোড>/…)
            let code = self.path.split('/').nth(2).unwrap_or("");
            let view = ["agent/login", "agent/user-login", "agent/2fa"].into_iter().find(|v| *v == view)?;
            return Some(Err(End::Page(429, view, json!({ "code": code, "username": "", "setup": null, "error": self.say.get("agent_err_rate_limited") })).into()));
        }
        let status = end["status"].as_u64()? as u16;
        Some(Err(match (end["to"].as_str(), end["json"] == true) {
            (Some(to), _) => End::Go(to.into()),
            (None, true) => End::Json(status, told(&end["body"], self.say)),
            (None, false) => End::Text(status, told(&end["body"], self.say).as_str()?.into()),
        }
        .into()))
    }

    /// দ্বিতীয় ধাপের কোড (services/adminSecondFactor.js); ঠিক কোড খরচ হয় না, কাজটা সেটা নেবে
    async fn code(&mut self, g: &Value, params: &[(String, String)]) -> Option<Result<(), Out>> {
        let id = self.user()?;
        let raw = match &self.form["twofa_code"] {
            Value::Null => String::new(),
            v => js::string(v),
        };
        let raw = js::trim(&raw);
        let row = first(self.db, "SELECT totp_secret AS secret, COALESCE(totp_last_used_step, 0)::float8 AS used, COALESCE(totp_enabled, false) AND COALESCE(totp_secret, '') <> '' AS ready FROM users WHERE id = $1 AND deleted_at IS NULL", &[&id]).await?;
        let digits: String = raw.chars().filter(|c| !js::is_ws(*c)).collect();
        let (why, message) = if raw.is_empty() {
            ("missing_code", "admin_2fa_stepup_required")
        } else if js::len16(raw) > 32 {
            ("invalid_code", "admin_2fa_stepup_invalid")
        } else if row["ready"] != true {
            ("not_enrolled", "admin_2fa_stepup_not_enrolled")
        } else if digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_digit()) {
            let now = (now_ms() / 1000.0) as i64;
            match crate::totp::step_of(&crate::settings::unseal(row["secret"].as_str()?)?, &digits, now) {
                None => ("invalid_code", "admin_2fa_stepup_invalid"),
                Some(step) if step as f64 <= row["used"].as_f64()? => ("totp_replay", "admin_2fa_stepup_replay"),
                Some(_) => return Some(Ok(())),
            }
        } else {
            match crate::totp::spare(raw) {
                Some(code) if crate::totp::has_spare(self.db, id, code.clone()).await? => return Some(Ok(())),
                Some(_) => ("invalid_backup_code", "admin_2fa_stepup_invalid"),
                None => ("invalid_code", "admin_2fa_stepup_invalid"),
            }
        };
        let name = self.s.sess["user"]["username"].as_str().unwrap_or("").to_string();
        // এই সীমা পেরোলে বার্তাটা আলাদা; গোনা ঠিক আগের ধাপে হয়েছে
        let h = *self.tallies.last()?.hits.first()?;
        let to = g["to"].as_str()?.replace("{id}", params.iter().find(|(k, _)| k == "id" || k == "userId").map_or("", |p| p.1.as_str()));
        if h.0 > 8 {
            let m = self.say.get("admin_2fa_stepup_rate_limited");
            self.flash("error", m);
            return Some(Err(End::Go(to).into()));
        }
        self.told.push(json!({ "kind": "edited", "what": "admin", "request": self.id.to_str().ok(), "admin": { "id": id, "username": name }, "ip": self.ip.to_string(), "agent": text(self.h, "user-agent"), "jobs": [["audit", { "action": "ADMIN_2FA_STEPUP_FAILED", "category": "security", "status": "failure", "riskLevel": if why == "totp_replay" { "critical" } else { "high" }, "details": { "reason": why, "targetAction": g["twofa"] } }]] }));
        let m = self.say.get(message);
        self.flash("error", m);
        Some(Err(End::Go(to).into()))
    }

    /// টোকেনের আগের ধাপগুলো থেকে শেষ পর্যন্ত, app.js-এর ক্রমে
    async fn run(&mut self) -> Option<Out> {
        let t = &*TABLE;
        let read = self.method == "GET";
        for e in t["first"].as_array()? {
            if e["p"].as_array()?.iter().filter_map(Value::as_str).any(|p| fits(p, self.path, false).is_some()) && !read {
                if let Err(o) = self.guard(&e["g"][0], "/", &[]).await? {
                    return Some(o);
                }
            }
        }
        if let Some(f) = self.s.sess.get_mut("flash").and_then(Value::as_object_mut) {
            f.remove("success");
            f.remove("error");
        }
        if let Some(id) = self.user() {
            let a = first(self.db, "SELECT u.agent_id, COALESCE(a.is_blocked, false) AS shut, a.user_link_code AS code FROM users u LEFT JOIN agents a ON a.id = u.agent_id WHERE u.id = $1", &[&id]).await?;
            self.tied = !a["agent_id"].is_null();
            if self.tied && a["shut"] == true {
                self.s.sess.as_object_mut()?.remove("user");
                return Some(End::Go(a["code"].as_str().filter(|c| !c.is_empty()).map_or("/".into(), |c| format!("/p/{c}"))).into());
            }
            if self.tied && closed_to_agents(self.path) {
                let why = self.say.get("agent_user_not_allowed");
                if wants_json(self.path, self.h) {
                    return Some(End::Json(403, json!({ "ok": false, "success": false, "error": why, "message": why })).into());
                }
                if !read {
                    self.flash("error", why);
                }
                return Some(End::Go(if read && self.path.to_lowercase().starts_with("/profile") { "/profile" } else { "/" }.into()).into());
            }
        }
        if !read {
            let host = text(self.h, "host");
            let origin = text(self.h, "origin");
            let hidden = ["/reset-password/", "/verify-email/", "/ag/", "/p/", "/tickets/verify/"].iter().any(|p| self.path.starts_with(p)) || matches!(self.path, "/forgot-password/message" | "/logout");
            let own = origin.split_once("://").map(|(_, r)| r.split(['/', '?', '#']).next().unwrap_or("").to_lowercase());
            let default = |h: &str| h.strip_suffix(":443").filter(|_| origin.starts_with("https:")).or_else(|| h.strip_suffix(":80").filter(|_| origin.starts_with("http:"))).unwrap_or(h).to_string();
            if !(origin.is_empty() || own.is_some_and(|o| default(&o) == host) || (origin == "null" && hidden && text(self.h, "sec-fetch-site") == "same-origin")) {
                return Some(End::Text(403, "Invalid request origin".into()).into());
            }
            let role = self.s.sess["user"]["role"].as_str().unwrap_or("");
            if !crate::guard::never_banned(self.path) && !matches!(role, "admin" | "superadmin") {
                if let Some(name) = crate::shield::in_body(self.form) {
                    let banned = crate::shield::report(self.ip, &crate::shield::Who::of(self.full, self.h), &format!("ফর্ম/API-তে আক্রমণ ({name})"), crate::shield::Weight::Critical, self.path);
                    self.headers.push((header::CONNECTION, HeaderValue::from_static("close")));
                    return Some(End::Text(if banned { 403 } else { 400 }, String::new()).into());
                }
            }
            let given = match &self.form["_csrf"] {
                Value::String(s) if !s.is_empty() => s.as_str(),
                Value::Null | Value::String(_) => Some(text(self.h, "x-csrf-token")).filter(|t| !t.is_empty()).unwrap_or(text(self.h, "x-xsrf-token")),
                _ => "",
            };
            let secret = self.s.sess["csrfSecret"].as_str().unwrap_or("");
            if secret.is_empty() || secret.len() != given.len() || !bool::from(secret.as_bytes().ct_eq(given.as_bytes())) {
                crate::shield::report(self.ip, &crate::shield::Who::of(self.full, self.h), "বারবার ভুল CSRF টোকেন (জাল ফর্ম/বট)", crate::shield::Weight::Low, self.path);
                let m = "Invalid or Expired CSRF Token";
                return Some(if self.ajax() { End::Json(403, json!({ "success": false, "error": m, "code": "CSRF_TOKEN_INVALID" })) } else { End::Page(403, "errors/csrf", json!({ "message": m })) }.into());
            }
        }
        if read && !self.headers.iter().any(|(k, _)| k == header::CACHE_CONTROL) {
            self.headers.push((header::CACHE_CONTROL, HeaderValue::from_static("no-store, private")));
        }
        if self.path.contains("/api/") {
            let who = self.user().map_or_else(|| Who::ip(self.ip), Who::User);
            let c = self.r.api.count(who, &API)?;
            self.quota = (API, c.map_or_else(|reset| (0, reset), |q| q));
            if c.is_err() {
                self.told.push(json!({ "kind": "limited", "limiter": "public_api", "user": self.user(), "ip": self.ip.to_string(), "path": crate::redact::url(self.full), "method": self.method, "agent": text(self.h, "user-agent") }));
                return Some(End::Json(429, json!({ "success": false, "error": self.say.get("api_rate_limited_soft") })).into());
            }
        }
        if self.r.switches(self.db).await?.maintenance && !["/admin", "/payment/sslcommerz/", "/telegram-webhook", "/public", "/uploads"].iter().any(|p| self.path.starts_with(p)) {
            return Some(End::Page(503, "maintenance", json!({})).into());
        }
        for e in t["then"].as_array()? {
            let kind = e["m"].as_str()?;
            let own = kind == "use";
            if !(own || kind == "_all" || kind.eq_ignore_ascii_case(self.method)) {
                continue;
            }
            for p in e["p"].as_array()?.iter().filter_map(Value::as_str) {
                let Some(params) = fits(p, self.path, !own) else { continue };
                for g in e["g"].as_array()? {
                    if let Err(o) = self.guard(g, if own { p } else { e["base"].as_str().unwrap_or("/") }, &params).await? {
                        return Some(o);
                    }
                }
                if !own {
                    self.clear = true;
                    return self.leaving();
                }
                break;
            }
        }
        Some(self.nowhere().into())
    }
    /// লগআউট, যেখানে লগইনই নেই বা অন্য সাইট থেকে আসা লিংক (routes/auth.js isCrossSiteNavigation)
    fn leaving(&self) -> Option<Out> {
        let read = self.method == "GET";
        if self.path == "/admin/logout" {
            return Some(if read && self.user().is_some() { Out { end: End::Page(200, "admin/logout-confirm", json!({})), gone: false } } else { Out { end: End::Go("/admin/login".into()), gone: !read } });
        }
        if !read && self.path.starts_with("/ag/") && self.path.ends_with("/logout") {
            return Some(Out { end: End::Go("/".into()), gone: false });
        }
        (self.path == "/logout").then_some(())?;
        if self.user().is_none() {
            if !read && self.r.sessions.persistent {
                self.r.sessions.drop_refresh();
            }
            return Some(Out { end: End::Go("/login".into()), gone: !read });
        }
        let site = text(self.h, "sec-fetch-site");
        let host = text(self.h, "host");
        let far = !matches!(site, "" | "same-origin" | "none") || Some(text(self.h, "origin")).filter(|o| !o.is_empty()).is_some_and(|o| o.split_once("://").is_none_or(|(_, h)| h != host));
        (read && far).then(|| End::Page(200, "logout-confirm", json!({})).into())
    }
    fn nowhere(&self) -> End {
        End::Page(404, "error", json!({ "message": self.say.get("page_not_found") }))
    }
}

impl Reads {
    /// None = পাহারাদারেরা আটকায়নি, বা অবস্থাটা এখানে জানা নেই
    pub async fn turned(&self, req: &Parts, body: Option<&[u8]>, ip: IpAddr) -> Option<(Response<Body>, Vec<Value>)> {
        let h = &req.headers;
        let path = req.uri.path();
        let read = req.method == Method::GET;
        (req.method != Method::OPTIONS && !h.contains_key("content-encoding")).then_some(())?;
        // টাকা জমা না হলে গেটওয়ে যেন ব্যর্থতাই দেখে আর আবার পাঠায়, "ভুল টোকেন" নয়
        (!["success", "fail", "cancel", "ipn"].iter().any(|n| path.strip_prefix("/payment/sslcommerz/") == Some(n))).then_some(())?;
        let encoding = accepted(h)?;
        let form = match body {
            _ if read => Value::Null,
            None => return None,
            Some(b) => {
                let kind = h.get(header::CONTENT_TYPE).map_or(Some(""), |v| v.to_str().ok())?;
                if kind.starts_with("multipart/form-data") { json!({}) } else { Fields::read(kind, b)?.whole() }
            }
        };
        let db = self.db.get().await?;
        let mut s = self.sessions.whole(h, &db).await?;
        let english = s.sess["lang"].as_str().filter(|l| !l.is_empty()).or_else(|| crate::session::cookie(h, "lang")) == Some("en");
        let say = self.texts.get(english)?;
        let user = s.sess["user"]["id"].as_i64().and_then(|i| i32::try_from(i).ok());
        let general = if user.is_some() { USER } else { GUEST };
        let hit = self.general.count(user.map_or_else(|| Who::ip(ip), Who::User), &general)?;
        let quota = (general, hit.unwrap_or_else(|reset| (0, reset)));
        let full = req.uri.path_and_query().map_or("/", |p| p.as_str());
        let id = crate::reads::request_id()?;
        let mut c = Case { r: self, db: &db, h, method: req.method.as_str(), path, full, ip, say: &say, form: &form, s: &mut s, headers: Vec::new(), quota, clear: false, tallies: Vec::new(), told: Vec::new(), tied: false, id: &id };
        if ["/reset-password", "/verify-email", "/ag", "/p", "/tickets/verify"].iter().any(|p| fits(p, path, false).is_some()) {
            c.headers.push((header::REFERRER_POLICY, HeaderValue::from_static("no-referrer")));
            c.headers.push((header::CACHE_CONTROL, HeaderValue::from_static("no-store, private")));
        }
        let out = if hit.is_err() { Some(End::Text(429, "Too many requests, please try again later.".into()).into()) } else {
            match c.run().await {
                Some(o) => Some(o),
                // সব পাহারাদার পার; ছোট কাজগুলো এখানেই মেটে (leaf.rs)
                None if c.clear => match c.leaf().await {
                    Some(e) => Some(e.into()),
                    // কাজটা আছে, কিন্তু এই নম্বর বা নামে কিছু হয় না
                    None if !crate::reads::known(if read { "get" } else { "post" }, path) => Some(c.nowhere().into()),
                    None => None,
                },
                None => None,
            }
        };
        let Some(Out { end, gone }) = out else {
            for t in &c.tallies {
                t.undo(&db).await;
            }
            return None;
        };
        let Case { headers, quota, told, .. } = c;
        let accept = text(h, "accept");
        let origin = h.get(header::ORIGIN).and_then(|v| v.to_str().ok()).filter(|o| self.origins.iter().any(|a| a == o));
        let status = |n: u16| StatusCode::from_u16(n).unwrap_or(StatusCode::BAD_REQUEST);
        let page = |n: u16, html: String, csp| Reply { status: status(n), content_type: "text/html; charset=utf-8", csp: Some(csp), ..Reply::json(html.into()) };
        let mut raw = [0u8; 16];
        getrandom::fill(&mut raw).ok()?;
        let nonce = BASE64_STANDARD.encode(raw);
        let csp = policies(&nonce, &self.images.get(&db).await?, text(h, "host"), self.production);
        let reply = match end {
            End::Go(to) => Reply::found(to, accept),
            End::Json(n, v) => Reply { status: status(n), ..Reply::json(v.to_string().into()) },
            End::Text(n, t) => page(n, t, csp),
            End::Page(n, view, mut data) => {
                if view.ends_with("logout-confirm") && s.sess["csrfSecret"].as_str().is_none_or(str::is_empty) {
                    s.sess["csrfSecret"] = crate::accounts::random_hex(24)?.into();
                }
                data["csrfToken"] = s.sess["csrfSecret"].as_str().unwrap_or("").into();
                data["siteName"] = "Bet420".into();
                data["cspNonce"] = nonce.into();
                data["assetVersion"] = self.asset_version.as_str().into();
                page(n, self.renderer.page(view, data, english, say.stamp()).await?, csp)
            }
        };
        let kept = if gone {
            self.sessions.end(&s, &db).await?;
            None
        } else {
            self.sessions.finish(&mut s, &db).await?
        };
        let reply = Reply { origin, id: Some(id.clone()), ..reply };
        let bare = reply.body.is_empty() && reply.location.is_none();
        let mut r = self.reply(h, reply, encoding, kept.as_ref(), (&quota.0, quota.1))?;
        // অচেনা সাইটের অনুরোধে ভাগাভাগির (CORS) কোনো হেডার নয়
        let strange = origin.is_none() && h.contains_key(header::ORIGIN);
        if strange {
            r.headers_mut().remove(header::ACCESS_CONTROL_ALLOW_CREDENTIALS);
        }
        if bare {
            r.headers_mut().remove(header::CONTENT_TYPE);
            r.headers_mut().remove(header::ETAG);
        }
        if strange || bare {
            let v = r.headers().get(header::VARY).and_then(|v| v.to_str().ok()).unwrap_or("").split(", ").filter(|p| !(strange && *p == "Origin") && !(bare && p.starts_with("Accept"))).collect::<Vec<_>>().join(", ");
            r.headers_mut().remove(header::VARY);
            if !v.is_empty() {
                r.headers_mut().insert(header::VARY, v.parse().ok()?);
            }
        }
        for (k, v) in headers {
            r.headers_mut().insert(k, v);
        }
        Some((r, told))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn addresses() {
        assert_eq!(fits("/a/:id/b", "/a/7/b/", true), Some(vec![("id".into(), "7".into())]));
        assert_eq!(fits("/a/:id", "/A/x%20y", true), Some(vec![("id".into(), "x y".into())]));
        assert!(fits("/a", "/ab", false).is_none() && fits("/a", "/a/b", true).is_none() && fits("/a", "/a/b", false).is_some());
        assert!(fits("/s{/:tab}", "/s", true).is_some() && fits("/s{/:tab}", "/s/x", true).is_some() && fits("/s{/:tab}", "/s/x/y", true).is_none());
        assert!(fits("/", "/", true).is_some() && fits("/", "/x", true).is_none());
    }
    #[test]
    fn the_table_is_readable() {
        assert!(TABLE["then"].as_array().unwrap().len() > 500);
    }
}

/// কোন ঠিকানা এখনো Rust-এর কেউ চেনে না, তার তালিকা (cargo test left -- --nocapture --ignored)
#[cfg(test)]
mod left {
    use super::*;
    #[test]
    #[ignore]
    fn left() {
        for p in TABLE["early"].as_array().unwrap() {
            let p = p.as_str().unwrap();
            if !crate::reads::known("post", p) && !crate::reads::known("get", p) {
                println!("early {p}");
            }
        }
        for e in TABLE["then"].as_array().unwrap() {
            let m = e["m"].as_str().unwrap();
            if m == "use" {
                continue;
            }
            for p in e["p"].as_array().unwrap() {
                let p: String = p.as_str().unwrap().split('/').map(|s| if s.starts_with(':') { if s.contains("token") { "abcdef0123456789abcdef" } else if s.contains("userId") || s.contains("matchId") || s.contains("Id") || s == ":id" { "7" } else { "sports" } } else { s }).collect::<Vec<_>>().join("/");
                if !crate::reads::known(m, &p) {
                    println!("{m} {p}");
                }
            }
        }
    }
}
