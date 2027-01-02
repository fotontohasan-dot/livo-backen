//! অ্যাডমিন পাতার যে তথ্য সার্ভার ও তার চারপাশের অবস্থা: স্বাস্থ্য, কিউ, শিডিউলার, গেম প্রোভাইডার, ইন্টিগ্রেশন, নিরাপত্তার সেটিং,
//! আটকে থাকা রাউন্ড আর পেমেন্ট ফোন (services/{adminStatus,healthCheck,integrationStatus,securityStatus,stuckCasinoRounds}.js,
//! services/smsDeposit/{admin,health,match}.js)। শুধু পড়ে। কোনো গোপন মান এখান থেকে বেরোয় না: শুধু আছে কি নেই।
use livo_core::js;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio_postgres::Client;

use crate::admin::js_date;
use crate::catalog::ALL;
use crate::db::{Db, Noted};
use crate::houses::problems;
use crate::pages::Asked;
use crate::pg::{first, rows};
use crate::play::Vendor;
use crate::purse::House;
use crate::session::now_ms;
use crate::settings::{opened, unseal, Settings};

const COMPANIES: [&str; 4] = ["bkash", "nagad", "rocket", "upay"];
/// কাজের পুল; সার্ভার চালু হওয়ার সময় বসে
pub static POOL: OnceLock<Arc<Db>> = OnceLock::new();
static CRON: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../sql/cron_jobs.json")).unwrap_or_default());
static FIELDS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../sql/provider_fields.json")).unwrap_or_default());

/// package.json-এর version
pub static VERSION: LazyLock<String> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../package.json")).ok().and_then(|v| v["version"].as_str().map(String::from)).unwrap_or_default());

fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn int(v: &Value) -> i64 {
    v.as_i64().unwrap_or(0)
}
fn at(v: &Value) -> Option<f64> {
    v["$d"].as_f64()
}
fn env(k: &str) -> String {
    std::env::var(k).unwrap_or_default().trim().to_string()
}
fn set(k: &str, least: usize) -> bool {
    js::len16(&env(k)) >= least
}

/// অ্যাডমিন পাতা যা যা চায়; None = ডাটাবেসের সমস্যা
pub async fn report(a: &Asked<'_>, wanted: &Value) -> Option<Value> {
    let pool = POOL.get()?;
    let mut out = Map::new();
    for w in wanted.as_array()? {
        let (name, with) = (w[0].as_str()?, &w[1]);
        let v = match name {
            "system" => system(pool).await,
            "providerStates" => states(pool).await?,
            "redis" => redis(),
            "cache" => {
                let mut v = redis();
                v.as_object_mut()?.extend(json!({ "totalKeys": 0, "categories": [], "hits": 0, "misses": 0, "sets": 0, "hitRatePercent": null, "memoryUsed": null }).as_object()?.clone());
                v
            }
            "queues" => queues(),
            // আলাদা কিউ-সার্ভার (BullMQ) নেই; কাজগুলো ডাটাবেসের job_queue-এ
            "jobs" => json!([]),
            "worker" => {
                let mut v = crate::queue::state(pool).await;
                v.as_object_mut()?.remove("counts");
                v
            }
            "checks" => checks(pool).await,
            "integrations" => integrations(a.db).await?,
            "telegram" => crate::houses::status(pool).await?,
            "telegramNames" => json!({ "categoryLabels": crate::houses::KINDS.iter().map(|k| (k.0.to_string(), k.1.into())).collect::<Map<_, _>>(), "categories": crate::houses::KINDS.iter().map(|k| k.0).collect::<Vec<_>>() }),
            "sentry" => sentry(),
            "security" => security(a, text(with, "ip"), text(with, "forwarded")).await?,
            "cron" => cron(a.db).await?,
            "providerSetup" => setup(a).await?,
            "providers" => providers(pool).await?,
            "stuck" => stuck(a.db).await?,
            "smsPage" => phones(a.db, pool).await?,
            "smsHealth" => health(a).await?,
            "sms" => explain(a.db, a.tz, with["requests"].as_array()?).await?,
            _ => return None,
        };
        out.insert(name.into(), v);
    }
    Some(out.into())
}

// ==================== সার্ভার ====================
/// এই সার্ভার Redis ছাড়াই চলে
fn redis() -> Value {
    let why = if env("REDIS_ENABLED").eq_ignore_ascii_case("false") { ".env-এ REDIS_ENABLED=false সেট করা আছে" } else { "এই সার্ভার Redis ব্যবহার করে না; ক্যাশ ও কিউ নিজের মেমরি আর ডাটাবেসে" };
    let host = if !env("CACHE_REDIS_URL").is_empty() { "(CACHE_REDIS_URL)".into() } else if !env("REDIS_URL").is_empty() { "(REDIS_URL)".into() } else { format!("{}:{}", Some(env("REDIS_HOST")).filter(|h| !h.is_empty()).unwrap_or_else(|| "127.0.0.1".into()), Some(env("REDIS_PORT")).filter(|h| !h.is_empty()).unwrap_or_else(|| "6379".into())) };
    json!({ "enabled": false, "connected": false, "host": host, "lastError": null, "lastErrorAt": null, "disabledReason": why, "reconnects": 0, "downSince": null, "fallthroughActive": 0, "fallthroughQueued": 0, "fallthroughShed": 0 })
}
fn queues() -> Value {
    let one = |name: &str| json!({ "name": name, "enabled": false, "counts": { "waiting": 0, "active": 0, "completed": 0, "failed": 0, "delayed": 0 } });
    let list = ["email", "notification", "activity-log", "api-log", "fraud-scan"].map(one);
    json!({ "redisConnected": false, "queues": list })
}
async fn asked(pool: &Arc<Db>, sql: &str) -> Option<Value> {
    first(&**pool.get().await?, sql, &[]).await
}
/// ৩০ সেকেন্ড মনে থাকে: প্রতিটা পাতায় সব আবার দেখা হয় না
async fn system(pool: &Arc<Db>) -> Value {
    static LAST: Mutex<Option<(Instant, Value)>> = Mutex::new(None);
    if let Some((_, v)) = LAST.lock().ok().and_then(|l| l.clone()).filter(|l| l.0.elapsed() < Duration::from_secs(30)) {
        return v;
    }
    let used = crate::vigil::memory();
    let mut parts = vec![json!({ "key": "server", "level": if used > 90.0 { "down" } else if used > 75.0 { "warn" } else { "ok" }, "value": format!("{used}%") })];
    let start = Instant::now();
    let up = asked(pool, "SELECT 1 AS x").await.is_some();
    let ms = start.elapsed().as_millis();
    parts.push(if up { json!({ "key": "database", "level": if ms > 1500 { "warn" } else { "ok" }, "value": format!("{ms}ms") }) } else { json!({ "key": "database", "level": "down", "value": null }) });
    parts.push(json!({ "key": "redis", "level": "ok", "value": "off" }));
    parts.push(json!({ "key": "queue", "level": "warn", "value": null }));
    parts.push(match asked(pool, "SELECT MAX(created_at) FILTER (WHERE status = 'completed') AS good, MAX(created_at) FILTER (WHERE status = 'failed') AS bad FROM backup_history").await {
        Some(b) => {
            let (good, bad) = (at(&b["good"]), at(&b["bad"]));
            let level = if good.is_none_or(|g| now_ms() - g > 48.0 * 3.6e6) { "down" } else if bad > good { "warn" } else { "ok" };
            json!({ "key": "backup", "level": level, "at": good.map(|g| js_date(g as i64)) })
        }
        None => json!({ "key": "backup", "level": "unknown", "at": null }),
    });
    let off = asked(pool, "SELECT COUNT(*)::int AS n FROM integration_suspend WHERE suspended = true").await.map_or(0, |r| int(&r["n"]));
    parts.push(json!({ "key": "providers", "level": if off > 0 { "warn" } else { "ok" }, "value": (off > 0).then(|| off.to_string()) }));
    let has = |l: &str| parts.iter().any(|p| p["level"] == l);
    let v = json!({ "level": if has("down") { "down" } else if has("warn") { "warn" } else { "ok" }, "components": parts, "checkedAt": js_date(now_ms() as i64) });
    if let Ok(mut l) = LAST.lock() {
        *l = Some((Instant::now(), v.clone()));
    }
    v
}
fn span(s: u64) -> String {
    let (d, h, m) = (s / 86_400, s % 86_400 / 3600, s % 3600 / 60);
    format!("{}{}{m}m", if d > 0 { format!("{d}d ") } else { String::new() }, if h > 0 { format!("{h}h ") } else { String::new() })
}
/// services/healthCheck.js runAllChecks
async fn checks(pool: &Arc<Db>) -> Value {
    let postgres = async {
        let t = Instant::now();
        match tokio::time::timeout(Duration::from_secs(3), asked(pool, "SELECT reltuples::bigint AS n FROM pg_class WHERE relname = 'users'")).await.ok().flatten() {
            Some(r) => json!({ "status": "healthy", "latencyMs": t.elapsed().as_millis() as u64, "userCount": r["n"].as_i64().or_else(|| r["n"].as_str()?.parse().ok()).map(|n| n.max(0)), "userCountApprox": true }),
            None => json!({ "status": "error", "latencyMs": t.elapsed().as_millis() as u64, "error": "সাড়া নেই" }),
        }
    };
    let queue = async {
        let t = Instant::now();
        let q = crate::queue::state(pool).await;
        json!({ "status": q["level"], "latencyMs": t.elapsed().as_millis() as u64, "running": q["running"], "issues": q["issues"], "totalPending": q["counts"]["pending"], "totalProcessing": q["counts"]["processing"], "totalFailed": q["counts"]["failed"], "totalDeadLetter": q["counts"]["deadLetter"] })
    };
    let email = async {
        let t = Instant::now();
        let got = tokio::time::timeout(Duration::from_secs(5), crate::mail::reach()).await.unwrap_or(Some(Err("timeout".into())));
        let ms = t.elapsed().as_millis() as u64;
        match got {
            None => json!({ "status": "warning", "latencyMs": ms, "note": "EMAIL_USER / EMAIL_PASS সেট নেই" }),
            Some(Ok(by)) => json!({ "status": "healthy", "latencyMs": ms, "provider": by }),
            Some(Err(e)) => json!({ "status": "warning", "latencyMs": ms, "error": crate::vendor::clean(&e) }),
        }
    };
    let (postgres, queue, email, disk) = tokio::join!(postgres, queue, email, disk());
    let all = json!({ "postgres": postgres, "redis": { "status": "warning", "latencyMs": 0, "note": redis()["disabledReason"] }, "queue": queue, "email": email, "memory": memory(), "disk": disk, "uptime": uptime() });
    let has = |s: &str| all.as_object().is_some_and(|a| a.values().any(|c| c["status"] == s));
    json!({ "overall": if has("error") { "error" } else if has("warning") { "warning" } else { "healthy" }, "timestamp": js_date(now_ms() as i64), "checks": all })
}
fn memory() -> Value {
    let file = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let mb = |k: &str| file.lines().find_map(|l| l.strip_prefix(k)?.split_whitespace().next()?.parse::<f64>().ok()).map_or(0.0, |kb| (kb / 1024.0).round());
    let (all, free) = (mb("MemTotal:"), mb("MemAvailable:"));
    let used = if all > 0.0 { ((all - free) / all * 100.0).round() } else { 0.0 };
    let own = std::fs::read_to_string("/proc/self/status").unwrap_or_default().lines().find_map(|l| l.strip_prefix("VmRSS:")?.split_whitespace().next()?.parse::<f64>().ok()).map_or(0.0, |kb| (kb / 1024.0).round());
    let n = js::num;
    json!({ "status": if used > 90.0 { "error" } else if used > 75.0 { "warning" } else { "healthy" }, "totalMB": n(all), "freeMB": n(free), "heapUsedMB": n(own), "heapTotalMB": n(own), "rssMB": n(own), "usagePct": n(used) })
}
async fn disk() -> Value {
    let out = tokio::time::timeout(Duration::from_secs(2), tokio::process::Command::new("df").args(["-k", "/"]).output()).await.ok().and_then(Result::ok).map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    let parts: Vec<f64> = out.lines().nth(1).unwrap_or("").split_whitespace().skip(1).take(4).filter_map(|p| p.trim_end_matches('%').parse().ok()).collect();
    let [total, used, free, percent] = parts[..] else { return json!({ "status": "warning", "error": "disk check unavailable" }) };
    let mb = |kb: f64| js::num((kb / 1024.0).round());
    json!({ "status": if percent > 90.0 { "error" } else if percent > 75.0 { "warning" } else { "healthy" }, "totalMB": mb(total), "usedMB": mb(used), "availMB": mb(free), "usagePct": js::num(percent) })
}
fn uptime() -> Value {
    let (own, all) = (crate::watch::STARTED.elapsed().as_secs(), std::fs::read_to_string("/proc/uptime").ok().and_then(|s| s.split('.').next()?.parse().ok()).unwrap_or(0));
    json!({ "status": "healthy", "appUptime": span(own), "appUptimeSec": own, "sysUptime": span(all), "sysUptimeSec": all, "nodeVersion": concat!("Rust ", env!("CARGO_PKG_VERSION")), "platform": std::env::consts::OS, "cpus": std::thread::available_parallelism().map_or(1, |n| n.get()), "pid": std::process::id() })
}
fn sentry() -> Value {
    let dsn = env("SENTRY_DSN");
    let on = !dsn.is_empty() && !env("SENTRY_ENABLED").eq_ignore_ascii_case("false");
    let or = |keys: &[&str], usual: &str| keys.iter().map(|k| env(k)).find(|v| !v.is_empty()).unwrap_or_else(|| usual.into());
    let rate = |k: &str, usual: f64| Some(js::number(&env(k))).filter(|n| !env(k).is_empty() && n.is_finite()).unwrap_or(usual);
    let hidden = dsn.split_once("//").and_then(|(a, b)| b.split_once('@').map(|(_, host)| format!("{a}//***@{host}"))).unwrap_or_else(|| dsn.clone());
    json!({ "enabled": on, "initialized": on, "environment": or(&["SENTRY_ENVIRONMENT", "NODE_ENV"], "development"), "release": or(&["SENTRY_RELEASE", "RENDER_GIT_COMMIT"], &VERSION), "dsnConfigured": !dsn.is_empty(),
        "tracesSampleRate": js::num(rate("SENTRY_TRACES_SAMPLE_RATE", 0.1)), "profilesSampleRate": js::num(rate("SENTRY_PROFILES_SAMPLE_RATE", 0.0)), "dsnMasked": (!dsn.is_empty()).then_some(hidden) })
}
async fn cron(db: &Client) -> Option<Value> {
    let known = |key: &Value| CRON.as_array().into_iter().flatten().find(|j| j["key"] == *key);
    let mut list = rows(db, "SELECT * FROM cron_jobs ORDER BY key ASC", &[]).await?;
    for r in &mut list {
        let def = known(&r["key"]);
        if text(r, "description").is_empty() {
            r["description"] = def.map_or_else(|| "".into(), |d| d["description"].clone());
        }
        r["isDead"] = def.is_none().into();
    }
    Some(list.into())
}
/// কাজের তালিকা টেবিলে; চালু-বন্ধ যেমন ছিল থাকে
pub async fn seed(pool: &Arc<Db>) -> Option<()> {
    let db = pool.get().await?;
    db.execute(
        "INSERT INTO cron_jobs (key, label, description, interval_ms, enabled, max_retries)
         SELECT j->>'key', j->>'label', j->>'description', (j->>'every')::bigint, (j->>'on')::boolean, (j->>'retries')::int FROM jsonb_array_elements($1::jsonb) j
         ON CONFLICT (key) DO UPDATE SET label = EXCLUDED.label, description = EXCLUDED.description
         WHERE cron_jobs.label IS DISTINCT FROM EXCLUDED.label OR cron_jobs.description IS DISTINCT FROM EXCLUDED.description",
        &[&*CRON],
    )
    .await
    .noted()
    .map(|_| ())
}

// ==================== গেম প্রোভাইডার ====================
async fn vendors(pool: &Arc<Db>) -> Option<Vec<(&'static str, Vendor)>> {
    let mut out = Vec::new();
    for id in ALL {
        out.push((id, crate::sync::vendor(pool, id).await.ok()?));
    }
    Some(out)
}
async fn states(pool: &Arc<Db>) -> Option<Value> {
    let off: Vec<Value> = rows(&**pool.get().await?, "SELECT name FROM integration_suspend WHERE suspended = true", &[]).await?.into_iter().map(|r| r["name"].clone()).collect();
    let one = |(id, v): (&'static str, Vendor)| {
        let (level, state) = if off.iter().any(|n| *n == id) { ("down", "suspended") } else if v.enabled(id) { ("ok", "live") } else { ("warn", "setup") };
        json!({ "name": id, "level": level, "state": state })
    };
    Some(vendors(pool).await?.into_iter().map(one).collect())
}
async fn providers(pool: &Arc<Db>) -> Option<Value> {
    let allow = crate::dbg::csv(&env("CASINO_PROVIDERS"));
    let one = |(id, v): (&'static str, Vendor)| {
        let mut why = Vec::new();
        if let (false, Vendor::House(House::Dbg(c))) = (v.enabled(id), &v) {
            why = problems(&v);
            if !c.lobby_on {
                why.push(format!("{}_LOBBY_ENABLED=false — delete it to show the game in the lobby", c.def.env));
            }
            if !allow.is_empty() && !allow.iter().any(|a| a == id) {
                why.push(format!("CASINO_PROVIDERS does not include {id}"));
            }
        }
        json!({ "name": id, "enabled": v.enabled(id), "problems": why })
    };
    Some(vendors(pool).await?.into_iter().map(one).collect())
}
/// চাবি বসানোর ফর্ম; গোপন মানের শুধু শেষ চার অক্ষর (services/providerSettings.js view)
async fn setup(a: &Asked<'_>) -> Option<Value> {
    let saved = rows(a.db, "SELECT env_key, value, is_secret, updated_at FROM provider_settings", &[]).await?;
    let site = Some(env("PUBLIC_APP_URL")).filter(|v| !v.is_empty()).or_else(|| Some(env("BASE_URL")).filter(|v| !v.is_empty())).or_else(|| a.base_url.clone()).unwrap_or_default();
    let site = Some(site.trim_end_matches('/')).filter(|s| !s.is_empty()).unwrap_or("https://bet420.net");
    let mask = |s: &str| {
        let c: Vec<char> = s.chars().collect();
        if c.is_empty() { String::new() } else if c.len() <= 6 { "••••".into() } else { format!("••••{}", c[c.len() - 4..].iter().collect::<String>()) }
    };
    let mut out = Vec::new();
    for ((id, v), p) in vendors(POOL.get()?).await?.iter().zip(FIELDS.as_array()?) {
        let field = |f: &Value| {
            let key = text(f, "key");
            let row = saved.iter().find(|r| r["env_key"] == key);
            let kept = row.and_then(|r| if r["is_secret"] == true { unseal(text(r, "value")) } else { r["value"].as_str().map(String::from) });
            let (locked, given, secret) = (row.is_some() && kept.is_none(), std::env::var(key).unwrap_or_default(), f["secret"] == true);
            let source = if kept.is_some() { "admin" } else if given.trim().is_empty() { "none" } else { "env" };
            let now = kept.clone().unwrap_or(given);
            let mut out = f.clone();
            out["source"] = source.into();
            out["keyStatus"] = if !secret { Value::Null } else if locked { "unreadable".into() } else if kept.is_some() { "ok".into() } else { Value::Null };
            out["value"] = if secret { "".into() } else { now.clone().into() };
            out["masked"] = if secret { mask(&now) } else { String::new() }.into();
            out["updatedAt"] = row.filter(|_| kept.is_some()).map_or(Value::Null, |r| r["updated_at"].clone());
            out
        };
        let (back, health) = match *id {
            "db-live" => (Some("db-live"), "/api/admin/db-live/health".to_string()),
            "scorpio" => (Some("plexaris"), "/api/admin/scorpio/health".into()),
            id => (None, format!("/api/admin/db-gaming/{id}/health")),
        };
        (p["id"] == *id).then_some(())?;
        out.push(json!({ "id": id, "adapter": p["adapter"], "label": p["label"], "note": p["note"], "problems": problems(v), "callbackUrl": back.map(|b| format!("{site}/wallet-callback/{b}")), "healthUrl": health, "fields": p["fields"].as_array()?.iter().map(field).collect::<Vec<_>>() }));
    }
    Some(out.into())
}
/// বাজি কাটা হয়েছে অথচ জেতা বা ফেরত কিছুই আসেনি এমন রাউন্ড; কিছু বদলায় না
pub async fn stuck(db: &Client) -> Option<Value> {
    const CTE: &str = "WITH stakes AS (
        SELECT pt.provider, pt.round_id, pt.user_id, SUM(pt.amount) AS stake, MAX(pt.created_at) AS last_bet_at, BOOL_OR(gs.mode = 'demo') AS is_demo
          FROM provider_transactions pt LEFT JOIN game_sessions gs ON gs.session_token = COALESCE(pt.raw_payload->>'session_token', pt.raw_payload->>'token')
         WHERE pt.type = 'bet' AND pt.status = 'completed' AND pt.round_id IS NOT NULL GROUP BY pt.provider, pt.round_id, pt.user_id
      ), stuck AS (
        SELECT b.* FROM stakes b WHERE COALESCE(b.is_demo, false) = false AND b.last_bet_at < NOW() - make_interval(secs => $1::float8 * 3600)
           AND NOT EXISTS (SELECT 1 FROM provider_transactions o WHERE o.provider = b.provider AND o.round_id = b.round_id AND o.type IN ('win', 'rollback')))";
    let hours = Some(js::number(&env("STUCK_ROUND_HOURS"))).filter(|n| *n > 0.0 && *n <= 8760.0).unwrap_or(6.0);
    let list = rows(db, &format!("{CTE} SELECT user_id AS \"userId\", provider, round_id AS \"roundId\", stake::float8 AS stake, EXTRACT(EPOCH FROM (NOW() - last_bet_at))::float8 AS s FROM stuck ORDER BY last_bet_at ASC LIMIT 200"), &[&hours]).await?;
    let all = first(db, &format!("{CTE} SELECT COUNT(*)::int AS n, COALESCE(SUM(stake), 0)::float8 AS total FROM stuck"), &[&hours]).await?;
    let odd = first(db, "SELECT COUNT(*)::int AS n FROM provider_transactions WHERE type = 'bet' AND status = 'completed' AND round_id IS NULL AND created_at < NOW() - make_interval(secs => $1::float8 * 3600)", &[&hours]).await?;
    let rounds: Vec<Value> = list
        .into_iter()
        .map(|mut r| {
            let (s, stake) = (r["s"].as_f64().unwrap_or(0.0).round(), r["stake"].as_f64().unwrap_or(0.0));
            r.as_object_mut().map(|m| m.remove("s"));
            (r["stuckSeconds"], r["stake"]) = (js::num(s), js::num(stake));
            r
        })
        .collect();
    Some(json!({ "hours": js::num(hours), "count": all["n"], "totalStake": js::num(all["total"].as_f64().unwrap_or(0.0)), "unmatchable": odd["n"], "rounds": rounds }))
}

// ==================== ইন্টিগ্রেশন ====================
struct Link {
    id: String,
    group: &'static str,
    label: String,
    /// সবগুলো লাগে
    all: Vec<String>,
    /// এর একটাও লাগে
    any: Vec<String>,
    /// all-এর বদলে any-র একটাই যথেষ্ট
    either: bool,
}
/// services/integrationRegistry.js listIntegrations
fn links() -> Vec<Link> {
    let words = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let link = |id: &str, group, label: &str, all: &[&str], any: &[&str], either| Link { id: id.into(), group, label: label.into(), all: words(all), any: words(any), either };
    let mut out = vec![
        link("payment:sslcommerz", "payment", "SSLCommerz (পেমেন্ট গেটওয়ে)", &["SSLCZ_STORE_ID", "SSLCZ_STORE_PASSWD"], &[], false),
        link("wallet:bkash", "payment", "bKash (ওয়ালেট callback)", &["WALLET_CALLBACK_BKASH_SECRET"], &["WALLET_CALLBACK_BKASH_PUBLIC_KEY"], true),
        link("wallet:nagad", "payment", "Nagad (ওয়ালেট callback)", &["WALLET_CALLBACK_NAGAD_SECRET"], &["WALLET_CALLBACK_NAGAD_PUBLIC_KEY"], true),
        link("sms", "messaging", "SMS গেটওয়ে", &["SMS_API_URL", "SMS_API_KEY"], &[], false),
        if env("EMAIL_API").is_empty() {
            link("email", "messaging", "Email (SMTP / Brevo API)", &["EMAIL_USER", "EMAIL_PASS"], &["BREVO_API_KEY", "SMTP_PASS"], true)
        } else {
            link("email", "messaging", &format!("Email ({} API)", env("EMAIL_API")), &["EMAIL_API_KEY"], &[], false)
        },
        link("telegram", "messaging", "Telegram", &["TELEGRAM_BOT_TOKEN"], &["TELEGRAM_CHAT_ID", "TELEGRAM_ADMIN_CHAT_ID"], false),
    ];
    for id in std::iter::once("db-games").chain(ALL) {
        let label = format!("Casino — {id}");
        out.push(match id {
            "db-games" => link("casino:db-games", "casino", &label, &["PROVIDER_DB_GAMES_API_URL", "PROVIDER_DB_GAMES_AGENT_ID", "PROVIDER_DB_GAMES_SECRET"], &[], false),
            "db-live" => link("casino:db-live", "casino", &label, &["DB_LIVE_API_URL", "DB_LIVE_MERCHANT_CODE", "DB_LIVE_SECRET_KEY", "DB_LIVE_MD5_KEY"], &[], false),
            "scorpio" => link("casino:scorpio", "casino", &label, &["SCORPIO_API_URL", "SCORPIO_API_TOKEN"], &[], false),
            id => {
                let p = crate::dbg::def(id).map_or("", |d| d.env);
                link(&format!("casino:{id}"), "casino", &label, &[&format!("{p}_API_URL"), &format!("{p}_MERCHANT_CODE")], &[&format!("{p}_SECRET_KEY"), &format!("{p}_MD5_KEY")], false)
            }
        });
    }
    let mut seen = vec!["BKASH".to_string(), "NAGAD".into()];
    let mut more: Vec<String> = std::env::vars_os().filter_map(|(k, _)| k.into_string().ok()?.strip_prefix("WALLET_CALLBACK_").and_then(|k| k.strip_suffix("_SECRET").or_else(|| k.strip_suffix("_PUBLIC_KEY"))).filter(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())).map(String::from)).collect();
    more.sort();
    for w in more {
        if !seen.contains(&w) {
            out.push(link(&format!("wallet:{}", w.to_lowercase()), "payment", &format!("{w} (ওয়ালেট callback)"), &[&format!("WALLET_CALLBACK_{w}_SECRET")], &[&format!("WALLET_CALLBACK_{w}_PUBLIC_KEY")], true));
            seen.push(w);
        }
    }
    out
}
fn configured(l: &Link, s: &Settings) -> bool {
    let has = |k: &String| !s.get(k).is_empty();
    let all = l.all.iter().all(has);
    if l.either { all || l.any.iter().any(has) } else { all && (l.any.is_empty() || l.any.iter().any(has)) }
}
/// এই সার্ভার চালু আছে, কোন কোন ইন্টিগ্রেশনের চাবি বসানো (শুধু হ্যাঁ-না) আর ব্রেকারের অবস্থা; আধা মিনিট পরপর
pub async fn beat(pool: Arc<Db>) {
    let every = Duration::from_millis(Some(js::number(&env("INTEGRATION_HEARTBEAT_MS"))).filter(|n| *n >= 1000.0).unwrap_or(30_000.0) as u64);
    let role = match env("PROCESS_ROLE").as_str() {
        r @ ("web" | "worker") => r.to_string(),
        _ => "all".into(),
    };
    let host = ["RENDER_INSTANCE_ID", "HOSTNAME"].iter().map(|k| env(k)).find(|v| !v.is_empty()).unwrap_or_else(|| "local".into());
    let id = format!("{role}:{host}:{}", std::process::id());
    let booted = now_ms();
    let mut old = false;
    loop {
        let work = async {
            let db = pool.get().await?;
            if !old {
                // আগের সার্ভারের শেষ সাড়ার পর কতক্ষণ কেউ ছিল না; ডিপ্লয়ে পুরনোটা নতুনটা ওঠা পর্যন্ত চলে, তাই তখন ফাঁক থাকে না
                let gap = db.query_one("SELECT EXTRACT(EPOCH FROM NOW() - MAX(last_seen))::float8 FROM process_heartbeat WHERE role <> 'queue'", &[]).await.noted()?;
                if let Some(s) = gap.try_get::<_, Option<f64>>(0).noted()?.filter(|s| *s > 300.0) {
                    let text = format!("⚠️ <b>সাইট বন্ধ ছিল</b>\nপ্রায় {} মিনিট, এখন আবার চলছে।\nসময়: {}", (s / 60.0).round(), crate::wire::now_iso());
                    crate::wire::post(&pool, "system", text, false);
                }
                db.execute("DELETE FROM process_heartbeat WHERE last_seen < NOW() - INTERVAL '24 hours'", &[]).await.noted()?;
            }
            let s = Settings::load(&db, "").await?;
            let flags: Map<String, Value> = links().iter().map(|l| (l.id.clone(), configured(l, &s).into())).collect();
            db.execute(
                "INSERT INTO process_heartbeat (instance_id, role, booted_at, last_seen, env_flags, breakers) VALUES ($1, $2, to_timestamp($3::float8 / 1000), NOW(), $4, $5)
                 ON CONFLICT (instance_id) DO UPDATE SET last_seen = NOW(), env_flags = $4, breakers = $5",
                &[&id, &role, &booted, &Value::from(flags), &Value::from(crate::vendor::breakers())],
            )
            .await
            .noted()
        };
        old |= work.await.is_some();
        tokio::time::sleep(every).await;
    }
}
async fn integrations(db: &Client) -> Option<Value> {
    let status: HashMap<String, Value> = rows(db, "SELECT * FROM integration_status", &[]).await?.into_iter().map(|r| (text(&r, "name").to_string(), r)).collect();
    let off: HashMap<String, Value> = rows(db, "SELECT * FROM integration_suspend", &[]).await.unwrap_or_default().into_iter().map(|r| (text(&r, "name").to_string(), r)).collect();
    let stale = 3.0 * Some(js::number(&env("INTEGRATION_HEARTBEAT_MS"))).filter(|n| *n > 0.0).unwrap_or(30_000.0);
    let list = rows(db, "SELECT instance_id, role, booted_at, last_seen, COALESCE(env_flags, '{}'::jsonb) AS env_flags, breakers FROM process_heartbeat WHERE last_seen > NOW() - INTERVAL '24 hours' ORDER BY last_seen DESC", &[]).await?;
    let online = |p: &Value| at(&p["last_seen"]).is_some_and(|t| now_ms() - t <= stale);
    let shown = |p: &Value| json!({ "instanceId": p["instance_id"], "bootedAt": p["booted_at"], "lastSeen": p["last_seen"], "online": online(p) });
    let pick = |role: &str| {
        let of = || list.iter().filter(|p| p["role"] == role || p["role"] == "all");
        of().find(|p| online(p)).or_else(|| of().next())
    };
    let (web, worker) = (pick("web"), pick("worker"));
    let clean = |v: &Value| v.as_str().filter(|s| !s.is_empty()).map(crate::vendor::clean);
    let one = |l: &Link| {
        let (none, s, x) = (Value::Null, status.get(&l.id), off.get(&l.id));
        let s = s.unwrap_or(&none);
        let has = |p: Option<&Value>| p.map(|p| p["env_flags"][&l.id] == true);
        let breaker = |p: Option<&Value>| p.and_then(|p| p["breakers"].as_array()?.iter().find(|b| b["name"] == l.id.as_str()).map(|b| json!({ "state": b["state"], "consecutiveFailures": b["consecutiveFailures"], "lastStateChangeAt": b["lastStateChangeAt"] })));
        let refused = at(&s["last_auth_error_at"]);
        let down = x.filter(|x| x["suspended"] == true);
        let of = |k: &str| down.map(|x| x[k].clone());
        json!({
            "id": l.id, "label": l.label, "group": l.group, "configured": { "web": has(web), "worker": has(worker) }, "lastSuccessAt": s["last_success_at"], "lastErrorAt": s["last_error_at"], "lastError": clean(&s["last_error_message"]),
            "authError": { "active": refused.is_some() && at(&s["last_success_at"]).is_none_or(|g| refused > Some(g)), "status": s["last_auth_error_status"].as_i64().filter(|n| refused.is_some() && matches!(n, 401 | 403)), "lastAt": s["last_auth_error_at"], "count": int(&s["auth_error_count"]) },
            "breaker": { "web": breaker(web), "worker": breaker(worker) },
            "suspend": { "suspendable": crate::vendor::suspendable(&l.id), "suspended": down.is_some(), "source": of("source"), "reason": of("reason"), "detail": down.and_then(|x| clean(&x["detail"])), "since": of("suspended_at"), "suspendCount": x.map_or(0, |x| int(&x["suspend_count"])) }
        })
    };
    let all: Vec<Value> = list.iter().map(|p| {
        json!({ "instanceId": p["instance_id"], "role": p["role"], "bootedAt": p["booted_at"], "lastSeen": p["last_seen"], "online": online(p) })
    }).collect();
    Some(json!({ "generatedAt": js_date(now_ms() as i64), "web": web.map(shown), "worker": worker.map(shown), "processes": all, "integrations": links().iter().map(one).collect::<Vec<_>>() }))
}

// ==================== নিরাপত্তার সেটিং ====================
fn production() -> bool {
    !matches!(env("NODE_ENV").to_lowercase().as_str(), "development" | "test")
}
/// services/securityStatus.js: শুধু হ্যাঁ-না, সংখ্যা, সময় আর নাম
async fn security(a: &Asked<'_>, ip: &str, forwarded: &str) -> Option<Value> {
    let (db, pool) = (a.db, POOL.get()?);
    let database = ["postgres://", "postgresql://"].iter().any(|p| env("DATABASE_URL").to_lowercase().starts_with(p));
    let secret = set("SESSION_SECRET", 64);
    let rows_of: Vec<(&str, bool, bool)> = vec![
        ("DATABASE_URL", true, database),
        ("SESSION_SECRET", true, secret),
        ("NODE_ENV", true, set("NODE_ENV", 1)),
        ("PUBLIC_APP_URL", true, set("PUBLIC_APP_URL", 1) || set("BASE_URL", 1)),
        ("TRUST_PROXY_HOPS", true, set("TRUST_PROXY_HOPS", 1)),
        ("BACKUP_ENCRYPTION_KEY", true, set("BACKUP_ENCRYPTION_KEY", 32)),
        ("ORIGIN_VERIFY_SECRET", true, set("ORIGIN_VERIFY_SECRET", 32)),
        ("TURNSTILE_SITE_KEY", true, set("TURNSTILE_SITE_KEY", 1)),
        ("TURNSTILE_SECRET_KEY", true, set("TURNSTILE_SECRET_KEY", 1)),
        ("REDIS_URL", false, set("REDIS_URL", 1) || set("REDIS_HOST", 1)),
        ("TELEGRAM_WEBHOOK_SECRET", false, set("TELEGRAM_WEBHOOK_SECRET", 1)),
    ];
    let keys = ["SETTINGS_ENCRYPTION_KEY", "BACKUP_ENCRYPTION_KEY", "TELEGRAM_SETTINGS_KEY"].map(|k| (k, set(k, 32)));
    let warning = Some(env("LIVO_ROLE_WARNING")).filter(|w| !w.is_empty());
    let mut missing: Vec<&str> = rows_of.iter().filter(|e| e.1 && !e.2).map(|e| e.0).chain(keys.iter().filter(|k| !k.1 && k.0 != "TELEGRAM_SETTINGS_KEY").map(|k| k.0)).collect();
    if !production() {
        missing.push("NODE_ENV");
    }
    let user = |url: String| url.split_once("://").and_then(|(_, r)| r.split_once('@')).map(|(u, _)| u.split(':').next().unwrap_or("").to_string()).unwrap_or_default();
    let limited = !env("MIGRATION_DATABASE_URL").is_empty() && !user(env("DATABASE_URL")).is_empty() && user(env("DATABASE_URL")) != user(env("MIGRATION_DATABASE_URL"));
    let password = env("APP_DB_PASSWORD");
    if warning.is_some() {
        missing.push("APP_DB_PASSWORD");
    } else if !limited && !((32..=128).contains(&password.len()) && password.bytes().all(|b| b.is_ascii_alphanumeric())) {
        missing.push("MIGRATION_DATABASE_URL");
    }
    let mut once: Vec<&str> = Vec::new();
    missing.retain(|m| !once.contains(m) && { once.push(m); true });

    let s = rows(db, "SELECT key, value FROM site_settings WHERE key IN ('post_reset_hold_hours', 'commission_enforcement_enabled')", &[]).await?;
    let value = |k: &str| s.iter().find(|r| r["key"] == k).and_then(|r| r["value"].as_str());
    let admins = first(db, "SELECT COUNT(*)::int AS total, COUNT(*) FILTER (WHERE role_key IS NULL)::int AS legacy, COUNT(*) FILTER (WHERE totp_enabled IS NOT TRUE OR totp_secret IS NULL)::int AS without_2fa FROM users WHERE (role = 'admin' OR role_key IS NOT NULL) AND deleted_at IS NULL AND is_banned IS NOT TRUE", &[]).await?;
    let last = first(db, "SELECT created_at, encrypted FROM backup_history WHERE type = 'database' AND status = 'completed' ORDER BY created_at DESC LIMIT 1", &[]).await?;
    if int(&admins["without_2fa"]) > 0 {
        missing.push("admin 2FA");
    }
    if last["encrypted"] != true {
        missing.push("backup");
    }
    // ১০ মিনিট চেষ্টার পরেও Telegram বা ইমেইলে যায়নি
    if first(db, "SELECT 1 AS x FROM dead_letter_jobs WHERE type = 'alert' AND dead_lettered_at > NOW() - INTERVAL '7 days' LIMIT 1", &[]).await?.is_object() {
        missing.push("alert delivery");
    }
    let mut doors: Vec<(String, Option<&str>)> = crate::ewallet::doors().into_iter().map(|(n, w)| (n.to_string(), w)).collect();
    for (id, v) in vendors(pool).await? {
        doors.push(match &v {
            Vendor::Scorpio(_) => ("plexaris".into(), (!problems(&v).is_empty()).then_some("not_configured")),
            Vendor::House(House::Live(c)) => (id.into(), (!c.ready()).then_some("not_configured")),
            Vendor::House(House::Dbg(c)) => (id.into(), if !problems(&v).is_empty() { Some("not_configured") } else if !c.single { Some("not_single_wallet") } else { None }),
        });
    }
    let hops = env("TRUST_PROXY_HOPS").parse::<u8>().ok().filter(|n| *n <= 5).unwrap_or(1);
    Some(json!({
        "missing": missing, "production": production(), "proxy": { "ip": ip, "hops": hops, "chain": forwarded.split(',').filter(|s| !s.trim().is_empty()).count() }, "sessionSecretOk": secret, "dbRoleWarning": warning,
        "env": rows_of.iter().map(|e| json!({ "name": e.0, "required": e.1, "ok": e.2 })).collect::<Vec<_>>(), "keys": keys.iter().map(|k| json!({ "name": k.0, "set": k.1 })).collect::<Vec<_>>(), "stored": stored(db).await?, "identity": twins(db).await?,
        "callbacks": doors.iter().map(|d| json!({ "path": format!("/wallet-callback/{}", d.0), "enabled": d.1.is_none(), "reason": d.1 })).collect::<Vec<_>>(),
        "freshnessOn": Some(js::number(&env("PROVIDER_CALLBACK_MAX_AGE_SECONDS"))).is_some_and(|n| n.is_finite() && n > 0.0), "mediaStore": false,
        "policy": { "holdHours": crate::payments::hold_hours(value("post_reset_hold_hours")), "commissionOn": value("commission_enforcement_enabled") == Some("true") },
        "admins": admins, "backup": { "at": last["created_at"], "encrypted": last["encrypted"].as_bool(), "keySet": set("BACKUP_ENCRYPTION_KEY", 16) }
    }))
}
/// সিল করা মানগুলো কোন চাবিতে খোলে (services/keyRotation.js status)
async fn stored(db: &Client) -> Option<Value> {
    const STORES: [(&str, &str, &str); 8] = [("users", "totp_secret", ""), ("agents", "totp_secret", ""), ("provider_settings", "value", " AND is_secret = true"), ("telegram_settings", "bot_token_enc", ""), ("live_casino_accounts", "login_password_enc", ""), ("dbg_accounts", "login_password_enc", ""), ("sms_devices", "key_enc", ""), ("sms_records", "raw_text", "")];
    let (mut total, mut target, mut session, mut other, mut locked) = (0, 0, 0, 0, 0);
    for (table, column, more) in STORES {
        for r in db.query(&format!("SELECT {column}::text FROM {table} WHERE {column} IS NOT NULL AND {column} <> ''{more}"), &[]).await.noted()? {
            total += 1;
            match opened(r.try_get(0).noted()?) {
                None => locked += 1,
                Some((_, Some("SETTINGS_ENCRYPTION_KEY"))) => target += 1,
                Some((_, Some("SESSION_SECRET"))) => session += 1,
                _ => other += 1,
            }
        }
    }
    Some(json!({ "ready": std::env::var("SETTINGS_ENCRYPTION_KEY").is_ok_and(|k| js::len16(&k) >= 32), "total": total, "onTarget": target, "onSession": session, "other": other, "unreadable": locked }))
}
/// একই ফোন, ইমেইল বা নামের একাধিক অ্যাকাউন্ট (services/identityAudit.js listConflicts)
async fn twins(db: &Client) -> Option<Value> {
    const DIGITS: &str = "regexp_replace(phone, '[^0-9]', '', 'g')";
    let phone = format!("CASE WHEN {DIGITS} ~ '^8801[3-9][0-9]{{8}}$' THEN substr({DIGITS}, 3) WHEN {DIGITS} ~ '^1[3-9][0-9]{{8}}$' THEN '0' || {DIGITS} ELSE {DIGITS} END");
    let mut groups: Vec<(&str, Vec<Value>)> = Vec::new();
    for (field, sql) in [
        ("phone", format!("SELECT array_agg(id ORDER BY id) AS ids FROM users WHERE phone ~ '[0-9]' GROUP BY {phone} HAVING COUNT(*) > 1 LIMIT 50")),
        ("email", "SELECT array_agg(id ORDER BY id) AS ids FROM users WHERE email IS NOT NULL GROUP BY LOWER(email) HAVING COUNT(*) > 1 LIMIT 50".into()),
        ("username", "SELECT array_agg(id ORDER BY id) AS ids FROM users GROUP BY LOWER(username) HAVING COUNT(*) > 1 LIMIT 50".into()),
    ] {
        groups.extend(rows(db, &sql, &[]).await?.into_iter().filter_map(|r| Some((field, r["ids"].as_array()?.clone()))));
    }
    let numeric: Vec<Value> = rows(db, "SELECT id FROM users WHERE username !~ '[A-Za-z]' AND deleted_at IS NULL ORDER BY id LIMIT 50", &[]).await?.into_iter().map(|r| r["id"].clone()).collect();
    if !numeric.is_empty() {
        groups.push(("numeric", numeric));
    }
    let ids: Vec<i32> = groups.iter().flat_map(|g| &g.1).filter_map(|v| v.as_i64()).map(|n| n as i32).collect();
    let names: HashMap<i64, Value> = rows(db, "SELECT id, username FROM users WHERE id = ANY($1)", &[&ids]).await?.into_iter().map(|r| (int(&r["id"]), r["username"].clone())).collect();
    Some(groups.into_iter().map(|(f, ids)| json!({ "field": f, "users": ids.iter().map(|i| json!({ "id": i, "username": names.get(&int(i)) })).collect::<Vec<_>>() })).collect())
}

// ==================== পেমেন্ট ফোন ====================
async fn confirmed(db: &Client) -> Option<Vec<String>> {
    Some(rows(db, "SELECT format_key, template_hash FROM sms_formats", &[]).await?.into_iter().filter(|r| crate::sms::template_hash(text(r, "format_key")).is_some_and(|h| r["template_hash"] == h.as_str())).map(|r| text(&r, "format_key").to_string()).collect())
}
const METHOD_OK: &str = "(pm.deleted_at IS NULL AND pm.account_number = a.account_number AND pm.account_type = a.account_type AND pm.method = a.provider) AS method_ok";
async fn phones(db: &Client, pool: &Arc<Db>) -> Option<Value> {
    let devices = rows(
        db,
        "SELECT id, name, status, last_seen_at, battery, charging, app_version, queue_count, permissions_ok, sims, created_at, revoked_at, (status = 'active' AND COALESCE(last_seen_at, created_at) < NOW() - INTERVAL '15 minutes') AS silent
           FROM sms_devices WHERE status = 'active' OR revoked_at > NOW() - INTERVAL '30 days' ORDER BY status, id DESC LIMIT 50",
        &[],
    )
    .await?;
    let mut accounts = rows(
        db,
        &format!(
            "SELECT a.*, d.name AS device_name, d.status AS device_status, d.sims, {METHOD_OK}, (SELECT COUNT(*)::int FROM sms_records r WHERE r.account_id = a.id AND r.chain_state = 'waiting' AND r.balance IS NOT NULL) AS waiting
               FROM sms_accounts a JOIN sms_devices d ON d.id = a.device_id JOIN payment_methods pm ON pm.id = a.payment_method_id WHERE a.removed_at IS NULL ORDER BY a.id"
        ),
        &[],
    )
    .await?;
    for a in &mut accounts {
        let gap = if int(&a["waiting"]) > 0 { crate::phones::gap(pool, a, None).await } else { None };
        a["gap"] = gap.map_or(Value::Null, |(trx, want, got, diff)| json!({ "trx": Some(trx).filter(|t| !t.is_empty()), "expected": want, "actual": got, "diff": diff }));
    }
    // মূল লেখা শুধু এখানে খোলা হয়
    let open = |mut r: Value, show: bool| {
        let raw = r.as_object_mut().and_then(|m| m.remove("raw_text")).and_then(|t| t.as_str().and_then(unseal));
        if show {
            r["raw"] = raw.into();
        }
        r
    };
    let of = async |sql: &str, show: bool| rows(db, sql, &[]).await.map(|l| l.into_iter().map(|r| open(r, show)).collect::<Vec<_>>());
    let sure = confirmed(db).await?;
    let all = crate::sms::formats();
    let mut formats: Vec<Value> = of("SELECT DISTINCT ON (r.format_key) r.* FROM sms_records r WHERE r.format_key IS NOT NULL AND r.raw_text IS NOT NULL ORDER BY r.format_key, r.id DESC", true)
        .await?
        .into_iter()
        .filter(|s| all.iter().any(|f| f == text(s, "format_key")))
        .map(|mut s| {
            s["confirmed"] = sure.iter().any(|c| c == text(&s, "format_key")).into();
            s
        })
        .collect();
    formats.sort_by_key(|s| s["confirmed"] == true);
    let s = first(db, "SELECT max_per_deposit::float8 AS a, max_user_day::float8 AS b, max_total_day::float8 AS c, senders, gate_pin_hash IS NOT NULL AS pin FROM sms_settings WHERE id = 1", &[]).await.filter(Value::is_object)?;
    let n = |k: &str| js::num(s[k].as_f64().unwrap_or(0.0));
    Some(json!({
        "devices": devices, "accounts": accounts, "methods": rows(db, "SELECT id, method, account_number, account_type FROM payment_methods WHERE deleted_at IS NULL AND method = ANY($1::text[]) ORDER BY method, id", &[&COMPANIES.as_slice()]).await?,
        "unknown": of("SELECT r.* FROM sms_records r WHERE r.status IN ('unknown','conflict') ORDER BY r.id DESC LIMIT 30", true).await?, "recent": of("SELECT r.* FROM sms_records r ORDER BY r.id DESC LIMIT 30", false).await?,
        "cfg": { "max_per_deposit": n("a"), "max_user_day": n("b"), "max_total_day": n("c"), "senders": s["senders"] }, "providers": COMPANIES, "gatePinSet": s["pin"], "formats": formats, "totalFormats": all.len(), "confirmedCount": sure.len()
    }))
}
/// অপেক্ষায় থাকা ডিপোজিটগুলোর এখনকার শর্ত: [[id, { mode, ok, checks }]]
async fn explain(db: &Client, tz: &str, list: &[Value]) -> Option<Value> {
    let ids: Vec<i32> = list.iter().filter(|r| r["status"] == "pending" && r["type"] == "deposit" && COMPANIES.contains(&text(r, "method"))).take(500).filter_map(|r| r["id"].as_i64()).map(|n| n as i32).collect();
    if ids.is_empty() || first(db, "SELECT 1 AS x FROM sms_accounts WHERE removed_at IS NULL LIMIT 1", &[]).await?.is_null() {
        return Some(json!([]));
    }
    let mut out = Vec::new();
    for r in rows(db, "SELECT * FROM payment_requests WHERE id = ANY($1::int[])", &[&ids]).await? {
        let c = crate::phones::check(db, tz, &r).await?;
        let good = c.ok() && r["type"] == "deposit" && r["status"] == "pending";
        out.push(json!([r["id"], { "mode": c.mode, "ok": good, "checks": c.all.iter().map(|(k, ok)| json!({ "key": k, "ok": ok })).collect::<Vec<_>>() }]));
    }
    Some(out.into())
}
/// একটা ধাপ। state: ok | bad (এটা ঠিক না হলে অটো চলবে না) | warn (চলবে, তবে থেমে যেতে পারে) | look (কোড থেকে পড়া যায় না)
fn step(key: &str, state: &str, vars: Value) -> Value {
    json!({ "key": key, "state": state, "vars": vars })
}
fn phone(d: &Value, latest: &Value) -> Vec<Value> {
    let none = || json!({});
    let mut out = vec![step("paired", "ok", none())];
    let seen = at(&d["last_seen_at"]);
    out.push(match seen {
        None => step("contact_never", "bad", none()),
        Some(t) => step("contact", if now_ms() - t > 900_000.0 { "bad" } else { "ok" }, none()),
    });
    let c = &d["checks"];
    if c.is_object() {
        for (key, from, bad) in [("sms", "sms", "bad"), ("phone", "phone", "bad"), ("notes", "notes", "warn"), ("power", "battery", "warn"), ("unused", "unused", "warn"), ("updates", "updates", "warn")] {
            if let Some(ok) = c[from].as_bool() {
                out.push(step(key, if ok { "ok" } else { bad }, none()));
            }
        }
        if c["autostart"] == true {
            out.push(step("autostart", "look", none()));
        }
    } else if let Some(ok) = d["permissions_ok"].as_bool() {
        out.push(if ok { step("perms", "ok", none()) } else { step("perms_old", "bad", none()) });
    }
    if seen.is_some() && c["phone"] != false {
        out.push(step("sim", if d["sims"].as_array().is_some_and(|s| !s.is_empty()) { "ok" } else { "bad" }, none()));
    }
    if int(&d["queue_count"]) > 0 {
        out.push(step("queue", "warn", json!({ "n": d["queue_count"] })));
    }
    if d["battery"].as_i64().is_some_and(|b| b <= 15) && d["charging"] == false {
        out.push(step("charge", "warn", json!({ "n": d["battery"] })));
    }
    let version = js::number(text(d, "app_version").rsplit('.').next().unwrap_or(""));
    if latest.is_object() && version.fract() == 0.0 && version < int(&latest["version"]) as f64 {
        out.push(step("version", "warn", json!({ "now": d["app_version"], "latest": format!("1.0.{}", latest["version"]) })));
    }
    out
}
fn number(a: &Value, unsure: usize) -> Vec<Value> {
    let good = |b: bool| if b { "ok" } else { "bad" };
    let mut out = vec![step("method", good(a["method_ok"] == true), json!({})), step("num_sim", good(a["sim_ok"] == true), json!({}))];
    if a["last_sms_at"].is_null() {
        out.push(step("first_sms", "warn", json!({})));
    }
    out.push(step("balance", good(!a["balance"].is_null()), json!({})));
    if a["hold"] == true {
        out.push(if a["hold_reason"] == "gap" { step("gap", "warn", json!({})) } else { step("conflict", "bad", json!({})) });
    }
    if unsure > 0 {
        out.push(step("format", "bad", json!({ "n": unsure })));
    }
    out.push(step(&format!("mode_{}", text(a, "mode")), good(a["mode"] == "on"), json!({})));
    out
}
/// ব্যবহার না হওয়া কোড: কেউ দিয়েছে কি না, ভুল না মেয়াদ শেষ
fn code(c: &Value) -> &'static str {
    let tried = int(&c["attempts"]) > 0;
    if c["last_try"] == "locked" {
        "locked"
    } else if at(&c["expires_at"]).is_none_or(|t| t <= now_ms()) {
        if c["last_try"] == "expired" { "late" } else if tried { "wrong_over" } else { "over" }
    } else if tried {
        "wrong"
    } else {
        "waiting"
    }
}
async fn health(a: &Asked<'_>) -> Option<Value> {
    let db = a.db;
    let devices = rows(db, "SELECT id, name, created_at, last_seen_at, battery, charging, app_version, queue_count, permissions_ok, sims, checks FROM sms_devices WHERE status = 'active' ORDER BY id DESC LIMIT 20", &[]).await?;
    let accounts = rows(
        db,
        &format!("SELECT a.*, {METHOD_OK}, ARRAY(SELECT DISTINCT r.format_key::text FROM sms_records r WHERE r.account_id = a.id AND r.kind = 'in' AND r.format_key IS NOT NULL) AS seen_formats FROM sms_accounts a JOIN payment_methods pm ON pm.id = a.payment_method_id WHERE a.removed_at IS NULL ORDER BY a.id"),
        &[],
    )
    .await?;
    let (sure, all) = (confirmed(db).await?, crate::sms::formats());
    let latest = first(db, "SELECT version, sha256, size FROM sms_app_release WHERE id = 1", &[]).await?;
    let codes = rows(db, "SELECT id, device_name, attempts::int AS attempts, last_try, last_try_at, expires_at, created_at FROM sms_pair_codes WHERE used_at IS NULL AND created_at > NOW() - INTERVAL '1 day' ORDER BY id DESC LIMIT 3", &[]).await?;
    let unknown = first(db, "SELECT unknown_code_at FROM sms_settings WHERE id = 1", &[]).await.filter(Value::is_object)?["unknown_code_at"].take();
    // নতুন ফোন জোড়া লেগে গেলে আগের কোডের খবর আর লাগে না
    let paired = devices.first().and_then(|d| at(&d["created_at"])).unwrap_or(0.0);
    let fresh = |c: &&Value| at(&c["created_at"]).is_some_and(|t| t > paired);
    let bad = |s: &[Value]| s.iter().any(|s| s["state"] == "bad");
    let phones: Vec<Value> = devices
        .iter()
        .map(|d| {
            let mut steps = phone(d, &latest);
            let numbers: Vec<Value> = accounts
                .iter()
                .filter(|a| a["device_id"] == d["id"])
                .map(|a| {
                    let unsure = a["seen_formats"].as_array().map_or(0, |l| l.iter().filter_map(Value::as_str).filter(|k| all.iter().any(|f| f == k) && !sure.iter().any(|c| c == k)).count());
                    let s = number(a, unsure);
                    json!({ "id": a["id"], "provider": a["provider"], "number": a["account_number"], "type": a["account_type"], "ready": !bad(&s), "steps": s })
                })
                .collect();
            if numbers.is_empty() {
                steps.push(step("no_number", "bad", json!({})));
            }
            let left = steps.iter().chain(numbers.iter().flat_map(|n| n["steps"].as_array().into_iter().flatten())).filter(|s| s["state"] == "bad").count();
            let ready = !bad(&steps) && numbers.iter().any(|n| n["ready"] == true);
            json!({ "id": d["id"], "name": d["name"], "model": d["checks"]["model"], "android": d["checks"]["android"], "version": d["app_version"], "seen": d["last_seen_at"], "steps": steps, "numbers": numbers, "ready": ready, "left": left })
        })
        .collect();
    Some(json!({
        "codes": codes.iter().filter(fresh).map(|c| json!({ "id": c["id"], "name": c["device_name"], "state": code(c), "attempts": c["attempts"], "tryAt": c["last_try_at"], "expiresAt": c["expires_at"] })).collect::<Vec<_>>(),
        "unknownCodeAt": codes.first().filter(fresh).filter(|c| at(&unknown) > at(&c["created_at"])).map(|_| unknown.clone()),
        "phones": phones, "missed": if devices.is_empty() && accounts.is_empty() { json!([]) } else { missed(a).await? }
    }))
}
/// শেষ ৩ দিনের যেসব ডিপোজিট নিজে থেকে অ্যাপ্রুভ হয়নি, কারণসহ
async fn missed(a: &Asked<'_>) -> Option<Value> {
    let list = rows(
        a.db,
        "SELECT p.id, p.user_id, u.username, p.amount, p.method, p.type, p.status, p.created_at::timestamptz AS at, EXISTS (SELECT 1 FROM sms_accounts w WHERE w.provider = p.method AND w.mode <> 'off' AND w.removed_at IS NULL) AS watched
           FROM payment_requests p JOIN users u ON u.id = p.user_id
          WHERE p.type = 'deposit' AND p.gateway IS NULL AND p.method = ANY($1::text[]) AND p.status IN ('pending','approved') AND p.created_at > NOW() - INTERVAL '3 days'
            AND NOT EXISTS (SELECT 1 FROM sms_records r WHERE r.matched_request_id = p.id AND r.auto_approved_at IS NOT NULL) ORDER BY p.id DESC LIMIT 20",
        &[&COMPANIES.as_slice()],
    )
    .await?;
    if list.is_empty() {
        return Some(json!([]));
    }
    let now = explain(a.db, a.tz, &list).await?;
    let ids: Vec<String> = list.iter().map(|r| r["id"].to_string()).collect();
    let logged = rows(a.db, "SELECT DISTINCT ON (details->>'requestId') details FROM audit_logs WHERE action = 'PAYMENT_AUTO_CHECKED' AND created_at > NOW() - INTERVAL '4 days' AND details->>'requestId' = ANY($1::text[]) ORDER BY details->>'requestId', id DESC", &[&ids]).await?;
    let one = |r: &Value| {
        let live = now.as_array().into_iter().flatten().find(|e| e[0] == r["id"]).map(|e| &e[1]);
        let old = logged.iter().map(|l| &l["details"]).find(|d| js::string(&d["requestId"]) == r["id"].to_string());
        let mut why: Vec<String> = match (live, old) {
            (Some(l), _) => l["checks"].as_array().into_iter().flatten().filter(|c| c["ok"] != true).map(|c| text(c, "key").into()).collect(),
            (None, Some(o)) => o["failed"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|k| crate::phones::known(k)).map(String::from).collect(),
            _ => Vec::new(),
        };
        let mode = live.or(old).map_or("none", |v| text(v, "mode"));
        if matches!(mode, "off" | "watch") {
            why.insert(0, format!("mode_{mode}"));
        }
        if r["watched"] != true && mode == "none" {
            why = vec!["not_on".into()];
        }
        if why.is_empty() {
            why.push(if r["status"] == "approved" { "by_hand" } else { "soon" }.into());
        }
        json!({ "id": r["id"], "username": r["username"], "amount": r["amount"], "method": r["method"], "status": r["status"], "at": r["at"], "reasons": why })
    };
    Some(list.iter().map(one).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_jobs_and_fields() {
        let keys: Vec<&str> = CRON.as_array().unwrap().iter().map(|j| text(j, "key")).collect();
        assert!(crate::cron::JOBS.iter().all(|j| keys.contains(&j.key)) && keys.len() == crate::cron::JOBS.len(), "{keys:?}");
        assert_eq!(FIELDS.as_array().unwrap().iter().map(|p| text(p, "id")).collect::<Vec<_>>(), ALL);
        assert_eq!([span(59), span(3700), span(90_061)], ["0m", "1h 1m", "1d 1h 1m"]);
    }
    #[test]
    fn steps() {
        let keys = |l: Vec<Value>| l.iter().map(|s| format!("{}:{}", text(s, "key"), text(s, "state"))).collect::<Vec<_>>().join(" ");
        let d = json!({ "last_seen_at": { "$d": now_ms() }, "sims": [{}], "checks": { "sms": true, "battery": false, "autostart": true }, "queue_count": 2, "battery": 9, "charging": false, "app_version": "1.0.4" });
        assert_eq!(keys(phone(&d, &json!({ "version": 6 }))), "paired:ok contact:ok sms:ok power:warn autostart:look sim:ok queue:warn charge:warn version:warn");
        assert_eq!(keys(number(&json!({ "method_ok": true, "sim_ok": false, "hold": true, "hold_reason": "gap", "mode": "watch" }), 2)), "method:ok num_sim:bad first_sms:warn balance:bad gap:warn format:bad mode_watch:bad");
        assert_eq!([code(&json!({ "last_try": "locked" })), code(&json!({ "attempts": 1, "expires_at": { "$d": now_ms() + 9e5 } })), code(&json!({ "attempts": 0 }))], ["locked", "wrong", "over"]);
    }
}
