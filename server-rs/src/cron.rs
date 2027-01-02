//! নিয়মিত কাজ (আগে services/scheduler.js)।
//!
//! একই advisory lock, একই cron_jobs ও cron_job_logs, তাই অন্য সার্ভার চললেও একটা কাজ একসাথে দুবার চলে না।
use livo_core::{js, money};
use serde_json::json;
use std::collections::HashSet;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;
use tokio_postgres::Client;

use crate::db::{Db, Noted};

const MIN: u64 = 60;
const HOUR: u64 = 60 * MIN;
const DAY: u64 = 24 * HOUR;

pub struct Job {
    pub key: &'static str,
    /// সেকেন্ড
    every: u64,
    /// প্রথমবারের পর আর কতবার
    retries: u32,
}
/// সংখ্যাগুলো services/scheduler.js-এর সাথে এক (নিচের টেস্টে মেলানো)
pub const JOBS: [Job; 25] = [
    Job { key: "casino_game_sync", every: 6 * HOUR, retries: 2 },
    Job { key: "casino_game_sync_missing", every: 10 * MIN, retries: 0 },
    Job { key: "integration_suspend_probe", every: MIN, retries: 0 },
    Job { key: "live_transfer_resolver", every: 30, retries: 0 },
    Job { key: "game_balance_return", every: 30, retries: 0 },
    Job { key: "live_bet_sync", every: 45, retries: 1 },
    Job { key: "dbg_transfer_resolver", every: 30, retries: 0 },
    Job { key: "dbg_bet_sync", every: 120, retries: 1 },
    Job { key: "fraud_scan", every: 6 * HOUR, retries: 2 },
    Job { key: "daily_cleanup", every: DAY, retries: 1 },
    Job { key: "expired_token_cleanup", every: HOUR, retries: 1 },
    Job { key: "old_log_cleanup", every: DAY, retries: 1 },
    Job { key: "queue_cleanup", every: HOUR, retries: 1 },
    Job { key: "session_cleanup", every: HOUR, retries: 1 },
    Job { key: "ticket_reservation_expiry", every: 2 * MIN, retries: 1 },
    Job { key: "gateway_deposit_reconcile", every: 15 * MIN, retries: 1 },
    Job { key: "sms_deposit", every: MIN, retries: 0 },
    Job { key: "pending_deposit_reminder", every: 5 * MIN, retries: 0 },
    Job { key: "referral_loss_settle", every: 2 * MIN, retries: 1 },
    Job { key: "cache_health_check", every: HOUR, retries: 1 },
    Job { key: "turnover_low_balance_reset", every: MIN, retries: 1 },
    Job { key: "security_watch", every: 10 * MIN, retries: 1 },
    Job { key: "system_health_check", every: 15 * MIN, retries: 1 },
    Job { key: "turnover_expire", every: 10 * MIN, retries: 1 },
    Job { key: "financial_audit", every: DAY, retries: 1 },
];
impl Job {
    /// env-এ বদলানো থাকলে সেটা
    fn seconds(&self) -> u64 {
        let env = |k: &str| std::env::var(k).ok().map(|v| js::number(&v)).filter(|n| n.is_finite() && *n >= 1.0).map(|n| n as u64);
        match self.key {
            "casino_game_sync" => env("CASINO_SYNC_INTERVAL_MINUTES").filter(|m| *m >= 15).map(|m| m * MIN),
            "live_bet_sync" => env("LIVE_SYNC_INTERVAL_SECONDS"),
            "dbg_bet_sync" => env("DB_GAMING_SYNC_INTERVAL_SECONDS"),
            _ => None,
        }
        .unwrap_or(self.every)
    }
}
/// গেমের কাজ ব্যর্থ হলে মালিককে জানানো হয় (services/gameAlerts.js)
const GAMES: [&str; 7] = ["casino_game_sync", "casino_game_sync_missing", "live_transfer_resolver", "game_balance_return", "live_bet_sync", "dbg_transfer_resolver", "dbg_bet_sync"];
pub fn job(key: &str) -> Option<&'static Job> {
    JOBS.iter().find(|j| j.key == key)
}

static RUNNING: LazyLock<Mutex<HashSet<&'static str>>> = LazyLock::new(Mutex::default);

pub struct Ran {
    pub status: &'static str,
    pub message: String,
    pub ms: i64,
}
impl Ran {
    fn skipped(message: String) -> Ran {
        Ran { status: "skipped", message, ms: 0 }
    }
}
/// services/scheduler.js advisoryLockId
fn lock_id(key: &str) -> i64 {
    i64::from(format!("bet420:cron:{key}").encode_utf16().fold(0i32, |h, c| h.wrapping_shl(5).wrapping_sub(h).wrapping_add(i32::from(c))))
}
fn why(e: &tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().to_string())
}

type Outcome = Result<String, tokio_postgres::Error>;

async fn work(db: &mut deadpool_postgres::Object, key: &str) -> Outcome {
    match key {
        "daily_cleanup" => {
            let notes = db.execute("DELETE FROM notifications WHERE is_read = true AND created_at < NOW() - INTERVAL '30 days'", &[]).await?;
            let devices = db.execute("DELETE FROM device_sessions WHERE revoked_at IS NOT NULL AND revoked_at < NOW() - INTERVAL '60 days'", &[]).await?;
            Ok(format!("{notes}টা পুরনো নোটিফিকেশন, {devices}টা পুরনো ডিভাইস-সেশন মোছা হয়েছে"))
        }
        "expired_token_cleanup" => {
            let reset = db.execute("UPDATE users SET reset_token = NULL, reset_token_expiry = NULL WHERE reset_token_expiry IS NOT NULL AND reset_token_expiry < NOW()", &[]).await?;
            let verify = db.execute("UPDATE users SET verification_token = NULL, verification_token_expiry = NULL WHERE verification_token_expiry IS NOT NULL AND verification_token_expiry < NOW()", &[]).await?;
            Ok(format!("{reset}টা মেয়াদ-শেষ reset token, {verify}টা verification token সাফ হয়েছে"))
        }
        "old_log_cleanup" => {
            let (mut total, mut parts) = (0, Vec::new());
            for t in ["admin_logs", "error_logs", "bot_activity_logs"] {
                match purge(db, t).await {
                    Ok(n) => {
                        total += n;
                        parts.push(format!("{t}: {n}"));
                    }
                    Err(e) => parts.push(format!("{t}: skip ({})", why(&e))),
                }
            }
            let own = db.execute("DELETE FROM cron_job_logs WHERE started_at < NOW() - INTERVAL '90 days'", &[]).await?;
            // ঘন ঘন চলা কাজের সফল সারি দিনে ১৩ হাজারের বেশি জমে: ৩ দিন পরে দিনের সারাংশ (cron_job_days) রেখে মোছা, এক statement-এ।
            // ভুলের সারি আর লম্বা বিরতির কাজ ৯০ দিনই থাকে
            let own = own
                + db.execute(
                    "WITH gone AS (
                       DELETE FROM cron_job_logs l USING cron_jobs j WHERE j.key = l.job_key AND j.interval_ms < 3600000 AND l.status IN ('success', 'skipped') AND l.started_at < date_trunc('day', NOW()) - INTERVAL '3 days'
                       RETURNING l.job_key, l.started_at, l.status, l.duration_ms
                     ), kept AS (
                       INSERT INTO cron_job_days AS d (job_key, day, status, runs, total_ms, most_ms)
                       SELECT job_key, started_at::date, status, COUNT(*), COALESCE(SUM(duration_ms), 0), COALESCE(MAX(duration_ms), 0) FROM gone GROUP BY 1, 2, 3
                       ON CONFLICT (job_key, day, status) DO UPDATE SET runs = d.runs + EXCLUDED.runs, total_ms = d.total_ms + EXCLUDED.total_ms, most_ms = GREATEST(d.most_ms, EXCLUDED.most_ms)
                     ) SELECT 1 FROM gone",
                    &[],
                )
                .await?;
            parts.push(format!("cron_job_logs: {own}"));
            Ok(format!("মোট {} রো মোছা হয়েছে ({})", total + own, parts.join(", ")))
        }
        "queue_cleanup" => {
            let done = db.execute("DELETE FROM job_queue WHERE status = 'completed' AND completed_at < NOW() - INTERVAL '24 hours'", &[]).await?;
            let dead = db.execute("DELETE FROM dead_letter_jobs WHERE dead_lettered_at < NOW() - INTERVAL '7 days'", &[]).await?;
            Ok(format!("job_queue থেকে {done}টা পুরনো completed জব ও {dead}টা পুরনো dead-letter জব মুছে মোট {}টা মোছা হয়েছে", done + dead))
        }
        "session_cleanup" => {
            // লগইন ছাড়া পুরনো সেশনের ৩০ দিনের মেয়াদ এখনকার সীমায় (২ ঘণ্টা) নামে, পরের বার মোছে
            let guest = crate::session::GUEST_MS as f64 / 1000.0;
            db.execute("UPDATE user_sessions SET expire = NOW() + make_interval(secs => $1::float8) WHERE expire > NOW() + make_interval(secs => $1::float8 + 60) AND sess->'user' IS NULL AND sess->'agent' IS NULL", &[&guest]).await?;
            let n = db.execute("DELETE FROM user_sessions WHERE expire < NOW()", &[]).await?;
            Ok(format!("{n}টা মেয়াদ-শেষ সেশন মোছা হয়েছে"))
        }
        "ticket_reservation_expiry" => {
            let tx = db.transaction().await?;
            let late = tx.query("SELECT id, category_id, qty FROM ticket_orders WHERE status = 'reserved' AND reserved_until IS NOT NULL AND reserved_until < NOW() FOR UPDATE SKIP LOCKED", &[]).await?;
            let mut freed = 0i64;
            for o in &late {
                let (id, category, qty): (i64, i64, i32) = (o.try_get(0)?, o.try_get(1)?, o.try_get(2)?);
                tx.execute("UPDATE ticket_categories SET sold_qty = GREATEST(sold_qty - $1, 0) WHERE id = $2", &[&qty, &category]).await?;
                tx.execute("UPDATE ticket_orders SET status = 'cancelled' WHERE id = $1", &[&id]).await?;
                freed += i64::from(qty);
            }
            tx.commit().await?;
            Ok(format!("{}টা মেয়াদোত্তীর্ণ রিজার্ভেশন বাতিল, {freed}টা টিকেট ইনভেন্টরিতে ফেরত", late.len()))
        }
        _ => {
            let users = db.query("SELECT DISTINCT user_id FROM deposit_turnovers WHERE status = 'active' AND expires_at IS NOT NULL AND expires_at <= NOW()", &[]).await?;
            let mut entries = 0;
            for u in &users {
                // একজনেরটা না হলেও বাকিদেরটা হয়
                match expire(db, u.try_get(0)?).await {
                    Ok(n) => entries += n,
                    Err(e) => eprintln!("[cron] turnover_expire: {}", why(&e)),
                }
            }
            Ok(format!("{} জন ইউজার, {entries}টা এন্ট্রি মেয়াদোত্তীর্ণ", users.len()))
        }
    }
}
/// ৯০ দিনের পুরনো সারি; সীমিত ডাটাবেস ইউজার admin_logs মোছে শুধু নির্দিষ্ট ফাংশন দিয়ে (services/logPrivileges.js)
async fn purge(db: &Client, table: &str) -> Result<u64, tokio_postgres::Error> {
    if table == "admin_logs" {
        let bound: bool = db.query_one("SELECT to_regprocedure('public.purge_old_admin_logs()') IS NOT NULL AND NOT has_table_privilege('public.admin_logs', 'DELETE')", &[]).await?.try_get(0)?;
        if bound {
            return Ok(db.query_one("SELECT purge_old_admin_logs()", &[]).await?.try_get::<_, i32>(0)?.max(0) as u64);
        }
    }
    db.execute(&format!("DELETE FROM {table} WHERE created_at < NOW() - INTERVAL '90 days'"), &[]).await
}
/// মেয়াদ পেরোনো টার্নওভারের বোনাস কাটা (services/turnover.js expireDue); ব্যালেন্সের বেশি কখনো কাটা হয় না
async fn expire(db: &mut deadpool_postgres::Object, user: i32) -> Result<usize, tokio_postgres::Error> {
    let tx = db.transaction().await?;
    let n = expire_in(&tx, user).await?;
    tx.commit().await?;
    Ok(n)
}
pub async fn expire_in(tx: &tokio_postgres::Transaction<'_>, user: i32) -> Result<usize, tokio_postgres::Error> {
    let coins: Option<String> = tx.query_opt("SELECT COALESCE(coins, 0)::text FROM users WHERE id = $1 FOR UPDATE", &[&user]).await?.map(|r| r.try_get(0)).transpose()?;
    let due = tx.query("SELECT id, COALESCE(bonus_amount, 0)::text FROM deposit_turnovers WHERE user_id = $1 AND status = 'active' AND expires_at IS NOT NULL AND expires_at <= NOW() ORDER BY id FOR UPDATE", &[&user]).await?;
    if due.is_empty() {
        return Ok(0);
    }
    let ids: Vec<i32> = due.iter().map(|r| r.try_get(0)).collect::<Result<_, _>>()?;
    let bonuses: Vec<f64> = due.iter().map(|r| r.try_get::<_, String>(1).map(|v| js::number(&v))).collect::<Result<_, _>>()?;
    let total = bonuses.iter().fold(0.0, |s, b| s + b);
    let taken = if total > 0.0 { money::money_deductible(total, coins.as_deref().map_or(0.0, js::number)) } else { 0.0 };
    if taken > 0.0 {
        let text = js::num_str(taken);
        tx.execute("UPDATE users SET coins = coins - $1::text::numeric WHERE id = $2", &[&text, &user]).await?;
        tx.execute("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, -($2::text::numeric), 'bonus_forfeit', 'টার্নওভারের মেয়াদ শেষ — বোনাস বাতিল')", &[&user, &text]).await?;
    }
    // প্রতি সারির ভাগ; যোগফল ঠিক যতটা কাটা হয়েছে
    let shares = money::expiry_shares(&json!({ "bonuses": bonuses, "deducted": taken }));
    let shares: Vec<String> = shares.as_array().into_iter().flatten().map(|v| js::num_str(v.as_f64().unwrap_or(0.0))).collect();
    tx.execute(
        "UPDATE deposit_turnovers d SET status = 'expired', updated_at = NOW(), expired_deducted = x.share::numeric FROM (SELECT UNNEST($1::int[]) AS id, UNNEST($2::text[]) AS share) x WHERE d.id = x.id AND d.status = 'active'",
        &[&ids, &shares],
    )
    .await?;
    Ok(due.len())
}

/// একবার চালানো, দরকার হলে আবার চেষ্টা, খাতায় লেখা। নিজের থ্রেডে: যে চাপল সে চলে গেলেও কাজটা শেষ হয়
pub async fn run(pool: &Arc<Db>, job: &'static Job, by: &str) -> Ran {
    let (pool, by, here) = (pool.clone(), by.to_string(), tokio::runtime::Handle::current());
    tokio::task::spawn_blocking(move || here.block_on(run_now(&pool, job, &by))).await.unwrap_or_else(|_| Ran::skipped("কাজটা মাঝপথে থেমে গেছে".into()))
}
async fn run_now(pool: &Arc<Db>, job: &'static Job, by: &str) -> Ran {
    let fresh = RUNNING.lock().map(|mut r| r.insert(job.key)).unwrap_or(false);
    if !fresh {
        let message = format!("আগের রান এখনো চলছে — এই {by} ট্রিগার স্কিপ করা হলো");
        if let Some(db) = pool.get().await {
            db.execute("INSERT INTO cron_job_logs (job_key, started_at, finished_at, duration_ms, status, attempts, message, triggered_by) VALUES ($1, NOW(), NOW(), 0, 'skipped', 0, $2, $3)", &[&job.key, &message, &by]).await.noted();
        }
        return Ran::skipped(message);
    }
    let out = guarded(pool, job, by).await;
    if let Ok(mut r) = RUNNING.lock() {
        r.remove(job.key);
    }
    out
}
/// সব কাজের তালা এই এক সংযোগে। প্রতিটা কাজ তালার জন্য আলাদা সংযোগ ধরে রাখলে কয়েকটা কাজ একসাথে চললেই
/// সব সংযোগ তালায় আটকে যেত, কাজের জন্য একটাও থাকত না। একই সার্ভারে একই কাজ দুবার চলা RUNNING আটকায়।
static LINE: tokio::sync::Mutex<Option<Arc<deadpool_postgres::ClientWrapper>>> = tokio::sync::Mutex::const_new(None);
async fn line(pool: &Arc<Db>) -> Option<Arc<deadpool_postgres::ClientWrapper>> {
    let mut l = LINE.lock().await;
    if let Some(c) = l.as_ref().filter(|c| !c.is_closed()) {
        return Some(c.clone());
    }
    let c = Arc::new(deadpool_postgres::Object::take(pool.get().await?));
    *l = Some(c.clone());
    Some(c)
}
async fn guarded(pool: &Arc<Db>, job: &'static Job, by: &str) -> Ran {
    let failed = || Ran::skipped("advisory lock নেওয়া যায়নি".into());
    let Some(lock) = line(pool).await else { return failed() };
    let id = lock_id(job.key);
    match lock.query_one("SELECT pg_try_advisory_lock($1)", &[&id]).await.noted().and_then(|r| r.try_get::<_, bool>(0).noted()) {
        Some(true) => {}
        Some(false) => return Ran::skipped(format!("অন্য একটি ইনস্ট্যান্স এই জবটি চালাচ্ছে — এই {by} ট্রিগার স্কিপ করা হলো")),
        None => return failed(),
    }
    let out = attempts(pool, job, by).await;
    if lock.execute("SELECT pg_advisory_unlock($1)", &[&id]).await.noted().is_none() {
        // সংযোগটা আর ব্যবহার হয় না; চলমান কাজগুলো শেষ হলে বন্ধ হয়, তাতে তালাও ছাড়ে
        let mut l = LINE.lock().await;
        if l.as_ref().is_some_and(|c| Arc::ptr_eq(c, &lock)) {
            *l = None;
        }
    }
    out
}
async fn attempts(pool: &Arc<Db>, job: &'static Job, by: &str) -> Ran {
    let most = job.retries + 1;
    let started = crate::session::now_ms();
    let (mut status, mut message, mut tried) = ("error", String::new(), 0);
    while tried < most {
        tried += 1;
        let result = match job.key {
            "casino_game_sync" => crate::catalog::all(pool).await,
            "casino_game_sync_missing" => crate::catalog::missing(pool).await,
            "integration_suspend_probe" => crate::catalog::probe(pool).await,
            "live_transfer_resolver" => crate::sync::live_transfers(pool).await,
            "game_balance_return" => crate::sync::returns(pool).await,
            "live_bet_sync" => crate::sync::live(pool).await,
            "dbg_transfer_resolver" => crate::sync::gaming_transfers(pool).await,
            "dbg_bet_sync" => crate::sync::gaming(pool).await,
            "gateway_deposit_reconcile" => crate::dues::gateway(pool, tz()).await,
            "sms_deposit" => crate::phones::tick(pool, tz()).await,
            "pending_deposit_reminder" => crate::phones::remind(pool, tz()).await,
            "referral_loss_settle" => crate::referral::losses(pool).await,
            "turnover_low_balance_reset" => crate::dues::low_balance(pool).await,
            "security_watch" => crate::vigil::security(pool).await,
            "financial_audit" => crate::books::audit(pool).await,
            "system_health_check" => crate::vigil::health(pool).await,
            "cache_health_check" => Ok("Redis কনফিগার করা নেই (ঐচ্ছিক, DB fallback দিয়ে চলছে)".into()),
            // ঘটনা ধরে যাচাই (লগইন, রেজিস্ট্রেশন, লেনদেন) আলাদা চলে; সব ইউজারের পর্যায়ক্রমিক স্ক্যান কখনো বানানো হয়নি, কাজটা বন্ধ থাকে
            "fraud_scan" => Ok("স্কিপ করা হয়েছে: এই জেনেরিক periodic fraud scan-এর জন্য বর্তমান fraud_scan হ্যান্ডলারে (event-ভিত্তিক kind প্রয়োজন) কোনো সমতুল্য নেই — পুনর্লিখন দরকার".into()),
            key => match pool.get().await {
                Some(mut db) => work(&mut db, key).await.map_err(|e| why(&e)),
                None => Err("ডাটাবেস সংযোগ পাওয়া যায়নি".into()),
            },
        };
        match result {
            Ok(m) => {
                (status, message) = ("success", m);
                break;
            }
            Err(e) => {
                eprintln!("[cron] \"{}\" ব্যর্থ ({tried}/{most}): {e}", job.key);
                message = e;
                if tried < most {
                    tokio::time::sleep(Duration::from_secs((2u64 << (tried - 1)).min(30))).await;
                }
            }
        }
    }
    if status == "error" {
        message = format!("({}/{most} বার চেষ্টার পরও ব্যর্থ) {message}", tried + 1);
        if GAMES.contains(&job.key) {
            crate::news::game("job_failed", "", json!({ "job": job.key, "error": message }));
        }
    }
    let done = crate::session::now_ms();
    let ms = (done - started).round() as i64;
    let tries = if status == "error" { tried + 1 } else { tried } as i32;
    if let Some(db) = pool.get().await {
        let at = "to_timestamp($2::float8 / 1000)";
        let end = "to_timestamp($3::float8 / 1000)";
        db.execute(&format!("INSERT INTO cron_job_logs (job_key, started_at, finished_at, duration_ms, status, attempts, message, triggered_by) VALUES ($1, {at}, {end}, $4, $5, $6, $7, $8)"), &[&job.key, &started, &done, &(ms as i32), &status, &tries, &message, &by]).await.noted();
        db.execute(
            &format!("UPDATE cron_jobs SET last_run_at={at}, last_finished_at={end}, last_status=$4, last_message=$5, last_attempts=$6, next_run_at={end} + $7::float8 * INTERVAL '1 second', updated_at=NOW() WHERE key=$1"),
            &[&job.key, &started, &done, &status, &message, &tries, &(job.seconds() as f64)],
        )
        .await
        .noted();
    }
    Ran { status, message, ms }
}

/// ব্যবসার দিনের হিসাব যে সময় অঞ্চলে
pub fn tz() -> &'static str {
    static ZONE: LazyLock<String> = LazyLock::new(|| std::env::var("BUSINESS_TIMEZONE").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "Asia/Dhaka".into()));
    &ZONE
}
/// চালুর পর প্রথমবার কতক্ষণ পরে। লম্বা বিরতির কাজ শেষবার কবে চলেছে তা থেকে গোনা হয়: শুধু চালু হওয়া থেকে
/// গুনলে দিনে একবারের কাজ ২৪ ঘণ্টার আগে সার্ভার আবার চালু হলেই বাদ পড়ত।
async fn first_wait(pool: &Arc<Db>, job: &Job) -> Duration {
    let every = job.seconds();
    if every < HOUR {
        return Duration::from_secs(every);
    }
    let ask = async {
        let db = pool.get().await?;
        let r = db.query_opt("SELECT EXTRACT(EPOCH FROM (NOW() - last_run_at))::float8 FROM cron_jobs WHERE key = $1", &[&job.key]).await.noted()?;
        Some(r.and_then(|r| r.try_get::<_, Option<f64>>(0).noted().flatten()))
    };
    // ডাটাবেস না পেলে আগের নিয়ম
    ask.await.map_or(Duration::from_secs(every), |since| wait_left(every, since))
}
/// since = শেষবারের পর কত সেকেন্ড, None = কখনো চলেনি। সময় পেরিয়ে গেলেও এক মিনিট পরে, চালুর চাপ কমলে
fn wait_left(every: u64, since: Option<f64>) -> Duration {
    let left = since.map_or(0.0, |s| every as f64 - s.max(0.0));
    Duration::from_secs_f64(left.max(60.0).min(every as f64))
}
/// PROCESS_ROLE=web হলে শিডিউল চলে না
pub async fn start(pool: Arc<Db>) {
    tokio::time::sleep(Duration::from_secs(5)).await;
    tokio::spawn(crate::vault::every_day(pool.clone()));
    println!("✅ Rust শিডিউলার: {}টা কাজ", JOBS.len());
    for (i, job) in JOBS.iter().enumerate() {
        let pool = pool.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(5 * i as u64)).await;
            let first = tokio::time::Instant::now() + first_wait(&pool, job).await;
            let mut tick = tokio::time::interval_at(first, Duration::from_secs(job.seconds()));
            tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                let on = match pool.get().await {
                    Some(db) => db.query_opt("SELECT enabled FROM cron_jobs WHERE key = $1", &[&job.key]).await.noted().flatten().and_then(|r| r.try_get::<_, bool>(0).noted()),
                    None => None,
                };
                if on == Some(true) {
                    run(&pool, job, "schedule").await;
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locks() {
        // node: advisoryLockId('daily_cleanup')
        assert_eq!(lock_id("daily_cleanup"), 111_609_707);
    }

    #[test]
    fn long_jobs_survive_restarts() {
        let left = |since| wait_left(DAY, since).as_secs();
        assert_eq!(left(Some(20.0 * 3600.0)), 4 * 3600);
        assert_eq!(left(Some(0.0)), DAY);
        // বাদ পড়ে থাকলে বা কখনো না চললে এক মিনিট পরে
        assert_eq!(left(Some(3.0 * 86400.0)), 60);
        assert_eq!(left(None), 60);
        // ডাটাবেসের ঘড়ি এগিয়ে থাকলেও বিরতির বেশি নয়
        assert_eq!(left(Some(-500.0)), DAY);
    }
}
