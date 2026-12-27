//! অ্যাডমিনের লগইন, দ্বিতীয় ধাপ, বাধ্যতামূলক 2FA চালু ও লগআউট (routes/admin.js)।
//!
//! পাসওয়ার্ড ঠিক হলেও কোড ছাড়া কোনো অ্যাডমিন-সেশন তৈরি হয় না। ভুলের উত্তর এখানেই; অডিট, ঠিকানা ব্লক ও Telegram Node করে (jobs)।
//! সীমা পেরোনো, Argon2 hash বা অস্বাভাবিক সেশনে None: কিছুই বদলায় না, Node মেটায়।
use hyper::http::request::Parts;
use hyper::{Method, Request, Response, StatusCode};
use livo_core::js;
use serde_json::{json, Value};
use std::net::IpAddr;
use std::sync::Arc;
use tokio_postgres::Client;

use crate::accounts::{ip_key, random_hex, Id, Tally};
use crate::assets::accepted;
use crate::db::Noted;
use crate::desk::{Fields, STEP};
use crate::limits::{Limit, Who, USER};
use crate::panel::{local, log};
use crate::pg::first;
use crate::portal::Caller;
use crate::proxy::Node;
use crate::reads::{broken, small_and_plain, Reads, Reply};
use crate::session::{is_english, now_ms, Admin, Open, ADMIN_MS};
use crate::Body;

/// adminLoginLimiter ও strict2FALimiter
const TRIES: Limit = Limit { max: 8, window: std::time::Duration::from_secs(900) };
/// app.js loginIpCeilingLimiter, loginLimiter ও loginSoftChain; দুই ধাপেই চলে
const PER_IP: i32 = 100;
const PER_PAIR: i32 = 10;
const SOFT: i32 = 8;
const PENDING_MS: f64 = 600_000.0;
const WRONG: i64 = 5;
const VERIFY: &str = "/admin/2fa/mandatory-setup/verify";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    Login,
    Code,
    Enroll,
    Logout,
    Confirm,
    Setup,
    Seen,
    Disable,
}
pub fn find(path: &str) -> Option<Step> {
    Some(match path {
        "/admin/login" => Step::Login,
        "/admin/login/2fa" => Step::Code,
        VERIFY => Step::Enroll,
        "/admin/logout" => Step::Logout,
        "/admin/2fa/confirm" => Step::Confirm,
        "/admin/2fa/setup/verify" => Step::Setup,
        "/admin/2fa/backup-codes/acknowledge" => Step::Seen,
        "/admin/2fa/disable" => Step::Disable,
        _ => return None,
    })
}

/// utils/adminPending.js: পাসওয়ার্ড বদলালে আধা-শেষ লগইন বাতিল হয়
pub async fn mark(hash: &str, salt: &str) -> Option<String> {
    let (hash, salt) = (hash.to_string(), salt.to_string());
    tokio::task::spawn_blocking(move || {
        let mut out = [0u8; 32];
        scrypt::scrypt(hash.as_bytes(), salt.as_bytes(), &scrypt::Params::new(14, 8, 1, 32).ok()?, &mut out).ok()?;
        Some(out.iter().map(|b| format!("{b:02x}")).collect())
    })
    .await
    .ok()?
}
const CLEAR: fn() -> Value = || json!({ "pending2FA": null, "pendingEnrollment": null, "pendingEnrollmentSecret": null });

/// মেয়াদের ভেতরের ধাপ; মেয়াদ শেষ হলে সব চিহ্ন মোছার patch-সহ Null
fn pending(c: &Caller<'_>, key: &str) -> (Value, Value) {
    let late = |k: &str| {
        let p = c.seal(k);
        !p.is_null() && !p["at"].as_f64().is_some_and(|at| now_ms() - at < PENDING_MS)
    };
    if late("pending2FA") || late("pendingEnrollment") { (Value::Null, CLEAR()) } else { (c.seal(key), json!({})) }
}
/// ধাপ শুরুর সময়কার অ্যাকাউন্ট এখনো আছে, আর পাসওয়ার্ড একই
async fn same(p: &Value, u: &Value) -> Option<bool> {
    let (Some(hash), Some(salt)) = (u["password"].as_str(), p["salt"].as_str()) else { return Some(false) };
    Some(mark(hash, salt).await? == p["pw"].as_str().unwrap_or(""))
}

struct Told<'a> {
    node: &'a Arc<Node>,
    gateway: &'a str,
    ip: IpAddr,
    agent: &'a str,
}
impl Told<'_> {
    /// অডিট, Telegram ইত্যাদি Node-এ; সে না ধরলে পরে আবার
    async fn say(&self, id: Option<i32>, name: &str, jobs: Value) {
        let what = json!({ "kind": "edited", "what": "admin", "request": crate::reads::request_id().and_then(|r| r.to_str().ok().map(String::from)), "admin": { "id": id, "username": name }, "ip": self.ip.to_string(), "agent": self.agent, "jobs": jobs });
        if self.node.account(self.gateway, what.clone()).await.is_none() {
            self.node.told(self.gateway, what);
        }
    }
    fn device(&self) -> String {
        self.agent.chars().take(120).collect()
    }
}
fn audit(action: &str, category: &str, risk: &str, details: Value) -> Value {
    json!(["audit", { "action": action, "category": category, "status": "failure", "riskLevel": risk, "details": details }])
}
fn strike(reason: &str, detail: String, path: &str) -> Value {
    json!(["strike", { "reason": reason, "severity": "medium", "detail": detail, "path": path }])
}
fn alert(icon: &str, title: &str, fields: Value) -> Value {
    json!(["alert", { "icon": icon, "title": title, "fields": fields }])
}
fn setup(secret: &str, name: &str, error: Value, enroll: bool) -> Option<Value> {
    let mut v = json!({ "alreadyEnabled": false, "qrDataUrl": crate::qr::image(secret, name)?, "base32": secret, "error": error });
    if enroll {
        v["formAction"] = VERIFY.into();
        v["mandatory"] = true.into();
    }
    Some(v)
}

impl Reads {
    pub async fn entry<B>(&self, req: &Request<B>, ip: IpAddr) -> Option<Response<Body>> {
        let path = req.uri().path();
        (*req.method() == Method::GET && matches!(path, "/admin/login" | "/admin/login/2fa" | "/admin/2fa/mandatory-setup") && small_and_plain(req)).then_some(())?;
        let db = self.db.get().await?;
        let mut c = self.caller(req.headers(), path, false, ip, false, &db).await?;
        if path == "/admin/login" {
            let (_, patch) = pending(&c, "");
            return c.page("admin/login", json!({ "error": null }), StatusCode::OK, patch, &db).await;
        }
        let login = || "/admin/login".to_string();
        if path == "/admin/login/2fa" {
            let (p, patch) = pending(&c, "pending2FA");
            if p.is_null() {
                return c.go(login(), patch, &db).await;
            }
            return c.page("admin/2fa-verify", json!({ "error": null, "username": p["username"] }), StatusCode::OK, patch, &db).await;
        }
        let (p, mut patch) = pending(&c, "pendingEnrollment");
        if p.is_null() {
            return c.go(login(), patch, &db).await;
        }
        let u = first(&**db, "SELECT password, totp_enabled, is_banned, deleted_at FROM users WHERE id = $1", &[&i32::try_from(p["id"].as_i64()?).ok()?]).await?;
        if u.is_null() || u["is_banned"] == true || !u["deleted_at"].is_null() || !same(&p, &u).await? {
            return c.go(login(), CLEAR(), &db).await;
        }
        if u["totp_enabled"] == true {
            return c.go("/admin/login/2fa".into(), json!({ "pending2FA": p, "pendingEnrollment": null, "twoFAAttempts": 0 }), &db).await;
        }
        let secret = match c.seal("pendingEnrollmentSecret").as_str() {
            Some(s) => s.to_string(),
            None => {
                let s = crate::qr::secret()?;
                patch["pendingEnrollmentSecret"] = s.as_str().into();
                s
            }
        };
        c.page("admin/2fa-setup", setup(&secret, p["username"].as_str()?, Value::Null, true)?, StatusCode::OK, patch, &db).await
    }

    pub async fn step(&self, step: Step, req: &Parts, body: &[u8], ip: IpAddr, node: &Arc<Node>, gateway: &str) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let f = Fields::read(text("content-type")?, body)?;
        (text("x-requested-with")?.is_empty() && req.uri.query().is_none() && self.accounts.on() && self.accounts.shared_tally()).then_some(())?;
        let told = Told { node, gateway, ip, agent: text("user-agent")? };
        let given = Some(f.text("_csrf")?).filter(|t| !t.is_empty()).unwrap_or(text("x-csrf-token")?);
        match step {
            Step::Login | Step::Code | Step::Enroll => self.outside(step, req, &f, given, ip, told).await,
            _ => self.inside(step, req, &f, given, ip, told).await,
        }
    }

    /// লগইন শেষ হওয়ার আগের ধাপগুলো
    async fn outside(&self, step: Step, req: &Parts, f: &Fields, given: &str, ip: IpAddr, told: Told<'_>) -> Option<Response<Body>> {
        let path = req.uri.path();
        let mut db = self.db.get().await?;
        let mut c = self.caller(&req.headers, path, false, ip, true, &db).await?;
        self.sessions.csrf_ok(&c.open.as_ref()?.session, given).then_some(())?;
        let place = ip_key(ip)?;
        let who = if step == Step::Login { Id::of(["identifier", "username", "phone", "email"].iter().find_map(|k| f.text(k).filter(|v| !v.is_empty())).unwrap_or("")) } else { None };
        let (acct, pair) = who.as_ref().map_or_else(|| (place.clone(), place.clone()), |i| (i.key(), format!("{}|{place}", i.key())));
        let mut keys = Vec::new();
        if step != Step::Enroll {
            keys = vec![format!("rl:login:ip:{place}"), format!("rl:login:acctip:{pair}"), format!("rl:login:acctceil:{acct}"), format!("rl:login:acctsoft:{acct}")];
        }
        keys.push(if step == Step::Login { format!("rl:adminlogin:acctip:{pair}") } else { format!("rl:2fa:{}", place.strip_prefix("ip:")?) });
        let tally = Tally::add(&db, keys).await?;
        let (hits, reset) = *tally.hits.last()?;
        let over = hits > TRIES.max as i32 || (step != Step::Enroll && (tally.hits[0].0 > PER_IP || tally.hits[1].0 > PER_PAIR));
        if step == Step::Login && !over {
            // অনেক ভুলের পর দেরি, পুরো বন্ধ নয় (middleware/loginLimiters.js)
            let wait = if tally.hits[2].0 > crate::accounts::CEILING { 5 } else if tally.hits[3].0 > SOFT { 1 } else { 0 };
            tokio::time::sleep(std::time::Duration::from_secs(wait)).await;
        }
        c.quota = (&TRIES, (TRIES.max.saturating_sub(hits as u32), reset));
        let work = async {
            (!over).then_some(())?;
            match step {
                Step::Login => self.password(&mut c, f, &told, &db).await,
                Step::Code => self.code(&mut c, f, &told, &mut db).await.map(|r| (r, true)),
                _ => self.enroll(&mut c, f, &told, &mut db).await.map(|r| (r, true)),
            }
        };
        // পাসওয়ার্ডের ধাপে শুধু ভুলগুলো গোনা থাকে, কোডের ধাপে সব
        crate::portal::counted(work.await, &tally, &db).await
    }

    async fn password(&self, c: &mut Caller<'_>, f: &Fields, told: &Told<'_>, db: &Client) -> Option<(Response<Body>, bool)> {
        let (raw, mut plain) = (js::trim(f.text("username")?).to_string(), f.text("password")?);
        let u = match Id::of(&raw) {
            Some(who) => first(db, &format!("SELECT id, username, role, password, totp_enabled, is_banned, deleted_at FROM users WHERE {} LIMIT 1", who.parts().2), &[&who.parts().1]).await?,
            None => Value::Null,
        };
        let boss = u["role"] == "admin";
        let stored = u["password"].as_str().filter(|_| boss).map(String::from);
        let mut good = self.accounts.matches(plain, stored.clone()).await?;
        if boss && !good && js::trim(plain) != plain {
            // ফোনের কিবোর্ড শেষে ফাঁকা বসায়
            plain = js::trim(plain);
            good = self.accounts.matches(plain, stored.clone()).await?;
        }
        let id = if boss { i32::try_from(u["id"].as_i64()?).ok() } else { None };
        let error = json!({ "error": c.say.get("admin_login_invalid_credentials") });
        let start: String = raw.chars().take(2).collect();
        if !good {
            println!("[admin-login] failed: reason={} identifier={start}***(len {})", if boss { "bad_password" } else { "no_admin_for_identifier" }, raw.len());
            let name = if boss { u["username"].as_str()?.to_string() } else { raw.chars().take(64).collect() };
            let page = c.page("admin/login", error, StatusCode::OK, pending(c, "").1, db).await?;
            told.say(id, &name, json!([audit("ADMIN_LOGIN_FAILED", "auth", "high", json!({ "reason": "invalid_credentials" })), strike("অ্যাডমিন প্যানেলে ভুল পাসওয়ার্ড দিয়ে বারবার ঢোকার চেষ্টা", format!("identifier={start}***"), c.path)])).await;
            return Some((page, true));
        }
        let name = u["username"].as_str()?;
        if u["is_banned"] == true || !u["deleted_at"].is_null() {
            let page = c.page("admin/login", error, StatusCode::OK, pending(c, "").1, db).await?;
            told.say(id, name, json!([audit("ADMIN_LOGIN_DENIED", "security", "critical", json!({ "reason": if u["is_banned"] == true { "account_banned" } else { "account_deleted" } }))])).await;
            return Some((page, true));
        }
        let salt = random_hex(16)?;
        let stored = self.accounts.upgrade(db, "users", "password", id?, plain, stored?).await;
        let p = json!({ "id": id, "username": name, "role": u["role"], "at": now_ms() as i64, "salt": salt, "pw": mark(&stored, &salt).await? });
        let mut patch = pending(c, "").1;
        let to = if u["totp_enabled"] == true {
            patch["pending2FA"] = p;
            patch["twoFAAttempts"] = 0.into();
            "/admin/login/2fa"
        } else {
            patch["pendingEnrollment"] = p;
            "/admin/2fa/mandatory-setup"
        };
        Some((c.go(to.into(), patch, db).await?, false))
    }

    /// নতুন sid-এ পুরো অ্যাডমিন সেশন
    async fn admit(&self, c: &Caller<'_>, p: &Value, csrf: Option<&str>, tx: &tokio_postgres::Transaction<'_>) -> Option<crate::session::Session> {
        let (now, old) = (now_ms() as i64, &c.open.as_ref()?.session);
        let mut s = json!({ "user": { "id": p["id"], "username": p["username"], "role": p["role"] }, "adminStepUp": { "id": p["id"], "at": now }, "adminLoginAt": now, "adminSeenAt": now });
        if let Some(l) = old.lang() {
            s["lang"] = l.into();
        }
        if let Some(t) = csrf {
            s["csrfSecret"] = t.into();
        }
        tx.execute("UPDATE users SET admin_2fa_verified_at = NOW() WHERE id = $1", &[&i32::try_from(p["id"].as_i64()?).ok()?]).await.noted()?;
        self.sessions.fresh(tx, old.sid(), s, ADMIN_MS).await
    }

    async fn code(&self, c: &mut Caller<'_>, f: &Fields, told: &Told<'_>, db: &mut Client) -> Option<Response<Body>> {
        let (p, patch) = pending(c, "pending2FA");
        if p.is_null() {
            return c.go("/admin/login".into(), patch, db).await;
        }
        let id = i32::try_from(p["id"].as_i64()?).ok()?;
        let u = first(&*db, "SELECT username, password, totp_enabled, totp_secret::text AS sealed, is_banned, deleted_at FROM users WHERE id = $1", &[&id]).await?;
        if u["totp_enabled"] != true || !same(&p, &u).await? {
            return c.go("/admin/login".into(), CLEAR(), db).await;
        }
        let name = u["username"].as_str()?;
        if u["is_banned"] == true || !u["deleted_at"].is_null() {
            let page = c.page("admin/login", json!({ "error": c.say.get("admin_login_invalid_credentials") }), StatusCode::OK, json!({ "pending2FA": null }), db).await?;
            told.say(Some(id), name, json!([audit("ADMIN_LOGIN_DENIED", "security", "critical", json!({ "reason": if u["is_banned"] == true { "account_banned" } else { "account_deleted" }, "stage": "2fa" }))])).await;
            return Some(page);
        }
        let (token, spare) = (f.text("token")?, f.text("backupCode")?);
        let tx = db.transaction().await.noted()?;
        let verdict = if !js::trim(spare).is_empty() {
            if crate::totp::backup(&tx, id, spare).await? { Ok(()) } else { Err("invalid_backup_code") }
        } else if !js::trim(token).is_empty() {
            crate::totp::tried(&tx, id, u["sealed"].as_str()?, token).await?
        } else {
            Err("invalid_code")
        };
        if let Err(reason) = verdict {
            tx.rollback().await.noted()?;
            let tries = c.seal("twoFAAttempts").as_i64().unwrap_or(0) + 1;
            let mut patch = json!({ "twoFAAttempts": tries });
            let page = if tries >= WRONG {
                patch["pending2FA"] = Value::Null;
                c.page("admin/login", json!({ "error": c.say.get("admin_2fa_too_many_wrong_codes") }), StatusCode::OK, patch, db).await?
            } else {
                c.page("admin/2fa-verify", json!({ "error": c.say.get("admin_2fa_code_invalid"), "username": p["username"] }), StatusCode::OK, patch, db).await?
            };
            let risk = if reason == "totp_replay" { "critical" } else { "high" };
            told.say(Some(id), name, json!([audit("ADMIN_2FA_FAILED", "auth", risk, json!({ "reason": reason, "attempt": tries })), strike("অ্যাডমিন 2FA কোড বারবার ভুল", format!("admin={name}"), c.path)])).await;
            return Some(page);
        }
        let mut p = p;
        p["username"] = name.into();
        let fresh = self.admit(c, &p, None, &tx).await?;
        if tx.commit().await.noted().is_none() {
            return Some(broken());
        }
        log(db, Some(id), name, "LOGIN_2FA", "2FA দিয়ে লগইন সম্পন্ন", Some(&ip_text(told.ip)), false).await;
        told.say(Some(id), name, json!([alert("🔑", "অ্যাডমিন প্যানেলে লগইন হয়েছে", json!([["ডিভাইস", told.device()]]))])).await;
        Some(c.send(Reply::found("/admin".into(), c.accept()), Some(&fresh)).unwrap_or_else(broken))
    }

    async fn enroll(&self, c: &mut Caller<'_>, f: &Fields, told: &Told<'_>, db: &mut Client) -> Option<Response<Body>> {
        let (p, patch) = pending(c, "pendingEnrollment");
        if p.is_null() {
            return c.go("/admin/login".into(), patch, db).await;
        }
        let secret = c.seal("pendingEnrollmentSecret");
        let Some(secret) = secret.as_str() else { return c.go("/admin/2fa/mandatory-setup".into(), patch, db).await };
        let (id, name) = (i32::try_from(p["id"].as_i64()?).ok()?, p["username"].as_str()?);
        if crate::totp::step_of(secret, f.text("token")?, (now_ms() / 1000.0) as i64).is_none() {
            return c.page("admin/2fa-setup", setup(secret, name, c.say.get("admin_2fa_code_invalid").into(), true)?, StatusCode::OK, patch, db).await;
        }
        let u = first(&*db, "SELECT password, is_banned, deleted_at FROM users WHERE id = $1", &[&id]).await?;
        if u.is_null() || u["is_banned"] == true || !u["deleted_at"].is_null() || !same(&p, &u).await? {
            return c.go("/admin/login".into(), CLEAR(), db).await;
        }
        let (codes, hashes) = crate::totp::backups().await?;
        let tx = db.transaction().await.noted()?;
        let n = tx
            .execute("UPDATE users SET totp_secret = $1, totp_enabled = true, totp_backup_codes = $2, backup_codes_viewed = false WHERE id = $3 AND totp_enabled IS NOT TRUE AND password = $4", &[&crate::settings::seal(secret)?, &hashes, &id, &u["password"].as_str()?])
            .await
            .noted()?;
        if n == 0 {
            tx.rollback().await.noted()?;
            return c.go("/admin/login".into(), CLEAR(), db).await;
        }
        // কোডের পাতার বোতামে নতুন সেশনের টোকেন লাগে
        let token = random_hex(24)?;
        let fresh = self.admit(c, &p, Some(&token), &tx).await?;
        if tx.commit().await.noted().is_none() {
            return Some(broken());
        }
        let ip = ip_text(told.ip);
        log(db, Some(id), name, "2FA_ENABLED", "বাধ্যতামূলক 2FA এনরোলমেন্ট সম্পন্ন (লগইনের সময়)", Some(&ip), false).await;
        log(db, Some(id), name, "LOGIN", "2FA এনরোলমেন্টসহ লগইন সম্পন্ন", Some(&ip), false).await;
        told.say(Some(id), name, json!([alert("🆕", "অ্যাডমিন অ্যাকাউন্টে নতুন 2FA অথেন্টিকেটর যুক্ত করে লগইন হয়েছে", json!([["ডিভাইস", told.device()]]))])).await;
        c.open = Some(Open { session: fresh, flash: json!({}), sess: json!({}) });
        Some(c.page("admin/2fa-backup-codes", json!({ "codes": codes }), StatusCode::OK, json!({}), db).await.unwrap_or_else(broken))
    }

    /// লগইন করা অ্যাডমিনের নিজের 2FA ও লগআউট
    async fn inside(&self, step: Step, req: &Parts, f: &Fields, given: &str, ip: IpAddr, told: Told<'_>) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let origin = self.same_origin(h)?;
        let mut db = self.db.get().await?;
        let admin = self.sessions.load_admin(h, &db).await?;
        let user = admin.session.user.as_ref()?;
        self.sessions.csrf_ok(&admin.session, given).then_some(())?;
        let accept = text("accept")?;
        let general = self.general.hit(Who::User(user.id), &USER)?;
        if step == Step::Logout {
            db.execute("DELETE FROM user_sessions WHERE sid = $1", &[&admin.session.sid()]).await.noted()?;
            told.node.account(told.gateway, json!({ "kind": "logout", "sid": admin.session.sid() })).await;
            return Some(self.reply(h, Reply { origin, ..Reply::found("/admin/login".into(), accept) }, None, None, (&USER, general)).unwrap_or_else(broken));
        }
        let who = self.viewer(user.id, &db).await?;
        let place = ip_key(ip)?.strip_prefix("ip:")?.to_string();
        let mut keys = vec![format!("rl:adminaction:{place}")];
        match step {
            Step::Confirm => keys.push(format!("rl:admin2fastepup:u:{}", user.id)),
            Step::Setup | Step::Disable => keys.push(format!("rl:2fa:{place}")),
            _ => {}
        }
        let actions = Tally::add(&db, keys[..1].to_vec()).await?;
        let own = Tally::add(&db, keys[1..].to_vec()).await?;
        let limit: &'static Limit = if step == Step::Confirm { &STEP } else if own.hits.is_empty() { &crate::limits::ADMIN } else { &TRIES };
        let (hits, reset) = *own.hits.last().or(actions.hits.last())?;
        let quota = (limit, (limit.max.saturating_sub(hits as u32), reset));
        let english = is_english(Some(&admin.session), h);
        let say = self.texts.get(english)?;
        let name = user.raw["username"].as_str()?;
        let proto = text("x-forwarded-proto")?.split(',').next().map(str::trim).filter(|p| !p.is_empty()).unwrap_or("http");
        let host = text("host")?;
        let mut counts = true;
        let work = async {
            (hits <= limit.max as i32 && actions.hits[0].0 <= crate::limits::ADMIN.max as i32).then_some(())?;
            let draw = async |view: &'static str, own: Value, status: StatusCode, db: &Client| {
                let (html, csp) = self.admin_html(view, &own, &admin, &who, req.uri.path(), &Default::default(), english, &say, (proto, host), db).await?;
                Some(Reply { status, origin, content_type: "text/html; charset=utf-8", cache: Some("no-store, private"), csp: Some(csp), ..Reply::json(html.into()) })
            };
            let go = |to: &str| Reply { origin, cache: Some("no-store, private"), ..Reply::found(to.into(), accept) };
            let (mut flash, mut more) = (None, Value::Null);
            let reply = match step {
                Step::Confirm => {
                    let next = local(f.text("next")?);
                    let html = accept.contains("text/html");
                    let code = js::trim(f.text("twofa_code")?);
                    let u = first(&**db, "SELECT totp_enabled, totp_secret::text AS sealed FROM users WHERE id = $1 AND deleted_at IS NULL", &[&user.id]).await?;
                    let tx = db.transaction().await.noted()?;
                    let digits: String = code.chars().filter(|c| !js::is_ws(*c)).collect();
                    let verdict = if code.is_empty() {
                        Err("missing_code")
                    } else if js::len16(code) > 32 {
                        Err("invalid_code")
                    } else if u["totp_enabled"] != true || u["sealed"].as_str().is_none_or(str::is_empty) {
                        Err("not_enrolled")
                    } else if digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_digit()) {
                        crate::totp::tried(&tx, user.id, u["sealed"].as_str()?, &digits).await?
                    } else {
                        let c: String = digits.to_uppercase();
                        let hex = |s: &str| s.len() == 5 && s.bytes().all(|b| b.is_ascii_digit() || (b'A'..=b'F').contains(&b));
                        let whole = if c.len() == 10 && c.is_ascii() { format!("{}-{}", &c[..5], &c[5..]) } else { c };
                        if !whole.split_once('-').is_some_and(|(a, b)| hex(a) && hex(b)) {
                            Err("invalid_code")
                        } else if crate::totp::backup(&tx, user.id, &whole).await? {
                            Ok(())
                        } else {
                            Err("invalid_backup_code")
                        }
                    };
                    match verdict {
                        Ok(()) => {
                            tx.execute("UPDATE users SET admin_2fa_verified_at = NOW() WHERE id = $1", &[&user.id]).await.noted()?;
                            if tx.commit().await.noted().is_none() {
                                return Some(broken());
                            }
                            counts = false;
                            more = json!({ "adminStepUp": { "id": user.id, "at": now_ms() as i64 } });
                            if html {
                                flash = Some(say.get("admin_2fa_confirm_done"));
                                go(next)
                            } else {
                                Reply { origin, cache: Some("no-store, private"), ..Reply::json("{\"success\":true}".into()) }
                            }
                        }
                        Err(reason) => {
                            tx.rollback().await.noted()?;
                            let error = say.get(match reason {
                                "not_enrolled" => "admin_2fa_stepup_not_enrolled",
                                "totp_replay" => "admin_2fa_stepup_replay",
                                _ => "admin_2fa_stepup_invalid",
                            });
                            let r = if html { draw("admin/2fa-confirm", json!({ "error": error, "next": next }), StatusCode::FORBIDDEN, &db).await? } else { Reply { status: StatusCode::FORBIDDEN, origin, cache: Some("no-store, private"), ..Reply::json(json!({ "success": false, "error": error }).to_string().into()) } };
                            told.say(Some(user.id), name, json!([audit("ADMIN_2FA_STEPUP_FAILED", "security", "high", json!({ "reason": reason, "targetAction": "CONFIRM" }))])).await;
                            r
                        }
                    }
                }
                Step::Setup => match admin.setup.as_deref() {
                    None => go("/admin/2fa/setup"),
                    Some(secret) if crate::totp::step_of(secret, f.text("token")?, (now_ms() / 1000.0) as i64).is_none() => draw("admin/2fa-setup", setup(secret, name, say.get("admin_2fa_code_invalid").into(), false)?, StatusCode::OK, &db).await?,
                    Some(secret) => {
                        let (codes, hashes) = crate::totp::backups().await?;
                        let page = draw("admin/2fa-backup-codes", json!({ "codes": codes }), StatusCode::OK, &db).await?;
                        let n = db.execute("UPDATE users SET totp_secret = $1, totp_enabled = true, totp_backup_codes = $2, backup_codes_viewed = false WHERE id = $3 AND totp_enabled IS NOT TRUE", &[&crate::settings::seal(secret)?, &hashes, &user.id]).await.noted()?;
                        more = json!({ "pending2FASetup": null });
                        if n == 0 {
                            go("/admin/2fa/setup")
                        } else {
                            log(&db, Some(user.id), name, "2FA_ENABLED", "2FA চালু করা হয়েছে", Some(&ip_text(ip)), false).await;
                            page
                        }
                    }
                },
                Step::Seen => {
                    db.execute("UPDATE users SET backup_codes_viewed = true WHERE id = $1", &[&user.id]).await.noted()?;
                    go("/admin")
                }
                _ => {
                    let u = first(&**db, "SELECT password, totp_secret::text AS sealed FROM users WHERE id = $1", &[&user.id]).await?;
                    let (stored, sealed) = (u["password"].as_str()?.to_string(), u["sealed"].as_str()?);
                    let token = f.text("token")?;
                    let mut good = self.accounts.matches(f.text("password")?, Some(stored)).await?;
                    let tx = db.transaction().await.noted()?;
                    good = good && (crate::totp::tried(&tx, user.id, sealed, token).await?.is_ok() || crate::totp::backup(&tx, user.id, token).await?);
                    if !good {
                        tx.rollback().await.noted()?;
                        draw("admin/2fa-setup", json!({ "alreadyEnabled": true, "qrDataUrl": null, "base32": null, "error": say.get("admin_2fa_password_or_code_invalid") }), StatusCode::OK, &db).await?
                    } else {
                        tx.execute("UPDATE users SET totp_secret = NULL, totp_enabled = false, totp_backup_codes = NULL WHERE id = $1", &[&user.id]).await.noted()?;
                        tx.execute("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL", &[&user.id]).await.noted()?;
                        tx.execute("DELETE FROM user_sessions WHERE sid = $1", &[&admin.session.sid()]).await.noted()?;
                        if tx.commit().await.noted().is_none() {
                            return Some(broken());
                        }
                        log(&db, Some(user.id), name, "2FA_DISABLED", "2FA বন্ধ করা হয়েছে", Some(&ip_text(ip)), false).await;
                        told.say(Some(user.id), name, json!([["alert", { "icon": "⚠️", "title": "একজন অ্যাডমিন নিজের 2FA বন্ধ করেছেন" }], ["gone", [admin.session.sid()]]])).await;
                        return Some(self.reply(h, go("/admin/login"), None, None, quota).unwrap_or_else(broken));
                    }
                }
            };
            self.close(&admin, flash.as_deref(), &more, &db).await;
            let encoding = if reply.location.is_none() { accepted(h).flatten() } else { None };
            Some(self.reply(h, reply, encoding, Some(&admin.session), quota).unwrap_or_else(broken))
        };
        let done = work.await;
        if done.is_none() {
            actions.undo(&db).await;
        }
        if done.is_none() || (!counts && step == Step::Confirm) {
            own.undo(&db).await;
        }
        done
    }
    async fn close(&self, a: &Admin, flash: Option<&str>, more: &Value, db: &Client) {
        self.sessions.remember_admin_and(a, flash.map(|m| ("success", m)), more, db).await;
    }
}
fn ip_text(ip: IpAddr) -> String {
    ip.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!((find("/admin/login"), find(VERIFY), find("/admin/login/"), find("/login")), (Some(Step::Login), Some(Step::Enroll), None, None));
    }
    #[tokio::test]
    async fn marks() {
        // crypto.scryptSync('$2b$12$x', 'ab', 32).toString('hex')
        assert_eq!(mark("$2b$12$x", "ab").await.unwrap(), "e74defbb1f0f742f555c70cdccb00c1e57520a997e365ee0e796163336cb4f6f");
        assert_ne!(mark("$2b$12$y", "ab").await, mark("$2b$12$x", "ab").await);
    }
}
