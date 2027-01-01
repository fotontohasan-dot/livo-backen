//! আক্রমণ চেনা ও সাথে সাথে সাড়া: অন্যের তথ্য খোঁজা, সীমায় বারবার ধাক্কা, অনুমতির বাইরে যাওয়া অ্যাডমিন,
//! চুরি হওয়া অ্যাডমিন কুকি, আন্দাজে লগইন। প্রতি ১০ মিনিটের নজরদারি vigil.rs-এ, IP ব্লক shield.rs-এ।
//!
//! সাধারণ ইউজারকে আটকানো হয় না: সীমাগুলো এমন, যা হাতে ব্যবহার করে ছোঁয়া যায় না।
use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use serde_json::json;

use crate::db::{Db, Noted};
use crate::pg::{first, rows};
use crate::wire::{self, Event};

const WINDOW: Duration = Duration::from_secs(600);
/// এতগুলো আলাদা নম্বরের পাতায় ব্যর্থ হলে খবর, তার পরে সাময়িক থামানো
const PROBES: usize = 25;
const MOST_PROBES: usize = 40;
/// একজন ইউজার ১০ মিনিটে এতবার সীমায় আটকালে খবর
const REFUSED: u32 = 200;
/// অ্যাডমিন অনুমতি ছাড়া পাতায়: খবর, তারপর সেশন বাতিল
const DENIED: i64 = 5;
const MOST_DENIED: i64 = 10;
/// এক IP থেকে এতগুলো আলাদা অ্যাকাউন্টে ভুল, আর ২৪ ঘণ্টায় একটাও সফল লগইন নেই: নিশ্চিত আক্রমণ
const ACCOUNTS: i64 = 20;

/// এই অনুরোধ কার; সেশন পড়ার সময় বসে (session.rs)
#[derive(Clone)]
pub struct Actor {
    pub id: i32,
    pub admin: bool,
    pub sid: String,
}
struct Trail {
    since: Instant,
    found: HashSet<String>,
    refused: u32,
    sids: HashSet<String>,
}
static TRAILS: LazyLock<Mutex<HashMap<i32, Trail>>> = LazyLock::new(Mutex::default);

/// পাতার ঠিকানায় নম্বর বা কোড আছে কি না: সেটা বদলে অন্যের তথ্য খোঁজা যায়
fn numbered(path: &str) -> bool {
    path.split('/').skip(2).any(|p| p.len() <= 64 && p.bytes().any(|b| b.is_ascii_digit()) && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'))
}
/// শুধু নিজের জিনিসের পাতা; এখানে ব্যর্থ হলে উত্তর অনেক সময় ফেরত-পাতা (302), তাই সব উত্তরই গোনা
fn own(path: &str) -> bool {
    ["/profile/delete-bank-card/", "/profile/cards/delete/", "/profile/devices/", "/payment/deposit/", "/tickets/checkout/", "/api/live-casino/transfers/", "/chat/report/"].iter().any(|p| path.starts_with(p))
}
enum Found {
    Nothing,
    Probing(usize),
    Refused(u32),
}
fn note(a: &Actor, path: &str, status: u16) -> Found {
    let probe = numbered(path) && (matches!(status, 403 | 404) || own(path));
    if a.admin || !(probe || status == 429) {
        return Found::Nothing;
    }
    let Ok(mut m) = TRAILS.lock() else { return Found::Nothing };
    if m.len() > 5000 {
        m.retain(|_, t| t.since.elapsed() < WINDOW);
    }
    let fresh = || Trail { since: Instant::now(), found: HashSet::new(), refused: 0, sids: HashSet::new() };
    let t = m.entry(a.id).or_insert_with(fresh);
    if t.since.elapsed() >= WINDOW {
        *t = fresh();
    }
    if probe {
        if t.found.len() < MOST_PROBES {
            t.found.insert(path.into());
        }
        if t.found.len() >= MOST_PROBES {
            t.sids.insert(a.sid.clone());
        }
        return if t.found.len() >= PROBES { Found::Probing(t.found.len()) } else { Found::Nothing };
    }
    t.refused += 1;
    if t.refused == REFUSED { Found::Refused(t.refused) } else { Found::Nothing }
}
/// যে সেশন অন্যের তথ্য খুঁজছিল, নম্বরওয়ালা পাতায় তাকে সময় শেষ না হওয়া পর্যন্ত থামানো। বাকি সাইট, টাকা ও গেম চলে
pub fn held(sid: &str, path: &str) -> bool {
    numbered(path) && !path.starts_with("/games/") && TRAILS.lock().is_ok_and(|m| m.values().any(|t| t.sids.contains(sid) && t.since.elapsed() < WINDOW))
}

/// প্রতি অনুরোধের শেষে (main.rs); প্রায় সবসময় সাথে সাথে ফেরে
pub fn seen(pool: &Arc<Db>, a: Option<Actor>, ip: IpAddr, path: &str, status: u16) {
    let Some(a) = a else { return };
    let (key, title, level, field) = match note(&a, path, status) {
        Found::Nothing => return,
        Found::Probing(n) => (format!("probe:{}{}", a.id, if n >= MOST_PROBES { ":held" } else { "" }), if n >= MOST_PROBES { "অন্যের তথ্য খোঁজার চেষ্টা, সাময়িক থামানো হয়েছে" } else { "অন্যের তথ্য খোঁজার চেষ্টা" }, "high", ("আলাদা নম্বরে চেষ্টা", n as u32)),
        Found::Refused(n) => (format!("refused:{}", a.id), "একজন ইউজার বারবার সীমায় ধাক্কা দিচ্ছে", "medium", ("১০ মিনিটে আটকেছে", n)),
    };
    let (pool, path) = (pool.clone(), crate::redact::url(path));
    tokio::spawn(async move {
        if !crate::vigil::fresh(&pool, vec![key]).await.is_ok_and(|k| !k.is_empty()) {
            return;
        }
        let action = if field.0.starts_with("আলাদা") { "IDOR_ATTEMPT" } else { "API_ABUSE" };
        wire::audit(&pool, "sentinel", action, "security", true, level, &json!({ "userId": a.id, "ip": ip.to_string(), "count": field.1, "path": path })).await;
        let fields = vec![("ইউজার".into(), format!("#{}", a.id)), (field.0.into(), field.1.to_string()), ("শেষ পাতা".into(), path)];
        Event { icon: "🚨", title, fields, ip: &ip.to_string(), level, ..Event::default() }.send(&pool).await.ok();
    });
}

/// অ্যাডমিনের সব সেশন শেষ; আবার ঢুকতে পাসওয়ার্ড ও 2FA লাগে
async fn end(pool: &Arc<Db>, id: i32) -> usize {
    let gone = async { rows(&**pool.get().await?, "DELETE FROM user_sessions WHERE sess->'user'->>'id' = $1::int::text AND lower(sess->'user'->>'role') = 'admin' RETURNING sid::text", &[&id]).await };
    let gone = gone.await.unwrap_or_default();
    for r in &gone {
        crate::hub::kick(&format!("sid:{}", r["sid"].as_str().unwrap_or("")));
    }
    gone.len()
}
/// অ্যাডমিন অনুমতির বাইরে গেছে; খাতার সারি আগেই লেখা (turned.rs, desk.rs)
pub fn denied(pool: &Arc<Db>, id: i32, name: &str, ip: IpAddr) {
    let (pool, name) = (pool.clone(), name.to_string());
    tokio::spawn(async move {
        // নিজের ক্ষমতা বাড়ানোর চেষ্টা একবারই পাঁচটার সমান
        let ask = async { first(&**pool.get().await?, "SELECT COALESCE(SUM(CASE WHEN action_type = 'PERMISSION_ESCALATION_BLOCKED' THEN 5 ELSE 1 END), 0)::int AS n FROM admin_logs WHERE admin_id = $1 AND action_type IN ('UNAUTHORIZED_ACCESS', 'PERMISSION_ESCALATION_BLOCKED') AND created_at > NOW() - INTERVAL '10 minutes'", &[&id]).await?["n"].as_i64() };
        let n = ask.await.unwrap_or(0);
        if n < DENIED {
            return;
        }
        let stop = n >= MOST_DENIED;
        let ended = if stop { end(&pool, id).await } else { 0 };
        if ended == 0 && !crate::vigil::fresh(&pool, vec![format!("denied:{id}")]).await.is_ok_and(|k| !k.is_empty()) {
            return;
        }
        let level = if stop { "critical" } else { "high" };
        wire::audit(&pool, "sentinel", if stop { "ADMIN_SESSIONS_REVOKED" } else { "PRIVILEGE_ESCALATION_ATTEMPT" }, "security", true, level, &json!({ "adminId": id, "ip": ip.to_string(), "count": n, "ended": ended })).await;
        let fields = vec![("১০ মিনিটে চেষ্টা".into(), n.to_string()), ("বাতিল সেশন".into(), if stop { ended.to_string() } else { String::new() })];
        Event { icon: "🚨", title: if stop { "অ্যাডমিন বারবার অনুমতির বাইরে, সেশন বাতিল" } else { "অ্যাডমিন অনুমতির বাইরে যাওয়ার চেষ্টা করছে" }, fields, who: Some((&name, id)), ip: &ip.to_string(), level }.send(&pool).await.ok();
    });
}

/// কোন ধরনের যন্ত্র। একই ফোনে "Request Desktop Site" দিলে iPhone নিজেকে Mac আর Android নিজেকে Linux বলে, তাই একসাথে
fn family(agent: &str) -> Option<i32> {
    let has = |w: &str| agent.contains(w);
    if has("iPhone") || has("iPad") || has("Macintosh") {
        Some(1)
    } else if has("Android") || has("Linux") {
        Some(2)
    } else if has("Windows") {
        Some(3)
    } else {
        None
    }
}
/// একই অ্যাডমিন সেশন অন্য ধরনের যন্ত্র থেকে এলে কুকি চুরি হয়েছে ধরে সেশন শেষ। false = থামাও।
/// প্রথম যন্ত্র ডাটাবেসে থাকে, তাই restart বা একাধিক সার্ভারেও টেকে
pub async fn same_machine(db: &tokio_postgres::Client, sid: &str, id: i32, agent: &str, ip: &str) -> Option<bool> {
    static KNOWN: LazyLock<Mutex<HashMap<String, i32>>> = LazyLock::new(Mutex::default);
    let Some(now) = family(agent) else { return Some(true) };
    let key = format!("admin-machine:{}", crate::accounts::hex(sid));
    let known = KNOWN.lock().ok().and_then(|k| k.get(&key).copied());
    let first = match known {
        Some(f) => f,
        None => {
            let life = crate::session::ADMIN_MOST_MS as f64 / 1000.0;
            let r = db.query_one("INSERT INTO rate_limits (key, hits, reset_at) VALUES ($1, $2, NOW() + make_interval(secs => $3)) ON CONFLICT (key) DO UPDATE SET hits = rate_limits.hits RETURNING hits::int", &[&key, &now, &life]).await.noted()?;
            let f: i32 = r.try_get(0).noted()?;
            if let Ok(mut k) = KNOWN.lock() {
                if k.len() > 1000 {
                    k.clear();
                }
                k.insert(key, f);
            }
            f
        }
    };
    if first == now {
        return Some(true);
    }
    let (ip, was, is) = (ip.to_string(), first, now);
    if let Some(pool) = crate::state::POOL.get().cloned() {
        tokio::spawn(async move {
            let name = |f| ["", "iPhone/Mac", "Android/Linux", "Windows"][f as usize];
            wire::audit(&pool, "sentinel", "ADMIN_SESSION_HIJACK", "security", true, "critical", &json!({ "adminId": id, "ip": ip, "was": name(was), "now": name(is) })).await;
            let fields = vec![("অ্যাডমিন".into(), format!("#{id}")), ("লগইন ছিল".into(), name(was).into()), ("এখন এসেছে".into(), name(is).into()), ("যা করা হয়েছে".into(), "সেশন বাতিল, আবার পাসওয়ার্ড ও 2FA লাগবে".into())];
            Event { icon: "🚨", title: "অ্যাডমিনের সেশন অন্য যন্ত্র থেকে ব্যবহার হয়েছে", fields, ip: &ip, level: "critical", ..Event::default() }.send(&pool).await.ok();
        });
    }
    Some(false)
}

/// একটা ভুল লগইন লেখা হলো (fraud.rs): ১০ মিনিটের অপেক্ষা না করে দেখা
pub async fn wrong_login(pool: &Arc<Db>, ip: Option<&str>) {
    if let Some(addr) = ip.and_then(|i| i.parse::<IpAddr>().ok()) {
        let sql = "SELECT COUNT(DISTINCT COALESCE(user_id::text, lower(identifier)))::int AS n, EXISTS (SELECT 1 FROM login_logs WHERE ip = $1 AND user_id IS NOT NULL AND created_at > NOW() - INTERVAL '24 hours') AS real
             FROM failed_login_attempts WHERE ip = $1 AND created_at > NOW() - INTERVAL '10 minutes'";
        let ask = async { first(&**pool.get().await?, sql, &[&ip]).await };
        let r = ask.await.unwrap_or_default();
        // মোবাইল নেটে হাজার জনের একই ঠিকানা: সেখান থেকে কেউ ঠিকমতো ঢুকে থাকলে ব্লক নয়, শুধু খবর
        if r["n"].as_i64().is_some_and(|n| n >= ACCOUNTS) && r["real"] == false {
            let who = crate::shield::Who { path: "/login".into(), ..Default::default() };
            crate::shield::report_sure(addr, &who, "অনেক অ্যাকাউন্টে আন্দাজে লগইন", &format!("{}টা আলাদা অ্যাকাউন্ট", r["n"]));
        }
    }
    soon(pool);
}
/// ভুল লগইনের হিসাব ৫ সেকেন্ডের মধ্যে; একসাথে অনেক ভুল এলেও একবারই
pub fn soon(pool: &Arc<Db>) {
    static SOON: AtomicBool = AtomicBool::new(false);
    if !SOON.swap(true, Ordering::Relaxed) {
        let pool = pool.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(5)).await;
            SOON.store(false, Ordering::Relaxed);
            crate::vigil::logins(&pool).await.ok();
        });
    }
}
/// সফল লগইন: তার আগের ঘণ্টায় অন্য ঠিকানা থেকে অনেক ভুল আর এবার নতুন যন্ত্র হলে অ্যাকাউন্ট দখল হতে পারে। আটকায় না, জানায়
pub async fn entered(pool: &Arc<Db>, user: i32, ip: &str, device: &str) {
    let ask = async { first(&**pool.get().await?, "SELECT COUNT(*)::int AS n FROM failed_login_attempts WHERE user_id = $1 AND created_at > NOW() - INTERVAL '1 hour'", &[&user]).await?["n"].as_i64() };
    let n = ask.await.unwrap_or(0);
    if n < 5 || !crate::vigil::fresh(pool, vec![format!("takeover:{user}")]).await.is_ok_and(|k| !k.is_empty()) {
        return;
    }
    wire::audit(pool, "sentinel", "ACCOUNT_TAKEOVER_SUSPECTED", "security", true, "high", &json!({ "userId": user, "ip": ip, "failed": n })).await;
    let fields = vec![("ইউজার".into(), format!("#{user}")), ("আগের ঘণ্টায় ভুল".into(), n.to_string()), ("নতুন যন্ত্র".into(), device.into()), ("করণীয়".into(), "ইউজারের সাথে কথা বলে নিশ্চিত হোন; এখনো আটকানো হয়নি".into())];
    Event { icon: "🚨", title: "অ্যাকাউন্ট দখল হয়ে থাকতে পারে", fields, ip, level: "high", ..Event::default() }.send(pool).await.ok();
}

#[cfg(test)]
mod tests {
    use super::*;
    fn who(id: i32) -> Actor {
        Actor { id, admin: false, sid: format!("s{id}") }
    }
    #[test]
    fn numbers_in_paths() {
        for p in ["/matches/12", "/tickets/checkout/AB-9", "/api/live-casino/transfers/T123"] {
            assert!(numbered(p), "{p}");
        }
        for p in ["/", "/games", "/profile/rewards", "/matches/api/live", "/12"] {
            assert!(!numbered(p), "{p}");
        }
    }
    #[test]
    fn probing_is_held_but_play_is_not() {
        for i in 0..MOST_PROBES {
            assert_eq!(held("s900001", "/tickets/checkout/1"), false, "{i}");
            note(&who(900_001), &format!("/tickets/checkout/{i}"), 302);
        }
        assert!(held("s900001", "/tickets/checkout/1") && !held("s900001", "/profile") && !held("s900001", "/games/launch/x/12") && !held("s900002", "/tickets/checkout/1"));
        // একই পাতা বারবার, ঠিকঠাক পাতা, আর অ্যাডমিন: কিছুই নয়
        for _ in 0..200 {
            note(&who(900_003), "/matches/5", 404);
            note(&Actor { admin: true, ..who(900_004) }, "/tickets/checkout/5", 404);
        }
        for i in 0..200 {
            note(&who(900_005), &format!("/matches/{i}"), 200);
        }
        assert!(["s900003", "s900004", "s900005"].iter().all(|s| !held(s, "/matches/1")));
    }
    #[test]
    fn machines() {
        let of = |a: &str| family(a);
        assert_eq!(of("Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X)"), of("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)"));
        assert_eq!(of("Mozilla/5.0 (Linux; Android 14)"), of("Mozilla/5.0 (X11; Linux x86_64)"));
        assert_ne!(of("Mozilla/5.0 (Windows NT 10.0)"), of("Mozilla/5.0 (iPhone)"));
        assert_eq!(of("curl/8"), None);
    }
}
