//! Livo-র Rust সার্ভার। PORT-এ শোনে, নিজের নেওয়া অনুরোধ মেটায়, বাকি সব ভেতরের Node-এ পাঠায় (server.js)।
mod accounts;
mod admin;
mod approve;
mod assets;
mod bets;
mod bits;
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
mod moves;
mod news;
mod live;
mod lobby;
mod matches;
mod member;
mod pages;
mod panel;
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
mod proxy;
mod reads;
mod schema;
mod rewards;
mod seamless;
mod session;
mod settings;
mod settle;
mod shelf;
mod sms;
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
mod fraud;
mod mail;
mod queue;
mod houses;
mod hub;
mod after;
mod bot;
mod vault;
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
use tokio::sync::{watch as signals, Notify};
use tokio_util::task::TaskTracker;

pub type BoxError = Box<dyn std::error::Error + Send + Sync>;
pub type Body = BoxBody<Bytes, BoxError>;

pub fn full(b: impl Into<Bytes>) -> Body {
    Full::new(b.into()).map_err(|e: Infallible| match e {}).boxed()
}
pub fn file_body(f: tokio::fs::File, len: u64) -> Body {
    StreamBody::new(tokio_util::io::ReaderStream::with_capacity(f.take(len), 64 * 1024).map_ok(Frame::data).map_err(BoxError::from)).boxed()
}

/// ব্লক তালিকা এতক্ষণ পরপর আসে; Node কাউকে ৪০৩ দিলে সাথে সাথে
const BANS_EVERY: Duration = Duration::from_secs(15);

struct App {
    cfg: config::Config,
    assets: Arc<assets::Assets>,
    node: Arc<proxy::Node>,
    guard: guard::Guard,
    /// None = এই পরিবেশে সব পড়ার রুট Node-এর হাতে
    reads: Option<reads::Reads>,
    /// Node-কে দেখানোর টোকেন (middleware/gatewayBans.js)
    token: String,
    recheck: Notify,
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

    /// Node-এর ব্লক তালিকা অনুসরণ। Node সাড়া না দিলে শেষ তালিকাটাই চলে।
    async fn follow_bans(&self) {
        loop {
            match self.node.bans(&self.token).await {
                Some(list) => {
                    self.guard.set_banned(&list);
                    // আক্রমণের সময় প্রতিটা ৪০৩-এ Node-কে জিজ্ঞেস করা হয় না
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    let _ = tokio::time::timeout(BANS_EVERY, self.recheck.notified()).await;
                }
                None => tokio::time::sleep(Duration::from_secs(2)).await,
            }
        }
    }

    async fn handle(&self, req: Request<Incoming>, peer: IpAddr) -> Response<Body> {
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
        if let Some(reads) = &self.reads {
            if hub::on() && req.uri().path() == hub::PATH {
                return hub::serve(req, reads.jobs.clone(), reads.sessions.clone(), &reads.origins).await;
            }
            if let Some(r) = hub::script(&req) {
                return r;
            }
            if hub::on() && *req.method() == hyper::Method::POST && bot::PATHS.contains(&req.uri().path()) {
                return self.telegram(reads, req, ip, peer).await;
            }
            if let Some(r) = reads.serve(&req, ip).await {
                return r;
            }
            if let Some((r, told)) = reads.admin(&req, ip, &self.node, &self.token).await {
                if let Some(what) = told {
                    self.node.told(&self.token, what);
                }
                return r;
            }
            if let Some(r) = reads.entry(&req, ip).await {
                return r;
            }
            if let Some(r) = reads.portal(&req, ip).await {
                return r;
            }
            if let Some(r) = reads.page(&req, ip).await {
                return r;
            }
            if let Some(t) = req.uri().path().strip_prefix("/verify-email/").and_then(recover::token).filter(|_| *req.method() == hyper::Method::GET && reads.accounts.on() && reads::small_and_plain(&req)) {
                if let Some(r) = reads.verify_email(t, &req, ip).await {
                    return r;
                }
            }
            if let Some(r) = reads.bit(&req, ip).await {
                return r;
            }
            if *req.method() == hyper::Method::GET && reads.pages_on && reads.casino_on && !req.headers().contains_key("transfer-encoding") {
                let head = || {
                    let mut parts = Request::new(()).into_parts().0;
                    (parts.uri, parts.headers) = (req.uri().clone(), req.headers().clone());
                    parts
                };
                if let Some(game) = play::find(req.uri().path()) {
                    if let Some(r) = reads.play(game, &head(), None, ip).await {
                        return r;
                    }
                } else if let Some(ask) = wallets::find(true, req.uri().path()) {
                    if let Some(r) = reads.wallets(ask, &head(), None, ip).await {
                        return r;
                    }
                }
            }
            if let Some(r) = reads.google(&req, ip, &self.node, &self.token).await {
                return r;
            }
            let door = matches!(req.uri().path(), "/login" | "/register" | "/logout" | "/forgot-password").then(|| reads.door(req.method(), req.uri().path())).flatten();
            let seen = if matches!(req.uri().path(), "/login" | "/register" | "/forgot-password") { reads.accounts.see(ip) } else { 0 };
            if let Some(door) = door.filter(|_| reads::small_and_plain(&req)) {
                return self.enter(reads, door, req, ip, seen, peer).await;
            }
            if seen > 0 {
                return match self.refuse(reads, req, ip).await {
                    Ok(r) => r,
                    Err(req) => self.pass_seen(req, seen, peer).await,
                };
            }
            if let Some(action) = reads.action(&req) {
                return self.act(reads, action, req, ip, peer).await;
            }
            return match self.refuse(reads, req, ip).await {
                Ok(r) => r,
                Err(req) => self.pass(req, peer).await,
            };
        }
        self.pass(req, peer).await
    }

    /// যেটা কেউ নেয়নি: পাহারাদারেরা ফেরালে এখানেই উত্তর; নইলে অনুরোধটা অক্ষত ফেরত
    async fn refuse(&self, reads: &reads::Reads, req: Request<Incoming>, ip: IpAddr) -> Result<Response<Body>, Request<Body>> {
        let text = |n: &str| req.headers().get(n).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        // ফাইল-ফর্মে টোকেন হেডারে থাকে, বডি পড়তে হয় না
        let file = text("content-type").starts_with("multipart/form-data");
        let small = text("content-length").parse::<u64>().map_or(!req.headers().contains_key("transfer-encoding"), |n| n <= 3 * 1024 * 1024);
        if *req.method() != hyper::Method::GET && !file && small {
            let (parts, body) = match whole(req).await {
                Ok(p) => p,
                Err(r) => return Ok(r),
            };
            return match self.last(reads, &parts, Some(&body), ip).await {
                Some(r) => Ok(r),
                None => Err(Request::from_parts(parts, full(body))),
            };
        }
        let (parts, body) = req.into_parts();
        match self.last(reads, &parts, file.then_some(&[]), ip).await {
            Some(r) => Ok(r),
            None => Err(Request::from_parts(parts, body.map_err(BoxError::from).boxed())),
        }
    }
    async fn last(&self, reads: &reads::Reads, parts: &hyper::http::request::Parts, body: Option<&[u8]>, ip: IpAddr) -> Option<Response<Body>> {
        let (r, told) = reads.turned(parts, body, ip).await?;
        for what in told {
            self.node.told(&self.token, what);
        }
        Some(r)
    }

    async fn telegram(&self, reads: &reads::Reads, req: Request<Incoming>, ip: IpAddr, peer: IpAddr) -> Response<Body> {
        static HITS: std::sync::LazyLock<limits::Counter> = std::sync::LazyLock::new(limits::Counter::default);
        const MOST: limits::Limit = limits::Limit { max: 120, window: Duration::from_secs(60) };
        let small = req.headers().get("content-length").and_then(|v| v.to_str().ok()?.parse::<u64>().ok()).is_some_and(|n| n <= 256 * 1024);
        if !small || HITS.hit(limits::Who::ip(ip), &MOST).is_none() {
            return self.pass(req, peer).await;
        }
        let (parts, body) = match whole(req).await {
            Ok(p) => p,
            Err(r) => return r,
        };
        let secret = parts.headers.get("x-telegram-bot-api-secret-token").and_then(|v| v.to_str().ok()).unwrap_or("");
        match bot::hear(parts.uri.path(), secret, &body, &reads.jobs, &reads.business_tz) {
            Some(r) => r,
            None => self.pass(Request::from_parts(parts, full(body)), peer).await,
        }
    }

    /// লগইন, রেজিস্ট্রেশন, লগআউট
    async fn enter(&self, reads: &reads::Reads, door: accounts::Door, req: Request<Incoming>, ip: IpAddr, seen: usize, peer: IpAddr) -> Response<Body> {
        let (parts, body) = match whole(req).await {
            Ok(p) => p,
            Err(r) => return r,
        };
        match reads.enter(door, &parts, &body, ip, seen, &self.node, &self.token).await {
            Some(r) => r,
            None => match self.last(reads, &parts, Some(&body), ip).await {
                Some(r) => r,
                None => self.pass_seen(Request::from_parts(parts, full(body)), seen, peer).await,
            },
        }
    }
    /// Node সব অনুরোধ দেখে না, তাই এই ঠিকানা থেকে কতগুলো এসেছে সেটা বলে দেওয়া হয় (services/botDetection.js)
    async fn pass_seen<B>(&self, mut req: Request<B>, seen: usize, peer: IpAddr) -> Response<Body>
    where
        B: hyper::body::Body<Data = Bytes> + Send + Sync + 'static,
        B::Error: Into<BoxError>,
    {
        proxy::drop_internal(req.headers_mut());
        if let Ok(token) = self.token.parse() {
            req.headers_mut().insert(proxy::GATEWAY, token);
            req.headers_mut().insert(proxy::SEEN, seen.into());
        }
        self.send(req, peer).await
    }

    /// পুরস্কার, বাজি, ডিপোজিট ও উইথড্র। Rust না মেটালে পড়া বডিসহ একই অনুরোধ Node-এ যায়; তখন কোনো টাকা নড়েনি।
    async fn act(&self, reads: &reads::Reads, action: reads::Action, req: Request<Incoming>, ip: IpAddr, peer: IpAddr) -> Response<Body> {
        // ব্যাকআপ ফাইল বড়, নেট ধীর হতে পারে
        let slow = req.uri().path() == "/admin/backups/upload";
        let (parts, body) = match whole_in(req, if slow { 900 } else { 15 }).await {
            Ok(p) => p,
            Err(r) => return r,
        };
        let done = match action {
            reads::Action::Settle(id) => {
                if let Some((r, what)) = reads.settle(id, &parts, &body, ip).await {
                    self.node.told(&self.token, what);
                    return r;
                }
                None
            }
            reads::Action::Casino(door) => {
                if let Some(r) = reads.casino(door, &parts, &body, ip).await {
                    return r;
                }
                None
            }
            reads::Action::Ipn => {
                if let Some((r, what)) = reads.ipn(&parts, &body, ip).await {
                    if let Some(what) = what {
                        self.node.told(&self.token, what);
                    }
                    return r;
                }
                None
            }
            reads::Action::Ewallet(w) => {
                if let Some((r, what)) = reads.ewallet(w, &parts, &body, ip).await {
                    if let Some(what) = what {
                        self.node.told(&self.token, what);
                    }
                    return r;
                }
                None
            }
            reads::Action::Return(what) => {
                if let Some((r, told)) = reads.returned(what, &parts, &body, ip).await {
                    if let Some(told) = told {
                        self.node.told(&self.token, told);
                    }
                    return r;
                }
                None
            }
            reads::Action::Recover(link) => {
                if let Some(r) = reads.recover(link, &parts, &body, ip, &self.node, &self.token).await {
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
                if let Some(r) = reads.desk(d, &parts, &body, ip, &self.node, &self.token).await {
                    return r;
                }
                None
            }
            reads::Action::Portal(p) => {
                if let Some(r) = reads.gate(p, &parts, &body, ip, &self.node, &self.token).await {
                    return r;
                }
                None
            }
            reads::Action::Entry(e) => {
                if let Some(r) = reads.step(e, &parts, &body, ip, &self.node, &self.token).await {
                    return r;
                }
                None
            }
            reads::Action::Chore(c) => {
                if let Some(r) = reads.chore(c, &parts, &body, ip, &self.node, &self.token).await {
                    return r;
                }
                None
            }
            reads::Action::Note => {
                if let Some(r) = reads.note(&parts, &body, ip, &self.node, &self.token).await {
                    return r;
                }
                None
            }
            reads::Action::Edit(e) => {
                if let Some(r) = reads.edit(e, &parts, &body, ip, &self.node, &self.token).await {
                    return r;
                }
                None
            }
            reads::Action::Sms => {
                if let Some((r, told)) = reads.sms(&parts, &body, ip).await {
                    for what in told {
                        self.node.told(&self.token, what);
                    }
                    return r;
                }
                None
            }
            reads::Action::Review(what) => {
                if let Some((r, what)) = reads.review(what, &parts, &body, ip).await {
                    self.node.told(&self.token, what);
                    return r;
                }
                None
            }
            reads::Action::Pay(p) => reads.pay(p, &parts, &body, ip, &self.node, &self.token).await,
            _ => reads.act(&action, &parts, &body).await,
        };
        if let Some((r, after)) = done {
            if let Some(after) = after {
                self.node.after(&self.token, after);
            }
            return r;
        }
        if let Some(r) = self.last(reads, &parts, Some(&body), ip).await {
            return r;
        }
        self.pass(Request::from_parts(parts, full(body)), peer).await
    }

    async fn pass<B>(&self, mut req: Request<B>, peer: IpAddr) -> Response<Body>
    where
        B: hyper::body::Body<Data = Bytes> + Send + Sync + 'static,
        B::Error: Into<BoxError>,
    {
        // বাইরের কেউ যেন ভেতরের হেডার সেজে পাঠাতে না পারে
        proxy::drop_internal(req.headers_mut());
        self.send(req, peer).await
    }
    async fn send<B>(&self, req: Request<B>, peer: IpAddr) -> Response<Body>
    where
        B: hyper::body::Body<Data = Bytes> + Send + Sync + 'static,
        B::Error: Into<BoxError>,
    {
        // RUST_TRACE_PASS=true: কোন অনুরোধ এখনো Node মেটাচ্ছে, লগে (প্রশ্নের অংশ ছাড়া)
        static TRACE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("RUST_TRACE_PASS").as_deref() == Ok("true"));
        let what = TRACE.then(|| format!("{} {}", req.method(), req.uri().path()));
        let res = self.node.forward(req, peer).await;
        if let Some(what) = what {
            println!("[pass] {} {what}", res.status().as_u16());
        }
        if res.status() == StatusCode::FORBIDDEN {
            self.recheck.notify_one();
        }
        res
    }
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

fn spawn_node(cfg: &config::Config, token: &str, cron: bool) -> std::io::Result<tokio::process::Child> {
    let mut c = tokio::process::Command::new(&cfg.node_command[0]);
    c.args(&cfg.node_command[1..])
        .current_dir(&cfg.root)
        .env("PORT", cfg.node_port.to_string())
        .env("BIND_HOST", "127.0.0.1")
        .env("LIVO_GATEWAY_TOKEN", token)
        .env("LIVO_CRON", if cron { cron::mine() } else { String::new() })
        .env("LIVO_SOCKET", if hub::on() { "1" } else { "" })
        .env("LIVO_QUEUE", if cron { "1" } else { "" })
        .env("TRUST_PROXY_HOPS", (cfg.hops + 1).to_string());
    // Rust হঠাৎ মারা গেলে Node যেন একা পড়ে না থাকে
    unsafe {
        c.pre_exec(|| {
            #[cfg(target_os = "linux")]
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    c.spawn()
}

async fn run() -> Result<u8, BoxError> {
    std::sync::LazyLock::force(&watch::STARTED);
    let cfg = config::Config::from_env()?;
    let assets = Arc::new(assets::Assets::load(&cfg.root, cfg.built_js)?);
    let listener = TcpListener::bind(("0.0.0.0", cfg.port)).await?;
    let (mut term, mut int) = (signal(SignalKind::terminate())?, signal(SignalKind::interrupt())?);
    let mut secret = [0u8; 32];
    getrandom::fill(&mut secret).map_err(|e| e.to_string())?;
    let token: String = secret.iter().map(|b| format!("{b:02x}")).collect();
    let reads = reads::Reads::from_env(&cfg.root).map_err(|e| println!("ℹ️ পড়ার রুটও Node চালাবে: {e}")).ok();
    if let Some(r) = &reads {
        sync::set_site(r.public_url.as_deref(), r.production);
        catalog::set_root(cfg.root.clone());
        vault::set_root(cfg.root.clone());
    }
    let cron = reads.is_some() && !std::env::var("RUST_CRON").is_ok_and(|v| v.eq_ignore_ascii_case("false"));
    if reads.is_some() && !std::env::var("RUST_SOCKET").is_ok_and(|v| v.eq_ignore_ascii_case("false")) {
        hub::open();
    }
    let mut node = spawn_node(&cfg, &token, cron)?;
    println!("✅ Rust সার্ভার পোর্ট {} ({}টা ফাইল), ভেতরে Node পোর্ট {}", cfg.port, assets.len(), cfg.node_port);

    let app = Arc::new(App { reads, node: Arc::new(proxy::Node::new(cfg.node_port, cfg.hops)), guard: guard::Guard::from_env(cfg.hops), cfg, assets, token, recheck: Notify::new() });
    news::start(app.node.clone(), &app.token, app.reads.as_ref().map(|r| r.jobs.clone()));
    if let Some(r) = &app.reads {
        shield::start(r.jobs.clone());
        after::start(after::Side { pool: r.jobs.clone(), tz: r.business_tz.clone(), words: Arc::new(texts::Languages::new(&app.cfg.root)), root: app.cfg.root.clone() });
        if hub::on() {
            let db = r.jobs.clone();
            tokio::spawn(async move { bot::register(&db).await });
        }
    }
    if let (true, Some(r)) = (cron, &app.reads) {
        tokio::spawn(cron::start(r.jobs.clone(), app.node.clone(), app.token.clone()));
        tokio::spawn(queue::start(r.jobs.clone(), r.business_tz.clone(), app.node.clone(), app.token.clone()));
    }
    let mut lines = Vec::new();
    if hub::on() {
        let a = app.clone();
        lines.push(tokio::spawn(async move {
            loop {
                a.node.events(&a.token, hub::relay).await;
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        }));
    }
    let watcher = app.clone();
    lines.push(tokio::spawn(async move { watcher.follow_bans().await }));
    let (stop, stopping) = signals::channel(false);
    let open = TaskTracker::new();
    let mut http = http1::Builder::new();
    // ধীরে পাঠানো হেডারে সংযোগ আটকে না থাকে (utils/serverTimeouts.js)
    http.timer(TokioTimer::new()).header_read_timeout(Duration::from_secs(30)).preserve_header_case(true);

    let code = loop {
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
                let _ = stream.set_nodelay(true);
                let app = app.clone();
                let service = service_fn(move |req| {
                    let app = app.clone();
                    async move {
                        let path = req.uri().path().to_string();
                        Ok::<_, Infallible>(db::request(&path, limits::request(app.handle(req, peer.ip()))).await)
                    }
                });
                let conn = http.serve_connection(TokioIo::new(stream), service).with_upgrades();
                let mut stopping = stopping.clone();
                open.spawn(async move {
                    let mut conn = std::pin::pin!(conn);
                    tokio::select! {
                        _ = conn.as_mut() => return,
                        _ = stopping.wait_for(|s| *s) => conn.as_mut().graceful_shutdown(),
                    }
                    let _ = conn.await;
                });
            }
            // Node থামলে এটাও থামে: প্ল্যাটফর্ম দুটোকেই আবার চালু করে
            status = node.wait() => {
                let status = status?;
                eprintln!("❌ Node থেমে গেছে: {status}");
                return Ok(status.code().and_then(|c| u8::try_from(c).ok()).filter(|c| *c != 0).unwrap_or(1));
            }
            _ = term.recv() => break libc::SIGTERM,
            _ = int.recv() => break libc::SIGINT,
        }
    };

    // আগে চলমান অনুরোধ শেষ, তারপর Node-কে থামতে বলা (server.js gracefulShutdown)
    drop(listener);
    let _ = stop.send(true);
    open.close();
    let _ = tokio::time::timeout(Duration::from_secs(8), open.wait()).await;
    queue::stop().await;
    // Node-এর সাথে খোলা লাইন থাকলে সে বন্ধ হতে পারে না
    lines.iter().for_each(tokio::task::JoinHandle::abort);
    if let Some(pid) = node.id().and_then(|p| i32::try_from(p).ok()) {
        unsafe { libc::kill(pid, code) };
    }
    let status = tokio::time::timeout(Duration::from_secs(15), node.wait()).await;
    Ok(match status {
        Ok(Ok(s)) if s.success() => 0,
        _ => {
            let _ = node.kill().await;
            1
        }
    })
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
    let only = std::env::args().nth(1).is_some_and(|a| a == "migrate");
    if let Err(e) = schema_first() {
        eprintln!("❌ {e}");
        return ExitCode::FAILURE;
    }
    if only {
        return ExitCode::SUCCESS;
    }
    let rt = match tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("❌ {e}");
            return ExitCode::FAILURE;
        }
    };
    let code = match rt.block_on(run()) {
        Ok(c) => ExitCode::from(c),
        Err(e) => {
            eprintln!("❌ Rust সার্ভার চালু হয়নি: {e}");
            ExitCode::FAILURE
        }
    };
    rt.shutdown_background();
    code
}
