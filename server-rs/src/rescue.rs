//! অ্যাডমিন অ্যাকাউন্টে ঢোকার আর কোনো পথ না থাকলে: Render-এর Shell থেকে `livo_server reset-admin --yes`
//! (NEW_ADMIN_EMAIL ও NEW_ADMIN_PASSWORD env থেকে)। আগের সব সেশন ও রিফ্রেশ টোকেন বাতিল হয়, খাতায় ওঠে।
use serde_json::json;

use crate::accounts::{random_hex, Accounts};
use crate::db::{Db, Noted};

pub async fn admin(root: &std::path::Path, sure: bool) -> Result<String, String> {
    let var = |k: &str| std::env::var(k).unwrap_or_default().trim().to_string();
    let (email, password) = (var("NEW_ADMIN_EMAIL"), var("NEW_ADMIN_PASSWORD"));
    if !sure {
        return Err("নিশ্চিত করতে শেষে --yes লিখুন".into());
    }
    let good = email.split_once('@').is_some_and(|(a, b)| !a.is_empty() && !b.is_empty() && !b.contains('@')) && !email.contains(char::is_whitespace);
    if !good || password.is_empty() {
        return Err("NEW_ADMIN_EMAIL ও NEW_ADMIN_PASSWORD ঠিকভাবে সেট করা নেই".into());
    }
    let lost = || "ডাটাবেস; কোনো অ্যাকাউন্ট বদলায়নি".to_string();
    let pool = Db::for_jobs()?;
    let mut db = pool.get().await.ok_or_else(lost)?;
    let found = db.query_opt("SELECT id, username::text, email::text, phone::text, full_name::text FROM users WHERE LOWER(email) = LOWER($1) ORDER BY (role = 'admin') DESC, id ASC LIMIT 1", &[&email]).await.noted().ok_or_else(lost)?;
    let col = |i: usize| found.as_ref().and_then(|r| r.try_get::<_, Option<String>>(i).ok().flatten()).unwrap_or_default();
    let known = found.as_ref().and_then(|r| r.try_get::<_, i32>(0).ok());
    let own = [col(1), if known.is_some() { col(2) } else { email.clone() }, col(3), col(4)];
    let policy = livo_core::password::validate(&json!({ "password": password, "own": own, "minLength": 14, "minLengthReason": "profile_password_min_length_admin" }));
    if policy["valid"] != true {
        let why = policy["reason"].as_str().unwrap_or("profile_password_min_length_admin");
        let say = crate::texts::Languages::new(root).get(false).map(|t| t.get(why)).unwrap_or_else(|| why.into());
        return Err(format!("NEW_ADMIN_PASSWORD চলবে না: {say}"));
    }
    let hash = Accounts::from_env().hash(&password).await.ok_or("পাসওয়ার্ড")?;
    let tx = db.transaction().await.noted().ok_or_else(lost)?;
    let row = if let Some(id) = known {
        for sql in [
            "UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL",
            "UPDATE device_sessions SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL",
            "DELETE FROM user_sessions WHERE sess->'user'->>'id' = $1::int::text",
        ] {
            tx.execute(sql, &[&id]).await.noted().ok_or_else(lost)?;
        }
        tx.query_one("UPDATE users SET password = $1, role = 'admin', role_key = 'super_admin', email_verified = true, is_banned = false, deleted_at = NULL WHERE id = $2 RETURNING id, username::text", &[&hash, &id]).await
    } else {
        let hex = || random_hex(4).ok_or_else(lost);
        tx.query_one(
            "INSERT INTO users (username, email, password, role, role_key, coins, referral_code, email_verified) VALUES ($1, $2, $3, 'admin', 'super_admin', 0, $4, true) RETURNING id, username::text",
            &[&format!("admin_{}", hex()?), &email, &hash, &hex()?.to_uppercase()],
        )
        .await
    }
    .noted()
    .ok_or_else(lost)?;
    let (id, name): (i32, String) = (row.try_get(0).noted().ok_or_else(lost)?, row.try_get(1).noted().ok_or_else(lost)?);
    tx.execute(
        "INSERT INTO audit_logs (actor_type, actor_username, action, category, status, risk_level, details) VALUES ('system', 'ADMIN_RECOVERY', 'ADMIN_RECOVERY_EXECUTED', 'auth', 'success', 'critical', $1)",
        &[&json!({ "targetUserId": id, "created": known.is_none() })],
    )
    .await
    .noted()
    .ok_or_else(lost)?;
    tx.commit().await.noted().ok_or_else(lost)?;
    let text = crate::wire::Event { icon: "🚨", title: "অ্যাডমিন রিকভারি চালানো হয়েছে", fields: vec![("অ্যাকাউন্ট".into(), format!("user_id: {id}"))], ..Default::default() }.text();
    let letter = crate::wire::Letter { text, kind: "security", ..Default::default() };
    let _ = tokio::time::timeout(std::time::Duration::from_secs(15), crate::wire::send(&std::sync::Arc::new(pool), letter)).await;
    Ok(format!("✅ {} অ্যাকাউন্ট #{id} ({name}) এখন super_admin। /admin/login-এ ঢুকে NEW_ADMIN_EMAIL ও NEW_ADMIN_PASSWORD মুছে ফেলুন।", if known.is_some() { "বিদ্যমান" } else { "নতুন" }))
}
