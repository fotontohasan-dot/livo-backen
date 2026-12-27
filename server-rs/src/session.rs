//! লগইন-সেশন: connect.sid-এর সই যাচাই ও user_sessions থেকে সেশন পড়া (express-session + connect-pg-simple)।
//!
//! শুধু "স্থির" সেশন এখানে গণ্য হয়: Node যেটায় কিছু লিখত, বদলাত বা বাতিল করত না। বাকি সবকিছুতে None → Node।
use base64::prelude::{Engine, BASE64_STANDARD_NO_PAD};
use hmac::{Hmac, Mac};
use hyper::header::{self, HeaderMap, HeaderValue};
use serde_json::Value;
use sha2::Sha256;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use subtle::ConstantTimeEq;
use tokio_postgres::Client;

use crate::db::Noted;

pub const USER_MS: u64 = 30 * 24 * 3600 * 1000;
/// অ্যাডমিন এতক্ষণ কাজ না করলে লগআউট
pub const ADMIN_MS: u64 = 30 * 24 * 3600 * 1000;
pub const GUEST_MS: u64 = 2 * 3600 * 1000;
/// কুকি প্রতি উত্তরে নতুন হয়; ডাটাবেসে মেয়াদ লেখা হয় এতটা পিছিয়ে গেলে
const TOUCH_EVERY: f64 = 60.0;

pub struct Sessions {
    secret: Vec<u8>,
    secure: bool,
    rotate_after_ms: f64,
    persistent: bool,
}

#[derive(Clone)]
pub struct Session {
    pub user: Option<User>,
    lang: Option<String>,
    csrf: Option<String>,
    /// লগইনে CAPTCHA চাওয়া হয়েছে
    pub captcha: bool,
    /// লাইভ গেম খোলার সময়; টাকা ফেরানো শেষ হলে মোছে (wallets.rs came_back)
    pub launched: Option<f64>,
    /// গেম থেকে ফেরার পাতা
    pub lobby: Option<String>,
    sid: String,
    /// ব্রাউজারের পাঠানো কুকির মান, হুবহু
    raw: String,
    ttl_ms: u64,
    expire: f64,
}
#[derive(Clone)]
pub struct User {
    pub id: i32,
    pub role: String,
    pub coins: Value,
    /// সেশনে রাখা পুরোটা; পাতার টেমপ্লেট এটাই পড়ে
    pub raw: Value,
}

pub struct Admin {
    /// জমা বার্তা: { success: [], error: [] }
    pub flash: Value,
    pub session: Session,
    seen: f64,
    /// একটু আগে দ্বিতীয় ধাপের কোড দিয়েছে
    pub confirmed: bool,
    /// 2FA চালু করার মাঝপথের সিক্রেট
    pub setup: Option<String>,
}

/// লগইন ছাড়া সেশন, পুরোটা
pub struct Open {
    pub session: Session,
    pub flash: Value,
    pub sess: Value,
}
impl Open {
    pub fn quiet(&self) -> bool {
        ["success", "error"].iter().all(|k| self.flash[*k].as_array().is_none_or(Vec::is_empty))
    }
}
/// জমা বার্তা, শুধু এই দুই ধরনের; অন্য কিছু থাকলে None
fn flash_of(s: &Value) -> Option<Value> {
    let list = |k: &str| match &s["flash"][k] {
        Value::Null => Some(Value::Array(Vec::new())),
        Value::Array(a) if a.iter().all(Value::is_string) => Some(a.clone().into()),
        _ => None,
    };
    s["flash"].as_object().is_none_or(|f| f.keys().all(|k| k == "success" || k == "error")).then_some(())?;
    Some(serde_json::json!({ "success": list("success")?, "error": list("error")? }))
}

/// প্রথম মেলা কুকি, যেমন আছে তেমন (cookie প্যাকেজের মতো প্রথমটাই চলে)
pub fn cookie<'a>(h: &'a HeaderMap, name: &str) -> Option<&'a str> {
    h.get(header::COOKIE)?.to_str().ok()?.split(';').filter_map(|p| p.split_once('=')).find(|(k, _)| k.trim() == name).map(|(_, v)| v.trim())
}
pub fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64)
}
/// সাধারণ শতাংশ-এনকোডিং; ভাঙা হলে None
fn decode(s: &str) -> Option<String> {
    let mut out = Vec::with_capacity(s.len());
    let mut it = s.bytes();
    while let Some(b) = it.next() {
        if b == b'%' {
            let hex = [it.next()?, it.next()?];
            out.push(u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?);
        } else {
            out.push(b);
        }
    }
    String::from_utf8(out).ok()
}

impl Session {
    pub fn sid(&self) -> &str {
        &self.sid
    }
    pub fn lang(&self) -> Option<&str> {
        self.lang.as_deref()
    }
    pub fn csrf(&self) -> Option<&str> {
        self.csrf.as_deref()
    }
}

impl Admin {
    pub fn quiet(&self) -> bool {
        ["success", "error"].iter().all(|k| self.flash[*k].as_array().is_none_or(Vec::is_empty))
    }
}

impl Sessions {
    pub fn new(secret: &str, secure: bool) -> Option<Sessions> {
        let env = |k: &str| std::env::var(k).unwrap_or_default();
        let hours = env("REFRESH_ROTATE_AFTER_HOURS").trim().parse::<f64>().ok().filter(|h| *h >= 1.0).unwrap_or(24.0);
        // SESSION_SECRET না থাকলে Node এলোমেলো একটা বানায়, যা এখানে জানা নেই
        (!secret.is_empty()).then(|| Sessions {
            secret: secret.as_bytes().to_vec(),
            secure,
            rotate_after_ms: hours * 3600.0 * 1000.0,
            persistent: !env("PERSISTENT_SESSION_ENABLED").eq_ignore_ascii_case("false"),
        })
    }

    /// রিফ্রেশ কুকি চালু কি না (PERSISTENT_SESSION_ENABLED)
    pub fn persistent(&self) -> bool {
        self.persistent
    }

    /// লগইনের সময় নতুন পরিচয়: পুরনো sid মোছে, তাই আগে থেকে জানা বা বসানো sid দিয়ে কেউ ঢুকতে পারে না
    pub async fn create(&self, tx: &tokio_postgres::Transaction<'_>, old: &str, sess: Value) -> Option<Session> {
        self.fresh(tx, old, sess, USER_MS).await
    }
    pub async fn fresh(&self, tx: &tokio_postgres::Transaction<'_>, old: &str, mut sess: Value, ttl_ms: u64) -> Option<Session> {
        let mut b = [0u8; 24];
        getrandom::fill(&mut b).ok()?;
        let sid = base64::prelude::BASE64_URL_SAFE_NO_PAD.encode(b);
        let expire = now_ms() + ttl_ms as f64;
        let iso: String = tx.query_one("SELECT to_char(to_timestamp($1) AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')", &[&(expire / 1000.0)]).await.noted()?.try_get(0).noted()?;
        sess["cookie"] = serde_json::json!({ "originalMaxAge": ttl_ms, "expires": iso, "secure": self.secure, "httpOnly": true, "path": "/", "sameSite": "lax" });
        tx.execute("DELETE FROM user_sessions WHERE sid = $1", &[&old]).await.noted()?;
        tx.execute("INSERT INTO user_sessions (sid, sess, expire) VALUES ($1, $2::text::json, to_timestamp($3))", &[&sid, &sess.to_string(), &(expire / 1000.0).ceil()]).await.noted()?;
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.secret).ok()?;
        mac.update(sid.as_bytes());
        let sig = BASE64_STANDARD_NO_PAD.encode(mac.finalize().into_bytes()).replace('+', "%2B").replace('/', "%2F");
        Some(Session { user: None, lang: None, csrf: sess["csrfSecret"].as_str().map(String::from), captcha: false, launched: None, lobby: None, raw: format!("s%3A{sid}.{sig}"), sid, ttl_ms, expire: expire / 1000.0 })
    }

    /// নতুন অতিথির সেশন: ফর্মের টোকেন রাখতে। extra-র ঘরগুলোও বসে
    pub async fn guest(&self, db: &Client, csrf: Option<&str>, extra: &Value) -> Option<Session> {
        let mut b = [0u8; 24];
        getrandom::fill(&mut b).ok()?;
        let sid = base64::prelude::BASE64_URL_SAFE_NO_PAD.encode(b);
        let expire = now_ms() + GUEST_MS as f64;
        let mut sess = serde_json::json!({ "cookie": { "originalMaxAge": GUEST_MS, "secure": self.secure, "httpOnly": true, "path": "/", "sameSite": "lax" } });
        for (k, v) in extra.as_object().into_iter().flatten() {
            sess[k] = v.clone();
        }
        if let Some(c) = csrf {
            sess["csrfSecret"] = c.into();
        }
        db.execute(
            "INSERT INTO user_sessions (sid, sess, expire) VALUES ($1, jsonb_set($2::text::jsonb, '{cookie,expires}', to_jsonb(to_char(to_timestamp($3::float8) AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')))::json, to_timestamp(CEIL($3::float8)))",
            &[&sid, &sess.to_string(), &(expire / 1000.0)],
        )
        .await
        .noted()?;
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.secret).ok()?;
        mac.update(sid.as_bytes());
        let sig = BASE64_STANDARD_NO_PAD.encode(mac.finalize().into_bytes()).replace('+', "%2B").replace('/', "%2F");
        Some(Session { user: None, lang: None, csrf: csrf.map(String::from), captcha: false, launched: None, lobby: None, raw: format!("s%3A{sid}.{sig}"), sid, ttl_ms: GUEST_MS, expire: expire / 1000.0 })
    }

    fn flags(&self) -> &'static str {
        if self.secure { "HttpOnly; Secure; SameSite=Lax" } else { "HttpOnly; SameSite=Lax" }
    }
    pub fn keep(&self, name: &str, value: &str, ms: u64) -> String {
        format!("{name}={value}; Max-Age={}; Path=/; Expires={}; {}", ms / 1000, httpdate::fmt_http_date(SystemTime::now() + Duration::from_millis(ms)), self.flags())
    }
    pub fn forget(&self, name: &str) -> String {
        format!("{name}=; Path=/; Expires=Thu, 01 Jan 1970 00:00:00 GMT; {}", self.flags())
    }

    /// "s:<sid>.<সই>" → sid
    fn verify(&self, raw: &str) -> Option<String> {
        let value = decode(raw)?;
        let (sid, sig) = value.strip_prefix("s:")?.rsplit_once('.')?;
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.secret).ok()?;
        mac.update(sid.as_bytes());
        mac.verify_slice(&BASE64_STANDARD_NO_PAD.decode(sig).ok()?).ok()?;
        Some(sid.to_string())
    }

    /// সকেটের জন্য: (sid, সেশন); না থাকলে অতিথি
    pub async fn plain(&self, h: &HeaderMap, db: &Client) -> Option<(String, Value)> {
        let sid = self.verify(cookie(h, "connect.sid")?)?;
        let row = db.query_opt("SELECT sess::text FROM user_sessions WHERE sid = $1 AND expire > NOW()", &[&sid]).await.noted()??;
        Some((sid, serde_json::from_str(&row.try_get::<_, String>(0).noted()?).ok()?))
    }

    /// বাইরের None = Node ঠিক করবে। ভেতরের None = কোনো সেশন নেই (নতুন অতিথি)।
    pub async fn load(&self, h: &HeaderMap, db: &Client) -> Option<Option<Session>> {
        if h.get_all(header::COOKIE).iter().count() > 1 || cookie(h, "livo_art").is_some() {
            return None;
        }
        // https না হলে express-session Secure কুকি বসায় না
        if self.secure && h.get("x-forwarded-proto").and_then(|v| v.to_str().ok()).and_then(|v| v.split(',').next()).map(str::trim) != Some("https") {
            return None;
        }
        let refresh = cookie(h, "livo_rt").is_some() && self.persistent;
        let Some(raw) = cookie(h, "connect.sid") else {
            // রিফ্রেশ কুকি থাকলে Node লগইন ফিরিয়ে আনে
            return if refresh { None } else { Some(None) };
        };
        let sid = self.verify(raw)?;
        let row = db
            .query_opt(
                "SELECT sess::text, EXTRACT(EPOCH FROM expire AT TIME ZONE current_setting('TimeZone'))::float8 FROM user_sessions WHERE sid = $1 AND expire > NOW()",
                &[&sid],
            )
            .await
            .noted()??;
        let sess: Value = serde_json::from_str(&row.try_get::<_, String>(0).noted()?).ok()?;
        let session = self.steady(&sess, sid, raw, row.try_get(1).noted()?, refresh)?;
        if let Some(u) = &session.user {
            crate::db::of_user(db, u.id).await?;
        }
        Some(Some(session))
    }

    /// অ্যাডমিনের সেশন (middleware/sessionLifetime.js): ৩০ দিন কাজ না করলে বা লগইনের ৯০ দিন পরে শেষ। অস্বাভাবিক কিছু থাকলে None
    pub async fn load_admin(&self, h: &HeaderMap, db: &Client) -> Option<Admin> {
        if h.get_all(header::COOKIE).iter().count() > 1 || cookie(h, "livo_art").is_some() || cookie(h, "livo_rt").is_some() {
            return None;
        }
        if self.secure && h.get("x-forwarded-proto").and_then(|v| v.to_str().ok()).and_then(|v| v.split(',').next()).map(str::trim) != Some("https") {
            return None;
        }
        let raw = cookie(h, "connect.sid")?;
        let sid = self.verify(raw)?;
        let row = db.query_opt("SELECT sess::text FROM user_sessions WHERE sid = $1 AND expire > NOW()", &[&sid]).await.noted()??;
        let s: Value = serde_json::from_str(&row.try_get::<_, String>(0).noted()?).ok()?;
        let filled = |k: &str| !matches!(&s[k], Value::Null | Value::Bool(false)) && s[k].as_object().is_none_or(|o| !o.is_empty());
        let odd = ["agent", "liveLaunchAt", "pending2FA", "pendingEnrollment", "pendingEnrollmentSecret"].into_iter().any(filled);
        let flash = flash_of(&s)?;
        let u = &s["user"];
        (!odd && u["role"] == "admin" && s["langRestored"] == true && s["cookie"]["secure"].as_bool() == Some(self.secure)).then_some(())?;
        let (now, idle, longest) = (now_ms(), 30.0 * 86_400_000.0, 90.0 * 86_400_000.0);
        let (login, mut seen) = (s["adminLoginAt"].as_f64().filter(|t| *t > 0.0)?, s["adminSeenAt"].as_f64().filter(|t| *t > 0.0)?);
        ((seen + idle).min(login + longest) > now).then_some(())?;
        if now - seen > 60_000.0 {
            seen = now;
        }
        let left = (seen + idle).min(login + longest) - now;
        let id = i32::try_from(u["id"].as_i64()?).ok()?;
        crate::db::of_user(db, id).await?;
        // দ্বিতীয় ধাপের কোড ৫ মিনিটের মধ্যে দেওয়া (requireRecentAdmin2FA.js)
        let step = &s["adminStepUp"];
        let age = now - step["at"].as_f64().unwrap_or(f64::NEG_INFINITY);
        let confirmed = step["id"].as_i64() == Some(i64::from(id)) && (0.0..300_000.0).contains(&age);
        let session = Session {
            user: Some(User { id, role: "admin".into(), coins: u["coins"].clone(), raw: u.clone() }),
            lang: s["lang"].as_str().map(String::from),
            csrf: s["csrfSecret"].as_str().filter(|c| !c.is_empty()).map(String::from),
            captcha: false, launched: None, lobby: None,
            sid,
            raw: raw.to_string(),
            ttl_ms: left as u64,
            expire: 0.0,
        };
        Some(Admin { session, seen, confirmed, flash, setup: s["pending2FASetup"]["base32"].as_str().map(String::from) })
    }
    /// পরের পাতার বার্তা (আগের জমা বার্তা দেখানো হয়ে গেছে, তাই মোছে), শেষ কাজের সময় ও মেয়াদ
    pub async fn remember_admin(&self, a: &Admin, flash: Option<(&str, &str)>, db: &Client) -> Option<()> {
        self.remember_admin_and(a, flash, &Value::Null, db).await
    }
    /// more: সেশনে আরও যা বসবে (2FA দেওয়ার সময়)
    pub async fn remember_admin_and(&self, a: &Admin, flash: Option<(&str, &str)>, more: &Value, db: &Client) -> Option<()> {
        db.execute(
            "UPDATE user_sessions SET expire = to_timestamp($2), sess = (sess::jsonb || COALESCE(NULLIF($7::jsonb, 'null'::jsonb), '{}'::jsonb) || jsonb_strip_nulls(jsonb_build_object('flash', $3::text::jsonb)) || jsonb_build_object('adminSeenAt', $4::float8::bigint)
                || jsonb_build_object('cookie', (sess::jsonb->'cookie') || jsonb_build_object('originalMaxAge', $5::float8::bigint, 'expires', to_char(to_timestamp($6) AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"'))))::json WHERE sid = $1",
            &[&a.session.sid, &((now_ms() + a.session.ttl_ms as f64) / 1000.0).ceil(), &flash.map(|(kind, message)| serde_json::json!({ kind: [message] }).to_string()).or((!a.quiet()).then(|| "{}".into())), &a.seen, &(a.session.ttl_ms as f64), &((now_ms() + a.session.ttl_ms as f64) / 1000.0), more],
        )
        .await
        .noted()
        .map(|_| ())
    }

    /// লগইন ছাড়া সেশন, যেখানে এজেন্ট বা লগইনের আধা-শেষ ধাপ থাকতে পারে। বাইরের None = Node; ভেতরের None = কোনো সেশন নেই
    pub async fn load_open(&self, h: &HeaderMap, db: &Client) -> Option<Option<Open>> {
        if h.get_all(header::COOKIE).iter().count() > 1 || cookie(h, "livo_art").is_some() || (cookie(h, "livo_rt").is_some() && self.persistent) {
            return None;
        }
        if self.secure && h.get("x-forwarded-proto").and_then(|v| v.to_str().ok()).and_then(|v| v.split(',').next()).map(str::trim) != Some("https") {
            return None;
        }
        let Some(raw) = cookie(h, "connect.sid") else { return Some(None) };
        let sid = self.verify(raw)?;
        let row = db.query_opt("SELECT sess::text, EXTRACT(EPOCH FROM expire AT TIME ZONE current_setting('TimeZone'))::float8 FROM user_sessions WHERE sid = $1 AND expire > NOW()", &[&sid]).await.noted()??;
        let s: Value = serde_json::from_str(&row.try_get::<_, String>(0).noted()?).ok()?;
        (s["user"].is_null() && s["liveLaunchAt"].is_null() && s["cookie"]["secure"].as_bool() == Some(self.secure)).then_some(())?;
        let ttl_ms = if s["agent"].is_object() { USER_MS } else { GUEST_MS };
        (s["cookie"]["originalMaxAge"].as_u64() == Some(ttl_ms)).then_some(())?;
        if let Some(id) = s["agent"]["id"].as_i64() {
            crate::db::of_agent(db, id).await?;
        }
        let session = Session {
            user: None,
            lang: s["lang"].as_str().map(String::from),
            csrf: s["csrfSecret"].as_str().filter(|c| !c.is_empty()).map(String::from),
            captcha: false, launched: None, lobby: None,
            sid,
            raw: raw.to_string(),
            ttl_ms,
            expire: row.try_get(1).noted()?,
        };
        Some(Some(Open { flash: flash_of(&s)?, session, sess: s }))
    }
    /// সেশনের কিছু ঘর বদলায় (null = মোছে), মেয়াদসহ; জমা বার্তা দেখানো হয়ে গেলে সেটাও মোছে
    pub async fn change(&self, o: &mut Open, patch: Value, db: &Client) -> Option<()> {
        for (k, v) in patch.as_object()? {
            o.sess[k] = v.clone();
        }
        o.session.ttl_ms = if o.sess["agent"].is_object() { USER_MS } else { GUEST_MS };
        if let Some(c) = patch["csrfSecret"].as_str() {
            o.session.csrf = Some(c.into());
        }
        let till = (now_ms() + o.session.ttl_ms as f64) / 1000.0;
        db.execute(
            "UPDATE user_sessions SET expire = to_timestamp(CEIL($2::float8)), sess = (jsonb_strip_nulls(sess::jsonb || $3::jsonb) || jsonb_build_object('cookie', (sess::jsonb->'cookie')
                || jsonb_build_object('originalMaxAge', $4::float8::bigint, 'expires', to_char(to_timestamp($2::float8) AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"'))))::json WHERE sid = $1",
            &[&o.session.sid, &till, &patch, &(o.session.ttl_ms as f64)],
        )
        .await
        .noted()
        .map(|_| ())
    }

    /// Node এই সেশনে কিছু লিখত বা মুছত হলে None
    fn steady(&self, s: &Value, sid: String, raw: &str, expire: f64, refresh: bool) -> Option<Session> {
        // বার্তা দেখানোর পর connect-flash খালি {} রেখে যায়; সেটা "কিছু নেই"
        let filled = |k: &str| !matches!(&s[k], Value::Null | Value::Bool(false)) && s[k].as_object().is_none_or(|o| !o.is_empty());
        if ["flash", "agent", "pending2FA", "pendingEnrollment"].into_iter().any(filled) {
            return None;
        }
        let user = match &s["user"] {
            Value::Null => {
                if refresh {
                    return None;
                }
                None
            }
            u => {
                let role = u["role"].as_str()?;
                if role.eq_ignore_ascii_case("admin") || s["langRestored"] != true || !s["csrfSecret"].is_string() {
                    return None;
                }
                if refresh && now_ms() - s["rtRotatedAt"].as_f64().filter(|t| *t > 0.0)? >= self.rotate_after_ms {
                    return None;
                }
                Some(User { id: i32::try_from(u["id"].as_i64()?).ok()?, role: role.to_string(), coins: u["coins"].clone(), raw: u.clone() })
            }
        };
        let ttl_ms = if user.is_some() { USER_MS } else { GUEST_MS };
        // কুকির ফ্ল্যাগ Node সেশনে রাখা মান থেকে নেয়; কনফিগের সাথে না মিললে Node
        if s["cookie"]["originalMaxAge"].as_u64() != Some(ttl_ms) || s["cookie"]["secure"].as_bool() != Some(self.secure) {
            return None;
        }
        let lang = s["lang"].as_str().map(String::from);
        let csrf = s["csrfSecret"].as_str().filter(|c| !c.is_empty()).map(String::from);
        Some(Session { user, lang, csrf, captcha: s["loginCaptchaRequired"] == true, launched: s["liveLaunchAt"].as_f64(), lobby: s["lobbyReturn"].as_str().filter(|b| !b.is_empty()).map(String::from), sid, raw: raw.to_string(), ttl_ms, expire })
    }

    /// প্রতি অনুরোধে মেয়াদ বাড়ে (rolling); কুকির মান একই থাকে
    pub fn cookie_header(&self, s: &Session) -> Option<HeaderValue> {
        let expires = httpdate::fmt_http_date(SystemTime::now() + Duration::from_millis(s.ttl_ms));
        HeaderValue::from_str(&format!("connect.sid={}; Path=/; Expires={expires}; HttpOnly{}; SameSite=Lax", s.raw, if self.secure { "; Secure" } else { "" })).ok()
    }

    /// ফর্মের টোকেন সেশনেরটার সাথে মেলে কি না (middleware/csrf.js); সময় দেখে আন্দাজ করা যায় না
    pub fn csrf_ok(&self, s: &Session, given: &str) -> bool {
        s.csrf.as_deref().is_some_and(|c| c.len() == given.len() && bool::from(c.as_bytes().ct_eq(given.as_bytes())))
    }

    /// পরের পাতায় দেখানোর বার্তা আর/বা নতুন ব্যালেন্স সেশনে বসায়; সেশনের বাকি সব যেমন আছে তেমন
    pub async fn remember(&self, s: &Session, flash: Option<(&str, &str)>, coins: Option<&str>, db: &Client) -> Option<()> {
        let flash = flash.map(|(kind, message)| serde_json::json!({ kind: [message] }).to_string());
        db.execute(
            "UPDATE user_sessions SET expire = to_timestamp($2), sess = (
                 CASE WHEN $4::text IS NULL THEN f.sess ELSE jsonb_set(f.sess, '{user,coins}', to_jsonb($4::text)) END)::json
               FROM (SELECT sid, CASE WHEN $3::text IS NULL THEN sess::jsonb ELSE jsonb_set(sess::jsonb, '{flash}', COALESCE(NULLIF(sess::jsonb->'flash', 'null'), '{}') || $3::text::jsonb) END AS sess FROM user_sessions WHERE sid = $1) f
              WHERE user_sessions.sid = f.sid",
            &[&s.sid, &((now_ms() + s.ttl_ms as f64) / 1000.0).ceil(), &flash, &coins],
        )
        .await
        .noted()
        .map(|_| ())
    }

    /// নিজের তথ্য বদলালে সেশনের user-এও; সঙ্গে পরের পাতার বার্তা
    pub async fn amend(&self, s: &Session, user: &Value, flash: Option<(&str, &str)>, db: &Client) -> Option<()> {
        let flash = flash.map(|(kind, message)| serde_json::json!({ kind: [message] }));
        db.execute(
            "UPDATE user_sessions SET expire = to_timestamp($2), sess = (jsonb_set(sess::jsonb, '{user}', sess::jsonb->'user' || $3::jsonb)
                 || CASE WHEN $4::jsonb IS NULL THEN '{}' ELSE jsonb_build_object('flash', COALESCE(NULLIF(sess::jsonb->'flash', 'null'), '{}') || $4::jsonb) END)::json WHERE sid = $1",
            &[&s.sid, &((now_ms() + s.ttl_ms as f64) / 1000.0).ceil(), user, &flash],
        )
        .await
        .noted()
        .map(|_| ())
    }

    /// সেশনের ভাষা (app.js /lang)
    pub async fn speak(&self, s: &Session, lang: &str, db: &Client) -> Option<()> {
        self.put(s, "{lang}", &lang.into(), db).await
    }
    /// সেশনে দেখানো ব্যালেন্স, সংখ্যা হিসেবে
    pub async fn worth(&self, s: &Session, coins: &Value, db: &Client) -> Option<()> {
        self.put(s, "{user,coins}", coins, db).await
    }
    /// সেশনে কয়েকটা ঘর একসাথে
    pub async fn note(&self, s: &Session, patch: &Value, db: &Client) -> Option<()> {
        db.execute("UPDATE user_sessions SET expire = to_timestamp($2), sess = (sess::jsonb || $3::jsonb)::json WHERE sid = $1", &[&s.sid, &((now_ms() + s.ttl_ms as f64) / 1000.0).ceil(), patch]).await.noted().map(|_| ())
    }
    async fn put(&self, s: &Session, at: &str, v: &Value, db: &Client) -> Option<()> {
        db.execute("UPDATE user_sessions SET expire = to_timestamp($2), sess = jsonb_set(sess::jsonb, $3::text::text[], $4)::json WHERE sid = $1", &[&s.sid, &((now_ms() + s.ttl_ms as f64) / 1000.0).ceil(), &at, v]).await.noted().map(|_| ())
    }

    pub async fn touch(&self, s: &Session, db: &Client) -> Option<()> {
        let target = ((now_ms() + s.ttl_ms as f64) / 1000.0).ceil();
        if target - s.expire >= TOUCH_EVERY {
            db.execute("UPDATE user_sessions SET expire = to_timestamp($1) WHERE sid = $2", &[&target, &s.sid]).await.noted()?;
        }
        Some(())
    }
}

/// সেশনের পুরোটা, যেকোনো অবস্থায়: ফেরানোর উত্তরে (turned.rs)। express-session-এর নিয়মে পড়া ও লেখা।
pub struct Whole {
    /// নেই = নতুন অতিথি, কিছু রাখতে হলে তবেই তৈরি হয়
    sid: Option<String>,
    raw: String,
    expire: f64,
    pub sess: Value,
    before: Value,
    ttl_ms: u64,
    pub cookies: Vec<String>,
}
impl Sessions {
    pub async fn whole(&self, h: &HeaderMap, db: &Client, read: bool) -> Option<Whole> {
        if h.get_all(header::COOKIE).iter().count() > 1 || cookie(h, "livo_art").is_some() {
            return None;
        }
        if self.secure && h.get("x-forwarded-proto").and_then(|v| v.to_str().ok()).and_then(|v| v.split(',').next()).map(str::trim) != Some("https") {
            return None;
        }
        let mut w = Whole { sid: None, raw: String::new(), expire: 0.0, sess: serde_json::json!({}), before: serde_json::json!({}), ttl_ms: GUEST_MS, cookies: Vec::new() };
        if let Some((raw, sid)) = cookie(h, "connect.sid").and_then(|raw| Some((raw, self.verify(raw)?))) {
            let row = db.query_opt("SELECT sess::text, EXTRACT(EPOCH FROM expire AT TIME ZONE current_setting('TimeZone'))::float8 FROM user_sessions WHERE sid = $1 AND expire > NOW()", &[&sid]).await.noted()?;
            if let Some(r) = row {
                w.sess = serde_json::from_str(&r.try_get::<_, String>(0).noted()?).ok()?;
                w.expire = r.try_get(1).noted()?;
                w.before = w.sess.clone();
                (w.sess.is_object() && w.sess["cookie"]["secure"].as_bool() == Some(self.secure)).then_some(())?;
                (w.sid, w.raw) = (Some(sid), raw.into());
            }
        }
        let s = &mut w.sess;
        for k in ["pending2FA", "pendingEnrollment"] {
            // মেয়াদ শেষ হওয়া আধা-লগইন
            if s[k].is_object() && !s[k]["at"].as_f64().is_some_and(|at| now_ms() - at < 600_000.0) {
                for k in ["pending2FA", "pendingEnrollment", "pendingEnrollmentSecret"] {
                    if !s[k].is_null() {
                        s[k] = Value::Null;
                    }
                }
            }
        }
        flash_of(s)?;
        let admin = s["user"]["role"].as_str().is_some_and(|r| r.eq_ignore_ascii_case("admin"));
        let refresh = cookie(h, "livo_rt").is_some() && self.persistent;
        if s["user"].is_object() {
            i32::try_from(s["user"]["id"].as_i64()?).ok()?;
            if refresh && !admin && read {
                (now_ms() - s["rtRotatedAt"].as_f64().filter(|t| *t > 0.0)? < self.rotate_after_ms).then_some(())?;
            }
            (!read || s["liveLaunchAt"].is_null()).then_some(())?;
            if admin {
                (Whole::left(s)? > 0.0).then_some(())?;
                if now_ms() - s["adminSeenAt"].as_f64()? > 60_000.0 {
                    s["adminSeenAt"] = (now_ms() as i64).into();
                }
            }
            if s["langRestored"] != true {
                s["langRestored"] = true.into();
                let own = |s: &Value| s["lang"].as_str().is_some_and(|l| !l.is_empty());
                if let Some(l) = cookie(h, "lang").filter(|l| !own(s) && matches!(*l, "en" | "bn")) {
                    s["lang"] = l.into();
                    w.cookies.push("lang=; Path=/; Expires=Thu, 01 Jan 1970 00:00:00 GMT".into());
                }
                if !own(s) {
                    let r = db.query_opt("SELECT preferred_language::text FROM users WHERE id = $1", &[&(s["user"]["id"].as_i64()? as i32)]).await.noted()?;
                    if let Some(l) = r.and_then(|r| r.try_get::<_, Option<String>>(0).ok()?).filter(|l| l == "en" || l == "bn") {
                        s["lang"] = l.into();
                    }
                }
            }
            crate::db::of_user(db, s["user"]["id"].as_i64()? as i32).await?;
            w.ttl_ms = if admin { Whole::left(s)?.max(1.0) as u64 } else { USER_MS };
        } else if refresh && read {
            // রিফ্রেশ কুকি লগইন ফিরিয়ে আনে
            return None;
        } else if let Some(id) = s["agent"]["id"].as_i64() {
            crate::db::of_agent(db, id).await?;
            w.ttl_ms = USER_MS;
        }
        Some(w)
    }
    /// সেশন শেষ: সারি মোছে, খোলা সংযোগও
    pub async fn end(&self, w: &Whole, db: &Client) -> Option<()> {
        let Some(sid) = &w.sid else { return Some(()) };
        db.execute("DELETE FROM user_sessions WHERE sid = $1", &[sid]).await.noted().map(|_| ())
    }
    /// বদল হয়ে থাকলে লেখে, নইলে মেয়াদ বাড়ায়। ফেরত: কুকি দিতে হলে সেশন
    pub async fn finish(&self, w: &mut Whole, db: &Client) -> Option<Option<Session>> {
        let same = |a: &Value, b: &Value| {
            let bare = |v: &Value| v.as_object().map(|o| o.iter().filter(|(k, _)| *k != "cookie").map(|(k, v)| (k.clone(), v.clone())).collect::<std::collections::BTreeMap<_, _>>());
            bare(a) == bare(b)
        };
        let changed = !same(&w.sess, &w.before);
        if w.sid.is_none() {
            if !changed {
                return Some(None);
            }
            return self.guest(db, None, &w.sess).await.map(Some);
        }
        let ttl_ms = w.ttl_ms;
        let mut s = Session { user: None, lang: None, csrf: None, captcha: false, launched: None, lobby: None, sid: w.sid.clone()?, raw: w.raw.clone(), ttl_ms, expire: w.expire };
        if changed || w.sess["cookie"]["originalMaxAge"].as_u64() != Some(ttl_ms) {
            let till = (now_ms() + ttl_ms as f64) / 1000.0;
            w.sess["cookie"]["originalMaxAge"] = ttl_ms.into();
            db.execute(
                "UPDATE user_sessions SET expire = to_timestamp(CEIL($2::float8)), sess = jsonb_set($3::text::jsonb, '{cookie,expires}', to_jsonb(to_char(to_timestamp($2::float8) AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')))::json WHERE sid = $1",
                &[&s.sid, &till, &w.sess.to_string()],
            )
            .await
            .noted()?;
            s.expire = till;
        } else {
            self.touch(&s, db).await?;
        }
        Some(Some(s))
    }
}
impl Whole {
    /// অ্যাডমিনের সেশনের আর কত বাকি
    fn left(s: &Value) -> Option<f64> {
        let day = 86_400_000.0;
        Some((s["adminSeenAt"].as_f64()? + 30.0 * day).min(s["adminLoginAt"].as_f64()? + 90.0 * day) - now_ms())
    }
}

/// app.js: সেশনের ভাষা, নইলে কুকি, নইলে বাংলা
pub fn is_english(s: Option<&Session>, h: &HeaderMap) -> bool {
    s.and_then(|s| s.lang.as_deref()).filter(|l| !l.is_empty()).or_else(|| cookie(h, "lang")) == Some("en")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sessions() -> Sessions {
        Sessions { secret: b"keyboard cat".to_vec(), secure: true, rotate_after_ms: 86_400_000.0, persistent: true }
    }
    fn signed(sid: &str) -> String {
        let mut m = Hmac::<Sha256>::new_from_slice(b"keyboard cat").unwrap();
        m.update(sid.as_bytes());
        format!("s%3A{sid}.{}", BASE64_STANDARD_NO_PAD.encode(m.finalize().into_bytes()).replace('+', "%2B").replace('/', "%2F"))
    }

    #[test]
    fn signature() {
        let s = sessions();
        let good = signed("abc-_1");
        assert_eq!(s.verify(&good).as_deref(), Some("abc-_1"));
        for bad in [good.replace("abc", "abd"), good[..good.len() - 2].to_string(), "abc".into(), "s%3Aabc".into(), "s%3Aabc.".into(), "%".into(), String::new()] {
            assert_eq!(s.verify(&bad), None, "{bad}");
        }
    }

    #[test]
    fn only_steady_sessions() {
        let s = sessions();
        let ok = json!({ "cookie": { "originalMaxAge": USER_MS, "secure": true }, "user": { "id": 7, "role": "user", "coins": "5.00" }, "langRestored": true, "csrfSecret": "x", "lang": "en", "rtRotatedAt": now_ms() });
        let check = |v: &Value, refresh| s.steady(v, "sid".into(), "raw", 0.0, refresh).is_some();
        assert!(check(&ok, true));
        let mut played = ok.clone();
        played["liveLaunchAt"] = json!(5);
        assert_eq!(s.steady(&played, "sid".into(), "raw", 0.0, true).and_then(|s| s.launched), Some(5.0));
        for (key, value) in [("flash", json!({ "error": ["x"] })), ("agent", json!({ "id": 1 })), ("pending2FA", json!({ "id": 1 })), ("langRestored", json!(null)), ("csrfSecret", json!(null)),
            ("user", json!({ "id": 7, "role": "Admin" })), ("cookie", json!({ "originalMaxAge": GUEST_MS, "secure": true })), ("cookie", json!({ "originalMaxAge": USER_MS, "secure": false }))] {
            let mut v = ok.clone();
            v[key] = value;
            assert!(!check(&v, false), "{key}");
        }
        let mut old = ok.clone();
        old["rtRotatedAt"] = json!(now_ms() - 90_000_000.0);
        assert!(check(&old, false) && !check(&old, true), "টোকেন বদলানোর সময় হলে Node");
        let guest = json!({ "cookie": { "originalMaxAge": GUEST_MS, "secure": true }, "csrfSecret": "x" });
        assert!(check(&guest, false) && !check(&guest, true), "রিফ্রেশ কুকিসহ অতিথি: Node লগইন ফেরায়");
    }

    #[test]
    fn first_cookie_wins() {
        let mut h = HeaderMap::new();
        h.insert(header::COOKIE, HeaderValue::from_static("a=1; connect.sid=x; connect.sid=y;b=2"));
        assert_eq!((cookie(&h, "connect.sid"), cookie(&h, "b"), cookie(&h, "sid")), (Some("x"), Some("2"), None));
    }
}
