//! নজরদারি ও স্বাস্থ্য পরীক্ষা (services/moneyWatch.js, dbAccessWatch.js, healthCheck.js): শুধু পড়ে ও জানায়, টাকায় হাত দেয় না।
use livo_core::js;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::sync::Arc;

use crate::db::{Db, Noted};
use crate::pg::{first, rows, Args};
use crate::purse::num;
use crate::wire::{self, Event, Letter};

const MINUTES: i32 = 10;
fn lost() -> String {
    "ডাটাবেস".into()
}
fn int(v: &Value) -> i64 {
    v.as_i64().or_else(|| v.as_str()?.parse().ok()).unwrap_or(0)
}
async fn list(pool: &Arc<Db>, sql: &str, args: &Args<'_>) -> Result<Vec<Value>, String> {
    rows(&**pool.get().await.ok_or_else(lost)?, sql, args).await.ok_or_else(lost)
}
/// ৬ ঘণ্টার মধ্যে জানানো হয়নি এমনগুলো
pub async fn fresh(pool: &Arc<Db>, keys: Vec<String>) -> Result<Vec<String>, String> {
    if keys.is_empty() {
        return Ok(keys);
    }
    let sql = "INSERT INTO rate_limits (key, hits, reset_at) SELECT DISTINCT 'alert:' || k, 1, NOW() + INTERVAL '6 hours' FROM unnest($1::text[]) k
       ON CONFLICT (key) DO UPDATE SET reset_at = EXCLUDED.reset_at WHERE rate_limits.reset_at <= NOW() RETURNING key";
    Ok(list(pool, sql, &[&keys]).await?.iter().filter_map(|r| Some(r["key"].as_str()?.get(6..)?.to_string())).collect())
}

/// বারবার ভুল লগইন: (অ্যাডমিনের, মোট)
pub async fn logins(pool: &Arc<Db>) -> Result<(i64, i64), String> {
    let since = "created_at > NOW() - make_interval(mins => $1)";
    let one = list(
        pool,
        &format!("SELECT (SELECT COUNT(*)::int FROM audit_logs WHERE action IN ('ADMIN_LOGIN_FAILED', 'ADMIN_2FA_FAILED', 'ADMIN_2FA_STEPUP_FAILED') AND {since}) AS admin, (SELECT COUNT(*)::int FROM failed_login_attempts WHERE {since}) AS total"),
        &[&MINUTES],
    )
    .await?;
    let (admin, total) = (int(&one[0]["admin"]), int(&one[0]["total"]));
    let accounts = list(pool, &format!("SELECT user_id, COUNT(*)::int AS c FROM failed_login_attempts WHERE user_id IS NOT NULL AND {since} GROUP BY user_id HAVING COUNT(*) >= 10 ORDER BY 2 DESC LIMIT 10"), &[&MINUTES]).await?;
    let who = "COUNT(DISTINCT COALESCE(user_id::text, lower(identifier)))";
    let ips = list(pool, &format!("SELECT ip, {who}::int AS c FROM failed_login_attempts WHERE ip IS NOT NULL AND {since} GROUP BY ip HAVING {who} >= 10 ORDER BY 2 DESC LIMIT 10"), &[&MINUTES]).await?;
    let spread = list(pool, &format!("SELECT user_id, COUNT(DISTINCT ip)::int AS c FROM failed_login_attempts WHERE user_id IS NOT NULL AND {since} GROUP BY user_id HAVING COUNT(DISTINCT ip) >= 5 ORDER BY 2 DESC LIMIT 10"), &[&MINUTES]).await?;
    let mut keys: Vec<String> = [(admin >= 5, "admin"), (total >= 100, "total")].into_iter().filter(|k| k.0).map(|k| k.1.into()).collect();
    keys.extend(accounts.iter().map(|r| format!("account:{}", r["user_id"])));
    keys.extend(ips.iter().map(|r| format!("ip:{}", js::string(&r["ip"]))));
    keys.extend(spread.iter().map(|r| format!("spread:{}", r["user_id"])));
    if !fresh(pool, keys).await?.is_empty() {
        let mut fields = vec![("সময়কাল".to_string(), format!("{MINUTES} মিনিট")), ("অ্যাডমিন লগইন/2FA ভুল".into(), admin.to_string()), ("মোট ভুল লগইন".into(), total.to_string())];
        fields.extend(accounts.iter().map(|r| (format!("ইউজার #{}", r["user_id"]), format!("{} বার", r["c"]))));
        fields.extend(ips.iter().map(|r| (format!("এক IP থেকে ({})", js::string(&r["ip"])), format!("{}টা আলাদা অ্যাকাউন্টে", r["c"]))));
        fields.extend(spread.iter().map(|r| (format!("ইউজার #{}-এ", r["user_id"]), format!("{}টা আলাদা IP থেকে", r["c"]))));
        Event { icon: "🚨", title: "বারবার ভুল লগইন", fields, ..Event::default() }.send(pool).await.ok();
    }
    Ok((admin, total))
}

/// কী, শিরোনাম, অন্তত কতটা হলে অস্বাভাবিক
const ACTIVITY: [(&str, &str, i64); 6] = [("admin", "অ্যাডমিনের ঝুঁকির কাজ", 30), ("register", "রেজিস্ট্রেশন", 20), ("reset", "পাসওয়ার্ড রিসেট", 10), ("deposit", "ডিপোজিট অনুরোধ", 30), ("withdraw", "উইথড্র অনুরোধ", 20), ("scanner", "ফায়ারওয়ালে নতুন ব্লক", 5)];
/// আগের ২৪ ঘণ্টার গড়ের ৫ গুণ আর ন্যূনতম সংখ্যার বেশি হলে
async fn activity(pool: &Arc<Db>) -> Result<Vec<&'static str>, String> {
    let found = list(
        pool,
        "SELECT kind, COUNT(*) FILTER (WHERE t > NOW() - make_interval(mins => $1))::int AS now, COUNT(*) FILTER (WHERE t <= NOW() - make_interval(mins => $1))::int AS before
           FROM (SELECT 'register' AS kind, created_at AS t FROM users
                 UNION ALL SELECT 'reset', created_at FROM audit_logs WHERE action = 'PASSWORD_RESET_COMPLETED'
                 UNION ALL SELECT type, created_at FROM payment_requests WHERE type IN ('deposit', 'withdraw')
                 UNION ALL SELECT 'admin', created_at FROM audit_logs WHERE actor_type = 'admin' AND risk_level IN ('high', 'critical')
                 UNION ALL SELECT 'scanner', updated_at FROM firewall_bans) x
          WHERE t > NOW() - INTERVAL '24 hours' GROUP BY kind",
        &[&MINUTES],
    )
    .await?;
    let mut seen = Vec::new();
    for r in &found {
        let Some((key, title, floor)) = ACTIVITY.iter().find(|a| r["kind"] == a.0).copied() else { continue };
        let usual = int(&r["before"]) as f64 / (f64::from(24 * 60 - MINUTES) / f64::from(MINUTES));
        let now = int(&r["now"]);
        if now >= floor && now as f64 >= usual * 5.0 {
            seen.push((key, title, now, (usual * 10.0 + 0.5).floor() / 10.0));
        }
    }
    let new = fresh(pool, seen.iter().map(|s| format!("activity:{}", s.0)).collect()).await?;
    let mut fields = vec![("সময়কাল".to_string(), format!("{MINUTES} মিনিট"))];
    fields.extend(seen.iter().filter(|s| new.contains(&format!("activity:{}", s.0))).map(|s| (s.1.to_string(), format!("{}টা (সাধারণত {})", s.2, js::num_str(s.3)))));
    if fields.len() > 1 {
        Event { icon: "📈", title: "হঠাৎ অনেক বেশি কাজ", fields, ..Event::default() }.send(pool).await.ok();
    }
    Ok(seen.iter().map(|s| s.0).collect())
}

/// প্রতি ইউজারে ব্যালেন্স − খাতার যোগফল: পার্থক্য বদলালে বোঝায় খাতার বাইরে টাকা নড়েছে। দিনে একবার; None = আজ হয়ে গেছে
async fn balances(pool: &Arc<Db>) -> Result<Option<Option<i64>>, String> {
    let work = async {
        let mut db = pool.get().await?;
        if first(&**db, "SELECT 1 AS x FROM balance_checks WHERE user_id = 0 AND checked_at > NOW() - INTERVAL '24 hours'", &[]).await?.is_object() {
            return Some(None);
        }
        let tx = db.transaction().await.noted()?;
        let base = !first(&*tx, "SELECT 1 AS x FROM balance_checks LIMIT 1", &[]).await?.is_object();
        // একটাই statement = একটাই মুহূর্তের ছবি
        let moved = rows(&*tx,
            "WITH now_state AS (
               SELECT u.id, COALESCE(u.coins, 0) - COALESCE(t.total, 0) AS diff FROM users u LEFT JOIN (SELECT user_id, SUM(amount) AS total FROM coin_transactions GROUP BY user_id) t ON t.user_id = u.id
             ), prev AS (
               SELECT n.id, n.diff, COALESCE(b.diff, 0) AS before FROM now_state n LEFT JOIN balance_checks b ON b.user_id = n.id
             ), saved AS (
               INSERT INTO balance_checks (user_id, diff, checked_at) SELECT id, diff, NOW() FROM prev WHERE diff <> before ON CONFLICT (user_id) DO UPDATE SET diff = EXCLUDED.diff, checked_at = EXCLUDED.checked_at
             )
             SELECT id, diff - before AS moved, COUNT(*) OVER () AS total FROM prev WHERE diff <> before ORDER BY ABS(diff - before) DESC LIMIT 10",
            &[],
        )
        .await?;
        tx.execute("INSERT INTO balance_checks (user_id, diff, checked_at) VALUES (0, 0, NOW()) ON CONFLICT (user_id) DO UPDATE SET checked_at = NOW()", &[]).await.noted()?;
        tx.commit().await.noted()?;
        Some(Some((base, moved)))
    };
    let Some((base, moved)) = work.await.ok_or_else(lost)? else { return Ok(None) };
    if base {
        return Ok(Some(None));
    }
    let total = moved.first().map_or(0, |r| int(&r["total"]));
    if total > 0 {
        let users: Vec<Value> = moved.iter().map(|r| json!({ "userId": r["id"], "moved": js::num(num(&r["moved"])) })).collect();
        wire::audit(pool, "SYSTEM", "BALANCE_LEDGER_MISMATCH", "financial", true, "critical", &json!({ "total": total, "users": users })).await;
        let mut fields = vec![("কতজন ইউজার".to_string(), total.to_string())];
        fields.extend(moved.iter().map(|r| (format!("ইউজার #{}", r["id"]), format!("{}{} টাকা", if num(&r["moved"]) > 0.0 { "+" } else { "" }, js::num_str(num(&r["moved"]))))));
        Event { icon: "🚨", title: "ব্যালেন্স ও লেজার মিলছে না", fields, level: "critical", ..Event::default() }.send(pool).await.ok();
    }
    Ok(Some(Some(total)))
}

const PARTS: [(&str, &str); 3] = [
    (
        "ডাটাবেসের ইউজার",
        r"SELECT r.rolname::text AS a, concat_ws(',', r.rolsuper, r.rolcreaterole, r.rolcreatedb, r.rolbypassrls, r.rolcanlogin) AS b,
      COALESCE((SELECT string_agg(g.rolname, ',' ORDER BY g.rolname) FROM pg_auth_members m JOIN pg_roles g ON g.oid = m.roleid WHERE m.member = r.oid), '') AS c
    FROM pg_roles r WHERE r.rolname NOT LIKE 'pg\_%' ORDER BY 1",
    ),
    (
        "টেবিলের অনুমতি",
        "SELECT c.relname::text AS a, COALESCE((SELECT string_agg(x::text, ',' ORDER BY x::text) FROM unnest(c.relacl) x), '') AS b, pg_get_userbyid(c.relowner)::text AS c
    FROM pg_class c WHERE c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r', 'p', 'v', 'S') ORDER BY 1",
    ),
    (
        "সারি-ভিত্তিক সুরক্ষা",
        "SELECT c.relname::text AS a, concat_ws(',', c.relrowsecurity, c.relforcerowsecurity) AS b,
      COALESCE((SELECT string_agg(concat_ws('|', p.policyname, p.cmd, p.roles::text, p.qual, p.with_check), ';' ORDER BY p.policyname) FROM pg_policies p WHERE p.schemaname = 'public' AND p.tablename = c.relname), '') AS c
    FROM pg_class c WHERE c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r', 'p') AND (c.relrowsecurity OR EXISTS (SELECT 1 FROM pg_policies p WHERE p.schemaname = 'public' AND p.tablename = c.relname)) ORDER BY 1",
    ),
];
fn changes(before: &Value, after: &Value) -> Vec<String> {
    let empty = Map::new();
    let mut out = Vec::new();
    for (part, _) in PARTS {
        let [x, y] = [before, after].map(|v| v[part].as_object().unwrap_or(&empty));
        let names: Vec<&str> = x.keys().chain(y.keys().filter(|k| !x.contains_key(*k))).filter(|k| x.get(*k) != y.get(*k)).map(String::as_str).collect();
        if !names.is_empty() {
            let more = if names.len() > 8 { format!(" ও আরও {}টা", names.len() - 8) } else { String::new() };
            out.push(format!("{part}: {}{more}", names[..names.len().min(8)].join(", ")));
        }
    }
    out
}
/// ডাটাবেসে কে কী পারে বা কে সরাসরি যুক্ত, তাতে বদল; true = বদল পাওয়া গেছে
async fn access(pool: &Arc<Db>) -> Result<bool, String> {
    const KEY: &str = "db_access_state";
    let mut after = Map::new();
    for (part, sql) in PARTS {
        let print = |r: &Value| Sha256::digest(format!("{}#{}", js::string(&r["b"]), js::string(&r["c"])).as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect::<String>();
        after.insert(part.into(), list(pool, sql, &[]).await?.iter().map(|r| (js::string(&r["a"]), Value::from(print(r)))).collect::<Map<_, _>>().into());
    }
    let before: Value = list(pool, "SELECT value::text AS v FROM site_settings WHERE key = $1", &[&KEY]).await?.first().and_then(|r| serde_json::from_str(r["v"].as_str()?).ok()).unwrap_or_default();
    let user = |k: &str| std::env::var(k).ok().and_then(|u| u.parse::<tokio_postgres::Config>().ok()).and_then(|c| c.get_user().map(String::from));
    let ours: Vec<String> = ["DATABASE_URL", "MIGRATION_DATABASE_URL"].into_iter().filter_map(user).collect();
    let now: Vec<String> = list(pool, "SELECT DISTINCT usename::text AS u FROM pg_stat_activity WHERE datname = current_database() AND usename IS NOT NULL AND usename <> ALL ($1::text[]) ORDER BY 1", &[&ours]).await?.iter().map(|r| js::string(&r["u"])).collect();
    let mut known: Vec<String> = before["users"].as_array().into_iter().flatten().map(js::string).collect();
    let direct: Vec<String> = if before.is_null() { Vec::new() } else { now.iter().filter(|u| !known.contains(u)).cloned().collect() };
    known.extend(now.into_iter().filter(|u| !known.contains(u)).collect::<Vec<_>>());
    after.insert("users".into(), json!(known));
    let after = Value::from(after);
    let moved = if before.is_null() { Vec::new() } else { changes(&before, &after) };
    let found = !moved.is_empty() || !direct.is_empty();
    if found {
        wire::audit(pool, "db-watch", "DB_ACCESS_CHANGED", "security", false, "high", &json!({ "changes": moved, "direct": direct })).await;
        let mut fields: Vec<(String, String)> = moved.iter().map(|m| ("বদলেছে".into(), m.clone())).collect();
        if !direct.is_empty() {
            fields.push(("নতুন ইউজার সরাসরি যুক্ত".into(), direct.join(", ")));
        }
        fields.push(("করণীয়".into(), "ডিপ্লয় বা নিজের কাজ না হলে docs/INCIDENT_PLAN.md দেখুন।".into()));
        Event { title: "ডাটাবেসের অনুমতি বা সংযোগে বদল", fields, level: "high", ..Event::default() }.send(pool).await.ok();
    }
    if before.is_null() || found {
        let db = pool.get().await.ok_or_else(lost)?;
        db.execute("INSERT INTO site_settings (key, value) VALUES ($1, $2) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value", &[&KEY, &after.to_string()]).await.noted().ok_or_else(lost)?;
    }
    Ok(found)
}

/// ডাটাবেসের চাপ: সংযোগ সীমার কাছে, বা একটা ক্যোয়ারি মিনিটের বেশি চলছে
async fn strain(pool: &Arc<Db>) -> Result<(), String> {
    let r = list(pool, "SELECT COUNT(*)::int AS used, current_setting('max_connections')::int AS most, COALESCE(MAX(EXTRACT(EPOCH FROM NOW() - query_start)) FILTER (WHERE state = 'active' AND pid <> pg_backend_pid() AND backend_type = 'client backend'), 0)::int AS longest FROM pg_stat_activity", &[]).await?;
    let (used, most, longest) = (int(&r[0]["used"]), int(&r[0]["most"]), int(&r[0]["longest"]));
    if (used * 100 < most * 80 && longest < 60) || fresh(pool, vec!["db:strain".into()]).await?.is_empty() {
        return Ok(());
    }
    let fields = vec![("সংযোগ".into(), format!("{most}-এর মধ্যে {used}")), ("সবচেয়ে লম্বা ক্যোয়ারি".into(), format!("{longest} সেকেন্ড"))];
    Event { icon: "🚨", title: "ডাটাবেসে অস্বাভাবিক চাপ", fields, ..Event::default() }.send(pool).await.ok();
    Ok(())
}
/// নিয়মিত ব্যাকআপ চালু থাকলে শেষ সফলটা সময়মতো হয়েছে কি না। কাজটা চুপচাপ বন্ধ হয়ে গেলে ব্যর্থতার বার্তাও আসে না
async fn backups(pool: &Arc<Db>) -> Result<(), String> {
    let hours = std::env::var("BACKUP_SCHEDULE_HOURS").ok().and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(24.0);
    // এইমাত্র চালু হলে প্রথমটা নেওয়ার সময় দেওয়া
    if hours <= 0.0 || crate::watch::STARTED.elapsed().as_secs() < 3600 {
        return Ok(());
    }
    let r = list(pool, "SELECT (EXTRACT(EPOCH FROM NOW() - MAX(created_at)) / 3600)::float8 AS age FROM backup_history WHERE type = 'database' AND status = 'completed'", &[]).await?;
    let age = r[0]["age"].as_f64();
    if age.is_some_and(|a| a < hours * 1.5) || fresh(pool, vec!["backup:late".into()]).await?.is_empty() {
        return Ok(());
    }
    let fields = vec![("শেষ সফল ব্যাকআপ".into(), age.map_or("একটাও নেই".into(), |a| format!("{} ঘণ্টা আগে", a.round())))];
    Event { icon: "🚨", title: "ব্যাকআপ সময়মতো হয়নি", fields, level: "critical", ..Event::default() }.send(pool).await.ok();
    Ok(())
}

pub async fn security(pool: &Arc<Db>) -> Result<String, String> {
    strain(pool).await?;
    backups(pool).await?;
    let (admin, total) = logins(pool).await?;
    let seen = activity(pool).await?;
    let book = match balances(pool).await? {
        None => "আজ দেখা হয়েছে".into(),
        Some(None) => "ভিত্তি লেখা হয়েছে".into(),
        Some(Some(n)) => format!("নতুন অমিল {n}"),
    };
    let moved = access(pool).await?;
    let seen = if seen.is_empty() { "কিছু না".into() } else { seen.join(", ") };
    Ok(format!("ভুল লগইন: অ্যাডমিন {admin}, মোট {total}; হঠাৎ বেড়েছে: {seen}; লেজার: {book}; ডাটাবেসের অনুমতি: {}", if moved { "বদল পাওয়া গেছে" } else { "একই" }))
}

// ---------- স্বাস্থ্য ----------
/// ব্যবহৃত RAM-এর শতকরা
pub fn memory() -> f64 {
    let file = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let kb = |k: &str| file.lines().find_map(|l| l.strip_prefix(k)?.split_whitespace().next()?.parse::<f64>().ok());
    match (kb("MemTotal:"), kb("MemAvailable:")) {
        (Some(all), Some(free)) if all > 0.0 => ((all - free) / all * 100.0).round(),
        _ => 0.0,
    }
}
async fn disk() -> f64 {
    let out = tokio::process::Command::new("df").args(["-k", "/"]).output().await.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    out.lines().nth(1).and_then(|l| l.split_whitespace().nth(4)?.trim_end_matches('%').parse().ok()).unwrap_or(0.0)
}
/// Redis ছাড়া চললে অন্তত "warning" থাকে
pub async fn health(pool: &Arc<Db>) -> Result<String, String> {
    let ping = tokio::time::timeout(std::time::Duration::from_secs(3), async { pool.get().await?.execute("SELECT 1", &[]).await.noted() }).await.ok().flatten().is_some();
    let queue = crate::queue::broken(pool).await;
    let bad: Vec<&str> = [("postgres", !ping), ("queue", queue), ("memory", memory() > 90.0), ("disk", disk().await > 90.0)].into_iter().filter(|c| c.1).map(|c| c.0).collect();
    if bad.is_empty() {
        return Ok("Overall: warning".into());
    }
    wire::send(pool, Letter { text: format!("🚨 <b>System Health: ERROR</b>\nসমস্যাযুক্ত সার্ভিস: {}", bad.join(", ")), kind: "system", preview: true, level: "critical", ..Letter::default() }).await.ok();
    Ok("Overall: error".into())
}

// ---------- ডাটাবেস বন্ধ হলে ----------
fn span(s: u64) -> String {
    if s < 120 { format!("{s} সেকেন্ড") } else { format!("{} মিনিট", s / 60) }
}
/// নিয়মিত কাজগুলো নিজেরাই ডাটাবেসে তালা নেয়, তাই ডাটাবেস গেলে তারা খবর দিতে পারে না। এটা আলাদা চলে।
/// টানা ৪ বার না পেলে একটা খবর, ফিরলে আরেকটা; Telegram না নিলে পরের বার আবার
pub async fn lifeline(pool: Arc<Db>) {
    let every = std::time::Duration::from_secs(std::env::var("DB_WATCH_SECONDS").ok().and_then(|v| v.parse().ok()).filter(|n| *n > 0).unwrap_or(30));
    let (mut missed, mut since, mut told) = (0u32, None::<std::time::Instant>, false);
    loop {
        tokio::time::sleep(every).await;
        let up = tokio::time::timeout(std::time::Duration::from_secs(10), async { pool.get().await?.execute("SELECT 1", &[]).await.noted() }).await.ok().flatten().is_some();
        if !up {
            missed += 1;
            let from = *since.get_or_insert_with(std::time::Instant::now);
            if missed >= 4 && !told {
                eprintln!("❌ ডাটাবেসে পৌঁছানো যাচ্ছে না");
                told = wire::alarm(&format!("🚨 <b>ডাটাবেসে পৌঁছানো যাচ্ছে না</b>\n{} ধরে। সাইটে লগইন, খেলা ও টাকার কাজ বন্ধ থাকতে পারে।\nসময়: {}", span(from.elapsed().as_secs()), wire::now_iso())).await;
            }
            continue;
        }
        missed = 0;
        let Some(from) = since else { continue };
        if !told || wire::alarm(&format!("✅ <b>ডাটাবেস আবার চলছে</b>\nবন্ধ ছিল প্রায় {}।\nসময়: {}", span(from.elapsed().as_secs()), wire::now_iso())).await {
            (since, told) = (None, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn access_changes() {
        let part = PARTS[0].0;
        let many: Map<String, Value> = (0..10).map(|i| (format!("t{i}"), "x".into())).collect();
        assert_eq!(changes(&json!({ part: { "a": "1", "b": "1" } }), &json!({ part: { "b": "2", "c": "3" } })), [format!("{part}: a, b, c")]);
        assert_eq!(changes(&json!({}), &json!({ part: many })), [format!("{part}: t0, t1, t2, t3, t4, t5, t6, t7 ও আরও 2টা")]);
        assert!(changes(&json!({ part: { "a": "1" } }), &json!({ part: { "a": "1" } })).is_empty());
    }
}
