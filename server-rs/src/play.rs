//! গেম খোলা (routes/games.js /games/launch, services/casinoProviders)। None = Node; গেমের সেশন লেখার পর সবসময় নিজের উত্তর।
use base64::prelude::{Engine, BASE64_STANDARD};
use hyper::header::{self, HeaderValue};
use hyper::http::request::Parts;
use hyper::{Response, StatusCode};
use livo_core::js;
use serde_json::{json, Value};
use std::net::IpAddr;
use std::sync::Arc;

use crate::accounts::random_hex;
use crate::assets::accepted;
use crate::db::{Db, Noted};
use crate::dbg::{self, cut, Done, Oops, Refusal};
use crate::dock::Seat;
use crate::limits::{Who, USER};
use crate::news;
use crate::pages::{policies, Shell};
use crate::pg::first;
use crate::purse::{House, Open, Purse};
use crate::reads::{broken, standing, Reads, Reply};
use crate::session::is_english;
use crate::settings::Settings;
use crate::vendor::{self, How};
use crate::web::{Call, Url};
use crate::Body;

const LOBBY: &str = "/games";
const MINUTES: &str = "120";

pub struct Game {
    provider: String,
    id: String,
}
pub fn find(path: &str) -> Option<Game> {
    let (provider, id) = path.strip_prefix("/games/launch/")?.split_once('/')?;
    let plain = |s: &str, more: &[u8]| (1..=200).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || more.contains(&b));
    // Scorpio-র গেম: "প্রোভাইডার:কোড"; ব্রাউজার ':' কে %3A লিখতে পারে
    let id = id.replace("%3A", ":").replace("%3a", ":");
    (plain(provider, b"-_") && plain(&id, b"-_.:")).then(|| Game { provider: provider.into(), id })
}

/// SCORPIO_* (services/scorpio/config.js)
pub struct Scorpio {
    pub api: String,
    token: String,
    pub currency: String,
    lang: String,
    rtp: f64,
    prefix: String,
    /// খালি = সব
    pub providers: Vec<i64>,
    pub iframe: bool,
    pub lobby_on: bool,
    back: String,
    wait_ms: u64,
}
impl Scorpio {
    pub fn read(s: &Settings, site: &str) -> Scorpio {
        let e = |k: &str, usual: &str| s.or(&format!("SCORPIO_{k}"), usual);
        let api = e("API_URL", "").trim_end_matches('/').to_string();
        let api = if api.to_lowercase().ends_with("/v1") { api[..api.len() - 3].to_string() } else { api };
        Scorpio {
            api,
            token: e("API_TOKEN", ""),
            currency: e("CURRENCY", "BDT").to_uppercase(),
            lang: e("LANG", "en"),
            rtp: Some(js::number(&e("RTP", "0"))).filter(|n| n.is_finite() && *n >= 0.0).unwrap_or(0.0),
            prefix: e("PLAYER_PREFIX", "b420u"),
            providers: e("PROVIDER_IDS", "").split(|c: char| c == ',' || c.is_whitespace()).filter_map(|p| p.parse().ok()).filter(|n| *n > 0).collect(),
            iframe: e("LAUNCH_MODE", "redirect") == "iframe",
            lobby_on: e("LOBBY_ENABLED", "true") != "false",
            back: Some(e("RETURN_URL", "")).filter(|v| !v.is_empty()).unwrap_or_else(|| format!("{}/games", if site.is_empty() { "https://bet420.net" } else { site.trim_end_matches('/') })),
            wait_ms: Some(js::number(&e("TIMEOUT_MS", "15000"))).filter(|n| n.is_finite() && *n > 0.0).unwrap_or(15_000.0) as u64,
        }
    }
    pub fn ready(&self) -> bool {
        self.problems().is_empty()
    }
    pub fn problems(&self) -> Vec<String> {
        let checks = [
            (crate::casino::is_url(&self.api), "SCORPIO_API_URL missing or not a URL"),
            (!self.token.is_empty(), "SCORPIO_API_TOKEN missing"),
            ((3..=5).contains(&self.currency.len()) && self.currency.bytes().all(|b| b.is_ascii_uppercase()), "SCORPIO_CURRENCY must be a currency code like BDT"),
            ((1..=12).contains(&self.prefix.len()) && self.prefix.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'), "SCORPIO_PLAYER_PREFIX must be 1–12 letters/digits"),
        ];
        checks.into_iter().filter(|c| !c.0).map(|c| c.1.into()).collect()
    }
    pub async fn call(&self, db: &Arc<Db>, method: &'static str, path: &str, body: Option<Value>) -> Done<Value> {
        let c = Call {
            method,
            url: format!("{}{path}", self.api),
            headers: vec![("authorization", format!("Bearer {}", self.token)), ("accept", "application/json".into()), ("content-type", "application/json".into())],
            body: body.map(|b| b.to_string()),
        };
        let bad = |code: &str, said: Option<String>, full: String| Oops::Api(Refusal { code: code.into(), op: "scorpio", uncertain: false, said, full, response: Value::Null, moved: Value::Null });
        let (status, raw) = vendor::call(db, How { name: "casino:scorpio", breaker: true, wait_ms: self.wait_ms }, c).await.map_err(|f| bad(f.code, None, f.text))?;
        let v: Value = serde_json::from_slice(&raw).unwrap_or_default();
        if !(200..300).contains(&status) || v["success"] != true {
            let said = v["message"].as_str().filter(|m| !m.is_empty()).map_or_else(|| format!("HTTP {status}"), String::from);
            return Err(bad("SCORPIO_API", Some(said.clone()), format!("Scorpio {method} {path} failed: {said}")));
        }
        Ok(v["data"].clone())
    }
    pub async fn launch(&self, db: &Arc<Db>, user: i32, game: &str, lang: &str) -> Done<String> {
        let plain = |full: String| Oops::Api(Refusal { code: String::new(), op: "scorpio", uncertain: false, said: None, full, response: Value::Null, moved: Value::Null });
        let (house, code) = game.split_once(':').filter(|(h, c)| !h.is_empty() && h.bytes().all(|b| b.is_ascii_digit()) && !c.is_empty()).ok_or_else(|| plain(format!("scorpio: bad game id {game}")))?;
        let player = format!("{}{user}", self.prefix);
        // আগে থেকে থাকলেও ভুল দেয়; সত্যিই না থাকলে খোলার সময় জানা যায়
        if let Err(e) = self.call(db, "POST", "/v1/player/create", Some(json!({ "playerExternalId": player }))).await {
            eprintln!("{}", json!({ "svc": "scorpio", "warn": "player_create_failed", "error": e.line() }));
        }
        let lang = if lang == "bn" { "en" } else if lang.is_empty() { &self.lang } else { lang };
        let data = self
            .call(db, "POST", "/v1/game/launch", Some(json!({ "playerExternalId": player, "providerId": js::num(js::number(house)), "gameCode": code, "language": lang, "currency": self.currency, "returnUrl": self.back, "rtp": js::num(self.rtp) })))
            .await?;
        data["gameUrl"].as_str().filter(|u| !u.is_empty()).map(String::from).ok_or_else(|| Oops::Api(Refusal { code: "SCORPIO_API".into(), op: "scorpio", uncertain: false, said: None, full: "Scorpio game launch: no gameUrl in answer".into(), response: Value::Null, moved: Value::Null }))
    }
}

pub enum Vendor {
    Scorpio(Scorpio),
    House(House),
}
impl Vendor {
    /// None = Node-এর হাতে (নকল আর পুরনো প্রোভাইডার)
    pub async fn read(db: &tokio_postgres::Client, id: &str, site: &str) -> Option<Vendor> {
        let front = match id {
            "scorpio" => "SCORPIO_",
            "db-live" => "DB_LIVE_",
            _ => dbg::def(id)?.env,
        };
        let s = Settings::load(db, front).await?;
        Some(if id == "scorpio" { Vendor::Scorpio(Scorpio::read(&s, site)) } else { Vendor::House(House::read(&s, id, site)?) })
    }
    /// চাবি বসানো, লবিতে চালু আর CASINO_PROVIDERS-এ থাকলে
    pub fn enabled(&self, id: &str) -> bool {
        let allow = dbg::csv(&std::env::var("CASINO_PROVIDERS").unwrap_or_default());
        (allow.is_empty() || allow.iter().any(|a| a == id))
            && match self {
                Vendor::Scorpio(c) => c.ready() && c.lobby_on,
                Vendor::House(h) => {
                    h.ready()
                        && match h {
                            House::Live(c) => c.lobby_on,
                            House::Dbg(c) => c.lobby_on,
                        }
                }
            }
    }
    fn iframe(&self) -> bool {
        match self {
            Vendor::Scorpio(c) => c.iframe,
            Vendor::House(House::Dbg(c)) => c.iframe,
            Vendor::House(House::Live(_)) => false,
        }
    }
}

/// নিজের সাইটের যে পাতা থেকে এসেছে। বাইরের None = ঠিকানাটা JS কীভাবে পড়ত নিশ্চিত নয়
fn from(referer: &str, host: &str) -> Option<Option<String>> {
    if referer.is_empty() {
        return Some(None);
    }
    let Some((scheme, rest)) = referer.split_once("://") else { return Some(None) };
    let plain = referer.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.~:/?&=%+,@!".contains(&b)) && !rest.contains("..") && !rest.contains("/./");
    plain.then_some(())?;
    let cut = rest.find(['/', '?']).unwrap_or(rest.len());
    let (place, path) = rest.split_at(cut);
    let path = if path.starts_with('/') { path.to_string() } else { format!("/{path}") };
    let good = matches!(scheme, "http" | "https") && place == host && !path.starts_with("//") && !path.starts_with("/games/launch/") && path.len() <= 400;
    Some(good.then_some(path))
}
/// new URL(url).href
fn href(url: &str) -> Option<String> {
    let u = Url::read(url)?;
    let start = url.split("://").next()?.len() + 3;
    let rest = &url[start..];
    let cut = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let mut out = format!("{}://{}", if u.tls { "https" } else { "http" }, rest[..cut].to_lowercase());
    if !rest[cut..].starts_with('/') {
        out.push('/');
    }
    out += &rest[cut..];
    out.bytes().all(|b| (0x21..0x7f).contains(&b)).then_some(out)
}

impl Reads {
    /// body থাকলে POST
    pub async fn play(&self, game: Game, req: &Parts, body: Option<&[u8]>, ip: IpAddr) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        (!["x-request-id", "x-api-key", "expect", "range"].iter().any(|n| h.contains_key(*n))).then_some(())?;
        let (path, host) = (req.uri.path(), text("host")?);
        let demo = match req.uri.query() {
            None | Some("") => false,
            Some("mode=demo") => true,
            _ => return None,
        };
        let origin = if body.is_some() { self.same_origin(h)? } else { (!h.contains_key(header::ORIGIN)).then_some(None)? };
        let encoding = accepted(h)?;
        let db = self.db.get().await?;
        let session = self.sessions.load(h, &db).await??;
        let user = session.user.clone()?;
        let tied = standing(&user, &db).await?.agent;
        let switches = self.switches(&db).await?;
        (!switches.maintenance).then_some(())?;
        let switches = if tied { switches.for_agent() } else { switches };
        (switches.features.get("games") == Some(&true)).then_some(())?;
        if let Some(b) = body {
            (text("content-type")?.split(';').next()?.trim() == "application/x-www-form-urlencoded" || b.is_empty()).then_some(())?;
            let given = std::str::from_utf8(b).ok()?.split('&').find_map(|p| p.strip_prefix("_csrf=")).unwrap_or("");
            self.sessions.csrf_ok(&session, if given.is_empty() { text("x-csrf-token")? } else { given }).then_some(())?;
        }
        let accept = text("accept")?;
        let cache = body.is_none().then_some("no-store, private");
        let english = is_english(Some(&session), h);
        let say = self.texts.get(english)?;
        let back = from(text("referer")?, host)?.filter(|_| !demo);
        let quota = (&USER, self.general.hit(Who::User(user.id), &USER)?);
        let site = self.public_url.clone().unwrap_or_else(|| if self.production { String::new() } else { "http://localhost:3000".into() });

        // সেশনে যা লেখা হবে
        let mut patch = json!({});
        if let Some(b) = &back {
            patch["lobbyReturn"] = b.as_str().into();
        }
        let home = back.clone().or_else(|| session.lobby.clone()).unwrap_or_else(|| LOBBY.into());
        let leave = async |mut patch: Value, why: &str, db: &tokio_postgres::Client| -> Option<Response<Body>> {
            patch["flash"] = json!({ "error": [say.get(why)] });
            self.sessions.note(&session, &patch, db).await?;
            self.reply(h, Reply { origin, cache, ..Reply::found(LOBBY.into(), accept) }, None, Some(&session), quota)
        };
        let seen = "UPDATE device_sessions SET last_activity = NOW() WHERE sid = $1 AND revoked_at IS NULL AND last_activity < NOW() - INTERVAL '5 minutes'";
        db.execute(seen, &[&session.sid()]).await.noted();
        if demo {
            return leave(patch, "demo_not_available", &db).await;
        }
        let g = first(
            &**db,
            "SELECT id, name, slug, category, sub_category, provider, provider_game_id, thumbnail_url, rtp, has_demo, is_mobile FROM games WHERE provider = $1 AND provider_game_id = $2 AND is_active = true AND admin_disabled = false",
            &[&game.provider, &game.id],
        )
        .await?;
        if g.is_null() {
            return leave(patch, "games_not_available", &db).await;
        }
        let vendor = Vendor::read(&db, &game.provider, &site).await?;
        if !vendor.enabled(&game.provider) {
            return leave(patch, "games_not_available", &db).await;
        }
        let down = db.query_opt("SELECT 1 FROM integration_suspend WHERE name = $1 AND suspended", &[&format!("casino:{}", game.provider)]).await.noted()?.is_some();
        if down {
            return leave(patch, "auto_suspend_casino_msg", &db).await;
        }
        let from_ip = ip.to_string();
        if db.query_opt("SELECT 1 FROM ip_rules WHERE ip = $1 AND type = 'block'", &[&from_ip]).await.noted()?.is_some() {
            return leave(patch, "error_action_not_completed", &db).await;
        }

        let agent = text("user-agent")?.to_string();
        let mut raw = [0u8; 16];
        getrandom::fill(&mut raw).ok()?;
        let nonce = BASE64_STANDARD.encode(raw);
        let proto = text("x-forwarded-proto")?.split(',').next().map(str::trim).filter(|p| !p.is_empty()).unwrap_or("http");
        let page = async |view: &'static str, own: Value, patch: Value, refresh: Option<String>, db: &tokio_postgres::Client| -> Option<Response<Body>> {
            let in_app = agent.split(" Bet420App/").skip(1).any(|r| r.starts_with(|c: char| c.is_ascii_digit()));
            let mut data = self.shell(db, &Shell { path, proto, host, nonce: &nonce, token: session.csrf()?, user: Some(&user), in_app, tied, switches: &switches }).await?;
            data.extend(own.as_object()?.clone());
            let html = self.renderer.page(view, &Value::Object(data), english, say.stamp()).await?;
            // গেমের জানালা প্রোভাইডারের ঠিকানায় (app.js frameSrc)
            let csp = policies(&nonce, &self.images.get(db).await?, host, self.production).map(|p| p.replace("frame-src 'self' 'self'", "frame-src 'self' https:"));
            if patch.as_object().is_some_and(|p| !p.is_empty()) {
                self.sessions.note(&session, &patch, db).await?;
            } else {
                self.sessions.touch(&session, db).await?;
            }
            let mut r = self.reply(h, Reply { origin, content_type: "text/html; charset=utf-8", cache, conditional: body.is_none(), csp: Some(csp), ..Reply::json(html.into()) }, encoding, Some(&session), quota)?;
            if let Some(to) = refresh {
                r.headers_mut().insert(header::REFRESH, HeaderValue::from_str(&format!("0;url={to}")).ok()?);
            }
            Some(r)
        };
        let name = self.lobby.named(g["name"].as_str().unwrap_or(""));
        let moves = matches!(&vendor, Vendor::House(h) if h.moves_on_launch());
        if body.is_none() && moves {
            // টাকা নড়ে: ঠিকানা খুললেই নয়, বোতাম বা নিজের সাইটের লিংকে
            let encode = crate::desk::encode;
            let own = json!({ "action": format!("/games/launch/{}/{}", encode(&game.provider), encode(&game.id)), "gameName": name, "auto": text("sec-fetch-site")? == "same-origin", "backHref": home });
            return page("games/launch-confirm", own, patch, None, &db).await;
        }

        let token = random_hex(32)?;
        db.execute("INSERT INTO game_sessions (session_token, user_id, provider, game_id, mode, ip, expires_at) VALUES ($1, $2, $3, $4, 'real', $5, NOW() + ($6 || ' minutes')::interval)", &[&token, &user.id, &game.provider, &game.id, &from_ip, &MINUTES]).await.noted()?;
        drop(db);

        // ---- এখান থেকে প্রোভাইডারকে বলা হয়: ব্রাউজার চলে গেলেও কাজটা শেষ হয়, আর উত্তর সবসময় এখান থেকেই ----
        let iframe = vendor.iframe();
        // ট্রান্সফার ওয়ালেটের লাইভ গেম: পরের পাতায় টাকা ফেরানো শুরু হয় (middleware/liveCasinoAutoSweep.js)
        let marks = matches!(&vendor, Vendor::House(h @ House::Live(_)) if h.moves());
        let mobile = ["Mobi", "Android", "iPhone", "iPad"].iter().any(|w| agent.to_lowercase().contains(&w.to_lowercase()));
        let work = {
            let (jobs, pool, id, provider, agent, from_ip, lang) = (self.jobs.clone(), self.db.clone(), game.id.clone(), game.provider.clone(), cut(&agent, 300), from_ip.clone(), session.lang().unwrap_or("en").to_string());
            let user = user.id;
            async move {
                let r = match vendor {
                    Vendor::Scorpio(c) => c.launch(&jobs, user, &id, &lang).await,
                    Vendor::House(house) => {
                        let live = matches!(house, House::Live(_));
                        let mut seat = Seat { device: Seat::device(mobile), ip: from_ip.clone(), ..Seat::default() };
                        if live {
                            if let Some(t) = id.strip_prefix("type-") {
                                seat.kind = js::num(js::number(t));
                            } else if let Some(t) = id.strip_prefix("table-") {
                                seat.table = t.into();
                            }
                        }
                        let open = Open { game: &id, mobile, ip: &from_ip, lang: &lang, agent: &agent, amount: &Value::Null, key: None, seat };
                        Purse { db: pool, jobs: jobs.clone(), house: Arc::new(house) }.launch(user, &open).await.map(|r| r.0)
                    }
                };
                let error = r.as_ref().err().map(|e| cut(&e.line(), 300)).filter(|e| !e.is_empty());
                if let Some(db) = jobs.get().await {
                    db.execute(
                        "INSERT INTO game_launch_status (provider, provider_game_id, ok, error, source, checked_at) VALUES ($1, $2, $3, $4, 'launch', NOW())
                         ON CONFLICT (provider, provider_game_id) DO UPDATE SET ok = EXCLUDED.ok, error = EXCLUDED.error, source = EXCLUDED.source, checked_at = NOW()",
                        &[&provider, &id, &r.is_ok(), &error],
                    )
                    .await
                    .noted();
                }
                r
            }
        };
        let done = tokio::spawn(work).await.unwrap_or(Err(Oops::Db));
        let finish = async {
            let db = self.db.get().await?;
            let link = match done {
                Ok(l) => l,
                Err(e) => {
                    eprintln!("game launch error: {}", e.line());
                    let who = user.raw["username"].as_str().map(|u| {
                        let c: Vec<char> = u.chars().collect();
                        if c.len() > 4 { format!("{}***{}", c[..2].iter().collect::<String>(), c[c.len() - 2..].iter().collect::<String>()) } else { u.into() }
                    });
                    news::game("launch_failed", &game.provider, json!({ "game": game.id, "error": e.line(), "user": who }));
                    return leave(patch, "common_server_error_short", &db).await;
                }
            };
            if marks {
                patch["liveLaunchAt"] = js::num(crate::session::now_ms());
            }
            if iframe {
                let mut shown = g.clone();
                shown["name"] = name.as_str().into();
                return page("games/play", json!({ "game": shown, "launchUrl": link, "launchMethod": "GET", "mode": "real", "backHref": home }), patch, None, &db).await;
            }
            if body.is_some() {
                // ফর্ম থেকে সরাসরি বাইরের সাইটে পাঠানো CSP আটকায়, তাই মাঝে একটা পাতা
                let to = href(&link)?;
                return page("games/launch-go", json!({ "url": link, "gameName": g["name"] }), patch, Some(to), &db).await;
            }
            if patch.as_object().is_some_and(|p| !p.is_empty()) {
                self.sessions.note(&session, &patch, &db).await?;
            } else {
                self.sessions.touch(&session, &db).await?;
            }
            let mut r = self.reply(h, Reply { origin, cache, ..Reply::found(link, accept) }, None, Some(&session), quota)?;
            *r.status_mut() = StatusCode::FOUND;
            Some(r)
        };
        Some(finish.await.unwrap_or_else(broken))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        let f = |p: &str| find(p).map(|g| (g.provider, g.id));
        assert_eq!(f("/games/launch/scorpio/12%3Aabc"), Some(("scorpio".into(), "12:abc".into())));
        assert!(f("/games/launch/scorpio").is_none() && f("/games/launch/a/b/c").is_none() && f("/games/launch/a/%20").is_none());
        let r = |s: &str| from(s, "a.test");
        assert_eq!(r("https://a.test/games?tab=slots"), Some(Some("/games?tab=slots".into())));
        assert_eq!((r("https://b.test/x"), r("https://a.test/games/launch/x/y"), r("https://a.test"), r("https://a.test/<b>")), (Some(None), Some(None), Some(Some("/".into())), None));
        assert_eq!((href("https://A.test?x=1").as_deref(), href("https://a.test/P?x=1").as_deref()), (Some("https://a.test/?x=1"), Some("https://a.test/P?x=1")));
    }
}
