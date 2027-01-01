//! ম্যাচের ফিড (routes/feedIngest.js, services/{liveData,teamLogos}.js): বাইরের প্রোগ্রাম x-feed-key দিয়ে ম্যাচ, স্কোর ও বাজির দর পাঠায়।
//!
//! প্রতিটা ম্যাচ আলাদা SAVEPOINT-এ, তাই একটা ভুল হলে বাকিগুলো থাকে। শেষ হওয়া ম্যাচ আর অ্যাডমিনের বন্ধ করা বাজার ফিড খুলতে পারে না।
use hyper::http::request::Parts;
use livo_core::js;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use tokio_postgres::Transaction;

use crate::db::{Db, Noted};
use crate::hub;
use crate::pg::first;
use crate::sync::moment;

const MOST: usize = 200;

fn cut(v: &Value, max: usize) -> Option<String> {
    (!v.is_null()).then(|| crate::seamless::cut(&js::string(v), max).replace('\0', ""))
}
fn odd(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| crate::referral::leading(&js::string(v))).filter(|n| !livo_core::money::money_valid_odd(*n).is_nan())
}

fn size(v: Option<&Value>) -> Value {
    match crate::matches::to_number(v) {
        Some(n) if n.is_finite() && n >= 0.0 => js::num(n),
        _ => Value::Null,
    }
}
/// নিজের সাইটের ছবি বা ছোট data: ছবি
fn picture(v: &Value) -> Option<String> {
    let s = cut(v, 20_000)?;
    let low = s.to_ascii_lowercase();
    let own = s.starts_with('/') && !s.starts_with("//") && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-./".contains(&b)) && [".png", ".jpg", ".jpeg", ".webp", ".svg"].iter().any(|e| low.ends_with(e));
    let data = ["png", "jpeg", "webp", "svg+xml"].iter().find_map(|k| s.strip_prefix(&format!("data:image/{k};base64,"))).is_some_and(|b| !b.is_empty() && b.bytes().all(|c| c.is_ascii_alphanumeric() || b"+/=".contains(&c)));
    (own || data).then_some(s)
}

// ---------- লাইভ তথ্য: শুধু চেনা ঘর ----------
fn word(v: &Value, max: usize) -> String {
    if v.is_null() { String::new() } else { crate::seamless::cut(&js::string(v).chars().filter(|c| *c >= ' ').collect::<String>(), max) }
}
fn within(v: Option<&Value>, max: f64) -> Value {
    match crate::matches::to_number(v) {
        Some(n) if n.is_finite() => js::num(n.clamp(0.0, max)),
        _ => Value::Null,
    }
}
fn whole(v: Option<&Value>, max: f64) -> Value {
    Some(within(v, max)).filter(|v| !v.is_null()).unwrap_or(json!(0))
}
fn list(v: &Value, max: usize) -> &[Value] {
    v.as_array().map_or(&[], |a| &a[..a.len().min(max)])
}
fn pair(v: &Value, f: impl Fn(&Value) -> Value) -> Option<Value> {
    let a = list(v, 2);
    (a.len() == 2).then(|| json!([f(&a[0]), f(&a[1])]))
}
pub fn live(sport: &str, raw: &Value) -> Option<Value> {
    let r = raw.as_object()?;
    let of = |k: &str| r.get(k).unwrap_or(&Value::Null);
    let some = |v: &Value| !v.is_null() && *v != json!([]) && *v != "";
    let out = match sport.to_lowercase().as_str() {
        "cricket" => {
            let men: Vec<Value> = list(of("batsmen"), 2)
                .iter()
                .map(|b| json!({ "name": word(&b["name"], 40), "runs": whole(b.get("runs"), 999.0), "balls": whole(b.get("balls"), 999.0), "fours": whole(b.get("fours"), 99.0), "sixes": whole(b.get("sixes"), 99.0), "strike": js::truthy(&b["strike"]) }))
                .filter(|b| b["name"] != "")
                .collect();
            let bw = of("bowler");
            let bowler = if word(&bw["name"], 40).is_empty() { Value::Null } else { json!({ "name": word(&bw["name"], 40), "overs": word(&bw["overs"], 6), "maidens": whole(bw.get("maidens"), 99.0), "runs": whole(bw.get("runs"), 999.0), "wickets": whole(bw.get("wickets"), 10.0) }) };
            let good = |b: &String| matches!(b.as_str(), "W" | "WD" | "NB" | "LB" | "B") || ((1..=2).contains(&b.len()) && b.bytes().all(|c| c.is_ascii_digit()));
            let balls: Vec<String> = list(of("balls"), 12).iter().map(|b| word(b, 3).to_uppercase()).filter(good).collect();
            let v = json!({ "kind": "cricket", "runs": within(r.get("runs"), 9999.0), "wickets": within(r.get("wickets"), 10.0), "overs": word(of("overs"), 8), "runRate": within(r.get("runRate"), 99.0), "target": within(r.get("target"), 9999.0), "batsmen": men, "bowler": bowler, "balls": balls });
            ["runs", "batsmen", "balls"].iter().any(|k| some(&v[*k])).then_some(v)
        }
        "football" | "soccer" => {
            let v = json!({ "kind": "football", "clock": word(of("clock"), 10), "period": word(of("period"), 12), "halves": list(of("halves"), 2).iter().filter_map(|h| pair(h, |x| whole(Some(x), 99.0))).collect::<Vec<_>>(), "momentum": within(r.get("momentum"), 100.0) });
            ["clock", "period", "halves", "momentum"].iter().any(|k| some(&v[*k])).then_some(v)
        }
        "tennis" => {
            let server = of("server");
            let v = json!({ "kind": "tennis", "sets": list(of("sets"), 5).iter().filter_map(|s| pair(s, |x| whole(Some(x), 99.0))).collect::<Vec<_>>(), "game": pair(of("game"), |x| word(x, 3).into()), "server": if *server == 0 || *server == 1 { server.clone() } else { Value::Null }, "momentum": within(r.get("momentum"), 100.0) });
            ["sets", "game", "momentum"].iter().any(|k| some(&v[*k])).then_some(v)
        }
        _ => None,
    }?;
    (js::len16(&out.to_string()) <= 4096).then_some(out)
}

// ---------- জমা ----------
fn key_ok(given: &str) -> Option<bool> {
    let own = std::env::var("FEED_API_KEY").ok().filter(|k| !k.is_empty())?;
    use subtle::ConstantTimeEq;
    Some(bool::from(Sha256::digest(given.as_bytes()).ct_eq(&Sha256::digest(own.as_bytes()))))
}
struct News {
    game: Value,
    markets: Vec<Value>,
}
/// Err = লেখা গেল না (ডাটাবেস)
async fn save(tx: &Transaction<'_>, provider: &str, m: &Value, status: &str, start: Option<f64>, logos: &mut Vec<String>) -> Option<News> {
    let external = cut(&m["external_id"], 200)?;
    let (sport, a, b) = (cut(&m["sport"], 30)?.to_lowercase(), cut(&m["team_a"], 200)?, cut(&m["team_b"], 200)?);
    let (league, title) = (cut(&m["league"], 200), format!("{a} vs {b}"));
    let (score_a, score_b, overs) = (cut(&m["score_a"], 50), cut(&m["score_b"], 50), cut(&m["overs"], 50));
    let shown = live(&sport, &m["live"]);
    let mut logo = |k: &str| {
        let src = cut(&m[k], 500).filter(|u| remote(u));
        match src {
            Some(s) => {
                if !logos.contains(&s) {
                    logos.push(s.clone());
                }
                (kept(&s), Some(s))
            }
            None => (picture(&m[k]), None),
        }
    };
    let ((logo_a, src_a), (logo_b, src_b)) = (logo("logo_a"), logo("logo_b"));
    let found = first(tx, "SELECT id, LOWER(status) AS status FROM matches WHERE provider = $1 AND external_id = $2 FOR UPDATE", &[&provider, &external]).await?;
    let was = found["status"].as_str().unwrap_or("");
    let status = if matches!(was, "finished" | "cancelled") { was.to_string() } else { status.to_string() };
    const START: &str = "to_timestamp($10::float8 / 1000) AT TIME ZONE 'UTC'";
    let id = if let Some(id) = found["id"].as_i64() {
        let id = id as i32;
        tx.execute(
            &format!(
                "UPDATE matches SET sport = $1, league = $2, team_a = $3, team_b = $4, title = $5, status = $6, score_a = $7, score_b = $8, overs = $9, start_time = COALESCE({START}, start_time), synced_at = NOW(),
                        logo_a = COALESCE($12, logo_a), logo_b = COALESCE($13, logo_b), live_data = COALESCE($14::jsonb, live_data), logo_a_src = COALESCE($15, logo_a_src), logo_b_src = COALESCE($16, logo_b_src) WHERE id = $11"
            ),
            &[&sport, &league, &a, &b, &title, &status, &score_a, &score_b, &overs, &start, &id, &logo_a, &logo_b, &shown, &src_a, &src_b],
        )
        .await
        .noted()?;
        id
    } else {
        first(
            tx,
            &format!(
                "INSERT INTO matches (sport, league, team_a, team_b, title, status, score_a, score_b, overs, start_time, provider, external_id, synced_at, logo_a, logo_b, live_data, logo_a_src, logo_b_src)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, {START}, $11, $12, NOW(), $13, $14, $15::jsonb, $16, $17) RETURNING id"
            ),
            &[&sport, &league, &a, &b, &title, &status, &score_a, &score_b, &overs, &start, &provider, &external, &logo_a, &logo_b, &shown, &src_a, &src_b],
        )
        .await?["id"]
            .as_i64()? as i32
    };
    let mut markets = Vec::new();
    for mk in list(&m["markets"], 50) {
        let key = cut(Some(&mk["key"]).filter(|k| js::truthy(k)).unwrap_or(&mk["name"]), 80).filter(|k| !k.is_empty());
        let state = Some(&mk["status"]).filter(|s| js::truthy(s)).map_or_else(|| "open".into(), |s| js::string(s).to_lowercase());
        let (Some(key), true, true) = (key, js::truthy(&mk["name"]), matches!(state.as_str(), "open" | "suspended")) else { continue };
        let (mut odds, mut depth, mut runners) = (Map::new(), Map::new(), Map::new());
        for r in list(&mk["runners"], 30) {
            let Some(k) = cut(&r["key"], 40).filter(|k| !k.is_empty()) else { continue };
            let back = odd(&r["back"]);
            if let Some(b) = back {
                odds.insert(k.clone(), js::num(b));
            }
            let off = matches!(js::string(&r["status"]).to_lowercase().as_str(), "suspended" | "closed" | "removed" | "inactive");
            runners.insert(k.clone(), if off { "suspended" } else { "open" }.into());
            depth.insert(k, json!({ "name": cut(&r["name"], 80), "back": back.map(js::num), "lay": odd(&r["lay"]).map(js::num), "back_size": size(r.get("back_size")), "lay_size": size(r.get("lay_size")) }));
        }
        let (kind, name) = (cut(&mk["type"], 50).filter(|t| !t.is_empty()).unwrap_or_else(|| "bookmaker".into()), cut(&mk["name"], 200));
        let (odds, depth, runners) = (Value::from(odds), Value::from(depth), Value::from(runners));
        let old = first(tx, "SELECT id, status FROM markets WHERE match_id = $1 AND market_key = $2 FOR UPDATE", &[&id, &key]).await?;
        let back = "RETURNING id, type, name, status, odds, depth, runner_status";
        let row = if let Some(mid) = old["id"].as_i64() {
            // অ্যাডমিনের বন্ধ বা মেটানো বাজার আর খোলে না
            if !matches!(old["status"].as_str(), Some("open" | "suspended")) {
                continue;
            }
            first(tx, &format!("UPDATE markets SET type = $1, name = $2, odds = $3, depth = $4, status = $5, runner_status = $7, updated_at = NOW() WHERE id = $6 {back}"), &[&kind, &name, &odds, &depth, &state, &(mid as i32), &runners]).await?
        } else {
            first(tx, &format!("INSERT INTO markets (match_id, market_key, type, name, odds, depth, status, runner_status) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) {back}"), &[&id, &key, &kind, &name, &odds, &depth, &state, &runners]).await?
        };
        markets.push(row);
    }
    Some(News { game: json!({ "id": id, "status": status, "score_a": score_a, "score_b": score_b, "overs": overs, "live": shown }), markets })
}

/// ফেরত: (HTTP অবস্থা, উত্তর)
pub async fn take(pool: &Arc<Db>, req: &Parts, body: &Value) -> (u16, Value) {
    let no = |status: u16, text: &str| (status, json!({ "success": false, "message": text }));
    match key_ok(req.headers.get("x-feed-key").and_then(|v| v.to_str().ok()).unwrap_or("")) {
        None => return no(503, "Feed key not configured"),
        Some(false) => return no(401, "Unauthorized"),
        _ => {}
    }
    let Some(games) = body["matches"].as_array().filter(|l| (1..=MOST).contains(&l.len())) else { return no(400, &format!("matches must be an array of 1-{MOST}")) };
    let provider = cut(&body["provider"], 40).filter(|p| !p.is_empty()).unwrap_or_else(|| "admin_feed".into());
    let (mut results, mut news, mut logos) = (Vec::new(), Vec::new(), Vec::new());
    let work = async {
        let mut db = pool.get().await?;
        let tx = db.transaction().await.noted()?;
        for (i, m) in games.iter().enumerate() {
            let mut fail = |why: String| results.push(json!({ "index": i, "ok": false, "error": why }));
            if ["external_id", "sport", "team_a", "team_b"].iter().any(|k| !js::truthy(&m[*k])) {
                fail("external_id, sport, team_a, team_b required".into());
                continue;
            }
            let status = Some(&m["status"]).filter(|s| js::truthy(s)).map_or_else(|| "upcoming".into(), |s| js::string(s).to_lowercase());
            if !matches!(status.as_str(), "upcoming" | "live" | "finished" | "cancelled") {
                fail(format!("invalid status \"{}\"", js::string(&m["status"])));
                continue;
            }
            let given = &m["start_time"];
            let start = if !js::truthy(given) { None } else if given.is_number() { given.as_f64() } else { moment(&if given.as_str().is_some_and(|s| s.len() == 10) { format!("{}T00:00:00", given.as_str().unwrap_or("")).into() } else { given.clone() }, "+00:00") };
            if js::truthy(given) && start.is_none() {
                fail("invalid start_time".into());
                continue;
            }
            tx.batch_execute("SAVEPOINT m").await.noted()?;
            match save(&tx, &provider, m, &status, start, &mut logos).await {
                Some(n) => {
                    tx.batch_execute("RELEASE SAVEPOINT m").await.noted()?;
                    results.push(json!({ "index": i, "ok": true, "match_id": n.game["id"], "markets": n.markets.len() }));
                    news.push(n);
                }
                None => {
                    tx.batch_execute("ROLLBACK TO SAVEPOINT m").await.noted()?;
                    results.push(json!({ "index": i, "ok": false, "error": "database error" }));
                }
            }
        }
        tx.commit().await.noted()
    };
    if work.await.is_none() {
        return no(500, "Feed update failed");
    }
    for n in &news {
        tell(&n.game, &n.markets);
    }
    for src in logos {
        let pool = pool.clone();
        tokio::spawn(async move { fetch(&pool, &src).await });
    }
    (200, json!({ "success": true, "processed": results.iter().filter(|r| r["ok"] == true).count(), "results": results }))
}

// ---------- দর্শকদের জানানো (services/socket.js) ----------
type Seen = HashMap<i64, (String, HashMap<String, String>)>;
static SEEN: LazyLock<Mutex<Seen>> = LazyLock::new(Mutex::default);
fn room(id: &Value) -> String {
    format!("match:{id}")
}
fn tell(m: &Value, markets: &[Value]) {
    let (id, here) = (&m["id"], room(&m["id"]));
    let score = |more: Value| {
        let mut v = json!({ "matchId": id, "score_a": m["score_a"], "score_b": m["score_b"], "overs": m["overs"], "status": m["status"] });
        if let (Some(v), Some(m)) = (v.as_object_mut(), more.as_object()) {
            v.extend(m.clone());
        }
        v
    };
    hub::emit(&[&here], "scoreUpdate", score(json!({ "timestamp": crate::wire::now_iso() })));
    if !m["live"].is_null() {
        hub::emit(&[&here], "liveUpdate", json!({ "matchId": id, "live": m["live"], "timestamp": crate::session::now_ms() as i64 }));
    }
    if !markets.is_empty() {
        hub::emit(&[&here], "marketUpdate", json!({ "matchId": id, "markets": markets }));
        prices(id, markets);
    }
    hub::emit(&["matches"], "matchListUpdate", score(json!({})));
}
/// দর, আর যে অবস্থা সত্যিই বদলেছে শুধু সেটা
pub fn prices(id: &Value, markets: &[Value]) {
    let here = room(id);
    let empty = Map::new();
    let runners = |m: &Value| -> Vec<Value> {
        let (odds, depth, state) = (m["odds"].as_object().unwrap_or(&empty), m["depth"].as_object().unwrap_or(&empty), m["runner_status"].as_object().unwrap_or(&empty));
        let mut keys: Vec<&String> = Vec::new();
        for k in odds.keys().chain(depth.keys()).chain(state.keys()) {
            if !keys.contains(&k) {
                keys.push(k);
            }
        }
        let number = |v: Option<&Value>| crate::matches::to_number(v.filter(|v| !v.is_null())).filter(|n| n.is_finite()).map(js::num);
        keys.iter()
            .map(|k| {
                let d = |f: &str| depth.get(*k).and_then(|d| d.get(f));
                let off = state.get(*k).is_some_and(|s| js::string(s).eq_ignore_ascii_case("suspended"));
                json!({ "key": k, "back": number(odds.get(*k).or_else(|| d("back"))), "lay": number(d("lay")), "backSize": number(d("back_size")), "laySize": number(d("lay_size")), "status": if off { "suspended" } else { "open" } })
            })
            .collect()
    };
    let shown: Vec<Value> = markets.iter().map(|m| json!({ "marketId": m["id"], "status": m["status"], "runners": runners(m) })).collect();
    hub::emit(&[&here], "oddsUpdate", json!({ "matchId": id, "markets": shown, "timestamp": crate::session::now_ms() as i64 }));
    for m in &shown {
        let now: HashMap<String, String> = m["runners"].as_array().into_iter().flatten().map(|r| (js::string(&r["key"]), js::string(&r["status"]))).collect();
        let state = js::string(&m["status"]);
        let old = SEEN.lock().ok().and_then(|mut s| {
            if s.len() > 20_000 {
                s.clear();
            }
            s.insert(m["marketId"].as_i64().unwrap_or(0), (state.clone(), now.clone()))
        });
        if old.as_ref().is_none_or(|o| o.0 != state) {
            hub::emit(&[&here], "marketStatusChange", json!({ "matchId": id, "marketId": m["marketId"], "status": state }));
        }
        for r in m["runners"].as_array().into_iter().flatten() {
            let (key, state) = (js::string(&r["key"]), js::string(&r["status"]));
            if old.as_ref().is_none_or(|o| o.1.get(&key).map_or("open", String::as_str) != state) {
                hub::emit(&[&here], "runnerStatusChange", json!({ "matchId": id, "marketId": m["marketId"], "runner": key, "status": state }));
            }
        }
    }
}
/// অ্যাডমিন একটা বাজার বা একজন প্রতিযোগী বন্ধ-চালু করলে
pub fn market(id: &Value, market: &Value, status: &str) {
    hub::emit(&[&room(id)], "marketStatusChange", json!({ "matchId": id, "marketId": market, "status": status }));
    if let Ok(mut s) = SEEN.lock() {
        s.entry(market.as_i64().unwrap_or(0)).or_default().0 = status.into();
    }
}
pub fn runner(id: &Value, market: &Value, name: &str, status: &str) {
    hub::emit(&[&room(id)], "runnerStatusChange", json!({ "matchId": id, "marketId": market, "runner": name, "status": status }));
    if let Ok(mut s) = SEEN.lock() {
        let e = s.entry(market.as_i64().unwrap_or(0)).or_insert_with(|| ("open".into(), HashMap::new()));
        e.1.insert(name.into(), status.into());
    }
}

// ---------- দলের লোগো নিজের সাইটে রাখা ----------
const EXTS: [&str; 4] = ["png", "jpg", "webp", "gif"];
fn remote(u: &str) -> bool {
    u.len() <= 500 && u.get(..8).is_some_and(|p| p.eq_ignore_ascii_case("https://")) && u.len() > 8 && !u.contains(|c: char| js::is_ws(c) || matches!(c, '"' | '\'' | '<' | '>'))
}
fn folder() -> PathBuf {
    std::env::var("TEAM_LOGO_DIR").ok().filter(|d| !d.is_empty()).map_or_else(|| crate::catalog::root().join("public/images/teams"), PathBuf::from)
}
fn name_of(url: &str) -> String {
    crate::accounts::hex(url)[..24].to_string()
}
fn kept(url: &str) -> Option<String> {
    let n = name_of(url);
    EXTS.iter().find(|e| folder().join(format!("{n}.{e}")).exists()).map(|e| format!("/images/teams/{n}.{e}"))
}
fn kind(b: &[u8]) -> Option<&'static str> {
    (b.len() >= 12).then_some(())?;
    Some(if b.starts_with(&[0x89, b'P', b'N', b'G']) {
        "png"
    } else if b.starts_with(&[0xff, 0xd8, 0xff]) {
        "jpg"
    } else if b.starts_with(b"RIFF") && &b[8..12] == b"WEBP" {
        "webp"
    } else if b.starts_with(b"GIF8") {
        "gif"
    } else {
        return None;
    })
}
async fn fetch(pool: &Arc<Db>, src: &str) -> Option<()> {
    static LINE: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(3);
    static FAILED: LazyLock<Mutex<HashMap<String, Instant>>> = LazyLock::new(Mutex::default);
    let _turn = LINE.acquire().await.ok()?;
    let path = match kept(src) {
        Some(p) => p,
        None => {
            if FAILED.lock().ok()?.get(src).is_some_and(|t| t.elapsed() < Duration::from_secs(600)) {
                return None;
            }
            match download(src).await {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("[teamLogos] skip {} - {e}", src.chars().take(80).collect::<String>());
                    let mut f = FAILED.lock().ok()?;
                    if f.len() > 2000 {
                        f.clear();
                    }
                    f.insert(src.into(), Instant::now());
                    return None;
                }
            }
        }
    };
    let db = pool.get().await?;
    for side in ["a", "b"] {
        db.execute(&format!("UPDATE matches SET logo_{side} = $1 WHERE logo_{side}_src = $2 AND logo_{side} IS DISTINCT FROM $1"), &[&path, &src]).await.noted()?;
    }
    Some(())
}
/// শুধু https, আর ভেতরের কোনো ঠিকানায় নয়। যে ঠিকানা দেখা হলো সংযোগও ঠিক সেটাতেই; প্রতিটা redirect আবার এখান দিয়ে যায়
async fn safe(url: &str) -> Result<(crate::web::Url<'_>, std::net::SocketAddr), String> {
    let to = crate::web::Url::read(url).filter(|u| u.tls && u.login.is_none() && u.port == 443).ok_or("url not allowed")?;
    let at = crate::web::outside(to.host, 443).await?;
    Ok((to, at[0]))
}
async fn download(src: &str) -> Result<String, String> {
    let mut url = src.to_string();
    for _ in 0..3 {
        let (to, at) = safe(&url).await?;
        let (status, next, body) = tokio::time::timeout(Duration::from_secs(5), crate::web::picture(&to, at)).await.map_err(|_| "timeout".to_string())??;
        if let (301 | 302 | 307 | 308, Some(n)) = (status, next) {
            url = if n.starts_with('/') { format!("https://{}{n}", to.host) } else { n };
            continue;
        }
        if status != 200 {
            return Err(format!("status {status}"));
        }
        let ext = kind(&body).ok_or("not an allowed image type")?;
        let (dir, name) = (folder(), format!("{}.{ext}", name_of(src)));
        let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
        let put = async {
            tokio::fs::create_dir_all(&dir).await?;
            tokio::fs::write(&tmp, &body).await?;
            tokio::fs::rename(&tmp, dir.join(&name)).await
        };
        put.await.map_err(|e| e.to_string())?;
        return Ok(format!("/images/teams/{name}"));
    }
    Err("too many redirects".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// আসল TLS সার্ভার বাইরে থেকে redirect দিয়ে ভেতরে পাঠাতে চায়: প্রতিটা ধাপ আবার যাচাই হয়, ভেতরে একটাও সংযোগ যায় না
    #[tokio::test]
    async fn redirects_cannot_lead_inside() {
        use rustls::pki_types::{pem::PemObject, CertificateDer, PrivateKeyDer};
        use std::sync::atomic::{AtomicUsize, Ordering};
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let dir = std::env::temp_dir().join(format!("livo-redirect-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ext"), "subjectAltName=DNS:bahir.test").unwrap();
        for line in ["req -x509 -newkey rsa:2048 -nodes -keyout ca.key -out ca.crt -days 2 -subj /CN=livo-test", "req -newkey rsa:2048 -nodes -keyout s.key -out s.csr -subj /CN=bahir.test", "x509 -req -in s.csr -CA ca.crt -CAkey ca.key -CAcreateserial -out s.crt -days 2 -extfile ext"] {
            assert!(std::process::Command::new("openssl").args(line.split(' ')).current_dir(&dir).output().unwrap().status.success(), "{line}");
        }
        let cert = |n: &str| CertificateDer::from_pem_file(dir.join(n)).unwrap();
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let tls = rustls::ServerConfig::builder_with_provider(provider).with_safe_default_protocol_versions().unwrap().with_no_client_auth().with_single_cert(vec![cert("s.crt")], PrivateKeyDer::from_pem_file(dir.join("s.key")).unwrap()).unwrap();
        let tls = tokio_rustls::TlsAcceptor::from(Arc::new(tls));
        // ভেতরের সার্ভার: কেউ এলেই গোনা হয়
        static INSIDE: AtomicUsize = AtomicUsize::new(0);
        static ASKED: AtomicUsize = AtomicUsize::new(0);
        let trap = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let inside = trap.local_addr().unwrap().port();
        tokio::spawn(async move { while trap.accept().await.is_ok() { INSIDE.fetch_add(1, Ordering::SeqCst); } });
        let outer = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        crate::web::OUTSIDER.set((outer.local_addr().unwrap(), cert("ca.crt"))).unwrap();
        tokio::spawn(async move {
            while let Ok((c, _)) = outer.accept().await {
                let tls = tls.clone();
                tokio::spawn(async move {
                    let mut c = tls.accept(c).await.unwrap();
                    let (mut b, mut n) = ([0u8; 4096], 0);
                    while !b[..n].ends_with(b"\r\n\r\n") { n += c.read(&mut b[n..]).await.unwrap(); }
                    ASKED.fetch_add(1, Ordering::SeqCst);
                    // পথটা "/কোড/hex(গন্তব্য)"
                    let path = String::from_utf8_lossy(&b[..n]).split(' ').nth(1).unwrap().to_string();
                    let part: Vec<&str> = path.split('/').collect();
                    if part[1] == "ok.png" {
                        c.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 16\r\n\r\n\x89PNG000000000000").await.unwrap();
                    } else {
                        let to: Vec<u8> = (0..part[2].len() / 2).map(|i| u8::from_str_radix(&part[2][i * 2..i * 2 + 2], 16).unwrap()).collect();
                        c.write_all(format!("HTTP/1.1 {} X\r\nlocation: {}\r\ncontent-length: 0\r\n\r\n", part[1], String::from_utf8(to).unwrap()).as_bytes()).await.unwrap();
                    }
                    c.shutdown().await.ok();
                });
            }
        });
        let via = |code: u16, to: &str| format!("https://bahir.test/{code}/{}", to.bytes().map(|b| format!("{b:02x}")).collect::<String>());
        unsafe { std::env::set_var("TEAM_LOGO_DIR", &dir) };
        // তুলনার জন্য: বাইরে থেকে বাইরে redirect চলে, মানে টেস্টের সার্ভার ও redirect অনুসরণ দুটোই কাজ করে
        for good in ["https://bahir.test/ok.png".to_string(), via(302, "https://bahir.test/ok.png"), via(301, "/ok.png"), via(307, &via(308, "https://bahir.test/ok.png"))] {
            assert!(download(&good).await.is_ok_and(|p| p.ends_with(".png")), "{good}");
        }
        for code in [301, 302, 307, 308] {
            for bad in [
                format!("http://127.0.0.1:{inside}/"), format!("https://127.0.0.1:{inside}/"), format!("https://localhost:{inside}/"), "https://127.0.0.1/a.png".into(), "https://localhost/a.png".into(), "https://2130706433/a.png".into(), "https://0x7f000001/".into(), "https://[::1]/".into(),
                "https://169.254.169.254/latest/meta-data/".into(), "https://10.0.0.1/".into(), "https://192.168.0.1/".into(), "file:///etc/passwd".into(), format!("https://bahir.test@127.0.0.1:{inside}/"),
            ] {
                let (before, e) = (ASKED.load(Ordering::SeqCst), download(&via(code, &bad)).await.unwrap_err());
                assert!(e == "blocked address" || e == "url not allowed", "{code} {bad}: {e}");
                assert_eq!(ASKED.load(Ordering::SeqCst), before + 1, "redirect পর্যন্ত পৌঁছায়নি: {bad}");
                // দুই ধাপ পরে হলেও
                assert!(download(&via(302, &via(code, &bad))).await.is_err(), "{code} {bad}");
            }
        }
        let round = via(302, &via(302, &via(302, "https://bahir.test/ok.png")));
        assert_eq!(download(&round).await.unwrap_err(), "too many redirects");
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(INSIDE.load(Ordering::SeqCst), 0);
        unsafe { std::env::remove_var("TEAM_LOGO_DIR") };
        std::fs::remove_dir_all(&dir).ok();
    }

    /// ভেতরের ঠিকানা যেভাবেই লেখা হোক, প্রথমেই হোক বা redirect-এর পরে: সংযোগের আগেই থামে
    #[tokio::test]
    async fn inside_is_out_of_reach() {
        for u in [
            "https://127.0.0.1/a.png", "https://127.1/a.png", "https://2130706433/a.png", "https://0x7f000001/a.png", "https://017700000001/a.png", "https://0.0.0.0/a.png", "https://localhost/a.png", "https://[::1]/a.png", "https://[::]/a.png",
            "https://[::ffff:127.0.0.1]/a.png", "https://[::ffff:169.254.169.254]/a.png", "https://[64:ff9b::7f00:1]/a.png", "https://[2002:7f00:1::]/a.png", "https://[fe80::1]/a.png", "https://[fd00::1]/a.png",
            "https://169.254.169.254/latest/meta-data/", "https://10.0.0.5/a.png", "https://172.16.0.1/a.png", "https://192.168.1.1/a.png", "https://100.64.0.1/a.png", "https://198.18.0.1/a.png", "https://192.0.0.192/a.png", "https://224.0.0.1/a.png", "https://255.255.255.255/a.png",
            "http://example.com/a.png", "https://a:b@example.com/a.png", "https://example.com:5432/a.png", "file:///etc/passwd", "gopher://127.0.0.1/x", "//127.0.0.1/a.png",
        ] {
            assert!(safe(u).await.is_err(), "{u}");
        }
        assert!(safe("https://93.184.216.34/a.png").await.is_ok());
    }

    #[test]
    fn cleaning() {
        assert_eq!(live("cricket", &json!({ "runs": "12", "wickets": 99, "balls": ["4", "wd", "zz"], "batsmen": [{ "name": "ক", "runs": 5 }, {}] })).unwrap().to_string(), r#"{"kind":"cricket","runs":12,"wickets":10,"overs":"","runRate":null,"target":null,"batsmen":[{"name":"ক","runs":5,"balls":0,"fours":0,"sixes":0,"strike":false}],"bowler":null,"balls":["4","WD"]}"#);
        assert_eq!((live("golf", &json!({ "a": 1 })), live("tennis", &json!({})), live("football", &json!([1]))), (None, None, None));
        assert_eq!((picture(&json!("/images/a.png")), picture(&json!("//x/a.png")), picture(&json!("https://a/b.png"))), (Some("/images/a.png".into()), None, None));
        assert_eq!((odd(&json!("1.85")), odd(&json!(1)), odd(&json!("x"))), (Some(1.85), None, None));
        for ip in ["127.0.0.1", "10.1.1.1", "169.254.1.1", "::1", "fe80::1", "fd00::1", "::ffff:192.168.0.1", "100.64.0.1"] {
            assert!(crate::web::inner(ip.parse().unwrap()), "{ip}");
        }
        assert!(!crate::web::inner("8.8.8.8".parse().unwrap()) && remote("https://a.test/x.png") && !remote("http://a.test/x.png"));
    }
}
