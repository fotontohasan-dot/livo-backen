//! গেমের ওয়ালেট নিয়ে সদস্যের JSON রুট: /api/live-casino/* আর /api/db-gaming/* (routes/liveCasinoRoutes.js, routes/dbGaming.js)।
//! টাকা নড়ার কাজ শুরু হলে উত্তর সবসময় এখান থেকেই যায়, আর ব্রাউজার চলে গেলেও কাজটা শেষ হয়।
use hyper::http::request::Parts;
use hyper::{Response, StatusCode};
use livo_core::js;
use serde_json::{json, Value};
use std::net::IpAddr;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use crate::accounts::unescape;
use crate::admin::stamps;
use crate::assets::accepted;
use crate::dbg::{self, cut, Done, Oops};
use crate::dock::{self, Seat, SORRY};
use crate::limits::{Counter, Limit, Who, API, GUEST, USER};
use crate::news;
use crate::pg::{first, rows};
use crate::play::Vendor;
use crate::purse::{is_open, num, House, Moved, Open, Purse};
use crate::reads::{broken, standing, Reads, Reply};
use crate::Body;

const LIVE: &str = "/api/live-casino/";
const GAMING: &str = "/api/db-gaming/";
const ARRIVALS: Limit = Limit { max: 20, window: Duration::from_secs(60) };

fn per_minute(k: &str) -> u32 {
    std::env::var(k).ok().and_then(|v| v.trim().parse().ok()).filter(|n| *n > 0).unwrap_or(12)
}
static MONEY: LazyLock<[Limit; 2]> = LazyLock::new(|| ["LIVE_MONEY_RATE_PER_MIN", "DB_GAMING_MONEY_RATE_PER_MIN"].map(|k| Limit { max: per_minute(k), window: Duration::from_secs(60) }));
static CAME: LazyLock<Counter> = LazyLock::new(Counter::default);

#[derive(Clone, PartialEq, Debug)]
pub struct Ask {
    live: bool,
    /// db-gaming-এ একটাই প্রোভাইডার হলে
    provider: Option<String>,
    what: String,
}
pub fn find(get: bool, path: &str) -> Option<Ask> {
    if let Some(what) = path.strip_prefix(LIVE) {
        let known: &[&str] = if get { &["status", "balance", "transfers", "bets"] } else { &["try-play", "launch", "fast-launch", "deposit", "withdraw", "exit", "arrived", "sweep"] };
        let one = get && what.strip_prefix("transfers/").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_alphanumeric()));
        return (known.contains(&what) || one).then(|| Ask { live: true, provider: None, what: what.into() });
    }
    let what = path.strip_prefix(GAMING)?;
    let known: &[&str] = if get { &["providers", "balance", "transfers"] } else { &["sweep", "arrived"] };
    if known.contains(&what) {
        return Some(Ask { live: false, provider: None, what: what.into() });
    }
    let (p, what) = what.split_once('/')?;
    let good = !get && matches!(what, "launch" | "sweep") && p != "admin" && !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    good.then(|| Ask { live: false, provider: Some(p.into()), what: what.into() })
}

/// উত্তর: (অবস্থা, JSON)
type Said = (u16, Value);
fn status_of(row: &Value) -> u16 {
    // ২০২: নেওয়া হয়েছে, ফল এখনো যাচাই হচ্ছে
    if is_open(row) { 202 } else { 200 }
}
fn idem(given: &str, body: &Value) -> Done<Option<String>> {
    let k = if given.is_empty() { Some(&body["idempotencyKey"]).filter(|v| js::truthy(v)).map(js::string).unwrap_or_default() } else { given.into() };
    if k.is_empty() {
        return Ok(None);
    }
    let k = js::trim(&k).to_string();
    let good = (8..=100).contains(&k.len()) && k.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-:.".contains(&b));
    if good { Ok(Some(k)) } else { Err(Oops::User(400, "BAD_IDEMPOTENCY_KEY", "Invalid Idempotency-Key.".into())) }
}
/// ভুলের উত্তর; প্রোভাইডার বা নেটওয়ার্কের সমস্যা মালিককেও
pub fn sorry(e: Oops, live: bool, path: &str) -> Said {
    let opening = path.contains("launch");
    match e {
        Oops::User(status, code, text) => (status, json!({ "success": false, "code": code, "error": text })),
        Oops::Db if live => (500, json!({ "success": false, "code": "INTERNAL", "error": SORRY })),
        Oops::Db => (500, json!({ "success": false, "code": "SERVER_ERROR", "error": "Something went wrong. Please try again." })),
        Oops::Api(r) if live => {
            let (c, _) = dock::describe(&r.code);
            let shown = if c.shown.is_empty() { SORRY } else { c.shown };
            if !r.moved.is_null() {
                return (c.http, json!({ "success": false, "code": r.code, "error": shown, "transfer": r.moved }));
            }
            if !matches!(c.kind, "account" | "finance" | "param" | "rate_limit") {
                let text = cut(&format!("{} {}", r.code, r.said.as_deref().unwrap_or(&r.full)), 200);
                news::game(if opening { "launch_failed" } else { "api_error" }, "db-live", json!({ "path": path, "method": r.op, "error": text }));
            }
            let mut v = json!({ "success": false, "code": r.code, "error": shown });
            if c.action == "maintenance" {
                v["maintenance"] = true.into();
            }
            (c.http, v)
        }
        Oops::Api(r) => {
            eprintln!("[db-gaming] {}", r.full);
            let provider = dbg::IDS.iter().find(|id| r.full.starts_with(*id)).copied().unwrap_or("db-gaming");
            news::game(if matches!(r.op, "login" | "register") { "launch_failed" } else { "api_error" }, provider, json!({ "op": r.op, "error": js::trim(&format!("{} {}", r.code, r.said.as_deref().unwrap_or(""))) }));
            (502, json!({ "success": false, "code": "PROVIDER_ERROR", "error": "The game provider is not answering right now. Please try again shortly." }))
        }
    }
}

/// রক্ষণাবেক্ষণ চলছে কি না; এক মিনিট মনে রাখা হয়
async fn maintenance(c: &dock::Config, jobs: &Arc<crate::db::Db>) -> bool {
    static KEPT: Mutex<Option<(Instant, bool)>> = Mutex::new(None);
    if let Some((_, on)) = KEPT.lock().ok().and_then(|k| k.filter(|(at, _)| at.elapsed() < Duration::from_secs(60))) {
        return on;
    }
    let on = match c.call(jobs, "checkMaintaince", &[]).await {
        Ok((d, _)) => {
            let flag = if d.is_object() { ["maintaince", "maintenance", "status", "isMaintenance"].iter().map(|k| &d[*k]).find(|v| !v.is_null()).cloned().unwrap_or_default() } else { d };
            matches!(js::string(&flag).to_lowercase().as_str(), "1" | "true" | "yes")
        }
        Err(e) => e.code() == "97779",
    };
    if let Ok(mut k) = KEPT.lock() {
        *k = Some((Instant::now(), on));
    }
    on
}

/// একটা অনুরোধের সব, কাজটা আলাদা করে চালানোর জন্য
struct Job {
    ask: Ask,
    user: i32,
    body: Value,
    key: String,
    lang: String,
    agent: String,
    ip: String,
    mobile: bool,
    houses: Vec<House>,
    db: Arc<crate::db::Db>,
    jobs: Arc<crate::db::Db>,
}
impl Job {
    fn purse(&self, h: House) -> Purse {
        Purse { db: self.db.clone(), jobs: self.jobs.clone(), house: Arc::new(h) }
    }
    fn seat(&self) -> Done<Seat> {
        let id = |k: &str| Some(&self.body[k]).filter(|v| !v.is_null() && **v != "").map(|v| cut(&js::string(v), 50));
        let (table, kind) = (id("tableId"), id("gameTypeId"));
        if table.is_some() && kind.is_some() {
            return Err(Oops::User(400, "TABLE_AND_GAME_TYPE", "Send either tableId or gameTypeId, not both.".into()));
        }
        Ok(Seat { device: Seat::device(self.mobile), kind: kind.map_or(Value::Null, |k| js::num(js::number(&k))), table: table.into(), ip: self.ip.clone() })
    }
    fn moved(p: &Purse, m: &Moved) -> Said {
        (status_of(&m.row), json!({ "success": true, "duplicate": m.twice, "transfer": p.house.shown(&m.row) }))
    }
    async fn run(mut self) -> Done<Said> {
        let houses = std::mem::take(&mut self.houses);
        if self.ask.live { self.live(houses).await } else { self.gaming(houses).await }
    }
    async fn live(&self, houses: Vec<House>) -> Done<Said> {
        let p = self.purse(houses.into_iter().next().ok_or(Oops::Db)?);
        let House::Live(c) = &*p.house else { return Err(Oops::Db) };
        let ok = |v: Value| Ok((200, v));
        match self.ask.what.as_str() {
            "try-play" => {
                let (d, _) = c.call(&self.jobs, "tryPlay", &[("lang", 1.into()), ("deviceType", js::num(Seat::device(self.mobile))), ("backurl", dock::text(&c.own_back))]).await?;
                let (link, token) = dock::link_of(&d);
                ok(json!({ "success": true, "url": link, "token": token }))
            }
            "launch" => {
                let seat = self.seat()?;
                let key = idem(&self.key, &self.body)?;
                let o = Open { game: "", mobile: self.mobile, ip: &self.ip, lang: &self.lang, agent: &self.agent, amount: &self.body["depositAmount"], key: key.as_deref(), seat };
                let (link, token, row) = p.launch(self.user, &o).await?;
                ok(json!({ "success": true, "url": link, "token": token, "transfer": row, "walletMode": if c.single { "single" } else { "transfer" } }))
            }
            "fast-launch" => {
                let seat = Seat { table: Value::Null, ..self.seat()? };
                let key = idem(&self.key, &self.body)?;
                let (link, token, row) = p.fast(self.user, &self.body["amount"], key.as_deref(), &seat).await?;
                let Some(link) = link else { return Ok((502, json!({ "success": false, "code": "NO_URL", "error": "Could not open the game. Please try again." }))) };
                ok(json!({ "success": true, "url": link, "token": token, "transfer": row }))
            }
            "deposit" => {
                if self.body.get("amount").is_none() {
                    return Err(Oops::User(400, "INVALID_AMOUNT", "amount is required.".into()));
                }
                let key = idem(&self.key, &self.body)?;
                let m = p.deposit(self.user, &self.body["amount"], key.as_deref(), "manual").await?;
                Ok(Job::moved(&p, &m))
            }
            "withdraw" => {
                let a = &self.body["amount"];
                let all = a.is_null() || *a == "" || *a == "all";
                let key = idem(&self.key, &self.body)?;
                let m = p.withdraw(self.user, if all { &Value::Null } else { a }, key.as_deref(), "manual").await?;
                if m.nothing {
                    return ok(json!({ "success": true, "nothingToWithdraw": true, "liveBalance": m.balance.map(js::num) }));
                }
                Ok(Job::moved(&p, &m))
            }
            "exit" => {
                if c.single || p.account(self.user).await?.is_none_or(|a| !a.created) {
                    return ok(json!({ "success": true, "nothingToWithdraw": true }));
                }
                let key = idem(&self.key, &self.body)?;
                let m = p.withdraw(self.user, &Value::Null, key.as_deref(), "exit").await?;
                if m.nothing {
                    return ok(json!({ "success": true, "nothingToWithdraw": true, "liveBalance": m.balance.map(js::num) }));
                }
                Ok((status_of(&m.row), json!({ "success": true, "transfer": p.house.shown(&m.row) })))
            }
            "arrived" => {
                let mut v = json!({ "success": true, "provider": "db-live" });
                merge(&mut v, arrived(p, self.user).await);
                ok(v)
            }
            // sweep
            _ => {
                if c.single {
                    return ok(json!({ "success": true, "walletMode": "single", "swept": 0 }));
                }
                if p.account(self.user).await?.is_none_or(|a| !a.created) {
                    return ok(json!({ "success": true, "swept": 0 }));
                }
                if p.open_bet(self.user).await? {
                    return Err(Oops::User(409, "OPEN_BETS", "You have an open bet at the table. The balance can be returned after it settles.".into()));
                }
                let m = p.withdraw(self.user, &Value::Null, None, "exit").await?;
                if m.nothing {
                    return ok(json!({ "success": true, "swept": 0 }));
                }
                let swept = if m.row["status"] == "success" { js::num(num(&m.row["amount"])) } else { 0.into() };
                Ok((status_of(&m.row), json!({ "success": true, "swept": swept, "transfer": p.house.shown(&m.row) })))
            }
        }
    }
    async fn gaming(&self, houses: Vec<House>) -> Done<Said> {
        let unknown = || Oops::User(404, "UNKNOWN_PROVIDER", "Unknown game provider.".into());
        let off = || Oops::User(503, "NOT_CONFIGURED", "This game is not available right now.".into());
        match (self.ask.provider.as_deref(), self.ask.what.as_str()) {
            (Some(id), what) => {
                let h = houses.into_iter().find(|h| h.id() == id).ok_or_else(unknown)?;
                if !h.ready() {
                    return Err(off());
                }
                let House::Dbg(c) = &h else { return Err(unknown()) };
                let mode = if c.iframe { "iframe" } else { "redirect" };
                let p = self.purse(h);
                if what == "sweep" {
                    let v = sweep(&p, self.user).await?;
                    let status = if v["transfer"].is_null() { 200 } else { status_of(&v["transfer"]) };
                    let mut out = json!({ "success": true });
                    merge(&mut out, v);
                    return Ok((status, out));
                }
                let game = Some(&self.body["gameId"]).filter(|g| js::truthy(g)).map(|g| cut(&js::string(g), 100)).unwrap_or_default();
                let key = idem(&self.key, &self.body)?;
                // null পাঠানো মানে "কিছু না", না পাঠানো মানে "পুরোটা"
                let amount = if self.body.get("depositAmount").is_some_and(Value::is_null) { json!(0) } else { self.body["depositAmount"].clone() };
                let o = Open { game: &game, mobile: self.mobile, ip: &self.ip, lang: &self.lang, agent: &self.agent, amount: &amount, key: key.as_deref(), seat: Seat::default() };
                let (link, _, row) = p.launch(self.user, &o).await?;
                Ok((200, json!({ "success": true, "url": link, "transfer": row, "launchMode": mode })))
            }
            (None, "arrived") => {
                let wanted = Some(&self.body["provider"]).filter(|v| js::truthy(v)).map(js::string);
                if wanted.as_ref().is_some_and(|w| dbg::def(w).is_none()) {
                    return Err(unknown());
                }
                let list = houses.into_iter().filter(|h| wanted.as_deref().map_or_else(|| h.ready(), |w| h.id() == w));
                let all = futures_util::future::join_all(list.map(|h| async {
                    let mut v = json!({ "provider": h.id() });
                    merge(&mut v, arrived(self.purse(h), self.user).await);
                    v
                }));
                Ok((200, json!({ "success": true, "results": all.await })))
            }
            _ => {
                let mut results = Vec::new();
                for h in houses.into_iter().filter(|h| h.ready() && h.moves()) {
                    let (id, p) = (h.id(), self.purse(h));
                    if p.account(self.user).await?.is_none_or(|a| !a.created) {
                        continue;
                    }
                    results.push(match sweep(&p, self.user).await {
                        Ok(v) => v,
                        Err(e) => json!({ "provider": id, "swept": 0, "error": if e.code().is_empty() { "ERROR" } else { e.code() } }),
                    });
                }
                let total: f64 = results.iter().filter_map(|r| r["swept"].as_f64()).fold(0.0, |a: f64, b| a + b);
                Ok((200, json!({ "success": true, "swept": js::num(total), "results": results })))
            }
        }
    }
}
fn merge(into: &mut Value, more: Value) {
    if let (Some(a), Value::Object(b)) = (into.as_object_mut(), more) {
        a.extend(b);
    }
}
async fn sweep(p: &Purse, user: i32) -> Done<Value> {
    let none = json!({ "provider": p.house.id(), "swept": 0, "transfer": null });
    if !p.house.moves() {
        return Ok(none);
    }
    if p.open_bet(user).await? {
        return Err(Oops::User(409, "OPEN_BETS", "You have an open bet in this game. The balance can be returned after it settles.".into()));
    }
    let m = p.withdraw(user, &Value::Null, None, "exit").await?;
    if m.nothing || m.row.is_null() {
        return Ok(none);
    }
    let swept = if m.row["status"] == "success" { js::num(num(&m.row["amount"])) } else { 0.into() };
    Ok(json!({ "provider": p.house.id(), "swept": swept, "transfer": p.house.shown(&m.row) }))
}
/// সর্বোচ্চ ২ সেকেন্ডে উত্তর; কাজ লম্বা হলে পেছনে চলে
async fn arrived(p: Purse, user: i32) -> Value {
    let id = p.house.id();
    let work = tokio::spawn(async move {
        p.arrived(user).await.unwrap_or_else(|e| {
            eprintln!("{}", json!({ "svc": "game-balance-return", "event": "arrival-failed", "provider": id, "error": e.line() }));
            json!({ "state": "failed" })
        })
    });
    match tokio::time::timeout(Duration::from_secs(2), work).await {
        Ok(Ok(v)) => v,
        Ok(Err(_)) => json!({ "state": "failed" }),
        Err(_) => json!({ "state": "checking" }),
    }
}

type Came = std::collections::HashMap<i32, (Instant, Option<f64>)>;
static BACK: LazyLock<Arc<Mutex<Came>>> = LazyLock::new(Default::default);
impl Reads {
    /// লাইভ গেম থেকে সাইটে ফিরেছে: পেছনে টাকা ফেরানো শুরু হয়, পাতা অপেক্ষা করে না (middleware/liveCasinoAutoSweep.js)
    pub async fn came_back(&self, s: &crate::session::Session, db: &tokio_postgres::Client) {
        let (Some(at), Some(user)) = (s.launched, s.user.as_ref().map(|u| u.id)) else { return };
        let done = {
            let Ok(mut back) = BACK.lock() else { return };
            let last = back.get(&user).copied();
            let done = last.and_then(|(_, d)| d).is_some_and(|d| d > at);
            if !done {
                if last.is_some_and(|(seen, _)| seen.elapsed() < Duration::from_secs(20)) {
                    return;
                }
                back.retain(|_, (seen, _)| seen.elapsed() < Duration::from_secs(3600));
                back.insert(user, (Instant::now(), None));
            }
            done
        };
        if done {
            self.sessions.note(s, &json!({ "liveLaunchAt": null }), db).await;
            return;
        }
        let Some(Vendor::House(h)) = Vendor::read(db, "db-live", self.public_url.as_deref().unwrap_or("")).await else { return };
        let p = Purse { db: self.db.clone(), jobs: self.jobs.clone(), house: Arc::new(h) };
        tokio::spawn(async move {
            let state = p.arrived(user).await.map(|v| v["state"].clone()).unwrap_or_default();
            if matches!(state.as_str(), Some("done" | "idle" | "returned")) {
                if let Ok(mut b) = BACK.lock() {
                    b.insert(user, (Instant::now(), Some(crate::session::now_ms())));
                }
            }
        });
    }

    /// body থাকলে POST
    pub async fn wallets(&self, ask: Ask, req: &Parts, body: Option<&[u8]>, ip: IpAddr) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let path = req.uri.path();
        let query = crate::admin::query(req.uri.query());
        let origin = self.same_origin(h)?;
        let encoding = accepted(h)?;
        let conn = self.db.get().await?;
        let session = self.sessions.load(h, &conn).await?;
        let user = session.as_ref().and_then(|s| s.user.clone());
        let open = matches!(ask.what.as_str(), "status" | "providers");
        (user.is_some() || open).then_some(())?;
        if let Some(u) = &user {
            if open { crate::reads::anyone(u, &conn).await? } else { standing(u, &conn).await? };
        }
        (!self.switches(&conn).await?.maintenance).then_some(())?;
        let given = match body {
            None => json!({}),
            Some(b) => {
                let kind = text("content-type")?;
                let read = || {
                    let v: Value = match kind.split(';').next()?.trim() {
                        "application/json" => serde_json::from_slice(b).ok()?,
                        "" if b.is_empty() => json!({}),
                        "application/x-www-form-urlencoded" => {
                            let mut m = serde_json::Map::new();
                            for pair in std::str::from_utf8(b).ok()?.split('&').filter(|p| !p.is_empty()) {
                                let (k, v) = pair.split_once('=')?;
                                (!k.contains(['%', '[']) && m.insert(k.into(), unescape(v)?.into()).is_none()).then_some(())?;
                            }
                            m.into()
                        }
                        _ => return None,
                    };
                    let plain = |v: &Value| matches!(v, Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_));
                    v.as_object()?.values().all(plain).then_some(v)
                };
                // তালিকা বা বস্তু পাঠানো অনুরোধ নেওয়া হয় না
                let Some(v) = read() else {
                    let who = user.as_ref().map_or_else(|| Who::ip(ip), |u| Who::User(u.id));
                    let v = json!({ "success": false, "code": "BAD_REQUEST", "error": "Invalid request." });
                    return self.reply(h, Reply { status: StatusCode::BAD_REQUEST, origin, ..Reply::json(v.to_string().into()) }, encoding, session.as_ref(), (&API, self.api.hit(who, &API)?));
                };
                let token = v["_csrf"].as_str().filter(|t| !t.is_empty()).unwrap_or(text("x-csrf-token")?);
                self.sessions.csrf_ok(session.as_ref()?, token).then_some(())?;
                v
            }
        };
        let (general, who) = user.as_ref().map_or((&GUEST, Who::ip(ip)), |u| (&USER, Who::User(u.id)));
        self.general.hit(who.clone(), general)?;
        let mut quota: (&Limit, (u32, u64)) = (&API, self.api.hit(who.clone(), &API)?);
        let site = self.public_url.clone().unwrap_or_else(|| if self.production { String::new() } else { "http://localhost:3000".into() });
        // কোন প্রোভাইডারের কনফিগ লাগবে
        let mut houses = Vec::new();
        for id in if ask.live { &["db-live"][..] } else { &dbg::IDS[..] } {
            let Vendor::House(h) = Vendor::read(&conn, id, &site).await? else { return None };
            houses.push(h);
        }
        // উত্তরের ঘরের তালিকা যে নামে রাখা
        let listed = {
            let what = if ask.what.starts_with("transfers/") { "transfers/:transferNo" } else { &ask.what };
            let front = if ask.live { LIVE.to_string() } else if ask.provider.is_some() { format!("{GAMING}:provider/") } else { GAMING.into() };
            format!("{} {front}{what}", if body.is_some() { "POST" } else { "GET" })
        };
        let send = async |said: Said, quota: (&Limit, (u32, u64)), marks: bool| -> Option<Response<Body>> {
            let (status, mut v) = said;
            crate::fields::only("routes", &listed, &mut v);
            stamps(&mut v);
            if let Some(s) = &session {
                match self.db.get().await {
                    Some(c) if marks => self.sessions.note(s, &json!({ "liveLaunchAt": js::num(crate::session::now_ms()) }), &c).await,
                    Some(c) => self.sessions.touch(s, &c).await,
                    None => None,
                };
            }
            let status = StatusCode::from_u16(status).ok()?;
            self.reply(h, Reply { status, origin, cache: body.is_none().then_some("no-store, private"), conditional: body.is_none() && status == StatusCode::OK, ..Reply::json(v.to_string().into()) }, encoding, session.as_ref(), quota)
        };
        if body.is_none() {
            let said = self.wallet_reads(&ask, user.as_ref().map(|u| u.id), &query, &conn, houses).await?;
            drop(conn);
            return send(said, quota, false).await;
        }
        let user = user?;
        drop(conn);

        // ---- POST: আগের ক্রমেই একেকটা দরজা ----
        if let Some(House::Live(c)) = houses.first() {
            let stop = |code: &str, text: &str| (503, json!({ "success": false, "code": code, "error": text }));
            if !c.ready() {
                return send(stop("NOT_CONFIGURED", "Live casino is not available."), quota, false).await;
            }
            if matches!(ask.what.as_str(), "try-play" | "launch" | "fast-launch" | "deposit") {
                if !c.lobby_on {
                    return send(stop("DISABLED", "Live casino is not available."), quota, false).await;
                }
                if maintenance(c, &self.jobs).await {
                    return send((503, json!({ "success": false, "code": "97779", "maintenance": true, "error": "Live casino is under maintenance. Please try again later." })), quota, false).await;
                }
            }
        }
        if ask.what != "try-play" {
            let n = usize::from(!ask.live);
            let limit = if ask.what == "arrived" { &ARRIVALS } else { &MONEY[n] };
            let count = if ask.what == "arrived" { CAME.count(who, limit) } else { crate::limits::exact(&*self.db.get().await?, ["rl:live_casino_money:u_", "rl:db_gaming_money:u_"][n], user.id, limit).await };
            match count? {
                Ok(q) => quota = (limit, q),
                Err(reset) => {
                    if ask.what != "arrived" {
                        news::limited(path, "POST", if ask.live { "live_casino_money" } else { "db_gaming_money" }, &ip.to_string(), user.id, text("user-agent")?);
                    }
                    let r = send((429, json!({ "success": false, "code": "RATE_LIMITED", "error": "Too many requests. Please slow down." })), (limit, (0, reset)), false).await;
                    return Some(r.unwrap_or_else(broken));
                }
            }
        }
        let agent = text("user-agent")?;
        let device = Some(&given["device"]).filter(|v| js::truthy(v)).map(js::string).or_else(|| query.get("device").cloned()).unwrap_or_default().to_lowercase();
        let mobile = if device.is_empty() || !ask.live { ["mobi", "android", "iphone", "ipad"].iter().any(|w| agent.to_lowercase().contains(w)) } else { device == "mobile" || device == "h5" };
        let live = ask.live;
        let moves = matches!(houses.first(), Some(h @ House::Live(_)) if h.moves());
        // fast-launch সবসময় চিহ্ন রাখে, launch শুধু ট্রান্সফার ওয়ালেটে
        let marks = ask.what == "fast-launch" || (ask.what == "launch" && live && moves);
        let job = Job {
            ask,
            user: user.id,
            body: given,
            key: text("idempotency-key")?.into(),
            lang: session.as_ref().and_then(|s| s.lang()).unwrap_or("").into(),
            agent: cut(agent, 300),
            ip: ip.to_string(),
            mobile,
            houses,
            db: self.db.clone(),
            jobs: self.jobs.clone(),
        };
        let done = tokio::spawn(job.run()).await.unwrap_or(Err(Oops::Db));
        let good = done.is_ok();
        let short = path.strip_prefix("/api/live-casino").or_else(|| path.strip_prefix("/api/db-gaming")).unwrap_or(path);
        let said = done.unwrap_or_else(|e| sorry(e, live, short));
        let marks = marks && good && said.0 == 200;
        Some(send(said, quota, marks).await.unwrap_or_else(broken))
    }

    async fn wallet_reads(&self, ask: &Ask, user: Option<i32>, query: &std::collections::HashMap<String, String>, db: &tokio_postgres::Client, houses: Vec<House>) -> Option<Said> {
        // পূর্ণ সংখ্যা ছাড়া অন্য কিছু এলে সাধারণ মান (আগে 500 হতো)
        let whole = |k: &str, usual: i64| query.get(k).and_then(|v| js::trim(v).parse::<i64>().ok()).filter(|n| (1..=1_000_000).contains(n)).unwrap_or(usual);
        let ok = |v: Value| Some((200, v));
        if ask.what == "providers" {
            let list: Vec<Value> = houses.iter().filter_map(|h| if let House::Dbg(c) = h { Some(json!({ "id": c.def.id, "label": c.def.label, "category": c.def.category, "enabled": c.ready() })) } else { None }).collect();
            return ok(json!({ "success": true, "providers": list }));
        }
        let purse = |h: House| Purse { db: self.db.clone(), jobs: self.jobs.clone(), house: Arc::new(h) };
        if !ask.live {
            let user = user?;
            if ask.what == "transfers" {
                let list = rows(db, "SELECT provider, id, transfer_no, direction, amount, status, provider_code, created_at, resolved_at FROM dbg_transfers WHERE user_id = $1 ORDER BY created_at DESC LIMIT $2", &[&user, &whole("limit", 20).min(100)]).await?;
                let h = houses.first()?;
                return ok(json!({ "success": true, "transfers": list.iter().map(|t| h.shown(t)).collect::<Vec<_>>() }));
            }
            // যে ক্রমে অ্যাকাউন্ট হয়েছে
            let order = rows(db, "SELECT provider FROM dbg_accounts WHERE user_id = $1 AND provider_created", &[&user]).await?;
            let mut houses = houses;
            houses.sort_by_key(|h| order.iter().position(|r| r["provider"] == h.id()).unwrap_or(usize::MAX));
            let mut list = Vec::new();
            for h in houses.into_iter().filter(|h| h.ready() && !matches!(h, House::Dbg(c) if c.single)) {
                let (id, p) = (h.id(), purse(h));
                let Some(a) = p.account(user).await.ok()?.filter(|a| a.created) else { continue };
                let (n, bad) = p.balance(&a).await;
                let mut v = json!({ "provider": id, "balance": n.map(js::num) });
                if bad.is_some() {
                    v["stale"] = true.into();
                }
                list.push(v);
            }
            let pending = rows(db, "SELECT provider, direction, COALESCE(SUM(amount),0)::float AS amount FROM dbg_transfers WHERE user_id = $1 AND status IN ('pending','unknown','manual_review') GROUP BY provider, direction", &[&user]).await?;
            return ok(json!({ "success": true, "providers": list, "pending": pending }));
        }
        let h = houses.into_iter().next()?;
        let House::Live(c) = &h else { return None };
        if ask.what == "status" {
            if !c.ready() {
                return ok(json!({ "success": true, "configured": false, "maintenance": false }));
            }
            return ok(json!({ "success": true, "configured": true, "maintenance": maintenance(c, &self.jobs).await, "walletMode": if c.single { "single" } else { "transfer" } }));
        }
        let user = user?;
        const COLUMNS: &str = "id, transfer_no, direction, amount, status, provider_code, created_at, resolved_at";
        if let Some(no) = ask.what.strip_prefix("transfers/") {
            let t = first(db, &format!("SELECT {COLUMNS} FROM live_wallet_transfers WHERE user_id = $1 AND transfer_no = $2"), &[&user, &no]).await?;
            return if t.is_null() { Some((404, json!({ "success": false, "code": "NOT_FOUND", "error": "Transfer not found." }))) } else { ok(json!({ "success": true, "transfer": h.shown(&t) })) };
        }
        match ask.what.as_str() {
            "transfers" => {
                let list = rows(db, &format!("SELECT {COLUMNS} FROM live_wallet_transfers WHERE user_id = $1 ORDER BY created_at DESC LIMIT $2"), &[&user, &whole("limit", 20).min(100)]).await?;
                ok(json!({ "success": true, "transfers": list.iter().map(|t| h.shown(t)).collect::<Vec<_>>() }))
            }
            "bets" => {
                let (limit, page) = (whole("limit", 20).min(100), whole("page", 1));
                let list = rows(
                    db,
                    "SELECT bet_id, game_type_name, game_kind, table_code, round_no, bet_point, bet_amount, valid_bet_amount, net_amount, payout_amount, bet_status, is_settled, is_void, card_info, parsed_result, bet_time, settle_time
                       FROM live_bet_records WHERE user_id = $1 ORDER BY bet_time DESC NULLS LAST, id DESC LIMIT $2 OFFSET $3",
                    &[&user, &limit, &((page - 1) * limit)],
                )
                .await?;
                ok(json!({ "success": true, "page": page, "bets": list }))
            }
            _ => {
                if !c.ready() {
                    return Some((503, json!({ "success": false, "code": "NOT_CONFIGURED", "error": "Live casino is not available." })));
                }
                let main = first(db, "SELECT coins FROM users WHERE id = $1", &[&user]).await?;
                let p = purse(h);
                let a = p.account(user).await.ok()?.filter(|a| a.created);
                let wait = first(
                    db,
                    "SELECT COALESCE(SUM(amount) FILTER (WHERE direction = 'in'), 0) AS a, COALESCE(SUM(amount) FILTER (WHERE direction = 'out'), 0) AS b FROM live_wallet_transfers WHERE user_id = $1 AND status IN ('pending','unknown','manual_review')",
                    &[&user],
                )
                .await?;
                let mut v = json!({ "success": true, "main": js::num(main["coins"].as_str().map_or(0.0, js::number)), "live": null, "liveAccount": a.is_some(), "pendingIn": js::num(num(&wait["a"])), "pendingOut": js::num(num(&wait["b"])) });
                if !p.house.moves() {
                    v["walletMode"] = "single".into();
                    return ok(v);
                }
                let Some(a) = a else {
                    v["live"] = 0.into();
                    return ok(v);
                };
                let synced = first(db, "SELECT balance_synced_at FROM live_casino_accounts WHERE user_id = $1", &[&user]).await?;
                let (n, bad) = p.balance(&a).await;
                v["live"] = n.map(js::num).into();
                v["stale"] = bad.is_some().into();
                if let Some(e) = bad {
                    v["syncedAt"] = synced["balance_synced_at"].clone();
                    v["errorCode"] = Some(e.code()).filter(|c| !c.is_empty()).into();
                }
                ok(v)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes() {
        let f = |get, p: &str| find(get, p).map(|a| (a.live, a.provider, a.what));
        assert_eq!(f(false, "/api/db-gaming/db-esports/launch"), Some((false, Some("db-esports".into()), "launch".into())));
        assert_eq!(f(true, "/api/live-casino/transfers/LVI1"), Some((true, None, "transfers/LVI1".into())));
        assert!(f(true, "/api/live-casino/admin/transfers").is_none() && f(false, "/api/db-gaming/admin/sweep").is_none() && f(true, "/api/live-casino/launch").is_none());
    }
    #[test]
    fn keys() {
        assert_eq!(idem("", &json!({ "idempotencyKey": " abc-12345 " })).ok(), Some(Some("abc-12345".into())));
        assert!(idem("short", &json!({})).is_err() && idem("", &json!({})).is_ok_and(|k| k.is_none()));
    }
}
