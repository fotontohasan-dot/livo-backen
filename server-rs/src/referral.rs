//! রেফারেলের টাকা (services/referralRewards.js): প্রথম যোগ্য ডিপোজিটে একবার বোনাস, আর বন্ধুর ডিপোজিট পুরো শেষ হলে কমিশন।
//! সংখ্যাগুলো অ্যাডমিন সেটিং, না থাকলে native/data/money.json। একজন রেফার-করা ইউজারে বোনাস একবারই, একটা সাইকেলে কমিশন একবারই।
use livo_core::{js, money};
use serde_json::{json, Map, Value};
use std::sync::Arc;
use tokio_postgres::Transaction;

use crate::claims::bonus_turnover;
use crate::db::{Db, Noted};
use crate::pg::{first, rows, Args};
use crate::purse::num;
use crate::rewards::{rule, rules};

pub async fn knob(db: &impl tokio_postgres::GenericClient, key: &str) -> Option<Option<String>> {
    Some(first(db, "SELECT value::text AS v FROM site_settings WHERE key = $1", &[&key]).await?["v"].as_str().map(String::from))
}
fn above_zero(v: Option<String>) -> Option<f64> {
    v.map(|v| js::number(&v)).filter(|n| n.is_finite() && *n > 0.0)
}
fn id(v: &Value) -> i64 {
    v.as_i64().or_else(|| v.as_str()?.parse().ok()).unwrap_or(0)
}

/// [{min, amount}]: min ক্রমে বাড়ে; ভুল হলে None
fn slabs(raw: &str) -> Option<Value> {
    let list: Value = serde_json::from_str(raw).ok()?;
    let (mut last, mut out) = (-1.0, Vec::new());
    for t in list.as_array().filter(|l| !l.is_empty())? {
        let (min, amount) = (loose(t.get("min")), loose(t.get("amount")));
        (min.is_finite() && min > 0.0 && min > last && amount.is_finite() && amount >= 0.0).then_some(())?;
        last = min;
        out.push(json!({ "min": js::num(min), "amount": js::num(amount) }));
    }
    Some(out.into())
}
/// [{max, amount}]: শেষটার max নেই
fn tiers(raw: &str) -> Option<Value> {
    let list: Value = serde_json::from_str(raw).ok()?;
    let list = list.as_array().filter(|l| !l.is_empty())?;
    let (mut last, mut out) = (0.0, Vec::new());
    for (i, t) in list.iter().enumerate() {
        let amount = loose(t.get("amount"));
        (amount.is_finite() && amount >= 0.0).then_some(())?;
        let max = t.get("max").filter(|m| !m.is_null());
        if i + 1 == list.len() {
            max.is_none().then_some(())?;
        } else {
            let m = loose(max);
            (m.is_finite() && m.fract() == 0.0 && m > last).then_some(())?;
            last = m;
        }
        out.push(json!({ "max": max.map(|m| js::num(loose(Some(m)))), "amount": js::num(amount) }));
    }
    Some(out.into())
}
/// JS Number(v)
fn loose(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(v) if v.is_number() || v.is_string() => js::number(&js::string(v)),
        _ => f64::NAN,
    }
}

struct Rules {
    slab: bool,
    least: f64,
    steps: Value,
    cap: f64,
}
async fn read(db: &impl tokio_postgres::GenericClient) -> Option<Rules> {
    let slab = !std::env::var("REFERRAL_BONUS_MODE").is_ok_and(|v| v.to_lowercase() == "tier");
    let usual = &rules()["referral"];
    let least = above_zero(knob(db, "referral_min_deposit").await?).or_else(|| above_zero(std::env::var("REFERRAL_MIN_DEPOSIT").ok())).or_else(|| rule("/referral/minDeposit"))?;
    let steps = if slab { knob(db, "referral_slabs").await?.and_then(|r| slabs(&r)).unwrap_or_else(|| usual["slabs"].clone()) } else { knob(db, "referral_tiers").await?.and_then(|r| tiers(&r)).unwrap_or_else(|| usual["tiers"].clone()) };
    let cap = above_zero(knob(db, "referral_bonus_cap").await?).or_else(|| rule("/referral/cap"))?;
    Some(Rules { slab, least, steps, cap })
}

/// একই মানুষের দুই অ্যাকাউন্টের লক্ষণ: (কারণ, প্রমাণ)। একই IP শুধু নোট।
async fn evidence(tx: &Transaction<'_>, by: i32, user: i32) -> Option<(Vec<&'static str>, Map<String, Value>)> {
    let ids = |l: &[Value]| l.iter().map(|r| r["id"].clone()).collect::<Vec<_>>();
    let mut out = Map::from_iter([("checked_at".to_string(), Value::from(crate::wire::now_iso()))]);
    let mut why = Vec::new();
    let has = async |sql: &str, args: &Args<'_>| Some(first(tx, sql, args).await?.is_object());
    // +880 আর 0 দিয়ে শুরু এক ধরা হয়: শেষ ১০ অঙ্ক
    let phones = rows(
        tx,
        "SELECT o.id FROM users u JOIN users o ON o.id <> u.id AND RIGHT(REGEXP_REPLACE(COALESCE(o.phone,''), '[^0-9]', '', 'g'), 10) = RIGHT(REGEXP_REPLACE(u.phone, '[^0-9]', '', 'g'), 10)
          WHERE u.id = $1 AND LENGTH(REGEXP_REPLACE(COALESCE(u.phone,''), '[^0-9]', '', 'g')) >= 10 LIMIT 20",
        &[&user],
    )
    .await?;
    let found = |l: &[Value]| json!({ "related_users": ids(l), "with_referrer": l.iter().any(|r| r["id"] == by) });
    if !phones.is_empty() {
        why.push("phone_match");
        out.insert("phone_match".into(), found(&phones));
    }
    let pay = rows(
        tx,
        "WITH mine AS (
           SELECT DISTINCT account_number AS acc FROM payment_requests WHERE user_id = $1 AND account_number IS NOT NULL AND account_number <> ''
           UNION SELECT DISTINCT account_number FROM bank_cards WHERE user_id = $1 AND account_number IS NOT NULL AND account_number <> '')
         SELECT DISTINCT user_id AS id FROM (
           SELECT pr.user_id FROM payment_requests pr JOIN mine ON pr.account_number = mine.acc WHERE pr.user_id IS NOT NULL AND pr.user_id <> $1
           UNION SELECT bc.user_id FROM bank_cards bc JOIN mine ON bc.account_number = mine.acc WHERE bc.user_id IS NOT NULL AND bc.user_id <> $1) x LIMIT 20",
        &[&user],
    )
    .await?;
    if !pay.is_empty() {
        why.push("payment_account_match");
        out.insert("payment_account_match".into(), found(&pay));
    }
    if has("SELECT 1 AS x FROM login_logs a JOIN login_logs b ON a.device_fingerprint = b.device_fingerprint WHERE a.user_id = $1 AND b.user_id = $2 AND a.device_fingerprint IS NOT NULL AND a.device_fingerprint <> '' LIMIT 1", &[&by, &user]).await? {
        why.push("device_match");
        out.insert("device_match".into(), json!({ "with_referrer": true }));
    }
    if has("SELECT 1 AS x FROM login_logs a JOIN login_logs b ON a.ip = b.ip WHERE a.user_id = $1 AND b.user_id = $2 AND a.ip IS NOT NULL LIMIT 1", &[&by, &user]).await? {
        out.insert("ip_match_note".into(), "একই IP — শুধু নোট, স্বয়ংক্রিয় ফ্ল্যাগ নয়".into());
    }
    Some((why, out))
}

/// None = কিছু ভুল হয়েছে, পরে আবার (retry_pending)
async fn reward(tx: &Transaction<'_>, r: &Rules, user: i32, deposit: i32) -> Option<&'static str> {
    let ref_row = first(tx, "SELECT referrer_id FROM referrals WHERE referred_id = $1", &[&user]).await?;
    let Some(by) = ref_row["referrer_id"].as_i64().map(|n| n as i32) else { return Some("no_referral") };
    // একই রেফারারের দুটো পেআউট পাশাপাশি চললে ধাপ গোনা ভুল হতো
    first(tx, "SELECT pg_advisory_xact_lock(hashtext($1))::text AS x", &[&format!("referral_rewards:{by}")]).await?;
    let had = first(tx, "SELECT id, status, qualifying_deposit_id FROM referral_rewards WHERE referred_user_id = $1 FOR UPDATE", &[&user]).await?;
    if had.is_object() && had["status"] != "retry_pending" {
        return Some("already_processed");
    }
    let deposit = had["qualifying_deposit_id"].as_i64().map_or(deposit, |n| n as i32);
    let d = first(tx, "SELECT user_id, amount FROM payment_requests WHERE id = $1 AND type = 'deposit' AND status = 'approved'", &[&deposit]).await?;
    if id(&d["user_id"]) != i64::from(user) {
        return Some("not_qualifying");
    }
    let paid = num(&d["amount"]);
    if paid < r.least {
        return Some("below_min");
    }
    let put = async |status: &str, tier: Option<i16>, amount: f64, why: Option<&str>, proof: Option<Value>| {
        let amount = js::num_str(amount);
        let sql = if had.is_object() {
            "UPDATE referral_rewards SET status = $2::text, tier = $3, amount = $4::text::numeric, qualifying_deposit_id = $5, review_reason = $6, evidence = $7, paid_at = CASE WHEN $2::text = 'paid' THEN NOW() END, referrer_id = COALESCE(referrer_id, $8)
              WHERE referred_user_id = $1 AND status = 'retry_pending' RETURNING id"
        } else {
            "INSERT INTO referral_rewards (referred_user_id, referrer_id, status, tier, amount, qualifying_deposit_id, review_reason, evidence, paid_at)
             VALUES ($1, $8, $2::text, $3, $4::text::numeric, $5, $6, $7, CASE WHEN $2::text = 'paid' THEN NOW() END) ON CONFLICT (referred_user_id) DO NOTHING RETURNING id"
        };
        Some(tx.query_opt(sql, &[&user, &status, &tier, &amount, &deposit, &why, &proof, &by]).await.noted()?.is_some())
    };
    if by == user {
        put("rejected", None, 0.0, Some("self_referral"), None).await?;
        return Some("rejected");
    }
    let (why, mut proof) = evidence(tx, by, user).await?;
    if !why.is_empty() {
        put("pending_review", None, 0.0, Some(&why.join(",")), Some(proof.into())).await?;
        return Some("pending_review");
    }
    let (tier, amount) = if r.slab {
        let hit = money::referral_slab(&json!({ "amount": paid, "slabs": r.steps, "cap": r.cap }));
        if hit.is_null() {
            return Some("below_min");
        }
        proof.extend([("mode".into(), "slab".into()), ("qualifying_amount".into(), js::num(paid))]);
        (hit["slab"].as_i64()?, hit["amount"].as_f64()?)
    } else {
        let n = first(tx, "SELECT COUNT(*)::int AS n FROM referral_rewards WHERE referrer_id = $1 AND status = 'paid'", &[&by]).await?["n"].as_i64()?;
        let hit = money::referral_tier(&json!({ "ordinal": n + 1, "tiers": r.steps }));
        proof.insert("mode".into(), "tier".into());
        (hit["tier"].as_i64()?, hit["amount"].as_f64()?)
    };
    if !put("paid", Some(tier as i16), amount, None, Some(proof.into())).await? {
        return Some("already_processed");
    }
    pay(tx, by, user, amount, "রেফারেল প্রথম-ডিপোজিট বোনাস", &format!("আপনার রেফার করা বন্ধু প্রথম ডিপোজিট করেছে! আপনি {} টাকা বোনাস পেয়েছেন। (উইথড্রর আগে টার্নওভার শর্ত পূরণ করতে হবে)", js::num_str(amount))).await?;
    Some("paid")
}
/// টাকা, টার্নওভারের শর্ত, খাতা ও বার্তা একই ট্রানজ্যাকশনে
async fn pay(tx: &Transaction<'_>, by: i32, user: i32, amount: f64, note: &str, says: &str) -> Option<()> {
    let sum = js::num_str(amount);
    let run = async |sql: &str, args: &Args<'_>| tx.execute(sql, args).await.noted();
    run("UPDATE users SET coins = coins + $1::text::numeric WHERE id = $2", &[&sum, &by]).await?;
    bonus_turnover(tx, by, "referral", amount, None).await?;
    run("INSERT INTO referral_commissions (earner_id, from_user_id, level, amount, reason) VALUES ($1, $2, 0, $3::text::numeric, 'first_deposit')", &[&by, &user, &sum]).await?;
    run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::text::numeric, 'referral_bonus', $3)", &[&by, &sum, &note]).await?;
    run("UPDATE referrals SET first_deposit_done = true WHERE referred_id = $1", &[&user]).await?;
    run("INSERT INTO notifications (user_id, title, message, type) VALUES ($1, 'রেফারেল বোনাস!', $2, 'success')", &[&by, &says]).await?;
    Some(())
}
/// ডিপোজিট কমিট হওয়ার পরে। ডিপোজিট কখনো এর জন্য আটকায় না; ভুল হলে retry_pending থাকে।
pub async fn after_deposit(pool: &Arc<Db>, user: i32, deposit: i32) -> &'static str {
    let done = async {
        let mut db = pool.get().await?;
        let r = read(&**db).await?;
        let tx = db.transaction().await.noted()?;
        let out = reward(&tx, &r, user, deposit).await?;
        tx.commit().await.noted()?;
        Some(out)
    }
    .await;
    if done.is_none() {
        eprintln!("[referral] ইউজার #{user}: বোনাসের হিসাব হয়নি, পরে আবার (retry_pending)");
        if let Some(db) = pool.get().await {
            db.execute(
                "INSERT INTO referral_rewards (referred_user_id, referrer_id, status, qualifying_deposit_id, review_reason)
                 SELECT $1, referrer_id, 'retry_pending', $2, 'engine error — retry pending' FROM referrals WHERE referred_id = $1 ON CONFLICT (referred_user_id) DO NOTHING",
                &[&user, &deposit],
            )
            .await
            .noted();
        }
    }
    if cycle(pool, user, deposit).await.is_none() {
        eprintln!("[referral] ইউজার #{user}: ডিপোজিট #{deposit} সাইকেলে ওঠেনি");
    }
    done.unwrap_or("error")
}
/// ডিপোজিটটা খোলা সাইকেলে যোগ, না থাকলে নতুন
async fn cycle(pool: &Arc<Db>, user: i32, deposit: i32) -> Option<()> {
    let mut db = pool.get().await?;
    let tx = db.transaction().await.noted()?;
    let d = first(&*tx,
        "SELECT p.amount::text AS amount, r.referrer_id FROM payment_requests p JOIN referrals r ON r.referred_id = p.user_id WHERE p.id = $1 AND p.user_id = $2 AND p.type = 'deposit' AND p.status = 'approved' AND r.referrer_id <> $2",
        &[&deposit, &user],
    )
    .await?;
    let (Some(amount), Some(by)) = (d["amount"].as_str(), d["referrer_id"].as_i64()) else { return Some(()) };
    first(&*tx, "SELECT pg_advisory_xact_lock(hashtext($1))::text AS x", &[&format!("referral_cycle:{user}")]).await?;
    let open = first(&*tx, "SELECT id, $2 = ANY(deposit_ids) AS has FROM referral_deposit_cycles WHERE referred_user_id = $1 AND status = 'open' FOR UPDATE", &[&user, &deposit]).await?;
    if open["has"] == true {
        return Some(());
    }
    if open.is_object() {
        tx.execute("UPDATE referral_deposit_cycles SET deposited = deposited + $2::text::numeric, deposit_ids = array_append(deposit_ids, $3) WHERE id = $1", &[&id(&open["id"]), &amount, &deposit]).await.noted()?;
    } else {
        tx.execute("INSERT INTO referral_deposit_cycles (referred_user_id, referrer_id, deposited, deposit_ids) VALUES ($1, $2, $3::text::numeric, ARRAY[$4::int])", &[&user, &(by as i32), &amount, &deposit]).await.noted()?;
    }
    tx.commit().await.noted()
}

// ---------- ডিপোজিট পুরো শেষ হলে কমিশন ----------
/// গোনার ক্রম: যেটা আগে এসেছে আগে
#[derive(Default)]
pub struct Count(Map<String, Value>);
impl Count {
    pub fn add(&mut self, what: &str) {
        let n = self.0.get(what).and_then(Value::as_i64).unwrap_or(0) + 1;
        self.0.insert(what.into(), n.into());
    }
    pub fn text(self) -> String {
        Value::from(self.0).to_string()
    }
}
pub async fn losses(pool: &Arc<Db>) -> Result<String, String> {
    let lost = || String::from("ডাটাবেস");
    let floor = rule("/referral/lossBalance").ok_or_else(lost)?;
    let (percent, list) = {
        let db = pool.get().await.ok_or_else(lost)?;
        let set = knob(&**db, "referral_loss_commission_percent").await.ok_or_else(lost)?;
        let percent = set.and_then(|v| leading(&v)).filter(|n| (0.0..=100.0).contains(n)).or_else(|| rule("/referral/lossPercent")).ok_or_else(lost)?;
        let sql = "SELECT c.id, c.referred_user_id FROM referral_deposit_cycles c JOIN users u ON u.id = c.referred_user_id WHERE c.status = 'open' AND COALESCE(u.coins, 0) < $1::float8::numeric ORDER BY c.id LIMIT 100";
        (percent, rows(&**db, sql, &[&floor]).await.ok_or_else(lost)?)
    };
    let mut tally = Count::default();
    for c in &list {
        // প্রোভাইডারকে জিজ্ঞেস ট্রানজ্যাকশনের বাইরে; না জানা গেলে এখন দেওয়া হয় না
        if crate::sync::live_held(pool, id(&c["referred_user_id"]) as i32, floor).await {
            tally.add("live_casino_balance");
            continue;
        }
        tally.add(settle(pool, id(&c["id"]), percent, floor).await.unwrap_or("error"));
    }
    Ok(format!("{}টা খোলা সাইকেল দেখা হলো — {}", list.len(), tally.text()))
}
/// JS parseFloat
pub fn leading(v: &str) -> Option<f64> {
    let t = js::trim(v);
    (1..=t.len()).rev().filter(|n| t.is_char_boundary(*n)).find_map(|n| t[..n].parse::<f64>().ok().filter(|_| t[..n].bytes().all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b))))
}
async fn settle(pool: &Arc<Db>, cycle: i64, percent: f64, floor: f64) -> Option<&'static str> {
    let mut db = pool.get().await?;
    let tx = db.transaction().await.noted()?;
    let c = first(&*tx, "SELECT referred_user_id, referrer_id, deposited FROM referral_deposit_cycles WHERE id = $1 AND status = 'open' FOR UPDATE", &[&cycle]).await?;
    if !c.is_object() {
        return Some("gone");
    }
    let (user, by) = (id(&c["referred_user_id"]) as i32, id(&c["referrer_id"]) as i32);
    let u = first(&*tx, "SELECT COALESCE(coins, 0) AS coins FROM users WHERE id = $1 FOR UPDATE", &[&user]).await?;
    if !u.is_object() || num(&u["coins"]) >= floor {
        return Some("still_has_balance");
    }
    let quiet = rule("/referral/lossQuietMinutes")?;
    let b = first(&*tx,
        "SELECT EXISTS (SELECT 1 FROM bets WHERE user_id = $1 AND status = 'pending') OR EXISTS (SELECT 1 FROM accumulators WHERE user_id = $1 AND status = 'pending')
             OR GREATEST(COALESCE((SELECT MAX(created_at) FROM bets WHERE user_id = $1), 'epoch'::timestamp),
                         COALESCE((SELECT MAX(created_at) FROM coin_transactions WHERE user_id = $1), 'epoch'::timestamp),
                         COALESCE((SELECT MAX(created_at) FROM provider_transactions WHERE user_id = $1), 'epoch'::timestamp)) > NOW() - $2::float8 * INTERVAL '1 minute' AS busy,
           EXISTS (SELECT 1 FROM live_wallet_transfers WHERE user_id = $1 AND status IN ('pending','unknown','manual_review'))
             OR COALESCE((SELECT last_known_balance FROM live_casino_accounts WHERE user_id = $1), 0) >= $3::float8::numeric AS live,
           EXISTS (SELECT 1 FROM payment_requests WHERE user_id = $1 AND type = 'withdraw' AND status IN ('pending','approved') AND created_at >= (SELECT opened_at FROM referral_deposit_cycles WHERE id = $4)) AS drawn,
           (SELECT status FROM referral_rewards WHERE referred_user_id = $1) AS reward",
        &[&user, &quiet, &floor, &cycle],
    )
    .await?;
    if b["busy"] == true {
        return Some("not_settled_yet");
    }
    if b["live"] == true {
        return Some("live_casino_balance");
    }
    let due = money::money_loss_commission(num(&c["deposited"]), percent);
    let (status, due) = if b["drawn"] == true {
        ("closed_withdrawn", 0.0)
    } else if matches!(b["reward"].as_str(), Some("pending_review" | "rejected" | "reversed")) {
        ("closed_held", 0.0)
    } else if due > 0.0 {
        ("lost_paid", due)
    } else {
        ("closed_zero", 0.0)
    };
    let sum = js::num_str(due);
    let run = async |sql: &str, args: &Args<'_>| tx.execute(sql, args).await.noted();
    run("UPDATE referral_deposit_cycles SET status = $2, commission = $3::text::numeric, closed_at = NOW() WHERE id = $1", &[&cycle, &status, &sum]).await?;
    if status == "lost_paid" {
        let p = js::num_str(percent);
        run("UPDATE users SET coins = coins + $1::text::numeric WHERE id = $2", &[&sum, &by]).await?;
        bonus_turnover(&tx, by, "referral_commission", due, None).await?;
        run("INSERT INTO referral_commissions (earner_id, from_user_id, level, amount, reason, cycle_id) VALUES ($1, $2, 1, $3::text::numeric, 'loss_commission', $4)", &[&by, &user, &sum, &cycle]).await?;
        run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::text::numeric, 'referral_commission', $3)", &[&by, &sum, &format!("রেফারেল ডিপোজিট-হার কমিশন ({p}%)")]).await?;
        run("INSERT INTO notifications (user_id, title, message, type) VALUES ($1, 'রেফারেল কমিশন!', $2, 'success')", &[&by, &format!("আপনার রেফার করা বন্ধুর ডিপোজিট করা টাকা সম্পূর্ণ শেষ হওয়ায় আপনি {sum} টাকা ({p}%) কমিশন পেয়েছেন।")]).await?;
    }
    tx.commit().await.noted()?;
    Some(status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps() {
        assert_eq!(slabs(r#"[{"min":"500","amount":50},{"min":1000,"amount":100}]"#), Some(json!([{ "min": 500, "amount": 50 }, { "min": 1000, "amount": 100 }])));
        for bad in ["[]", "x", r#"[{"min":0,"amount":1}]"#, r#"[{"min":5,"amount":1},{"min":5,"amount":2}]"#, r#"[{"min":5}]"#] {
            assert_eq!(slabs(bad), None, "{bad}");
        }
        assert!(tiers(r#"[{"max":5,"amount":100},{"max":null,"amount":200}]"#).is_some());
        for bad in [r#"[{"max":5,"amount":100}]"#, r#"[{"max":5,"amount":1},{"max":5,"amount":1},{"amount":2}]"#] {
            assert_eq!(tiers(bad), None, "{bad}");
        }
        assert_eq!((leading("0.8%"), leading("12"), leading("x"), leading("")), (Some(0.8), Some(12.0), None, None));
    }
}
