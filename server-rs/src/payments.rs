//! ডিপোজিটের অনুরোধ, উইথড্র, নিজের অপেক্ষমাণ ডিপোজিট বাতিল (routes/payment.js) ও টুর্নামেন্টে ঢোকা (routes/tournaments.js)।
//!
//! শুধু সফল পথ। ভুল ঘর, সীমা, সময়, ভুল PIN, বাকি টার্নওভার: সব Node, তার আগে এখানকার সব ফিরে যায়।
//! টাকা অনুমোদন (অ্যাডমিন, SMS, গেটওয়ে) Node-এ; এখানে ডিপোজিটে ব্যালেন্স বাড়ে না।
use hyper::http::request::Parts;
use hyper::{header, Response};
use livo_core::{js, money};
use serde_json::json;
use std::collections::HashMap;
use std::net::IpAddr;
use std::time::Duration;
use tokio_postgres::Transaction;

use crate::accounts::{form, Tally};
use crate::db::Noted;
use crate::limits::{Limit, Who, USER};
use crate::proxy::Node;
use crate::reads::{account, After, Reads, Reply};
use crate::rewards::numeric;
use crate::session::is_english;
use crate::Body;

const QUARTER: Duration = Duration::from_secs(900);
/// app.js financialLimiter, routes/payment.js paymentLimiter
const MONEY: Limit = Limit { max: 20, window: QUARTER };
const PAYMENT: Limit = Limit { max: 15, window: QUARTER };
const WALLETS: [&str; 4] = ["bkash", "nagad", "rocket", "upay"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pay {
    Deposit,
    Withdraw,
    Cancel(i32),
    Join(i32),
    /// SSLCommerz-এ টাকা দেওয়া শুরু
    Gateway,
}
impl Pay {
    pub fn find(path: &str) -> Option<Pay> {
        let id = |s: &str| s.parse::<i32>().ok().filter(|n| *n > 0 && n.to_string() == s);
        Some(match path {
            "/payment/deposit" => Pay::Deposit,
            "/payment/withdraw" => Pay::Withdraw,
            "/payment/sslcommerz/init" => Pay::Gateway,
            _ => match path.strip_prefix("/payment/deposit/") {
                Some(p) => Pay::Cancel(id(p.strip_suffix("/cancel")?)?),
                None => Pay::Join(id(path.strip_prefix("/tournaments/")?.strip_suffix("/join")?)?),
            },
        })
    }
}

/// পূর্ণ টাকা, ১ থেকে সর্বোচ্চ সীমা (parseAmount); "500", "500.00"
fn amount(raw: &str) -> Option<i64> {
    let s = js::trim(raw);
    let (whole, frac) = s.split_once('.').map_or((s, None), |(a, b)| (a, Some(b)));
    let digits = |x: &str| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit());
    (digits(whole) && whole.len() <= 12 && frac.is_none_or(|f| matches!(f, "0" | "00"))).then_some(())?;
    let max = crate::rewards::rule("/maxMoneyAmount")?;
    whole.parse().ok().filter(|n| *n > 0 && *n as f64 <= max)
}
/// services/transactionId.js normalizeTransactionId
fn trx(raw: &str) -> Option<&str> {
    let v = js::trim(raw);
    let fine = (4..=100).contains(&v.len()) && v.as_bytes()[0].is_ascii_alphanumeric() && v.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.:/-".contains(&b));
    fine.then_some(v)
}
/// services/transactionId.js normalizeAccountNumber
fn sender(method: &str, raw: &str) -> Option<String> {
    let v = js::trim(raw);
    if WALLETS.contains(&method) {
        let mut d: String = v.chars().filter(|c| !" \t-()".contains(*c)).collect();
        if let Some(rest) = d.strip_prefix('+') {
            d = rest.to_string();
        }
        if let Some(rest) = d.strip_prefix("880").filter(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit())) {
            d = format!("0{rest}");
        }
        return ((11..=12).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit()) && d.starts_with("01") && matches!(d.as_bytes()[2], b'3'..=b'9')).then_some(d);
    }
    let fine = (4..=60).contains(&v.len()) && v.as_bytes()[0].is_ascii_alphanumeric() && v.bytes().all(|b| b.is_ascii_alphanumeric() || b" _.:/-".contains(&b));
    fine.then(|| v.to_string())
}
/// utils/walletKind.js payoutMethod
fn payout(kind: &str, bank: &str) -> &'static str {
    if kind == "crypto" {
        return "crypto";
    }
    let name = bank.to_lowercase();
    WALLETS.into_iter().find(|w| name.contains(w)).unwrap_or("bank")
}
/// "HH:MM"-এর মধ্যে বন্ধ সময় পড়ে কি না; রাত পেরোনো সময়ও (services/withdrawalWindow.js)
fn closed(now: u32, start: u32, end: u32) -> bool {
    match start.cmp(&end) {
        std::cmp::Ordering::Equal => false,
        std::cmp::Ordering::Greater => now >= start || now < end,
        std::cmp::Ordering::Less => now >= start && now < end,
    }
}
fn clock(s: &str) -> Option<u32> {
    let (h, m) = js::trim(s).split_once(':')?;
    let n = |x: &str| x.bytes().all(|b| b.is_ascii_digit()).then(|| x.parse::<u32>().ok()).flatten();
    ((1..=2).contains(&h.len()) && m.len() == 2).then_some(())?;
    Some((n(h)?, n(m)?)).filter(|(h, m)| *h < 24 && *m < 60).map(|(h, m)| h * 60 + m)
}

type Settings = HashMap<String, Option<String>>;
async fn settings(tx: &Transaction<'_>, keys: &[&str]) -> Option<Settings> {
    let rows = tx.query("SELECT key::text, value::text FROM site_settings WHERE key = ANY($1)", &[&keys]).await.noted()?;
    rows.iter().map(|r| Some((r.try_get(0).noted()?, r.try_get(1).noted()?))).collect()
}
fn set<'a>(s: &'a Settings, key: &str) -> Option<&'a str> {
    s.get(key).and_then(|v| v.as_deref())
}
/// সেটিংসের সংখ্যা, নিয়মের বাইরে হলে ডিফল্ট (services/depositRules.js limitOf)
fn limit(s: &Settings, key: &str, (min, max, decimals): (i64, i64, i64), default: f64) -> f64 {
    set(s, key).and_then(|raw| money::parse_number(&json!({ "raw": raw, "min": min, "max": max, "decimals": decimals })).as_f64()).unwrap_or(default)
}

/// কাজ শেষ: পরের পাতা, বার্তার নাম ও তার মান, সেশনের ব্যালেন্স বদলাবে কি না, Node-এর জন্য (কী, id)
struct Settled {
    to: String,
    say: (&'static str, Option<String>),
    coins: bool,
    after: Option<(&'static str, i32)>,
}

struct Teller<'a> {
    tx: &'a Transaction<'a>,
    user: i32,
    tz: &'a str,
}

impl Reads {
    pub async fn pay(&self, pay: Pay, req: &Parts, body: &[u8], ip: IpAddr, node: &Node, token: &str) -> Option<(Response<Body>, Option<After>)> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let origin = self.same_origin(h)?;
        // ব্রাউজারের সাধারণ ফর্ম; fetch দিয়ে এলে Node
        (body.is_empty() || text("content-type")?.split(';').next()?.trim() == "application/x-www-form-urlencoded").then_some(())?;
        let known: &[&str] = match pay {
            Pay::Deposit => &["_csrf", "method", "amount", "transaction_id", "account_number", "want_bonus", "want_bonus_choice", "channel_id"],
            Pay::Withdraw => &["_csrf", "wallet_id", "amount", "withdraw_pin"],
            Pay::Gateway => &["_csrf", "amount", "want_bonus"],
            Pay::Cancel(_) | Pay::Join(_) => &["_csrf"],
        };
        let f = form(body, known)?;
        let mut db = self.db.get().await?;
        let session = self.sessions.load(h, &db).await??;
        let user = session.user.as_ref()?;
        let given = f.get("_csrf").map(String::as_str).filter(|t| !t.is_empty()).unwrap_or(text("x-csrf-token")?);
        self.sessions.csrf_ok(&session, given).then_some(())?;
        let feature = match pay {
            Pay::Deposit | Pay::Gateway => Some("deposit"),
            Pay::Withdraw => Some("withdrawal"),
            Pay::Join(_) => Some("tournaments"),
            Pay::Cancel(_) => None,
        };
        let switches = self.switches(&db).await?;
        if switches.maintenance || feature.is_some_and(|f| switches.features.get(f) != Some(&true)) {
            return None;
        }
        account(user, &db).await?;
        // গেটওয়ে যে ঠিকানায় ফেরাবে (utils/publicUrl.js); প্রোডাকশনে শুধু কনফিগ থেকে
        let base = if pay == Pay::Gateway {
            self.store.as_ref()?;
            let clean = |u: &str| u.split_once("://").is_some_and(|(s, r)| (s == "https" || (s == "http" && !self.production)) && !r.is_empty() && r.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".:-/".contains(&b)));
            Some(self.public_url.clone().filter(|u| clean(u))?)
        } else {
            None
        };
        let texts = self.texts.get(is_english(Some(&session), h))?;
        let general = self.general.hit(Who::User(user.id), &USER)?;

        // টাকার সীমা Node-এর একই খাতায়
        let keys = match pay {
            Pay::Deposit | Pay::Withdraw => vec![format!("rl:financial:u:{}", user.id), format!("rl:payment:u:{}", user.id)],
            Pay::Cancel(_) => vec![format!("rl:financial:u:{}", user.id)],
            Pay::Gateway => vec![format!("rl:payment:u:{}", user.id)],
            Pay::Join(_) => Vec::new(),
        };
        (keys.is_empty() || self.accounts.shared_tally()).then_some(())?;
        let tally = Tally::add(&db, keys).await?;
        let quota = match tally.hits.as_slice() {
            [] => (&USER, general),
            [p] if pay == Pay::Gateway => {
                if p.0 > PAYMENT.max as i32 {
                    tally.undo(&db).await;
                    return None;
                }
                (&PAYMENT, (PAYMENT.max - p.0 as u32, p.1))
            }
            [m] if m.0 <= MONEY.max as i32 => (&MONEY, (MONEY.max - m.0 as u32, m.1)),
            [m, p] if m.0 <= MONEY.max as i32 && p.0 <= PAYMENT.max as i32 => (&PAYMENT, (PAYMENT.max - p.0 as u32, p.1)),
            _ => {
                tally.undo(&db).await;
                return None;
            }
        };

        // PIN মেলানো ধীর, তাই ট্রানজেকশনের বাইরে; ভুল হলে Node আবার দেখে ও গোনে
        let pin = match pay {
            Pay::Withdraw => {
                let row = db.query_opt("SELECT withdraw_pin_hash FROM users WHERE id = $1 AND COALESCE(withdraw_pin_locked_until <= NOW(), true)", &[&user.id]).await.noted().flatten();
                let hash: Option<String> = row.and_then(|r| r.try_get(0).noted()).flatten();
                drop(db);
                let good = match (f.get("withdraw_pin"), hash) {
                    (Some(p), Some(h)) if p.len() == 6 && p.bytes().all(|b| b.is_ascii_digit()) && !h.starts_with("$argon2") => self.accounts.matches(p, Some(h.clone())).await.unwrap_or(false).then_some(h),
                    _ => None,
                };
                db = self.db.get().await?;
                if good.is_none() {
                    tally.undo(&db).await;
                    return None;
                }
                good
            }
            _ => None,
        };

        let work = async {
            let tx = db.transaction().await.noted()?;
            let t = Teller { tx: &tx, user: user.id, tz: &self.business_tz };
            let done = match pay {
                Pay::Deposit => t.deposit(&f).await?,
                Pay::Gateway => t.gateway(&f).await?,
                Pay::Withdraw => t.withdraw(&f, &pin?).await?,
                Pay::Cancel(id) => t.cancel(id).await?,
                Pay::Join(id) => t.join(id).await?,
            };
            Some((done, tx.commit().await.noted().is_some()))
        };
        let Some((done, sure)) = work.await else {
            tally.undo(&db).await;
            return None;
        };

        // এখান থেকে None ফেরানো যাবে না। COMMIT-এর ফল জানা না গেলে শুধু সমস্যা জানানো হয়, আবার চেষ্টা নয়।
        let mut after = done.after.filter(|_| sure).map(|(kind, id)| After { kind, user: user.id, id, ip: Some(ip) });
        let mut say = done.say.0;
        if let (Pay::Deposit, Some(a)) = (pay, &after) {
            // SMS আগেই এসে থাকলে এখনই অনুমোদন (services/smsDeposit/match.js)। Node না পেলে পরে আবার।
            if let Some(v) = node.account(token, json!({ "kind": "deposit", "user": a.user, "id": a.id })).await {
                after = None;
                if v["approved"] == true {
                    say = "payment_approved";
                }
            }
        }
        let (mut to, mut good) = (done.to, sure);
        if let (Some(store), Some(base), true) = (&self.store, &base, sure) {
            // to-তে এখন লেনদেনের নাম; গেটওয়ে ধীর হলে সংযোগ আটকে থাকে না
            let tran = std::mem::replace(&mut to, "/payment/deposit".into());
            drop(db);
            let url = store.begin(base, &tran, amount(f.get("amount").map_or("", String::as_str)).unwrap_or(0), &user.raw).await;
            db = match self.db.get().await {
                Some(d) => d,
                None => return Some((crate::reads::broken(), None)),
            };
            match url {
                Some(url) => {
                    self.sessions.touch(&session, &db).await;
                    let mut reply = Reply::found(url.clone(), h.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or(""));
                    if reply.content_type.starts_with("text/html") {
                        reply.body = format!("<!DOCTYPE html><head><title>Found</title></head><body><p>Found. Redirecting to {}</p></body>", url.replace('&', "&amp;")).into();
                    }
                    return Some((self.reply(h, Reply { origin, ..reply }, None, Some(&session), quota).unwrap_or_else(crate::reads::broken), None));
                }
                None => {
                    // শুরুই হয়নি এমন অনুরোধ অপেক্ষমাণ থেকে যায় না
                    db.execute("UPDATE payment_requests SET status = 'rejected', updated_at = NOW() WHERE gateway_tran_id = $1 AND status = 'pending'", &[&tran]).await.noted();
                    (say, good) = ("payment_gateway_init_failed", false);
                }
            }
        }
        let message = match (&done.say.1, sure) {
            (_, false) => texts.get("payment_generic_error"),
            (Some(v), true) => texts.with(say, v),
            (None, true) => texts.get(say),
        };
        let coins: Option<String> = match done.coins && sure {
            true => db.query_one("SELECT coins::text FROM users WHERE id = $1", &[&user.id]).await.noted().and_then(|r| r.try_get(0).noted()),
            false => None,
        };
        self.sessions.remember(&session, Some((if good { "success" } else { "error" }, &message)), coins.as_deref(), &db).await;
        let accept = h.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or("");
        let reply = Reply { origin, ..Reply::found(to, accept) };
        Some((self.reply(h, reply, None, Some(&session), quota).unwrap_or_else(crate::reads::broken), after))
    }
}

impl Teller<'_> {
    async fn ledger(&self, minus: f64, kind: &str, note: &str) -> Option<()> {
        self.tx.execute("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, -($2::text::numeric), $3, $4)", &[&self.user, &js::num_str(minus), &kind, &note]).await.noted().map(|_| ())
    }
    async fn take(&self, n: f64) -> Option<()> {
        (self.tx.execute("UPDATE users SET coins = coins - $1::text::numeric WHERE id = $2 AND coins >= $1::text::numeric", &[&js::num_str(n), &self.user]).await.noted()? == 1).then_some(())
    }

    /// টাকার সীমা ও users সারির লকের ভেতরে দৈনিক সীমা, অপেক্ষমাণ সংখ্যা (services/depositRules.js)
    async fn within(&self, n: f64) -> Option<()> {
        let s = settings(self.tx, &["min_deposit", "max_deposit"]).await?;
        (n >= limit(&s, "min_deposit", (1, 10_000_000, 2), 100.0) && n <= limit(&s, "max_deposit", (100, 10_000_000, 0), 500_000.0)).then_some(())?;
        let daily = numeric(&self.tx.query_one("SELECT daily_deposit_limit::text FROM users WHERE id = $1 FOR UPDATE", &[&self.user]).await.noted()?, 0)?;
        let r = self
            .tx
            .query_one(
                "SELECT (SELECT SUM(amount) FROM payment_requests WHERE user_id = $1 AND type = 'deposit' AND status IN ('pending', 'approved')
                          AND created_at AT TIME ZONE current_setting('TimeZone') >= (NOW() AT TIME ZONE $2::text)::date::timestamp AT TIME ZONE $2::text)::text,
                        (SELECT COUNT(*) FROM payment_requests WHERE user_id = $1 AND type = 'deposit' AND status = 'pending')",
                &[&self.user, &self.tz],
            )
            .await
            .noted()?;
        let pending_max = std::env::var("DEPOSIT_MAX_PENDING").ok().and_then(|v| v.trim().parse::<i64>().ok()).filter(|n| *n != 0).unwrap_or(3).max(1);
        ((daily == 0.0 || numeric(&r, 0)? + n <= daily) && r.try_get::<_, i64>(1).noted()? < pending_max).then_some(())
    }
    /// ফেরত: to-তে লেনদেনের নাম
    async fn gateway(&self, f: &HashMap<String, String>) -> Option<Settled> {
        let amount = amount(f.get("amount")?)?;
        self.within(amount as f64).await?;
        let mut b = [0u8; 12];
        getrandom::fill(&mut b).ok()?;
        let tran = format!("BET420{}", b.iter().map(|b| format!("{b:02x}")).collect::<String>());
        let bonus = f.get("want_bonus").is_some_and(|v| v == "yes");
        self.tx
            .execute("INSERT INTO payment_requests (user_id, type, method, amount, status, want_bonus, gateway, gateway_tran_id) VALUES ($1, 'deposit', 'sslcommerz', $2::text::numeric, 'pending', $3, 'sslcommerz', $4)", &[&self.user, &amount.to_string(), &bonus, &tran])
            .await
            .noted()?;
        Some(Settled { to: tran, say: ("payment_generic_error", None), coins: false, after: None })
    }

    async fn deposit(&self, f: &HashMap<String, String>) -> Option<Settled> {
        let method = f.get("method").map(String::as_str).filter(|m| WALLETS.contains(m) || matches!(*m, "bank" | "crypto"))?;
        let amount = amount(f.get("amount")?)?;
        let id = trx(f.get("transaction_id")?)?;
        let from = sender(method, f.get("account_number")?)?;
        let bonus = f.get("want_bonus").is_some_and(|v| v == "yes");
        let channel: Option<i32> = match f.get("channel_id").map(String::as_str).unwrap_or("") {
            "" => None,
            c => Some(c.bytes().all(|b| b.is_ascii_digit()).then(|| c.parse().ok()).flatten()?),
        };
        self.within(amount as f64).await?;

        // একই TrxID একসাথে এলে একটার পর একটা; এক TrxID একবারই গোনা, মোট ৩ বার জমা (বাতিলের পর)
        let key = id.to_uppercase();
        self.tx.execute("SELECT pg_advisory_xact_lock(hashtext($1))", &[&format!("deposit_trx:{key}")]).await.noted()?;
        let r = self
            .tx
            .query_one(
                "SELECT EXISTS (SELECT 1 FROM payment_requests WHERE type = 'deposit' AND trx_key = $1 AND (user_id IS DISTINCT FROM $2 OR status NOT IN ('rejected', 'cancelled'))),
                        (SELECT COUNT(*) FROM payment_requests WHERE type = 'deposit' AND trx_key = $1)",
                &[&key, &self.user],
            )
            .await
            .noted()?;
        (!r.try_get::<_, bool>(0).noted()? && r.try_get::<_, i64>(1).noted()? < 3).then_some(())?;
        let new: i32 = self
            .tx
            .query_one(
                "INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, account_number, status, want_bonus, channel_id)
                 VALUES ($1, 'deposit', $2::text, $3::text::numeric, $4, $5, 'pending', $6, (SELECT id FROM payment_channels WHERE id = $7 AND method = $2::text AND active = true)) RETURNING id",
                &[&self.user, &method, &amount.to_string(), &id, &from, &bonus, &channel],
            )
            .await
            .noted()?
            .try_get(0)
            .noted()?;
        Some(Settled { to: "/payment/history".into(), say: ("payment_deposit_request_sent", None), coins: false, after: Some(("deposit", new)) })
    }

    /// `pin`: যে hash-এর সাথে PIN মিলেছে; এর মধ্যে PIN বদলে গেলে চলবে না
    async fn withdraw(&self, f: &HashMap<String, String>, pin: &str) -> Option<Settled> {
        let amount = amount(f.get("amount")?)? as f64;
        let wallet: i32 = f.get("wallet_id").filter(|w| (1..=9).contains(&w.len()) && w.bytes().all(|b| b.is_ascii_digit()))?.parse().ok()?;
        let s = settings(
            self.tx,
            &[
                "withdrawal_window_mode", "withdrawal_window_start", "withdrawal_window_end", "withdrawal_window_timezone", "post_reset_hold_hours", "kyc_required_for_withdrawal", "min_withdraw",
                "max_withdraw_per_request", "max_withdraw_per_day", "commission_enforcement_enabled", "withdraw_commission_percent",
            ],
        )
        .await?;
        // সময়: "auto" হলে বন্ধ সময়ের বাইরে। সেটিং অস্বাভাবিক হলে Node ঠিক করে।
        match set(&s, "withdrawal_window_mode").unwrap_or("auto") {
            "open" => {}
            "auto" => {
                let tz = set(&s, "withdrawal_window_timezone").unwrap_or("Asia/Dhaka");
                let now: String = self.tx.query_one("SELECT to_char(NOW() AT TIME ZONE $1::text, 'HH24:MI')", &[&tz]).await.noted()?.try_get(0).noted()?;
                let (start, end) = (clock(set(&s, "withdrawal_window_start").unwrap_or("23:00"))?, clock(set(&s, "withdrawal_window_end").unwrap_or("07:00"))?);
                (!closed(clock(&now)?, start, end)).then_some(())?;
            }
            _ => return None,
        }
        matches!(set(&s, "post_reset_hold_hours").map(js::trim), None | Some("" | "0")).then_some(())?;
        let cap = |k: &str| set(&s, k).map(js::number).filter(|n| n.is_finite() && *n > 0.0);
        let (per_request, per_day) = (cap("max_withdraw_per_request")?, cap("max_withdraw_per_day")?);
        (amount >= limit(&s, "min_withdraw", (1, 10_000_000, 2), 200.0) && amount <= per_request).then_some(())?;

        // এই লকে একই ইউজারের সব উইথড্র একটার পর একটা: দৈনিক সীমা ও টার্নওভার পাশ কাটানো যায় না
        let me = self
            .tx
            .query_opt(
                "SELECT 1 FROM users WHERE id = $1 AND withdraw_pin_hash = $2 AND COALESCE(withdraw_pin_locked_until <= NOW(), true) AND (COALESCE(email, '') = '' OR email_verified) FOR UPDATE",
                &[&self.user, &pin],
            )
            .await
            .noted()?;
        me?;
        if set(&s, "kyc_required_for_withdrawal") == Some("1") {
            let last = self.tx.query_opt("SELECT status = 'approved' FROM kyc_requests WHERE user_id = $1 ORDER BY created_at DESC LIMIT 1", &[&self.user]).await.noted()??;
            (last.try_get::<_, Option<bool>>(0).noted()? == Some(true)).then_some(())?;
        }
        // টাকা যায় শুধু সেভ করা অ্যাকাউন্টে; ফর্ম থেকে শুধু তার id
        let card = self.tx.query_opt("SELECT COALESCE(bank_name, ''), account_number, wallet_kind FROM bank_cards WHERE id = $1 AND user_id = $2 FOR SHARE", &[&wallet, &self.user]).await.noted()??;
        let method = payout(card.try_get::<_, &str>(2).noted()?, card.try_get::<_, &str>(0).noted()?);
        let r = self
            .tx
            .query_one(
                "SELECT (SELECT SUM(amount) FROM payment_requests WHERE user_id = $1 AND type = 'withdraw' AND status IN ('pending', 'approved')
                          AND created_at AT TIME ZONE current_setting('TimeZone') >= (NOW() AT TIME ZONE $2::text)::date::timestamp AT TIME ZONE $2::text)::text,
                        EXISTS (SELECT 1 FROM deposit_turnovers WHERE user_id = $1 AND status = 'active')",
                &[&self.user, &self.tz],
            )
            .await
            .noted()?;
        // কোনো চালু টার্নওভার থাকলে (মেয়াদ শেষ হওয়াও) Node: সে মেয়াদ দেখে, কাটে ও বাকি জানায়
        (numeric(&r, 0)? + amount <= per_day && !r.try_get::<_, bool>(1).noted()?).then_some(())?;
        self.take(amount).await?;
        let percent = match set(&s, "commission_enforcement_enabled") {
            Some("true") => limit(&s, "withdraw_commission_percent", (0, 100, 2), 0.0),
            _ => 0.0,
        };
        let new: i32 = self
            .tx
            .query_one(
                "INSERT INTO payment_requests (user_id, type, method, amount, account_number, status, fee_amount) VALUES ($1, 'withdraw', $2, $3::text::numeric, $4, 'pending', $5::text::numeric) RETURNING id",
                &[&self.user, &method, &js::num_str(amount), &card.try_get::<_, Option<&str>>(1).noted()?, &js::num_str(money::money_fee(amount, percent))],
            )
            .await
            .noted()?
            .try_get(0)
            .noted()?;
        self.ledger(amount, "withdraw_request", &format!("উইথড্র রিকোয়েস্ট (#{new})")).await?;
        self.tx.execute("UPDATE users SET withdraw_pin_failed_attempts = 0, withdraw_pin_locked_until = NULL WHERE id = $1", &[&self.user]).await.noted()?;
        Some(Settled { to: "/payment/history".into(), say: ("payment_withdraw_request_sent", None), coins: true, after: Some(("withdraw", new)) })
    }

    async fn cancel(&self, id: i32) -> Option<Settled> {
        let n = self
            .tx
            .execute(
                "UPDATE payment_requests SET status = 'cancelled', updated_at = NOW() WHERE id = $1 AND user_id = $2 AND type = 'deposit' AND status = 'pending' AND COALESCE(gateway, '') = '' AND COALESCE(gateway_tran_id, '') = ''",
                &[&id, &self.user],
            )
            .await
            .noted()?;
        (n == 1).then(|| Settled { to: "/payment/history".into(), say: ("payment_deposit_cancelled", None), coins: false, after: None })
    }

    async fn join(&self, id: i32) -> Option<Settled> {
        let t = self
            .tx
            .query_opt(
                "SELECT COALESCE(NULLIF(name, ''), 'টুর্নামেন্ট'), COALESCE(entry_fee, 0), COALESCE(max_participants, 0),
                        COALESCE(status, '') IN ('completed', 'cancelled') OR COALESCE(end_date < NOW() AT TIME ZONE 'UTC', false) OR COALESCE(start_date < NOW() AT TIME ZONE 'UTC', false)
                   FROM tournaments WHERE id = $1 FOR UPDATE",
                &[&id],
            )
            .await
            .noted()??;
        let (name, fee, max): (String, i32, i32) = (t.try_get(0).noted()?, t.try_get(1).noted()?, t.try_get(2).noted()?);
        let r = self
            .tx
            .query_one("SELECT COUNT(*), COALESCE(BOOL_OR(user_id = $2), false) FROM tournament_participants WHERE tournament_id = $1", &[&id, &self.user])
            .await
            .noted()?;
        let full = max > 0 && r.try_get::<_, i64>(0).noted()? >= i64::from(max);
        (!t.try_get::<_, bool>(3).noted()? && !full && !r.try_get::<_, bool>(1).noted()?).then_some(())?;
        if fee > 0 {
            self.take(fee.into()).await?;
            self.ledger(fee.into(), "tournament_entry", "Joined tournament").await?;
        }
        // বাতিল হলে ঠিক এই অঙ্কই ফেরত যায়; অ্যাডমিন পরে ফি বদলাতে পারে
        self.tx.execute("INSERT INTO tournament_participants (tournament_id, user_id, points, entry_fee_paid, joined_at) VALUES ($1, $2, 0, $3::int, NOW())", &[&id, &self.user, &fee.max(0)]).await.noted()?;
        Some(Settled { to: format!("/tournaments/{id}"), say: ("tournaments_joined", Some(name)), coins: fee > 0, after: None })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!([Pay::find("/payment/deposit/7/cancel"), Pay::find("/tournaments/3/join"), Pay::find("/payment/withdraw")], [Some(Pay::Cancel(7)), Some(Pay::Join(3)), Some(Pay::Withdraw)]);
        for bad in ["/payment/deposit/07/cancel", "/payment/deposit/x/cancel", "/payment/deposit/methods", "/tournaments/-1/join", "/tournaments/join", "/payment/deposit/", "/tournaments/1/join/"] {
            assert_eq!(Pay::find(bad), None, "{bad}");
        }
    }

    #[test]
    fn amounts() {
        assert_eq!(["500", " 500 ", "500.00", "10000000"].map(amount), [Some(500), Some(500), Some(500), Some(10_000_000)]);
        for bad in ["", "0", "-5", "5.50", "1e3", "10000001", "5.", ".5", "৫০০", "+5", "5 0"] {
            assert_eq!(amount(bad), None, "{bad}");
        }
    }

    #[test]
    fn numbers_and_references() {
        assert_eq!(sender("bkash", "+880 1712-345678").as_deref(), Some("01712345678"));
        assert_eq!(sender("nagad", "017123456789").as_deref(), Some("017123456789"));
        assert_eq!([sender("bkash", "0171234567"), sender("rocket", "01212345678"), sender("bank", "ab"), sender("bank", "-abcd")], [None, None, None, None]);
        assert_eq!(sender("bank", "DBBL 123.45/6").as_deref(), Some("DBBL 123.45/6"));
        assert_eq!([trx(" 8AB_c-1 "), trx("abc"), trx("-abcd"), trx("ab cd")], [Some("8AB_c-1"), None, None, None]);
        assert_eq!([payout("crypto", "bKash"), payout("ewallet", "My bKash"), payout("ewallet", "DBBL")], ["crypto", "bkash", "bank"]);
    }

    #[test]
    fn closing_hours() {
        let at = |s: &str| clock(s).unwrap();
        assert!(closed(at("23:00"), at("23:00"), at("7:00")) && closed(at("06:59"), at("23:00"), at("07:00")) && !closed(at("07:00"), at("23:00"), at("07:00")) && !closed(at("22:59"), at("23:00"), at("07:00")));
        assert!(closed(at("12:00"), at("10:00"), at("13:00")) && !closed(at("13:00"), at("10:00"), at("13:00")) && !closed(0, 60, 60));
        assert_eq!([clock("24:00"), clock("7:5"), clock("x"), clock("007:00")], [None, None, None, None]);
    }
}
