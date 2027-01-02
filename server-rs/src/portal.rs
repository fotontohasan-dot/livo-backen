//! এজেন্টের নিজের পাতা (routes/agentPortal.js, /ag/<লিংক>) আর এজেন্টের ইউজারদের লগইন (routes/agentUserLogin.js, /p/<লিংক>)।
//!
//! অচেনা লিংক বা রক্ষণাবেক্ষণ হলে None: কিছুই বদলায় না, turned.rs সাধারণ 404 বা রক্ষণাবেক্ষণের পাতা দেয়।
use base64::prelude::{Engine, BASE64_STANDARD};
use hyper::http::request::Parts;
use hyper::{header, HeaderMap, Method, Request, Response, StatusCode};
use livo_core::{js, password};
use serde_json::{json, Value};
use std::net::IpAddr;
use std::sync::Arc;
use tokio_postgres::Client;

use crate::accounts::{good_username, ip_key, Tally, Visit};
use crate::admin::{int, Viewer};
use crate::assets::accepted;
use crate::db::Noted;
use crate::desk::{cut, Desk, Done, Fields};
use crate::gateway::foreign;
use crate::limits::{Limit, Who, GUEST, USER};
use crate::pages::{plain, policies};
use crate::pg::{first, rows};
use crate::reads::{broken, Reads, Reply};
use crate::session::{is_english, now_ms, Open, Session, GUEST_MS, USER_MS};
use crate::texts::Texts;
use crate::Body;

/// agentLoginLimiter, agentCodeLimiter, userLoginLimiter: শুধু ব্যর্থগুলো গোনা হয়
const TRIES: Limit = Limit { max: 10, window: std::time::Duration::from_secs(900) };
/// পাসওয়ার্ড ঠিক হওয়ার পর কোড দেওয়ার সময়
const PENDING_MS: f64 = 600_000.0;
const COLS: &str = "id, username, link_code, user_link_code, balance, is_blocked, created_at, last_login_at";

#[derive(Clone, PartialEq, Debug)]
pub struct Place {
    what: &'static str,
    code: String,
    id: i32,
}
pub fn find(get: bool, path: &str) -> Option<Place> {
    let mut p = path.strip_prefix('/')?.split('/');
    let (area, code) = (p.next()?, p.next()?);
    (code.len() == 10 && code.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())).then_some(())?;
    let rest: Vec<&str> = p.collect();
    let id = crate::desk::number;
    let at = |what, id| Some(Place { what, code: code.into(), id });
    match (area, get, rest.as_slice()) {
        ("ag", true, []) => at("login", 0),
        ("ag", true, ["2fa"]) => at("code", 0),
        ("ag", true, ["panel"]) => at("panel", 0),
        ("ag", true, ["users", n]) => at("user", id(n)?),
        ("ag", false, ["login"]) => at("login", 0),
        ("ag", false, ["2fa"]) => at("code", 0),
        ("ag", false, ["logout"]) => at("logout", 0),
        ("ag", false, ["users"]) => at("add", 0),
        ("ag", false, ["users", n, deed]) => at(["credit", "debit", "block", "delete", "password"].into_iter().find(|d| d == deed)?, id(n)?),
        ("p", true, []) => at("member", 0),
        ("p", false, ["login"]) => at("member", 0),
        _ => None,
    }
}

/// একটা অনুরোধ; সেশন না থাকলে None
pub struct Caller<'a> {
    pub reads: &'a Reads,
    pub h: &'a HeaderMap,
    pub path: &'a str,
    /// ঠিকানায় গোপন লিংক আছে: পাতা no-referrer, তাই নিজের ফর্মেও Origin লুকানো থাকে
    pub secret: bool,
    pub origin: Option<&'a str>,
    /// ব্রাউজার Origin লুকিয়েছে (no-referrer পাতার নিজের ফর্ম)
    pub hidden: bool,
    pub open: Option<Open>,
    pub say: Arc<Texts>,
    pub english: bool,
    pub host: &'a str,
    pub proto: &'a str,
    pub quota: (&'static Limit, (u32, u64)),
    pub features: Value,
}
impl<'a> Caller<'a> {
    pub fn accept(&self) -> &'a str {
        self.h.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or("")
    }
    pub fn send(&self, reply: Reply<'a>, session: Option<&Session>) -> Option<Response<Body>> {
        let encoding = if reply.location.is_none() { accepted(self.h)? } else { None };
        let mut r = self.reads.reply(self.h, Reply { origin: self.origin, cache: Some("no-store, private"), ..reply }, encoding, session, self.quota)?;
        if self.hidden {
            foreign(&mut r);
        }
        if self.secret {
            r.headers_mut().insert(header::REFERRER_POLICY, header::HeaderValue::from_static("no-referrer"));
        }
        Some(r)
    }
    /// অন্য পাতায় পাঠানো; সেশনে যা বদলায় patch-এ, জমা বার্তা থাকলে মোছে
    pub async fn go(&mut self, to: String, mut patch: Value, db: &Client) -> Option<Response<Body>> {
        self.settle(&mut patch, db).await?;
        self.send(Reply::found(to, self.accept()), self.open.as_ref().map(|o| &o.session))
    }
    pub async fn settle(&mut self, patch: &mut Value, db: &Client) -> Option<()> {
        let Some(o) = &mut self.open else { return Some(()) };
        if !o.quiet() && patch["flash"].is_null() {
            patch["flash"] = json!({});
        }
        if patch.as_object().is_none_or(|p| p.is_empty()) {
            self.reads.sessions.touch(&o.session, db).await
        } else {
            self.reads.sessions.change(o, patch.clone(), db).await
        }
    }
    pub async fn page(&mut self, view: &'static str, own: Value, status: StatusCode, mut patch: Value, db: &Client) -> Option<Response<Body>> {
        let mut raw = [0u8; 40];
        getrandom::fill(&mut raw).ok()?;
        let nonce = BASE64_STANDARD.encode(&raw[..16]);
        let kept = self.open.as_ref().and_then(|o| o.session.csrf());
        let token = kept.map_or_else(|| raw[16..].iter().map(|b| format!("{b:02x}")).collect::<String>(), String::from);
        if kept.is_none() {
            patch["csrfSecret"] = token.as_str().into();
        }
        let notices = rows(db, "SELECT a.id, a.type, a.title_bn, a.title_en, a.message_bn, a.message_en, a.starts_at, a.expires_at, a.created_at FROM announcements a WHERE a.active = true AND a.starts_at <= NOW() AND (a.expires_at IS NULL OR a.expires_at > NOW()) AND (a.target_type = 'all') ORDER BY a.created_at DESC", &[]).await?;
        let flash = self.open.as_ref().map_or_else(|| json!({ "success": [], "error": [] }), |o| o.flash.clone());
        let mut data = json!({
            "assetVersion": self.reads.asset_version, "cspNonce": nonce, "baseUrl": format!("{}://{}", self.proto, self.host), "user": null, "success": flash["success"], "error": flash["error"], "siteName": "Bet420", "inApp": false,
            "communityLinks": self.reads.community, "currentPath": self.path, "canonicalPath": self.path, "currentPage": self.path.split('/').find(|p| !p.is_empty())?, "activeAnnouncements": notices, "$features": self.features, "csrfToken": token
        });
        data.as_object_mut()?.extend(own.as_object()?.clone());
        let html = self.reads.renderer.page(view, data, self.english, self.say.stamp()).await?;
        let csp = policies(&nonce, &self.reads.images.get(db).await?, self.host, self.reads.production);
        if self.open.is_none() {
            let session = self.reads.sessions.guest(db, Some(&token), &json!({})).await?;
            self.open = Some(Open { session, flash: json!({}), sess: json!({}) });
        } else {
            self.settle(&mut patch, db).await?;
        }
        self.send(Reply { status, content_type: "text/html; charset=utf-8", conditional: status == StatusCode::OK, csp: Some(csp), ..Reply::json(html.into()) }, self.open.as_ref().map(|o| &o.session))
    }

    pub fn seal(&self, key: &str) -> Value {
        self.open.as_ref().map(|o| o.sess[key].clone()).unwrap_or_default()
    }
    /// এই লিংকের লগইন করা এজেন্ট। দ্বিতীয়টা true হলে পুরনো চিহ্নটা মুছতে হবে
    async fn agent(&self, code: &str, db: &Client) -> Option<(Value, bool)> {
        let s = self.seal("agent");
        if s["code"] != code {
            return Some((Value::Null, false));
        }
        let a = first(db, &format!("SELECT {COLS}, session_version FROM agents WHERE id = $1 AND deleted_at IS NULL"), &[&i32::try_from(s["id"].as_i64()?).ok()?]).await?;
        let good = a.is_object() && a["is_blocked"] == false && a["session_version"] == s["sv"] && a["link_code"] == s["code"];
        Some(if good { (a, false) } else { (Value::Null, true) })
    }
    fn pending(&self, code: &str) -> Option<Value> {
        Some(self.seal("agentPending")).filter(|p| p["code"] == code && now_ms() - p["at"].as_f64().unwrap_or(0.0) < PENDING_MS)
    }
    /// আগে চালু না থাকলে QR; এই লগইনের সিক্রেট একবারই তৈরি হয়। ভেতরের None = এজেন্ট নেই বা ব্লক
    async fn setup(&self, p: &Value, patch: &mut Value, db: &Client) -> Option<Option<Value>> {
        let state = first(db, "SELECT totp_enabled FROM agents WHERE id = $1 AND deleted_at IS NULL AND is_blocked = false", &[&i32::try_from(p["id"].as_i64()?).ok()?]).await?;
        if state.is_null() {
            return Some(None);
        }
        if state["totp_enabled"] == true {
            return Some(Some(Value::Null));
        }
        let secret = match p["secret"].as_str() {
            Some(s) => s.to_string(),
            None => {
                let s = crate::qr::secret()?;
                let mut p = p.clone();
                p["secret"] = s.as_str().into();
                patch["agentPending"] = p;
                s
            }
        };
        Some(Some(json!({ "base32": secret, "qrDataUrl": crate::qr::image(&secret, p["username"].as_str()?)? })))
    }
    fn user_link(&self, agent: &Value) -> Option<String> {
        Some(format!("{}/p/{}", self.reads.base_url(self.proto, self.host)?, agent["user_link_code"].as_str()?))
    }
}
const GONE: fn() -> Value = || json!({ "agent": null, "agentPending": null });

impl Reads {
    /// GET আর POST-এ একই শুরু
    pub async fn caller<'a>(&'a self, h: &'a HeaderMap, path: &'a str, secret: bool, ip: IpAddr, posted: bool, db: &Client) -> Option<Caller<'a>> {
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        ip_key(ip)?;
        // এই পাতাগুলো no-referrer, তাই নিজের ফর্মেও ব্রাউজার "Origin: null" পাঠায় (app.js CODE_URL_PATHS)
        let hidden = secret && posted && text("origin")? == "null" && text("sec-fetch-site")? == "same-origin";
        let origin = if hidden { None } else { self.same_origin(h)? };
        let open = self.sessions.load_open(h, db).await?;
        let switches = self.switches(db).await?;
        (!switches.maintenance || !secret).then_some(())?;
        let english = is_english(open.as_ref().map(|o| &o.session), h);
        let proto = text("x-forwarded-proto")?.split(',').next().map(str::trim).filter(|p| !p.is_empty()).unwrap_or("http");
        let quota = match open.as_ref().and_then(|o| o.sess["user"]["id"].as_i64()).and_then(|n| i32::try_from(n).ok()) {
            Some(user) => (&USER, self.general.hit(Who::User(user), &USER)?),
            None => (&GUEST, self.general.hit(Who::ip(ip), &GUEST)?),
        };
        Some(Caller { reads: self, h, path, secret, origin, hidden, open, say: self.texts.get(english)?, english, host: text("host")?, proto, quota, features: json!(switches.features) })
    }

    pub async fn portal<B>(&self, req: &Request<B>, ip: IpAddr) -> Option<Response<Body>> {
        let path = req.uri().path();
        let place = (req.method() == Method::GET).then(|| find(true, path))??;
        let known: &[&str] = match place.what {
            "panel" => &["view"],
            "user" => &["tab", "status", "quick", "from", "to", "all"],
            _ => &[],
        };
        let query = plain(req.uri().query(), known);
        let db = self.db.get().await?;
        let mut c = self.caller(req.headers(), path, true, ip, false, &db).await?;
        let home = format!("/ag/{}", place.code);
        if place.what == "member" {
            let owner: i32 = db.query_opt("SELECT id FROM agents WHERE user_link_code = $1 AND deleted_at IS NULL", &[&place.code]).await.noted()??.try_get(0).noted()?;
            // এই এজেন্টেরই ইউজার আগে থেকে লগইন করা
            if let Some(user) = c.seal("user")["id"].as_i64().and_then(|n| i32::try_from(n).ok()) {
                if first(&**db, "SELECT 1 AS x FROM users WHERE id = $1 AND agent_id = $2", &[&user, &owner]).await?.is_object() {
                    return c.go("/".into(), json!({}), &db).await;
                }
            }
            return c.page("agent/user-login", json!({ "code": place.code, "error": null, "username": "" }), StatusCode::OK, json!({}), &db).await;
        }
        db.query_opt("SELECT 1 FROM agents WHERE link_code = $1 AND deleted_at IS NULL", &[&place.code]).await.noted()??;
        if place.what == "code" {
            let Some(p) = c.pending(&place.code) else { return c.go(home, json!({}), &db).await };
            let mut patch = json!({});
            return match c.setup(&p, &mut patch, &db).await? {
                None => c.go(home, patch, &db).await,
                Some(setup) => c.page("agent/2fa", json!({ "code": place.code, "setup": setup, "error": null }), StatusCode::OK, patch, &db).await,
            };
        }
        let (agent, stale) = c.agent(&place.code, &db).await?;
        let patch = if stale { GONE() } else { json!({}) };
        if place.what == "login" {
            return if agent.is_null() { c.page("agent/login", json!({ "code": place.code, "error": null, "username": "" }), StatusCode::OK, patch, &db).await } else { c.go(format!("{home}/panel"), patch, &db).await };
        }
        if agent.is_null() {
            return c.go(home, patch, &db).await;
        }
        let (id, link) = (i32::try_from(int(&agent["id"])?).ok()?, c.user_link(&agent)?);
        if place.what == "user" {
            let u = first(&**db, "SELECT id, username, coins, COALESCE(is_banned, false) AS is_banned, created_at, last_login FROM users WHERE id = $1 AND agent_id = $2", &[&place.id, &id]).await?;
            if u.is_null() {
                let flash = json!({ "flash": { "error": [c.say.get("agent_err_user_not_found")] } });
                return c.go(format!("{home}/panel"), flash, &db).await;
            }
            let h = crate::member::bets(&db, &query, &self.business_tz, place.id, 100).await?;
            let tx = rows(&**db, "SELECT amount, type, created_at FROM coin_transactions WHERE user_id = $1 AND type IN ('agent_credit','agent_debit') ORDER BY created_at DESC, id DESC LIMIT 100", &[&place.id]).await?;
            return c.page("agent/user", json!({ "code": place.code, "agent": agent, "u": u, "h": h, "tx": tx, "userLink": link }), StatusCode::OK, patch, &db).await;
        }
        let view = query.get("view").and_then(|v| ["users", "create", "link", "history", "ledger", "summary"].into_iter().find(|k| k == v)).unwrap_or("users");
        let ledger = rows(
            &**db,
            "SELECT l.id, l.kind, l.amount, l.balance_after, l.note, l.created_at, l.user_id, u.username AS user_username FROM agent_ledger l LEFT JOIN users u ON u.id = l.user_id
              WHERE l.agent_id = $1 AND (NOT $2 OR l.kind IN ('user_credit', 'user_debit')) ORDER BY l.created_at DESC, l.id DESC LIMIT 300",
            &[&id, &(view == "history")],
        )
        .await?;
        let t = first(&**db, "SELECT COALESCE(SUM(amount) FILTER (WHERE kind = 'admin_credit'), 0)::float8 AS a, COALESCE(SUM(amount) FILTER (WHERE kind = 'admin_debit'), 0)::float8 AS b FROM agent_ledger WHERE agent_id = $1", &[&id]).await?;
        let users = rows(
            &**db,
            "SELECT u.id, u.username, u.coins, COALESCE(u.is_banned, false) AS is_banned, u.created_at, u.last_login,
                    COALESCE(SUM(l.amount) FILTER (WHERE l.kind = 'user_credit'), 0) AS given, COALESCE(SUM(l.amount) FILTER (WHERE l.kind = 'user_debit'), 0) AS taken
               FROM users u LEFT JOIN agent_ledger l ON l.user_id = u.id AND l.agent_id = u.agent_id WHERE u.agent_id = $1 AND u.deleted_at IS NULL GROUP BY u.id ORDER BY u.id DESC",
            &[&id],
        )
        .await?;
        c.page("agent/panel", json!({ "code": place.code, "agent": agent, "view": view, "ledger": ledger, "totals": { "fromAdmin": t["a"], "toAdmin": t["b"] }, "users": users, "userLink": link }), StatusCode::OK, patch, &db).await
    }

    pub async fn gate(&self, place: Place, req: &Parts, body: &[u8], ip: IpAddr) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let f = Fields::read(text("content-type")?, body)?;
        let mut db = self.db.get().await?;
        let mut c = self.caller(h, req.uri.path(), true, ip, true, &db).await?;
        let given = Some(f.text("_csrf")?).filter(|t| !t.is_empty()).unwrap_or(text("x-csrf-token")?);
        self.sessions.csrf_ok(&c.open.as_ref()?.session, given).then_some(())?;
        let home = format!("/ag/{}", place.code);
        let lang = c.open.as_ref()?.session.lang().map(String::from);
        let start = |mut sess: Value| {
            if let Some(l) = &lang {
                sess["lang"] = l.as_str().into();
            }
            sess
        };
        match place.what {
            "logout" => return c.go(home, GONE(), &db).await,
            "login" => {
                db.query_opt("SELECT 1 FROM agents WHERE link_code = $1 AND deleted_at IS NULL", &[&place.code]).await.noted()??;
                let tally = Tally::add(&db, vec![format!("rl:agentlogin:{}:{}", ip_key(ip)?.strip_prefix("ip:")?, place.code)]).await?;
                let (hits, reset) = tally.hits[0];
                c.quota = (&TRIES, (TRIES.max.saturating_sub(hits as u32), reset));
                let done = async {
                    if hits > TRIES.max as i32 {
                        let own = json!({ "code": place.code, "username": "", "error": c.say.get("agent_err_rate_limited") });
                        return c.page("agent/login", own, StatusCode::TOO_MANY_REQUESTS, json!({}), &db).await.map(|r| (r, true));
                    }
                    let name = js::trim(f.text("username")?);
                    let row = if name.is_empty() { None } else { db.query_opt("SELECT id, username::text, password_hash::text, is_blocked, session_version FROM agents WHERE link_code = $1 AND LOWER(username) = LOWER($2) AND deleted_at IS NULL", &[&place.code, &name]).await.noted()? };
                    let stored: Option<String> = row.as_ref().and_then(|r| r.try_get(2).noted());
                    let same = self.accounts.matches(f.text("password")?, stored).await?;
                    let wrong = match &row {
                        Some(r) if same => r.try_get::<_, bool>(3).noted()?.then_some("agent_err_blocked"),
                        _ => Some("agent_err_bad_login"),
                    };
                    if let Some(key) = wrong {
                        let own = json!({ "code": place.code, "error": c.say.get(key), "username": cut(f.text("username")?, 20)? });
                        return c.page("agent/login", own, StatusCode::UNAUTHORIZED, json!({}), &db).await.map(|r| (r, true));
                    }
                    let r = row?;
                    let pending = json!({ "id": r.try_get::<_, i32>(0).noted()?, "code": place.code, "sv": r.try_get::<_, i32>(4).noted()?, "username": r.try_get::<_, String>(1).noted()?, "at": now_ms() as i64 });
                    let tx = db.transaction().await.noted()?;
                    let fresh = self.sessions.fresh(&tx, c.open.as_ref()?.session.sid(), start(json!({ "agentPending": pending })), GUEST_MS).await?;
                    tx.commit().await.noted()?;
                    Some((c.send(Reply::found(format!("{home}/2fa"), c.accept()), Some(&fresh)).unwrap_or_else(broken), false))
                }
                .await;
                return counted(done, &tally, &db).await;
            }
            "code" => {
                db.query_opt("SELECT 1 FROM agents WHERE link_code = $1 AND deleted_at IS NULL", &[&place.code]).await.noted()??;
                let Some(p) = c.pending(&place.code) else { return c.go(home, json!({}), &db).await };
                let id = i32::try_from(p["id"].as_i64()?).ok()?;
                let tally = Tally::add(&db, vec![format!("rl:agent2fa:agent:{id}")]).await?;
                let (hits, reset) = tally.hits[0];
                c.quota = (&TRIES, (TRIES.max.saturating_sub(hits as u32), reset));
                let done = async {
                    if hits > TRIES.max as i32 {
                        let own = json!({ "code": place.code, "setup": null, "error": c.say.get("agent_err_rate_limited") });
                        return c.page("agent/2fa", own, StatusCode::TOO_MANY_REQUESTS, json!({}), &db).await.map(|r| (r, true));
                    }
                    let mut patch = json!({});
                    let Some(setup) = c.setup(&p, &mut patch, &db).await? else { return c.go(home.clone(), patch, &db).await.map(|r| (r, false)) };
                    let code = js::trim(f.text("token")?);
                    let tx = db.transaction().await.noted()?;
                    let good = if setup.is_null() {
                        crate::totp::spend(&tx, "agents", id, code).await.is_some()
                    } else {
                        let secret = p["secret"].as_str().unwrap_or("");
                        match crate::totp::step_of(secret, code, (now_ms() / 1000.0) as i64) {
                            Some(step) => {
                                let sealed = crate::settings::seal(secret)?;
                                tx.execute("UPDATE agents SET totp_secret = $2, totp_enabled = true, totp_last_used_step = $3 WHERE id = $1 AND totp_enabled = false AND deleted_at IS NULL AND is_blocked = false", &[&id, &sealed, &step]).await.noted()? == 1
                            }
                            None => false,
                        }
                    };
                    if !good {
                        tx.rollback().await.noted()?;
                        let own = json!({ "code": place.code, "setup": setup, "error": c.say.get("admin_2fa_code_invalid") });
                        return c.page("agent/2fa", own, StatusCode::UNAUTHORIZED, patch, &db).await.map(|r| (r, true));
                    }
                    let fresh = self.sessions.fresh(&tx, c.open.as_ref()?.session.sid(), start(json!({ "agent": { "id": id, "code": p["code"], "sv": p["sv"] } })), USER_MS).await?;
                    tx.execute("UPDATE agents SET last_login_at = NOW() WHERE id = $1", &[&id]).await.noted()?;
                    if tx.commit().await.noted().is_none() {
                        // কোড খরচ হয়েছে কি না জানা নেই
                        return Some((broken(), false));
                    }
                    Some((c.send(Reply::found(format!("{home}/panel"), c.accept()), Some(&fresh)).unwrap_or_else(broken), false))
                }
                .await;
                return counted(done, &tally, &db).await;
            }
            "member" => {
                db.query_opt("SELECT 1 FROM agents WHERE user_link_code = $1 AND deleted_at IS NULL", &[&place.code]).await.noted()??;
                let tally = Tally::add(&db, vec![format!("rl:agentuserlogin:{}:{}", ip_key(ip)?.strip_prefix("ip:")?, place.code)]).await?;
                let (hits, reset) = tally.hits[0];
                c.quota = (&TRIES, (TRIES.max.saturating_sub(hits as u32), reset));
                let done = async {
                    if hits > TRIES.max as i32 {
                        let own = json!({ "code": place.code, "username": "", "error": c.say.get("agent_err_rate_limited") });
                        return c.page("agent/user-login", own, StatusCode::TOO_MANY_REQUESTS, json!({}), &db).await.map(|r| (r, true));
                    }
                    let name = js::trim(f.text("username")?);
                    let u = if name.is_empty() {
                        Value::Null
                    } else {
                        first(
                            &**db,
                            "SELECT u.id, u.username, u.email, u.phone, u.avatar, u.role, u.coins, u.demo_balance, u.email_verified, COALESCE(u.is_banned, false) AS is_banned,
                                    u.password::text AS pw, a.is_blocked AS shut, u.deleted_at IS NOT NULL AS gone, COALESCE(u.must_reset_password, false) AS renew
                               FROM users u JOIN agents a ON a.id = u.agent_id WHERE a.user_link_code = $1 AND LOWER(u.username) = LOWER($2)",
                            &[&place.code, &name],
                        )
                        .await?
                    };
                    let stored = u["pw"].as_str().map(String::from);
                    let same = self.accounts.matches(f.text("password")?, stored).await?;
                    let wrong = if !same || u["gone"] == true || u["role"] == "admin" { Some("agent_err_bad_login") } else { (u["is_banned"] == true || u["shut"] == true).then_some("agent_err_blocked") };
                    if let Some(key) = wrong {
                        let own = json!({ "code": place.code, "error": c.say.get(key), "username": cut(f.text("username")?, 20)? });
                        return c.page("agent/user-login", own, StatusCode::UNAUTHORIZED, json!({}), &db).await.map(|r| (r, true));
                    }
                    let user = i32::try_from(int(&u["id"])?).ok()?;
                    let mut shown = u.as_object()?.clone();
                    for k in ["pw", "shut", "gone", "renew"] {
                        shown.shift_remove(k);
                    }
                    let o = c.open.as_ref()?;
                    let v = Visit { reads: self, req, ip, agent: text("user-agent")?, fingerprint: Some(text("x-device-fingerprint")?).filter(|v| !v.is_empty()), origin: c.origin, session: o.session.clone(), texts: c.say.clone() };
                    let tx = db.transaction().await.noted()?;
                    let renew = u["renew"] == true;
                    let mut sess = json!({ "user": shown });
                    if renew {
                        sess["flash"] = json!({ "error": [c.say.get("auth_password_reset_required")] });
                    }
                    let fresh = v.start(&tx, user, start(sess)).await?;
                    tx.commit().await.noted()?;
                    v.greet(user, &fresh).await;
                    Some((c.send(Reply { cookies: v.keepsakes(&fresh), ..Reply::found(if renew { "/profile/security/login-password" } else { "/" }.into(), c.accept()) }, Some(&fresh.session)).unwrap_or_else(broken), false))
                }
                .await;
                return counted(done, &tally, &db).await;
            }
            _ => {}
        }

        // প্যানেলের কাজ
        db.query_opt("SELECT 1 FROM agents WHERE link_code = $1 AND deleted_at IS NULL", &[&place.code]).await.noted()??;
        let (agent, stale) = c.agent(&place.code, &db).await?;
        if agent.is_null() {
            return c.go(home, if stale { GONE() } else { json!({}) }, &db).await;
        }
        let me = i32::try_from(int(&agent["id"])?).ok()?;
        let nobody = Viewer { boss: false, top: false, permissions: json!({}) };
        let say = c.say.clone();
        let tx = db.transaction().await.noted()?;
        let no = std::sync::OnceLock::new();
        let desk = Desk { no: &no, factor: "", came: ("", ""), tx: &tx, me, name: "AGENT", who: &nobody, f: &f, say: &say, back: None, html: Some(true), site: None, tz: &self.business_tz, ip: ip.to_string(), accounts: &self.accounts, languages: &self.texts, caller: None, jobs: None };
        let served = desk.serve(&place, &home).await.unwrap_or_else(|| {
            let to = match place.what {
                "add" => format!("{home}/panel?view=create"),
                "password" => format!("{home}/users/{}", place.id),
                _ => format!("{home}/panel"),
            };
            Err(("agent_err_generic", to))
        });
        let done = match served {
            Ok(done) => {
                if tx.commit().await.noted().is_none() {
                    return Some(broken());
                }
                done
            }
            Err((key, to)) => {
                tx.rollback().await.noted()?;
                return c.go(to, json!({ "flash": { "error": [say.get(key)] } }), &db).await;
            }
        };
        for l in &done.log {
            crate::panel::log(&db, None, l.system.as_deref().unwrap_or("AGENT"), l.action, &l.details, None, l.only).await;
        }
        if !done.jobs.is_empty() {
            let what = json!({ "kind": "edited", "what": "admin", "ip": ip.to_string(), "agent": text("user-agent").unwrap_or(""), "jobs": done.jobs });
            if crate::back::account(what.clone()).await.is_none() {
                crate::back::told(what);
            }
        }
        let message = done.flash.as_ref().map(|(k, m)| json!({ "flash": { *k: [m] } })).unwrap_or_else(|| json!({}));
        Some(c.go(done.to, message, &db).await.unwrap_or_else(broken))
    }
}
/// (উত্তর, ব্যর্থ): ব্যর্থ হলেই শুধু গোনা থাকে
pub async fn counted(done: Option<(Response<Body>, bool)>, tally: &Tally, db: &Client) -> Option<Response<Body>> {
    if done.as_ref().is_none_or(|(_, failed)| !failed) {
        tally.undo(db).await;
    }
    done.map(|(r, _)| r)
}

/// এজেন্টের হাত শুধু সাধারণ ইউজারে, কর্মীতে নয়
macro_rules! plain {
    () => {
        " AND COALESCE(role, 'user') = 'user' AND COALESCE(role_key, '') = ''"
    };
}
/// ভুলের বার্তা ও কোথায় ফিরবে
type Refused = (&'static str, String);
impl Desk<'_> {
    /// services/agents.js: নিজের ইউজার বানানো, টাকা দেওয়া-নেওয়া, ব্লক, মোছা, পাসওয়ার্ড। None = নিশ্চিত নয়, turned.rs দেখবে
    async fn serve(&self, place: &Place, home: &str) -> Option<Result<Done, Refused>> {
        let (me, id, f) = (self.me, place.id, self.f);
        let panel = format!("{home}/panel");
        let missing = || Some(Err(("agent_err_user_not_found", format!("{home}/panel"))));
        let policy = |name: &str, plain: &str| match password::validate(&json!({ "password": plain, "own": [name], "minLength": 8, "minLengthReason": "agent_password_min_length" })) {
            v if v["valid"] == true => Some(None),
            v => ["agent_password_min_length", "auth_password_common", "auth_password_own_identity"].into_iter().find(|k| v["reason"] == *k).map(Some),
        };
        let twice = |back: &str| (f.text("password") != f.text("confirmPassword")).then(|| ("agent_err_password_mismatch", back.to_string()));
        Some(Ok(match place.what {
            "add" => {
                let back = format!("{home}/panel?view=create");
                if let Some(e) = twice(&back) {
                    return Some(Err(e));
                }
                let (name, plain) = (js::trim(f.text("username")?), f.text("password")?);
                if !good_username(name) {
                    return Some(Err(("agent_err_username_format", back)));
                }
                if let Some(key) = policy(name, plain)? {
                    return Some(Err((key, back)));
                }
                if !self.row("SELECT 1 AS x FROM users WHERE LOWER(username) = LOWER($1)", &[&name]).await?.is_null() {
                    return Some(Err(("agent_err_username_taken", back)));
                }
                let hash = self.accounts.hash(plain).await?;
                let r = self.row("INSERT INTO users (username, password, role, coins, agent_id, password_changed_at, created_at) VALUES ($1, $2, 'user', 0, $3, NOW(), NOW()) RETURNING id", &[&name, &hash, &me]).await?;
                Done::to(format!("{home}/users/{}", int(&r["id"])?)).say(self.say.get("agent_user_created"))
            }
            "credit" | "debit" => {
                let give = place.what == "credit";
                let amount = match f.raw("amount") {
                    Value::Null => f64::NAN,
                    v => js::number(js::trim(&js::string(v))),
                };
                if amount.fract() != 0.0 || !(1.0..=10_000_000.0).contains(&amount) {
                    return Some(Err(("validate_invalid_amount", panel)));
                }
                let amount = amount as i32;
                let a = self.row("SELECT is_blocked, balance >= $2::int AS enough FROM agents WHERE id = $1 FOR UPDATE", &[&me, &amount]).await?;
                if a.is_null() || a["is_blocked"] == true {
                    return Some(Err((if a.is_null() { "agent_err_not_found" } else { "agent_err_blocked" }, panel)));
                }
                let u = self.row("SELECT coins >= $3::int AS enough FROM users WHERE id = $1 AND agent_id = $2 FOR UPDATE", &[&id, &me, &amount]).await?;
                if u.is_null() {
                    return missing();
                }
                if (if give { &a } else { &u })["enough"] != true {
                    return Some(Err((if give { "agent_err_insufficient_own" } else { "agent_err_user_insufficient" }, panel)));
                }
                let (mine, theirs) = if give { (-amount, amount) } else { (amount, -amount) };
                let after = self.row("UPDATE agents SET balance = balance + $2::int WHERE id = $1 RETURNING balance", &[&me, &mine]).await?;
                (self.run("UPDATE users SET coins = coins + $2::int WHERE id = $1", &[&id, &theirs]).await? == 1).then_some(())?;
                let (kind, about, entry, done) = if give { ("agent_credit", "এজেন্ট ব্যালেন্স দিয়েছেন", "user_credit", "agent_user_credit_done") } else { ("agent_debit", "এজেন্ট ব্যালেন্স নিয়েছেন", "user_debit", "agent_user_debit_done") };
                self.run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::int, $3, $4)", &[&id, &theirs, &kind, &about]).await?;
                self.run("INSERT INTO agent_ledger (agent_id, kind, amount, balance_after, user_id) VALUES ($1, $2, $3::int, $4::text::numeric, $5)", &[&me, &entry, &amount, &after["balance"].as_str()?, &id]).await?;
                Done::to(panel).say(self.say.get(done))
            }
            "block" => {
                let shut = f.text("blocked")? == "1";
                let sql = if shut {
                    concat!("UPDATE users SET banned_by_agent = (is_banned IS NOT TRUE OR banned_by_agent), is_banned = true WHERE id = $1 AND agent_id = $2 AND deleted_at IS NULL", plain!())
                } else {
                    "UPDATE users SET is_banned = false, banned_by_agent = false WHERE id = $1 AND agent_id = $2 AND deleted_at IS NULL AND (is_banned IS NOT TRUE OR banned_by_agent)"
                };
                if self.run(sql, &[&id, &me]).await? == 0 {
                    let known = !self.row("SELECT 1 AS x FROM users WHERE id = $1 AND agent_id = $2", &[&id, &me]).await?.is_null();
                    return Some(Err((if known { "agent_err_banned_by_admin" } else { "agent_err_user_not_found" }, panel)));
                }
                let done = Done::to(panel).say(self.say.get(if shut { "agent_user_blocked_done" } else { "agent_user_unblocked_done" })).job(json!(["forget", [id]]));
                if shut { self.oust(id, done).await? } else { done }
            }
            "delete" => {
                if self.run(concat!("UPDATE users SET deleted_at = NOW(), is_banned = true WHERE id = $1 AND agent_id = $2 AND deleted_at IS NULL", plain!()), &[&id, &me]).await? == 0 {
                    return missing();
                }
                self.oust(id, Done::to(panel).say(self.say.get("agent_user_deleted_done")).job(json!(["forget", [id]]))).await?
            }
            "password" => {
                let back = format!("{home}/users/{id}");
                if let Some(e) = twice(&back) {
                    return Some(Err(e));
                }
                let u = self.row(concat!("SELECT username FROM users WHERE id = $1 AND agent_id = $2", plain!()), &[&id, &me]).await?;
                if u.is_null() {
                    return Some(Err(("agent_err_user_not_found", back)));
                }
                // PIN ৬ অঙ্কের আর পাসওয়ার্ড অন্তত ৮ অক্ষরের, তাই দুটো এক হয় না
                let plain = f.text("password")?;
                if let Some(key) = policy(u["username"].as_str()?, plain)? {
                    return Some(Err((key, back)));
                }
                let hash = self.accounts.hash(plain).await?;
                self.run("UPDATE users SET password = $3, password_changed_at = NOW(), password_reset_at = clock_timestamp(), reset_token = NULL, reset_token_expiry = NULL, must_reset_password = false, password_unusable = false WHERE id = $1 AND agent_id = $2", &[&id, &me, &hash]).await?;
                self.oust(id, Done::to(back).say(self.say.get("agent_password_done"))).await?
            }
            _ => return None,
        }))
    }
    /// ইউজারের সব ডিভাইস থেকে লগআউট
    async fn oust(&self, id: i32, done: Done) -> Option<Done> {
        let sids = self.sign_off(id).await?;
        let done = if sids.is_empty() { done } else { done.system("AGENT", "ALL_OTHER_SESSIONS_REVOKED", format!("ইউজার #{id} — {}টি অন্য ডিভাইস থেকে লগআউট করা হয়েছে", sids.len())) };
        Some(done.job(json!(["gone", sids])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        let at = |get, p: &str| find(get, p).map(|x| (x.what, x.id));
        assert_eq!((at(true, "/ag/abcdefgh23"), at(true, "/ag/abcdefgh23/users/7"), at(false, "/ag/abcdefgh23/users/7/credit"), at(false, "/p/abcdefgh23/login")), (Some(("login", 0)), Some(("user", 7)), Some(("credit", 7)), Some(("member", 0))));
        for p in ["/ag/ABCDEFGH23", "/ag/short", "/ag/abcdefgh23/users/7x", "/ag/abcdefgh23/x", "/p/abcdefgh23/panel", "/ag"] {
            assert_eq!(at(true, p), None, "{p}");
        }
        assert_eq!(at(false, "/ag/abcdefgh23/users/7/promote"), None);
    }
}
