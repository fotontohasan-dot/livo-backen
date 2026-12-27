//! খোলা পাতায় সাথে সাথে খবর ও সাপোর্ট চ্যাট (services/socket.js, services/notify.js): Socket.IO v4, শুধু WebSocket।
//!
//! কে কোন ঘরে (room) থাকবে সেটা সবসময় ডাটাবেস দেখে ঠিক হয়, পাতার পাঠানো id থেকে নয়। বাইরে যাওয়া প্রতিটা খবরের ঘর
//! config/responseSchemas.json-এর তালিকায় সীমাবদ্ধ। Node-এ যা এখনো ঘটে (খেলার ফিড) তার খবর ভেতরের একটা লাইনে এখানে আসে।
use futures_util::{SinkExt, StreamExt};
use hyper::header::{self, HeaderMap, HeaderValue};
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use livo_core::js;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::protocol::{Role, WebSocketConfig};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::WebSocketStream;

use crate::accounts::random_hex;
use crate::db::{Db, Noted};
use crate::pg::first;
use crate::session::{now_ms, Sessions};
use crate::wire;
use crate::{full, Body};

pub const PATH: &str = "/socket.io/";
const BIGGEST: usize = 64 * 1024;
/// ধীর পাতার জন্য এতগুলো খবর জমে, তারপর সংযোগ কাটা যায়
const WAITING: usize = 256;
/// ১০ সেকেন্ডে এক সংযোগ থেকে
const EVENTS: u32 = 40;
const WINDOW: Duration = Duration::from_secs(10);
const MOST_ROOMS: usize = 100;
/// একজনের বার্তা, ১০ সেকেন্ডে
const CHATS: u32 = 15;
const LONGEST: usize = 4000;
const PING: Duration = Duration::from_secs(25);
const PONG: Duration = Duration::from_secs(20);

static ON: AtomicBool = AtomicBool::new(false);
pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}
pub fn open() {
    ON.store(true, Ordering::Relaxed);
}

enum Out {
    Text(String),
    Close,
}
#[derive(Default)]
struct Hub {
    lines: HashMap<u64, (mpsc::Sender<Out>, HashSet<String>)>,
    rooms: HashMap<String, HashSet<u64>>,
}
static HUB: LazyLock<Mutex<Hub>> = LazyLock::new(Mutex::default);
fn hub() -> MutexGuard<'static, Hub> {
    HUB.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
impl Hub {
    fn join(&mut self, id: u64, room: &str) {
        if let Some((_, mine)) = self.lines.get_mut(&id) {
            if mine.insert(room.into()) {
                self.rooms.entry(room.into()).or_default().insert(id);
            }
        }
    }
    fn leave(&mut self, id: u64, room: &str) {
        if let Some((_, mine)) = self.lines.get_mut(&id) {
            mine.remove(room);
        }
        if let Some(r) = self.rooms.get_mut(room) {
            r.remove(&id);
            if r.is_empty() {
                self.rooms.remove(room);
            }
        }
    }
    fn gone(&mut self, id: u64) {
        let Some((_, mine)) = self.lines.remove(&id) else { return };
        for room in mine {
            if let Some(r) = self.rooms.get_mut(&room) {
                r.remove(&id);
                if r.is_empty() {
                    self.rooms.remove(&room);
                }
            }
        }
    }
    /// ঘর না দিলে সবাই; একজন কয়েকটা ঘরে থাকলেও একবার
    fn who(&self, rooms: &[&str]) -> HashSet<u64> {
        if rooms.is_empty() { self.lines.keys().copied().collect() } else { rooms.iter().filter_map(|r| self.rooms.get(*r)).flatten().copied().collect() }
    }
}
/// খবর পাঠানো
pub fn emit(rooms: &[&str], event: &str, mut payload: Value) {
    crate::fields::only("events", event, &mut payload);
    send(rooms, event, &payload);
}
fn send(rooms: &[&str], event: &str, payload: &Value) {
    let text = format!("42{}", json!([event, payload]));
    let mut h = hub();
    let slow: Vec<u64> = h.who(rooms).into_iter().filter(|id| h.lines.get(id).is_some_and(|(tx, _)| tx.try_send(Out::Text(text.clone())).is_err())).collect();
    for id in slow {
        h.gone(id);
    }
}
/// ঘরের সবার সংযোগ বন্ধ
pub fn kick(room: &str) {
    let h = hub();
    for id in h.who(&[room]) {
        if let Some((tx, _)) = h.lines.get(&id) {
            tx.try_send(Out::Close).ok();
        }
    }
}

// ---------- কোন খবর কোথায় ----------
fn user_room(id: i32) -> String {
    format!("user:{id}")
}
pub fn alert(kind: &str, title: &str, message: &str) {
    emit(&[if kind == "chat" { "support" } else { "admins" }], "admin_alert", json!({ "type": kind, "title": title, "message": message, "createdAt": wire::now_iso() }));
}
pub fn seen_by_admin(user: i32) {
    emit(&[&user_room(user)], "messages_seen", json!({ "by": "admin" }));
}
pub fn seen_by_user(user: i32) {
    emit(&["support"], "messages_seen", json!({ "by": user }));
}
pub fn support_status(user: i32, status: &str) {
    emit(&[&user_room(user)], "support_status", json!({ "status": status }));
    emit(&["support"], "support_status", json!({ "userId": user, "status": status }));
}
pub fn bets_changed(user: i32, why: &str) {
    emit(&[&user_room(user)], "myBetsChanged", json!({ "reason": why, "at": now_ms() as i64 }));
}
/// notifications-এর সারি, তার মালিকের খোলা পাতায়
pub async fn notice(db: &Arc<Db>, id: i32) {
    if let Some(user) = push(db, id).await {
        badges(db, user).await;
    }
}
/// শুধু বার্তা, ব্যাজের সংখ্যা ছাড়া
pub async fn push(db: &Arc<Db>, id: i32) -> Option<i32> {
    let read = async { first(&**db.get().await?, "SELECT id, user_id, title, message, type, COALESCE(is_read, false) AS is_read, created_at FROM notifications WHERE id = $1", &[&id]).await };
    let mut r = read.await.filter(Value::is_object)?;
    crate::admin::stamps(&mut r);
    let user = r["user_id"].as_i64()? as i32;
    emit(&[&user_room(user)], "notification", r);
    Some(user)
}
/// অ্যাডমিন ড্যাশবোর্ডের মোট হিসাব, বাজি বসলে (services/socket.js getDemoStats); কেউ না দেখলে গোনা হয় না
pub async fn totals(db: &Arc<Db>) {
    if hub().who(&["admins"]).is_empty() {
        return;
    }
    let sql = "SELECT (SELECT COALESCE(SUM(coins), 0)::float8 FROM users) AS a, (SELECT COALESCE(SUM(-amount), 0)::float8 FROM coin_transactions WHERE type = 'casino_bet') AS b, (SELECT COALESCE(SUM(stake), 0)::float8 FROM bets WHERE is_demo = false) AS c";
    let read = async { first(&**db.get().await?, sql, &[]).await };
    if let Some(r) = read.await {
        emit(&["admins"], "demo_stats_update", json!({ "totalDemo": 9_999_999, "userHeldDemo": r["a"], "casinoDemoWagered": r["b"], "sportsDemoWagered": r["c"] }));
    }
}
pub async fn badges(db: &Arc<Db>, user: i32) {
    if hub().who(&[&user_room(user)]).is_empty() {
        return;
    }
    let sql = "SELECT COUNT(*) FILTER (WHERE category = 'reward')::int AS reward, COUNT(*) FILTER (WHERE category = 'mission')::int AS mission, COUNT(*)::int AS inbox,
                      (SELECT COUNT(*)::int FROM chat_messages WHERE receiver_id = $1 AND is_admin = true AND is_read = false) AS message FROM notifications WHERE user_id = $1 AND is_read = false";
    let read = async { first(&**db.get().await?, sql, &[&user]).await };
    let Some(mut r) = read.await else { return };
    r["total"] = ["reward", "mission", "message"].iter().map(|k| r[*k].as_i64().unwrap_or(0)).sum::<i64>().into();
    emit(&[&user_room(user)], "badges:update", r);
}
/// নতুন নোটিফিকেশন লিখে জানানো (services/notify.js notifyUser)
pub async fn tell(db: &Arc<Db>, user: i32, title: &str, message: &str, kind: &str, category: &str) {
    let put = async { first(&**db.get().await?, "INSERT INTO notifications (user_id, title, message, type, category) VALUES ($1, $2, $3, $4, $5) RETURNING id", &[&user, &title, &message, &kind, &category]).await?["id"].as_i64() };
    if let Some(id) = put.await {
        notice(db, id as i32).await;
    }
}
/// লেখা বার্তা দুই পাশের খোলা পাতায়
pub fn chat(user: i32, sender: Option<i32>, receiver: Option<i32>, text: &str, admin: bool, at: &str) {
    let m = json!({ "senderId": sender, "receiverId": receiver, "message": text, "isAdmin": admin, "fileUrl": null, "fileType": null, "createdAt": at });
    if admin { emit(&[&user_room(user), "support"], "new_message", m) } else { emit(&["support"], "new_message", m) }
}

// ---------- কে যুক্ত হচ্ছে ----------
#[derive(Clone)]
struct Person {
    id: i32,
    name: String,
    admin: bool,
    sees: bool,
    replies: bool,
}
static PEOPLE: LazyLock<Mutex<HashMap<i32, (Instant, Option<Person>)>>> = LazyLock::new(Mutex::default);
/// ভূমিকা বা অনুমতি বদলালে: নতুন করে দেখা, আর খোলা সংযোগ বন্ধ
pub fn forget(user: i32) {
    if let Ok(mut p) = PEOPLE.lock() {
        p.remove(&user);
    }
    kick(&user_room(user));
}
async fn person(db: &Arc<Db>, id: i32) -> Option<Person> {
    let kept = PEOPLE.lock().ok().and_then(|p| p.get(&id).filter(|(at, _)| at.elapsed() < WINDOW).map(|(_, v)| v.clone()));
    if let Some(p) = kept {
        return p;
    }
    let can = |k: &str| format!("u.role = 'admin' AND (r.key = 'super_admin' OR COALESCE((r.permissions::jsonb->'{k}') = 'true'::jsonb, false))");
    let sql = format!(
        "SELECT u.id, u.username, u.role = 'admin' AS admin, COALESCE({}, false) AS sees, COALESCE({}, false) AS replies FROM users u LEFT JOIN roles r ON r.key = u.role_key
          WHERE u.id = $1 AND NOT COALESCE(u.is_banned, false) AND u.deleted_at IS NULL",
        can("support_view"),
        can("support_reply")
    );
    // পড়া না গেলে ঢুকতে দেওয়া হয় না, মনেও রাখা হয় না
    let r = first(&**db.get().await?, &sql, &[&id]).await?;
    let p = r.is_object().then(|| Person { id, name: js::string(&r["username"]), admin: r["admin"] == true, sees: r["sees"] == true, replies: r["replies"] == true });
    if let Ok(mut all) = PEOPLE.lock() {
        if all.len() >= 5000 {
            all.clear();
        }
        all.insert(id, (Instant::now(), p.clone()));
    }
    p
}

/// এই ঠিকানা থেকে সংযোগ চলে কি না
fn welcome(h: &HeaderMap, origins: &[String]) -> bool {
    let Some(origin) = h.get(header::ORIGIN) else { return true };
    let Ok(origin) = origin.to_str() else { return false };
    if origin.is_empty() || origins.iter().any(|o| o == origin) {
        return true;
    }
    let host = origin.split_once("://").map(|(_, h)| h.to_ascii_lowercase());
    let local = std::env::var("NODE_ENV").as_deref() != Ok("production") && origin.strip_prefix("http://localhost:").is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    local || (host.is_some() && host == h.get(header::HOST).and_then(|v| v.to_str().ok()).map(str::to_ascii_lowercase))
}
fn no(status: StatusCode, code: u8, message: &str) -> Response<Body> {
    let mut r = Response::new(full(json!({ "code": code, "message": message }).to_string()));
    *r.status_mut() = status;
    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json"));
    r
}
pub async fn serve<B>(mut req: Request<B>, db: Arc<Db>, sessions: Arc<Sessions>, origins: &[String]) -> Response<Body> {
    let query: HashMap<&str, &str> = req.uri().query().unwrap_or("").split('&').filter_map(|p| p.split_once('=')).collect();
    if query.get("transport") != Some(&"websocket") {
        return no(StatusCode::BAD_REQUEST, 0, "Transport unknown");
    }
    if query.get("EIO") != Some(&"4") {
        return no(StatusCode::BAD_REQUEST, 5, "Unsupported protocol version");
    }
    if query.contains_key("sid") {
        return no(StatusCode::BAD_REQUEST, 1, "Session ID unknown");
    }
    if !welcome(req.headers(), origins) {
        return no(StatusCode::FORBIDDEN, 4, "Forbidden");
    }
    let key = req.headers().get("sec-websocket-key").filter(|_| req.headers().get(header::UPGRADE).is_some_and(|u| u.as_bytes().eq_ignore_ascii_case(b"websocket"))).map(|k| tokio_tungstenite::tungstenite::handshake::derive_accept_key(k.as_bytes()));
    let Some(accept) = key.and_then(|k| HeaderValue::from_str(&k).ok()) else { return no(StatusCode::BAD_REQUEST, 3, "Bad request") };
    let session = match db.get().await {
        Some(c) => sessions.plain(req.headers(), &c).await,
        None => None,
    };
    let up = hyper::upgrade::on(&mut req);
    tokio::spawn(async move {
        let Ok(up) = up.await else { return };
        let ws = WebSocketStream::from_raw_socket(TokioIo::new(up), Role::Server, Some(WebSocketConfig::default().max_message_size(Some(BIGGEST)).max_frame_size(Some(BIGGEST)))).await;
        talk(ws, db, session).await;
    });
    let mut r = Response::new(full(""));
    *r.status_mut() = StatusCode::SWITCHING_PROTOCOLS;
    r.headers_mut().insert(header::CONNECTION, HeaderValue::from_static("Upgrade"));
    r.headers_mut().insert(header::UPGRADE, HeaderValue::from_static("websocket"));
    r.headers_mut().insert("sec-websocket-accept", accept);
    r
}

/// ব্রাউজারের Socket.IO ফাইল (socket.io প্যাকেজের client-dist)
pub fn script<B>(req: &Request<B>) -> Option<Response<Body>> {
    const TAG: &str = "\"socket.io-4.8.4\"";
    static FILE: &[u8] = include_bytes!("../assets/socket.io.min.js");
    static SMALL: LazyLock<Vec<u8>> = LazyLock::new(|| {
        let mut out = Vec::new();
        brotli::BrotliCompress(&mut &FILE[..], &mut out, &brotli::enc::BrotliEncoderParams { quality: 9, ..Default::default() }).map(|_| out).unwrap_or_default()
    });
    (on() && *req.method() == hyper::Method::GET && req.uri().path() == "/socket.io/socket.io.js").then_some(())?;
    let head = |k: header::HeaderName| req.headers().get(k).and_then(|v| v.to_str().ok()).unwrap_or("");
    let base = Response::builder().header("cache-control", "public, max-age=0").header("etag", TAG).header("vary", "Accept-Encoding").header("x-content-type-options", "nosniff").header("cross-origin-resource-policy", "same-origin");
    if head(header::IF_NONE_MATCH).contains(TAG) {
        return base.status(StatusCode::NOT_MODIFIED).body(full("")).ok();
    }
    let base = base.header("content-type", "application/javascript; charset=utf-8");
    if head(header::ACCEPT_ENCODING).split(',').any(|e| e.split(';').next().is_some_and(|e| e.trim() == "br")) && !SMALL.is_empty() {
        return base.header("content-encoding", "br").header("content-length", SMALL.len()).body(full(bytes::Bytes::from_static(&SMALL))).ok();
    }
    base.header("content-length", FILE.len()).body(full(bytes::Bytes::from_static(FILE))).ok()
}

/// session: (sid, sess)
async fn talk<S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin>(ws: WebSocketStream<S>, db: Arc<Db>, session: Option<(String, Value)>) {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let (mut out, mut inn) = ws.split();
    let name = || random_hex(10).unwrap_or_default();
    let hello = format!("0{}", json!({ "sid": name(), "upgrades": [], "pingInterval": PING.as_millis() as u64, "pingTimeout": PONG.as_millis() as u64, "maxPayload": BIGGEST }));
    if out.send(Message::text(hello)).await.is_err() {
        return;
    }
    // প্রথম কথা "40": Socket.IO-র ঘরে ঢোকা
    match tokio::time::timeout(Duration::from_secs(45), inn.next()).await {
        Ok(Some(Ok(Message::Text(t)))) if t.as_str() == "40" || t.starts_with("40{") => {}
        Ok(Some(Ok(Message::Text(t)))) if t.starts_with("40/") => {
            let space = t.as_str()[2..].split(',').next().unwrap_or("/").to_string();
            let _ = out.send(Message::text(format!("44{space},{}", json!({ "message": "Invalid namespace" })))).await;
            return;
        }
        _ => return,
    }
    let (tx, mut rx) = mpsc::channel(WAITING);
    hub().lines.insert(id, (tx, HashSet::new()));
    let user = session.as_ref().and_then(|(_, s)| i32::try_from(s["user"]["id"].as_i64()?).ok());
    // অ্যাডমিন সেশনের সর্বোচ্চ মেয়াদ (৯০ দিন) সকেটেও চলে
    let left = session.as_ref().and_then(|(_, s)| s["adminLoginAt"].as_f64()).map(|at| (at + 90.0 * 86_400_000.0 - now_ms()).max(0.0));
    let end = tokio::time::sleep(Duration::from_millis(left.unwrap_or(365.0 * 86_400_000.0) as u64));
    tokio::pin!(end);
    let mut good = out.send(Message::text(format!("40{}", json!({ "sid": name() })))).await.is_ok();
    if let (true, Some(u)) = (good, user) {
        match person(&db, u).await {
            Some(p) => {
                let mut h = hub();
                h.join(id, &user_room(p.id));
                if let Some((sid, _)) = &session {
                    h.join(id, &format!("sid:{sid}"));
                }
                admin_rooms(&mut h, id, &p);
            }
            None => good = false,
        }
    }
    let (mut since, mut count) = (Instant::now(), 0);
    let mut beat = tokio::time::interval_at(tokio::time::Instant::now() + PING, PING);
    let mut heard = Instant::now();
    let mut asked: Option<Instant> = None;
    while good {
        tokio::select! {
            m = rx.recv() => match m {
                Some(Out::Text(t)) => good = out.send(Message::text(t)).await.is_ok(),
                Some(Out::Close) | None => break,
            },
            _ = beat.tick() => {
                if asked.is_some_and(|a| heard < a) {
                    break;
                }
                asked = Some(Instant::now());
                good = out.send(Message::text("2")).await.is_ok();
            }
            () = &mut end => break,
            m = inn.next() => {
                let Some(Ok(m)) = m else { break };
                heard = Instant::now();
                let Message::Text(t) = m else { if m.is_close() || m.is_binary() { break } else { continue } };
                let t = t.as_str();
                match t.as_bytes().first() {
                    Some(b'3') => continue,
                    Some(b'2') => { good = out.send(Message::text(format!("3{}", &t[1..]))).await.is_ok(); continue; }
                    Some(b'4') => {}
                    _ => break,
                }
                if t.starts_with("41") {
                    break;
                }
                if since.elapsed() > WINDOW {
                    (since, count) = (Instant::now(), 0);
                }
                count += 1;
                if count > EVENTS * 5 {
                    break;
                }
                let Some(body) = t.strip_prefix("42").map(|b| b.trim_start_matches(|c: char| c.is_ascii_digit())) else { break };
                let Ok(Value::Array(a)) = serde_json::from_str::<Value>(body) else { break };
                if count <= EVENTS {
                    event(&db, id, user, a.first().and_then(Value::as_str).unwrap_or(""), a.get(1).unwrap_or(&Value::Null)).await;
                }
            }
        }
    }
    hub().gone(id);
    let _ = out.send(Message::text("41")).await;
    let _ = out.close().await;
}
fn admin_rooms(h: &mut Hub, id: u64, p: &Person) {
    if p.admin {
        h.join(id, "admins");
        if p.sees {
            h.join(id, "support");
        }
    }
}
async fn event(db: &Arc<Db>, id: u64, user: Option<i32>, name: &str, v: &Value) {
    match name {
        "joinMatch" => {
            let n = if v.is_number() || v.is_string() { js::number(&js::string(v)) } else { f64::NAN };
            let mut h = hub();
            // নিজের ঘরটাও গোনা হতো
            if n > 0.0 && n.fract() == 0.0 && n < 9e15 && h.lines.get(&id).is_some_and(|l| l.1.len() + 1 < MOST_ROOMS) {
                h.join(id, &format!("match:{n}"));
            }
        }
        "join_matches" => hub().join(id, "matches"),
        "leave_matches" => hub().leave(id, "matches"),
        "join" | "join_admin" => {
            let Some(u) = user else { return };
            let Some(p) = person(db, u).await else { return };
            let mut h = hub();
            if name == "join" { h.join(id, &user_room(p.id)) } else { admin_rooms(&mut h, id, &p) }
        }
        "send_message" => {
            let (Some(u), Some(text)) = (user, v["message"].as_str()) else { return };
            if let Some(p) = person(db, u).await {
                write(db, &p, v, text).await;
            }
        }
        _ => {}
    }
}
fn calm(user: i32) -> bool {
    static SAID: LazyLock<Mutex<HashMap<i32, (Instant, u32)>>> = LazyLock::new(Mutex::default);
    let Ok(mut all) = SAID.lock() else { return false };
    if all.len() >= 10_000 {
        all.retain(|_, (at, _)| at.elapsed() <= WINDOW);
    }
    let e = all.entry(user).or_insert((Instant::now(), 0));
    if e.0.elapsed() > WINDOW {
        *e = (Instant::now(), 0);
    }
    e.1 += 1;
    e.1 <= CHATS
}
/// চ্যাটের বার্তা: কে লিখছে সেটা সেশন থেকে, পাতা থেকে নয়
async fn write(db: &Arc<Db>, p: &Person, v: &Value, text: &str) {
    if !calm(p.id) || js::trim(text).is_empty() || js::len16(text) > LONGEST || text.contains('\0') {
        return;
    }
    let to = if p.admin {
        let n = js::number(&js::string(&v["receiverId"]));
        if !p.replies || !(n > 0.0 && n.fract() == 0.0 && n <= f64::from(i32::MAX)) {
            return;
        }
        Some(n as i32)
    } else {
        None
    };
    let put = async { first(&**db.get().await?, "INSERT INTO chat_messages (sender_id, receiver_id, message, is_admin, created_at) VALUES ($1, $2, $3, $4, NOW()) RETURNING id, created_at", &[&p.id, &to, &text, &p.admin]).await };
    let Some(mut row) = put.await.filter(Value::is_object) else { return };
    crate::admin::stamps(&mut row);
    let at = row["created_at"].as_str().unwrap_or("");
    if let Some(user) = to {
        let m = json!({ "senderId": p.id, "receiverId": user, "message": text, "isAdmin": true, "fileUrl": null, "fileType": null, "createdAt": at });
        emit(&[&user_room(user)], "new_message", m);
        advance(db, user, true).await;
        badges(db, user).await;
    } else {
        chat(p.id, Some(p.id), None, text, false, at);
        alert("chat", "নতুন সাপোর্ট মেসেজ", text);
        wire::support(db, p.id, &p.name, row["id"].as_i64(), vec![wire::html(&wire::clip(text, 3000))]);
        advance(db, p.id, false).await;
    }
}
/// কথা চললে অনুরোধটা "সক্রিয়" হয়
pub async fn advance(db: &Arc<Db>, user: i32, admin: bool) {
    let (next, guard) = if admin { ("connected", "support_status IS DISTINCT FROM 'connected'") } else { ("waiting", "support_status NOT IN ('waiting', 'connected')") };
    let set = async { db.get().await?.execute(&format!("UPDATE users SET support_status = $2, support_status_updated_at = NOW() WHERE id = $1 AND role != 'admin' AND {guard}"), &[&user, &next]).await.noted() };
    if set.await.is_some_and(|n| n > 0) {
        support_status(user, next);
    }
}

/// Node থেকে আসা একটা খবর: {rooms, event, payload} বা {rooms, kick}; ঘর-ছাঁটাই সেখানেই হয়েছে
pub fn relay(line: &str) {
    let Ok(v) = serde_json::from_str::<Value>(line) else { return };
    let rooms: Vec<&str> = v["rooms"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if v["kick"] == true {
        rooms.iter().for_each(|r| kick(r));
    } else if let Some(e) = v["event"].as_str() {
        send(&rooms, e, &v["payload"]);
    } else if let Some(u) = v["forget"].as_i64() {
        forget(u as i32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rooms() {
        let mut h = Hub::default();
        for id in [1, 2] {
            h.lines.insert(id, (mpsc::channel(1).0, HashSet::new()));
        }
        h.join(1, "a");
        h.join(1, "b");
        h.join(2, "b");
        assert_eq!((h.who(&["a", "b"]).len(), h.who(&["a"]).len(), h.who(&[]).len(), h.who(&["x"]).len()), (2, 1, 2, 0));
        h.leave(1, "b");
        h.gone(2);
        assert_eq!((h.who(&["b"]).len(), h.rooms.len()), (0, 1));
    }
    #[test]
    fn origins() {
        let with = |o: &'static str| HeaderMap::from_iter([(header::ORIGIN, HeaderValue::from_static(o)), (header::HOST, HeaderValue::from_static("site.example"))]);
        let ours = ["https://app.example".to_string()];
        assert!(welcome(&HeaderMap::new(), &ours) && welcome(&with("https://app.example"), &ours) && welcome(&with("https://site.example"), &ours));
        assert!(!welcome(&with("null"), &ours) && !welcome(&with("https://evil.example"), &ours) && !welcome(&with("https://site.example.evil"), &ours));
    }
}
