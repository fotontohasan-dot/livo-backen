//! সদস্যের নিজের তথ্য বদল (routes/profile.js): নাম, ব্যক্তিগত তথ্য, কার্ড, পাসওয়ার্ড, ট্রানজেকশন পাসওয়ার্ড, উত্তোলন PIN, ডিপোজিটের সীমা, মতামত, ছবি।
//!
//! শুধু সফলটা Rust মেটায়; ভুল হলে None, কিছুই বদলায় না, আর বার্তা ও ভুল PIN গোনা Node-এর।
use hyper::http::request::Parts;
use hyper::Response;
use livo_core::{js, money, password};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio_postgres::Transaction;
use unicode_normalization::char::is_combining_mark;

use crate::accounts::{form, good_username, phone, Tally};
use crate::db::Noted;
use crate::limits::{Limit, Who, USER};
use crate::proxy::Node;
use crate::reads::{account, broken, Reads, Reply};
use crate::session::is_english;
use crate::texts::Texts;
use crate::Body;

/// routes/profile.js accountSecurityLimiter
const PIN_TRIES: Limit = Limit { max: 6, window: Duration::from_secs(900) };
/// app.js financialLimiter
const MONEY: Limit = Limit { max: 20, window: Duration::from_secs(900) };
const MAX_CARDS: i64 = 20;
const AVATARS: [u8; 16] = [12, 33, 5, 47, 8, 25, 15, 44, 68, 32, 60, 51, 20, 49, 65, 57];
/// services/withdrawPolicy.js holdActiveSql, services/withdrawPin.js PIN_NEEDS_ADMIN_SQL; $1 = ইউজার
const GATE: &str = "SELECT NOT COALESCE(
      GREATEST(password_reset_at, password_direct_reset_at) + make_interval(hours => (SELECT CASE WHEN v = '' THEN 0 WHEN v ~ '^[0-9]{1,3}$' AND v::int <= 720 THEN v::int ELSE 720 END
         FROM (SELECT COALESCE((SELECT BTRIM(value::text) FROM site_settings WHERE key = 'post_reset_hold_hours'), '') AS v) s)) > NOW()
      AND (post_reset_hold_cleared_at IS NULL OR post_reset_hold_cleared_at < GREATEST(password_reset_at, password_direct_reset_at)), false),
    NOT (password_direct_reset_at IS NOT NULL AND (withdraw_pin_admin_reset_at IS NULL OR withdraw_pin_admin_reset_at <= password_direct_reset_at))
  FROM users WHERE id = $1 FOR UPDATE";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Edit {
    Name,
    Personal,
    /// সিকিউরিটি পাতা থেকে কি না
    AddCard(bool),
    DropCard(bool, i32),
    Password,
    TxPassword,
    DepositLimit,
    Feedback,
    Avatar,
    PinCreate,
    PinChange,
    PinReset,
}
impl Edit {
    pub fn find(path: &str) -> Option<Edit> {
        let id = |s: &str| s.parse::<i32>().ok().filter(|n| *n > 0 && n.to_string() == s);
        let p = path.strip_prefix("/profile/")?;
        Some(match p {
            "update" => Edit::Name,
            "update-personal" => Edit::Personal,
            "add-bank-card" => Edit::AddCard(true),
            "cards/add" => Edit::AddCard(false),
            "change-password" => Edit::Password,
            "set-transaction-password" => Edit::TxPassword,
            "responsible/deposit-limit" => Edit::DepositLimit,
            "feedback" => Edit::Feedback,
            "update-avatar" => Edit::Avatar,
            "withdraw-pin/create" => Edit::PinCreate,
            "withdraw-pin/change" => Edit::PinChange,
            "withdraw-pin/reset" => Edit::PinReset,
            _ => match p.strip_prefix("delete-bank-card/") {
                Some(n) => Edit::DropCard(true, id(n)?),
                None => Edit::DropCard(false, id(p.strip_prefix("cards/delete/")?)?),
            },
        })
    }
    fn fields(self) -> &'static [&'static str] {
        match self {
            Edit::Name => &["_csrf", "username"],
            Edit::Personal => &["_csrf", "full_name", "phone", "current_password", "currentPassword"],
            Edit::AddCard(_) => &["_csrf", "bank_name", "account_number", "wallet_kind", "from"],
            Edit::DropCard(..) => &["_csrf"],
            Edit::Password => &["_csrf", "current_password", "new_password", "currentPassword", "newPassword", "confirmPassword"],
            Edit::TxPassword => &["_csrf", "currentPassword", "newPassword", "confirmPassword", "loginPassword", "current_password"],
            Edit::DepositLimit => &["_csrf", "limit"],
            Edit::Feedback => &["_csrf", "message"],
            Edit::Avatar => &["_csrf", "avatar"],
            Edit::PinCreate => &["_csrf", "pin", "confirmPin"],
            Edit::PinChange => &["_csrf", "currentPin", "newPin", "confirmNewPin"],
            Edit::PinReset => &["_csrf", "accountPassword", "newPin", "confirmNewPin"],
        }
    }
    fn is_pin(self) -> bool {
        matches!(self, Edit::PinCreate | Edit::PinChange | Edit::PinReset)
    }
    /// রিসেটের পরের হোল্ডে বন্ধ
    fn held(self) -> bool {
        self.is_pin() || matches!(self, Edit::AddCard(_) | Edit::DropCard(..) | Edit::TxPassword)
    }
}

/// `[\p{L}\p{M}\p{N}]`; ইংরেজি ও বাংলা ছাড়া অন্য লিপি হলে None
fn letter(c: char) -> Option<bool> {
    (c.is_ascii() || ('\u{980}'..='\u{9ff}').contains(&c)).then(|| c.is_ascii_alphanumeric() || (!c.is_ascii() && (c.is_alphabetic() || is_combining_mark(c) || c.is_numeric())))
}
fn bank_name(s: &str) -> Option<bool> {
    let mut ok = (2..=60).contains(&s.chars().count());
    for (i, c) in s.chars().enumerate() {
        ok &= (i > 0 && " .,&()/-".contains(c)) || letter(c)?;
    }
    Some(ok)
}
fn bank_number(s: &str) -> bool {
    (4..=100).contains(&s.len()) && s.as_bytes()[0].is_ascii_alphanumeric() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b" _.:/-".contains(&b))
}
/// utils/walletKind.js isCryptoName
fn is_crypto(name: &str) -> bool {
    let n = name.to_lowercase();
    let word = |w: &str| n.match_indices(w).any(|(i, _)| {
        let side = |c: Option<char>| c.is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
        side(n[..i].chars().next_back()) && side(n[i + w.len()..].chars().next())
    });
    ["usdt", "tether", "bitcoin", "ethereum", "litecoin", "trc20", "trc-20", "bep20", "bep-20", "erc20", "erc-20", "crypto"].iter().any(|w| n.contains(w)) || ["btc", "eth", "ltc"].iter().any(|w| word(w))
}
/// services/withdrawPin.js isWeakPin-এর উল্টো
fn strong_pin(p: &str) -> bool {
    let b = p.as_bytes();
    let step = |d: i16| b.windows(2).all(|w| i16::from(w[1]) - i16::from(w[0]) == d);
    b.len() == 6 && b.iter().all(u8::is_ascii_digit) && !step(0) && !step(1) && !step(-1)
}

/// কাজের ফল: পরের পাতা, বার্তা, সেশনের user-এ যা বদলায়, Node-এর ভাগ
struct Made {
    to: String,
    say: String,
    user: Value,
    tell: Option<Value>,
}
/// আগে থেকে ধীরে বানানো বা মেলানো জিনিস
#[derive(Default)]
struct Ready {
    /// নতুন পাসওয়ার্ড বা PIN-এর hash
    hash: Option<String>,
    /// যেটার সাথে পুরনোটা মিলেছে; এর মধ্যে বদলে গেলে চলবে না
    matched: Option<String>,
    first: bool,
}

struct Editor<'a> {
    tx: &'a Transaction<'a>,
    user: i32,
    f: &'a HashMap<String, String>,
    say: &'a Texts,
}
impl Editor<'_> {
    fn field(&self, k: &str) -> &str {
        self.f.get(k).map_or("", String::as_str)
    }
    async fn run(&self, sql: &str, args: &[&(dyn tokio_postgres::types::ToSql + Sync)]) -> Option<u64> {
        self.tx.execute(sql, args).await.noted()
    }
    fn made(&self, to: &str, key: &str) -> Made {
        Made { to: to.into(), say: self.say.get(key), user: json!({}), tell: None }
    }

    async fn edit(&self, e: Edit, r: &Ready) -> Option<Made> {
        let gate = self.tx.query_one(GATE, &[&self.user]).await.noted()?;
        let (free, own_pin): (bool, bool) = (gate.try_get(0).noted()?, gate.try_get(1).noted()?);
        (free || !e.held()).then_some(())?;
        match e {
            Edit::Name => {
                let name = js::trim(self.field("username"));
                good_username(name).then_some(())?;
                let taken = self.tx.query_opt("SELECT 1 FROM users WHERE LOWER(username) = LOWER($1) AND id <> $2 LIMIT 1", &[&name, &self.user]).await.noted()?;
                taken.is_none().then_some(())?;
                self.run("UPDATE users SET username = $1 WHERE id = $2", &[&name, &self.user]).await?;
                Some(Made { user: json!({ "username": name }), ..self.made("/profile", "profile_msg_04") })
            }
            Edit::Personal => {
                let full: String = js::trim(self.field("full_name")).to_string();
                (js::len16(&full) <= 100).then_some(())?;
                let given = js::trim(self.field("phone"));
                let number = if given.is_empty() { String::new() } else { phone(given).filter(|p| p.len() == 11 && p.starts_with("01") && matches!(p.as_bytes()[2], b'3'..=b'9'))? };
                let now: Option<String> = self.tx.query_one("SELECT phone::text FROM users WHERE id = $1", &[&self.user]).await.noted()?.try_get(0).noted()?;
                if number != now.unwrap_or_default() {
                    // ফোন বদলাতে পাসওয়ার্ড লাগে
                    (free && r.matched.is_some()).then_some(())?;
                    if !number.is_empty() {
                        self.tx.query_opt("SELECT 1 FROM users WHERE phone = $1 AND id <> $2 LIMIT 1", &[&number, &self.user]).await.noted()?.is_none().then_some(())?;
                    }
                }
                let some = |s: &String| Some(s.clone()).filter(|s| !s.is_empty());
                let same = self.run("UPDATE users SET full_name = $1, phone = $2 WHERE id = $3 AND ($4::text IS NULL OR password = $4)", &[&some(&full), &some(&number), &self.user, &r.matched]).await?;
                (same == 1).then_some(())?;
                Some(Made { user: json!({ "full_name": full, "phone": number }), ..self.made("/profile/security/personal", "profile_msg_06") })
            }
            Edit::AddCard(security) => {
                let kind = self.field("wallet_kind");
                let (name, account) = (js::trim(self.field("bank_name")), js::trim(self.field("account_number")));
                (matches!(kind, "ewallet" | "crypto") && is_crypto(self.field("bank_name")) == (kind == "crypto") && bank_name(name)? && bank_number(account)).then_some(())?;
                let row = self.tx.query_one("SELECT COUNT(*), COALESCE(BOOL_OR(bank_name = $2 AND account_number = $3), false) FROM bank_cards WHERE user_id = $1", &[&self.user, &name, &account]).await.noted()?;
                (row.try_get::<_, i64>(0).noted()? < MAX_CARDS && !row.try_get::<_, bool>(1).noted()?).then_some(())?;
                self.run("INSERT INTO bank_cards (user_id, bank_name, account_number, wallet_kind) VALUES ($1, $2, $3, $4)", &[&self.user, &name, &account, &kind]).await?;
                let to = if security { "/profile/security/bank" } else if self.field("from") == "withdraw" { "/payment/withdraw" } else { "/profile/cards" };
                let last = &account[account.len() - 4..];
                Some(Made { tell: Some(json!({ "what": "card_added", "name": name, "last": last })), ..self.made(to, if security { "profile_msg_08" } else { "profile_msg_32" }) })
            }
            Edit::DropCard(security, id) => {
                self.run("DELETE FROM bank_cards WHERE id = $1 AND user_id = $2", &[&id, &self.user]).await?;
                Some(self.made(if security { "/profile/security/bank" } else { "" }, "profile_msg_10"))
            }
            Edit::Password => {
                let n = self.run("UPDATE users SET password = $1, password_changed_at = NOW(), must_reset_password = false, password_unusable = false WHERE id = $2 AND password = $3", &[r.hash.as_ref()?, &self.user, r.matched.as_ref()?]).await?;
                (n == 1).then_some(())?;
                Some(Made { tell: Some(json!({ "what": "password" })), ..self.made("/profile/security/login-password", "profile_msg_14") })
            }
            Edit::TxPassword => {
                (!r.first || own_pin).then_some(())?;
                let n = self
                    .run(
                        "UPDATE users SET transaction_password = $1 WHERE id = $2 AND CASE WHEN $4 THEN COALESCE(transaction_password, '') = '' AND password = $3 ELSE transaction_password = $3 END",
                        &[r.hash.as_ref()?, &self.user, r.matched.as_ref()?, &r.first],
                    )
                    .await?;
                (n == 1).then_some(())?;
                Some(self.made("/profile/security/transaction-password", if r.first { "profile_msg_19" } else { "profile_msg_18" }))
            }
            Edit::DepositLimit => {
                let raw = self.field("limit");
                let n = if raw.is_empty() || js::trim(raw) == "0" { None } else { Some(money::parse_number(&json!({ "raw": raw, "min": 1, "max": 1_000_000_000, "decimals": 0 })).as_f64()?) };
                self.run("UPDATE users SET daily_deposit_limit = $1::text::numeric WHERE id = $2", &[&n.map(js::num_str), &self.user]).await?;
                let say = n.map_or_else(|| self.say.get("profile_msg_daily_limit_removed"), |n| self.say.with("profile_msg_daily_limit_set", js::num_str(n)));
                Some(Made { say, ..self.made("/profile/responsible", "") })
            }
            Edit::Feedback => {
                let m = js::trim(self.field("message"));
                (!m.is_empty() && js::len16(m) <= 1000).then_some(())?;
                self.run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, 0, 'feedback', $2)", &[&self.user, &m]).await?;
                Some(self.made("/profile/feedback", "profile_msg_33"))
            }
            Edit::Avatar => {
                let a = self.field("avatar");
                AVATARS.iter().any(|n| a == format!("https://i.pravatar.cc/300?img={n}")).then_some(())?;
                self.run("UPDATE users SET avatar = $1 WHERE id = $2", &[&a, &self.user]).await?;
                Some(Made { user: json!({ "avatar": a }), ..self.made("", "") })
            }
            Edit::PinCreate | Edit::PinReset | Edit::PinChange => {
                (own_pin || e == Edit::PinChange).then_some(())?;
                let (filter, created, tell, say) = match e {
                    Edit::PinCreate => ("withdraw_pin_hash IS NULL AND $3::text IS NULL", ", withdraw_pin_created_at = NOW()", "pin_created", "pin_created"),
                    Edit::PinReset => ("password = $3", "", "pin_reset", "pin_reset_done"),
                    _ => ("withdraw_pin_hash = $3 AND COALESCE(withdraw_pin_locked_until <= NOW(), true)", "", "pin_changed", "pin_changed"),
                };
                let sql = format!("UPDATE users SET withdraw_pin_hash = $1{created}, withdraw_pin_updated_at = NOW(), withdraw_pin_failed_attempts = 0, withdraw_pin_locked_until = NULL WHERE id = $2 AND {filter}");
                (self.run(&sql, &[r.hash.as_ref()?, &self.user, &r.matched]).await? == 1).then_some(())?;
                Some(Made { tell: Some(json!({ "what": tell })), ..self.made("/profile/security/security", say) })
            }
        }
    }
}

impl Reads {
    pub async fn edit(&self, e: Edit, req: &Parts, body: &[u8], ip: std::net::IpAddr, node: &Arc<Node>, token: &str) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let origin = self.same_origin(h)?;
        let accept = text("accept")?;
        let f: HashMap<String, String> = match text("content-type")?.split(';').next()?.trim() {
            "application/x-www-form-urlencoded" => form(body, e.fields())?,
            "application/json" if e == Edit::Avatar => match serde_json::from_slice(body).ok()? {
                Value::Object(m) => m.into_iter().map(|(k, v)| (e.fields().contains(&k.as_str())).then(|| Some((k, v.as_str()?.to_string())))?).collect::<Option<_>>()?,
                _ => return None,
            },
            "" if body.is_empty() => HashMap::new(),
            _ => return None,
        };
        // কার্ড মোছার পর যে পাতা থেকে এসেছে সেখানে (utils/redirectBack.js); নিজের সাদামাটা ঠিকানা না হলে Node
        let from = match e {
            Edit::DropCard(false, _) => match text("referer")? {
                "" => "/profile/cards".to_string(),
                r => {
                    let path = r.split_once("://")?.1.strip_prefix(text("host")?).filter(|p| p.starts_with('/') && !p.starts_with("//"))?;
                    path.bytes().all(|b| b.is_ascii_alphanumeric() || b"/-_?=.".contains(&b)).then(|| path.to_string())?
                }
            },
            _ => String::new(),
        };
        let mut db = self.db.get().await?;
        let session = self.sessions.load(h, &db).await??;
        let user = session.user.as_ref()?;
        let given = f.get("_csrf").map(String::as_str).filter(|t| !t.is_empty()).unwrap_or(text("x-csrf-token")?);
        (self.sessions.csrf_ok(&session, given) && !self.switches(&db).await?.maintenance && user.role != "admin").then_some(())?;
        account(user, &db).await?;
        let texts = self.texts.get(is_english(Some(&session), h))?;
        let general = self.general.hit(Who::User(user.id), &USER)?;
        let counted = match e {
            Edit::Name | Edit::Personal | Edit::AddCard(true) | Edit::Password => Some((format!("rl:financial:u:{}", user.id), &MONEY)),
            e if e.is_pin() => Some((format!("rl:account_security:u_{}", user.id), &PIN_TRIES)),
            _ => None,
        };
        let limit = counted.as_ref().map_or(&USER, |c| c.1);
        let tally = Tally::add(&db, counted.into_iter().map(|c| c.0).collect()).await?;
        let quota = match tally.hits.first() {
            Some(m) if m.0 > limit.max as i32 => {
                tally.undo(&db).await;
                return None;
            }
            Some(m) => (limit, (limit.max - m.0 as u32, m.1)),
            None => (&USER, general),
        };
        let row = db.query_opt("SELECT password, transaction_password, withdraw_pin_hash, COALESCE(password_unusable, false), username, phone::text, email, full_name FROM users WHERE id = $1", &[&user.id]).await.noted();
        drop(db); // পাসওয়ার্ড মেলানো ও hash ধীর
        let ready = self.prepare(e, &f, row.flatten()).await;
        db = self.db.get().await?;
        let work = async {
            let ready = ready?;
            let tx = db.transaction().await.noted()?;
            let made = Editor { tx: &tx, user: user.id, f: &f, say: &texts }.edit(e, &ready).await?;
            tx.commit().await.noted()?;
            Some(made)
        };
        let Some(made) = work.await else {
            tally.undo(&db).await;
            return None;
        };

        if let Some(mut tell) = made.tell {
            tell["kind"] = "edited".into();
            tell["user"] = user.id.into();
            tell["username"] = user.raw["username"].clone();
            tell["sid"] = session.sid().into();
            tell["ip"] = ip.to_string().into();
            if e == Edit::Password {
                // অন্য সব ডিভাইস থেকে লগআউট উত্তরের আগেই; Node না পারলে এখানেই
                if node.account(token, tell.clone()).await.is_none() {
                    db.execute("DELETE FROM user_sessions WHERE sess->'user'->>'id' = $1::text AND sid <> $2", &[&user.id.to_string(), &session.sid()]).await.noted();
                    db.execute("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL AND family_id NOT IN (SELECT family_id FROM refresh_tokens WHERE user_id = $1 AND sid = $2 AND revoked_at IS NULL)", &[&user.id, &session.sid()]).await.noted();
                    node.told(token, tell);
                }
            } else {
                node.told(token, tell);
            }
        }
        let json_answer = e == Edit::Avatar;
        self.sessions.amend(&session, &made.user, (!json_answer).then_some(("success", made.say.as_str())), &db).await;
        let reply = if json_answer {
            Reply::json(json!({ "success": true, "avatar": made.user["avatar"] }).to_string().into())
        } else {
            Reply::found(if made.to.is_empty() { from } else { made.to }, accept)
        };
        Some(self.reply(h, Reply { origin, ..reply }, None, Some(&session), quota).unwrap_or_else(broken))
    }

    async fn prepare(&self, e: Edit, f: &HashMap<String, String>, row: Option<tokio_postgres::Row>) -> Option<Ready> {
        let get = |keys: &[&str]| keys.iter().find_map(|k| f.get(*k).filter(|v| !v.is_empty())).cloned();
        let row = row?;
        let col = |i: usize| row.try_get::<_, Option<String>>(i).noted().flatten().filter(|v| !v.is_empty());
        let (login, spend, pin) = (col(0), col(1), col(2));
        let bcrypt = |h: &Option<String>| h.as_ref().is_none_or(|h| h.starts_with("$2"));
        (self.accounts.on() && [&login, &spend, &pin].iter().all(|h| bcrypt(h))).then_some(())?;
        let unusable: bool = row.try_get(3).noted()?;
        let mut out = Ready::default();
        // পুরনোটা: কোন hash-এর সাথে, কী দেওয়া হয়েছে; তারপর নতুনটা
        let (old, new) = match e {
            Edit::Personal => match get(&["current_password", "currentPassword"]) {
                Some(p) => (Some((login?, p)), None),
                None => return Some(out),
            },
            Edit::Password => {
                let new = get(&["new_password", "newPassword"])?;
                f.get("confirmPassword").is_none_or(|c| c.is_empty() || *c == new).then_some(())?;
                let own: Vec<Option<String>> = (4..8).map(col).collect();
                let policy = password::validate(&json!({ "password": new, "own": own, "minLength": 8, "minLengthReason": "x" }));
                (policy["valid"] == true).then_some(())?;
                (Some((login?, get(&["current_password", "currentPassword"])?)), Some(new))
            }
            Edit::TxPassword => {
                let new = get(&["newPassword"])?;
                (f.get("confirmPassword") == Some(&new) && js::len16(&new) >= 8 && new.len() <= 72).then_some(())?;
                out.first = spend.is_none();
                let old = match spend {
                    Some(h) => (h, get(&["currentPassword"])?),
                    None => (login?, get(&["loginPassword", "current_password"])?),
                };
                (Some(old), Some(new))
            }
            Edit::PinCreate | Edit::PinChange | Edit::PinReset => {
                let (a, b) = if e == Edit::PinCreate { ("pin", "confirmPin") } else { ("newPin", "confirmNewPin") };
                let new = get(&[a])?;
                (f.get(b) == Some(&new) && strong_pin(&new)).then_some(())?;
                // লগইন পাসওয়ার্ডের সমান PIN নয়
                if let (Some(l), false) = (&login, unusable) {
                    (!self.accounts.matches(&new, Some(l.clone())).await?).then_some(())?;
                }
                let old = match e {
                    Edit::PinCreate => {
                        pin.is_none().then_some(())?;
                        None
                    }
                    Edit::PinChange => Some((pin?, get(&["currentPin"]).filter(|p| p.len() == 6 && p.bytes().all(|b| b.is_ascii_digit()))?)),
                    _ => Some((login?, get(&["accountPassword"])?)),
                };
                (old, Some(new))
            }
            _ => return Some(out),
        };
        if let Some((hash, plain)) = old {
            self.accounts.matches(&plain, Some(hash.clone())).await?.then_some(())?;
            out.matched = Some(hash);
        }
        if let Some(n) = new {
            out.hash = Some(self.accounts.hash(&n).await?);
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules() {
        assert!(strong_pin("192837") && !strong_pin("111111") && !strong_pin("123456") && !strong_pin("654321") && !strong_pin("12345") && !strong_pin("12345a"));
        assert!(is_crypto("USDT (TRC20)") && is_crypto("My BTC") && !is_crypto("Ethical Bank") && !is_crypto("bKash") && is_crypto("eth"));
        assert_eq!((bank_name("বিকাশ পার্সোনাল"), bank_name("bKash"), bank_name("a"), bank_name("<b>"), bank_name("Банк")), (Some(true), Some(true), Some(false), Some(false), None));
        assert!(bank_number("01711-111111") && !bank_number("-0171") && !bank_number("017"));
        assert_eq!((Edit::find("/profile/cards/delete/7"), Edit::find("/profile/delete-bank-card/07"), Edit::find("/profile/update")), (Some(Edit::DropCard(false, 7)), None, Some(Edit::Name)));
    }
}
