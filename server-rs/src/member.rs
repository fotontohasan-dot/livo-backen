//! সদস্যের নিজের পাতা ও পপ-আপের তথ্য (routes/profile.js, routes/extra.js)। সব শুধু-পড়া; নিয়ম ও সংখ্যা services/*.js-এর মতোই।
use livo_core::{js, money};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use tokio_postgres::Client;

use crate::db::Noted;
use crate::pages::Asked;
use crate::pg::{first, rows};
use crate::rewards::{self, number, rules};

pub type Query = HashMap<String, String>;

const LOGINS: &str = "SELECT l.id, l.user_id, l.ip, l.user_agent, l.created_at, l.is_new_device, l.location FROM login_logs l WHERE l.user_id = $1 ORDER BY l.created_at DESC LIMIT $2 OFFSET $3";

/// NUMERIC লেখা → সংখ্যা; NULL = 0
pub fn n(v: &Value) -> Option<f64> {
    match v {
        Value::Null => Some(0.0),
        Value::Number(x) => x.as_f64(),
        Value::String(s) => Some(js::number(s)).filter(|x| x.is_finite()),
        _ => None,
    }
}
pub fn num(v: f64) -> Option<Value> {
    number(v)
}
pub fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
async fn setting(db: &Client, key: &str) -> Option<Option<String>> {
    match db.query_opt("SELECT value::text FROM site_settings WHERE key = $1", &[&key]).await.noted()? {
        Some(r) => r.try_get(0).noted(),
        None => Some(None),
    }
}

async fn vip(a: &Asked<'_>, id: i32) -> Option<Value> {
    let u = first(a.db, "SELECT total_turnover, vip_level FROM users WHERE id = $1", &[&id]).await?;
    let (turnover, level) = (n(&u["total_turnover"])?, u["vip_level"].as_i64().unwrap_or(0));
    let levels = rows(a.db, "SELECT id, level, name, icon, min_turnover, upgrade_bonus, weekly_bonus, monthly_bonus, birthday_bonus, daily_bonus, deposit_bonus_percent, cashback_percent, withdrawal_limit, priority_support, exclusive_events, is_active FROM vip_levels ORDER BY level ASC", &[]).await?;
    let current = levels.iter().find(|l| l["level"].as_i64() == Some(level)).or(levels.first())?.clone();
    let next = levels.iter().find(|l| l["level"].as_i64() == Some(level + 1)).cloned().unwrap_or_default();
    let (mut progress, mut left) = (1000.0, 0.0);
    if next.is_object() {
        let (from, to) = (n(&current["min_turnover"])?, n(&next["min_turnover"])?);
        progress = if to - from > 0.0 { ((turnover - from) / (to - from) * 1000.0).floor().min(1000.0) } else { 0.0 };
        left = (to - turnover).max(0.0);
    }
    Some(json!({ "totalTurnover": num(turnover)?, "level": level, "current": current, "next": next, "progress": num(progress)?, "toNext": num(left)?, "levels": levels }))
}
async fn cards(a: &Asked<'_>, id: i32) -> Option<Value> {
    let list = rows(a.db, "SELECT id, to_level, level_name, amount, claimed_at FROM vip_scratch_cards WHERE user_id = $1 ORDER BY claimed_at NULLS FIRST, id DESC", &[&id]).await?;
    list.iter()
        .map(|c| {
            let claimed = !c["claimed_at"].is_null();
            let mut o = json!({ "id": c["id"], "to_level": c["to_level"], "level_name": c["level_name"], "claimed": claimed });
            // টাকার অঙ্ক ঘষার আগে পাতায় যায় না
            if claimed {
                o["amount"] = num(n(&c["amount"])?)?;
            }
            Some(o)
        })
        .collect::<Option<Vec<_>>>()
        .map(Value::Array)
}

async fn loyalty(a: &Asked<'_>, id: i32) -> Option<Value> {
    let have = first(a.db, "SELECT loyalty_points FROM users WHERE id = $1", &[&id]).await?["loyalty_points"].clone();
    let points = n(&have)?;
    let history = rows(a.db, "SELECT id, points, reason, created_at FROM loyalty_ledger WHERE user_id = $1 ORDER BY created_at DESC LIMIT 20", &[&id]).await?;
    Some(json!({ "points": if have.is_null() { 0.into() } else { have }, "coinValue": num(money::money_loyalty_coins(points))?, "minRedeem": rules().pointer("/loyalty/minRedeem")?, "pointToCoin": rules().pointer("/loyalty/pointToCoin")?, "history": history }))
}

async fn streak(a: &Asked<'_>, id: i32) -> Option<Value> {
    let u = first(a.db, "SELECT win_streak, best_streak FROM users WHERE id = $1", &[&id]).await?;
    let rule = |k: &str| rewards::rule(&format!("/streak/{k}"));
    let (step, min, max, rate) = (rule("interval")?, rule("min")?, rule("max")?, rule("rate")?);
    let current = n(&u["win_streak"])?;
    let mut pending = rows(a.db, "SELECT id, streak, amount, created_at FROM streak_bonuses WHERE user_id = $1 AND claimed_at IS NULL ORDER BY id", &[&id]).await?;
    for p in &mut pending {
        *p = json!({ "id": p["id"], "streak": p["streak"], "amount": num(n(&p["amount"])?)?, "createdAt": p["created_at"] });
    }
    let milestones = (1..=5).map(|i| Some(json!({ "streak": num(f64::from(i) * step)?, "multiplier": num(rate)? }))).collect::<Option<Vec<_>>>()?;
    Some(json!({
        "current": num(current)?, "best": num(n(&u["best_streak"])?)?, "pending": pending, "nextMilestone": num(((current / step).floor() + 1.0) * step)?, "nextMultiplier": num(rate)?,
        "milestones": milestones, "nextBonusNote": format!("বাজির ০.০৫% (সর্বনিম্ন {}, সর্বোচ্চ {} টাকা)", js::num_str(min), js::num_str(max)), "interval": num(step)?, "minBonus": num(min)?, "maxBonus": num(max)?,
        "history": rows(a.db, "SELECT amount, description, created_at FROM coin_transactions WHERE user_id = $1 AND type = 'win_streak' ORDER BY created_at DESC LIMIT 20", &[&id]).await?
    }))
}

/// services/badges.js BADGES: (চিহ্ন, ছবি, নাম, বিবরণ, টাকা)
pub const BADGES: [(&str, &str, &str, &str, i64); 11] = [
    ("first_bet", "🎯", "প্রথম বাজি", "প্রথমবার বাজি ধরেছেন", 20),
    ("bet_50", "🎲", "খেলোয়াড়", "৫০টি বাজি ধরেছেন", 100),
    ("bet_500", "🏅", "অভিজ্ঞ", "৫০০টি বাজি ধরেছেন", 500),
    ("first_deposit", "💰", "প্রথম ডিপোজিট", "প্রথমবার ডিপোজিট করেছেন", 50),
    ("deposit_10k", "💎", "বড় বিনিয়োগকারী", "মোট ১০,০০০+ ডিপোজিট করেছেন", 300),
    ("turnover_100k", "🔥", "হাই রোলার", "মোট ১,০০,০০০+ টার্নওভার", 800),
    ("streak_5", "⚡", "উইন স্ট্রিক", "৫ টানা জয় করেছেন", 200),
    ("vip_silver", "🥈", "সিলভার VIP", "VIP সিলভার লেভেলে পৌঁছেছেন", 100),
    ("vip_gold", "🥇", "গোল্ড VIP", "VIP গোল্ড লেভেলে পৌঁছেছেন", 300),
    ("referrer", "🤝", "রেফারার", "অন্তত ১ জনকে রেফার করেছেন", 100),
    ("referrer_10", "👥", "টিম লিডার", "১০ জনকে রেফার করেছেন", 500),
];
async fn badges(a: &Asked<'_>, id: i32) -> Option<Vec<Value>> {
    let got = rows(a.db, "SELECT badge_code, earned_at, reward, reward_claimed_at FROM user_badges WHERE user_id = $1", &[&id]).await?;
    BADGES
        .iter()
        .map(|(code, icon, name, desc, reward)| {
            let row = got.iter().rfind(|r| r["badge_code"] == *code);
            let given = row.map(|r| &r["reward"]).filter(|r| !r.is_null()).map(n);
            let given = match given {
                Some(v) => Some(v?),
                None => None,
            };
            let claimable = row.is_some_and(|r| r["reward_claimed_at"].is_null()) && given.is_some_and(|g| g > 0.0);
            Some(json!({
                "code": code, "icon": icon, "name": name, "desc": desc, "reward": match given { Some(g) => num(g)?, None => (*reward).into() },
                "earned": row.is_some(), "earnedAt": row.map_or(Value::Null, |r| r["earned_at"].clone()), "claimable": claimable
            }))
        })
        .collect()
}

async fn wheel(a: &Asked<'_>, id: i32) -> Option<Value> {
    let segments = rules().pointer("/wheel")?.as_array()?.iter().map(|s| s["prize"].clone()).collect::<Vec<_>>();
    let spun = first(a.db, "SELECT prize FROM wheel_spins WHERE user_id = $1 AND spin_date = (NOW() AT TIME ZONE $2::text)::date", &[&id, &a.tz]).await?;
    let ready = rewards::today(a.db, id, a.tz).await?.deposit_today;
    let status = if spun.is_object() { json!({ "canSpin": false, "prize": spun["prize"], "locked": false }) } else { json!({ "canSpin": ready, "prize": null, "locked": !ready }) };
    let history = rows(a.db, "SELECT id, spin_date, prize, created_at FROM wheel_spins WHERE user_id = $1 ORDER BY spin_date DESC LIMIT 10", &[&id]).await?;
    Some(json!({ "remainingToday": i32::from(status["canSpin"] == true), "segments": segments, "status": status, "history": history }))
}

async fn daily(a: &Asked<'_>, id: i32) -> Option<Value> {
    let tiers = rows(a.db, "SELECT id, min_turnover, bonus_amount FROM daily_reward_tiers ORDER BY daily_reward_tiers.min_turnover ASC", &[]).await?;
    let row = first(a.db, "SELECT sports_turnover, claimed, claimed_amount FROM user_daily_rewards WHERE user_id = $1 AND reward_date = (NOW() AT TIME ZONE $2::text)::date", &[&id, &a.tz]).await?;
    let turnover = n(&row["sports_turnover"])?;
    let (mut current, mut next) = (Value::Null, Value::Null);
    for t in &tiers {
        if turnover >= n(&t["min_turnover"])? {
            current = t.clone();
        } else {
            next = t.clone();
            break;
        }
    }
    let (claimed, amount) = if row.is_object() { (row["claimed"].clone(), row["claimed_amount"].clone()) } else { (false.into(), 0.into()) };
    Some(json!({ "turnover": num(turnover)?, "currentTier": current, "nextTier": next, "claimed": claimed, "claimedAmount": amount, "tiers": tiers }))
}

async fn cashback(a: &Asked<'_>, id: i32) -> Option<Value> {
    let mut by = Map::new();
    for c in rewards::cashback(a.db, id, a.tz).await? {
        by.insert(c.key.into(), json!({ "label": c.label, "available": c.available, "amount": num(c.amount)?, "claimed": c.claimed, "netLoss": num(c.net_loss)? }));
    }
    let mut out = json!({ "yesterday": a.db.query_one("SELECT ((NOW() AT TIME ZONE $1::text)::date - 1)::text", &[&a.tz]).await.noted()?.try_get::<_, String>(0).noted()?, "byCategory": by });
    for (key, days) in [("weekly", 7), ("monthly", 30)] {
        let r = first(
            a.db,
            "WITH d AS (SELECT (NOW() AT TIME ZONE $2::text)::date - $3::int AS day)
             SELECT (SELECT COALESCE(SUM(total_bet), 0) FROM daily_losses, d WHERE user_id = $1 AND category <> 'sports' AND loss_date >= day) AS bet,
                    (SELECT COALESCE(SUM(total_win), 0) FROM daily_losses, d WHERE user_id = $1 AND category <> 'sports' AND loss_date >= day) AS win,
                    (SELECT COALESCE(SUM(amount), 0) FROM coin_transactions, d WHERE user_id = $1 AND type = 'cashback' AND created_at >= day::timestamp AT TIME ZONE $2::text) AS earned",
            &[&id, &a.tz, &days],
        )
        .await?;
        let sports = rewards::sports_totals(a.db, id, a.tz, days, 0).await?;
        out[key] = json!({ "totalBet": num(n(&r["bet"])? + sports.0)?, "totalWin": num(n(&r["win"])? + sports.1)?, "cashbackEarned": num(n(&r["earned"])?.floor())? });
    }
    Some(out)
}

async fn periodic(a: &Asked<'_>, id: i32) -> Option<Value> {
    let (w, m) = (rewards::weekly(a.db, id, a.tz).await?, rewards::monthly(a.db, id, a.tz).await?);
    let keys = first(a.db, "SELECT to_char((NOW() AT TIME ZONE $1::text)::date, 'IYYY\"-W\"IW') AS week, to_char(date_trunc('month', NOW() AT TIME ZONE $1::text) - interval '1 month', 'YYYY-MM') AS month", &[&a.tz]).await?;
    Some(json!({
        "weekly": { "netLoss": num(w.net_loss)?, "amount": num(w.amount)?, "available": w.available, "claimed": w.claimed, "weekKey": keys["week"] },
        "monthly": { "turnover": num(m.turnover)?, "bonus": num(m.bonus)?, "available": m.available, "claimed": m.claimed, "monthKey": keys["month"], "tiers": rules().pointer("/monthly/tiers")? }
    }))
}

async fn share_status(a: &Asked<'_>, id: i32) -> Option<Value> {
    let done: bool = a.db.query_one("SELECT EXISTS (SELECT 1 FROM social_shares WHERE user_id = $1 AND share_date = (NOW() AT TIME ZONE $2::text)::date)", &[&id, &a.tz]).await.noted()?.try_get(0).noted()?;
    Some(json!({ "bonus": rules().pointer("/shareBonus")?, "claimed": done, "available": !done }))
}

const MONTH: &str = "to_char(((rf.created_at AT TIME ZONE current_setting('TimeZone')) AT TIME ZONE $1::text), 'YYYY-MM') = to_char((NOW() AT TIME ZONE $1::text) - make_interval(months => $2::int), 'YYYY-MM')";
/// এত মাস আগের সেরা রেফারকারীরা: (মাসের নাম, তালিকা)
pub async fn winners(a: &Asked<'_>, back: i32, limit: i64, me: i32) -> Option<(String, Vec<Value>)> {
    let sql = format!("SELECT u.id, u.username, COUNT(rf.id)::int AS referrals FROM referrals rf JOIN users u ON rf.referrer_id = u.id WHERE {MONTH} GROUP BY u.id, u.username ORDER BY COUNT(rf.id) DESC, u.id ASC LIMIT $3");
    let list = rows(a.db, &sql, &[&a.tz, &back, &limit]).await?;
    let key: String = a.db.query_one("SELECT to_char((NOW() AT TIME ZONE $1::text) - make_interval(months => $2::int), 'YYYY-MM')", &[&a.tz, &back]).await.noted()?.try_get(0).noted()?;
    let leaders = list.iter().enumerate().map(|(i, r)| json!({ "rank": i + 1, "userId": r["id"], "username": r["username"], "referrals": r["referrals"], "isMe": r["id"] == me, "prize": rewards::PRIZES.get(i) })).collect();
    Some((rewards::month_label(&key)?, leaders))
}

async fn contest(a: &Asked<'_>, id: i32) -> Option<Value> {
    let (name, leaders) = winners(a, 0, 20, id).await?;
    let mine = if leaders.iter().any(|l| l["isMe"] == true) {
        Value::Null
    } else {
        let sql = format!("SELECT COUNT(rf.id)::int AS referrals FROM referrals rf WHERE rf.referrer_id = $3 AND {MONTH}");
        first(a.db, &sql, &[&a.tz, &0, &id]).await?
    };
    let mut past = Vec::new();
    for back in 1..=3 {
        let (name, leaders) = winners(a, back, 5, id).await?;
        if !leaders.is_empty() {
            past.push(json!({ "monthName": name, "leaders": leaders }));
        }
    }
    let prizes: Vec<Value> = rewards::PRIZES.iter().enumerate().map(|(i, p)| json!({ "rank": i + 1, "prize": p })).collect();
    Some(json!({ "contest": { "leaders": leaders, "myRank": mine, "prizes": prizes, "monthName": name }, "pastContests": past }))
}

/// অ্যাডমিনের লেখা ধাপ; ভুল হলে None, তখন আগে থেকে ঠিক করা ধাপ (referralRewards.js parseSlabs, parseTiers)
fn slabs_of(raw: &str) -> Option<Vec<(f64, f64)>> {
    let list: Value = serde_json::from_str(raw).ok()?;
    let mut last = -1.0;
    let mut out = Vec::new();
    for s in list.as_array().filter(|l| !l.is_empty())? {
        let (min, amount) = (n(s.get("min")?)?, n(s.get("amount")?)?);
        (min > 0.0 && min > last && amount >= 0.0).then_some(())?;
        last = min;
        out.push((min, amount));
    }
    Some(out)
}
fn tiers_of(raw: &str) -> Option<Value> {
    let list: Value = serde_json::from_str(raw).ok()?;
    let list = list.as_array().filter(|l| !l.is_empty())?;
    let mut last = 0.0;
    let mut out = Vec::new();
    for (i, t) in list.iter().enumerate() {
        let amount = n(t.get("amount")?).filter(|a| *a >= 0.0)?;
        let max = t.get("max").filter(|m| !m.is_null());
        if i + 1 == list.len() {
            max.is_none().then_some(())?;
            out.push(json!({ "max": null, "amount": num(amount)? }));
        } else {
            last = n(max?).filter(|m| m.fract() == 0.0 && *m > last)?;
            out.push(json!({ "max": num(last)?, "amount": num(amount)? }));
        }
    }
    Some(out.into())
}

/// services/referral.js getReferralStats ও referralRewards.js
async fn referral(a: &Asked<'_>, id: i32) -> Option<Value> {
    let c = crate::db::within(a.db, "job", first(
        a.db,
        "SELECT (SELECT COUNT(*) FROM referrals WHERE referrer_id = $1)::int AS total,
                (SELECT COUNT(*) FROM referral_rewards WHERE referrer_id = $1 AND status IN ('paid','legacy_paid'))::int AS success,
                (SELECT COALESCE(SUM(amount),0) FROM referral_commissions WHERE earner_id = $1) AS earned,
                (SELECT COALESCE(MAX(pr.amount), 0) FROM referrals r JOIN payment_requests pr ON pr.user_id = r.referred_id WHERE r.referrer_id = $1 AND pr.type = 'deposit' AND pr.status = 'approved') AS max_deposit,
                (SELECT COUNT(*) FROM referral_clicks WHERE referrer_user_id = $1)::int AS clicks,
                (SELECT COUNT(DISTINCT rf.referred_id) FROM referrals rf JOIN payment_requests pr ON pr.user_id = rf.referred_id WHERE rf.referrer_id = $1 AND pr.type = 'deposit' AND pr.status = 'approved')::int AS deposits,
                (SELECT referral_code FROM users WHERE id = $1) AS code",
        &[&id],
    ))
    .await?;
    let base = rules().pointer("/referral")?;
    let slab_rules = match setting(a.db, "referral_slabs").await? {
        Some(raw) => slabs_of(&raw),
        None => None,
    }
    .or_else(|| base["slabs"].as_array()?.iter().map(|s| Some((s["min"].as_f64()?, s["amount"].as_f64()?))).collect())?;
    let tier_rules = match setting(a.db, "referral_tiers").await? {
        Some(raw) => tiers_of(&raw),
        None => None,
    }
    .unwrap_or_else(|| base["tiers"].clone());
    let tiered = std::env::var("REFERRAL_BONUS_MODE").is_ok_and(|m| m.eq_ignore_ascii_case("tier"));
    let positive = |v: Option<String>| v.map(|v| js::number(&v)).filter(|v| v.is_finite() && *v > 0.0);
    let min_deposit = positive(setting(a.db, "referral_min_deposit").await?).or_else(|| positive(std::env::var("REFERRAL_MIN_DEPOSIT").ok())).or(base["minDeposit"].as_f64())?;
    let cap = positive(setting(a.db, "referral_bonus_cap").await?).or(base["cap"].as_f64())?;
    let multiplier = positive(setting(a.db, "turnover_multiplier").await?).or(rewards::rule("/turnover/multiplier"))?;
    let steps: Vec<(f64, f64)> = slab_rules.into_iter().map(|(min, amount)| (min, amount.min(cap))).collect();
    let mut slabs = Vec::new();
    for (i, (min, amount)) in steps.iter().enumerate() {
        slabs.push(json!({ "min": num(*min)?, "max": match steps.get(i + 1) { Some(next) => num(next.0 - 1.0)?, None => Value::Null }, "amount": num(*amount)? }));
    }
    let deposit = n(&c["max_deposit"])?;
    let next = match steps.iter().take_while(|s| deposit >= s.0).count() {
        0 => json!({ "state": "first", "needDeposit": num(steps[0].0)?, "bonus": num(steps[0].1)? }),
        i if i == steps.len() => json!({ "state": "max", "needDeposit": null, "bonus": num(steps[i - 1].1)? }),
        i => json!({ "state": "up", "needDeposit": num(steps[i].0)?, "bonus": num(steps[i].1)? }),
    };
    let (total, success) = (c["total"].as_i64()?, c["success"].as_i64()?);
    let base_url = a.base_url.clone()?;
    let share = match c["code"].as_str().filter(|s| !s.is_empty()) {
        None => Value::Null,
        Some(code) => {
            let (link, text) = (format!("{base_url}/register?ref={}", encode(code)), a.say.get("ref_share_text"));
            let (u, t) = (encode(&link), encode(&text));
            json!({
                "link": link, "whatsapp": format!("https://wa.me/?text={}", encode(format!("{text} {link}").trim())), "telegram": format!("https://t.me/share/url?url={u}&text={t}"),
                "facebook": format!("https://www.facebook.com/sharer/sharer.php?u={u}"), "messenger": format!("fb-messenger://share/?link={u}")
            })
        }
    };
    let stats = json!({
        "totalReferrals": total, "successfulReferrals": success, "pendingReferrals": (total - success).max(0), "nextStep": if tiered { Value::Null } else { next }, "totalEarnings": num(n(&c["earned"])?)?,
        "nextBonus": if tiered { livo_core::money::referral_tier(&json!({ "ordinal": success + 1, "tiers": tier_rules }))["amount"].clone() } else { Value::Null },
        "program": { "mode": if tiered { "tier" } else { "slab" }, "minDeposit": num(min_deposit)?, "cap": num(cap)?, "slabs": slabs, "tiers": tier_rules, "turnover": { "sports": num(multiplier)?, "casino": num(multiplier)? } },
        "history": rows(a.db, "SELECT rc.id, rc.level, rc.amount, rc.reason, rc.created_at, u.username AS from_username FROM referral_commissions rc LEFT JOIN users u ON rc.from_user_id = u.id WHERE rc.earner_id = $1 ORDER BY rc.created_at DESC LIMIT 20", &[&id]).await?,
        "team": rows(a.db, "SELECT u.username, u.created_at, r.first_deposit_done, COALESCE(rr.status IN ('paid','legacy_paid'), false) AS signup_bonus_paid, rr.status AS reward_status FROM referrals r JOIN users u ON r.referred_id = u.id LEFT JOIN referral_rewards rr ON rr.referred_user_id = r.referred_id WHERE r.referrer_id = $1 ORDER BY r.created_at DESC LIMIT 50", &[&id]).await?
    });
    let mut user = a.user?.raw.clone();
    user["referral_code"] = Some(c["code"].clone()).filter(|c| js::truthy(c)).unwrap_or_default();
    Some(json!({ "user": user, "referralCount": total, "stats": stats, "funnel": { "clicks": c["clicks"], "signups": total, "deposits": c["deposits"] }, "baseUrl": base_url, "share": share }))
}

/// services/deviceTracking.js parseUserAgent
pub fn device(agent: &str) -> (&'static str, &'static str, &'static str) {
    let ua = agent.to_ascii_lowercase();
    let has = |s: &str| ua.contains(s);
    let apple_phone = has("iphone") || has("ipad");
    let os = match () {
        _ if has("windows nt 10") => "Windows 10/11",
        _ if has("windows nt") => "Windows",
        _ if has("mac os x") && !apple_phone => "macOS",
        _ if has("iphone") => "iOS",
        _ if has("ipad") => "iPadOS",
        _ if has("android") => "Android",
        _ if has("linux") => "Linux",
        _ => "Unknown OS",
    };
    let browser = match () {
        _ if has("edg/") => "Edge",
        _ if has("opr/") || has("opera") => "Opera",
        _ if has("samsungbrowser") => "Samsung Internet",
        _ if has("chrome/") => "Chrome",
        _ if has("crios/") => "Chrome (iOS)",
        _ if has("fxios/") => "Firefox (iOS)",
        _ if has("firefox/") => "Firefox",
        _ if has("safari/") && has("version/") => "Safari",
        _ => "Unknown Browser",
    };
    let kind = if has("ipad") || has("tablet") { "Tablet" } else if has("mobile") || has("iphone") || has("android") { "Mobile" } else { "Desktop" };
    (os, browser, kind)
}
async fn logins(a: &Asked<'_>, id: i32, limit: i64, offset: i64) -> Option<Vec<Value>> {
    let mut list = rows(a.db, LOGINS, &[&id, &limit, &offset]).await?;
    for l in &mut list {
        let (os, browser, kind) = device(l["user_agent"].as_str().unwrap_or(""));
        l["os"] = os.into();
        l["browser"] = browser.into();
        l["deviceType"] = kind.into();
    }
    Some(list)
}
async fn login_history(a: &Asked<'_>, id: i32) -> Option<Value> {
    let page = match a.query.get("page") {
        Some(p) => p.parse::<i64>().ok().filter(|p| (1..100_000).contains(p))?,
        None => 1,
    };
    let mut list = logins(a, id, 21, (page - 1) * 20).await?;
    let more = list.len() > 20;
    list.truncate(20);
    Some(json!({ "logins": list, "page": page, "hasMore": more }))
}

async fn wallets(a: &Asked<'_>, id: i32) -> Option<(Vec<Value>, Vec<Value>)> {
    Some(rows(a.db, "SELECT id, bank_name, account_number, wallet_kind FROM bank_cards WHERE user_id = $1 ORDER BY created_at DESC", &[&id]).await?.into_iter().partition(|c| c["wallet_kind"] != "crypto"))
}

async fn security(a: &Asked<'_>, id: i32, tab: Option<&str>) -> Option<Value> {
    let active = match tab {
        Some("login-password" | "transaction-password") => "security",
        Some(t @ ("personal" | "bank" | "security" | "devices")) => t,
        _ => "personal",
    };
    let cards = rows(a.db, "SELECT id, user_id, bank_name, account_number, holder_name, wallet_kind, created_at FROM bank_cards WHERE user_id = $1 ORDER BY created_at DESC", &[&id]).await?;
    let (crypto, wallet) = (cards.iter().any(|c| c["wallet_kind"] == "crypto"), cards.iter().any(|c| c["wallet_kind"] != "crypto"));
    let u = first(
        a.db,
        "SELECT email, email_verified, last_verification_sent_at, password_changed_at, withdraw_pin_hash IS NOT NULL AND withdraw_pin_hash <> '' AS pin, withdraw_pin_created_at, withdraw_pin_updated_at,
                COALESCE(withdraw_pin_locked_until > NOW(), false) AS locked, GREATEST(0, EXTRACT(EPOCH FROM (withdraw_pin_locked_until - NOW())) * 1000)::bigint AS locked_ms FROM users WHERE id = $1",
        &[&id],
    )
    .await?;
    let hold = crate::payments::held(a.db, id, a.say).await?;
    let sessions = rows(
        a.db,
        "SELECT id, device_name, browser, os, device_type, ip, location, is_new_device, is_trusted, trusted_at, device_label, created_at, last_activity, COALESCE(sid = $2, false) AS is_current
           FROM device_sessions WHERE user_id = $1 AND revoked_at IS NULL ORDER BY last_activity DESC",
        &[&id, &a.sid],
    )
    .await?;
    let recent = logins(a, id, 5, 0).await?;
    let activity = rows(
        a.db,
        "(SELECT 'login' AS kind, created_at, NULL::numeric AS amount FROM login_logs WHERE user_id=$1 ORDER BY created_at DESC LIMIT 5)
         UNION ALL (SELECT type AS kind, created_at, amount FROM payment_requests WHERE user_id=$1 AND status='approved' ORDER BY created_at DESC LIMIT 5)
         UNION ALL (SELECT CASE WHEN type='vip_upgrade' THEN 'vip_upgrade' ELSE 'reward_claim' END AS kind, created_at, amount FROM coin_transactions WHERE user_id=$1 AND amount > 0
                      AND type IN ('badge','mission','loyalty_redeem','weekly_cashback','monthly_reward','social_share','daily_bonus','cashback','free_bet','lucky_wheel','vip_upgrade','win_streak') ORDER BY created_at DESC LIMIT 5)
         ORDER BY created_at DESC LIMIT 10",
        &[&id],
    )
    .await?;
    let me = &a.user?.raw;
    let complete = js::truthy(&me["full_name"]) && js::truthy(&me["phone"]);
    let score = [complete, crypto, wallet, !u["password_changed_at"].is_null(), u["pin"] == true].iter().filter(|b| **b).count() * 20;
    Some(json!({
        "bankCards": cards, "hasCryptoWallet": crypto, "hasEwallet": wallet,
        "pinStatus": { "configured": u["pin"], "createdAt": u["withdraw_pin_created_at"], "updatedAt": u["withdraw_pin_updated_at"], "locked": u["locked"], "remainingMs": if u["locked"] == true { u["locked_ms"].clone() } else { 0.into() } },
        "activeSessions": sessions, "lastLogin": recent.first(), "recentLogins": recent,
        "emailStatus": { "verified": u["email_verified"] == true, "hasEmail": js::truthy(&u["email"]), "lastSentAt": u["last_verification_sent_at"] },
        "passwordChangedAt": u["password_changed_at"], "recentActivity": activity, "loadError": false, "personalInfoComplete": complete,
        "safetyScore": score, "safetyLevel": if score >= 80 { "high" } else if score >= 40 { "medium" } else { "low" }, "activeTab": active, "resetHoldMessage": hold, "isDetail": tab.is_some()
    }))
}

const TABS: [&str; 7] = ["all", "slots", "live", "poker", "sports", "fishing", "lottery"];
async fn history(a: &Asked<'_>, id: i32) -> Option<Value> {
    bets(a.db, a.query, a.tz, id, 200).await
}
/// services/betHistory.js getBetHistory
pub async fn bets(db: &Client, query: &HashMap<String, String>, tz: &str, id: i32, limit: i64) -> Option<Value> {
    let q = |k: &str| query.get(k).map(String::as_str).unwrap_or("");
    let one_of = |v: &str, list: &[&str]| list.contains(&v).then(|| v.to_string());
    let day = |v: &str| {
        let good = v.len() == 10 && v.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
        if good && crate::admin::normal_day(v).is_some() { v.to_string() } else { String::new() }
    };
    let tab = one_of(q("tab"), &TABS).unwrap_or_else(|| "all".into());
    let status = one_of(q("status"), &["won", "lost", "pending", "void"]).unwrap_or_default();
    let quick = one_of(q("quick"), &["today", "yesterday", "7days", "30days"]).unwrap_or_default();
    let (mut from, mut to) = (day(q("from")), day(q("to")));
    let everything = !q("all").is_empty();
    let back = |a_: i32, b: i32| async move {
        let r = db.query_one("SELECT ((NOW() AT TIME ZONE $1::text)::date - $2::int)::text, ((NOW() AT TIME ZONE $1::text)::date - $3::int)::text", &[&tz, &a_, &b]).await.noted()?;
        Some((r.try_get::<_, String>(0).noted()?, r.try_get::<_, String>(1).noted()?))
    };
    match quick.as_str() {
        "30days" => (from, to) = back(29, 0).await?,
        "today" => (from, to) = back(0, 0).await?,
        "yesterday" => (from, to) = back(1, 1).await?,
        "7days" => (from, to) = back(7, 0).await?,
        _ if from.is_empty() && to.is_empty() && !everything => (from, to) = back(6, 0).await?,
        _ => {}
    }
    let shown = if !quick.is_empty() { quick } else if everything { "all".into() } else if !from.is_empty() || !to.is_empty() { String::new() } else { "7days".into() };
    let sql = include_str!("../sql/bet_history.sql");
    let when = "($2 = '' OR at >= NULLIF($2, '')::date::timestamp AT TIME ZONE $4::text) AND ($3 = '' OR at < (NULLIF($3, '')::date + 1)::timestamp AT TIME ZONE $4::text)";
    let mut items = rows(
        db,
        &format!("{sql} SELECT id, tab, title, detail, stake, win, status, at FROM rows WHERE {when} AND ($5 = 'all' OR tab = $5) AND ($6 = '' OR status = $6) ORDER BY at DESC, id DESC LIMIT $7"),
        &[&id, &from, &to, &tz, &tab, &status, &limit],
    )
    .await?;
    for i in &mut items {
        i["stake"] = num(n(&i["stake"])?)?;
        i["win"] = num(n(&i["win"])?)?;
    }
    let sums = rows(
        db,
        &format!("{sql} SELECT tab, COUNT(*)::int AS n, COALESCE(SUM(stake), 0) AS stake, COALESCE(SUM(stake) FILTER (WHERE status IN ('won','lost')), 0) AS valid, COALESCE(SUM(win) FILTER (WHERE status IN ('won','lost')), 0) AS win FROM rows WHERE {when} GROUP BY tab"),
        &[&id, &from, &to, &tz],
    )
    .await?;
    let line = |c: i64, s: f64, v: f64, w: f64| Some(json!({ "n": c, "stake": num(s)?, "valid": num(v)?, "win": num(w)?, "pnl": num(w - v)? }));
    let (mut found, mut all) = (HashMap::new(), (0, 0.0, 0.0, 0.0));
    for r in &sums {
        let (c, s, v, w) = (r["n"].as_i64()?, n(&r["stake"])?, n(&r["valid"])?, n(&r["win"])?);
        found.insert(r["tab"].as_str()?.to_string(), line(c, s, v, w)?);
        all = (all.0 + c, all.1 + s, all.2 + v, all.3 + w);
    }
    found.insert("all".into(), line(all.0, all.1, all.2, all.3)?);
    let empty = line(0, 0.0, 0.0, 0.0)?;
    let by: Map<String, Value> = TABS.iter().map(|t| (t.to_string(), found.get(*t).unwrap_or(&empty).clone())).collect();
    Some(json!({ "filter": { "tab": tab, "status": status, "from": from, "to": to, "quick": shown }, "tabs": TABS, "items": items, "summary": by[&tab], "byTab": by }))
}

/// services/betStats.js, সব সময়ের
async fn stats(a: &Asked<'_>, id: i32) -> Option<Value> {
    let r = first(
        a.db,
        "WITH b AS (SELECT status, CASE WHEN bet_type = 'lay' THEN liability ELSE stake END AS risk, CASE WHEN potential_payout > 0 THEN potential_payout WHEN bet_type = 'lay' THEN stake + liability ELSE stake * odd END AS paid
                      FROM bets WHERE user_id = $1 AND COALESCE(is_demo, false) = false
                    UNION ALL SELECT status, stake, potential_win FROM accumulators WHERE user_id = $1)
         SELECT COUNT(*) FILTER (WHERE status = 'won')::int AS won, COUNT(*) FILTER (WHERE status = 'lost')::int AS lost, COUNT(*) FILTER (WHERE status = 'pending')::int AS pending,
                COALESCE(SUM(risk) FILTER (WHERE status IN ('won','lost')), 0) AS settled, COALESCE(SUM(risk) FILTER (WHERE status = 'pending'), 0) AS open, COALESCE(SUM(paid) FILTER (WHERE status = 'won'), 0) AS paid FROM b",
        &[&id],
    )
    .await?;
    let count = |k: &str| r[k].as_i64();
    let (settled, paid) = (n(&r["settled"])?, n(&r["paid"])?);
    Some(json!({ "total": count("won")? + count("lost")? + count("pending")?, "won": r["won"], "lost": r["lost"], "pending": r["pending"], "total_staked": num(settled + n(&r["open"])?)?, "total_won_amount": num(paid)?, "net_profit": num(paid - settled)? }))
}

pub async fn app_release(db: &Client) -> Option<Value> {
    first(db, "SELECT version FROM site_app_release WHERE id = 1", &[]).await
}

/// (টেমপ্লেট, তথ্য); path = "/profile/"-এর পরের অংশ
pub async fn page(a: &Asked<'_>, name: &str) -> Option<(&'static str, Value)> {
    let id = a.user?.id;
    let own = |mut v: Value| {
        if v.get("user").is_none() {
            v["user"] = a.user.map_or(Value::Null, |u| u.raw.clone());
        }
        v
    };
    let (view, data) = match name {
        "wheel" => ("profile/wheel", wheel(a, id).await?),
        "missions" => ("profile/missions", json!({ "missions": rewards::missions_page(a.db, id, a.tz).await? })),
        "rewards" => {
            let all = badges(a, id).await?;
            let earned: Vec<Value> = all.iter().filter(|b| b["earned"] == true).cloned().collect();
            let mut ready = rewards::reward_badges(a.db, id, a.tz).await?;
            ready.as_object_mut()?.shift_remove("ok");
            let preview = json!({ "totalCount": all.len(), "earnedCount": earned.len(), "earned": earned.iter().take(6).collect::<Vec<_>>() });
            ("profile/rewards", json!({ "reward": daily(a, id).await?, "badgesPreview": preview, "rewardBadges": ready, "vip": vip(a, id).await? }))
        }
        "cashback" => ("profile/cashback", json!({ "cashback": cashback(a, id).await? })),
        "vip" => ("profile/vip", json!({ "vip": vip(a, id).await?, "cards": cards(a, id).await? })),
        "referral" => ("profile/referral", referral(a, id).await?),
        "loyalty" => ("profile/loyalty", json!({ "loyalty": loyalty(a, id).await?, "vip": vip(a, id).await? })),
        "streak" => ("profile/streak", json!({ "streak": streak(a, id).await? })),
        "badges" => ("profile/badges", json!({ "badges": badges(a, id).await? })),
        "freebet" => ("profile/freebet", json!({ "freebets": rows(a.db, "SELECT id, amount, reason, status, created_at, used_at FROM free_bets WHERE user_id = $1 ORDER BY created_at DESC LIMIT 30", &[&id]).await? })),
        "periodic" => ("profile/periodic", periodic(a, id).await?),
        "share" => ("profile/share", json!({ "share": share_status(a, id).await?, "baseUrl": a.base_url.clone()? })),
        "contest" => ("profile/contest", contest(a, id).await?),
        "login-history" => ("profile/login-history", login_history(a, id).await?),
        "app-download" => ("profile/app-download", json!({ "release": app_release(a.db).await? })),
        "history" | "stats" => ("profile/history", json!({ "h": history(a, id).await?, "page": name })),
        "security" => ("profile/security", security(a, id, None).await?),
        n => ("profile/security", security(a, id, Some(n.strip_prefix("security/").filter(|t| !t.is_empty() && t.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'))?)).await?),
    };
    Some((view, own(data)))
}

pub fn feature(name: &str) -> Option<&'static str> {
    match name {
        "wheel" => Some("lucky_wheel"),
        "missions" => Some("missions"),
        "rewards" => Some("daily_rewards"),
        "cashback" => Some("cashback"),
        "vip" => Some("vip"),
        "referral" => Some("referral"),
        "freebet" => Some("free_bet"),
        _ => None,
    }
}
pub fn is_page(name: &str) -> bool {
    matches!(
        name,
        "wheel" | "missions" | "rewards" | "cashback" | "vip" | "referral" | "loyalty" | "streak" | "badges" | "freebet" | "periodic" | "share" | "contest" | "login-history" | "app-download" | "history" | "stats" | "security"
    ) || name.starts_with("security/")
}

/// routes/profile.js PM_FRAGMENTS: পপ-আপের ভেতরের অংশ
pub fn modal(name: &str) -> Option<&'static str> {
    const ALL: [&str; 23] = [
        "profile/modals/streak", "profile/modals/badges", "profile/modals/vip", "profile/modals/login-history", "profile/modals/referral", "profile/modals/feedback", "profile/modals/share", "profile/modals/responsible",
        "profile/modals/loyalty", "profile/modals/cards", "profile/modals/app-download", "profile/modals/support", "profile/modals/claim-center", "profile/modals/security-personal", "profile/modals/security-card-add",
        "profile/modals/security-password", "profile/modals/security-devices", "profile/modals/security-pin-create", "profile/modals/security-pin-change", "profile/modals/security-pin-reset", "profile/modals/transactions",
        "profile/modals/history", "profile/modals/stats",
    ];
    ALL.into_iter().find(|v| v.strip_prefix("profile/modals/") == Some(name))
}
pub async fn modal_data(a: &Asked<'_>, view: &str) -> Option<Value> {
    let id = a.user?.id;
    let mut out = match view.strip_prefix("profile/modals/")? {
        "streak" => json!({ "streak": streak(a, id).await? }),
        "badges" => json!({ "badges": badges(a, id).await? }),
        "vip" => json!({ "vip": vip(a, id).await?, "cards": cards(a, id).await? }),
        "login-history" => login_history(a, id).await?,
        "referral" => {
            let all = referral(a, id).await?;
            json!({ "stats": all["stats"], "funnel": all["funnel"], "share": all["share"] })
        }
        "share" => json!({ "share": share_status(a, id).await?, "baseUrl": a.base_url.clone()? }),
        "responsible" => json!({ "rg": first(a.db, "SELECT daily_deposit_limit, self_exclude_until FROM users WHERE id = $1", &[&id]).await? }),
        "loyalty" => json!({ "loyalty": loyalty(a, id).await?, "vip": vip(a, id).await? }),
        "cards" => {
            let (cards, crypto) = wallets(a, id).await?;
            json!({ "cards": cards, "cryptoCards": crypto })
        }
        "app-download" => json!({ "release": app_release(a.db).await? }),
        "transactions" => json!({ "transactions": rows(a.db, "SELECT id, amount, type, description, created_at FROM coin_transactions WHERE user_id = $1 ORDER BY created_at DESC LIMIT 15", &[&id]).await? }),
        "history" => json!({ "bets": rows(a.db, "SELECT b.id, b.match_id, b.market_type, b.runner, b.odd, b.stake, b.status, b.created_at, b.side, b.liability, b.bet_type, b.potential_payout, m.title, m.team_a, m.team_b FROM bets b LEFT JOIN matches m ON b.match_id = m.id WHERE b.user_id = $1 ORDER BY b.created_at DESC LIMIT 15", &[&id]).await? }),
        "stats" => json!({ "stats": stats(a, id).await? }),
        _ => json!({}),
    };
    out["user"] = a.user?.raw.clone();
    Some(out)
}

/// routes/extra.js GET /invitation
pub async fn invitation(a: &Asked<'_>) -> Option<Value> {
    let r = first(
        a.db,
        "SELECT u.referral_code, (SELECT COUNT(*) FROM users x WHERE x.referred_by_id = u.id)::int AS n, (SELECT COALESCE(SUM(amount),0) FROM referral_commissions WHERE earner_id = u.id) AS earned FROM users u WHERE u.id = $1",
        &[&a.user?.id],
    )
    .await?;
    let code = r["referral_code"].as_str().filter(|c| !c.is_empty()).unwrap_or("N/A");
    Some(json!({ "referralCode": code, "referralLink": format!("{}/register?ref={}", a.base_url.clone()?, encode(code)), "referralCount": r["n"], "bonusEarned": num(n(&r["earned"])?)? }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agents() {
        assert_eq!(device("Mozilla/5.0 (Linux; Android 14; SM) AppleWebKit Chrome/126 Mobile Safari/537"), ("Android", "Chrome", "Mobile"));
        assert_eq!(device("Mozilla/5.0 (iPhone; CPU iPhone OS 17 like Mac OS X) Version/17 Mobile Safari/604"), ("iOS", "Safari", "Mobile"));
        assert_eq!(device(""), ("Unknown OS", "Unknown Browser", "Desktop"));
        assert_eq!(encode("ক /a&b"), "%E0%A6%95%20%2Fa%26b");
    }
}
