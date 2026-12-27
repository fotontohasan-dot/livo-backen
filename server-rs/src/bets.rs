//! বাজি বসানো: একক (routes/matches.js POST /:id/bet) ও অ্যাকুমুলেটর (services/accumulator.js)।
//!
//! ম্যাচ বা মার্কেট বন্ধ, পুরনো অডস, সীমা, কম ব্যালেন্স: ট্রানজেকশন ফিরে যায়, কারণটা উত্তরে। একই স্লিপ আবার এলে আগেরটাই ফেরত।
//! অডস সবসময় ডাটাবেসের, ক্লায়েন্টের নয়।
use livo_core::{js, money};
use serde_json::{json, Value};
use tokio_postgres::Transaction;

use crate::claims::{Done, Said};
use crate::db::Noted;
use crate::rewards::{number, rule};
use crate::texts::Texts;

struct Pick {
    match_id: i32,
    market_id: i32,
    runner: Option<String>,
}

/// JS Number(মান); না থাকলে NaN
fn num(v: &Value, key: &str) -> f64 {
    match v.get(key) {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => js::number(s),
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(_) => f64::NAN,
    }
}
/// JS String(মান); তালিকা বা বস্তু হলে None
fn word(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(js::num_str(n.as_f64()?)),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}
fn is_id(n: f64) -> bool {
    n > 0.0 && n.fract() == 0.0 && n <= 9_007_199_254_740_991.0
}
/// ডাটাবেসের id; এর চেয়ে বড় হলে None
fn id(n: f64) -> Option<i32> {
    (is_id(n) && n <= f64::from(i32::MAX)).then_some(n as i32)
}
/// services/layBet.js normalizeBetType; ভেতরের None = ভুল
fn side(v: Option<&Value>) -> Option<bool> {
    let t = match v {
        None | Some(Value::Null) => "back".to_string(),
        v => word(v)?,
    };
    match js::trim(&t).to_lowercase().as_str() {
        "lay" => Some(true),
        "back" => Some(false),
        _ => None,
    }
}

/// স্লিপের চিহ্ন: একই চিহ্নে একটার বেশি বাজি বসে না
pub fn valid_reference(s: &str) -> bool {
    (8..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// services/oddsResolver.js toValidOdd
fn valid_odd(v: Option<&Value>) -> Option<f64> {
    let n = match v? {
        Value::Number(n) => n.as_f64()?,
        Value::String(s) => js::trim(s).parse().ok()?,
        _ => return None,
    };
    Some(money::money_valid_odd(n)).filter(|o| !o.is_nan())
}

struct Market {
    kind: String,
    name: String,
    odd: f64,
}

type Verdict = Option<Result<Done, Said>>;
/// কেন বসল না: (HTTP স্ট্যাটাস, কোড, বার্তার key, {value})
struct Stop(u16, &'static str, &'static str, Option<f64>);

pub struct Bettor<'a> {
    pub tx: &'a Transaction<'a>,
    pub user: i32,
    pub tz: &'a str,
    pub say: &'a Texts,
    /// ফিডের তথ্য এর চেয়ে পুরনো হলে বাজি নেওয়া হয় না
    pub max_age_ms: f64,
    /// Idempotency-Key হেডার
    pub header: &'a str,
}

impl Bettor<'_> {
    /// on: একক বাজির ম্যাচ; None = অ্যাকুমুলেটর। বাইরের None = ডাটাবেসের সমস্যা
    pub async fn place(&self, on: Option<i32>, body: &Value) -> Verdict {
        match on {
            Some(m) => self.single(m, body).await,
            None => self.acca(body).await,
        }
    }
    /// ডাটাবেসের সমস্যায় উত্তর
    pub fn trouble(say: &Texts, on: Option<i32>) -> Said {
        match on {
            Some(_) => Said::Json(500, json!({ "success": false, "message": say.get("common_server_error_short") })),
            None => Said::Json(200, json!({ "success": false, "message": say.get("common_server_error") })),
        }
    }
    fn no(status: u16, message: impl Into<String>) -> Verdict {
        Some(Err(Said::Json(status, json!({ "success": false, "message": message.into() }))))
    }
    fn stop(&self, s: Stop) -> Verdict {
        let message = s.3.map_or_else(|| self.say.get(s.2), |v| self.say.with(s.2, js::num_str(v)));
        let mut v = json!({ "success": false });
        if !s.1.is_empty() {
            v["code"] = s.1.into();
        }
        if s.2 == "auto_suspend_sports_msg" {
            v["suspended"] = true.into();
        }
        v["message"] = message.into();
        Some(Err(Said::Json(s.0, v)))
    }
    /// স্লিপের চিহ্ন; Err = ভুল
    fn reference(&self, body: &Value, cut: bool) -> Result<Option<String>, ()> {
        let raw = Some(self.header.to_string()).filter(|h| !h.is_empty()).or_else(|| word(body.get("client_ref")).filter(|r| !r.is_empty()));
        match raw.map(|r| if cut { r.chars().take(64).collect() } else { r }) {
            Some(r) if !valid_reference(&r) => Err(()),
            r => Ok(r),
        }
    }
    /// একই স্লিপ একসাথে দুবার এলে দ্বিতীয়টা প্রথমটার শেষ হওয়া পর্যন্ত থামে
    async fn turn(&self, table: &str, reference: &str) -> Option<()> {
        self.tx.execute("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))", &[&format!("{table}:{}:{reference}", self.user)]).await.noted().map(|_| ())
    }

    async fn setting(&self, key: &str) -> Option<Option<String>> {
        match self.tx.query_opt("SELECT value::text FROM site_settings WHERE key = $1", &[&key]).await.noted()? {
            Some(r) => r.try_get(0).noted(),
            None => Some(None),
        }
    }
    /// Number(getSetting(key)); বৈধ না হলে None
    async fn amount(&self, key: &str, default: f64) -> Option<Option<f64>> {
        Some(Some(self.setting(key).await?.map_or(default, |v| js::number(&v))).filter(|n| n.is_finite() && *n > 0.0))
    }

    /// সব ম্যাচ, তারপর সব মার্কেট (ফিড ও অ্যাডমিনের একই ক্রম), id ধরে; FOR SHARE তাই একসাথে অনেক বাজি চলে, বন্ধ করা অপেক্ষা করে
    async fn markets(&self, picks: &[Pick], lay: bool, single: bool) -> Option<Result<Vec<Market>, Stop>> {
        let (matches, markets): (Vec<i32>, Vec<i32>) = picks.iter().map(|p| (p.match_id, p.market_id)).unzip();
        let games = self
            .tx
            .query(
                "SELECT id, LOWER(COALESCE(status, '')) IN ('finished', 'completed', 'cancelled', 'canceled', 'abandoned')
                        OR COALESCE(provider IS NULL AND start_time IS NOT NULL AND start_time <= (NOW() AT TIME ZONE 'UTC'), false),
                        COALESCE(provider, '') <> '' AND (synced_at IS NULL OR EXTRACT(EPOCH FROM (NOW() AT TIME ZONE 'UTC') - synced_at)::float8 * 1000 > $2),
                        EXISTS (SELECT 1 FROM integration_suspend s WHERE s.suspended AND s.name = 'sports:' || provider)
                   FROM matches WHERE id = ANY($1) ORDER BY id FOR SHARE OF matches",
                &[&matches, &self.max_age_ms],
            )
            .await
            .noted()?;
        let rows = self
            .tx
            .query("SELECT id, match_id, type::text, name, status::text, odds, depth, runner_status FROM markets WHERE id = ANY($1) ORDER BY id FOR SHARE", &[&markets])
            .await
            .noted()?;
        // একক বাজির বার্তাগুলো আলাদা আলাদা, অ্যাকুমুলেটরে সব HTTP 200
        let closed = if single { "matches_market_closed" } else { "accumulator_market_closed" };
        let at = |n: u16| if single { n } else { 200 };
        let mut out = Vec::new();
        for p in picks {
            let game = games.iter().find(|r| r.try_get::<_, i32>(0).noted() == Some(p.match_id));
            let row = rows.iter().find(|r| r.try_get::<_, i32>(0).noted() == Some(p.market_id));
            let ours = match row {
                Some(r) => r.try_get::<_, Option<i32>>(1).noted()? == Some(p.match_id),
                None => false,
            };
            let open = match row {
                Some(r) => r.try_get::<_, Option<String>>(4).noted()?.as_deref() == Some("open"),
                None => false,
            };
            if !single && !(game.is_some() && ours && open) {
                return Some(Err(Stop(200, "", closed, None)));
            }
            let Some(g) = game else { return Some(Err(Stop(404, "", "matches_market_not_found", None))) };
            if g.try_get::<_, bool>(1).noted()? {
                return Some(Err(Stop(at(409), "MATCH_CLOSED", closed, None)));
            }
            if g.try_get::<_, bool>(2).noted()? {
                eprintln!("[STALE_DATA] বাজি প্রত্যাখ্যাত: match={}", p.match_id);
                return Some(Err(Stop(at(503), "STALE_ODDS", "matches_data_stale", None)));
            }
            if g.try_get::<_, bool>(3).noted()? {
                eprintln!("[AUTO_SUSPEND] বাজি প্রত্যাখ্যাত (প্রোভাইডার সাসপেন্ড): match={}", p.match_id);
                return Some(Err(Stop(at(503), "STALE_ODDS", "auto_suspend_sports_msg", None)));
            }
            if !ours {
                return Some(Err(Stop(400, "", "matches_market_not_found", None)));
            }
            if !open {
                return Some(Err(Stop(400, "", closed, None)));
            }
            let r = row?;
            let json = |i: usize| r.try_get::<_, Option<Value>>(i).noted().map(Option::unwrap_or_default);
            let (odds, depth, runners) = (json(5)?, json(6)?, json(7)?);
            let runner = p.runner.as_deref().unwrap_or("undefined");
            let entry = depth.get(runner);
            if runners.get(runner).and_then(Value::as_str).is_some_and(|s| s.eq_ignore_ascii_case("suspended")) || entry.is_some_and(|e| e["suspended"] == true) {
                return Some(Err(Stop(at(400), "RUNNER_SUSPENDED", if single { "" } else { closed }, None)));
            }
            let price = if p.runner.as_deref().is_none_or(str::is_empty) {
                None
            } else if lay {
                entry.and_then(|e| valid_odd(e.get("lay")))
            } else {
                valid_odd(if odds.is_object() { odds.get(runner) } else { Some(&odds) })
            };
            let Some(odd) = price else { return Some(Err(Stop(at(400), "", if single { "matches_invalid_odds" } else { "accumulator_invalid_odds" }, None))) };
            out.push(Market { kind: r.try_get(2).noted()?, name: r.try_get(3).noted()?, odd });
        }
        Some(Ok(out))
    }

    /// এক বাজিতে সর্বোচ্চ ফেরত ও দিনে সর্বোচ্চ বাজি (bettingGuard.js, betLimits.js), তারপর টাকা কাটা। ফেরত: নতুন ব্যালেন্স
    async fn charge(&self, risk: f64, payout: f64, single: bool) -> Option<Result<String, Stop>> {
        let at = if single { 400 } else { 200 };
        let read = |raw: Option<String>, min: i64, max: i64| raw.and_then(|raw| money::parse_number(&json!({ "raw": raw, "min": min, "max": max, "decimals": 0 })).as_f64()).filter(|n| *n > 0.0);
        let limit = read(self.setting("max_win").await?, 1, 1_000_000_000).unwrap_or(1_000_000.0);
        if payout > limit {
            return Some(Err(Stop(at, "MAX_WIN", "bet_max_win", Some(limit))));
        }
        if let Some(max) = read(self.setting("max_daily_bets").await?, 0, 100_000) {
            self.tx.query_one("SELECT id FROM users WHERE id = $1 FOR UPDATE", &[&self.user]).await.noted()?;
            let n: i64 = self
                .tx
                .query_one(
                    "WITH d AS (SELECT (NOW() AT TIME ZONE $2::text)::date::timestamp AT TIME ZONE $2::text AS start)
                     SELECT (SELECT COUNT(*) FROM bets, d WHERE user_id = $1 AND created_at >= start AND COALESCE(is_demo, false) = false)
                          + (SELECT COUNT(*) FROM accumulators, d WHERE user_id = $1 AND created_at >= start)",
                    &[&self.user, &self.tz],
                )
                .await
                .noted()?
                .try_get(0)
                .noted()?;
            if n as f64 >= max {
                return Some(Err(Stop(at, "DAILY_BET_LIMIT", "bet_daily_limit", Some(max))));
            }
        }
        let left = self
            .tx
            .query_opt("UPDATE users SET coins = coins - $1::text::numeric WHERE id = $2 AND coins >= $1::text::numeric RETURNING coins::text", &[&js::num_str(risk), &self.user])
            .await
            .noted()?;
        match left {
            Some(r) => Some(Ok(r.try_get(0).noted()?)),
            None => Some(Err(Stop(at, "", if single { "payment_insufficient_coins" } else { "common_insufficient_coins" }, None))),
        }
    }

    async fn single(&self, on: i32, b: &Value) -> Verdict {
        if on == 0 {
            return Self::no(400, "Invalid match id");
        }
        let demo = match b.get("demo") {
            None | Some(Value::Null | Value::Bool(false)) => false,
            v => !word(v).is_some_and(|w| matches!(w.as_str(), "false" | "0" | "")),
        };
        if demo {
            return self.stop(Stop(400, "DEMO_DISABLED", "demo_not_available", None));
        }
        let (kind, alias) = (b.get("bet_type"), b.get("side"));
        if kind.is_some() && alias.is_some() && side(kind) != side(alias) {
            return Self::no(400, "bet_type and side disagree");
        }
        let Some(lay) = side(kind.or(alias)) else { return Self::no(400, "Invalid bet type") };
        let market = num(b, "market_id");
        if !is_id(market) {
            return self.stop(Stop(400, "", "matches_market_not_found", None));
        }
        let amount = if matches!(b.get("stake"), Some(Value::Number(_) | Value::String(_))) { num(b, "stake") } else { f64::NAN };
        let Ok(reference) = self.reference(b, true) else { return Self::no(400, "Invalid idempotency key") };
        let min = self.amount("min_bet", 10.0).await?.unwrap_or(10.0);
        let max = self.amount("max_bet", 50_000.0).await?.filter(|m| *m >= min).unwrap_or(50_000.0);
        if amount.is_nan() || amount.is_infinite() || amount.fract() != 0.0 || amount < min {
            return self.stop(Stop(400, "", "bet_min_amount", Some(min)));
        }
        if amount > max {
            return self.stop(Stop(400, "", "bet_max_amount", Some(max)));
        }
        if let Some(r) = &reference {
            self.turn("bets", r).await?;
            if let Some(d) = self.tx.query_opt("SELECT id, bet_type::text, liability, potential_payout FROM bets WHERE user_id = $1 AND client_ref = $2", &[&self.user, r]).await.noted()? {
                let n = |i: usize| d.try_get::<_, Option<i32>>(i).noted();
                let said = json!({ "success": true, "duplicate": true, "betId": d.try_get::<_, i32>(0).noted()?, "betType": d.try_get::<_, Option<String>>(1).noted()?, "liability": n(2)?, "potentialPayout": n(3)?, "message": self.say.get("matches_bet_placed") });
                return Some(Err(Said::Json(200, said)));
            }
        }
        let pick = Pick { match_id: Some(on).filter(|n| *n > 0)?, market_id: id(market)?, runner: word(b.get("runner")) };
        let m = match self.markets(std::slice::from_ref(&pick), lay, true).await? {
            Ok(mut m) => m.pop()?,
            Err(s) if s.1 == "RUNNER_SUSPENDED" => return Some(Err(Said::Json(400, json!({ "success": false, "code": "RUNNER_SUSPENDED", "message": "This selection is suspended" })))),
            Err(s) => return self.stop(s),
        };
        // Back-এ ঝুঁকি stake; Lay-তে liability = stake × (odd − ১)
        let liability = if lay { money::money_lay_liability(amount, m.odd) } else { 0.0 };
        let (risk, payout) = if lay { (liability, amount + liability) } else { (amount, money::money_back_payout(amount, m.odd)) };
        if risk > max {
            return self.stop(Stop(400, "", "bet_max_amount", Some(max)));
        }
        (risk > 0.0).then_some(())?;
        let balance = match self.charge(risk, payout, true).await? {
            Ok(b) => b,
            Err(s) => return self.stop(s),
        };
        let kind = if lay { "lay" } else { "back" };
        let id: i32 = self
            .tx
            .query_one(
                "INSERT INTO bets (user_id, match_id, market_id, market_type, runner, odd, stake, status, is_demo, bet_type, side, liability, potential_payout, client_ref)
                 VALUES ($1, $2, $3, $4, $5, $6::text::numeric, $7::int, 'pending', false, $8, $8, $9::int, $10::int, $11) RETURNING id",
                &[&self.user, &pick.match_id, &pick.market_id, &m.kind, &pick.runner, &js::num_str(m.odd), &id(amount)?, &kind, &(liability as i32), &(payout as i32), &reference],
            )
            .await
            .noted()?
            .try_get(0)
            .noted()?;
        let (label, note) = if lay { ("lay_bet", "লে (লায়াবিলিটি)") } else { ("bet", "বেট") };
        self.tx
            .execute(
                "INSERT INTO coin_transactions (user_id, amount, type, description, ref_bet_id) VALUES ($1, -($2::text::numeric), $3, $4, $5)",
                &[&self.user, &js::num_str(risk), &label, &format!("{note}: {}", m.name), &id],
            )
            .await
            .noted()?;
        let said = json!({ "success": true, "message": self.say.get("matches_bet_placed"), "betType": kind, "liability": number(liability)?, "potentialPayout": number(payout)?, "newBalance": balance });
        Some(Ok(Done { said: Said::Json(200, said), coins: true, after: Some(("bet", id)) }))
    }

    async fn acca(&self, b: &Value) -> Verdict {
        let Ok(reference) = self.reference(b, false) else { return Self::no(400, "Invalid idempotency key") };
        let amount = match b.get("stake") {
            Some(Value::Number(n)) => n.as_f64()?,
            Some(Value::String(s)) if !js::trim(s).is_empty() && js::trim(s).bytes().all(|c| c.is_ascii_digit()) => js::number(s),
            _ => f64::NAN,
        };
        let least = rule("/accumulator/minStake")?;
        if !(is_id(amount) && amount >= least) {
            return self.stop(Stop(200, "", "accumulator_min_stake", Some(least)));
        }
        let max = self.amount("max_bet", 50_000.0).await?.unwrap_or(50_000.0);
        if amount > max {
            return self.stop(Stop(200, "", "bet_max_amount", Some(max)));
        }
        let list = match b.get("selections") {
            Some(Value::String(s)) => serde_json::from_str(s).unwrap_or_default(),
            Some(v) => v.clone(),
            None => Value::Null,
        };
        let list = list.as_array().cloned().unwrap_or_default();
        if list.len() < 2 {
            return self.stop(Stop(200, "", "accumulator_min_selections", None));
        }
        let most = rule("/accumulator/maxSelections")?;
        if list.len() as f64 > most {
            return self.stop(Stop(200, "", "accumulator_max_selections", Some(most)));
        }
        let ids: Vec<(f64, f64)> = list.iter().map(|s| (num(s, "match_id"), num(s, "market_id"))).collect();
        let unique = |f: fn(&(f64, f64)) -> f64| ids.iter().map(|p| f(p).to_bits()).collect::<std::collections::HashSet<_>>().len() == ids.len();
        if !ids.iter().all(|p| is_id(p.0) && is_id(p.1)) || !unique(|p| p.0) || !unique(|p| p.1) {
            return self.stop(Stop(200, "", "accumulator_duplicate_match", None));
        }
        if let Some(r) = &reference {
            self.turn("accas", r).await?;
            if let Some(d) = self.tx.query_opt("SELECT id, total_odd::float8, boost_percent::float8, potential_win::float8 FROM accumulators WHERE user_id = $1 AND client_ref = $2", &[&self.user, r]).await.noted()? {
                let n = |i: usize| d.try_get::<_, Option<f64>>(i).noted().map(Option::unwrap_or_default);
                let win = n(3)?;
                let said = json!({ "success": true, "duplicate": true, "accaId": d.try_get::<_, i32>(0).noted()?, "totalOdd": number(n(1)?)?, "boost": number(n(2)?)?, "potentialWin": number(win)?, "message": self.say.with("accumulator_bet_placed", js::num_str(win)) });
                return Some(Err(Said::Json(200, said)));
            }
        }
        let picks = ids.iter().zip(&list).map(|(p, s)| Some(Pick { match_id: id(p.0)?, market_id: id(p.1)?, runner: word(s.get("runner")) })).collect::<Option<Vec<_>>>()?;
        let markets = match self.markets(&picks, false, false).await? {
            Ok(m) => m,
            Err(s) => return self.stop(s),
        };
        let price = money::acca_price(&json!({ "stake": amount, "odds": markets.iter().map(|m| m.odd).collect::<Vec<_>>() }));
        let [total, boost, win] = ["totalOdd", "boost", "potentialWin"].map(|k| price[k].as_f64());
        let (total, boost, win) = (total?, boost?, win?);
        if let Err(s) = self.charge(amount, win, false).await? {
            return self.stop(s);
        }
        let id: i32 = self
            .tx
            .query_one(
                "INSERT INTO accumulators (user_id, stake, total_odd, boost_percent, potential_win, selection_count, status, client_ref)
                 VALUES ($1, $2::text::numeric, $3::text::numeric, $4::text::numeric, $5::text::numeric, $6, 'pending', $7) RETURNING id",
                &[&self.user, &js::num_str(amount), &js::num_str(total), &js::num_str(boost), &js::num_str(win), &(picks.len() as i32), &reference],
            )
            .await
            .noted()?
            .try_get(0)
            .noted()?;
        for (p, m) in picks.iter().zip(&markets) {
            self.tx
                .execute(
                    "INSERT INTO accumulator_selections (acca_id, match_id, market_id, market_name, runner, odd) VALUES ($1, $2, $3, $4, $5, $6::text::numeric)",
                    &[&id, &p.match_id, &p.market_id, &m.name, &p.runner, &js::num_str(m.odd)],
                )
                .await
                .noted()?;
        }
        self.tx
            .execute("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, -($2::text::numeric), 'accumulator', $3)", &[&self.user, &js::num_str(amount), &format!("অ্যাকুমুলেটর বাজি ({} সিলেকশন)", picks.len())])
            .await
            .noted()?;
        let said = json!({ "success": true, "accaId": id, "totalOdd": number(total)?, "boost": number(boost)?, "potentialWin": number(win)?, "message": self.say.with("accumulator_bet_placed", js::num_str(win)) });
        Some(Ok(Done { said: Said::Json(200, said), coins: false, after: Some(("acca", id)) }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slips() {
        let v = |s: &str| serde_json::from_str::<Value>(s).unwrap();
        assert_eq!((num(&v(r#"{"a":"1e3"}"#), "a"), num(&v(r#"{"a":null}"#), "a")), (1000.0, 0.0));
        assert!(num(&v("{}"), "a").is_nan() && num(&v(r#"{"a":[9]}"#), "a").is_nan());
        assert_eq!((id(9.0), id(0.0), id(1.5), id(9e10), is_id(9e10)), (Some(9), None, None, None, true));
        assert_eq!([None, Some(json!(null)), Some(json!(" LAY ")), Some(json!("back")), Some(json!("x")), Some(json!(1))].map(|s| side(s.as_ref())), [Some(false), Some(false), Some(true), Some(false), None, None]);
    }

    #[test]
    fn odds_and_references() {
        assert_eq!([json!(1.85), json!("2.10"), json!(1), json!(1001), json!("x"), json!(null), json!("2.1abc")].iter().map(|v| valid_odd(Some(v))).collect::<Vec<_>>(), [Some(1.85), Some(2.1), None, None, None, None, None]);
        assert!(valid_reference("abcd-1234_X") && !valid_reference("short") && !valid_reference("has space1") && !valid_reference(&"a".repeat(65)));
    }
}
