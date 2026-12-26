//! অ্যাডমিন প্যানেলের পড়ার পাতা, দ্বিতীয় ভাগ: এজেন্ট, গেম, টিকেট, লিডারবোর্ড, পেমেন্ট, চ্যাট, ফাইল নামানো ইত্যাদি (admin.rs দরজা ও অনুমতি দেখে)।
use livo_core::js;
use serde_json::{json, Map, Value};
use tokio_postgres::Client;

use crate::admin::{day, dec, digits, house_of, int, js_date, num, page_of, pages, stamps, Out, Sift, Spot, Viewer, PAYMENT};
use crate::db::Noted;
use crate::member::winners;
use crate::pages::Asked;
use crate::pg::{first, rows};
use crate::{redact, rewards, wallet};
use Out::{File, Json, Moved, Page, Raw};

pub fn find(path: &str) -> Option<Spot> {
    let spot = |name, permission| Some(Spot { name, permission, id: 0, side: false });
    let side = |name, permission| Some(Spot { name, permission, id: 0, side: true });
    let id = |s: &str| s.parse::<i32>().ok().filter(|n| *n > 0 && n.to_string() == s);
    match path {
        "/admin/announcements" => spot("announcements", "content_manage"),
        "/admin/popups" => spot("popups", "settings_edit"),
        "/admin/features" => spot("features", "settings_edit"),
        "/admin/localization" => spot("localization", "settings_edit"),
        "/admin/localization/export/bn" => spot("locale-bn", "settings_edit"),
        "/admin/localization/export/en" => spot("locale-en", "settings_edit"),
        "/admin/api/demo-stats" => spot("demo-stats", "dashboard_view"),
        "/admin/activity/export.csv" => spot("activity-csv", "activity_log_view"),
        "/admin/api-logs/export.csv" => spot("api-csv", "reports_view"),
        "/admin/audit-logs/export.csv" => spot("audit-csv", "activity_log_view"),
        "/admin/roles/export" => spot("roles-json", "roles_manage"),
        "/admin/dashboard" => spot("moved-home", ""),
        "/admin/deposits" => spot("moved-deposits", "payments_view"),
        "/admin/withdrawals" => spot("moved-withdrawals", "payments_view"),
        "/admin/feature-flags" => spot("moved-flags", "settings_edit"),
        "/admin/agents" => spot("agents", "agents_manage"),
        "/admin/games" => spot("games", "games_manage"),
        "/admin/tickets" => spot("tickets", "games_manage"),
        "/admin/leaderboard" => spot("leaderboard", "reports_view"),
        "/admin/leaderboard/contest/history" => spot("contest-history", "reports_view"),
        "/admin/telegram/my-link" => spot("telegram-link", ""),
        "/admin/2fa/confirm" => spot("confirm", ""),
        "/admin/2fa/setup" => spot("2fa-setup", ""),
        "/admin/logout" => Some(Spot { side: true, ..spot("logout", "")? }),
        "/payment/admin/payment-methods" => side("methods", "payment_methods_manage"),
        "/payment/admin/withdrawal-window" => side("window", "withdrawal_window_manage"),
        "/payment/admin/deposits" => side("deposit-report", "payments_view"),
        "/payment/admin/summary" => side("summary", "reports_view"),
        "/chat/admin" => side("chat", "support_view"),
        "/chat/admin/conversations" => side("conversations", "support_view"),
        "/chat/admin/stats" => side("chat-stats", "support_view"),
        _ => {
            if let Some(n) = path.strip_prefix("/admin/agents/") {
                return Some(Spot { id: id(n)?, ..spot("agent", "agents_manage")? });
            }
            let n = path.strip_prefix("/chat/admin/history/")?;
            Some(Spot { id: id(n)?, ..side("history", "support_view")? })
        }
    }
}

/// নিজের সাইটের ভেতরের ঠিকানা, নইলে প্যানেলের শুরু (routes/admin.js localNext)
pub fn local(next: &str) -> &str {
    if next.starts_with('/') && !next.starts_with("//") && !next.contains('\\') { next } else { "/admin" }
}

const MONTHLY: &str = "((created_at AT TIME ZONE current_setting('TimeZone')) AT TIME ZONE";
const METHODS: [(&str, &str, &str); 6] = [("bkash", "fa-mobile-screen", "bKash"), ("nagad", "fa-mobile-screen", "Nagad"), ("rocket", "fa-mobile-screen", "Rocket"), ("upay", "fa-mobile-screen", "Upay"), ("bank", "fa-university", "Bank Transfer"), ("crypto", "fa-coins", "Crypto")];
const AGENT: &str = "id, username, link_code, user_link_code, balance, is_blocked, created_at, last_login_at";
const CHAT: &str = "id, sender_id, receiver_id, message, is_admin, is_read, is_bot, file_url, file_type, created_at";

/// admin_logs ও activity_logs-এ একটা কাজ (routes/admin.js logAdminAction); only = শুধু প্রথমটায়
pub async fn log(db: &Client, id: Option<i32>, name: &str, action: &str, details: &str, ip: Option<&str>, only: bool) {
    let details = redact::text(details);
    db.execute("INSERT INTO admin_logs (admin_id, admin_username, action_type, details, ip_address) VALUES ($1, $2, $3, $4, $5)", &[&id, &name, &action, &details, &ip]).await.noted();
    if !only {
        db.execute("INSERT INTO activity_logs (user_id, username, action_type, details, ip_address, user_agent) VALUES ($1, $2, $3, $4, $5, NULL)", &[&id, &name, &action, &details, &ip]).await.noted();
    }
}

/// String(মান), CSV-এর এক ঘরে
fn cell(v: &Value) -> String {
    let s = match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Object(m) if m.contains_key("$d") => long_date(m["$d"].as_i64().unwrap_or(0)),
        v => v.to_string(),
    };
    format!("\"{}\"", s.replace('"', "\"\""))
}
/// Date.prototype.toString, UTC
fn long_date(ms: i64) -> String {
    let iso = js_date(ms);
    let day = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][ms.div_euclid(86_400_000).rem_euclid(7) as usize];
    let month = iso[5..7].parse::<usize>().unwrap_or(1).saturating_sub(1).min(11);
    let month = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][month];
    format!("{day} {month} {} {} {} GMT+0000 (Coordinated Universal Time)", &iso[8..10], &iso[..4], &iso[11..19])
}
fn csv(head: &[&str], list: &[Value], get: impl Fn(&str, &Value) -> String) -> String {
    let mut out = format!("\u{feff}{}", head.join(","));
    for r in list {
        out.push('\n');
        out.push_str(&head.iter().map(|h| get(h, &r[*h])).collect::<Vec<_>>().join(","));
    }
    out
}
/// 1.0 → 1, আর সংখ্যার মতো নাম আগে (JSON.parse-এর পরের JSON.stringify)
fn tidy(v: &mut Value) {
    match v {
        Value::Number(n) if n.is_f64() => *v = num(n.as_f64().unwrap_or(0.0)),
        Value::Array(a) => a.iter_mut().for_each(tidy),
        Value::Object(m) => {
            let index = |k: &str| k.parse::<u32>().ok().filter(|n| *n != u32::MAX && n.to_string() == k);
            if m.keys().any(|k| index(k).is_some()) {
                let mut all: Vec<(String, Value)> = std::mem::take(m).into_iter().collect();
                all.sort_by_key(|(k, _)| index(k).map_or((1, 0), |n| (0, n)));
                m.extend(all);
            }
            m.values_mut().for_each(tidy);
        }
        _ => {}
    }
}
pub fn clean(mut r: Value) -> Value {
    r["details"] = redact::details(&r["details"]);
    tidy(&mut r["details"]);
    r
}

/// application/x-www-form-urlencoded (URLSearchParams)
pub fn encode(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"*-._".contains(&b) { char::from(b).to_string() } else if b == b' ' { "+".into() } else { format!("%{b:02X}") }).collect()
}

/// services/rbac.js SUPER_ADMIN_ONLY_PERMISSIONS
pub const SUPER_ONLY: [&str; 2] = ["system_diagnostics_manage", "agents_manage"];

/// services/promoPopup.js normalizeSettings
pub fn normal_popup(raw: &Value) -> Option<Value> {
    let number = |v: &Value| match v {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => js::number(s),
        Value::Bool(b) => f64::from(u8::from(*b)),
        _ => f64::NAN,
    };
    let mut out = Map::new();
    let yes = |k: &str, d: bool| match &raw[k] {
        Value::Bool(b) => *b,
        Value::String(s) if matches!(s.as_str(), "true" | "on" | "1") => true,
        Value::String(s) if matches!(s.as_str(), "false" | "off" | "0") => false,
        Value::Number(n) if n.as_f64() == Some(1.0) => true,
        Value::Number(n) if n.as_f64() == Some(0.0) => false,
        _ => d,
    };
    let amount = |k: &str, low: f64, high: f64, d: f64, whole: bool| {
        let n = number(&raw[k]);
        let n = if n.is_finite() { n.clamp(low, high) } else { d };
        num(if whole { (n + 0.5).floor() } else { n })
    };
    let one = |k: &str, all: &[&str]| all.iter().find(|a| raw[k] == **a).unwrap_or(&all[0]).to_string();
    let color = |k: &str| raw[k].as_str().map(js::trim).filter(|c| c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())).map_or("#ffffff".into(), str::to_ascii_lowercase);
    for (k, v) in [
        ("enabled", yes("enabled", true).into()), ("delaySeconds", amount("delaySeconds", 0.0, 60.0, 1.2, false)), ("slideSeconds", amount("slideSeconds", 1.0, 120.0, 6.0, false)), ("autoAdvance", yes("autoAdvance", true).into()), ("autoClose", yes("autoClose", false).into()),
        ("showIntervalHours", amount("showIntervalHours", 0.0, 720.0, 24.0, true)), ("resetVersion", amount("resetVersion", 0.0, 1e9, 0.0, true)), ("shape", one("shape", &["auto", "portrait", "tall", "square", "landscape", "wide"]).into()),
        ("maxWidthPx", amount("maxWidthPx", 200.0, 900.0, 480.0, true)), ("radiusPx", amount("radiusPx", 0.0, 48.0, 18.0, true)), ("borderWidthPx", amount("borderWidthPx", 0.0, 16.0, 0.0, true)), ("borderColor", color("borderColor").into()), ("frameBg", color("frameBg").into()),
        ("overlayOpacity", amount("overlayOpacity", 0.0, 95.0, 55.0, true)), ("blurPx", amount("blurPx", 0.0, 20.0, 8.0, true)), ("imageFit", one("imageFit", &["cover", "contain"]).into()), ("position", one("position", &["center", "top", "bottom"]).into()), ("animation", one("animation", &["fade", "zoom", "slide", "none"]).into()),
        ("showCaption", yes("showCaption", true).into()), ("showDots", yes("showDots", true).into()), ("showNav", yes("showNav", true).into()),
    ] {
        out.insert(k.into(), v);
    }
    (raw.is_object() || raw.is_null()).then(|| out.into())
}

impl Spot {
    pub async fn more(self, a: &Asked<'_>, who: &Viewer, raw_query: Option<&str>) -> Option<Out> {
        let db = a.db;
        let q = |k: &str| a.query.get(k).map_or("", String::as_str);
        let page = page_of(a.query);
        let id = self.id;
        let rename = |list: &[(&str, &str)]| list.iter().map(|(k, v)| format!("{}={}", encode(k), encode(v))).collect::<Vec<_>>().join("&");
        Some(match self.name {
            "announcements" => Page("admin/announcements", json!({ "list": rows(db, "SELECT * FROM announcements ORDER BY created_at DESC", &[]).await?, "error": q("error"), "created": q("created") == "1" })),
            "popups" => {
                let error = q("error");
                (error.is_empty() || error.starts_with("admin_")).then_some(())?;
                let s = first(db, "SELECT settings FROM promo_popup_settings WHERE id = 1", &[]).await?;
                Page(
                    "admin/popups",
                    json!({ "settings": normal_popup(&s["settings"])?, "slides": rows(db, "SELECT * FROM promo_popup_slides ORDER BY sort_order ASC, id ASC", &[]).await?, "ratios": { "auto": null, "portrait": 3.0 / 4.0, "tall": 9.0 / 16.0, "square": 1, "landscape": 4.0 / 3.0, "wide": 16.0 / 9.0 },
                        "error": if error.is_empty() { String::new() } else { a.say.get(error) }, "saved": q("saved") == "1" }),
                )
            }
            "features" => {
                q("error").is_empty().then_some(())?;
                Page("admin/feature-flags", json!({ "$flags": rows(db, "SELECT * FROM feature_flags", &[]).await?, "created": q("created"), "toggled": q("toggled"), "error": "" }))
            }
            "locale-bn" | "locale-en" => {
                let lang = &self.name[7..];
                let texts = a.languages.get(lang == "en")?;
                File { kind: "application/json; charset=utf-8", name: format!("{lang}.json"), body: serde_json::to_vec_pretty(texts.all()).ok()?, log: None }
            }
            "localization" => {
                let (bn, en) = (a.languages.get(false)?, a.languages.get(true)?);
                let find = js::trim(q("q")).to_lowercase();
                let text = |t: &Map<String, Value>, k: &str| t.get(k).and_then(Value::as_str).unwrap_or("").to_string();
                let mut keys: Vec<&String> = bn.all().keys().chain(en.all().keys()).collect();
                keys.sort_unstable();
                keys.dedup();
                let total = keys.len();
                let list: Vec<Value> = keys
                    .into_iter()
                    .filter_map(|k| {
                        let (b, e) = (text(bn.all(), k), text(en.all(), k));
                        (find.is_empty() || [k, &b, &e].iter().any(|v| v.to_lowercase().contains(&find))).then(|| json!({ "key": k, "bn": b, "en": e, "missingBn": b.is_empty(), "missingEn": e.is_empty() }))
                    })
                    .collect();
                let missing = list.iter().filter(|r| r["missingBn"] == true || r["missingEn"] == true).count();
                Page("admin/localization", json!({ "rows": list, "q": q("q"), "total": total, "missingCount": missing, "saved": q("saved") == "1" }))
            }
            "demo-stats" => {
                let r = first(db, "SELECT (SELECT COALESCE(SUM(coins),0) FROM users) AS a, (SELECT COALESCE(SUM(-amount),0) FROM coin_transactions WHERE type='casino_bet') AS b, (SELECT COALESCE(SUM(stake),0) FROM bets WHERE is_demo = false) AS c", &[]).await?;
                Json(json!({ "success": true, "totalDemo": 9_999_999, "userHeldDemo": num(dec(&r["a"])?), "casinoDemoWagered": num(dec(&r["b"])?), "sportsDemoWagered": num(dec(&r["c"])?) }))
            }
            "audit-log" => {
                let r = first(db, "SELECT * FROM audit_logs WHERE id = $1", &[&i64::from(id)]).await?;
                r.is_object().then_some(())?;
                Json(clean(r))
            }
            "activity-csv" => {
                let mut s = Sift::default();
                s.when(q("action_type"), "action_type = {}");
                s.like(q("q"), "(admin_username ILIKE {} OR details ILIKE {})");
                let list = s.rows(db, "SELECT * FROM admin_logs {where} ORDER BY created_at DESC LIMIT 5000").await?;
                let body = csv(&["id", "admin_username", "action_type", "details", "ip_address", "created_at"], &list, |h, v| if h == "details" { cell(&v.as_str().map_or(Value::Null, |s| redact::text(s).into())) } else { cell(v) });
                File { kind: "text/csv; charset=utf-8", name: format!("admin-activity-{}.csv", stamp()), body: body.into(), log: None }
            }
            "api-csv" => {
                let mut s = Sift::default();
                s.like(q("endpoint"), "l.endpoint ILIKE {}");
                s.when(q("method"), "l.method = {}");
                if q("status").len() == 3 && q("status").bytes().all(|b| b.is_ascii_digit()) {
                    s.when(q("status"), "l.status_code = ({})::int");
                }
                s.when(q("ip"), "l.ip = {}");
                s.range(a, "l.created_at");
                let list = s.rows(db, "SELECT l.*, u.username, k.name AS api_key_name FROM api_usage_logs l LEFT JOIN users u ON u.id = l.user_id LEFT JOIN api_keys k ON k.id = l.api_key_id {where} ORDER BY l.created_at DESC LIMIT 5000").await?;
                let body = csv(&["id", "created_at", "method", "endpoint", "status_code", "response_time_ms", "ip", "username", "api_key_name"], &list, |_, v| cell(v));
                File { kind: "text/csv; charset=utf-8", name: format!("api-usage-logs-{}.csv", stamp()), body: body.into(), log: Some(("API_LOGS_EXPORTED", "API usage logs CSV এক্সপোর্ট করা হয়েছে".into())) }
            }
            "audit-csv" => {
                let s = audit(a);
                let list: Vec<Value> = s.rows(db, "SELECT * FROM audit_logs {where} ORDER BY created_at DESC LIMIT 5000").await?.into_iter().map(clean).collect();
                let head = ["id", "created_at", "actor_type", "actor_username", "action", "category", "status", "risk_level", "ip_address", "device_name", "browser", "os", "location", "request_id", "details"];
                let body = csv(&head, &list, |h, v| if h == "details" { cell(&v.to_string().into()) } else { cell(v) });
                File { kind: "text/csv; charset=utf-8", name: format!("audit-logs-{}.csv", stamp()), body: body.into(), log: Some(("AUDIT_LOG_EXPORTED", format!("Audit log CSV এক্সপোর্ট ({} রো)", list.len()))) }
            }
            "roles-json" => {
                let mut list = rows(db, "SELECT r.key, r.name, r.description, r.is_system, r.permissions FROM roles r ORDER BY r.is_system DESC, r.name ASC", &[]).await?;
                list.iter_mut().for_each(tidy);
                let n = list.len();
                File { kind: "application/json; charset=utf-8", name: format!("bet420-roles-{}.json", &js_date(stamp())[..10]), body: serde_json::to_vec_pretty(&list).ok()?, log: Some(("ROLES_EXPORTED", format!("{n}টা Role এক্সপোর্ট করা হয়েছে"))) }
            }
            "moved-home" | "moved-deposits" | "moved-withdrawals" | "moved-flags" => {
                let (base, own) = match self.name {
                    "moved-home" => ("/admin", None),
                    "moved-deposits" => ("/payment/admin/payments", Some(("tab", "deposit"))),
                    "moved-withdrawals" => ("/payment/admin/payments", Some(("tab", "withdraw"))),
                    _ => ("/admin/features", None),
                };
                // আসা ঘরগুলো আসার ক্রমে
                let mut list: Vec<(&str, &str)> = own.into_iter().collect();
                for pair in raw_query.unwrap_or("").split('&').filter(|p| !p.is_empty()) {
                    let k = pair.split('=').next()?;
                    if own.is_none_or(|(o, _)| o != k) {
                        let v = a.query.get(k)?;
                        list.push((k, v));
                    }
                }
                let all = rename(&list);
                Moved(if all.is_empty() { base.into() } else { format!("{base}?{all}") })
            }
            "confirm" => Page("admin/2fa-confirm", json!({ "error": null, "next": local(q("next")) })),
            "logout" => Page("admin/logout-confirm", json!({})),
            "2fa-setup" => {
                let u = a.user?;
                if first(db, "SELECT totp_enabled FROM users WHERE id = $1", &[&u.id]).await?["totp_enabled"] == true {
                    Page("admin/2fa-setup", json!({ "alreadyEnabled": true, "qrDataUrl": null, "base32": null, "error": null }))
                } else {
                    let secret = crate::qr::secret()?;
                    let qr = crate::qr::image(&secret, u.raw["username"].as_str()?)?;
                    crate::admin::Out::Marked("admin/2fa-setup", json!({ "alreadyEnabled": false, "qrDataUrl": qr, "base32": secret, "error": null }), json!({ "pending2FASetup": { "base32": secret } }))
                }
            }
            "telegram-link" => {
                let r = first(db, "SELECT telegram_user_id::text AS t FROM users WHERE id = $1", &[&a.user?.id]).await?;
                Page("admin/telegram-link", json!({ "current": r["t"].as_str().unwrap_or("") }))
            }
            "tickets" => Page(
                "admin/tickets",
                json!({
                    "events": rows(db, "SELECT e.*, COALESCE(SUM(c.total_qty), 0)::int AS total_qty, COALESCE(SUM(c.sold_qty), 0)::int AS sold_qty FROM ticket_events e LEFT JOIN ticket_categories c ON c.event_id = e.id GROUP BY e.id ORDER BY e.event_date DESC LIMIT 100", &[]).await?,
                    "orders": rows(db, "SELECT o.id, o.order_ref, o.qty, o.total, o.status, o.created_at, u.username, e.title FROM ticket_orders o JOIN users u ON u.id = o.user_id JOIN ticket_events e ON e.id = o.event_id ORDER BY o.created_at DESC LIMIT 100", &[]).await?,
                    "active": "tickets"
                }),
            ),
            "agents" => agents(a).await?,
            "agent" => agent(a, id).await?,
            "games" => games(a, page).await?,
            "leaderboard" => {
                let (find, status) = (js::trim(q("search")), q("status"));
                let mut s = Sift::default();
                let match_status = |s: &mut Sift| match status {
                    "banned" => s.plain("is_banned = true"),
                    "active" => s.plain("(is_banned IS NULL OR is_banned = false)"),
                    _ => {}
                };
                s.like(find, "(username ILIKE {} OR email ILIKE {} OR phone ILIKE {})");
                match_status(&mut s);
                let list = s
                    .rows(
                        db,
                        &format!(
                            "WITH base AS (SELECT u.id, u.username, u.avatar, u.email, u.phone, u.total_points, u.coins, u.is_banned, u.created_at, COUNT(b.id) FILTER (WHERE b.status = 'won') AS wins, COUNT(b.id) AS total_bets
                                FROM users u LEFT JOIN bets b ON b.user_id = u.id WHERE u.role = 'user' GROUP BY u.id, u.username, u.avatar, u.email, u.phone, u.total_points, u.coins, u.is_banned, u.created_at),
                             ranked AS (SELECT base.*, CASE WHEN (is_banned IS NULL OR is_banned = false) THEN ROW_NUMBER() OVER (PARTITION BY (is_banned IS NULL OR is_banned = false) ORDER BY total_points DESC, id ASC) ELSE NULL END AS rank FROM base)
                             SELECT * FROM ranked {{where}} ORDER BY (rank IS NULL) ASC, rank ASC NULLS LAST, total_points DESC LIMIT {PER} OFFSET {}",
                            (page - 1) * PER
                        ),
                    )
                    .await?;
                s.plain("role = 'user'");
                let total = s.count(db, "SELECT COUNT(*) FROM users {where}").await?;
                let (name, leaders) = winners(a, 0, 20, 0).await?;
                let prizes: Vec<Value> = rewards::PRIZES.iter().enumerate().map(|(i, p)| json!({ "rank": i + 1, "prize": p })).collect();
                Page(
                    "admin/leaderboard",
                    json!({ "entries": list, "page": page, "totalPages": pages(total, PER), "total": total, "search": find, "status": status, "contest": { "leaders": leaders, "myRank": { "referrals": 0 }, "prizes": prizes, "monthName": name }, "saved": q("saved") == "1", "saveError": q("error") }),
                )
            }
            "contest-history" => {
                let months = digits(q("months"))?.parse::<i32>().ok().filter(|m| *m > 0).unwrap_or(3).min(12);
                let mut past = Vec::new();
                for back in 1..=months {
                    let (name, leaders) = winners(a, back, 5, 0).await?;
                    if !leaders.is_empty() {
                        let leaders: Vec<Value> = leaders.iter().map(|l| json!({ "rank": l["rank"], "userId": l["userId"], "username": l["username"], "referrals": l["referrals"], "prize": l["prize"], "isMe": false })).collect();
                        past.push(json!({ "monthName": name, "leaders": leaders }));
                    }
                }
                Json(json!({ "success": true, "past": past }))
            }
            "methods" => {
                let mut s = Sift::default();
                s.plain("deleted_at IS NULL");
                if METHODS.iter().any(|m| m.0 == q("method")) {
                    s.when(q("method"), "method = {}");
                }
                if matches!(q("status"), "active" | "inactive") {
                    s.when(q("status"), "status = {}");
                }
                let list = s.rows(db, "SELECT id, method, account_number, account_name, account_type, status, created_at, updated_at FROM payment_methods {where} ORDER BY method ASC, id ASC").await?;
                Page("payment/admin-payment-methods", json!({ "methods": list, "methodKeys": METHODS.map(|m| m.0), "accountTypes": ["agent", "personal", "merchant"], "filter": { "method": q("method"), "status": q("status") } }))
            }
            "window" => {
                let state = wallet::window_now(a).await?;
                Page("admin/withdrawal-window", json!({ "config": { "mode": state["mode"], "timezone": state["timezone"], "start": { "text": state["start"] }, "end": { "text": state["end"] } }, "state": state }))
            }
            "deposit-report" => {
                let method = METHODS.iter().map(|m| m.0).find(|m| *m == q("method")).unwrap_or("bkash");
                let today = day(a, 0).await?;
                let (from, to) = match q("quick") {
                    "today" => (today.clone(), today),
                    "7d" => (day(a, 7).await?, today),
                    "30d" => (day(a, 30).await?, today),
                    "90d" => (day(a, 90).await?, today),
                    "year" => (format!("{}-01-01", &today[..4]), today),
                    _ => (q("from").to_string(), q("to").to_string()),
                };
                let mut s = Sift::default();
                if !from.is_empty() && !to.is_empty() {
                    s.between(a, "pr.created_at", &from, &to);
                }
                s.plain("pr.type = 'deposit' AND pr.status = 'approved'");
                let mut totals: Map<String, Value> = METHODS.iter().map(|m| (m.0.into(), json!({ "total": 0, "cnt": 0 }))).collect();
                for r in s.rows(db, "SELECT pr.method, COUNT(*) AS cnt, COALESCE(SUM(pr.amount),0) AS total FROM payment_requests pr {where} GROUP BY pr.method").await? {
                    if let Some(t) = r["method"].as_str().and_then(|m| totals.get_mut(m)) {
                        *t = json!({ "total": num(dec(&r["total"])?), "cnt": int(&r["cnt"])? });
                    }
                }
                let mut s = Sift::default();
                s.plain("pr.type = 'deposit'");
                s.when(method, "pr.method = {}");
                if !from.is_empty() && !to.is_empty() {
                    s.between(a, "pr.created_at", &from, &to);
                }
                let list = s.rows(db, &format!("SELECT {PAYMENT}, u.username, u.avatar FROM payment_requests pr JOIN users u ON pr.user_id = u.id {{where}} ORDER BY pr.created_at DESC LIMIT 500")).await?;
                let methods: Vec<Value> = METHODS.iter().map(|(k, icon, label)| json!({ "key": k, "icon": icon, "label": label })).collect();
                Page("payment/deposits", json!({ "methods": methods, "method": method, "quick": q("quick"), "from": from, "to": to, "totals": totals, "requests": list }))
            }
            "summary" => summary(a).await?,
            "chat" => Page("admin/chat", json!({})),
            "conversations" => {
                let list = rows(
                    db,
                    "SELECT u.id, u.username, u.support_status, lm.message AS last_message, lm.created_at AS last_message_time, lm.file_url AS last_file_url, lm.is_admin AS last_is_admin, COALESCE(uc.unread, 0) AS unread_count
                       FROM users u JOIN LATERAL (SELECT message, created_at, file_url, is_admin FROM chat_messages WHERE sender_id = u.id OR receiver_id = u.id ORDER BY created_at DESC LIMIT 1) lm ON true
                       LEFT JOIN LATERAL (SELECT COUNT(*)::int AS unread FROM chat_messages WHERE sender_id = u.id AND is_admin = false AND is_read = false) uc ON true
                      WHERE u.role != 'admin' ORDER BY lm.created_at DESC",
                    &[],
                )
                .await?;
                Json(list.into())
            }
            "chat-stats" => {
                let r = first(
                    db,
                    &format!(
                        "SELECT COUNT(*)::int AS total, COUNT(*) FILTER (WHERE support_status IN ('waiting', 'connected'))::int AS active, COUNT(*) FILTER (WHERE last_is_admin = false)::int AS pending,
                                COUNT(*) FILTER (WHERE support_status = 'resolved' AND {} $1::text)::date = ($2::text)::date)::int AS resolved
                           FROM (SELECT u.support_status, u.support_status_updated_at, lm.is_admin AS last_is_admin FROM users u
                                   JOIN LATERAL (SELECT is_admin FROM chat_messages WHERE sender_id = u.id OR receiver_id = u.id ORDER BY created_at DESC, id DESC LIMIT 1) lm ON true WHERE u.role != 'admin') c",
                        MONTHLY.replace("created_at", "support_status_updated_at")
                    ),
                    &[&a.tz, &day(a, 0).await?],
                )
                .await?;
                Json(r)
            }
            "history" => {
                let list = rows(db, &format!("SELECT * FROM (SELECT {CHAT} FROM chat_messages WHERE sender_id = $1 OR receiver_id = $1 ORDER BY created_at DESC LIMIT 500) t ORDER BY created_at ASC"), &[&id]).await?;
                let seen = db.execute("UPDATE chat_messages SET is_read = true WHERE sender_id = $1 AND is_admin = false AND is_read = false", &[&id]).await.noted()?;
                let mut out = Value::from(list);
                stamps(&mut out);
                Raw(out.to_string(), (seen > 0).then(|| json!({ "kind": "edited", "what": "seen", "user": id })))
            }
            _ => return self.watch(a, who, raw_query).await,
        })
    }
}
const PER: i64 = 25;

fn stamp() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// services/auditLog.js buildFilterQuery
pub fn audit(a: &Asked<'_>) -> Sift {
    let q = |k: &str| a.query.get(k).map_or("", String::as_str);
    let mut s = Sift::default();
    s.like(q("q"), "(actor_username ILIKE {} OR action ILIKE {} OR details::text ILIKE {})");
    for (k, col) in [("actorType", "actor_type"), ("category", "category"), ("status", "status"), ("riskLevel", "risk_level")] {
        s.when(q(k), &format!("{col} = {{}}"));
    }
    s.like(q("action"), "action ILIKE {}");
    s.range(a, "created_at");
    s
}

async fn games(a: &Asked<'_>, page: i64) -> Option<Out> {
    let db = a.db;
    let q = |k: &str, usual: &'static str| a.query.get(k).map_or(usual, String::as_str);
    let (category, provider, badge, status) = (q("category", "all"), q("provider", "all"), q("badge", "all"), q("status", "all"));
    let raw = q("page", "1");
    (raw.is_empty() || raw.len() <= 4 && raw.bytes().all(|b| b.is_ascii_digit())).then_some(())?;
    let mut s = Sift::default();
    if category == "hot" {
        s.plain("badge = 'hot'");
    } else if category != "all" {
        s.when(category, "category = {}");
    }
    if provider != "all" {
        s.when(provider, "provider = {}");
    }
    if badge == "hot" {
        s.plain("badge = 'hot'");
    }
    match status {
        "active" => s.plain("is_active = true"),
        "inactive" => s.plain("is_active = false"),
        _ => {}
    }
    s.like(js::trim(q("q", "")), "(name ILIKE {} OR slug ILIKE {} OR provider ILIKE {})");
    let total = s.count(db, "SELECT COUNT(*) FROM games {where}").await?;
    let list = s.rows(db, &format!("SELECT * FROM games {{where}} ORDER BY sort_order ASC, created_at DESC LIMIT 50 OFFSET {}", (page - 1) * 50)).await?;
    let all = first(db, "SELECT COUNT(*)::int AS n, (COUNT(*) FILTER (WHERE is_active = true))::int AS live FROM games", &[]).await?;
    let mut s = Sift::default();
    if category != "all" && category != "hot" {
        s.when(category, "category = {}");
    }
    let by = s.rows(db, "SELECT provider, COUNT(*) AS count FROM games {where} GROUP BY provider ORDER BY count DESC").await?;
    Some(Page(
        "admin/games",
        json!({ "games": list, "totalGames": all["n"], "activeGames": all["live"], "selectedCategory": category, "selectedProvider": provider, "selectedBadge": badge, "selectedStatus": status, "searchQ": q("q", ""), "providersInCategory": by, "page": page, "totalPages": pages(total, 50), "total": total, "active": "games" }),
    ))
}

/// services/agentReports.js getOverview
async fn agents(a: &Asked<'_>) -> Option<Out> {
    let db = a.db;
    let q = |k: &str| a.query.get(k).map_or("", String::as_str);
    let today = day(a, 0).await?;
    let mut from = if q("from").is_empty() { today.clone() } else { q("from").to_string() };
    let mut to = if q("to").is_empty() { from.clone() } else { q("to").to_string() };
    if to < from {
        std::mem::swap(&mut from, &mut to);
    }
    let view = ["agents", "create", "history", "summary"].into_iter().find(|v| *v == q("view")).unwrap_or("agents");
    let find: String = js::trim(q("q")).chars().take(30).collect();
    let base_url = a.base_url.clone()?;
    let base = rows(
        db,
        "SELECT a.id, a.username, a.link_code, a.balance, a.is_blocked, (SELECT COUNT(*)::int FROM users u WHERE u.agent_id = a.id AND u.deleted_at IS NULL) AS users_count,
                (SELECT COALESCE(SUM(u.coins), 0) FROM users u WHERE u.agent_id = a.id AND u.deleted_at IS NULL) AS users_balance,
                COALESCE(SUM(l.amount) FILTER (WHERE l.kind = 'admin_credit'), 0) AS from_admin, COALESCE(SUM(l.amount) FILTER (WHERE l.kind = 'admin_debit'), 0) AS to_admin,
                COALESCE(SUM(l.amount) FILTER (WHERE l.kind = 'user_credit'), 0) AS given, COALESCE(SUM(l.amount) FILTER (WHERE l.kind = 'user_debit'), 0) AS taken
           FROM agents a LEFT JOIN agent_ledger l ON l.agent_id = a.id WHERE a.deleted_at IS NULL GROUP BY a.id ORDER BY a.id DESC",
        &[],
    )
    .await?;
    let span = |c: &str| format!("{c} >= ($2::text)::date::timestamp AT TIME ZONE $1::text AND {c} < (($3::text)::date + 1)::timestamp AT TIME ZONE $1::text");
    let active = rows(
        db,
        &format!(
            "SELECT u.agent_id, COUNT(DISTINCT x.user_id)::int AS n FROM (
                SELECT user_id FROM bets WHERE {c} AND COALESCE(is_demo, false) = false UNION ALL SELECT user_id FROM accumulators WHERE {c} UNION ALL SELECT user_id FROM provider_transactions WHERE {c} AND type IN ('debit','bet')) x
              JOIN users u ON u.id = x.user_id WHERE u.agent_id IS NOT NULL GROUP BY u.agent_id",
            c = span("created_at::timestamptz")
        ),
        &[&a.tz, &from, &to],
    )
    .await?;
    let mut list = Vec::new();
    let mut sums: Map<String, Value> = Map::new();
    let mut add = |k: &str, v: f64| {
        let now = sums.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        sums.insert(k.into(), (now + v).into());
    };
    for r in &base {
        let n = |k: &str| dec(&r[k]);
        let id = int(&r["id"])?;
        let live = active.iter().find(|x| int(&x["agent_id"]) == Some(id)).map_or(Some(0), |x| int(&x["n"]))?;
        let pl = house_of(a, &from, &to, &format!(" AND user_id IN (SELECT id FROM users WHERE agent_id = {id})")).await?;
        let own = [
            ("usersCount", n("users_count")?), ("activeUsers", live as f64), ("agentsBalance", n("balance")?), ("usersBalance", n("users_balance")?), ("fromAdmin", n("from_admin")?), ("toAdmin", n("to_admin")?),
            ("given", n("given")?), ("taken", n("taken")?), ("staked", pl[0]), ("paidout", pl[1]), ("profit", pl[2]),
        ];
        let mut o = json!({ "id": id, "username": r["username"], "isBlocked": r["is_blocked"] == true, "balance": num(own[2].1), "link": format!("{base_url}/ag/{}", r["link_code"].as_str()?) });
        for (k, v) in own {
            add(k, v);
            if k != "agentsBalance" {
                o[k] = num(v);
            }
        }
        list.push(o);
    }
    let mut totals: Map<String, Value> = Map::from_iter([("agents".to_string(), Value::from(list.len()))]);
    for k in ["usersCount", "activeUsers", "agentsBalance", "usersBalance", "fromAdmin", "toAdmin", "given", "taken", "staked", "profit"] {
        totals.insert(k.into(), num(sums.get(k).and_then(Value::as_f64).unwrap_or(0.0)));
    }
    let low = find.to_lowercase();
    list.retain(|r| low.is_empty() || r["username"].as_str().is_some_and(|u| u.to_lowercase().contains(&low)));
    let mut split = Map::new();
    for (k, scope) in [("all", ""), ("agentUsers", " AND user_id IN (SELECT id FROM users WHERE agent_id IS NOT NULL)"), ("normalUsers", " AND user_id NOT IN (SELECT id FROM users WHERE agent_id IS NOT NULL)")] {
        let pl = house_of(a, &from, &to, scope).await?;
        split.insert(k.into(), json!({ "staked": num(pl[0]), "paidout": num(pl[1]), "profit": num(pl[2]) }));
    }
    let found = if find.is_empty() {
        Vec::new()
    } else {
        let like = format!("%{}%", find.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));
        rows(db, "SELECT u.id, u.username, u.coins, COALESCE(u.is_banned, false) AS is_banned, u.last_login, a.id AS agent_id, a.username AS agent_username FROM users u JOIN agents a ON a.id = u.agent_id WHERE u.deleted_at IS NULL AND u.username ILIKE $1 ORDER BY u.username ASC LIMIT 50", &[&like]).await?
    };
    let history = if view == "history" {
        rows(db, "SELECT l.id, l.kind, l.amount, l.balance_after, l.note, l.created_at, a.id AS agent_id, a.username AS agent_username FROM agent_ledger l JOIN agents a ON a.id = l.agent_id WHERE l.kind IN ('admin_credit', 'admin_debit') ORDER BY l.created_at DESC, l.id DESC LIMIT 300", &[]).await?
    } else {
        Vec::new()
    };
    Some(Page(
        "admin/agents",
        json!({ "title": a.say.get("agent_admin_title"), "overview": { "rows": list, "totals": totals, "split": split }, "range": { "from": from, "to": to, "today": today }, "view": view, "q": find, "foundUsers": found, "history": history }),
    ))
}

async fn agent(a: &Asked<'_>, id: i32) -> Option<Out> {
    let db = a.db;
    let mut r = first(db, &format!("SELECT {AGENT} FROM agents WHERE id = $1"), &[&id]).await?;
    r.is_object().then_some(())?;
    let base_url = a.base_url.clone()?;
    r["link"] = format!("{base_url}/ag/{}", r["link_code"].as_str()?).into();
    r["userLink"] = format!("{base_url}/p/{}", r["user_link_code"].as_str()?).into();
    let ledger = rows(db, "SELECT l.id, l.kind, l.amount, l.balance_after, l.note, l.created_at, l.user_id, u.username AS user_username FROM agent_ledger l LEFT JOIN users u ON u.id = l.user_id WHERE l.agent_id = $1 ORDER BY l.created_at DESC, l.id DESC LIMIT 100", &[&id]).await?;
    let t = first(db, "SELECT COALESCE(SUM(amount) FILTER (WHERE kind = 'admin_credit'), 0) AS a, COALESCE(SUM(amount) FILTER (WHERE kind = 'admin_debit'), 0) AS b FROM agent_ledger WHERE agent_id = $1", &[&id]).await?;
    let users = rows(
        db,
        "SELECT u.id, u.username, u.coins, COALESCE(u.is_banned, false) AS is_banned, u.created_at, u.last_login, COALESCE(SUM(l.amount) FILTER (WHERE l.kind = 'user_credit'), 0) AS given, COALESCE(SUM(l.amount) FILTER (WHERE l.kind = 'user_debit'), 0) AS taken
           FROM users u LEFT JOIN agent_ledger l ON l.user_id = u.id AND l.agent_id = u.agent_id WHERE u.agent_id = $1 AND u.deleted_at IS NULL GROUP BY u.id ORDER BY u.id DESC",
        &[&id],
    )
    .await?;
    let view = ["users", "balance", "statement", "settings"].into_iter().find(|v| Some(*v) == a.query.get("view").map(String::as_str)).unwrap_or("users");
    Some(Page("admin/agent-detail", json!({ "title": a.say.get("agent_admin_title"), "view": view, "agent": r, "ledger": ledger, "totals": { "fromAdmin": num(dec(&t["a"])?), "toAdmin": num(dec(&t["b"])?) }, "users": users })))
}

/// routes/payment.js /admin/summary: দিনভিত্তিক জমা ও উত্তোলন
async fn summary(a: &Asked<'_>) -> Option<Out> {
    let q = |k: &str| a.query.get(k).map_or("", String::as_str);
    let quick = ["today", "7d", "30d", "90d"].into_iter().find(|v| *v == q("quick"));
    let given = !q("from").is_empty() || !q("to").is_empty();
    let (mut from, mut to) = (q("from").to_string(), q("to").to_string());
    if quick.is_some() || from.is_empty() || to.is_empty() {
        let back = match quick {
            Some("today") => 0,
            Some("7d") => 7,
            Some("90d") => 90,
            _ => 30,
        };
        (from, to) = (day(a, back).await?, day(a, 0).await?);
    }
    if from > to {
        std::mem::swap(&mut from, &mut to);
    }
    let from: String = a.db.query_one("SELECT GREATEST(($1::text)::date, ($2::text)::date - 366)::text", &[&from, &to]).await.noted()?.try_get(0).noted()?;
    let day = format!("{MONTHLY} $1::text)::date");
    let list = rows(
        a.db,
        &format!(
            "SELECT ({day})::text AS day, COALESCE(SUM(amount) FILTER (WHERE type='deposit' AND status='approved'), 0) AS d, COUNT(*) FILTER (WHERE type='deposit' AND status='approved') AS dn, COALESCE(SUM(amount) FILTER (WHERE type='withdraw' AND status='approved'), 0) AS w,
                    COUNT(*) FILTER (WHERE type='withdraw' AND status='approved') AS wn, COUNT(*) FILTER (WHERE status='pending') AS p, COUNT(*) FILTER (WHERE status='rejected') AS r FROM payment_requests WHERE {day} BETWEEN ($2::text)::date AND ($3::text)::date GROUP BY {day} ORDER BY {day} DESC"
        ),
        &[&a.tz, &from, &to],
    )
    .await?;
    let mut sum = [0.0; 6];
    let mut days = Vec::new();
    for r in &list {
        let n = |k: &str| dec(&r[k]);
        let v = [n("d")?, n("dn")?, n("w")?, n("wn")?, n("d")? - n("w")?, n("p")?];
        for (s, v) in sum.iter_mut().zip(v) {
            *s += v;
        }
        days.push(json!({ "day": r["day"], "depAmount": num(v[0]), "depCount": num(v[1]), "wdAmount": num(v[2]), "wdCount": num(v[3]), "net": num(v[4]), "pending": num(v[5]), "rejected": num(n("r")?) }));
    }
    let quick = quick.or((!given).then_some("30d"));
    Some(Page(
        "payment/summary",
        json!({ "days": days, "totals": { "depAmount": num(sum[0]), "depCount": num(sum[1]), "wdAmount": num(sum[2]), "wdCount": num(sum[3]), "net": num(sum[4]), "pending": num(sum[5]) }, "range": { "from": from, "to": to, "quick": quick } }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_cells() {
        assert_eq!(long_date(0), "Thu Jan 01 1970 00:00:00 GMT+0000 (Coordinated Universal Time)");
        assert_eq!(long_date(1_798_307_694_844), "Sat Dec 26 2026 17:54:54 GMT+0000 (Coordinated Universal Time)");
        assert_eq!((cell(&json!("a\"b")), cell(&Value::Null), cell(&json!(5))), ("\"a\"\"b\"".into(), "\"\"".into(), "\"5\"".into()));
    }
    #[test]
    fn json_like_node() {
        let mut v = json!({ "b": 1.0, "10": 2.5, "2": [3.0], "a": null });
        tidy(&mut v);
        assert_eq!(v.to_string(), r#"{"2":[3],"10":2.5,"b":1,"a":null}"#);
    }
    #[test]
    fn form_encoding() {
        assert_eq!(encode("ক a&b*~"), "%E0%A6%95+a%26b*%7E");
    }
}
