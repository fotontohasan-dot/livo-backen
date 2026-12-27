//! Google দিয়ে লগইন (routes/auth.js /auth/google, services/googleAuth.js)।
//!
//! Google-এর code একবারই চলে, তাই সেটা খরচ হওয়ার আগে None (Node করে), পরে সবসময় নিজে উত্তর।
use base64::prelude::{Engine, BASE64_URL_SAFE_NO_PAD};
use hyper::{Method, Request, Response};
use livo_core::js;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use crate::accounts::{good_username, random_hex, unescape, Tally, Visit, SHOWN};
use crate::desk::encode;
use crate::limits::Limit;
use crate::portal::Caller;
use crate::proxy::Node;
use crate::reads::{Reads, Reply};
use crate::web::{fake, Ask};
use crate::{db::Noted, accounts::ip_key, Body};

const TRIES: Limit = Limit { max: 20, window: Duration::from_secs(900) };
const LOGIN: &str = "/login";
const CALLBACK: &str = "/auth/google/callback";
/// google-auth-library: ঘড়ির পার্থক্য ৫ মিনিট, টোকেনের মেয়াদ সর্বোচ্চ এক দিন
const SKEW: f64 = 300.0;
const LONGEST: f64 = 86_400.0;

struct App {
    id: String,
    secret: String,
}
impl App {
    fn get() -> Option<App> {
        let get = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        Some(App { id: get("GOOGLE_CLIENT_ID")?, secret: get("GOOGLE_CLIENT_SECRET")? })
    }
}
struct Person {
    google: String,
    email: Option<String>,
    sure: bool,
    name: Option<String>,
    picture: Option<String>,
}

/// Google-এর চাবি, নাম দিয়ে (n, e); ১ ঘণ্টা রাখা হয়, অচেনা নাম এলে আবার আনা
type Keys = HashMap<String, (Vec<u8>, Vec<u8>)>;
static KEYS: LazyLock<Mutex<Option<(Instant, Arc<Keys>)>>> = LazyLock::new(Mutex::default);

fn wait() -> Duration {
    Duration::from_millis(std::env::var("GOOGLE_AUTH_TIMEOUT_MS").ok().and_then(|v| v.trim().parse().ok()).filter(|n| *n > 0).unwrap_or(15_000))
}
async fn keys(kid: &str) -> Result<Arc<Keys>, String> {
    if let Some((at, k)) = KEYS.lock().map_err(|e| e.to_string())?.as_ref() {
        if at.elapsed() < Duration::from_secs(3600) && k.contains_key(kid) {
            return Ok(k.clone());
        }
    }
    let (status, body) = Ask { host: "www.googleapis.com", path: "/oauth2/v3/certs", body: None, wait: wait(), fake: fake("GOOGLE_FAKE_PORT") }.send().await?;
    let v: Value = serde_json::from_slice(&body).map_err(|_| format!("চাবি পড়া যায়নি: HTTP {status}"))?;
    let part = |k: &Value, n: &str| BASE64_URL_SAFE_NO_PAD.decode(k[n].as_str()?.trim_end_matches('=')).ok();
    let list: Keys = v["keys"].as_array().into_iter().flatten().filter(|k| k["kty"] == "RSA").filter_map(|k| Some((k["kid"].as_str()?.to_string(), (part(k, "n")?, part(k, "e")?)))).collect();
    let list = Arc::new(list);
    *KEYS.lock().map_err(|e| e.to_string())? = Some((Instant::now(), list.clone()));
    Ok(list)
}

/// স্বাক্ষর বাদে বাকি সব নিয়ম
fn judge(p: &Value, app: &str, nonce: &str, now: f64) -> Result<Person, &'static str> {
    let time = |k: &str| p[k].as_f64().or_else(|| p[k].as_str()?.parse().ok()).filter(|t| *t > 0.0);
    let (iat, exp) = (time("iat").ok_or("iat নেই")?, time("exp").ok_or("exp নেই")?);
    if exp >= now + LONGEST || now < iat - SKEW || now > exp + SKEW {
        return Err("টোকেনের সময় মেলে না");
    }
    if !matches!(p["iss"].as_str(), Some("accounts.google.com" | "https://accounts.google.com")) || p["aud"] != app {
        return Err("টোকেন অন্য কারো");
    }
    let text = |k: &str| p[k].as_str().filter(|s| !s.is_empty()).map(String::from);
    let google = text("sub").ok_or("sub নেই")?;
    if nonce.is_empty() || p["nonce"] != nonce {
        return Err("nonce মেলে না");
    }
    Ok(Person { google, email: text("email"), sure: p["email_verified"] == true, name: text("name"), picture: text("picture") })
}
async fn person(app: &App, back: &str, code: &str, nonce: &str) -> Result<Person, String> {
    let form = [("code", code), ("client_id", &app.id), ("client_secret", &app.secret), ("redirect_uri", back), ("grant_type", "authorization_code")].map(|(k, v)| format!("{k}={}", encode(v))).join("&");
    let (status, body) = Ask { host: "oauth2.googleapis.com", path: "/token", body: Some(("application/x-www-form-urlencoded", form)), wait: wait(), fake: fake("GOOGLE_FAKE_PORT") }.send().await?;
    let v: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    if !(200..300).contains(&status) {
        return Err(format!("HTTP {status} {}", v["error"].as_str().unwrap_or("")));
    }
    let token = v["id_token"].as_str().ok_or("id_token নেই")?;
    let parts: Vec<&str> = token.split('.').collect();
    let [head, body, sign] = parts[..] else { return Err("id_token ভাঙা".into()) };
    let json = |s: &str| serde_json::from_slice::<Value>(&BASE64_URL_SAFE_NO_PAD.decode(s).ok()?).ok();
    let (head, claims) = (json(head).ok_or("id_token ভাঙা")?, json(body).ok_or("id_token ভাঙা")?);
    let kid = head["kid"].as_str().ok_or("kid নেই")?;
    if head["alg"] != "RS256" {
        return Err("অচেনা স্বাক্ষর".into());
    }
    let keys = keys(kid).await?;
    let (n, e) = keys.get(kid).ok_or("চাবি মেলে না")?;
    let sign = BASE64_URL_SAFE_NO_PAD.decode(sign).map_err(|_| "স্বাক্ষর ভাঙা")?;
    let signed = &token[..token.rfind('.').unwrap_or(0)];
    ring::signature::RsaPublicKeyComponents { n, e }.verify(&ring::signature::RSA_PKCS1_2048_8192_SHA256, signed.as_bytes(), &sign).map_err(|_| "স্বাক্ষর মেলে না")?;
    Ok(judge(&claims, &app.id, nonce, crate::session::now_ms() / 1000.0)?)
}

/// কে ঢুকছে
struct Found {
    user: Value,
    new: bool,
    linked: bool,
}
async fn find(tx: &tokio_postgres::Transaction<'_>, p: &Person, hash: &str, code: Option<&str>) -> Option<Option<Found>> {
    let columns = format!("{SHOWN} AS shown, u.id, u.username, LOWER(COALESCE(u.role, '')) = 'admin' AS admin, COALESCE(u.is_banned, false) AS banned, COALESCE(u.totp_enabled, false) AS totp, u.password::text AS password, u.role,
        COALESCE(u.must_reset_password, false) AS must, CASE WHEN u.self_exclude_until > NOW() THEN to_char(u.self_exclude_until, 'FMDD/FMMM/YYYY') END AS away");
    let one = async |sql: String, args: &[&(dyn tokio_postgres::types::ToSql + Sync)]| crate::pg::first(tx, &sql, args).await;
    let was = |user: Value, linked: bool| Some(Some(Found { user, new: false, linked }));
    let user = one(format!("SELECT {columns} FROM users u WHERE u.google_id = $1"), &[&p.google]).await?;
    if user.is_object() {
        return was(user, false);
    }
    let email = p.email.as_deref().map(|e| js::trim(e).to_lowercase())?;
    // একই যাচাই করা ইমেইলের সাধারণ সদস্যের সাথেই জোড়ে; অ্যাডমিন, এজেন্টের বা যাচাইহীন অ্যাকাউন্ট নয়
    let user = one(
        format!(
            "UPDATE users u SET google_id = $1 WHERE LOWER(email) = $2 AND email_verified = true AND google_id IS NULL AND deleted_at IS NULL
              AND LOWER(COALESCE(role, 'user')) = 'user' AND COALESCE(role_key, '') = '' AND agent_id IS NULL RETURNING {columns}"
        ),
        &[&p.google, &email],
    )
    .await?;
    if user.is_object() {
        return was(user, true);
    }
    if one("SELECT 1 AS x FROM users WHERE LOWER(email) = $1 LIMIT 1".into(), &[&email]).await?.is_object() {
        return Some(None);
    }
    let own: String = email_name(p.email.as_deref()?);
    let base = if good_username(&own) { own } else { "user".into() };
    let mut name = base.clone();
    for n in 1.. {
        if !one("SELECT 1 AS x FROM users WHERE LOWER(username) = LOWER($1) LIMIT 1".into(), &[&name]).await?.is_object() {
            break;
        }
        name = format!("{base}{n}").chars().take(20).collect();
    }
    let by = match code {
        Some(c) => one("SELECT id FROM users WHERE referral_code = $1".into(), &[&c]).await?["id"].as_i64().map(|n| n as i32),
        None => None,
    };
    let user = one(
        format!(
            "INSERT INTO users AS u (username, email, password, role, coins, referral_code, email_verified, google_id, auth_provider, full_name, avatar, created_at, password_unusable, referred_by_id)
             VALUES ($1, $2, $3, 'user', 0, $4, $5, $6, 'google', $7, $8, NOW(), true, $9) RETURNING {columns}"
        ),
        &[&name, &email, &hash, &crate::accounts::referral_code(&name)?, &p.sure, &p.google, &p.name, &p.picture, &by],
    )
    .await?;
    let id = user["id"].as_i64()? as i32;
    if let Some(by) = by {
        tx.execute("INSERT INTO referrals (referrer_id, referred_id) VALUES ($1, $2) ON CONFLICT (referred_id) DO NOTHING", &[&by, &id]).await.noted()?;
    }
    tx.execute("INSERT INTO admin_logs (admin_id, admin_username, action_type, details) VALUES ($1, $2, 'GOOGLE_ACCOUNT_CREATED', $3)", &[&id, &name, &format!("Google Sign-In দিয়ে নতুন অ্যাকাউন্ট তৈরি: {}", p.email.as_deref()?)]).await.noted()?;
    Some(Some(Found { user, new: true, linked: false }))
}
fn email_name(email: &str) -> String {
    email.split('@').next().unwrap_or("").chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.')).take(15).collect()
}
fn bangla(s: &str) -> String {
    s.chars().map(|c| c.to_digit(10).and_then(|d| char::from_u32('০' as u32 + d)).unwrap_or(c)).collect()
}

impl Reads {
    pub async fn google<B>(&self, req: &Request<B>, ip: IpAddr, node: &Arc<Node>, gateway: &str) -> Option<Response<Body>> {
        let path = req.uri().path();
        (*req.method() == Method::GET && matches!(path, "/auth/google" | CALLBACK)).then_some(())?;
        let h = req.headers();
        let back = path == CALLBACK;
        let mut query: HashMap<String, String> = HashMap::new();
        for pair in req.uri().query().unwrap_or("").split('&').filter(|p| !p.is_empty()) {
            let (k, v) = pair.split_once('=')?;
            let (k, v) = (unescape(k)?, unescape(v)?);
            let plain = k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && !v.contains(['<', '>', '\'', '"', ';', '\0', '`']);
            (plain && query.insert(k, v).is_none()).then_some(())?;
        }
        (back || query.is_empty()).then_some(())?;
        let db = self.db.get().await?;
        let mut c: Caller = self.caller(h, path, false, ip, false, &db).await?;
        let host = c.host;
        let site = self.base_url(c.proto, host)?;
        // সেশন না থাকলে নতুনটা Node বানায়
        let o = c.open.as_ref()?;
        (!self.switches(&db).await?.maintenance).then_some(())?;
        let (state, nonce) = (o.sess["googleOAuthState"].as_str().unwrap_or("").to_string(), o.sess["googleOAuthNonce"].as_str().unwrap_or("").to_string());
        let lang = o.session.lang().map(String::from);
        let session = o.session.clone();
        let tally = Tally::add(&db, vec![format!("rl:googleoauth:{}", ip_key(ip)?.strip_prefix("ip:")?)]).await?;
        let (hits, reset) = tally.hits[0];
        if hits > TRIES.max as i32 {
            tally.undo(&db).await;
            return None;
        }
        c.quota = (&TRIES, ((TRIES.max as i32 - hits).max(0) as u32, reset));
        let app = App::get();
        let redirect = format!("{site}{CALLBACK}");
        let leave = async |c: &mut Caller<'_>, db: &deadpool_postgres::Object, to: &str, patch: Value| -> Option<Response<Body>> { c.go(to.into(), patch, db).await };
        if !back {
            let done = match &app {
                None => {
                    let say = c.say.get("auth_google_login_unavailable");
                    leave(&mut c, &db, LOGIN, json!({ "flash": { "error": [say] } })).await
                }
                Some(app) => {
                    let (state, nonce) = (random_hex(24)?, random_hex(24)?);
                    let to = format!(
                        "https://accounts.google.com/o/oauth2/v2/auth?access_type=online&scope=openid%20email%20profile&state={state}&nonce={nonce}&prompt=select_account&response_type=code&client_id={}&redirect_uri={}",
                        encode(&app.id),
                        encode(&redirect)
                    );
                    leave(&mut c, &db, &to, json!({ "googleOAuthState": state, "googleOAuthNonce": nonce })).await
                }
            };
            if done.is_none() {
                tally.undo(&db).await;
            }
            return done;
        }

        let say = c.say.clone();
        let sorry = |key: &str| json!({ "googleOAuthState": null, "googleOAuthNonce": null, "flash": { "error": [say.get(key)] } });
        let get = |k: &str| query.get(k).map(String::as_str).filter(|v| !v.is_empty());
        let early = if get("error").is_some() {
            Some("auth_google_login_cancelled")
        } else if get("code").is_none() || get("state").is_none_or(|s| state.is_empty() || s != state) {
            Some("auth_google_login_invalid_request")
        } else if app.is_none() {
            Some("auth_google_login_unavailable")
        } else {
            None
        };
        if let Some(key) = early {
            let r = leave(&mut c, &db, LOGIN, sorry(key)).await;
            if r.is_none() {
                tally.undo(&db).await;
            }
            return r;
        }
        let ref_code = crate::session::cookie(h, "ref_code").unwrap_or("");
        let ref_code = Some(ref_code).filter(|s| (1..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b)));
        // state একবারই চলে: Google-কে জিজ্ঞেস করার আগেই মোছা, তাই পাশাপাশি দ্বিতীয় অনুরোধ আর চলে না
        self.sessions.change(c.open.as_mut()?, json!({ "googleOAuthState": null, "googleOAuthNonce": null }), &db).await?;
        drop(db);
        let agent = h.get("user-agent").and_then(|v| v.to_str().ok()).unwrap_or("");
        let print = h.get("x-device-fingerprint").and_then(|v| v.to_str().ok()).filter(|v| !v.is_empty());

        // ---- এখান থেকে code খরচ হয়ে যায়: সবসময় নিজের উত্তর ----
        let done = async {
            let p = match person(app.as_ref()?, &redirect, get("code")?, &nonce).await {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("[google] {e}");
                    return None;
                }
            };
            if p.email.is_none() || !p.sure {
                return Some(Err("auth_google_email_not_verified".to_string()));
            }
            // এই পাসওয়ার্ড কেউ জানে না, এটা দিয়ে লগইন হয় না
            let hash = self.accounts.hash(&random_hex(32)?).await?;
            let mut db = self.db.get().await?;
            let tx = db.transaction().await.noted()?;
            let Some(f) = find(&tx, &p, &hash, ref_code).await? else { return Some(Err("auth_google_not_linked".into())) };
            let u = &f.user;
            let id = u["id"].as_i64()? as i32;
            let parts = Request::builder().method("GET").uri(req.uri().clone()).body(()).ok()?.into_parts().0;
            let v = Visit { reads: self, node, token: gateway, req: &parts, ip, agent, fingerprint: print, origin: c.origin, session: session.clone(), texts: say.clone() };
            let refused = if u["banned"] == true { Some("auth_account_banned".to_string()) } else { u["away"].as_str().map(|d| format!("auth_self_excluded_until {}", bangla(d))) };
            if let Some(why) = refused {
                tx.commit().await.noted()?;
                v.tell(id, &f_note(&f)).await;
                return Some(Err(why));
            }
            if u["admin"] == true {
                tx.commit().await.noted()?;
                return Some(Ok((None, u.clone(), f.new)));
            }
            let mut sess = json!({ "user": u["shown"] });
            if let Some(l) = &lang {
                sess["lang"] = l.as_str().into();
            }
            if u["must"] == true {
                sess["flash"] = json!({ "error": [say.get("auth_password_reset_required")] });
            }
            let fresh = v.start(&tx, id, sess).await?;
            tx.commit().await.noted()?;
            v.greet_as(id, &fresh, &f_note(&f)).await;
            Some(Ok((Some(fresh), u.clone(), f.new)))
        };
        let done = done.await;
        let finish = async {
            let db = self.db.get().await?;
            match done.unwrap_or_else(|| Err("auth_google_login_failed".into())) {
                Err(key) => {
                    let mut patch = sorry(key.split(' ').next()?);
                    if let Some((k, day)) = key.split_once(' ') {
                        patch["flash"]["error"] = json!([say.with(k, day)]);
                    }
                    leave(&mut c, &db, LOGIN, patch).await
                }
                // অ্যাডমিনের 2FA বাধ্যতামূলক, যেদিক দিয়েই ঢুকুক
                Ok((None, u, _)) => {
                    let salt = random_hex(16)?;
                    let p = json!({ "id": u["id"], "username": u["username"], "role": u["role"], "at": crate::session::now_ms() as i64, "pw": crate::entry::mark(u["password"].as_str()?, &salt).await?, "salt": salt });
                    let (to, patch) = if u["totp"] == true { ("/admin/login/2fa", json!({ "pending2FA": p, "twoFAAttempts": 0 })) } else { ("/admin/2fa/mandatory-setup", json!({ "pendingEnrollment": p })) };
                    leave(&mut c, &db, to, patch).await
                }
                Ok((Some(fresh), u, new)) => {
                    let mut cookies: Vec<String> = fresh.refresh.iter().map(|raw| self.sessions.keep("livo_rt", raw, crate::accounts::refresh_cookie_ms())).collect();
                    if new {
                        cookies.push(self.sessions.forget("ref_code"));
                    }
                    let to = if u["must"] == true { "/profile/security/login-password" } else { "/" };
                    c.send(Reply { cookies, ..Reply::found(to.into(), c.accept()) }, Some(&fresh.session))
                }
            }
        };
        Some(finish.await.unwrap_or_else(crate::reads::broken))
    }
}
/// Node-এর ভাগ: নতুন অ্যাকাউন্টের জালিয়াতি-যাচাই, বা মালিককে জানানো যে Google জুড়েছে
fn f_note(f: &Found) -> Value {
    json!({ "fresh": f.new, "email": f.user["shown"]["email"], "linked": f.linked })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claims() -> Value {
        json!({ "iss": "https://accounts.google.com", "aud": "app", "sub": "42", "nonce": "n", "iat": 1000, "exp": 4600, "email": "A@b.c", "email_verified": true })
    }
    #[test]
    fn rules() {
        assert!(judge(&claims(), "app", "n", 2000.0).is_ok_and(|p| p.google == "42" && p.sure));
        for (k, v) in [("iss", json!("evil.test")), ("aud", json!("other")), ("sub", json!("")), ("nonce", json!("x")), ("exp", json!(1000)), ("exp", json!(999_999)), ("iat", json!(9000)), ("iat", Value::Null)] {
            let mut c = claims();
            c[k] = v.clone();
            assert!(judge(&c, "app", "n", 2000.0).is_err(), "{k} {v}");
        }
        assert!(judge(&claims(), "app", "", 2000.0).is_err());
        let mut c = claims();
        c["email_verified"] = "true".into();
        assert!(judge(&c, "app", "n", 2000.0).is_ok_and(|p| !p.sure));
    }
    #[test]
    fn names() {
        assert_eq!((email_name("ab+c.d_e@x.y"), email_name("ক@x"), bangla("5/3/2027")), ("abc.d_e".into(), String::new(), "৫/৩/২০২৭".into()));
    }
}
