//! ডাটাবেসের গঠন ও সীমিত ইউজার (migrations.js, services/appRole.js, rowSecurity.js, logPrivileges.js)।
//! সার্ভার শোনার আগেই একবার চলে: ব্যর্থ হলে সার্ভার চালু হয় না। ধাপগুলো sql/schema.sql-এ।
//!
//! ঠিকানা বা পাসওয়ার্ড কখনো লগে যায় না, শুধু ভুলের কোড ও ডাটাবেসের বার্তা।
use futures_util::StreamExt;
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use tokio_postgres::tls::MakeTlsConnect;
use tokio_postgres::{AsyncMessage, Client, Config, NoTls, Socket};
use tokio_postgres_rustls::MakeRustlsConnect;

use crate::db::{tls, var};

const STEPS: &str = include_str!("../sql/schema.sql");
const ROLE: &str = include_str!("../../scripts/sql/app_role.sql");
/// একসাথে দুটো সার্ভার উঠলে পালা করে (migrations.js-এর একই চাবি)
const LOCK: i64 = 4_200_420_420_420;
/// অ্যাপের সীমিত ইউজার এগুলো শুধু লিখতে ও পড়তে পারে
const APPEND_ONLY: [&str; 6] = ["audit_logs", "coin_transactions", "agent_ledger", "withdraw_pin_logs", "security_reset_actions", "admin_logs"];

/// own: ইউজারের নিজের সারি চেনার কলাম; ownAgent: এজেন্টের; all: যে scope সব পারে; read: যে scope শুধু পড়ে
fn rules() -> Value {
    let money = json!(["staff", "callback", "job", "backup"]);
    let plain = json!(["staff", "job", "backup"]);
    let mut t = json!({
        "bank_cards": { "own": ["user_id"], "all": plain, "read": [] },
        "payment_requests": { "own": ["user_id"], "all": money, "read": [] },
        "coin_transactions": { "own": ["user_id"], "agent": true, "all": money, "read": ["public"] },
        "chat_messages": { "own": ["sender_id", "receiver_id"], "all": plain, "read": [] },
        "bets": { "own": ["user_id"], "all": money, "read": ["public"] },
        "device_sessions": { "own": ["user_id"], "all": plain, "read": [] },
        "deposit_turnovers": { "own": ["user_id"], "all": money, "read": [] },
        "free_bets": { "own": ["user_id"], "all": money, "read": [] },
        "notifications": { "own": ["user_id"], "all": money, "read": [] },
        "withdraw_pin_logs": { "own": ["user_id"], "all": plain, "read": [] },
        "login_logs": { "own": ["user_id"], "all": plain, "read": [] },
        "refresh_tokens": { "own": ["user_id"], "all": plain, "read": [] },
        "password_reset_requests": { "own": ["user_id"], "all": plain, "read": [] },
        "agent_ledger": { "ownAgent": ["agent_id"], "all": plain, "read": [] },
    });
    for name in ["sms_devices", "sms_pair_codes", "sms_nonces", "sms_accounts", "sms_records", "sms_formats", "sms_settings", "sms_alerts", "sms_app_release"] {
        t[name] = json!({ "always": true, "all": money, "read": [] });
    }
    t
}
/// RLS_TABLES-এ লেখা টেবিল আর যেগুলো সবসময় চালু
fn protected(list: &str) -> Result<Value, String> {
    let mut t = rules();
    let on: Vec<&str> = list.split(',').map(str::trim).filter(|t| !t.is_empty() && *t != "kyc_requests").collect();
    let odd: Vec<&str> = on.iter().copied().filter(|n| t.get(n).is_none()).collect();
    if !odd.is_empty() {
        return Err(format!("RLS_TABLES-এ অচেনা টেবিল: {}", odd.join(", ")));
    }
    for (name, r) in t.as_object_mut().into_iter().flatten() {
        r["on"] = (on.contains(&name.as_str()) || r["always"] == true).into();
        r["agent"] = (r["agent"] == true).into();
    }
    Ok(t)
}

fn why(e: &tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.code().map_or_else(|| "সংযোগ হয়নি".to_string(), |c| c.code().into()), |d| format!("{} ({})", d.message(), d.code().code()))
}
async fn open(cfg: &Config) -> Result<Client, tokio_postgres::Error> {
    async fn go<T: MakeTlsConnect<Socket, Stream: Send + 'static> + Send>(cfg: &Config, t: T) -> Result<Client, tokio_postgres::Error> {
        let (client, mut conn) = cfg.connect(t).await?;
        tokio::spawn(async move {
            let mut all = futures_util::stream::poll_fn(move |cx| conn.poll_message(cx));
            while let Some(Ok(m)) = all.next().await {
                if let AsyncMessage::Notice(n) = m {
                    if n.severity() == "WARNING" {
                        eprintln!("⚠️ {}", n.message());
                    }
                }
            }
        });
        Ok(client)
    }
    let mut cfg = cfg.clone();
    cfg.connect_timeout(Duration::from_secs(10)).application_name("livo_schema");
    match tls() {
        Ok(Some(c)) => go(cfg.ssl_mode(tokio_postgres::config::SslMode::Require), MakeRustlsConnect::new(c)).await,
        Ok(None) => go(cfg.ssl_mode(tokio_postgres::config::SslMode::Disable), NoTls).await,
        // prepare() আগেই থামায়; তবু এখানে এলে খোলা পথে পাসওয়ার্ড যায় না, সংযোগটাই ব্যর্থ হয়
        Err(_) => go(cfg.ssl_mode(tokio_postgres::config::SslMode::Require), NoTls).await,
    }
}
fn parse(url: &str) -> Result<Config, String> {
    url.parse().map_err(|_| "ডাটাবেসের ঠিকানা পড়া যায়নি".into())
}

/// তালা নিয়ে সব ধাপ। একটা ধাপ আটকালে সেখানেই থামে; আগেরগুলো থাকে, পরের বুটে আবার ওপর থেকে চলে
async fn build(owner: &str, app: Option<&str>) -> Result<(), String> {
    let db = open(&parse(owner)?).await.map_err(|e| why(&e))?;
    let longest = Duration::from_millis(var("MIGRATION_LOCK_TIMEOUT_MS").parse().unwrap_or(120_000));
    let from = Instant::now();
    let mut said = false;
    loop {
        if db.query_one("SELECT pg_try_advisory_lock($1)", &[&LOCK]).await.map_err(|e| why(&e))?.get::<_, bool>(0) {
            break;
        }
        if !std::mem::replace(&mut said, true) {
            println!("⏳ অন্য একটি প্রসেস মাইগ্রেশন চালাচ্ছে, অপেক্ষা...");
        }
        if from.elapsed() >= longest {
            return Err(format!("migration lock পাওয়া যায়নি ({}ms)", longest.as_millis()));
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    let rls = if app.is_some() { protected(&var("RLS_TABLES"))?.to_string() } else { String::new() };
    db.execute("SELECT set_config('livo.app_role', $1, false), set_config('livo.append_only', $2, false), set_config('livo.rls', $3, false)", &[&app.unwrap_or(""), &APPEND_ONLY.join(","), &rls]).await.map_err(|e| why(&e))?;
    for (n, step) in STEPS.split("\n--;;").enumerate() {
        // শুধু মন্তব্য থাকলে চালানোর কিছু নেই
        if step.lines().all(|l| l.trim().is_empty() || l.trim_start().starts_with("--")) {
            continue;
        }
        db.batch_execute(step).await.map_err(|e| format!("ধাপ {}: {}: {}", n + 1, why(&e), step.lines().find(|l| !l.trim().is_empty() && !l.starts_with("--")).unwrap_or("").chars().take(90).collect::<String>()))?;
    }
    // সংযোগ বন্ধ হলে তালাও খোলে
    drop(db);
    println!("✅ ডাটাবেসের গঠন প্রস্তুত ({} মিলিসেকেন্ড)", from.elapsed().as_millis());
    Ok(())
}

fn named(role: &str) -> bool {
    role.len() <= 58 && role.starts_with(|c: char| c.is_ascii_lowercase() || c == '_') && role.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
/// postgres://মালিক:পাস@host/db → সীমিত ইউজারের ঠিকানা
fn swap(url: &str, role: &str, password: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let end = rest.find(['/', '?']).unwrap_or(rest.len());
    let host = rest[..end].rsplit_once('@').map_or(&rest[..end], |x| x.1);
    Some(format!("{scheme}://{role}:{password}@{host}{}", &rest[end..]))
}
/// role ও অনুমতি এক ট্রানজ্যাকশনে, সাথে লগ ও টাকার খাতার সুরক্ষা (GRANT-এর ফাঁকে যেন খুলে না যায়); শেষে তাতে সত্যিই ঢুকে দেখা
async fn limited(owner: &str, role: &str, password: &str) -> Result<String, (bool, String)> {
    let bad = |e: tokio_postgres::Error| (e.as_db_error().is_none_or(|d| ["08", "57P", "53"].iter().any(|p| d.code().code().starts_with(p))), e.code().map_or_else(|| "সংযোগ হয়নি".into(), |c| format!("কোড {}", c.code())));
    let fixed = |s: String| (false, s);
    let sql = ROLE.lines().filter(|l| !l.starts_with('\\')).collect::<Vec<_>>().join("\n").replace("livo_app", role).replacen(":app_password", &format!("'{password}'"), 1);
    let mut db = open(&parse(owner).map_err(fixed)?).await.map_err(bad)?;
    let tx = db.transaction().await.map_err(bad)?;
    tx.batch_execute(&format!("SELECT set_config('lock_timeout', '120s', true); SELECT pg_advisory_xact_lock({LOCK})")).await.map_err(bad)?;
    tx.batch_execute(&sql).await.map_err(bad)?;
    let list: Vec<&str> = APPEND_ONLY.to_vec();
    for r in tx.query("SELECT format('REVOKE UPDATE, DELETE, TRUNCATE ON public.%I FROM %I', t, $2::text) FROM unnest($1::text[]) t WHERE to_regclass('public.' || quote_ident(t)) IS NOT NULL", &[&list, &role]).await.map_err(bad)? {
        tx.batch_execute(&r.get::<_, String>(0)).await.map_err(bad)?;
    }
    tx.commit().await.map_err(bad)?;
    let url = swap(owner, role, password).ok_or_else(|| fixed("ঠিকানার ধরন ঠিক নয়".into()))?;
    let app = open(&parse(&url).map_err(fixed)?).await.map_err(bad)?;
    let r = app.query_one("SELECT current_user::text, rolsuper OR rolbypassrls OR rolcreatedb OR rolcreaterole FROM pg_roles WHERE rolname = current_user", &[]).await.map_err(bad)?;
    if r.get::<_, String>(0) != role || r.get::<_, bool>(1) {
        return Err(fixed("কোড ROLE_NOT_LIMITED".into()));
    }
    Ok(url)
}

/// এই প্রসেস এরপর যে মান দেখবে; None = মুছে দেওয়া
pub type Changes = Vec<(&'static str, Option<String>)>;

pub async fn prepare() -> Result<Changes, String> {
    // TLS-এর সেটিং ভুল হলে এখানেই শেষ: অপেক্ষা করে বা এনক্রিপশন ছাড়া চেষ্টা করে নয়
    tls()?;
    let given = var("DATABASE_URL");
    if given.is_empty() {
        return Ok(Vec::new()); // কারণটা config.rs জানায়
    }
    let owner = Some(var("MIGRATION_DATABASE_URL")).filter(|v| !v.is_empty()).unwrap_or_else(|| given.clone());
    let mut out: Changes = vec![("LIVO_SCHEMA", Some("1".into())), ("LIVO_ROLE_WARNING", None)];
    let password = var("APP_DB_PASSWORD");
    let mut app = given.clone();
    // ডাটাবেস ওঠা পর্যন্ত অপেক্ষা
    for left in (0..5).rev() {
        match open(&parse(&owner)?).await {
            Ok(_) => break,
            Err(e) if left == 0 => return Err(format!("PostgreSQL-এ ঢোকা যায়নি: {}", why(&e))),
            Err(e) => {
                eprintln!("⏳ PostgreSQL এখনো সাড়া দেয়নি ({}), ৫ সেকেন্ড পরে আবার", why(&e));
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    }
    if !password.is_empty() {
        let role = Some(var("APP_DB_USER")).filter(|v| !v.is_empty()).unwrap_or_else(|| "livo_app".into());
        let reason = if !(32..=128).contains(&password.len()) || !password.bytes().all(|b| b.is_ascii_alphanumeric()) {
            Err("APP_DB_PASSWORD: ৩২ বা বেশি অক্ষর দিন, শুধু ইংরেজি অক্ষর ও সংখ্যা".to_string())
        } else if !named(&role) {
            Err("APP_DB_USER-এর নাম ঠিক নয়".into())
        } else if parse(&owner)?.get_user().is_none_or(|u| u == role) {
            Err("মালিক ইউজার ও সীমিত ইউজার আলাদা নয়".into())
        } else {
            let mut left = 5;
            loop {
                match limited(&owner, &role, &password).await {
                    Ok(url) => break Ok(url),
                    Err((true, _)) if left > 1 => {
                        left -= 1;
                        tokio::time::sleep(Duration::from_secs(5)).await;
                    }
                    Err((_, e)) => break Err(e),
                }
            }
        };
        match reason {
            Ok(url) => {
                println!("✅ সীমিত ডাটাবেস ইউজার \"{role}\" প্রস্তুত, অ্যাপ এতেই চলবে");
                app = url;
                out.push(("DATABASE_URL", Some(app.clone())));
                out.push(("MIGRATION_DATABASE_URL", Some(owner.clone())));
            }
            Err(e) => {
                // সাইট বন্ধ থাকে না: মালিক-সংযোগেই চলে, সতর্কতা অ্যাডমিনের সিকিউরিটি পাতায়
                eprintln!("\x1b[31m🔴 সতর্কতা: সীমিত ডাটাবেস ইউজার চালু হয়নি ({e})। সাইট মালিক-সংযোগে চলছে, সারি-ভিত্তিক সুরক্ষা (RLS) বন্ধ।\x1b[0m");
                app.clone_from(&owner);
                out.push(("DATABASE_URL", Some(owner.clone())));
                out.push(("MIGRATION_DATABASE_URL", None));
                out.push(("LIVO_ROLE_WARNING", Some(e)));
            }
        }
    }
    let user = |u: &str| parse(u).ok().and_then(|c| c.get_user().map(String::from));
    let role = user(&app).filter(|u| user(&owner).as_ref() != Some(u));
    build(&owner, role.as_deref()).await.map_err(|e| format!("মাইগ্রেশন ব্যর্থ: {e}"))?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        let pass = crate::accounts::random_hex(8).unwrap();
        let at = |who: &str| format!("postgres://{who}@db.example:5432/livo?sslmode=require");
        assert_eq!(swap(&at("own:p%40ss"), "livo_app", &pass), Some(at(&format!("livo_app:{pass}"))));
        assert_eq!(swap("postgresql://localhost/livo", "a", &pass), Some(format!("postgresql://a:{pass}@localhost/livo")));
        assert!(named("livo_app") && !named("Livo") && !named("1a") && !named("a-b") && !named(""));
    }
    #[test]
    fn rows_guarded() {
        let t = protected(" bets, kyc_requests,,bank_cards").unwrap();
        assert!(t["bets"]["on"] == true && t["bank_cards"]["on"] == true && t["sms_records"]["on"] == true && t["login_logs"]["on"] == false && t["bets"]["agent"] == false);
        assert!(protected("userz").is_err());
    }
    #[test]
    fn steps_are_whole() {
        let steps: Vec<&str> = STEPS.split("\n--;;").collect();
        assert!(steps.len() > 500);
        // প্রতিটা ধাপে $m$ জোড়ায়, আর কোথাও Node-এর লেখা থেকে যায়নি
        assert!(steps.iter().all(|s| s.matches("$m$").count() % 2 == 0));
        assert!(!STEPS.contains("${") && !STEPS.contains("await "));
    }
}
