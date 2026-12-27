//! অ্যাডমিন প্যানেলের পড়ার পাতা (তৃতীয় ভাগ): ড্যাশবোর্ড, বিশ্লেষণ, পেমেন্ট তালিকা, কনটেস্টের প্রাইজ, আর সার্ভার, কিউ, ক্যাশ, ক্রন,
//! ব্যাকআপ, প্রোভাইডার, SMS ও Telegram-এর অবস্থা।
//!
//! ডাটাবেসের সব হিসাব এখানে। যেটা Node প্রসেসের নিজের অবস্থা (শিডিউলার, কিউ, ক্যাশ, প্রোভাইডারের সেটিং) সেটা middleware/gatewayReports.js
//! থেকে আসে; সে সাড়া না দিলে None, পুরো পাতা Node দেয়।
use livo_core::js;
use serde_json::{json, Map, Value};
use std::io::Write;
use std::sync::LazyLock;
use std::time::Instant;

use crate::admin::Out::{self, File, Json, Page};
use crate::admin::{day, dec, house_of, int, num, Spot, PAYMENT};
use crate::db::Noted;
use crate::pages::Asked;
use crate::panel::{audit, clean};
use crate::pg::{first, rows};
use crate::redact;

/// সার্ভার চালুর মুহূর্ত
pub static STARTED: LazyLock<Instant> = LazyLock::new(Instant::now);
const DAY_IS: &str = "((created_at AT TIME ZONE current_setting('TimeZone')) AT TIME ZONE $1::text)::date";

pub fn find(path: &str) -> Option<Spot> {
    let spot = |name, permission| Some(Spot { name, permission, id: 0, side: false });
    let side = |name, permission| Some(Spot { name, permission, id: 0, side: true });
    match path {
        "/admin" | "/admin/" => spot("home", "dashboard_view"),
        "/admin/api/analytics" => side("analytics", "dashboard_view"),
        "/admin/api/system-status" => spot("system-status", "system_diagnostics_view"),
        "/admin/leaderboard/contest/payouts" => spot("payouts", "reports_view"),
        "/admin/audit-logs/export.xlsx" => spot("audit-xlsx", "activity_log_view"),
        "/admin/queues" => spot("queues", "cron_jobs_manage"),
        "/admin/queues/api/stats" => spot("queue-stats", "cron_jobs_manage"),
        "/admin/cache" => spot("cache", "system_diagnostics_view"),
        "/admin/backups" => spot("backups", "backups_manage"),
        "/admin/cron-jobs" => spot("cron", "cron_jobs_manage"),
        "/admin/cron-jobs/status/json" => spot("cron-json", "cron_jobs_manage"),
        "/admin/diagnostics" => spot("diagnostics", "system_diagnostics_view"),
        "/admin/diagnostics/json" => spot("diagnostics-json", "system_diagnostics_view"),
        "/admin/sentry-status" => spot("sentry", "system_diagnostics_view"),
        "/admin/telegram" => spot("telegram", "settings_view"),
        "/admin/telegram/status" => spot("telegram-json", "settings_view"),
        "/admin/games/providers" => spot("providers", "games_manage"),
        "/admin/games/providers/setup" => spot("provider-setup", "settings_edit"),
        "/admin/system-diagnostics" => side("system-diagnostics", "system_diagnostics_view"),
        "/admin/api/system-diagnostics" => side("system-diagnostics-json", "system_diagnostics_view"),
        "/admin/integrations" => side("integrations", "system_diagnostics_view"),
        "/admin/api/integrations" => side("integrations-json", "system_diagnostics_view"),
        "/admin/security-status" => side("security", "system_diagnostics_view"),
        "/admin/stuck-rounds" => side("stuck", "system_diagnostics_manage"),
        "/payment/admin/payments" => side("payments", "payments_view"),
        "/payment/admin/sms-deposit" => side("sms", "sms_deposit_manage"),
        "/payment/admin/sms-deposit/status" => side("sms-health", "sms_deposit_manage"),
        _ => {
            let key = |s: &str| !s.is_empty() && s.len() <= 80 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
            if path.strip_prefix("/admin/cron-jobs/").and_then(|p| p.strip_suffix("/logs")).is_some_and(key) {
                return spot("cron-logs", "cron_jobs_manage");
            }
            path.strip_prefix("/admin/queues/api/jobs/").is_some_and(key).then(|| spot("queue-jobs", "cron_jobs_manage"))?
        }
    }
}

/// parseInt(মান) || অন্যটা
fn whole(v: &str, other: i64) -> i64 {
    let v = js::trim(v);
    let (minus, v) = (v.starts_with('-'), v.trim_start_matches(['-', '+']));
    let d: String = v.chars().take_while(char::is_ascii_digit).take(9).collect();
    match d.parse::<i64>() {
        Ok(n) if n != 0 => if minus { -n } else { n },
        _ => other,
    }
}
fn percent(part: i64, all: i64) -> Value {
    num(if all > 0 { (part as f64 / all as f64 * 100.0 + 0.5).floor() } else { 0.0 })
}

/// os.freemem ইত্যাদি (services/adminStatus.js, routes/admin.js)
fn server() -> Option<Value> {
    let info = std::fs::read_to_string("/proc/meminfo").ok()?;
    let kb = |k: &str| info.lines().find_map(|l| l.strip_prefix(k)?.trim_start_matches(':').split_whitespace().next()?.parse::<f64>().ok());
    let (free, all) = ((kb("MemAvailable")? / 1024.0).round(), (kb("MemTotal")? / 1024.0).round());
    let used = if all > 0.0 { ((all - free) / all * 100.0).round() } else { 0.0 };
    let load: f64 = std::fs::read_to_string("/proc/loadavg").ok()?.split(' ').next()?.parse().ok()?;
    Some(json!({
        "level": if used > 90.0 { "critical" } else if used > 75.0 { "warning" } else { "healthy" }, "uptimeSec": STARTED.elapsed().as_secs(), "cpu": { "loadAvg1m": format!("{load:.2}"), "count": std::thread::available_parallelism().map_or(1, |n| n.get()) },
        "system": { "usedMemPercent": num(used), "freeMemMb": num(free) }, "disk": null, "issues": if used > 90.0 { json!(["মেমরি ব্যবহার ৯০%-এর বেশি"]) } else { json!([]) }
    }))
}

/// ঠিকানার ?error= কোডের লেখা (routes/admin.js adminErrorMessage)
pub fn error_text(code: &str) -> &'static str {
    match code {
        "" => "",
        "load_failed" => "তথ্য লোড করা যায়নি — সার্ভার/ডেটাবেস ত্রুটি।",
        "not_found" => "রেকর্ডটি পাওয়া যায়নি।",
        "restore_failed" => "রিস্টোর ব্যর্থ হয়েছে — বিস্তারিত সার্ভার লগ ও অডিট লগে আছে।",
        "restore_partial" => "রিস্টোর আংশিকভাবে সম্পন্ন হয়েছে — কিছু সারি ঢোকানো যায়নি। এটি সম্পূর্ণ সফল রিস্টোর নয়; বিস্তারিত সার্ভার লগ ও অডিট লগে আছে।",
        "create_failed" => "তৈরি করা যায়নি — বিস্তারিত সার্ভার লগে আছে।",
        "delete_failed" => "মুছে ফেলা যায়নি — বিস্তারিত সার্ভার লগে আছে।",
        "feature_protected" => "সিস্টেম ফিচার ডিলিট করা যায় না — বন্ধ করতে ON/OFF টগল ব্যবহার করুন।",
        _ => "একটি সমস্যা হয়েছে।",
    }
}

impl Spot {
    pub async fn watch(self, a: &Asked<'_>, who: &crate::admin::Viewer, raw_query: Option<&str>) -> Option<Out> {
        if crate::moves::NAMES.contains(&self.name) {
            return crate::moves::load(self.name, a).await;
        }
        let db = a.db;
        let q = |k: &str| a.query.get(k).map_or("", String::as_str);
        let one = async |name: &str| crate::state::report(a, &json!([[name]])).await.map(|v| v[name].clone());
        let flag = |k: &str| q(k) == "1";
        Some(match self.name {
            "home" => self.home(a).await?,
            "analytics" => {
                let days = whole(q("days"), 14).clamp(1, 90);
                let today = day(a, 0).await?;
                let series = format!("FROM generate_series(($2::text)::date - INTERVAL '{days} days', ($2::text)::date, INTERVAL '1 day') d ORDER BY day");
                let paid = |kind: &str| format!("COALESCE((SELECT SUM(amount) FROM payment_requests WHERE type='{kind}' AND status='approved' AND {DAY_IS}=d::date),0)::float8");
                let list = rows(
                    db,
                    &format!(
                        "SELECT d::date AS day, {} AS deposit, {} AS withdraw, COALESCE((SELECT COUNT(*) FROM users WHERE {DAY_IS}=d::date),0)::int AS users, COALESCE((SELECT COUNT(*) FROM bets WHERE {DAY_IS}=d::date),0)::int AS cnt,
                                COALESCE((SELECT SUM(stake) FROM bets WHERE {DAY_IS}=d::date),0)::float8 AS staked {series}",
                        paid("deposit"),
                        paid("withdraw")
                    ),
                    &[&a.tz, &today],
                )
                .await?;
                let top = rows(db, &format!("SELECT u.username, SUM(pr.amount) AS total FROM payment_requests pr JOIN users u ON pr.user_id=u.id WHERE pr.type='deposit' AND pr.status='approved' AND pr.created_at > NOW()-INTERVAL '{days} days' GROUP BY u.username ORDER BY total DESC LIMIT 10"), &[]).await?;
                let revenue: Vec<Value> = list.iter().map(|r| Some(json!({ "day": r["day"], "deposit": num(dec(&r["deposit"])?), "withdraw": num(dec(&r["withdraw"])?), "net": num(dec(&r["deposit"])? - dec(&r["withdraw"])?) }))).collect::<Option<_>>()?;
                let bets: Vec<Value> = list.iter().map(|r| Some(json!({ "day": r["day"], "cnt": r["cnt"], "staked": num(dec(&r["staked"])?) }))).collect::<Option<_>>()?;
                Json(json!({ "days": days, "revenue": revenue, "userGrowth": list.iter().map(|r| json!({ "day": r["day"], "count": r["users"] })).collect::<Vec<_>>(), "betStats": bets, "topDepositors": top, "queueHealth": one("worker").await? }))
            }
            "system-status" => {
                let mut v = json!({ "success": true });
                v.as_object_mut()?.extend(one("system").await?.as_object()?.clone());
                Json(v)
            }
            "payouts" => {
                let back = whole(q("months"), 1).clamp(1, 24) as i32;
                let (name, leaders) = crate::member::winners(a, back, 5, 0).await?;
                let key = first(db, "SELECT to_char((NOW() AT TIME ZONE $1::text) - make_interval(months => $2::int), 'YYYY-MM') AS k", &[&a.tz, &back]).await?["k"].as_str()?.to_string();
                for l in &leaders {
                    let (rank, user, count) = (int(&l["rank"])? as i16, int(&l["userId"])? as i32, int(&l["referrals"])? as i32);
                    db.execute("INSERT INTO referral_contest_payouts (contest_month, rank, user_id, username, referrals_count, prize_label) VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (contest_month, rank) DO NOTHING", &[&key, &rank, &user, &l["username"].as_str(), &count, &l["prize"].as_str()]).await.noted()?;
                }
                let due = rows(db, "SELECT * FROM referral_contest_payouts WHERE contest_month = $1 ORDER BY rank ASC", &[&key]).await?;
                let past = rows(db, "SELECT * FROM referral_contest_payouts WHERE status = 'paid' ORDER BY paid_at DESC LIMIT 50", &[]).await?;
                Page("admin/contest-payouts", json!({ "monthKey": key, "monthName": name, "monthsBack": back, "payouts": due, "history": past, "saved": flag("saved"), "saveError": q("error") }))
            }
            "audit-xlsx" => {
                let list: Vec<Value> = audit(a).rows(db, "SELECT * FROM audit_logs {where} ORDER BY created_at DESC LIMIT 5000").await?.into_iter().map(clean).collect();
                let log = Some(("AUDIT_LOG_EXPORTED", format!("Audit log Excel এক্সপোর্ট ({} রো)", list.len())));
                File { kind: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", name: format!("audit-logs-{}.xlsx", crate::session::now_ms() as i64), body: sheet(&list)?, log }
            }
            "queues" => {
                let mut dead = rows(db, "SELECT id, queue_name, job_id, job_name, job_data, failed_reason, attempts_made, status, created_at FROM queue_dead_letter WHERE status = 'dead' ORDER BY created_at DESC LIMIT 100", &[]).await?;
                for j in &mut dead {
                    j["job_data"] = redact::details(&j["job_data"]);
                    if let Some(s) = j["failed_reason"].as_str() {
                        j["failed_reason"] = redact::text(s).into();
                    }
                }
                Page("admin/queues", json!({ "health": one("queues").await?, "deadLetterJobs": dead }))
            }
            "queue-stats" => Json(json!({ "success": true, "health": one("queues").await? })),
            "queue-jobs" => {
                let state = if q("state").is_empty() { "failed" } else { q("state") };
                let got = crate::state::report(a, &json!([["jobs", { "queue": a.path.rsplit('/').next()?, "state": state }]])).await?;
                let jobs: Vec<Value> = got["jobs"].as_array()?.iter().map(|j| {
                    let mut j = j.clone();
                    j["data"] = redact::details(&j["data"]);
                    if let Some(s) = j["failedReason"].as_str() {
                        j["failedReason"] = redact::text(s).into();
                    }
                    j
                }).collect();
                Json(json!({ "success": true, "jobs": jobs }))
            }
            "cache" => Page("admin/cache", json!({ "cacheStats": one("cache").await?, "cleared": q("cleared") })),
            "backups" => {
                let mut v = json!({ "filterType": q("type"), "created": q("created"), "restored": q("restored"), "skipped": q("skipped"), "error": error_text(q("error")) });
                (v["backups"], v["encryptionEnabled"]) = (crate::vault::list(db, q("type")).await?.into(), crate::vault::sealed().into());
                Page("admin/backups", v)
            }
            "cron" => Page("admin/cron-jobs", json!({ "jobs": one("cron").await?, "recentLogs": rows(db, "SELECT * FROM cron_job_logs ORDER BY started_at DESC LIMIT 20", &[]).await?, "active": "cron-jobs" })),
            "cron-json" => Json(json!({ "success": true, "jobs": one("cron").await? })),
            "cron-logs" => {
                let key = a.path.strip_prefix("/admin/cron-jobs/")?.strip_suffix("/logs")?;
                let logs = rows(db, "SELECT * FROM cron_job_logs WHERE job_key = $1 ORDER BY started_at DESC LIMIT 100", &[&key]).await?;
                let jobs = one("cron").await?;
                let job = jobs.as_array()?.iter().find(|j| j["key"] == key).cloned().unwrap_or_else(|| json!({ "key": key, "label": key, "description": "" }));
                Page("admin/cron-job-logs", json!({ "job": job, "logs": logs, "active": "cron-jobs" }))
            }
            "diagnostics" => Page("admin/diagnostics", json!({ "report": one("checks").await?, "active": "diagnostics" })),
            "diagnostics-json" => Json(one("checks").await?),
            "system-diagnostics" => {
                let r = one("checks").await?;
                Page("admin/system-diagnostics", json!({ "result": r, "diagnostics": r, "error": null }))
            }
            "system-diagnostics-json" => {
                let r = one("checks").await?;
                Json(json!({ "success": true, "diagnostics": r, "result": r }))
            }
            "sentry" => Page("admin/sentry-status", json!({ "status": one("sentry").await?, "error": null, "testSent": flag("test") })),
            "telegram" => {
                let got = crate::state::report(a, &json!([["telegram"], ["telegramNames"]])).await?;
                Page("admin/telegram", json!({ "status": got["telegram"], "categoryLabels": got["telegramNames"]["categoryLabels"], "categories": got["telegramNames"]["categories"], "saved": flag("saved"), "saveError": q("error") }))
            }
            "telegram-json" => Json(json!({ "success": true, "status": one("telegram").await? })),
            "providers" => {
                let counts = rows(db, "SELECT provider, COUNT(*)::int AS total, COUNT(*) FILTER (WHERE is_active AND NOT admin_disabled)::int AS live, MAX(last_synced_at) AS last_synced FROM games WHERE provider IS NOT NULL GROUP BY provider", &[]).await?;
                let mut list = one("providers").await?;
                for p in list.as_array_mut()? {
                    let c = counts.iter().find(|c| c["provider"] == p["name"]);
                    p["total"] = c.map_or(json!(0), |c| c["total"].clone());
                    p["live"] = c.map_or(json!(0), |c| c["live"].clone());
                    p["lastSynced"] = c.map_or(Value::Null, |c| c["last_synced"].clone());
                }
                Page("admin/gameProviders", json!({ "providers": list, "logs": rows(db, "SELECT * FROM provider_sync_log ORDER BY started_at DESC LIMIT 20", &[]).await?, "active": "games" }))
            }
            "provider-setup" => Page("admin/gameProviderSetup", json!({ "providers": one("providerSetup").await?, "active": "games" })),
            "integrations" => Page("admin/integrations", json!({ "report": one("integrations").await?, "canManage": who.can("system_diagnostics_manage") })),
            "integrations-json" => Json(json!({ "success": true, "report": one("integrations").await? })),
            "security" => {
                let got = crate::state::report(a, &json!([["security", { "ip": a.from.0, "forwarded": a.from.1 }]])).await?;
                Page("admin/security-status", json!({ "s": got["security"], "canManage": who.can("system_diagnostics_manage") }))
            }
            "stuck" => Page("admin/stuck-rounds", json!({ "result": one("stuck").await? })),
            "sms" => {
                let got = crate::state::report(a, &json!([["smsPage"], ["smsHealth"]])).await?;
                Out::Part("admin/sms-deposit", json!({ "data": got["smsPage"], "health": got["smsHealth"], "pairCode": null }))
            }
            "sms-health" => Out::Part("admin/partials/sms-health", json!({ "health": one("smsHealth").await? })),
            "payments" => {
                let tab = if q("tab") == "withdraw" { "withdraw" } else { "deposit" };
                let list = rows(db, &format!("SELECT {PAYMENT}, u.username, u.avatar FROM payment_requests pr JOIN users u ON pr.user_id = u.id WHERE pr.type = $1 ORDER BY (pr.status = 'pending') DESC, pr.created_at DESC LIMIT 2000"), &[&tab]).await?;
                let open: Vec<&Value> = list.iter().filter(|r| r["status"] == "pending").collect();
                if q("format") == "json" {
                    let open = &open[..open.len().min(200)];
                    let sms = matches(a, open).await?;
                    let list: Vec<Value> = open
                        .iter()
                        .map(|r| {
                            let id = r["id"].to_string();
                            let mut v = (**r).clone();
                            if let Some(s) = sms.get(&id) {
                                v["sms"] = s.clone();
                            }
                            v
                        })
                        .collect();
                    return Some(Json(json!({ "success": true, "tab": tab, "requests": list })));
                }
                let mut pending = json!({ "deposit": 0, "withdraw": 0 });
                for r in rows(db, "SELECT type, COUNT(*)::int AS c FROM payment_requests WHERE status = 'pending' GROUP BY type", &[]).await? {
                    pending[r["type"].as_str()?] = r["c"].clone();
                }
                let sms = matches(a, &open).await?;
                Page("payment/admin", json!({ "requests": list, "tab": tab, "pending": pending, "sms": sms }))
            }
            _ => {
                let _ = raw_query;
                return None;
            }
        })
    }

    /// GET /admin
    async fn home(self, a: &Asked<'_>) -> Option<Out> {
        let db = a.db;
        let got = crate::state::report(a, &json!([["system"], ["providerStates"], ["redis"], ["queues"]])).await?;
        let (today, before) = (day(a, 0).await?, day(a, 1).await?);
        let from = a.query.get("from").cloned().unwrap_or(day(a, 29).await?);
        let to = a.query.get("to").cloned().unwrap_or(today.clone());
        let paid = |kind: &str, more: &str| format!("SELECT COALESCE(SUM(amount),0)::float8 AS s, COUNT(*)::int AS n FROM payment_requests WHERE type='{kind}' AND status='approved'{more}");
        let now = format!(" AND {DAY_IS} = ($2::text)::date");
        let s = first(
            db,
            &format!(
                "SELECT (SELECT COUNT(*) FROM users) AS total_users, (SELECT SUM(coins) FROM users) AS total_coins_in_system, (SELECT COUNT(*)::int FROM users WHERE last_login >= NOW() - INTERVAL '15 minutes') AS active_users, (SELECT COUNT(*) FROM matches) AS total_matches, (SELECT COUNT(*) FROM bets) AS total_predictions,
                        d.s AS today_deposit, d.n AS today_deposit_count, w.s AS today_withdraw, w.n AS today_withdraw_count, b.s AS today_bet_amount, b.n AS today_bet_count, da.s AS total_deposit_all, wa.s AS total_withdraw_all,
                        (SELECT COUNT(*)::int FROM users WHERE {DAY_IS} = ($2::text)::date) AS new_users_today, (SELECT COUNT(*)::int FROM payment_requests WHERE type='deposit' AND status='pending') AS pending_deposits, (SELECT COUNT(*)::int FROM payment_requests WHERE type='withdraw' AND status='pending') AS pending_withdrawals,
                        (SELECT COUNT(DISTINCT sender_id)::int FROM chat_messages WHERE is_admin=false AND is_read=false) AS pending_support
                   FROM ({}) d, ({}) w, (SELECT COALESCE(SUM(stake),0)::float8 AS s, COUNT(*)::int AS n FROM bets WHERE {DAY_IS} = ($2::text)::date) b, ({}) da, ({}) wa",
                paid("deposit", &now),
                paid("withdraw", &now),
                paid("deposit", ""),
                paid("withdraw", "")
            ),
            &[&a.tz, &today],
        )
        .await?;
        let mut stats: Map<String, Value> = s.as_object()?.clone();
        if s["total_coins_in_system"].is_null() {
            stats.insert("total_coins_in_system".into(), 0.into());
        }
        for k in ["today_deposit", "today_withdraw", "today_bet_amount", "total_deposit_all", "total_withdraw_all"] {
            stats.insert(k.into(), num(dec(&s[k])?));
        }
        let (t, y) = (house_of(a, &today, &today, "").await?, house_of(a, &before, &before, "").await?);
        let mut alerts = json!({ "high": 0, "medium": 0, "low": 0 });
        for r in rows(db, "SELECT risk_level, COUNT(*)::int AS c FROM fraud_flags WHERE status = 'open' GROUP BY risk_level", &[]).await? {
            alerts[r["risk_level"].as_str().unwrap_or("null")] = r["c"].clone();
        }
        for (k, v) in [
            ("today_profit", num(t[0] - t[1])),
            ("yesterday_profit", num(y[0] - y[1])),
            ("active_users_now", s["active_users"].clone()),
            ("pending_total", (int(&s["pending_deposits"])? + int(&s["pending_withdrawals"])?).into()),
            ("total_deposits_all_time", stats["total_deposit_all"].clone()),
            ("total_withdrawals_all_time", stats["total_withdraw_all"].clone()),
            ("fraud_alerts", (int(&alerts["high"])? + int(&alerts["medium"])?).into()),
        ] {
            stats.insert(k.into(), v);
        }
        let trend = rows(
            db,
            &format!(
                "SELECT d::date AS day, COALESCE((SELECT SUM(amount) FROM payment_requests WHERE type='deposit' AND status='approved' AND {DAY_IS} = d::date),0)::float8 AS deposit, COALESCE((SELECT SUM(amount) FROM payment_requests WHERE type='withdraw' AND status='approved' AND {DAY_IS} = d::date),0)::float8 AS withdraw,
                        COALESCE((SELECT COUNT(*) FROM users WHERE {DAY_IS} = d::date),0)::int AS count
                   FROM generate_series(GREATEST(($2::text)::date, ($3::text)::date - 91), ($3::text)::date, INTERVAL '1 day') d ORDER BY day"
            ),
            &[&a.tz, &from, &to],
        )
        .await?;
        let bets = rows(db, "SELECT b.*, u.username, m.team_a, m.team_b, m.title FROM bets b JOIN users u ON b.user_id = u.id LEFT JOIN matches m ON b.match_id = m.id ORDER BY b.created_at DESC LIMIT 8", &[]).await?;
        let recent = async |kind: &str| rows(db, &format!("SELECT {PAYMENT}, u.username, u.avatar FROM payment_requests pr JOIN users u ON pr.user_id = u.id WHERE pr.type='{kind}' ORDER BY pr.created_at DESC LIMIT 8"), &[]).await;
        let (deposits, withdrawals) = (recent("deposit").await?, recent("withdraw").await?);
        let mut activity = Vec::new();
        for (kind, list) in [("deposit", &deposits), ("withdraw", &withdrawals)] {
            for r in list {
                activity.push(json!({ "kind": kind, "status": r["status"], "username": r["username"], "amount": num(dec(&r["amount"])?), "created_at": r["created_at"], "ref": r["id"] }));
            }
        }
        for r in &bets {
            let full = |k: &str| r[k].as_str().filter(|s| !s.is_empty());
            let title = full("title").map(String::from).or_else(|| full("team_a").map(|x| format!("{x} vs {}", r["team_b"].as_str().unwrap_or("null"))));
            activity.push(json!({ "kind": "bet", "status": r["status"], "username": r["username"], "amount": num(dec(&r["stake"])?), "created_at": r["created_at"], "ref": r["id"], "odd": r["odd"], "match": title }));
        }
        activity.sort_by_key(|e| -e["created_at"]["$d"].as_i64().unwrap_or(0));
        activity.truncate(8);
        let span = "created_at >= ($2::text)::date::timestamp AT TIME ZONE $1::text AND created_at < (($3::text)::date + 1)::timestamp AT TIME ZONE $1::text";
        let b = first(db, &format!("SELECT COUNT(*)::int AS total, COUNT(*) FILTER (WHERE status='won')::int AS won, COUNT(*) FILTER (WHERE status='lost')::int AS lost, COUNT(*) FILTER (WHERE status='pending')::int AS pending, COALESCE(SUM(stake),0)::float8 AS staked FROM bets WHERE {span}"), &[&a.tz, &from, &to]).await?;
        let pl = house_of(a, &from, &to, "").await?;
        let api = first(db, &format!("SELECT COUNT(*)::int AS total, COALESCE(AVG(response_time_ms),0)::float8 AS avg_ms, COUNT(*) FILTER (WHERE status_code >= 400)::int AS errors FROM api_usage_logs WHERE {span}"), &[&a.tz, &from, &to]).await?;
        let dup = first(db, "SELECT COUNT(*) FILTER (WHERE risk_score >= 70)::int AS high, COUNT(*) FILTER (WHERE risk_score >= 40 AND risk_score < 70)::int AS medium, COUNT(*) FILTER (WHERE risk_score < 40)::int AS low FROM duplicate_account_flags WHERE status = 'open'", &[]).await?;
        let demo = first(db, "SELECT (SELECT COALESCE(SUM(coins),0) FROM users) AS a, (SELECT COALESCE(SUM(-amount),0) FROM coin_transactions WHERE type='casino_bet') AS b, (SELECT COALESCE(SUM(stake),0) FROM bets WHERE is_demo = false) AS c", &[]).await?;

        // কিউ ও ব্যাকআপের অবস্থা
        let (up, queues) = (got["queues"]["redisConnected"] == true, got["queues"]["queues"].as_array()?);
        let sum = |keys: &[&str]| -> i64 { queues.iter().flat_map(|q| keys.iter().map(|k| q["counts"][*k].as_i64().unwrap_or(0))).sum() };
        let failed = sum(&["failed"]);
        let issue = if !up { Some("Redis সংযুক্ত নেই — BullMQ queue বন্ধ, সব জব inline চলছে".to_string()) } else { (failed > 0).then(|| format!("{failed}টা জব ব্যর্থ হয়েছে")) };
        let k = first(db, "SELECT MAX(created_at) FILTER (WHERE status = 'completed') AS good, MAX(created_at) FILTER (WHERE status = 'failed') AS bad FROM backup_history", &[]).await?;
        let at = |v: &Value| v["$d"].as_i64();
        let age = at(&k["good"]).map(|t| (crate::session::now_ms() - t as f64) / 3.6e6);
        let mut issues = Vec::new();
        match age {
            None => issues.push("কোনো সফল ব্যাকআপ রেকর্ড নেই".to_string()),
            Some(h) if h > 48.0 => issues.push(format!("শেষ সফল ব্যাকআপ {} ঘণ্টা আগে", (h + 0.5).floor())),
            _ => {}
        }
        if at(&k["bad"]).is_some_and(|b| at(&k["good"]).is_none_or(|g| b > g)) {
            issues.push("সর্বশেষ ব্যাকআপ চেষ্টা ব্যর্থ হয়েছে".into());
        }
        let level = if issues.is_empty() { "healthy" } else if age.is_none_or(|h| h > 48.0) { "critical" } else { "warning" };
        let (n, total) = (int(&b["total"])?, int(&api["total"])?);
        Some(Page(
            "admin/dashboard",
            json!({
                "dateRange": { "from": from, "to": to }, "systemStatus": got["system"], "providerStates": got["providerStates"], "redisStatus": got["redis"], "serverHealth": server()?,
                "betStatistics": { "totalBets": n, "wonCount": b["won"], "lostCount": b["lost"], "pendingCount": b["pending"], "winRatePercent": percent(int(&b["won"])?, n), "totalStake": num(dec(&b["staked"])?), "totalPayout": num(pl[1]), "houseProfit": num(pl[2]) },
                "apiUsageStats": { "totalRequests": total, "avgResponseMs": num((dec(&api["avg_ms"])? + 0.5).floor()), "errorRatePercent": percent(int(&api["errors"])?, total), "topEndpoints": [] },
                "queueHealth": { "level": if issue.is_some() { "warning" } else { "healthy" }, "issues": issue.into_iter().collect::<Vec<_>>() },
                "queueStatus": { "pending": sum(&["waiting", "delayed"]), "processing": sum(&["active"]), "completed": sum(&["completed"]), "failed": failed, "running": up },
                "backupHealth": { "level": level, "lastSuccessAt": k["good"], "lastFailedAt": k["bad"], "issues": issues },
                "demoStats": { "totalDemo": 9_999_999, "userHeldDemo": num(dec(&demo["a"])?), "casinoDemoWagered": num(dec(&demo["b"])?), "sportsDemoWagered": num(dec(&demo["c"])?) },
                "stats": stats, "revenueTrend": trend, "userGrowth": trend, "recentBets": bets, "recentDeposits": deposits, "recentWithdrawals": withdrawals, "recentActivity": activity,
                "recentMatches": rows(db, "SELECT * FROM matches ORDER BY start_time DESC LIMIT 8", &[]).await?,
                "suspicious": rows(db, "SELECT last_ip, COUNT(*) AS cnt, ARRAY_AGG(username) AS usernames FROM users WHERE last_ip IS NOT NULL GROUP BY last_ip HAVING COUNT(*) > 1 ORDER BY cnt DESC LIMIT 5", &[]).await?,
                "fraudAlerts": alerts, "dupAlerts": dup,
                "recentFraudFlags": rows(db, "SELECT f.*, u.username FROM fraud_flags f LEFT JOIN users u ON u.id = f.user_id WHERE f.status = 'open' ORDER BY CASE f.risk_level WHEN 'high' THEN 3 WHEN 'medium' THEN 2 ELSE 1 END DESC, f.created_at DESC LIMIT 5", &[]).await?,
                "recentDupFlags": rows(db, "SELECT f.*, u.username FROM duplicate_account_flags f LEFT JOIN users u ON u.id = f.user_id WHERE f.status = 'open' ORDER BY f.risk_score DESC, f.created_at DESC LIMIT 5", &[]).await?
            }),
        ))
    }
}
/// অপেক্ষায় থাকা ডিপোজিটের পাশে SMS মিলের ফল (routes/payment.js smsResults)
async fn matches(a: &Asked<'_>, open: &[&Value]) -> Option<Map<String, Value>> {
    let mut out = Map::new();
    let list: Vec<Value> = open.iter().filter(|r| r["type"] == "deposit" && matches!(r["method"].as_str(), Some("bkash" | "nagad" | "rocket" | "upay"))).map(|r| json!({ "id": r["id"], "type": "deposit", "status": "pending", "method": r["method"] })).collect();
    // sms_* টেবিলে সারি-ভিত্তিক সুরক্ষা সবসময় চালু, তাই চালু অ্যাকাউন্ট আছে কি না সেটাও Node দেখে
    if list.is_empty() {
        return Some(out);
    }
    for e in crate::state::report(a, &json!([["sms", { "requests": list }]])).await?["sms"].as_array()? {
        let (id, v) = (&e[0], &e[1]);
        let (good, checks) = (v["ok"] == true, v["checks"].as_array()?);
        let key = if good { if v["mode"] == "on" { "smsd_all_ok" } else { "smsd_would" } } else if checks.len() > 1 { "smsd_not_auto" } else { "smsd_no_sms" };
        let shown: Vec<Value> = if checks.len() > 1 { checks.iter().map(|c| json!({ "label": a.say.get(&format!("smsd_chk_{}", c["key"].as_str().unwrap_or(""))), "ok": c["ok"] })).collect() } else { Vec::new() };
        out.insert(id.to_string(), json!({ "ok": v["ok"], "text": a.say.get(key), "checks": shown }));
    }
    Some(out)
}

/// অডিট খাতার Excel ফাইল: একটাই শিট, প্রথম সারি মোটা
fn sheet(list: &[Value]) -> Option<Vec<u8>> {
    const COLS: [(&str, &str, u32); 15] = [
        ("ID", "id", 8), ("Time", "created_at", 22), ("Actor Type", "actor_type", 12), ("Actor", "actor_username", 18), ("Action", "action", 22), ("Category", "category", 14), ("Status", "status", 10), ("Risk Level", "risk_level", 12),
        ("IP", "ip_address", 16), ("Device", "device_name", 24), ("Browser", "browser", 14), ("OS", "os", 14), ("Location", "location", 20), ("Request ID", "request_id", 24), ("Details", "details", 40),
    ];
    let safe = |s: &str| s.chars().filter(|c| *c >= ' ' || matches!(c, '\t' | '\n' | '\r')).collect::<String>().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let at = |col: usize, row: usize| format!("{}{row}", char::from(b'A' + col as u8));
    let words = |col, row, s: &str, style: &str| if s.is_empty() { String::new() } else { format!("<c r=\"{}\"{style} t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>", at(col, row), safe(s)) };
    let mut x = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><cols>");
    for (i, (_, _, w)) in COLS.iter().enumerate() {
        x += &format!("<col min=\"{0}\" max=\"{0}\" width=\"{w}\" customWidth=\"1\"/>", i + 1);
    }
    x += "</cols><sheetData><row r=\"1\" s=\"1\" customFormat=\"1\">";
    for (i, (head, _, _)) in COLS.iter().enumerate() {
        x += &words(i, 1, head, " s=\"1\"");
    }
    x += "</row>";
    for (n, r) in list.iter().enumerate() {
        let row = n + 2;
        x += &format!("<row r=\"{row}\">");
        for (i, (_, key, _)) in COLS.iter().enumerate() {
            let v = &r[*key];
            x += &match (*key, v) {
                ("details", v) => words(i, row, &if js::truthy(v) { v.to_string() } else { "{}".into() }, ""),
                // Excel দিন গোনে ১৮৯৯-১২-৩০ থেকে
                (_, Value::Object(d)) if d.contains_key("$d") => format!("<c r=\"{}\" s=\"2\"><v>{}</v></c>", at(i, row), d["$d"].as_i64()? as f64 / 86_400_000.0 + 25569.0),
                (_, Value::Number(v)) => format!("<c r=\"{}\"><v>{v}</v></c>", at(i, row)),
                ("id", Value::String(s)) => words(i, row, s, ""),
                (_, Value::String(s)) => words(i, row, s, ""),
                _ => String::new(),
            };
        }
        x += "</row>";
    }
    x += "</sheetData></worksheet>";
    let main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    let rels = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let head = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>";
    let kind = "application/vnd.openxmlformats-officedocument.spreadsheetml";
    zip(&[
        ("[Content_Types].xml", format!("{head}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"{kind}.sheet.main+xml\"/><Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"{kind}.worksheet+xml\"/><Override PartName=\"/xl/styles.xml\" ContentType=\"{kind}.styles+xml\"/></Types>")),
        ("_rels/.rels", format!("{head}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{rels}/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>")),
        ("xl/workbook.xml", format!("{head}<workbook xmlns=\"{main}\" xmlns:r=\"{rels}\"><sheets><sheet name=\"Audit Logs\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>")),
        ("xl/_rels/workbook.xml.rels", format!("{head}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{rels}/worksheet\" Target=\"worksheets/sheet1.xml\"/><Relationship Id=\"rId2\" Type=\"{rels}/styles\" Target=\"styles.xml\"/></Relationships>")),
        ("xl/styles.xml", format!("{head}<styleSheet xmlns=\"{main}\"><numFmts count=\"1\"><numFmt numFmtId=\"164\" formatCode=\"yyyy-mm-dd hh:mm:ss\"/></numFmts><fonts count=\"2\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font><font><b/><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts><fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill><fill><patternFill patternType=\"gray125\"/></fill></fills><borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs><cellXfs count=\"3\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/><xf numFmtId=\"0\" fontId=\"1\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\"/><xf numFmtId=\"164\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/></cellXfs></styleSheet>")),
        ("xl/worksheets/sheet1.xml", x),
    ])
}
/// ছোট একটা zip
fn zip(files: &[(&str, String)]) -> Option<Vec<u8>> {
    let (mut out, mut index) = (Vec::new(), Vec::new());
    for (name, text) in files {
        let mut crc = flate2::Crc::new();
        crc.update(text.as_bytes());
        let mut z = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::new(6));
        z.write_all(text.as_bytes()).ok()?;
        let data = z.finish().ok()?;
        let start = u32::try_from(out.len()).ok()?;
        // সংস্করণ ২০, UTF-8 নাম, deflate, ১৯৮০-০১-০১
        let mut about = vec![20, 0, 0, 8, 8, 0, 0, 0, 0x21, 0];
        about.extend(crc.sum().to_le_bytes());
        about.extend(u32::try_from(data.len()).ok()?.to_le_bytes());
        about.extend(u32::try_from(text.len()).ok()?.to_le_bytes());
        about.extend((name.len() as u16).to_le_bytes());
        about.extend([0, 0]);
        out.extend(b"PK\x03\x04");
        out.extend(&about);
        out.extend(name.as_bytes());
        out.extend(data);
        index.extend(b"PK\x01\x02\x14\x00");
        index.extend(&about);
        index.extend([0; 10]);
        index.extend(start.to_le_bytes());
        index.extend(name.as_bytes());
    }
    let (at, len, n) = (out.len() as u32, index.len() as u32, (files.len() as u16).to_le_bytes());
    out.extend(index);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend(n);
    out.extend(n);
    out.extend(len.to_le_bytes());
    out.extend(at.to_le_bytes());
    out.extend([0, 0]);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(find("/admin/cron-jobs/sms_deposit/logs").map(|s| s.name), Some("cron-logs"));
        assert_eq!(find("/admin/queues/api/jobs/email-queue").map(|s| s.name), Some("queue-jobs"));
        for p in ["/admin/cron-jobs//logs", "/admin/cron-jobs/a/b/logs", "/admin/queues/api/jobs/", "/admin/x"] {
            assert!(find(p).is_none(), "{p}");
        }
    }
    #[test]
    fn numbers() {
        assert_eq!([whole("7", 1), whole("0", 3), whole("x", 3), whole("-4", 1), whole(" 12abc", 1)], [7, 3, 3, -4, 12]);
        assert_eq!((percent(1, 3), percent(1, 0)), (json!(33), json!(0)));
    }
}
