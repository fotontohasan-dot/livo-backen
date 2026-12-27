//! বাইরের সেবায় কল: সময়সীমা, সার্কিট ব্রেকার, শেষ অবস্থা লেখা ও নিজে সাসপেন্ড
//! (utils/integrationHttp.js, services/circuitBreaker.js, services/integrationStatus.js, services/autoSuspend.js)। আবার চেষ্টা নেই।
use regex_lite::Regex;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::db::{Db, Noted};
use crate::web::Call;

/// কল হয়নি বা উত্তর আসেনি
#[derive(Clone, Debug)]
pub struct Fault {
    /// TIMEOUT আর CIRCUIT_OPEN; বাকিটা নেটওয়ার্কের ভুল, কোড ছাড়া
    pub code: &'static str,
    pub text: String,
}
pub struct How<'a> {
    pub name: &'a str,
    /// টাকার কল ব্রেকারে পড়ে না
    pub breaker: bool,
    pub wait_ms: u64,
}

fn number(k: &str) -> Option<f64> {
    std::env::var(k).ok()?.trim().parse::<f64>().ok().filter(|n| n.is_finite() && *n > 0.0)
}
fn on(k: &str) -> bool {
    std::env::var(k).map_or(true, |v| !v.eq_ignore_ascii_case("false"))
}

struct Rules {
    failures: u32,
    rate: f64,
    window: Duration,
    least: usize,
    reset: Duration,
    probes: u32,
}
impl Rules {
    fn of(name: &str) -> Rules {
        let own: String = name.to_uppercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        let pick = |k: &str, usual: f64| number(&format!("BREAKER_{own}_{k}")).or_else(|| number(&format!("BREAKER_{k}"))).unwrap_or(usual);
        Rules {
            failures: pick("FAILURE_THRESHOLD", 5.0) as u32,
            rate: pick("ERROR_RATE", 0.5).min(1.0),
            window: Duration::from_millis(pick("WINDOW_MS", 30_000.0) as u64),
            least: pick("MIN_REQUESTS", 10.0) as usize,
            reset: Duration::from_millis(pick("RESET_TIMEOUT_MS", 30_000.0) as u64),
            probes: pick("HALF_OPEN_MAX", 1.0) as u32,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Closed,
    Open(Instant),
    Half,
}
struct Breaker {
    rules: Rules,
    state: State,
    row: u32,
    seen: VecDeque<(Instant, bool)>,
    busy: u32,
    /// শেষ কখন অবস্থা বদলেছে
    moved: Option<i64>,
    /// শেষ ব্যর্থতার লেখা
    last: Option<String>,
}
impl Breaker {
    fn new(rules: Rules) -> Breaker {
        Breaker { rules, state: State::Closed, row: 0, seen: VecDeque::new(), busy: 0, moved: None, last: None }
    }
    fn go(&mut self, to: State) {
        self.state = to;
        self.moved = Some(crate::session::now_ms() as i64);
    }
    /// কল করা যাবে কি না; Some(true) = বন্ধ থাকার পর যাচাইয়ের কল
    fn enter(&mut self, now: Instant) -> Option<bool> {
        if let State::Open(at) = self.state {
            if now.duration_since(at) < self.rules.reset {
                return None;
            }
            self.go(State::Half);
            self.busy = 0;
        }
        if self.state != State::Half {
            return Some(false);
        }
        (self.busy < self.rules.probes).then(|| {
            self.busy += 1;
            true
        })
    }
    /// ফল লেখা; এই ফলেই বন্ধ হলে কারণ
    fn leave(&mut self, now: Instant, ok: bool, probe: bool) -> Option<String> {
        if probe {
            self.busy = self.busy.saturating_sub(1);
        }
        self.seen.push_back((now, ok));
        while self.seen.front().is_some_and(|(at, _)| now.duration_since(*at) > self.rules.window) {
            self.seen.pop_front();
        }
        self.row = if ok { 0 } else { self.row + 1 };
        let why = match self.state {
            State::Half if ok => {
                self.go(State::Closed);
                self.row = 0;
                self.seen.clear();
                None
            }
            State::Half => Some("probe failed".to_string()),
            State::Closed if !ok => {
                let failed = self.seen.iter().filter(|(_, ok)| !ok).count();
                let rate = failed as f64 / self.seen.len() as f64;
                if self.row >= self.rules.failures {
                    Some(format!("consecutive failures {}", self.row))
                } else if self.seen.len() >= self.rules.least && rate >= self.rules.rate {
                    Some(format!("error rate {}% over {} calls", (rate * 100.0).round(), self.seen.len()))
                } else {
                    None
                }
            }
            _ => None,
        };
        if why.is_some() {
            self.go(State::Open(now));
        }
        why
    }
}
static BREAKERS: LazyLock<Mutex<HashMap<String, Breaker>>> = LazyLock::new(Mutex::default);

/// সব ব্রেকারের এখনকার অবস্থা (services/circuitBreaker.js snapshot)
pub fn breakers() -> Vec<Value> {
    let Ok(all) = BREAKERS.lock() else { return Vec::new() };
    all.iter()
        .map(|(name, b)| {
            let state = match b.state {
                State::Closed => "closed",
                State::Open(_) => "open",
                State::Half => "half_open",
            };
            json!({ "name": name, "state": state, "consecutiveFailures": b.row, "windowCalls": b.seen.len(), "lastStateChangeAt": b.moved.map(crate::admin::js_date), "lastFailureMessage": b.last })
        })
        .collect()
}

/// প্রক্সি দিয়ে যাবে কি না (utils/providerProxy.js inScope)
pub fn proxy(name: &str) -> Option<String> {
    let url = std::env::var("PROVIDER_PROXY_URL").ok().filter(|v| !v.is_empty())?;
    let scope = std::env::var("PROVIDER_PROXY_SCOPE").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "casino:,live-casino,wallet:live-casino".into());
    scope.split(',').map(str::trim).filter(|s| !s.is_empty()).any(|s| if s.ends_with(':') { name.starts_with(s) } else { name == s }).then_some(url)
}

/// (HTTP অবস্থা, বডি); 5xx আর 429 ব্যর্থতা হিসেবে গোনা হয়, কিন্তু উত্তর ফেরত যায়
/// BREAKER_<NAME>_TIMEOUT_MS, নইলে BREAKER_TIMEOUT_MS, নইলে ৫ সেকেন্ড
pub fn wait_ms(name: &str) -> u64 {
    [format!("BREAKER_{}_TIMEOUT_MS", name.to_uppercase()), "BREAKER_TIMEOUT_MS".into()].iter().find_map(|k| number(k).filter(|n| *n > 0.0)).unwrap_or(5000.0) as u64
}
pub async fn call(db: &Arc<Db>, how: How<'_>, c: Call) -> Result<(u16, Vec<u8>), Fault> {
    let way = proxy(how.name);
    let name = how.name.to_string();
    // কারণ লগে; ঠিকানা বা চাবি তাতে থাকে না
    let work = async move {
        c.send(way).await.map_err(|e| {
            eprintln!("[vendor] {name}: {e}");
            "fetch failed".to_string()
        })
    };
    guarded(db, how, work).await
}
/// সময়সীমা, সার্কিট ব্রেকার ও অবস্থা লেখাসহ বাইরের একটা কাজ
pub async fn guarded(db: &Arc<Db>, how: How<'_>, work: impl std::future::Future<Output = Result<(u16, Vec<u8>), String>>) -> Result<(u16, Vec<u8>), Fault> {
    let name = how.name.to_string();
    let mut probe = false;
    if how.breaker {
        let gate = BREAKERS.lock().map_or(Some(false), |mut b| b.entry(name.clone()).or_insert_with(|| Breaker::new(Rules::of(&name))).enter(Instant::now()));
        match gate {
            Some(p) => probe = p,
            None => return Err(Fault { code: "CIRCUIT_OPEN", text: format!("{name}: circuit open — সার্ভিস সাময়িকভাবে বন্ধ, কিছুক্ষণ পরে আবার চেষ্টা করুন") }),
        }
    }
    let out = match tokio::time::timeout(Duration::from_millis(how.wait_ms), work).await {
        Ok(Ok(r)) => Ok(r),
        Ok(Err(text)) => Err(Fault { code: "", text }),
        Err(_) if how.breaker => Err(Fault { code: "CIRCUIT_TIMEOUT", text: format!("{name}: {}ms-এর মধ্যে সাড়া আসেনি (timeout)", how.wait_ms) }),
        Err(_) => Err(Fault { code: "TIMEOUT", text: format!("গেটওয়ে {}ms-এর মধ্যে সাড়া দেয়নি (timeout)", how.wait_ms) }),
    };
    let status = out.as_ref().map(|r| r.0).ok();
    let down = status.is_none_or(|s| s >= 500 || s == 429);
    let tripped = if how.breaker { BREAKERS.lock().ok().and_then(|mut b| b.get_mut(&name)?.leave(Instant::now(), !down, probe)) } else { None };
    let error = match &out {
        Ok((s, _)) if (200..300).contains(s) => None,
        Ok((s, _)) => Some(format!("HTTP {s}")),
        Err(f) => Some(f.text.clone()),
    };
    if let (true, Some(e), Ok(mut b)) = (down, &error, BREAKERS.lock()) {
        if let Some(b) = b.get_mut(&name) {
            b.last = Some(clean(e));
        }
    }
    let db = db.clone();
    // লেখার জন্য কেউ অপেক্ষা করে না
    tokio::spawn(async move {
        note(&db, &name, error.as_deref()).await;
        if let Some(s) = status.filter(|s| matches!(s, 401 | 403)) {
            refused(&db, &name, s).await;
        }
        if let Some(why) = tripped {
            eprintln!("[circuit:{name}] -> open ({why})");
            if suspendable(&name) && on("AUTO_SUSPEND_ENABLED") && on("AUTO_SUSPEND_ON_BREAKER_OPEN") {
                suspend(&db, &name, "breaker_open", &format!("circuit breaker open ({why})")).await;
            }
        }
        if down || error.is_none() {
            outcome(&db, &name, !down, status == Some(429)).await;
        }
    });
    out
}

type Said = HashMap<String, (bool, Instant)>;
static SAID: LazyLock<Mutex<Said>> = LazyLock::new(Mutex::default);
static REFUSED: LazyLock<Mutex<HashMap<String, Instant>>> = LazyLock::new(Mutex::default);
fn every(k: &str, usual: u64) -> Duration {
    Duration::from_millis(std::env::var(k).ok().and_then(|v| v.trim().parse().ok()).unwrap_or(usual))
}

/// শেষ সফল বা ব্যর্থ সময়; একই অবস্থা বারবার নয়
pub async fn note(db: &Db, name: &str, error: Option<&str>) {
    let ok = error.is_none();
    let quiet = if ok { every("INTEGRATION_STATUS_SUCCESS_THROTTLE_MS", 30_000) } else { every("INTEGRATION_STATUS_ERROR_THROTTLE_MS", 5000) };
    {
        let Ok(mut said) = SAID.lock() else { return };
        if said.get(name).is_some_and(|(was, at)| *was == ok && at.elapsed() < quiet) {
            return;
        }
        said.insert(name.into(), (ok, Instant::now()));
    }
    let Some(db) = db.get().await else { return };
    match error {
        None => db
            .execute("INSERT INTO integration_status (name, last_success_at, success_count, updated_at) VALUES ($1, NOW(), 1, NOW()) ON CONFLICT (name) DO UPDATE SET last_success_at = NOW(), success_count = integration_status.success_count + 1, updated_at = NOW()", &[&name])
            .await
            .noted(),
        Some(e) => db
            .execute(
                "INSERT INTO integration_status (name, last_error_at, last_error_message, error_count, updated_at) VALUES ($1, NOW(), $2, 1, NOW())
                 ON CONFLICT (name) DO UPDATE SET last_error_at = NOW(), last_error_message = $2, error_count = integration_status.error_count + 1, updated_at = NOW()",
                &[&name, &clean(e)],
            )
            .await
            .noted(),
    };
}
async fn refused(db: &Db, name: &str, status: u16) {
    {
        let Ok(mut r) = REFUSED.lock() else { return };
        if r.get(name).is_some_and(|at| at.elapsed() < every("INTEGRATION_STATUS_ERROR_THROTTLE_MS", 5000)) {
            return;
        }
        r.insert(name.into(), Instant::now());
    }
    let Some(db) = db.get().await else { return };
    db.execute(
        "INSERT INTO integration_status (name, last_auth_error_at, last_auth_error_status, auth_error_count, updated_at) VALUES ($1, NOW(), $2::int, 1, NOW())
         ON CONFLICT (name) DO UPDATE SET last_auth_error_at = NOW(), last_auth_error_status = $2::int, auth_error_count = integration_status.auth_error_count + 1, updated_at = NOW()",
        &[&name, &i32::from(status)],
    )
    .await
    .noted();
}

#[allow(clippy::expect_used)]
fn rule(s: &str) -> Regex {
    Regex::new(s).expect("নিয়মটা কোডেই লেখা, পরীক্ষায় দেখা")
}
static HIDE: LazyLock<[(Regex, &str); 5]> = LazyLock::new(|| {
    [
        (rule(r#"(?i)\b[a-z][a-z0-9+.-]*://[^\s"'<>)]+"#), "[url]"),
        (rule(r"\b[0-9]{6,}:[A-Za-z0-9_-]{20,}\b"), "[redacted]"),
        (rule(r"(?i)\b(Bearer|Basic)\s+[A-Za-z0-9._~+/=-]+"), "$1 [redacted]"),
        (rule(r#"(?i)\b(api[_-]?key|apikey|key|token|secret|password|passwd|pass|sign|signature|authorization|store_passwd)\b\s*[=:]\s*["']?[^\s&"',;]+"#), "$1=[redacted]"),
        (rule(r"\b[A-Za-z0-9_-]{24,}\b"), "[redacted]"),
    ]
});
/// ভুলের লেখা থেকে গোপন মান সরানো, ২০০ অক্ষর পর্যন্ত (sanitizeError)
pub fn clean(text: &str) -> String {
    let mut s = text.to_string();
    for (k, v) in std::env::vars_os() {
        let (Some(k), Some(v)) = (k.to_str(), v.to_str()) else { continue };
        let k = k.to_uppercase();
        if v.len() >= 6 && !matches!(k.as_str(), "PUBLIC_APP_URL" | "CANONICAL_HOST") && ["SECRET", "PASS", "TOKEN", "KEY", "PRIVATE", "SIGN", "DSN", "URL"].iter().any(|w| k.contains(w)) {
            s = s.replace(v, "[redacted]");
        }
    }
    for (r, to) in HIDE.iter() {
        s = r.replace_all(&s, *to).into_owned();
    }
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() > 200 { s.chars().take(199).chain(['…']).collect() } else { s }
}

/// টাকা আর ওয়ালেট কখনো নিজে বন্ধ হয় না
pub fn suspendable(name: &str) -> bool {
    name.starts_with("sports:") || name.starts_with("casino:") || name == "sms" || name == "email"
}
#[derive(Default)]
struct Track {
    row: u32,
    failed: Option<Instant>,
    seen: VecDeque<(Instant, bool)>,
    limited: VecDeque<Instant>,
}
static TRACKS: LazyLock<Mutex<HashMap<String, Track>>> = LazyLock::new(Mutex::default);
impl Track {
    fn add(&mut self, now: Instant, ok: bool, limited: bool) {
        let window = Duration::from_millis(number("AUTO_SUSPEND_WINDOW_MS").unwrap_or(60_000.0) as u64);
        self.seen.push_back((now, ok));
        while self.seen.front().is_some_and(|(at, _)| now.duration_since(*at) > window) {
            self.seen.pop_front();
        }
        if limited {
            self.limited.push_back(now);
        }
        self.limited.retain(|at| now.duration_since(*at) <= window);
        if ok {
            self.row = 0;
        } else {
            let oldest = Duration::from_millis(number("AUTO_SUSPEND_CONSECUTIVE_MAX_AGE_MS").unwrap_or(600_000.0) as u64);
            if self.failed.is_some_and(|at| now.duration_since(at) > oldest) {
                self.row = 0;
            }
            self.row += 1;
            self.failed = Some(now);
        }
    }
    /// বন্ধ করা উচিত হলে (কারণ, বিস্তারিত)
    fn trip(&self) -> Option<(&'static str, String)> {
        let get = |k: &str, usual: f64| number(&format!("AUTO_SUSPEND_{k}")).unwrap_or(usual);
        if f64::from(self.row) >= get("CONSECUTIVE_FAILURES", 5.0) {
            return Some(("consecutive_failures", format!("টানা {}টি ব্যর্থ কল", self.row)));
        }
        let n = self.seen.len() as f64;
        let rate = self.seen.iter().filter(|(_, ok)| !ok).count() as f64 / n;
        if n >= get("MIN_REQUESTS", 10.0) && rate >= get("ERROR_RATE", 0.5).min(1.0) {
            return Some(("error_rate", format!("{n}টি কলের {}% ব্যর্থ", (rate * 100.0).round())));
        }
        (self.limited.len() as f64 >= get("RATE_LIMIT_HITS", 3.0)).then(|| ("rate_limited", format!("{}বার রেট-লিমিট (429)", self.limited.len())))
    }
}

pub async fn outcome(db: &Db, name: &str, ok: bool, limited: bool) {
    if !suspendable(name) {
        return;
    }
    let trip = {
        let Ok(mut all) = TRACKS.lock() else { return };
        let t = all.entry(name.into()).or_default();
        t.add(Instant::now(), ok, limited);
        t.trip()
    };
    let enabled = on("AUTO_SUSPEND_ENABLED");
    let Some(conn) = db.get().await else { return };
    let Some(row) = conn.query_opt("SELECT source FROM integration_suspend WHERE name = $1 AND suspended", &[&name]).await.noted() else { return };
    if let Some(r) = row {
        if r.try_get::<_, Option<String>>(0).ok().flatten().as_deref() != Some("auto") {
            return;
        }
        if !ok {
            conn.execute("UPDATE integration_suspend SET success_streak = 0, updated_at = NOW() WHERE name = $1 AND suspended AND source = 'auto' AND success_streak <> 0", &[&name]).await.noted();
            return;
        }
        let least = number("AUTO_SUSPEND_MIN_SUSPEND_MS").unwrap_or(120_000.0);
        let r = conn
            .query_opt("UPDATE integration_suspend SET success_streak = success_streak + 1, updated_at = NOW() WHERE name = $1 AND suspended AND source = 'auto' RETURNING success_streak, (EXTRACT(EPOCH FROM NOW() - suspended_at) * 1000)::float8", &[&name])
            .await
            .noted()
            .flatten();
        let ready = r.is_some_and(|r| r.try_get::<_, i32>(0).is_ok_and(|n| f64::from(n) >= number("AUTO_SUSPEND_RESUME_SUCCESSES").unwrap_or(3.0)) && r.try_get::<_, f64>(1).is_ok_and(|ms| ms >= least));
        let closed = BREAKERS.lock().map_or(true, |b| b.get(name).is_none_or(|b| b.state == State::Closed));
        if ready && closed && enabled {
            if let Ok(mut all) = TRACKS.lock() {
                all.remove(name);
            }
            let r = conn.query_opt("UPDATE integration_suspend SET suspended = false, resumed_at = NOW(), success_streak = 0, updated_by = NULL, updated_at = NOW() WHERE name = $1 AND suspended AND source = 'auto' RETURNING reason, detail", &[&name]).await.noted().flatten();
            if let Some(r) = r {
                let part = |i: usize, front: &str| r.try_get::<_, Option<String>>(i).ok().flatten().filter(|v| !v.is_empty()).map_or(String::new(), |v| format!("{front}{v}"));
                log(&conn, "INTEGRATION_RESUMED", &format!("{name} — auto{}{}", part(0, "/"), part(1, ": "))).await;
            }
        }
        return;
    }
    drop(conn);
    if let Some((reason, detail)) = trip.filter(|_| !ok && enabled) {
        suspend(db, name, reason, &detail).await;
    }
}
async fn suspend(db: &Db, name: &str, reason: &str, detail: &str) {
    let Some(db) = db.get().await else { return };
    let detail = clean(detail);
    let r = db
        .query_opt(
            "WITH prev AS (SELECT suspended FROM integration_suspend WHERE name = $1)
             INSERT INTO integration_suspend AS s (name, suspended, source, reason, detail, suspended_at, success_streak, suspend_count, updated_by, updated_at) VALUES ($1, true, 'auto', $2, $3, NOW(), 0, 1, NULL, NOW())
             ON CONFLICT (name) DO UPDATE SET suspended = true, source = EXCLUDED.source, reason = EXCLUDED.reason, detail = EXCLUDED.detail, suspended_at = CASE WHEN s.suspended THEN s.suspended_at ELSE NOW() END, success_streak = 0,
               suspend_count = s.suspend_count + CASE WHEN s.suspended THEN 0 ELSE 1 END, updated_by = EXCLUDED.updated_by, updated_at = NOW()
             WHERE NOT (s.suspended AND s.source = 'manual') RETURNING COALESCE((SELECT suspended FROM prev), false)",
            &[&name, &reason, &detail],
        )
        .await
        .noted()
        .flatten();
    if r.is_some_and(|r| r.try_get::<_, bool>(0).is_ok_and(|was| !was)) {
        eprintln!("[auto-suspend] {name} সাসপেন্ড (auto/{reason})");
        log(&db, "INTEGRATION_SUSPENDED", &format!("{name} — auto/{reason}: {detail}")).await;
    }
}
async fn log(db: &tokio_postgres::Client, action: &str, details: &str) {
    db.execute("INSERT INTO admin_logs (admin_username, action_type, details) VALUES ('SYSTEM', $1, $2)", &[&action, &crate::redact::text(details)]).await.noted();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breaker_opens_and_heals() {
        let mut b = Breaker::new(Rules { failures: 3, rate: 0.5, window: Duration::from_secs(30), least: 10, reset: Duration::from_secs(30), probes: 1 });
        let t = Instant::now();
        for i in 0..3 {
            assert_eq!(b.enter(t), Some(false));
            assert_eq!(b.leave(t, false, false).is_some(), i == 2);
        }
        assert_eq!(b.enter(t), None);
        let later = t + Duration::from_secs(31);
        assert_eq!((b.enter(later), b.enter(later)), (Some(true), None));
        assert!(b.leave(later, false, true).is_some());
        let later = later + Duration::from_secs(31);
        assert_eq!(b.enter(later), Some(true));
        assert!(b.leave(later, true, true).is_none());
        assert_eq!((b.state, b.enter(later)), (State::Closed, Some(false)));
    }
    #[test]
    fn suspends_by_rule() {
        let (mut t, now) = (Track::default(), Instant::now());
        for _ in 0..4 {
            t.add(now, false, false);
        }
        assert!(t.trip().is_none());
        t.add(now, false, false);
        assert_eq!(t.trip().map(|r| r.0), Some("consecutive_failures"));
        t.add(now, true, false);
        assert!(t.trip().is_none());
        for _ in 0..3 {
            t.add(now, true, true);
        }
        assert_eq!(t.trip().map(|r| r.0), Some("rate_limited"));
        assert!(suspendable("casino:scorpio") && suspendable("sms") && !suspendable("wallet:live-casino") && !suspendable("payment:x"));
    }
    #[test]
    fn hides_secrets() {
        assert_eq!(clean("GET https://a.test/x?key=1  failed\n token=abc"), "GET [url] failed token=[redacted]");
        assert_eq!(clean("Bearer abc.def x"), "Bearer [redacted] x");
        assert_eq!(clean(&"ক ".repeat(200)).chars().count(), 200);
    }
}
