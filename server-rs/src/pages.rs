//! পাতা (GET, HTML)। তথ্য এখানে পড়া হয়, HTML বানায় render.rs; Node-এর পাতার সাথে হুবহু এক (tests/parity/pages.js)।
//! কিছু লিখতে হলে, ঠিকানা অচেনা হলে বা ভুল হলে None, আর turned.rs কারণটা জানায়।
use base64::prelude::{Engine, BASE64_STANDARD};
use hyper::header::{self, HeaderMap};
use hyper::{Method, Request, Response};
use serde_json::{json, Map, Value};
use std::net::IpAddr;
use std::time::{Duration, Instant};
use tokio_postgres::Client;

use crate::db::Noted;
use crate::limits::{Who, GUEST, MODALS, USER};
use crate::lobby::{self, Lobby};
use crate::member::{self, Query};
use crate::pg::{first, rows};
use crate::reads::{closed_to_agents, Reads, Reply};
use crate::session::{is_english, User};
use crate::texts::Texts;
use crate::wallet;
use crate::Body;

/// কোন পাতা, কোন ফিচার চালু থাকতে হবে, লগইন লাগে কি না
#[derive(Clone, Copy, PartialEq, Debug)]
enum Page<'a> {
    /// (টেমপ্লেট, currentPage)
    Plain(&'static str, Option<&'static str>),
    Matches(&'static str, &'static str, &'static str),
    Sports(&'static str, &'static str),
    HelpCenter,
    MyBets,
    /// শুধু সেশনের user লাগে
    Mine(&'static str),
    Chat(&'static str),
    News,
    Leaderboard,
    Notifications,
    Coins(i64),
    Transactions(i64),
    Cards,
    Tournaments,
    Tournament(i32),
    Profile,
    Responsible,
    AppUpdate,
    /// member.rs
    Member(&'a str),
    Modal(&'static str),
    Invitation,
    /// wallet.rs
    Money(&'static str),
    Game(i32),
    Accumulator,
    Article(i32),
    /// lobby.rs
    Home,
    Games,
    /// লগইন, রেজিস্ট্রেশন, পাসওয়ার্ড ভোলা (auth.js)
    Door(&'static str),
    /// রিসেট লিংকের টোকেন (recover.rs)
    Reset(&'a str),
    /// ইভেন্টের টিকেট (services/tickets.js)
    Tickets,
    TicketEvent(i32),
    MyTickets,
    Checkout(&'a str),
}

fn number_in(path: &str, before: &str) -> Option<i32> {
    let id = path.strip_prefix(before)?;
    (!id.is_empty() && !id.contains('/')).then_some(())?;
    // এত বড় id হয় না: -১, কিছুই মেলে না
    let n = livo_core::js::number(&crate::accounts::lenient(&id.replace('+', "%2B")));
    (n > 0.0 && n.fract() == 0.0 && n.is_finite()).then(|| if n <= f64::from(i32::MAX) { n as i32 } else { -1 })
}

impl<'a> Page<'a> {
    fn find(path: &'a str) -> Option<Page<'a>> {
        Some(match path {
            "/" => Page::Home,
            "/games" => Page::Games,
            "/login" => Page::Door("login"),
            "/register" => Page::Door("registration"),
            "/forgot-password" => Page::Door("forgot-password"),
            "/reset-password/code" => Page::Door("reset-password-code"),
            "/privacy" => Page::Plain("privacy", None),
            "/terms" => Page::Plain("terms", None),
            "/rules" => Page::Plain("rules", None),
            "/promotions" => Page::Plain("promotions", Some("promotion")),
            "/extra/promotion" => Page::Plain("extra/promotion", None),
            "/extra/faq" => Page::Plain("extra/faq", None),
            "/help-center" => Page::HelpCenter,
            "/my-bets" => Page::MyBets,
            "/sports" => Page::Sports("sports", "Sports Hub"),
            "/sports/football" => Page::Sports("football", "Football"),
            "/sports/tennis" => Page::Sports("tennis", "Tennis"),
            "/sports/cricket" => Page::Matches("cricket", "cricket", "Cricket Live"),
            "/matches" => Page::Matches("matches", "all", ""),
            "/matches/worldcup" => Page::Matches("worldcup", "cricket", "World Cup"),
            "/matches/cricket" => Page::Matches("cricket", "cricket", "Cricket"),
            "/matches/tennis" => Page::Matches("tennis", "tennis", "Tennis"),
            "/matches/football" => Page::Matches("football", "football", "Football"),
            "/chat" | "/profile/chat" => Page::Chat("profile/chat"),
            "/profile/feedback" => Page::Mine("profile/feedback"),
            "/profile/support" => Page::Mine("profile/support"),
            "/profile/claim-center" => Page::Mine("profile/claim-center"),
            "/news" => Page::News,
            "/leaderboard" => Page::Leaderboard,
            "/notifications" => Page::Notifications,
            "/coins" => Page::Coins(20),
            "/coins/history" => Page::Coins(500),
            "/profile/transactions" => Page::Transactions(50),
            "/profile/account-record" => Page::Transactions(100),
            "/profile/cards" => Page::Cards,
            "/tournaments" => Page::Tournaments,
            "/tickets" => Page::Tickets,
            "/tickets/my-tickets" => Page::MyTickets,
            "/profile" => Page::Profile,
            "/profile/responsible" => Page::Responsible,
            "/app/update" => Page::AppUpdate,
            "/extra/invitation" => Page::Invitation,
            "/payment/deposit" => Page::Money("payment/deposit"),
            "/payment/withdraw" => Page::Money("payment/withdraw"),
            "/payment/wallet" => Page::Money("payment/wallet"),
            "/payment/history" => Page::Money("payment/history"),
            "/accumulator" => Page::Accumulator,
            p if p.starts_with("/reset-password/") => Page::Reset(crate::recover::token(&p["/reset-password/".len()..])?),
            p if p.starts_with("/tickets/checkout/") => Page::Checkout(crate::chores::reference(&p["/tickets/checkout/".len()..])?),
            p => match p.strip_prefix("/profile/") {
                Some(name) if member::is_page(name) => Page::Member(name),
                Some(name) => Page::Modal(member::modal(name.strip_prefix("modal/")?)?),
                None => number_in(p, "/tournaments/").map(Page::Tournament).or_else(|| number_in(p, "/tickets/event/").map(Page::TicketEvent)).or_else(|| number_in(p, "/matches/").map(Page::Game)).or_else(|| number_in(p, "/news/").map(Page::Article))?,
            },
        })
    }
    fn needs_login(self) -> bool {
        match self {
            Page::Plain(v, _) => v == "extra/promotion",
            Page::Matches(..) | Page::Sports(..) | Page::HelpCenter | Page::News | Page::Leaderboard | Page::Tournaments | Page::Tickets | Page::TicketEvent(_) | Page::AppUpdate | Page::Game(_) | Page::Article(_) | Page::Home | Page::Games | Page::Door(_) | Page::Reset(_) => false,
            _ => true,
        }
    }
    /// ঠিকানার শেষে যা থাকলেও Rust মেটায়
    fn query(self) -> &'static [&'static str] {
        match self {
            Page::Cards => &["from"],
            Page::Door("reset-password-code") => &["u"],
            Page::Door("registration") => &["ref"],
            Page::Home => &["q", "category", "provider", "letter", "page", "tab", "brand"],
            Page::Games => &["category", "provider", "q", "page"],
            Page::News => &["sport"],
            Page::Money("payment/history") => &["type", "quick", "from", "to", "before"],
            Page::Member("login-history") | Page::Modal("profile/modals/login-history") => &["page"],
            Page::Member("history" | "stats") => &["tab", "status", "quick", "from", "to", "all"],
            _ => &[],
        }
    }
    fn feature(self, path: &str) -> Option<&'static str> {
        match self {
            Page::Plain("extra/promotion", _) => Some("promotions"),
            Page::Matches(..) | Page::Sports(..) | Page::Game(_) => Some("sports"),
            Page::Money("payment/deposit") => Some("deposit"),
            Page::Money("payment/withdraw") => Some("withdrawal"),
            Page::Accumulator => Some("accumulator"),
            Page::Chat(_) if path == "/chat" => Some("live_chat"),
            Page::News | Page::Article(_) => Some("news"),
            Page::Games => Some("games"),
            Page::Leaderboard => Some("leaderboard"),
            Page::Notifications => Some("notifications"),
            Page::Member(name) => member::feature(name),
            Page::Modal("profile/modals/vip") => Some("vip"),
            Page::Modal("profile/modals/referral") | Page::Invitation => Some("referral"),
            Page::Tournaments | Page::Tournament(_) => Some("tournaments"),
            Page::Tickets | Page::TicketEvent(_) | Page::MyTickets | Page::Checkout(_) => Some("tickets"),
            _ => None,
        }
    }
}

/// services/tickets.js myOrders
async fn orders(db: &Client, user: i32, only: Option<&str>) -> Option<Vec<Value>> {
    rows(
        db,
        "SELECT o.id, o.order_ref, o.event_id, o.category_id, o.qty, o.unit_price, o.total, o.status, o.reserved_until, o.created_at, e.title, e.event_date, e.venue, c.name AS category_name,
                COALESCE(json_agg(json_build_object('code', it.ticket_code, 'qr', it.qr_url, 'seat', it.seat_label, 'status', it.status)) FILTER (WHERE it.id IS NOT NULL), '[]') AS tickets
           FROM ticket_orders o JOIN ticket_events e ON e.id = o.event_id JOIN ticket_categories c ON c.id = o.category_id LEFT JOIN issued_tickets it ON it.order_id = o.id
          WHERE o.user_id = $1 AND ($2::text IS NULL OR o.order_ref = $2) GROUP BY o.id, e.title, e.event_date, e.venue, c.name ORDER BY o.created_at DESC",
        &[&user, &only],
    )
    .await
}

/// ?a=b&c=d থেকে শুধু চেনা নামগুলো; একই নাম দুবার এলে প্রথমটা, পাতার সংখ্যা ভুল হলে বাদ (middleware/queryNormalize.js)
pub fn plain(query: Option<&str>, known: &[&str]) -> Query {
    let mut out = Query::new();
    for (k, v) in form_urlencoded(query.unwrap_or_default()) {
        let k = k.split('[').next().unwrap_or("").to_string();
        if known.contains(&k.as_str()) && !out.contains_key(&k) {
            out.insert(k, v.replace('\0', ""));
        }
    }
    let whole = |v: &str| { let v = livo_core::js::trim(v); (1..=6).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_digit()) };
    out.retain(|k, v| !matches!(k.as_str(), "page" | "limit" | "offset" | "size") || whole(v));
    out
}
fn form_urlencoded(q: &str) -> impl Iterator<Item = (String, String)> + '_ {
    q.split('&').filter(|p| !p.is_empty()).map(|p| {
        let (k, v) = p.split_once('=').unwrap_or((p, ""));
        (crate::accounts::lenient(k), crate::accounts::lenient(v))
    })
}

/// রেফারেল কোডের চেহারা (routes/auth.js cleanRef)
pub fn referral(v: &str) -> bool {
    (1..=40).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
}

/// services/passwordResetCodes.js ttlMinutes
pub fn code_minutes() -> i64 {
    let n = std::env::var("ADMIN_RESET_CODE_TTL_MINUTES").ok().and_then(|v| v.trim().parse::<f64>().ok()).map_or(0.0, f64::floor);
    if n.is_finite() && n > 0.0 { n.clamp(10.0, 120.0) as i64 } else { 30 }
}
/// services/passwordResetCodes.js getSupportContact
async fn support(db: &Client) -> Option<Value> {
    let list = rows(db, "SELECT key, value::text AS value FROM site_settings WHERE key IN ('support_telegram_url','support_whatsapp','support_messenger','support_phone')", &[]).await?;
    let get = |k: &str| list.iter().find(|r| r["key"] == k).and_then(|r| r["value"].as_str()).map(livo_core::js::trim).unwrap_or("");
    Some(json!({ "telegramUrl": telegram(get("support_telegram_url")), "whatsapp": phone(get("support_whatsapp")), "messengerUrl": messenger(get("support_messenger")), "phone": phone(get("support_phone")) }))
}
/// ঠিকানার শেষের নাম: চেনা সাইটের একটা দিয়ে শুরু, বড়-ছোট হাতের অক্ষর এক
fn after<'a>(v: &'a str, sites: &[&str]) -> Option<&'a str> {
    let cut = |v: &'a str, p: &str| v.get(..p.len()).filter(|s| s.eq_ignore_ascii_case(p)).map(|_| &v[p.len()..]);
    let v = cut(v, "https://").or_else(|| cut(v, "http://")).unwrap_or(v);
    let name = sites.iter().find_map(|s| cut(v, s))?;
    Some(name.strip_suffix('/').unwrap_or(name))
}
fn named(v: &str, len: std::ops::RangeInclusive<usize>, more: &[u8]) -> bool {
    len.contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric() || more.contains(&b))
}
fn telegram(v: &str) -> Option<String> {
    let name = after(v, &["t.me/", "telegram.me/"]).filter(|n| named(n, 3..=64, b"_+")).or_else(|| v.strip_prefix('@').filter(|n| named(n, 3..=64, b"_")))?;
    Some(format!("https://t.me/{name}"))
}
fn messenger(v: &str) -> Option<String> {
    let sites = ["m.me/", "messenger.com/t/", "facebook.com/", "m.facebook.com/", "web.facebook.com/", "www.m.me/", "www.messenger.com/t/", "www.facebook.com/", "www.m.facebook.com/", "www.web.facebook.com/"];
    let name = after(v, &sites).filter(|n| named(n, 3..=80, b".-_")).or_else(|| Some(v).filter(|n| named(n, 3..=80, b".-_")))?;
    Some(format!("https://m.me/{name}"))
}
/// আন্তর্জাতিক রূপ, শুধু অঙ্ক
fn phone(v: &str) -> Option<String> {
    let d: String = v.chars().filter(char::is_ascii_digit).collect();
    let local = |d: &str| d.len() == 10 && d.starts_with('1') && matches!(d.as_bytes()[1], b'3'..=b'9');
    let d = match d.strip_prefix('0') {
        Some(r) if local(r) => format!("88{d}"),
        _ if local(&d) => format!("880{d}"),
        _ => d.strip_prefix("00").map(String::from).unwrap_or(d),
    };
    (8..=15).contains(&d.len()).then_some(d)
}

/// utils/publicName.js
pub fn public_name(name: &str) -> String {
    let c: Vec<char> = name.chars().collect();
    if c.len() < 4 { format!("{}***", c.iter().take(1).collect::<String>()) } else { format!("{}{}***{}", c[0], c[1], c[c.len() - 1]) }
}
/// withPublicNames: নিজেরটা ছাড়া সবার নাম ঢাকা
fn cover(list: &mut [Value], id: &str, own: Option<i32>) -> Option<()> {
    for r in list {
        if own.is_none() || r[id].as_i64() != own.map(i64::from) {
            r["username"] = public_name(r["username"].as_str().unwrap_or("")).into();
        }
    }
    Some(())
}

pub struct Asked<'a> {
    pub db: &'a Client,
    pub user: Option<&'a User>,
    pub say: &'a Texts,
    pub tz: &'a str,
    pub query: &'a Query,
    pub sid: Option<&'a str>,
    pub base_url: Option<String>,
    pub max_age_ms: f64,
    pub english: bool,
    /// নিজেদের Android অ্যাপ থেকে
    pub in_app: bool,
    /// ref_code কুকি
    pub referrer: &'a str,
    /// লগইনের পাতায় দেখানোর প্রশ্ন, লাগলে
    pub captcha: Value,
    pub lobby: &'a Lobby,
    pub languages: &'a crate::texts::Languages,
    /// শুধু অ্যাডমিন পাতায়: Node-এর নিজের অবস্থা জানার পথ ও টোকেন
    pub path: &'a str,
    /// IP, আর প্রক্সিগুলোর তালিকা যেমন এসেছে
    pub from: (&'a str, &'a str),
    /// জিনিসটা নেই: এখানে ফেরত (ঠিকানা, ভুল-বার্তা; বার্তা ফাঁকা হতে পারে)
    pub away: std::sync::OnceLock<(&'static str, String)>,
}
impl Asked<'_> {
    /// নেই: ফেরত পাঠানো। সবসময় None, যাতে `?` দিয়ে বেরোনো যায়
    pub fn gone<T>(&self, to: &'static str, message: &str) -> Option<T> {
        let message = if message.is_empty() { String::new() } else { self.say.get(message) };
        self.away.set((to, message)).ok();
        None
    }
    /// নেই: অ্যাডমিনের পাতায় ৪০৪-এর এক লাইন; kind: text বা json
    pub fn lost<T>(&self, kind: &'static str, message: &str) -> Option<T> {
        self.away.set((kind, message.into())).ok();
        None
    }
}

impl Page<'_> {
    /// টেমপ্লেট ও তার নিজের তথ্য
    async fn data(self, a: &Asked<'_>) -> Option<(&'static str, Value)> {
        let (db, me) = (a.db, a.user);
        let id = me.map(|u| u.id);
        let user = me.map_or(Value::Null, |u| u.raw.clone());
        Some(match self {
            Page::Door(view) => {
                let now = crate::session::now_ms() as i64;
                (view, match view {
                    "login" => json!({ "captcha": a.captcha, "formRenderedAt": now }),
                    "registration" => json!({ "ref": a.referrer, "captcha": a.captcha, "formRenderedAt": now }),
                    "forgot-password" => json!({ "sent": false, "captcha": a.captcha, "formRenderedAt": now, "support": support(db).await?, "closed": crate::recover::shut() }),
                    _ => json!({ "identifier": a.query.get("u").map_or("", String::as_str), "ttlMinutes": code_minutes(), "support": support(db).await? }),
                })
            }
            Page::Reset(token) => {
                let token = crate::accounts::lenient(&token.replace('+', "%2B"));
                if db.query_opt("SELECT 1 FROM users WHERE reset_token = $1 AND reset_token_expiry > NOW()", &[&crate::accounts::hex(&token)]).await.noted()?.is_none() {
                    return a.gone("/forgot-password", "auth_link_invalid_retry");
                }
                ("reset-password", json!({ "token": token }))
            }
            Page::Plain(view, None) => (view, json!({})),
            Page::Plain(view, Some(page)) => (view, json!({ "currentPage": page })),
            Page::HelpCenter => ("help-center", json!({ "title": a.say.get("help_center_title"), "user": user })),
            Page::MyBets => ("my-bets", json!({ "title": a.say.get("my_bets"), "currentPage": "my-bets" })),
            Page::Sports(page, title) => ("sports/index", json!({ "currentPage": page, "title": title })),
            Page::Matches(page, sport, title) => {
                let title = if title.is_empty() { a.say.get("matches_upcoming_title") } else { title.into() };
                ("matches", json!({ "currentPage": page, "sport": sport, "title": title, "user": user }))
            }
            Page::Mine(view) => (view, json!({ "user": user })),
            Page::Chat(view) => (view, json!({ "user": user, "supportCategories": support_categories() })),
            Page::News => {
                let sport = a.query.get("sport");
                let mut news = rows(db, "SELECT n.id, n.title, n.content, n.image_url, n.sport, n.views, n.created_at, u.username as author FROM news n LEFT JOIN users u ON n.author_id=u.id WHERE $1::text IS NULL OR n.sport=$1 ORDER BY n.created_at DESC", &[&sport]).await?;
                for n in &mut news {
                    n["author"] = match n["author"].as_str().filter(|a| !a.is_empty()) {
                        Some(a) => public_name(a).into(),
                        None => "".into(),
                    };
                }
                ("news", json!({ "news": news, "sport": sport }))
            }
            Page::Leaderboard => {
                let mut users = crate::db::within(db, "public", rows(
                    db,
                    "SELECT u.id, u.username, u.avatar, u.total_points, COUNT(b.id) FILTER (WHERE b.status='won') AS wins, COUNT(b.id) FILTER (WHERE b.status <> 'void') AS total_bets
                       FROM users u LEFT JOIN bets b ON b.user_id = u.id
                      WHERE u.role='user' AND (u.is_banned IS NULL OR u.is_banned=false) AND u.agent_id IS NULL
                      GROUP BY u.id, u.username, u.avatar, u.total_points ORDER BY u.total_points DESC LIMIT 50",
                    &[],
                ))
                .await?;
                cover(&mut users, "id", id)?;
                ("leaderboard", json!({ "users": users }))
            }
            Page::Notifications => {
                db.execute("UPDATE notifications SET is_read = true WHERE user_id = $1 AND is_read IS NOT TRUE", &[&id]).await.noted()?;
                ("notifications", json!({ "notifications": rows(db, "SELECT id, user_id, title, message, type, is_read, created_at FROM notifications WHERE user_id=$1 ORDER BY created_at DESC LIMIT 30", &[&id]).await? }))
            }
            Page::Coins(limit) => {
                let list = rows(db, "SELECT id, amount, type, description, created_at FROM coin_transactions WHERE user_id=$1 ORDER BY created_at DESC LIMIT $2", &[&id, &limit]).await?;
                let coins = if limit == 20 { first(db, "SELECT coins FROM users WHERE id=$1", &[&id]).await?["coins"].clone() } else { me?.coins.clone() };
                ("coins", json!({ "transactions": list, "coins": coins }))
            }
            Page::Transactions(limit) => {
                let list = rows(db, "SELECT id, amount, type, description, created_at FROM coin_transactions WHERE user_id = $1 ORDER BY created_at DESC LIMIT $2", &[&id, &limit]).await?;
                ("profile/transactions", json!({ "user": user, "transactions": list }))
            }
            Page::Cards => {
                let list = rows(db, "SELECT id, bank_name, account_number, wallet_kind FROM bank_cards WHERE user_id = $1 ORDER BY created_at DESC", &[&id]).await?;
                let (crypto, cards): (Vec<_>, Vec<_>) = list.into_iter().partition(|c| c["wallet_kind"] == "crypto");
                ("profile/cards", json!({ "user": user, "cards": cards, "cryptoCards": crypto, "returnToWithdraw": a.query.get("from").is_some_and(|f| f == "withdraw") }))
            }
            Page::Tournaments => {
                let list = rows(
                    db,
                    "SELECT t.id, t.name, t.sport, t.description, t.entry_fee, t.prize_pool, t.max_participants, t.start_date, t.end_date, t.status, COALESCE(t.name, 'টুর্নামেন্ট') as display_name, COUNT(tp.user_id) as participant_count
                       FROM tournaments t LEFT JOIN tournament_participants tp ON t.id = tp.tournament_id GROUP BY t.id ORDER BY t.created_at DESC",
                    &[],
                )
                .await?;
                ("tournaments", json!({ "tournaments": list }))
            }
            Page::Tournament(t) => {
                let mut tournament = first(db, "SELECT id, name, sport, description, entry_fee, prize_pool, max_participants, start_date, end_date, status, created_at, settled_at, refunded_at FROM tournaments WHERE id=$1", &[&t]).await?;
                if tournament.is_null() {
                    return a.gone("/tournaments", "");
                }
                if tournament["name"].as_str().is_none_or(str::is_empty) {
                    tournament["name"] = "টুর্নামেন্ট".into();
                }
                let mut people = rows(
                    db,
                    "SELECT tp.id, tp.user_id, tp.joined_at, tp.final_rank, tp.prize_awarded, u.username, u.avatar, u.total_points, COALESCE(tp.points, 0) as points
                       FROM tournament_participants tp JOIN users u ON tp.user_id = u.id WHERE tp.tournament_id = $1 ORDER BY tp.points DESC",
                    &[&t],
                )
                .await?;
                let joined = people.iter().any(|p| p["user_id"].as_i64() == id.map(i64::from));
                cover(&mut people, "user_id", id)?;
                ("tournament-detail", json!({ "tournament": tournament, "participants": people, "joined": joined }))
            }
            Page::Tickets => {
                let list = rows(
                    db,
                    "SELECT e.id, e.title, e.competition, e.home_team, e.away_team, e.venue, e.city, e.country, e.event_date, e.banner_url, e.status, COALESCE(MIN(c.price), 0) AS min_price, COALESCE(SUM(c.total_qty - c.sold_qty), 0) AS available
                       FROM ticket_events e LEFT JOIN ticket_categories c ON c.event_id = e.id WHERE e.status = 'on_sale' AND e.event_date > NOW() GROUP BY e.id ORDER BY e.event_date ASC LIMIT 50",
                    &[],
                )
                .await?;
                ("tickets/index", json!({ "user": user, "events": list }))
            }
            Page::TicketEvent(event) => {
                let event = i64::from(event);
                let e = first(db, "SELECT id, title, competition, home_team, away_team, venue, city, country, event_date, banner_url, status FROM ticket_events WHERE id = $1", &[&event]).await?;
                if e.is_null() {
                    return a.gone("/tickets", "common_server_error_short");
                }
                let list = rows(db, "SELECT id, name, price, currency, total_qty, sold_qty, max_per_user, (total_qty - sold_qty) AS available FROM ticket_categories WHERE event_id = $1 ORDER BY price ASC", &[&event]).await?;
                ("tickets/event", json!({ "user": user, "event": e, "categories": list, "reservationMinutes": crate::chores::hold_minutes() }))
            }
            Page::MyTickets => ("tickets/my-tickets", json!({ "user": user, "orders": orders(db, id?, None).await? })),
            Page::Checkout(r) => {
                let order = match orders(db, id?, Some(r)).await?.into_iter().next() {
                    Some(o) => o,
                    None => return a.gone("/tickets", "common_server_error_short"),
                };
                ("tickets/checkout", json!({ "user": user, "order": order, "balance": me?.coins }))
            }
            Page::Profile => {
                let u = first(
                    db,
                    "SELECT id, username, email, phone, full_name, avatar, role, coins, demo_balance, total_points, loyalty_points, vip_level, referral_code, email_verified, created_at, preferred_language, agent_id FROM users WHERE id=$1",
                    &[&id],
                )
                .await?;
                ("profile/index", json!({ "user": u, "profileUser": u }))
            }
            Page::Responsible => ("profile/responsible", json!({ "user": user, "rg": first(db, "SELECT daily_deposit_limit, self_exclude_until FROM users WHERE id = $1", &[&id]).await? })),
            Page::AppUpdate => ("app/update", json!({ "release": member::app_release(db).await? })),
            Page::Member(name) => member::page(a, name).await?,
            Page::Modal(view) => (view, member::modal_data(a, view).await?),
            Page::Money(view) => {
                let data = match view {
                    "payment/deposit" => wallet::deposit(a).await?,
                    "payment/withdraw" => wallet::withdraw(a).await?,
                    "payment/wallet" => wallet::wallet(a).await?,
                    _ => wallet::history(a).await?,
                };
                (view, data)
            }
            Page::Home => {
                let installed = match id {
                    Some(id) => db.query_one("SELECT EXISTS (SELECT 1 FROM app_installs WHERE user_id = $1)", &[&id]).await.noted()?.try_get(0).noted()?,
                    None => false,
                };
                let offer = json!({ "show": !a.in_app && !installed, "claim": me.is_some() && !installed, "bonus": lobby::app_bonus() });
                ("index", json!({ "user": user, "casino": a.lobby.home(db, a.query, a.english).await?, "promoPopup": lobby::popup(db, a.english, a.say).await?, "appPopup": offer }))
            }
            Page::Games => {
                let mut data = a.lobby.games(db, a.query).await?;
                data["user"] = user;
                ("games/lobby", data)
            }
            Page::Game(id) => ("match-detail", wallet::game(a, id, a.max_age_ms).await?),
            Page::Accumulator => ("accumulator", wallet::accumulator(a).await?),
            Page::Article(id) => ("news-detail", wallet::article(a, id).await?),
            Page::Invitation => ("extra/invitation", member::invitation(a).await?),
        })
    }
}

/// services/supportReports.js CATEGORIES
fn support_categories() -> Value {
    json!({"deposit":{"labelKey":"chat_deposit_issue","adminLabel":"জমার সমস্যা","icon":"💳","form":true,"required":["senderNumber","receiverNumber","transactionId","occurredAt"]},"withdraw":{"labelKey":"chat_withdraw_issue","adminLabel":"উত্তোলনের সমস্যা","icon":"💵","form":true,"required":["receiverNumber","occurredAt"]},"bonus":{"labelKey":"chat_bonus_issue","adminLabel":"বোনাস সমস্যা","icon":"🎁"},"login":{"labelKey":"chat_login_issue","adminLabel":"লগইন সমস্যা","icon":"🔑"},"ticket":{"labelKey":"chat_ticket_issue","adminLabel":"টিকেট ইস্যু","icon":"🎫"},"football":{"labelKey":"chat_football_issue","adminLabel":"ফুটবল ইস্যু","icon":"⚽"},"other":{"labelKey":"chat_other_issue","adminLabel":"অন্যান্য সমস্যা","icon":"🎧"}})
}

/// utils/imageHosts.js: ছবি আসতে পারে এমন ঠিকানা, এক মিনিট পরপর নতুন করে
pub static NEW_HOST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub struct ImageHosts(tokio::sync::Mutex<Option<(Instant, String)>>);
impl ImageHosts {
    pub fn new() -> ImageHosts {
        ImageHosts(tokio::sync::Mutex::new(None))
    }
    pub async fn get(&self, db: &Client) -> Option<String> {
        let mut kept = self.0.lock().await;
        // অ্যাডমিন নতুন ছবি দিলে এক মিনিটের অপেক্ষা নয়
        let fresh = !NEW_HOST.swap(false, std::sync::atomic::Ordering::Relaxed);
        if let Some((_, s)) = kept.as_ref().filter(|(at, _)| fresh && at.elapsed() < Duration::from_secs(60)) {
            return Some(s.clone());
        }
        let origin = |c: &str| format!("substring(btrim({c}) from '^(?:[hH][tT][tT][pP][sS]?:)?//[^/?#]+')");
        let sql = format!(
            "SELECT origin FROM (SELECT origin, MIN(pri) AS pri, SUM(n) AS n FROM (
               SELECT 0 AS pri, {} AS origin, COUNT(*) AS n FROM news GROUP BY 2 UNION ALL SELECT 0, {}, COUNT(*) FROM promotions GROUP BY 2
               UNION ALL SELECT 0, {}, COUNT(*) FROM ticket_events GROUP BY 2 UNION ALL SELECT 1, {}, COUNT(*) FROM games GROUP BY 2
             ) x WHERE origin IS NOT NULL GROUP BY origin) y ORDER BY pri, n DESC, origin",
            origin("image_url"), origin("image_url"), origin("banner_url"), origin("thumbnail_url")
        );
        let mut hosts = vec!["i.pravatar.cc".to_string(), "lh3.googleusercontent.com".to_string()];
        for r in db.query(&sql, &[]).await.noted()? {
            let raw: String = r.try_get(0).noted()?;
            if let Some(h) = host_of(&raw).filter(|h| !hosts.contains(h)) {
                hosts.push(h);
            }
        }
        hosts.truncate(60);
        let s = hosts.iter().map(|h| format!("https://{h}")).collect::<Vec<_>>().join(" ");
        *kept = Some((Instant::now(), s.clone()));
        Some(s)
    }
}
pub fn host_of(raw: &str) -> Option<String> {
    let host = raw.split_once("//")?.1.split(['/', '?', '#', '\\']).next()?.to_ascii_lowercase();
    let (name, port) = host.split_once(':').map_or((host.as_str(), None), |(n, p)| (n, Some(p)));
    let good_port = port.is_none_or(|p| (1..=5).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()));
    let labels: Vec<&str> = name.split('.').collect();
    let part = |l: &str| (1..=63).contains(&l.len()) && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') && !l.starts_with('-') && !l.ends_with('-');
    let ip = labels.len() == 4 && labels.iter().all(|l| (1..=3).contains(&l.len()) && l.bytes().all(|b| b.is_ascii_digit()));
    let named = labels.len() > 1 && (4..=253).contains(&host.len()) && labels.iter().all(|l| part(l)) && labels.last().is_some_and(|l| l.len() > 1 && l.as_bytes()[0].is_ascii_alphabetic());
    (good_port && (ip || named)).then_some(host)
}

/// app.js-এর দুটো CSP: [চালু, শুধু জানানোর]
pub fn policies(nonce: &str, images: &str, host: &str, production: bool) -> [String; 2] {
    let plain = !host.is_empty() && host.split_once(':').map_or((host, "1"), |x| x).0.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-') && host.split_once(':').is_none_or(|(_, p)| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    let socket = if plain { format!("{}://{host}", if production { "wss" } else { "ws" }) } else { "'self'".into() };
    let upgrade = if production { ";upgrade-insecure-requests" } else { "" };
    let policy = |script_nonce: &str, style_attr: &str, tail: &str| {
        format!(
            "default-src 'self';base-uri 'self';font-src 'self' data:;form-action 'self';frame-ancestors 'self';img-src 'self' data: blob: {images};object-src 'none';script-src 'self' 'self' {script_nonce};script-src-attr 'none';style-src 'self' 'unsafe-inline'{upgrade};style-src-elem 'self' 'nonce-{nonce}';style-src-attr {style_attr};media-src 'self';connect-src 'self' {socket};frame-src 'self' 'self'{tail}"
        )
    };
    let n = format!("'nonce-{nonce}'");
    [policy(&n, "'unsafe-inline'", ""), policy(&format!("{n} {n}"), "'none'", ";report-uri /csp-report")]
}

/// Turnstile-এর ডোমেইন শুধু লগইন ও রেজিস্ট্রেশন পাতায়, আর শুধু চালু থাকলে (app.js turnstileSrc)। না দিলে ব্রাউজার যাচাইটাই আটকায়
fn with_turnstile(csp: [String; 2], path: &str, on: bool) -> [String; 2] {
    if !on || !matches!(path.strip_suffix('/').unwrap_or(path).to_ascii_lowercase().as_str(), "/login" | "/register") {
        return csp;
    }
    csp.map(|p| ["script-src", "frame-src"].iter().fold(p, |p, k| p.replace(&format!("{k} 'self' 'self'"), &format!("{k} 'self' https://challenges.cloudflare.com"))))
}

/// মন্তব্যের বাইরে POST ফর্ম আছে কি না (middleware/csrf.js deferGuestToken)
fn has_post_form(html: &str) -> bool {
    let lower = html.to_ascii_lowercase();
    let mut rest = lower.as_str();
    let mut clean = String::with_capacity(lower.len());
    while let Some(i) = rest.find("<!--") {
        clean += &rest[..i];
        rest = match rest[i..].find("-->") {
            Some(j) => &rest[i + j + 3..],
            None => {
                clean += &rest[i..];
                ""
            }
        };
    }
    clean += rest;
    clean.split("<form").skip(1).any(|f| {
        let tag: String = f.split('>').next().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ").replace(" =", "=").replace("= ", "=");
        ["method=post", "method=\"post", "method='post"].iter().any(|m| tag.contains(m))
    })
}

/// সব পাতার সাধারণ তথ্য যা দিয়ে তৈরি
pub struct Shell<'a> {
    pub path: &'a str,
    pub proto: &'a str,
    pub host: &'a str,
    pub nonce: &'a str,
    pub token: &'a str,
    pub user: Option<&'a crate::session::User>,
    pub in_app: bool,
    /// এজেন্টের ইউজার
    pub tied: bool,
    pub switches: &'a crate::reads::Switches,
    /// জমা বার্তা: { success: [], error: [] }
    pub flash: &'a Value,
}

impl Reads {
    /// utils/publicUrl.js getBaseUrl; ঠিকানা অস্বাভাবিক হলে None
    pub fn base_url(&self, proto: &str, host: &str) -> Option<String> {
        match &self.public_url {
            Some(u) => Some(u.clone()).filter(|u| u.split_once("://").is_some_and(|(s, rest)| (s == "https" || (s == "http" && !self.production)) && rest.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".:-/".contains(&b)))),
            None => (!self.production).then(|| format!("{proto}://{host}")),
        }
    }

    /// ঘোষণা, ভাষা ছাড়া সব টেমপ্লেটে যা লাগে
    pub async fn shell(&self, db: &Client, s: &Shell<'_>) -> Option<Map<String, Value>> {
        let Shell { path, proto, host, nonce, token, user, in_app, tied, switches, flash } = s;
        let notices = match user {
            Some(u) => {
                rows(
                    db,
                    "SELECT a.id, a.type, a.title_bn, a.title_en, a.message_bn, a.message_en, a.starts_at, a.expires_at, a.created_at FROM announcements a
                      WHERE a.active = true AND a.starts_at <= NOW() AND (a.expires_at IS NULL OR a.expires_at > NOW())
                        AND (a.target_type = 'all' OR (a.target_type = 'role' AND a.target_role = $1) OR (a.target_type = 'user' AND a.target_user_id = $2))
                        AND NOT EXISTS (SELECT 1 FROM announcement_dismissals d WHERE d.announcement_id = a.id AND d.user_id = $2 AND a.type IN ('popup','inapp')) ORDER BY a.created_at DESC",
                    &[&if u.role.is_empty() { "user" } else { u.role.as_str() }, &u.id],
                )
                .await?
            }
            None => rows(db, "SELECT a.id, a.type, a.title_bn, a.title_en, a.message_bn, a.message_en, a.starts_at, a.expires_at, a.created_at FROM announcements a WHERE a.active = true AND a.starts_at <= NOW() AND (a.expires_at IS NULL OR a.expires_at > NOW()) AND (a.target_type = 'all') ORDER BY a.created_at DESC", &[]).await?,
        };
        let mut parts = path.split('/').filter(|p| !p.is_empty());
        let current = match parts.next() {
            Some("extra") => parts.next().unwrap_or("home"),
            Some(p) => p,
            None => "home",
        };
        let mut data: Map<String, Value> = Map::new();
        for (k, v) in [
            ("assetVersion", self.asset_version.as_str().into()),
            ("cspNonce", (*nonce).into()),
            ("baseUrl", format!("{proto}://{host}").into()),
            ("user", user.map_or(Value::Null, |u| u.raw.clone())),
            ("success", flash["success"].clone()),
            ("error", flash["error"].clone()),
            ("siteName", "Bet420".into()),
            ("inApp", (*in_app).into()),
            ("communityLinks", self.community.clone()),
            ("currentPath", (*path).into()),
            ("canonicalPath", (*path).into()),
            ("currentPage", current.into()),
            ("activeAnnouncements", notices.into()),
            ("$features", json!(switches.features)),
            ("csrfToken", (*token).into()),
        ] {
            data.insert(k.into(), v);
        }
        if *tied {
            data.insert("isAgentUser".into(), true.into());
        }
        Some(data)
    }

    pub async fn page<B>(&self, req: &Request<B>, ip: IpAddr) -> Option<Response<Body>> {
        if req.method() != Method::GET {
            return None;
        }
        let path = req.uri().path();
        let page = Page::find(path)?;
        // প্রোভাইডার থেকে ফেরা (/games?from=db-live): যেখান থেকে গেমে ঢুকেছিল সেখানে
        let returned = matches!(page, Page::Games) && req.uri().query().is_some_and(|q| q.strip_prefix("from=").is_some_and(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')));
        let query = plain(if returned { None } else { req.uri().query() }, page.query());
        let h: &HeaderMap = req.headers();
        if matches!(page, Page::Home | Page::Games) && self.lobby.due() {
            // ফাঁকা প্রোভাইডারের গেম আনা; পাতা অপেক্ষা করে না
            let jobs = self.jobs.clone();
            tokio::spawn(async move { crate::catalog::missing(&jobs).await });
        }
        let encoding = crate::assets::accepted(h)?;
        let host = h.get(header::HOST)?.to_str().ok()?;
        let db = self.db.get().await?;
        let db: &Client = &db;
        let session = self.sessions.load(h, db).await?;
        let user = session.as_ref().and_then(|s| s.user.as_ref());
        if page.needs_login() && user.is_none() {
            return None;
        }
        let tied = match user {
            Some(u) if path == "/chat" => crate::reads::anyone(u, db).await?.agent,
            Some(u) => crate::reads::allowed(u, db, path == "/profile/security/login-password").await?.agent,
            None => false,
        };
        let mut switches = self.switches(db).await?;
        if tied && !switches.maintenance {
            if closed_to_agents(path) {
                let quota = (&USER, self.general.hit(Who::User(user?.id), &USER)?);
                self.sessions.touch(session.as_ref()?, db).await?;
                return self.turned_away(path, h, session.as_ref()?, quota);
            }
            switches = switches.for_agent();
        }
        if switches.maintenance || page.feature(path).is_some_and(|f| switches.features.get(f) != Some(&true)) {
            return None;
        }
        let limit = if user.is_some() { &USER } else { &GUEST };
        let who = user.map_or_else(|| Who::ip(ip), |u| Who::User(u.id));
        let mut quota = (limit, self.general.hit(who.clone(), limit)?);
        let modal = matches!(page, Page::Modal(_));
        if modal {
            quota = (&MODALS, self.modals.hit(who, &MODALS)?);
        }

        if returned {
            let to = session.as_ref()?.lobby.clone()?;
            self.sessions.touch(session.as_ref()?, db).await?;
            let accept = h.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or("");
            return self.reply(h, Reply { cache: Some("no-store, private"), ..Reply::found(to, accept) }, None, session.as_ref(), quota);
        }

        let english = is_english(session.as_ref(), h);
        let say = self.texts.get(english)?;
        let proto = h.get("x-forwarded-proto").and_then(|v| v.to_str().ok()).and_then(|v| v.split(',').next()).map_or("http", str::trim);
        let base = self.base_url(proto, host);
        let agent = h.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
        let in_app = agent.split(" Bet420App/").skip(1).any(|r| r.starts_with(|c: char| c.is_ascii_digit()));
        let mut referrer = crate::session::cookie(h, "ref_code").and_then(crate::accounts::unescape).filter(|v| referral(v)).unwrap_or_default();
        let mut cookies = Vec::new();
        // বটের সন্দেহ বা অনেক ভুলের পর CAPTCHA (services/botDetection.js captchaFor)
        let (mut captcha, mut answer) = (Value::Null, Value::Null);
        // এই তিন পাতা আগের অঙ্কের প্রশ্ন মুছে দেয়
        let clears = matches!(page, Page::Door("login" | "registration" | "forgot-password"));
        if clears {
            if let Some(code) = query.get("ref").filter(|v| referral(v)) {
                cookies.push(self.sessions.keep("ref_code", code, 30 * 86_400_000));
                crate::doorman::clicked(db, code, ip, agent, user.map(|u| u.id)).await;
                referrer = code.clone();
            }
            let place = match page {
                Page::Door("login") => "/login",
                Page::Door("registration") => "/register",
                _ => "/forgot-password",
            };
            let look = crate::doorman::look(agent, place, self.accounts.see(ip), None);
            let cloud = crate::doorman::turnstile();
            if look.suspect() || (place == "/register" && cloud) || (place == "/login" && session.as_ref().is_some_and(|s| s.captcha)) {
                (captcha, answer) = if place == "/forgot-password" { crate::doorman::sum() } else { crate::doorman::ask(&place[1..]) };
            }
            crate::doorman::log(ip, place, &look, agent, false);
        }
        let ask = Asked { db, user, say: &say, tz: &self.business_tz, query: &query, sid: session.as_ref().map(|s| s.sid()), base_url: base, max_age_ms: self.max_age_ms, english, in_app, referrer: &referrer, captcha, lobby: &self.lobby, languages: &self.texts, path, from: ("", ""), away: Default::default() };
        let (view, own) = if tied && path == "/profile" { ("agent/account", own_account(&ask).await?) } else {
            match page.data(&ask).await {
                Some(d) => d,
                None => {
                    let (to, message) = ask.away.into_inner()?;
                    let mut own = None;
                    match &session {
                        Some(s) if message.is_empty() => self.sessions.touch(s, db).await?,
                        Some(s) => self.sessions.remember(s, Some(("error", &message)), None, db).await?,
                        None if message.is_empty() => {}
                        None => own = Some(self.sessions.guest(db, None, &json!({ "flash": { "error": [message] } })).await?),
                    }
                    let accept = h.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or("");
                    let mut r = self.reply(h, Reply { cache: Some("no-store, private"), ..Reply::found(to.into(), accept) }, None, own.as_ref().or(session.as_ref()), quota)?;
                    if path.starts_with("/reset-password") {
                        r.headers_mut().insert(header::REFERRER_POLICY, header::HeaderValue::from_static("no-referrer"));
                    }
                    return Some(r);
                }
            }
        };
        if let (Page::Notifications, Some(u)) = (page, user) {
            // খোলা অন্য পাতার সংখ্যাও মুছে যায়
            let (jobs, id) = (self.jobs.clone(), u.id);
            tokio::spawn(async move { crate::hub::badges(&jobs, id).await });
        }

        let mut raw = [0u8; 40];
        getrandom::fill(&mut raw).ok()?;
        let nonce = BASE64_STANDARD.encode(&raw[..16]);
        let kept = session.as_ref().and_then(|s| s.csrf());
        let token = kept.map_or_else(|| raw[16..].iter().map(|b| format!("{b:02x}")).collect::<String>(), String::from);
        let nothing = json!({ "success": [], "error": [] });
        let flash = session.as_ref().map_or(&nothing, |s| &s.flash);
        let mut data = self.shell(db, &Shell { path, proto, host, nonce: &nonce, token: &token, user, in_app, tied, switches: &switches, flash }).await?;
        // app.js এই তিনটা CSRF ও ক্যাশের নিয়মের আগেই দেয়
        let bare = matches!(view, "privacy" | "terms" | "rules");
        if bare {
            data.remove("csrfToken");
        }
        if let Value::Object(own) = own {
            data.extend(own);
        }
        let mut html = self.renderer.page(view, &Value::Object(data), english, say.stamp()).await?;
        let mut fresh = None;
        let mut patch = json!({});
        // Turnstile হলে অঙ্কের প্রশ্ন যেমন ছিল তেমনই
        if clears && (ask.captcha.is_null() || !answer.is_null()) {
            patch["botCaptcha"] = answer;
        }
        if kept.is_none() && !bare {
            if clears || has_post_form(&html) {
                patch["csrfSecret"] = token.as_str().into();
            } else {
                html = html.replace(&token, "");
            }
        }
        if patch != json!({}) {
            match &session {
                // আগে থেকে মোছা থাকলে আর লেখা লাগে না
                Some(s) if patch == json!({ "botCaptcha": null }) => {
                    db.execute("UPDATE user_sessions SET sess = jsonb_set(sess::jsonb, '{botCaptcha}', 'null')::json WHERE sid = $1 AND COALESCE(sess::jsonb->'botCaptcha', '0') <> 'null'", &[&s.sid()]).await.noted()?;
                }
                Some(s) => self.sessions.note(s, &patch, db).await?,
                None => fresh = Some(self.sessions.guest(db, None, &patch).await?),
            }
        }
        if let Some(s) = &session {
            self.sessions.touch(s, db).await?;
            self.came_back(s, db).await;
            if s.user.is_some() {
                // services/deviceTracking.js touchDeviceActivity
                db.execute("UPDATE device_sessions SET last_activity = NOW() WHERE sid = $1 AND revoked_at IS NULL AND last_activity < NOW() - INTERVAL '5 minutes'", &[&s.sid()]).await.noted();
            }
        }
        if let Page::Article(id) = page {
            db.execute("UPDATE news SET views = views + 1 WHERE id = $1", &[&id]).await.noted();
        }
        let csp = with_turnstile(policies(&nonce, &self.images.get(db).await?, host, self.production), path, crate::doorman::turnstile());
        let mut r = self.reply(h, Reply { content_type: "text/html; charset=utf-8", cache: (!bare).then_some(if modal || matches!(page, Page::Money("payment/deposit")) { "no-store" } else { "no-store, private" }), conditional: true, csp: Some(csp), cookies, ..Reply::json(html.into()) }, encoding, fresh.as_ref().or(session.as_ref()), quota)?;
        if path.starts_with("/reset-password") {
            // ঠিকানায় কোড বা পরিচয় থাকতে পারে, তাই অন্য সাইটে যায় না (app.js CODE_URL_PATHS)
            r.headers_mut().insert(header::REFERRER_POLICY, header::HeaderValue::from_static("no-referrer"));
        }
        Some(r)
    }
}

/// এজেন্টের ইউজারের প্রোফাইল: ব্যালেন্স আর এজেন্টের দেওয়া-নেওয়া (agentUserGuard.js renderAccount)
async fn own_account(a: &Asked<'_>) -> Option<Value> {
    let id = a.user?.id;
    let me = first(a.db, "SELECT username, coins FROM users WHERE id = $1", &[&id]).await?;
    let tx = rows(a.db, "SELECT amount, type, created_at FROM coin_transactions WHERE user_id = $1 AND type IN ('agent_credit','agent_debit') ORDER BY created_at DESC, id DESC LIMIT 50", &[&id]).await?;
    let (mut given, mut taken) = (0.0, 0.0);
    for t in &tx {
        let n = crate::admin::dec(&t["amount"])?;
        if t["type"] == "agent_credit" { given += n } else { taken += n.abs() }
    }
    Some(json!({ "me": me, "tx": tx, "totals": { "given": livo_core::js::num(given), "taken": livo_core::js::num(taken) }, "currentPage": "profile" }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_hosts() {
        assert_eq!((public_name("sakib2026"), public_name("ab"), public_name("")), ("sa***6".into(), "a***".into(), "***".into()));
        assert_eq!(host_of("https://IMG.example.com:8080").as_deref(), Some("img.example.com:8080"));
        for bad in ["https://localhost", "//a..b", "https://x_y.com", "https://-a.com", "https://a.c", "x"] {
            assert_eq!(host_of(bad), None, "{bad}");
        }
    }

    #[test]
    fn forms() {
        assert!(has_post_form("<form class=\"a\" method = 'POST' action='/x'>") && has_post_form("<FORM method=post>"));
        assert!(!has_post_form("<!-- <form method=\"post\"> --><form method=\"get\">method=\"post\""));
    }
}

pub fn known(p: &str) -> bool {
    Page::find(p).is_some()
}
