//! যন্ত্রের জন্য পথ: /health, /ready, /metrics, /csp-report, ম্যাচের ফিড, আর প্রোভাইডারের সাধারণ ওয়ালেট /provider/:নাম/*
//! (app.js, services/{metrics,opsMetrics,wallet/index}.js, routes/{providerWallet,feedIngest}.js, middleware/{providerAuth,metricsAuth}.js)।
use hmac::{Hmac, KeyInit, Mac};
use hyper::http::request::Parts;
use hyper::{Method, Response, StatusCode};
use livo_core::{js, money};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;
use std::net::IpAddr;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use subtle::ConstantTimeEq;

use crate::db::{Db, Noted};
use crate::limits::{Counter, Limit, Who, API, GUEST};
use crate::pg::{first, rows};
use crate::reads::{Reads, Reply};
use crate::Body;

#[derive(Clone, Debug, PartialEq)]
pub enum Door {
    Health,
    Ready,
    Metrics,
    Csp,
    Feed,
    /// (প্রোভাইডার, কাজ)
    Wallet(String, Deed),
}
#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Activate,
    Balance,
    Bet,
    Win,
    Rollback,
    Look(String),
}
impl Door {
    pub fn find(method: &Method, path: &str) -> Option<Door> {
        let read = *method == Method::GET;
        match path {
            "/health" if read => return Some(Door::Health),
            "/ready" if read => return Some(Door::Ready),
            "/metrics" if read => return Some(Door::Metrics),
            "/csp-report" if *method == Method::POST => return Some(Door::Csp),
            "/api/admin/feed-update" if *method == Method::POST => return Some(Door::Feed),
            _ => {}
        }
        let (provider, what) = path.strip_prefix("/provider/")?.split_once('/')?;
        let deed = match what {
            "account/activate" => Deed::Activate,
            "balance" => Deed::Balance,
            "bet" => Deed::Bet,
            "win" => Deed::Win,
            "rollback" => Deed::Rollback,
            w => Deed::Look(crate::accounts::unescape(&w.strip_prefix("transaction/").filter(|i| !i.is_empty() && !i.contains('/'))?.replace('+', "%2B"))?),
        };
        (read == matches!(deed, Deed::Look(_)) && (read || *method == Method::POST)).then(|| Door::Wallet(provider.into(), deed))
    }
    /// express.json-এর সীমা
    pub fn most(&self) -> usize {
        if *self == Door::Csp { 16 * 1024 } else { 100 * 1024 }
    }
}

/// API-র নথি; বন্ধ থাকলে None (app.js API_DOCS_ACCESS)। চালু হলে শুধু অ্যাডমিন দেখে।
pub fn docs() -> Option<Value> {
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    let (raw, production) = (var("API_DOCS_ACCESS").trim().to_lowercase(), var("NODE_ENV") == "production");
    let on = match raw.as_str() {
        "off" => false,
        "admin" => true,
        _ => !production || var("ENABLE_API_DOCS") == "true",
    };
    on.then(|| serde_json::from_str(&include_str!("../sql/api_docs.json").replace("https://site.invalid", crate::sync::site())).ok())?
}

// ---------- ব্যবহারের হিসাব (Prometheus) ----------
const STEPS: [f64; 8] = [0.01, 0.05, 0.1, 0.3, 0.5, 1.0, 2.0, 5.0];
#[derive(Default)]
struct Tally {
    n: u64,
    sum: f64,
    under: [u64; 8],
}
static SEEN: LazyLock<Mutex<BTreeMap<(String, String, u16), Tally>>> = LazyLock::new(Mutex::default);
/// ঠিকানার নম্বর ও লম্বা কোড বাদ, যাতে হিসাবের সারি না বাড়তে থাকে
fn route(path: &str) -> String {
    let path = crate::redact::url(path);
    path.split('/').map(|s| if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) || s.len() >= 16 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') { ":id" } else { s }).collect::<Vec<_>>().join("/")
}
pub fn seen(method: &Method, path: &str, status: u16, took: Duration) {
    if path.contains("/api/") {
        println!("[API] {method} {} → {status} ({}ms)", crate::redact::url(path), took.as_millis());
    }
    let Ok(mut m) = SEEN.lock() else { return };
    let mut key = (method.to_string(), if status == 404 { "/unknown".into() } else { route(path) }, status);
    if m.len() >= 3000 && !m.contains_key(&key) {
        key.1 = "/other".into();
    }
    let t = m.entry(key).or_default();
    let s = took.as_secs_f64();
    t.n += 1;
    t.sum += s;
    for (i, step) in STEPS.iter().enumerate() {
        t.under[i] += u64::from(s <= *step);
    }
}
fn quoted(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}
struct Sheet(String);
impl Sheet {
    fn head(&mut self, name: &str, kind: &str, help: &str) {
        writeln!(self.0, "# HELP bet420_{name} {help}\n# TYPE bet420_{name} {kind}").ok();
    }
    fn line(&mut self, name: &str, labels: &[(&str, &str)], v: f64) {
        let l = labels.iter().map(|(k, v)| format!("{k}=\"{}\"", quoted(v))).collect::<Vec<_>>().join(",");
        writeln!(self.0, "bet420_{name}{} {}", if l.is_empty() { l } else { format!("{{{l}}}") }, js::num_str(v)).ok();
    }
    fn one(&mut self, name: &str, help: &str, v: f64) {
        self.head(name, "gauge", help);
        self.line(name, &[], v);
    }
}
async fn sheet(pool: &Arc<Db>) -> String {
    let mut s = Sheet(String::new());
    // প্রসেস
    if let Ok(stat) = std::fs::read_to_string("/proc/self/stat") {
        let part: Vec<f64> = stat.rsplit_once(')').map_or("", |p| p.1).split_whitespace().map(|v| v.parse().unwrap_or(0.0)).collect();
        if part.len() > 21 {
            s.head("process_cpu_seconds_total", "counter", "Total user and system CPU time spent in seconds.");
            s.line("process_cpu_seconds_total", &[], (part[11] + part[12]) / 100.0);
            s.one("process_resident_memory_bytes", "Resident memory size in bytes.", part[21] * 4096.0);
        }
    }
    s.one("process_uptime_seconds", "সার্ভার কতক্ষণ চলছে", crate::watch::STARTED.elapsed().as_secs_f64().floor());
    if let Ok(m) = SEEN.lock() {
        s.head("http_request_duration_seconds", "histogram", "HTTP রিকোয়েস্ট রেসপন্স টাইম (সেকেন্ডে)");
        for ((method, route, status), t) in m.iter() {
            let status = status.to_string();
            let own = [("method", method.as_str()), ("route", route), ("status_code", &status)];
            for (i, step) in STEPS.iter().enumerate() {
                let step = js::num_str(*step);
                let mut l = vec![("le", step.as_str())];
                l.extend(own);
                s.line("http_request_duration_seconds_bucket", &l, t.under[i] as f64);
            }
            let mut l = vec![("le", "+Inf")];
            l.extend(own);
            s.line("http_request_duration_seconds_bucket", &l, t.n as f64);
            s.line("http_request_duration_seconds_sum", &own, t.sum);
            s.line("http_request_duration_seconds_count", &own, t.n as f64);
        }
        for (name, help, least) in [("http_requests_total", "মোট HTTP রিকোয়েস্ট সংখ্যা", 0), ("http_errors_total", "মোট HTTP এরর রেসপন্স (status >= 400) সংখ্যা", 400)] {
            s.head(name, "counter", help);
            for ((method, route, status), t) in m.iter().filter(|(k, _)| k.2 >= least) {
                s.line(name, &[("method", method), ("route", route), ("status_code", &status.to_string())], t.n as f64);
            }
        }
    }
    let db = pool.get().await;
    let (size, idle, waiting) = pool.crowd();
    s.one("db_up", "Database কানেকশন সচল কিনা (1=up, 0=down)", f64::from(u8::from(db.is_some())));
    s.one("db_pool_total", "Postgres pool-এর মোট কানেকশন", size as f64);
    s.one("db_pool_idle", "Postgres pool-এর অলস কানেকশন", idle as f64);
    s.one("db_pool_waiting", "Postgres pool-এ অপেক্ষমান রিকোয়েস্ট", waiting as f64);
    s.one("db_pool_in_use", "Postgres pool-এ ব্যবহৃত (checked-out) কানেকশন = total - idle", size.saturating_sub(idle) as f64);
    s.one("redis_up", "Redis কানেক্টেড কিনা (1=connected, 0=down/disabled)", 0.0);
    let n = |v: &Value| v.as_f64().unwrap_or(0.0);
    if let Some(db) = &db {
        let r = first(
            &***db,
            "SELECT (SELECT COUNT(*) FROM users WHERE last_login > NOW() - INTERVAL '15 minutes')::int AS active, q.* FROM (SELECT COUNT(*) FILTER (WHERE status = 'pending')::int AS pending, COUNT(*) FILTER (WHERE status = 'processing')::int AS processing,
                    COUNT(*) FILTER (WHERE status = 'failed')::int AS failed, COUNT(*) FILTER (WHERE status = 'completed')::int AS completed FROM job_queue) q",
            &[],
        )
        .await
        .unwrap_or_default();
        s.one("active_users", "গত ১৫ মিনিটে সক্রিয় ইউজার সংখ্যা", n(&r["active"]));
        for k in ["pending", "processing", "failed", "completed"] {
            s.one(&format!("queue_{k}_jobs"), &format!("Job queue-তে {k} জব সংখ্যা"), n(&r[k]));
        }
    }
    s.one("queue_worker_up", "Background job worker চলছে কিনা (1=running, 0=stopped)", f64::from(u8::from(crate::queue::alive(pool).await)));
    let stuck = match &db {
        Some(db) => crate::state::stuck(db).await.map_or(-1.0, |v| n(&v["count"])),
        None => -1.0,
    };
    s.one("casino_stuck_rounds", "আটকে থাকা ক্যাসিনো রাউন্ড: bet ডেবিট হয়েছে, STUCK_ROUND_HOURS (ডিফল্ট ৬) ঘণ্টা পরেও win/rollback নেই; -1 = গণনা ব্যর্থ", stuck);
    let list = crate::vendor::breakers();
    s.head("circuit_breaker_state", "gauge", "Circuit breaker অবস্থা: 0=closed, 1=half_open, 2=open");
    for b in &list {
        s.line("circuit_breaker_state", &[("name", b["name"].as_str().unwrap_or(""))], match b["state"].as_str() { Some("closed") => 0.0, Some("half_open") => 1.0, Some("open") => 2.0, _ => -1.0 });
    }
    s.head("circuit_breaker_window_error_rate", "gauge", "Breaker-এর স্লাইডিং উইন্ডোতে ব্যর্থতার হার (0..1)");
    for b in &list {
        s.line("circuit_breaker_window_error_rate", &[("name", b["name"].as_str().unwrap_or(""))], n(&b["windowErrorRate"]));
    }
    if let Some(db) = &db {
        let l = rows(&***db, "SELECT name, COALESCE(source, 'none') AS source, suspended, COALESCE(suspend_count, 0)::int AS times, CASE WHEN suspended THEN GREATEST(0, ROUND(EXTRACT(EPOCH FROM NOW() - suspended_at)))::float8 ELSE 0 END AS s FROM integration_suspend ORDER BY name", &[]).await.unwrap_or_default();
        let t = |v: &Value| v.as_str().unwrap_or("").to_string();
        s.head("integration_suspended", "gauge", "অটো-সাসপেন্ড: 1 = সাসপেন্ড, 0 = চালু (sports:*/casino:*/sms/email)");
        for r in &l {
            s.line("integration_suspended", &[("name", &t(&r["name"])), ("source", &t(&r["source"]))], f64::from(u8::from(r["suspended"] == true)));
        }
        s.head("integration_suspended_seconds", "gauge", "সাসপেন্ড কতক্ষণ ধরে (সেকেন্ড); চালু থাকলে 0");
        for r in &l {
            s.line("integration_suspended_seconds", &[("name", &t(&r["name"]))], n(&r["s"]));
        }
        s.head("integration_suspend_count", "gauge", "মোট কতবার সাসপেন্ড হয়েছে (মনোটোনিক; flapping অ্যালার্টে increase() ব্যবহার করুন)");
        for r in &l {
            s.line("integration_suspend_count", &[("name", &t(&r["name"]))], n(&r["times"]));
        }
    }
    s.0
}

// ---------- পাতার নিরাপত্তা নীতি ভাঙার খবর ----------
fn violation(body: &[u8]) {
    static KNOWN: LazyLock<Mutex<HashMap<String, u64>>> = LazyLock::new(Mutex::default);
    let Ok(v) = serde_json::from_slice::<Value>(body) else { return };
    let r = if js::truthy(&v["csp-report"]) { &v["csp-report"] } else { &v };
    let of = |a: &str, b: &str, usual: &str, max: usize| crate::seamless::cut(&[a, b].iter().map(|k| &r[*k]).find(|v| js::truthy(v)).map_or_else(|| usual.into(), js::string), max).replace(['\n', '\r'], " ");
    let host = crate::web::Url::read(&of("blocked-uri", "blockedURL", "", 500)).map(|u| u.host.to_lowercase());
    let key = format!("{} | {}{}", of("violated-directive", "violatedDirective", "unknown", 80), of("source-file", "sourceFile", "", 200), host.map(|h| format!(" | {h}")).unwrap_or_default());
    let Ok(mut m) = KNOWN.lock() else { return };
    if m.len() >= 500 && !m.contains_key(&key) {
        return;
    }
    let n = m.entry(key.clone()).or_default();
    *n += 1;
    if *n == 1 || *n % 100 == 0 {
        eprintln!("[csp] {key} ({n} বার)");
    }
}

// ---------- প্রোভাইডারের সাধারণ ওয়ালেট ----------
/// (HTTP অবস্থা, কোড)
type No = (u16, &'static str);
const LOST: No = (500, "INTERNAL_ERROR");
fn setting(provider: &str, what: &str) -> String {
    std::env::var(format!("PROVIDER_{}_{what}", provider.to_uppercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect::<String>())).unwrap_or_default()
}
fn allowed(provider: &str, ips: [IpAddr; 2], production: bool) -> bool {
    let list = setting(provider, "IPS");
    let list: Vec<&str> = list.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
    if list.is_empty() {
        return !production;
    }
    list.iter().filter_map(|s| s.parse::<IpAddr>().ok()).any(|a| ips.iter().any(|i| i.to_canonical() == a.to_canonical()))
}
/// সময়, সই ও মূল বডি মেলে কি না (services/wallet/signature.js)
fn signed(provider: &str, stamp: &str, sign: &str, raw: &str) -> Result<(), &'static str> {
    let secret = setting(provider, "SECRET");
    if secret.is_empty() {
        return Err("no_secret_configured");
    }
    if sign.is_empty() {
        return Err("missing_signature");
    }
    let n = js::number(stamp);
    let ms = if n.abs() < 1e11 { n * 1000.0 } else { n };
    let window = std::env::var("WALLET_SIGNATURE_WINDOW_SECONDS").ok().map(|v| js::to_int(&v)).filter(|n| n.is_finite() && *n > 0.0).unwrap_or(30.0);
    if stamp.is_empty() || !n.is_finite() || (crate::session::now_ms() - ms).abs() > window * 1000.0 {
        return Err("stale_timestamp");
    }
    let mut m = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).map_err(|_| "no_secret_configured")?;
    m.update(stamp.as_bytes());
    m.update(raw.as_bytes());
    let want: String = m.finalize().into_bytes().iter().map(|b| format!("{b:02x}")).collect();
    if bool::from(want.as_bytes().ct_eq(sign.as_bytes())) { Ok(()) } else { Err("bad_signature") }
}
/// শূন্য বা বেশি, সর্বোচ্চ দুই দশমিক
fn amount(v: &Value) -> Result<f64, No> {
    const BAD: No = (400, "INVALID_AMOUNT");
    let n = match v {
        Value::Number(n) => n.as_f64().ok_or(BAD)?,
        Value::String(s) => {
            let t = js::trim(s);
            let (a, b) = t.split_once('.').map_or((t, None), |(a, b)| (a, Some(b)));
            let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
            (digits(a) && b.is_none_or(|b| digits(b) && b.len() <= 2)).then(|| t.parse().ok()).flatten().ok_or(BAD)?
        }
        _ => return Err(BAD),
    };
    let n = money::money_round2(n);
    if n.is_finite() && n >= 0.0 { Ok(n) } else { Err(BAD) }
}
struct Player {
    user: i32,
    demo: bool,
    game: Option<String>,
}
struct Ask<'a> {
    provider: &'a str,
    body: &'a Value,
    tx: Option<String>,
    round: Option<String>,
    refers: Option<String>,
    currency: String,
}
fn field(b: &Value, keys: &[&str]) -> Option<String> {
    keys.iter().map(|k| &b[*k]).find(|v| js::truthy(v)).map(js::string)
}
impl Ask<'_> {
    /// প্রোভাইডার কোন ইউজারের কথা বলছে: গেমের টোকেন, নইলে (জয়/ফেরতে) এই প্রোভাইডারেরই আগের বাজি। বডির user_id একা কখনো যথেষ্ট নয়।
    async fn player(&self, db: &tokio_postgres::Client, settling: bool) -> Result<Player, No> {
        let token = field(self.body, &["session_token", "token"]);
        let owner = if let Some(t) = &token {
            first(
                db,
                "SELECT user_id, mode, game_id::text AS game_id FROM game_sessions WHERE session_token = $1 AND LOWER(provider) = LOWER($2) AND ($3::boolean OR (closed_at IS NULL AND expires_at > NOW()))",
                &[t, &self.provider, &settling],
            )
            .await
            .ok_or(LOST)?
        } else if settling && (self.refers.is_some() || self.round.is_some()) {
            let l = rows(
                db,
                "SELECT DISTINCT user_id, game_id::text AS game_id FROM provider_transactions WHERE provider = $1 AND type = 'bet' AND CASE WHEN $2::text IS NOT NULL THEN provider_tx_id = $2 ELSE round_id = $3 END LIMIT 2",
                &[&self.provider, &self.refers, &self.round],
            )
            .await
            .ok_or(LOST)?;
            if l.iter().any(|r| r["user_id"] != l[0]["user_id"]) { Value::Null } else { l.into_iter().next().unwrap_or_default() }
        } else {
            Value::Null
        };
        const BAD: No = (401, "SESSION_INVALID");
        let user = owner["user_id"].as_i64().ok_or(BAD)? as i32;
        let said = &self.body["user_id"];
        if js::truthy(said) && js::string(said) != user.to_string() {
            return Err(BAD);
        }
        Ok(Player { user, demo: owner["mode"] == "demo", game: field(&owner, &["game_id"]).or_else(|| field(self.body, &["game_id"])) })
    }
}
fn dec(v: &Value) -> Result<f64, No> {
    v.as_f64().or_else(|| v.as_str()?.parse().ok()).ok_or(LOST)
}
const OLD: &str = "SELECT id::bigint AS id, user_id, type, amount, currency, balance_after, status, round_id, created_at FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2";
/// টাকা নড়া (services/wallet/index.js applyMutation)। একই নম্বর আবার এলে আগের ফল। ফেরত: (ব্যালেন্স, আগেই হয়েছে)
async fn change(pool: &Arc<Db>, a: &Ask<'_>, p: &Player, kind: &'static str, amt: f64, refund: Option<i64>, round: Option<&str>) -> Result<(f64, bool), No> {
    let tx_id = a.tx.as_deref().ok_or((400, "MISSING_TX_ID"))?;
    let mut db = pool.get().await.ok_or(LOST)?;
    let seen = first(&**db, OLD, &[&a.provider, &tx_id]).await.ok_or(LOST)?;
    if seen.is_object() {
        return Ok((dec(&seen["balance_after"])?, true));
    }
    let column = if p.demo { "demo_balance" } else { "coins" };
    let delta = if kind == "bet" { -amt } else { amt };
    let raced = 'work: {
        let tx = db.transaction().await.noted().ok_or(LOST)?;
        let u = first(&*tx, &format!("SELECT {column} AS balance FROM users WHERE id = $1 FOR UPDATE"), &[&p.user]).await.ok_or(LOST)?;
        if u.is_null() {
            return Err((404, "USER_NOT_FOUND"));
        }
        let before = dec(&u["balance"])?;
        // একই বাজির দ্বিতীয় ফেরত (অন্য নম্বরে) আটকায়
        if let Some(id) = refund {
            let n = tx.execute("UPDATE provider_transactions SET status = 'rolled_back' WHERE id::bigint = $1 AND user_id = $2 AND type = 'bet' AND status = 'completed'", &[&id, &p.user]).await.noted().ok_or(LOST)?;
            if n != 1 {
                return Ok((before, true));
            }
        }
        if kind == "bet" && before < amt {
            return Err((400, "INSUFFICIENT_FUNDS"));
        }
        let after = money::money_round2(before + delta);
        let n = |v: f64| js::num_str(v);
        let made = tx
            .execute(
                "INSERT INTO provider_transactions (provider, provider_tx_id, round_id, user_id, game_id, type, amount, currency, balance_before, balance_after, status, raw_payload)
                 VALUES ($1, $2, $3, $4, $5, $6, $7::text::numeric, $8, $9::text::numeric, $10::text::numeric, 'completed', $11)",
                &[&a.provider, &tx_id, &round, &p.user, &p.game, &kind, &n(amt), &a.currency, &n(before), &n(after), &a.body],
            )
            .await;
        if let Err(e) = made {
            if e.code() == Some(&tokio_postgres::error::SqlState::UNIQUE_VIOLATION) {
                tx.rollback().await.noted().ok_or(LOST)?;
                break 'work true;
            }
            eprintln!("[providerWallet] {}: {e:?}", a.provider);
            return Err(LOST);
        }
        tx.execute(&format!("UPDATE users SET {column} = $1::text::numeric WHERE id = $2"), &[&n(after), &p.user]).await.noted().ok_or(LOST)?;
        let game = p.game.as_deref().unwrap_or("");
        let (ledger, word) = match kind {
            "bet" => ("casino_bet", "বাজি"),
            "win" => ("game_play", "জয়"),
            _ => ("casino_rollback", "বাজি ফেরত"),
        };
        let says = format!("{} {game} {word}", a.provider);
        if p.demo {
            tx.execute("INSERT INTO demo_transactions (user_id, category, type, amount, description) VALUES ($1, 'casino', $2, $3::text::numeric, $4)", &[&p.user, &if kind == "bet" { "bet" } else { "win" }, &n(amt), &says]).await.noted().ok_or(LOST)?;
        } else {
            tx.execute("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::text::numeric, $3, $4)", &[&p.user, &n(delta), &ledger, &says]).await.noted().ok_or(LOST)?;
        }
        tx.commit().await.noted().ok_or(LOST)?;
        if !p.demo && (kind == "win" || (kind == "bet" && amt > 0.0)) {
            let mut v = json!({ "kind": kind, "userId": p.user, "provider": a.provider, "gameId": p.game, "amount": js::num(amt) });
            if kind == "bet" { v["providerTxId"] = tx_id.into() } else { v["roundId"] = round.into() }
            crate::queue::add(pool, "provider_wallet_effects", &v, 0).await;
        }
        return Ok((after, false));
    };
    debug_assert!(raced);
    let seen = first(&**db, OLD, &[&a.provider, &tx_id]).await.ok_or(LOST)?;
    if seen.is_object() { Ok((dec(&seen["balance_after"])?, true)) } else { Err(LOST) }
}
async fn balance(db: &tokio_postgres::Client, p: &Player) -> Result<f64, No> {
    let r = first(db, "SELECT coins, demo_balance FROM users WHERE id = $1", &[&p.user]).await.ok_or(LOST)?;
    if r.is_null() { Err((404, "USER_NOT_FOUND")) } else { dec(&r[if p.demo { "demo_balance" } else { "coins" }]) }
}
async fn wallet(pool: &Arc<Db>, provider: &str, deed: &Deed, body: &Value) -> Result<Value, No> {
    let a = Ask { provider, body, tx: field(body, &["tx_id", "transaction_id"]), round: field(body, &["round_id"]), refers: field(body, &["reference_tx_id", "original_tx_id"]), currency: field(body, &["currency"]).unwrap_or_else(|| "BDT".into()) };
    let db = pool.get().await.ok_or(LOST)?;
    let moved = |(b, twice): (f64, bool)| json!({ "success": true, "balance": js::num(b), "currency": a.currency, "transaction_id": a.tx, "duplicate": twice });
    let needs = || a.tx.is_some().then_some(()).ok_or((400, "MISSING_TX_ID"));
    Ok(match deed {
        Deed::Look(id) => {
            let mut r = first(&**db, OLD, &[&provider, id]).await.ok_or(LOST)?;
            if r.is_null() {
                return Err((404, "TX_NOT_FOUND"));
            }
            crate::admin::stamps(&mut r);
            json!({ "success": true, "transaction_id": id, "type": r["type"], "amount": js::num(dec(&r["amount"])?), "currency": r["currency"], "balance_after": js::num(dec(&r["balance_after"])?), "status": r["status"], "created_at": r["created_at"] })
        }
        Deed::Activate => {
            let p = a.player(&db, false).await?;
            let mut r = first(&**db, "UPDATE users SET provider_wallet_activated = true, provider_wallet_activated_at = COALESCE(provider_wallet_activated_at, NOW()) WHERE id = $1 RETURNING provider_wallet_activated AS a, provider_wallet_activated_at AS at", &[&p.user]).await.ok_or(LOST)?;
            if r.is_null() {
                return Err((404, "USER_NOT_FOUND"));
            }
            crate::admin::stamps(&mut r);
            json!({ "success": true, "user_id": p.user, "activated": r["a"], "activated_at": r["at"] })
        }
        Deed::Balance => {
            let p = a.player(&db, false).await?;
            json!({ "success": true, "balance": js::num(balance(&db, &p).await?), "currency": a.currency })
        }
        Deed::Bet | Deed::Win => {
            needs()?;
            let bet = *deed == Deed::Bet;
            let p = a.player(&db, !bet).await?;
            drop(db);
            let amt = amount(&body["amount"])?;
            moved(change(pool, &a, &p, if bet { "bet" } else { "win" }, amt, None, a.round.as_deref()).await?)
        }
        Deed::Rollback => {
            needs()?;
            let p = a.player(&db, true).await?;
            let seen = first(&**db, OLD, &[&provider, &a.tx]).await.ok_or(LOST)?;
            if seen.is_object() {
                return Ok(moved((dec(&seen["balance_after"])?, true)));
            }
            let first_bet = if a.refers.is_some() {
                first(&**db, OLD, &[&provider, &a.refers]).await.ok_or(LOST)?
            } else if a.round.is_some() {
                let l = rows(&**db, "SELECT id::bigint AS id, user_id, type, amount, status, round_id FROM provider_transactions WHERE provider = $1 AND round_id = $2 AND type = 'bet' AND user_id = $3 ORDER BY id ASC", &[&provider, &a.round, &p.user]).await.ok_or(LOST)?;
                l.iter().find(|r| r["status"] == "completed").or(l.first()).cloned().unwrap_or_default()
            } else {
                Value::Null
            };
            if first_bet.is_null() {
                return Ok(moved((balance(&db, &p).await?, false)));
            }
            if first_bet["type"] != "bet" || first_bet["user_id"].as_i64() != Some(i64::from(p.user)) {
                return Err((404, "TX_NOT_FOUND"));
            }
            if first_bet["status"] == "rolled_back" {
                return Ok(moved((balance(&db, &p).await?, true)));
            }
            let id = dec(&first_bet["id"])? as i64;
            let round = a.round.clone().or_else(|| field(&first_bet, &["round_id"]));
            drop(db);
            moved(change(pool, &a, &p, "rollback", dec(&first_bet["amount"])?, Some(id), round.as_deref()).await?)
        }
    })
}

impl Reads {
    async fn sheet_for(&self, h: &hyper::HeaderMap) -> (u16, String) {
        let given = h.get("x-metrics-token").and_then(|v| v.to_str().ok()).unwrap_or("");
        let own = std::env::var("METRICS_TOKEN").unwrap_or_default();
        let mut good = !own.is_empty() && !given.is_empty() && bool::from(Sha256::digest(given.as_bytes()).ct_eq(&Sha256::digest(own.as_bytes())));
        if !good {
            let who = async {
                let db = self.db.get().await?;
                let s = self.sessions.load(h, &db).await?;
                let Some(u) = s.as_ref().and_then(|s| s.user.as_ref()) else { return Some(false) };
                Some(first(&**db, "SELECT role = 'admin' AND NOT COALESCE(is_banned, false) AND deleted_at IS NULL AS ok FROM users WHERE id = $1", &[&u.id]).await?["ok"] == true)
            };
            match who.await {
                Some(yes) => good = yes,
                None => return (500, "Metrics access check failed.".into()),
            }
        }
        if good { (200, sheet(&self.jobs).await) } else { (401, "Unauthorized — admin session অথবা বৈধ X-Metrics-Token প্রয়োজন।".into()) }
    }

    /// body None = সীমার চেয়ে বড়
    pub async fn machine(&self, door: Door, req: &Parts, body: Option<&[u8]>, ip: IpAddr, peer: IpAddr) -> Response<Body> {
        static REPORTS: LazyLock<Counter> = LazyLock::new(Counter::default);
        static CALLS: LazyLock<Mutex<HashMap<String, (u32, Instant)>>> = LazyLock::new(Mutex::default);
        const MINUTE: Duration = Duration::from_secs(60);
        let h = &req.headers;
        let plain = |status: u16, kind: &'static str, text: String| {
            let quota = self.general.hit(Who::ip(ip), &GUEST).unwrap_or((0, 60));
            let r = Reply { status: StatusCode::from_u16(status).unwrap_or(StatusCode::OK), content_type: kind, cache: None, ..Reply::json(text.into()) };
            self.reply(h, r, crate::assets::accepted(h).flatten(), None, (&GUEST, quota)).unwrap_or_else(|| crate::shield::empty(StatusCode::INTERNAL_SERVER_ERROR, false))
        };
        const JSON: &str = "application/json; charset=utf-8";
        const TEXT: &str = "text/plain; charset=utf-8";
        let said = |(status, v): (u16, Value)| plain(status, JSON, v.to_string());
        let parsed = || -> Option<Value> {
            let kind = h.get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("");
            let b = body?;
            Some(if b.is_empty() { json!({}) } else { crate::desk::Fields::read(kind, b)?.whole() })
        };
        match door {
            // শুধু প্রসেস জীবিত কি না; ডাটাবেস বন্ধ থাকলেও ২০০
            Door::Health => said((200, json!({ "status": "ok", "uptime": crate::watch::STARTED.elapsed().as_secs() }))),
            Door::Ready => {
                let wait = std::env::var("READY_TIMEOUT_MS").ok().map(|v| js::to_int(&v)).filter(|n| *n > 0.0).unwrap_or(1500.0);
                let ask = async { self.jobs.get().await?.simple_query("SELECT 1").await.noted() };
                let up = tokio::time::timeout(Duration::from_millis(wait as u64), ask).await.ok().flatten().is_some();
                said(if up { (200, json!({ "status": "ready" })) } else { (503, json!({ "status": "not_ready" })) })
            }
            Door::Metrics => {
                let (status, text) = self.sheet_for(h).await;
                plain(status, if status == 200 { "text/plain; version=0.0.4; charset=utf-8" } else { TEXT }, text)
            }
            Door::Csp => {
                if REPORTS.hit(Who::ip(ip), &Limit { max: 60, window: MINUTE }).is_some() {
                    violation(body.unwrap_or(b""));
                }
                crate::shield::empty(StatusCode::NO_CONTENT, false)
            }
            Door::Feed => {
                if self.api.hit(Who::ip(ip), &API).is_none() {
                    let why = self.texts.get(false).map(|t| t.get("api_rate_limited_soft")).unwrap_or_default();
                    return said((429, json!({ "success": false, "error": why })));
                }
                let Some(v) = parsed() else { return said(refused(body.is_none())) };
                said(crate::feed::take(&self.jobs, req, &v).await)
            }
            Door::Wallet(provider, deed) => {
                let no = |(status, code): No| said((status, json!({ "success": false, "error": code })));
                let on = match self.jobs.get().await {
                    Some(db) => self.switches(&db).await.is_some_and(|s| s.features.get("provider_wallet") == Some(&true)),
                    None => return no(LOST),
                };
                if !on {
                    let why = self.texts.get(false).map(|t| t.get("feature_currently_disabled")).unwrap_or_default();
                    return said((403, json!({ "ok": false, "success": false, "error": why, "message": why })));
                }
                let busy = CALLS.lock().is_ok_and(|mut m| {
                    if m.len() > 10_000 {
                        m.retain(|_, c| c.1.elapsed() < MINUTE);
                    }
                    let c = m.entry(format!("{provider}:{ip}")).or_insert((0, Instant::now()));
                    if c.1.elapsed() >= MINUTE {
                        *c = (0, Instant::now());
                    }
                    c.0 += 1;
                    c.0 > 1200
                });
                if busy {
                    return no((429, "RATE_LIMITED"));
                }
                if provider.is_empty() || provider.len() > 64 || provider.starts_with('-') || !provider.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
                    return no((400, "INVALID_PROVIDER"));
                }
                if !allowed(&provider, [ip, peer], self.production) {
                    eprintln!("[providerAuth] {provider}: allow-list-এর বাইরের IP প্রত্যাখ্যাত");
                    return no((403, "IP_NOT_ALLOWED"));
                }
                let v = match parsed() {
                    Some(v) => v,
                    None if matches!(deed, Deed::Look(_)) => json!({}),
                    None => return said(refused(body.is_none())),
                };
                let part = |header: &str, key: &str| h.get(header).and_then(|v| v.to_str().ok()).filter(|s| !s.is_empty()).map(String::from).or_else(|| field(&v, &[key])).unwrap_or_default();
                // সই শুধু JSON বডির ওপর; ফর্ম হলে মূল লেখা ধরা হয় না, তাই মেলে না
                let json_kind = h.get("content-type").and_then(|v| v.to_str().ok()).is_some_and(|k| k.to_lowercase().starts_with("application/json"));
                let raw = body.filter(|_| json_kind).map(|b| String::from_utf8_lossy(b).into_owned()).unwrap_or_default();
                if let Err(why) = signed(&provider, &part("x-timestamp", "timestamp"), &part("x-signature", "signature"), &raw) {
                    eprintln!("[providerAuth] {provider}: স্বাক্ষর যাচাই ব্যর্থ ({why})");
                    return no((401, "INVALID_SIGNATURE"));
                }
                match wallet(&self.jobs, &provider, &deed, &v).await {
                    Ok(v) => said((200, v)),
                    Err(e) => no(e),
                }
            }
        }
    }
}
/// বডি বড় বা ভাঙা (app.js-এর শেষ ভুল-ধরা)
fn refused(big: bool) -> (u16, Value) {
    let (status, why) = if big { (413, "রিকোয়েস্টের আকার অনুমোদিত সীমার চেয়ে বড়।") } else { (400, "রিকোয়েস্টটি সঠিক ফরম্যাটে নেই।") };
    (status, json!({ "success": false, "message": why }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doors() {
        assert_eq!(Door::find(&Method::POST, "/provider/x/bet"), Some(Door::Wallet("x".into(), Deed::Bet)));
        assert_eq!(Door::find(&Method::GET, "/provider/x/transaction/a%2Fb"), Some(Door::Wallet("x".into(), Deed::Look("a/b".into()))));
        assert!(Door::find(&Method::GET, "/provider/x/bet").is_none() && Door::find(&Method::POST, "/health").is_none() && Door::find(&Method::POST, "/provider/x/y").is_none());
        assert_eq!(route("/matches/12/bet/ABCDEFGHIJKLMNOPQR"), "/matches/:id/bet/:id");
    }
    #[test]
    fn amounts() {
        assert_eq!(amount(&json!(" 12.5 ")), Ok(12.5));
        assert_eq!(amount(&json!(0)), Ok(0.0));
        for bad in [json!("1.234"), json!("-1"), json!(-1), json!(null), json!("1e3"), json!("")] {
            assert!(amount(&bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn signing() {
        std::env::set_var("PROVIDER_T_1_SECRET", "s");
        let now = (crate::session::now_ms() / 1000.0).floor() as i64;
        let mut m = Hmac::<Sha256>::new_from_slice(b"s").unwrap();
        m.update(format!("{now}{{}}").as_bytes());
        let sign: String = m.finalize().into_bytes().iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(signed("t-1", &now.to_string(), &sign, "{}"), Ok(()));
        assert_eq!(signed("t-1", &now.to_string(), &sign, "{ }"), Err("bad_signature"));
        assert_eq!(signed("t-1", &(now - 60).to_string(), &sign, "{}"), Err("stale_timestamp"));
        assert_eq!(signed("t-2", &now.to_string(), &sign, "{}"), Err("no_secret_configured"));
    }
}
