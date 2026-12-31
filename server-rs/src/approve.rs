//! ডিপোজিট ও উইথড্র অনুমোদন বা বাতিল, একটা বা একসাথে অনেক (routes/payment.js creditApprovedDeposit, approvePaymentRequestById, rejectPaymentRequestById)।
//!
//! প্রতিটা অনুরোধ নিজের ট্রানজেকশনে, সারি লক করে; status = 'pending' না হলে কিছু হয় না, তাই একই ডিপোজিট দুবার জমা হয় না।
use hyper::http::request::Parts;
use hyper::Response;
use livo_core::{js, money};
use serde_json::{json, Value};
use std::net::IpAddr;
use tokio_postgres::{Client, Transaction};

use crate::db::Noted;
use crate::limits::{Who, USER};
use crate::reads::{agent_of, broken, Reads, Reply};
use crate::rewards::rule;
use crate::session::is_english;
use crate::Body;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Review {
    /// (অনুমোদন কি না, id)
    One(bool, i32),
    Many(bool),
}
impl Review {
    pub fn find(path: &str) -> Option<Review> {
        let rest = path.strip_prefix("/payment/admin/")?;
        // parseInt: "7x"-ও ৭; সংখ্যা না হলে ০, আর তখন "ভুল অনুরোধ"
        let id = |s: &str| (!s.is_empty() && !s.contains('/')).then(|| crate::reads::parse_int(s).and_then(|n| i32::try_from(n).ok()).unwrap_or(0).max(0));
        Some(match rest {
            "payments/bulk-approve" => Review::Many(true),
            "payments/bulk-reject" => Review::Many(false),
            r => match r.strip_prefix("approve/") {
                Some(s) => Review::One(true, id(s)?),
                None => Review::One(false, id(r.strip_prefix("reject/")?)?),
            },
        })
    }
    fn yes(self) -> bool {
        matches!(self, Review::One(true, _) | Review::Many(true))
    }
}

pub struct Asked {
    pub id: i32,
    pub user: i32,
    pub deposit: bool,
    pub method: String,
    /// NUMERIC লেখা, যেমন "500.00"
    pub amount: String,
    pub bonus: bool,
    pub key: String,
}
pub enum Outcome {
    /// ডিপোজিট কি না
    Done(bool),
    /// নেই বা আগেই মেটানো
    Stale,
}

pub struct Desk<'a> {
    pub tx: &'a Transaction<'a>,
    pub tz: &'a str,
}
impl Desk<'_> {
    async fn run(&self, sql: &str, args: &[&(dyn tokio_postgres::types::ToSql + Sync)]) -> Option<u64> {
        self.tx.execute(sql, args).await.noted()
    }
    async fn setting(&self, key: &str) -> Option<Option<String>> {
        Some(match self.tx.query_opt("SELECT value::text FROM site_settings WHERE key = $1", &[&key]).await.noted()? {
            Some(r) => r.try_get(0).noted()?,
            None => None,
        })
    }
    /// services/turnover.js loadConfig
    async fn config(&self, key: &str, path: &str, zero: bool) -> Option<f64> {
        self.setting(key).await?.map(|v| js::number(&v)).filter(|n| n.is_finite() && (*n > 0.0 || (zero && *n == 0.0))).or_else(|| rule(path))
    }
    pub async fn locked(&self, id: i32) -> Option<Option<Asked>> {
        let r = self
            .tx
            .query_opt("SELECT user_id, type::text, COALESCE(method, '')::text, amount::text, COALESCE(want_bonus, false), UPPER(TRIM(COALESCE(transaction_id, ''))), status = 'pending' FROM payment_requests WHERE id = $1 FOR UPDATE", &[&id])
            .await
            .noted()?;
        let Some(r) = r else { return Some(None) };
        if r.try_get::<_, Option<bool>>(6).noted()? != Some(true) {
            return Some(None);
        }
        let kind: String = r.try_get(1).noted()?;
        matches!(kind.as_str(), "deposit" | "withdraw").then_some(())?;
        Some(Some(Asked { id, user: r.try_get(0).noted()?, deposit: kind == "deposit", method: r.try_get(2).noted()?, amount: r.try_get(3).noted()?, bonus: r.try_get(4).noted()?, key: r.try_get(5).noted()? }))
    }
    async fn ledger(&self, a: &Asked, amount: &str, kind: &str, note: &str) -> Option<()> {
        self.run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::text::numeric, $3, $4)", &[&a.user, &amount, &kind, &format!("{note} (#{})", a.id)]).await.map(|_| ())
    }
    async fn coins(&self, a: &Asked, amount: &str) -> Option<()> {
        (self.run("UPDATE users SET coins = coins + $1::text::numeric WHERE id = $2", &[&amount, &a.user]).await? == 1).then_some(())
    }
    async fn tell(&self, a: &Asked, title: &str, message: &str, kind: &str) -> Option<i32> {
        self.tx.query_one("INSERT INTO notifications (user_id, title, message, type) VALUES ($1, $2, $3, $4) RETURNING id", &[&a.user, &title, &message, &kind]).await.noted()?.try_get(0).noted()
    }

    /// ফেরত: ইউজারকে পাঠানো বার্তার id
    pub async fn credit(&self, a: &Asked) -> Option<i32> {
        let amount: f64 = a.amount.parse().ok()?;
        let (mut bonus, mut fee) = (0.0, 0.0);
        if a.deposit {
            self.tx.query_one("SELECT id FROM users WHERE id = $1 FOR UPDATE", &[&a.user]).await.noted()?;
            self.coins(a, &a.amount).await?;
            self.ledger(a, &a.amount, "deposit", "ডিপোজিট অনুমোদন").await?;
            self.run("UPDATE users SET total_deposited = COALESCE(total_deposited, 0) + $1::text::numeric WHERE id = $2", &[&a.amount, &a.user]).await?;
            // কমিশন (ডিফল্ট ০) আলাদা সারিতে
            if self.setting("commission_enforcement_enabled").await?.as_deref() == Some("true") {
                let raw = self.setting("deposit_commission_percent").await?.unwrap_or_default();
                let percent = money::parse_number(&json!({ "raw": raw, "min": 0, "max": 100, "decimals": 2 })).as_f64().unwrap_or(0.0);
                fee = money::money_fee(amount, percent);
                if fee > 0.0 {
                    let minus = format!("-{}", js::num_str(fee));
                    self.coins(a, &minus).await?;
                    self.ledger(a, &minus, "deposit_fee", "ডিপোজিট কমিশন").await?;
                    self.run("UPDATE payment_requests SET fee_amount = $1::text::numeric WHERE id = $2", &[&js::num_str(fee), &a.id]).await?;
                }
            }
            if a.bonus {
                // ফেরত নেওয়া হলেও বোনাস পাওয়া ডিপোজিট গোনা হয়
                let r = self
                    .tx
                    .query_one(
                        "SELECT (SELECT COUNT(*) FROM payment_requests p WHERE p.user_id = $1 AND p.type = 'deposit' AND p.id <> $2
                                   AND (p.status = 'approved' OR (p.status = 'reversed' AND EXISTS (SELECT 1 FROM coin_transactions c WHERE c.user_id = p.user_id AND c.type = 'deposit_bonus' AND c.description = 'ডিপোজিট বোনাস (#' || p.id || ')')))),
                                EXTRACT(DOW FROM NOW() AT TIME ZONE $3::text) = 5",
                        &[&a.user, &a.id, &self.tz],
                    )
                    .await
                    .noted()?;
                let (before, friday): (i64, bool) = (r.try_get(0).noted()?, r.try_get(1).noted()?);
                bonus = money::money_deposit_bonus(amount, money::money_deposit_bonus_percent(before as f64, f64::from(u8::from(friday))));
                if bonus > 0.0 {
                    self.coins(a, &js::num_str(bonus)).await?;
                    self.ledger(a, &js::num_str(bonus), "deposit_bonus", "ডিপোজিট বোনাস").await?;
                }
            } else {
                // বোনাস না নিলে প্রথম যোগ্য ডিপোজিটে একবার ফ্রি বেট
                let free = money::money_first_deposit_free_bet(amount);
                if free > 0.0 {
                    self.run(
                        "INSERT INTO free_bets (user_id, amount, reason, status) SELECT $1, $2::int, 'first_deposit', 'active' WHERE NOT EXISTS (SELECT 1 FROM free_bets WHERE user_id = $1 AND reason = 'first_deposit') ON CONFLICT DO NOTHING",
                        &[&a.user, &(free as i32)],
                    )
                    .await?;
                }
            }
            self.turnover(a, amount, bonus).await?;
            // মেলা SMS আর কোনো ডিপোজিটে লাগে না (smsDeposit/match.js markUsedOnApprove)
            if ["bkash", "nagad", "rocket", "upay"].contains(&a.method.as_str()) && !a.key.is_empty() {
                // সীমিত ডাটাবেস ইউজারে sms_* টেবিল শুধু নির্দিষ্ট কাজের জন্য খোলে (services/rowSecurity.js)
                self.run("SELECT set_config('app.scope', 'staff', true)", &[]).await?;
                self.run("UPDATE sms_records SET status = 'used', matched_request_id = $1, matched_user_id = $2 WHERE provider = $3 AND trx_key = $4 AND kind = 'in' AND matched_request_id IS NULL", &[&a.id, &a.user, &a.method, &a.key]).await?;
            }
        }
        self.run("UPDATE payment_requests SET status = 'approved', updated_at = NOW() WHERE id = $1", &[&a.id]).await?;
        let text = match (a.deposit, bonus > 0.0) {
            (false, _) => format!("আপনার {} টাকার উইথড্র অনুমোদন হয়েছে!", a.amount),
            (true, true) => format!("আপনার {} টাকার ডিপোজিট + {} বোনাস যোগ হয়েছে! (টার্নওভার প্রযোজ্য)", a.amount, js::num_str(bonus)),
            (true, false) => format!("আপনার {} টাকার ডিপোজিট অনুমোদন হয়েছে!", a.amount),
        };
        let text = if fee > 0.0 { format!("{text} (কমিশন {} টাকা কাটা হয়েছে)", js::num_str(fee)) } else { text };
        self.tell(a, "পেমেন্ট অনুমোদন", &text, "success").await
    }

    /// services/turnover.js createDepositTurnover
    async fn turnover(&self, a: &Asked, amount: f64, bonus: f64) -> Option<()> {
        let (deposit, bonus) = (money::money_turnover_part(amount), money::money_turnover_part(bonus));
        if deposit + bonus <= 0.0 {
            return Some(());
        }
        let on_bonus = self.config("turnover_multiplier", "/turnover/multiplier", false).await?;
        let on_deposit = self.config("turnover_no_bonus_multiplier", "/turnover/noBonusMultiplier", false).await?;
        let hours = self.config("turnover_expiry_hours", "/turnover/expiryHours", true).await?;
        let required = money::money_turnover_required(deposit, bonus, on_deposit, on_bonus);
        let average = money::money_turnover_multiplier(required, deposit + bonus);
        self.run(
            "INSERT INTO deposit_turnovers (user_id, deposit_id, source, deposit_amount, bonus_amount, multiplier, required, status, expires_at)
             VALUES ($1, $2, 'deposit', $3::text::numeric, $4::text::numeric, $5::text::numeric, $6::text::numeric, 'active', CASE WHEN $7::float8 > 0 THEN NOW() + $7::float8 * INTERVAL '1 hour' END)
             ON CONFLICT (deposit_id) WHERE deposit_id IS NOT NULL DO NOTHING",
            &[&a.user, &a.id, &js::num_str(deposit), &js::num_str(bonus), &js::num_str(average), &js::num_str(required), &hours],
        )
        .await
        .map(|_| ())
    }

    /// উইথড্র বাতিল হলে কাটা টাকা ফেরত; ডিপোজিট বাতিলে টাকা নড়ে না
    pub async fn refuse(&self, a: &Asked) -> Option<i32> {
        if !a.deposit {
            self.coins(a, &a.amount).await?;
            self.ledger(a, &a.amount, "withdraw_refund", "উইথড্র বাতিল, ফেরত").await?;
        }
        self.run("UPDATE payment_requests SET status = 'rejected', updated_at = NOW() WHERE id = $1", &[&a.id]).await?;
        self.tell(a, "পেমেন্ট বাতিল", &format!("আপনার {} টাকার রিকোয়েস্ট বাতিল হয়েছে।", a.amount), "error").await
    }
}

/// None = কিছুই হয়নি (ভুল হলে ট্রানজেকশন বাতিল)। Err = COMMIT-এর ফল জানা যায়নি।
async fn review(db: &mut Client, tz: &str, yes: bool, id: i32) -> Option<Result<Outcome, ()>> {
    let tx = db.transaction().await.noted()?;
    let desk = Desk { tx: &tx, tz };
    let Some(a) = desk.locked(id).await? else { return Some(Ok(Outcome::Stale)) };
    if yes {
        desk.credit(&a).await?;
    } else {
        desk.refuse(&a).await?;
    }
    Some(match tx.commit().await.noted() {
        Some(()) => Ok(Outcome::Done(a.deposit)),
        None => Err(()),
    })
}

impl Reads {
    /// দ্বিতীয় মান: after.rs-এর কাজ (রেফারেল, অডিট খাতা)
    pub async fn review(&self, what: Review, req: &Parts, body: &[u8], ip: IpAddr) -> Option<(Response<Body>, Value)> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let origin = self.same_origin(h)?;
        let f = crate::desk::Fields::read(text("content-type")?, body)?;
        let reason = f.raw("reason").as_str();
        let given = match f.raw("ids") {
            Value::Array(list) => list.clone(),
            Value::Null => Vec::new(),
            v => vec![v.clone()],
        };
        let mut ids: Vec<i32> = Vec::new();
        for v in &given {
            let n = crate::reads::parse_int(&js::string(v)).and_then(|n| i32::try_from(n).ok()).filter(|n| *n > 0);
            ids.extend(n.filter(|n| !ids.contains(n)));
        }
        let mut db = self.db.get().await?;
        let admin = self.staff(h, &db, if what.yes() { "payments_approve" } else { "payments_reject" }).await?;
        let user = admin.session.user.as_ref()?;
        let given = f.text("_csrf").filter(|t| !t.is_empty()).unwrap_or(text("x-csrf-token")?);
        (self.sessions.csrf_ok(&admin.session, given) && admin.confirmed).then_some(())?;
        let texts = self.texts.get(is_english(Some(&admin.session), h))?;
        let quota = (&USER, self.general.hit(Who::User(user.id), &USER)?);

        let mut tell = json!({ "kind": "reviewed", "approve": what.yes(), "admin": user.id, "username": user.raw["username"], "reason": reason, "ip": ip.to_string(), "ua": agent_of(h) });
        let accept = text("accept")?;
        let (reply, flash) = match what {
            Review::One(yes, id) => {
                let asked_json = accept.contains("application/json") && !accept.contains("text/html");
                let r = if id > 0 { review(&mut db, &self.business_tz, yes, id).await } else { None };
                let encoding = crate::assets::accepted(h).unwrap_or(None);
                if matches!(r, None | Some(Ok(Outcome::Stale))) {
                    const LOST: &str = "payment_request_not_found_or_processed";
                    let (reply, flash) = if id > 0 && asked_json {
                        let why = texts.get(if r.is_none() { "payment_generic_error" } else { LOST });
                        (Reply::json(json!({ "success": false, "error": why }).to_string().into()), None)
                    } else {
                        (Reply::found("/payment/admin/payments".into(), accept), Some(texts.get(if id > 0 { LOST } else { "payment_invalid_request_id" })))
                    };
                    self.sessions.remember_admin(&admin, flash.as_deref().map(|m| ("error", m)), &db).await;
                    return Some((self.reply(h, Reply { origin, cache: None, ..reply }, encoding, Some(&admin.session), quota)?, Value::Null));
                }
                let r = r?;
                let (good, tab) = match r {
                    Ok(Outcome::Done(deposit)) => (true, if deposit { "?tab=deposit" } else { "?tab=withdraw" }),
                    Ok(Outcome::Stale) => return None,
                    Err(()) => (false, ""),
                };
                tell["done"] = json!([id]);
                tell["sure"] = good.into();
                let say = texts.get(if !good { "payment_generic_error" } else if yes { "payment_approved" } else { "payment_rejected" });
                if asked_json {
                    (Reply::json(if good { json!({ "success": true, "message": say }) } else { json!({ "success": false, "error": say }) }.to_string().into()), None)
                } else {
                    (Reply::found(format!("/payment/admin/payments{tab}"), accept), Some((if good && yes { "success" } else { "error" }, say)))
                }
            }
            Review::Many(_) if ids.is_empty() || ids.len() > 100 => {
                let why = texts.get(if ids.is_empty() { "payment_no_ids_selected" } else { "payment_bulk_limit" });
                let reply = Reply { origin, cache: None, status: hyper::StatusCode::BAD_REQUEST, ..Reply::json(json!({ "success": false, "error": why }).to_string().into()) };
                self.sessions.remember_admin(&admin, None, &db).await;
                return Some((self.reply(h, reply, crate::assets::accepted(h).unwrap_or(None), Some(&admin.session), quota)?, Value::Null));
            }
            Review::Many(yes) => {
                let mut results = Vec::new();
                let mut done = Vec::new();
                for id in &ids {
                    // একটার ভুলে বাকিগুলো থামে না
                    let good = matches!(review(&mut db, &self.business_tz, yes, *id).await, Some(Ok(Outcome::Done(_))));
                    results.push(json!({ "id": id, "success": good }));
                    if good {
                        done.push(*id);
                    }
                }
                let failed = ids.len() - done.len();
                let body = json!({ "success": true, "total": ids.len(), "succeeded": done.len(), "failed": failed, "results": results });
                tell["bulk"] = json!({ "ids": ids, "succeeded": done.len(), "failed": failed });
                tell["done"] = json!(done);
                tell["sure"] = true.into();
                (Reply::json(body.to_string().into()), None)
            }
        };
        self.sessions.remember_admin(&admin, flash.as_ref().map(|(k, m)| (*k, m.as_str())), &db).await;
        let encoding = crate::assets::accepted(h).unwrap_or(None);
        Some((self.reply(h, Reply { origin, cache: None, ..reply }, encoding, Some(&admin.session), quota).unwrap_or_else(broken), tell))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!((Review::find("/payment/admin/approve/7"), Review::find("/payment/admin/reject/7")), (Some(Review::One(true, 7)), Some(Review::One(false, 7))));
        assert_eq!((Review::find("/payment/admin/payments/bulk-approve"), Review::find("/payment/admin/payments/bulk-reject")), (Some(Review::Many(true)), Some(Review::Many(false))));
        for bad in ["/payment/admin/approve/", "/payment/approve/7"] {
            assert_eq!(Review::find(bad), None, "{bad}");
        }
    }
}
