//! লগইন, রেজিস্ট্রেশন, লগআউট ও সরাসরি নতুন পাসওয়ার্ড (routes/auth.js)।
//!
//! সফল পথ, আর লগইনে ভুল পাসওয়ার্ড, এখানে মেটে। CAPTCHA, ব্যান, অ্যাডমিন, ধাপে-ধাপে যাচাই, ভুল ফর্ম: সব Node-এ,
//! তার আগে এখানে বাড়ানো গোনা ফেরত দেওয়া হয়, যাতে একটা চেষ্টা দুবার না গোনা হয়।
//!
//! ব্যর্থ চেষ্টার গোনা Node-এর একই খাতায় (rate_limits)। গোনা বাড়ে পাসওয়ার্ড মেলানোর *আগে*, তাই একসাথে
//! হাজারটা অনুমান পাঠালেও সীমার বেশি মেলানো হয় না।
use hyper::http::request::Parts;
use hyper::{header, Response};
use livo_core::{js, password};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::{OnceCell, Semaphore};
use tokio_postgres::Client;

use crate::claims::below;
use crate::db::Noted;
use crate::limits::{Limit, Who, GUEST, USER};
use crate::proxy::Node;
use crate::reads::{Reads, Reply};
use crate::session::{cookie, is_english, Session};
use crate::texts::Texts;
use crate::Body;

/// utils/passwordPolicy.js BCRYPT_COST
const COST: u32 = 12;
const QUARTER: Duration = Duration::from_secs(900);
/// app.js loginLimiter ও registerLimiter
const TRIES: Limit = Limit { max: 10, window: QUARTER };
/// routes/auth.js directResetAccountLimiter ও directResetIpLimiter
const RESETS: Limit = Limit { max: 5, window: Duration::from_secs(3600) };
const RESETS_PER_IP: i32 = 20;
/// routes/auth.js DIRECT_RESET_FLOOR_MS: অ্যাকাউন্ট আছে কি না সময় দেখেও বোঝা যায় না
const RESET_FLOOR: Duration = Duration::from_millis(400);
/// (খাতার নাম, সর্বোচ্চ): IP, অ্যাকাউন্ট+IP; নরম সীমা (CAPTCHA) অ্যাকাউন্ট-জোড়া (middleware/loginLimiters.js)
const PER_IP: i32 = 100;
const SOFT: i32 = 8;
/// services/botDetection.js: ১০ সেকেন্ডে এতগুলো হলে সন্দেহ
const BURST: usize = 20;
const BURST_WINDOW: Duration = Duration::from_secs(10);
const MIN_FILL_MS: f64 = 1200.0;
const BOTS: [&str; 25] = [
    "curl", "wget", "python-requests", "python-urllib", "scrapy", "headlesschrome", "phantomjs", "selenium", "puppeteer", "playwright", "libwww", "httpclient", "okhttp", "axios/", "node-fetch",
    "go-http-client", "java/", "ruby", "perl", "bot", "spider", "crawler", "crawl", "http-client", "scan",
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Door {
    Login,
    Register,
    Logout,
    /// নম্বর, ইমেইল বা ইউজার আইডি দিয়ে নতুন পাসওয়ার্ড
    Forgot,
}

pub struct Accounts {
    on: bool,
    /// গোনার খাতা ডাটাবেসে (Redis-এ নয়)
    shared: bool,
    seen: Mutex<HashMap<IpAddr, Vec<Instant>>>,
    /// একসাথে দুটোর বেশি পাসওয়ার্ড মেলানো নয়: বাকি অনুরোধ যেন আটকে না যায়
    hashing: Arc<Semaphore>,
    /// অ্যাকাউন্ট না থাকলেও একই কাজ হয়, তাই সময় দেখে বোঝা যায় না
    dummy: OnceCell<String>,
    ttl_ms: f64,
}

impl Accounts {
    pub fn from_env() -> Accounts {
        let var = |k: &str| std::env::var(k).unwrap_or_default().trim().to_string();
        let days = |k: &str, d: f64| var(k).parse::<f64>().ok().filter(|n| *n >= 1.0 && n.fract() == 0.0).unwrap_or(d);
        // গোনার খাতা Redis-এ, বা নতুন hash Argon2-এ হলে Node চালায়
        let redis = !var("REDIS_ENABLED").eq_ignore_ascii_case("false") && !var("REDIS_URL").is_empty();
        let off = var("RUST_LOGIN").eq_ignore_ascii_case("false") || redis || var("ARGON2_WRITE").eq_ignore_ascii_case("true");
        Accounts {
            on: !off,
            shared: !redis,
            seen: Mutex::default(),
            hashing: Arc::new(Semaphore::new(2)),
            dummy: OnceCell::new(),
            ttl_ms: days("REFRESH_TOKEN_TTL_DAYS", 60.0).min(days("REFRESH_TOKEN_FAMILY_MAX_DAYS", 180.0)) * 86_400_000.0,
        }
    }

    pub fn on(&self) -> bool {
        self.on
    }
    pub fn shared_tally(&self) -> bool {
        self.shared
    }

    /// services/botDetection.js isSuspiciousUserAgent
    pub fn human(agent: &str) -> bool {
        let low = agent.to_lowercase();
        !low.trim().is_empty() && !BOTS.iter().any(|b| low.contains(b))
    }
    pub fn calm(&self, ip: IpAddr) -> bool {
        self.on && self.see(ip) < BURST
    }

    /// লগইন ও রেজিস্ট্রেশন পাতার অনুরোধ গোনে; Node-কেও সংখ্যাটা জানানো হয়, কারণ সে সবগুলো দেখে না
    pub fn see(&self, ip: IpAddr) -> usize {
        let now = Instant::now();
        let Ok(mut m) = self.seen.lock() else { return BURST };
        if m.len() > 10_000 {
            m.retain(|_, v| v.last().is_some_and(|t| now - *t < BURST_WINDOW));
        }
        let v = m.entry(ip).or_default();
        v.retain(|t| now - *t < BURST_WINDOW);
        // পুরো তালিকা রাখার দরকার নেই, সীমা পেরোলেই যথেষ্ট
        if v.len() > BURST * 2 {
            v.remove(0);
        }
        v.push(now);
        v.len()
    }

    pub async fn matches(&self, plain: &str, stored: Option<String>) -> Option<bool> {
        let known = stored.is_some();
        let hash = match stored {
            Some(h) => h,
            None => self.dummy.get_or_try_init(|| async { self.hash("dummy-password-for-constant-time-compare").await.ok_or(()) }).await.ok()?.clone(),
        };
        let _one = self.hashing.acquire().await.ok()?;
        let plain = plain.to_string();
        let same = tokio::task::spawn_blocking(move || bcrypt::verify(plain, &hash).unwrap_or(false)).await.ok()?;
        Some(known && same)
    }
    pub async fn hash(&self, plain: &str) -> Option<String> {
        let _one = self.hashing.acquire().await.ok()?;
        let plain = plain.to_string();
        tokio::task::spawn_blocking(move || bcrypt::hash(plain, COST)).await.ok()?.ok()
    }
}

// ==================== ফর্ম ও পরিচয় ====================

pub fn unescape(s: &str) -> Option<String> {
    let mut out = Vec::with_capacity(s.len());
    let mut it = s.bytes();
    while let Some(b) = it.next() {
        out.push(match b {
            b'+' => b' ',
            b'%' => u8::from_str_radix(std::str::from_utf8(&[it.next()?, it.next()?]).ok()?, 16).ok()?,
            _ => b,
        });
    }
    String::from_utf8(out).ok()
}
/// আক্রমণের কোনো চিহ্ন থাকলে Node-এর পাহারা (services/securityShield.js classifyBody) দেখবে; এখানে একটু বেশিই ধরা হয়
pub fn fishy(s: &str) -> bool {
    let low = s.to_lowercase();
    s.contains('\0') || ["${", "<?", "etc/", "proc/", ".ini", "xp_", "schema", "pg_sleep", "union", "child_process", "mainmodule", "constructor"].iter().any(|w| low.contains(w))
}
/// শুধু জানা ঘর, প্রতিটা একবার
pub fn form(body: &[u8], known: &[&str]) -> Option<HashMap<String, String>> {
    let mut out = HashMap::new();
    for pair in std::str::from_utf8(body).ok()?.split('&').filter(|p| !p.is_empty()) {
        let (k, v) = pair.split_once('=')?;
        let v = unescape(v)?;
        (known.contains(&k) && !fishy(&v) && out.insert(k.to_string(), v).is_none()).then_some(())?;
    }
    Some(out)
}

/// utils/identity.js normalizePhone; ফোনের মতো না হলে None
pub fn phone(raw: &str) -> Option<String> {
    let body = raw.strip_prefix('+').unwrap_or(raw);
    if body.is_empty() || !body.bytes().all(|b| b.is_ascii_digit() || b" \t().-".contains(&b)) {
        return None;
    }
    let mut d: String = body.chars().filter(char::is_ascii_digit).collect();
    if let Some(rest) = d.strip_prefix("00") {
        d = rest.to_string();
    }
    let mobile = |s: &str| s.len() == 10 && s.starts_with('1') && matches!(s.as_bytes()[1], b'3'..=b'9');
    if let Some(rest) = d.strip_prefix("880").filter(|r| mobile(r)) {
        return Some(format!("0{rest}"));
    }
    if mobile(&d) {
        return Some(format!("0{d}"));
    }
    Some(d).filter(|d| !d.is_empty())
}

#[derive(Debug, PartialEq)]
pub enum Id {
    Email(String),
    Phone(String),
    Name(String),
}
impl Id {
    /// services/accountLookup.js classify
    pub fn of(raw: &str) -> Option<Id> {
        let raw = js::trim(raw);
        if raw.is_empty() || raw.len() > 254 || !raw.bytes().all(|b| (0x20..0x7f).contains(&b)) {
            return None;
        }
        if raw.contains('@') {
            return Some(Id::Email(raw.to_lowercase()));
        }
        Some(match phone(raw).filter(|p| (8..=15).contains(&p.len())) {
            Some(p) => Id::Phone(p),
            None => Id::Name(raw.to_string()),
        })
    }
    pub fn parts(&self) -> (&'static str, &str, &'static str) {
        match self {
            Id::Email(v) => ("email", v, "LOWER(email) = $1 ORDER BY (email = $1) DESC, id ASC"),
            Id::Phone(v) => ("phone", v, "phone = $1 ORDER BY id ASC"),
            Id::Name(v) => ("username", v, "LOWER(username) = LOWER($1) ORDER BY (username = $1) DESC, id ASC"),
        }
    }
    /// middleware/rateLimitPolicy.js loginAccountKey; ফোন বা ইমেইল খাতায় খোলা থাকে না
    pub fn key(&self) -> String {
        let (by, v, _) = self.parts();
        format!("acct:{}", &hex(&format!("{by}:{}", v.to_lowercase()))[..32])
    }
}
pub fn hex(s: &str) -> String {
    Sha256::digest(s.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}
/// express-rate-limit ipKeyGenerator
pub fn ip_key(ip: IpAddr) -> Option<String> {
    match ip {
        IpAddr::V4(v) => Some(format!("ip:{v}")),
        IpAddr::V6(v) if v.segments()[..4].iter().any(|s| *s != 0) => match Who::ip(ip) {
            Who::Ip(net) => Some(format!("ip:{net}/56")),
            Who::User(_) => None,
        },
        IpAddr::V6(_) => None,
    }
}
/// utils/identity.js isAllowedUsername
pub fn good_username(u: &str) -> bool {
    if !(3..=20).contains(&u.len()) || !u.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.') || !u.bytes().any(|b| b.is_ascii_alphabetic()) {
        return false;
    }
    // 01→o1, 1→l লিখে ফোন নম্বরের মতো দেখানো নাম নয়
    let d: String = u.to_lowercase().chars().filter(|c| !"_.".contains(*c)).map(|c| match c { 'o' => '0', 'i' | 'l' => '1', c => c }).collect();
    let d = d.strip_prefix("00").unwrap_or(&d);
    let looks = |s: &str| {
        let s = s.strip_prefix('0').unwrap_or(s);
        s.len() == 10 && s.bytes().all(|b| b.is_ascii_digit()) && s.starts_with('1') && matches!(s.as_bytes()[1], b'3'..=b'9')
    };
    !(looks(d) || d.strip_prefix("88").is_some_and(looks))
}
fn good_email(e: &str) -> bool {
    let part = |s: &str, extra: &[u8]| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || extra.contains(&b));
    e.len() <= 254 && e.split_once('@').is_some_and(|(a, b)| part(a, b"._%+-") && part(b, b".-") && b.rsplit_once('.').is_some_and(|(x, y)| !x.is_empty() && !y.is_empty()))
}

// ==================== গোনার খাতা (services/rateLimitStore.js) ====================

pub struct Tally {
    keys: Vec<String>,
    /// keys-এর ক্রমে: (কতবার, কত সেকেন্ড পরে শেষ)
    pub hits: Vec<(i32, u64)>,
}
impl Tally {
    pub async fn add(db: &Client, keys: Vec<String>) -> Option<Tally> {
        Tally::within(db, keys, 900).await
    }
    pub async fn within(db: &Client, keys: Vec<String>, seconds: i32) -> Option<Tally> {
        if keys.is_empty() {
            return Some(Tally { keys, hits: Vec::new() });
        }
        let rows = db
            .query(
                "INSERT INTO rate_limits AS l (key, hits, reset_at) SELECT k, 1, NOW() + $2::int * INTERVAL '1 second' FROM unnest($1::text[]) k ORDER BY k
                 ON CONFLICT (key) DO UPDATE SET
                   hits = CASE WHEN l.reset_at <= NOW() THEN 1 ELSE l.hits + 1 END,
                   reset_at = CASE WHEN l.reset_at <= NOW() THEN EXCLUDED.reset_at ELSE l.reset_at END
                 RETURNING key, hits, EXTRACT(EPOCH FROM reset_at - NOW())::float8",
                &[&keys, &seconds],
            )
            .await
            .noted()?;
        let hits = keys
            .iter()
            .map(|k| {
                let r = rows.iter().find(|r| r.try_get::<_, &str>(0).is_ok_and(|x| x == k))?;
                Some((r.try_get(1).noted()?, r.try_get::<_, f64>(2).noted()?.ceil().max(0.0) as u64))
            })
            .collect::<Option<_>>()?;
        Some(Tally { keys, hits })
    }
    /// ব্যর্থ নয়, বা Node নিজে গুনবে
    pub async fn undo(&self, db: &Client) {
        if self.keys.is_empty() {
            return;
        }
        db.execute("WITH k AS (SELECT key FROM rate_limits WHERE key = ANY($1) ORDER BY key FOR UPDATE) UPDATE rate_limits r SET hits = GREATEST(r.hits - 1, 0) FROM k WHERE r.key = k.key", &[&self.keys]).await.noted();
    }
}

/// একটা অনুরোধের সব তথ্য, যা বারবার লাগে
pub struct Visit<'a> {
    pub reads: &'a Reads,
    pub node: &'a Arc<Node>,
    pub token: &'a str,
    pub req: &'a Parts,
    pub ip: IpAddr,
    pub agent: &'a str,
    pub fingerprint: Option<&'a str>,
    pub origin: Option<&'a str>,
    pub session: Session,
    pub texts: Arc<Texts>,
}
pub struct Fresh {
    pub session: Session,
    pub refresh: Option<String>,
    pub log: i32,
}

impl Reads {
    pub fn door(&self, method: &hyper::Method, path: &str) -> Option<Door> {
        let post = *method == hyper::Method::POST;
        let door = match path {
            "/login" if post => Door::Login,
            "/register" if post => Door::Register,
            "/forgot-password" if post => Door::Forgot,
            "/logout" if post || *method == hyper::Method::GET => Door::Logout,
            _ => return None,
        };
        self.accounts.on.then_some(door)
    }

    /// None = Node মেটাবে; তখন এখানকার কোনো চিহ্ন থাকে না
    pub async fn enter(&self, door: Door, req: &Parts, body: &[u8], ip: IpAddr, seen: usize, node: &Arc<Node>, token: &str) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let origin = self.same_origin(h)?;
        let agent = text("user-agent")?;
        let db = self.db.get().await?;
        let session = self.sessions.load(h, &db).await??;
        if door == Door::Logout {
            let posted = req.method == hyper::Method::POST;
            let kind = text("content-type")?.split(';').next()?.trim();
            let token_given = match posted {
                true if kind == "application/x-www-form-urlencoded" => form(body, &["_csrf"])?.remove("_csrf"),
                true => body.is_empty().then_some(None)?,
                false => None,
            };
            let given = token_given.filter(|t| !t.is_empty()).unwrap_or(text("x-csrf-token")?.to_string());
            // অন্য সাইট থেকে আসা GET-এ Node আগে নিশ্চিত হতে বলে
            let ours = if posted { self.sessions.csrf_ok(&session, &given) } else { origin.is_none() && matches!(text("sec-fetch-site")?, "" | "same-origin" | "none") };
            ours.then_some(())?;
            return self.logout(req, &db, session, origin, node, token).await;
        }

        (text("content-type")?.split(';').next()?.trim() == "application/x-www-form-urlencoded" && session.user.is_none()).then_some(())?;
        let mut f = form(body, &["_csrf", "identifier", "username", "email", "phone", "password", "confirmPassword", "referralCode", "website", "form_rendered_at"])?;
        self.sessions.csrf_ok(&session, f.get("_csrf")?).then_some(())?;
        (!session.captcha && !self.switches(&db).await?.maintenance).then_some(())?;
        // সন্দেহ থাকলে CAPTCHA (services/botDetection.js evaluateRequest)
        let low = agent.to_lowercase();
        let filled_at: f64 = f.get("form_rendered_at").filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))?.parse().ok()?;
        let elapsed = crate::session::now_ms() - filled_at;
        let human = seen < BURST && !low.trim().is_empty() && !BOTS.iter().any(|b| low.contains(b)) && f.get("website").is_none_or(|w| js::trim(w).is_empty()) && !(0.0..MIN_FILL_MS).contains(&elapsed);
        human.then_some(())?;
        db.query_opt("SELECT 1 FROM ip_rules WHERE ip = $1", &[&ip.to_string()]).await.noted()?.is_none().then_some(())?;
        self.general.hit(Who::ip(ip), &GUEST)?;

        let texts = self.texts.get(is_english(Some(&session), h))?;
        let fingerprint = Some(text("x-device-fingerprint")?).filter(|v| !v.is_empty());
        let v = Visit { reads: self, node, token, req, ip, agent, fingerprint, origin, session, texts };
        drop(db); // পাসওয়ার্ড মেলানো ধীর; ততক্ষণ ডাটাবেস সংযোগ ধরে রাখা হয় না
        match door {
            Door::Login => v.login(&f.remove("identifier")?, &f.remove("password")?).await,
            Door::Forgot => v.forgot(&f).await,
            _ => {
                (!f.contains_key("identifier") && !crate::accounts::turnstile()).then_some(())?;
                v.register(&f).await
            }
        }
    }

    async fn logout(&self, req: &Parts, db: &Client, session: Session, origin: Option<&str>, node: &Node, token: &str) -> Option<Response<Body>> {
        let h = &req.headers;
        let user = session.user.as_ref()?.id;
        // এজেন্টের ইউজার নিজের এজেন্টের লগইন-পাতায় ফেরে
        let row = db.query_opt("SELECT a.user_link_code::text, COALESCE(a.is_blocked, false) FROM users u LEFT JOIN agents a ON a.id = u.agent_id WHERE u.id = $1", &[&user]).await.noted()??;
        let home = row.try_get::<_, Option<String>>(0).noted()?.filter(|c| !c.is_empty()).map_or("/login".to_string(), |c| format!("/p/{c}"));
        (!row.try_get::<_, bool>(1).noted()?).then_some(())?;
        if self.switches(db).await?.maintenance {
            return None;
        }
        let quota = (&USER, self.general.hit(Who::User(user), &USER)?);
        let family = cookie(h, "livo_rt").filter(|t| t.len() == 64 && t.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))).map(hex);
        db.execute(
            "WITH d AS (UPDATE device_sessions SET revoked_at = NOW() WHERE sid = $1),
                  r AS (UPDATE refresh_tokens SET revoked_at = NOW() WHERE revoked_at IS NULL AND family_id = (SELECT family_id FROM refresh_tokens WHERE token_hash = $2::text))
             DELETE FROM user_sessions WHERE sid = $1",
            &[&session.sid(), &family],
        )
        .await
        .noted()?;
        node.account(token, json!({ "kind": "logout", "sid": session.sid() })).await;
        let get = req.method == hyper::Method::GET;
        let mut reply = Reply { origin, cache: get.then_some("no-store, private"), ..Reply::found(home, accept(h)) };
        reply.cookies.push(self.sessions.forget("livo_rt"));
        self.reply(h, reply, None, None, quota)
    }
}
/// সেশনে রাখা ইউজার (utils/sessionUser.js)
pub const SHOWN: &str = r#"json_build_object('id', id, 'username', username, 'email', email, 'phone', phone, 'full_name', full_name, 'avatar', avatar, 'role', role, 'role_key', role_key, 'coins', coins::text,
                       'demo_balance', demo_balance::text, 'vip_level', vip_level, 'total_points', total_points::text, 'referral_code', referral_code, 'email_verified', email_verified,
                       'created_at', to_char(created_at, 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'), 'preferred_language', preferred_language, 'agent_id', agent_id, 'is_banned', is_banned)"#;
fn accept(h: &hyper::HeaderMap) -> &str {
    h.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or("")
}
/// services/turnstile.js configured
pub fn turnstile() -> bool {
    ["TURNSTILE_SITE_KEY", "TURNSTILE_SECRET_KEY"].iter().all(|k| std::env::var(k).is_ok_and(|v| !v.trim().is_empty()))
}

impl Visit<'_> {
    async fn login(self, identifier: &str, plain: &str) -> Option<Response<Body>> {
        let id = Id::of(identifier)?;
        let (acct, ip) = (id.key(), ip_key(self.ip)?);
        let keys = vec![format!("rl:login:ip:{ip}"), format!("rl:login:acctip:{acct}|{ip}"), format!("rl:login:acctsoft:{acct}"), format!("rl:login:acctceil:{acct}")];
        let db = self.reads.db.get().await?;
        let tally = Tally::add(&db, keys).await?;
        let (all, mine, soft) = (tally.hits[0].0, tally.hits[1], tally.hits[2].0);
        if all > PER_IP || mine.0 > TRIES.max as i32 || soft > SOFT {
            tally.undo(&db).await;
            return None;
        }
        let quota = (&TRIES, (TRIES.max - mine.0 as u32, mine.1));
        let sql = format!(
            "SELECT id, password, agent_id IS NOT NULL,
                    LOWER(COALESCE(role, '')) = 'admin' OR COALESCE(is_banned, false) OR COALESCE(must_reset_password, false) OR COALESCE(self_exclude_until > NOW(), false)
               FROM users WHERE {} LIMIT 1",
            id.parts().2
        );
        let row = match db.query_opt(&sql, &[&id.parts().1]).await.noted() {
            Some(r) => r,
            None => {
                tally.undo(&db).await;
                return None;
            }
        };
        let user: Option<i32> = row.as_ref().and_then(|r| r.try_get(0).noted());
        let stored: Option<String> = row.as_ref().and_then(|r| r.try_get(1).noted());
        let flag = |i: usize| row.as_ref().is_some_and(|r| r.try_get::<_, bool>(i).unwrap_or(true));
        drop(db);
        // Argon2 দিয়ে রাখা hash Node মেলায়
        let same = if stored.as_deref().is_some_and(|s| s.starts_with("$argon2")) { None } else { self.reads.accounts.matches(plain, stored).await };
        let db = self.reads.db.get().await?;
        let Some(same) = same else {
            tally.undo(&db).await;
            return None;
        };

        if !same || flag(2) {
            // ভুল: গোনা থেকে যায়
            self.node.account(self.token, json!({ "kind": "failed", "identifier": identifier, "user": user, "ip": self.ip.to_string(), "ua": self.agent })).await;
            self.reads.sessions.remember(&self.session, Some(("error", &self.texts.get("auth_invalid_credentials"))), None, &db).await;
            let reply = Reply { origin: self.origin, ..Reply::found("/login".into(), accept(&self.req.headers)) };
            return self.reads.reply(&self.req.headers, reply, None, Some(&self.session), quota);
        }
        tally.undo(&db).await;
        if flag(3) {
            return None;
        }
        drop(db);
        let mut db = self.reads.db.get().await?;
        let tx = db.transaction().await.noted()?;
        let shown: Value = tx
            .query_one("SELECT json_build_object('id', id, 'username', username, 'email', email, 'phone', phone, 'role', role, 'email_verified', email_verified, 'is_banned', is_banned) FROM users WHERE id = $1", &[&user?])
            .await
            .noted()?
            .try_get(0)
            .noted()?;
        let mut sess = json!({ "user": shown });
        if let Some(lang) = self.session.lang() {
            sess["lang"] = lang.into();
        }
        let fresh = self.start(&tx, user?, sess).await?;
        tx.commit().await.noted()?;
        drop(db);
        self.greet(user?, &fresh).await;
        self.welcome(fresh, Vec::new(), quota)
    }
    /// ডিভাইসের খাতা ও জালিয়াতি-পরীক্ষা Node করে
    pub async fn greet(&self, user: i32, fresh: &Fresh) {
        self.greet_as(user, fresh, &json!({})).await;
    }
    /// লগইন হয়নি (ব্যান), তবু Google জোড়ার কথা মালিককে জানানো
    pub async fn tell(&self, user: i32, more: &Value) {
        if more["linked"] == true || more["fresh"] == true {
            self.node.account(self.token, json!({ "kind": "google", "user": user, "ip": self.ip.to_string(), "ua": self.agent, "note": more })).await;
        }
    }
    pub async fn greet_as(&self, user: i32, fresh: &Fresh, more: &Value) {
        let told = json!({ "note": more, "kind": "login", "user": user, "log": fresh.log, "sid": fresh.session.sid(), "ip": self.ip.to_string(), "ua": self.agent, "fingerprint": self.fingerprint });
        self.node.account(self.token, told).await;
    }
    /// REFRESH_TOKEN_TTL_DAYS পুরো সময়টা; ডাটাবেসের মেয়াদ তার আগেও হতে পারে
    pub fn keepsakes(&self, fresh: &Fresh) -> Vec<String> {
        fresh.refresh.iter().map(|raw| self.reads.sessions.keep("livo_rt", raw, refresh_cookie_ms())).collect()
    }

    /// নতুন sid (পুরনোটা মোছে), লগইনের খাতা ও রিফ্রেশ টোকেন, এক ট্রানজেকশনে
    pub async fn start(&self, tx: &tokio_postgres::Transaction<'_>, user: i32, mut sess: Value) -> Option<Fresh> {
        let ip = self.ip.to_string();
        tx.execute("UPDATE users SET last_login = NOW(), last_ip = $1, last_device = $2, login_count = COALESCE(login_count, 0) + 1 WHERE id = $3", &[&ip, &self.agent, &user]).await.noted()?;
        let log: i32 = tx
            .query_one(
                "INSERT INTO login_logs (user_id, ip, user_agent, device_fingerprint) VALUES ($1, $2, $3, $4) RETURNING id",
                &[&user, &ip, &self.agent, &self.fingerprint],
            )
            .await
            .noted()?
            .try_get(0)
            .noted()?;
        let refresh = self.reads.sessions.persistent().then(|| random_hex(32)).flatten();
        if refresh.is_some() {
            sess["rtRotatedAt"] = (crate::session::now_ms() as u64).into();
        }
        let session = self.reads.sessions.create(tx, self.session.sid(), sess).await?;
        if let Some(raw) = &refresh {
            let clip = |s: &str, n: usize| s.chars().take(n).collect::<String>();
            tx.execute(
                "INSERT INTO refresh_tokens (user_id, token_hash, family_id, family_started_at, sid, ip, user_agent, expires_at, kind)
                 VALUES ($1, $2, gen_random_uuid(), NOW(), $3, $4, $5, NOW() + $6::float8 * INTERVAL '1 millisecond', 'user')",
                &[&user, &hex(raw), &session.sid(), &clip(&ip, 64), &clip(self.agent, 255), &self.reads.accounts.ttl_ms],
            )
            .await
            .noted()?;
        }
        Some(Fresh { session, refresh, log })
    }

    fn welcome(&self, fresh: Fresh, mut cookies: Vec<String>, quota: (&Limit, (u32, u64))) -> Option<Response<Body>> {
        cookies.extend(self.keepsakes(&fresh));
        let reply = Reply { origin: self.origin, cookies, ..Reply::found("/".into(), accept(&self.req.headers)) };
        self.reads.reply(&self.req.headers, reply, None, Some(&fresh.session), quota)
    }

    async fn register(self, f: &HashMap<String, String>) -> Option<Response<Body>> {
        let get = |k: &str| f.get(k).map(|v| js::trim(v)).unwrap_or("");
        let (username, email) = (get("username"), get("email").to_lowercase());
        let raw_phone = get("phone");
        let phone = if raw_phone.is_empty() { None } else { Some(phone(raw_phone)?) };
        let plain = f.get("password").filter(|p| !p.is_empty())?;
        let mobile = |p: &String| p.len() == 11 && p.starts_with("01");
        let policy = password::validate(&json!({ "password": plain, "own": [username, phone.as_deref().unwrap_or(""), email], "minLength": 8, "minLengthReason": "x" }));
        let fine = good_username(username)
            && (email.is_empty() || good_email(&email))
            && phone.as_ref().is_none_or(mobile)
            && policy["valid"] == true
            && f.get("confirmPassword").is_none_or(|c| c.is_empty() || c == plain);
        fine.then_some(())?;
        // রেফারেল: ফর্মের কোড, নইলে লিংকে চাপার সময় রাখা কুকি
        let clean = |s: &str| (1..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b));
        let typed = f.get("referralCode").map(String::as_str).unwrap_or("");
        let saved = cookie(&self.req.headers, "ref_code").unwrap_or("");
        (!saved.contains('%')).then_some(())?;
        let code = [typed, saved].into_iter().find(|c| clean(c));

        let mut db = self.reads.db.get().await?;
        let tally = Tally::add(&db, vec![format!("rl:register:{}", ip_key(self.ip)?)]).await?;
        let hit = tally.hits[0];
        let taken = db
            .query_opt("SELECT 1 FROM users WHERE LOWER(username) = LOWER($1) OR ($2 <> '' AND LOWER(email) = $2) OR phone = $3 LIMIT 1", &[&username, &email, &phone])
            .await
            .noted();
        if hit.0 > TRIES.max as i32 || !matches!(taken, Some(None)) {
            tally.undo(&db).await;
            return None;
        }
        drop(db);
        let hash = self.reads.accounts.hash(plain).await;
        db = self.reads.db.get().await?;
        match self.sign_up(&mut db, username, &email, phone.as_deref(), hash, code).await {
            Some((fresh, user)) => {
                drop(db);
                let told = json!({ "kind": "registered", "user": user, "log": fresh.log, "sid": fresh.session.sid(), "ip": self.ip.to_string(), "ua": self.agent, "fingerprint": self.fingerprint,
                    "username": username, "email": email, "phone": phone });
                self.node.account(self.token, told).await;
                self.welcome(fresh, vec![self.reads.sessions.forget("ref_code")], (&TRIES, (TRIES.max - hit.0 as u32, hit.1)))
            }
            // একই নাম ঠিক এই মুহূর্তে অন্য কেউ নিয়েছে, বা কোডে সংঘর্ষ: Node আবার দেখে বার্তা দেয়
            None => {
                tally.undo(&db).await;
                None
            }
        }
    }

    /// সফল হোক, অ্যাকাউন্ট না থাকুক বা যোগ্য না হোক: একই উত্তর, একই hash, একই ন্যূনতম সময়
    async fn forgot(self, f: &HashMap<String, String>) -> Option<Response<Body>> {
        let raw = f.get("identifier").or(f.get("email"))?;
        let id = Id::of(raw)?;
        let plain = f.get("password").filter(|p| !p.is_empty() && f.get("confirmPassword") == Some(p))?;
        let policy = password::validate(&json!({ "password": plain, "own": [js::trim(raw)], "minLength": 8, "minLengthReason": "x" }));
        (policy["valid"] == true).then_some(())?;
        let db = self.reads.db.get().await?;
        let found = db.query_opt(&format!("SELECT id FROM users WHERE {} LIMIT 1", id.parts().2), &[&id.parts().1]).await.noted()?;
        // নাম, নম্বর বা ইমেইল বদলে বদলে দিলেও একই অ্যাকাউন্টের একই সীমা
        let who = match found {
            Some(r) => format!("uid:{}", r.try_get::<_, i32>(0).noted()?),
            None => id.key(),
        };
        let tally = Tally::within(&db, vec![format!("rl:directreset:ip:{}", ip_key(self.ip)?), format!("rl:directreset:acct:{who}")], 3600).await?;
        let (hits, left) = tally.hits[1];
        if tally.hits[0].0 > RESETS_PER_IP || hits > RESETS.max as i32 {
            tally.undo(&db).await;
            return None;
        }
        drop(db);
        let work = async {
            let hash = self.reads.accounts.hash(plain).await?;
            tokio::join!(self.replace(&id, &hash), tokio::time::sleep(RESET_FLOOR)).0
        };
        let done = work.await;
        let db = self.reads.db.get().await?;
        if done.is_none() {
            tally.undo(&db).await;
            return None;
        }
        self.reads.sessions.remember(&self.session, Some(("success", &self.texts.get("password_reset_direct_done"))), None, &db).await;
        let reply = Reply { origin: self.origin, ..Reply::found("/login".into(), accept(&self.req.headers)) };
        self.reads.reply(&self.req.headers, reply, None, Some(&self.session), (&RESETS, (RESETS.max - hits as u32, left)))
    }

    /// services/passwordResetCodes.js directReset; None = কিছুই বদলায়নি
    async fn replace(&self, id: &Id, hash: &str) -> Option<()> {
        let mut db = self.reads.db.get().await?;
        let tx = db.transaction().await.noted()?;
        let row = tx
            .query_opt(
                &format!(
                    "SELECT id, username, CASE WHEN LOWER(COALESCE(NULLIF(role, ''), 'user')) <> 'user' THEN 'privileged_role' WHEN COALESCE(role_key, '') <> '' THEN 'privileged_role_key'
                            WHEN agent_id IS NOT NULL THEN 'agent_user' WHEN deleted_at IS NOT NULL THEN 'deleted' WHEN is_banned THEN 'banned' END
                       FROM users WHERE {} LIMIT 1 FOR UPDATE",
                    id.parts().2
                ),
                &[&id.parts().1],
            )
            .await
            .noted()?;
        let (user, name, refusal): (Option<i32>, Option<String>, Option<String>) = match row {
            Some(r) => (Some(r.try_get(0).noted()?), r.try_get(1).noted()?, r.try_get(2).noted()?),
            None => (None, None, Some("not_found".into())),
        };
        let agent = self.agent.to_string();
        if let Some(reason) = refusal {
            self.node.told(self.token, json!({ "kind": "resetrefused", "reason": reason, "user": user, "ip": self.ip.to_string(), "ua": agent, "sid": self.session.sid() }));
            return Some(());
        }
        let user = user?;
        tx.execute(
            "UPDATE users SET password = $1, password_changed_at = NOW(), password_reset_at = clock_timestamp(), password_direct_reset_at = clock_timestamp(),
                    reset_token = NULL, reset_token_expiry = NULL, must_reset_password = false, password_unusable = false WHERE id = $2",
            &[&hash, &user],
        )
        .await
        .noted()?;
        tx.execute("UPDATE password_reset_requests SET status = 'cancelled' WHERE user_id = $1 AND status = 'pending'", &[&user]).await.noted()?;
        tx.commit().await.noted()?;
        let what = json!({ "kind": "reset", "user": user, "username": name, "via": "direct", "ip": self.ip.to_string(), "ua": agent, "english": is_english(Some(&self.session), &self.req.headers) });
        crate::recover::sign_out(&db, user, what, self.node, self.token).await;
        Some(())
    }

    async fn sign_up(&self, db: &mut deadpool_postgres::Object, username: &str, email: &str, phone: Option<&str>, hash: Option<String>, code: Option<&str>) -> Option<(Fresh, i32)> {
        let tx = db.transaction().await.noted()?;
        let referrer: Option<i32> = match code {
            Some(c) => tx.query_opt("SELECT id FROM users WHERE referral_code = $1", &[&c]).await.noted()?.and_then(|r| r.try_get(0).noted()),
            None => None,
        };
        let mail = Some(email).filter(|e| !e.is_empty());
        let row = tx
            .query_one(
                &format!(r#"INSERT INTO users AS u (username, email, phone, password, role, coins, referral_code, referred_by_id, created_at) VALUES ($1, $2, $3, $4, 'user', 0, $5, $6, NOW())
                   RETURNING id, {SHOWN}"#),
                &[&username, &mail, &phone, &hash?, &referral_code(username)?, &referrer],
            )
            .await
            .noted()?;
        let (id, mut shown): (i32, Value) = (row.try_get(0).noted()?, row.try_get(1).noted()?);
        if let Some(by) = referrer {
            tx.execute("INSERT INTO referrals (referrer_id, referred_id) VALUES ($1, $2) ON CONFLICT (referred_id) DO NOTHING", &[&by, &id]).await.noted()?;
        }
        if mail.is_some() {
            shown["verification_pending"] = true.into();
        }
        let said = self.texts.get(if mail.is_some() { "register_success_verify" } else { "register_success" });
        // খোলা অন্য ট্যাবের ফর্ম যেন না ভাঙে, তাই একই CSRF টোকেন থাকে
        let mut sess = json!({ "csrfSecret": self.session.csrf(), "user": shown, "flash": { "success": [said] } });
        if let Some(lang) = self.session.lang() {
            sess["lang"] = lang.into();
        }
        let fresh = self.start(&tx, id, sess).await?;
        tx.commit().await.noted()?;
        Some((fresh, id))
    }
}

pub fn refresh_cookie_ms() -> u64 {
    std::env::var("REFRESH_TOKEN_TTL_DAYS").ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|n| *n >= 1).unwrap_or(60) * 86_400_000
}
pub fn random_hex(n: usize) -> Option<String> {
    let mut b = vec![0u8; n];
    getrandom::fill(&mut b).ok()?;
    Some(b.iter().map(|v| format!("{v:02x}")).collect())
}
/// নামের প্রথম ৪ অক্ষর + দৈব ৬ (বিভ্রান্তিকর O/0, I/1 বাদ)
pub fn referral_code(username: &str) -> Option<String> {
    const LETTERS: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut code: String = username.to_uppercase().chars().filter(char::is_ascii_alphanumeric).take(4).collect();
    if code.is_empty() {
        code = "USER".into();
    }
    for _ in 0..6 {
        code.push(LETTERS[below(32)? as usize] as char);
    }
    Some(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers() {
        for (raw, want) in [("01712345678", "01712345678"), ("+880 1712-345678", "01712345678"), ("8801712345678", "01712345678"), ("1712345678", "01712345678"), ("(017) 1234.5678", "01712345678"), ("12345678", "12345678")] {
            assert_eq!(Id::of(raw), Some(Id::Phone(want.into())), "{raw}");
        }
        assert_eq!(Id::of(" Foo@X.com "), Some(Id::Email("foo@x.com".into())));
        assert_eq!((Id::of("Sakib_1"), Id::of("1234567"), Id::of(""), Id::of("নাম")), (Some(Id::Name("Sakib_1".into())), Some(Id::Name("1234567".into())), None, None));
    }

    #[test]
    fn keys_match_node() {
        assert_eq!(ip_key("1.2.3.4".parse().unwrap()).unwrap(), "ip:1.2.3.4");
        assert_eq!(ip_key("2001:db8:1234:5678:9abc::1".parse().unwrap()).unwrap(), "ip:2001:db8:1234:5600::/56");
        assert_eq!(ip_key("2001:db8:0:1::1".parse().unwrap()).unwrap(), "ip:2001:db8::/56");
        assert_eq!(ip_key("::1".parse().unwrap()), None);
    }

    #[test]
    fn names_and_mails() {
        for good in ["abc", "Sakib.2026", "user_1", "a12"] {
            assert!(good_username(good), "{good}");
        }
        for bad in ["ab", "123456", "o1712345678", "88o1712345678", "ol7l2345678", "a b", "নাম", "abcdefghijklmnopqrstu"] {
            assert!(!good_username(bad), "{bad}");
        }
        assert!(good_email("a.b+c@x-y.co.uk") && !good_email("a@b") && !good_email("a@@b.c") && !good_email("a'b@c.d") && !good_email("@b.c") && !good_email("a@.c"));
    }

    #[test]
    fn forms() {
        let f = form(b"identifier=a%40b.com&password=p%26+%25x", &["identifier", "password"]).unwrap();
        assert_eq!((f["identifier"].as_str(), f["password"].as_str()), ("a@b.com", "p& %x"));
        for bad in ["identifier=a&identifier=b", "x=1", "password=%zz", "password=%ff", "password=a%00", "identifier=%24%7Bjndi%3A", "password=1+UNION+SELECT", "identifier[]=a", "password"] {
            assert!(form(bad.as_bytes(), &["identifier", "password"]).is_none(), "{bad}");
        }
    }

    #[test]
    fn codes() {
        let c = referral_code("sa.kib").unwrap();
        assert!(c.starts_with("SAKI") && c.len() == 10 && !c[4..].contains(['O', '0', 'I', '1']));
        assert!(referral_code("___").unwrap().starts_with("USER"));
    }
}
