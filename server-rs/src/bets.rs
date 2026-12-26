//! বাজি বসানো: একক (routes/matches.js POST /:id/bet) ও অ্যাকুমুলেটর (services/accumulator.js)।
//!
//! এখানে শুধু সফল পথ। ম্যাচ বা মার্কেট বন্ধ, পুরনো অডস, সীমা, কম ব্যালেন্স, একই স্লিপ আবার: যেকোনো কিছু হলে
//! ট্রানজেকশন ফিরে যায় ও `None`, আর Node একই অনুরোধ দেখে ঠিক বার্তাটা দেয়। অডস সবসময় ডাটাবেসের, ক্লায়েন্টের নয়।
use livo_core::{js, money};
use serde_json::{json, Value};
use tokio_postgres::Transaction;

use crate::claims::{Done, Said};
use crate::db::Noted;
use crate::rewards::{number, rule};
use crate::texts::Texts;

#[derive(Debug, PartialEq)]
pub struct Pick {
    match_id: i32,
    market_id: i32,
    runner: String,
}
#[derive(Debug, PartialEq)]
pub enum Slip {
    Single { pick: Pick, lay: bool, stake: i64 },
    Acca { picks: Vec<Pick>, stake: i64 },
}

/// পূর্ণ সংখ্যা, সংখ্যা বা শুধু-অঙ্কের লেখা হিসেবে
fn whole(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n.as_i64(),
        Value::String(s) if !s.is_empty() && s.len() <= 12 && s.bytes().all(|b| b.is_ascii_digit()) => s.parse().ok(),
        _ => None,
    }
    .filter(|n| *n > 0)
}
fn runner(v: &Value) -> Option<String> {
    let s = match v {
        Value::String(s) => s.clone(),
        Value::Number(n) if n.is_u64() => n.to_string(),
        _ => return None,
    };
    (!s.is_empty() && s.len() <= 60 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-.+: ".contains(&b))).then_some(s)
}
/// Node-ও এই ঘরের মান দেখে না; তবু আক্রমণের মতো লেখা হলে Node-এর পাহারা যেন দেখতে পায়
fn ignored(v: &Value) -> bool {
    match v {
        Value::Number(_) => true,
        Value::String(s) => {
            let low = s.to_lowercase();
            s.len() <= 300 && !s.chars().any(|c| "<>$;{}\\`".contains(c)) && !["select", "schema", "proto", "script", "union", "/etc"].iter().any(|w| low.contains(w))
        }
        _ => false,
    }
}
fn pick(o: &serde_json::Map<String, Value>, match_id: i64) -> Option<Pick> {
    Some(Pick { match_id: i32::try_from(match_id).ok()?, market_id: i32::try_from(whole(o.get("market_id")?)?).ok()?, runner: runner(o.get("runner")?)? })
}

impl Slip {
    /// `on`: একক বাজির ম্যাচ; None = অ্যাকুমুলেটর। দ্বিতীয় মান: বডিতে থাকা CSRF টোকেন ও স্লিপের চিহ্ন।
    pub fn parse(on: Option<i32>, body: &[u8]) -> Option<(Slip, Option<String>, Option<String>)> {
        let v: Value = serde_json::from_slice(body).ok()?;
        let o = v.as_object()?;
        let text = |k: &str| match o.get(k) {
            None | Some(Value::Null) => Some(None),
            Some(Value::String(s)) => Some(Some(s.clone())),
            _ => None,
        };
        let (csrf, reference) = (text("_csrf")?, text("client_ref")?);
        let stake = whole(o.get("stake")?)?;
        let slip = match on {
            Some(match_id) => {
                let known = ["_csrf", "client_ref", "stake", "market_id", "runner", "odd", "bet_type"];
                (o.keys().all(|k| known.contains(&k.as_str())) && o.get("odd").is_none_or(ignored)).then_some(())?;
                let lay = match text("bet_type")?.as_deref() {
                    None | Some("back") => false,
                    Some("lay") => true,
                    _ => return None,
                };
                Slip::Single { pick: pick(o, match_id.into())?, lay, stake }
            }
            None => {
                o.keys().all(|k| ["_csrf", "client_ref", "stake", "selections"].contains(&k.as_str())).then_some(())?;
                let picks = o
                    .get("selections")?
                    .as_array()?
                    .iter()
                    .map(|s| {
                        let s = s.as_object()?;
                        let fine = s.iter().all(|(k, v)| match k.as_str() {
                            "match_id" | "market_id" | "runner" => true,
                            "market_name" | "odd" => ignored(v),
                            _ => false,
                        });
                        fine.then(|| pick(s, whole(s.get("match_id")?)?))?
                    })
                    .collect::<Option<Vec<_>>>()?;
                let unique = |f: fn(&Pick) -> i32| picks.iter().map(f).collect::<std::collections::HashSet<_>>().len() == picks.len();
                (picks.len() >= 2 && picks.len() as f64 <= rule("/accumulator/maxSelections")? && unique(|p| p.match_id) && unique(|p| p.market_id)).then_some(())?;
                Slip::Acca { picks, stake }
            }
        };
        Some((slip, csrf, reference))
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
        Value::String(s) => s.parse().ok()?,
        _ => return None,
    };
    Some(money::money_valid_odd(n)).filter(|o| !o.is_nan())
}

struct Market {
    kind: String,
    name: String,
    odd: f64,
}

pub struct Bettor<'a> {
    pub tx: &'a Transaction<'a>,
    pub user: i32,
    pub tz: &'a str,
    pub say: &'a Texts,
    /// ফিডের তথ্য এর চেয়ে পুরনো হলে বাজি নেওয়া হয় না
    pub max_age_ms: f64,
    pub reference: Option<&'a str>,
}

impl Bettor<'_> {
    pub async fn place(&self, slip: &Slip) -> Option<Done> {
        match slip {
            Slip::Single { pick, lay, stake } => self.single(pick, *lay, *stake).await,
            Slip::Acca { picks, stake } => self.acca(picks, *stake).await,
        }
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
    async fn markets(&self, picks: &[&Pick], lay: bool) -> Option<Vec<Market>> {
        let (matches, markets): (Vec<i32>, Vec<i32>) = picks.iter().map(|p| (p.match_id, p.market_id)).unzip();
        let open = self
            .tx
            .query(
                "SELECT id, LOWER(COALESCE(status, '')) IN ('finished', 'completed', 'cancelled', 'canceled', 'abandoned')
                        OR COALESCE(provider IS NULL AND start_time IS NOT NULL AND start_time <= (NOW() AT TIME ZONE 'UTC'), false)
                        OR (COALESCE(provider, '') <> '' AND (synced_at IS NULL OR EXTRACT(EPOCH FROM (NOW() AT TIME ZONE 'UTC') - synced_at)::float8 * 1000 > $2))
                        OR EXISTS (SELECT 1 FROM integration_suspend s WHERE s.suspended AND s.name = 'sports:' || provider)
                   FROM matches WHERE id = ANY($1) ORDER BY id FOR SHARE OF matches",
                &[&matches, &self.max_age_ms],
            )
            .await
            .noted()?;
        if open.len() != matches.len() || open.iter().any(|r| r.try_get::<_, bool>(1).noted() != Some(false)) {
            return None;
        }
        let rows = self
            .tx
            .query("SELECT id, match_id, type::text, name, status::text, odds, depth, runner_status FROM markets WHERE id = ANY($1) ORDER BY id FOR SHARE", &[&markets])
            .await
            .noted()?;
        picks
            .iter()
            .map(|p| {
                let r = rows.iter().find(|r| r.try_get::<_, i32>(0).noted() == Some(p.market_id))?;
                let json = |i: usize| r.try_get::<_, Option<Value>>(i).noted().map(Option::unwrap_or_default);
                let (odds, depth, runners) = (json(5)?, json(6)?, json(7)?);
                let mine = r.try_get::<_, Option<i32>>(1).noted()? == Some(p.match_id) && r.try_get::<_, Option<String>>(4).noted()?.as_deref() == Some("open");
                let entry = depth.get(&p.runner);
                let stopped = runners.get(&p.runner).and_then(Value::as_str).is_some_and(|s| s.eq_ignore_ascii_case("suspended")) || entry.is_some_and(|e| e["suspended"] == true);
                (mine && !stopped).then_some(())?;
                let odd = if lay {
                    valid_odd(entry?.get("lay"))?
                } else {
                    valid_odd(if odds.is_object() { odds.get(&p.runner) } else { Some(&odds) })?
                };
                Some(Market { kind: r.try_get(2).noted()?, name: r.try_get(3).noted()?, odd })
            })
            .collect()
    }

    /// এক বাজিতে সর্বোচ্চ ফেরত ও দিনে সর্বোচ্চ বাজি (bettingGuard.js, betLimits.js), তারপর টাকা কাটা। ফেরত: নতুন ব্যালেন্স
    async fn charge(&self, risk: f64, payout: f64) -> Option<String> {
        let read = |raw: Option<String>, min: i64, max: i64| raw.and_then(|raw| money::parse_number(&json!({ "raw": raw, "min": min, "max": max, "decimals": 0 })).as_f64()).filter(|n| *n > 0.0);
        let limit = read(self.setting("max_win").await?, 1, 1_000_000_000).unwrap_or(1_000_000.0);
        if payout > limit {
            return None;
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
                return None;
            }
        }
        self.tx
            .query_opt("UPDATE users SET coins = coins - $1::text::numeric WHERE id = $2 AND coins >= $1::text::numeric RETURNING coins::text", &[&js::num_str(risk), &self.user])
            .await
            .noted()??
            .try_get(0)
            .noted()
    }
    /// একই স্লিপ আগে বসে গেছে: Node সেটাই ফেরত দেয়
    async fn is_new(&self, table: &str) -> Option<()> {
        let Some(reference) = self.reference else { return Some(()) };
        let sql = format!("SELECT 1 FROM {table} WHERE user_id = $1 AND client_ref = $2");
        self.tx.query_opt(&sql, &[&self.user, &reference]).await.noted()?.is_none().then_some(())
    }

    async fn single(&self, pick: &Pick, lay: bool, stake: i64) -> Option<Done> {
        let min = self.amount("min_bet", 10.0).await?.unwrap_or(10.0);
        let max = self.amount("max_bet", 50_000.0).await?.filter(|m| *m >= min).unwrap_or(50_000.0);
        let amount = stake as f64;
        (amount >= min && amount <= max).then_some(())?;
        self.is_new("bets").await?;
        let m = self.markets(&[pick], lay).await?.pop()?;
        // Back-এ ঝুঁকি stake; Lay-তে liability = stake × (odd − ১)
        let liability = if lay { money::money_lay_liability(amount, m.odd) } else { 0.0 };
        let (risk, payout) = if lay { (liability, amount + liability) } else { (amount, money::money_back_payout(amount, m.odd)) };
        (risk <= max && risk > 0.0).then_some(())?;
        let balance = self.charge(risk, payout).await?;
        let kind = if lay { "lay" } else { "back" };
        let id: i32 = self
            .tx
            .query_one(
                "INSERT INTO bets (user_id, match_id, market_id, market_type, runner, odd, stake, status, is_demo, bet_type, side, liability, potential_payout, client_ref)
                 VALUES ($1, $2, $3, $4, $5, $6::text::numeric, $7::int, 'pending', false, $8, $8, $9::int, $10::int, $11) RETURNING id",
                &[&self.user, &pick.match_id, &pick.market_id, &m.kind, &pick.runner, &js::num_str(m.odd), &i32::try_from(stake).ok()?, &kind, &(liability as i32), &(payout as i32), &self.reference],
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
        Some(Done { said: Said::Json(200, said), coins: true, after: Some(("bet", id)) })
    }

    async fn acca(&self, picks: &[Pick], stake: i64) -> Option<Done> {
        let max = self.amount("max_bet", 50_000.0).await?.unwrap_or(50_000.0);
        let amount = stake as f64;
        (amount >= rule("/accumulator/minStake")? && amount <= max).then_some(())?;
        self.is_new("accumulators").await?;
        let markets = self.markets(&picks.iter().collect::<Vec<_>>(), false).await?;
        let price = money::acca_price(&json!({ "stake": amount, "odds": markets.iter().map(|m| m.odd).collect::<Vec<_>>() }));
        let [total, boost, win] = ["totalOdd", "boost", "potentialWin"].map(|k| price[k].as_f64());
        let (total, boost, win) = (total?, boost?, win?);
        self.charge(amount, win).await?;
        let id: i32 = self
            .tx
            .query_one(
                "INSERT INTO accumulators (user_id, stake, total_odd, boost_percent, potential_win, selection_count, status, client_ref)
                 VALUES ($1, $2::text::numeric, $3::text::numeric, $4::text::numeric, $5::text::numeric, $6, 'pending', $7) RETURNING id",
                &[&self.user, &js::num_str(amount), &js::num_str(total), &js::num_str(boost), &js::num_str(win), &(picks.len() as i32), &self.reference],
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
        Some(Done { said: Said::Json(200, said), coins: false, after: Some(("acca", id)) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(body: &str) -> Option<Slip> {
        Slip::parse(Some(4), body.as_bytes()).map(|s| s.0)
    }

    #[test]
    fn slips() {
        let p = |market_id, runner: &str| Pick { match_id: 4, market_id, runner: runner.into() };
        assert_eq!(one(r#"{"market_id":9,"runner":"1x","odd":2.5,"bet_type":"lay","stake":"50"}"#), Some(Slip::Single { pick: p(9, "1x"), lay: true, stake: 50 }));
        for bad in [
            r#"{"market_id":9,"runner":"1","stake":10.5}"#, r#"{"market_id":9,"runner":"1","stake":-10}"#, r#"{"market_id":9,"runner":"1","stake":"1e3"}"#, r#"{"market_id":9,"runner":"","stake":10}"#,
            r#"{"market_id":9,"runner":"1","stake":10,"demo":true}"#, r#"{"market_id":9,"runner":"1","stake":10,"side":"lay"}"#, r#"{"market_id":9,"runner":"1","stake":10,"bet_type":"Lay"}"#,
            r#"{"market_id":9,"runner":"<b>","stake":10}"#, r#"{"market_id":99999999999,"runner":"1","stake":10}"#, r#"{"market_id":[9],"runner":"1","stake":10}"#, "[]", "",
        ] {
            assert_eq!(one(bad), None, "{bad}");
        }
        let acca = |s: &str| Slip::parse(None, format!(r#"{{"stake":10,"selections":[{s}]}}"#).as_bytes()).is_some();
        let sel = |m, k| format!(r#"{{"match_id":{m},"market_id":{k},"market_name":"কে জিতবে","runner":"1","odd":"1.5"}}"#);
        assert!(acca(&[sel(1, 2), sel(3, 4)].join(",")));
        for bad in [sel(1, 2), [sel(1, 2), sel(1, 4)].join(","), [sel(1, 2), sel(3, 2)].join(","), (1..=13).map(|i| sel(i, i)).collect::<Vec<_>>().join(","), format!("{},{}", sel(1, 2), sel(3, 4).replace("কে", "UNION SELECT"))] {
            assert!(!acca(&bad), "{bad}");
        }
    }

    #[test]
    fn odds_and_references() {
        assert_eq!([json!(1.85), json!("2.10"), json!(1), json!(1001), json!("x"), json!(null), json!("2.1abc")].iter().map(|v| valid_odd(Some(v))).collect::<Vec<_>>(), [Some(1.85), Some(2.1), None, None, None, None, None]);
        assert!(valid_reference("abcd-1234_X") && !valid_reference("short") && !valid_reference("has space1") && !valid_reference(&"a".repeat(65)));
    }
}
