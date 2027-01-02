//! সাইটের মালিক: সব অ্যাডমিনের ওপরে একজনই। Render-এ OWNER_EMAIL ও OWNER_PASSWORD দিয়ে সার্ভার চালু হলে বসে।
//!
//! প্রথমবার: অ্যাকাউন্ট বানায়, আগের সব অ্যাডমিনকে সাধারণ ইউজার করে ও বের করে দেয়।
//! পরে একই মান থাকলে কিছু করে না, তাই প্যানেলে বদলানো পাসওয়ার্ড থাকে। নতুন OWNER_PASSWORD দিলে: পাসওয়ার্ড ও 2FA হারালেও ফেরার পথ।
//! ভূমিকা রক্ষা করে ডাটাবেসের trigger (keep_owner), আর অন্য অ্যাডমিনের হাত থেকে desk.rs।
use serde_json::{json, Value};
use std::sync::Arc;
use tokio_postgres::Transaction;

use crate::accounts::{random_hex, Accounts};
use crate::db::{Db, Noted};

const LEAST: u32 = 16;
/// একসাথে দুটো সার্ভার চালু হলেও একবারই
const LOCK: i64 = 0x6f77_6e65_7231;

fn lost() -> String {
    "ডাটাবেস; কিছু বদলায়নি".into()
}
fn var(k: &str) -> String {
    std::env::var(k).unwrap_or_default().trim().to_string()
}
fn good_email(e: &str) -> bool {
    e.split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && !b.starts_with('.') && !b.ends_with('.') && !b.contains('@')) && !e.contains(char::is_whitespace)
}
/// ছোট ও বড় হাতের অক্ষর, সংখ্যা ও চিহ্ন, চারটাই
fn mixed(p: &str) -> bool {
    p.chars().any(|c| c.is_ascii_lowercase()) && p.chars().any(|c| c.is_ascii_uppercase()) && p.chars().any(|c| c.is_ascii_digit()) && p.chars().any(|c| !c.is_alphanumeric() && !c.is_whitespace())
}
fn strong(password: &str, own: &[String]) -> Result<(), String> {
    let v = livo_core::password::validate(&json!({ "password": password, "own": own, "minLength": LEAST, "minLengthReason": "short" }));
    match v["reason"].as_str() {
        Some("short") => Err(format!("OWNER_PASSWORD কমপক্ষে {LEAST} অক্ষর হতে হবে")),
        Some("auth_password_own_identity") => Err("OWNER_PASSWORD-এ নিজের নাম, ইমেইল বা ফোন থাকা চলবে না".into()),
        _ if v["valid"] != true => Err("OWNER_PASSWORD খুব সাধারণ".into()),
        _ if !mixed(password) => Err("OWNER_PASSWORD-এ ছোট ও বড় হাতের ইংরেজি অক্ষর, সংখ্যা ও চিহ্ন, চারটাই লাগবে".into()),
        _ => Ok(()),
    }
}

/// এই ইউজার কি সাইটের মালিক
pub async fn is(db: &tokio_postgres::Client, user: i32) -> Option<bool> {
    db.query_one("SELECT EXISTS (SELECT 1 FROM owner_account WHERE user_id = $1)", &[&user]).await.noted()?.try_get(0).noted()
}

/// None = করার কিছু নেই
async fn set(pool: &Db) -> Result<Option<Value>, String> {
    let (email, password) = (var("OWNER_EMAIL"), var("OWNER_PASSWORD"));
    if email.is_empty() || password.is_empty() {
        return Ok(None);
    }
    if !good_email(&email) {
        return Err("OWNER_EMAIL ঠিক ইমেইল নয়".into());
    }
    let mut db = pool.get().await.ok_or_else(lost)?;
    let tx = db.transaction().await.noted().ok_or_else(lost)?;
    tx.execute("SELECT pg_advisory_xact_lock($1)", &[&LOCK]).await.noted().ok_or_else(lost)?;
    let now = tx.query_opt("SELECT setup_hash, LOWER(setup_email) = LOWER($1), user_id FROM owner_account", &[&email]).await.noted().ok_or_else(lost)?;
    let accounts = Accounts::from_env();
    let before: Option<i32> = now.as_ref().map(|r| r.get(2));
    // একই OWNER_EMAIL মানে একই মালিক, প্যানেলে ইমেইল পরে বদলে থাকলেও
    let same = now.as_ref().filter(|r| r.get(1)).and(before);
    if let Some(r) = now.as_ref().filter(|_| same.is_some()) {
        if accounts.matches(&password, Some(r.get(0))).await.ok_or("পাসওয়ার্ড মেলানো যায়নি")? {
            return Ok(None);
        }
    }
    // একই মালিকের নতুন পাসওয়ার্ড; ইমেইল আলাদা হলে সেই ইমেইলের অ্যাকাউন্ট নতুন মালিক
    let found = tx
        .query_opt("SELECT id, username::text, phone::text, full_name::text, agent_id IS NOT NULL FROM users WHERE CASE WHEN $2::int IS NULL THEN LOWER(email) = LOWER($1) ELSE id = $2 END ORDER BY (role = 'admin') DESC, id LIMIT 1", &[&email, &same])
        .await
        .noted()
        .ok_or_else(lost)?;
    if found.as_ref().is_some_and(|r| r.get(4)) {
        return Err("OWNER_EMAIL একজন এজেন্টের ইউজারের, অন্য ইমেইল দিন".into());
    }
    let mut own = vec![email.clone()];
    if let Some(r) = &found {
        own.extend((1..4).filter_map(|i| r.get::<_, Option<String>>(i)));
    }
    strong(&password, &own)?;
    let (hash, setup) = (accounts.hash(&password).await.ok_or("পাসওয়ার্ড")?, accounts.hash(&password).await.ok_or("পাসওয়ার্ড")?);
    tx.execute("DELETE FROM owner_account", &[]).await.noted().ok_or_else(lost)?;
    let id: i32 = match &found {
        Some(r) => r.get(0),
        None => {
            let name = format!("owner_{}", random_hex(4).ok_or_else(lost)?);
            let code = random_hex(4).ok_or_else(lost)?.to_uppercase();
            tx.query_one("INSERT INTO users (username, email, password, role, role_key, coins, referral_code, email_verified) VALUES ($1, $2, $3, 'admin', 'super_admin', 0, $4, true) RETURNING id", &[&name, &email, &hash, &code]).await.noted().ok_or_else(lost)?.get(0)
        }
    };
    // প্রথমবার বা মালিক বদলালে আগের সব অ্যাডমিন বাদ; শুধু পাসওয়ার্ড ফেরালে অন্যরা যেমন ছিল
    let fresh = before != Some(id);
    let mut gone: Vec<i32> = Vec::new();
    if fresh {
        let list = tx.query("UPDATE users SET role = 'user', role_key = NULL, telegram_user_id = NULL WHERE id <> $1 AND (role = 'admin' OR role_key IS NOT NULL) RETURNING id", &[&id]).await.noted().ok_or_else(lost)?;
        gone.extend(list.iter().map(|r| r.get::<_, i32>(0)));
    }
    // সাধারণ অ্যাকাউন্ট মালিক হলে আগে থেকে জোড়া Google বা Telegram দিয়ে যেন অন্য কেউ না ঢোকে
    tx.execute(
        "UPDATE users SET password = $1, password_changed_at = NOW(), password_unusable = false, must_reset_password = false, reset_token = NULL, reset_token_expiry = NULL, role = 'admin', role_key = 'super_admin', email_verified = true,
                email = CASE WHEN EXISTS (SELECT 1 FROM users x WHERE LOWER(x.email) = LOWER($3) AND x.id <> $2) THEN email ELSE $3 END,
                google_id = NULL, telegram_user_id = CASE WHEN role = 'admin' THEN telegram_user_id END,
                is_banned = false, banned_by_agent = false, deleted_at = NULL, self_exclude_until = NULL, totp_secret = NULL, totp_enabled = false, totp_backup_codes = NULL, totp_last_used_step = NULL WHERE id = $2",
        &[&hash, &id, &email],
    )
    .await
    .noted()
    .ok_or_else(lost)?;
    let mut out = gone.clone();
    out.push(id);
    sign_off(&tx, &out).await.ok_or_else(lost)?;
    tx.execute("INSERT INTO owner_account (id, user_id, setup_email, setup_hash) VALUES (1, $1, $2, $3)", &[&id, &email, &setup]).await.noted().ok_or_else(lost)?;
    let told = json!({ "targetUserId": id, "created": found.is_none(), "recovered": !fresh, "removedAdmins": gone });
    tx.execute("INSERT INTO audit_logs (actor_type, actor_username, action, category, status, risk_level, details) VALUES ('system', 'OWNER_SETUP', 'OWNER_ACCOUNT_SET', 'auth', 'success', 'critical', $1)", &[&told]).await.noted().ok_or_else(lost)?;
    tx.commit().await.noted().ok_or_else(lost)?;
    Ok(Some(told))
}
/// সব যন্ত্র থেকে বের
async fn sign_off(tx: &Transaction<'_>, who: &[i32]) -> Option<()> {
    for sql in [
        "UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = ANY($1) AND revoked_at IS NULL",
        "UPDATE device_sessions SET revoked_at = NOW() WHERE user_id = ANY($1) AND revoked_at IS NULL",
        "DELETE FROM user_sessions WHERE sess->'user'->>'id' = ANY(SELECT unnest($1::int[])::text)",
    ] {
        tx.execute(sql, &[&who]).await.noted()?;
    }
    Some(())
}

/// অনুরোধ নেওয়া শুরুর আগে। ভুল হলেও সাইট চলে, কারণটা লগে
pub async fn ready(jobs: &Arc<Db>) {
    if var("OWNER_EMAIL").is_empty() && var("OWNER_PASSWORD").is_empty() {
        return;
    }
    // সীমিত ইউজার owner_account লিখতে পারে না
    let own = match Db::for_owner() {
        Some(Ok(d)) => Some(d),
        Some(Err(e)) => return eprintln!("❌ মালিকের অ্যাকাউন্ট: {e}"),
        None => None,
    };
    match set(own.as_ref().unwrap_or(jobs)).await {
        Ok(None) => println!("👑 মালিকের অ্যাকাউন্ট আগের মতোই"),
        Ok(Some(v)) => {
            println!("👑 মালিকের অ্যাকাউন্ট বসেছে: #{}, বাদ পড়া অ্যাডমিন {} জন", v["targetUserId"], v["removedAdmins"].as_array().map_or(0, Vec::len));
            let fields = vec![("অ্যাকাউন্ট".into(), format!("user_id: {}", v["targetUserId"])), ("বাদ পড়া অ্যাডমিন".into(), v["removedAdmins"].as_array().map_or(0, Vec::len).to_string())];
            let text = crate::wire::Event { icon: "👑", title: if v["recovered"] == true { "মালিকের পাসওয়ার্ড Render থেকে ফেরানো হয়েছে" } else { "মালিকের অ্যাকাউন্ট বসানো হয়েছে" }, fields, level: "critical", ..Default::default() }.text();
            crate::wire::post(jobs, "security", text, false);
        }
        Err(e) => eprintln!("❌ মালিকের অ্যাকাউন্ট বসেনি: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules() {
        let own = ["malik@example.com".to_string()];
        // বানানো নমুনা; কোথাও ব্যবহার হয় না
        let file = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/security/ownerPasswords.json")).unwrap();
        let v: Value = serde_json::from_str(&file).unwrap();
        let (good, bad) = (v["good"].as_array().unwrap(), v["bad"].as_array().unwrap());
        assert!(good.len() == 1 && bad.len() == 6);
        assert!(good.iter().all(|p| strong(p.as_str().unwrap(), &own).is_ok()));
        for p in bad {
            assert!(strong(p.as_str().unwrap(), &own).is_err(), "{p}");
        }
        assert!(good_email("a@b.co") && !good_email("a@b") && !good_email("@b.co") && !good_email("a b@c.co") && !good_email("a@b@c.co"));
    }
}
