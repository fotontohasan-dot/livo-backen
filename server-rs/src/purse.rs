//! গেমের আলাদা ওয়ালেটে টাকা পাঠানো ও ফেরত আনা (services/liveCasinoWallet.js, services/dbGaming/wallet.js, services/walletMoveLock.js,
//! services/gameBalanceReturn.js)। সোনালি নিয়ম:
//!
//! ১. জমা: মূল ওয়ালেট থেকে কাটা, খাতা আর 'pending' সারি এক ট্রানজ্যাকশনে, প্রোভাইডারকে বলার আগেই।
//! ২. ফেরত: প্রোভাইডার নিশ্চিত করার পরেই মূল ওয়ালেটে যোগ।
//! ৩. উত্তর অনিশ্চিত হলে ফেরত বা যোগ কোনোটাই নয়: সারি 'unknown', পরে প্রোভাইডারকে জিজ্ঞেস করে মেটানো।
//! ৪. অবস্থা বদলায় শুধু অমীমাংসিত সারিতে, ইউজারের সারি আগে লক করে; তাই পাশাপাশি দুই জায়গা থেকে দুবার মেটে না।
use livo_core::{js, money};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::accounts::random_hex;
use crate::admin::stamps;
use crate::db::{Db, Noted};
use crate::dbg::{self, balance_of, cut, deep, link_of, Done, Oops, Refusal};
use crate::dock::{self, Seat};
use crate::news;
use crate::pg::first;
use crate::session::now_ms;
use crate::settings::{seal, unseal, Settings};

const OPEN: &str = "('pending','unknown','manual_review')";
const PASSWORD: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnpqrstuvwxyz23456789";

pub enum House {
    Live(Box<dock::Config>),
    Dbg(Box<dbg::Config>),
}
#[derive(Clone)]
pub struct Purse {
    pub db: Arc<Db>,
    /// স্ট্যাটাস লেখার সংযোগ
    pub jobs: Arc<Db>,
    pub house: Arc<House>,
}
pub struct Account {
    pub id: i32,
    pub login: String,
    pub created: bool,
    suspended: bool,
    sealed: Option<String>,
    odd: String,
    pub last: Option<f64>,
}
/// টাকা নড়ার ফল
#[derive(Default)]
pub struct Moved {
    pub row: Value,
    pub twice: bool,
    /// ফেরতের সময় গেমে কিছু ছিল না
    pub nothing: bool,
    /// ব্যালেন্স এর মধ্যে বদলেছে
    pub changed: bool,
    pub balance: Option<f64>,
}

fn user_error<T>(status: u16, code: &'static str, text: impl Into<String>) -> Done<T> {
    Err(Oops::User(status, code, text.into()))
}
fn env(k: &str, usual: f64) -> f64 {
    std::env::var(k).ok().filter(|v| !v.trim().is_empty()).map(|v| js::number(&v)).filter(|n| n.is_finite() && *n >= 0.0).unwrap_or(usual)
}
pub fn num(v: &Value) -> f64 {
    js::number(&js::string(v))
}
fn age_ms(t: &Value) -> f64 {
    now_ms() - t["created_at"]["$d"].as_f64().unwrap_or_else(now_ms)
}
fn text<'a>(t: &'a Value, k: &str) -> &'a str {
    t[k].as_str().unwrap_or("")
}
pub fn is_open(t: &Value) -> bool {
    matches!(text(t, "status"), "pending" | "unknown" | "manual_review")
}

impl House {
    pub fn read(s: &Settings, id: &str, site: &str) -> Option<House> {
        if id == "db-live" { Some(House::Live(Box::new(dock::Config::read(s, site)))) } else { dbg::Config::read(s, id, site).map(|c| House::Dbg(Box::new(c))) }
    }
    pub fn id(&self) -> &'static str {
        match self {
            House::Live(_) => "db-live",
            House::Dbg(c) => c.def.id,
        }
    }
    pub fn ready(&self) -> bool {
        match self {
            House::Live(c) => c.ready(),
            House::Dbg(c) => c.ready(),
        }
    }
    /// টাকা গেমের ওয়ালেটে যায় কি না
    pub fn moves(&self) -> bool {
        match self {
            House::Live(c) => !c.single,
            House::Dbg(c) => !c.single && !c.slots(),
        }
    }
    /// গেমে ঢুকলেই মূল ওয়ালেটের পুরোটা যায় কি না
    pub fn moves_on_launch(&self) -> bool {
        self.moves()
            && match self {
                House::Live(c) => c.auto,
                House::Dbg(c) => c.auto,
            }
    }
    fn transfers(&self) -> &'static str {
        if matches!(self, House::Live(_)) { "live_wallet_transfers" } else { "dbg_transfers" }
    }
    fn accounts(&self) -> &'static str {
        if matches!(self, House::Live(_)) { "live_casino_accounts" } else { "dbg_accounts" }
    }
    fn bets(&self) -> &'static str {
        if matches!(self, House::Live(_)) { "live_bet_records" } else { "dbg_bet_records" }
    }
    /// টেবিলটা কয়েকজনের হলে নিজেরটা
    fn own(&self) -> String {
        match self {
            House::Live(_) => String::new(),
            House::Dbg(c) => format!(" AND provider = '{}'", c.def.id),
        }
    }
    pub fn to_provider(&self, taka: f64) -> f64 {
        match self {
            House::Live(c) => c.to_provider(taka),
            House::Dbg(c) => money::money_round2(if c.rate == 1.0 { taka } else { taka * c.rate }),
        }
    }
    pub fn from_provider(&self, n: f64) -> f64 {
        match self {
            House::Live(c) => c.from_provider(n),
            House::Dbg(c) => money::money_floor2(if c.rate == 1.0 { n } else { n / c.rate }),
        }
    }
    fn busy<T>(&self) -> Done<T> {
        user_error(409, "TRANSFER_IN_PROGRESS", if matches!(self, House::Live(_)) { "Another live casino transfer is in progress. Please wait a moment." } else { "Another transfer is in progress. Please wait a moment." })
    }
    /// সংখ্যা, বা সর্বোচ্চ দুই দশমিকের লেখা
    pub fn amount(&self, v: &Value, deposit: bool) -> Done<f64> {
        let plain = |s: &str| {
            let s = js::trim(s);
            let (a, b) = s.split_once('.').map_or((s, None), |(a, b)| (a, Some(b)));
            let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
            digits(a) && b.is_none_or(|b| digits(b) && b.len() <= 2)
        };
        let good = v.is_number() || v.as_str().is_some_and(plain);
        let n = money::money_round2(num(v));
        if !good || !n.is_finite() {
            return user_error(400, "INVALID_AMOUNT", "Invalid amount.");
        }
        if n <= 0.0 {
            return user_error(400, "INVALID_AMOUNT", "Amount must be greater than 0.");
        }
        let (least, most) = match self {
            House::Live(_) => (env("LIVE_MIN_TRANSFER", 1.0), env("LIVE_MAX_TRANSFER", 0.0)),
            House::Dbg(c) => (c.least, c.most),
        };
        if n < least {
            return user_error(400, "AMOUNT_TOO_SMALL", format!("Minimum transfer is {}.", js::num_str(least)));
        }
        if most > 0.0 && n > most {
            return user_error(400, "AMOUNT_TOO_LARGE", format!("Maximum transfer is {}.", js::num_str(most)));
        }
        if let House::Live(c) = self {
            if deposit && c.to_provider(n) < c.least() {
                let least = Some((c.from_provider(c.least()) * 100.0).ceil() / 100.0).filter(|n| *n != 0.0).unwrap_or_else(|| c.least());
                return user_error(400, "AMOUNT_TOO_SMALL", format!("Minimum live casino transfer is {}.", js::num_str(least)));
            }
        }
        Ok(n)
    }
    /// ইউজারকে দেখানোর মতো ঘর
    pub fn shown(&self, t: &Value) -> Value {
        if t.is_null() {
            return Value::Null;
        }
        let mut v = json!({ "transferNo": t["transfer_no"], "direction": t["direction"], "amount": js::num(num(&t["amount"])), "status": t["status"], "createdAt": t["created_at"], "resolvedAt": t["resolved_at"] });
        match self {
            House::Dbg(_) => {
                let mut all = json!({ "provider": t["provider"] });
                if let (Some(a), Some(b)) = (all.as_object_mut(), v.as_object()) {
                    a.extend(b.clone());
                }
                v = all;
            }
            House::Live(_) => {
                if t["status"] != "success" && !text(t, "provider_code").is_empty() {
                    v["providerCode"] = t["provider_code"].clone();
                    let note = dock::describe(text(t, "provider_code")).0.shown;
                    if !note.is_empty() {
                        v["note"] = note.into();
                    }
                }
            }
        }
        stamps(&mut v);
        v
    }
    /// চাবি, IP বা মার্চেন্টের সমস্যা মালিককে জানানো
    pub fn alarm(&self, e: &Oops) {
        if let (House::Live(_), Oops::Api(r)) = (self, e) {
            let (c, text) = dock::describe(&r.code);
            if c.action == "admin_alert" {
                news::owner("Live Casino", &format!("code_{}", r.code), &format!("{} {text} ({})", r.code, r.op));
            }
        }
    }
}

impl Purse {
    async fn conn(&self) -> Done<deadpool_postgres::Object> {
        self.db.get().await.ok_or(Oops::Db)
    }
    async fn one(&self, sql: &str, args: &crate::pg::Args<'_>) -> Done<Value> {
        first(&**self.conn().await?, sql, args).await.ok_or(Oops::Db)
    }

    // ---------- অ্যাকাউন্ট ----------
    pub async fn account(&self, user: i32) -> Done<Option<Account>> {
        let odd = if matches!(*self.house, House::Live(_)) { "odd_type" } else { "''" };
        let r = self.one(&format!("SELECT id, login_name, provider_created, status, login_password_enc, {odd} AS odd, last_known_balance FROM {} WHERE user_id = $1{}", self.house.accounts(), self.house.own()), &[&user]).await?;
        Ok(r.is_object().then(|| Account {
            id: r["id"].as_i64().unwrap_or(0) as i32,
            login: text(&r, "login_name").into(),
            created: r["provider_created"] == true,
            suspended: r["status"] == "suspended",
            sealed: r["login_password_enc"].as_str().map(String::from),
            odd: text(&r, "odd").into(),
            last: r["last_known_balance"].as_str().map(js::number),
        }))
    }
    /// প্রোভাইডারের কাছে অ্যাকাউন্ট আছে সেটা নিশ্চিত করা
    pub async fn ensure(&self, user: i32) -> Done<(Account, String)> {
        let h = &*self.house;
        let fresh = |n: usize| dbg::letters(PASSWORD, n).ok_or(Oops::Db);
        let keep = |p: &str| seal(p).unwrap_or_else(|| p.into());
        let mut a = self.account(user).await?;
        if a.is_none() {
            // পাসওয়ার্ড আগে লেখা, যাতে পাশাপাশি দুই প্রথম অনুরোধ একটাই নেয়
            match h {
                House::Live(c) => {
                    self.one("INSERT INTO live_casino_accounts (user_id, login_name, login_password_enc, odd_type) VALUES ($1, $2, $3, $4) ON CONFLICT (user_id) DO NOTHING RETURNING id", &[&user, &c.login_name(user), &keep(&fresh(16)?), &c.odd]).await?
                }
                House::Dbg(c) => {
                    self.one("INSERT INTO dbg_accounts (provider, user_id, login_name, login_password_enc) VALUES ($1, $2, $3, $4) ON CONFLICT (provider, user_id) DO NOTHING RETURNING id", &[&c.def.id, &user, &c.login_name(user), &keep(&fresh(14)?)])
                        .await?
                }
            };
            a = self.account(user).await?;
        }
        let mut a = a.ok_or(Oops::Db)?;
        if let House::Live(c) = h {
            // মার্চেন্ট বদলালে নামের শুরুও বদলায়; টাকা থাকতে পারে এমন অ্যাকাউন্ট ছোঁয়া হয় না
            if !c.prefix.is_empty() && !a.login.starts_with(&c.prefix) && (!a.created || c.single) {
                let r = self.one("UPDATE live_casino_accounts SET login_name = $2, provider_created = false, updated_at = NOW() WHERE id = $1 RETURNING login_name", &[&a.id, &c.login_name(user)]).await?;
                if r.is_object() {
                    (a.login, a.created) = (text(&r, "login_name").into(), false);
                }
            }
        }
        if a.suspended {
            return match h {
                House::Live(_) => Err(dock::refuse("local", "20008", None, Value::Null)),
                House::Dbg(_) => user_error(403, "ACCOUNT_SUSPENDED", "This game account is suspended."),
            };
        }
        let mut password = a.sealed.as_deref().and_then(unseal).filter(|p| !p.is_empty());
        if a.created {
            if let (House::Live(_), None) = (h, &password) {
                // এনক্রিপশনের চাবি বদলেছে: পুরনো পাসওয়ার্ড পড়া যায় না
                password = Some(self.new_password(&a).await?);
            }
            return Ok((a, password.unwrap_or_default()));
        }
        let password = match password {
            Some(p) => p,
            None => fresh(if matches!(h, House::Live(_)) { 16 } else { 14 })?,
        };
        match h {
            House::Live(c) => {
                if let Err(e) = c.create(&self.jobs, &a.login, &password, &a.odd).await {
                    if e.code() != "20000" {
                        h.alarm(&e);
                        return Err(e);
                    }
                    // আগের আধা-শেষ চেষ্টায় হয়ে আছে: পাসওয়ার্ড আমাদেরটা বসানো
                    c.password(&self.jobs, &a.login, &password).await?;
                }
            }
            // DB Slots-এ গেম খুললেই অ্যাকাউন্ট হয়
            House::Dbg(c) if c.slots() => {}
            House::Dbg(c) => {
                let pw = if c.send_password { password.as_str().into() } else { Value::Null };
                if let Err(e) = c.call(&self.jobs, "register", &[("account", a.login.as_str().into()), ("password", pw), ("currency", c.currency_code.as_str().into())]).await {
                    if !matches!(&e, Oops::Api(r) if c.exists.contains(&r.code)) {
                        return Err(e);
                    }
                }
            }
        }
        self.one(&format!("UPDATE {} SET provider_created = true, login_password_enc = $2, updated_at = NOW() WHERE id = $1 RETURNING id", h.accounts()), &[&a.id, &keep(&password)]).await?;
        a.created = true;
        Ok((a, password))
    }
    async fn new_password(&self, a: &Account) -> Done<String> {
        let House::Live(c) = &*self.house else { return Err(Oops::Db) };
        let p = dbg::letters(PASSWORD, 16).ok_or(Oops::Db)?;
        c.password(&self.jobs, &a.login, &p).await?;
        self.one("UPDATE live_casino_accounts SET login_password_enc = $2, updated_at = NOW() WHERE id = $1 RETURNING id", &[&a.id, &seal(&p).unwrap_or_else(|| p.clone())]).await?;
        Ok(p)
    }

    // ---------- লক: একজনের একসময়ে একটাই টাকা সরানো ----------
    /// None = অন্য একটা চলছে। পেছনের যাচাই চললে ৩ সেকেন্ড পর্যন্ত অপেক্ষা
    async fn hold(&self, user: i32, background: bool) -> Done<Option<String>> {
        let token = format!("{}{}", if background { "bg:" } else { "" }, random_hex(16).ok_or(Oops::Db)?);
        let until = Instant::now() + Duration::from_secs(if background { 0 } else { 3 });
        loop {
            let got = self
                .one(
                    "INSERT INTO wallet_move_locks (user_id, token, expires_at) VALUES ($1, $2, NOW() + INTERVAL '180 seconds')
                     ON CONFLICT (user_id) DO UPDATE SET token = EXCLUDED.token, expires_at = EXCLUDED.expires_at WHERE wallet_move_locks.expires_at <= NOW() RETURNING token",
                    &[&user, &token],
                )
                .await?;
            if got.is_object() {
                return Ok(Some(token));
            }
            let held = self.one("SELECT token FROM wallet_move_locks WHERE user_id = $1", &[&user]).await?;
            if Instant::now() >= until || (held.is_object() && !text(&held, "token").starts_with("bg:")) {
                return Ok(None);
            }
            tokio::time::sleep(Duration::from_millis(120)).await;
        }
    }
    async fn release(&self, user: i32, token: &str) {
        // না খুললেও ৩ মিনিটে নিজে খোলে
        for _ in 0..3 {
            if self.one("DELETE FROM wallet_move_locks WHERE user_id = $1 AND token = $2 RETURNING token", &[&user, &token]).await.is_ok() {
                return;
            }
        }
        eprintln!("[purse] লক খোলা যায়নি: user {user}");
    }

    // ---------- সারি মেটানো ----------
    pub async fn by_id(&self, id: i64) -> Done<Value> {
        self.one(&format!("SELECT * FROM {} WHERE id = $1", self.house.transfers()), &[&id]).await
    }
    async fn by_key(&self, user: i32, key: Option<&str>) -> Done<Option<Moved>> {
        let Some(key) = key else { return Ok(None) };
        let row = self.one(&format!("SELECT * FROM {} WHERE user_id = $1 AND idempotency_key = $2{}", self.house.transfers(), self.house.own()), &[&user, &key]).await?;
        Ok(row.is_object().then(|| Moved { row, twice: true, ..Moved::default() }))
    }
    /// good: প্রোভাইডার করেছে; নইলে করেনি (জমা হলে টাকা ফেরত)। আগেই মিটে গেলে এখনকার সারি
    pub async fn settle(&self, id: i64, good: bool, by: &str, code: Option<&str>, said: Option<&str>, response: &Value) -> Done<Value> {
        let table = self.house.transfers();
        let live = matches!(*self.house, House::Live(_));
        let mut conn = self.conn().await?;
        let work = async {
            let tx = conn.transaction().await.noted()?;
            let Some(owner) = tx.query_opt(&format!("SELECT user_id FROM {table} WHERE id = $1"), &[&id]).await.noted()? else { return Some(None) };
            let user: i32 = owner.try_get(0).noted()?;
            // লকের ক্রম: আগে ইউজার, পরে ট্রান্সফার
            tx.query_opt("SELECT id FROM users WHERE id = $1 FOR UPDATE", &[&user]).await.noted()?;
            let t = first(&*tx, &format!("SELECT * FROM {table} WHERE id = $1 AND status IN {OPEN} FOR UPDATE"), &[&id]).await?;
            if t.is_null() {
                return Some(None);
            }
            let (no, amount) = (text(&t, "transfer_no"), text(&t, "amount"));
            let credit = if good { t["direction"] == "out" && t["local_credited"] == false } else { t["direction"] == "in" && t["local_debited"] == true && t["local_credited"] == false };
            if credit {
                let (kind, line) = match (live, good) {
                    (true, true) => ("live_casino_transfer_out", format!("Live casino → main wallet ({no})")),
                    (true, false) => ("live_casino_refund", format!("Live casino deposit not executed — refunded ({no})")),
                    (false, true) => ("dbg_transfer_out", format!("{} → main wallet ({no})", text(&t, "provider"))),
                    (false, false) => ("dbg_refund", format!("{} deposit not executed — refunded ({no})", text(&t, "provider"))),
                };
                let n = tx.execute("UPDATE users SET coins = coins + $1::text::numeric WHERE id = $2", &[&amount, &user]).await.noted()?;
                (n == 1).then_some(())?;
                tx.execute("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::text::numeric, $3, $4)", &[&user, &amount, &kind, &line]).await.noted()?;
            }
            let status = if good { "success" } else if credit { "refunded" } else { "failed" };
            let payload = Some(response).filter(|r| !r.is_null());
            let (code, by) = (code.map(|c| cut(c, if live { 20 } else { 30 })), cut(by, 30));
            let row = first(
                &*tx,
                &format!(
                    "UPDATE {table} SET status = $2::varchar, local_credited = local_credited OR ($2::varchar = 'refunded') OR ($2::varchar = 'success' AND direction = 'out'), provider_code = COALESCE($4, provider_code), provider_message = COALESCE($5, provider_message),
                            resolved_at = NOW(), resolved_by = $3, response_payload = COALESCE($6, response_payload), updated_at = NOW() WHERE id = $1 RETURNING *"
                ),
                &[&id, &status, &by, &code, &said, &payload],
            )
            .await?;
            tx.commit().await.noted()?;
            Some(Some(row))
        };
        let done = work.await;
        drop(conn);
        match done {
            Some(Some(row)) => Ok(row),
            // আগেই মিটেছে, বা লেখা যায়নি: পরের যাচাই মেটাবে
            _ => self.by_id(id).await,
        }
    }
    async fn unsure(&self, id: i64, e: &Oops) -> Done<()> {
        let wait = match &*self.house {
            House::Live(_) => env("LIVE_TRANSFER_QUERY_DELAY_MS", 30_000.0),
            House::Dbg(c) => c.query_after_ms,
        };
        let seconds = (wait / 1000.0).ceil() + if wait > 0.0 { 5.0 } else { 0.0 };
        let (code, said) = match e {
            Oops::Api(r) => (Some(cut(&r.code, if matches!(*self.house, House::Live(_)) { 20 } else { 30 })), cut(r.said.as_deref().unwrap_or(&r.full), 500)),
            e => (None, cut(&e.line(), 500)),
        };
        self.one(
            &format!("UPDATE {} SET status = 'unknown', provider_code = $2, provider_message = $3, next_check_at = GREATEST(NOW(), created_at + make_interval(secs => $4)), updated_at = NOW() WHERE id = $1 AND status IN ('pending','unknown') RETURNING id", self.house.transfers()),
            &[&id, &code, &said, &seconds],
        )
        .await
        .map(|_| ())
    }
    /// টাকার কল ব্যর্থ বা অনিশ্চিত
    async fn failed(&self, id: i64, incoming: bool, e: Oops) -> Done<Value> {
        let h = &*self.house;
        h.alarm(&e);
        let Oops::Api(r) = &e else {
            self.unsure(id, &e).await?;
            return self.by_id(id).await;
        };
        let sure = match h {
            // রক্ষণাবেক্ষণে জমা আর জিজ্ঞাসা দুটোই বন্ধ, তাই অপেক্ষায় টাকা আটকে থাকত
            House::Live(_) => dock::never_sent(r) || (r.code == "97779" && incoming),
            House::Dbg(_) => !r.uncertain,
        };
        if !sure {
            self.unsure(id, &e).await?;
            if matches!(h, House::Live(_)) && env("LIVE_TRANSFER_QUERY_DELAY_MS", 30_000.0) <= 0.0 {
                Box::pin(self.resolve(id, "transfer_query")).await.ok();
            }
        } else {
            self.settle(id, false, "api", Some(&r.code), r.said.as_deref(), if matches!(h, House::Live(_)) { &r.response } else { &Value::Null }).await?;
        }
        let t = self.by_id(id).await?;
        if matches!(h, House::Live(_)) && matches!(text(&t, "status"), "failed" | "refunded") {
            return Err(Oops::Api(Refusal { moved: h.shown(&t), ..r.clone() }));
        }
        Ok(t)
    }

    /// 'success', 'failed' বা 'unknown'
    fn verdict(&self, asked: &Done<(Value, Value)>, t: &Value) -> &'static str {
        let list = |k: &str, usual: &str| dbg::csv(&std::env::var(k).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| usual.into()));
        let live = matches!(*self.house, House::Live(_));
        let (missing, grace, paid, unpaid) = match &*self.house {
            House::Live(_) => (list("LIVE_TRANSFER_NOTFOUND_CODES", "30007"), env("LIVE_TRANSFER_NOTFOUND_GRACE_MS", 120_000.0), list("LIVE_TRANSFER_STATUS_SUCCESS", "0"), list("LIVE_TRANSFER_STATUS_FAILED", "1")),
            House::Dbg(c) => (c.not_found.clone(), c.grace_ms, c.paid.iter().map(|s| s.to_lowercase()).collect(), c.unpaid.iter().map(|s| s.to_lowercase()).collect()),
        };
        let data = match asked {
            Err(e) => return if missing.iter().any(|c| c == e.code()) && age_ms(t) >= grace { "failed" } else { "unknown" },
            Ok((d, _)) => d,
        };
        let mut rec = data.as_array().and_then(|a| a.first()).unwrap_or(data);
        if live && data.is_object() && js::truthy(&data["record"]) {
            rec = &data["record"];
        }
        if !rec.is_object() {
            return "unknown";
        }
        let (no, status) = if live {
            let no = ["tradeNo", "transferNo"].iter().map(|k| &rec[*k]).find(|v| js::truthy(v)).cloned().unwrap_or_default();
            (no, ["status", "transferStatus", "state", "result", "orderStatus"].iter().map(|k| &rec[*k]).find(|v| !v.is_null()).cloned().unwrap_or_default())
        } else {
            (deep(rec, &["transferNo", "transferId", "orderNo", "orderId", "tradeNo", "billNo"]), deep(rec, &["status", "transferStatus", "orderStatus", "state", "result"]))
        };
        // অন্য অর্ডারের উত্তর দিয়ে এটা মেটানো যাবে না
        if !no.is_null() && js::string(&no) != text(t, "transfer_no") {
            return "unknown";
        }
        if status.is_null() {
            let said = std::env::var("LIVE_TRANSFER_NO_STATUS_MEANS").unwrap_or_default();
            return if live && (!no.is_null() || !rec["amount"].is_null()) && said.eq_ignore_ascii_case("success") { "success" } else { "unknown" };
        }
        let v = if live { js::string(&status) } else { js::string(&status).to_lowercase() };
        if paid.contains(&v) {
            "success"
        } else if unpaid.contains(&v) {
            "failed"
        } else {
            "unknown"
        }
    }
    /// অনিশ্চিত একটা ট্রান্সফার প্রোভাইডারকে জিজ্ঞেস করে মেটানো; যতবার খুশি চালানো যায়
    pub async fn resolve(&self, id: i64, by: &str) -> Done<Value> {
        let h = &*self.house;
        let t = self.by_id(id).await?;
        if t.is_null() || !is_open(&t) {
            return Ok(t);
        }
        let (age, table) = (age_ms(&t), h.transfers());
        let (wait, checks) = match h {
            House::Live(_) => (env("LIVE_TRANSFER_QUERY_DELAY_MS", 30_000.0), env("LIVE_TRANSFER_MAX_CHECKS", 30.0)),
            House::Dbg(c) => (c.query_after_ms, c.checks),
        };
        let asked = match h {
            House::Live(_) if age < wait => {
                // ৩০ সেকেন্ডের আগে জিজ্ঞেস করা মানা
                let r = self.one(&format!("UPDATE {table} SET next_check_at = created_at + make_interval(secs => $2), updated_at = NOW() WHERE id = $1 AND status IN ('pending','unknown') RETURNING *"), &[&id, &((wait / 1000.0).ceil() + 5.0)]).await?;
                return Ok(if r.is_null() { t } else { r });
            }
            House::Dbg(c) if age < wait || c.path("transferQuery").is_empty() => return Ok(t),
            House::Live(c) => c.query(&self.jobs, text(&t, "login_name"), text(&t, "transfer_no")).await,
            House::Dbg(c) => c.call(&self.jobs, "transferQuery", &[("account", t["login_name"].clone()), ("orderNo", t["transfer_no"].clone())]).await,
        };
        if let Err(e) = &asked {
            h.alarm(e);
        }
        let raw = match &asked {
            Ok((_, raw)) => raw.clone(),
            Err(Oops::Api(r)) if matches!(h, House::Live(_)) => r.response.clone(),
            Err(_) => Value::Null,
        };
        // সফল উত্তরের কোড, বা ভুলের
        let code = match &asked {
            Ok((_, raw)) => Some(if let House::Dbg(c) = h { c.interpret(raw).1 } else { "200".into() }),
            Err(e) => Some(e.code().to_string()).filter(|c| !c.is_empty()),
        };
        match self.verdict(&asked, &t) {
            "success" => return self.settle(id, true, by, None, None, &raw).await,
            "failed" => {
                let said = asked.as_ref().err().and_then(|e| if let Oops::Api(r) = e { r.said.clone() } else { None });
                return self.settle(id, false, by, code.as_deref(), said.as_deref(), &raw).await;
            }
            _ => {}
        }
        let tries = t["check_attempts"].as_i64().unwrap_or(0) as i32 + 1;
        let oldest = if matches!(h, House::Live(_)) { env("LIVE_TRANSFER_MANUAL_AFTER_MS", 86_400_000.0) } else { 86_400_000.0 };
        let escalate = f64::from(tries) >= checks || age >= oldest;
        let pause = (30.0 * 2f64.powi((tries - 1).min(6))).min(1800.0);
        let code = code.filter(|_| matches!(h, House::Live(_))).map(|c| cut(&c, 20));
        let r = self
            .one(
                &format!(
                    "UPDATE {table} SET status = CASE WHEN $3 THEN 'manual_review' ELSE 'unknown' END, check_attempts = $2, last_checked_at = NOW(), next_check_at = NOW() + make_interval(secs => $4), provider_code = COALESCE($5, provider_code), updated_at = NOW()
                      WHERE id = $1 AND status IN ('pending','unknown') RETURNING *"
                ),
                &[&id, &tries, &escalate, &pause, &code],
            )
            .await?;
        if r.is_null() {
            return self.by_id(id).await;
        }
        if escalate {
            let (no, way, amount, user) = (text(&t, "transfer_no"), text(&t, "direction"), text(&t, "amount"), &t["user_id"]);
            match h {
                House::Live(_) => news::owner("Live Casino", &format!("manual_{id}"), &format!("Transfer {no} ({way}, {amount}, user {user}) needs MANUAL review — provider status still unknown after {tries} checks.")),
                House::Dbg(_) => news::owner("DB Gaming", &format!("manual_{id}"), &format!("{} transfer {no} ({way}, {amount} BDT, user {user}) needs MANUAL review.", h.id())),
            }
        }
        Ok(r)
    }

    // ---------- মূল ওয়ালেট → গেম ----------
    fn number(&self, incoming: bool) -> Done<String> {
        let front = match self.house.id() {
            "panda-sports" => "PS",
            "db-esports" => "ES",
            "db-slots" => "SL",
            _ => "LV",
        };
        Ok(format!("{front}{}{}{}", if incoming { 'I' } else { 'O' }, now_ms() as i64, random_hex(8).ok_or(Oops::Db)?))
    }
    pub async fn deposit(&self, user: i32, amount: &Value, key: Option<&str>, source: &str) -> Done<Moved> {
        if !self.house.moves() {
            return user_error(400, "SINGLE_WALLET_MODE", "Transfers are not used in single wallet mode.");
        }
        self.house.amount(amount, true)?;
        if let Some(m) = self.by_key(user, key).await? {
            return Ok(m);
        }
        let Some(token) = self.hold(user, false).await? else {
            return match self.by_key(user, key).await? {
                Some(m) => Ok(m),
                None => self.house.busy(),
            };
        };
        let r = self.pay_in(user, amount, key, source, None).await;
        self.release(user, &token).await;
        r
    }
    /// লকের ভেতরে। opened: fastGame, যা নিজেই টাকা তোলে ও গেম খোলে
    async fn pay_in(&self, user: i32, amount: &Value, key: Option<&str>, source: &str, opened: Option<Fast<'_>>) -> Done<Moved> {
        let h = &*self.house;
        let amount = h.amount(amount, true)?;
        if let Some(m) = self.by_key(user, key).await? {
            return Ok(m);
        }
        let login = match &opened {
            Some(f) => f.account.login.clone(),
            None => self.ensure(user).await?.0.login,
        };
        let (no, theirs) = (self.number(true)?, h.to_provider(amount));
        let (paid, theirs_text) = (js::num_str(amount), js::num_str(theirs));
        // ---- ধাপ ১: কাটা, খাতা আর সারি একসাথে ----
        enum Stop {
            Fault,
            Say(Oops),
            Same,
            Busy,
        }
        let mut conn = self.conn().await?;
        let table = h.transfers();
        let work = async {
            let tx = conn.transaction().await.noted().ok_or(Stop::Fault)?;
            let u = tx.query_opt("SELECT coins >= $2::text::numeric FROM users WHERE id = $1 FOR UPDATE", &[&user, &paid]).await.noted().ok_or(Stop::Fault)?;
            match u.map(|r| r.try_get::<_, bool>(0)) {
                None => return Err(Stop::Say(Oops::User(404, "USER_NOT_FOUND", "User not found.".into()))),
                Some(Ok(true)) => {}
                Some(Ok(false)) => return Err(Stop::Say(Oops::User(400, "INSUFFICIENT_FUNDS", "Insufficient main wallet balance.".into()))),
                Some(Err(_)) => return Err(Stop::Fault),
            }
            let columns = if matches!(h, House::Live(_)) { ("", "") } else { ("provider, ", "$8, ") };
            let sql = format!(
                "INSERT INTO {table} ({}transfer_no, idempotency_key, user_id, login_name, direction, amount, provider_amount, status, source, local_debited, next_check_at)
                 VALUES ({}$1, $2, $3, $4, 'in', $5::text::numeric, $6::text::numeric, 'pending', $7, true, NOW() + INTERVAL '2 minutes') RETURNING id",
                columns.0, columns.1
            );
            let id = h.id();
            let mut args: Vec<&(dyn tokio_postgres::types::ToSql + Sync)> = vec![&no, &key, &user, &login, &paid, &theirs_text, &source];
            if matches!(h, House::Dbg(_)) {
                args.push(&id);
            }
            let row = tx.query_one(&sql, &args).await.map_err(|e| match e.as_db_error().and_then(|d| d.constraint()) {
                Some("uq_live_transfers_idem" | "uq_dbg_transfers_idem") => Stop::Same,
                Some("uq_live_transfers_one_inflight" | "uq_dbg_transfers_one_inflight") => Stop::Busy,
                _ => {
                    eprintln!("[purse] {e}");
                    Stop::Fault
                }
            })?;
            let row: i64 = row.try_get(0).noted().ok_or(Stop::Fault)?;
            let (kind, line) = if matches!(h, House::Live(_)) { ("live_casino_transfer_in", format!("Main wallet → live casino ({no})")) } else { ("dbg_transfer_in", format!("Main wallet → {id} ({no})")) };
            tx.execute("UPDATE users SET coins = coins - $1::text::numeric WHERE id = $2", &[&paid, &user]).await.noted().ok_or(Stop::Fault)?;
            tx.execute("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, -($2::text::numeric), $3, $4)", &[&user, &paid, &kind, &line]).await.noted().ok_or(Stop::Fault)?;
            tx.commit().await.noted().ok_or(Stop::Fault)?;
            Ok(row)
        };
        let id = work.await;
        drop(conn);
        let id = match id {
            Ok(id) => id,
            Err(Stop::Say(e)) => return Err(e),
            Err(Stop::Busy) => return h.busy(),
            Err(Stop::Same) => return self.by_key(user, key).await?.ok_or(Oops::Db),
            Err(Stop::Fault) => return Err(Oops::Db),
        };
        // ---- ধাপ ২: প্রোভাইডার ----
        let r = match (h, opened) {
            (House::Live(c), Some(f)) => {
                let r = c.launch(&self.jobs, "fastGame", &login, f.password, &f.account.odd, f.seat, &[("amount", js::num(theirs)), ("transferNo", no.as_str().into())]).await;
                match r {
                    Ok((data, raw)) => {
                        *f.link = dock::link_of(&data);
                        // data.deposit === "success" ছাড়া টাকা গেছে বলে ধরা যায় না
                        if data["deposit"] == "success" { Ok((data, raw)) } else { Err(dock::refuse("fastGame", "BAD_RESPONSE", Some("fastGame without deposit:\"success\"".into()), Value::Null)) }
                    }
                    Err(e) => Err(e),
                }
            }
            (House::Live(c), None) => c.transfer(&self.jobs, "deposit", &login, &no, theirs).await,
            (House::Dbg(c), _) => c.call(&self.jobs, "deposit", &[("account", login.as_str().into()), ("orderNo", no.as_str().into()), ("amount", js::num(theirs)), ("currency", c.currency_code.as_str().into())]).await,
        };
        let row = match r {
            Ok((_, raw)) => self.settle(id, true, "api", None, None, &raw).await?,
            Err(e) => self.failed(id, true, e).await?,
        };
        Ok(Moved { row, ..Moved::default() })
    }

    // ---------- গেম → মূল ওয়ালেট ----------
    /// প্রোভাইডারের কাছে এখন কত (তাদের এককে); নিজের খাতায়ও লেখা
    async fn ask_balance(&self, a: &Account) -> Done<f64> {
        let n = match &*self.house {
            House::Live(c) => c.balance(&self.jobs, &a.login).await?,
            House::Dbg(c) => {
                let (data, _) = c.call(&self.jobs, "balance", &[("account", a.login.as_str().into()), ("currency", c.currency_code.as_str().into())]).await?;
                balance_of(&data).ok_or_else(|| Oops::Api(Refusal { code: "BAD_RESPONSE".into(), op: "balance", uncertain: false, said: Some("no balance in response".into()), full: String::new(), response: Value::Null, moved: Value::Null }))?
            }
        };
        self.one(&format!("UPDATE {} SET last_known_balance = $2::text::numeric, balance_synced_at = NOW() WHERE id = $1 RETURNING id", self.house.accounts()), &[&a.id, &js::num_str(self.house.from_provider(n))]).await?;
        Ok(n)
    }
    /// amount Null = পুরোটা
    pub async fn withdraw(&self, user: i32, amount: &Value, key: Option<&str>, source: &str) -> Done<Moved> {
        if !self.house.moves() {
            return user_error(400, "SINGLE_WALLET_MODE", "Transfers are not used in single wallet mode.");
        }
        if let Some(m) = self.by_key(user, key).await? {
            return Ok(m);
        }
        let Some(token) = self.hold(user, false).await? else {
            return match self.by_key(user, key).await? {
                Some(m) => Ok(m),
                None => self.house.busy(),
            };
        };
        let r = self.pay_out(user, amount, key, source, None).await;
        self.release(user, &token).await;
        r
    }
    /// expected: ব্যালেন্স ঠিক এতই থাকলে তবেই
    async fn pay_out(&self, user: i32, amount: &Value, key: Option<&str>, source: &str, expected: Option<f64>) -> Done<Moved> {
        let h = &*self.house;
        if let Some(m) = self.by_key(user, key).await? {
            return Ok(m);
        }
        let live = matches!(h, House::Live(_));
        let Some(a) = self.account(user).await?.filter(|a| a.created) else {
            return if live { user_error(404, "NO_ACCOUNT", "No live casino account yet.") } else { Ok(Moved { nothing: true, ..Moved::default() }) };
        };
        let table = h.transfers();
        // আগের একটার ফল জানা না থাকলে তার উপর আরেকটা নয়: সেটা এখনো হয়ে যেতে পারে
        if self.one(&format!("SELECT 1 AS x FROM {table} WHERE user_id = $1 AND status IN ('pending','unknown'){} LIMIT 1", h.own()), &[&user]).await?.is_object() {
            return h.busy();
        }
        let theirs = self.ask_balance(&a).await?;
        let balance = h.from_provider(theirs);
        if expected.is_some_and(|e| e != balance) {
            return Ok(Moved { changed: true, balance: Some(balance), ..Moved::default() });
        }
        let (taka, send) = if amount.is_null() {
            let send = money::money_floor2(theirs);
            let taka = h.from_provider(send);
            if !(taka > 0.0) {
                return Ok(Moved { nothing: true, balance: Some(balance), ..Moved::default() });
            }
            (taka, send)
        } else {
            let taka = h.amount(amount, false)?;
            let send = h.to_provider(taka);
            if send > theirs {
                return if live { user_error(400, "INSUFFICIENT_LIVE_BALANCE", "Insufficient live casino balance.") } else { user_error(400, "INSUFFICIENT_GAME_BALANCE", "Insufficient game balance.") };
            }
            (taka, send)
        };
        let no = self.number(false)?;
        let columns = if live { ("", "") } else { ("provider, ", "$8, ") };
        let sql = format!(
            "INSERT INTO {table} ({}transfer_no, idempotency_key, user_id, login_name, direction, amount, provider_amount, status, source, next_check_at)
             VALUES ({}$1, $2, $3, $4, 'out', $5::text::numeric, $6::text::numeric, 'pending', $7, NOW() + INTERVAL '2 minutes') RETURNING id",
            columns.0, columns.1
        );
        let (id, taka_text, send_text) = (h.id(), js::num_str(taka), js::num_str(send));
        let mut args: Vec<&(dyn tokio_postgres::types::ToSql + Sync)> = vec![&no, &key, &user, &a.login, &taka_text, &send_text, &source];
        if !live {
            args.push(&id);
        }
        let conn = self.conn().await?;
        let row = conn.query_one(&sql, &args).await;
        drop(conn);
        let id: i64 = match row {
            Ok(r) => r.try_get(0).noted().ok_or(Oops::Db)?,
            Err(e) => {
                return match e.as_db_error().and_then(|d| d.constraint()) {
                    Some("uq_live_transfers_idem" | "uq_dbg_transfers_idem") => self.by_key(user, key).await?.ok_or(Oops::Db),
                    Some("uq_live_transfers_one_inflight" | "uq_dbg_transfers_one_inflight") => h.busy(),
                    _ => {
                        eprintln!("[purse] {e}");
                        Err(Oops::Db)
                    }
                }
            }
        };
        let r = match h {
            House::Live(c) => c.transfer(&self.jobs, "withdraw", &a.login, &no, send).await,
            House::Dbg(c) => c.call(&self.jobs, "withdraw", &[("account", a.login.as_str().into()), ("orderNo", no.as_str().into()), ("amount", js::num(send)), ("currency", c.currency_code.as_str().into())]).await,
        };
        let row = match r {
            Ok((_, raw)) => self.settle(id, true, "api", None, None, &raw).await?,
            Err(e) => self.failed(id, false, e).await?,
        };
        Ok(Moved { row, balance: Some(balance), ..Moved::default() })
    }

    // ---------- গেম খোলা ----------
    /// গেম খোলা হলো: আগের পর্যবেক্ষণ বাতিল, ইউজার না ফেরা পর্যন্ত কিছু সরবে না
    async fn launched(&self, user: i32) -> Done<()> {
        self.one(
            "INSERT INTO game_balance_returns (user_id, provider, launched_at) VALUES ($1, $2, NOW())
             ON CONFLICT (user_id, provider) DO UPDATE SET launched_at = NOW(), arrived_at = NULL, observed_balance = NULL, observed_at = NULL, next_check_at = NULL, last_result = NULL RETURNING user_id",
            &[&user, &self.house.id()],
        )
        .await
        .map(|_| ())
    }
    /// ঢোকার সময় মূল ওয়ালেটের পুরোটা। অঙ্কটা লকের ভেতরে পড়া, যাতে এইমাত্র ফেরা টাকা দুবার না ধরা হয়
    async fn enter(&self, user: i32, key: Option<&str>) -> Done<Value> {
        let Some(token) = self.hold(user, false).await? else { return self.house.busy() };
        let work = async {
            let u = self.one("SELECT coins FROM users WHERE id = $1", &[&user]).await?;
            let main = money::money_floor2(u["coins"].as_str().map_or(0.0, js::number));
            let least = match &*self.house {
                House::Live(_) => env("LIVE_MIN_TRANSFER", 1.0),
                House::Dbg(c) => c.least,
            };
            if !(main >= least) {
                return Ok(Value::Null);
            }
            Ok(self.pay_in(user, &js::num(main), key, "game_entry", None).await?.row)
        };
        let r = work.await;
        self.release(user, &token).await;
        r
    }
    /// (ঠিকানা, টোকেন, টাকার সারি)
    pub async fn launch(&self, user: i32, o: &Open<'_>) -> Done<(String, Value, Value)> {
        let h = &*self.house;
        let mut row = Value::Null;
        if let House::Dbg(c) = h {
            if c.slots() {
                return self.slots(c, user, o).await;
            }
        }
        let asked = Some(o.amount).filter(|a| h.moves() && !a.is_null());
        // db-live-এ খালি লেখাও "বলা হয়নি"
        let asked = asked.filter(|a| !matches!(h, House::Live(_)) || **a != "");
        if h.moves() {
            // DB Gaming-এ অ্যাকাউন্ট আগে, টাকা পরে
            if matches!(h, House::Dbg(_)) {
                self.ensure(user).await?;
            }
            self.launched(user).await?;
            if asked.is_none() && h.moves_on_launch() {
                row = self.enter(user, o.key).await?;
            }
        }
        if let Some(a) = asked.filter(|a| num(a) > 0.0) {
            row = self.deposit(user, a, o.key, "game_entry").await?.row;
        }
        let (link, token) = match h {
            House::Live(c) => self.live(c, user, &o.seat).await?,
            House::Dbg(c) => (self.dbg(c, user, o).await?, Value::Null),
        };
        Ok((link, token, h.shown(&row)))
    }
    async fn dbg(&self, c: &dbg::Config, user: i32, o: &Open<'_>) -> Done<String> {
        let (mut a, mut password) = self.ensure(user).await?;
        for last in [false, true] {
            let lang = if o.lang.is_empty() { c.lang.as_str() } else { o.lang };
            // Panda অচেনা ভাষায় চীনা দেখায়
            let lang = if c.def.id == "panda-sports" { ["zh", "en", "vi", "tw", "th", "ms", "ad", "mya", "pt", "es"].into_iter().find(|l| l.eq_ignore_ascii_case(lang)).unwrap_or("en") } else { lang };
            let text = |s: &str| if s.is_empty() { Value::Null } else { s.into() };
            let r = c
                .call(
                    &self.jobs,
                    "login",
                    &[
                        ("account", a.login.as_str().into()), ("password", if c.send_password { text(&password) } else { Value::Null }), ("currency", c.currency_code.as_str().into()), ("gameId", text(if o.game == "lobby" { "" } else { o.game })), ("lang", lang.into()),
                        ("device", if o.mobile { &c.mobile } else { &c.pc }.as_str().into()), ("ip", text(o.ip)), ("returnUrl", c.back.as_str().into()),
                    ],
                )
                .await;
            match r {
                Ok((data, raw)) => {
                    return link_of(&data, o.mobile).or_else(|| link_of(&raw, o.mobile)).ok_or_else(|| {
                        let said = "no game URL in response";
                        Oops::Api(Refusal { code: "BAD_RESPONSE".into(), op: "login", uncertain: false, full: format!("{} login failed: BAD_RESPONSE ({said})", c.def.id), said: Some(said.into()), response: Value::Null, moved: Value::Null })
                    })
                }
                // অন্য মার্চেন্টে নিবন্ধিত ছিল: আবার নিবন্ধন করে একবার
                Err(e) if !last && c.missing.iter().any(|m| m == e.code()) => {
                    self.one("UPDATE dbg_accounts SET provider_created = false, updated_at = NOW() WHERE id = $1 RETURNING id", &[&a.id]).await?;
                    (a, password) = self.ensure(user).await?;
                }
                Err(e) => return Err(e),
            }
        }
        Err(Oops::Db)
    }
    async fn slots(&self, c: &dbg::Config, user: i32, o: &Open<'_>) -> Done<(String, Value, Value)> {
        let (a, password) = self.ensure(user).await?;
        let has = |w: &str| o.agent.to_lowercase().contains(w);
        // 0 windows, 1 mac, 2 ios, 3 android
        let device = if has("iphone") || has("ipad") || has("ipod") { 2 } else if has("android") { 3 } else if (has("macintosh") || has("mac os x")) && !o.mobile { 1 } else if o.mobile { 3 } else { 0 };
        let ip = if o.ip.is_empty() { "127.0.0.1" } else { o.ip.trim_start_matches("::ffff:") };
        let mut body = json!({ "memberId": a.login, "memberName": a.login, "memberPwd": crate::seamless::digest(&password), "deviceType": device, "memberIp": ip });
        let one = !o.game.is_empty() && o.game != "lobby";
        if one {
            body["gameId"] = js::num(js::number(o.game));
        }
        let data = c.slots_call(&self.jobs, "login", if one { "/launchGameById" } else { "/launchGame" }, Some(body), false).await?;
        let link = data.as_str().filter(|s| dbg::is_link(s)).map(String::from);
        let link = link.ok_or_else(|| Oops::Api(Refusal { code: "BAD_RESPONSE".into(), op: "login", uncertain: false, said: Some("no game URL".into()), full: "db-slots login failed: BAD_RESPONSE (no game URL)".into(), response: Value::Null, moved: Value::Null }))?;
        Ok((link, Value::Null, Value::Null))
    }
    /// forwardGame; অ্যাকাউন্ট নেই বা পাসওয়ার্ড মেলে না হলে নিজে সারিয়ে একবার। একজন ৩০ সেকেন্ডে দুবারের বেশি ডাকতে পারে না, তাই ২৫ সেকেন্ড একই ঠিকানা
    async fn live(&self, c: &dock::Config, user: i32, seat: &Seat) -> Done<(String, Value)> {
        type Kept = std::collections::HashMap<String, (Instant, String, Value)>;
        static KEPT: std::sync::LazyLock<std::sync::Mutex<Kept>> = std::sync::LazyLock::new(std::sync::Mutex::default);
        let key = format!("{user}|{}|{}|{}", seat.kind, seat.table, seat.device);
        if let Some((_, link, token)) = KEPT.lock().ok().and_then(|k| k.get(&key).filter(|(at, ..)| at.elapsed() < Duration::from_secs(25)).cloned()) {
            return Ok((link, token));
        }
        let (mut a, mut password) = self.ensure(user).await?;
        let mut r = c.launch(&self.jobs, "forwardGame", &a.login, &password, &a.odd, seat, &[]).await;
        let mut healed = true;
        match r.as_ref().err().map(Oops::code) {
            Some("20001") => {
                self.one("UPDATE live_casino_accounts SET provider_created = false WHERE id = $1 RETURNING id", &[&a.id]).await?;
                (a, password) = self.ensure(user).await?;
            }
            Some("20009") => password = self.new_password(&a).await?,
            _ => healed = false,
        }
        if healed {
            r = c.launch(&self.jobs, "forwardGame", &a.login, &password, &a.odd, seat, &[]).await;
        }
        let (data, _) = r.inspect_err(|e| self.house.alarm(e))?;
        let (link, token) = dock::link_of(&data);
        let link = link.ok_or_else(|| dock::refuse("forwardGame", "BAD_RESPONSE", Some("no launch URL in response".into()), Value::Null))?;
        if let Ok(mut k) = KEPT.lock() {
            k.retain(|_, (at, ..)| at.elapsed() < Duration::from_secs(25));
            k.insert(key, (Instant::now(), link.clone(), token.clone()));
        }
        Ok((link, token))
    }
    /// fastGame: অ্যাকাউন্ট, টাকা আর গেম এক কলে
    pub async fn fast(&self, user: i32, amount: &Value, key: Option<&str>, seat: &Seat) -> Done<(Option<String>, Value, Value)> {
        let House::Live(c) = &*self.house else { return Err(Oops::Db) };
        let mut a = self.account(user).await?;
        if a.is_none() {
            let p = dbg::letters(PASSWORD, 16).ok_or(Oops::Db)?;
            self.one("INSERT INTO live_casino_accounts (user_id, login_name, login_password_enc, odd_type) VALUES ($1, $2, $3, $4) ON CONFLICT (user_id) DO NOTHING RETURNING id", &[&user, &c.login_name(user), &seal(&p).unwrap_or(p), &c.odd]).await?;
            a = self.account(user).await?;
        }
        let mut a = a.ok_or(Oops::Db)?;
        if !c.prefix.is_empty() && !a.login.starts_with(&c.prefix) && (!a.created || c.single) {
            let r = self.one("UPDATE live_casino_accounts SET login_name = $2, provider_created = false, updated_at = NOW() WHERE id = $1 RETURNING login_name", &[&a.id, &c.login_name(user)]).await?;
            (a.login, a.created) = (text(&r, "login_name").into(), false);
        }
        if a.suspended {
            return Err(dock::refuse("local", "20008", None, Value::Null));
        }
        let mut password = match a.sealed.as_deref().and_then(unseal).filter(|p| !p.is_empty()) {
            Some(p) => p,
            None if a.created => self.new_password(&a).await?,
            None => {
                let p = dbg::letters(PASSWORD, 16).ok_or(Oops::Db)?;
                self.one("UPDATE live_casino_accounts SET login_password_enc = $2 WHERE id = $1 RETURNING id", &[&a.id, &seal(&p).unwrap_or_else(|| p.clone())]).await?;
                p
            }
        };
        if !c.single {
            self.launched(user).await?;
        }
        let created = async || self.one("UPDATE live_casino_accounts SET provider_created = true, updated_at = NOW() WHERE id = $1 RETURNING id", &[&a.id]).await;
        if c.single || !(num(amount) > 0.0) {
            let mut r = c.launch(&self.jobs, "fastGame", &a.login, &password, &a.odd, seat, &[]).await;
            if let Err(e) = &r {
                // অন্য পাসওয়ার্ডে অ্যাকাউন্ট আছে
                if e.code() != "91111" || !a.created {
                    self.house.alarm(e);
                    return Err(r.err().unwrap_or(Oops::Db));
                }
                password = self.new_password(&a).await?;
                r = c.launch(&self.jobs, "fastGame", &a.login, &password, &a.odd, seat, &[]).await;
            }
            let (data, _) = r?;
            created().await?;
            let (link, token) = dock::link_of(&data);
            return Ok((link, token, Value::Null));
        }
        let mut link = (None, Value::Null);
        self.house.amount(amount, true)?;
        let m = match self.by_key(user, key).await? {
            Some(m) => Ok(m),
            None => match self.hold(user, false).await? {
                None => match self.by_key(user, key).await? {
                    Some(m) => Ok(m),
                    None => self.house.busy(),
                },
                Some(token) => {
                    let r = self.pay_in(user, amount, key, "fast_game", Some(Fast { account: &a, password: &password, seat, link: &mut link })).await;
                    self.release(user, &token).await;
                    r
                }
            },
        };
        let row = match m {
            Ok(m) => self.house.shown(&m.row),
            // টাকা ফেরত গেছে, কিন্তু গেমের ঠিকানা পাওয়া গেছে: তাতেই ঢোকা যায়
            Err(Oops::Api(r)) if !r.moved.is_null() && link.0.is_some() => r.moved,
            Err(e) => return Err(e),
        };
        created().await?;
        if link.0.is_none() {
            let (l, t) = self.live(c, user, seat).await?;
            link = (Some(l), t);
        }
        Ok((link.0, link.1, row))
    }

    // ---------- ব্যালেন্স ----------
    /// (টাকা, পুরনো কি না)। প্রোভাইডার না বললে শেষ জানা অঙ্ক
    pub async fn balance(&self, a: &Account) -> (Option<f64>, Option<Oops>) {
        match self.ask_balance(a).await {
            Ok(n) => (Some(self.house.from_provider(n)), None),
            Err(e) => {
                self.house.alarm(&e);
                (a.last, Some(e))
            }
        }
    }
    /// মূল ব্যালেন্স কম মানেই টাকা শেষ নয়, গেমের ওয়ালেটেও থাকতে পারে (liveCasinoHold)। জানা না গেলে Err: ধরে নেওয়া হয় আছে
    pub async fn still_has(&self, user: i32, least: f64) -> Result<bool, ()> {
        let Some(a) = self.account(user).await.map_err(|_| ())?.filter(|a| a.created) else { return Ok(false) };
        if matches!(*self.house, House::Live(_)) {
            if self.one("SELECT 1 AS x FROM live_wallet_transfers WHERE user_id = $1 AND status IN ('pending','unknown','manual_review') LIMIT 1", &[&user]).await.map_err(|_| ())?.is_object() {
                return Ok(true);
            }
            if !self.house.ready() {
                return Ok(a.last.unwrap_or(0.0) >= least);
            }
        }
        match self.ask_balance(&a).await {
            Ok(n) => Ok(self.house.from_provider(n) >= least),
            // প্রোভাইডারের কাছে অ্যাকাউন্টই নেই
            Err(Oops::Api(r)) if matches!(*self.house, House::Live(_)) && r.code == "20001" => Ok(false),
            Err(_) => Err(()),
        }
    }
    pub async fn open_bet(&self, user: i32) -> Done<bool> {
        Ok(self.one(&format!("SELECT 1 AS x FROM {} WHERE user_id = $1 AND is_settled = false AND is_void = false{} LIMIT 1", self.house.bets(), self.house.own()), &[&user]).await?.is_object())
    }

    // ---------- খেলা শেষে নিজে ফেরা ----------
    async fn state(&self, user: i32, what: &str, seconds: f64) {
        self.one("UPDATE game_balance_returns SET last_result = $3, next_check_at = NOW() + make_interval(secs => $4) WHERE user_id = $1 AND provider = $2 RETURNING user_id", &[&user, &self.house.id(), &what, &seconds]).await.ok();
    }
    /// None = পর্যবেক্ষণ বাদ
    async fn observe(&self, user: i32, balance: Option<f64>) -> Done<()> {
        let b = balance.map(js::num_str);
        self.one("UPDATE game_balance_returns SET observed_balance = $3::text::numeric, observed_at = CASE WHEN $3::text IS NULL THEN NULL ELSE NOW() END WHERE user_id = $1 AND provider = $2 RETURNING user_id", &[&user, &self.house.id(), &b]).await.map(|_| ())
    }
    /// একবার চেষ্টা; কখনো ভুল ছোড়ে না
    pub async fn bring_back(&self, user: i32) -> Value {
        // ধীর প্রোভাইডার যেন সব সংযোগ না আটকায়
        static RUNNING: AtomicUsize = AtomicUsize::new(0);
        struct Seat;
        impl Drop for Seat {
            fn drop(&mut self) {
                RUNNING.fetch_sub(1, Ordering::SeqCst);
            }
        }
        if RUNNING.fetch_add(1, Ordering::SeqCst) >= 4 {
            RUNNING.fetch_sub(1, Ordering::SeqCst);
            return json!({ "state": "busy" });
        }
        let _seat = Seat;
        if !(self.house.ready() && self.house.moves()) {
            return json!({ "state": "idle" });
        }
        let work = async {
            // একসাথে অনেক অনুরোধ এলেও একটাই এগোয়
            let claim = self
                .one(
                    "UPDATE game_balance_returns SET last_attempt_at = NOW() WHERE user_id = $1 AND provider = $2 AND arrived_at IS NOT NULL AND (last_attempt_at IS NULL OR last_attempt_at <= NOW() - make_interval(secs => $3)) RETURNING 1 AS x",
                    &[&user, &self.house.id(), &quiet().min(15.0)],
                )
                .await?;
            if claim.is_null() {
                return Ok(json!({ "state": "rate_limited" }));
            }
            let Some(token) = self.hold(user, true).await? else { return Ok(json!({ "state": "busy" })) };
            let r = self.look(user).await;
            self.release(user, &token).await;
            r
        };
        match work.await {
            Ok(v) => v,
            Err(e) => {
                eprintln!("{}", json!({ "svc": "game-balance-return", "event": "failed", "user": user, "provider": self.house.id(), "error": e.line() }));
                self.state(user, "failed", 60.0).await;
                json!({ "state": "failed" })
            }
        }
    }
    async fn look(&self, user: i32) -> Done<Value> {
        let (h, id) = (&*self.house, self.house.id());
        let stuck = self.one(&format!("SELECT EXISTS (SELECT 1 FROM live_wallet_transfers WHERE user_id = $1 AND status IN {OPEN}) OR EXISTS (SELECT 1 FROM dbg_transfers WHERE user_id = $1 AND status IN {OPEN}) AS yes"), &[&user]).await?;
        if stuck["yes"] == true {
            self.observe(user, None).await?;
            self.state(user, "transfer_pending", 45.0).await;
            return Ok(json!({ "state": "transfer_pending" }));
        }
        let a = self.account(user).await?.filter(|a| a.created);
        let balance = match &a {
            Some(a) => h.from_provider(match h {
                House::Live(c) => c.balance(&self.jobs, &a.login).await?,
                House::Dbg(_) => self.ask_balance(a).await?,
            }),
            None => 0.0,
        };
        // স্পোর্টসে জমা − ফেরত + বাজির ফল = এখনকার ব্যালেন্স না মিললে অজানা খোলা বাজি আছে; লাইভ টেবিলে টিপস থাকায় এটা চলে না
        let mut off = false;
        if balance > 0.0 && matches!(h, House::Dbg(_)) {
            let e = self
                .one(
                    "SELECT ((SELECT COALESCE(SUM(CASE WHEN direction = 'in' THEN amount ELSE -amount END), 0) FROM dbg_transfers WHERE provider = $1 AND user_id = $2 AND status = 'success')
                           + (SELECT COALESCE(SUM(net_amount), 0) FROM dbg_bet_records WHERE provider = $1 AND user_id = $2 AND is_settled = true AND is_void = false))::text AS expected",
                    &[&id, &user],
                )
                .await?;
            off = (num(&e["expected"]) - balance).abs() > 0.5;
        }
        if balance > 0.0 && (off || self.open_bet(user).await?) {
            self.observe(user, Some(balance)).await?;
            self.state(user, "open_bets", 300.0).await;
            return Ok(json!({ "state": "open_bets", "balance": js::num(balance) }));
        }
        let row = self.one("SELECT observed_balance, observed_at, COALESCE(observed_at <= NOW() - make_interval(secs => $3), false) AS quiet FROM game_balance_returns WHERE user_id = $1 AND provider = $2", &[&user, &id, &quiet()]).await?;
        if row.is_null() {
            return Ok(json!({ "state": "done" }));
        }
        let same = !row["observed_at"].is_null() && num(&row["observed_balance"]) == balance;
        if !same {
            self.observe(user, Some(balance)).await?;
        }
        if !same || row["quiet"] != true {
            self.state(user, "watching", quiet()).await;
            return Ok(json!({ "state": if balance > 0.0 { "watching" } else { "done" }, "balance": js::num(balance) }));
        }
        if !(balance > 0.0) {
            self.one("DELETE FROM game_balance_returns WHERE user_id = $1 AND provider = $2 RETURNING user_id", &[&user, &id]).await?;
            return Ok(json!({ "state": "done", "balance": 0 }));
        }
        let key = format!("auto-{id}-{}", row["observed_at"]["$d"]);
        let out = match self.pay_out(user, &Value::Null, Some(&key), "auto_return", Some(balance)).await {
            // লাইভে নিশ্চিত ব্যর্থতাও ভুল হিসেবে আসে; অবস্থা একই পথে লেখা হয়
            Err(e) => return Err(e),
            Ok(m) => m,
        };
        self.observe(user, None).await?;
        if out.changed {
            self.state(user, "watching", quiet()).await;
            return Ok(json!({ "state": "watching", "balance": js::num(balance) }));
        }
        let shown = h.shown(&out.row);
        if out.row["status"] == "success" {
            // দেরিতে মেটা জয়ও যেন ফেরে: একবার শূন্য দেখে তবেই সারি মোছে
            self.state(user, "verifying", quiet()).await;
            let amount = js::num(num(&out.row["amount"]));
            println!("{}", json!({ "svc": "game-balance-return", "event": "returned", "user": user, "provider": id, "amount": amount }));
            return Ok(json!({ "state": "returned", "swept": amount, "transfer": shown }));
        }
        let waiting = is_open(&out.row);
        let (state, pause) = if waiting { ("transfer_pending", 45.0) } else { ("failed", 600.0) };
        self.state(user, state, pause).await;
        Ok(json!({ "state": state, "balance": js::num(balance), "transfer": shown }))
    }
    /// ইউজার সাইটে ফিরেছে: চিহ্ন রেখে একবার চেষ্টা
    pub async fn arrived(&self, user: i32) -> Done<Value> {
        if !(self.house.ready() && self.house.moves()) {
            return Ok(json!({ "state": "idle" }));
        }
        if self.account(user).await?.is_none_or(|a| !a.created) {
            return Ok(json!({ "state": "done" }));
        }
        self.one(
            "INSERT INTO game_balance_returns (user_id, provider, launched_at, arrived_at, next_check_at) VALUES ($1, $2, NOW(), NOW(), NOW())
             ON CONFLICT (user_id, provider) DO UPDATE SET arrived_at = NOW(), next_check_at = COALESCE(game_balance_returns.next_check_at, NOW()) RETURNING user_id",
            &[&user, &self.house.id()],
        )
        .await?;
        let mut out = self.bring_back(user).await;
        if out["state"] != "rate_limited" && out["state"] != "busy" {
            return Ok(out);
        }
        let r = self.one("SELECT last_result, observed_balance FROM game_balance_returns WHERE user_id = $1 AND provider = $2", &[&user, &self.house.id()]).await?;
        out["last"] = r["last_result"].clone();
        if let Some(b) = r["observed_balance"].as_str() {
            out["balance"] = js::num(js::number(b));
        }
        Ok(out)
    }
}
/// ব্যালেন্স এতক্ষণ স্থির থাকলে রাউন্ড চলছে না ধরা হয়
fn quiet() -> f64 {
    env("AUTO_RETURN_QUIET_SECONDS", 120.0)
}

struct Fast<'a> {
    account: &'a Account,
    password: &'a str,
    seat: &'a Seat,
    link: &'a mut (Option<String>, Value),
}
/// গেম খোলার অনুরোধ
pub struct Open<'a> {
    pub game: &'a str,
    pub mobile: bool,
    pub ip: &'a str,
    pub lang: &'a str,
    pub agent: &'a str,
    /// Null = বলা হয়নি
    pub amount: &'a Value,
    pub key: Option<&'a str>,
    pub seat: Seat,
}
