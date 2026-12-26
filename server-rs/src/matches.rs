//! ম্যাচের মার্কেট তালিকা ও ইউজারের নিজের বাজি। routes/matches.js (GET /:id/markets, /api/my-bets) ও services/marketLayout.js-এর একই নিয়ম।
use bytes::Bytes;
use livo_core::{js, money};
use serde_json::{json, Map, Value};
use tokio_postgres::types::ToSql;
use tokio_postgres::{Client, Row};

use crate::db::Noted;
use crate::rewards::{number, numeric};

const ORDER: [&str; 12] = ["0", "1x", "12", "x2", "draw", "1", "over", "under", "odd", "even", "yes", "no"];

/// দলের নাম ফাঁকা (NULL) থাকতে পারে; ফাঁকা লেবেল = কলার অন্য নাম বসায়
fn label(key: &str, kind: &str, a: Option<&str>, b: Option<&str>) -> String {
    let (left, right) = (a.unwrap_or("null"), b.unwrap_or("null"));
    match (kind, key) {
        ("bookmaker" | "match_odds", "0") => a.unwrap_or_default().into(),
        ("bookmaker" | "match_odds", "1") => b.unwrap_or_default().into(),
        ("double_chance", "1x") => format!("{left} or Draw"),
        ("double_chance", "12") => format!("{left} or {right}"),
        ("double_chance", "x2") => format!("Draw or {right}"),
        ("player_h2h", k) if !k.is_empty() && k.bytes().all(|c| c.is_ascii_digit()) => format!("Player {}", js::num_str(js::number(k) + 1.0)),
        (_, "over") => "Over".into(),
        (_, "under") => "Under".into(),
        (_, "odd") => "Odd".into(),
        (_, "even") => "Even".into(),
        (_, "yes") => "Yes".into(),
        (_, "no") => "No".into(),
        (_, "draw") => "Draw".into(),
        (_, k) => k.into(),
    }
}

/// Number(v); None = বস্তু বা তালিকা, যার রূপান্তর শুধু JS জানে
pub fn to_number(v: Option<&Value>) -> Option<f64> {
    Some(match v {
        None => f64::NAN,
        Some(Value::Null | Value::Bool(false)) => 0.0,
        Some(Value::Bool(true)) => 1.0,
        Some(Value::Number(n)) => n.as_f64()?,
        Some(Value::String(s)) => js::number(s),
        Some(_) => return None,
    })
}

struct Market<'a> {
    kind: &'a str,
    odds: &'a Value,
    depth: &'a Value,
    stopped: &'a Value,
}
impl Market<'_> {
    /// রানারের চিহ্ন, ক্রম ছাড়া
    fn keys(&self) -> Option<Vec<String>> {
        (!self.depth.is_array() && !self.stopped.is_array()).then_some(())?;
        Some(match self.odds {
            Value::Object(m) => m.keys().cloned().collect(),
            Value::Number(_) => vec!["yes".into()],
            Value::String(s) if !s.is_empty() => vec!["yes".into()],
            _ => Vec::new(),
        })
    }
    /// None = Node মেটাবে; Some(None) = দেখানোর মতো অডস নেই
    fn runner(&self, key: &str, a: Option<&str>, b: Option<&str>) -> Option<Option<Value>> {
        let odd = to_number(if self.odds.is_object() { self.odds.get(key) } else { Some(self.odds) })?;
        let depth = self.depth.get(key).filter(|d| js::truthy(d));
        let field = |name: &str| to_number(depth.and_then(|d| d.get(name)));
        let size = |n: f64| if n.is_finite() { js::num(n) } else { Value::Null };
        let named = depth.and_then(|d| d["name"].as_str()).map_or("", js::trim);
        (js::len16(named) <= 60).then_some(())?;
        let stopped = match self.stopped.get(key) {
            None | Some(Value::Null) => false,
            Some(Value::String(s)) => s.eq_ignore_ascii_case("suspended"),
            Some(_) => return None,
        } || depth.is_some_and(|d| d["suspended"] == true);
        let (lay, back_size, lay_size) = (field("lay")?, field("back_size")?, field("lay_size")?);
        if !odd.is_finite() || odd <= 1.0 {
            return Some(None);
        }
        let label = if named.is_empty() { label(key, self.kind, a, b) } else { named.to_string() };
        Some(Some(json!({
            "key": key, "label": label, "odd": js::num(odd), "lay": if lay.is_finite() && lay > 1.0 { js::num(lay) } else { Value::Null },
            "backSize": size(back_size), "laySize": size(lay_size), "status": if stopped { "suspended" } else { "open" }, "suspended": stopped
        })))
    }
}

/// orderKeys: চেনা চিহ্ন আগে, তারপর সংখ্যা। অন্য চিহ্ন একটার বেশি হলে JS-এর বর্ণক্রম লাগে, তাই Node
fn ordered(keys: Vec<String>) -> Option<Vec<String>> {
    let mut ranked = keys
        .into_iter()
        .map(|k| {
            let plus = k.ends_with('+');
            let digits = k.strip_suffix('+').unwrap_or(&k);
            let n = (!digits.is_empty() && digits.len() < 9 && digits.bytes().all(|b| b.is_ascii_digit()) && (digits == "0" || !digits.starts_with('0'))).then(|| digits.parse::<i64>().ok()).flatten();
            let rank = ORDER.iter().position(|o| *o == k).unwrap_or(100);
            ((rank, n.unwrap_or(-1), plus), k)
        })
        .collect::<Vec<_>>();
    let unknown = ranked.iter().filter(|((rank, n, _), _)| *rank == 100 && *n < 0).count();
    let numbers = ranked.iter().filter(|((rank, n, _), _)| *rank == 100 && *n >= 0).count();
    (unknown == 0 || unknown + numbers == 1).then_some(())?;
    ranked.sort();
    Some(ranked.into_iter().map(|(_, k)| k).collect())
}

/// \bword\b
fn has_word(text: &str, word: &str) -> bool {
    let part = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
    text.match_indices(word).any(|(i, _)| !part(text[..i].chars().next_back()) && !part(text[i + word.len()..].chars().next()))
}

fn category(kind: &str, name: &str, sport: &str) -> &'static str {
    if matches!(kind, "player_runs" | "player_h2h") {
        return "player";
    }
    let n = name.to_ascii_lowercase();
    let any = |words: &[&str]| words.iter().any(|w| n.contains(w));
    match sport {
        "football" if any(&["both teams"]) || has_word(&n, "btts") => "btts",
        "football" if matches!(kind, "bookmaker" | "match_odds" | "double_chance") => "match",
        "football" => "goals",
        "tennis" if any(&["game"]) => "games",
        "tennis" if has_word(&n, "set") => "set",
        "tennis" => "match",
        _ if name == "Match Winner" || matches!(kind, "match_odds" | "double_chance") => "match",
        _ if kind == "fancy" || any(&["fancy", "session", "lambi", "ball run"]) => "fancy",
        _ if kind == "bookmaker" || any(&["bookmaker"]) => "bookmaker",
        _ if kind.starts_with("player_")
            || kind == "yes_no"
            || any(&["batsman", "batter", "player", "fifty", "century", "head-to-head", "head to head", "head-to head", "head to-head"])
            || ["50", "100", "h2h"].iter().any(|w| has_word(&n, w)) =>
        {
            "player"
        }
        _ if kind == "over_under" => "ou",
        _ if kind == "odd_even" => "oe",
        _ => "match",
    }
}

const TABS: [(&str, &[(&str, &str)]); 3] = [
    ("football", &[("match", "Full Time Result"), ("goals", "Goals (Over/Under)"), ("btts", "Both Teams to Score")]),
    ("tennis", &[("match", "Match Winner"), ("set", "Set Winner"), ("games", "Game Totals")]),
    ("cricket", &[("match", "Match Winner"), ("bookmaker", "Bookmaker"), ("fancy", "Fancy"), ("ou", "Over/Under"), ("oe", "Odd/Even"), ("player", "Player Performance")]),
];

pub struct View {
    markets: Vec<Value>,
    tabs: Vec<Value>,
    pub stale: bool,
    /// শেষ বা শুরু হয়ে গেছে
    pub closed: bool,
}

/// শেষ হওয়া বা শুরু হয়ে যাওয়া ম্যাচের মার্কেট বন্ধ দেখায় (bettingGuard.js isMatchClosed)
pub async fn view(db: &Client, id: i32, max_age_ms: f64) -> Option<View> {
    let m = db
        .query_opt(
            "SELECT sport::text, NULLIF(team_a, ''), NULLIF(team_b, ''),
                    LOWER(COALESCE(status, '')) IN ('finished', 'completed', 'cancelled', 'canceled', 'abandoned')
                      OR COALESCE(provider IS NULL AND start_time IS NOT NULL AND start_time <= (NOW() AT TIME ZONE 'UTC'), false),
                    COALESCE(provider, '') <> '' AND (synced_at IS NULL OR EXTRACT(EPOCH FROM (NOW() AT TIME ZONE 'UTC') - synced_at)::float8 * 1000 > $2)
               FROM matches WHERE id = $1",
            &[&id, &max_age_ms],
        )
        .await
        .noted()??;
    let text = |i: usize| m.try_get::<_, Option<String>>(i).noted();
    let sport = match text(0)?.unwrap_or_default().to_lowercase().as_str() {
        "football" | "soccer" => "football",
        "tennis" => "tennis",
        _ => "cricket",
    };
    let (a, b) = (text(1)?.unwrap_or_else(|| "Team A".into()), text(2)?.unwrap_or_else(|| "Team B".into()));
    let closed: bool = m.try_get(3).noted()?;
    let rows = db.query("SELECT id, type::text, name, status::text, odds, depth, runner_status FROM markets WHERE match_id = $1 AND status IN ('open', 'suspended') ORDER BY id ASC", &[&id]).await.noted()?;
    let mut markets = Vec::new();
    let mut totals = 0;
    for r in &rows {
        let json = |i: usize| r.try_get::<_, Option<Value>>(i).noted().map(Option::unwrap_or_default);
        let (kind, name): (String, String) = (r.try_get(1).noted()?, r.try_get(2).noted()?);
        let (odds, depth, stopped) = (json(4)?, json(5)?, json(6)?);
        let market = Market { kind: &kind, odds: &odds, depth: &depth, stopped: &stopped };
        let runners = ordered(market.keys()?)?.iter().map(|k| market.runner(k, Some(&a), Some(&b))).collect::<Option<Vec<_>>>()?.into_iter().flatten().collect::<Vec<_>>();
        if runners.is_empty() {
            continue;
        }
        let mut popular = matches!(kind.as_str(), "bookmaker" | "match_odds");
        if kind == "over_under" && totals < 2 {
            popular = true;
            totals += 1;
        }
        let status = if closed { "suspended".into() } else { r.try_get::<_, String>(3).noted()? };
        markets.push(json!({ "id": r.try_get::<_, i32>(0).noted()?, "type": kind, "name": name, "status": status, "category": category(&kind, &name, sport), "popular": popular, "runners": runners }));
    }
    let tab = |id: &str, label: &str| json!({ "id": id, "label": label });
    let mut tabs = vec![tab("all", "All")];
    if markets.iter().any(|m| m["popular"] == true) {
        tabs.push(tab("popular", "Popular"));
    }
    tabs.extend(TABS.iter().find(|t| t.0 == sport)?.1.iter().map(|(id, label)| tab(id, label)));
    if sport != "cricket" && markets.iter().any(|m| m["category"] == "player") {
        tabs.push(tab("player", "Player Performance"));
    }
    Some(View { markets, tabs, stale: m.try_get(4).noted()?, closed })
}

impl View {
    pub fn json(&self) -> Value {
        json!({ "markets": self.markets, "tabs": self.tabs })
    }
    pub fn show(&self, tab: &str) -> Bytes {
        let keep = |m: &&Value| match tab {
            "all" => true,
            "popular" => m["popular"] == true,
            t => m["category"] == t,
        };
        json!({ "success": true, "tab": tab, "tabs": self.tabs, "markets": self.markets.iter().filter(keep).collect::<Vec<_>>(), "data_stale": self.stale }).to_string().into()
    }
}

/// ?tab=; অচেনা রূপ হলে None
pub fn tab(query: Option<&str>) -> Option<String> {
    match query {
        None | Some("") => Some("all".into()),
        Some(q) => q.strip_prefix("tab=").filter(|t| (1..=20).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')).map(String::from),
    }
}

// ---- নিজের বাজি ----
#[derive(Debug, PartialEq)]
pub struct Page {
    limit: i64,
    /// (সময় মাইক্রোসেকেন্ডে, ধরন, id): এর পরের সারি
    before: Option<(i64, i32, i32)>,
    group: String,
    demo: Option<bool>,
}
impl Page {
    pub fn parse(query: Option<&str>) -> Option<Page> {
        let mut p = Page { limit: 50, before: None, group: String::new(), demo: None };
        let mut seen = Vec::new();
        for (k, v) in query.unwrap_or_default().split('&').filter(|s| !s.is_empty()).map(|s| s.split_once('=')).collect::<Option<Vec<_>>>()? {
            (!seen.contains(&k)).then_some(())?;
            seen.push(k);
            let digits = |s: &str, max: usize| (!s.is_empty() && s.len() <= max && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<i64>().ok()).flatten();
            match k {
                "limit" => p.limit = Some(digits(v, 6)?).filter(|n| *n > 0).unwrap_or(50).min(100),
                "status" => p.group = Some(v).filter(|v| v.bytes().all(|b| b.is_ascii_lowercase()))?.into(),
                "demo" => p.demo = Some(match v { "1" => true, "0" => false, _ => return None }),
                "before" => {
                    let mut parts = v.split('_');
                    let (at, kind, id) = (digits(parts.next()?, 18)?, digits(parts.next()?, 1)?, digits(parts.next()?, 9)?);
                    (parts.next().is_none() && kind < 2).then_some(())?;
                    p.before = Some((at, kind as i32, id as i32));
                }
                _ => return None,
            }
        }
        Some(p)
    }
}

/// services/betStatus.js
const GROUPS: [(&str, &str); 5] = [
    ("open", "IN ('pending')"),
    ("won", "IN ('won')"),
    ("lost", "IN ('lost')"),
    ("void", "IN ('void','cancelled','canceled','refunded')"),
    ("other", "NOT IN ('pending','won','lost','void','cancelled','canceled','refunded')"),
];
fn group_of(status: Option<&str>) -> &'static str {
    match status.unwrap_or("pending").to_lowercase().as_str() {
        "pending" => "open",
        "won" => "won",
        "lost" => "lost",
        "void" | "cancelled" | "canceled" | "refunded" => "void",
        _ => "other",
    }
}

const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

struct Bet {
    order: (i64, i32, i32),
    shown: Value,
}

fn single(r: &Row) -> Option<Bet> {
    let text = |i: usize| r.try_get::<_, Option<String>>(i).noted();
    let json = |i: usize| r.try_get::<_, Option<Value>>(i).noted().map(Option::unwrap_or_default);
    let id: i32 = r.try_get(0).noted()?;
    let (runner, kind, a, b) = (text(2)?.unwrap_or_default(), text(13)?.unwrap_or_default(), text(17)?, text(18)?);
    let (odds, depth, stopped) = (json(14)?, json(15)?, json(16)?);
    let market = Market { kind: &kind, odds: &odds, depth: &depth, stopped: &stopped };
    let mut selection = String::new();
    if !runner.is_empty() {
        if market.keys()?.contains(&runner) {
            selection = market.runner(&runner, a.as_deref(), b.as_deref())?.and_then(|r| r["label"].as_str().map(String::from)).unwrap_or_default();
        }
        if selection.is_empty() {
            let name = |t: &Option<String>, other: &str| t.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| other.into());
            selection = label(&runner, &kind, Some(&name(&a, "Team A")), Some(&name(&b, "Team B")));
        }
    }
    let lay = text(8)?.is_some_and(|t| js::trim(&t).eq_ignore_ascii_case("lay"));
    let stake = f64::from(r.try_get::<_, i32>(4).noted()?);
    let odd = numeric(r, 3)?;
    let liability = if lay { f64::from(r.try_get::<_, i32>(9).noted()?) } else { 0.0 };
    let stored = f64::from(r.try_get::<_, i32>(10).noted()?);
    let back = |stake, odd| money::money_back_payout(stake, odd);
    let expected = if stored > 0.0 { stored } else if lay { stake + money::money_lay_liability(stake, odd) } else { back(stake, odd) };
    let status = text(5)?;
    let group = group_of(status.as_deref());
    let payout = match group {
        "won" if stored > 0.0 => number(stored)?,
        "won" if lay => number(stake + liability)?,
        "won" => number(back(stake, odd))?,
        "lost" => 0.into(),
        "void" => number(if lay { liability } else { stake })?,
        _ => Value::Null,
    };
    let at: i64 = r.try_get(7).noted()?;
    let shown = json!({
        "type": "single", "id": id, "matchId": r.try_get::<_, Option<i32>>(1).noted()?, "matchName": text(22)?.unwrap_or_default(), "market": text(12)?.unwrap_or_default(), "selection": selection,
        "betType": if lay { "lay" } else { "back" }, "odd": number(odd)?, "stake": number(stake)?, "liability": number(liability)?, "potentialReturn": number(expected)?,
        "status": status.filter(|s| !s.is_empty()).unwrap_or_else(|| "pending".into()), "statusGroup": group, "payout": payout,
        "teamA": a.unwrap_or_default(), "teamB": b.unwrap_or_default(), "league": text(20)?.unwrap_or_default(), "sport": text(21)?.unwrap_or_default(), "startTime": text(19)?,
        "demo": r.try_get::<_, bool>(11).noted()?, "createdAt": text(6)?
    });
    Some(Bet { order: (at, 1, id), shown })
}

fn acca(r: &Row) -> Option<Bet> {
    let id: i32 = r.try_get(0).noted()?;
    let status: String = r.try_get(5).noted()?;
    let group = group_of(Some(&status));
    let (stake, win) = (numeric(r, 1)?, numeric(r, 3)?);
    let Value::Array(mut legs) = r.try_get::<_, Value>(8).noted()? else { return None };
    for l in &mut legs {
        l["odd"] = number(l["odd"].as_f64()?)?;
    }
    let join = |k: &str, by: &str| legs.iter().filter_map(|l| l[k].as_str().filter(|s| !s.is_empty())).collect::<Vec<_>>().join(by);
    let count = if legs.is_empty() { i64::from(r.try_get::<_, i32>(4).noted()?) } else { legs.len() as i64 };
    let payout = match group {
        "won" => number(win)?,
        "lost" => 0.into(),
        "void" => number(stake)?,
        _ => Value::Null,
    };
    let mut m = Map::new();
    let mut put = |k: &str, v: Value| m.insert(k.into(), v);
    put("type", "acca".into());
    put("id", id.into());
    put("matchId", Value::Null);
    put("matchName", Some(join("matchName", " • ")).filter(|s| !s.is_empty()).unwrap_or_else(|| "Accumulator".into()).into());
    put("market", format!("Accumulator ({count})").into());
    put("selection", join("runner", ", ").into());
    put("legs", legs.into());
    for (k, v) in [("betType", "back".into()), ("odd", number(numeric(r, 2)?)?), ("stake", number(stake)?), ("liability", 0.into()), ("potentialReturn", number(win)?)] {
        put(k, v);
    }
    put("status", if status.is_empty() { "pending".into() } else { status.into() });
    put("statusGroup", group.into());
    put("payout", payout);
    for k in ["teamA", "teamB", "league", "sport"] {
        put(k, "".into());
    }
    put("startTime", Value::Null);
    put("demo", false.into());
    put("createdAt", r.try_get::<_, Option<String>>(6).noted()?.into());
    Some(Bet { order: (r.try_get(7).noted()?, 0, id), shown: Value::Object(m) })
}

pub async fn my_bets(db: &Client, user: i32, page: &Page) -> Option<Bytes> {
    let micros = |t: &str| format!("(EXTRACT(EPOCH FROM {t}.created_at) * 1000000)::bigint");
    let after = |t: &str, kind: i32| format!("AND ($3::bigint IS NULL OR ({}, {kind}, {t}.id) < ($3::bigint, $4::int, $5::int))", micros(t));
    let filter = |col: &str| GROUPS.iter().find(|g| g.0 == page.group).map_or(String::new(), |g| format!("AND {col} {}", g.1));
    let demo = |col: &str| page.demo.map_or(String::new(), |d| format!("AND COALESCE({col}, false) = {d}"));
    let more = page.limit + 1;
    let (at, kind, id) = page.before.map_or((None, None, None), |(a, k, i)| (Some(a), Some(k), Some(i)));
    let args: [&(dyn ToSql + Sync); 5] = [&user, &more, &at, &kind, &id];
    let name = "COALESCE(NULLIF(m.title, ''), m.team_a || ' vs ' || m.team_b)";
    let sql = format!(
        "SELECT b.id, b.match_id, b.runner, b.odd::text, b.stake, b.status::text, to_char(b.created_at, {ISO}), {}, b.bet_type::text, b.liability, b.potential_payout, COALESCE(b.is_demo, false),
                mk.name, mk.type::text, mk.odds, mk.depth, mk.runner_status, m.team_a, m.team_b, to_char(m.start_time, {ISO}), m.league, m.sport::text, {name}
           FROM bets b LEFT JOIN matches m ON m.id = b.match_id LEFT JOIN markets mk ON mk.id = b.market_id
          WHERE b.user_id = $1 {} {} {} ORDER BY b.created_at DESC, b.id DESC LIMIT $2",
        micros("b"), after("b", 1), filter("b.status"), demo("b.is_demo")
    );
    let mut bets = db.query(&sql, &args).await.noted()?.iter().map(single).collect::<Option<Vec<_>>>()?;
    if page.demo != Some(true) {
        let sql = format!(
            "SELECT a.id, a.stake::text, a.total_odd::text, a.potential_win::text, a.selection_count, a.status::text, to_char(a.created_at, {ISO}), {},
                    COALESCE(json_agg(json_build_object('market', s.market_name, 'runner', s.runner, 'odd', s.odd, 'status', s.status, 'matchName', {name}) ORDER BY s.id) FILTER (WHERE s.id IS NOT NULL), '[]')
               FROM accumulators a LEFT JOIN accumulator_selections s ON s.acca_id = a.id LEFT JOIN matches m ON m.id = s.match_id
              WHERE a.user_id = $1 {} {} GROUP BY a.id ORDER BY a.created_at DESC, a.id DESC LIMIT $2",
            micros("a"), after("a", 0), filter("a.status")
        );
        bets.extend(db.query(&sql, &args).await.noted()?.iter().map(acca).collect::<Option<Vec<_>>>()?);
    }
    bets.sort_by(|x, y| y.order.cmp(&x.order));
    let has_more = bets.len() as i64 > page.limit;
    bets.truncate(page.limit as usize);
    let next = bets.last().filter(|_| has_more).map(|b| format!("{}_{}_{}", b.order.0, b.order.1, b.order.2));
    let mut body = json!({ "success": true, "bets": bets.into_iter().map(|b| b.shown).collect::<Vec<_>>(), "hasMore": has_more, "nextBefore": next });
    if page.before.is_none() {
        let counts = |table: &str, extra: String| {
            let each = GROUPS.iter().map(|g| format!(", COUNT(*) FILTER (WHERE status {})::int", g.1)).collect::<String>();
            format!("SELECT COUNT(*)::int{each} FROM {table} WHERE user_id = $1 {extra}")
        };
        let read = |r: Row| (0..6).map(|i| r.try_get::<_, i32>(i).noted()).collect::<Option<Vec<_>>>();
        let mine = read(db.query_one(&counts("bets", demo("is_demo")), &[&user]).await.noted()?)?;
        let accas = if page.demo == Some(true) { vec![0; 6] } else { read(db.query_one(&counts("accumulators", String::new()), &[&user]).await.noted()?)? };
        let mut c = Map::new();
        for (i, k) in ["total", "open", "won", "lost", "void", "other"].iter().enumerate() {
            c.insert((*k).into(), (mine[i] + accas[i]).into());
        }
        c.insert("acca".into(), accas[0].into());
        body["counts"] = Value::Object(c);
    }
    Some(body.to_string().into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries() {
        assert_eq!(Page::parse(Some("limit=500&status=won&demo=0&before=17_1_9")), Some(Page { limit: 100, before: Some((17, 1, 9)), group: "won".into(), demo: Some(false) }));
        for bad in ["limit=x", "limit=5&limit=6", "before=5", "before=1_2_3", "demo=yes", "status=%41", "x=1", "limit"] {
            assert_eq!(Page::parse(Some(bad)), None, "{bad}");
        }
        assert_eq!((tab(None).as_deref(), tab(Some("tab=goals")).as_deref(), tab(Some("tab=<b>"))), (Some("all"), Some("goals"), None));
    }

    #[test]
    fn order_and_category() {
        let order = |k: &[&str]| ordered(k.iter().map(|s| s.to_string()).collect());
        assert_eq!(order(&["no", "5+", "5", "10", "yes", "2", "1x"]).unwrap(), ["1x", "yes", "no", "2", "5", "5+", "10"]);
        assert_eq!((order(&["a", "b"]), order(&["a", "3"]), order(&["a", "yes"]).map(|v| v.len())), (None, None, Some(2)));
        assert_eq!((category("x", "Set 1 Winner", "tennis"), category("x", "Reset", "tennis"), category("over_under", "Runs 150", "cricket"), category("over_under", "To score 50", "cricket")), ("set", "match", "ou", "player"));
    }
}
