//! হোম ও গেমের তালিকা (services/homeCasino.js, routes/games.js, promoPopup.js, staticGameThumbs.js, fallbackArt.js)। শুধু-পড়া।
use livo_core::{game_match, js};
use serde_json::{json, Map, Value};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;
use tokio_postgres::Client;
use unicode_normalization::UnicodeNormalization;
use unicode_script::{Script, UnicodeScript};

use crate::db::Noted;
use crate::member::Query;
use crate::pg::{first, rows};
use crate::rewards::rules;
use crate::texts::Texts;

const TABS: [&str; 8] = ["hot", "slots", "live", "poker", "sports", "fishing", "lottery", "esports"];
const BASE: &str = "is_active = true AND admin_disabled = false AND provider IS NOT NULL AND provider_game_id IS NOT NULL";
const CARD: &str = "id, slug, name, category, provider, provider_game_id, thumbnail_url";
const NOT_SPORTS: &str = "provider NOT IN ('panda-sports','db-esports')";
const TAB: &str = "(CASE
  WHEN provider = 'db-esports' THEN 'esports'
  WHEN provider = 'panda-sports' THEN 'sports'
  WHEN category ~* 'live' THEN 'live'
  WHEN category ~* 'fish' OR name ~* '(fishing|ocean king|fish hunter|dinosaur tycoon|boom legend)' THEN 'fishing'
  WHEN category ~* '(lotter|keno|bingo|lotto)' OR name ~* '(lottery|keno|bingo|lotto)' THEN 'lottery'
  WHEN category ~* '(poker|table|card|baccarat|blackjack|roulette)'
    OR name ~* '(poker|baccarat|blackjack|teen ?patti|andar|rummy|dragon ?(&|and)? ?tiger|sic ?bo|roulette|callbreak|ludo|domino|jhandi|tongits|pusoy)' THEN 'poker'
  ELSE 'slots' END)";
const BRAND: &str = "(CASE WHEN provider = 'scorpio' AND sub_category IS NOT NULL THEN sub_category ELSE provider END)";
const PLAYS: &str = "LEFT JOIN (SELECT provider AS p_provider, game_id AS p_game, COUNT(*)::int AS plays FROM game_sessions WHERE created_at > NOW() - INTERVAL '30 days' GROUP BY provider, game_id) pl
                     ON pl.p_provider = games.provider AND pl.p_game = games.provider_game_id";
const FOR: Duration = Duration::from_secs(60);
const GRID: usize = 48;
const PAGE: usize = 60;

fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}

/// JS-এর localeCompare: চিহ্ন, অঙ্ক, ল্যাটিন (উচ্চারণচিহ্ন বাদে), তারপর অন্য লিপি
pub fn collate(a: &str, b: &str) -> Ordering {
    use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};
    const SIGNS: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";
    let plain = |s: &str| s.nfd().filter(|c| !is_combining_mark(*c)).collect::<String>();
    let key = |s: &str| {
        plain(s)
            .chars()
            .map(|c| match SIGNS.find(c) {
                Some(i) => i,
                None if c.is_ascii_alphanumeric() => 100 + c.to_ascii_lowercase() as usize,
                None if c.is_alphanumeric() => 1000 + c as usize,
                None => 50,
            })
            .collect::<Vec<_>>()
    };
    // একই অক্ষর হলে চিহ্ন ছাড়াটা, তারপর ছোট হাতেরটা আগে
    let marks = |s: &str| s.nfd().map(|c| if is_combining_mark(c) { c as u32 } else { 0 }).collect::<Vec<_>>();
    let case = |s: &str| plain(s).chars().map(|c| c.is_ascii_uppercase()).collect::<Vec<_>>();
    key(a).cmp(&key(b)).then_with(|| marks(a).cmp(&marks(b))).then_with(|| case(a).cmp(&case(b)))
}

const LOGOS: [(&str, &str); 21] = [
    ("pragmatic-play", "pragmatic-play"), ("jili", "jili"), ("pgsoft", "pg-soft"), ("pg-soft", "pg-soft"), ("spribe", "spribe"), ("hacksaw", "hacksaw-gaming"), ("hacksaw-gaming", "hacksaw-gaming"),
    ("nolimit-city", "nolimit-city"), ("evolution", "evolution"), ("netent", "netent"), ("red-tiger", "red-tiger"), ("microgaming", "microgaming"), ("playson", "playson"), ("playn-go", "playn-go"),
    ("wazdan", "wazdan"), ("yggdrasil", "yggdrasil"), ("relax-gaming", "relax-gaming"), ("spinomenal", "spinomenal"), ("quickspin", "quickspin"), ("betsoft", "betsoft"), ("big-time-gaming", "big-time-gaming"),
];
fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.to_lowercase().chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}
fn brand(name: &str, logo: &str) -> Value {
    let label = match name {
        "db-live" => "DB Live",
        "db-slots" => "DB Slots",
        "panda-sports" => "Panda Sports",
        "db-esports" => "DB eSports",
        n => n,
    };
    let s = slug(name);
    let own = LOGOS.iter().find(|(k, _)| *k == s).map(|(_, f)| format!("/images/providers/{f}.jpg"));
    let logo = js::trim(logo);
    let safe = (logo.starts_with('/') && !logo.starts_with("//") && !logo.starts_with("/media/")).then(|| logo.to_string());
    json!({ "name": name, "label": label, "logo": own.or(safe) })
}
fn category_key(category: &str) -> Option<&'static str> {
    let c = category.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| c.contains(w));
    Some(match () {
        _ if has(&["slot"]) => "slots",
        _ if has(&["live"]) => "live",
        _ if has(&["crash"]) => "crash",
        _ if has(&["table", "card", "baccarat", "roulette", "blackjack"]) => "table",
        _ if has(&["fish"]) => "fishing",
        _ if has(&["lotter", "keno", "bingo"]) => "lottery",
        _ if has(&["poker"]) => "poker",
        _ if has(&["esport", "e-sport"]) => "esports",
        _ if has(&["sport"]) => "sports",
        _ => return None,
    })
}
fn rank(category: &str) -> usize {
    const ORDER: [&str; 9] = ["slots", "live", "crash", "table", "fishing", "lottery", "poker", "esports", "sports"];
    category_key(category).and_then(|k| ORDER.iter().position(|o| *o == k)).unwrap_or(ORDER.len())
}
fn name_key(g: &Value) -> String {
    text(g, "name").to_lowercase().split(js::is_ws).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}
/// services/fallbackArt.js
fn fallback_art(g: &Value) -> String {
    let hit = |s: &str| {
        let s = s.to_ascii_lowercase();
        let has = |words: &[&str]| words.iter().any(|w| s.contains(w));
        // "a ?b": মাঝে একটা ফাঁকা থাকতেও পারে
        let near = |a: &str, b: &str| s.contains(&format!("{a}{b}")) || s.contains(&format!("{a} {b}"));
        Some(match () {
            _ if has(&["fish", "ocean king"]) => "fishing",
            _ if has(&["lott", "keno", "bingo"]) => "lottery",
            _ if has(&["crash", "aviator", "jetx", "mines", "plinko"]) => "crash",
            _ if has(&["poker", "andar", "rummy"]) || near("teen", "patti") => "poker",
            _ if has(&["table", "card", "baccarat", "roulette", "blackjack", "dice"]) || near("dragon", "tiger") || near("sic", "bo") => "table",
            _ if has(&["sport", "football", "cricket"]) => "sports",
            _ if has(&["live"]) => "live",
            _ if has(&["arcade"]) => "arcade",
            _ if has(&["slot"]) => "slots",
            _ => return None,
        })
    };
    let (by_name, by_category) = (hit(text(g, "name")), hit(text(g, "category")));
    let key = if by_category == Some("live") { by_category } else { by_name.filter(|n| *n != "slots" && *n != "live").or(by_category) };
    format!("/images/games/fallback/{}.svg", key.unwrap_or("other"))
}

struct Pictures {
    pick: HashMap<i64, String>,
    usual: Option<String>,
}
type Kept<T> = Mutex<Option<(Instant, Arc<T>)>>;

/// অপরিবর্তিত তথ্য এক মিনিট ধরে রাখা হয়, আগের মতোই
struct Shared {
    facets: Value,
    brands: HashMap<String, Vec<Value>>,
    banners: Vec<Value>,
    hot: Vec<Value>,
    rows: Vec<(String, Vec<Value>)>,
    popular: Vec<Value>,
}

pub struct Lobby {
    /// ফাইল → গেমের আসল নাম, প্রোভাইডার ধরে
    manifest: Map<String, Value>,
    /// চীনা নাম → ইংরেজি
    names: HashMap<String, String>,
    popular: Vec<String>,
    per_group: usize,
    hot_size: usize,
    popular_size: usize,
    shared: Kept<Shared>,
    pictures: Mutex<HashMap<String, (Instant, u64, Arc<Pictures>)>>,
    healed: std::sync::Mutex<Instant>,
}

#[derive(Default)]
struct Filters {
    category: String,
    provider: String,
    letter: String,
    page: usize,
    tab: String,
    brand: String,
    q: String,
}
fn page_of(q: &Query) -> Option<usize> {
    match q.get("page") {
        None => Some(1),
        Some(p) => (p.len() <= 6 && p.bytes().all(|b| b.is_ascii_digit())).then(|| p.parse::<usize>().ok()).flatten().map(|p| p.max(1)),
    }
}
impl Filters {
    fn read(q: &Query) -> Option<Filters> {
        let get = |k: &str| q.get(k).cloned().unwrap_or_default();
        let tab = Some(get("tab").to_lowercase()).filter(|t| TABS.contains(&t.as_str())).unwrap_or_default();
        let provider = get("provider");
        let brand = if !tab.is_empty() || provider == "scorpio" { get("brand") } else { String::new() };
        let letter = Some(get("letter").to_uppercase()).filter(|l| l.len() == 1 && l.as_bytes()[0].is_ascii_uppercase()).unwrap_or_default();
        Some(Filters { category: get("category"), provider, letter, page: page_of(q)?.min(10_000), tab, brand, q: get("q") })
    }
    fn active(&self) -> bool {
        [&self.q, &self.category, &self.provider, &self.letter, &self.tab].iter().any(|s| !s.is_empty())
    }
}

impl Lobby {
    pub fn new(root: &Path) -> Lobby {
        let json = |p: PathBuf| std::fs::read(p).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).unwrap_or_default();
        let env = |k: &str| std::env::var(k).unwrap_or_default();
        let size = |k: &str, usual: usize, least: usize| env(k).trim().parse::<usize>().ok().filter(|n| *n > 0).unwrap_or(usual).max(least);
        let own: Vec<String> = env("HOME_POPULAR_GAMES").split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        let usual: Vec<String> = serde_json::from_str(include_str!("../sql/popular_games.json")).unwrap_or_default();
        let names = json(root.join("locales/gameNames.json"));
        Lobby {
            manifest: json(root.join("public/images/games/manifest.json")).as_object().cloned().unwrap_or_default(),
            names: names["names"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v["en"].as_str().filter(|s| !s.is_empty())?.to_string()))).collect(),
            popular: if own.is_empty() { usual } else { own },
            per_group: size("HOME_HOT_PER_GROUP", 2, 1),
            hot_size: size("HOME_HOT_SIZE", 30, 3),
            popular_size: size("HOME_POPULAR_SIZE", 24, 3),
            shared: Mutex::new(None),
            pictures: Mutex::default(),
            healed: std::sync::Mutex::new(Instant::now()),
        }
    }

    /// ফাঁকা প্রোভাইডারের গেম আনার সময় হয়েছে কি না, ৫ মিনিটে একবার (casinoGameSync.js selfHealSoon)
    pub fn due(&self) -> bool {
        if std::env::var("NODE_ENV").is_ok_and(|v| v == "test") && std::env::var("LOBBY_SELF_HEAL").map_or(true, |v| v != "true") {
            return false;
        }
        self.healed.lock().is_ok_and(|mut at| {
            let due = at.elapsed() >= Duration::from_secs(300);
            if due {
                *at = Instant::now();
            }
            due
        })
    }

    async fn pictures(&self, db: &Client, provider: &str) -> Option<Arc<Pictures>> {
        let mut kept = self.pictures.lock().await;
        // তালিকা আনা চলার মাঝে বানানো মিল তালিকা শেষ হলে আর ধরা হয় না
        let now = crate::catalog::CHANGES.load(std::sync::atomic::Ordering::Relaxed);
        if let Some((_, _, p)) = kept.get(provider).filter(|(at, seen, _)| *seen == now && at.elapsed() < Duration::from_secs(600)) {
            return Some(p.clone());
        }
        let games = rows(db, "SELECT id, name, slug, provider, provider_game_id FROM games WHERE provider = $1 ORDER BY id", &[&provider]).await?;
        let list: Vec<Value> = games.iter().map(|g| json!({ "name": text(g, "name"), "slug": text(g, "slug"), "provider": provider, "provider_game_id": text(g, "provider_game_id") })).collect();
        let mut p = Pictures { pick: HashMap::new(), usual: None };
        for (file, original) in self.manifest.get(provider)?.as_object()? {
            let url = format!("/images/games/{provider}/{file}");
            if original == "__default__" {
                p.usual = Some(url);
                continue;
            }
            let hit = game_match::match_game(&json!({ "fileName": original, "games": list }));
            if let Some(id) = hit["index"].as_u64().and_then(|i| games[i as usize]["id"].as_i64()) {
                p.pick.entry(id).or_insert(url);
            }
        }
        let p = Arc::new(p);
        kept.insert(provider.into(), (Instant::now(), now, p.clone()));
        Some(p)
    }

    /// গেমের নাম, চীনা হলে ইংরেজিটা
    pub fn named(&self, name: &str) -> String {
        self.localized(name).unwrap_or_else(|| name.into())
    }
    fn localized(&self, name: &str) -> Option<String> {
        name.chars().any(|c| c.script() == Script::Han).then(|| self.names.get(&js::trim(name).nfkc().collect::<String>()).cloned()).flatten()
    }

    /// বন্ধ চিহ্ন, ছবি ও নাম (homeCasino.js markSuspended)
    async fn dress(&self, db: &Client, list: Vec<Value>) -> Option<Vec<Value>> {
        let down: Vec<String> = db.query("SELECT substring(name from 8) FROM integration_suspend WHERE suspended AND name LIKE 'casino:%'", &[]).await.noted()?.iter().map(|r| r.try_get(0).noted()).collect::<Option<_>>()?;
        let mut out = Vec::with_capacity(list.len());
        for mut g in list {
            let provider = text(&g, "provider").to_string();
            g["suspended"] = down.contains(&provider).into();
            if let Some(u) = g["thumbnail_url"].as_str().filter(|u| !u.is_empty()) {
                let insecure = u.get(..7).is_some_and(|p| p.eq_ignore_ascii_case("http://"));
                if insecure {
                    g["thumbnail_url"] = format!("https://{}", &u[7..]).into();
                } else if u.starts_with("//") && u.len() > 2 && !u.starts_with("///") {
                    g["thumbnail_url"] = format!("https:{u}").into();
                }
            }
            if self.manifest.contains_key(&provider) {
                let p = self.pictures(db, &provider).await?;
                let local = text(&g, "thumbnail_url").starts_with('/');
                if let Some(u) = g["id"].as_i64().and_then(|id| p.pick.get(&id)).or(p.usual.as_ref().filter(|_| !local)) {
                    g["thumbnail_url"] = u.as_str().into();
                }
            }
            g["fallback_art"] = fallback_art(&g).into();
            if let Some(n) = self.localized(text(&g, "name")) {
                g["name"] = n.into();
            }
            out.push(g);
        }
        Some(out)
    }

    async fn shared(&self, db: &Client) -> Option<Arc<Shared>> {
        let mut kept = self.shared.lock().await;
        if let Some((_, s)) = kept.as_ref().filter(|(at, _)| at.elapsed() < FOR) {
            return Some(s.clone());
        }
        let s = Arc::new(self.load(db).await?);
        *kept = Some((Instant::now(), s.clone()));
        Some(s)
    }
    async fn load(&self, db: &Client) -> Option<Shared> {
        // ---- ধরন, প্রোভাইডার, অক্ষর ----
        let counts = rows(db, &format!("SELECT category, provider, UPPER(LEFT(LTRIM(name), 1)) AS letter, COUNT(*)::int AS n FROM games WHERE {BASE} GROUP BY category, provider, UPPER(LEFT(LTRIM(name), 1))"), &[]).await?;
        let (mut cats, mut provs, mut letters): (Vec<(String, i64)>, Vec<(String, i64)>, HashSet<String>) = Default::default();
        let add = |list: &mut Vec<(String, i64)>, name: &str, n: i64| match list.iter_mut().find(|x| x.0 == name) {
            _ if name.is_empty() => {}
            Some(x) => x.1 += n,
            None => list.push((name.into(), n)),
        };
        for r in &counts {
            let n = r["n"].as_i64()?;
            add(&mut cats, text(r, "category"), n);
            add(&mut provs, text(r, "provider"), n);
            letters.insert(text(r, "letter").into());
        }
        cats.sort_by(|a, b| rank(&a.0).cmp(&rank(&b.0)).then_with(|| collate(&a.0, &b.0)));
        provs.sort_by(|a, b| collate(&a.0, &b.0));
        let facets = json!({
            "categories": cats.iter().map(|(name, n)| json!({ "name": name, "count": n, "key": category_key(name) })).collect::<Vec<_>>(),
            "providers": provs.iter().map(|(name, n)| json!({ "name": name, "count": n })).collect::<Vec<_>>(),
            "letters": ('A'..='Z').map(String::from).filter(|l| letters.contains(l)).collect::<Vec<_>>()
        });

        // ---- স্টুডিও, ট্যাব ধরে ----
        let mut brands: HashMap<String, Vec<Value>> = TABS.iter().map(|t| (t.to_string(), Vec::new())).collect();
        for r in rows(db, &format!("SELECT {TAB} AS tab, {BRAND} AS brand, COUNT(*)::int AS n, MAX(raw_meta->>'providerLogo') AS logo FROM games WHERE {BASE} GROUP BY 1, 2"), &[]).await? {
            let (tab, name) = (text(&r, "tab").to_string(), text(&r, "brand").to_string());
            if name.is_empty() {
                continue;
            }
            let mut b = brand(&name, text(&r, "logo"));
            b["count"] = r["n"].clone();
            brands.get_mut(&tab)?.push(b.clone());
            if tab != "sports" && tab != "esports" {
                let hot = brands.get_mut("hot")?;
                match hot.iter_mut().find(|h| h["name"] == b["name"]) {
                    Some(h) => {
                        let sum = h["count"].as_i64()? + b["count"].as_i64()?;
                        *h = b;
                        h["count"] = sum.into();
                    }
                    None => hot.push(b),
                }
            }
        }
        for list in brands.values_mut() {
            list.sort_by(|a, b| b["count"].as_i64().cmp(&a["count"].as_i64()).then_with(|| collate(text(a, "label"), text(b, "label"))));
        }

        // ---- ব্যানার ----
        let safe = |v: &Value| {
            let s = js::trim(v.as_str().unwrap_or(""));
            if (s.starts_with('/') && !s.starts_with("//") && !s.starts_with("/\\")) || s.get(..8).is_some_and(|p| p.eq_ignore_ascii_case("https://")) { s.to_string() } else { String::new() }
        };
        let banners = rows(db, "SELECT id, title, image_url, link_url FROM promotions WHERE active = true ORDER BY position ASC, created_at DESC LIMIT 8", &[])
            .await?
            .iter()
            .map(|b| json!({ "id": b["id"], "title": text(b, "title"), "image": safe(&b["image_url"]), "link": safe(&b["link_url"]) }))
            .filter(|b| b["image"] != "")
            .collect();

        // ---- গরম, প্রোভাইডারের সারি, জনপ্রিয় ----
        let hot = rows(
            db,
            &format!(
                "SELECT * FROM (SELECT {CARD}, {TAB} AS tab, (ROW_NUMBER() OVER (PARTITION BY {TAB}, provider ORDER BY sort_order ASC, COALESCE(pl.plays, 0) DESC, (thumbnail_url IS NULL), name ASC, id ASC))::int AS rn
                   FROM games {PLAYS} WHERE {BASE} AND {NOT_SPORTS}) t WHERE rn <= {} ORDER BY rn",
                self.per_group + 6
            ),
            &[],
        )
        .await?;
        let own = ["db-live", "db-slots", "scorpio"];
        let some = rows(
            db,
            &format!("SELECT * FROM (SELECT {CARD}, ROW_NUMBER() OVER (PARTITION BY provider ORDER BY sort_order ASC, name ASC, id ASC) AS rn FROM games WHERE {BASE} AND provider = ANY($1::text[])) t WHERE rn <= 12 ORDER BY rn"),
            &[&&own[..]],
        )
        .await?;
        let by_provider = own.iter().map(|p| (p.to_string(), some.iter().filter(|g| g["provider"] == *p).cloned().collect::<Vec<_>>())).filter(|r| !r.1.is_empty()).collect();
        let popular = self.popular(db).await?;
        Some(Shared { facets, brands, banners, hot, rows: by_provider, popular })
    }

    /// শেষবার ঠিকমতো খুলেছে এমন জনপ্রিয় গেম (gameLaunchStatus.js popularGames)
    async fn popular(&self, db: &Client) -> Option<Vec<Value>> {
        let plain = |s: &str| s.to_lowercase().chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect::<String>();
        let mut place: HashMap<String, usize> = HashMap::new();
        for (i, n) in self.popular.iter().enumerate() {
            let k = plain(n);
            if !k.is_empty() {
                place.entry(k).or_insert(i);
            }
        }
        let sql = format!(
            "SELECT {}, g.sub_category AS studio, s.ok, g.provider IS NOT NULL AS listed FROM games g LEFT JOIN game_launch_status s ON s.provider = g.provider AND s.provider_game_id = g.provider_game_id
              WHERE g.is_active = true AND g.admin_disabled = false AND g.provider = 'scorpio' AND g.provider_game_id IS NOT NULL",
            CARD.split(", ").map(|c| format!("g.{c}")).collect::<Vec<_>>().join(", ")
        );
        let mut list: Vec<(usize, Value)> = rows(db, &sql, &[]).await?.into_iter().filter_map(|g| Some((*place.get(&plain(text(&g, "name")))?, g))).collect();
        list.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| collate(text(&a.1, "studio"), text(&b.1, "studio"))).then_with(|| a.1["id"].as_i64().cmp(&b.1["id"].as_i64())));
        let (mut seen, mut names) = (HashSet::new(), HashSet::new());
        Some(
            list.into_iter()
                .map(|(_, g)| g)
                .filter(|g| seen.insert(format!("{}|{}", plain(text(g, "name")), text(g, "studio"))))
                .filter(|g| g["ok"] == true)
                .filter(|g| names.insert(name_key(g)))
                .take(self.popular_size)
                .map(|mut g| {
                    let o = g.as_object_mut();
                    if let Some(o) = o {
                        for k in ["studio", "ok", "listed"] {
                            o.shift_remove(k);
                        }
                    }
                    g
                })
                .collect(),
        )
    }

    /// পাশাপাশি একই ধরনের গেম না রেখে (homeCasino.js mixHot)
    fn mix(&self, pool: &[Value], shown: &[Value]) -> Vec<Value> {
        let mut ids: HashSet<i64> = shown.iter().filter_map(|g| g["id"].as_i64()).collect();
        let mut names: HashSet<String> = shown.iter().map(name_key).collect();
        let mut used: HashMap<String, usize> = HashMap::new();
        let mut queues: Vec<(&str, std::collections::VecDeque<Value>)> = TABS.iter().map(|t| (*t, Default::default())).collect();
        for g in pool {
            let group = format!("{}|{}", text(g, "tab"), text(g, "provider"));
            let (Some(id), key) = (g["id"].as_i64(), name_key(g)) else { continue };
            let Some(q) = queues.iter_mut().find(|q| q.0 == text(g, "tab")) else { continue };
            if ids.contains(&id) || names.contains(&key) || used.get(&group).copied().unwrap_or(0) >= self.per_group {
                continue;
            }
            ids.insert(id);
            names.insert(key);
            *used.entry(group).or_default() += 1;
            q.1.push_back(g.clone());
        }
        let mut out: Vec<Value> = Vec::new();
        while out.len() < self.hot_size {
            let last = out.last().map(|g| text(g, "tab").to_string());
            let longest = queues.iter().filter(|q| Some(q.0) != last.as_deref()).map(|q| q.1.len()).max().unwrap_or(0);
            if longest == 0 {
                break;
            }
            let next = queues.iter_mut().find(|q| Some(q.0) != last.as_deref() && q.1.len() == longest).and_then(|q| q.1.pop_front());
            out.extend(next);
        }
        out
    }

    async fn grid(&self, db: &Client, f: &Filters) -> Option<(Vec<Value>, bool)> {
        let side = match f.tab.as_str() {
            "sports" => "provider = 'panda-sports'",
            "esports" => "provider = 'db-esports'",
            _ if ["panda-sports", "db-esports"].contains(&f.provider.as_str()) => "true",
            _ => NOT_SPORTS,
        };
        let tab = if ["hot", "sports", "esports"].contains(&f.tab.as_str()) { "" } else { f.tab.as_str() };
        let hot = f.tab == "hot" || f.provider == "scorpio";
        let like = if f.q.is_empty() { String::new() } else { format!("%{}%", f.q.replace('_', "\\_")) };
        let (limit, offset) = (GRID as i64 + 1, ((f.page - 1) * GRID) as i64);
        let sql = format!(
            "SELECT {CARD} FROM games {} WHERE {BASE} AND {side} AND ($1 = '' OR {TAB} = $1) AND ($2 = '' OR {BRAND} = $2) AND ($3 = '' OR category = $3) AND ($4 = '' OR provider = $4)
               AND ($5 = '' OR UPPER(LEFT(LTRIM(name), 1)) = $5) AND ($6 = '' OR name ILIKE $6 ESCAPE '\\' OR name = ANY($7))
              ORDER BY {}name ASC, id ASC LIMIT $8 OFFSET $9",
            if hot { PLAYS } else { "" },
            if hot { "COALESCE(pl.plays, 0) DESC, sort_order ASC, " } else { "" }
        );
        let mut list = rows(db, &sql, &[&tab, &f.brand, &f.category, &f.provider, &f.letter, &like, &self.found(&f.q), &limit, &offset]).await?;
        let more = list.len() > GRID;
        list.truncate(GRID);
        Some((list, more))
    }
    /// ইংরেজি নামে খুঁজলেও চীনা নামের গেম মেলে
    fn found(&self, q: &str) -> Vec<String> {
        let q = q.to_lowercase();
        if q.len() < 2 { Vec::new() } else { self.names.iter().filter(|(_, en)| en.to_lowercase().contains(&q)).map(|(zh, _)| zh.clone()).collect() }
    }

    pub async fn home(&self, db: &Client, q: &Query, english: bool) -> Option<Value> {
        let f = Filters::read(q)?;
        let s = self.shared(db).await?;
        let filtered = f.active();
        let mut lists = Vec::new();
        let (grid, more);
        if filtered {
            let (list, m) = self.grid(db, &f).await?;
            (grid, more) = (self.dress(db, list).await?, m);
        } else {
            let mut seen: Vec<Value> = Vec::new();
            let popular = (!s.popular.is_empty()).then(|| (("scorpio".to_string(), true), s.popular.clone()));
            for ((provider, is_popular), games) in popular.into_iter().chain(s.rows.iter().map(|(p, g)| ((p.clone(), false), g.clone()))) {
                let games: Vec<Value> = games.into_iter().filter(|g| !seen.iter().any(|x| x["id"] == g["id"] || name_key(x) == name_key(g))).collect();
                seen.extend(games.iter().cloned());
                if games.is_empty() {
                    continue;
                }
                let label = match (provider.as_str(), is_popular, english) {
                    (_, true, true) => "Popular games",
                    (_, true, false) => "জনপ্রিয় গেম",
                    ("db-live", _, true) => "Live Casino",
                    ("db-live", ..) => "লাইভ ক্যাসিনো",
                    ("db-slots", _, true) => "Slots",
                    ("db-slots", ..) => "স্লট",
                    (_, _, true) => "All games (A-Z)",
                    _ => "সব গেম (A-Z)",
                };
                lists.push(json!({ "provider": provider, "label": label, "games": self.dress(db, games).await? }));
            }
            (grid, more) = (self.dress(db, self.mix(&s.hot, &seen)).await?, false);
        }
        let (mut brands, mut types) = (Vec::new(), Vec::new());
        if f.provider == "scorpio" && f.tab.is_empty() {
            let r = rows(db, &format!("SELECT sub_category AS studio, category FROM games WHERE {BASE} AND provider = 'scorpio' GROUP BY sub_category, category"), &[]).await?;
            let unique = |k: &str| r.iter().map(|x| text(x, k).to_string()).filter(|x| !x.is_empty()).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>();
            let mut studios = unique("studio");
            studios.sort_by(|a, b| collate(a, b));
            brands = studios.iter().map(|s| brand(s, "")).collect();
            types = unique("category");
        } else if !f.tab.is_empty() && f.tab != "sports" && f.tab != "esports" {
            brands = s.brands.get(&f.tab)?.clone();
        }
        let first_of = |key: &str| s.facets["categories"].as_array().into_iter().flatten().find(|c| c["key"] == key).map(|c| c["name"].clone());
        Some(json!({
            "filters": { "q": f.q, "category": f.category, "provider": f.provider, "letter": f.letter, "page": f.page, "tab": f.tab, "brand": f.brand },
            "filtered": filtered, "banners": s.banners, "tabs": TABS, "brands": brands, "types": types, "categories": s.facets["categories"], "providers": s.facets["providers"], "letters": s.facets["letters"],
            "providerRows": lists, "grid": { "games": grid, "hasMore": more, "page": if filtered { f.page } else { 1 } },
            "liveCategory": first_of("live"), "slotsCategory": first_of("slots"), "esportsCategory": first_of("esports"), "matchCaps": { "sidebar": 8, "mobile": 5 }
        }))
    }

    /// routes/games.js fetchLobbyPage
    pub async fn list(&self, db: &Client, q: &Query) -> Option<Value> {
        let get = |k: &str| q.get(k).map(String::as_str).filter(|v| *v != "all").unwrap_or("");
        let page = page_of(q)?;
        let word = q.get("q").cloned().unwrap_or_default();
        let like = if word.is_empty() { String::new() } else { format!("%{word}%") };
        let (limit, offset) = (PAGE as i64 + 1, i64::try_from((page - 1) * PAGE).ok()?);
        let mut list = rows(
            db,
            "SELECT id, slug, name, category, sub_category, provider, provider_game_id, thumbnail_url, rtp, has_demo FROM games
              WHERE is_active = true AND admin_disabled = false AND ($1 = '' OR category = $1) AND ($2 = '' OR provider = $2) AND ($3 = '' OR name ILIKE $3 OR name = ANY($4))
              ORDER BY sort_order ASC, name ASC LIMIT $5 OFFSET $6",
            &[&get("category"), &get("provider"), &like, &self.found(&word), &limit, &offset],
        )
        .await?;
        let more = list.len() > PAGE;
        list.truncate(PAGE);
        Some(json!({ "page": page, "hasMore": more, "games": self.dress(db, list).await? }))
    }
    pub async fn games(&self, db: &Client, q: &Query) -> Option<Value> {
        let mut out = self.list(db, q).await?;
        let distinct = |c: &'static str| async move {
            let r = db.query(&format!("SELECT DISTINCT {c} FROM games WHERE is_active = true AND admin_disabled = false AND {c} IS NOT NULL ORDER BY {c}"), &[]).await.noted()?;
            r.iter().map(|r| r.try_get::<_, String>(0).noted()).collect::<Option<Vec<_>>>()
        };
        let pick = |k: &str, usual: &str| q.get(k).filter(|v| !v.is_empty()).cloned().unwrap_or_else(|| usual.into());
        out["categories"] = distinct("category").await?.into();
        out["providers"] = distinct("provider").await?.into();
        out["selected"] = json!({ "category": pick("category", "all"), "provider": pick("provider", "all"), "q": pick("q", "") });
        Some(out)
    }
}

/// হোমের পপ-আপ (promoPopup.js getPublicConfig)। সেভ করা মান সীমার বাইরে হলে সীমায়, অচেনা হলে সাধারণ মান
pub async fn popup(db: &Client, english: bool, say: &Texts) -> Option<Value> {
    let saved = first(db, "SELECT settings FROM promo_popup_settings WHERE id = 1", &[]).await?["settings"].clone();
    let saved = saved.as_object().cloned().unwrap_or_default();
    let mut s = Map::new();
    let mut put = |k: &str, v: Value| s.insert(k.into(), v);
    let given = |k: &str| saved.get(k).unwrap_or(&Value::Null);
    let flag = |k: &str, usual: bool| match given(k) {
        Value::Bool(b) => *b,
        Value::String(v) if ["true", "on", "1"].contains(&v.as_str()) => true,
        Value::String(v) if ["false", "off", "0"].contains(&v.as_str()) => false,
        Value::Number(n) if n.as_f64() == Some(1.0) => true,
        Value::Number(n) if n.as_f64() == Some(0.0) => false,
        _ => usual,
    };
    // না থাকলে সাধারণ মান; null হলে JS-এর মতো ০
    let within = |k: &str, low: f64, high: f64, usual: f64| saved.get(k).and_then(|v| crate::matches::to_number(Some(v))).filter(|n| n.is_finite()).map_or(usual, |n| n.clamp(low, high));
    let one = |k: &str, list: &[&str]| given(k).as_str().filter(|v| list.contains(v)).unwrap_or(list[0]).to_string();
    let colour = |k: &str| given(k).as_str().map(js::trim).filter(|s| s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())).map_or_else(|| "#ffffff".into(), str::to_lowercase);
    let round = |n: f64| js::num((n + 0.5).floor());
    put("enabled", flag("enabled", true).into());
    put("delaySeconds", js::num(within("delaySeconds", 0.0, 60.0, 1.2)));
    put("slideSeconds", js::num(within("slideSeconds", 1.0, 120.0, 6.0)));
    put("autoAdvance", flag("autoAdvance", true).into());
    put("autoClose", flag("autoClose", false).into());
    put("showIntervalHours", round(within("showIntervalHours", 0.0, 720.0, 24.0)));
    put("resetVersion", round(within("resetVersion", 0.0, 1e9, 0.0)));
    put("shape", one("shape", &["auto", "portrait", "tall", "square", "landscape", "wide"]).into());
    put("maxWidthPx", round(within("maxWidthPx", 200.0, 900.0, 480.0)));
    put("radiusPx", round(within("radiusPx", 0.0, 48.0, 18.0)));
    put("borderWidthPx", round(within("borderWidthPx", 0.0, 16.0, 0.0)));
    put("borderColor", colour("borderColor").into());
    put("frameBg", colour("frameBg").into());
    put("overlayOpacity", round(within("overlayOpacity", 0.0, 95.0, 55.0)));
    put("blurPx", round(within("blurPx", 0.0, 20.0, 8.0)));
    put("imageFit", one("imageFit", &["cover", "contain"]).into());
    put("position", one("position", &["center", "top", "bottom"]).into());
    put("animation", one("animation", &["fade", "zoom", "slide", "none"]).into());
    for k in ["showCaption", "showDots", "showNav"] {
        put(k, flag(k, true).into());
    }
    let ratio = match s["shape"].as_str()? {
        "portrait" => 0.75,
        "tall" => 9.0 / 16.0,
        "square" => 1.0,
        "landscape" => 4.0 / 3.0,
        "wide" => 16.0 / 9.0,
        _ => 0.0,
    };
    let clean = |u: &str| js::len16(u) <= 1000 && !u.chars().any(|c| js::is_ws(c) || "\"'<>\\".contains(c));
    let local = |u: &str| u.starts_with('/') && !u.starts_with("//") && clean(u);
    let far = |u: &str| clean(u) && u.get(..8).is_some_and(|p| p.eq_ignore_ascii_case("https://")) && u.parse::<hyper::Uri>().is_ok_and(|u| u.host().is_some_and(|h| !h.is_empty()));
    let mut slides = Vec::new();
    for r in rows(
        db,
        "SELECT id, image_url, title_bn, title_en, text_bn, text_en, link_url, duration_seconds FROM promo_popup_slides
          WHERE active = true AND (starts_at IS NULL OR starts_at <= NOW()) AND (expires_at IS NULL OR expires_at > NOW()) ORDER BY sort_order ASC, id ASC LIMIT 20",
        &[],
    )
    .await?
    {
        let image = js::trim(text(&r, "image_url"));
        if !local(image) {
            continue;
        }
        let stock = stock_no(text(&r, "image_url"));
        let words = |k: &str| {
            let (bn, en) = (text(&r, &format!("{k}_bn")).to_string(), text(&r, &format!("{k}_en")).to_string());
            if english && !en.is_empty() { en } else if !bn.is_empty() { bn } else { en }
        };
        let link = js::trim(text(&r, "link_url"));
        let mut o = json!({ "id": r["id"] });
        if let Some(n) = stock {
            o["stock"] = n.into();
            o["image"] = format!("/images/popups/offer-{n}-{}.webp", if english { "en" } else { "bn" }).into();
            o["title"] = say.get(&format!("pp_pop_{n}")).into();
            o["text"] = "".into();
        } else {
            o["image"] = r["image_url"].clone();
            o["title"] = words("title").into();
            o["text"] = words("text").into();
        }
        o["link"] = if local(link) || far(link) { text(&r, "link_url") } else { "" }.into();
        o["duration"] = Some(r["duration_seconds"].clone()).filter(|d| !d.is_null()).unwrap_or_else(|| 0.into());
        slides.push(o);
    }
    Some(json!({ "settings": s, "ratio": js::num(ratio), "slides": slides }))
}
/// /images/popups/popup_01_x.png বা offer-1-bn.webp → 1
fn stock_no(url: &str) -> Option<u32> {
    let file = url.strip_prefix("/images/popups/")?;
    let digit = |c: Option<char>| c.and_then(|c| c.to_digit(10)).filter(|n| (1..=4).contains(n));
    if let Some(rest) = file.strip_prefix("popup_0") {
        let n = digit(rest.chars().next())?;
        let name = rest[1..].strip_prefix('_')?.strip_suffix(".png").or_else(|| rest[1..].strip_prefix('_')?.strip_suffix(".webp"))?;
        return (!name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')).then_some(n);
    }
    let rest = file.strip_prefix("offer-")?;
    let n = digit(rest.chars().next())?;
    matches!(&rest[1..], "-bn.webp" | "-en.webp").then_some(n)
}
pub fn app_bonus() -> Value {
    rules().pointer("/appBonus").cloned().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_rules() {
        assert_eq!((collate("a b", "a-b"), collate("Jili", "jili"), collate("PG", "pa"), collate("ক", "a"), collate("Señor", "senora")), (Ordering::Less, Ordering::Greater, Ordering::Greater, Ordering::Greater, Ordering::Less));
        assert_eq!((stock_no("/images/popups/popup_02_a.png"), stock_no("/images/popups/offer-4-en.webp"), stock_no("/images/popups/offer-5-en.webp"), stock_no("/x.png")), (Some(2), Some(4), None, None));
        assert_eq!(fallback_art(&json!({ "name": "Teen Patti Live", "category": "table" })), "/images/games/fallback/poker.svg");
        assert_eq!((slug("PG Soft!"), category_key("E-Sports")), ("pg-soft".to_string(), Some("esports")));
    }
}
