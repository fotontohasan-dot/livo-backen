//! পেছনে চলা টাকার দুটো কাজ: ব্যালেন্স প্রায় শেষ হলে টার্নওভার বাতিল (services/turnoverLowBalanceReset.js), আর আটকে থাকা
//! গেটওয়ে-ডিপোজিট যাচাই (services/gatewayReconcile.js)।
use livo_core::js;
use serde_json::{json, Value};
use std::sync::Arc;
use tokio_postgres::GenericClient;

use crate::approve::Desk;
use crate::db::{Db, Noted};
use crate::gateway::{Store, Verdict};
use crate::pg::{first, rows};
use crate::purse::num;
use crate::referral::{after_deposit, knob, Count};

fn lost() -> String {
    "ডাটাবেস".into()
}
fn id(v: &Value) -> i32 {
    v.as_i64().unwrap_or(0) as i32
}

struct Floor {
    balance: f64,
    quiet: f64,
}
const BUSY: [&str; 9] = ["pending_bets", "pending_accas", "open_rounds", "open_dbg_bets", "open_live_bets", "open_sports_tickets", "live_in_flight", "dbg_in_flight", "recent_activity"];
/// খোলা বাজি, চলমান রাউন্ড বা সদ্য খেলা থাকলে প্রথম কারণটা; Some("") = কিছু নেই
async fn busy(db: &impl GenericClient, user: i32, f: &Floor) -> Option<&'static str> {
    let r = first(
        db,
        "SELECT
    EXISTS (SELECT 1 FROM bets WHERE user_id = $1 AND status = 'pending' AND COALESCE(is_demo, false) = false) AS pending_bets,
    EXISTS (SELECT 1 FROM accumulators WHERE user_id = $1 AND status = 'pending') AS pending_accas,
    EXISTS (SELECT 1 FROM game_rounds WHERE user_id = $1 AND settled_at IS NULL AND is_demo = false AND started_at > NOW() - INTERVAL '1 hour') AS open_rounds,
    EXISTS (SELECT 1 FROM dbg_bet_records WHERE user_id = $1 AND is_settled = false AND is_void = false AND COALESCE(bet_time, created_at) > NOW() - INTERVAL '72 hours') AS open_dbg_bets,
    EXISTS (SELECT 1 FROM live_bet_records WHERE user_id = $1 AND is_settled = false AND is_void = false AND COALESCE(bet_time, created_at) > NOW() - INTERVAL '72 hours') AS open_live_bets,
    EXISTS (SELECT 1 FROM provider_transactions d
             WHERE d.user_id = $1 AND d.provider = 'panda_sports' AND d.type = 'debit' AND d.round_id IS NOT NULL AND d.status = 'completed' AND d.created_at > NOW() - INTERVAL '72 hours'
               AND NOT EXISTS (SELECT 1 FROM provider_transactions c WHERE c.provider = d.provider AND c.round_id = d.round_id AND c.user_id = d.user_id AND c.type = 'credit')) AS open_sports_tickets,
    EXISTS (SELECT 1 FROM live_wallet_transfers WHERE user_id = $1 AND status IN ('pending','unknown','manual_review')) AS live_in_flight,
    EXISTS (SELECT 1 FROM dbg_transfers WHERE user_id = $1 AND status IN ('pending','unknown','manual_review')) AS dbg_in_flight,
    GREATEST(
      COALESCE((SELECT MAX(created_at) FROM bets WHERE user_id = $1), 'epoch'::timestamp)::timestamptz,
      COALESCE((SELECT MAX(created_at) FROM accumulators WHERE user_id = $1), 'epoch'::timestamp)::timestamptz,
      COALESCE((SELECT MAX(created_at) FROM coin_transactions WHERE user_id = $1), 'epoch'::timestamp)::timestamptz,
      COALESCE((SELECT MAX(created_at) FROM provider_transactions WHERE user_id = $1), 'epoch'::timestamptz),
      COALESCE((SELECT MAX(started_at) FROM game_rounds WHERE user_id = $1), 'epoch'::timestamp)::timestamptz,
      COALESCE((SELECT MAX(created_at) FROM turnover_events WHERE user_id = $1), 'epoch'::timestamp)::timestamptz
    ) > NOW() - make_interval(mins => $2) AS recent_activity",
        &[&user, &(f.quiet as i32)],
    )
    .await?;
    Some(BUSY.iter().find(|k| r[**k] == true).copied().unwrap_or(""))
}
pub async fn low_balance(pool: &Arc<Db>) -> Result<String, String> {
    let (f, list) = {
        let db = pool.get().await.ok_or_else(lost)?;
        let set = async |key: &str, usual: f64| Some(knob(&**db, key).await?.map(|v| js::number(&v)).filter(|n| n.is_finite() && *n >= 0.0).unwrap_or(usual));
        let f = Floor { balance: set("turnover_reset_balance", 10.0).await.ok_or_else(lost)?, quiet: set("turnover_reset_quiet_minutes", 5.0).await.ok_or_else(lost)?.max(1.0) };
        if !(f.balance > 0.0) {
            return Ok("বন্ধ (turnover_reset_balance = 0)".into());
        }
        let sql = "SELECT DISTINCT d.user_id FROM deposit_turnovers d JOIN users u ON u.id = d.user_id WHERE d.status = 'active' AND COALESCE(u.coins, 0) < $1::float8::numeric ORDER BY d.user_id LIMIT 200";
        let list = rows(&**db, sql, &[&f.balance]).await.ok_or_else(lost)?;
        (f, list)
    };
    let (mut tally, mut done) = (Count::default(), 0);
    for u in &list {
        let what = reset(pool, id(&u["user_id"]), &f).await.unwrap_or("error");
        done += usize::from(what == "reset");
        tally.add(what);
    }
    Ok(format!("{} জন দেখা হলো, {done} জনের টার্নওভার বাতিল — {}", list.len(), tally.text()))
}
async fn reset(pool: &Arc<Db>, user: i32, f: &Floor) -> Option<&'static str> {
    let early = busy(&**pool.get().await?, user, f).await?;
    if !early.is_empty() {
        return Some(early);
    }
    if let Some(why) = crate::sync::held(pool, user, f.balance).await {
        return Some(why);
    }
    let mut db = pool.get().await?;
    let tx = db.transaction().await.noted()?;
    let u = first(&*tx, "SELECT COALESCE(coins, 0) AS coins FROM users WHERE id = $1 FOR UPDATE", &[&user]).await?;
    if !u.is_object() || num(&u["coins"]) >= f.balance {
        return Some("has_balance");
    }
    let now = busy(&*tx, user, f).await?;
    if !now.is_empty() {
        return Some(now);
    }
    let gone = rows(&*tx, "UPDATE deposit_turnovers SET status = 'forfeited', reset_reason = 'low_balance', updated_at = NOW() WHERE user_id = $1 AND status = 'active' RETURNING id, COALESCE(required, 0) AS required, COALESCE(sports_done, 0) AS sports, COALESCE(casino_done, 0) AS casino", &[&user]).await?;
    if gone.is_empty() {
        return Some("none_active");
    }
    let left = gone.iter().fold(0.0, |s, r| s + (num(&r["required"]) - num(&r["sports"]) - num(&r["casino"])).max(0.0));
    let ids: Vec<&Value> = gone.iter().map(|r| &r["id"]).collect();
    let note = json!({ "entries": ids, "remaining": js::num((left * 100.0 + 0.5).floor() / 100.0), "balance": js::num(num(&u["coins"])), "threshold": js::num(f.balance) }).to_string();
    tx.execute("INSERT INTO activity_logs (user_id, action_type, details) VALUES ($1, 'turnover_low_balance_reset', $2)", &[&user, &note]).await.noted()?;
    tx.commit().await.noted()?;
    Some("reset")
}

/// টাকা কাটা গেছে কিন্তু খবর আসেনি এমন ডিপোজিট: গেটওয়েকে জিজ্ঞেস করে জমা বা বাতিল। নিশ্চিত না হলে যেমন আছে থাকে
pub async fn gateway(pool: &Arc<Db>, tz: &str) -> Result<String, String> {
    let Some(store) = Store::from_env() else { return Ok("SSLCommerz ক্রেডেনশিয়াল সেট নেই — কিছু করা হয়নি (fail-closed)".into()) };
    let env = |k: &str, usual: f64| std::env::var(k).ok().map(|v| js::number(&v)).filter(|n| n.is_finite() && *n != 0.0).unwrap_or(usual);
    let list = rows(
        &**pool.get().await.ok_or_else(lost)?,
        "SELECT id, amount, gateway_tran_id FROM payment_requests
          WHERE type = 'deposit' AND status = 'pending' AND gateway = 'sslcommerz' AND gateway_tran_id IS NOT NULL
            AND created_at < NOW() - $1::float8 * INTERVAL '1 minute' AND created_at > NOW() - $2::float8 * INTERVAL '1 day'
          ORDER BY last_reconciled_at ASC NULLS FIRST, created_at ASC LIMIT $3",
        &[&env("GATEWAY_RECONCILE_MIN_AGE_MIN", 20.0), &env("GATEWAY_RECONCILE_MAX_AGE_DAYS", 7.0), &(env("GATEWAY_RECONCILE_BATCH", 25.0) as i64)],
    )
    .await
    .ok_or_else(lost)?;
    let mut n = [0; 4];
    for r in &list {
        let end = check(pool, &store, tz, r).await;
        n[end.unwrap_or(3)] += 1;
        if let Some(db) = pool.get().await {
            db.execute("UPDATE payment_requests SET last_reconciled_at = NOW() WHERE id = $1", &[&id(&r["id"])]).await.noted();
        }
    }
    Ok(format!("{}টা আটকে থাকা রিকোয়েস্ট দেখা হলো — {} ক্রেডিট, {} reject, {} অপরিবর্তিত, {} এরর", list.len(), n[0], n[1], n[2], n[3]))
}
/// 0 জমা, 1 বাতিল, 2 যেমন ছিল; None = ভুল
async fn check(pool: &Arc<Db>, store: &Store, tz: &str, r: &Value) -> Option<usize> {
    let (request, tran) = (id(&r["id"]), r["gateway_tran_id"].as_str()?);
    let v = store.by_transaction(tran).await?;
    let verdict = store.settled(&v, num(&r["amount"]));
    if verdict == Verdict::Unsure {
        if matches!(v["status"].as_str(), Some("VALID" | "VALIDATED")) {
            eprintln!("[gateway] MISMATCH tran={tran} request_amount={} gateway_amount={} currency={} — pending রাখা হলো", js::string(&r["amount"]), v["amount"], v["currency"]);
        }
        return Some(2);
    }
    let mut db = pool.get().await?;
    let tx = db.transaction().await.noted()?;
    let desk = Desk { tx: &tx, tz };
    let Some(a) = desk.locked(request).await? else { return Some(2) };
    let proof = json!({ "reconciled": true, "verification": Some(&v["raw"]).filter(|r| js::truthy(r)).unwrap_or(&v) });
    let good = verdict == Verdict::Paid;
    tx.execute("UPDATE payment_requests SET gateway_response = $1, updated_at = NOW(), status = CASE WHEN $3 THEN status ELSE 'rejected' END WHERE id = $2 AND status = 'pending'", &[&proof, &request, &good]).await.noted()?;
    if good {
        desk.credit(&a).await?;
        tx.execute("INSERT INTO notifications (user_id, title, message, type) VALUES ($1, 'ডিপোজিট সম্পন্ন', $2, 'success')", &[&a.user, &format!("আপনার {} টাকার ডিপোজিট যাচাই করে যোগ করা হয়েছে।", a.amount)]).await.noted()?;
    }
    tx.commit().await.noted()?;
    drop(db);
    if good {
        after_deposit(pool, a.user, request).await;
        return Some(0);
    }
    Some(1)
}
