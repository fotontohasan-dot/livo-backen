//! পুরস্কারের অবস্থা: কোনটা কত, পাওয়া যায় কি না, নেওয়া হয়েছে কি না। শুধু পড়ে।
//!
//! টাকার সূত্র ও সংখ্যা native/src/money.rs ও native/data/money.json থেকে, Node-ও সেগুলোই ব্যবহার করে।
//! দিন, সপ্তাহ ও মাস ব্যবসায়িক টাইমজোনে (utils/businessTime.js); হিসাবটা ডাটাবেস করে, `tz` তার নাম।
use crate::db::Noted;
use livo_core::money;
use serde_json::{json, Value};
use std::sync::OnceLock;
use tokio_postgres::{GenericClient, Row};

pub fn rules() -> &'static Value {
    static R: OnceLock<Value> = OnceLock::new();
    R.get_or_init(|| money::constants(&Value::Null))
}
pub fn rule(path: &str) -> Option<f64> {
    rules().pointer(path)?.as_f64()
}

/// JS-এর মতো সংখ্যা: পূর্ণ হলে দশমিক ছাড়া
pub fn number(n: f64) -> Option<Value> {
    (n.is_finite() && n.abs() < 9e15).then(|| if n.fract() == 0.0 { (n as i64).into() } else { n.into() })
}
/// NUMERIC ::text হিসেবে আসে; NULL = 0
pub fn numeric(r: &Row, i: usize) -> Option<f64> {
    r.try_get::<_, Option<String>>(i).noted()?.map_or(Some(0.0), |s| s.parse().ok())
}
fn flag(r: &Row, i: usize) -> Option<bool> {
    r.try_get::<_, Option<bool>>(i).noted().map(|b| b.unwrap_or(false))
}

/// আজকের একবারের জিনিসগুলো, এক ক্যোয়ারিতে
pub struct Today {
    /// অন্তত একটা অনুমোদিত ডিপোজিট আছে (depositGate.js hasApprovedDeposit)
    pub has_deposit: bool,
    pub deposit_today: bool,
    pub spun: bool,
    pub red_packet: bool,
    pub golden_egg: bool,
}
impl Today {
    pub fn can_spin(&self) -> bool {
        !self.spun && self.deposit_today
    }
}
pub async fn today(db: &impl GenericClient, user: i32, tz: &str) -> Option<Today> {
    let r = db
        .query_one(
            "WITH d AS (SELECT (NOW() AT TIME ZONE $2::text)::date AS today)
             SELECT EXISTS (SELECT 1 FROM payment_requests WHERE user_id = $1 AND type = 'deposit' AND status = 'approved'),
                    EXISTS (SELECT 1 FROM payment_requests, d WHERE user_id = $1 AND type = 'deposit' AND status = 'approved'
                             AND ((updated_at AT TIME ZONE current_setting('TimeZone')) AT TIME ZONE $2::text)::date = today),
                    EXISTS (SELECT 1 FROM wheel_spins, d WHERE user_id = $1 AND spin_date = today),
                    EXISTS (SELECT 1 FROM daily_rewards, d WHERE user_id = $1 AND reward_type = 'red_packet' AND claim_date = today),
                    EXISTS (SELECT 1 FROM daily_rewards, d WHERE user_id = $1 AND reward_type = 'golden_egg' AND claim_date = today)",
            &[&user, &tz],
        )
        .await
        .noted()?;
    let b = |i| flag(&r, i);
    Some(Today { has_deposit: b(0)?, deposit_today: b(1)?, spun: b(2)?, red_packet: b(3)?, golden_egg: b(4)? })
}

/// দিন, সপ্তাহ (সোমবার) ও মাস শেষ হতে বাকি সেকেন্ড (routes/profile.js modalResets)
pub struct Resets {
    pub day: i32,
    pub week: i32,
    pub month: i32,
}
pub async fn resets(db: &impl GenericClient, tz: &str) -> Option<Resets> {
    let r = db
        .query_one(
            "WITH n AS (SELECT now() AT TIME ZONE $1::text AS t)
             SELECT EXTRACT(EPOCH FROM (date_trunc('day', t) + interval '1 day' - t))::int,
                    EXTRACT(EPOCH FROM (date_trunc('week', t) + interval '1 week' - t))::int,
                    EXTRACT(EPOCH FROM (date_trunc('month', t) + interval '1 month' - t))::int FROM n",
            &[&tz],
        )
        .await
        .noted()?;
    let n = |i: usize| r.try_get::<_, i32>(i).noted().map(|v| v.max(0));
    Some(Resets { day: n(0)?, week: n(1)?, month: n(2)? })
}

/// স্পোর্টসের বাজি ও জয় সেটেলের দিন ধরে (cashback.js sportsTotals): আজ থেকে `from` দিন আগের শুরু থেকে `to` দিন আগের শেষ পর্যন্ত
pub async fn sports_totals(db: &impl GenericClient, user: i32, tz: &str, from: i32, to: i32) -> Option<(f64, f64)> {
    let r = db
        .query_one(
            "WITH n AS (SELECT (NOW() AT TIME ZONE $2::text)::date AS today),
                  d AS (SELECT (today - $3::int)::timestamp AT TIME ZONE $2::text AS a, (today - $4::int + 1)::timestamp AT TIME ZONE $2::text AS b FROM n),
                  s AS (SELECT COALESCE(SUM(CASE WHEN bet_type = 'lay' THEN liability ELSE stake END), 0) AS staked,
                               COALESCE(SUM(CASE WHEN status = 'won' THEN CASE WHEN potential_payout > 0 THEN potential_payout WHEN bet_type = 'lay' THEN stake + liability ELSE stake * odd END ELSE 0 END), 0) AS won
                          FROM bets, d WHERE user_id = $1 AND COALESCE(is_demo, false) = false AND status IN ('won', 'lost') AND settled_at >= a AND settled_at < b),
                  c AS (SELECT COALESCE(SUM(stake), 0) AS staked, COALESCE(SUM(CASE WHEN status = 'won' THEN potential_win ELSE 0 END), 0) AS won
                          FROM accumulators, d WHERE user_id = $1 AND status IN ('won', 'lost') AND settled_at >= a AND settled_at < b)
             SELECT s.staked::text, s.won::text, c.staked::text, c.won::text FROM s, c",
            &[&user, &tz, &from, &to],
        )
        .await
        .noted()?;
    let n = |i| numeric(&r, i);
    Some((n(0)? + n(2)?, n(1)? + n(3)?))
}

pub struct Cashback {
    pub key: &'static str,
    pub label: &'static str,
    pub amount: f64,
    pub available: bool,
    pub claimed: bool,
    pub net_loss: f64,
}
pub const CATEGORIES: [(&str, &str); 3] = [("sports", "স্পোর্টস"), ("casino", "ক্যাসিনো"), ("live", "লাইভ ডিলার")];
/// গতকালের ক্যাশব্যাক (cashback.js getCashbackStatus)
pub async fn cashback(db: &impl GenericClient, user: i32, tz: &str) -> Option<Vec<Cashback>> {
    let rows = db
        .query(
            "SELECT category::text, total_bet::text, total_win::text, cashback_claimed FROM daily_losses
              WHERE user_id = $1 AND loss_date = (NOW() AT TIME ZONE $2::text)::date - 1",
            &[&user, &tz],
        )
        .await
        .noted()?;
    let sports = sports_totals(db, user, tz, 1, 1).await?;
    let min = rule("/cashback/min")?;
    CATEGORIES
        .into_iter()
        .map(|(key, label)| {
            let row = rows.iter().find(|r| r.try_get::<_, &str>(0).is_ok_and(|c| c == key));
            let claimed = match row {
                Some(r) => flag(r, 3)?,
                None => false,
            };
            let (bet, win) = match row {
                _ if key == "sports" => sports,
                Some(r) => (numeric(r, 1)?, numeric(r, 2)?),
                None => (0.0, 0.0),
            };
            let loss = bet - win;
            let amount = money::money_daily_cashback(loss);
            Some(Cashback { key, label, amount, available: amount >= min && !claimed, claimed, net_loss: loss.max(0.0) })
        })
        .collect()
}

pub struct Weekly {
    pub net_loss: f64,
    pub amount: f64,
    pub available: bool,
    pub claimed: bool,
}
/// periodicReward.js getWeeklyStatus
pub async fn weekly(db: &impl GenericClient, user: i32, tz: &str) -> Option<Weekly> {
    let r = db
        .query_one(
            "WITH d AS (SELECT (NOW() AT TIME ZONE $2::text)::date AS today)
             SELECT (SELECT SUM(total_bet) FROM daily_losses, d WHERE user_id = $1 AND loss_date >= today - 7 AND category <> 'sports')::text,
                    (SELECT SUM(total_win) FROM daily_losses, d WHERE user_id = $1 AND loss_date >= today - 7 AND category <> 'sports')::text,
                    EXISTS (SELECT 1 FROM periodic_claims, d WHERE user_id = $1 AND claim_type = 'weekly' AND period_key = to_char(today, 'IYYY\"-W\"IW'))",
            &[&user, &tz],
        )
        .await
        .noted()?;
    let sports = sports_totals(db, user, tz, 7, 0).await?;
    let bet = numeric(&r, 0)? + sports.0;
    let loss = bet - (numeric(&r, 1)? + sports.1);
    let (amount, claimed) = (money::money_weekly_cashback(loss, bet), flag(&r, 2)?);
    Some(Weekly { net_loss: loss.max(0.0), amount, available: amount >= rule("/weekly/min")? && !claimed, claimed })
}

pub struct Monthly {
    pub turnover: f64,
    pub bonus: f64,
    pub available: bool,
    pub claimed: bool,
}
/// গত মাসের টার্নওভারে (periodicReward.js getMonthlyStatus)
pub async fn monthly(db: &impl GenericClient, user: i32, tz: &str) -> Option<Monthly> {
    let r = db
        .query_one(
            "WITH d AS (SELECT to_char(date_trunc('month', NOW() AT TIME ZONE $2::text) - interval '1 month', 'YYYY-MM') AS month)
             SELECT (SELECT SUM(total_bet) FROM daily_losses, d WHERE user_id = $1 AND to_char(loss_date, 'YYYY-MM') = month)::text,
                    EXISTS (SELECT 1 FROM periodic_claims, d WHERE user_id = $1 AND claim_type = 'monthly' AND period_key = month)",
            &[&user, &tz],
        )
        .await
        .noted()?;
    let (turnover, claimed) = (numeric(&r, 0)?, flag(&r, 1)?);
    let bonus = money::money_monthly_reward(turnover);
    Some(Monthly { turnover, bonus, available: bonus > 0.0 && !claimed, claimed })
}
/// প্রথম ধাপ, যেটা এখনো ছোঁয়া হয়নি
fn next_month_tier(turnover: f64) -> Option<Value> {
    let tiers = rules().pointer("/monthly/tiers")?.as_array()?;
    Some(tiers.iter().find(|t| t["min"].as_f64().is_some_and(|m| m > turnover)).map_or(Value::Null, |t| json!({ "min": t["min"], "bonus": t["bonus"] })))
}

pub struct Mission {
    id: i32,
    title: String,
    reward: i32,
    period: String,
    counts: String,
    target: f64,
    progress: f64,
    pub claimed: bool,
}
impl Mission {
    pub fn done(&self) -> bool {
        self.progress >= self.target
    }
    fn json(&self) -> Option<Value> {
        let progress = if self.progress > self.target { self.target } else { self.progress };
        Some(json!({ "id": self.id, "title": self.title, "reward": self.reward, "period": self.period, "target": number(self.target)?, "progress": number(progress)?, "done": self.done(), "claimed": self.claimed }))
    }
}
/// [দৈনিক, সাপ্তাহিক, বিশেষ] (missions.js getMissions)
pub async fn missions(db: &impl GenericClient, user: i32, tz: &str) -> Option<[Vec<Mission>; 3]> {
    let rows = db
        .query(
            "WITH n AS (SELECT (NOW() AT TIME ZONE $2::text)::date AS today),
                  d AS (SELECT today, date_trunc('week', today)::date AS monday FROM n)
             SELECT m.id, m.title, m.reward, m.period::text, m.target_value::text,
                    (SELECT CASE WHEN m.target_type = 'bet_count' THEN SUM(u.bet_count) ELSE SUM(u.turnover) END FROM user_missions u
                      WHERE u.user_id = $1 AND u.mission_date BETWEEN CASE m.period WHEN 'daily' THEN today WHEN 'weekly' THEN monday ELSE m.start_date END
                                                                  AND CASE m.period WHEN 'daily' THEN today WHEN 'weekly' THEN monday + 6 ELSE m.end_date END)::text,
                    CASE WHEN m.period = 'daily'
                         THEN EXISTS (SELECT 1 FROM user_missions u WHERE u.user_id = $1 AND u.mission_date = today AND m.id = ANY(u.claimed_ids))
                         ELSE EXISTS (SELECT 1 FROM mission_claims c WHERE c.user_id = $1 AND c.mission_id = m.id
                                       AND c.period_key = CASE WHEN m.period = 'weekly' THEN monday ELSE m.start_date END::text) END
                    , m.target_type::text
               FROM mission_defs m, d
              WHERE m.active = true AND (m.period IN ('daily', 'weekly') OR (m.period = 'special' AND today BETWEEN m.start_date AND m.end_date))
              ORDER BY m.reward ASC",
            &[&user, &tz],
        )
        .await
        .noted()?;
    let mut out: [Vec<Mission>; 3] = Default::default();
    for r in &rows {
        let period: String = r.try_get(3).noted()?;
        let at = match period.as_str() {
            "daily" => 0,
            "weekly" => 1,
            _ => 2,
        };
        out[at].push(Mission {
            id: r.try_get(0).noted()?,
            title: r.try_get(1).noted()?,
            reward: r.try_get(2).noted()?,
            period,
            counts: r.try_get(7).noted()?,
            target: numeric(r, 4)?,
            progress: numeric(r, 5)?,
            claimed: flag(r, 6)?,
        });
    }
    Some(out)
}

/// পাতার জন্য পুরো তালিকা (missions.js buildMission)
pub async fn missions_page(db: &impl GenericClient, user: i32, tz: &str) -> Option<Value> {
    let [daily, weekly, special] = missions(db, user, tz).await?;
    let list = |all: Vec<Mission>| {
        all.iter()
            .map(|m| {
                let mut v = m.json()?;
                v["targetType"] = m.counts.as_str().into();
                v["pct"] = number((m.progress / m.target * 100.0).floor().min(100.0))?;
                Some(v)
            })
            .collect::<Option<Vec<_>>>()
    };
    Some(json!({ "daily": list(daily)?, "weekly": list(weekly)?, "special": list(special)? }))
}

/// শেষ ৩০টা ফ্রি বেট: (id, টাকা, চালু) (freebet.js getAllFreeBets)
async fn free_bets(db: &impl GenericClient, user: i32) -> Option<Vec<(i32, i32, bool)>> {
    let rows = db.query("SELECT id, amount, COALESCE(status = 'active', false) FROM free_bets WHERE user_id = $1 ORDER BY created_at DESC LIMIT 30", &[&user]).await.noted()?;
    rows.iter().map(|r| Some((r.try_get(0).noted()?, r.try_get(1).noted()?, r.try_get(2).noted()?))).collect()
}

pub async fn wheel_status(db: &impl GenericClient, user: i32, tz: &str) -> Option<Value> {
    let t = today(db, user, tz).await?;
    let segments = rules().pointer("/wheel")?.as_array()?.iter().map(|s| s["prize"].clone()).collect::<Vec<_>>();
    Some(json!({ "ok": true, "segments": segments, "canSpin": t.can_spin(), "locked": !t.spun && !t.deposit_today, "spunToday": t.spun }))
}
/// চাকা থামার পরে পুরস্কারের অঙ্ক (wheel.js getTodayResult)
pub async fn wheel_result(db: &impl GenericClient, user: i32, tz: &str, say: &crate::texts::Texts) -> Option<Value> {
    let row = db.query_opt("SELECT prize FROM wheel_spins WHERE user_id = $1 AND spin_date = (NOW() AT TIME ZONE $2::text)::date", &[&user, &tz]).await.noted()?;
    let Some(row) = row else {
        return Some(json!({ "success": false, "message": say.get("profile_no_spin_today") }));
    };
    let prize: i32 = row.try_get(0).noted()?;
    let message = if prize > 0 { say.with("reward_coins_won", prize) } else { say.get("wheel_no_prize") };
    Some(json!({ "success": true, "prize": prize, "message": message }))
}
/// আজকের বাজির ধাপ (dailyReward.js getTodayReward)
pub async fn daily_turnover(db: &impl GenericClient, user: i32, tz: &str) -> Option<Value> {
    let row = db
        .query_opt("SELECT sports_turnover::text, claimed, COALESCE(claimed_amount, 0) FROM user_daily_rewards WHERE user_id = $1 AND reward_date = (NOW() AT TIME ZONE $2::text)::date", &[&user, &tz])
        .await
        .noted()?;
    let (turnover, claimed, amount) = match &row {
        Some(r) => (numeric(r, 0)?, flag(r, 1)?, r.try_get::<_, i32>(2).noted()?),
        None => (0.0, false, 0),
    };
    let tiers = db.query("SELECT t.min_turnover::text, t.bonus_amount FROM daily_reward_tiers t ORDER BY t.min_turnover ASC", &[]).await.noted()?;
    let tiers = tiers.iter().map(|r| Some((numeric(r, 0)?, r.try_get::<_, i32>(1).noted()?))).collect::<Option<Vec<_>>>()?;
    let show = |t: Option<&(f64, i32)>| t.map_or(Some(Value::Null), |t| Some(json!({ "min": number(t.0)?, "bonus": t.1 })));
    Some(json!({
        "ok": true, "depositOk": today(db, user, tz).await?.has_deposit, "turnover": number(turnover)?, "claimed": claimed, "claimedAmount": amount,
        "currentTier": show(tiers.iter().rev().find(|t| t.0 <= turnover))?, "nextTier": show(tiers.iter().find(|t| t.0 > turnover))?
    }))
}

// ==================== মোডালের উত্তর (routes/profile.js modalRoute) ====================

pub async fn cashback_modal(db: &impl GenericClient, user: i32, tz: &str) -> Option<Value> {
    let categories = cashback(db, user, tz)
        .await?
        .iter()
        .map(|c| Some(json!({ "key": c.key, "label": c.label, "amount": number(c.amount)?, "available": c.available, "claimed": c.claimed, "netLoss": number(c.net_loss)? })))
        .collect::<Option<Vec<_>>>()?;
    Some(json!({ "ok": true, "secondsLeft": resets(db, tz).await?.day, "categories": categories }))
}

pub async fn periodic_modal(db: &impl GenericClient, user: i32, tz: &str) -> Option<Value> {
    let (w, m, left, t) = (weekly(db, user, tz).await?, monthly(db, user, tz).await?, resets(db, tz).await?, today(db, user, tz).await?);
    Some(json!({
        "ok": true, "depositOk": t.has_deposit,
        "weekly": { "amount": number(w.amount)?, "netLoss": number(w.net_loss)?, "available": w.available, "claimed": w.claimed, "secondsLeft": left.week },
        "monthly": { "turnover": number(m.turnover)?, "bonus": number(m.bonus)?, "available": m.available, "claimed": m.claimed, "nextTier": next_month_tier(m.turnover)?, "secondsLeft": left.month }
    }))
}

pub async fn missions_modal(db: &impl GenericClient, user: i32, tz: &str) -> Option<Value> {
    let m = missions(db, user, tz).await?;
    let list = |i: usize| m[i].iter().map(Mission::json).collect::<Option<Vec<_>>>();
    let (left, t) = (resets(db, tz).await?, today(db, user, tz).await?);
    Some(json!({ "ok": true, "depositOk": t.has_deposit, "secondsLeft": left.day, "daily": list(0)?, "weekly": list(1)?, "special": list(2)? }))
}

pub async fn free_bet_modal(db: &impl GenericClient, user: i32) -> Option<Value> {
    let all = free_bets(db, user).await?;
    let active: Vec<Value> = all.iter().filter(|f| f.2).map(|f| json!({ "id": f.0, "amount": f.1 })).collect();
    let used = all.len() - active.len();
    Some(json!({ "ok": true, "active": active, "usedCount": used }))
}

/// services/contest.js PRIZES
pub const PRIZES: [&str; 5] = ["৫,০০০ টাকা / স্মার্টফোন", "৩,০০০ টাকা", "২,০০০ টাকা", "১,০০০ টাকা", "৫০০ টাকা"];
const MONTHS: [&str; 12] = ["জানুয়ারি", "ফেব্রুয়ারি", "মার্চ", "এপ্রিল", "মে", "জুন", "জুলাই", "আগস্ট", "সেপ্টেম্বর", "অক্টোবর", "নভেম্বর", "ডিসেম্বর"];
/// "2026-12" → "ডিসেম্বর ২০২৬" (businessTime.js monthLabelBn)
pub fn month_label(key: &str) -> Option<String> {
    let (y, m) = key.split_once('-')?;
    let year: String = y.chars().map(|c| c.to_digit(10).and_then(|d| char::from_u32(0x09E6 + d))).collect::<Option<_>>()?;
    Some(format!("{} {year}", MONTHS.get(m.parse::<usize>().ok()?.checked_sub(1)?)?))
}
pub async fn contest_modal(db: &impl GenericClient, user: i32, tz: &str) -> Option<Value> {
    const MONTH: &str = "to_char(((rf.created_at AT TIME ZONE current_setting('TimeZone')) AT TIME ZONE $1::text), 'YYYY-MM') = to_char(NOW() AT TIME ZONE $1::text, 'YYYY-MM')";
    let sql = format!("SELECT u.id, u.username::text, COUNT(rf.id) FROM referrals rf JOIN users u ON rf.referrer_id = u.id WHERE {MONTH} GROUP BY u.id, u.username ORDER BY COUNT(rf.id) DESC, u.id ASC LIMIT 20");
    let rows = db.query(&sql, &[&tz]).await.noted()?;
    let leaders = rows
        .iter()
        .enumerate()
        .map(|(i, r)| Some((i + 1, r.try_get::<_, i32>(0).noted()? == user, r.try_get::<_, Option<String>>(1).noted()?, r.try_get::<_, i64>(2).noted()?)))
        .collect::<Option<Vec<_>>>()?;
    let me = match leaders.iter().find(|l| l.1) {
        Some(l) => json!({ "rank": l.0, "referrals": l.3 }),
        None => {
            let sql = format!("SELECT COUNT(rf.id) FROM referrals rf WHERE rf.referrer_id = $2 AND {MONTH}");
            json!({ "rank": null, "referrals": db.query_one(&sql, &[&tz, &user]).await.noted()?.try_get::<_, i64>(0).noted()? })
        }
    };
    let month: String = db.query_one("SELECT to_char(NOW() AT TIME ZONE $1::text, 'YYYY-MM')", &[&tz]).await.noted()?.try_get(0).noted()?;
    let top: Vec<Value> = leaders.iter().take(5).map(|l| json!({ "rank": l.0, "username": l.2, "referrals": l.3, "isMe": l.1, "prize": PRIZES.get(l.0 - 1) })).collect();
    Some(json!({ "ok": true, "monthName": month_label(&month)?, "secondsLeft": resets(db, tz).await?.month, "top": top, "me": me }))
}

/// services/badges.js BADGES
const BADGES: [&str; 11] = ["first_bet", "bet_50", "bet_500", "first_deposit", "deposit_10k", "turnover_100k", "streak_5", "vip_silver", "vip_gold", "referrer", "referrer_10"];
/// মেনুর লাল সংখ্যা: এখন কী কী নেওয়া যায় (services/rewardBadges.js)
pub async fn reward_badges(db: &impl GenericClient, user: i32, tz: &str) -> Option<Value> {
    let t = today(db, user, tz).await?;
    let (m, c) = (missions(db, user, tz).await?, cashback(db, user, tz).await?);
    let (w, mo) = (weekly(db, user, tz).await?, monthly(db, user, tz).await?);
    let r = db
        .query_one(
            "WITH d AS (SELECT (NOW() AT TIME ZONE $2::text)::date AS today)
             SELECT COALESCE((SELECT loyalty_points FROM users WHERE id = $1), 0)::float8,
                    EXISTS (SELECT 1 FROM daily_reward_tiers t WHERE t.min_turnover <= COALESCE((SELECT sports_turnover FROM user_daily_rewards, d WHERE user_id = $1 AND reward_date = today), 0)),
                    COALESCE((SELECT claimed FROM user_daily_rewards, d WHERE user_id = $1 AND reward_date = today), false),
                    (SELECT COUNT(*) FROM user_badges WHERE user_id = $1 AND reward > 0 AND reward_claimed_at IS NULL AND badge_code::text = ANY($3)),
                    (SELECT COUNT(*) FROM streak_bonuses WHERE user_id = $1 AND claimed_at IS NULL),
                    (SELECT COUNT(*) FROM vip_scratch_cards WHERE user_id = $1 AND claimed_at IS NULL)",
            &[&user, &tz, &&BADGES[..]],
        )
        .await
        .noted()?;
    let count = |i: usize| r.try_get::<_, i64>(i).noted();
    // এগুলো নিতে অনুমোদিত ডিপোজিট লাগে, তাই না থাকলে সংখ্যা জ্বলে না
    let gated = |n: i64| if t.has_deposit { n } else { 0 };
    let items: [(&str, i64); 12] = [
        ("luckyWheel", t.can_spin().into()),
        ("goldenEgg", (!t.golden_egg && t.deposit_today).into()),
        ("redPacket", (!t.red_packet && t.deposit_today).into()),
        ("freeBet", free_bets(db, user).await?.iter().filter(|f| f.2).count() as i64),
        ("missions", gated(m.iter().flatten().filter(|m| m.done() && !m.claimed).count() as i64)),
        ("cashback", c.iter().filter(|c| c.available).count() as i64),
        ("periodic", gated(i64::from(w.available) + i64::from(mo.available))),
        ("loyalty", (r.try_get::<_, f64>(0).noted()? >= rule("/loyalty/minRedeem")?).into()),
        ("sportsTurnover", gated((flag(&r, 1)? && !flag(&r, 2)?).into())),
        ("badges", gated(count(3)?)),
        ("streak", gated(count(4)?)),
        ("vipCard", gated(count(5)?)),
    ];
    let total: i64 = items.iter().map(|i| i.1).sum();
    let items: serde_json::Map<String, Value> = items.into_iter().map(|(k, v)| (k.to_string(), v.into())).collect();
    Some(json!({ "ok": true, "items": items, "total": total }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels_and_numbers() {
        assert_eq!(month_label("2026-12").as_deref(), Some("ডিসেম্বর ২০২৬"));
        assert_eq!((month_label("2026-13"), month_label("2026-00")), (None, None));
        assert_eq!([number(5.0), number(5.25), number(f64::NAN)].map(|v| v.map(|v| v.to_string())), [Some("5".into()), Some("5.25".into()), None]);
        assert_eq!(next_month_tier(0.0).unwrap()["min"], 50000);
        assert_eq!(next_month_tier(1e9), Some(Value::Null));
        assert!(rule("/loyalty/minRedeem").is_some() && rule("/cashback/min").is_some() && rule("/weekly/min").is_some());
    }
}
