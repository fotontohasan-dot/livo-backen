//! শুধু-পড়া রুট, যেগুলো খোলা পাতা নিজে থেকে বারবার ডাকে। উত্তর Node-এর সাথে হুবহু এক (tests/parity/reads.js)।
//!
//! নিয়ম: স্বাভাবিক অবস্থায় Rust উত্তর দেয়; কিছু লেখা, বাতিল করা, রিডাইরেক্ট বা ভুল দেখানো লাগলে, অথবা ডাটাবেসে
//! সমস্যা হলে None, অর্থাৎ Node। টাকার কোনো সিদ্ধান্ত এখানে নেই; ব্যালেন্স শুধু দেখানো হয়।
use base64::prelude::{Engine, BASE64_STANDARD_NO_PAD};
use bytes::Bytes;
use hyper::header::{self, HeaderMap, HeaderValue};
use hyper::{Method, Request, Response, StatusCode};
use livo_core::money;
use serde_json::{json, Map, Value};
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tokio_postgres::Client;

use crate::accounts::Accounts;
use crate::approve::Review;
use crate::assets::{accepted, compress, Encoding};
use crate::db::{Db, Noted};

use crate::bets::Bettor;
use crate::claims::{Claim, Claimer, Done, Input, Said};
use crate::limits::{Counter, Limit, Who, API, BETS, CLAIMS, GUEST, REWARDS, USER};
use crate::lobby::Lobby;
use crate::matches;
use crate::pages::ImageHosts;
use crate::payments::Pay;
use crate::render::Renderer;
use crate::rewards::{self, number};
use crate::session::{is_english, Session, Sessions, User};
use crate::texts::Languages;
use crate::{full, Body};

const SETTINGS_FOR: Duration = Duration::from_secs(5);
/// একসাথে আসা অনেক অনুরোধে একবারই ডাটাবেস পড়া
const LIVE_FOR: Duration = Duration::from_secs(1);
const COMPRESS_MIN: usize = 1024;

#[derive(Clone, Copy, PartialEq)]
enum Route {
    Balance,
    LiveMatches,
    Ticker,
    Badges,
    UnreadCount,
    RecentWins,
    Tournaments,
    Tournament(i32),
    Vip,
    DailyRewards,
    RewardBadges,
    CashbackModal,
    PeriodicModal,
    MissionsModal,
    FreeBetModal,
    ContestModal,
    RewardReset,
    WheelStatus,
    WheelResult,
    DailyTurnover,
    ChatStatus,
    ChatHistory,
    CsrfToken,
    DepositMethods,
    TurnoverStatus,
    MyBets,
    Games,
    Markets(i32),
}
impl Route {
    fn find(path: &str) -> Option<Route> {
        Some(match path {
            "/profile/api/balance" | "/coins/balance" => Route::Balance,
            "/matches/api/live" => Route::LiveMatches,
            "/api/ticker/active" => Route::Ticker,
            "/notifications/badges" => Route::Badges,
            "/notifications/count" => Route::UnreadCount,
            "/games/api/recent-wins" => Route::RecentWins,
            "/tournaments/api/list" => Route::Tournaments,
            "/profile/api/vip-progress" => Route::Vip,
            "/profile/daily-rewards/status" => Route::DailyRewards,
            "/profile/reward-badges" => Route::RewardBadges,
            "/profile/api/modal/cashback" => Route::CashbackModal,
            "/profile/api/modal/periodic" => Route::PeriodicModal,
            "/profile/api/modal/missions" => Route::MissionsModal,
            "/profile/api/modal/freebet" => Route::FreeBetModal,
            "/profile/api/modal/contest" => Route::ContestModal,
            "/profile/api/reward-reset" => Route::RewardReset,
            "/profile/api/wheel-status" => Route::WheelStatus,
            "/profile/wheel/result" => Route::WheelResult,
            "/profile/api/daily-turnover" => Route::DailyTurnover,
            "/chat/status" => Route::ChatStatus,
            "/chat/history" => Route::ChatHistory,
            "/csrf-token" => Route::CsrfToken,
            "/payment/deposit/methods" => Route::DepositMethods,
            "/payment/withdraw/turnover-status" => Route::TurnoverStatus,
            "/matches/api/my-bets" => Route::MyBets,
            "/games/api/list" => Route::Games,
            _ => {
                let (id, route): (_, fn(i32) -> Route) = match path.strip_prefix("/tournaments/api/") {
                    Some(rest) => (rest.strip_suffix("/summary")?, Route::Tournament),
                    None => (path.strip_prefix("/matches/")?.strip_suffix("/markets")?, Route::Markets),
                };
                (!id.contains('/')).then_some(())?;
                let id = crate::accounts::lenient(&id.replace('+', "%2B"));
                // ০ = ভুল সংখ্যা, -১ = সংখ্যা কিন্তু এত বড় id হয় না
                let n = if path.starts_with("/matches/") { parse_int(&id).map_or(0.0, |n| n as f64) } else { livo_core::js::number(&id) };
                route(if n > 0.0 && n.fract() == 0.0 { if n <= f64::from(i32::MAX) { n as i32 } else { -1 } } else { 0 })
            }
        })
    }
    fn needs_login(self) -> bool {
        !matches!(self, Route::LiveMatches | Route::Ticker | Route::RecentWins | Route::CsrfToken | Route::Markets(_) | Route::Games)
    }
    fn feature(self) -> Option<&'static str> {
        match self {
            Route::LiveMatches | Route::MyBets | Route::Markets(_) => Some("sports"),
            Route::ChatStatus | Route::ChatHistory => Some("live_chat"),
            Route::TurnoverStatus => Some("withdrawal"),
            Route::Badges | Route::UnreadCount => Some("notifications"),
            Route::RecentWins | Route::Games => Some("games"),
            Route::Tournaments | Route::Tournament(_) => Some("tournaments"),
            Route::Vip => Some("vip"),
            Route::DailyRewards | Route::DailyTurnover => Some("daily_rewards"),
            Route::WheelStatus => Some("lucky_wheel"),
            Route::CashbackModal => Some("cashback"),
            Route::MissionsModal => Some("missions"),
            Route::FreeBetModal => Some("free_bet"),
            Route::Balance | Route::Ticker | Route::RewardBadges | Route::PeriodicModal | Route::ContestModal | Route::RewardReset | Route::WheelResult | Route::CsrfToken | Route::DepositMethods => None,
        }
    }
    fn cache_control(self) -> &'static str {
        match self {
            Route::Tournaments | Route::Tournament(_) | Route::DepositMethods | Route::TurnoverStatus => "no-store",
            _ if self == Route::RewardBadges || self.is_modal() || self.counts_as_claim() => "no-store",
            _ => "no-store, private",
        }
    }
    /// claimLimiter-এর একই গোনায় পড়ে
    fn counts_as_claim(self) -> bool {
        matches!(self, Route::RewardReset | Route::WheelStatus | Route::DailyTurnover)
    }
    fn is_modal(self) -> bool {
        matches!(self, Route::CashbackModal | Route::PeriodicModal | Route::MissionsModal | Route::FreeBetModal | Route::ContestModal)
    }
}

/// অ্যাডমিন প্যানেলের সুইচ
#[derive(Clone)]
pub struct Switches {
    pub maintenance: bool,
    pub features: HashMap<String, bool>,
}

pub fn agent_of(h: &HeaderMap) -> String {
    h.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("").to_string()
}

/// JS parseInt(লেখা, 10)
pub fn parse_int(s: &str) -> Option<i64> {
    let s = livo_core::js::trim(s);
    let (minus, digits) = s.strip_prefix('-').map_or((false, s.strip_prefix('+').unwrap_or(s)), |d| (true, d));
    let n: String = digits.chars().take_while(char::is_ascii_digit).take(18).collect();
    n.parse::<i64>().ok().map(|n| if minus { -n } else { n })
}

/// বডি ছোট, আর অনুরোধে এমন কিছু নেই যা শুধু Node বোঝে
pub fn small_and_plain<B>(req: &Request<B>) -> bool {
    plain_within(req, 8192)
}
fn plain_within<B>(req: &Request<B>, most: u32) -> bool {
    let h = req.headers();
    let small = h.get(header::CONTENT_LENGTH).map_or(!h.contains_key(header::TRANSFER_ENCODING), |v| v.to_str().ok().and_then(|v| v.parse::<u32>().ok()).is_some_and(|n| n <= most));
    small && !["x-request-id", "x-api-key", "expect", "content-encoding"].iter().any(|n| h.contains_key(*n))
}

/// সার্ভার-থেকে-সার্ভার কলব্যাক: খোলা UTF-8 বডি, ৬৪ KB পর্যন্ত
fn fits<B>(req: &Request<B>) -> bool {
    let h = req.headers();
    let small = h.get(header::CONTENT_LENGTH).and_then(|v| v.to_str().ok()?.parse::<u32>().ok()).is_some_and(|n| n <= 64 * 1024);
    let charset = h.get(header::CONTENT_TYPE).map_or(Some(true), |v| v.to_str().ok().map(|v| v.to_ascii_lowercase()).map(|v| !v.contains("charset") || v.contains("utf-8"))).unwrap_or(false);
    small && charset && !["x-request-id", "expect", "content-encoding"].iter().any(|n| h.contains_key(*n))
}

struct Live {
    at: Instant,
    /// [বাংলা, ইংরেজি]
    body: [Bytes; 2],
}

pub struct Reads {
    pub db: std::sync::Arc<Db>,
    pub jobs: std::sync::Arc<Db>,
    pub sessions: std::sync::Arc<Sessions>,
    pub accounts: Accounts,
    pub production: bool,
    pub pages_on: bool,
    pub renderer: Renderer,
    pub images: ImageHosts,
    pub lobby: Lobby,
    pub casino_on: bool,
    pub store: Option<crate::gateway::Store>,
    /// app.js ASSET_VERSION
    pub asset_version: String,
    /// নিজের ঠিকানা (utils/publicUrl.js); None = অনুরোধের Host, শুধু production-এর বাইরে
    pub public_url: Option<String>,
    /// utils/communityLinks.js
    pub community: Value,
    stale_label: [String; 2],
    pub max_age_ms: f64,
    pub general: Counter,
    pub api: Counter,
    rewards: Counter,
    pub modals: Counter,
    /// ewallet.rs-এর WALLETS-এর ক্রমে, শেষেরটা অচেনা নামের
    pub wallets: [Counter; 5],
    claims: Counter,
    daily_login: Counter,
    bets: Counter,
    accas: Counter,
    bets_on: bool,
    pub pays_on: bool,
    pub texts: Languages,
    /// নিজের সাইট ও অনুমোদিত অন্য ঠিকানা (utils/allowedOrigins.js)
    pub origins: Vec<String>,
    claims_on: bool,
    switches: Mutex<Option<(Instant, Switches)>>,
    live: tokio::sync::Mutex<Option<Live>>,
    tournaments: tokio::sync::Mutex<Option<(Instant, Bytes)>>,
    views: tokio::sync::Mutex<HashMap<i32, (Instant, matches::View)>>,
    pub business_tz: String,
}

impl Reads {
    pub fn from_env(root: &Path) -> Result<Reads, String> {
        let var = |k: &str| std::env::var(k).unwrap_or_default();
        let production = var("NODE_ENV") == "production";
        let label = |lang: &str| -> Result<String, String> {
            let text = std::fs::read_to_string(root.join(format!("locales/{lang}.json"))).map_err(|e| format!("locales/{lang}.json: {e}"))?;
            let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            v["matches_stale_badge"].as_str().map(String::from).ok_or_else(|| "matches_stale_badge নেই".to_string())
        };
        let minutes = var("MATCH_SYNC_INTERVAL_MINUTES").trim().parse::<f64>().ok().filter(|m| *m >= 5.0).unwrap_or(15.0).floor();
        Ok(Reads {
            jobs: std::sync::Arc::new(Db::for_jobs()?),
            db: std::sync::Arc::new(Db::from_env()?),
            accounts: Accounts::from_env(),
            sessions: std::sync::Arc::new(Sessions::new(&var("SESSION_SECRET"), production).ok_or("SESSION_SECRET নেই")?),
            production,
            // পাতার তারিখ সার্ভারের ঘড়ির অঞ্চলে লেখা হয়; UTC ছাড়া অন্য কিছু হলে Node
            pages_on: !var("RUST_PAGES").trim().eq_ignore_ascii_case("false") && matches!(var("TZ").as_str(), "" | "UTC" | "Etc/UTC"),
            renderer: Renderer::new(root, production),
            images: ImageHosts::new(),
            lobby: Lobby::new(root),
            store: crate::gateway::Store::from_env(),
            casino_on: !var("RUST_CASINO").trim().eq_ignore_ascii_case("false"),
            asset_version: ["RENDER_GIT_COMMIT", "ASSET_VERSION"].iter().map(|k| var(k)).find(|v| !v.is_empty()).unwrap_or_else(|| "dev".into()),
            public_url: ["PUBLIC_APP_URL", "BASE_URL"].iter().map(|k| var(k).trim().trim_end_matches('/').to_string()).find(|v| !v.is_empty()),
            community: {
                let link = |k: &str, usual: &str| {
                    let v = std::env::var(k).unwrap_or_else(|_| usual.into());
                    let v = v.trim();
                    if v.get(..8).is_some_and(|p| p.eq_ignore_ascii_case("https://")) { v.to_string() } else { String::new() }
                };
                json!({ "telegram": link("COMMUNITY_TELEGRAM_URL", "https://t.me/bet420net"), "facebook": link("COMMUNITY_FACEBOOK_URL", "https://www.facebook.com/share/g/1FQEZSAFnS/") })
            },
            stale_label: [label("bn")?, label("en")?],
            max_age_ms: var("SPORTS_DATA_MAX_AGE_MS").trim().parse::<f64>().ok().filter(|v| *v > 0.0 && v.is_finite()).unwrap_or(minutes * 60_000.0 * 2.0),
            general: Counter::default(),
            api: Counter::default(),
            rewards: Counter::default(),
            modals: Counter::default(),
            wallets: Default::default(),
            claims: Counter::default(),
            daily_login: Counter::default(),
            bets: Counter::default(),
            accas: Counter::default(),
            pays_on: !var("RUST_PAYMENTS").trim().eq_ignore_ascii_case("false"),
            bets_on: !var("RUST_BETS").trim().eq_ignore_ascii_case("false"),
            texts: Languages::new(root),
            origins: std::iter::once(var("PUBLIC_APP_URL")).chain(var("ALLOWED_ORIGINS").split(',').map(String::from)).filter_map(|u| origin_of(&u)).collect(),
            claims_on: !var("RUST_CLAIMS").trim().eq_ignore_ascii_case("false"),
            switches: Mutex::default(),
            live: tokio::sync::Mutex::default(),
            tournaments: tokio::sync::Mutex::default(),
            views: tokio::sync::Mutex::default(),
            business_tz: Some(var("BUSINESS_TIMEZONE")).filter(|v| !v.is_empty()).unwrap_or_else(|| "Asia/Dhaka".into()),
        })
    }

    /// None = Node মেটাবে
    pub async fn serve<B>(&self, req: &Request<B>, ip: IpAddr) -> Option<Response<Body>> {
        let route = Route::find(req.uri().path())?;
        let h = req.headers();
        if req.method() != Method::GET || !self.accounts.shared_tally() {
            return None;
        }
        let encoding = accepted(h)?;
        let db = self.db.get().await?;
        let db: &Client = &db;
        let session = self.sessions.load(h, db).await?;
        let user = session.as_ref().and_then(|s| s.user.as_ref());
        if route.needs_login() && user.is_none() {
            return None;
        }
        let me = match user {
            Some(u) => Some(standing(u, db).await?),
            None => None,
        };
        let agent = me.as_ref().is_some_and(|m| m.agent);
        let mut switches = self.switches(db).await?;
        if agent && !switches.maintenance {
            if closed_to_agents(req.uri().path()) {
                let quota = (&USER, self.general.hit(Who::User(user?.id), &USER)?);
                self.sessions.touch(session.as_ref()?, db).await?;
                return self.turned_away(req.uri().path(), h, session.as_ref()?, quota);
            }
            switches = switches.for_agent();
        }
        if switches.maintenance || route.feature().is_some_and(|f| switches.features.get(f) != Some(&true)) {
            return None;
        }

        let coins = me.map(|m| m.coins);
        let who = user.map_or_else(|| Who::ip(ip), |u| Who::User(u.id));
        let general = if user.is_some() { &USER } else { &GUEST };
        let mut quota = (general, self.general.hit(who.clone(), general)?);
        if req.uri().path().contains("/api/") {
            quota = (&API, self.api.hit(who.clone(), &API)?);
        }
        if route == Route::RewardBadges || route.is_modal() {
            quota = (&REWARDS, self.rewards.hit(who, &REWARDS)?);
        } else if route.counts_as_claim() {
            quota = (&CLAIMS, self.claims.hit(who, &CLAIMS)?);
        }

        let english = is_english(session.as_ref(), h);
        let tz = self.business_tz.as_str();
        let mut status = StatusCode::OK;
        let mut fresh = None;
        let body = match route {
            Route::Balance => {
                // পাতার ওপরের ব্যালেন্স সেশনের কপি থেকে আসে, তাই সেটাও হালনাগাদ
                let coins = coins?;
                if user?.coins.as_str() != Some(&coins) {
                    self.sessions.worth(session.as_ref()?, &json!(coins), db).await?;
                }
                json!({ "success": true, "coins": coins }).to_string().into()
            }
            Route::LiveMatches => self.live(db, english).await?,
            Route::Ticker => ticker(user, english, db).await?,
            Route::Badges => badges(user?.id, db).await?,
            Route::UnreadCount => {
                let n: i64 = db.query_one("SELECT COUNT(*) FROM notifications WHERE user_id = $1 AND is_read = false", &[&user?.id]).await.noted()?.try_get(0).noted()?;
                json!({ "count": n }).to_string().into()
            }
            Route::RecentWins => recent_wins(db).await?,
            Route::Tournaments => self.tournaments(db).await?,
            Route::Tournament(id) => self.tournament(id, user?.id, db).await?,
            Route::Vip => vip(user?.id, db).await?,
            Route::DailyRewards => {
                let t = rewards::today(db, user?.id, tz).await?;
                let state = |claimed: bool| json!({ "claimed": claimed, "locked": !claimed && !t.deposit_today });
                json!({ "ok": true, "status": { "redPacket": state(t.red_packet), "goldenEgg": state(t.golden_egg) } }).to_string().into()
            }
            Route::RewardReset => json!({ "ok": true, "secondsLeft": rewards::resets(db, "Asia/Dhaka").await?.day }).to_string().into(),
            Route::WheelStatus => rewards::wheel_status(db, user?.id, tz).await?.to_string().into(),
            Route::WheelResult => rewards::wheel_result(db, user?.id, tz, &*self.texts.get(english)?).await?.to_string().into(),
            Route::DailyTurnover => rewards::daily_turnover(db, user?.id, tz).await?.to_string().into(),
            Route::RewardBadges => rewards::reward_badges(db, user?.id, tz).await?.to_string().into(),
            Route::CashbackModal => rewards::cashback_modal(db, user?.id, tz).await?.to_string().into(),
            Route::PeriodicModal => rewards::periodic_modal(db, user?.id, tz).await?.to_string().into(),
            Route::MissionsModal => rewards::missions_modal(db, user?.id, tz).await?.to_string().into(),
            Route::FreeBetModal => rewards::free_bet_modal(db, user?.id).await?.to_string().into(),
            Route::ContestModal => rewards::contest_modal(db, user?.id, tz).await?.to_string().into(),
            Route::ChatStatus => chat_status(user?.id, db).await?,
            Route::ChatHistory => self.chat_history(user?.id, db).await?,
            Route::CsrfToken => {
                let token = match session.as_ref().and_then(|s| s.csrf()) {
                    Some(t) => t.to_string(),
                    None => {
                        let t = crate::accounts::random_hex(24)?;
                        match &session {
                            Some(s) => self.sessions.note(s, &json!({ "csrfSecret": t }), db).await?,
                            None => fresh = Some(self.sessions.guest(db, Some(&t), &json!({})).await?),
                        }
                        t
                    }
                };
                json!({ "token": token, "authenticated": user.is_some() }).to_string().into()
            }
            Route::DepositMethods => deposit_methods(db).await?,
            Route::TurnoverStatus => turnover_status(user?.id, db).await?,
            Route::MyBets => matches::my_bets(db, user?.id, &matches::Page::parse(req.uri().query())).await?,
            Route::Games => {
                let q = crate::pages::plain(req.uri().query(), &["category", "provider", "q", "page"]);
                let list = self.lobby.list(db, &q).await?;
                json!({ "success": true, "page": list["page"], "hasMore": list["hasMore"], "games": list["games"] }).to_string().into()
            }
            Route::Markets(0) => {
                status = StatusCode::BAD_REQUEST;
                json!({ "success": false, "message": "Invalid match id" }).to_string().into()
            }
            Route::Markets(id) => match self.markets(id, &matches::tab(req.uri().query()), db).await {
                Some(b) => b,
                None => {
                    let missing = id > 0 && db.query_opt("SELECT 1 FROM matches WHERE id = $1", &[&id]).await.noted()?.is_none();
                    let (code, message) = if missing { (StatusCode::NOT_FOUND, "Match not found") } else { (StatusCode::INTERNAL_SERVER_ERROR, "Server error") };
                    status = code;
                    json!({ "success": false, "message": message }).to_string().into()
                }
            },
        };
        if let Some(s) = &session {
            self.sessions.touch(s, db).await?;
        }
        self.reply(h, Reply { status, cache: Some(route.cache_control()), conditional: status == StatusCode::OK, ..Reply::json(body) }, encoding, fresh.as_ref().or(session.as_ref()), quota)
    }

    pub async fn switches(&self, db: &Client) -> Option<Switches> {
        if let Some((at, s)) = &*self.switches.lock().ok()? {
            if at.elapsed() < SETTINGS_FOR {
                return Some(s.clone());
            }
        }
        let row = db.query_one("SELECT COALESCE((SELECT value::text FROM site_settings WHERE key = 'maintenance_mode'), '')", &[]).await.noted()?;
        let flags = db.query("SELECT key::text, COALESCE(enabled, false) FROM feature_flags", &[]).await.noted()?;
        let s = Switches {
            maintenance: row.try_get::<_, String>(0).noted()? == "true",
            features: flags.iter().map(|r| Some((r.try_get(0).noted()?, r.try_get(1).noted()?))).collect::<Option<_>>()?,
        };
        *self.switches.lock().ok()? = Some((Instant::now(), s.clone()));
        Some(s)
    }

    /// চ্যাট খুললে বার্তা পড়া হয়ে যায়: অ্যাডমিন জানে, ব্যাজও কমে
    async fn chat_history(&self, user: i32, db: &Client) -> Option<Bytes> {
        let list = chat_history(user, db).await?;
        if db.execute("UPDATE chat_messages SET is_read = true WHERE receiver_id = $1 AND is_admin = true AND is_read = false", &[&user]).await.noted()? > 0 {
            crate::hub::seen_by_user(user);
            let jobs = self.jobs.clone();
            tokio::spawn(async move { crate::hub::badges(&jobs, user).await });
        }
        Some(list)
    }

    async fn live(&self, db: &Client, english: bool) -> Option<Bytes> {
        let mut cached = self.live.lock().await;
        if let Some(l) = cached.as_ref().filter(|l| l.at.elapsed() < LIVE_FOR) {
            return Some(l.body[usize::from(english)].clone());
        }
        let rows = db.query(LIVE_SQL, &[&self.max_age_ms]).await.noted()?;
        let mut lists: [[Vec<Value>; 4]; 2] = Default::default();
        for r in &rows {
            let m = game(r)?;
            let list = match m["sport"].as_str() {
                Some("cricket") => 0,
                Some("football") => 1,
                Some("tennis") => 2,
                _ => 3,
            };
            for (lang, lists) in lists.iter_mut().enumerate() {
                let mut m = m.clone();
                if m["data_stale"] == true {
                    m["stale_label"] = self.stale_label[lang].as_str().into();
                }
                lists[list].push(m);
            }
        }
        let body = lists.map(|[cricket, football, tennis, other]| {
            Bytes::from(json!({ "success": true, "cricket": cricket, "football": football, "tennis": tennis, "other": other }).to_string())
        });
        let out = body[usize::from(english)].clone();
        *cached = Some(Live { at: Instant::now(), body });
        Some(out)
    }

    /// একই ম্যাচ অনেকে একসাথে দেখলে ২ সেকেন্ডে একবারই ডাটাবেস পড়া (Node-এর একই সময়)
    async fn markets(&self, id: i32, tab: &str, db: &Client) -> Option<Bytes> {
        let mut views = self.views.lock().await;
        if let Some((_, v)) = views.get(&id).filter(|(at, _)| at.elapsed() < Duration::from_secs(2)) {
            return Some(v.show(tab));
        }
        views.retain(|_, (at, _)| at.elapsed() < Duration::from_secs(2));
        let v = matches::view(db, id, self.max_age_ms).await?;
        let body = v.show(tab);
        views.insert(id, (Instant::now(), v));
        Some(body)
    }

    /// routes/tournaments.js GET /api/list; Node-এর মতো ১০ সেকেন্ড ক্যাশ
    async fn tournaments(&self, db: &Client) -> Option<Bytes> {
        let mut cached = self.tournaments.lock().await;
        if let Some((_, body)) = cached.as_ref().filter(|(at, _)| at.elapsed() < Duration::from_secs(10)) {
            return Some(body.clone());
        }
        let sql = format!("SELECT {TOURNAMENT}, COUNT(tp.user_id)::int FROM tournaments t LEFT JOIN tournament_participants tp ON tp.tournament_id = t.id GROUP BY t.id ORDER BY t.created_at DESC LIMIT 20");
        let rows = db.query(&sql, &[&self.business_tz]).await.noted()?;
        let items = rows.iter().map(|r| tournament(r, None)).collect::<Option<Vec<_>>>()?;
        let body = Bytes::from(json!({ "ok": true, "items": items }).to_string());
        *cached = Some((Instant::now(), body.clone()));
        Some(body)
    }

    async fn tournament(&self, id: i32, user: i32, db: &Client) -> Option<Bytes> {
        let sql = format!(
            "SELECT {TOURNAMENT}, (SELECT COUNT(*)::int FROM tournament_participants WHERE tournament_id = t.id),
                    EXISTS (SELECT 1 FROM tournament_participants WHERE tournament_id = t.id AND user_id = $3)
               FROM tournaments t WHERE t.id = $2"
        );
        let r = db.query_opt(&sql, &[&self.business_tz, &id, &user]).await.noted()?;
        let Some(r) = r else { return Some(json!({ "ok": false }).to_string().into()) };
        Some(json!({ "ok": true, "item": tournament(&r, Some(r.try_get(9).noted()?))? }).to_string().into())
    }

    /// এই অনুরোধে Rust টাকার কাজ করবে কি না। বডি পড়ার আগে যা যা দেখা যায় সব এখানে, বাকি সব Node।
    pub fn action<B>(&self, req: &Request<B>) -> Option<Action> {
        (req.method() == Method::POST).then_some(())?;
        let path = req.uri().path();
        if crate::ewallet::named(path).is_some() {
            return (self.pays_on && fits(req)).then_some(Action::Ewallet);
        }
        if crate::words::roomy(path) {
            let d = crate::words::find(path)?;
            return (self.pages_on && self.accounts.shared_tally() && plain_within(req, crate::words::LARGEST)).then_some(Action::Desk(d));
        }
        if path == "/admin/backups/upload" {
            return (self.pages_on && self.accounts.shared_tally() && plain_within(req, crate::vault::BIGGEST)).then_some(Action::Desk(crate::keep::find(path)?));
        }
        small_and_plain(req).then_some(())?;
        if let Some(what) = crate::gateway::Return::find(path) {
            return (self.pays_on && self.store.is_some()).then_some(Action::Return(what));
        }
        if let Some(d) = crate::desk::find(path).or_else(|| crate::cash::find(path)).or_else(|| crate::judge::find(path)).or_else(|| crate::shelf::find(path)).or_else(|| crate::till::find(path)).or_else(|| crate::words::find(path)).or_else(|| crate::tele::find(path)).or_else(|| crate::keep::find(path)).or_else(|| crate::houses::find(path)).or_else(|| crate::moves::find(path)) {
            return (self.pages_on && self.accounts.shared_tally()).then_some(Action::Desk(d));
        }
        if let Some(b) = crate::bits::find(path) {
            return (self.pages_on && self.accounts.shared_tally()).then_some(Action::Bit(b));
        }
        if let Some(p) = crate::play::find(path) {
            return (self.pages_on && self.casino_on).then_some(Action::Play(p));
        }
        if let Some(a) = crate::wallets::find(false, path) {
            return (self.pages_on && self.casino_on).then_some(Action::Wallets(a));
        }
        if let Some(e) = crate::entry::find(path) {
            return self.pages_on.then_some(Action::Entry(e));
        }
        if let Some(p) = crate::portal::find(false, path) {
            return self.pages_on.then_some(Action::Portal(p));
        }
        if let Some(e) = crate::edit::Edit::find(path) {
            return self.accounts.on().then_some(Action::Edit(e));
        }
        if let Some(c) = crate::chores::Chore::find(path) {
            return self.accounts.on().then_some(Action::Chore(c));
        }
        if path == crate::recover::NOTE {
            return self.accounts.on().then_some(Action::Note);
        }
        if let Some(link) = crate::recover::find(path) {
            return self.accounts.on().then_some(Action::Recover(link));
        }
        if let Some(id) = path.strip_prefix("/matches/").and_then(|p| p.strip_suffix("/bet")) {
            (!id.contains('/')).then_some(())?;
            // ০ = ভুল, -১ = এত বড় id হয় না
            let n = livo_core::js::number(&crate::accounts::lenient(&id.replace('+', "%2B")));
            let id = if n > 0.0 && n.fract() == 0.0 && n <= 9_007_199_254_740_991.0 { if n <= f64::from(i32::MAX) { n as i32 } else { -1 } } else { 0 };
            return self.bets_on.then_some(Action::Bet(Some(id)));
        }
        if path == "/accumulator/place" {
            return self.bets_on.then_some(Action::Bet(None));
        }
        if let Some(id) = crate::settle::find(path) {
            return self.bets_on.then_some(Action::Settle(id));
        }
        if path == crate::gateway::PATH {
            return (self.pays_on && self.store.is_some()).then_some(Action::Ipn);
        }
        if let Some(what) = Review::find(path) {
            return self.pays_on.then_some(Action::Review(what));
        }
        if let Some(pay) = Pay::find(path) {
            return self.pays_on.then_some(Action::Pay(pay));
        }
        self.claims_on.then(|| Claim::find(path).map(Action::Claim))?
    }

    /// ফর্ম নিজের সাইট থেকেই আসতে হবে; অন্য কিছু হলে None, আর Node আটকায় ও গোনে
    pub fn same_origin<'a>(&self, h: &'a HeaderMap) -> Option<Option<&'a str>> {
        let Some(o) = h.get(header::ORIGIN) else { return Some(None) };
        let o = o.to_str().ok()?;
        let same = o.split_once("://").is_some_and(|(_, host)| Some(host) == h.get(header::HOST).and_then(|v| v.to_str().ok()));
        (same && self.origins.iter().any(|a| a == o)).then_some(Some(o))
    }

    /// None = কিছুই হয়নি, Node মেটাবে
    pub async fn act(&self, action: &Action, req: &hyper::http::request::Parts, body: &[u8]) -> Option<(Response<Body>, Option<After>)> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let origin = self.same_origin(h)?;
        let kind = text("content-type")?;
        let (work, body_token) = match action {
            Action::Claim(c) => {
                let input = Input::parse(kind, body)?;
                let token = input.csrf.clone();
                (Work::Claim(c, input), token)
            }
            Action::Bet(on) => {
                let slip = match kind.split(';').next().map(str::trim) {
                    Some("application/json") => Value::Object(serde_json::from_slice(body).ok()?),
                    _ => crate::desk::Fields::read(kind, body)?.whole(),
                };
                let token = slip["_csrf"].as_str().map(String::from);
                (Work::Bet(*on, slip), token)
            }
            _ => return None,
        };
        let mut conn = self.db.get().await?;
        let session = self.sessions.load(h, &conn).await??;
        let user = session.user.as_ref()?;
        let token = body_token.as_deref().filter(|t| !t.is_empty()).or(Some(text("x-csrf-token")?).filter(|t| !t.is_empty())).or(Some(text("x-xsrf-token")?))?;
        self.sessions.csrf_ok(&session, token).then_some(())?;
        let mut switches = self.switches(&conn).await?;
        if standing(user, &conn).await?.agent {
            closed_to_agents(req.uri.path()).eq(&false).then_some(())?;
            switches = switches.for_agent();
        }
        if switches.maintenance || action.features().iter().any(|f| switches.features.get(*f) != Some(&true)) {
            return None;
        }
        let encoding = accepted(h)?;
        let texts = self.texts.get(is_english(Some(&session), h))?;
        let bangla = self.texts.get(false)?;

        let who = Who::User(user.id);
        let mut quota = (&USER, self.general.hit(who.clone(), &USER)?);
        let limited = match action {
            Action::Claim(Claim::Weekly | Claim::Monthly) => None,
            Action::Claim(Claim::DailyLogin) => Some((&self.daily_login, &CLAIMS)),
            Action::Claim(_) => Some((&self.claims, &CLAIMS)),
            Action::Bet(Some(_)) => Some((&self.bets, &BETS)),
            Action::Bet(None) => Some((&self.accas, &BETS)),
            _ => None,
        };
        if let Some((counter, limit)) = limited {
            match counter.count(who, limit)? {
                Ok(q) => quota = (limit, q),
                Err(reset) => {
                    // Node-এর গোনা আলাদা, তাই সীমা শেষের উত্তরও এখান থেকেই
                    self.sessions.touch(&session, &conn).await;
                    let (body, after) = match action {
                        // বাজির সীমা পেরোলে নিরাপত্তা-লগে ওঠে
                        Action::Bet(on) => (json!({ "success": false, "error": texts.get("common_rate_limited") }), Some(After { kind: "limited", user: user.id, id: on.unwrap_or(0), ip: None })),
                        _ => (json!({ "ok": false, "success": false, "message": texts.get("profile_msg_30") }), None),
                    };
                    let reply = Reply { status: StatusCode::TOO_MANY_REQUESTS, origin, ..Reply::json(body.to_string().into()) };
                    return Some((self.reply(h, reply, encoding, Some(&session), (limit, (0, reset)))?, after));
                }
            }
        }

        let mut tx = conn.transaction().await.noted()?;
        let verdict = match &work {
            Work::Claim(claim, input) => {
                let mut v = Claimer { tx: &tx, user: user.id, tz: &self.business_tz, say: &texts, bangla: &bangla }.run(claim, input).await;
                if v.is_none() {
                    tx.rollback().await.noted()?;
                    tx = conn.transaction().await.noted()?;
                    v = Claimer { tx: &tx, user: user.id, tz: &self.business_tz, say: &texts, bangla: &bangla }.run(claim, input).await;
                }
                v.unwrap_or_else(|| Err(claim.trouble(&texts)))
            }
            Work::Bet(on, slip) => Bettor { tx: &tx, user: user.id, tz: &self.business_tz, say: &texts, max_age_ms: self.max_age_ms, header: text("idempotency-key")? }.place(*on, slip).await.unwrap_or_else(|| Err(Bettor::trouble(&texts, *on))),
        };
        let back = match action {
            Action::Claim(c) => c.back(),
            _ => None,
        };
        let done = match verdict {
            Err(said) => {
                tx.rollback().await.noted();
                Done { said, coins: false, after: None }
            }
            Ok(done) => match tx.commit().await.noted() {
                Some(()) => done,
                // টাকা যোগ হয়েছে কি না জানা নেই: আবার চেষ্টা নয়, শুধু জানানো
                None if back.is_some() => Done { said: Said::Flash { ok: false, message: texts.get("common_server_error") }, coins: false, after: None },
                None => Done { said: Said::Json(500, json!({ "ok": false, "success": false, "message": texts.get("common_server_error") })), coins: false, after: None },
            },
        };

        // এখান থেকে None ফেরানো যাবে না: টাকার কাজ শেষ
        let coins: Option<String> = match done.coins {
            true => conn.query_one("SELECT coins::text FROM users WHERE id = $1", &[&user.id]).await.noted().and_then(|r| r.try_get(0).noted()),
            false => None,
        };
        let flash = match &done.said {
            Said::Flash { ok, message } => Some((if *ok { "success" } else { "error" }, message.as_str())),
            Said::Json(..) => None,
        };
        if flash.is_some() || coins.is_some() {
            self.sessions.remember(&session, flash, coins.as_deref(), &conn).await;
        } else {
            self.sessions.touch(&session, &conn).await;
        }
        let reply = match done.said {
            Said::Json(status, body) => Reply { status: StatusCode::from_u16(status).unwrap_or(StatusCode::OK), origin, ..Reply::json(body.to_string().into()) },
            Said::Flash { .. } => Reply { origin, ..Reply::found(back.unwrap_or("/").into(), h.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or("")) },
        };
        let response = self.reply(h, reply, encoding, Some(&session), quota).unwrap_or_else(broken);
        Some((response, done.after.map(|(kind, id)| After { kind, user: user.id, id, ip: None })))
    }

    pub fn reply(&self, h: &HeaderMap, r: Reply, encoding: Option<Encoding>, session: Option<&Session>, (limit, (left, reset)): (&Limit, (u32, u64))) -> Option<Response<Body>> {
        let body = r.body;
        let etag = weak_etag(&body);
        let mut b = Response::builder();
        for (k, v) in SECURITY {
            match &r.csp {
                Some([on, report]) if k == "Content-Security-Policy" => b = b.header(k, on).header("Content-Security-Policy-Report-Only", report),
                _ => b = b.header(k, v),
            }
        }
        if self.production {
            b = b.header("Strict-Transport-Security", "max-age=31536000; includeSubDomains; preload");
        }
        b = b
            .header("X-Request-Id", match &r.id { Some(id) => id.clone(), None => request_id()? })
            .header("RateLimit-Policy", format!("{};w={}", limit.max, limit.window.as_secs()))
            .header("RateLimit-Limit", limit.max)
            .header("RateLimit-Remaining", left)
            .header("RateLimit-Reset", reset);
        for (k, v) in [(header::CACHE_CONTROL, r.cache), (header::LOCATION, r.location.as_deref()), (header::CONTENT_DISPOSITION, r.download.as_deref()), (header::ACCESS_CONTROL_ALLOW_ORIGIN, r.origin)] {
            if let Some(v) = v {
                b = b.header(k, v);
            }
        }
        if r.location.is_none() {
            b = b.header(header::ETAG, &etag);
        }
        if r.status == StatusCode::TOO_MANY_REQUESTS {
            b = b.header(header::RETRY_AFTER, reset);
        }
        // লগইন ফেরানো বা ভাষার কুকি আগে, তারপর পাতার নিজের
        for c in crate::session::outgoing(&r.cookies).iter().chain(&r.cookies) {
            b = b.header(header::SET_COOKIE, c);
        }
        if let Some(s) = session {
            b = b.header(header::SET_COOKIE, self.sessions.cookie_header(s)?);
        }
        if r.conditional && crate::assets::not_modified(h, &etag)? {
            return b.header(header::VARY, "Origin").status(StatusCode::NOT_MODIFIED).body(full("")).ok();
        }
        b = b.status(r.status).header(header::VARY, if r.content_type.is_empty() { "Origin, Accept" } else if r.location.is_some() { "Origin, Accept, Accept-Encoding" } else { "Origin, Accept-Encoding" });
        if !r.content_type.is_empty() {
            b = b.header(header::CONTENT_TYPE, r.content_type);
        }
        let body = match encoding.filter(|_| body.len() >= COMPRESS_MIN) {
            Some(e) => {
                b = b.header(header::CONTENT_ENCODING, e.name());
                compress(&body, e, 4).ok()?
            }
            None => body,
        };
        b.header(header::CONTENT_LENGTH, body.len()).body(full(body)).ok()
    }
}

pub enum Action {
    /// গেম খোলা (play.rs)
    Play(crate::play::Game),
    /// গেমের ওয়ালেট (wallets.rs)
    Wallets(crate::wallets::Ask),
    /// ছোট কাজ (bits.rs)
    Bit(crate::bits::Bit),
    Claim(Claim),
    /// একক বাজির ম্যাচ; None = অ্যাকুমুলেটর
    Bet(Option<i32>),
    /// ডিপোজিট, উইথড্র, টুর্নামেন্ট (payments.rs)
    Pay(Pay),
    /// মার্কেটের ফল (settle.rs)
    Settle(i32),
    /// ডিপোজিট ও উইথড্র অনুমোদন বা বাতিল (approve.rs)
    Review(Review),
    /// ক্যাসিনোর ওয়ালেট কলব্যাক (casino.rs, seamless.rs)
    /// SSLCommerz-এর IPN (gateway.rs)
    Ipn,
    /// নিজের তথ্য বদল (edit.rs)
    Edit(crate::edit::Edit),
    /// গেটওয়ে থেকে ব্রাউজারের ফেরা (gateway.rs)
    Return(crate::gateway::Return),
    /// নতুন পাসওয়ার্ড (recover.rs); None = অ্যাডমিনের কোড দিয়ে
    Recover(Option<String>),
    /// অ্যাডমিন প্যানেলের কাজ (desk.rs)
    Desk(crate::desk::Deed),
    /// এজেন্টের নিজের পাতা (portal.rs)
    Portal(crate::portal::Place),
    /// অ্যাডমিনের লগইন ও 2FA (entry.rs)
    Entry(crate::entry::Step),
    /// ডিভাইস, সাপোর্ট, টিকেট (chores.rs)
    Chore(crate::chores::Chore),
    /// রিসেট পাতা থেকে সাপোর্টে বার্তা (recover.rs)
    Note,
    /// পেমেন্ট ফোনের SMS (sms.rs)
    /// bKash, Nagad, Rocket, Upay-এর কলব্যাক (ewallet.rs)
    Ewallet,
}
impl Action {
    fn features(&self) -> Vec<&'static str> {
        match self {
            Action::Claim(c) => c.feature().into_iter().collect(),
            Action::Bet(Some(_)) => vec!["sports", "sports_betting"],
            Action::Bet(None) => vec!["accumulator"],
            _ => Vec::new(),
        }
    }
}
enum Work<'a> {
    Claim(&'a Claim, Input),
    /// একক বাজির ম্যাচ (অ্যাকুমুলেটরে None) ও স্লিপ
    Bet(Option<i32>, Value),
}
/// COMMIT-এর পরে Node যা করে: সকেটে জানানো, গৌণ হিসাব (কমিশন, VIP, মিশন ...), নিরাপত্তা-লগ
pub struct After {
    pub kind: &'static str,
    pub user: i32,
    pub id: i32,
    pub ip: Option<IpAddr>,
}

pub struct Reply<'a> {
    pub status: StatusCode,
    pub body: Bytes,
    pub content_type: &'static str,
    pub cache: Option<&'static str>,
    pub location: Option<String>,
    pub origin: Option<&'a str>,
    /// If-None-Match মিললে 304 (শুধু GET)
    pub conditional: bool,
    /// সেশনের কুকির আগে
    pub cookies: Vec<String>,
    /// পাতার নিজের [চালু, শুধু জানানোর] নীতি; JSON-এ সবচেয়ে কড়াটা
    pub csp: Option<[String; 2]>,
    /// X-Request-Id; না দিলে নতুন
    pub id: Option<HeaderValue>,
    /// Content-Disposition
    pub download: Option<String>,
}
impl Reply<'_> {
    pub fn json(body: Bytes) -> Self {
        Reply { status: StatusCode::OK, body, content_type: "application/json; charset=utf-8", cache: None, location: None, origin: None, conditional: false, cookies: Vec::new(), csp: None, id: None, download: None }
    }
    /// Express-এর res.redirect
    pub fn found(to: String, accept: &str) -> Self {
        Reply::sent(StatusCode::FOUND, "Found", to, accept)
    }
    pub fn moved(to: String, accept: &str) -> Self {
        Reply::sent(StatusCode::MOVED_PERMANENTLY, "Moved Permanently", to, accept)
    }
    fn sent(status: StatusCode, name: &str, to: String, accept: &str) -> Self {
        let (content_type, body) = if accept.contains("text/html") {
            let shown = to.replace('&', "&amp;").replace('"', "&quot;").replace('\'', "&#39;").replace('<', "&lt;").replace('>', "&gt;");
            ("text/html; charset=utf-8", format!("<!DOCTYPE html><head><title>{name}</title></head><body><p>{name}. Redirecting to {shown}</p></body>"))
        } else if accept.is_empty() || accept.contains("text/") || accept.contains("*/*") {
            ("text/plain; charset=utf-8", format!("{name}. Redirecting to {to}"))
        } else {
            // লেখা বা HTML কোনোটাই না চাইলে Express খালি বডি দেয়
            ("", String::new())
        };
        Reply { status, content_type, location: Some(to), ..Reply::json(body.into()) }
    }
}

/// Express-এর দুর্বল ETag: দৈর্ঘ্য (hex) ও sha1
pub fn weak_etag(body: &[u8]) -> String {
    format!("W/\"{:x}-{}\"", body.len(), &BASE64_STANDARD_NO_PAD.encode(Sha1::digest(body))[..27])
}

/// টাকার কাজ হয়ে গেছে কিন্তু উত্তর বানানো যায়নি
pub fn broken() -> Response<Body> {
    let mut r = Response::new(full(""));
    *r.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
    r
}

/// "https://site.com/x" → "https://site.com"
fn origin_of(url: &str) -> Option<String> {
    let (scheme, rest) = url.trim().split_once("://").filter(|(s, _)| matches!(*s, "http" | "https"))?;
    let host = rest.split(['/', '?', '#']).next().filter(|h| !h.is_empty() && !h.contains('@'))?;
    Some(format!("{scheme}://{}", host.to_lowercase()))
}

/// app.js-এর helmet ও নিজস্ব হেডার। JSON-এ কোনো স্ক্রিপ্ট বা ছবি নেই, তাই CSP সবচেয়ে কড়া রূপ (Node পাতার পুরো নীতিটাই পাঠায়)।
const SECURITY: [(&str, &str); 13] = [
    ("Content-Security-Policy", "default-src 'none'; frame-ancestors 'self'"),
    ("Cross-Origin-Opener-Policy", "same-origin"),
    ("Cross-Origin-Resource-Policy", "cross-origin"),
    ("Origin-Agent-Cluster", "?1"),
    ("Referrer-Policy", "strict-origin-when-cross-origin"),
    ("X-Content-Type-Options", "nosniff"),
    ("X-DNS-Prefetch-Control", "off"),
    ("X-Download-Options", "noopen"),
    ("X-Frame-Options", "SAMEORIGIN"),
    ("X-Permitted-Cross-Domain-Policies", "none"),
    ("X-XSS-Protection", "1; mode=block"),
    ("Permissions-Policy", "geolocation=(), camera=(), microphone=(), usb=(), magnetometer=(), gyroscope=(), accelerometer=(), payment=(self), fullscreen=(self)"),
    ("Access-Control-Allow-Credentials", "true"),
];

/// এই অনুরোধের পরিচয়; বাইরে থেকে ঠিকঠাক এলে সেটাই
pub fn request_id() -> Option<HeaderValue> {
    crate::session::visit().id.or_else(new_id)
}
pub fn given_id(h: &HeaderMap) -> Option<HeaderValue> {
    h.get("x-request-id").filter(|v| v.to_str().is_ok_and(|v| (8..=64).contains(&v.len()) && v.as_bytes()[0].is_ascii_alphanumeric() && v.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b)))).cloned()
}
pub fn new_id() -> Option<HeaderValue> {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).ok()?;
    b[6] = b[6] & 0x0f | 0x40;
    b[8] = b[8] & 0x3f | 0x80;
    let x: String = b.iter().map(|v| format!("{v:02x}")).collect();
    HeaderValue::from_str(&format!("{}-{}-{}-{}-{}", &x[..8], &x[8..12], &x[12..16], &x[16..20], &x[20..])).ok()
}

pub struct Standing {
    pub coins: String,
    /// এজেন্টের ইউজার: শুধু খেলা আর নিজের হিসাব (middleware/agentUserGuard.js)
    pub agent: bool,
}
/// অ্যাকাউন্ট স্বাভাবিক হলে তার অবস্থা; ব্যান, সেলফ-এক্সক্লুশন, পাসওয়ার্ড বদল বাকি, এজেন্ট ব্লক বা ভূমিকা বদলালে None
/// (middleware/auth.js isAuth, agentUserGuard.js)
pub async fn standing(u: &User, db: &Client) -> Option<Standing> {
    allowed(u, db, false).await
}
/// resetting: পাসওয়ার্ড বদলানোর জায়গায়, যেখানে বদল বাকি থাকলেও যাওয়া যায়
pub async fn allowed(u: &User, db: &Client, resetting: bool) -> Option<Standing> {
    let row = db
        .query_opt(
            "SELECT coins::text, agent_id IS NOT NULL FROM users
              WHERE id = $1 AND deleted_at IS NULL AND NOT COALESCE(is_banned, false) AND NOT EXISTS (SELECT 1 FROM agents a WHERE a.id = agent_id AND a.is_blocked)
                AND ($2 OR NOT COALESCE(must_reset_password, false)) AND (self_exclude_until IS NULL OR self_exclude_until <= NOW())",
            &[&u.id, &resetting],
        )
        .await
        .noted()??;
    Some(Standing { coins: row.try_get(0).noted()?, agent: row.try_get(1).noted()? })
}
/// সাধারণ সদস্যের কাজে; এজেন্টের ইউজার হলে None
pub async fn account(u: &User, db: &Client) -> Option<String> {
    standing(u, db).await.filter(|s| !s.agent).map(|s| s.coins)
}
/// এজেন্টের ইউজারের জন্য সবসময় বন্ধ ফিচার (services/agents.js AGENT_USER_BLOCKED_FEATURES)
const CLOSED: [&str; 14] = ["deposit", "withdrawal", "vip", "cashback", "referral", "missions", "lucky_wheel", "daily_rewards", "free_bet", "leaderboard", "promotions", "live_chat", "tournaments", "tickets"];
/// ফিচারে বাঁধা নয় এমন বন্ধ ঠিকানা (agentUserGuard.js isBlockedPath)
pub fn closed_to_agents(path: &str) -> bool {
    let path = path.to_lowercase();
    let path = path.trim_end_matches('/');
    let under = |p: &str| path.strip_prefix(p).is_some_and(|r| r.is_empty() || r.starts_with('/'));
    if under("/profile") {
        return !matches!(path, "/profile" | "/profile/history" | "/profile/stats" | "/profile/transactions" | "/profile/account-record" | "/profile/api/balance");
    }
    if under("/coins") {
        return path != "/coins/balance";
    }
    ["/payment", "/extra", "/chat", "/help-center", "/tickets", "/tournaments", "/leaderboard", "/promotions", "/bonus"].into_iter().any(under)
}
impl Switches {
    pub fn for_agent(mut self) -> Switches {
        for k in CLOSED {
            self.features.insert(k.into(), false);
        }
        self
    }
}
/// middleware/featureGate.js wantsJson
pub fn wants_json(path: &str, h: &HeaderMap) -> bool {
    let text = |n: &str| h.get(n).and_then(|v| v.to_str().ok()).unwrap_or("");
    path.contains("/api/") || text("x-requested-with").eq_ignore_ascii_case("xmlhttprequest") || (text("accept").contains("application/json") && !text("accept").contains("text/html")) || text("content-type").contains("application/json")
}
impl Reads {
    /// এজেন্টের ইউজার বন্ধ জায়গায় গেলে (শুধু GET)
    pub fn turned_away(&self, path: &str, h: &HeaderMap, session: &Session, quota: (&Limit, (u32, u64))) -> Option<Response<Body>> {
        let accept = h.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or("");
        let reply = if wants_json(path, h) {
            let why = self.texts.get(is_english(Some(session), h))?.get("agent_user_not_allowed");
            Reply { status: StatusCode::FORBIDDEN, ..Reply::json(json!({ "ok": false, "success": false, "error": why, "message": why }).to_string().into()) }
        } else {
            Reply::found(if path.to_lowercase().starts_with("/profile") { "/profile" } else { "/" }.into(), accept)
        };
        self.reply(h, reply, None, Some(session), quota)
    }
}

/// routes/matches.js GET /api/live-এর একই ক্যোয়ারি; সময় ISO লেখায়
const LIVE_SQL: &str = r#"
SELECT id, title, team_a, team_b, sport::text, league, status::text, score_a, score_b, overs, logo_a, logo_b,
       to_char(start_time, 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'), to_char(synced_at, 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'),
       COALESCE(provider, '') <> '' AND (synced_at IS NULL OR EXTRACT(EPOCH FROM (NOW() AT TIME ZONE 'UTC') - synced_at)::float8 * 1000 > $1)
  FROM (
    SELECT *, row_number() OVER (PARTITION BY sport ORDER BY CASE WHEN status = 'live' THEN 0 ELSE 1 END, start_time ASC NULLS LAST, id DESC) AS rn
      FROM matches
  ) ranked
 WHERE rn <= 100
 ORDER BY CASE WHEN status = 'live' THEN 0 ELSE 1 END, start_time ASC NULLS LAST, id DESC"#;

/// routes/matches.js formatMatch
fn game(r: &tokio_postgres::Row) -> Option<Value> {
    let text = |i: usize| r.try_get::<_, Option<String>>(i).noted();
    let filled = |i: usize| text(i).map(|v| v.filter(|s| !s.is_empty()));
    let (home, away) = (filled(2)?.unwrap_or_else(|| "Team A".into()), filled(3)?.unwrap_or_else(|| "Team B".into()));
    let mut m = Map::new();
    let mut put = |k: &str, v: Value| m.insert(k.into(), v);
    put("id", r.try_get::<_, i32>(0).noted()?.into());
    put("sport", text(4)?.into());
    put("league", filled(5)?.into());
    put("name", filled(1)?.into());
    put("teams", json!([home, away]));
    put("homeTeam", home.into());
    put("awayTeam", away.into());
    put("homeScore", text(7)?.into());
    put("awayScore", text(8)?.into());
    put("overs", filled(9)?.into());
    put("status", filled(6)?.unwrap_or_else(|| "upcoming".into()).into());
    put("date", text(12)?.into());
    put("logoA", filled(10)?.into());
    put("logoB", filled(11)?.into());
    put("data_stale", r.try_get::<_, bool>(14).noted()?.into());
    put("synced_at", text(13)?.into());
    Some(Value::Object(m))
}

const ISO: &str = r#"'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"'"#;

async fn chat_status(user: i32, db: &Client) -> Option<Bytes> {
    let r = db.query_one("SELECT COALESCE(NULLIF(support_status, ''), 'ai')::text FROM users WHERE id = $1", &[&user]).await.noted()?;
    Some(json!({ "status": r.try_get::<_, String>(0).noted()? }).to_string().into())
}

/// routes/chat.js GET /history
async fn chat_history(user: i32, db: &Client) -> Option<Bytes> {
    let sql = format!(
        "SELECT id, sender_id, receiver_id, message, is_admin, is_read, is_bot, file_url, file_type::text, to_char(created_at, {ISO})
           FROM (SELECT * FROM chat_messages WHERE sender_id = $1 OR receiver_id = $1 ORDER BY created_at DESC LIMIT 500) t ORDER BY created_at ASC"
    );
    let rows = db.query(&sql, &[&user]).await.noted()?;
    let list = rows
        .iter()
        .map(|r| {
            let (n, text, flag) = (|i: usize| r.try_get::<_, Option<i32>>(i).noted(), |i: usize| r.try_get::<_, Option<String>>(i).noted(), |i: usize| r.try_get::<_, Option<bool>>(i).noted());
            Some(json!({ "id": n(0)?, "sender_id": n(1)?, "receiver_id": n(2)?, "message": text(3)?, "is_admin": flag(4)?, "is_read": flag(5)?, "is_bot": flag(6)?, "file_url": text(7)?, "file_type": text(8)?, "created_at": text(9)? }))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Value::Array(list).to_string().into())
}

/// services/paymentMethods.js listActivePublic
async fn deposit_methods(db: &Client) -> Option<Bytes> {
    let rows = db
        .query("SELECT id, method::text, account_number::text, NULLIF(account_name, '')::text, COALESCE(NULLIF(account_type, ''), 'personal')::text FROM payment_methods WHERE status = 'active' AND deleted_at IS NULL ORDER BY account_type ASC, payment_methods.method ASC, id ASC", &[])
        .await
        .noted()?;
    let text = |r: &tokio_postgres::Row, i: usize| r.try_get::<_, Option<String>>(i).noted();
    let list = rows
        .iter()
        .map(|r| Some(json!({ "id": r.try_get::<_, i32>(0).noted()?, "method": text(r, 1)?, "accountNumber": text(r, 2)?, "accountName": text(r, 3)?, "accountType": text(r, 4)? })))
        .collect::<Option<Vec<_>>>()?;
    Some(json!({ "success": true, "methods": list }).to_string().into())
}

/// services/turnover.js canWithdraw (শুধু দেখা, মেয়াদ শেষের বোনাস কাটা হয় না)
async fn turnover_status(user: i32, db: &Client) -> Option<Bytes> {
    let l = turnover_lock(user, db).await?;
    Some(json!({ "success": true, "allowed": l["allowed"], "pending": l["pending"], "summary": l["summary"] }).to_string().into())
}
pub async fn turnover_lock(user: i32, db: &Client) -> Option<Value> {
    let sql = format!(
        "SELECT id, deposit_id, source::text, deposit_amount::text, bonus_amount::text, multiplier::text, to_char(expires_at AT TIME ZONE 'UTC', {ISO}), required::text, sports_done::text, casino_done::text
           FROM deposit_turnovers WHERE user_id = $1 AND status = 'active' AND (expires_at IS NULL OR expires_at > NOW()) ORDER BY created_at ASC, deposit_turnovers.id ASC"
    );
    let rows = db.query(&sql, &[&user]).await.noted()?;
    let (mut required, mut completed, mut sports, mut casino) = (0.0, 0.0, 0.0, 0.0);
    let mut items = Vec::new();
    for r in &rows {
        let n = |i: usize| rewards::numeric(r, i);
        let (need, s, c) = (n(7)?, n(8)?, n(9)?);
        let done = s + c;
        let left = number((need - done).max(0.0))?;
        items.push(json!({
            "id": r.try_get::<_, i32>(0).noted()?, "depositId": r.try_get::<_, Option<i32>>(1).noted()?, "type": r.try_get::<_, String>(2).noted()?, "depositAmount": number(n(3)?)?, "bonusAmount": number(n(4)?)?,
            "multiplier": number(n(5)?)?, "expiresAt": r.try_get::<_, Option<String>>(6).noted()?, "required": number(need)?, "completed": number(done)?, "remaining": left,
            "percent": number(money::money_turnover_percent(done, need))?, "sportsDone": number(s)?, "casinoDone": number(c)?, "sportsLeft": left, "casinoLeft": 0
        }));
        required += need;
        completed += done;
        sports += s;
        casino += c;
    }
    let summary = json!({
        "items": items, "required": number(required)?, "completed": number(completed)?, "remaining": number((required - completed).max(0.0))?, "percent": number(money::money_turnover_percent(completed, required))?,
        "sportsDone": number(sports)?, "casinoDone": number(casino)?
    });
    Some(json!({ "allowed": rows.is_empty(), "pending": items, "summary": summary }))
}

/// routes/games.js GET /api/recent-wins: নামের শুধু শেষ ৩ অক্ষর বের হয়
async fn recent_wins(db: &Client) -> Option<Bytes> {
    let rows = crate::db::within(db, "public", async { db
        .query(
            "SELECT u.username::text, ct.amount::text, ct.description FROM coin_transactions ct JOIN users u ON u.id = ct.user_id
              WHERE ct.type = 'game_play' AND ct.amount > 0 ORDER BY ct.created_at DESC LIMIT 10",
            &[],
        )
        .await
        .noted() })
        .await?;
    let wins = rows
        .iter()
        .map(|r| {
            let name = r.try_get::<_, Option<String>>(0).noted()?.unwrap_or_default();
            // slice(-3) UTF-16 একক গোনে; BMP-র বাইরের অক্ষর থাকলে Node
            if name.chars().any(|c| c.len_utf16() > 1) {
                return None;
            }
            let tail: String = name.chars().skip(name.chars().count().saturating_sub(3)).collect();
            let game = r.try_get::<_, Option<String>>(2).noted()?.filter(|d| !d.is_empty()).unwrap_or_else(|| "Game".into());
            Some(json!({ "user": format!("******{tail}"), "game": game, "amount": number(r.try_get::<_, String>(1).noted()?.parse().ok()?)? }))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(json!({ "success": true, "wins": wins }).to_string().into())
}

/// $1 = ব্যবসায়িক টাইমজোন
const TOURNAMENT: &str = "t.id, COALESCE(t.name, 'টুর্নামেন্ট'), t.sport::text, COALESCE(t.entry_fee, 0), COALESCE(t.prize_pool, 0), COALESCE(t.max_participants, 0), t.status::text,
    CASE WHEN t.end_date IS NULL THEN NULL ELSE GREATEST(0, EXTRACT(EPOCH FROM (t.end_date - (now() AT TIME ZONE $1::text))))::int END";
fn tournament(r: &tokio_postgres::Row, joined: Option<bool>) -> Option<Value> {
    let int = |i: usize| r.try_get::<_, i32>(i).noted();
    let mut t = json!({
        "id": int(0)?, "name": r.try_get::<_, String>(1).noted()?, "sport": r.try_get::<_, Option<String>>(2).noted()?, "entryFee": int(3)?, "prizePool": int(4)?,
        "max": int(5)?, "status": r.try_get::<_, Option<String>>(6).noted()?, "participants": int(8)?
    });
    if let Some(j) = joined {
        t["joined"] = j.into();
    }
    t["secondsLeft"] = r.try_get::<_, Option<i32>>(7).noted()?.into();
    Some(t)
}

/// services/vip.js getVipStatus; লেভেলের সীমা ডাটাবেস থেকে
async fn vip(user: i32, db: &Client) -> Option<Bytes> {
    let u = db.query_one("SELECT COALESCE(total_turnover, 0)::text, COALESCE(vip_level, 0) FROM users WHERE id = $1", &[&user]).await.noted()?;
    let (turnover, level): (f64, i32) = (u.try_get::<_, String>(0).noted()?.parse().ok()?, u.try_get(1).noted()?);
    let rows = db.query("SELECT level, name::text, min_turnover::text FROM vip_levels ORDER BY level ASC", &[]).await.noted()?;
    let levels = rows.iter().map(|r| Some((r.try_get::<_, i32>(0).noted()?, r.try_get::<_, String>(1).noted()?, r.try_get::<_, String>(2).noted()?.parse::<f64>().ok()?))).collect::<Option<Vec<_>>>()?;
    let current = levels.iter().find(|l| l.0 == level).or(levels.first())?;
    let next = levels.iter().find(|l| Some(l.0) == level.checked_add(1));
    let (mut progress, mut to_next) = (1000.0, 0.0);
    if let Some(next) = next {
        let (span, done) = (next.2 - current.2, turnover - current.2);
        progress = if span > 0.0 { (done / span * 1000.0).floor().min(1000.0) } else { 0.0 };
        to_next = (next.2 - turnover).max(0.0);
    }
    Some(
        json!({
            "success": true, "progress": number(progress)?, "totalTurnover": number(turnover)?, "toNext": number(to_next)?, "level": level,
            "currentName": current.1, "nextName": next.map(|l| &l.1), "isMax": next.is_none()
        })
        .to_string()
        .into(),
    )
}

/// services/announcements.js getActiveForUser(user, 'scrolling')
async fn ticker(user: Option<&User>, english: bool, db: &Client) -> Option<Bytes> {
    let role = user.map(|u| if u.role.is_empty() { "user" } else { &u.role });
    let rows = db
        .query(
            "SELECT id, message_bn::text, message_en::text FROM announcements
              WHERE type = 'scrolling' AND active = true AND starts_at <= NOW() AND (expires_at IS NULL OR expires_at > NOW())
                AND (target_type = 'all' OR (target_type = 'role' AND target_role = $1::text) OR (target_type = 'user' AND target_user_id = $2::int))
              ORDER BY created_at DESC",
            &[&role, &user.map(|u| u.id)],
        )
        .await
        .noted()?;
    let notices = rows
        .iter()
        .map(|r| {
            let (bn, en): (Option<String>, Option<String>) = (r.try_get(1).noted()?, r.try_get(2).noted()?);
            let message = en.filter(|e| english && !e.is_empty()).or(bn);
            Some(json!({ "id": r.try_get::<_, i32>(0).noted()?, "message": message }))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(json!({ "notices": notices }).to_string().into())
}

/// services/notify.js getBadgeCounts
async fn badges(user: i32, db: &Client) -> Option<Bytes> {
    let r = db
        .query_one(
            "SELECT COUNT(*) FILTER (WHERE category = 'reward'), COUNT(*) FILTER (WHERE category = 'mission'), COUNT(*),
                    (SELECT COUNT(*) FROM chat_messages WHERE receiver_id = $1 AND is_admin = true AND is_read = false)
               FROM notifications WHERE user_id = $1 AND is_read = false",
            &[&user],
        )
        .await
        .noted()?;
    let n = |i: usize| r.try_get::<_, i64>(i).noted();
    let (reward, mission, inbox, message) = (n(0)?, n(1)?, n(2)?, n(3)?);
    Some(json!({ "reward": reward, "mission": mission, "message": message, "inbox": inbox, "total": reward + mission + message }).to_string().into())
}

/// Rust-এর কেউ এই ঠিকানা চেনে কি না
#[cfg(test)]
pub fn known(method: &str, p: &str) -> bool {
    use crate::*;
    if method == "get" {
        return Route::find(p).is_some() || pages::known(p) || admin::find(p).is_some() || panel::find(p).is_some() || watch::find(p).is_some() || moves::seek(p).is_some() || portal::find(true, p).is_some() || play::find(p).is_some() || wallets::find(true, p).is_some()
            || p.starts_with("/verify-email/") || p.starts_with("/lang/") || p.starts_with("/api/v1/") || matches!(p, "/robots.txt" | "/sitemap.xml" | "/service-worker.js" | "/bonus" | "/app/download" | "/app/bet420.apk" | "/admin/login" | "/admin/login/2fa" | "/admin/2fa/mandatory-setup" | "/logout" | "/auth/google" | "/auth/google/callback");
    }
    seamless::Door::find(p).is_some() || ewallet::named(p).is_some() || desk::find(p).or_else(|| cash::find(p)).or_else(|| judge::find(p)).or_else(|| shelf::find(p)).or_else(|| till::find(p)).or_else(|| words::find(p)).or_else(|| tele::find(p)).or_else(|| keep::find(p)).or_else(|| houses::find(p)).or_else(|| moves::find(p)).is_some()
        || bits::find(p).is_some() || play::find(p).is_some() || wallets::find(false, p).is_some() || entry::find(p).is_some() || portal::find(false, p).is_some() || edit::Edit::find(p).is_some() || chores::Chore::find(p).is_some() || recover::find(p).is_some() || gateway::Return::find(p).is_some()
        || settle::find(p).is_some() || Review::find(p).is_some() || Pay::find(p).is_some() || Claim::find(p).is_some() || (p.starts_with("/matches/") && p.ends_with("/bet")) || bot::PATHS.contains(&p)
        || matches!(p, "/accumulator/place" | "/login" | "/register" | "/forgot-password" | "/logout" | "/forgot-password/message") || p == gateway::PATH || ledger::Call::find(p).is_some()
}
