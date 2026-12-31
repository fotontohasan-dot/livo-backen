//! প্রোভাইডারের গেমের তালিকা লবিতে আনা (services/casinoGameSync.js, services/casinoProviders, services/staticGameThumbs.js)।
//!
//! এবার না আসা গেম মোছে না, নিষ্ক্রিয় হয়; অ্যাডমিনের বন্ধ করা গেম আর হাতে দেওয়া ছবি sync ছোঁয় না।
use livo_core::{game_match, js, live_cards};
use regex_lite::Regex;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, OnceLock};
use std::time::Duration;

use crate::db::{Db, Noted};
use crate::dbg::{self, cut, deep, list_of};
use crate::news;
use crate::pg::rows;
use crate::play::{Scorpio, Vendor};
use crate::purse::House;
use crate::sync::vendor;
use crate::web::Url;

/// services/casinoProviders/index.js-এর ক্রমে। নকল আর নথি ছাড়া "db-games" Node-এ থাকে
pub const ALL: [&str; 5] = ["db-live", "panda-sports", "db-esports", "db-slots", "scorpio"];
static ROOT: OnceLock<PathBuf> = OnceLock::new();
pub fn set_root(root: PathBuf) {
    ROOT.set(root).ok();
}
pub fn root() -> PathBuf {
    ROOT.get().cloned().unwrap_or_default()
}

#[derive(Clone, Default)]
struct Game {
    id: String,
    name: String,
    category: String,
    sub: Option<String>,
    picture: Option<String>,
    rtp: Option<f64>,
    active: bool,
    raw: Value,
}
fn text(v: &Value) -> Option<String> {
    (!v.is_null()).then(|| js::trim(&js::string(v)).to_string()).filter(|s| !s.is_empty())
}
/// ০.৯৬ বা ৯৬, দুটোই ৯৬
fn rtp(v: &Value) -> Option<f64> {
    let n = js::number(&text(v)?);
    let n = if n <= 1.0 { n * 100.0 } else { n };
    (n.is_finite() && n > 0.0 && n <= 100.0).then(|| (n * 100.0).round() / 100.0)
}

fn linkish(v: &Value) -> Option<String> {
    static LINK: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)^(https?:)?//\S+$").ok());
    let s = js::trim(v.as_str()?);
    LINK.as_ref()?.is_match(s).then(|| s.to_string())
}
/// কার্ডের ছবির লিংক: শুধু সাধারণ https, নিজের নেটওয়ার্কের ঠিকানা নয়
pub fn safe_picture(raw: &str) -> Option<String> {
    let t = js::trim(raw);
    if t.starts_with('/') && !t.starts_with("//") {
        return Some(raw.into());
    }
    (!t.is_empty() && js::len16(t) <= 500 && !t.contains(|c: char| js::is_ws(c) || "\"'<>\\`".contains(c))).then_some(())?;
    let t = if t.get(..7).is_some_and(|p| p.eq_ignore_ascii_case("http://")) { format!("https://{}", &t[7..]) } else if t.starts_with("//") && !t.starts_with("///") { format!("https:{t}") } else { t.to_string() };
    let t = if t.get(..8).is_some_and(|p| p.eq_ignore_ascii_case("https://")) { format!("https://{}", &t[8..]) } else { return None };
    let u = Url::read(&t)?;
    let host = u.host.to_lowercase();
    let local = !host.contains('.') || host.ends_with(".local") || host.ends_with(".internal");
    let inside = host.parse::<std::net::Ipv4Addr>().is_ok_and(|ip| ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.octets()[0] == 0);
    (u.login.is_none() && !local && !inside).then_some(())?;
    let port = if u.port == 443 { String::new() } else { format!(":{}", u.port) };
    let hash = t.split_once('#').map_or(String::new(), |(_, h)| format!("#{h}"));
    let path: String = format!("{}{hash}", u.path).bytes().map(|b| if (0x21..0x7f).contains(&b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect();
    Some(format!("https://{host}{port}{path}"))
}

// ---------- Scorpio ----------
pub fn picture(g: &Value) -> Option<String> {
    const NAMES: [&str; 15] = ["gameImage", "gameIcon", "image", "imageUrl", "image_url", "icon", "iconUrl", "img", "imgUrl", "thumbnail", "thumbnailUrl", "thumb", "logo", "cover", "picture"];
    // EGT: ছবি একটা বস্তু; কার্ড বর্গাকার, তাই squareTile আগে
    const PATHS: [&[&str]; 8] = [&["mobile", "squareTile"], &["squareTile"], &["desktop", "squareTile"], &["mobile", "icon", "medium"], &["desktop", "landscapeTile"], &["mobile", "icon", "small"], &["desktop", "gameCover"], &["mobile", "verticalTile", "small"]];
    fn any(v: &Value, depth: u8) -> Option<String> {
        let list: Vec<&Value> = match v {
            Value::Object(m) if depth <= 4 => m.values().collect(),
            Value::Array(a) if depth <= 4 => a.iter().collect(),
            _ => return None,
        };
        list.into_iter().find_map(|v| linkish(v).or_else(|| any(v, depth + 1)))
    }
    fn named(v: &Value, depth: u8) -> Option<String> {
        v.as_object()?.iter().find_map(|(k, v)| {
            let k = k.to_lowercase();
            let hit = ["img", "image", "icon", "thumb", "logo", "cover"].iter().any(|w| k.contains(w)).then(|| linkish(v)).flatten();
            hit.or_else(|| if depth < 1 && v.is_object() { named(v, depth + 1) } else { None })
        })
    }
    let own = &g["gameImage"];
    if let Some(s) = own.as_str().map(js::trim).filter(|s| !s.is_empty()) {
        return Some(s.into());
    }
    if own.is_object() || own.is_array() {
        let hit = PATHS.iter().find_map(|p| linkish(p.iter().fold(own, |v, k| &v[*k]))).or_else(|| any(own, 0));
        if hit.is_some() {
            return hit;
        }
    }
    NAMES.iter().find_map(|k| linkish(&g[*k])).or_else(|| named(g, 0))
}
/// নাম আর সংস্করণ-চিহ্ন ছাড়া নাম: "5 Burning Clover High RTP" → "5 Burning Clover"
fn keys(name: &str) -> Vec<String> {
    static TAIL: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)\s*(?:[-–(]\s*)?(?:high\s*rtp|progressive(?:\s*jp)?|jackpot|jp)\s*\)?\s*$").ok());
    let mut out = vec![game_match::normalize(name)];
    let mut t = name.to_string();
    for _ in 0..3 {
        let Some(m) = TAIL.as_ref().and_then(|r| r.find(&t)).map(|m| m.start()) else { break };
        t.truncate(m);
        out.push(game_match::normalize(&t));
    }
    let mut kept: Vec<String> = Vec::new();
    for k in out {
        if js::len16(&k) >= 3 && !kept.contains(&k) {
            kept.push(k);
        }
    }
    kept
}
/// EGT ২০২৩-এ নাম বদলে Amusnet: একই গেমের ছবি না থাকলে ওই নামেরটা
fn borrow(list: &mut [Game]) {
    let egt = |g: &Game| g.sub.as_deref().is_some_and(|s| s.to_lowercase().starts_with("egt"));
    if !list.iter().any(|g| g.picture.is_none() && egt(g)) {
        return;
    }
    let mut have: HashMap<String, (String, u8)> = HashMap::new();
    for g in list.iter() {
        let Some(p) = &g.picture else { continue };
        let rank = if g.sub.as_deref().is_some_and(|s| s.to_lowercase().contains("amusnet")) { 0 } else if egt(g) { 1 } else { continue };
        for k in keys(&g.name) {
            if have.get(&k).is_none_or(|(_, r)| rank < *r) {
                have.insert(k, (p.clone(), rank));
            }
        }
    }
    for g in list.iter_mut().filter(|g| g.picture.is_none() && egt(g)) {
        g.picture = keys(&g.name).iter().find_map(|k| have.get(k)).map(|(p, _)| p.clone());
    }
}
async fn scorpio(pool: &Arc<Db>, c: &Scorpio) -> Result<Vec<Game>, String> {
    let list = async |path: String| c.call(pool, "GET", &path, None).await.map(|v| v.as_array().cloned().unwrap_or_default()).map_err(|e| if let dbg::Oops::Api(r) = e { r.full } else { e.line() });
    let mut out = Vec::new();
    for p in list("/v1/provider/list".into()).await? {
        let id = js::number(&js::string(&p["providerId"]));
        if js::number(&js::string(&p["status"])) != 1.0 || !(c.providers.is_empty() || c.providers.iter().any(|n| *n as f64 == id)) {
            continue;
        }
        let shown = js::string(&p["providerId"]);
        let path = format!("/v1/game/list/{}", crate::desk::encode(&shown));
        let games = match list(path.clone()).await {
            Ok(g) => g,
            Err(_) => {
                tokio::time::sleep(Duration::from_secs(1)).await;
                list(path).await?
            }
        };
        for g in games {
            let Some(name) = Some(&g["gameName"]).filter(|n| js::truthy(n)).and_then(text) else { continue };
            if g["gameID"].is_null() {
                continue;
            }
            out.push(Game {
                id: format!("{shown}:{}", js::string(&g["gameID"])),
                name,
                category: match js::string(&g["gameType"]).as_str() {
                    "0" => "slots",
                    "1" => "live",
                    _ => "other",
                }
                .into(),
                sub: Some(&p["providerName"]).filter(|n| js::truthy(n)).and_then(text),
                picture: picture(&g),
                active: g["inMaintenance"] != true,
                raw: json!({ "providerId": p["providerId"], "providerName": p["providerName"], "providerLogo": null, "gameID": g["gameID"], "gameType": g["gameType"] }),
                ..Game::default()
            });
        }
    }
    borrow(&mut out);
    Ok(out)
}

// ---------- বাকি প্রোভাইডার ----------
fn live(s: &crate::settings::Settings) -> Vec<Game> {
    // লাইভ টেবিলের ধরন, যেগুলো ডিফল্টে লবিতে আসে (নথির ৬.৪)
    const KINDS: [u32; 25] = [2001, 2002, 2003, 2004, 2005, 2006, 2007, 2008, 2009, 2010, 2011, 2014, 2016, 2019, 2020, 2021, 2022, 2023, 2025, 2026, 2030, 2034, 2037, 2038, 2039];
    let given = s.get("DB_LIVE_GAMES");
    let extra: Vec<Value> = if given.is_empty() {
        let names = live_cards::constants(&Value::Null);
        KINDS.iter().map(|k| json!({ "gameTypeId": k.to_string(), "name": names["GAME_TYPE_NAMES"][k.to_string()].as_str().map_or_else(|| format!("Live {k}"), String::from) })).collect()
    } else if given.eq_ignore_ascii_case("none") {
        Vec::new()
    } else {
        serde_json::from_str::<Value>(&given).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default()
    };
    let mut out = vec![Game { id: "lobby".into(), name: s.or("DB_LIVE_LOBBY_NAME", "DB Live Casino"), category: "live".into(), sub: Some("lobby".into()), picture: Some(s.get("DB_LIVE_LOBBY_THUMBNAIL")).filter(|p| !p.is_empty()), active: true, ..Game::default() }];
    for g in &extra {
        let Some(name) = Some(&g["name"]).filter(|n| js::truthy(n)).and_then(text) else { continue };
        let (id, sub) = if js::truthy(&g["tableId"]) { (format!("table-{}", js::string(&g["tableId"])), "table") } else if js::truthy(&g["gameTypeId"]) { (format!("type-{}", js::string(&g["gameTypeId"])), "game") } else { continue };
        out.push(Game { id, name, category: "live".into(), sub: text(&g["subCategory"]).or_else(|| Some(sub.into())), picture: text(&g["thumbnail"]), active: true, raw: g.clone(), ..Game::default() });
    }
    out
}
/// তালিকা আনার ভুল, খাতায় যেভাবে থাকে
fn said(e: dbg::Oops) -> String {
    match e {
        dbg::Oops::Api(r) => r.full,
        e => e.line(),
    }
}
async fn gaming(pool: &Arc<Db>, c: &dbg::Config) -> Result<Vec<Game>, String> {
    let category = c.def.category.to_string();
    let lobby = Game { id: "lobby".into(), name: c.lobby_name.clone(), category: category.clone(), sub: Some("lobby".into()), picture: Some(c.lobby_picture.clone()).filter(|p| !p.is_empty()), active: true, ..Game::default() };
    if !c.def.catalogue {
        return Ok(vec![lobby]);
    }
    let either = |a: &Value, b: &Value| if js::truthy(a) { a.clone() } else { b.clone() };
    let items: Vec<Game> = if !c.games.is_empty() {
        let l = serde_json::from_str::<Value>(&c.games).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default();
        l.iter()
            .filter_map(|g| {
                let id = Some(either(&g["gameId"], &g["id"])).filter(js::truthy).and_then(|v| text(&v))?;
                Some(Game { id, name: Some(&g["name"]).filter(|n| js::truthy(n)).and_then(text)?, category: text(&g["category"]).unwrap_or_else(|| category.clone()), sub: text(&g["subCategory"]), picture: text(&either(&g["thumbnail"], &g["icon"])), active: true, raw: g.clone(), ..Game::default() })
            })
            .collect()
    } else if c.slots() {
        let d = c.slots_call(pool, "games", "/gameConfig", None, false).await.map_err(|e| format!("DB Slots {}: {}", e.code(), e.short()))?;
        d["games"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|g| {
                Some(Game { id: text(&g["gameId"])?, name: Some(&g["gameName"]).filter(|n| js::truthy(n)).and_then(text)?, category: category.clone(), sub: text(&g["typeNames"]), picture: text(&g["iconUrl"]), active: js::number(&js::string(&g["status"])) != 2.0, raw: g.clone(), ..Game::default() })
            })
            .collect()
    } else if c.path("games").is_empty() {
        Vec::new()
    } else {
        let (d, _) = c.call(pool, "games", &[("lang", c.lang.as_str().into())]).await.map_err(said)?;
        list_of(&d)
            .iter()
            .filter_map(|g| {
                let state = deep(g, &["status", "state", "enabled"]);
                Some(Game {
                    id: text(&deep(g, &["gameId", "gameCode", "code", "id"]))?,
                    name: text(&deep(g, &["gameName", "name", "nameEn", "enName", "title"]))?,
                    category: category.clone(),
                    sub: text(&deep(g, &["gameType", "type", "category"])),
                    picture: text(&deep(g, &["icon", "image", "img", "imageUrl", "logo", "thumbnail"])),
                    rtp: rtp(&deep(g, &["rtp"])),
                    active: state.is_null() || matches!(js::string(&state).as_str(), "1" | "true" | "online" | "active" | "ON"),
                    raw: g.clone(),
                })
            })
            .collect()
    };
    Ok(if items.is_empty() { vec![lobby] } else { items })
}

async fn games(pool: &Arc<Db>, v: &Vendor) -> Result<Vec<Game>, String> {
    match v {
        Vendor::Scorpio(c) => scorpio(pool, c).await,
        Vendor::House(House::Dbg(c)) => gaming(pool, c).await,
        Vendor::House(House::Live(_)) => {
            let db = pool.get().await.ok_or("ডাটাবেস")?;
            Ok(live(&crate::settings::Settings::load(&db, "DB_LIVE_").await.ok_or("ডাটাবেস")?))
        }
    }
}

pub struct Synced {
    pub provider: &'static str,
    pub error: Option<String>,
    pub added: i32,
    pub updated: i32,
    pub removed: i32,
}
/// একটা প্রোভাইডারের সব গেম; ব্যর্থ হলেও বাকিগুলো চলে
pub async fn one(pool: &Arc<Db>, id: &'static str, v: &Vendor) -> Synced {
    let mut out = Synced { provider: id, error: None, added: 0, updated: 0, removed: 0 };
    let log: Option<i64> = match pool.get().await {
        Some(db) => db.query_one("INSERT INTO provider_sync_log (provider, status) VALUES ($1, 'running') RETURNING id", &[&id]).await.noted().and_then(|r| r.try_get(0).noted()),
        None => None,
    };
    let work = async {
        let list = games(pool, v).await?;
        let db = pool.get().await.ok_or("ডাটাবেস সংযোগ পাওয়া যায়নি")?;
        let fail = |e: tokio_postgres::Error| e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().to_string());
        let sql = "INSERT INTO games (slug, name, category, sub_category, provider, provider_game_id, thumbnail_url, rtp, has_demo, is_mobile, is_active, last_synced_at, raw_meta)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8::text::numeric, false, true, $9, NOW(), $10)
             ON CONFLICT (provider, provider_game_id) DO UPDATE SET name = EXCLUDED.name, category = EXCLUDED.category, sub_category = EXCLUDED.sub_category,
               thumbnail_url = CASE WHEN games.thumbnail_locked THEN games.thumbnail_url ELSE COALESCE(EXCLUDED.thumbnail_url, games.thumbnail_url) END,
               rtp = EXCLUDED.rtp, has_demo = EXCLUDED.has_demo, is_mobile = EXCLUDED.is_mobile, is_active = EXCLUDED.is_active, last_synced_at = NOW(), raw_meta = EXCLUDED.raw_meta RETURNING (xmax = 0) AS inserted";
        let st = db.prepare(sql).await.map_err(fail)?;
        let mut seen = Vec::with_capacity(list.len());
        for g in &list {
            let raw = Some(&g.raw).filter(|r| js::truthy(r));
            let r = db.query_one(&st, &[&format!("{id}:{}", g.id), &g.name, &g.category, &g.sub, &id, &g.id, &g.picture.as_deref().and_then(safe_picture), &g.rtp.map(js::num_str), &g.active, &raw]).await.map_err(fail)?;
            if r.try_get(0).unwrap_or(false) { out.added += 1 } else { out.updated += 1 }
            seen.push(g.id.as_str());
        }
        out.removed = db.execute("UPDATE games SET is_active = false WHERE provider = $1 AND is_active = true AND NOT (provider_game_id = ANY($2::text[]))", &[&id, &seen]).await.map_err(fail)? as i32;
        db.execute("UPDATE provider_sync_log SET finished_at = NOW(), status = 'success', games_added = $2, games_updated = $3, games_removed = $4 WHERE id = $1", &[&log, &out.added, &out.updated, &out.removed]).await.map_err(fail)?;
        Ok::<_, String>(())
    };
    match work.await {
        Ok(()) => {
            println!("✅ [casinoSync] {id}: +{} নতুন, {} হালনাগাদ, {} নিষ্ক্রিয়", out.added, out.updated, out.removed);
            thumbs(pool, Some(id)).await;
        }
        Err(e) => {
            eprintln!("❌ [casinoSync] {id} ব্যর্থ: {e}");
            if let Some(db) = pool.get().await {
                db.execute("UPDATE provider_sync_log SET finished_at = NOW(), status = 'failed', error_message = $2, games_added = $3, games_updated = $4 WHERE id = $1", &[&log, &cut(&e, 1000), &out.added, &out.updated]).await.noted();
            }
            news::game("sync_failed", id, json!({ "error": e }));
            out.error = Some(e);
        }
    }
    out
}
/// গেমের তালিকা কতবার বদলেছে; লবির মনে রাখা ছবি (lobby.rs) পুরনো কি না এটা দিয়ে বোঝে
pub static CHANGES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// নিজেদের বানানো ছবি বসানো; হাতে দেওয়া ছবি আর প্রোভাইডারের নিজের ছবি থাকে
pub async fn thumbs(pool: &Db, only: Option<&str>) {
    // এর ঠিক আগে গেম যোগ বা বদল শেষ হয়েছে
    CHANGES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let manifest: Map<String, Value> = ROOT.get().and_then(|r| std::fs::read(r.join("public/images/games/manifest.json")).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    for (provider, files) in manifest.iter().filter(|(p, _)| only.is_none_or(|o| o == p.as_str())) {
        let Some(db) = pool.get().await else { return };
        let Some(games) = rows(&**db, "SELECT id, name, slug, provider, provider_game_id, thumbnail_url, thumbnail_locked FROM games WHERE provider = $1 ORDER BY id", &[provider]).await else { continue };
        if games.is_empty() {
            continue;
        }
        let plain = |v: &Value| v.as_str().unwrap_or("").to_string();
        let list: Vec<Value> = games.iter().map(|g| json!({ "name": plain(&g["name"]), "slug": plain(&g["slug"]), "provider": provider, "provider_game_id": plain(&g["provider_game_id"]) })).collect();
        let (mut pick, mut usual): (HashMap<usize, String>, Option<String>) = (HashMap::new(), None);
        for (file, original) in files.as_object().into_iter().flatten() {
            let url = format!("/images/games/{provider}/{file}");
            if original == "__default__" {
                usual = Some(url);
            } else if let Some(i) = game_match::match_game(&json!({ "fileName": original, "games": list }))["index"].as_u64() {
                pick.entry(i as usize).or_insert(url);
            }
        }
        for (i, g) in games.iter().enumerate() {
            let now = g["thumbnail_url"].as_str().unwrap_or("");
            if g["thumbnail_locked"] == true {
                continue;
            }
            let own = !now.is_empty() && !now.starts_with("/images/games/");
            let Some(url) = pick.get(&i).or(usual.as_ref().filter(|_| !own)).filter(|u| u.as_str() != now) else { continue };
            if let Some(id) = g["id"].as_i64() {
                db.execute("UPDATE games SET thumbnail_url = $2 WHERE id = $1", &[&(id as i32), url]).await.noted();
            }
        }
    }
}

pub async fn enabled(pool: &Arc<Db>) -> Result<Vec<(&'static str, Vendor)>, String> {
    let mut out = Vec::new();
    for id in ALL {
        let v = vendor(pool, id).await?;
        if v.enabled(id) {
            out.push((id, v));
        }
    }
    Ok(out)
}
/// বন্ধ প্রোভাইডারের গেম লবি থেকে সরায়
pub async fn hide(pool: &Arc<Db>) {
    let Ok(list) = enabled(pool).await else { return };
    let off: Vec<&str> = ALL.into_iter().filter(|id| !list.iter().any(|(e, _)| e == id)).collect();
    if let Some(db) = pool.get().await {
        db.execute("UPDATE games SET is_active = false WHERE provider = ANY($1::text[]) AND is_active = true", &[&off]).await.noted();
    }
}
/// সব চালু প্রোভাইডার; বন্ধ করা প্রোভাইডারের গেম লুকায়
pub async fn all(pool: &Arc<Db>) -> Result<String, String> {
    hide(pool).await;
    let list = enabled(pool).await?;
    if list.is_empty() {
        return Ok("কোনো ক্যাসিনো প্রোভাইডার কনফিগার করা নেই — কিছু করা হয়নি".into());
    }
    let mut said = Vec::new();
    for (id, v) in &list {
        let s = one(pool, id, v).await;
        said.push(match s.error {
            None => format!("{}: +{}/{} হালনাগাদ/{} নিষ্ক্রিয়", s.provider, s.added, s.updated, s.removed),
            Some(e) => format!("{}: ব্যর্থ ({e})", s.provider),
        });
    }
    Ok(said.join("; "))
}
/// চালু কিন্তু লবিতে গেম নেই এমন প্রোভাইডার
pub async fn missing(pool: &Arc<Db>) -> Result<String, String> {
    let list = enabled(pool).await?;
    if list.is_empty() {
        return Ok("কোনো ক্যাসিনো প্রোভাইডার কনফিগার করা নেই".into());
    }
    let have = {
        let db = pool.get().await.ok_or("ডাটাবেস সংযোগ পাওয়া যায়নি")?;
        rows(&**db, "SELECT DISTINCT provider FROM games WHERE is_active = true AND admin_disabled = false", &[]).await.ok_or("ডাটাবেস")?
    };
    let mut said = Vec::new();
    for (id, v) in list.iter().filter(|(id, _)| !have.iter().any(|r| r["provider"] == *id)) {
        let s = one(pool, id, v).await;
        said.push(match s.error {
            None => format!("{}: +{}", s.provider, s.added),
            Some(e) => format!("{}: ব্যর্থ ({e})", s.provider),
        });
    }
    Ok(if said.is_empty() { "সব সক্রিয় প্রোভাইডারের গেম লবিতে আছে".into() } else { said.join("; ") })
}

/// নিজে সাসপেন্ড হওয়া প্রোভাইডারকে একটা হালকা কল; উঠে দাঁড়ালে নিজে চালু হয় (services/autoSuspend.js runProbes)
pub async fn probe(pool: &Arc<Db>) -> Result<String, String> {
    let gap = std::env::var("AUTO_SUSPEND_PROBE_INTERVAL_MS").ok().and_then(|v| v.trim().parse::<f64>().ok()).filter(|n| *n > 0.0).unwrap_or(120_000.0);
    let mut n = 0;
    for id in ALL {
        let name = format!("casino:{id}");
        let won = {
            let db = pool.get().await.ok_or("ডাটাবেস সংযোগ পাওয়া যায়নি")?;
            // কয়েকটা সার্ভার চললেও একই প্রোভাইডারকে একটাই কল
            db.execute("UPDATE integration_suspend SET last_probe_at = NOW() WHERE name = $1 AND suspended AND source = 'auto' AND (last_probe_at IS NULL OR last_probe_at <= NOW() - ($2::float8 * INTERVAL '1 millisecond'))", &[&name, &gap]).await.noted() == Some(1)
        };
        if !won {
            continue;
        }
        n += 1;
        match vendor(pool, id).await? {
            Vendor::House(House::Dbg(c)) if c.slots() => drop(c.slots_call(pool, "games", "/gameConfig", None, false).await),
            Vendor::House(House::Dbg(c)) => drop(c.call(pool, if c.path("probe").is_empty() { "balance" } else { "probe" }, &[("account", c.login_name(1).into()), ("currency", c.currency_code.as_str().into())]).await),
            // তালিকাটা নিজেদের, বাইরে কিছু যায় না
            Vendor::House(House::Live(_)) => {}
            Vendor::Scorpio(c) => drop(c.call(pool, "GET", "/v1/provider/list", None).await),
        }
    }
    Ok(if n > 0 { format!("{n}টি probe চালানো হয়েছে") } else { "কোনো probe লাগেনি".into() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures() {
        for (a, b) in [
            ("http://A.test/x y.png", None), (" http://A.test/x.png?a=1 ", Some("https://a.test/x.png?a=1")), ("//a.test/ছ.png", Some("https://a.test/%E0%A6%9B.png")), ("https://u:p@a.test/x", None), ("https://10.0.0.1/x", None), ("https://localhost/x", None),
            ("https://a.internal/x", None), ("/images/x.png", Some("/images/x.png")), ("ftp://a.test/x", None), ("https://172.20.1.1/x", None), ("https://8.8.8.8/x", Some("https://8.8.8.8/x")),
        ] {
            assert_eq!(safe_picture(a).as_deref(), b, "{a}");
        }
        assert_eq!(picture(&json!({ "gameImage": { "desktop": { "gameCover": "https://a.test/c" }, "mobile": { "squareTile": "https://a.test/s" } } })).as_deref(), Some("https://a.test/s"));
        assert_eq!(picture(&json!({ "gameImage": "", "x": { "bigIcon": "https://a.test/i" } })).as_deref(), Some("https://a.test/i"));
        assert_eq!(picture(&json!({ "gameName": "x" })), None);
    }
    #[test]
    fn borrows_pictures() {
        let g = |name: &str, sub: &str, p: Option<&str>| Game { name: name.into(), sub: Some(sub.into()), picture: p.map(String::from), ..Game::default() };
        let mut l = [g("5 Burning Clover High RTP", "EGT Digital", None), g("5 Burning Clover", "Amusnet", Some("https://a/1")), g("5 Burning Clover", "Other", Some("https://a/2")), g("Lone", "EGT", None)];
        borrow(&mut l);
        assert_eq!((l[0].picture.as_deref(), l[3].picture.as_deref()), (Some("https://a/1"), None));
        assert_eq!((rtp(&json!(0.965)), rtp(&json!("97")), rtp(&json!(150)), rtp(&Value::Null)), (Some(96.5), Some(97.0), None, None));
    }
}
