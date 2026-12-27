//! অ্যাডমিন অ্যাকাউন্টে ঢোকার আর কোনো পথ না থাকলে: Render-এর Shell থেকে `livo_server reset-admin --yes`
//! (NEW_ADMIN_EMAIL ও NEW_ADMIN_PASSWORD env থেকে)। আগের সব সেশন ও রিফ্রেশ টোকেন বাতিল হয়, খাতায় ওঠে।
//! আরও দুটো হাতে চালানোর কাজ: কার্ডের নামের ঘরে নাম ছাড়া যা আছে তা সরানো, পুরনো উইথড্র-এর খাতা পূরণ।
//! `--apply` না দিলে দুটোই শুধু গোনে।
use serde_json::{json, Value};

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

fn owner() -> Result<Db, String> {
    Db::for_owner().unwrap_or_else(Db::for_jobs)
}
const LOST: &str = "ডাটাবেস; কিছু বদলায়নি";

/// কার্ডের মালিকের নামের ঘরে নাম নয় এমন কিছু, বা মালিকের নিজের পাসওয়ার্ড থাকলে: আলাদা টেবিলে কপি, ঘর খালি,
/// পাসওয়ার্ড বদল বাধ্যতামূলক, সব সেশন বাতিল। শুধু সংখ্যা ছাপে, কোনো মান নয়।
pub async fn holder_names(apply: bool) -> Result<String, String> {
    let pool = owner()?;
    let mut db = pool.get().await.ok_or(LOST)?;
    let tx = db.transaction().await.noted().ok_or(LOST)?;
    if apply && tx.query_one("SELECT to_regclass('public.bank_cards_holder_name_backup') IS NOT NULL", &[]).await.noted().ok_or(LOST)?.get::<_, bool>(0) {
        return Err("আগের কপি bank_cards_holder_name_backup টেবিলে আছে, তাই থামানো হলো। আগে সেটা দেখে সরান (docs/BANK_CARD_HOLDER_NAME_CLEANUP.md)".into());
    }
    let lock = if apply { " FOR UPDATE OF c" } else { "" };
    let sql = format!("SELECT c.id, c.user_id, c.holder_name::text, u.password::text FROM bank_cards c LEFT JOIN users u ON u.id = c.user_id WHERE c.holder_name IS NOT NULL AND BTRIM(c.holder_name) <> '' ORDER BY c.id{lock}");
    let rows = tx.query(&sql, &[]).await.noted().ok_or(LOST)?;
    let (mut cards, mut users, mut odd, mut own) = (vec![], std::collections::BTreeSet::new(), 0, 0);
    for r in &rows {
        let (id, user): (i32, Option<i32>) = (r.get(0), r.get(1));
        let (name, hash): (String, Option<String>) = (r.get(2), r.get(3));
        let mut clean = Value::from(name.clone());
        crate::vault::holder(&mut clean);
        if clean.is_null() {
            odd += 1;
        } else {
            let tidy = clean.as_str().unwrap_or_default().to_string();
            let same = tokio::task::spawn_blocking(move || hash.is_some_and(|h| crate::accounts::fits(&name, &h) || (tidy != name && crate::accounts::fits(&tidy, &h)))).await.map_err(|_| LOST)?;
            if !same {
                continue;
            }
            own += 1;
        }
        cards.push(id);
        users.extend(user);
    }
    let users: Vec<i32> = users.into_iter().collect();
    let count = format!("কার্ড: {}টি (নাম নয় {odd}, নিজের পাসওয়ার্ড {own}), ইউজার: {}জন, ঠিক নাম: {}টি", cards.len(), users.len(), rows.len() - cards.len());
    if !apply || cards.is_empty() {
        return Ok(format!("{count}\nকিছু বদলানো হয়নি।{}", if apply { "" } else { " সত্যিই চালাতে --apply দিন।" }));
    }
    tx.batch_execute("CREATE TABLE bank_cards_holder_name_backup (id SERIAL PRIMARY KEY, bank_card_id INTEGER NOT NULL, user_id INTEGER, holder_name TEXT, backed_up_at TIMESTAMPTZ NOT NULL DEFAULT NOW())").await.noted().ok_or(LOST)?;
    for (sql, list) in [
        ("INSERT INTO bank_cards_holder_name_backup (bank_card_id, user_id, holder_name) SELECT id, user_id, holder_name FROM bank_cards WHERE id = ANY($1)", &cards),
        ("UPDATE bank_cards SET holder_name = NULL WHERE id = ANY($1)", &cards),
        ("UPDATE users SET must_reset_password = true WHERE id = ANY($1)", &users),
        ("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = ANY($1) AND revoked_at IS NULL", &users),
        ("UPDATE device_sessions SET revoked_at = NOW() WHERE user_id = ANY($1) AND revoked_at IS NULL", &users),
        ("DELETE FROM user_sessions WHERE sess->'user'->>'id' = ANY(SELECT unnest($1::int[])::text)", &users),
    ] {
        tx.execute(sql, &[list]).await.noted().ok_or(LOST)?;
    }
    tx.commit().await.noted().ok_or(LOST)?;
    Ok(format!("{count}\n✅ কপি রেখে ঘর খালি করা হয়েছে, এই ইউজারদের সেশন বাতিল, পরের লগইনে পাসওয়ার্ড বদলাতে হবে।"))
}

/// পুরনো উইথড্র অনুরোধের কাটা টাকার সারি খাতায় না থাকলে বসায়। ব্যালেন্স বদলায় না।
pub async fn withdraw_ledger(apply: bool) -> Result<String, String> {
    let pool = owner()?;
    let mut db = pool.get().await.ok_or(LOST)?;
    let tx = db.transaction().await.noted().ok_or(LOST)?;
    let n = tx
        .execute(
            "INSERT INTO coin_transactions (user_id, amount, type, description, created_at)
             SELECT pr.user_id, -pr.amount, 'withdraw_request', 'উইথড্র রিকোয়েস্ট (#' || pr.id || ')', pr.created_at FROM payment_requests pr
              WHERE pr.type = 'withdraw' AND NOT EXISTS (SELECT 1 FROM coin_transactions ct WHERE ct.user_id = pr.user_id
                AND (ct.description = 'উইথড্র রিকোয়েস্ট (#' || pr.id || ')' OR (ct.type LIKE 'withdraw%' AND ct.type <> 'withdraw_refund' AND ct.amount = -pr.amount
                     AND ct.created_at BETWEEN pr.created_at - INTERVAL '5 minutes' AND pr.created_at + INTERVAL '5 minutes')))
              ORDER BY pr.id",
            &[],
        )
        .await
        .noted()
        .ok_or(LOST)?;
    if !apply {
        tx.rollback().await.noted().ok_or(LOST)?;
        return Ok(format!("খাতায় নেই এমন উইথড্র: {n}টি\nকিছু বদলানো হয়নি। সত্যিই চালাতে --apply দিন।"));
    }
    tx.commit().await.noted().ok_or(LOST)?;
    Ok(format!("✅ খাতায় বসানো হলো: {n}টি"))
}
