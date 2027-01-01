//! রিসেট লিংক বা অ্যাডমিনের কোড দিয়ে নতুন পাসওয়ার্ড (routes/auth.js /reset-password/*, services/passwordResetCodes.js redeem)।
//!
//! একটা কোড একবারই চলে, ৫ বার ভুল হলে বন্ধ।
use hmac::{Hmac, KeyInit, Mac};
use hyper::http::request::Parts;
use hyper::Response;
use livo_core::{js, password};
use serde_json::{json, Value};
use sha2::Sha256;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;
use subtle::ConstantTimeEq;
use tokio_postgres::Client;

use crate::accounts::{form, hex, ip_key, Id, Tally};
use crate::db::Noted;
use crate::gateway::foreign;
use crate::limits::{Limit, Who, GUEST, USER};
use crate::reads::{agent_of, broken, Reads, Reply};
use crate::session::is_english;
use crate::Body;

/// PASSWORD_RESET=off দিলে রিসেট পুরো বন্ধ: পাতা দেখা যায়, কাজ করে না
pub fn shut() -> bool {
    static SHUT: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("PASSWORD_RESET").is_ok_and(|v| v.trim().eq_ignore_ascii_case("off")));
    *SHUT
}
/// রিসেটের যে ঠিকানাগুলো বন্ধ থাকলে শুধু রিসেট-পাতায় ফেরায়; পাতাটা নিজে দেখা যায়
pub fn closed(path: &str, read: bool) -> bool {
    path.starts_with("/reset-password/") || path == NOTE || path == START && !read
}
const START: &str = "/forgot-password";
/// routes/auth.js resetLimiter
const TRIES: Limit = Limit { max: 5, window: Duration::from_secs(900) };
const PER_IP: i32 = 50;
const PER_ACCOUNT: i32 = 20;

pub const NOTE: &str = "/forgot-password/message";

/// এতবার ভুল হলে কোডটা আর চলে না (services/passwordResetCodes.js MAX_ATTEMPTS)
const WRONG: i32 = 5;

/// লিংকের টোকেন, ঠিকানায় যেমন আছে
pub fn token(s: &str) -> Option<&str> {
    let s = s.strip_suffix('/').unwrap_or(s);
    (!s.is_empty() && !s.contains('/')).then_some(s)
}
/// None = অন্য ঠিকানা; Some(None) = অ্যাডমিনের কোড; Some(Some) = লিংক
pub fn find(path: &str) -> Option<Option<String>> {
    match path.strip_prefix("/reset-password/")? {
        "code" => Some(None),
        t => token(t).map(|t| Some(crate::accounts::lenient(&t.replace('+', "%2B")))),
    }
}
/// HMAC-SHA256, hex-এ
pub fn sign(key: &[u8], text: &str) -> Option<String> {
    let mut m = Hmac::<Sha256>::new_from_slice(key).ok()?;
    m.update(text.as_bytes());
    Some(m.finalize().into_bytes().iter().map(|b| format!("{b:02x}")).collect())
}
/// passwordResetCodes.js hashCode
fn code_hash(user: i32, code: &str) -> Option<String> {
    let secret = ["SETTINGS_ENCRYPTION_KEY", "TELEGRAM_SETTINGS_KEY", "BACKUP_ENCRYPTION_KEY", "SESSION_SECRET"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))?;
    let sign = |key: &[u8], text: &str| {
        let mut m = Hmac::<Sha256>::new_from_slice(key).ok()?;
        m.update(text.as_bytes());
        Some(m.finalize().into_bytes())
    };
    Some(sign(&sign(secret.as_bytes(), "password-reset-code/v1")?, &format!("{user}:{code}"))?.iter().map(|b| format!("{b:02x}")).collect())
}

/// পুরনো সব সেশন বাতিল, সকেট বন্ধ, অডিট, মালিককে জানানো after.rs করে; সে না পারলে সেশন এখানেই বাতিল, বাকিটা পরে আবার
pub async fn sign_out(db: &Client, user: i32, what: Value) {
    if crate::back::account(what.clone()).await.is_none() {
        db.execute("DELETE FROM user_sessions WHERE sess->'user'->>'id' = $1::text", &[&user.to_string()]).await.noted();
        db.execute("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL", &[&user]).await.noted();
        crate::back::told(what);
    }
}

/// লিংক কত মিনিট চলে
pub fn link_minutes() -> i32 {
    std::env::var("RESET_TOKEN_TTL_MINUTES").ok().and_then(|v| v.trim().parse::<f64>().ok()).filter(|n| n.is_finite() && *n > 0.0).map_or(15, |n| n.clamp(5.0, 30.0) as i32)
}
/// এক অ্যাকাউন্টে ঘণ্টায় এতগুলোর বেশি মেইল নয়; বাইরে থেকে বোঝা যায় না
const MAILS: i32 = 3;
/// কেন লিংক যাবে না; NULL = যাবে। শুধু সাধারণ ইউজার, আর শুধু যাচাই করা ইমেইলে
const REFUSED: &str = "CASE WHEN LOWER(COALESCE(NULLIF(role, ''), 'user')) <> 'user' THEN 'privileged_role' WHEN COALESCE(role_key, '') <> '' THEN 'privileged_role_key'
    WHEN agent_id IS NOT NULL THEN 'agent_user' WHEN deleted_at IS NOT NULL THEN 'deleted' WHEN is_banned THEN 'banned' WHEN COALESCE(email, '') = '' OR NOT COALESCE(email_verified, false) THEN 'no_verified_email' END";

/// লিংকের অনুরোধ: যোগ্য হলে মেইল কিউতে। টোকেন এখানে বানানো হয় না, নইলে কিউর সারিতে খোলা থাকত
pub async fn link(pool: &Arc<crate::db::Db>, tz: &str, who: &str) -> (Option<i32>, Result<(), &'static str>) {
    let found = async {
        let Some(id) = Id::of(who) else { return Some((None, Err("not_found"))) };
        let db = pool.get().await?;
        let Some(r) = db.query_opt(&format!("SELECT id, email::text, {REFUSED} FROM users WHERE {} LIMIT 1", id.parts().2), &[&id.parts().1]).await.noted()? else { return Some((None, Err("not_found"))) };
        let (user, mail, no): (i32, Option<String>, Option<String>) = (r.try_get(0).noted()?, r.try_get(1).noted()?, r.try_get(2).noted()?);
        if let Some(no) = no {
            let no = ["privileged_role", "privileged_role_key", "agent_user", "deleted", "banned"].into_iter().find(|k| *k == no).unwrap_or("no_verified_email");
            return Some((Some(user), Err(no)));
        }
        let tally = Tally::within(&db, vec![format!("rl:resetmail:uid:{user}")], 3600).await?;
        Some((Some(user), if tally.hits[0].0 > MAILS { Err("too_many") } else { Ok(mail?) }))
    };
    match found.await {
        None => (None, Err("database")),
        Some((user, Err(no))) => (user, Err(no)),
        Some((user, Ok(mail))) => {
            crate::mail::send(pool, tz, "password_reset", &mail, json!({ "user": user, "asked": crate::session::now_ms() as i64 })).await;
            (user, Ok(()))
        }
    }
}
/// মেইল পাঠানোর ঠিক আগে নতুন টোকেন; ডাটাবেসে শুধু hash। আগের লিংক আর চলে না। Ok(None) = আর পাঠানোর দরকার নেই (পুরনো অনুরোধ, বা এর মধ্যে ইমেইল বা অবস্থা বদলেছে)
pub async fn mint(pool: &Arc<crate::db::Db>, user: i32, mail: &str, asked: i64) -> Result<Option<String>, String> {
    if crate::session::now_ms() as i64 - asked > 30 * 60_000 {
        return Ok(None);
    }
    let lost = || String::from("রিসেট লিংক: ডাটাবেস");
    let token = crate::accounts::random_hex(32).ok_or_else(lost)?;
    let db = pool.get().await.ok_or_else(lost)?;
    let n = db
        .execute(
            &format!("UPDATE users SET reset_token = $2, reset_token_expiry = NOW() + make_interval(mins => $3::int) WHERE id = $1 AND LOWER(email) = LOWER($4) AND ({REFUSED}) IS NULL"),
            &[&user, &hex(&token), &link_minutes(), &mail],
        )
        .await
        .noted()
        .ok_or_else(lost)?;
    Ok((n == 1).then(|| format!("{}/reset-password/{token}", crate::sync::site())))
}

/// রিসেট পাতা থেকে সাপোর্টে লেখা বার্তা: চালু কোডের অনুরোধে জমা (না থাকলে নতুন অনুরোধ), মিনিটে একটাই, আর মালিককে Telegram-এ
pub async fn noted(pool: &Arc<crate::db::Db>, who: &str, note: &str, ip: &str, agent: &str) -> Option<()> {
    const LETTERS: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
    let note = crate::seamless::cut(note, 300);
    let id = Id::of(who)?;
    let mut db = pool.get().await?;
    let u = db.query_opt(&format!("SELECT id, username::text, phone::text FROM users WHERE {} LIMIT 1", id.parts().2), &[&id.parts().1]).await.noted()??;
    let (user, name, phone): (i32, String, Option<String>) = (u.try_get(0).noted()?, u.try_get(1).noted()?, u.try_get(2).noted()?);
    let tx = db.transaction().await.noted()?;
    // একসাথে আসা দুই বার্তা যেন দুটো কোড না বানায়
    tx.execute("SELECT pg_advisory_xact_lock(hashtext($1))", &[&format!("pwreset:{user}")]).await.noted()?;
    tx.query_opt("SELECT id FROM users WHERE id = $1 AND LOWER(COALESCE(NULLIF(role, ''), 'user')) = 'user' AND COALESCE(role_key, '') = '' AND agent_id IS NULL AND deleted_at IS NULL AND NOT COALESCE(is_banned, false) FOR UPDATE", &[&user]).await.noted()??;
    tx.execute("UPDATE password_reset_requests SET status = 'expired' WHERE user_id = $1 AND status = 'pending' AND expires_at <= NOW()", &[&user]).await.noted()?;
    let open = tx.query_opt("SELECT id FROM password_reset_requests WHERE user_id = $1 AND status = 'pending' LIMIT 1", &[&user]).await.noted()?;
    let request: i32 = match open {
        Some(r) => r.try_get(0).noted()?,
        None => {
            let mut code = String::new();
            while code.len() < 8 {
                let mut b = [0u8; 1];
                getrandom::fill(&mut b).ok()?;
                // সমান সুযোগ: তালিকার গুণিতকের বাইরে পড়লে আবার
                if usize::from(b[0]) < 256 / LETTERS.len() * LETTERS.len() {
                    code.push(char::from(LETTERS[usize::from(b[0]) % LETTERS.len()]));
                }
            }
            let cut = |s: &str, n: usize| (!s.is_empty()).then(|| s.chars().take(n).collect::<String>());
            tx.query_one(
                "INSERT INTO password_reset_requests (user_id, code_hash, code_encrypted, requested_ip, requested_ua, expires_at) VALUES ($1, $2, $3, $4, $5, NOW() + $6::float8 * INTERVAL '1 minute') RETURNING id",
                &[&user, &code_hash(user, &code)?, &crate::settings::seal(&code)?, &cut(ip, 64), &cut(agent, 255), &(crate::pages::code_minutes() as f64)],
            )
            .await
            .noted()?
            .try_get(0)
            .noted()?
        }
    };
    let kept = tx
        .execute(
            "UPDATE password_reset_requests SET user_note = RIGHT(COALESCE(user_note || E'\\n', '') || to_char(NOW() AT TIME ZONE 'Asia/Dhaka', 'DD Mon HH24:MI') || ' — ' || $2, 1000), note_at = NOW()
              WHERE id = $1 AND status = 'pending' AND (note_at IS NULL OR note_at < NOW() - INTERVAL '60 seconds')",
            &[&request, &note],
        )
        .await
        .noted()?;
    tx.commit().await.noted()?;
    if kept == 1 {
        use crate::wire::{clip, html};
        let phone = phone.filter(|p| !p.is_empty()).map(|p| format!(" · 📱 {}", html(&clip(&p, 20)))).unwrap_or_default();
        let lines = ["💬 <b>পাসওয়ার্ড রিসেট — ইউজারের বার্তা</b>".to_string(), format!("ইউজার: {} (user_id: {user}){phone}", html(&clip(&name, 100))), format!("অনুরোধ #{request}"), String::new(), html(&note), String::new(), format!("পরিচয় যাচাই করে রেজিস্টার করা নম্বরে কোড পাঠান: {}/admin/password-resets", html(&crate::sync::admin_site()))];
        crate::wire::post(pool, "support", lines.join("\n"), true);
    }
    Some(())
}

impl Reads {
    pub async fn recover(&self, link: Option<String>, req: &Parts, body: &[u8], ip: IpAddr) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        // এই পাতাগুলো no-referrer, তাই নিজের ফর্মেও ব্রাউজার "Origin: null" পাঠায় (app.js CODE_URL_PATHS)
        let hidden = text("origin")? == "null" && text("sec-fetch-site")? == "same-origin";
        let origin = if hidden { None } else { self.same_origin(h)? };
        crate::accounts::formish(text("content-type")?).then_some(())?;
        let f = form(body, &["_csrf", "identifier", "code", "password", "confirmPassword"])?;
        let get = |k: &str| f.get(k).map_or("", String::as_str);
        let plain = get("password");
        let mut db = self.db.get().await?;
        let session = self.sessions.load(h, &db).await??;
        (self.sessions.csrf_ok(&session, if get("_csrf").is_empty() { text("x-csrf-token")? } else { get("_csrf") }) && !self.switches(&db).await?.maintenance).then_some(())?;
        let texts = self.texts.get(is_english(Some(&session), h))?;
        let accept = text("accept")?;
        match &session.user {
            Some(u) => self.general.hit(Who::User(u.id), &USER)?,
            None => self.general.hit(Who::ip(ip), &GUEST)?,
        };

        let place = ip_key(ip)?;
        let given: String = js::trim(get("identifier")).chars().take(254).collect();
        let who = if link.is_none() { Id::of(&given) } else { None };
        let mut keys = vec![format!("rl:reset:ip:{place}")];
        match &link {
            Some(t) => keys.push(format!("rl:reset:acctip:tok:{}", &hex(t)[..32])),
            None if given.is_empty() => keys.extend([format!("rl:reset:acctip:{place}"), format!("rl:reset:acct:{place}")]),
            None => {
                let key = who.as_ref().map_or_else(|| format!("acct:{}", &hex(&given)[..32]), Id::key);
                keys.extend([format!("rl:reset:acctip:{key}|{place}"), format!("rl:reset:acct:{key}")]);
            }
        }
        let tally = Tally::add(&db, keys).await?;
        let (hits, reset) = tally.hits[1];
        if tally.hits[0].0 > PER_IP || hits > TRIES.max as i32 || tally.hits.get(2).is_some_and(|h| h.0 > PER_ACCOUNT) {
            tally.undo(&db).await;
            return None;
        }
        let quota = (&TRIES, (TRIES.max.saturating_sub(hits as u32), reset));
        let home = match &link {
            Some(t) => format!("/reset-password/{}", crate::member::encode(t)),
            None if given.is_empty() => "/reset-password/code".to_string(),
            None => format!("/reset-password/code?u={}", crate::member::encode(&given)),
        };
        let checked = self.reset_check(&mut db, link.as_deref(), who.as_ref(), &f, given.is_empty()).await;
        let mut refused = None;
        let mut done = None;
        match checked {
            Ok((id, name, asked)) => {
                drop(db); // hash ধীর
                let hash = self.accounts.hash(plain).await;
                db = self.db.get().await?;
                let save = async {
                    let tx = db.transaction().await.noted()?;
                    if let Some(r) = asked {
                        // একই কোড একবারই
                        let used = tx.execute("UPDATE password_reset_requests SET status = 'used', used_at = NOW() WHERE id = $1 AND status = 'pending' AND expires_at > NOW()", &[&r]).await.noted()?;
                        if used != 1 {
                            return Some(false);
                        }
                    }
                    let secret = link.as_deref().map(hex);
                    let n = tx
                        .execute(
                            "UPDATE users SET password = $1, password_changed_at = NOW(), password_reset_at = NOW(), reset_token = NULL, reset_token_expiry = NULL, must_reset_password = false, password_unusable = false
                              WHERE id = $2 AND CASE WHEN $3::text IS NULL THEN LOWER(COALESCE(NULLIF(role, ''), 'user')) = 'user' AND COALESCE(role_key, '') = '' AND agent_id IS NULL AND deleted_at IS NULL AND NOT COALESCE(is_banned, false)
                                                     ELSE reset_token = $3 AND reset_token_expiry > NOW() END",
                            &[&hash?, &id, &secret],
                        )
                        .await
                        .noted()?;
                    if n != 1 {
                        return Some(false);
                    }
                    // লিংকে বদলে গেলে সাপোর্টের না-ব্যবহার করা কোডও আর চলে না
                    tx.execute("UPDATE password_reset_requests SET status = 'cancelled' WHERE user_id = $1 AND status = 'pending'", &[&id]).await.noted()?;
                    tx.commit().await.noted().map(|()| true)
                };
                match save.await {
                    Some(true) => done = Some((id, name)),
                    Some(false) if link.is_some() => refused = Some(("auth_link_invalid_retry".to_string(), START.to_string())),
                    Some(false) => refused = Some(("auth_reset_code_invalid".to_string(), home.clone())),
                    None => refused = Some(("auth_generic_error_retry".to_string(), home.clone())),
                }
            }
            Err(Some((key, away))) => refused = Some((key, if away { START.to_string() } else { home.clone() })),
            Err(None) => refused = Some(("auth_generic_error_retry".to_string(), home.clone())),
        }
        let send = |to: String, session: Option<&crate::session::Session>| {
            let mut r = self.reply(h, Reply { origin, cache: Some("no-store, private"), ..Reply::found(to, accept) }, None, session, quota).unwrap_or_else(broken);
            if hidden {
                foreign(&mut r);
            }
            r.headers_mut().insert("referrer-policy", hyper::header::HeaderValue::from_static("no-referrer"));
            r
        };
        let Some((id, name)) = done else {
            let (key, to) = refused?;
            self.sessions.remember(&session, Some(("error", &texts.get(&key))), None, &db).await;
            return Some(send(to, Some(&session)));
        };

        let what = json!({ "kind": "reset", "user": id, "username": name, "via": if link.is_some() { "reset_link" } else { "admin_code" }, "token": link.as_deref().map(hex), "ip": ip.to_string(), "ua": agent_of(h), "english": is_english(Some(&session), h) });
        sign_out(&db, id, what).await;
        let good = texts.get("auth_password_reset_success");
        // নিজের লগইন করা সেশনও এইমাত্র বাতিল হয়েছে, বার্তা রাখার নতুন একটা
        let own = if session.user.as_ref().is_some_and(|u| u.id == id) { self.sessions.guest(&db, None, &json!({ "flash": { "success": [good] } })).await } else { None };
        if own.is_none() {
            self.sessions.remember(&session, Some(("success", &good)), None, &db).await;
        }
        Some(send("/login".into(), Some(own.as_ref().unwrap_or(&session))))
    }

    /// নতুন পাসওয়ার্ড বসানো যাবে কি না: (ইউজার, নাম, কোডের সারি)। Err(Some) = বার্তা আর "ভুলে গেছি" পাতায় ফেরত যাবে কি না; Err(None) = সার্ভারের সমস্যা
    async fn reset_check(&self, db: &mut Client, link: Option<&str>, who: Option<&Id>, f: &std::collections::HashMap<String, String>, blank: bool) -> Result<(i32, String, Option<i32>), Option<(String, bool)>> {
        let get = |k: &str| f.get(k).map_or("", String::as_str);
        let no = |key: &str, away: bool| Some((key.to_string(), away));
        let plain = get("password");
        if link.is_none() && (blank || get("code").is_empty()) {
            return Err(no("auth_reset_code_fields_required", false));
        }
        let fits = |own: Value, staff: bool| {
            let p = password::validate(&json!({ "password": plain, "own": own, "minLength": if staff { 14 } else { 8 }, "minLengthReason": if staff { "profile_password_min_length_admin" } else { "auth_password_min_length" } }));
            if p["valid"] == true { Ok(()) } else { Err(no(p["reason"].as_str().unwrap_or("auth_password_min_length"), false)) }
        };
        fits(json!([]), false)?;
        if f.get("confirmPassword").map(String::as_str) != Some(plain) {
            return Err(no("auth_password_mismatch", false));
        }
        const FIELDS: &str = "id, username, phone, email, full_name, COALESCE(role, '') = 'admin' OR COALESCE(role_key, '') <> '',
            LOWER(COALESCE(NULLIF(role, ''), 'user')) = 'user' AND COALESCE(role_key, '') = '' AND agent_id IS NULL AND deleted_at IS NULL AND NOT COALESCE(is_banned, false)";
        let tx = db.transaction().await.noted().ok_or(None)?;
        let bad = || if link.is_some() { no("auth_link_invalid_retry", true) } else { no("auth_reset_code_invalid", false) };
        let row = match (link, who) {
            (Some(t), _) => tx.query_opt(&format!("SELECT {FIELDS} FROM users WHERE reset_token = $1 AND reset_token_expiry > NOW()"), &[&hex(t)]).await,
            (None, Some(id)) => tx.query_opt(&format!("SELECT {FIELDS} FROM users WHERE {} LIMIT 1", id.parts().2), &[&id.parts().1]).await,
            _ => return Err(bad()),
        };
        let Some(row) = row.noted().ok_or(None)? else { return Err(bad()) };
        let read = || Some((row.try_get::<_, i32>(0).noted()?, row.try_get::<_, String>(1).noted()?, (1..=4).map(|i| row.try_get::<_, Option<String>>(i).noted()).collect::<Option<Vec<_>>>()?, row.try_get::<_, bool>(5).noted()?, row.try_get::<_, bool>(6).noted()?));
        let (id, name, own, staff, plainly) = read().ok_or(None)?;
        if link.is_some() {
            fits(json!(own), staff)?;
            return Ok((id, name, None));
        }
        let code: String = get("code").to_uppercase().chars().filter(char::is_ascii_alphanumeric).collect();
        if code.len() != 8 {
            return Err(bad());
        }
        let asked = tx.query_opt("SELECT id, code_hash::text, attempts::int, expires_at <= NOW() FROM password_reset_requests WHERE user_id = $1 AND status = 'pending' FOR UPDATE", &[&id]).await.noted().ok_or(None)?;
        let Some(r) = asked else { return Err(bad()) };
        let read = || Some((r.try_get::<_, i32>(0).noted()?, r.try_get::<_, String>(1).noted()?, r.try_get::<_, i32>(2).noted()?, r.try_get::<_, bool>(3).noted()?));
        let (request, kept, tries, late) = read().ok_or(None)?;
        if late {
            tx.execute("UPDATE password_reset_requests SET status = 'expired' WHERE id = $1", &[&request]).await.noted().ok_or(None)?;
            tx.commit().await.noted().ok_or(None)?;
            return Err(no("auth_reset_code_expired", true));
        }
        if !bool::from(code_hash(id, &code).ok_or(None)?.as_bytes().ct_eq(kept.as_bytes())) {
            let shut = tries + 1 >= WRONG;
            tx.execute("UPDATE password_reset_requests SET attempts = $2, status = CASE WHEN $3 THEN 'locked' ELSE status END WHERE id = $1", &[&request, &((tries + 1) as i16), &shut]).await.noted().ok_or(None)?;
            tx.commit().await.noted().ok_or(None)?;
            return Err(if shut { no("auth_reset_code_locked", true) } else { bad() });
        }
        fits(json!(own), staff)?;
        if plainly { Ok((id, name, Some(request))) } else { Err(bad()) }
    }
}

impl Reads {
    /// লগইন ছাড়া সাপোর্টে বার্তা। অ্যাকাউন্ট থাকুক বা না থাকুক একই উত্তর; অনুরোধে জমা রাখা ও অ্যাডমিনকে জানানো after.rs করে, পরে।
    pub async fn note(&self, req: &Parts, body: &[u8], ip: IpAddr) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        // ফর্মটা /reset-password/code পাতায়, সেটা no-referrer (app.js NULL_ORIGIN_FORMS)
        let hidden = text("origin")? == "null" && text("sec-fetch-site")? == "same-origin";
        let origin = if hidden { None } else { self.same_origin(h)? };
        crate::accounts::formish(text("content-type")?).then_some(())?;
        let f = form(body, &["_csrf", "identifier", "message", "website"])?;
        let get = |k: &str| f.get(k).map_or("", String::as_str);
        let who: String = js::trim(get("identifier")).chars().take(254).collect();
        let id = Id::of(&who);
        let clean: String = get("message").chars().filter(|c| !matches!(c, '\u{0}'..='\u{8}' | '\u{b}'..='\u{1f}' | '\u{7f}')).collect();
        let said = js::trim(&clean);
        let db = self.db.get().await?;
        let session = self.sessions.load(h, &db).await??;
        (self.sessions.csrf_ok(&session, if get("_csrf").is_empty() { text("x-csrf-token")? } else { get("_csrf") }) && !self.switches(&db).await?.maintenance).then_some(())?;
        let texts = self.texts.get(is_english(Some(&session), h))?;
        let accept = text("accept")?;
        match &session.user {
            Some(u) => self.general.hit(Who::User(u.id), &USER)?,
            None => self.general.hit(Who::ip(ip), &GUEST)?,
        };
        let place = ip_key(ip)?;
        let (acct, pair) = if who.is_empty() {
            (place.clone(), place.clone())
        } else {
            let key = id.as_ref().map_or_else(|| format!("acct:{}", &hex(&who)[..32]), Id::key);
            (key.clone(), format!("{key}|{place}"))
        };
        let tally = Tally::add(&db, vec![format!("rl:reset:ip:{place}"), format!("rl:reset:acctip:{pair}"), format!("rl:reset:acct:{acct}")]).await?;
        let (hits, left) = tally.hits[1];
        if tally.hits[0].0 > PER_IP || hits > TRIES.max as i32 || tally.hits[2].0 > PER_ACCOUNT {
            tally.undo(&db).await;
            return None;
        }
        // লুকানো ঘর ভরা মানে বট: চুপচাপ একই উত্তর
        let trap = !js::trim(get("website")).is_empty();
        let missing = !trap && (who.is_empty() || said.is_empty());
        if !trap && !missing && id.is_some() {
            crate::back::told(json!({ "kind": "resetnote", "identifier": who, "note": said, "ip": ip.to_string(), "ua": agent_of(h), "english": is_english(Some(&session), h) }));
        }
        let (kind, key) = if missing { ("error", "reset_msg_required") } else { ("success", "reset_msg_sent") };
        self.sessions.remember(&session, Some((kind, &texts.get(key))), None, &db).await;
        let back = if who.is_empty() { "/reset-password/code".to_string() } else { format!("/reset-password/code?u={}", crate::member::encode(&who)) };
        let mut r = self.reply(h, Reply { origin, ..Reply::found(back, accept) }, None, Some(&session), (&TRIES, (TRIES.max.saturating_sub(hits as u32), left))).unwrap_or_else(broken);
        if hidden {
            foreign(&mut r);
        }
        Some(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert!(!shut(), "PASSWORD_RESET=off না দিলে খোলা");
        for (path, read, shut) in [("/forgot-password", true, false), ("/forgot-password", false, true), (NOTE, false, true), ("/reset-password/code", true, true), ("/reset-password/abc", false, true), ("/login", false, false), ("/profile/change-password", false, false)] {
            assert_eq!(closed(path, read), shut, "{path}");
        }
        assert_eq!(find("/reset-password/code"), Some(None));
        assert_eq!(find("/reset-password/0123456789abcdef"), Some(Some("0123456789abcdef".into())));
        assert_eq!((find("/reset-password/a%20b"), find("/reset-password/0123456789abcdef/x"), find("/x")), (Some(Some("a b".into())), None, None));
    }
}
