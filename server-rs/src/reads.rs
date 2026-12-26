//! শুধু-পড়া রুট, যেগুলো খোলা পাতা নিজে থেকে বারবার ডাকে। উত্তর Node-এর সাথে হুবহু এক (tests/parity/reads.js)।
//!
//! নিয়ম: স্বাভাবিক অবস্থায় Rust উত্তর দেয়; কিছু লেখা, বাতিল করা, রিডাইরেক্ট বা ভুল দেখানো লাগলে, অথবা ডাটাবেসে
//! সমস্যা হলে None, অর্থাৎ Node। টাকার কোনো সিদ্ধান্ত এখানে নেই; ব্যালেন্স শুধু দেখানো হয়।
use base64::prelude::{Engine, BASE64_STANDARD_NO_PAD};
use bytes::Bytes;
use hyper::header::{self, HeaderMap, HeaderValue};
use hyper::{Method, Request, Response, StatusCode};
use serde_json::{json, Map, Value};
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tokio_postgres::Client;

use crate::assets::{accepted, compress, Encoding};
use crate::db::Db;
use crate::limits::{Counter, Who, API, GUEST, USER};
use crate::session::{is_english, Session, Sessions, User};
use crate::{full, Body};

const SETTINGS_FOR: Duration = Duration::from_secs(5);
/// একসাথে আসা অনেক অনুরোধে একবারই ডাটাবেস পড়া
const LIVE_FOR: Duration = Duration::from_secs(1);
const COMPRESS_MIN: usize = 1024;

#[derive(Clone, Copy, PartialEq)]
enum Route {
    Balance,
    LiveMatches,
    Ticker,
    Badges,
    UnreadCount,
}
impl Route {
    fn find(path: &str) -> Option<Route> {
        Some(match path {
            "/profile/api/balance" | "/coins/balance" => Route::Balance,
            "/matches/api/live" => Route::LiveMatches,
            "/api/ticker/active" => Route::Ticker,
            "/notifications/badges" => Route::Badges,
            "/notifications/count" => Route::UnreadCount,
            _ => return None,
        })
    }
    fn needs_login(self) -> bool {
        !matches!(self, Route::LiveMatches | Route::Ticker)
    }
    fn feature(self) -> Option<&'static str> {
        match self {
            Route::LiveMatches => Some("sports"),
            Route::Badges | Route::UnreadCount => Some("notifications"),
            Route::Balance | Route::Ticker => None,
        }
    }
}

/// অ্যাডমিন প্যানেলের সুইচ
#[derive(Clone)]
struct Switches {
    maintenance: bool,
    features: HashMap<String, bool>,
}

struct Live {
    at: Instant,
    /// [বাংলা, ইংরেজি]
    body: [Bytes; 2],
}

pub struct Reads {
    db: Db,
    sessions: Sessions,
    production: bool,
    stale_label: [String; 2],
    max_age_ms: f64,
    general: Counter,
    api: Counter,
    switches: Mutex<Option<(Instant, Switches)>>,
    live: tokio::sync::Mutex<Option<Live>>,
}

impl Reads {
    pub fn from_env(root: &Path) -> Result<Reads, String> {
        let var = |k: &str| std::env::var(k).unwrap_or_default();
        let production = var("NODE_ENV") == "production";
        let label = |lang: &str| -> Result<String, String> {
            let text = std::fs::read_to_string(root.join(format!("locales/{lang}.json"))).map_err(|e| format!("locales/{lang}.json: {e}"))?;
            let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            v["matches_stale_badge"].as_str().map(String::from).ok_or_else(|| "matches_stale_badge নেই".to_string())
        };
        let minutes = var("MATCH_SYNC_INTERVAL_MINUTES").trim().parse::<f64>().ok().filter(|m| *m >= 5.0).unwrap_or(15.0).floor();
        Ok(Reads {
            db: Db::from_env()?,
            sessions: Sessions::new(&var("SESSION_SECRET"), production).ok_or("SESSION_SECRET নেই")?,
            production,
            stale_label: [label("bn")?, label("en")?],
            max_age_ms: var("SPORTS_DATA_MAX_AGE_MS").trim().parse::<f64>().ok().filter(|v| *v > 0.0 && v.is_finite()).unwrap_or(minutes * 60_000.0 * 2.0),
            general: Counter::default(),
            api: Counter::default(),
            switches: Mutex::default(),
            live: tokio::sync::Mutex::default(),
        })
    }

    /// None = Node মেটাবে
    pub async fn serve<B>(&self, req: &Request<B>, ip: IpAddr) -> Option<Response<Body>> {
        let route = Route::find(req.uri().path())?;
        let h = req.headers();
        if req.method() != Method::GET || !matches!(req.uri().query(), None | Some("")) || h.contains_key(header::ORIGIN) || h.contains_key("x-request-id") || h.contains_key("x-api-key") {
            return None;
        }
        let encoding = accepted(h)?;
        let db = self.db.get().await?;
        let db: &Client = &db;
        let session = self.sessions.load(h, db).await?;
        let user = session.as_ref().and_then(|s| s.user.as_ref());
        if route.needs_login() && user.is_none() {
            return None;
        }
        let switches = self.switches(db).await?;
        if switches.maintenance || route.feature().is_some_and(|f| switches.features.get(f) != Some(&true)) {
            return None;
        }

        let coins = match user {
            Some(u) => Some(account(u, db).await?),
            None => None,
        };
        let who = user.map_or_else(|| Who::ip(ip), |u| Who::User(u.id));
        let general = if user.is_some() { &USER } else { &GUEST };
        let mut quota = (general, self.general.hit(who.clone(), general)?);
        if req.uri().path().contains("/api/") {
            quota = (&API, self.api.hit(who, &API)?);
        }

        let english = is_english(session.as_ref(), h);
        let body = match route {
            Route::Balance => {
                // সেশনের কপি পুরনো হলে Node সেটা হালনাগাদ করে (পাতার ওপরের ব্যালেন্স সেখান থেকে আসে)
                let coins = coins?;
                if user?.coins.as_str() != Some(&coins) {
                    return None;
                }
                json!({ "success": true, "coins": coins }).to_string().into()
            }
            Route::LiveMatches => self.live(db, english).await?,
            Route::Ticker => ticker(user, english, db).await?,
            Route::Badges => badges(user?.id, db).await?,
            Route::UnreadCount => {
                let n: i64 = db.query_one("SELECT COUNT(*) FROM notifications WHERE user_id = $1 AND is_read = false", &[&user?.id]).await.ok()?.try_get(0).ok()?;
                json!({ "count": n }).to_string().into()
            }
        };
        if let Some(s) = &session {
            self.sessions.touch(s, db).await?;
        }
        self.reply(h, body, encoding, session.as_ref(), quota)
    }

    async fn switches(&self, db: &Client) -> Option<Switches> {
        if let Some((at, s)) = &*self.switches.lock().ok()? {
            if at.elapsed() < SETTINGS_FOR {
                return Some(s.clone());
            }
        }
        let row = db.query_one("SELECT COALESCE((SELECT value::text FROM site_settings WHERE key = 'maintenance_mode'), '')", &[]).await.ok()?;
        let flags = db.query("SELECT key::text, COALESCE(enabled, false) FROM feature_flags", &[]).await.ok()?;
        let s = Switches {
            maintenance: row.try_get::<_, String>(0).ok()? == "true",
            features: flags.iter().map(|r| Some((r.try_get(0).ok()?, r.try_get(1).ok()?))).collect::<Option<_>>()?,
        };
        *self.switches.lock().ok()? = Some((Instant::now(), s.clone()));
        Some(s)
    }

    async fn live(&self, db: &Client, english: bool) -> Option<Bytes> {
        let mut cached = self.live.lock().await;
        if let Some(l) = cached.as_ref().filter(|l| l.at.elapsed() < LIVE_FOR) {
            return Some(l.body[usize::from(english)].clone());
        }
        let rows = db.query(LIVE_SQL, &[&self.max_age_ms]).await.ok()?;
        let mut lists: [[Vec<Value>; 4]; 2] = Default::default();
        for r in &rows {
            let m = game(r)?;
            let list = match m["sport"].as_str() {
                Some("cricket") => 0,
                Some("football") => 1,
                Some("tennis") => 2,
                _ => 3,
            };
            for (lang, lists) in lists.iter_mut().enumerate() {
                let mut m = m.clone();
                if m["data_stale"] == true {
                    m["stale_label"] = self.stale_label[lang].as_str().into();
                }
                lists[list].push(m);
            }
        }
        let body = lists.map(|[cricket, football, tennis, other]| {
            Bytes::from(json!({ "success": true, "cricket": cricket, "football": football, "tennis": tennis, "other": other }).to_string())
        });
        let out = body[usize::from(english)].clone();
        *cached = Some(Live { at: Instant::now(), body });
        Some(out)
    }

    fn reply(&self, h: &HeaderMap, body: Bytes, encoding: Option<Encoding>, session: Option<&Session>, (limit, (left, reset)): (&crate::limits::Limit, (u32, u64))) -> Option<Response<Body>> {
        // Express-এর দুর্বল ETag: দৈর্ঘ্য (hex) ও sha1
        let etag = format!("W/\"{:x}-{}\"", body.len(), &BASE64_STANDARD_NO_PAD.encode(Sha1::digest(&body))[..27]);
        let mut b = Response::builder();
        for (k, v) in SECURITY {
            b = b.header(k, v);
        }
        if self.production {
            b = b.header("Strict-Transport-Security", "max-age=31536000; includeSubDomains; preload");
        }
        b = b
            .header("X-Request-Id", request_id()?)
            .header("RateLimit-Policy", format!("{};w={}", limit.max, limit.window.as_secs()))
            .header("RateLimit-Limit", limit.max)
            .header("RateLimit-Remaining", left)
            .header("RateLimit-Reset", reset)
            .header(header::CACHE_CONTROL, "no-store, private")
            .header(header::ETAG, &etag);
        if let Some(s) = session {
            b = b.header(header::SET_COOKIE, self.sessions.cookie_header(s)?);
        }
        if crate::assets::not_modified(h, &etag)? {
            return b.header(header::VARY, "Origin").status(StatusCode::NOT_MODIFIED).body(full("")).ok();
        }
        b = b.header(header::VARY, "Origin, Accept-Encoding").header(header::CONTENT_TYPE, "application/json; charset=utf-8");
        let body = match encoding.filter(|_| body.len() >= COMPRESS_MIN) {
            Some(e) => {
                b = b.header(header::CONTENT_ENCODING, e.name());
                compress(&body, e, 4).ok()?
            }
            None => body,
        };
        b.header(header::CONTENT_LENGTH, body.len()).body(full(body)).ok()
    }
}

/// app.js-এর helmet ও নিজস্ব হেডার। JSON-এ কোনো স্ক্রিপ্ট বা ছবি নেই, তাই CSP সবচেয়ে কড়া রূপ (Node পাতার পুরো নীতিটাই পাঠায়)।
const SECURITY: [(&str, &str); 13] = [
    ("Content-Security-Policy", "default-src 'none'; frame-ancestors 'self'"),
    ("Cross-Origin-Opener-Policy", "same-origin"),
    ("Cross-Origin-Resource-Policy", "cross-origin"),
    ("Origin-Agent-Cluster", "?1"),
    ("Referrer-Policy", "strict-origin-when-cross-origin"),
    ("X-Content-Type-Options", "nosniff"),
    ("X-DNS-Prefetch-Control", "off"),
    ("X-Download-Options", "noopen"),
    ("X-Frame-Options", "SAMEORIGIN"),
    ("X-Permitted-Cross-Domain-Policies", "none"),
    ("X-XSS-Protection", "1; mode=block"),
    ("Permissions-Policy", "geolocation=(), camera=(), microphone=(), usb=(), magnetometer=(), gyroscope=(), accelerometer=(), payment=(self), fullscreen=(self)"),
    ("Access-Control-Allow-Credentials", "true"),
];

fn request_id() -> Option<HeaderValue> {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).ok()?;
    b[6] = b[6] & 0x0f | 0x40;
    b[8] = b[8] & 0x3f | 0x80;
    let x: String = b.iter().map(|v| format!("{v:02x}")).collect();
    HeaderValue::from_str(&format!("{}-{}-{}-{}-{}", &x[..8], &x[8..12], &x[12..16], &x[16..20], &x[20..])).ok()
}

/// অ্যাকাউন্ট স্বাভাবিক হলে ব্যালেন্স; ব্যান, সেলফ-এক্সক্লুশন, পাসওয়ার্ড বদল বাকি, এজেন্টের ইউজার বা ভূমিকা বদলালে None
/// (middleware/auth.js isAuth, agentUserGuard.js)
async fn account(u: &User, db: &Client) -> Option<String> {
    let row = db
        .query_opt(
            "SELECT coins::text, COALESCE(role, '')::text FROM users
              WHERE id = $1 AND agent_id IS NULL AND deleted_at IS NULL AND NOT COALESCE(is_banned, false)
                AND NOT COALESCE(must_reset_password, false) AND (self_exclude_until IS NULL OR self_exclude_until <= NOW())",
            &[&u.id],
        )
        .await
        .ok()??;
    (row.try_get::<_, String>(1).ok()? == u.role).then(|| row.try_get(0).ok())?
}

/// routes/matches.js GET /api/live-এর একই ক্যোয়ারি; সময় ISO লেখায়
const LIVE_SQL: &str = r#"
SELECT id, title, team_a, team_b, sport::text, league, status::text, score_a, score_b, overs, logo_a, logo_b,
       to_char(start_time, 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'), to_char(synced_at, 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'),
       COALESCE(provider, '') <> '' AND (synced_at IS NULL OR EXTRACT(EPOCH FROM (NOW() AT TIME ZONE 'UTC') - synced_at)::float8 * 1000 > $1)
  FROM (
    SELECT *, row_number() OVER (PARTITION BY sport ORDER BY CASE WHEN status = 'live' THEN 0 ELSE 1 END, start_time ASC NULLS LAST, id DESC) AS rn
      FROM matches
  ) ranked
 WHERE rn <= 100
 ORDER BY CASE WHEN status = 'live' THEN 0 ELSE 1 END, start_time ASC NULLS LAST, id DESC"#;

/// routes/matches.js formatMatch
fn game(r: &tokio_postgres::Row) -> Option<Value> {
    let text = |i: usize| r.try_get::<_, Option<String>>(i).ok();
    let filled = |i: usize| text(i).map(|v| v.filter(|s| !s.is_empty()));
    let (home, away) = (filled(2)?.unwrap_or_else(|| "Team A".into()), filled(3)?.unwrap_or_else(|| "Team B".into()));
    let mut m = Map::new();
    let mut put = |k: &str, v: Value| m.insert(k.into(), v);
    put("id", r.try_get::<_, i32>(0).ok()?.into());
    put("sport", text(4)?.into());
    put("league", filled(5)?.into());
    put("name", filled(1)?.into());
    put("teams", json!([home, away]));
    put("homeTeam", home.into());
    put("awayTeam", away.into());
    put("homeScore", text(7)?.into());
    put("awayScore", text(8)?.into());
    put("overs", filled(9)?.into());
    put("status", filled(6)?.unwrap_or_else(|| "upcoming".into()).into());
    put("date", text(12)?.into());
    put("logoA", filled(10)?.into());
    put("logoB", filled(11)?.into());
    put("data_stale", r.try_get::<_, bool>(14).ok()?.into());
    put("synced_at", text(13)?.into());
    Some(Value::Object(m))
}

/// services/announcements.js getActiveForUser(user, 'scrolling')
async fn ticker(user: Option<&User>, english: bool, db: &Client) -> Option<Bytes> {
    let role = user.map(|u| if u.role.is_empty() { "user" } else { &u.role });
    let rows = db
        .query(
            "SELECT id, message_bn::text, message_en::text FROM announcements
              WHERE type = 'scrolling' AND active = true AND starts_at <= NOW() AND (expires_at IS NULL OR expires_at > NOW())
                AND (target_type = 'all' OR (target_type = 'role' AND target_role = $1::text) OR (target_type = 'user' AND target_user_id = $2::int))
              ORDER BY created_at DESC",
            &[&role, &user.map(|u| u.id)],
        )
        .await
        .ok()?;
    let notices = rows
        .iter()
        .map(|r| {
            let (bn, en): (Option<String>, Option<String>) = (r.try_get(1).ok()?, r.try_get(2).ok()?);
            let message = en.filter(|e| english && !e.is_empty()).or(bn);
            Some(json!({ "id": r.try_get::<_, i32>(0).ok()?, "message": message }))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(json!({ "notices": notices }).to_string().into())
}

/// services/notify.js getBadgeCounts
async fn badges(user: i32, db: &Client) -> Option<Bytes> {
    let r = db
        .query_one(
            "SELECT COUNT(*) FILTER (WHERE category = 'reward'), COUNT(*) FILTER (WHERE category = 'mission'), COUNT(*),
                    (SELECT COUNT(*) FROM chat_messages WHERE receiver_id = $1 AND is_admin = true AND is_read = false)
               FROM notifications WHERE user_id = $1 AND is_read = false",
            &[&user],
        )
        .await
        .ok()?;
    let n = |i: usize| r.try_get::<_, i64>(i).ok();
    let (reward, mission, inbox, message) = (n(0)?, n(1)?, n(2)?, n(3)?);
    Some(json!({ "reward": reward, "mission": mission, "message": message, "inbox": inbox, "total": reward + mission + message }).to_string().into())
}
