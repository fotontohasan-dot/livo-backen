//! জালিয়াতির লক্ষণ খোঁজা (services/fraudDetection.js): রেজিস্ট্রেশন, লগইন, ভুল লগইন, লেনদেন। শুধু চিহ্ন দেয়, কাউকে আটকায় না।
use livo_core::js;
use serde_json::{json, Value};
use std::sync::Arc;

use crate::db::{Db, Noted};
use crate::pg::{first, rows, Args};
use crate::purse::num;

struct Sign {
    kind: &'static str,
    weight: i64,
    others: Vec<i64>,
    says: String,
}
fn sign(kind: &'static str, weight: i64, says: String) -> Sign {
    Sign { kind, weight, others: Vec::new(), says }
}
/// (ঝুঁকি, স্কোর)
fn risk(signs: &[Sign]) -> (&'static str, i64) {
    let most = signs.iter().map(|s| s.others.len()).max().unwrap_or(0);
    let has = |l: &[&str]| signs.iter().any(|s| l.contains(&s.kind));
    let high = has(&["repeated_failed_login_severe", "large_withdraw_new_device"]);
    let medium = has(&["rapid_registration", "rapid_transaction", "repeated_failed_login", "multiple_ip_change", "multiple_device_change", "unusual_login"]);
    let shared = signs.iter().any(|s| s.kind.starts_with("shared_"));
    let level = if most >= 3 || high || (medium && shared) { "high" } else if most >= 1 || medium { "medium" } else { "low" };
    let score = signs.iter().map(|s| s.weight + (s.others.len() as i64 * 5).min(20)).sum::<i64>();
    (level, score.clamp(0, 100))
}
async fn flag(pool: &Arc<Db>, user: i32, signs: &[Sign]) -> Option<()> {
    if signs.is_empty() {
        return Some(());
    }
    let (level, score) = risk(signs);
    let kinds: Vec<&str> = signs.iter().map(|s| s.kind).collect();
    let mut others: Vec<i32> = Vec::new();
    for o in signs.iter().flat_map(|s| &s.others) {
        if !others.contains(&(*o as i32)) {
            others.push(*o as i32);
        }
    }
    let reason = signs.iter().map(|s| s.says.as_str()).collect::<Vec<_>>().join("; ");
    let details: Value = signs.iter().map(|s| json!({ "type": s.kind, "relatedUsers": s.others, "relatedCount": s.others.len(), "description": s.says })).collect();
    let db = pool.get().await?;
    db.execute(
        "INSERT INTO fraud_flags (user_id, risk_level, risk_score, signal_types, reason, related_user_ids, details, status) VALUES ($1, $2, $3, $4, $5, $6, $7, 'open')",
        &[&user, &level, &(score as i32), &kinds, &reason, &others, &details],
    )
    .await
    .noted()?;
    let says = format!("ইউজার #{user} — ঝুঁকি: {} (স্কোর: {score}) — {reason}", level.to_uppercase());
    log(&db, "FRAUD_FLAG_CREATED", &says).await;
    Some(())
}
/// অ্যাডমিন খাতায় সিস্টেমের নামে
pub async fn log(db: &tokio_postgres::Client, action: &str, says: &str) {
    db.execute(
        "WITH a AS (INSERT INTO admin_logs (admin_username, action_type, details) VALUES ('SYSTEM', $1, $2)) INSERT INTO activity_logs (username, action_type, details) VALUES ('SYSTEM', $1, $2)",
        &[&action, &crate::redact::text(says)],
    ).await.noted();
}
async fn users(pool: &Arc<Db>, sql: &str, args: &Args<'_>) -> Option<Vec<i64>> {
    Some(rows(&**pool.get().await?, sql, args).await?.iter().filter_map(|r| r["user_id"].as_i64()).collect())
}
async fn count(pool: &Arc<Db>, sql: &str, args: &Args<'_>) -> Option<i64> {
    first(&**pool.get().await?, sql, args).await?["c"].as_i64()
}
fn text<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v[k].as_str().filter(|s| !s.is_empty())
}
fn shared(out: &mut Vec<Sign>, kind: &'static str, weight: i64, others: Vec<i64>, says: impl Fn(usize) -> String) {
    if !others.is_empty() {
        out.push(Sign { kind, weight, says: says(others.len()), others });
    }
}

async fn registration(pool: &Arc<Db>, user: i32, a: &Value) -> Option<()> {
    let mut s = Vec::new();
    let ip = text(a, "ip");
    if let Some(ip) = ip {
        let o = users(pool, "SELECT DISTINCT user_id FROM login_logs WHERE ip = $1 AND user_id IS NOT NULL AND user_id != $2", &[&ip, &user]).await?;
        shared(&mut s, "shared_ip", 15, o, |n| format!("IP ({ip}) আগে {n}টি অন্য অ্যাকাউন্টে ব্যবহৃত হয়েছে"));
    }
    if let Some(d) = text(a, "deviceFingerprint") {
        let o = users(pool, "SELECT DISTINCT user_id FROM login_logs WHERE device_fingerprint = $1 AND user_id IS NOT NULL AND user_id != $2", &[&d, &user]).await?;
        shared(&mut s, "shared_device", 20, o, |n| format!("ডিভাইস ফিঙ্গারপ্রিন্ট {n}টি অন্য অ্যাকাউন্টে ব্যবহৃত হয়েছে"));
    }
    if let Some(ip) = ip {
        let n = count(pool, "SELECT COUNT(*)::int AS c FROM users WHERE last_ip = $1 AND created_at > NOW() - INTERVAL '10 minutes'", &[&ip]).await?;
        if n >= 3 {
            s.push(sign("rapid_registration", 15, format!("একই IP থেকে 10 মিনিটে {n}টি রেজিস্ট্রেশন")));
        }
    }
    flag(pool, user, &s).await
}
async fn transaction(pool: &Arc<Db>, user: i32, kind: &str, a: &Value) -> Option<()> {
    let mut s = Vec::new();
    if let Some(acc) = text(a, "accountNumber") {
        let o = users(pool, "SELECT DISTINCT user_id FROM (SELECT user_id FROM bank_cards WHERE account_number = $1 UNION SELECT user_id FROM payment_requests WHERE account_number = $1) t WHERE user_id != $2", &[&acc, &user]).await?;
        shared(&mut s, "shared_payment_account", 25, o, |n| format!("পেমেন্ট অ্যাকাউন্ট ({acc}) {n}টি অন্য অ্যাকাউন্টে ব্যবহৃত হয়েছে"));
    }
    let n = count(pool, "SELECT COUNT(*)::int AS c FROM payment_requests WHERE user_id = $1 AND type = $2 AND created_at > NOW() - INTERVAL '10 minutes'", &[&user, &kind]).await?;
    if n >= 3 {
        s.push(sign("rapid_transaction", 15, format!("10 মিনিটে {n}টি {} রিকোয়েস্ট", if kind == "deposit" { "ডিপোজিট" } else { "উইথড্র" })));
    }
    let limit = std::env::var("FRAUD_LARGE_WITHDRAW_THRESHOLD").ok().and_then(|v| crate::referral::leading(&v)).unwrap_or(10_000.0).trunc();
    let amount = num(&a["amount"]);
    if kind == "withdraw" && a["isNewDevice"] == true && amount > 0.0 && amount >= limit {
        s.push(sign("large_withdraw_new_device", 30, format!("নতুন ডিভাইস থেকে {} টাকার উইথড্র রিকোয়েস্ট (থ্রেশহোল্ড: {})", js::string(&a["amount"]), js::num_str(limit))));
    }
    flag(pool, user, &s).await
}
async fn failed(pool: &Arc<Db>, p: &Value) -> Option<()> {
    let (ip, user) = (text(p, "ip"), p["userId"].as_i64().map(|n| n as i32));
    pool.get().await?.execute("INSERT INTO failed_login_attempts (identifier, user_id, ip, user_agent) VALUES ($1, $2, $3, $4)", &[&text(p, "identifier"), &user, &ip, &text(p, "userAgent")]).await.noted()?;
    crate::sentinel::wrong_login(pool, ip).await;
    // যে অ্যাকাউন্ট নেই তার চিহ্ন হয় না, শুধু খাতায় থাকে
    let Some(user) = user else { return Some(()) };
    let n = count(pool, "SELECT COUNT(*)::int AS c FROM failed_login_attempts WHERE (user_id = $1 OR ip = $2) AND created_at > NOW() - INTERVAL '15 minutes'", &[&user, &ip]).await?;
    if n < 5 {
        return Some(());
    }
    let says = format!("15 মিনিটে {n}টি ব্যর্থ লগইন প্রচেষ্টা — সম্ভাব্য ব্রুট-ফোর্স");
    flag(pool, user, &[if n >= 10 { sign("repeated_failed_login_severe", 35, says) } else { sign("repeated_failed_login", 20, says) }]).await
}
async fn login(pool: &Arc<Db>, user: i32, a: &Value) -> Option<()> {
    let mut s = Vec::new();
    if let Some(place) = text(a, "location").filter(|l| a["isNewDevice"] == true && !["Unknown", "Local/Unknown"].contains(l)) {
        s.push(sign("unusual_login", 10, format!("নতুন ডিভাইস থেকে অস্বাভাবিক লগইন — লোকেশন: {place}, IP: {}", text(a, "ip").unwrap_or("undefined"))));
    }
    for (col, kind, what) in [("ip", "multiple_ip_change", "IP"), ("device_signature", "multiple_device_change", "ডিভাইস")] {
        let n = count(pool, &format!("SELECT COUNT(DISTINCT {col})::int AS c FROM login_logs WHERE user_id = $1 AND {col} IS NOT NULL AND created_at > NOW() - INTERVAL '24 hours'"), &[&user]).await?;
        if n >= 3 {
            s.push(sign(kind, 15, format!("24 ঘণ্টায় {n}টি আলাদা {what} থেকে লগইন")));
        }
    }
    flag(pool, user, &s).await
}
/// একই মানুষের আরেকটা অ্যাকাউন্ট (services/duplicateDetection.js evaluateDuplicateAccount)
pub async fn twin(pool: &Arc<Db>, user: i32, ip: &str, print: Option<&str>, mark: Option<&str>, d: &crate::after::Device) -> Option<()> {
    let mut found: Vec<(&str, i64, Vec<i64>, String)> = Vec::new();
    let mut same = match print {
        Some(p) => users(pool, "SELECT DISTINCT user_id FROM login_logs WHERE device_fingerprint = $1 AND user_id IS NOT NULL AND user_id != $2", &[&p, &user]).await?,
        None => Vec::new(),
    };
    if let Some(m) = mark {
        for u in users(pool, "SELECT DISTINCT user_id FROM device_sessions WHERE device_signature = $1 AND user_id IS NOT NULL AND user_id != $2", &[&m, &user]).await? {
            if !same.contains(&u) {
                same.push(u);
            }
        }
    }
    found.push(("shared_device", 40, same.clone(), format!("ডিভাইস ফিঙ্গারপ্রিন্ট {}টি অন্য অ্যাকাউন্টে মিলেছে", same.len())));
    if !ip.is_empty() {
        let o = users(pool, "SELECT DISTINCT user_id FROM login_logs WHERE ip = $1 AND user_id IS NOT NULL AND user_id != $2", &[&ip, &user]).await?;
        let says = format!("IP ({ip}) {}টি অন্য অ্যাকাউন্টে ব্যবহৃত হয়েছে", o.len());
        found.push(("shared_ip", 25, o, says));
    }
    let o = users(pool, "SELECT DISTINCT user_id FROM device_sessions WHERE browser = $1 AND os = $2 AND user_id IS NOT NULL AND user_id != $3", &[&d.browser, &d.os, &user]).await?;
    let says = format!("একই ব্রাউজার/OS ({} · {}) {}টি অন্য অ্যাকাউন্টে পাওয়া গেছে", d.browser, d.os, o.len());
    found.push(("shared_browser", 15, o, says));
    found.retain(|s| !s.2.is_empty());
    if found.is_empty() {
        return Some(());
    }
    let score = found.iter().map(|s| s.1 + (s.2.len() as i64 - 1) * 8).sum::<i64>().min(100) as i32;
    let kinds: Vec<&str> = found.iter().map(|s| s.0).collect();
    let mut all: Vec<i32> = Vec::new();
    for u in found.iter().flat_map(|s| &s.2) {
        if !all.contains(&(*u as i32)) {
            all.push(*u as i32);
        }
    }
    let reason = found.iter().map(|s| s.3.as_str()).collect::<Vec<_>>().join("; ");
    let details: Value = found.iter().map(|s| json!({ "type": s.0, "relatedUsers": s.2, "description": s.3 })).collect();
    let db = pool.get().await?;
    db.execute("INSERT INTO duplicate_account_flags (user_id, matched_user_ids, match_types, risk_score, reason, details, status) VALUES ($1, $2, $3, $4, $5, $6, 'open')", &[&user, &all, &kinds, &score, &reason, &details]).await.noted()?;
    log(&db, "DUPLICATE_ACCOUNT_DETECTED", &format!("ইউজার #{user} — Risk Score: {score} — {reason}")).await;
    Some(())
}
/// কিউর fraud_scan
pub async fn scan(pool: &Arc<Db>, p: &Value) -> Result<(), String> {
    let user = p["userId"].as_i64().unwrap_or(0) as i32;
    let kind = p["kind"].as_str().unwrap_or("");
    let done = match kind {
        "registration" => registration(pool, user, &p["args"]).await,
        "login" => login(pool, user, &p["args"]).await,
        "failed_login" => failed(pool, p).await,
        "transaction" => transaction(pool, user, text(p, "txType").unwrap_or(""), &p["args"]).await,
        _ => return Err(format!("অজানা fraud_scan job kind: \"{kind}\"")),
    };
    done.ok_or_else(|| "ডাটাবেস".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels() {
        let with = |kind, weight, n: i64| Sign { kind, weight, others: (0..n).collect(), says: String::new() };
        assert_eq!(risk(&[with("shared_ip", 15, 1)]), ("medium", 20));
        assert_eq!(risk(&[with("shared_ip", 15, 3)]), ("high", 30));
        assert_eq!(risk(&[with("unusual_login", 10, 0)]), ("medium", 10));
        assert_eq!(risk(&[with("shared_device", 20, 1), with("rapid_registration", 15, 0)]), ("high", 40));
        assert_eq!(risk(&[with("repeated_failed_login_severe", 35, 0)]), ("high", 35));
    }
}
