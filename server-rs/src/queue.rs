//! পেছনের কাজের কিউ (services/queue.js, services/queueHandlers.js): job_queue টেবিল থেকে তুলে একটা একটা করে করা, না হলে দেরি করে
//! আবার, সব চেষ্টা শেষ হলে dead_letter_jobs-এ। একই সারি দুই সার্ভার একসাথে নেয় না (SKIP LOCKED)।
use livo_core::js;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use crate::db::{Db, Noted};
use crate::pg::{first, rows};
use crate::proxy::Node;
use crate::wire::{self, Letter};

static RUNNING: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);
static BUSY: AtomicBool = AtomicBool::new(false);
/// শেষ কখন কাজ খুঁজেছে
static TICK: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
static NAME: LazyLock<String> = LazyLock::new(|| format!("{}:{}:rust-{}", std::env::var("HOSTNAME").unwrap_or_else(|_| "local".into()), std::process::id(), crate::session::now_ms() as i64));

fn env(k: &str, usual: i64) -> i64 {
    std::env::var(k).ok().and_then(|v| crate::referral::leading(&v)).map(|n| n as i64).filter(|n| *n > 0).unwrap_or(usual)
}
fn enabled() -> bool {
    !std::env::var("QUEUE_ENABLED").is_ok_and(|v| v.eq_ignore_ascii_case("false"))
}
fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}

/// নতুন কাজ; না ঢুকলে false
pub async fn add(db: &Arc<Db>, kind: &str, payload: &Value, delay: i32) -> bool {
    let most = env("QUEUE_MAX_ATTEMPTS", 3) as i32;
    let put = async { db.get().await?.execute("INSERT INTO job_queue (type, payload, max_attempts, available_at) VALUES ($1, $2, $3, NOW() + make_interval(secs => $4))", &[&kind, payload, &most, &f64::from(delay)]).await.noted() };
    put.await.is_some()
}
/// গত ২ মিনিটে কোথাও কিউ চলেছে কি না
pub async fn alive(db: &Arc<Db>) -> bool {
    if RUNNING.load(Ordering::Relaxed) {
        return true;
    }
    let ask = async { first(&**db.get().await?, "SELECT 1 AS x FROM process_heartbeat WHERE role = 'queue' AND last_seen > NOW() - INTERVAL '2 minutes' LIMIT 1", &[]).await };
    ask.await.is_some_and(|r| r.is_object())
}
/// কিউ বন্ধ বা থেমে আছে (services/queue.js getHealthStatus-এর "error")
pub async fn broken(db: &Arc<Db>) -> bool {
    let off = std::env::var("PROCESS_ROLE").as_deref() == Ok("web") || std::env::var("DISABLE_BACKGROUND_WORKER").is_ok_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
    !enabled() || (!off && !alive(db).await)
}

/// services/queue.js getHealthStatus: (healthy, warning, error)
pub async fn state(db: &Arc<Db>) -> Value {
    let off = std::env::var("PROCESS_ROLE").as_deref() == Ok("web") || std::env::var("DISABLE_BACKGROUND_WORKER").is_ok_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
    let (mut level, mut issues) = ("healthy", Vec::new());
    let (tick, running) = (TICK.load(Ordering::Relaxed), alive(db).await);
    if !enabled() {
        level = "error";
        issues.push("কিউ ওয়ার্কার .env-এ ডিসেবল করা আছে (QUEUE_ENABLED=false)".to_string());
    } else if !running && !off {
        level = "error";
        issues.push("কিউ ওয়ার্কার চালু নেই".into());
    } else if tick > 0 && !BUSY.load(Ordering::Relaxed) && crate::session::now_ms() as i64 - tick > env("QUEUE_POLL_INTERVAL_MS", 2000) * 5 {
        level = "warning";
        issues.push("ওয়ার্কার প্রত্যাশিত সময়ে টিক করেনি — সম্ভবত স্টল হয়ে আছে".into());
    }
    let limit = env("QUEUE_STALLED_THRESHOLD_MS", 300_000);
    let ask = async {
        first(
            &**db.get().await?,
            "SELECT COUNT(*) FILTER (WHERE status = 'processing' AND started_at < NOW() - $1::float8 * INTERVAL '1 millisecond')::int AS stalled, COALESCE(EXTRACT(EPOCH FROM (NOW() - MIN(available_at) FILTER (WHERE status = 'pending')))::int, 0) AS age,
                    COUNT(*) FILTER (WHERE status = 'pending')::int AS pending, COUNT(*) FILTER (WHERE status = 'processing')::int AS processing, COUNT(*) FILTER (WHERE status = 'failed')::int AS failed, (SELECT COUNT(*)::int FROM dead_letter_jobs) AS dead FROM job_queue",
            &[&(limit as f64)],
        )
        .await
        .filter(Value::is_object)
    };
    let r = ask.await;
    let int = |k: &str| r.as_ref().and_then(|r| r[k].as_i64()).unwrap_or(0);
    if r.is_none() {
        level = "error";
        issues.push("হেলথ চেক ব্যর্থ: ডাটাবেস".into());
    }
    let mut add = |bad: bool, text: String| {
        if bad {
            issues.push(text);
            if level == "healthy" {
                level = "warning";
            }
        }
    };
    add(int("stalled") > 0, format!("{}টি জব {} মিনিটের বেশি সময় ধরে \"processing\"-এ আটকে আছে", int("stalled"), (limit + 30_000) / 60_000));
    add(int("age") > 900, format!("সবচেয়ে পুরনো pending জব {} মিনিট ধরে অপেক্ষায় আছে", (int("age") + 30) / 60));
    json!({ "level": level, "issues": issues, "enabled": enabled(), "running": running, "lastTickAt": if tick > 0 { json!({ "$d": tick }) } else { Value::Null }, "stalledJobs": int("stalled"), "oldestPendingAgeSec": int("age"),
        "counts": { "pending": int("pending"), "processing": int("processing"), "failed": int("failed"), "deadLetter": int("dead") } })
}

// ---------- কাজগুলো ----------
async fn work(db: &Arc<Db>, tz: &str, job: &Value) -> Result<(), String> {
    let (kind, p, id) = (text(job, "type"), &job["payload"], job["id"].as_i64().unwrap_or(0) as i32);
    if let Some(r) = crate::effects::handle(db, tz, kind, p, id).await {
        return r;
    }
    let lost = || String::from("ডাটাবেস");
    let one = |k: &str| p[k].as_i64().map(|n| n as i32);
    let words = |k: &str| (!p[k].is_null()).then(|| js::string(&p[k]));
    match kind {
        "email" => crate::mail::deliver(db, tz, p).await,
        "fraud_scan" => crate::fraud::scan(db, p).await,
        "notification" => {
            let users: Vec<i32> = p["userIds"].as_array().into_iter().flatten().filter_map(|n| n.as_i64().or_else(|| n.as_str()?.parse().ok())).map(|n| n as i32).collect();
            if !users.is_empty() {
                let put = async { db.get().await?.execute("INSERT INTO notifications (user_id, title, message, type) SELECT uid, $2, $3, 'info' FROM UNNEST($1::int[]) AS uid", &[&users, &words("title"), &words("message")]).await.noted() };
                put.await.ok_or_else(lost)?;
            }
            if let Some(t) = words("telegramText").filter(|t| !t.is_empty()) {
                // না গেলে আবার চেষ্টা নয়: ওপরের সারিগুলো দুবার হতো
                wire::send(db, Letter { text: t, kind: text(p, "telegramCategory"), preview: true, ..Letter::default() }).await.ok();
            }
            Ok(())
        }
        "audit_log" => {
            let put = async { db.get().await?.execute("INSERT INTO admin_logs (admin_id, admin_username, action_type, details, ip_address) VALUES ($1, $2, $3, $4, $5)", &[&one("adminId"), &words("adminUsername").unwrap_or_else(|| "SYSTEM".into()), &words("actionType"), &words("details"), &words("ip")]).await.noted() };
            put.await.ok_or_else(lost).map(|_| ())
        }
        "api_log" => {
            let path: String = words("endpoint").unwrap_or_default().chars().take(500).collect();
            let put = async {
                db.get().await?.execute(
                    "INSERT INTO api_usage_logs (api_key_id, user_id, ip, endpoint, method, status_code, response_time_ms, user_agent) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
                    &[&one("apiKeyId"), &one("userId"), &words("ip"), &path, &words("method").unwrap_or_else(|| "GET".into()), &one("statusCode").unwrap_or(200), &one("responseTimeMs").unwrap_or(0), &words("userAgent")],
                )
                .await
                .noted()
            };
            put.await.ok_or_else(lost).map(|_| ())
        }
        "ticket_issue" => {
            let order = p["orderId"].as_i64().or_else(|| p["orderId"].as_str()?.parse().ok()).ok_or("ticket_issue job payload-এ orderId নেই")?;
            tickets(db, order).await
        }
        _ => Err(format!("কোনো হ্যান্ডলার রেজিস্টার করা নেই টাইপের জন্য: \"{kind}\"")),
    }
}
/// টাকা দেওয়া অর্ডারের টিকেট বানানো; সারি লক করে গোনা, তাই আবার চললেও বেশি হয় না (services/tickets.js issueTickets)
async fn tickets(db: &Arc<Db>, order: i64) -> Result<(), String> {
    let lost = || String::from("ডাটাবেস");
    let mut conn = db.get().await.ok_or_else(lost)?;
    let tx = conn.transaction().await.noted().ok_or_else(lost)?;
    let o = first(&*tx, "SELECT o.status, o.qty, o.user_id, o.order_ref, e.title, (SELECT COUNT(*)::int FROM issued_tickets WHERE order_id = o.id) AS have FROM ticket_orders o JOIN ticket_events e ON e.id = o.event_id WHERE o.id = $1 FOR UPDATE OF o", &[&order]).await.ok_or_else(lost)?;
    if !o.is_object() {
        return Err("order not found".into());
    }
    if o["status"] != "paid" {
        return Err("order not paid".into());
    }
    let (qty, have) = (o["qty"].as_i64().unwrap_or(0), o["have"].as_i64().unwrap_or(0));
    let site = std::env::var("PUBLIC_APP_URL").unwrap_or_default();
    for i in have..qty {
        let code = format!("TKT-{}", crate::dbg::letters(b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789", 12).ok_or("এলোমেলো কোড হয়নি")?);
        let qr = crate::qr::picture(&format!("{site}/tickets/verify/{code}")).ok_or("QR হয়নি")?;
        tx.execute("INSERT INTO issued_tickets (order_id, ticket_code, qr_url, seat_label) VALUES ($1, $2, $3, $4)", &[&order, &code, &qr, &format!("{}/{qty}", i + 1)]).await.noted().ok_or_else(lost)?;
    }
    if have < qty {
        let user = o["user_id"].as_i64().unwrap_or(0) as i32;
        tx.execute("INSERT INTO notifications (user_id, title, message, type) VALUES ($1, 'টিকেট ইস্যু হয়েছে', $2, 'info')", &[&user, &format!("{} — অর্ডার {} ({}টি টিকেট)", text(&o, "title"), text(&o, "order_ref"), qty - have)]).await.noted().ok_or_else(lost)?;
    }
    tx.commit().await.noted().ok_or_else(lost)
}

// ---------- চালানো ----------
/// থেমে যাওয়া কাজ আবার অপেক্ষায়, তারপর কয়েকটা তোলা
async fn take(db: &Arc<Db>) -> Option<Vec<Value>> {
    let mut conn = db.get().await?;
    let tx = conn.transaction().await.noted()?;
    let late = env("QUEUE_STALLED_THRESHOLD_MS", 300_000) as f64 / 1000.0;
    tx.execute("UPDATE job_queue SET status = 'pending', started_at = NULL, worker_id = NULL WHERE status = 'processing' AND started_at < NOW() - make_interval(secs => $1)", &[&late]).await.noted()?;
    let list = rows(&*tx,
        "UPDATE job_queue SET status = 'processing', started_at = NOW(), worker_id = $2
          WHERE id IN (SELECT id FROM job_queue WHERE status = 'pending' AND available_at <= NOW() ORDER BY id ASC LIMIT $1 FOR UPDATE SKIP LOCKED) RETURNING id, type, payload, attempts, max_attempts",
        &[&env("QUEUE_BATCH_SIZE", 5), &*NAME],
    )
    .await?;
    tx.commit().await.noted()?;
    let mut list = list;
    list.sort_by_key(|j| j["id"].as_i64());
    Some(list)
}
async fn one(db: &Arc<Db>, tz: &str, job: &Value) {
    let id = job["id"].as_i64().unwrap_or(0) as i32;
    let begun = Instant::now();
    // লম্বা কাজ যেন থেমে গেছে ভেবে আর কেউ না তোলে
    let beat = Duration::from_millis((env("QUEUE_STALLED_THRESHOLD_MS", 300_000) as u64 / 3).max(5000));
    let doing = work(db, tz, job);
    tokio::pin!(doing);
    let out = loop {
        tokio::select! {
            r = &mut doing => break r,
            () = tokio::time::sleep(beat) => {
                if let Some(c) = db.get().await {
                    c.execute("UPDATE job_queue SET started_at = NOW() WHERE id = $1 AND status = 'processing'", &[&id]).await.noted();
                }
            }
        }
    };
    let ms = begun.elapsed().as_millis() as i32;
    let Some(c) = db.get().await else { return };
    let Err(why) = out else {
        c.execute("UPDATE job_queue SET status = 'completed', completed_at = NOW(), attempts = attempts + 1, duration_ms = $2 WHERE id = $1", &[&id, &ms]).await.noted();
        return;
    };
    let why: String = why.chars().take(500).collect();
    let (tried, most) = (job["attempts"].as_i64().unwrap_or(0) as i32 + 1, job["max_attempts"].as_i64().unwrap_or(3) as i32);
    eprintln!("[queue] job #{id} ({}) failed (attempt {tried}/{most}): {why}", text(job, "type"));
    if tried < most {
        let wait = (10.0 * 2f64.powi(tried)).min(1800.0);
        c.execute("UPDATE job_queue SET status = 'pending', attempts = $1, last_error = $2, available_at = NOW() + make_interval(secs => $3), worker_id = NULL WHERE id = $4", &[&tried, &why, &wait, &id]).await.noted();
        return;
    }
    c.execute("UPDATE job_queue SET status = 'failed', attempts = $1, last_error = $2, completed_at = NOW(), duration_ms = $3 WHERE id = $4", &[&tried, &why, &ms, &id]).await.noted();
    c.execute("INSERT INTO dead_letter_jobs (original_job_id, type, payload, attempts, max_attempts, last_error, job_created_at) SELECT id, type, payload, $2, max_attempts, $3, created_at FROM job_queue WHERE id = $1", &[&id, &tried, &why]).await.noted();
}
/// Node-এর কিউ চালু হওয়ার কথা যে সার্ভারে, শুধু সেখানেই
pub async fn start(db: Arc<Db>, tz: String, node: Arc<Node>, token: String) {
    if !enabled() {
        println!("[queue] QUEUE_ENABLED=false: কাজ শুধু জমা হবে");
        return;
    }
    let mut on = false;
    for _ in 0..240 {
        tokio::time::sleep(Duration::from_millis(1500)).await;
        if node.up().await && node.account(&token, json!({ "kind": "report", "wanted": [["queueStarted"]] })).await.is_some_and(|v| v["queueStarted"] == true) {
            on = true;
            break;
        }
    }
    if !on {
        return;
    }
    RUNNING.store(true, Ordering::Relaxed);
    println!("✅ Rust কিউ চালু");
    let here = tokio::runtime::Handle::current();
    // ট্রানজ্যাকশন ধরে রাখা কাজগুলো থ্রেড বদলাতে পারে না, তাই নিজের থ্রেডে
    std::thread::spawn(move || here.block_on(turn(db, tz)));
}
async fn turn(db: Arc<Db>, tz: String) {
    let every = Duration::from_millis(env("QUEUE_POLL_INTERVAL_MS", 2000) as u64);
    let mut beat: Option<Instant> = None;
    while !STOP.load(Ordering::Relaxed) {
        if beat.is_none_or(|b| b.elapsed() > Duration::from_secs(30)) {
            if let Some(c) = db.get().await {
                c.execute("INSERT INTO process_heartbeat (instance_id, role, booted_at, last_seen) VALUES ($1, 'queue', NOW(), NOW()) ON CONFLICT (instance_id) DO UPDATE SET last_seen = NOW()", &[&format!("queue:{}", *NAME)]).await.noted();
            }
            beat = Some(Instant::now());
        }
        TICK.store(crate::session::now_ms() as i64, Ordering::Relaxed);
        BUSY.store(true, Ordering::Relaxed);
        let list = take(&db).await.unwrap_or_default();
        let full = list.len() as i64 >= env("QUEUE_BATCH_SIZE", 5);
        for job in &list {
            one(&db, &tz, job).await;
        }
        BUSY.store(false, Ordering::Relaxed);
        if !full {
            tokio::time::sleep(every).await;
        }
    }
}
/// সার্ভার বন্ধ হওয়ার আগে হাতের কাজ শেষ করা
pub async fn stop() {
    STOP.store(true, Ordering::Relaxed);
    let until = Instant::now() + Duration::from_millis(env("QUEUE_DRAIN_TIMEOUT_MS", 20_000) as u64);
    while BUSY.load(Ordering::Relaxed) && Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
