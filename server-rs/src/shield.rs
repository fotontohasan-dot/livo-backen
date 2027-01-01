//! আক্রমণ চেনা, স্ট্রাইক গোনা ও ঠিকানা ব্লক করা (আগে services/securityShield.js ও middleware/edgeFirewall.js)। নিয়ম ও সংখ্যা একই।
//!
//! ব্লকের তালিকা ডাটাবেসে থাকে (firewall_bans, ip_rules), তাই রিস্টার্টে বা অন্য কপিতেও চলে। টাকার কলব্যাক কখনো ব্লক হয় না।
use hyper::header::{self, HeaderValue};
use hyper::{Request, Response, StatusCode};
use regex_lite::Regex;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::sync::{Arc, LazyLock, Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant};

use crate::db::{Db, Noted};
use crate::guard::Rule;
use crate::wire::{self, html, Letter};
use crate::{full, Body};

const WINDOW: Duration = Duration::from_secs(600);
const STEPS: [u64; 4] = [1800, 6 * 3600, 24 * 3600, 7 * 24 * 3600];
const REFRESH: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Weight {
    Low,
    Medium,
    High,
    Critical,
}
impl Weight {
    fn name(self) -> &'static str {
        match self {
            Weight::Low => "low",
            Weight::Medium => "medium",
            Weight::High => "high",
            Weight::Critical => "critical",
        }
    }
    pub fn of(name: &str) -> Weight {
        match name {
            "medium" => Weight::Medium,
            "high" => Weight::High,
            "critical" => Weight::Critical,
            _ => Weight::Low,
        }
    }
}

#[derive(Default)]
struct Lists {
    /// ঠিকানা → (কখন পর্যন্ত, কতবার)
    bans: HashMap<IpAddr, (f64, i32)>,
    always: HashSet<IpAddr>,
    trusted: HashSet<IpAddr>,
}
static LISTS: LazyLock<RwLock<Lists>> = LazyLock::new(RwLock::default);
static STRIKES: LazyLock<Mutex<HashMap<(IpAddr, bool), (u32, Instant)>>> = LazyLock::new(Mutex::default);
static ALERTED: LazyLock<Mutex<HashMap<IpAddr, Instant>>> = LazyLock::new(Mutex::default);
static POOL: OnceLock<Arc<Db>> = OnceLock::new();

struct Setup {
    on: bool,
    bans: bool,
    urls: bool,
    limit: u32,
    own: Vec<Rule>,
}
static SETUP: LazyLock<Setup> = LazyLock::new(|| {
    let v = |k: &str| std::env::var(k).unwrap_or_default();
    Setup {
        on: v("FIREWALL_ENABLED") != "false",
        bans: if v("FIREWALL_BAN_ENABLED").is_empty() { v("NODE_ENV") != "test" } else { v("FIREWALL_BAN_ENABLED") == "true" },
        urls: v("FIREWALL_URL_SCAN") != "false",
        limit: v("FIREWALL_STRIKE_LIMIT").trim().parse().ok().filter(|n| *n > 0).unwrap_or(10),
        own: v("FIREWALL_TRUSTED_IPS").split([',', ' ', '\n']).filter_map(|p| Rule::list(p)).flatten().collect(),
    }
});

/// ডাটাবেসের তালিকা নিয়মিত পড়া
pub fn start(pool: Arc<Db>) {
    if POOL.set(pool.clone()).is_err() || !SETUP.on {
        return;
    }
    tokio::spawn(async move {
        loop {
            refresh(&pool).await;
            tokio::time::sleep(REFRESH).await;
        }
    });
}
pub fn ready() -> bool {
    POOL.get().is_some()
}
async fn refresh(pool: &Db) -> Option<()> {
    let db = pool.get().await?;
    let bans = db.query("SELECT ip, EXTRACT(EPOCH FROM until)::float8 * 1000, offenses FROM firewall_bans WHERE updated_at > NOW() - INTERVAL '30 days'", &[]).await.noted()?;
    let rules = db.query("SELECT ip, type FROM ip_rules", &[]).await.noted()?;
    let ip = |r: &tokio_postgres::Row| r.try_get::<_, String>(0).ok()?.parse::<IpAddr>().ok().map(|i| i.to_canonical());
    let mut l = LISTS.write().ok()?;
    // এই প্রসেসের সদ্য বসানো ব্লক তখনো ডাটাবেসে না পৌঁছালেও থাকে
    let fresh: HashMap<_, _> = bans.iter().filter_map(|r| Some((ip(r)?, (r.try_get(1).ok()?, r.try_get(2).ok()?)))).collect();
    l.bans.retain(|k, (_, _)| fresh.contains_key(k) || JUST.lock().is_ok_and(|j| j.get(k).is_some_and(|t| t.elapsed() < REFRESH)));
    for (k, v) in fresh {
        let cur = l.bans.entry(k).or_insert(v);
        *cur = (cur.0.max(v.0), cur.1.max(v.1));
    }
    let of = |kind: &str| rules.iter().filter(|r| r.try_get::<_, &str>(1).is_ok_and(|t| t == kind)).filter_map(ip).collect::<HashSet<_>>();
    l.always = of("block");
    l.trusted = of("whitelist");
    Some(())
}
static JUST: LazyLock<Mutex<HashMap<IpAddr, Instant>>> = LazyLock::new(Mutex::default);
/// অ্যাডমিন IP-র নিয়ম বদলালে সাথে সাথে
pub fn reload() {
    if let Some(p) = POOL.get().cloned() {
        tokio::spawn(async move { refresh(&p).await });
    }
}

fn trusted(ip: IpAddr) -> bool {
    LISTS.read().is_ok_and(|l| l.trusted.contains(&ip)) || SETUP.own.iter().any(|r| r.matches(ip))
}
pub fn blocked(ip: IpAddr) -> bool {
    SETUP.on && SETUP.bans && !trusted(ip) && LISTS.read().is_ok_and(|l| l.always.contains(&ip) || l.bans.get(&ip).is_some_and(|b| b.0 > crate::session::now_ms()))
}

/// কার অনুরোধ, খাতায় লেখার জন্য
#[derive(Clone, Default)]
pub struct Who {
    pub path: String,
    pub agent: String,
    pub request: Option<String>,
}
impl Who {
    pub fn of(path: &str, h: &hyper::HeaderMap) -> Who {
        Who { path: path.into(), agent: h.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("").into(), request: None }
    }
}
/// (ঠিকানা, কোন গোনা) → এখন কত হলো
fn count(ip: IpAddr, probe: bool, by: u32) -> u32 {
    let Ok(mut m) = STRIKES.lock() else { return 0 };
    let now = Instant::now();
    if m.len() > 20_000 {
        m.retain(|_, v| v.1 > now);
    }
    let e = m.entry((ip, probe)).or_insert((0, now + WINDOW));
    if e.1 <= now {
        *e = (0, now + WINDOW);
    }
    e.0 += by;
    e.0
}
/// আক্রমণের চিহ্ন: গুরুতর হলে সাথে সাথে ব্লক, বাকিগুলো জমে। ফেরত: ব্লক হলো কি না
pub fn report(ip: IpAddr, who: &Who, reason: &str, weight: Weight, detail: &str) -> bool {
    if !SETUP.on || trusted(ip) {
        return false;
    }
    let by = match weight {
        Weight::Low => 1,
        Weight::Medium => 3,
        Weight::High => 5,
        Weight::Critical => return ban(ip, who, reason, weight, detail),
    };
    count(ip, false, by) >= SETUP.limit && ban(ip, who, reason, weight, detail)
}
/// নিশ্চিত আক্রমণ, জমার অপেক্ষা নয়; মেয়াদ সাধারণ প্রথম ধাপের (৩০ মিনিট)
pub fn report_sure(ip: IpAddr, who: &Who, reason: &str, detail: &str) -> bool {
    SETUP.on && !blocked(ip) && ban(ip, who, reason, Weight::High, detail)
}
fn ban(ip: IpAddr, who: &Who, reason: &str, weight: Weight, detail: &str) -> bool {
    if !SETUP.bans || trusted(ip) {
        return false;
    }
    let Some(pool) = POOL.get().cloned() else { return false };
    let Ok(mut l) = LISTS.write() else { return false };
    let offenses = l.bans.get(&ip).map_or(0, |b| b.1) + 1;
    let step = if weight == Weight::Critical { 2 } else { 0 } + offenses as usize - 1;
    let seconds = STEPS[step.min(STEPS.len() - 1)];
    l.bans.insert(ip, (crate::session::now_ms() + seconds as f64 * 1000.0, offenses));
    drop(l);
    if let Ok(mut m) = STRIKES.lock() {
        m.remove(&(ip, false));
    }
    if let Ok(mut j) = JUST.lock() {
        j.retain(|_, t| t.elapsed() < REFRESH);
        j.insert(ip, Instant::now());
    }
    let path = crate::redact::url(&who.path);
    println!("{}", json!({ "svc": "shield", "banned": ip.to_string(), "reason": reason, "severity": weight.name(), "banSec": seconds, "offenses": offenses, "path": path }));
    let loud = ALERTED.lock().is_ok_and(|mut a| {
        a.retain(|_, t| t.elapsed() < WINDOW);
        let new = !a.contains_key(&ip);
        if new {
            a.insert(ip, Instant::now());
        }
        new
    });
    let (who, reason, detail) = (who.clone(), reason.to_string(), detail.to_string());
    tokio::spawn(async move {
        if let Some(db) = pool.get().await {
            db.execute(
                "INSERT INTO firewall_bans (ip, until, reason, offenses, updated_at) VALUES ($1, NOW() + $2::int * INTERVAL '1 second', $3, $4, NOW())
                 ON CONFLICT (ip) DO UPDATE SET until = GREATEST(firewall_bans.until, EXCLUDED.until), reason = EXCLUDED.reason, offenses = GREATEST(firewall_bans.offenses + 1, EXCLUDED.offenses), updated_at = NOW()",
                &[&ip.to_string(), &(seconds as i32), &reason.chars().take(200).collect::<String>(), &offenses],
            )
            .await
            .noted();
        }
        let short = |s: &str, n: usize| s.chars().take(n).collect::<String>();
        let details = json!({ "ip": ip.to_string(), "reason": reason, "severity": weight.name(), "detail": short(&detail, 300), "path": path, "banSeconds": seconds, "offenses": offenses });
        crate::after::firewall(&ip.to_string(), &who.agent, who.request.as_deref(), weight == Weight::Critical, details).await;
        if loud {
            let span = if seconds >= 86400 { format!("{} দিন", seconds / 86400) } else if seconds >= 3600 { format!("{} ঘণ্টা", seconds / 3600) } else { format!("{} মিনিট", seconds / 60) };
            let mut t = format!("🚨 <b>হ্যাকিং চেষ্টা ধরা পড়েছে — IP ব্লক</b>\nIP: <code>{ip}</code>\nকারণ: {}{}\n", html(&reason), if weight == Weight::Critical { " (গুরুতর)" } else { "" });
            if !detail.is_empty() {
                t += &format!("বিস্তারিত: <code>{}</code>\n", html(&short(&detail, 150)));
            }
            if !path.is_empty() {
                t += &format!("পাথ: <code>{}</code>\n", html(&short(&path, 150)));
            }
            t += &format!("ব্লকের মেয়াদ: {span}{}\nস্থায়ী ব্লক/আনব্লক: অ্যাডমিন প্যানেল → IP Rules", if offenses > 1 { format!(" (এই IP {offenses} বার ধরা পড়েছে)") } else { String::new() });
            wire::send(&pool, Letter { text: t, kind: "security", level: weight.name(), ..Letter::default() }).await.ok();
        }
    });
    true
}

#[allow(clippy::expect_used)]
fn rule(s: &str) -> Regex {
    Regex::new(s).expect("নিয়মটা কোডেই লেখা, পরীক্ষায় দেখা")
}
static CRITICAL: LazyLock<[(Regex, &str); 5]> = LazyLock::new(|| {
    [
        (rule(r"(?i)\$\{\s*(jndi|env|sys|java|lower|upper)\s*:"), "log4shell"),
        (rule(r"(?i)(^|[^a-z])(etc/(passwd|shadow|hosts)|proc/self/(environ|cmdline)|win\.ini|boot\.ini)"), "system_file"),
        (rule(r"(?i)<\?php|<\?="), "php_code"),
        (rule(r"(?i)\bxp_cmdshell\b|\binformation_schema\b|\bpg_sleep\s*\(|\bunion\b[\s/*+]+(all[\s/*+]+)?select\b"), "sql_injection"),
        (rule(r#"(?i)\b(require|process)\s*\(\s*['"]child_process|process\.mainModule|constructor\s*\[\s*['"]constructor"#), "code_injection"),
    ]
});
static HIGH: LazyLock<[(Regex, &str); 5]> = LazyLock::new(|| {
    [
        (rule(r"(?i)<\s*script\b|<\s*iframe\b|<\s*svg[^>]*\bon\w+\s*=|javascript\s*:\s*\S|\bon(error|load|mouseover|focus)\s*=\s*\S"), "xss"),
        (rule(r"(?i)'\s*(or|and)\s*'?\d+'?\s*=\s*'?\d+|\bor\s+1\s*=\s*1\b|\bsleep\s*\(\s*\d+\s*\)|\bbenchmark\s*\(|\bwaitfor\s+delay\b|;\s*(drop|truncate|alter)\s+table\b"), "sql_injection"),
        (rule(r"(?i)(;|\|\||&&|\||`|\$\()\s*(wget|curl|bash|sh|nc|ncat|python3?|perl|chmod|rm\s+-rf|powershell|cmd)\b"), "command_injection"),
        (rule(r"(?i)\{\{\s*[^}]*(constructor|__proto__|config|self|request|cycler|joiner)[^}]*\}\}|\$\{\s*7\s*\*\s*7\s*\}|#\{\s*7\s*\*\s*7\s*\}"), "template_injection"),
        (rule(r"(?i)__proto__|constructor\.prototype"), "prototype_pollution"),
    ]
});
static TRAVERSAL: LazyLock<Regex> = LazyLock::new(|| rule(r"(?i)(\.\.[/\\])|([/\\]\.\.)|%2e%2e|%252e|%00|\x00"));
static DOTFILE: LazyLock<Regex> = LazyLock::new(|| rule(r"(?i)(^|/)\.([^/]+)"));
static SOURCE: LazyLock<Regex> = LazyLock::new(|| {
    rule(r"(?i)^/(package(-lock)?\.json|server\.js|app\.js|db\.js|worker\.js|migrations\.js|telegram-bot\.js|reset-admin\.js|dockerfile|docker-compose[^/]*|render(\.staging)?\.yaml|node_modules|routes|services|middleware|migrations|utils|views|scripts|tests|docs|integrations|queues|workers|tools|build)(/|$)")
});
static SCANNER: LazyLock<Regex> = LazyLock::new(|| {
    rule(r"(?i)^/(wp-admin|wp-login|wp-content|wp-includes|wp-json|xmlrpc|wordpress|phpmyadmin|pma|myadmin|mysql|adminer|cgi-bin|vendor|actuator|console|server-status|server-info|solr|jenkins|manager/html|boaform|hnap1|owa|autodiscover|ecp|telescope|_profiler|debug|api/v1/pods|containers/json|\.?aws|config\.json|credentials|secrets?)(/|$|\.)")
});
static BAD_END: LazyLock<Regex> = LazyLock::new(|| {
    rule(r"(?i)\.(php\d?|phtml|asp|aspx|ashx|jsp|jspx|cgi|pl|py|rb|sh|bash|env|ini|conf|cfg|config|log|sql|sqlite|db|bak|backup|old|orig|save|swp|tmp|map|ts|tsx|yml|yaml|toml|lock|pem|key|crt|p12|pfx|zip|tar|gz|tgz|rar|7z)$")
});

fn unescape(s: &str) -> Option<String> {
    crate::accounts::unescape(&s.replace('+', "%2B"))
}
/// পাতার ঠিকানা (প্রশ্নসহ) দেখে
fn in_url(raw: &str) -> Option<(Weight, &'static str)> {
    if raw.len() > 8192 {
        return Some((Weight::High, "oversized_url"));
    }
    let mut s = raw.to_string();
    for _ in 0..2 {
        match unescape(&s.replace('+', " ")) {
            Some(d) if d != s => s = d,
            _ => break,
        }
    }
    let hit = |list: &'static [(Regex, &'static str); 5], w| list.iter().find(|(r, _)| r.is_match(&s)).map(|(_, n)| (w, *n));
    hit(&CRITICAL, Weight::Critical).or_else(|| hit(&HIGH, Weight::High))
}
/// গোপন ফাইল বা সোর্স খোঁজা কি না
fn probe(raw: &str) -> Option<&'static str> {
    let path = raw.split('?').next().unwrap_or("");
    let plain = unescape(path).unwrap_or_else(|| path.into());
    if TRAVERSAL.is_match(raw) || TRAVERSAL.is_match(&plain) {
        return Some("traversal");
    }
    let mut p = String::with_capacity(plain.len());
    for c in plain.chars() {
        if !(c == '/' && p.ends_with('/')) {
            p.push(c);
        }
    }
    let dot = DOTFILE.captures_iter(&p).any(|c| c.get(2).is_some_and(|m| !m.as_str().eq_ignore_ascii_case("well-known")));
    if dot {
        Some("dotfile")
    } else if SOURCE.is_match(&p) {
        Some("source_probe")
    } else if SCANNER.is_match(&p) {
        Some("scanner_path")
    } else {
        BAD_END.is_match(&p).then_some("blocked_extension")
    }
}
/// ফর্ম বা JSON-এর লেখা (প্রথম ২০ হাজার অক্ষর): শুধু গুরুতর নকশা, সাধারণ লেখায় ভুলে ব্লক হয় না
pub fn in_body(v: &Value) -> Option<&'static str> {
    fn walk(v: &Value, depth: u32, left: &mut usize, out: &mut String, bad: &mut bool) {
        if *left == 0 || depth > 6 {
            return;
        }
        match v {
            Value::String(s) => {
                let t: String = s.chars().take(*left).collect();
                *left -= t.chars().count();
                if !out.is_empty() {
                    out.push('\n');
                }
                *out += &t;
            }
            Value::Array(a) => a.iter().take(200).for_each(|x| walk(x, depth + 1, left, out, bad)),
            Value::Object(o) => {
                for (k, x) in o.iter().take(200) {
                    *bad |= matches!(k.as_str(), "__proto__" | "constructor" | "prototype");
                    walk(x, depth + 1, left, out, bad);
                }
            }
            _ => {}
        }
    }
    let (mut left, mut text, mut bad) = (20_000, String::new(), false);
    walk(v, 0, &mut left, &mut text, &mut bad);
    if bad {
        return Some("prototype_pollution");
    }
    CRITICAL.iter().find(|(r, _)| r.is_match(&text)).map(|(_, n)| *n)
}

pub fn empty(status: StatusCode, close: bool) -> Response<Body> {
    let mut r = Response::new(full(""));
    *r.status_mut() = status;
    if close {
        r.headers_mut().insert(header::CONNECTION, HeaderValue::from_static("close"));
    }
    r
}
/// ঠিকানা দেখেই থামানো (middleware/edgeFirewall.js); ব্লক তালিকা আগেই guard.rs দেখেছে
pub fn look<B>(req: &Request<B>, ip: IpAddr) -> Option<Response<Body>> {
    (SETUP.on && ready()).then_some(())?;
    let path = req.uri().path();
    let raw = req.uri().path_and_query().map_or("/", |p| p.as_str());
    let spared = crate::guard::never_banned(path);
    if SETUP.urls && !spared {
        if let Some((w, name)) = in_url(raw) {
            let banned = report(ip, &Who::of(raw, req.headers()), &format!("URL-এ আক্রমণ ({name})"), w, &crate::redact::url(raw));
            return Some(empty(if banned { StatusCode::FORBIDDEN } else { StatusCode::NOT_FOUND }, banned));
        }
    }
    let why = probe(raw)?;
    if SETUP.bans && count(ip, true, 1) == SETUP.limit {
        ban(ip, &Who::of(raw, req.headers()), &format!("সাইটের গোপন ফাইল/সোর্স খোঁজার চেষ্টা ({why})"), Weight::High, "");
    }
    Some(empty(StatusCode::NOT_FOUND, false))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn addresses() {
        for (u, want) in [("/?q=%3Cscript%3Ealert(1)", Weight::High), ("/a?x=%2524%257Bjndi:ldap", Weight::Critical), ("/x?id=1+union+select+1", Weight::Critical), ("/?a='+or+1=1", Weight::High)] {
            assert_eq!(in_url(u).map(|h| h.0), Some(want), "{u}");
        }
        for u in ["/", "/sports?tab=live", "/games?q=book+of+ra", "/profile?x=onload", "/games?q=কার্ড"] {
            assert_eq!(in_url(u), None, "{u}");
        }
    }
    #[test]
    fn probes() {
        for (u, want) in [("/.env", "dotfile"), ("/a/.git/config", "dotfile"), ("/server.js", "source_probe"), ("//wp-login.php", "scanner_path"), ("/x.sql", "blocked_extension"), ("/..%2fetc", "traversal"), ("/a/%2e%2e/b", "traversal"), ("/services/x", "source_probe")] {
            assert_eq!(probe(u), Some(want), "{u}");
        }
        for u in ["/", "/.well-known/assetlinks.json", "/js/app.js", "/games/launch/7", "/service-worker.js", "/robots.txt", "/news?x=1.php"] {
            assert_eq!(probe(u), None, "{u}");
        }
    }
    #[test]
    fn forms() {
        assert_eq!(in_body(&json!({ "a": "x", "b": ["1 UNION SELECT 2"] })), Some("sql_injection"));
        assert_eq!(in_body(&json!({ "constructor": 1 })), Some("prototype_pollution"));
        assert_eq!(in_body(&json!({ "note": "<script>alert(1)</script> or 1=1" })), None);
    }
}
