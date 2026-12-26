//! রিসেট লিংক বা অ্যাডমিনের কোড দিয়ে নতুন পাসওয়ার্ড (routes/auth.js /reset-password/*, services/passwordResetCodes.js redeem)।
//!
//! শুধু সফলটা Rust মেটায়; ভুল কোড গোনা, লক, মেয়াদ শেষ ও দুর্বল পাসওয়ার্ডের বার্তা Node-এর, তখন এখানে কিছুই বদলায় না।
use hmac::{Hmac, Mac};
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
use crate::limits::{Limit, Who, GUEST};
use crate::proxy::Node;
use crate::reads::{agent_of, broken, Reads, Reply};
use crate::session::is_english;
use crate::Body;

/// routes/auth.js resetLimiter
const TRIES: Limit = Limit { max: 5, window: Duration::from_secs(900) };
const PER_IP: i32 = 50;
const PER_ACCOUNT: i32 = 20;

pub const NOTE: &str = "/forgot-password/message";

/// লিংকের টোকেন; অন্য রকম হলে Node
pub fn token(s: &str) -> Option<&str> {
    ((16..=128).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')).then_some(s)
}
/// None = অন্য ঠিকানা; Some(None) = অ্যাডমিনের কোড; Some(Some) = লিংক
pub fn find(path: &str) -> Option<Option<String>> {
    match path.strip_prefix("/reset-password/")? {
        "code" => Some(None),
        t => token(t).map(|t| Some(t.to_string())),
    }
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

/// পুরনো সব সেশন বাতিল, সকেট বন্ধ, অডিট, মালিককে জানানো Node করে; সে না পারলে সেশন এখানেই বাতিল, বাকিটা পরে আবার
pub async fn sign_out(db: &Client, user: i32, what: Value, node: &Arc<Node>, gateway: &str) {
    if node.account(gateway, what.clone()).await.is_none() {
        db.execute("DELETE FROM user_sessions WHERE sess->'user'->>'id' = $1::text", &[&user.to_string()]).await.noted();
        db.execute("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL", &[&user]).await.noted();
        node.told(gateway, what);
    }
}

impl Reads {
    pub async fn recover(&self, link: Option<String>, req: &Parts, body: &[u8], ip: IpAddr, node: &Arc<Node>, gateway: &str) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        // এই পাতাগুলো no-referrer, তাই নিজের ফর্মেও ব্রাউজার "Origin: null" পাঠায় (app.js CODE_URL_PATHS)
        let hidden = text("origin")? == "null" && text("sec-fetch-site")? == "same-origin";
        let origin = if hidden { None } else { self.same_origin(h)? };
        (self.accounts.on() && text("content-type")?.split(';').next()?.trim() == "application/x-www-form-urlencoded").then_some(())?;
        let f = form(body, &["_csrf", "identifier", "code", "password", "confirmPassword"])?;
        let plain = f.get("password").filter(|p| !p.is_empty())?;
        (f.get("confirmPassword") == Some(plain)).then_some(())?;
        let mut db = self.db.get().await?;
        let session = self.sessions.load(h, &db).await??;
        // লগইন করা থাকলে নিজের সেশনও বাতিল হয়: Node
        (session.user.is_none() && self.sessions.csrf_ok(&session, f.get("_csrf")?) && !self.switches(&db).await?.maintenance).then_some(())?;
        let texts = self.texts.get(is_english(Some(&session), h))?;
        let accept = text("accept")?;
        self.general.hit(Who::ip(ip), &GUEST)?;

        let place = ip_key(ip)?;
        let mut keys = vec![format!("rl:reset:ip:{place}")];
        let who = match &link {
            Some(t) => {
                keys.push(format!("rl:reset:acctip:tok:{}", &hex(t)[..32]));
                None
            }
            None => {
                let id = Id::of(f.get("identifier")?)?;
                keys.push(format!("rl:reset:acctip:{}|{place}", id.key()));
                keys.push(format!("rl:reset:acct:{}", id.key()));
                Some(id)
            }
        };
        let tally = Tally::add(&db, keys).await?;
        let (hits, reset) = tally.hits[1];
        let over = tally.hits[0].0 > PER_IP || hits > TRIES.max as i32 || tally.hits.get(2).is_some_and(|h| h.0 > PER_ACCOUNT);
        let work = async {
            (!over).then_some(())?;
            let fields = "id, username, phone, email, full_name, LOWER(COALESCE(role, 'user')) = 'user' AND COALESCE(role_key, '') = '' AND agent_id IS NULL AND deleted_at IS NULL AND NOT COALESCE(is_banned, false)";
            let row = match (&link, &who) {
                (Some(t), _) => db.query_opt(&format!("SELECT {fields} FROM users WHERE reset_token = $1 AND reset_token_expiry > NOW()"), &[&hex(t)]).await.noted()??,
                (None, Some(id)) => db.query_opt(&format!("SELECT {fields} FROM users WHERE {} LIMIT 1", id.parts().2), &[&id.parts().1]).await.noted()??,
                _ => return None,
            };
            let (id, name): (i32, String) = (row.try_get(0).noted()?, row.try_get(1).noted()?);
            let own: Vec<Option<String>> = (1..=4).map(|i| row.try_get(i).noted()).collect::<Option<_>>()?;
            let policy = password::validate(&json!({ "password": plain, "own": own, "minLength": 8, "minLengthReason": "x" }));
            (row.try_get::<_, bool>(5).noted()? && policy["valid"] == true).then_some(())?;
            let asked: Option<i32> = match &link {
                Some(_) => None,
                None => {
                    let code: String = f.get("code")?.to_uppercase().chars().filter(char::is_ascii_alphanumeric).collect();
                    let r = db.query_opt("SELECT id, code_hash::text FROM password_reset_requests WHERE user_id = $1 AND status = 'pending' AND expires_at > NOW()", &[&id]).await.noted()??;
                    let good = code.len() == 8 && bool::from(code_hash(id, &code)?.as_bytes().ct_eq(r.try_get::<_, String>(1).noted()?.as_bytes()));
                    good.then_some(())?;
                    Some(r.try_get(0).noted()?)
                }
            };
            Some((id, name, asked))
        };
        let Some((id, name, asked)) = work.await else {
            tally.undo(&db).await;
            return None;
        };
        drop(db); // hash ধীর
        let hash = self.accounts.hash(plain).await;
        db = self.db.get().await?;
        let save = async {
            let tx = db.transaction().await.noted()?;
            if let Some(r) = asked {
                // একই কোড একবারই
                let used = tx.execute("UPDATE password_reset_requests SET status = 'used', used_at = NOW() WHERE id = $1 AND status = 'pending' AND expires_at > NOW()", &[&r]).await.noted()?;
                (used == 1).then_some(())?;
            }
            let secret = link.as_deref().map(hex);
            let n = tx
                .execute(
                    "UPDATE users SET password = $1, password_changed_at = NOW(), password_reset_at = NOW(), reset_token = NULL, reset_token_expiry = NULL, must_reset_password = false, password_unusable = false
                      WHERE id = $2 AND ($3::text IS NULL OR (reset_token = $3 AND reset_token_expiry > NOW())) AND LOWER(COALESCE(role, 'user')) = 'user' AND COALESCE(role_key, '') = '' AND agent_id IS NULL AND deleted_at IS NULL AND NOT COALESCE(is_banned, false)",
                    &[&hash?, &id, &secret],
                )
                .await
                .noted()?;
            (n == 1).then_some(())?;
            tx.commit().await.noted()
        };
        if save.await.is_none() {
            tally.undo(&db).await;
            return None;
        }

        let what = json!({ "kind": "reset", "user": id, "username": name, "via": if link.is_some() { "reset_link" } else { "admin_code" }, "token": link.as_deref().map(hex), "ip": ip.to_string(), "ua": agent_of(h), "english": is_english(Some(&session), h) });
        sign_out(&db, id, what, node, gateway).await;
        self.sessions.remember(&session, Some(("success", &texts.get("auth_password_reset_success"))), None, &db).await;
        let quota = (&TRIES, (TRIES.max.saturating_sub(hits as u32), reset));
        let mut r = self.reply(h, Reply { origin, cache: Some("no-store, private"), ..Reply::found("/login".into(), accept) }, None, Some(&session), quota).unwrap_or_else(broken);
        if hidden {
            foreign(&mut r);
        }
        r.headers_mut().insert("referrer-policy", hyper::header::HeaderValue::from_static("no-referrer"));
        Some(r)
    }
}

impl Reads {
    /// লগইন ছাড়া সাপোর্টে বার্তা। অ্যাকাউন্ট থাকুক বা না থাকুক একই উত্তর; অনুরোধে জমা রাখা ও অ্যাডমিনকে জানানো Node করে, পরে।
    pub async fn note(&self, req: &Parts, body: &[u8], ip: IpAddr, node: &Arc<Node>, gateway: &str) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        // ফর্মটা /reset-password/code পাতায়, সেটা no-referrer (app.js NULL_ORIGIN_FORMS)
        let hidden = text("origin")? == "null" && text("sec-fetch-site")? == "same-origin";
        let origin = if hidden { None } else { self.same_origin(h)? };
        (text("content-type")?.split(';').next()?.trim() == "application/x-www-form-urlencoded").then_some(())?;
        let f = form(body, &["_csrf", "identifier", "message", "website"])?;
        let who = js::trim(f.get("identifier")?);
        let id = Id::of(who)?;
        let said = f.get("message")?;
        said.chars().any(|c| !c.is_control() && !c.is_whitespace() && c != '\u{feff}').then_some(())?;
        let db = self.db.get().await?;
        let session = self.sessions.load(h, &db).await??;
        (self.sessions.csrf_ok(&session, f.get("_csrf")?) && session.user.is_none() && !self.switches(&db).await?.maintenance).then_some(())?;
        let texts = self.texts.get(is_english(Some(&session), h))?;
        let accept = text("accept")?;
        self.general.hit(Who::ip(ip), &GUEST)?;
        let place = ip_key(ip)?;
        let tally = Tally::add(&db, vec![format!("rl:reset:ip:{place}"), format!("rl:reset:acctip:{}|{place}", id.key()), format!("rl:reset:acct:{}", id.key())]).await?;
        let (hits, left) = tally.hits[1];
        if tally.hits[0].0 > PER_IP || hits > TRIES.max as i32 || tally.hits[2].0 > PER_ACCOUNT {
            tally.undo(&db).await;
            return None;
        }
        // লুকানো ঘর ভরা মানে বট: চুপচাপ একই উত্তর
        if f.get("website").is_none_or(|w| js::trim(w).is_empty()) {
            node.told(gateway, json!({ "kind": "resetnote", "identifier": who, "note": said, "ip": ip.to_string(), "ua": agent_of(h), "english": is_english(Some(&session), h) }));
        }
        self.sessions.remember(&session, Some(("success", &texts.get("reset_msg_sent"))), None, &db).await;
        let back = format!("/reset-password/code?u={}", crate::member::encode(who));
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
        assert_eq!(find("/reset-password/code"), Some(None));
        assert_eq!(find("/reset-password/0123456789abcdef"), Some(Some("0123456789abcdef".into())));
        assert_eq!((find("/reset-password/short"), find("/reset-password/0123456789abcdef/x"), find("/x")), (None, None, None));
    }
}
