//! টাকা ও খেলার পাতার তথ্য: ডিপোজিট, উইথড্র, ওয়ালেট, ইতিহাস (routes/payment.js), ম্যাচ (routes/matches.js) ও অ্যাকুমুলেটর। শুধু-পড়া।
use livo_core::{js, money};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

use crate::db::Noted;
use crate::matches;
use crate::member::{n, num};
use crate::pages::Asked;
use crate::pg::{first, rows};

type Settings = std::collections::HashMap<String, String>;
async fn settings(a: &Asked<'_>, keys: &[&str]) -> Option<Settings> {
    let list = a.db.query("SELECT key::text, value::text FROM site_settings WHERE key = ANY($1) AND value IS NOT NULL", &[&keys]).await.noted()?;
    list.iter().map(|r| Some((r.try_get(0).noted()?, r.try_get(1).noted()?))).collect()
}
fn rule(s: &Settings, key: &str, (min, max, decimals): (i64, i64, i64), default: f64) -> f64 {
    s.get(key).and_then(|raw| money::parse_number(&json!({ "raw": raw, "min": min, "max": max, "decimals": decimals })).as_f64()).unwrap_or(default)
}
fn fee(s: &Settings, key: &str) -> f64 {
    if s.get("commission_enforcement_enabled").is_some_and(|v| v == "true") { rule(s, key, (0, 100, 2), 0.0) } else { 0.0 }
}

pub async fn deposit(a: &Asked<'_>) -> Option<Value> {
    let me = a.user?;
    let mut accounts = rows(a.db, "SELECT id, method, account_number, account_name, account_type FROM payment_methods WHERE status = 'active' AND deleted_at IS NULL ORDER BY account_type ASC, payment_methods.method ASC, id ASC", &[]).await?;
    for m in &mut accounts {
        let text = |k: &str| m[k].as_str().filter(|s| !s.is_empty()).map_or(Value::Null, Value::from);
        *m = json!({ "id": m["id"], "method": m["method"], "accountNumber": m["account_number"], "accountName": text("account_name"), "accountType": m["account_type"].as_str().filter(|s| !s.is_empty()).unwrap_or("personal") });
    }
    // ফেরত নেওয়া হলেও বোনাস পাওয়া ডিপোজিট গোনা হয়, যাতে "প্রথম" বোনাস দ্বিতীয়বার না মেলে
    let r = a
        .db
        .query_one(
            "SELECT (SELECT COUNT(*) FROM payment_requests p WHERE p.user_id = $1 AND p.type = 'deposit'
                       AND (p.status = 'approved' OR (p.status = 'reversed' AND EXISTS (SELECT 1 FROM coin_transactions c WHERE c.user_id = p.user_id AND c.type = 'deposit_bonus' AND c.description = 'ডিপোজিট বোনাস (#' || p.id || ')')))),
                    EXTRACT(DOW FROM NOW() AT TIME ZONE $2::text) = 5",
            &[&me.id, &a.tz],
        )
        .await
        .noted()?;
    let (before, friday): (i64, bool) = (r.try_get(0).noted()?, r.try_get(1).noted()?);
    let s = settings(a, &["min_deposit", "commission_enforcement_enabled", "deposit_commission_percent"]).await?;
    Some(json!({
        "user": me.raw, "accounts": accounts, "loadError": false, "bonusPct": num(money::money_deposit_bonus_percent(before as f64, f64::from(u8::from(friday))))?,
        "minDeposit": num(rule(&s, "min_deposit", (1, 10_000_000, 2), 100.0))?, "feePct": num(fee(&s, "deposit_commission_percent"))?
    }))
}

/// "2026-13-45"-এর মতো অসম্ভব দিন JS-এর Date-এর মতো গড়িয়ে আসল দিনে যায়
fn rolled(day: &str) -> String {
    let part = |r: std::ops::Range<usize>| day.get(r).and_then(|p| p.parse::<i64>().ok());
    let (Some(y), Some(m), Some(d)) = (part(0..4), part(5..7), part(8..10)) else { return day.into() };
    let months = y * 12 + m - 1;
    let (y, m) = (months.div_euclid(12), months.rem_euclid(12) + 1);
    // মার্চ থেকে গোনা বছরে দিনের সংখ্যা
    let (yy, mm) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
    let days = 365 * yy + yy.div_euclid(4) - yy.div_euclid(100) + yy.div_euclid(400) + (153 * mm + 2) / 5 + d - 1 - 719_468;
    if y < 1 { "0001-01-01".into() } else { crate::admin::js_date(days * 86_400_000)[..10].into() }
}
/// JS-এর parseFloat: সামনের যতটুকু সংখ্যা ("1.5x" → ১.৫)
fn parse_float(s: &str) -> f64 {
    let s = js::trim(s);
    let end = (0..=s.len()).rev().filter(|i| s.is_char_boundary(*i)).find(|i| s[..*i].ends_with(|c: char| c.is_ascii_digit() || c == '.') && s[..*i].parse::<f64>().is_ok());
    end.and_then(|i| s[..i].parse().ok()).unwrap_or(f64::NAN)
}
fn clock(raw: Option<&String>, usual: &str) -> Option<(String, i32)> {
    let read = |s: &str| {
        let (h, m) = s.split_once(':')?;
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        (digits(h) && digits(m) && h.len() <= 2 && m.len() == 2).then_some(())?;
        let (hh, mm): (i32, i32) = (h.parse().ok()?, m.parse().ok()?);
        (hh < 24 && mm < 60).then(|| (format!("{hh:02}:{m}"), hh * 60 + mm))
    };
    raw.and_then(|r| read(js::trim(r))).or_else(|| read(usual))
}
/// services/withdrawalWindow.js getState
async fn window(a: &Asked<'_>, s: &Settings) -> Option<Value> {
    let tz = s.get("withdrawal_window_timezone").map(|t| js::trim(t)).filter(|t| *t == "UTC" || *t == "Asia/Dhaka").or(s.get("withdrawal_window_timezone").is_none().then_some("Asia/Dhaka"))?;
    let mode = s.get("withdrawal_window_mode").map(String::as_str).filter(|m| ["auto", "open", "closed"].contains(m)).unwrap_or("auto");
    let (start, end) = (clock(s.get("withdrawal_window_start"), "23:00")?, clock(s.get("withdrawal_window_end"), "07:00")?);
    let now: String = a.db.query_one("SELECT to_char(NOW() AT TIME ZONE $1::text, 'HH24:MI')", &[&tz]).await.noted()?.try_get(0).noted()?;
    let at = clock(Some(&now), "00:00")?.1;
    let shut = match mode {
        "open" => false,
        "closed" => true,
        _ if start.1 == end.1 => false,
        _ if start.1 > end.1 => at >= start.1 || at < end.1,
        _ => at >= start.1 && at < end.1,
    };
    let reason = match (mode, shut) {
        ("open", _) => "forced_open",
        ("closed", _) => "forced_closed",
        (_, true) => "scheduled_closed",
        _ => "scheduled_open",
    };
    let again = if mode == "auto" && shut { end.0.clone().into() } else { Value::Null };
    Some(json!({ "mode": mode, "start": start.0, "end": end.0, "timezone": tz, "nowText": now, "open": !shut, "reason": reason, "reopensAtText": again }))
}

pub async fn window_now(a: &Asked<'_>) -> Option<Value> {
    let s = settings(a, &["withdrawal_window_mode", "withdrawal_window_start", "withdrawal_window_end", "withdrawal_window_timezone"]).await?;
    window(a, &s).await
}

pub async fn withdraw(a: &Asked<'_>) -> Option<Value> {
    let me = a.user?;
    let u = first(a.db, "SELECT coins, COALESCE(withdraw_pin_hash, '') <> '' AS pin FROM users WHERE id=$1", &[&me.id]).await?;
    let s = settings(
        a,
        &["withdrawal_window_mode", "withdrawal_window_start", "withdrawal_window_end", "withdrawal_window_timezone", "min_withdraw", "commission_enforcement_enabled", "withdraw_commission_percent"],
    )
    .await?;
    let hold = crate::payments::held(a.db, me.id, a.say).await?;
    let lock = crate::reads::turnover_lock(me.id, a.db).await?;
    let cards = rows(a.db, "SELECT id, bank_name, account_number, wallet_kind FROM bank_cards WHERE user_id=$1 ORDER BY created_at DESC", &[&me.id]).await?;
    let (cards, crypto): (Vec<_>, Vec<_>) = cards.into_iter().partition(|c| c["wallet_kind"] != "crypto");
    Some(json!({
        "withdrawalWindow": window(a, &s).await?, "resetHoldMessage": hold, "user": me.raw, "coins": num(n(&u["coins"])?)?, "cards": cards, "cryptoCards": crypto, "hasWithdrawPin": u["pin"],
        "withdrawLock": lock, "minWithdraw": num(rule(&s, "min_withdraw", (1, 10_000_000, 2), 200.0))?, "feePct": num(fee(&s, "withdraw_commission_percent"))?
    }))
}

pub async fn wallet(a: &Asked<'_>) -> Option<Value> {
    let me = a.user?;
    let s = first(
        a.db,
        "WITH d AS (SELECT ((NOW() AT TIME ZONE $2::text)::date - 30)::timestamp AT TIME ZONE $2::text AS since)
         SELECT (SELECT coins FROM users WHERE id = $1) AS coins, (SELECT COUNT(*) FROM bank_cards WHERE user_id = $1)::int AS cards,
                COALESCE(SUM(amount) FILTER (WHERE type='deposit' AND status='approved'), 0) AS total_deposit, COALESCE(SUM(amount) FILTER (WHERE type='withdraw' AND status='approved'), 0) AS total_withdraw,
                COALESCE(SUM(amount) FILTER (WHERE type='deposit' AND status='approved' AND created_at >= (SELECT since FROM d)), 0) AS deposit_30d,
                COALESCE(SUM(amount) FILTER (WHERE type='withdraw' AND status='approved' AND created_at >= (SELECT since FROM d)), 0) AS withdraw_30d,
                (COUNT(*) FILTER (WHERE status='pending'))::int AS pending FROM payment_requests WHERE user_id = $1",
        &[&me.id, &a.tz],
    )
    .await?;
    let v = |k: &str| num(n(&s[k])?);
    let recent = rows(a.db, "SELECT type, method, amount, status, created_at FROM payment_requests WHERE user_id=$1 ORDER BY created_at DESC LIMIT 10", &[&me.id]).await?;
    Some(json!({
        "user": me.raw, "coins": v("coins")?, "cardCount": s["cards"], "recentTx": recent,
        "walletStats": { "totalDeposit": v("total_deposit")?, "totalWithdraw": v("total_withdraw")?, "deposit30d": v("deposit_30d")?, "withdraw30d": v("withdraw_30d")?, "pendingCount": s["pending"] }
    }))
}

pub async fn history(a: &Asked<'_>) -> Option<Value> {
    let me = a.user?;
    let q = |k: &str| a.query.get(k).map(String::as_str).unwrap_or("");
    let day = |v: &str| if v.len() == 10 && v.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() }) { v.to_string() } else { String::new() };

    let kind = Some(q("type")).filter(|t| ["deposit", "withdraw"].contains(t)).unwrap_or("");
    let quick = Some(q("quick")).filter(|t| ["today", "yesterday", "7days"].contains(t)).unwrap_or("");
    let span = match quick {
        "today" => Some((0, 0)),
        "yesterday" => Some((1, 1)),
        "7days" => Some((7, 0)),
        _ => None,
    };
    let (from, to) = match span {
        Some((x, y)) => {
            let r = a.db.query_one("SELECT ((NOW() AT TIME ZONE $1::text)::date - $2::int)::text, ((NOW() AT TIME ZONE $1::text)::date - $3::int)::text", &[&a.tz, &x, &y]).await.noted()?;
            (r.try_get(0).noted()?, r.try_get(1).noted()?)
        }
        None => (day(q("from")), day(q("to"))),
    };
    let (first_day, last_day) = (rolled(&from), rolled(&to));
    let before = crate::reads::parse_int(q("before")).filter(|b| *b > 0).map(|b| i32::try_from(b).unwrap_or(i32::MAX));
    let mut list = rows(
        a.db,
        "SELECT pr.id, pr.user_id, pr.type, pr.method, pr.amount, pr.transaction_id, pr.account_number, pr.status, pr.created_at, pr.fee_amount, pr.gateway, (pr.gateway_tran_id IS NOT NULL) AS gateway_tran_id,
                dt.bonus_amount AS turnover_bonus, dt.required AS turnover_required, dt.sports_done + dt.casino_done AS turnover_done, dt.status AS turnover_status
           FROM payment_requests pr
           LEFT JOIN LATERAL (SELECT bonus_amount, required, sports_done, casino_done, status FROM deposit_turnovers WHERE deposit_id = pr.id AND pr.type = 'deposit' ORDER BY id DESC LIMIT 1) dt ON true
          WHERE pr.user_id = $1 AND ($2::text = '' OR pr.type = $2) AND ($3::text = '' OR pr.created_at >= NULLIF($3, '')::date::timestamp AT TIME ZONE $5::text)
            AND ($4::text = '' OR pr.created_at < (NULLIF($4, '')::date + 1)::timestamp AT TIME ZONE $5::text) AND ($6::int IS NULL OR pr.id < $6)
          ORDER BY pr.id DESC LIMIT 51",
        &[&me.id, &kind, &first_day, &last_day, &a.tz, &before],
    )
    .await?;
    let more = list.len() > 50;
    list.truncate(50);
    for r in &mut list {
        r["bonus"] = num(n(&r["turnover_bonus"])?)?;
        r["turnoverLeft"] = num(if r["turnover_status"] == "active" { (n(&r["turnover_required"])? - n(&r["turnover_done"])?).max(0.0) } else { 0.0 })?;
    }
    let next = list.last().filter(|_| more).map(|r| r["id"].clone());
    let shown = |k: &str, v: &str| if span.is_none() && !q(k).is_empty() { v.to_string() } else { String::new() };
    Some(json!({ "user": me.raw, "requests": list, "filter": { "type": kind, "quick": quick, "from": shown("from", &from), "to": shown("to", &to) }, "nextBefore": next }))
}

/// services/liveData.js liveForClient
fn live(sport: Option<&str>, stored: &Value) -> Value {
    if stored.is_object() && js::truthy(&stored["kind"]) {
        return stored.clone();
    }
    match sport.unwrap_or("").to_lowercase().as_str() {
        "football" | "soccer" => json!({ "kind": "football", "waiting": true }),
        k @ ("tennis" | "cricket") => json!({ "kind": k, "waiting": true }),
        _ => Value::Null,
    }
}
pub async fn game(a: &Asked<'_>, id: i32, max_age_ms: f64) -> Option<Value> {
    let r = first(a.db, "SELECT id, title, team_a, team_b, sport, status, score_a, score_b, overs, league, live_data, logo_a, logo_b FROM matches WHERE id = $1", &[&id]).await?;
    if r.is_null() {
        return a.gone("/matches", "");
    }
    let view = matches::view(a.db, id, max_age_ms).await?;
    let filled = |k: &str| r[k].as_str().filter(|s| !s.is_empty());
    let mut markets = rows(a.db, "SELECT id, match_id, type, name, odds, status, depth, market_key, runner_status, updated_at FROM markets WHERE match_id = $1 AND status IN ('open','suspended') ORDER BY id ASC", &[&id]).await?;
    if view.closed {
        markets.iter_mut().for_each(|m| m["status"] = "suspended".into());
    }
    let s = settings(a, &["min_bet", "max_bet"]).await?;
    let limit = |k: &str, usual: f64| num(s.get(k).map(|v| js::number(v)).filter(|v| *v != 0.0 && v.is_finite()).unwrap_or(usual));
    Some(json!({
        "match": {
            "id": r["id"], "title": r["title"], "teams": [filled("team_a").unwrap_or("Team A"), filled("team_b").unwrap_or("Team B")], "sport": r["sport"], "status": filled("status").unwrap_or("Upcoming"),
            "score_a": r["score_a"], "score_b": r["score_b"], "overs": r["overs"], "league": r["league"], "live": live(r["sport"].as_str(), &r["live_data"]), "logo_a": filled("logo_a"), "logo_b": filled("logo_b")
        },
        "markets": markets, "marketView": view.json(), "matchStale": view.stale, "minBet": limit("min_bet", 10.0)?, "maxBet": limit("max_bet", 100_000.0)?, "user": a.user.map_or(Value::Null, |u| u.raw.clone())
    }))
}

pub async fn accumulator(a: &Asked<'_>) -> Option<Value> {
    let me = a.user?;
    let open = rows(
        a.db,
        "SELECT mk.id AS market_id, mk.name AS market_name, mk.odds, mk.depth, mk.runner_status, m.id AS match_id, m.title, m.team_a, m.team_b, m.sport
           FROM markets mk JOIN matches m ON mk.match_id = m.id
          WHERE mk.status = 'open' AND NOT COALESCE((m.provider IS NULL AND m.start_time IS NOT NULL AND m.start_time <= (NOW() AT TIME ZONE 'UTC')), false)
            AND LOWER(COALESCE(m.status, '')) NOT IN ('finished', 'completed', 'cancelled', 'canceled', 'abandoned')
          ORDER BY m.start_time ASC NULLS LAST, m.id DESC LIMIT 60",
        &[],
    )
    .await?;
    let mut games: BTreeMap<i64, Value> = BTreeMap::new();
    for r in &open {
        let mut odds = Map::new();
        for (k, v) in r["odds"].as_object().into_iter().flatten() {
            let off = r["runner_status"].get(k).is_some_and(|s| s.as_str().is_some_and(|s| s.eq_ignore_ascii_case("suspended"))) || r["depth"].get(k).is_some_and(|d| d["suspended"] == true);
            let odd = match v {
                Value::Number(x) => x.as_f64()?,
                Value::String(s) => parse_float(s),
                _ => f64::NAN,
            };
            if !off && !money::money_valid_odd(odd).is_nan() {
                odds.insert(k.clone(), v.clone());
            }
        }
        if odds.is_empty() {
            continue;
        }
        let text = |k: &str| r[k].as_str().filter(|s| !s.is_empty());
        let g = games.entry(r["match_id"].as_i64()?).or_insert_with(|| {
            let title = text("title").map_or_else(|| format!("{} vs {}", text("team_a").unwrap_or("Team A"), text("team_b").unwrap_or("Team B")), String::from);
            json!({ "match_id": r["match_id"], "title": title, "sport": r["sport"], "markets": [] })
        });
        g["markets"].as_array_mut()?.push(json!({ "market_id": r["market_id"], "market_name": r["market_name"], "odds": odds }));
    }
    let mut mine = rows(a.db, "SELECT id, stake, total_odd, boost_percent, potential_win, selection_count, status, settled_at, created_at FROM accumulators WHERE user_id = $1 ORDER BY created_at DESC LIMIT 30", &[&me.id]).await?;
    let ids: Vec<i32> = mine.iter().filter_map(|m| m["id"].as_i64().and_then(|i| i32::try_from(i).ok())).collect();
    let legs = rows(a.db, "SELECT acca_id, id, match_id, market_id, market_name, runner, odd, status FROM accumulator_selections WHERE acca_id = ANY($1) ORDER BY id ASC", &[&ids]).await?;
    for m in &mut mine {
        m["selections"] = legs.iter().filter(|l| l["acca_id"] == m["id"]).cloned().collect::<Vec<_>>().into();
    }
    Some(json!({ "user": me.raw, "matches": games.into_values().collect::<Vec<_>>(), "myAccas": mine }))
}

/// দেখার সংখ্যা পাতা তৈরি হলে তবেই বাড়ে (pages.rs)
pub async fn article(a: &Asked<'_>, id: i32) -> Option<Value> {
    let mut n = first(a.db, "SELECT n.id, n.title, n.content, n.image_url, n.sport, n.views + 1 AS views, n.created_at, u.username as author FROM news n LEFT JOIN users u ON n.author_id=u.id WHERE n.id=$1", &[&id]).await?;
    if n.is_null() {
        return a.gone("/news", "");
    }
    n["author"] = match n["author"].as_str().filter(|s| !s.is_empty()) {
        Some(s) => crate::pages::public_name(s).into(),
        None => "".into(),
    };
    let related = rows(a.db, "SELECT id, title, created_at FROM news WHERE sport=$1 AND id!=$2 ORDER BY created_at DESC LIMIT 3", &[&n["sport"].as_str(), &id]).await?;
    Some(json!({ "article": n, "related": related }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_roll_like_js() {
        let want = [("2026-13-45", "2027-02-14"), ("2026-02-31", "2026-03-03"), ("2024-02-29", "2024-02-29"), ("2026-00-10", "2025-12-10"), ("2026-12-31", "2026-12-31"), ("2026-01-00", "2025-12-31"), ("", ""), ("0000-01-01", "0001-01-01")];
        for (given, out) in want {
            assert_eq!(rolled(given), out, "{given}");
        }
        assert_eq!((parse_float("1.5x"), parse_float(" -2 "), parse_float("x").is_nan(), parse_float(".5")), (1.5, -2.0, true, 0.5));
    }
}
