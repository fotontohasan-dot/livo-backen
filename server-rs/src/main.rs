//! Livo-র Rust সার্ভার। PORT-এ শোনে, পুরো সাইট একাই চালায় (ক্রমটা README.md-এ)।
/// পাতা বানাতে লাখ লাখ ছোট বরাদ্দ হয়; এটা glibc-র চেয়ে অনেক কম CPU নেয়
#[global_allocator]
static HEAP: mimalloc::MiMalloc = mimalloc::MiMalloc;

mod accounts;
mod admin;
mod admin_nav;
mod admin_ui;
mod approve;
mod assets;
mod bets;
mod bits;
mod books;
mod cash;
mod catalog;
mod casino;
mod claims;
mod config;
mod cron;
mod db;
mod dbg;
mod desk;
mod dock;
mod doorman;
mod edit;
mod entry;
mod fields;
mod ewallet;
mod gateway;
mod google;
mod guard;
mod judge;
mod limits;
mod keep;
mod ledger;
mod feed;
mod leaf;
mod machine;
mod rescue;
mod sentinel;
mod sentry;
mod moves;
mod news;
mod live;
mod lobby;
mod matches;
mod member;
mod pages;
mod panel;
mod partials;
mod pg;
mod play;
mod portal;
mod purse;
mod qr;
mod recover;
mod redact;
mod chores;
mod render;
mod payments;
mod back;
mod last;
mod reads;
mod schema;
mod rewards;
mod seamless;
mod session;
mod settings;
mod settle;
mod shelf;
mod sms;
mod state;
mod sync;
mod texts;
mod tele;
mod till;
mod totp;
mod vendor;
mod wallet;
mod wallets;
mod watch;
mod web;
mod wire;
mod dues;
mod phones;
mod referral;
mod vigil;
mod effects;
mod features;
mod fraud;
mod mail;
mod queue;
mod houses;
mod hub;
mod after;
mod bot;
mod vault;
mod owner;
mod turned;
mod shield;
mod words;

use bytes::Bytes;
use futures_util::TryStreamExt;
use http_body_util::{combinators::BoxBody, BodyExt, Full, StreamBody};
use hyper::body::{Frame, Incoming};
use hyper::header::HeaderMap;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::{TokioIo, TokioTimer};
use std::convert::Infallible;
use std::net::IpAddr;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;
use tokio::signal::unix::{signal, SignalKind};
use tokio::sync::watch as signals;
use tokio_util::task::TaskTracker;

pub type BoxError = Box<dyn std::error::Error + Send + Sync>;
pub type Body = BoxBody<Bytes, BoxError>;

pub fn full(b: impl Into<Bytes>) -> Body {
    Full::new(b.into()).map_err(|e: Infallible| match e {}).boxed()
}
pub fn file_body(f: tokio::fs::File, len: u64) -> Body {
    StreamBody::new(tokio_util::io::ReaderStream::with_capacity(f.take(len), 64 * 1024).map_ok(Frame::data).map_err(BoxError::from)).boxed()
}

struct App {
    cfg: config::Config,
    assets: Arc<assets::Assets>,
    guard: guard::Guard,
    reads: reads::Reads,
}

impl App {
    /// ক্লায়েন্টের আসল IP, Express-এর 'trust proxy' = hops নিয়মে
    fn client_ip(&self, h: &HeaderMap, peer: IpAddr) -> IpAddr {
        if self.cfg.hops == 0 {
            return peer.to_canonical();
        }
        let chain: Vec<&str> = h.get_all("x-forwarded-for").iter().filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(',')).map(str::trim).filter(|s| !s.is_empty()).collect();
        let at = chain.len().saturating_sub(self.cfg.hops as usize);
        chain.get(at).and_then(|s| s.parse::<IpAddr>().ok()).unwrap_or(peer).to_canonical()
    }

    async fn handle(&self, mut req: Request<Incoming>, peer: IpAddr) -> Response<Body> {
        one_cookie(req.headers_mut());
        let ip = self.client_ip(req.headers(), peer);
        if let Some(r) = self.guard.check(&req, ip) {
            return r;
        }
        if let Some(r) = shield::look(&req, ip) {
            return r;
        }
        if let Some(r) = self.assets.serve(&req).await {
            return r;
        }
        let reads = &self.reads;
        if req.uri().path() == hub::PATH {
            return hub::serve(req, reads.jobs.clone(), reads.sessions.clone(), &reads.origins).await;
        }
        if let Some(r) = hub::script(&req) {
            return r;
        }
        if *req.method() == hyper::Method::OPTIONS {
            return reads.preflight(req.headers());
        }
        tidy(&mut req);
        let (method, path, at) = (req.method().clone(), req.uri().path().to_string(), std::time::Instant::now());
        let mut r = self.route(req, ip, peer).await;
        if path.starts_with("/wallet-callback/sms/") {
            r.headers_mut().entry(hyper::header::CACHE_CONTROL).or_insert(hyper::header::HeaderValue::from_static("no-store"));
        }
        machine::seen(&method, &path, r.status().as_u16(), at.elapsed());
        sentinel::seen(&self.reads.jobs, session::visit().actor(), ip, &path, r.status().as_u16());
        let origin = session::visit().origin.lock().ok().and_then(|o| o.clone());
        match origin {
            Some(o) => share(r, o, &reads.origins),
            None => r,
        }
    }
    async fn route(&self, req: Request<Incoming>, ip: IpAddr, peer: IpAddr) -> Response<Body> {
        let reads = &self.reads;
        let post = *req.method() == hyper::Method::POST;
        if post && bot::PATHS.contains(&req.uri().path()) {
            return self.telegram(req, ip).await;
        }
        if let Some(door) = seamless::Door::find(req.uri().path()).filter(|_| post) {
            let (parts, body) = req.into_parts();
            let body = tokio::time::timeout(Duration::from_secs(15), http_body_util::Limited::new(body, door.most()).collect()).await;
            let body = body.ok().and_then(Result::ok).map(|b| b.to_bytes());
            return reads.casino(door, &parts, body.as_deref(), ip).await;
        }
        if let Some(door) = machine::Door::find(req.method(), req.uri().path()) {
            let (parts, body) = req.into_parts();
            let body = tokio::time::timeout(Duration::from_secs(30), http_body_util::Limited::new(body, door.most()).collect()).await;
            let body = body.ok().and_then(Result::ok).map(|b| b.to_bytes());
            return reads.machine(door, &parts, body.as_deref(), ip, peer).await;
        }
        if let Some(call) = ledger::Call::find(req.uri().path()).filter(|_| post) {
            return self.phone(call, req, ip).await;
        }
        if recover::shut() && recover::closed(req.uri().path(), matches!(*req.method(), hyper::Method::GET | hyper::Method::HEAD)) {
            if let Some(r) = guard::redirect302("/forgot-password") {
                return r;
            }
        }
        if reads.sessions.sid(req.headers()).is_some_and(|sid| sentinel::held(&sid, req.uri().path())) {
            return shield::empty(StatusCode::TOO_MANY_REQUESTS, false);
        }
        // ডাটাবেসের লাইন অনেক লম্বা হলে নতুনরা আর দাঁড়ায় না: সাথে সাথে "একটু পরে", নইলে সবার পাতা ধীর হয়ে সাইট আটকে যেত।
        // টাকার কলব্যাক এখানে কখনো ফেরানো হয় না (SMS ও গেমের ওয়ালেট ওপরেই চলে গেছে)
        let money = guard::never_banned(req.uri().path());
        if !money && reads.db.crowd().2 > longest_line() {
            return busy();
        }
        let r = self.site(req, ip, post).await;
        DONE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        // ডাটাবেসের সংযোগ না পাওয়ায় ব্যর্থ হলে "ভেতরের ভুল" নয়, "একটু পরে"
        if !money && r.status() == StatusCode::INTERNAL_SERVER_ERROR && db::missed() { busy() } else { r }
    }
    async fn site(&self, req: Request<Incoming>, ip: IpAddr, post: bool) -> Response<Body> {
        let reads = &self.reads;
        let asked = last::Asked::of(&req);
        if *req.method() == hyper::Method::GET {
            if let Some(r) = self.look(&req, ip).await {
                return r;
            }
        } else if post {
            // GET হলে পাতাই গুনেছে (pages.rs)
            let seen = if matches!(req.uri().path(), "/login" | "/register" | "/forgot-password") { reads.accounts.see(ip) } else { 0 };
            if let Some(door) = reads.door(req.method(), req.uri().path()).filter(|_| reads::small_and_plain(&req)) {
                return self.enter(door, req, ip, seen).await;
            }
            if let Some(action) = reads.action(&req) {
                return self.act(action, req, ip).await;
            }
        }
        match self.refuse(req, ip).await {
            Ok(r) => r,
            Err(broken) => reads.last(asked, ip, broken).await,
        }
    }
    /// পড়ার সব রুট
    async fn look(&self, req: &Request<Incoming>, ip: IpAddr) -> Option<Response<Body>> {
        let reads = &self.reads;
        let path = req.uri().path();
        if let Some(door) = reads.door(req.method(), path).filter(|_| reads::small_and_plain(req)) {
            let mut parts = Request::new(()).into_parts().0;
            (parts.uri, parts.headers) = (req.uri().clone(), req.headers().clone());
            return reads.enter(door, &parts, b"", ip, 0).await;
        }
        if let Some(r) = reads.serve(req, ip).await {
            return Some(r);
        }
        if let Some((r, told)) = reads.admin(req, ip).await {
            back::told(told.unwrap_or_default());
            return Some(r);
        }
        if let Some(r) = reads.entry(req, ip).await {
            return Some(r);
        }
        if let Some(r) = reads.portal(req, ip).await {
            return Some(r);
        }
        if let Some(r) = reads.page(req, ip).await {
            return Some(r);
        }
        if let Some(t) = path.strip_prefix("/verify-email/").and_then(recover::token) {
            if let Some(r) = reads.verify_email(t, req, ip).await {
                return Some(r);
            }
        }
        if let Some(r) = reads.bit(req, ip).await {
            return Some(r);
        }
        let head = || {
            let mut parts = Request::new(()).into_parts().0;
            (parts.uri, parts.headers) = (req.uri().clone(), req.headers().clone());
            parts
        };
        if let Some(game) = play::find(path) {
            if let Some(r) = reads.play(game, &head(), None, ip).await {
                return Some(r);
            }
        } else if let Some(ask) = wallets::find(true, path) {
            if let Some(r) = reads.wallets(ask, &head(), None, ip).await {
                return Some(r);
            }
        }
        reads.google(req, ip).await
    }

    /// যেটা কেউ নেয়নি: পাহারাদারেরা ফেরায়, বা ছোট কাজ হলে (leaf.rs) সেখানেই মেটে। Err(বডি বোঝা যায়নি কি না)
    async fn refuse(&self, req: Request<Incoming>, ip: IpAddr) -> Result<Response<Body>, bool> {
        let text = |n: &str| req.headers().get(n).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        // ফাইল-ফর্মে টোকেন হেডারে থাকে, বডি পড়তে হয় না
        let kind = text("content-type");
        let file = kind.starts_with("multipart/form-data");
        let small = text("content-length").parse::<u64>().map_or(!req.headers().contains_key("transfer-encoding"), |n| n <= 100 * 1024);
        if *req.method() != hyper::Method::GET && !file {
            if !small {
                return Err(false);
            }
            let (parts, body) = whole(req).await.map_err(|_| true)?;
            let broken = desk::Fields::read(&kind, &body).is_none();
            return self.last(&parts, Some(&body), ip).await.ok_or(broken);
        }
        let (parts, _) = req.into_parts();
        self.last(&parts, file.then_some(&[]), ip).await.ok_or(false)
    }
    /// ফর্মে আক্রমণের নকশা থাকলে কাজে যাওয়ার আগেই পাহারাদারেরা ফেরায় (অ্যাডমিন বাদে)
    async fn attack(&self, parts: &hyper::http::request::Parts, body: &[u8], ip: IpAddr) -> Option<Response<Body>> {
        let kind = parts.headers.get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("");
        let form = desk::Fields::read(kind, body)?.whole();
        shield::in_body(&form)?;
        self.last(parts, Some(body), ip).await
    }
    async fn last(&self, parts: &hyper::http::request::Parts, body: Option<&[u8]>, ip: IpAddr) -> Option<Response<Body>> {
        let (r, told) = self.reads.turned(parts, body, ip).await?;
        for what in told {
            back::told(what);
        }
        Some(r)
    }

    /// পেমেন্ট ফোনের অ্যাপ। সীমা ও (নতুন APK হলে) সই দেখা হয় বডি পড়ার আগে।
    async fn phone(&self, call: ledger::Call, req: Request<Incoming>, ip: IpAddr) -> Response<Body> {
        let (parts, body) = req.into_parts();
        let reads = &self.reads;
        let ready = match reads.ring(call, &parts.headers, ip).await {
            Ok(r) => r,
            Err(r) => return r,
        };
        let most = ready.most();
        let body = http_body_util::Limited::new(body, most).collect();
        match tokio::time::timeout(Duration::from_secs(if most > 8192 { 600 } else { 30 }), body).await {
            Ok(Ok(b)) => reads.phone(ready, &parts, &b.to_bytes(), ip).await,
            _ => ready.too_big(),
        }
    }

    async fn telegram(&self, req: Request<Incoming>, ip: IpAddr) -> Response<Body> {
        static HITS: std::sync::LazyLock<limits::Counter> = std::sync::LazyLock::new(limits::Counter::default);
        const MOST: limits::Limit = limits::Limit { max: 120, window: Duration::from_secs(60) };
        if HITS.hit(limits::Who::ip(ip), &MOST).is_none() {
            return shield::empty(StatusCode::TOO_MANY_REQUESTS, false);
        }
        let (parts, body) = req.into_parts();
        let body = tokio::time::timeout(Duration::from_secs(15), http_body_util::Limited::new(body, 256 * 1024).collect()).await;
        let Some(body) = body.ok().and_then(Result::ok).map(|b| b.to_bytes()) else { return shield::empty(StatusCode::PAYLOAD_TOO_LARGE, false) };
        let secret = parts.headers.get("x-telegram-bot-api-secret-token").and_then(|v| v.to_str().ok()).unwrap_or("");
        bot::hear(parts.uri.path(), secret, &body, &self.reads.jobs, &self.reads.business_tz).unwrap_or_else(|| shield::empty(StatusCode::BAD_REQUEST, false))
    }

    /// লগইন, রেজিস্ট্রেশন, লগআউট
    async fn enter(&self, door: accounts::Door, req: Request<Incoming>, ip: IpAddr, seen: usize) -> Response<Body> {
        let asked = last::Asked::of(&req);
        let (parts, body) = match whole(req).await {
            Ok(p) => p,
            Err(r) => return r,
        };
        if let Some(r) = self.attack(&parts, &body, ip).await {
            return r;
        }
        if let Some(r) = self.reads.enter(door, &parts, &body, ip, seen).await {
            return r;
        }
        match self.last(&parts, Some(&body), ip).await {
            Some(r) => r,
            None => {
                let broken = desk::Fields::read(asked.headers.get("content-type").and_then(|v| v.to_str().ok()).unwrap_or(""), &body).is_none();
                self.reads.last(asked, ip, broken).await
            }
        }
    }

    /// ফর্ম ও বোতামের সব কাজ। কেউ না মেটালে পাহারাদারেরা কারণটা বলে; তখন কোনো টাকা নড়েনি।
    async fn act(&self, action: reads::Action, req: Request<Incoming>, ip: IpAddr) -> Response<Body> {
        let (reads, asked) = (&self.reads, last::Asked::of(&req));
        // ব্যাকআপ ফাইল বড়, নেট ধীর হতে পারে
        let slow = req.uri().path() == "/admin/backups/upload";
        let (parts, body) = match whole_in(req, if slow { 900 } else { 15 }).await {
            Ok(p) => p,
            Err(r) => return r,
        };
        if let Some(r) = self.attack(&parts, &body, ip).await {
            return r;
        }
        let done = match action {
            reads::Action::Settle(id) => {
                if let Some((r, what)) = reads.settle(id, &parts, &body, ip).await {
                    back::told(what);
                    return r;
                }
                None
            }
            reads::Action::Ipn => {
                if let Some((r, what)) = reads.ipn(&parts, &body, ip).await {
                    if let Some(what) = what {
                        back::told(what);
                    }
                    return r;
                }
                None
            }
            reads::Action::Ewallet => {
                let (r, what) = reads.ewallet(ewallet::named(parts.uri.path()).unwrap_or(""), &parts, &body, ip).await;
                back::told(what);
                return r;
            }
            reads::Action::Return(what) => {
                if let Some((r, told)) = reads.returned(what, &parts, &body, ip).await {
                    if let Some(told) = told {
                        back::told(told);
                    }
                    return r;
                }
                None
            }
            reads::Action::Recover(link) => {
                if let Some(r) = reads.recover(link, &parts, &body, ip).await {
                    return r;
                }
                None
            }
            reads::Action::Wallets(a) => {
                if let Some(r) = reads.wallets(a, &parts, Some(&body), ip).await {
                    return r;
                }
                None
            }
            reads::Action::Play(g) => {
                if let Some(r) = reads.play(g, &parts, Some(&body), ip).await {
                    return r;
                }
                None
            }
            reads::Action::Bit(b) => {
                if let Some(r) = reads.small(b, &parts, &body, ip).await {
                    return r;
                }
                None
            }
            reads::Action::Desk(d) => {
                if let Some(r) = reads.desk(d, &parts, &body, ip).await {
                    return r;
                }
                None
            }
            reads::Action::Portal(p) => {
                if let Some(r) = reads.gate(p, &parts, &body, ip).await {
                    return r;
                }
                None
            }
            reads::Action::Entry(e) => {
                if let Some(r) = reads.step(e, &parts, &body, ip).await {
                    return r;
                }
                None
            }
            reads::Action::Chore(c) => {
                if let Some(r) = reads.chore(c, &parts, &body, ip).await {
                    return r;
                }
                None
            }
            reads::Action::Note => {
                if let Some(r) = reads.note(&parts, &body, ip).await {
                    return r;
                }
                None
            }
            reads::Action::Edit(e) => {
                if let Some(r) = reads.edit(e, &parts, &body, ip).await {
                    return r;
                }
                None
            }
            reads::Action::Review(what) => {
                if let Some((r, what)) = reads.review(what, &parts, &body, ip).await {
                    back::told(what);
                    return r;
                }
                None
            }
            reads::Action::Pay(p) => reads.pay(p, &parts, &body, ip).await,
            _ => reads.act(&action, &parts, &body).await,
        };
        if let Some((r, after)) = done {
            if let Some(after) = after {
                back::after(after);
            }
            return r;
        }
        if let Some(r) = self.last(&parts, Some(&body), ip).await {
            return r;
        }
        let broken = desk::Fields::read(asked.headers.get("content-type").and_then(|v| v.to_str().ok()).unwrap_or(""), &body).is_none();
        reads.last(asked, ip, broken).await
    }
}

/// কুকি কয়েক লাইনে ভাগ হয়ে এলে এক লাইন
fn one_cookie(h: &mut HeaderMap) {
    if h.get_all("cookie").iter().count() > 1 {
        let all = h.get_all("cookie").iter().map(|v| v.as_bytes()).collect::<Vec<_>>().join(&b"; "[..]);
        if let Ok(v) = hyper::header::HeaderValue::from_bytes(&all) {
            h.insert("cookie", v);
        }
    }
}

/// কাজের কোড যাতে এক রকম অনুরোধই দেখে: HEAD হলে GET (বডি hyper বাদ দেয়), শেষের '/' বাদ, আর যেসব হেডারে উত্তর বদলায় না সেগুলো বাদ
fn tidy(req: &mut Request<Incoming>) {
    if *req.method() == hyper::Method::HEAD {
        *req.method_mut() = hyper::Method::GET;
        req.headers_mut().remove("accept-encoding");
    }
    if let Some(p) = req.uri().path().strip_suffix('/').filter(|p| !p.is_empty() && !p.ends_with('/')) {
        let whole = req.uri().query().map_or_else(|| p.to_string(), |q| format!("{p}?{q}"));
        if let Ok(u) = whole.parse() {
            *req.uri_mut() = u;
        }
    }
    let open = req.uri().path().starts_with("/api/v1/");
    let h = req.headers_mut();
    for name in ["x-request-id", "expect", "range", "if-range"] {
        h.remove(name);
    }
    if !open {
        // অন্য কোথাও এর মানে নেই; ফর্মের টোকেন এড়াতেও চলে না
        h.remove("x-api-key");
    }
    if *req.method() == hyper::Method::GET {
        if let (Some(o), Ok(mut kept)) = (req.headers_mut().remove("origin"), session::visit().origin.lock()) {
            *kept = Some(o);
        }
    }
}
/// অন্য ঠিকানা থেকে পড়া (CORS): অনুমোদিত হলে নামটা উত্তরে, নইলে ভাগাভাগির কোনো হেডার নয়
fn share(mut r: Response<Body>, origin: hyper::header::HeaderValue, ours: &[String]) -> Response<Body> {
    use hyper::header;
    let h = r.headers_mut();
    if origin.to_str().is_ok_and(|o| ours.iter().any(|a| a == o)) {
        h.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
        return r;
    }
    h.remove(header::ACCESS_CONTROL_ALLOW_CREDENTIALS);
    let vary = h.get(header::VARY).and_then(|v| v.to_str().ok()).unwrap_or("").split(", ").filter(|v| *v != "Origin").collect::<Vec<_>>().join(", ");
    h.remove(header::VARY);
    if let Some(v) = Some(vary).filter(|v| !v.is_empty()).and_then(|v| v.parse().ok()) {
        h.insert(header::VARY, v);
    }
    r
}

/// ছোট বডি পুরোটা পড়া
async fn whole(req: Request<Incoming>) -> Result<(hyper::http::request::Parts, Bytes), Response<Body>> {
    whole_in(req, 15).await
}
async fn whole_in(req: Request<Incoming>, seconds: u64) -> Result<(hyper::http::request::Parts, Bytes), Response<Body>> {
    let (parts, body) = req.into_parts();
    match tokio::time::timeout(Duration::from_secs(seconds), body.collect()).await {
        Ok(Ok(b)) => Ok((parts, b.to_bytes())),
        _ => {
            let mut r = Response::new(full(""));
            *r.status_mut() = StatusCode::BAD_REQUEST;
            Err(r)
        }
    }
}

async fn run() -> Result<u8, BoxError> {
    std::sync::LazyLock::force(&watch::STARTED);
    let cfg = config::Config::from_env()?;
    let assets = Arc::new(assets::Assets::load(&cfg.root, cfg.built_js)?);
    let reads = reads::Reads::from_env(&cfg.root)?;
    let listener = TcpListener::bind(("0.0.0.0", cfg.port)).await?;
    let (mut term, mut int) = (signal(SignalKind::terminate())?, signal(SignalKind::interrupt())?);
    sync::set_site(reads.public_url.as_deref(), reads.production);
    catalog::set_root(cfg.root.clone());
    vault::set_root(cfg.root.clone());
    let jobs = reads.jobs.clone();
    news::start(jobs.clone());
    state::POOL.set(jobs.clone()).ok();
    owner::ready(&jobs).await;
    tokio::spawn(state::beat(jobs.clone()));
    tokio::spawn(vigil::lifeline(jobs.clone()));
    sentry::watch();
    shield::start(jobs.clone());
    tokio::spawn(pace());
    after::start(after::Side { pool: jobs.clone(), tz: reads.business_tz.clone(), words: Arc::new(texts::Languages::new(&cfg.root)), root: cfg.root.clone() });
    {
        let db = jobs.clone();
        tokio::spawn(async move { bot::register(&db).await });
    }
    if cfg.background {
        state::seed(&jobs).await;
        tokio::spawn(cron::start(jobs.clone()));
        tokio::spawn(queue::start(jobs.clone(), reads.business_tz.clone()));
        let db = jobs.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(3)).await;
            // নতুন বসানো প্রোভাইডারের গেম লবিতে আনা, তারপর নিজেদের ছবি
            match catalog::missing(&db).await {
                Ok(m) => println!("🎮 {m}"),
                Err(e) => eprintln!("গেমের তালিকা আনা যায়নি: {e}"),
            }
            catalog::thumbs(&db, None).await;
        });
    } else {
        println!("ℹ️ এই সার্ভারে শুধু সাইট; শিডিউল ও কিউ বন্ধ");
    }
    println!("✅ সার্ভার পোর্ট {} ({}টা ফাইল)", cfg.port, assets.len());
    let app = Arc::new(App { reads, guard: guard::Guard::from_env(cfg.hops), cfg, assets });
    let (stop, stopping) = signals::channel(false);
    let _ = tokio::time::timeout(Duration::from_secs(5), app.reads.general.recall(&jobs)).await;
    let counts = {
        let (app, jobs, stopping) = (app.clone(), jobs.clone(), stopping.clone());
        tokio::spawn(async move { app.reads.general.keep(&jobs, stopping).await })
    };
    let open = TaskTracker::new();
    // একসাথে এর বেশি সংযোগ নিলে ৫১২ MB-তে মেমোরি ফুরিয়ে পুরো সাইট পড়ে যেত; বাড়তিগুলো সাথে সাথে বন্ধ
    let room = Arc::new(tokio::sync::Semaphore::new(MOST_CONNECTIONS));
    let mut http = http1::Builder::new();
    // ধীরে পাঠানো হেডারে সংযোগ আটকে না থাকে (utils/serverTimeouts.js)
    http.timer(TokioTimer::new()).header_read_timeout(Duration::from_secs(30)).preserve_header_case(true);

    loop {
        tokio::select! {
            conn = listener.accept() => {
                let (stream, peer) = match conn {
                    Ok(c) => c,
                    Err(e) => {
                        eprintln!("[gateway] accept: {e}");
                        tokio::time::sleep(Duration::from_millis(50)).await;
                        continue;
                    }
                };
                let Ok(seat) = room.clone().try_acquire_owned() else { continue };
                let _ = stream.set_nodelay(true);
                let app = app.clone();
                let service = service_fn(move |req| {
                    let app = app.clone();
                    async move {
                        let path = req.uri().path().to_string();
                        let visit = session::Visit::new(matches!(*req.method(), hyper::Method::GET | hyper::Method::HEAD), path.clone(), app.client_ip(req.headers(), peer.ip()).to_string(), reads::given_id(req.headers()).or_else(reads::new_id));
                        let work = db::request(&path, limits::request(session::visiting(visit, app.handle(req, peer.ip()))));
                        // কোডের অজানা ভুলে সংযোগ কেটে না গিয়ে উত্তর যায়; কারণ লগে থাকে
                        Ok::<_, Infallible>(futures_util::FutureExt::catch_unwind(std::panic::AssertUnwindSafe(work)).await.unwrap_or_else(|_| {
                            eprintln!("❌ [gateway] অনুরোধে panic: {}", redact::url(&path));
                            let mut r = Response::new(full("Internal Server Error"));
                            *r.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
                            r
                        }))
                    }
                });
                let conn = http.serve_connection(TokioIo::new(stream), service).with_upgrades();
                let mut stopping = stopping.clone();
                open.spawn(async move {
                    let _seat = seat;
                    let mut conn = std::pin::pin!(conn);
                    tokio::select! {
                        _ = conn.as_mut() => return,
                        _ = stopping.wait_for(|s| *s) => conn.as_mut().graceful_shutdown(),
                    }
                    let _ = conn.await;
                });
            }
            _ = term.recv() => break,
            _ = int.recv() => break,
        }
    }

    // নতুন সংযোগ বন্ধ, চলমান অনুরোধ ও কিউয়ের কাজ শেষ, তারপর থামা
    drop(listener);
    let _ = stop.send(true);
    open.close();
    let _ = tokio::time::timeout(Duration::from_secs(8), open.wait()).await;
    queue::stop().await;
    let _ = tokio::time::timeout(Duration::from_secs(6), counts).await;
    println!("✅ সার্ভার থেমেছে");
    Ok(0)
}

const MOST_CONNECTIONS: usize = 1500;
/// শেষ কয়েক সেকেন্ডে সেকেন্ডে কতটা পাতা শেষ হয়েছে
static DONE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static SPEED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// ডাটাবেসের লাইনে সবচেয়ে বেশি কত জন দাঁড়ায়: এখনকার গতিতে ৮ সেকেন্ডে যত জনের পালা আসে। আগে স্থির ১২০ ছিল,
/// তাই ২০০ জন এলে অপেক্ষা করলে যারা পাতা পেত তারাও ফিরে যেত; আবার ডাটাবেস ধীর হলে ১২০-ও বেশি
fn longest_line() -> usize {
    (SPEED.load(std::sync::atomic::Ordering::Relaxed) * 8).clamp(120, 600)
}
async fn pace() {
    use std::sync::atomic::Ordering::Relaxed;
    loop {
        tokio::time::sleep(Duration::from_secs(2)).await;
        let now = DONE.swap(0, Relaxed) / 2;
        SPEED.store((SPEED.load(Relaxed) + now).div_ceil(2), Relaxed);
    }
}
fn busy() -> Response<Body> {
    use hyper::header::{HeaderValue, CACHE_CONTROL, CONTENT_TYPE, RETRY_AFTER};
    let mut r = Response::new(full("সাইটে এখন অনেক চাপ, কয়েক সেকেন্ড পরে আবার চেষ্টা করুন। / Busy, please try again in a few seconds."));
    *r.status_mut() = StatusCode::SERVICE_UNAVAILABLE;
    for (k, v) in [(CONTENT_TYPE, "text/plain; charset=utf-8"), (RETRY_AFTER, "5"), (CACHE_CONTROL, "no-store")] {
        r.headers_mut().insert(k, HeaderValue::from_static(v));
    }
    r
}

/// ডাটাবেসের গঠন ও সীমিত ইউজার, সবার আগে। এখানে তখনো আর কোনো থ্রেড নেই, তাই পরিবেশের মান বদলানো নিরাপদ।
fn schema_first() -> Result<(), String> {
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
    let changes = rt.block_on(schema::prepare())?;
    drop(rt);
    for (name, value) in changes {
        unsafe {
            match value {
                Some(v) => std::env::set_var(name, v),
                None => std::env::remove_var(name),
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let order: Vec<String> = std::env::args().skip(1).collect();
    let word = order.first().map_or("", String::as_str);
    if !matches!(word, "" | "migrate" | "reset-admin" | "clean-holder-names" | "fill-withdraw-ledger") {
        eprintln!("❌ অচেনা নির্দেশ \"{word}\"। চলে: livo_server, আর তার সাথে: migrate, reset-admin --yes, clean-holder-names [--apply], fill-withdraw-ledger [--apply]");
        return ExitCode::FAILURE;
    }
    config::dotenv();
    if let Err(e) = schema_first() {
        eprintln!("❌ {e}");
        return ExitCode::FAILURE;
    }
    if word == "migrate" {
        return ExitCode::SUCCESS;
    }
    let rt = match tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("❌ {e}");
            return ExitCode::FAILURE;
        }
    };
    if !word.is_empty() {
        let given = |flag: &str| order.iter().any(|a| a == flag);
        let root = std::env::var_os("APP_ROOT").map_or_else(|| std::path::PathBuf::from("."), std::path::PathBuf::from);
        let work = async {
            match word {
                "reset-admin" => rescue::admin(&root, given("--yes")).await,
                "clean-holder-names" => rescue::holder_names(given("--apply")).await,
                _ => rescue::withdraw_ledger(given("--apply")).await,
            }
        };
        return match rt.block_on(work) {
            Ok(m) => {
                println!("{m}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("❌ {e}");
                ExitCode::FAILURE
            }
        };
    }
    let code = match rt.block_on(run()) {
        Ok(c) => i32::from(c),
        Err(e) => {
            eprintln!("❌ সার্ভার চালু হয়নি: {e}");
            1
        }
    };
    // চলমান অনুরোধ ও কাজ run()-এ শেষ হয়েছে। রানটাইম গুটালে মাঝপথের ঘুমন্ত কাজ panic লেখে, তাই সরাসরি বেরোনো।
    std::process::exit(code)
}
