//! লগইন-সেশন: connect.sid-এর সই যাচাই ও user_sessions থেকে সেশন পড়া (express-session + connect-pg-simple)।
//!
//! শুধু "স্থির" সেশন এখানে গণ্য হয়: Node যেটায় কিছু লিখত, বদলাত বা বাতিল করত না। বাকি সবকিছুতে None → turned.rs।
use base64::prelude::{Engine, BASE64_STANDARD_NO_PAD};
use hmac::{Hmac, KeyInit, Mac};
use hyper::header::{self, HeaderMap, HeaderValue};
use serde_json::Value;
use sha2::Sha256;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use subtle::ConstantTimeEq;
use tokio_postgres::Client;

use crate::db::Noted;

pub const USER_MS: u64 = 30 * 24 * 3600 * 1000;
/// অ্যাডমিন এতক্ষণ কাজ না করলে লগআউট
pub const ADMIN_MS: u64 = 24 * 3600 * 1000;
/// কাজ করতে থাকলেও লগইনের এতক্ষণ পরে আবার পাসওয়ার্ড ও 2FA
pub const ADMIN_MOST_MS: u64 = 7 * 24 * 3600 * 1000;
pub const GUEST_MS: u64 = 2 * 3600 * 1000;
/// কুকি প্রতি উত্তরে নতুন হয়; ডাটাবেসে মেয়াদ লেখা হয় এতটা পিছিয়ে গেলে
const TOUCH_EVERY: f64 = 60.0;

pub struct Sessions {
    secret: Vec<u8>,
    secure: bool,
    rotate_after_ms: f64,
    pub persistent: bool,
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
    /// জমা বার্তা: { success: [], error: [] }; যে অনুরোধ এটা পড়ে সে-ই মোছে
    pub flash: Value,
    /// জমা বার্তা বা মেয়াদের ঘর বদলে লিখতে হবে
    stale: bool,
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
    /// ব্যাকআপ ডাউনলোডের অল্প সময়ের অনুমতি: (backup id, শেষ সময় ms)
    pub grant: Option<(String, f64)>,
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
fn no_flash() -> Value {
    serde_json::json!({ "success": [], "error": [] })
}
/// জমা বার্তা, শুধু এই দুই ধরনের
fn flash_of(s: &Value) -> Value {
    let list = |k: &str| match &s["flash"][k] {
        Value::Array(a) => a.iter().filter(|v| v.is_string()).cloned().collect(),
        Value::String(t) => vec![t.as_str().into()],
        _ => Vec::new(),
    };
    serde_json::json!({ "success": list("success"), "error": list("error") })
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
        // SESSION_SECRET না থাকলে কোনো সেশন চেনা যায় না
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
    pub async fn fresh(&self, tx: &tokio_postgres::Transaction<'_>, old: &str, sess: Value, ttl_ms: u64) -> Option<Session> {
        tx.execute("DELETE FROM user_sessions WHERE sid = $1", &[&old]).await.noted()?;
        self.fresh_row(tx, sess, ttl_ms).await
    }
    async fn fresh_row(&self, tx: &impl tokio_postgres::GenericClient, mut sess: Value, ttl_ms: u64) -> Option<Session> {
        let mut b = [0u8; 24];
        getrandom::fill(&mut b).ok()?;
        let sid = base64::prelude::BASE64_URL_SAFE_NO_PAD.encode(b);
        let expire = now_ms() + ttl_ms as f64;
        let iso: String = tx.query_one("SELECT to_char(to_timestamp($1) AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')", &[&(expire / 1000.0)]).await.noted()?.try_get(0).noted()?;
        sess["cookie"] = serde_json::json!({ "originalMaxAge": ttl_ms, "expires": iso, "secure": self.secure, "httpOnly": true, "path": "/", "sameSite": "lax" });
        tx.execute("INSERT INTO user_sessions (sid, sess, expire) VALUES ($1, $2::text::json, to_timestamp($3))", &[&sid, &sess.to_string(), &(expire / 1000.0).ceil()]).await.noted()?;
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.secret).ok()?;
        mac.update(sid.as_bytes());
        let sig = BASE64_STANDARD_NO_PAD.encode(mac.finalize().into_bytes()).replace('+', "%2B").replace('/', "%2F");
        Some(Session { user: None, lang: None, csrf: sess["csrfSecret"].as_str().map(String::from), captcha: false, launched: None, lobby: None, raw: format!("s%3A{sid}.{sig}"), sid, ttl_ms, expire: expire / 1000.0, flash: no_flash(), stale: false })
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
        Some(Session { user: None, lang: None, csrf: csrf.map(String::from), captcha: false, launched: None, lobby: None, raw: format!("s%3A{sid}.{sig}"), sid, ttl_ms: GUEST_MS, expire: expire / 1000.0, flash: no_flash(), stale: false })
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
    /// কুকির সই মিললে সেশনের নাম; ডাটাবেস লাগে না
    pub fn sid(&self, h: &HeaderMap) -> Option<String> {
        self.verify(cookie(h, "connect.sid")?)
    }
    pub async fn plain(&self, h: &HeaderMap, db: &Client) -> Option<(String, Value)> {
        let sid = self.verify(cookie(h, "connect.sid")?)?;
        let row = db.query_opt("SELECT sess::text FROM user_sessions WHERE sid = $1 AND expire > NOW()", &[&sid]).await.noted()??;
        Some((sid, serde_json::from_str(&row.try_get::<_, String>(0).noted()?).ok()?))
    }

    /// বাইরের None = ডাটাবেসে সমস্যা। ভেতরের None = কোনো সেশন নেই (নতুন অতিথি)।
    /// রিফ্রেশ কুকিতে লগইন ফেরানো, ভাষা, মেয়াদ: যা বসাতে হয় এখানেই লেখা হয়ে যায়
    pub async fn load(&self, h: &HeaderMap, db: &Client) -> Option<Option<Session>> {
        let mut w = self.whole(h, db).await?;
        let user = w.sess["user"].is_object();
        if user && !w.sess["csrfSecret"].is_string() {
            w.sess["csrfSecret"] = crate::accounts::random_hex(24)?.into();
        }
        if w.sid.is_none() {
            return Some(None);
        }
        if w.changed() {
            self.save(&mut w, db).await?;
        }
        w.session().map(Some)
    }

    /// অ্যাডমিনের সেশন (middleware/sessionLifetime.js): ২৪ ঘণ্টা কাজ না করলে বা লগইনের ৭ দিন পরে শেষ। অস্বাভাবিক কিছু থাকলে None
    pub async fn load_admin(&self, h: &HeaderMap, db: &Client) -> Option<Admin> {
        let session = self.load(h, db).await??;
        let u = session.user.as_ref().filter(|u| u.role.eq_ignore_ascii_case("admin"))?;
        let now = now_ms();
        // দ্বিতীয় ধাপের কোড ৫ মিনিটের মধ্যে দেওয়া (requireRecentAdmin2FA.js)
        let row = db.query_opt("SELECT sess::text FROM user_sessions WHERE sid = $1", &[&session.sid]).await.noted()??;
        let s: Value = serde_json::from_str(&row.try_get::<_, String>(0).noted()?).ok()?;
        let step = &s["adminStepUp"];
        let age = now - step["at"].as_f64().unwrap_or(f64::NEG_INFINITY);
        let confirmed = step["id"].as_i64() == Some(i64::from(u.id)) && (0.0..300_000.0).contains(&age);
        Some(Admin { grant: s["backupGrant"]["id"].as_str().zip(s["backupGrant"]["until"].as_f64()).map(|(i, u)| (i.to_string(), u)), seen: s["adminSeenAt"].as_f64().unwrap_or(now), confirmed, flash: session.flash.clone(), setup: s["pending2FASetup"]["base32"].as_str().map(String::from), session })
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

    /// সেশনের ভেতরটাসহ, যেখানে এজেন্ট বা লগইনের আধা-শেষ ধাপ থাকতে পারে। বাইরের None = turned.rs দেখবে; ভেতরের None = কোনো সেশন নেই
    pub async fn load_open(&self, h: &HeaderMap, db: &Client) -> Option<Option<Open>> {
        let mut w = self.whole(h, db).await?;
        if w.sid.is_none() {
            return Some(None);
        }
        if w.changed() {
            self.save(&mut w, db).await?;
        }
        let session = w.session()?;
        Some(Some(Open { flash: session.flash.clone(), session, sess: w.sess }))
    }
    /// সেশনের কিছু ঘর বদলায় (null = মোছে), মেয়াদসহ; জমা বার্তা দেখানো হয়ে গেলে সেটাও মোছে
    pub async fn change(&self, o: &mut Open, patch: Value, db: &Client) -> Option<()> {
        for (k, v) in patch.as_object()? {
            o.sess[k] = v.clone();
        }
        o.session.ttl_ms = if o.sess["agent"].is_object() || o.sess["user"].is_object() { USER_MS } else { GUEST_MS };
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
        self.clear(s, db).await?;
        let flash = flash.map(|(kind, message)| serde_json::json!({ kind: [message] }).to_string());
        db.execute(
            "UPDATE user_sessions SET expire = to_timestamp($2), sess = (
                 CASE WHEN $4::text IS NULL THEN f.sess ELSE jsonb_set(f.sess, '{user,coins}', to_jsonb($4::text)) END)::json
               FROM (SELECT sid, CASE WHEN $3::text IS NULL THEN sess::jsonb ELSE jsonb_set(sess::jsonb, '{flash}', $3::text::jsonb) END AS sess FROM user_sessions WHERE sid = $1) f
              WHERE user_sessions.sid = f.sid",
            &[&s.sid, &((now_ms() + s.ttl_ms as f64) / 1000.0).ceil(), &flash, &coins],
        )
        .await
        .noted()
        .map(|_| ())
    }

    /// নিজের তথ্য বদলালে সেশনের user-এও; সঙ্গে পরের পাতার বার্তা
    pub async fn amend(&self, s: &Session, user: &Value, flash: Option<(&str, &str)>, db: &Client) -> Option<()> {
        self.clear(s, db).await?;
        let flash = flash.map(|(kind, message)| serde_json::json!({ kind: [message] }));
        db.execute(
            "UPDATE user_sessions SET expire = to_timestamp($2), sess = (jsonb_set(sess::jsonb, '{user}', sess::jsonb->'user' || $3::jsonb)
                 || CASE WHEN $4::jsonb IS NULL THEN '{}' ELSE jsonb_build_object('flash', $4::jsonb) END)::json WHERE sid = $1",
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
        self.clear(s, db).await?;
        db.execute("UPDATE user_sessions SET expire = to_timestamp($2), sess = (sess::jsonb || $3::jsonb)::json WHERE sid = $1", &[&s.sid, &((now_ms() + s.ttl_ms as f64) / 1000.0).ceil(), patch]).await.noted().map(|_| ())
    }
    async fn put(&self, s: &Session, at: &str, v: &Value, db: &Client) -> Option<()> {
        self.clear(s, db).await?;
        db.execute("UPDATE user_sessions SET expire = to_timestamp($2), sess = jsonb_set(sess::jsonb, $3::text::text[], $4)::json WHERE sid = $1", &[&s.sid, &((now_ms() + s.ttl_ms as f64) / 1000.0).ceil(), &at, v]).await.noted().map(|_| ())
    }

    /// দেখানো হয়ে যাওয়া বার্তা মোছা, আর মেয়াদের ঘর ঠিক করা
    async fn clear(&self, s: &Session, db: &Client) -> Option<()> {
        if s.stale {
            db.execute("UPDATE user_sessions SET sess = (sess::jsonb || jsonb_build_object('flash', '{}'::jsonb, 'cookie', (sess::jsonb->'cookie') || jsonb_build_object('originalMaxAge', $2::float8::bigint)))::json WHERE sid = $1", &[&s.sid, &(s.ttl_ms as f64)]).await.noted()?;
        }
        Some(())
    }
    pub async fn touch(&self, s: &Session, db: &Client) -> Option<()> {
        self.clear(s, db).await?;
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
    pub sid: Option<String>,
    raw: String,
    expire: f64,
    pub sess: Value,
    before: Value,
    ttl_ms: u64,
}
impl Sessions {
    pub async fn whole(&self, h: &HeaderMap, db: &Client) -> Option<Whole> {
        let visit = VISIT.try_with(Clone::clone).unwrap_or_default();
        let mut w = Whole { sid: None, raw: String::new(), expire: 0.0, sess: serde_json::json!({}), before: serde_json::json!({}), ttl_ms: GUEST_MS };
        if self.persistent && cookie(h, "livo_art").is_some() {
            send_cookie("livo_art", "livo_art=; Path=/admin; Expires=Thu, 01 Jan 1970 00:00:00 GMT".into());
        }
        // এই অনুরোধেই লগইন ফিরে থাকলে নতুনটা
        let fresh = visit.restored.lock().ok()?.clone();
        let given = match &fresh {
            Some((raw, sid)) => Some((raw.clone(), sid.clone())),
            None => cookie(h, "connect.sid").and_then(|raw| Some((raw.to_string(), self.verify(raw)?))),
        };
        if let Some((raw, sid)) = given {
            let row = db.query_opt("SELECT sess::text, EXTRACT(EPOCH FROM expire AT TIME ZONE current_setting('TimeZone'))::float8 FROM user_sessions WHERE sid = $1 AND expire > NOW()", &[&sid]).await.noted()?;
            if let Some(r) = row {
                w.sess = serde_json::from_str(&r.try_get::<_, String>(0).noted()?).unwrap_or_default();
                w.expire = r.try_get(1).noted()?;
                if w.sess.is_object() {
                    (w.sid, w.raw) = (Some(sid), raw);
                } else {
                    w.sess = serde_json::json!({});
                }
                w.before = w.sess.clone();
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
        if !s["user"].is_null() && s["user"]["id"].as_i64().and_then(|i| i32::try_from(i).ok()).is_none() {
            s.as_object_mut()?.remove("user");
        }
        let mut admin = Whole::is_admin(s);
        if admin {
            if s["adminLoginAt"].as_f64().is_none_or(|t| t <= 0.0) {
                s["adminLoginAt"] = (now_ms() as i64).into();
                s["adminSeenAt"] = (now_ms() as i64).into();
            }
            let agent = h.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
            let id = s["user"]["id"].as_i64().unwrap_or(0) as i32;
            if Whole::left(s) <= 0.0 || !crate::sentinel::same_machine(db, w.sid.as_deref().unwrap_or(""), id, agent, &visit.ip).await? {
                // ২৪ ঘণ্টা কাজ না করলে, লগইনের ৭ দিন পরে, বা কুকিটা অন্য যন্ত্রে গেলে শেষ
                if let Some(sid) = w.sid.take() {
                    db.execute("DELETE FROM user_sessions WHERE sid = $1", &[&sid]).await.noted()?;
                    crate::hub::kick(&format!("sid:{sid}"));
                }
                (w.sess, w.before) = (serde_json::json!({}), serde_json::json!({}));
                admin = false;
            } else if now_ms() - s["adminSeenAt"].as_f64().unwrap_or(0.0) > 60_000.0 && !visit.background(h) {
                s["adminSeenAt"] = (now_ms() as i64).into();
            }
        }
        if let Some(raw) = cookie(h, "livo_rt").filter(|_| self.persistent && visit.restorable()) {
            if w.sess["user"].is_object() {
                if !admin {
                    self.rotate_if_due(&mut w.sess, raw, h, &visit, w.sid.as_deref().unwrap_or(""), db).await;
                }
            } else if fresh.is_none() {
                if let Some((sid, raw, sess)) = self.restore(raw, w.sid.as_deref(), h, &visit, db).await {
                    if let Ok(mut r) = visit.restored.lock() {
                        *r = Some((raw.clone(), sid.clone()));
                    }
                    w = Whole { sid: Some(sid), raw, expire: 0.0, before: sess.clone(), sess, ttl_ms: USER_MS };
                }
            }
        }
        let s = &mut w.sess;
        if let Some(id) = s["user"]["id"].as_i64() {
            let id = id as i32;
            if s["langRestored"] != true {
                s["langRestored"] = true.into();
                let own = |s: &Value| s["lang"].as_str().is_some_and(|l| !l.is_empty());
                if let Some(l) = cookie(h, "lang").filter(|l| !own(s) && matches!(*l, "en" | "bn")) {
                    s["lang"] = l.into();
                    send_cookie("lang", "lang=; Path=/; Expires=Thu, 01 Jan 1970 00:00:00 GMT".into());
                }
                if !own(s) {
                    let r = db.query_opt("SELECT preferred_language::text FROM users WHERE id = $1", &[&id]).await.noted()?;
                    if let Some(l) = r.and_then(|r| r.try_get::<_, Option<String>>(0).ok()?).filter(|l| l == "en" || l == "bn") {
                        s["lang"] = l.into();
                    }
                }
            }
            if let (Ok(mut who), Some(sid)) = (visit.who.lock(), &w.sid) {
                *who = Some(crate::sentinel::Actor { id, admin, sid: sid.clone() });
            }
            crate::db::of_user(db, id).await?;
            w.ttl_ms = if admin { Whole::left(s).max(1.0) as u64 } else { USER_MS };
        } else if let Some(id) = s["agent"]["id"].as_i64() {
            crate::db::of_agent(db, id).await?;
            w.ttl_ms = USER_MS;
        }
        Some(w)
    }

    /// রিফ্রেশ টোকেন বদলানো (services/refreshTokens.js rotateToken)
    async fn rotate(&self, raw: &str, sid: &str, h: &HeaderMap, v: &Visit, db: &Client) -> Option<Turned> {
        if raw.len() != 64 || !raw.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
            return Some(Turned::Bad);
        }
        let env = |k: &str, d: f64, least: f64| std::env::var(k).ok().map(|v| livo_core::js::to_int(&v)).filter(|n| n.is_finite() && *n >= least).unwrap_or(d);
        let grace = env("REFRESH_REUSE_GRACE_SECONDS", 300.0, 0.0);
        let hash = crate::accounts::hex(raw);
        let next = crate::accounts::random_hex(32)?;
        let agent = h.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("").chars().take(255).collect::<String>();
        // এক ক্যোয়ারিতে সব: সারির লকে একসাথে আসা দুই অনুরোধের একটাই বদলায়
        let r = db
            .query_opt(
                "WITH t AS (SELECT id, user_id, family_id, family_started_at, expires_at <= NOW() AS late, rotated_at, revoked_at FROM refresh_tokens WHERE token_hash = $1 AND kind = 'user' FOR UPDATE),
                 k AS (SELECT t.*, CASE WHEN revoked_at IS NOT NULL THEN 'bad' WHEN late THEN 'expired' WHEN rotated_at IS NULL THEN 'ok' WHEN EXTRACT(EPOCH FROM NOW() - rotated_at) <= $2::float8 THEN 'grace' ELSE 'reuse' END AS how FROM t),
                 u AS (UPDATE refresh_tokens SET rotated_at = NOW(), last_used_at = NOW() WHERE id = (SELECT id FROM k WHERE how = 'ok') RETURNING id),
                 x AS (UPDATE refresh_tokens SET revoked_at = NOW() WHERE family_id = (SELECT family_id FROM k WHERE how IN ('expired', 'reuse')) AND revoked_at IS NULL RETURNING id),
                 n AS (INSERT INTO refresh_tokens (user_id, token_hash, family_id, family_started_at, sid, ip, user_agent, expires_at, kind)
                       SELECT user_id, $3, family_id, family_started_at, $4, $5, $6, LEAST(NOW() + $7::float8 * INTERVAL '1 day', family_started_at + $8::float8 * INTERVAL '1 day'), 'user' FROM k WHERE how = 'ok' RETURNING id)
                 SELECT how, user_id, family_id::text FROM k",
                &[&hash, &grace, &crate::accounts::hex(&next), &sid, &v.ip, &agent, &env("REFRESH_TOKEN_TTL_DAYS", 60.0, 1.0), &env("REFRESH_TOKEN_FAMILY_MAX_DAYS", 180.0, 1.0)],
            )
            .await
            .noted()?;
        let Some(r) = r else { return Some(Turned::Bad) };
        let (how, user, family): (String, i32, String) = (r.try_get(0).noted()?, r.try_get(1).noted()?, r.try_get(2).noted()?);
        Some(match how.as_str() {
            "ok" => Turned::Good { user, family, next: Some(next) },
            "grace" => Turned::Good { user, family, next: None },
            "reuse" => Turned::Reused(user),
            _ => Turned::Bad,
        })
    }
    pub fn drop_refresh(&self) {
        send_cookie("livo_rt", self.forget("livo_rt"));
    }
    pub fn hand_refresh(&self, token: &str) {
        send_cookie("livo_rt", self.keep("livo_rt", token, crate::accounts::refresh_cookie_ms()));
    }
    /// লগইন করা অবস্থায় দিনে একবার টোকেন বদল (middleware/persistentSession.js rotateIfDue)। ফেরত: কী হলো
    pub async fn rotate_if_due(&self, sess: &mut Value, raw: &str, h: &HeaderMap, v: &Visit, sid: &str, db: &Client) -> &'static str {
        let last = sess["rtRotatedAt"].as_f64().unwrap_or(0.0);
        if last > 0.0 && now_ms() - last < self.rotate_after_ms {
            return "fresh";
        }
        let me = sess["user"]["id"].as_i64().unwrap_or(0) as i32;
        // আরেকজনের টোকেনও মেলাতে হয়
        let turned = crate::db::within(db, "job", async { self.rotate(raw, sid, h, v, db).await }).await;
        match turned {
            None => "fresh",
            Some(Turned::Good { user, family, .. }) if user != me => {
                crate::db::within(db, "job", async { db.execute("UPDATE refresh_tokens SET revoked_at = NOW() WHERE family_id = $1::text::uuid AND revoked_at IS NULL", &[&family]).await.noted() }).await;
                send_cookie("livo_rt", self.forget("livo_rt"));
                "mismatch"
            }
            Some(Turned::Good { next: Some(t), .. }) => {
                self.hand_refresh(&t);
                sess["rtRotatedAt"] = (now_ms() as i64).into();
                "rotated"
            }
            Some(Turned::Good { .. }) => "fresh",
            Some(Turned::Reused(user)) if user == me => {
                println!("[persistent-session] পুরনো রিফ্রেশ টোকেন বদলানো হলো: ইউজার {me}");
                match self.issue(me, sid, h, v, db).await {
                    Some(t) => {
                        self.hand_refresh(&t);
                        sess["rtRotatedAt"] = (now_ms() as i64).into();
                        "renewed"
                    }
                    None => {
                        send_cookie("livo_rt", self.forget("livo_rt"));
                        "reuse"
                    }
                }
            }
            Some(_) => {
                send_cookie("livo_rt", self.forget("livo_rt"));
                "invalid"
            }
        }
    }
    /// নতুন লগইনের টোকেন
    pub async fn issue(&self, user: i32, sid: &str, h: &HeaderMap, v: &Visit, db: &Client) -> Option<String> {
        let env = |k: &str, d: f64| std::env::var(k).ok().map(|v| livo_core::js::to_int(&v)).filter(|n| n.is_finite() && *n >= 1.0).unwrap_or(d);
        let days = env("REFRESH_TOKEN_TTL_DAYS", 60.0).min(env("REFRESH_TOKEN_FAMILY_MAX_DAYS", 180.0));
        let raw = crate::accounts::random_hex(32)?;
        let agent = h.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("").chars().take(255).collect::<String>();
        crate::db::within(db, "job", async {
            db.execute(
                "INSERT INTO refresh_tokens (user_id, token_hash, family_id, family_started_at, sid, ip, user_agent, expires_at, kind) VALUES ($1, $2, gen_random_uuid(), NOW(), $3, $4, $5, NOW() + $6::float8 * INTERVAL '1 day', 'user')",
                &[&user, &crate::accounts::hex(&raw), &sid, &v.ip, &agent, &days],
            )
            .await
            .noted()
        })
        .await?;
        Some(raw)
    }
    /// সেশন শেষ, রিফ্রেশ কুকি আছে: আবার লগইন (restoreSession)। ব্যান, সেলফ-এক্সক্লুশন বা অ্যাডমিন হলে নয়
    async fn restore(&self, raw: &str, old: Option<&str>, h: &HeaderMap, v: &Visit, db: &Client) -> Option<(String, String, Value)> {
        let turned = crate::db::within(db, "job", async { self.rotate(raw, "", h, v, db).await }).await?;
        let Turned::Good { user, family, next } = turned else {
            send_cookie("livo_rt", self.forget("livo_rt"));
            return None;
        };
        let shown = db
            .query_opt(&format!("SELECT ({})::jsonb FROM users WHERE id = $1 AND NOT COALESCE(is_banned, false) AND (self_exclude_until IS NULL OR self_exclude_until <= NOW()) AND LOWER(COALESCE(role, '')) <> 'admin'", crate::accounts::SHOWN), &[&user])
            .await
            .noted()?;
        let Some(shown) = shown else {
            crate::db::within(db, "job", async { db.execute("UPDATE refresh_tokens SET revoked_at = NOW() WHERE family_id = $1::text::uuid AND revoked_at IS NULL", &[&family]).await.noted() }).await;
            send_cookie("livo_rt", self.forget("livo_rt"));
            return None;
        };
        let shown: Value = shown.try_get(0).noted()?;
        if let Some(old) = old {
            db.execute("DELETE FROM user_sessions WHERE sid = $1", &[&old]).await.noted()?;
        }
        let sess = serde_json::json!({ "user": shown, "rtRotatedAt": now_ms() as i64 });
        let s = self.fresh_row(db, sess.clone(), USER_MS).await?;
        if let Some(t) = &next {
            self.hand_refresh(t);
            crate::db::within(db, "job", async { db.execute("UPDATE refresh_tokens SET sid = $1 WHERE token_hash = $2", &[&s.sid, &crate::accounts::hex(t)]).await.noted() }).await;
        }
        Some((s.sid, s.raw, sess))
    }
    /// সেশন শেষ: সারি মোছে, খোলা সংযোগও
    pub async fn end(&self, w: &Whole, db: &Client) -> Option<()> {
        let Some(sid) = &w.sid else { return Some(()) };
        db.execute("DELETE FROM user_sessions WHERE sid = $1", &[sid]).await.noted().map(|_| ())
    }
    /// বদল হয়ে থাকলে লেখে, নইলে মেয়াদ বাড়ায়। ফেরত: কুকি দিতে হলে সেশন
    pub async fn finish(&self, w: &mut Whole, db: &Client) -> Option<Option<Session>> {
        if w.sid.is_none() {
            return if w.changed() { self.guest(db, None, &w.sess).await.map(Some) } else { Some(None) };
        }
        if w.changed() || w.sess["cookie"]["originalMaxAge"].as_u64() != Some(w.ttl_ms) {
            self.save(w, db).await?;
        }
        let mut s = w.session()?;
        // এখানে জমা বার্তা মোছা বা বসানো হয়ে গেছে
        s.stale = false;
        self.touch(&s, db).await?;
        Some(Some(s))
    }
    async fn save(&self, w: &mut Whole, db: &Client) -> Option<()> {
        let till = (now_ms() + w.ttl_ms as f64) / 1000.0;
        w.sess["cookie"]["originalMaxAge"] = w.ttl_ms.into();
        w.sess["cookie"]["secure"] = self.secure.into();
        let (patch, gone) = difference(&w.before, &w.sess);
        db.execute(
            "UPDATE user_sessions SET expire = to_timestamp(CEIL($2::float8)), sess = jsonb_set((sess::jsonb - $4::text[]) || $3::text::jsonb, '{cookie,expires}', to_jsonb(to_char(to_timestamp($2::float8) AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')))::json WHERE sid = $1",
            &[&w.sid, &till, &patch.to_string(), &gone],
        )
        .await
        .noted()?;
        (w.expire, w.before) = (till, w.sess.clone());
        Some(())
    }
}
/// শুধু যে ঘর এই অনুরোধ বদলেছে (আর যেগুলো মুছেছে)। পুরোটা লিখলে পাশাপাশি চলা অন্য অনুরোধের বদল, যেমন এইমাত্র দেওয়া 2FA, মুছে যেত
fn difference(before: &Value, now: &Value) -> (Value, Vec<String>) {
    let patch: serde_json::Map<String, Value> = now.as_object().into_iter().flatten().filter(|(k, v)| *k == "cookie" || before.get(k.as_str()) != Some(*v)).map(|(k, v)| (k.clone(), v.clone())).collect();
    let gone = before.as_object().into_iter().flatten().map(|(k, _)| k).filter(|k| now.get(k.as_str()).is_none()).cloned().collect();
    (Value::Object(patch), gone)
}
impl Whole {
    /// অ্যাডমিনের সেশনের আর কত বাকি
    fn left(s: &Value) -> f64 {
        let at = |k: &str| s[k].as_f64().unwrap_or(0.0);
        (at("adminSeenAt") + ADMIN_MS as f64).min(at("adminLoginAt") + ADMIN_MOST_MS as f64) - now_ms()
    }
    fn is_admin(s: &Value) -> bool {
        s["user"]["role"].as_str().is_some_and(|r| r.eq_ignore_ascii_case("admin"))
    }
    fn changed(&self) -> bool {
        let bare = |v: &Value| v.as_object().map(|o| o.iter().filter(|(k, _)| *k != "cookie").map(|(k, v)| (k.clone(), v.clone())).collect::<std::collections::BTreeMap<_, _>>());
        bare(&self.sess) != bare(&self.before)
    }
    pub fn session(&self) -> Option<Session> {
        let s = &self.sess;
        let text = |k: &str| s[k].as_str().filter(|v| !v.is_empty()).map(String::from);
        let user = s["user"].is_object().then(|| {
            Some(User { id: i32::try_from(s["user"]["id"].as_i64()?).ok()?, role: s["user"]["role"].as_str().unwrap_or("").into(), coins: s["user"]["coins"].clone(), raw: s["user"].clone() })
        });
        let user = match user {
            Some(u) => Some(u?),
            None => None,
        };
        // বার্তা দেখানোর পর connect-flash খালি {} রেখে যায়; সেটা "কিছু নেই"
        let stale = s["flash"].as_object().is_some_and(|f| !f.is_empty()) || s["cookie"]["originalMaxAge"].as_u64() != Some(self.ttl_ms) && !Whole::is_admin(s);
        Some(Session { user, lang: text("lang"), csrf: text("csrfSecret"), captcha: s["loginCaptchaRequired"] == true, launched: s["liveLaunchAt"].as_f64(), lobby: text("lobbyReturn"), sid: self.sid.clone()?, raw: self.raw.clone(), ttl_ms: self.ttl_ms, expire: self.expire, flash: flash_of(s), stale })
    }
}
impl Session {
    /// এই পাতা জমা বার্তা পড়ে না, তাই মোছেও না
    pub fn keep_flash(&mut self) {
        self.stale = false;
    }
}

enum Turned {
    /// next না থাকলে পাশাপাশি আসা আরেক অনুরোধ এইমাত্র বদলেছে
    Good { user: i32, family: String, next: Option<String> },
    Reused(i32),
    Bad,
}
type Made = std::sync::Arc<std::sync::Mutex<Option<(String, String)>>>;
/// এই অনুরোধটা কেমন; সেশন পড়ার নিয়ম এর ওপর নির্ভর করে
#[derive(Clone, Default)]
pub struct Visit {
    pub read: bool,
    pub path: String,
    pub ip: String,
    /// অনুরোধের পরিচয় (middleware/requestId.js); উত্তরে, অডিটে ও Node-এ একই
    pub id: Option<HeaderValue>,
    /// অন্য ঠিকানা থেকে ডাকা GET-এর Origin; কাজের কোডে যায় না, উত্তরে বসে (main.rs)
    pub origin: std::sync::Arc<std::sync::Mutex<Option<HeaderValue>>>,
    /// রিফ্রেশ কুকিতে এইমাত্র ফেরানো সেশন: (কুকির মান, sid)
    restored: Made,
    /// সেশন পড়ার পরে: এই অনুরোধ কার
    who: std::sync::Arc<std::sync::Mutex<Option<crate::sentinel::Actor>>>,
    cookies: std::sync::Arc<std::sync::Mutex<Vec<(&'static str, String)>>>,
}
tokio::task_local! {
    static VISIT: Visit;
}
impl Visit {
    pub fn actor(&self) -> Option<crate::sentinel::Actor> {
        self.who.lock().ok()?.clone()
    }
    pub fn new(read: bool, path: String, ip: String, id: Option<HeaderValue>) -> Visit {
        Visit { read, path, ip, id, ..Visit::default() }
    }
    /// লগইন ফেরানো ও টোকেন বদল শুধু সাধারণ পাতা দেখায় (middleware/persistentSession.js isRestorablePath)
    fn restorable(&self) -> bool {
        self.read && !["/health", "/ready", "/metrics", "/provider", "/socket.io", "/wallet-callback", "/payment/sslcommerz", "/telegram-webhook", "/logout", "/admin/logout"].iter().any(|p| self.path.strip_prefix(p).is_some_and(|r| r.is_empty() || r.starts_with('/')))
    }
    /// পাতা নিজে থেকে যা ডাকে তাতে অ্যাডমিনের "কাজ করছে" ধরা হয় না
    fn background(&self, h: &HeaderMap) -> bool {
        let text = |k: &str| h.get(k).and_then(|v| v.to_str().ok()).unwrap_or("");
        if self.path == "/auth/refresh" {
            return true;
        }
        if !self.read {
            return false;
        }
        match text("sec-fetch-mode") {
            "" => text("x-requested-with").eq_ignore_ascii_case("xmlhttprequest") || text("accept").starts_with("application/json"),
            m => m != "navigate",
        }
    }
}
pub async fn visiting<T>(v: Visit, work: impl std::future::Future<Output = T>) -> T {
    VISIT.scope(v, work).await
}
pub fn visit() -> Visit {
    VISIT.try_with(Clone::clone).unwrap_or_default()
}
/// উত্তরের সাথে যাবে; একই নামের আগেরটা বদলে যায়
fn send_cookie(name: &'static str, line: String) {
    VISIT.try_with(|v| {
        if let Ok(mut c) = v.cookies.lock() {
            c.retain(|x| x.0 != name);
            c.push((name, line));
        }
    })
    .ok();
}
/// উত্তরে বসানোর কুকি, own-এ যেগুলোর নাম আছে সেগুলো বাদে
pub fn outgoing(own: &[String]) -> Vec<String> {
    VISIT.try_with(|v| v.cookies.lock().map(|c| c.iter().filter(|(n, _)| !own.iter().any(|o| o.starts_with(&format!("{n}=")))).map(|(_, l)| l.clone()).collect()).unwrap_or_default()).unwrap_or_default()
}

/// app.js: সেশনের ভাষা, নইলে কুকি, নইলে বাংলা
pub fn is_english(s: Option<&Session>, h: &HeaderMap) -> bool {
    s.and_then(|s| s.lang.as_deref()).filter(|l| !l.is_empty()).or_else(|| cookie(h, "lang")) == Some("en")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_own_changes_are_written() {
        let before = json!({ "cookie": 1, "adminStepUp": { "id": 0 }, "flash": {}, "old": 1 });
        let now = json!({ "cookie": 1, "adminStepUp": { "id": 0 }, "flash": { "error": ["x"] }, "new": null });
        assert_eq!(difference(&before, &now), (json!({ "cookie": 1, "flash": { "error": ["x"] }, "new": null }), vec!["old".to_string()]));
    }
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
    fn whole_to_session() {
        let w = |sess: Value, ttl| Whole { sid: Some("sid".into()), raw: "raw".into(), expire: 0.0, before: json!({}), sess, ttl_ms: ttl };
        let ok = json!({ "cookie": { "originalMaxAge": USER_MS, "secure": true }, "user": { "id": 7, "role": "user", "coins": "5.00" }, "langRestored": true, "csrfSecret": "x", "lang": "en", "liveLaunchAt": 5 });
        let s = w(ok.clone(), USER_MS).session().unwrap();
        assert!(s.user.is_some_and(|u| u.id == 7) && s.launched == Some(5.0) && !s.stale && s.csrf.as_deref() == Some("x"));
        let mut told = ok;
        told["flash"] = json!({ "error": ["ক"] });
        let s = w(told, USER_MS).session().unwrap();
        assert!(s.stale && s.flash["error"][0] == "ক");
        assert!(w(json!({ "cookie": { "originalMaxAge": USER_MS } }), GUEST_MS).session().unwrap().stale);
    }

    #[test]
    fn first_cookie_wins() {
        let mut h = HeaderMap::new();
        h.insert(header::COOKIE, HeaderValue::from_static("a=1; connect.sid=x; connect.sid=y;b=2"));
        assert_eq!((cookie(&h, "connect.sid"), cookie(&h, "b"), cookie(&h, "sid")), (Some("x"), Some("2"), None));
    }
}
