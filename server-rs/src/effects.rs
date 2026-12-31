//! বাজির পরের হিসাব, কিউ থেকে (services/queueHandlers.js): টার্নওভার, ক্যাশব্যাক, VIP, কমিশন, মিশন, পয়েন্ট, টানা জয়, ব্যাজ; আর
//! বাজি বাতিল হলে সেগুলো ফেরত। বাজির টাকা এখানে নড়ে না।
//!
//! প্রতিটা ধাপ effect_log-এর সারিসহ এক ট্রানজ্যাকশনে: হয় দুটোই হয়, নয় একটাও না। তাই আবার চেষ্টা করলেও কিছু দুবার গোনা হয় না।
use livo_core::{js, money};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tokio_postgres::{GenericClient, Transaction};

use crate::claims::bonus_turnover;
use crate::db::{Db, Noted};
use crate::member::BADGES;
use crate::pg::{first, rows, Args};
use crate::purse::num;
use crate::referral::{knob, leading};
use crate::rewards::rules;

pub type Ran = Result<(), String>;
fn lost() -> String {
    "ডাটাবেস".into()
}
fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
/// JSON-এর id: সংখ্যা বা লেখা
fn key(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_str()?.parse().ok()).filter(|n| *n > 0)
}
async fn one(pool: &Arc<Db>, sql: &str, args: &Args<'_>) -> Result<Value, String> {
    first(&**pool.get().await.ok_or_else(lost)?, sql, args).await.ok_or_else(lost)
}
async fn run(tx: &Transaction<'_>, sql: &str, args: &Args<'_>) -> Option<u64> {
    tx.execute(sql, args).await.noted()
}

struct Book<'a> {
    pool: &'a Arc<Db>,
    tz: &'a str,
    user: i32,
    /// এই ঘটনার নাম
    event: String,
}
impl Book<'_> {
    async fn once(&self, step: &str, work: impl AsyncFnOnce(&Transaction<'_>) -> Option<()>) -> Ran {
        self.once_as(&self.event, step, work).await
    }
    async fn once_as(&self, event: &str, step: &str, work: impl AsyncFnOnce(&Transaction<'_>) -> Option<()>) -> Ran {
        let done = async {
            let mut db = self.pool.get().await?;
            let tx = db.transaction().await.noted()?;
            if run(&tx, "INSERT INTO effect_log (ref, step) VALUES ($1, $2) ON CONFLICT DO NOTHING", &[&event, &step]).await? == 0 {
                return Some(());
            }
            work(&tx).await?;
            tx.commit().await.noted()
        };
        done.await.ok_or_else(|| format!("{step}: হিসাব হয়নি ({event})"))
    }

    // ---------- যোগ ----------
    async fn daily_turnover(&self, tx: &Transaction<'_>, amount: &str) -> Option<()> {
        run(
            tx,
            "INSERT INTO user_daily_rewards (user_id, reward_date, sports_turnover) VALUES ($1, (NOW() AT TIME ZONE $2::text)::date, $3::text::numeric)
             ON CONFLICT (user_id, reward_date) DO UPDATE SET sports_turnover = user_daily_rewards.sports_turnover + EXCLUDED.sports_turnover",
            &[&self.user, &self.tz, &amount],
        )
        .await
        .map(|_| ())
    }
    async fn cashback(&self, tx: &Transaction<'_>, col: &str, category: &str, amount: &str) -> Option<()> {
        run(
            tx,
            &format!("INSERT INTO daily_losses (user_id, loss_date, category, {col}) VALUES ($1, (NOW() AT TIME ZONE $2::text)::date, $3, $4::text::numeric) ON CONFLICT (user_id, loss_date, category) DO UPDATE SET {col} = daily_losses.{col} + EXCLUDED.{col}"),
            &[&self.user, &self.tz, &category, &amount],
        )
        .await
        .map(|_| ())
    }
    /// মোট টার্নওভার; নতুন লেভেলে উঠলে উপহার কার্ড, ইতিহাস ও বার্তা
    async fn vip(&self, tx: &Transaction<'_>, amount: &str) -> Option<()> {
        let u = first(tx, "UPDATE users SET total_turnover = COALESCE(total_turnover, 0) + $1::text::numeric WHERE id = $2 RETURNING total_turnover, COALESCE(vip_level, 0) AS level", &[&amount, &self.user]).await?;
        if !u.is_object() {
            return Some(());
        }
        let now = text(&u, "total_turnover");
        let l = first(tx, "SELECT level, name, COALESCE(upgrade_bonus, 0) AS bonus FROM vip_levels WHERE min_turnover <= $1::text::numeric ORDER BY level DESC LIMIT 1", &[&now]).await?;
        let (Some(level), Some(was)) = (l["level"].as_i64(), u["level"].as_i64()) else { return Some(()) };
        if level <= was {
            return Some(());
        }
        let (level, was, bonus, name) = (level as i32, was as i32, l["bonus"].as_i64()? as i32, text(&l, "name"));
        run(tx, "UPDATE users SET vip_level = $1 WHERE id = $2", &[&level, &self.user]).await?;
        if bonus > 0 {
            run(tx, "INSERT INTO vip_scratch_cards (user_id, to_level, level_name, amount) VALUES ($1, $2, $3, $4::int) ON CONFLICT (user_id, to_level) DO NOTHING", &[&self.user, &level, &name, &bonus]).await?;
        }
        run(tx, "INSERT INTO vip_upgrade_history (user_id, from_level, to_level, bonus, total_turnover_at_upgrade) VALUES ($1, $2, $3, $4::int, $5::text::numeric)", &[&self.user, &was, &level, &bonus, &now]).await?;
        let gift = if bonus > 0 { " আপনার উপহার কার্ড অপেক্ষা করছে — VIP পেজে ঘষে দেখুন!" } else { "" };
        self.tell(tx, "VIP আপগ্রেড!", &format!("অভিনন্দন! আপনি VIP {name} (লেভেল {level}) হয়েছেন।{gift}")).await
    }
    async fn tell(&self, tx: &Transaction<'_>, title: &str, message: &str) -> Option<()> {
        run(tx, "INSERT INTO notifications (user_id, title, message, type) VALUES ($1, $2, $3, 'success')", &[&self.user, &title, &message]).await.map(|_| ())
    }
    /// বাজির ওপর তিন ধাপের কমিশন (services/referral.js); অ্যাডমিন চালু না করলে নেই
    async fn commission(&self, tx: &Transaction<'_>, stake: f64) -> Option<()> {
        if knob(tx, "referral_bet_commission_enabled").await?.as_deref() != Some("true") {
            return Some(());
        }
        let usual = rules()["referral"]["levelRates"].as_array()?;
        let mut rates = Vec::new();
        for (i, base) in usual.iter().take(3).enumerate() {
            let set = knob(tx, &format!("referral_commission_tier{}_percent", i + 1)).await?.unwrap_or_else(|| "0".into());
            rates.push(leading(&set).filter(|n| (0.0..=100.0).contains(n)).map_or(base.as_f64()?, |n| n / 100.0));
        }
        let mut of = self.user;
        for (i, rate) in rates.into_iter().enumerate() {
            let up = first(tx, "SELECT referrer_id FROM referrals WHERE referred_id = $1", &[&of]).await?;
            let Some(by) = up["referrer_id"].as_i64().map(|n| n as i32) else { break };
            let due = money::money_level_commission(stake, rate);
            if due > 0.0 {
                let (sum, level) = (js::num_str(due), i as i32 + 1);
                run(tx, "UPDATE users SET coins = coins + $1::text::numeric WHERE id = $2", &[&sum, &by]).await?;
                bonus_turnover(tx, by, "referral_commission", due, None).await?;
                run(tx, "INSERT INTO referral_commissions (earner_id, from_user_id, level, amount, reason) VALUES ($1, $2, $3::int, $4::text::numeric, 'commission')", &[&by, &self.user, &level, &sum]).await?;
                run(tx, "INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::text::numeric, 'referral_commission', $3)", &[&by, &sum, &format!("রেফারেল কমিশন (লেভেল {level})")]).await?;
            }
            of = by;
        }
        Some(())
    }
    async fn mission(&self, tx: &Transaction<'_>, stake: f64) -> Option<()> {
        let counts = i32::from(stake >= least_stake(tx).await?);
        run(
            tx,
            "INSERT INTO user_missions (user_id, mission_date, bet_count, turnover) VALUES ($1, (NOW() AT TIME ZONE $2::text)::date, $3, $4::text::numeric)
             ON CONFLICT (user_id, mission_date) DO UPDATE SET bet_count = user_missions.bet_count + EXCLUDED.bet_count, turnover = user_missions.turnover + EXCLUDED.turnover",
            &[&self.user, &self.tz, &counts, &js::num_str(stake)],
        )
        .await
        .map(|_| ())
    }
    async fn points(&self, tx: &Transaction<'_>, stake: f64) -> Option<()> {
        let n = money::money_loyalty_points(stake) as i32;
        if n <= 0 {
            return Some(());
        }
        run(tx, "UPDATE users SET loyalty_points = COALESCE(loyalty_points, 0) + $1::int WHERE id = $2", &[&n, &self.user]).await?;
        run(tx, "INSERT INTO loyalty_ledger (user_id, points, reason) VALUES ($1, $2, 'earn')", &[&self.user, &n]).await.map(|_| ())
    }
    /// টানা জয় (services/streak.js); নির্দিষ্ট সংখ্যায় পৌঁছালে বোনাস তোলা থাকে, নিজে যোগ হয় না
    async fn result(&self, tx: &Transaction<'_>, won: bool, amount: f64) -> Option<()> {
        if !won {
            return run(tx, "UPDATE users SET win_streak = 0 WHERE id = $1", &[&self.user]).await.map(|_| ());
        }
        let u = first(tx, "UPDATE users SET win_streak = COALESCE(win_streak, 0) + 1, best_streak = GREATEST(COALESCE(best_streak, 0), COALESCE(win_streak, 0) + 1) WHERE id = $1 RETURNING win_streak", &[&self.user]).await?;
        let (streak, every) = (u["win_streak"].as_i64().unwrap_or(0) as i32, rules()["streak"]["interval"].as_i64()? as i32);
        if streak > 0 && streak % every == 0 {
            let bonus = js::num_str(money::money_streak_bonus(amount));
            run(tx, "INSERT INTO streak_bonuses (user_id, streak, amount) VALUES ($1, $2, $3::text::numeric)", &[&self.user, &streak, &bonus]).await?;
            self.tell(tx, "উইন স্ট্রিক!", &format!("🔥 {streak} টানা জয়! স্ট্রিক পাতা থেকে {bonus} টাকা বোনাস ক্লেম করুন।")).await?;
        }
        Some(())
    }
    /// নতুন অর্জিত ব্যাজ (services/badges.js); টাকা ইউজার ব্যাজ পাতায় তোলে
    async fn badges(&self, tx: &Transaction<'_>) -> Option<()> {
        let s = first(
            tx,
            "SELECT COALESCE(u.total_deposited, 0) AS paid, COALESCE(u.total_turnover, 0) AS played, COALESCE(u.vip_level, 0) AS vip, COALESCE(u.best_streak, 0) AS streak,
                    (SELECT COUNT(*)::int FROM coin_transactions WHERE user_id = u.id AND type IN ('bet','casino_bet')) AS bets, (SELECT COUNT(*)::int FROM referrals WHERE referrer_id = u.id) AS friends
               FROM users u WHERE u.id = $1",
            &[&self.user],
        )
        .await?;
        if !s.is_object() {
            return Some(());
        }
        let n = |k: &str| num(&s[k]);
        for (code, icon, name, _, reward) in BADGES {
            let earned = match code {
                "first_bet" => n("bets") >= 1.0,
                "bet_50" => n("bets") >= 50.0,
                "bet_500" => n("bets") >= 500.0,
                "first_deposit" => n("paid") >= 1.0,
                "deposit_10k" => n("paid") >= 10_000.0,
                "turnover_100k" => n("played") >= 100_000.0,
                "streak_5" => n("streak") >= 5.0,
                "vip_silver" => n("vip") >= 1.0,
                "vip_gold" => n("vip") >= 2.0,
                "referrer" => n("friends") >= 1.0,
                "referrer_10" => n("friends") >= 10.0,
                _ => false,
            };
            if earned && run(tx, "INSERT INTO user_badges (user_id, badge_code, reward, reward_claimed_at) VALUES ($1, $2, $3::bigint, CASE WHEN $3::bigint > 0 THEN NULL ELSE NOW() END) ON CONFLICT (user_id, badge_code) DO NOTHING", &[&self.user, &code, &reward]).await? > 0 {
                self.tell(tx, "নতুন ব্যাজ!", &format!("{icon} \"{name}\" ব্যাজ অর্জন করেছেন! ব্যাজ পাতা থেকে +{reward} টাকা ক্লেম করুন।")).await?;
            }
        }
        Some(())
    }
}
async fn least_stake(db: &impl GenericClient) -> Option<f64> {
    Some(knob(db, "mission_min_bet_stake").await?.map(|v| js::number(&v)).filter(|n| n.is_finite() && *n >= 0.0).unwrap_or(100.0))
}
/// ক্যাসিনোর বাজি টার্নওভারের শর্তে গোনা (services/turnover.js addTurnover)
async fn turnover(tx: &Transaction<'_>, user: i32, event: &str, stake: f64) -> Option<()> {
    if !(stake > 0.0) || run(tx, "INSERT INTO turnover_events (user_id, ref, category, amount) VALUES ($1, $2, 'casino', $3::text::numeric) ON CONFLICT (user_id, ref) DO NOTHING", &[&user, &event, &js::num_str(stake)]).await? == 0 {
        return Some(());
    }
    crate::cron::expire_in(tx, user).await.noted()?;
    let list = rows(tx, "SELECT id, required, sports_done, casino_done FROM deposit_turnovers WHERE user_id = $1 AND status = 'active' ORDER BY created_at ASC, id ASC FOR UPDATE", &[&user]).await?;
    let mut rest = stake;
    for r in &list {
        if rest <= 0.0 {
            break;
        }
        let id = r["id"].as_i64()? as i32;
        let left = money::money_round2(num(&r["required"]) - num(&r["sports_done"]) - num(&r["casino_done"]));
        if left <= 0.0 {
            run(tx, "UPDATE deposit_turnovers SET status = 'completed', completed_at = NOW(), updated_at = NOW() WHERE id = $1 AND status = 'active'", &[&id]).await?;
            continue;
        }
        let part = rest.min(left);
        run(
            tx,
            "UPDATE deposit_turnovers SET casino_done = casino_done + $1::text::numeric, updated_at = NOW(),
                    status = CASE WHEN sports_done + casino_done + $1::text::numeric >= required THEN 'completed' ELSE status END,
                    completed_at = CASE WHEN sports_done + casino_done + $1::text::numeric >= required THEN NOW() ELSE completed_at END
              WHERE id = $2 AND status = 'active'",
            &[&js::num_str(part), &id],
        )
        .await?;
        rest = money::money_round2(rest - part);
    }
    Some(())
}
/// বাতিল বাজির টার্নওভার ফেরত; পূরণ হওয়া শর্ত দরকার হলে আবার চালু হয়
async fn turnover_back(tx: &Transaction<'_>, user: i32, event: &str) -> Option<()> {
    first(tx, "SELECT id FROM users WHERE id = $1 FOR UPDATE", &[&user]).await?;
    let e = first(tx, "SELECT id, amount, category FROM turnover_events WHERE user_id = $1 AND ref = $2 FOR UPDATE", &[&user, &event]).await?;
    if !e.is_object() {
        return Some(());
    }
    let col = if e["category"] == "sports" { "sports_done" } else { "casino_done" };
    let list = rows(
        tx,
        &format!("SELECT id, {col} AS done FROM deposit_turnovers d, (SELECT created_at AS at FROM turnover_events WHERE id = $2) e WHERE user_id = $1 AND {col} > 0 AND created_at <= e.at AND (status = 'active' OR (status = 'completed' AND completed_at >= e.at)) ORDER BY created_at ASC, id ASC FOR UPDATE OF d"),
        &[&user, &key(&e["id"])?],
    )
    .await?;
    let mut rest = num(&e["amount"]);
    for r in &list {
        if rest <= 0.0 {
            break;
        }
        let take = rest.min(num(&r["done"]));
        run(
            tx,
            &format!("UPDATE deposit_turnovers SET {col} = {col} - $1::text::numeric, updated_at = NOW(), status = CASE WHEN status = 'completed' AND sports_done + casino_done - $1::text::numeric < required THEN 'active' ELSE status END,
                    completed_at = CASE WHEN status = 'completed' AND sports_done + casino_done - $1::text::numeric < required THEN NULL ELSE completed_at END WHERE id = $2"),
            &[&js::num_str(take), &(r["id"].as_i64()? as i32)],
        )
        .await?;
        rest -= take;
    }
    Some(())
}

async fn of_agent(pool: &Arc<Db>, user: i32) -> Result<bool, String> {
    Ok(!one(pool, "SELECT agent_id FROM users WHERE id = $1", &[&user]).await?["agent_id"].is_null())
}
/// গেমের ধরন live কি না: games টেবিল থেকে
async fn category(pool: &Arc<Db>, p: &Value) -> &'static str {
    if p["category"] == "live" {
        return "live";
    }
    let game = js::string(&p["gameId"]);
    if !p["gameId"].is_null() && !game.is_empty() {
        let g = one(pool, "SELECT category FROM games WHERE provider_game_id = $1 LIMIT 1", &[&game]).await.unwrap_or_default();
        if text(&g, "category").to_lowercase().contains("live") {
            return "live";
        }
    }
    "casino"
}
/// Scorpio-তে বাজি আর জয় আলাদা খবর: রাউন্ডে মোট বাজির চেয়ে বেশি ফেরত এলে তবেই জয়
async fn round(pool: &Arc<Db>, provider: &str, bet: &str) -> Result<Option<(String, bool)>, String> {
    if provider != "scorpio" || bet.is_empty() {
        return Ok(None);
    }
    let r = one(
        pool,
        "SELECT t.round_id, COALESCE(SUM(x.amount) FILTER (WHERE x.type = 'credit'), 0) > SUM(x.amount) FILTER (WHERE x.type = 'debit') AS won
           FROM provider_transactions t JOIN provider_transactions x ON x.provider = t.provider AND x.user_id = t.user_id AND x.round_id = t.round_id AND x.status = 'completed'
          WHERE t.provider = $1 AND t.provider_tx_id = $2 AND t.round_id IS NOT NULL GROUP BY t.round_id",
        &[&provider, &bet],
    )
    .await?;
    Ok(r.is_object().then(|| (js::string(&r["round_id"]), r["won"] == true)))
}

async fn wallet(pool: &Arc<Db>, tz: &str, kind: &str, p: &Value, job: i32) -> Ran {
    let (Some(user), amount) = (key(&p["userId"]).map(|n| n as i32), num(&p["amount"])) else { return Ok(()) };
    if !amount.is_finite() || p["amount"].is_null() || of_agent(pool, user).await? {
        return Ok(());
    }
    let (house, bet) = (text(p, "provider"), if p["providerTxId"].is_null() { String::new() } else { js::string(&p["providerTxId"]) });
    let name = if house.is_empty() { "p" } else { house };
    let event = if bet.is_empty() { format!("job:{job}") } else { format!("pwe:{kind}:{name}:{bet}") };
    let b = Book { pool, tz, user, event };
    let group = category(pool, p).await;
    let sum = js::num_str(amount);
    let sum = sum.as_str();
    match kind {
        "bet" if amount > 0.0 => {
            let counted = if bet.is_empty() { format!("casino:{}", b.event) } else { format!("casino:{name}:{bet}") };
            b.once("turnover", async |tx| turnover(tx, user, &counted, amount).await).await?;
            b.once("cashback", async |tx| b.cashback(tx, "total_bet", group, sum).await).await?;
            b.once("vip", async |tx| b.vip(tx, sum).await).await?;
            // লাইভ ক্যাসিনোয় রেফারেল শুধু ডিপোজিট-হারের নিয়মে, বাজিতে নয়
            if house != "live" {
                b.once("commission", async |tx| b.commission(tx, amount).await).await?;
            }
            b.once("mission", async |tx| b.mission(tx, amount).await).await?;
            if let Some((id, false)) = round(pool, house, &bet).await? {
                b.once_as(&format!("round:{house}:{user}:{id}"), "loss", async |tx| b.result(tx, false, 0.0).await).await?;
            }
            b.once("points", async |tx| b.points(tx, amount).await).await
        }
        "bet" => Ok(()),
        "win" => {
            if amount > 0.0 {
                b.once("cashback_win", async |tx| b.cashback(tx, "total_win", group, sum).await).await?;
            }
            match round(pool, house, &bet).await? {
                None => {
                    let won = if p["won"].is_null() { amount > 0.0 } else { p["won"] == true };
                    b.once("streak", async |tx| b.result(tx, won, amount).await).await?;
                }
                Some((id, true)) => b.once_as(&format!("round:{house}:{user}:{id}"), "win", async |tx| b.result(tx, true, amount).await).await?,
                Some(_) => {}
            }
            b.once("badges", async |tx| b.badges(tx).await).await
        }
        _ => Err(format!("অজানা provider_wallet_effects kind: \"{kind}\"")),
    }
}
/// স্পোর্টসের একক বা একসাথে কয়েকটা (accumulator) বাজি
async fn sports(pool: &Arc<Db>, tz: &str, p: &Value, acca: bool) -> Ran {
    let (id, amount) = if acca { (&p["accaId"], &p["stake"]) } else { (&p["betId"], &p["risk"]) };
    let missing = || Err(if acca { "acca_bet_effects: accaId/userId/stake নেই" } else { "sports_bet_effects: betId/userId/risk নেই" }.to_string());
    let (Some(id), Some(user), amount) = (key(id), key(&p["userId"]).map(|n| n as i32), num(amount)) else { return missing() };
    if !amount.is_finite() || (acca && !(amount > 0.0)) {
        return missing();
    }
    let table = if acca { "accumulators" } else { "bets" };
    if of_agent(pool, user).await? || one(pool, &format!("SELECT 1 AS x FROM {table} WHERE id = $1::bigint AND status = 'void'"), &[&id]).await?.is_object() || !(amount > 0.0) {
        return Ok(());
    }
    let b = Book { pool, tz, user, event: format!("{}:{id}", if acca { "acca" } else { "bet" }) };
    let sum = js::num_str(amount);
    let sum = sum.as_str();
    b.once("daily_turnover", async |tx| b.daily_turnover(tx, sum).await).await?;
    b.once("commission", async |tx| b.commission(tx, amount).await).await?;
    b.once("cashback", async |tx| b.cashback(tx, "total_bet", "sports", sum).await).await?;
    b.once("vip", async |tx| b.vip(tx, sum).await).await?;
    b.once("mission", async |tx| b.mission(tx, amount).await).await?;
    b.once("points", async |tx| b.points(tx, amount).await).await?;
    if acca { Ok(()) } else { b.once("badges", async |tx| b.badges(tx).await).await }
}

/// বাতিল বাজির হিসাব ফেরত
#[derive(Default)]
struct Undo<'a> {
    user: i32,
    amount: f64,
    /// কোন ঘটনায় গোনা হয়েছিল, আর ফেরতটা কোন নামে
    bet: String,
    back: String,
    last: &'a str,
    group: &'a str,
    turnover: Option<String>,
    win: Option<(String, f64)>,
}
async fn undo(pool: &Arc<Db>, tz: &str, u: Undo<'_>) -> Ran {
    let days = async |event: &str| -> Result<HashMap<String, String>, String> {
        let list = rows(&**pool.get().await.ok_or_else(lost)?, "SELECT step, to_char(created_at AT TIME ZONE $2::text, 'YYYY-MM-DD') AS day FROM effect_log WHERE ref = $1", &[&event, &tz]).await.ok_or_else(lost)?;
        Ok(list.iter().map(|r| (text(r, "step").to_string(), text(r, "day").to_string())).collect())
    };
    let steps = days(&u.bet).await?;
    // গোনাই হয়নি
    if steps.is_empty() || !(u.amount > 0.0) {
        return Ok(());
    }
    if !steps.contains_key(u.last) {
        return Err("bet reversal: bet effects still running — retry".into());
    }
    let user = u.user;
    let b = Book { pool, tz, user, event: u.back };
    let (sum, group) = (js::num_str(u.amount), u.group);
    if let (Some(t), true) = (&u.turnover, steps.contains_key("turnover")) {
        b.once("turnover", async |tx| turnover_back(tx, user, t).await).await?;
    }
    if let Some(day) = steps.get("daily_turnover") {
        b.once("daily_turnover", async |tx| run(tx, "UPDATE user_daily_rewards SET sports_turnover = GREATEST(sports_turnover - $3::text::numeric, 0) WHERE user_id = $1 AND reward_date = $2::text::date", &[&user, day, &sum]).await.map(|_| ())).await?;
    }
    if steps.contains_key("vip") {
        b.once("vip", async |tx| run(tx, "UPDATE users SET total_turnover = GREATEST(COALESCE(total_turnover, 0) - $1::text::numeric, 0) WHERE id = $2", &[&sum, &user]).await.map(|_| ())).await?;
    }
    let less = async |tx: &Transaction<'_>, col: &str, day: &String, sum: &String| {
        run(tx, &format!("UPDATE daily_losses SET {col} = GREATEST({col} - $4::text::numeric, 0) WHERE user_id = $1 AND loss_date = $2::text::date AND category = $3 AND COALESCE(cashback_claimed, false) = false"), &[&user, day, &group, sum]).await.map(|_| ())
    };
    if let Some(day) = steps.get("cashback") {
        b.once("cashback", async |tx| less(tx, "total_bet", day, &sum).await).await?;
    }
    if let Some(day) = steps.get("mission") {
        b.once("mission", async |tx| {
            let counts = i32::from(u.amount >= least_stake(tx).await?);
            run(tx, "UPDATE user_missions SET bet_count = GREATEST(bet_count - $3, 0), turnover = GREATEST(turnover - $4::text::numeric, 0) WHERE user_id = $1 AND mission_date = $2::text::date", &[&user, day, &counts, &sum]).await.map(|_| ())
        })
        .await?;
    }
    let points = money::money_loyalty_points(u.amount) as i32;
    if steps.contains_key("points") && points > 0 {
        b.once("points", async |tx| {
            run(
                tx,
                "WITH u AS (SELECT id, LEAST(COALESCE(loyalty_points, 0), $1::int) AS cut FROM users WHERE id = $2 FOR UPDATE),
                      done AS (UPDATE users SET loyalty_points = COALESCE(loyalty_points, 0) - u.cut FROM u WHERE users.id = u.id AND u.cut > 0 RETURNING u.cut)
                 INSERT INTO loyalty_ledger (user_id, points, reason) SELECT $2, -cut, 'void' FROM done",
                &[&points, &user],
            )
            .await
            .map(|_| ())
        })
        .await?;
    }
    if let Some((event, returned)) = u.win.filter(|w| w.1 > 0.0) {
        if let Some(day) = days(&event).await?.get("cashback_win") {
            let sum = js::num_str(returned);
            b.once("cashback_win", async |tx| less(tx, "total_win", day, &sum).await).await?;
        }
    }
    Ok(())
}
async fn casino_back(pool: &Arc<Db>, tz: &str, p: &Value) -> Ran {
    let (house, bet) = (text(p, "provider"), if p["providerTxId"].is_null() { String::new() } else { js::string(&p["providerTxId"]) });
    let Some(user) = key(&p["userId"]).filter(|_| !house.is_empty() && !bet.is_empty()).map(|n| n as i32) else { return Ok(()) };
    let mut amount = num(&p["amount"]);
    if house == "scorpio" {
        let b = one(pool, "SELECT amount FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2", &[&house, &bet]).await?;
        amount = if b.is_object() { num(&b["amount"]) } else { f64::NAN };
    }
    let u = Undo {
        user,
        amount,
        bet: format!("pwe:bet:{house}:{bet}"),
        back: format!("pwr:{house}:{bet}"),
        last: "points",
        group: category(pool, p).await,
        turnover: Some(format!("casino:{house}:{bet}")),
        win: Some((format!("pwe:win:{house}:{bet}"), num(&p["returned"]))),
    };
    undo(pool, tz, u).await
}

/// None = এই ধরনের কাজ এখানে নেই
pub async fn handle(pool: &Arc<Db>, tz: &str, kind: &str, p: &Value, job: i32) -> Option<Ran> {
    Some(match kind {
        "provider_wallet_effects" => wallet(pool, tz, text(p, "kind"), p, job).await,
        "casino_bet_effects" => late(pool, tz, p, job).await,
        "casino_bet_reversal" => casino_back(pool, tz, p).await,
        "sports_bet_effects" => sports(pool, tz, p, false).await,
        "acca_bet_effects" => sports(pool, tz, p, true).await,
        "sports_bet_reversal" | "acca_bet_reversal" => cancelled(pool, tz, p, kind == "acca_bet_reversal").await,
        _ => return None,
    })
}
/// বাজির দুই মিনিট পরে: এর মধ্যে বাতিল হলে কিছুই গোনা হয় না
async fn late(pool: &Arc<Db>, tz: &str, p: &Value, job: i32) -> Ran {
    if p["provider"] != "scorpio" || p["providerTxId"].is_null() {
        return Ok(());
    }
    let r = one(pool, "SELECT status FROM provider_transactions WHERE provider = 'scorpio' AND provider_tx_id = $1", &[&js::string(&p["providerTxId"])]).await?;
    if !r.is_object() || matches!(text(&r, "status"), "cancelled" | "rolled_back" | "void") {
        return Ok(());
    }
    wallet(pool, tz, "bet", p, job).await
}
async fn cancelled(pool: &Arc<Db>, tz: &str, p: &Value, acca: bool) -> Ran {
    let Some(id) = key(if acca { &p["accaId"] } else { &p["betId"] }) else { return Ok(()) };
    let sql = if acca { "SELECT user_id, stake AS risk FROM accumulators WHERE id = $1::bigint AND status = 'void'" } else { "SELECT user_id, CASE WHEN bet_type = 'lay' THEN liability ELSE stake END AS risk FROM bets WHERE id = $1::bigint AND status = 'void'" };
    let b = one(pool, sql, &[&id]).await?;
    let Some(user) = key(&b["user_id"]) else { return Ok(()) };
    let (name, last) = if acca { ("acca", "points") } else { ("bet", "badges") };
    undo(pool, tz, Undo { user: user as i32, amount: num(&b["risk"]), bet: format!("{name}:{id}"), back: format!("{name}r:{id}"), last, group: "sports", ..Undo::default() }).await
}
/// স্পোর্টসের বাজি বসার পরে কিউতে (services/betEffects.js, accumulator.js runEffects)
pub fn placed(acca: bool, id: i32, user: i32, amount: &str) -> (&'static str, Value) {
    let n = js::num(js::number(amount));
    if acca { ("acca_bet_effects", json!({ "accaId": id, "userId": user, "stake": n })) } else { ("sports_bet_effects", json!({ "betId": id, "userId": user, "risk": n })) }
}
