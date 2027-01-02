//! সদস্যের নিজের তথ্য বদল (routes/profile.js): নাম, ব্যক্তিগত তথ্য, কার্ড, পাসওয়ার্ড, ট্রানজেকশন পাসওয়ার্ড, উত্তোলন PIN, ডিপোজিটের সীমা, মতামত, ছবি।
//!
//! ভুল হলে কিছুই বদলায় না, শুধু বার্তা; ভুল PIN গোনা হয়।
use hyper::http::request::Parts;
use hyper::Response;
use livo_core::{js, money, password};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::Duration;
use tokio_postgres::Transaction;
use unicode_normalization::char::is_combining_mark;

use crate::accounts::{good_username, phone, Tally};
use crate::db::Noted;
use crate::limits::{Limit, Who, USER};
use crate::payments::{held, No, Pin};
use crate::reads::{allowed, broken, Reads, Reply};
use crate::session::is_english;
use crate::texts::Texts;
use crate::Body;

/// routes/profile.js accountSecurityLimiter
const PIN_TRIES: Limit = Limit { max: 6, window: Duration::from_secs(900) };
/// app.js financialLimiter
const MONEY: Limit = Limit { max: 20, window: Duration::from_secs(900) };
const MAX_CARDS: i64 = 20;
const AVATARS: [u8; 16] = [12, 33, 5, 47, 8, 25, 15, 44, 68, 32, 60, 51, 20, 49, 65, 57];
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
        let id = crate::desk::number;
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
    /// ভুল হলে যে পাতায় ফেরত
    fn home(self) -> &'static str {
        match self {
            Edit::Name => "/profile",
            Edit::Personal => "/profile/security/personal",
            Edit::AddCard(true) | Edit::DropCard(true, _) => "/profile/security/bank",
            Edit::AddCard(false) | Edit::DropCard(false, _) => "/profile/cards",
            Edit::Password => "/profile/security/login-password",
            Edit::TxPassword => "/profile/security/transaction-password",
            Edit::DepositLimit => "/profile/responsible",
            Edit::Feedback => "/profile/feedback",
            Edit::Avatar => "",
            Edit::PinCreate | Edit::PinChange | Edit::PinReset => "/profile/security/security",
        }
    }
    /// কারণ জানা না গেলে যে বার্তা
    fn trouble(self) -> &'static str {
        match self {
            Edit::Name => "profile_msg_05",
            Edit::Personal => "profile_msg_07",
            Edit::AddCard(_) => "profile_msg_09",
            Edit::DropCard(..) => "profile_msg_11",
            Edit::Password => "profile_msg_15",
            Edit::TxPassword => "profile_msg_20",
            Edit::DepositLimit => "profile_msg_28",
            Edit::Feedback => "profile_msg_34",
            Edit::Avatar => "profile_avatar_update_failed",
            Edit::PinCreate => "pin_create_failed",
            Edit::PinChange => "pin_change_failed",
            Edit::PinReset => "pin_reset_failed",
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

/// `[\p{L}\p{M}\p{N}]`
fn letter(c: char) -> bool {
    c.is_ascii_alphanumeric() || (!c.is_ascii() && (c.is_alphabetic() || is_combining_mark(c) || c.is_numeric()))
}
fn bank_name(s: &str) -> bool {
    (2..=60).contains(&s.chars().count()) && s.chars().enumerate().all(|(i, c)| (i > 0 && " .,&()/-".contains(c)) || letter(c))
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

/// কাজের ফল: পরের পাতা, বার্তা, সেশনের user-এ যা বদলায়, after.rs-এর কাজ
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
    no: &'a No,
}
impl Editor<'_> {
    fn no<T>(&self, message: String, to: &str) -> Option<T> {
        self.no.set((message, to.into())).ok();
        None
    }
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
        let (free, own_pin) = if e.held() || e == Edit::Personal { (held(self.tx, self.user, self.say).await?, pin_open(self.tx, self.user).await?) } else { (None, true) };
        let sorry = |key: &str| self.no(self.say.get(key), e.home());
        if let (true, Some(m)) = (e.held(), &free) {
            return self.no(m.clone(), e.home());
        }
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
                let full = String::from_utf16_lossy(&full.encode_utf16().take(100).collect::<Vec<_>>());
                let given = js::trim(self.field("phone"));
                let number = if given.is_empty() { String::new() } else { phone(given).unwrap_or_default() };
                (number.is_empty() || (number.len() == 11 && number.starts_with("01") && matches!(number.as_bytes()[2], b'3'..=b'9'))).then_some(())?;
                let now: Option<String> = self.tx.query_one("SELECT phone::text FROM users WHERE id = $1", &[&self.user]).await.noted()?.try_get(0).noted()?;
                if number != now.unwrap_or_default() {
                    // ফোন বদলাতে পাসওয়ার্ড লাগে
                    if let Some(m) = &free {
                        return self.no(m.clone(), e.home());
                    }
                    r.matched.as_ref()?;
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
                let back = if security { "/profile/security/bank" } else if self.field("from") == "withdraw" { "/profile/cards?from=withdraw" } else { "/profile/cards" };
                let sorry = |key: &str| self.no(self.say.get(key), back);
                if !matches!(kind, "ewallet" | "crypto") {
                    return sorry("profile_msg_wallet_kind_invalid");
                }
                if is_crypto(self.field("bank_name")) != (kind == "crypto") {
                    return sorry("profile_msg_wallet_name_mismatch");
                }
                if !bank_name(name) || !bank_number(account) {
                    return sorry("profile_msg_card_invalid");
                }
                self.tx.query_opt("SELECT id FROM users WHERE id = $1 FOR UPDATE", &[&self.user]).await.noted()?;
                let row = self.tx.query_one("SELECT COUNT(*), COALESCE(BOOL_OR(bank_name = $2 AND account_number = $3), false) FROM bank_cards WHERE user_id = $1", &[&self.user, &name, &account]).await.noted()?;
                if row.try_get::<_, bool>(1).noted()? {
                    return sorry("profile_msg_card_duplicate");
                }
                if row.try_get::<_, i64>(0).noted()? >= MAX_CARDS {
                    return self.no(self.say.with("profile_msg_card_limit", MAX_CARDS), back);
                }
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
                let n = self.run("UPDATE users SET password = $1, password_changed_at = NOW(), reset_token = NULL, reset_token_expiry = NULL, must_reset_password = false, password_unusable = false WHERE id = $2 AND password = $3", &[r.hash.as_ref()?, &self.user, r.matched.as_ref()?]).await?;
                (n == 1).then_some(())?;
                Some(Made { tell: Some(json!({ "what": "password" })), ..self.made("/profile/security/login-password", "profile_msg_14") })
            }
            Edit::TxPassword => {
                if r.first && !own_pin {
                    return sorry("pin_needs_support");
                }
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
                let n = if raw.is_empty() || js::trim(raw) == "0" { None } else { match money::parse_number(&json!({ "raw": raw, "min": 1, "max": 1_000_000_000, "decimals": 0 })).as_f64() {
                    Some(n) => Some(n),
                    None => return sorry("profile_msg_27"),
                } };
                self.run("UPDATE users SET daily_deposit_limit = $1::text::numeric WHERE id = $2", &[&n.map(js::num_str), &self.user]).await?;
                let say = n.map_or_else(|| self.say.get("profile_msg_daily_limit_removed"), |n| self.say.with("profile_msg_daily_limit_set", js::num_str(n)));
                Some(Made { say, ..self.made("/profile/responsible", "") })
            }
            Edit::Feedback => {
                let m = js::trim(self.field("message"));
                let m = String::from_utf16_lossy(&m.encode_utf16().take(1000).collect::<Vec<_>>());
                (!m.is_empty()).then_some(())?;
                self.run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, 0, 'feedback', $2)", &[&self.user, &m]).await?;
                Some(self.made("/profile/feedback", "profile_msg_33"))
            }
            Edit::Avatar => {
                let a = self.field("avatar");
                if !AVATARS.iter().any(|n| a == format!("https://i.pravatar.cc/300?img={n}")) {
                    return sorry("profile_avatar_invalid");
                }
                self.run("UPDATE users SET avatar = $1 WHERE id = $2", &[&a, &self.user]).await?;
                Some(Made { user: json!({ "avatar": a }), ..self.made("", "") })
            }
            Edit::PinCreate | Edit::PinReset | Edit::PinChange => {
                if !own_pin && e != Edit::PinChange {
                    return sorry("pin_needs_support");
                }
                let (filter, created, tell, say) = match e {
                    Edit::PinCreate => ("withdraw_pin_hash IS NULL AND $3::text IS NULL", ", withdraw_pin_created_at = NOW()", "pin_created", "pin_created"),
                    Edit::PinReset => ("password = $3", "", "pin_reset", "pin_reset_done"),
                    _ => ("withdraw_pin_hash = $3 AND COALESCE(withdraw_pin_locked_until <= NOW(), true)", "", "pin_changed", "pin_changed"),
                };
                let sql = format!("UPDATE users SET withdraw_pin_hash = $1{created}, withdraw_pin_updated_at = NOW(), withdraw_pin_failed_attempts = 0, withdraw_pin_locked_until = NULL WHERE id = $2 AND {filter}");
                if self.run(&sql, &[r.hash.as_ref()?, &self.user, &r.matched]).await? != 1 {
                    return sorry(if e == Edit::PinChange { "pin_change_failed" } else { "pin_needs_support" });
                }
                Some(Made { tell: Some(json!({ "what": tell })), ..self.made("/profile/security/security", say) })
            }
        }
    }
}

impl Reads {
    pub async fn edit(&self, e: Edit, req: &Parts, body: &[u8], ip: std::net::IpAddr) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let origin = self.same_origin(h)?;
        let accept = text("accept")?;
        let f = crate::accounts::given(text("content-type")?, body, e.fields())?;
        // কার্ড মোছার পর যে পাতা থেকে এসেছে সেখানে (utils/redirectBack.js); নিজের সাদামাটা ঠিকানা না হলে None
        let from = match e {
            Edit::DropCard(false, _) => match text("referer")? {
                "" => "/profile/cards".to_string(),
                r => crate::turned::came_from(r, text("host")?, "/profile/cards"),
            },
            _ => String::new(),
        };
        let mut db = self.db.get().await?;
        let session = self.sessions.load(h, &db).await??;
        let user = session.user.as_ref()?;
        let given = f.get("_csrf").map(String::as_str).filter(|t| !t.is_empty()).unwrap_or(text("x-csrf-token")?);
        (self.sessions.csrf_ok(&session, given) && !self.switches(&db).await?.maintenance).then_some(())?;
        let at = allowed(user, &db, e == Edit::Password).await?;
        // এজেন্টের ইউজারের এসব বন্ধ
        (!at.agent).then_some(())?;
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
        let row = db.query_opt("SELECT password, transaction_password, withdraw_pin_hash, COALESCE(password_unusable, false), username, phone::text, email, full_name, LOWER(COALESCE(role, '')) = 'admin' OR COALESCE(role_key, '') <> '', EXTRACT(EPOCH FROM withdraw_pin_locked_until - NOW())::float8 FROM users WHERE id = $1", &[&user.id]).await.noted();
        drop(db); // পাসওয়ার্ড মেলানো ও hash ধীর
        let no = No::new();
        let ready = self.prepare(e, &f, row.flatten(), user.id, ip, &texts, &no).await;
        db = self.db.get().await?;
        let work = async {
            let ready = ready?;
            let tx = db.transaction().await.noted()?;
            let made = Editor { tx: &tx, user: user.id, f: &f, say: &texts, no: &no }.edit(e, &ready).await?;
            tx.commit().await.noted()?;
            Some(made)
        };
        let Some(made) = work.await else {
            // কারণ জানা না থাকলে ডাটাবেসের সমস্যা বা ভুল ঘর: কিছুই বদলায়নি
            let known = no.get().is_some();
            let (message, to) = no.into_inner().unwrap_or_else(|| (texts.get(e.trouble()), if e == Edit::DropCard(false, 0) { from.clone() } else { e.home().into() }));
            if e == Edit::Avatar {
                self.sessions.touch(&session, &db).await;
                let status = if known { hyper::StatusCode::BAD_REQUEST } else { hyper::StatusCode::INTERNAL_SERVER_ERROR };
                return self.reply(h, Reply { origin, status, ..Reply::json(json!({ "success": false, "error": message }).to_string().into()) }, None, Some(&session), quota);
            }
            self.sessions.remember(&session, Some(("error", &message)), None, &db).await;
            return self.reply(h, Reply { origin, ..Reply::found(to, accept) }, None, Some(&session), quota);
        };

        if let Some(mut tell) = made.tell {
            tell["kind"] = "edited".into();
            tell["user"] = user.id.into();
            tell["deep"] = (user.role == "admin").into();
            tell["username"] = user.raw["username"].clone();
            tell["sid"] = session.sid().into();
            tell["ip"] = ip.to_string().into();
            if e == Edit::Password {
                // অন্য সব ডিভাইস থেকে লগআউট উত্তরের আগেই; Node না পারলে এখানেই
                if crate::back::account(tell.clone()).await.is_none() {
                    db.execute("DELETE FROM user_sessions WHERE sess->'user'->>'id' = $1::text AND sid <> $2", &[&user.id.to_string(), &session.sid()]).await.noted();
                    db.execute("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL AND family_id NOT IN (SELECT family_id FROM refresh_tokens WHERE user_id = $1 AND sid = $2 AND revoked_at IS NULL)", &[&user.id, &session.sid()]).await.noted();
                    crate::back::told(tell);
                }
            } else {
                crate::back::told(tell);
            }
        }
        let json_answer = e == Edit::Avatar;
        self.sessions.amend(&session, &made.user, (!json_answer).then_some(("success", made.say.as_str())), &db).await;
        let reply = if json_answer {
            Reply::json(json!({ "success": true, "avatar": made.user["avatar"] }).to_string().into())
        } else {
            // অ্যাডমিন ডোমেইনে প্রোফাইলের বাকি পাতা নেই, তাই সেখান থেকে বদলালে সোজা প্যানেলে
            let desk = e == Edit::Password && crate::guard::admin_origin(&std::env::var("ADMIN_HOST").unwrap_or_default()).is_some_and(|o| h.get("host").and_then(|v| v.to_str().ok()).is_some_and(|v| o == format!("https://{v}")));
            Reply::found(if desk { "/admin".into() } else if made.to.is_empty() { from } else { made.to }, accept)
        };
        Some(self.reply(h, Reply { origin, ..reply }, None, Some(&session), quota).unwrap_or_else(broken))
    }

    #[allow(clippy::too_many_arguments)]
    async fn prepare(&self, e: Edit, f: &HashMap<String, String>, row: Option<tokio_postgres::Row>, user: i32, ip: std::net::IpAddr, say: &Texts, no: &No) -> Option<Ready> {
        let get = |keys: &[&str]| keys.iter().find_map(|k| f.get(*k).filter(|v| !v.is_empty())).cloned();
        let sorry = |message: String| -> Option<Ready> {
            no.set((message, e.home().into())).ok();
            None
        };
        let row = row?;
        let col = |i: usize| row.try_get::<_, Option<String>>(i).noted().flatten().filter(|v| !v.is_empty());
        let (login, spend, pin) = (col(0), col(1), col(2));
        let unusable: bool = row.try_get(3).noted()?;
        let mut out = Ready::default();
        if e.held() {
            let db = self.db.get().await?;
            if let Some(m) = held(&**db, user, say).await? {
                return sorry(m);
            }
        }
        // পুরনোটা: কোন hash-এর সাথে, কী দেওয়া হয়েছে; তারপর নতুনটা
        let (old, new) = match e {
            Edit::Personal => match (get(&["current_password", "currentPassword"]), login) {
                // মেলা না মেলা শুধু ফোন বদলালে জরুরি
                (Some(p), Some(l)) => {
                    out.matched = self.accounts.matches(&p, Some(l.clone())).await?.then_some(l);
                    return Some(out);
                }
                _ => return Some(out),
            },
            Edit::Password => {
                let new = get(&["new_password", "newPassword"]).unwrap_or_default();
                if f.get("confirmPassword").is_some_and(|c| !c.is_empty() && *c != new) {
                    return sorry(say.get("profile_msg_12"));
                }
                let staff = row.try_get::<_, bool>(8).noted()?;
                let own: Vec<Option<String>> = (4..8).map(col).collect();
                let policy = password::validate(&json!({ "password": new, "own": own, "minLength": if staff { 14 } else { 8 }, "minLengthReason": if staff { "profile_password_min_length_admin" } else { "auth_password_min_length" } }));
                if policy["valid"] != true {
                    return sorry(say.get(policy["reason"].as_str().unwrap_or("auth_password_min_length")));
                }
                // PIN ৬ অঙ্কের, পাসওয়ার্ড অন্তত ৮ অক্ষরের: দুটো এক হওয়ার উপায় নেই
                (Some((login?, get(&["current_password", "currentPassword"]).unwrap_or_default())), Some(new))
            }
            Edit::TxPassword => {
                let new = get(&["newPassword"]).unwrap_or_default();
                if new.is_empty() || f.get("confirmPassword") != Some(&new) || js::len16(&new) < 8 {
                    return sorry(say.get("profile_msg_16"));
                }
                out.first = spend.is_none();
                let old = match spend {
                    Some(h) => (h, get(&["currentPassword"]).unwrap_or_default()),
                    None => {
                        let db = self.db.get().await?;
                        if !pin_open(&**db, user).await? {
                            return sorry(say.get("pin_needs_support"));
                        }
                        (login?, get(&["loginPassword", "current_password"]).unwrap_or_default())
                    }
                };
                (Some(old), Some(new))
            }
            Edit::PinCreate | Edit::PinChange | Edit::PinReset => {
                if e == Edit::PinCreate && pin.is_some() {
                    return sorry(say.get("pin_already_set"));
                }
                if e == Edit::PinChange {
                    if pin.is_none() {
                        return sorry(say.get("pin_not_created_yet"));
                    }
                    if let Some(left) = row.try_get::<_, Option<f64>>(9).noted()?.filter(|s| *s > 0.0) {
                        return sorry(say.with("pin_locked_minutes", (left / 60.0).ceil() as i64));
                    }
                }
                let (a, b) = if e == Edit::PinCreate { ("pin", "confirmPin") } else { ("newPin", "confirmNewPin") };
                let new = get(&[a]).unwrap_or_default();
                if new.is_empty() || f.get(b) != Some(&new) {
                    return sorry(say.get(if e == Edit::PinCreate { "pin_mismatch" } else { "pin_new_mismatch" }));
                }
                if !strong_pin(&new) {
                    return sorry(say.get(if e == Edit::PinCreate { "pin_too_weak_detail" } else { "pin_too_weak" }));
                }
                if let (Some(l), false) = (&login, unusable) {
                    if self.accounts.matches(&new, Some(l.clone())).await? {
                        return sorry(say.get("pin_same_as_password"));
                    }
                }
                let old = match e {
                    Edit::PinCreate => None,
                    Edit::PinChange => {
                        // ভুল PIN গোনা হয়, পাঁচবারে বন্ধ
                        match self.pin(user, f.get("currentPin").map_or("", String::as_str), ip, say).await? {
                            Pin::Good(h) => out.matched = Some(h),
                            Pin::Bad(_, locked) => return sorry(say.get(if locked { "pin_locked_15m" } else { "pin_current_wrong" })),
                        }
                        None
                    }
                    _ => Some((login?, get(&["accountPassword"]).unwrap_or_default())),
                };
                (old, Some(new))
            }
            _ => return Some(out),
        };
        if let Some((hash, plain)) = old {
            if plain.is_empty() || !self.accounts.matches(&plain, Some(hash.clone())).await? {
                return sorry(say.get(match e {
                    Edit::Password => "profile_msg_13",
                    Edit::TxPassword => "profile_msg_17",
                    _ => "profile_account_password_wrong",
                }));
            }
            out.matched = Some(hash);
        }
        if let Some(n) = new {
            out.hash = Some(self.accounts.hash(&n).await?);
        }
        Some(out)
    }
}
/// নিজে PIN বসাতে পারবে কি না: সরাসরি পাসওয়ার্ড রিসেটের পর অ্যাডমিনের PIN-রিসেট লাগে (services/withdrawPin.js pinNeedsAdminReset)
async fn pin_open(db: &impl tokio_postgres::GenericClient, user: i32) -> Option<bool> {
    let r = db.query_opt("SELECT NOT (password_direct_reset_at IS NOT NULL AND (withdraw_pin_admin_reset_at IS NULL OR withdraw_pin_admin_reset_at <= password_direct_reset_at)) FROM users WHERE id = $1", &[&user]).await.noted()?;
    r.map_or(Some(false), |r| r.try_get(0).noted())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules() {
        assert!(strong_pin("192837") && !strong_pin("111111") && !strong_pin("123456") && !strong_pin("654321") && !strong_pin("12345") && !strong_pin("12345a"));
        assert!(is_crypto("USDT (TRC20)") && is_crypto("My BTC") && !is_crypto("Ethical Bank") && !is_crypto("bKash") && is_crypto("eth"));
        assert_eq!((bank_name("বিকাশ পার্সোনাল"), bank_name("bKash"), bank_name("a"), bank_name("<b>"), bank_name("Банк")), (true, true, false, false, true));
        assert!(bank_number("01711-111111") && !bank_number("-0171") && !bank_number("017"));
        assert_eq!((Edit::find("/profile/cards/delete/7"), Edit::find("/profile/delete-bank-card/7x"), Edit::find("/profile/update")), (Some(Edit::DropCard(false, 7)), None, Some(Edit::Name)));
    }
}
