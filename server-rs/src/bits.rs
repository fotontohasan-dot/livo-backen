//! ছোট রুট: robots.txt, sitemap.xml, service-worker.js, ভাষা বদল, অ্যাপ নামানো ও তার বোনাস, ঘোষণা সরানো (app.js, routes/siteApp.js),
//! আর API key দিয়ে খোলা তথ্য /api/v1 (routes/api.js)। None = Node।
use hyper::header::{self, HeaderMap};
use hyper::http::request::Parts;
use hyper::{Method, Request, Response, StatusCode};
use livo_core::js;
use serde_json::{json, Value};
use std::net::IpAddr;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use crate::accounts::{hex, Tally};
use crate::admin::stamps;
use crate::assets::accepted;
use crate::db::Noted;
use crate::limits::{Counter, Limit, Who, API, GUEST, USER};
use crate::pg::{first, rows};
use crate::reads::{account, broken, small_and_plain, standing, Reads, Reply};
use crate::session::{cookie, is_english};
use crate::Body;

const MONTH_MS: u64 = 30 * 86_400_000;
const PER_IP: Limit = Limit { max: 300, window: Duration::from_secs(900) };
const PER_KEY: Limit = Limit { max: 100, window: Duration::from_secs(900) };
const INSTALLS: Limit = Limit { max: 10, window: Duration::from_secs(60) };
const DEVICE: &str = "bet420_app";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bit {
    Dismiss(i32),
    Installed,
}
pub fn find(path: &str) -> Option<Bit> {
    if path == "/app/installed" {
        return Some(Bit::Installed);
    }
    let id = path.strip_prefix("/announcements/")?.strip_suffix("/dismiss")?;
    id.parse::<i32>().ok().filter(|n| *n > 0 && n.to_string() == id).map(Bit::Dismiss)
}

static IPS: LazyLock<Counter> = LazyLock::new(Counter::default);
static KEYS: LazyLock<Counter> = LazyLock::new(Counter::default);
/// অ্যাপের ফাইল প্রতিবার ডাটাবেস থেকে আনা হয় না
static APK: Mutex<Option<(i32, bytes::Bytes, Instant)>> = Mutex::new(None);

const PAGES: [(&str, &str, &str); 12] = [
    ("/", "daily", "1.0"), ("/promotions", "daily", "0.8"), ("/login", "monthly", "0.5"), ("/register", "monthly", "0.7"), ("/help-center", "weekly", "0.5"), ("/terms", "yearly", "0.3"),
    ("/privacy", "yearly", "0.3"), ("/sports", "daily", "0.9"), ("/matches", "daily", "0.9"), ("/news", "daily", "0.6"), ("/tournaments", "weekly", "0.6"), ("/rules", "yearly", "0.3"),
];
fn sitemap(base: &str) -> String {
    let list: Vec<String> = PAGES.iter().map(|(p, often, weight)| format!("  <url>\n    <loc>{base}{p}</loc>\n    <changefreq>{often}</changefreq>\n    <priority>{weight}</priority>\n  </url>")).collect();
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{}\n</urlset>\n", list.join("\n"))
}
fn robots(base: &str) -> String {
    let lines = |word: &str, list: &[&str]| list.iter().map(|p| format!("{word}: {p}\n")).collect::<String>();
    format!(
        "User-agent: *\n{}\n# ব্যক্তিগত/অ্যাডমিন/API রুট ইনডেক্স করা থেকে বিরত রাখা হলো\n{}\nSitemap: {base}/sitemap.xml\n",
        lines("Allow", &["/", "/promotions", "/login", "/register", "/terms", "/privacy", "/help-center"]),
        lines("Disallow", &["/admin", "/profile", "/api/", "/coins", "/notifications", "/payment", "/leaderboard"])
    )
}
fn apple(h: &HeaderMap) -> bool {
    let ua = h.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("").to_lowercase();
    ["iphone", "ipad", "ipod"].iter().any(|w| ua.contains(w))
}
/// parseInt(মান) || অন্যটা
fn whole(v: Option<&String>, or: i64) -> i64 {
    let v = v.map_or("", |v| js::trim(v));
    let (sign, digits) = v.strip_prefix('-').map_or((1, v.strip_prefix('+').unwrap_or(v)), |d| (-1, d));
    let n: String = digits.chars().take_while(char::is_ascii_digit).take(12).collect();
    n.parse::<i64>().ok().map(|n| n * sign).filter(|n| *n != 0).unwrap_or(or)
}

impl Reads {
    async fn apk(&self, db: &tokio_postgres::Client) -> Option<Option<(i32, bytes::Bytes)>> {
        if let Some((v, b, at)) = APK.lock().ok()?.as_ref() {
            if at.elapsed() < Duration::from_secs(60) {
                return Some(Some((*v, b.clone())));
            }
        }
        let Some(r) = db.query_opt("SELECT version FROM site_app_release WHERE id = 1", &[]).await.noted()? else { return Some(None) };
        let version: i32 = r.try_get(0).noted()?;
        let kept = APK.lock().ok()?.as_ref().filter(|(v, ..)| *v == version).map(|(_, b, _)| b.clone());
        let file = match kept {
            Some(b) => b,
            None => bytes::Bytes::from(db.query_one("SELECT apk FROM site_app_release WHERE id = 1", &[]).await.noted()?.try_get::<_, Vec<u8>>(0).noted()?),
        };
        *APK.lock().ok()? = Some((version, file.clone(), Instant::now()));
        Some(Some((version, file)))
    }

    pub async fn bit<B>(&self, req: &Request<B>, ip: IpAddr) -> Option<Response<Body>> {
        (*req.method() == Method::GET && self.pages_on).then_some(())?;
        let path = req.uri().path();
        if path.starts_with("/api/v1/") {
            return self.open_api(req, ip).await;
        }
        let lang = path.strip_prefix("/lang/").filter(|l| !l.is_empty() && l.bytes().all(|b| b.is_ascii_alphanumeric()));
        (lang.is_some() || matches!(path, "/robots.txt" | "/sitemap.xml" | "/service-worker.js" | "/bonus" | "/app/download" | "/app/bet420.apk")).then_some(())?;
        let h = req.headers();
        (small_and_plain(req) || path == "/app/bet420.apk" || path == "/service-worker.js").then_some(())?;
        (!["x-request-id", "x-api-key", "expect", "range", "origin"].iter().any(|n| h.contains_key(*n))).then_some(())?;
        let encoding = accepted(h)?;
        let host = h.get(header::HOST)?.to_str().ok()?;
        let proto = h.get("x-forwarded-proto").and_then(|v| v.to_str().ok()).and_then(|v| v.split(',').next()).map_or("http", str::trim);
        let accept = h.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or("");
        let db = self.db.get().await?;
        let session = self.sessions.load(h, &db).await?;
        let user = session.as_ref().and_then(|s| s.user.as_ref());
        // robots, sitemap, service worker ও ভাষা বন্ধ সাইটেও চলে
        let always = lang.is_some() || matches!(path, "/robots.txt" | "/sitemap.xml" | "/service-worker.js");
        if !always {
            (!self.switches(&db).await?.maintenance).then_some(())?;
            if let Some(u) = user {
                standing(u, &db).await?;
            }
            // এজেন্টের ইউজারের জন্য /bonus বন্ধ
            if path == "/bonus" {
                if let Some(u) = user {
                    account(u, &db).await?;
                }
            }
        }
        let limit = if user.is_some() { &USER } else { &GUEST };
        let quota = (limit, self.general.hit(user.map_or_else(|| Who::ip(ip), |u| Who::User(u.id)), limit)?);
        let text = |kind, body: String, cache| Reply { content_type: kind, cache, conditional: true, ..Reply::json(body.into()) };
        let private = Some("no-store, private");
        let mut encoding = encoding;
        let file = path == "/app/bet420.apk";
        let reply = match path {
            "/robots.txt" => text("text/plain; charset=utf-8", robots(&self.base_url(proto, host)?), None),
            "/sitemap.xml" => text("application/xml; charset=utf-8", sitemap(&self.base_url(proto, host)?), None),
            "/service-worker.js" => {
                let built = self.production || std::env::var("SERVE_BUILT_JS").as_deref() == Ok("true");
                let file = self.texts.root().join(if built { "build/assets/service-worker.js" } else { "assets/service-worker.js" });
                let source = tokio::fs::read_to_string(file).await.ok()?;
                // worker নিজের স্ক্রিপ্টের নীতি মানে: পাতার নীতি না দিলে তার সব অনুরোধ আটকায়, আর সাইটের পাতা খোলে না
                use base64::{prelude::BASE64_STANDARD, Engine};
                let mut raw = [0u8; 16];
                getrandom::fill(&mut raw).ok()?;
                let csp = crate::pages::policies(&BASE64_STANDARD.encode(raw), &self.images.get(&db).await?, host, self.production);
                Reply { csp: Some(csp), ..text("application/javascript; charset=utf-8", source.replace("__ASSET_VERSION__", &self.asset_version), Some("no-cache, no-store, must-revalidate")) }
            }
            "/bonus" => Reply { cache: private, ..Reply::found("/profile/rewards".into(), accept) },
            "/app/download" => {
                let ready = if apple(h) { None } else { self.apk(&db).await? };
                Reply { cache: private, ..Reply::found(ready.map_or("/app/update".into(), |(v, _)| format!("/app/bet420.apk?v={v}")), accept) }
            }
            "/app/bet420.apk" => match self.apk(&db).await? {
                None => Reply { cache: private, ..Reply::found("/app/update".into(), accept) },
                Some((_, file)) => {
                    encoding = None;
                    Reply { content_type: "application/vnd.android.package-archive", cache: Some("public, max-age=300"), download: Some("attachment; filename=\"Bet420.apk\"".into()), conditional: true, ..Reply::json(file) }
                }
            },
            _ => {
                let chosen = if lang == Some("en") { "en" } else { "bn" };
                let from = h.get(header::REFERER).map_or(Some(""), |v| v.to_str().ok())?;
                // অন্য সাইট থেকে এলে নিজের প্রথম পাতায়
                let ours = from.split_once("://").and_then(|(_, r)| r.strip_prefix(host)).is_some_and(|r| r.starts_with('/'));
                let back = if ours { crate::settle::back(from, host)? } else { "/".into() };
                let mut reply = Reply::found(back, accept);
                match &session {
                    Some(s) if s.user.is_some() || s.lang().is_some() => {
                        self.sessions.speak(s, chosen, &db).await?;
                        if let Some(u) = user {
                            db.execute("UPDATE users SET preferred_language = $1 WHERE id = $2", &[&chosen, &u.id]).await.noted();
                        }
                    }
                    // অতিথির পছন্দ কুকিতে, এর জন্য সেশন লাগে না
                    _ => reply.cookies.push(self.sessions.keep("lang", chosen, MONTH_MS)),
                }
                reply
            }
        };
        if let Some(s) = &session {
            self.sessions.touch(s, &db).await;
        }
        let mut r = self.reply(h, reply, encoding, session.as_ref(), quota)?;
        if file && r.status() == StatusCode::OK {
            // আগেই চাপা ফাইল, আবার চাপা হয় না
            r.headers_mut().insert(header::VARY, header::HeaderValue::from_static("Origin"));
        }
        Some(r)
    }

    /// API key ছাড়া শুধু /status; প্রতিটা অনুরোধ api_usage_logs-এ ওঠে
    async fn open_api<B>(&self, req: &Request<B>, ip: IpAddr) -> Option<Response<Body>> {
        let start = Instant::now();
        let path = req.uri().path();
        let scope = match path {
            "/api/v1/status" => "",
            "/api/v1/matches" => "read:matches",
            "/api/v1/leaderboard" => "read:leaderboard",
            "/api/v1/tournaments" => "read:tournaments",
            _ => return None,
        };
        let h = req.headers();
        (!["x-request-id", "expect", "range", "origin", "content-length", "transfer-encoding"].iter().any(|n| h.contains_key(*n)) && self.accounts.shared_tally()).then_some(())?;
        // পার্টনারের সার্ভার কুকি পাঠায় না; ব্রাউজার থেকে এলে Node
        (!h.contains_key(header::COOKIE)).then_some(())?;
        let query = crate::admin::query(req.uri().query())?;
        let encoding = accepted(h)?;
        let db = self.db.get().await?;
        (!self.switches(&db).await?.maintenance).then_some(())?;
        self.general.hit(Who::ip(ip), &GUEST)?;
        self.api.hit(Who::ip(ip), &API)?;
        let say = self.texts.get(is_english(None, h))?;
        let busy = |message: String| (StatusCode::TOO_MANY_REQUESTS, json!({ "error": "rate_limited", "message": message }));
        // এই দুই সীমা প্রতি সার্ভারের মেমরিতে (services/rateLimitStore.js HIGH_VOLUME), তাই শেষ হলে উত্তরও এখান থেকেই
        let mut quota = match IPS.count(Who::ip(ip), &PER_IP)? {
            Ok(q) => (&PER_IP, q),
            Err(reset) => {
                let (status, body) = busy(say.get("api_rate_limited"));
                return self.reply(h, Reply { status, cache: Some("no-store, private"), ..Reply::json(body.to_string().into()) }, encoding, None, (&PER_IP, (0, reset)));
            }
        };
        let no = |status: StatusCode, error: &str, message: String| (status, json!({ "error": error, "message": message }));
        let mut key_id = None;
        let work = async {
            if scope.is_empty() {
                return Some((StatusCode::OK, json!({ "status": "ok", "version": "v1", "time": { "$d": crate::session::now_ms() as i64 } })));
            }
            let given = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
            let raw = Some(given("x-api-key")?).filter(|v| !v.is_empty()).unwrap_or(given("authorization")?);
            let raw = raw.strip_prefix("Bearer ").unwrap_or(raw);
            if raw.is_empty() {
                return Some(no(StatusCode::UNAUTHORIZED, "unauthorized", say.get("api_key_header_required")));
            }
            let key = first(&**db, "SELECT id, enabled, expires_at < NOW() AS late, scopes FROM api_keys WHERE key_hash = $1", &[&hex(raw)]).await?;
            if key.is_null() {
                return Some(no(StatusCode::UNAUTHORIZED, "unauthorized", say.get("api_key_invalid")));
            }
            let banned = |message: String| Some(no(StatusCode::FORBIDDEN, "forbidden", message));
            if key["enabled"] != true {
                return banned(say.get("api_key_revoked"));
            }
            if key["late"] == true {
                return banned(say.get("api_key_expired"));
            }
            if !key["scopes"].is_null() && key["scopes"].as_array().is_none() {
                return None;
            }
            if !key["scopes"].as_array().is_some_and(|l| l.iter().any(|s| s == scope)) {
                return banned(say.with("api_key_missing_scope", scope));
            }
            let id = i32::try_from(key["id"].as_i64()?).ok()?;
            key_id = Some(id);
            db.execute("UPDATE api_keys SET last_used = NOW() WHERE id = $1", &[&id]).await.noted();
            quota = match KEYS.count(Who::User(id), &PER_KEY)? {
                Ok(q) => (&PER_KEY, q),
                Err(reset) => {
                    quota = (&PER_KEY, (0, reset));
                    return Some(busy(say.get("api_key_rate_limit_exceeded")));
                }
            };
            // middleware/queryNormalize.js: অবৈধ পাতার সংখ্যা বাদ পড়ে, তখন ডিফল্ট
            let number = |k: &str| query.get(k).filter(|v| (1..=6).contains(&js::trim(v).len()) && js::trim(v).bytes().all(|b| b.is_ascii_digit()));
            let (limit, offset) = (whole(number("limit"), 20), whole(number("offset"), 0));
            let bad = |key: &str| Some(no(StatusCode::BAD_REQUEST, "invalid_request", say.get(key)));
            if !(1..=100).contains(&limit) {
                return bad("api_limit_range");
            }
            if offset < 0 {
                return bad("api_offset_negative");
            }
            let data = match scope {
                "read:matches" => {
                    let status = query.get("status").map(String::as_str).filter(|s| matches!(*s, "upcoming" | "live" | "completed"));
                    let list = rows(&**db, "SELECT id, title, team_a, team_b, sport, status, start_time, score_a, score_b, provider, synced_at FROM matches WHERE ($1::text IS NULL OR status::text = $1) ORDER BY start_time DESC LIMIT $2 OFFSET $3", &[&status, &limit, &offset]).await?;
                    let now = crate::session::now_ms();
                    list.into_iter()
                        .map(|mut r| {
                            let fed = r["provider"].as_str().is_some_and(|p| !p.is_empty());
                            let at = r["synced_at"].clone();
                            let row = r.as_object_mut()?;
                            row.shift_remove("provider");
                            row.shift_remove("synced_at");
                            row.insert("data_stale".into(), (fed && at["$d"].as_i64().is_none_or(|t| now - t as f64 > self.max_age_ms)).into());
                            row.insert("synced_at".into(), at);
                            Some(r)
                        })
                        .collect::<Option<Vec<_>>>()?
                }
                "read:leaderboard" => {
                    let mut list = crate::db::within(&**db, "public", rows(
                        &**db,
                        "SELECT id, username, avatar, total_points, (SELECT COUNT(*) FROM bets WHERE user_id=users.id AND status='won') as wins, (SELECT COUNT(*) FROM bets WHERE user_id=users.id) as total_bets
                           FROM users WHERE role='user' AND is_banned=false ORDER BY total_points DESC LIMIT $1 OFFSET $2",
                        &[&limit, &offset],
                    ))
                    .await?;
                    for r in &mut list {
                        r["username"] = crate::pages::public_name(r["username"].as_str().unwrap_or(""))?.into();
                    }
                    list
                }
                _ => rows(&**db, "SELECT id, name, sport, status, start_date, end_date FROM tournaments ORDER BY start_date DESC LIMIT $1 OFFSET $2", &[&limit, &offset]).await?,
            };
            Some((StatusCode::OK, json!({ "data": data, "pagination": { "limit": limit, "offset": offset, "count": data.len() } })))
        };
        let (status, mut body) = work.await?;
        stamps(&mut body);
        let r = self.reply(h, Reply { status, cache: Some("no-store, private"), conditional: status == StatusCode::OK, ..Reply::json(body.to_string().into()) }, encoding, None, quota)?;
        let agent = crate::reads::agent_of(h);
        let agent = Some(agent).filter(|a| !a.is_empty());
        db.execute(
            "INSERT INTO api_usage_logs (api_key_id, user_id, ip, endpoint, method, status_code, response_time_ms, user_agent) VALUES ($1, NULL, $2, $3, 'GET', $4, $5, $6)",
            &[&key_id, &ip.to_string(), &path, &i32::from(r.status().as_u16()), &(start.elapsed().as_millis() as i32), &agent],
        )
        .await
        .noted();
        Some(r)
    }

    pub async fn small(&self, bit: Bit, req: &Parts, body: &[u8], ip: IpAddr) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let origin = self.same_origin(h)?;
        let mut db = self.db.get().await?;
        let session = self.sessions.load(h, &db).await?;
        let user = session.as_ref().and_then(|s| s.user.as_ref());
        let limit = if user.is_some() { &USER } else { &GUEST };
        let encoding = accepted(h)?;
        if let Bit::Dismiss(id) = bit {
            // app.js-এ CSRF যাচাইয়ের আগে বসে; নিজের পর্দা থেকে সরানো ছাড়া আর কিছু হয় না
            let quota = (limit, self.general.hit(user.map_or_else(|| Who::ip(ip), |u| Who::User(u.id)), limit)?);
            let ok = match user {
                Some(u) => db.execute("INSERT INTO announcement_dismissals (announcement_id, user_id) VALUES ($1, $2) ON CONFLICT (announcement_id, user_id) DO NOTHING", &[&id, &u.id]).await.is_ok(),
                None => true,
            };
            if let Some(s) = &session {
                self.sessions.touch(s, &db).await;
            }
            return self.reply(h, Reply { origin, ..Reply::json(json!({ "ok": ok }).to_string().into()) }, encoding, session.as_ref(), quota);
        }

        let (session, user) = (session.as_ref()?, user?);
        let given: Value = match text("content-type")?.split(';').next()?.trim() {
            "application/json" => serde_json::from_slice(body).ok()?,
            "" if body.is_empty() => json!({}),
            _ => return None,
        };
        let token = given["_csrf"].as_str().filter(|t| !t.is_empty()).unwrap_or(text("x-csrf-token")?);
        (given.is_object() && self.sessions.csrf_ok(session, token) && !self.switches(&db).await?.maintenance && user.role != "admin").then_some(())?;
        let agent = standing(user, &db).await?.agent;
        self.general.hit(Who::User(user.id), &USER)?;
        let tally = Tally::within(&db, vec![format!("rl:app-installed:u:{}", user.id)], 60).await?;
        let (hits, reset) = tally.hits[0];
        if hits > INSTALLS.max as i32 {
            tally.undo(&db).await;
            return None;
        }
        let quota = (&INSTALLS, (INSTALLS.max - hits as u32, reset));
        let ua = text("user-agent")?;
        let in_app = ua.split(" Bet420App/").skip(1).any(|r| r.starts_with(|c: char| c.is_ascii_digit()));
        let platform = if in_app { Some("android") } else { (apple(h) && given["standalone"] == true).then_some("ios") };
        let Some(platform) = platform.filter(|_| !agent) else {
            self.sessions.touch(session, &db).await;
            return self.reply(h, Reply { origin, ..Reply::json(json!({ "success": false }).to_string().into()) }, encoding, Some(session), quota);
        };
        let used = cookie(h, DEVICE).is_some_and(|v| v.starts_with('1'));
        let device = ua.split(" Dev/").nth(1).map(|r| r.chars().take_while(|c| c.is_ascii_digit() || ('a'..='f').contains(c)).take(65).collect::<String>()).filter(|d| (16..=64).contains(&d.len()));
        let work = async {
            let tx = db.transaction().await.noted()?;
            let mut claimed = false;
            if let Some(d) = &device {
                tx.execute("SELECT pg_advisory_xact_lock(hashtext('app_install_dev:' || $1))", &[d]).await.noted()?;
                claimed = tx.query_opt("SELECT 1 FROM app_installs WHERE device_hash = $1 AND bonus > 0 LIMIT 1", &[d]).await.noted()?.is_some();
            }
            let bonus = if used || claimed { 0.0 } else { crate::rewards::rule("/appBonus")? };
            let bonus_text = js::num_str(bonus);
            let new = tx.execute("INSERT INTO app_installs (user_id, platform, bonus, device_hash) VALUES ($1, $2, $3::text::numeric, $4) ON CONFLICT (user_id) DO NOTHING", &[&user.id, &platform, &bonus_text, &device]).await.noted()?;
            if new == 0 {
                tx.rollback().await.noted()?;
                return Some((0.0, None, true));
            }
            let mut balance = None;
            if bonus > 0.0 {
                balance = Some(tx.query_one("UPDATE users SET coins = coins + $1::text::numeric WHERE id = $2 RETURNING coins::text", &[&bonus_text, &user.id]).await.noted()?.try_get::<_, String>(0).noted()?);
                crate::claims::bonus_turnover(&tx, user.id, "app_install", bonus, None).await?;
                tx.execute("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::text::numeric, 'app_install', 'অ্যাপ নামানোর বোনাস')", &[&user.id, &bonus_text]).await.noted()?;
            }
            Some((bonus, balance, tx.commit().await.noted().is_some()))
        };
        let Some((bonus, balance, sure)) = work.await else {
            tally.undo(&db).await;
            return None;
        };
        if !sure {
            return Some(broken());
        }
        let mut out = json!({ "success": true, "bonus": js::num(bonus) });
        let mut cookies = Vec::new();
        if let Some(b) = &balance {
            out["newBalance"] = js::num(b.parse().unwrap_or(f64::NAN));
            self.sessions.worth(session, &out["newBalance"], &db).await;
            cookies.push(self.sessions.keep(DEVICE, "1", 5 * 365 * 86_400_000));
        } else {
            self.sessions.touch(session, &db).await;
        }
        Some(self.reply(h, Reply { origin, cookies, ..Reply::json(out.to_string().into()) }, encoding, Some(session), quota).unwrap_or_else(broken))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        let w = |s: &str| whole(Some(&s.to_string()), 20);
        assert_eq!((w("10x"), w("abc"), w("0"), w("-3"), w(" 7"), w("+5"), whole(None, 0)), (10, 20, 20, -3, 7, 5, 0));
        assert_eq!((find("/announcements/7/dismiss"), find("/announcements/07/dismiss"), find("/app/installed")), (Some(Bit::Dismiss(7)), None, Some(Bit::Installed)));
    }
}
