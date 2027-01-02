//! অ্যাডমিন প্যানেলের পড়ার পাতা ও JSON (routes/admin.js-এর GET)।
//!
//! অনুমতি প্রতিবার ডাটাবেস থেকে (settle.rs staff)। অনুমতি না থাকলে, অচেনা ফিল্টার বা ডাটাবেসে সমস্যা হলে None: বার্তা turned.rs-এর।
use base64::prelude::*;
use hyper::{header, Method, Request, Response};
use livo_core::js;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::net::IpAddr;
use tokio_postgres::types::ToSql;
use tokio_postgres::Client;

use crate::accounts::{ip_key, Tally};
use crate::assets::accepted;
use crate::db::Noted;
use crate::limits::{Who, ADMIN, USER, API};
use crate::member::device;
use crate::member::Query;
use crate::pages::{policies, Asked};
use crate::pg::{first, rows};
use crate::reads::{Reads, Reply};
use crate::session::{is_english, User};
use crate::Body;

pub const PAYMENT: &str = "pr.id, pr.user_id, pr.type, pr.method, pr.amount, pr.transaction_id, pr.account_number, pr.status, pr.created_at, pr.fee_amount";
/// services/casinoLedger.js
const TAKE_BACK: &str = "(pt.type = 'adjust' OR (pt.type = 'debit' AND pt.provider = 'panda_sports' AND COALESCE(pt.raw_payload->>'bizType', '1') <> '1') OR (pt.type = 'debit' AND pt.provider = 'db_esports' AND COALESCE(pt.raw_payload->>'type', '1') <> '1'))";
const REFUND: &str = "(pt.type = 'credit' AND pt.provider = 'panda_sports' AND COALESCE(pt.raw_payload->>'bizType', '2') = '3')";
const RISK: &str = "CASE WHEN bet_type = 'lay' THEN liability ELSE stake END";
pub const PAYOUT: &str = "CASE WHEN potential_payout > 0 THEN potential_payout WHEN bet_type = 'lay' THEN stake + liability ELSE stake * odd END";
/// services/auditLog.js
const CATEGORIES: [&str; 13] = ["auth", "financial", "settings", "role", "security", "maintenance", "backup", "restore", "cron", "queue", "cache", "api", "other"];
const RISKS: [&str; 4] = ["low", "medium", "high", "critical"];
/// services/rbac.js PERMISSIONS: (নাম, লেখা, দল)
pub const PERMISSIONS: [(&str, &str, &str); 32] = [
    ("dashboard_view", "ড্যাশবোর্ড দেখা", "General"),
    ("users_view", "ইউজার তালিকা দেখা", "Users"),
    ("users_edit", "ইউজার তথ্য এডিট", "Users"),
    ("security_reset", "রিসেট কোড দেখা, PIN রিসেট ও হোল্ড তোলা", "Users"),
    ("users_ban", "ইউজার ব্যান/আনব্যান", "Users"),
    ("users_delete", "ইউজার ডিলিট", "Users"),
    ("payments_view", "পেমেন্ট রিকোয়েস্ট দেখা", "Payments"),
    ("payments_approve", "ডিপোজিট/উইথড্র অনুমোদন", "Payments"),
    ("deposit_reverse", "অনুমোদিত ডিপোজিট হাতে রিভার্স (কারণ বাধ্যতামূলক)", "Payments"),
    ("payments_reject", "ডিপোজিট/উইথড্র বাতিল", "Payments"),
    ("payment_methods_manage", "ডিপোজিট অ্যাকাউন্ট/পেমেন্ট মেথড ম্যানেজমেন্ট", "Payments"),
    ("sms_deposit_manage", "SMS মিলিয়ে ডিপোজিট অটো-অ্যাপ্রুভ (ফোন, নাম্বার, সীমা, চালু/বন্ধ)", "Payments"),
    ("withdrawal_window_manage", "উইথড্র সময়সূচি ম্যানেজমেন্ট", "Payments"),
    ("support_view", "সাপোর্ট টিকিট দেখা", "Support"),
    ("tickets_verify", "টিকেট যাচাই", "Support"),
    ("support_reply", "সাপোর্ট টিকিটে রিপ্লাই", "Support"),
    ("games_manage", "গেমস ম্যানেজমেন্ট", "Content"),
    ("matches_manage", "ম্যাচ/টুর্নামেন্ট ম্যানেজমেন্ট", "Content"),
    ("content_manage", "কনটেন্ট ম্যানেজমেন্ট (প্রোমোশন, ঘোষণা, খবর)", "Content"),
    ("settings_view", "সেটিংস দেখা", "Settings"),
    ("settings_edit", "সেটিংস এডিট (Maintenance Mode সহ)", "Settings"),
    ("roles_manage", "Role ও Permission ম্যানেজমেন্ট", "Security"),
    ("activity_log_view", "অ্যাক্টিভিটি লগ দেখা", "Security"),
    ("bot_monitoring_manage", "Bot Monitoring ও IP Block/Whitelist", "Security"),
    ("system_diagnostics_view", "System Diagnostics, Cache ও Sentry status দেখা", "System"),
    ("system_diagnostics_manage", "Integration হাতে সাসপেন্ড/রিজিউম (Auto-Suspend)", "System"),
    ("backups_manage", "Backup তৈরি/রিস্টোর/ডিলিট", "System"),
    ("cron_jobs_manage", "Cron Jobs enable/disable/run", "System"),
    ("reports_view", "রিপোর্ট/ফাইন্যান্স সামারি দেখা", "Reports"),
    ("vip_manage", "VIP সিস্টেম ম্যানেজমেন্ট (লেভেল, বোনাস, অ্যানালিটিক্স)", "Content"),
    ("bonus_manage", "বোনাস ম্যানেজমেন্ট ও টার্নওভার সেটিং (বোনাস দেওয়া/বাতিল, turnover_* সেটিং)", "Content"),
    ("agents_manage", "এজেন্ট ম্যানেজমেন্ট (এজেন্ট তৈরি, ব্যালেন্স দেওয়া/কাটা, ব্লক)", "Users"),
];

/// কোন পাতা; ঠিকানার সংখ্যাটা আলাদা
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spot {
    /// /admin-এর বাইরের ঠিকানা: আলাদা সীমা নেই
    pub side: bool,
    pub name: &'static str,
    /// ফাঁকা = যেকোনো অ্যাডমিন
    pub permission: &'static str,
    pub id: i32,
}
pub fn find(path: &str) -> Option<Spot> {
    let p = path.strip_prefix("/admin")?;
    let spot = |name, permission| Some(Spot { name, permission, id: 0, side: false });
    let id = |s: &str| s.parse::<i32>().ok().filter(|n| *n >= 0 && n.to_string() == s);
    let with = |name, permission, n: Option<i32>| n.map(|id| Spot { name, permission, id, side: false });
    match p {
        "/api/notification-counts" => spot("counts", ""),
        "/pending-counts" => spot("pending", ""),
        "/api/notification-feed" => spot("feed", "dashboard_view"),
        "/api/palette/transactions" => spot("palette", "payments_view"),
        "/api/dashboard-stats" => spot("dashboard-stats", "dashboard_view"),
        "/api/bets-live" => spot("bets-live", "games_manage"),
        "/system-settings" => spot("system-settings", "settings_view"),
        "/settings" => spot("settings", "settings_view"),
        "/notifications" => spot("notifications", "settings_edit"),
        "/deposits/legacy-disabled" => spot("deposits", "payments_view"),
        "/withdrawals/legacy-disabled" => spot("withdrawals", "payments_view"),
        "/support" => spot("support", "support_view"),
        "/transactions" => spot("transactions", "reports_view"),
        "/referrals" => spot("referrals", "reports_view"),
        "/users" => spot("users", "users_view"),
        "/security-overview" => spot("security-overview", "activity_log_view"),
        "/bot-logs" => spot("bot-logs", "bot_monitoring_manage"),
        "/bot-monitoring" => spot("bot-monitoring", "bot_monitoring_manage"),
        "/bot-monitoring/ip-rules" => spot("ip-rules", "bot_monitoring_manage"),
        "/matches" => spot("matches", "matches_manage"),
        "/bets" => spot("bets", "games_manage"),
        "/bonuses" => spot("bonuses", "bonus_manage"),
        "/vip" => spot("vip", "vip_manage"),
        "/vip/history" => spot("vip-history", "vip_manage"),
        "/promotions" => spot("promotions", "content_manage"),
        "/tournaments" => spot("tournaments", "matches_manage"),
        "/news" => spot("news", "content_manage"),
        "/activity" => spot("activity", "activity_log_view"),
        "/roles" => spot("roles", "roles_manage"),
        "/roles/matrix" => spot("roles-matrix", "roles_manage"),
        "/user-roles" => spot("user-roles", "roles_manage"),
        "/legacy-admins" => spot("legacy-admins", "roles_manage"),
        "/notification-templates" => spot("templates", "settings_edit"),
        "/notification-templates/new" => spot("template-new", "settings_edit"),
        "/fraud-monitoring" => spot("fraud-monitoring", "bot_monitoring_manage"),
        "/fraud-logs" => spot("fraud-logs", "bot_monitoring_manage"),
        "/duplicate-accounts" => spot("duplicates", "bot_monitoring_manage"),
        "/reports" => spot("reports", "reports_view"),
        "/login-history" => spot("login-history", "activity_log_view"),
        "/password-resets" => spot("password-resets", "users_view"),
        "/api-keys" => spot("api-keys", "settings_view"),
        "/api-logs" => spot("api-logs", "reports_view"),
        "/audit-logs" => spot("audit-logs", "activity_log_view"),
        _ => {
            let between = |a: &str, z: &str| p.strip_prefix(a).and_then(|r| r.strip_suffix(z)).and_then(id);
            with("user", "users_view", between("/users/", ""))
                .or_else(|| with("messages", "support_view", between("/api/support/", "/messages")))
                .or_else(|| with("markets", "matches_manage", between("/markets/", "")))
                .or_else(|| with("role", "roles_manage", between("/roles/", "/edit")))
                .or_else(|| with("template", "settings_edit", between("/notification-templates/", "/edit")))
                .or_else(|| with("audit-log", "activity_log_view", between("/audit-logs/", ".json")))
        }
    }
}

/// ঠিকানার id-তে "012" বা "x" এলে সেটাও সেই পাতাই: 012 = ১২, x = এমন কেউ নেই
pub fn seek(path: &str) -> Option<Spot> {
    let look = |p: &str| find(p).or_else(|| crate::panel::find(p)).or_else(|| crate::watch::find(p)).or_else(|| crate::moves::seek(p));
    look(path).or_else(|| {
        let parts: Vec<&str> = path.split('/').collect();
        (3..parts.len()).find_map(|i| {
            let (end, at) = (parts[i].strip_suffix(".json").map_or("", |_| ".json"), parts[i].trim_end_matches(".json"));
            let id = format!("{}{end}", crate::desk::number(at).unwrap_or(0));
            let mut p = parts.clone();
            p[i] = &id;
            look(&p.join("/"))
        })
    })
}

/// ঠিকানার শেষের অংশ; একই নাম আবার এলে প্রথমটা
pub fn query(raw: Option<&str>) -> Query {
    let mut out = Query::new();
    for pair in raw.unwrap_or_default().split('&').filter(|p| !p.is_empty()) {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let k = crate::accounts::lenient(k).split('[').next().unwrap_or("").to_string();
        if !k.is_empty() && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && !out.contains_key(&k) {
            out.insert(k, crate::accounts::lenient(v).replace('\0', ""));
        }
    }
    out
}
/// utils/businessTime.js normalizeDay: "2026/3/5", "২০২৬-০৩-০৫" → "2026-03-05"
pub fn normal_day(raw: &str) -> Option<String> {
    let s: String = js::trim(raw).chars().map(|c| if ('০'..='৯').contains(&c) { char::from(b'0' + (c as u32 - '০' as u32) as u8) } else { c }).collect();
    let digit = |c: char| c.is_ascii_digit();
    let parts: Vec<&str> = s.split(|c: char| !digit(c)).filter(|p| !p.is_empty()).collect();
    let [y, m, d] = parts[..] else { return None };
    let gaps = s.chars().all(|c| digit(c) || "-/.".contains(c) || js::is_ws(c)) && s.starts_with(digit) && s.ends_with(digit);
    (gaps && y.len() == 4 && m.len() <= 2 && d.len() <= 2).then_some(())?;
    let (y, m, d): (u32, u32, u32) = (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
    let last = match m {
        4 | 6 | 9 | 11 => 30,
        2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        2 => 28,
        1..=12 => 31,
        _ => return None,
    };
    // Date.UTC-তে ০-৯৯ মানে ১৯০০-এর পরের সাল
    (y >= 100 && (1..=last).contains(&d)).then(|| format!("{y:04}-{m:02}-{d:02}"))
}
/// middleware/dateRangeNormalize.js; true = কোনো তারিখ চেনা যায়নি, সেটা বাদ
fn days(q: &mut Query) -> bool {
    let mut bad = false;
    for k in ["from", "to"] {
        let Some(v) = q.get(k).cloned() else { continue };
        match normal_day(&v) {
            Some(d) => {
                q.insert(k.into(), d);
            }
            None => {
                q.remove(k);
                bad |= !js::trim(&v).is_empty();
            }
        }
    }
    bad
}

/// WHERE-এর শর্ত ও তার মান
#[derive(Default)]
pub struct Sift {
    parts: Vec<String>,
    args: Vec<Box<dyn ToSql + Sync + Send>>,
}
impl Sift {
    pub fn arg(&mut self, v: impl ToSql + Sync + Send + 'static) -> usize {
        self.args.push(Box::new(v));
        self.args.len()
    }
    pub fn plain(&mut self, sql: &str) {
        self.parts.push(sql.into());
    }
    /// {} = মানের জায়গা
    pub fn when(&mut self, v: &str, sql: &str) {
        if !v.is_empty() {
            let n = self.arg(v.to_string());
            self.parts.push(sql.replace("{}", &format!("${n}::text")));
        }
    }
    pub fn like(&mut self, v: &str, sql: &str) {
        if !v.is_empty() {
            self.when(&format!("%{v}%"), sql);
        }
    }
    /// ব্যবসায়িক দিনের শুরু ও শেষ (routes/admin.js bizFrom, bizToExcl)
    pub fn range(&mut self, a: &Asked<'_>, col: &str) {
        for (k, more, sign) in [("from", 0, ">="), ("to", 1, "<")] {
            if let Some(d) = a.query.get(k) {
                let (d, tz) = (self.arg(d.clone()), self.arg(a.tz.to_string()));
                self.parts.push(format!("{col} {sign} (((${d}::text)::date + {more})::timestamp AT TIME ZONE ${tz}::text) AT TIME ZONE current_setting('TimeZone')"));
            }
        }
    }
    /// ব্যবসায়িক দিন from থেকে to
    pub fn between(&mut self, a: &Asked<'_>, col: &str, from: &str, to: &str) {
        let (tz, from, to) = (self.arg(a.tz.to_string()), self.arg(from.to_string()), self.arg(to.to_string()));
        self.parts.push(format!("((({col} AT TIME ZONE current_setting('TimeZone')) AT TIME ZONE ${tz}::text)::date BETWEEN (${from}::text)::date AND (${to}::text)::date)"));
    }
    pub fn clause(&self) -> String {
        if self.parts.is_empty() { String::new() } else { format!("WHERE {}", self.parts.join(" AND ")) }
    }
    fn refs(&self) -> Vec<&(dyn ToSql + Sync)> {
        self.args.iter().map(|b| b.as_ref() as &(dyn ToSql + Sync)).collect()
    }
    pub async fn rows(&self, db: &Client, sql: &str) -> Option<Vec<Value>> {
        rows(db, &sql.replace("{where}", &self.clause()), &self.refs()).await
    }
    pub async fn count(&self, db: &Client, sql: &str) -> Option<i64> {
        self.rows(db, sql).await?.first()?["count"].as_str()?.parse().ok()
    }
}

pub fn int(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_str()?.parse().ok())
}
pub fn dec(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| Some(js::number(v.as_str()?)))
}
pub fn num(v: f64) -> Value {
    js::num(v)
}
/// যেসব ঘর Number(...) হয়ে যায়
fn numbers(list: &mut [Value], keys: &[&str]) -> Option<()> {
    for r in list {
        for k in keys {
            r[*k] = num(dec(&r[*k])?);
        }
    }
    Some(())
}
pub fn pages(total: i64, limit: i64) -> i64 {
    ((total + limit - 1) / limit).max(1)
}
/// middleware/validate.js clampPage
pub fn page_of(q: &Query) -> i64 {
    let v = q.get("page").map_or("", |v| js::trim(v));
    let d: String = v.strip_prefix('+').unwrap_or(v).chars().take_while(char::is_ascii_digit).collect();
    if d.is_empty() { 1 } else { d.parse::<i64>().unwrap_or(i64::MAX).clamp(1, 10_000) }
}
/// {"$d": ms} → JSON-এ যেভাবে তারিখ যায়
pub fn stamps(v: &mut Value) {
    match v {
        Value::Object(m) if m.len() == 1 && m.contains_key("$d") => {
            let ms = m["$d"].as_i64().unwrap_or(0);
            *v = js_date(ms).into();
        }
        Value::Object(m) => m.values_mut().for_each(stamps),
        Value::Array(a) => a.iter_mut().for_each(stamps),
        _ => {}
    }
}
/// Date.prototype.toISOString
pub fn js_date(ms: i64) -> String {
    let (days, rest) = (ms.div_euclid(86_400_000), ms.rem_euclid(86_400_000));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z", rest / 3_600_000, rest / 60_000 % 60, rest / 1000 % 60, rest % 1000)
}

pub enum Out {
    Page(&'static str, Value),
    /// পাতার টুকরো বা টাকার পাতা, যার ক্যাশ-হেডার শুধু no-store
    Part(&'static str, Value),
    /// পাতা, আর সেশনে যা বসবে
    Marked(&'static str, Value, Value),
    Json(Value),
    /// তৈরি JSON, আর after.rs-এর কাজ
    Raw(String, Option<Value>),
    /// নামানোর ফাইল; log = (কাজ, বিবরণ) খাতায় ওঠে
    File { kind: &'static str, name: String, body: Vec<u8>, log: Option<(&'static str, String)> },
    /// স্থায়ীভাবে অন্য ঠিকানায়
    Moved(String),
}
use Out::{Json, Page};

/// যে অ্যাডমিন দেখছে
pub struct Viewer {
    pub boss: bool,
    /// সাইটের মালিক (owner.rs): কাজের সংখ্যা বা "আরেকজন স্টাফ লাগবে" ধরনের নিয়ম তাঁকে থামায় না
    pub top: bool,
    pub permissions: Value,
}
impl Viewer {
    pub fn can(&self, k: &str) -> bool {
        self.boss || self.permissions[k] == true
    }
}

fn groups() -> Value {
    let mut out: Map<String, Value> = Map::new();
    for (key, label, group) in &PERMISSIONS {
        if let Some(list) = out.entry(*group).or_insert_with(|| json!([])).as_array_mut() {
            list.push(json!({ "key": key, "label": label }));
        }
    }
    out.into()
}
async fn roles(db: &Client) -> Option<Vec<Value>> {
    rows(db, "SELECT r.*, COUNT(u.id)::int AS user_count FROM roles r LEFT JOIN users u ON u.role_key = r.key GROUP BY r.id ORDER BY r.is_system DESC, r.name ASC", &[]).await
}
/// services/betStats.js getHouseSportsPL; দিন = আজ থেকে এত দিন আগে, বা 'YYYY-MM-DD'
async fn sports(a: &Asked<'_>, from: &str, to: &str) -> Option<(f64, f64)> {
    sports_of(a, from, to, "").await
}
async fn sports_of(a: &Asked<'_>, from: &str, to: &str, scope: &str) -> Option<(f64, f64)> {
    let r = first(
        a.db,
        &format!(
            "SELECT (SELECT COALESCE(SUM({RISK}), 0) FROM bets WHERE COALESCE(is_demo, false) = false AND status IN ('won','lost') AND {d1}{scope}) AS r1,
                    (SELECT COALESCE(SUM({PAYOUT}) FILTER (WHERE status = 'won'), 0) FROM bets WHERE COALESCE(is_demo, false) = false AND status IN ('won','lost') AND {d1}{scope}) AS p1,
                    (SELECT COALESCE(SUM(stake), 0) FROM accumulators WHERE status IN ('won','lost') AND {d2}{scope}) AS r2,
                    (SELECT COALESCE(SUM(potential_win) FILTER (WHERE status = 'won'), 0) FROM accumulators WHERE status IN ('won','lost') AND {d2}{scope}) AS p2",
            d1 = "((COALESCE(settled_at, created_at::timestamptz)) AT TIME ZONE $1::text)::date BETWEEN ($2::text)::date AND ($3::text)::date",
            d2 = "((COALESCE(settled_at, created_at) AT TIME ZONE current_setting('TimeZone')) AT TIME ZONE $1::text)::date BETWEEN ($2::text)::date AND ($3::text)::date"
        ),
        &[&a.tz, &from, &to],
    )
    .await?;
    Some((dec(&r["r1"])? + dec(&r["r2"])?, dec(&r["p1"])? + dec(&r["p2"])?))
}
/// getHouseTotalPL: স্পোর্টস ও ক্যাসিনো
async fn house(a: &Asked<'_>, from: &str, to: &str) -> Option<(f64, f64)> {
    house_of(a, from, to, "").await.map(|p| (p[0], p[1]))
}
/// [বাজি, ফেরত, লাভ]; scope: শুধু কাদের (user_id-এর শর্ত)
pub async fn house_of(a: &Asked<'_>, from: &str, to: &str, scope: &str) -> Option<[f64; 3]> {
    let (s, p) = sports_of(a, from, to, scope).await?;
    let live = "pt.status NOT IN ('cancelled','rolled_back','reversed')";
    let r = first(
        a.db,
        &format!(
            "SELECT COALESCE(SUM(CASE WHEN NOT ({live}) THEN 0 WHEN (pt.type IN ('debit','bet') AND NOT {TAKE_BACK}) THEN pt.amount WHEN {REFUND} THEN -pt.amount ELSE 0 END), 0) AS staked,
                    COALESCE(SUM(CASE WHEN NOT ({live}) THEN 0 WHEN (pt.type IN ('credit','win') AND NOT {REFUND}) THEN pt.amount WHEN {TAKE_BACK} THEN -pt.amount ELSE 0 END), 0) AS paid
               FROM provider_transactions pt WHERE pt.type IN ('debit','bet','credit','win','adjust')
                AND created_at >= ($2::text)::date::timestamp AT TIME ZONE $1::text AND created_at < (($3::text)::date + 1)::timestamp AT TIME ZONE $1::text{scope}"
        ),
        &[&a.tz, &from, &to],
    )
    .await?;
    let (cs, cp) = (dec(&r["staked"])?, dec(&r["paid"])?);
    Some([s + cs, p + cp, (s - p) + (cs - cp)])
}
/// আজ থেকে n দিন আগের ব্যবসায়িক দিন
pub async fn day(a: &Asked<'_>, back: i32) -> Option<String> {
    a.db.query_one("SELECT ((NOW() AT TIME ZONE $1::text)::date - $2::int)::text", &[&a.tz, &back]).await.noted()?.try_get(0).noted()
}
pub async fn counted(a: &Asked<'_>, sql: &str) -> Option<i64> {
    int(rows(a.db, sql, &[]).await?.first()?.as_object()?.values().next()?)
}

impl Spot {
    pub async fn load(self, a: &Asked<'_>, who: &Viewer, raw: Option<&str>) -> Option<Out> {
        let db = a.db;
        let q = |k: &str| a.query.get(k).map_or("", String::as_str);
        let page = page_of(a.query);
        let id = self.id;
        Some(match self.name {
            "counts" | "pending" => {
                let r = first(
                    db,
                    "SELECT CASE WHEN $1 THEN (SELECT COUNT(*)::int FROM payment_requests WHERE type='deposit' AND status='pending') ELSE 0 END AS d, CASE WHEN $1 THEN (SELECT COUNT(*)::int FROM payment_requests WHERE type='withdraw' AND status='pending') ELSE 0 END AS w,
                            CASE WHEN $2 THEN (SELECT COUNT(*)::int FROM chat_messages WHERE is_admin=false AND is_read=false) ELSE 0 END AS c, CASE WHEN $2 THEN (SELECT COUNT(DISTINCT sender_id)::int FROM chat_messages WHERE is_admin=false AND is_read=false) ELSE 0 END AS s",
                    &[&who.can("payments_view"), &who.can("support_view")],
                )
                .await?;
                let (d, w) = (int(&r["d"])?, int(&r["w"])?);
                Json(if self.name == "pending" { json!({ "success": true, "deposits": d, "withdrawals": w }) } else { json!({ "success": true, "deposits": d, "withdrawals": w, "payments": d + w, "chats": r["c"], "support": r["s"] }) })
            }
            "feed" => {
                let mut list = Vec::new();
                if who.can("payments_view") {
                    for p in rows(db, "SELECT pr.id, pr.type, pr.amount, pr.status, pr.created_at, u.username FROM payment_requests pr LEFT JOIN users u ON u.id = pr.user_id ORDER BY pr.created_at DESC LIMIT 20", &[]).await? {
                        let kind = if p["type"] == "withdraw" { "withdraw" } else { "deposit" };
                        list.push(json!({ "kind": kind, "id": p["id"], "amount": num(dec(&p["amount"]).unwrap_or(0.0)), "status": p["status"], "user": p["username"].as_str().unwrap_or(""), "at": p["created_at"], "href": format!("/payment/admin/payments?tab={kind}") }));
                    }
                }
                if who.can("games_manage") || who.can("system_diagnostics_view") {
                    for r in rows(db, "SELECT name, COALESCE(NULLIF(detail, ''), reason, '') AS detail, suspended_at FROM integration_suspend WHERE suspended = true ORDER BY suspended_at DESC NULLS LAST LIMIT 20", &[]).await? {
                        list.push(json!({ "kind": "provider", "name": r["name"], "detail": r["detail"], "at": r["suspended_at"], "href": "/admin/games/providers" }));
                    }
                    for r in rows(db, "SELECT provider, COALESCE(error_message, '') AS detail, COALESCE(finished_at, started_at) AS at FROM provider_sync_log WHERE status = 'failed' AND started_at > NOW() - INTERVAL '7 days' ORDER BY started_at DESC LIMIT 20", &[]).await? {
                        list.push(json!({ "kind": "provider-sync", "name": r["provider"], "detail": r["detail"], "at": r["at"], "href": "/admin/games/providers" }));
                    }
                }
                list.sort_by_key(|e| -e["at"]["$d"].as_i64().unwrap_or(0));
                list.truncate(20);
                Json(json!({ "success": true, "events": list }))
            }
            "palette" => {
                let find: String = js::trim(q("q")).chars().take(64).collect();
                if js::len16(&find) < 3 {
                    return Some(Json(json!({ "success": true, "results": [] })));
                }
                let like = format!("%{}%", find.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));
                let list = rows(db, "SELECT pr.id, pr.type, pr.amount, pr.status, pr.transaction_id, pr.user_id, pr.created_at, u.username FROM payment_requests pr LEFT JOIN users u ON u.id = pr.user_id WHERE UPPER(pr.transaction_id) LIKE UPPER($1) ORDER BY pr.created_at DESC LIMIT 8", &[&like]).await?;
                let list: Vec<Value> = list.iter().map(|x| json!({ "id": x["id"], "type": x["type"], "amount": num(dec(&x["amount"]).unwrap_or(0.0)), "status": x["status"], "trx": x["transaction_id"], "user": x["username"], "userId": x["user_id"], "at": x["created_at"] })).collect();
                Json(json!({ "success": true, "results": list }))
            }
            "dashboard-stats" => {
                let (today, before) = (day(a, 0).await?, day(a, 1).await?);
                let biz = "((created_at AT TIME ZONE current_setting('TimeZone')) AT TIME ZONE $1::text)::date = ($2::text)::date";
                let s = first(
                    db,
                    &format!(
                        "SELECT (SELECT COUNT(*) FROM users) AS total_users, (SELECT COALESCE(SUM(coins),0) FROM users) AS total_coins, (SELECT COUNT(*) FROM users WHERE last_login >= NOW() - INTERVAL '15 minutes') AS active_users,
                                (SELECT COALESCE(SUM(amount),0) FROM payment_requests WHERE type='deposit' AND status='approved' AND {biz}) AS today_deposit, (SELECT COALESCE(SUM(amount),0) FROM payment_requests WHERE type='withdraw' AND status='approved' AND {biz}) AS today_withdraw,
                                (SELECT COALESCE(SUM(amount),0) FROM payment_requests WHERE type='deposit' AND status='approved') AS total_deposit_all, (SELECT COALESCE(SUM(amount),0) FROM payment_requests WHERE type='withdraw' AND status='approved') AS total_withdraw_all,
                                (SELECT COUNT(*) FROM users WHERE {biz}) AS new_users_today, (SELECT COUNT(*) FROM payment_requests WHERE type='deposit' AND status='pending') AS pending_deposits, (SELECT COUNT(*) FROM payment_requests WHERE type='withdraw' AND status='pending') AS pending_withdrawals,
                                (SELECT COUNT(DISTINCT sender_id) FROM chat_messages WHERE is_admin=false AND is_read=false) AS pending_support"
                    ),
                    &[&a.tz, &today],
                )
                .await?;
                let (t, y) = (house(a, &today, &today).await?, house(a, &before, &before).await?);
                let mut stats = Map::new();
                for k in ["total_users", "total_coins", "active_users", "today_deposit", "today_withdraw", "today_profit", "yesterday_profit", "total_deposit_all", "total_withdraw_all", "new_users_today", "pending_deposits", "pending_withdrawals", "pending_support"] {
                    let v = match k {
                        "today_profit" => t.0 - t.1,
                        "yesterday_profit" => y.0 - y.1,
                        k => dec(&s[k])?,
                    };
                    stats.insert(k.into(), num(v));
                }
                let mut list = Vec::new();
                for (kind, sql) in [("deposit", "pr.type='deposit'"), ("withdraw", "pr.type='withdraw'")] {
                    for r in rows(db, &format!("SELECT pr.id, pr.status, u.username, pr.amount, pr.created_at FROM payment_requests pr JOIN users u ON pr.user_id = u.id WHERE {sql} ORDER BY pr.created_at DESC LIMIT 8"), &[]).await? {
                        list.push(json!({ "kind": kind, "status": r["status"], "username": r["username"], "amount": num(dec(&r["amount"])?), "created_at": r["created_at"], "ref": r["id"] }));
                    }
                }
                for r in rows(db, "SELECT b.id, b.status, u.username, b.stake, b.created_at, b.odd, COALESCE(NULLIF(m.title, ''), CASE WHEN COALESCE(m.team_a, '') <> '' THEN m.team_a || ' vs ' || COALESCE(m.team_b, 'null') END) AS match FROM bets b JOIN users u ON b.user_id = u.id LEFT JOIN matches m ON b.match_id = m.id ORDER BY b.created_at DESC LIMIT 8", &[]).await? {
                    list.push(json!({ "kind": "bet", "status": r["status"], "username": r["username"], "amount": num(dec(&r["stake"])?), "created_at": r["created_at"], "ref": r["id"], "odd": r["odd"], "match": r["match"] }));
                }
                list.sort_by_key(|e| -e["created_at"]["$d"].as_i64().unwrap_or(0));
                list.truncate(8);
                Json(json!({ "success": true, "stats": stats, "recentActivity": list }))
            }
            "bets-live" => {
                let mut s = Sift::default();
                if matches!(q("status"), "pending" | "won" | "lost") {
                    s.when(q("status"), "b.status = {}");
                }
                let total = s.count(db, "SELECT COUNT(*) FROM bets b {where}").await?;
                let list = s
                    .rows(
                        db,
                        &format!(
                            "SELECT b.id, b.user_id, b.match_id, b.market_id, b.market_type, b.runner, b.side, b.bet_type, b.odd, b.stake, b.liability, b.potential_payout, b.status, b.is_demo, b.client_ref, b.created_at, b.settled_at, u.username, m.team_a, m.team_b, m.title
                               FROM bets b JOIN users u ON b.user_id = u.id LEFT JOIN matches m ON b.match_id = m.id {{where}} ORDER BY b.created_at DESC LIMIT 30 OFFSET {}",
                            (page - 1) * 30
                        ),
                    )
                    .await?;
                let today = day(a, 0).await?;
                let stake = dec(&first(db, "SELECT COALESCE(SUM(stake),0) AS t FROM bets WHERE ((created_at AT TIME ZONE current_setting('TimeZone')) AT TIME ZONE $1::text)::date = ($2::text)::date", &[&a.tz, &today]).await?["t"])?;
                let g = sports(a, &today, &today).await?;
                Json(json!({ "success": true, "bets": list, "total": total, "pendingSettlement": counted(a, "SELECT COUNT(*) FROM bets WHERE status='pending'").await?, "todayStake": num(stake), "todayGgr": num(g.0 - g.1) }))
            }
            "bets" => {
                let status = ["pending", "won", "lost", "void"].into_iter().find(|s| *s == q("status")).unwrap_or("");
                let sql = include_str!("../sql/all_bets.sql").replace("$1", "$1::timestamptz");
                let since = first(db, "SELECT (((NOW() AT TIME ZONE $1::text)::date - 29)::timestamp AT TIME ZONE $1::text)::text AS t", &[&a.tz]).await?["t"].as_str()?.to_string();
                let sql = format!(
                    "{}, hit AS (SELECT * FROM rows WHERE $2::text = '' OR status = $2) SELECT (SELECT COUNT(*)::int FROM hit) AS total, (SELECT COUNT(*)::int FROM rows WHERE status = 'pending') AS pending, (SELECT COALESCE(SUM(stake), 0) FROM rows WHERE status = 'pending') AS pending_stake,
                       (SELECT COALESCE(json_agg(x), '[]'::json) FROM (SELECT h.*, u.username FROM hit h LEFT JOIN users u ON u.id = h.user_id ORDER BY h.at DESC, h.id DESC LIMIT 30 OFFSET $3) x) AS items",
                    sql.replace("$1::timestamptz", "($1::text)::timestamptz")
                );
                let mut r = first(db, &sql, &[&since, &status, &((page - 1) * 30)]).await?;
                let mut items = r["items"].take();
                numbers(items.as_array_mut()?, &["stake", "win"])?;
                let total = int(&r["total"])?;
                let today = day(a, 0).await?;
                let stake = dec(&first(db, "SELECT COALESCE(SUM(stake),0) AS t FROM bets WHERE ((created_at AT TIME ZONE current_setting('TimeZone')) AT TIME ZONE $1::text)::date = ($2::text)::date", &[&a.tz, &today]).await?["t"])?;
                let g = sports(a, &today, &today).await?;
                Page("admin/bets", json!({ "bets": items, "page": page, "totalPages": pages(total, 30), "total": total, "status": status, "pendingSettlement": r["pending"], "pendingStake": num(dec(&r["pending_stake"])?), "todayStake": num(stake), "todayGgr": num(g.0 - g.1) }))
            }
            "system-settings" | "settings" => {
                let secret = |k: &str| {
                    let k = k.to_ascii_lowercase();
                    ["token", "secret", "password", "passwd", "passwrd", "api_key", "api-key", "apikey", "private", "credential", "signature", "salt"].iter().any(|w| k.contains(w))
                };
                let mut s: Map<String, Value> = Map::new();
                for r in rows(db, "SELECT key::text, value::text FROM site_settings", &[]).await? {
                    let k = r["key"].as_str()?;
                    if !secret(k) {
                        s.insert(k.into(), r["value"].clone());
                    }
                }
                s.insert("maintenance_mode".into(), (s.get("maintenance_mode").is_some_and(|v| v == "true")).into());
                let saved = q("saved") == "1";
                if self.name == "system-settings" {
                    for k in ["payment_deposit_enabled", "payment_withdraw_enabled", "api_public_enabled", "smtp_secure"] {
                        s.insert(k.into(), (s.get(k).is_none_or(|v| v != "false")).into());
                    }
                    s.insert("payment_gateway_live_mode".into(), (s.get("payment_gateway_live_mode").is_some_and(|v| v == "true")).into());
                    return Some(Page("admin/system-settings", json!({ "settings": s, "redisConnected": false, "saved": saved })));
                }
                let slabs = s.get("referral_slabs").and_then(Value::as_str).and_then(slabs).or_else(|| crate::rewards::rules()["referral"]["slabs"].as_array().map(|a| json!(a)))?;
                Page(
                    "admin/settings",
                    json!({ "settings": s, "$rules": true, "referralSlabs": slabs, "admins": rows(db, "SELECT id, username, email, created_at FROM users WHERE role = 'admin' ORDER BY created_at ASC", &[]).await?, "saved": saved, "saveError": q("error") == "1" }),
                )
            }
            "notifications" => Page("admin/notifications", json!({ "history": rows(db, "SELECT * FROM notification_broadcasts ORDER BY created_at DESC LIMIT 30", &[]).await?, "totalUsers": counted(a, "SELECT COUNT(*) FROM users").await? })),
            "deposits" | "withdrawals" => {
                let (kind, view, upper) = if self.name == "deposits" { ("deposit", "admin/deposits", "Deposits") } else { ("withdraw", "admin/withdrawals", "Withdrawals") };
                let pending = rows(db, &format!("SELECT {PAYMENT}, u.username, u.avatar, u.phone FROM payment_requests pr JOIN users u ON pr.user_id = u.id WHERE pr.type=$1 AND pr.status='pending' ORDER BY pr.created_at ASC"), &[&kind]).await?;
                let mut s = Sift::default();
                s.when(kind, "pr.type = {}");
                s.plain("pr.status != 'pending'");
                s.range(a, "pr.created_at");
                let limit = if q("from").is_empty() && q("to").is_empty() { " LIMIT 30" } else { "" };
                let recent = s.rows(db, &format!("SELECT {PAYMENT}, u.username, u.avatar, u.phone FROM payment_requests pr JOIN users u ON pr.user_id = u.id {{where}} ORDER BY pr.created_at DESC{limit}")).await?;
                let sum = first(db, "SELECT COUNT(*) AS cnt, COALESCE(SUM(amount),0) AS total FROM payment_requests WHERE type=$1 AND status='pending'", &[&kind]).await?;
                Page(view, json!({ format!("pending{upper}"): pending, format!("recent{upper}"): recent, "pendingCount": int(&sum["cnt"])?, "pendingTotal": num(dec(&sum["total"])?), "filterFrom": q("from"), "filterTo": q("to") }))
            }
            "support" => {
                let search = js::trim(q("search"));
                let mut s = Sift::default();
                s.plain("u.role != 'admin'");
                s.like(search, "u.username ILIKE {}");
                let total = s.count(db, "SELECT COUNT(*) FROM users u {where} AND EXISTS (SELECT 1 FROM chat_messages cm WHERE cm.sender_id = u.id OR cm.receiver_id = u.id)").await?;
                let open = counted(a, "SELECT COUNT(*) FROM users u WHERE u.role != 'admin' AND EXISTS (SELECT 1 FROM chat_messages cm WHERE cm.sender_id = u.id AND cm.is_admin = false AND cm.is_read = false)").await?;
                let list = s
                    .rows(
                        db,
                        &format!(
                            "SELECT u.id AS user_id, u.username, lm.message AS last_message, COALESCE(uc.unread, 0) AS unread_count FROM users u
                               JOIN LATERAL (SELECT message, created_at FROM chat_messages WHERE sender_id = u.id OR receiver_id = u.id ORDER BY created_at DESC LIMIT 1) lm ON true
                               LEFT JOIN LATERAL (SELECT COUNT(*)::int AS unread FROM chat_messages WHERE sender_id = u.id AND is_admin = false AND is_read = false) uc ON true
                             {{where}} ORDER BY lm.created_at DESC LIMIT 30 OFFSET {}",
                            (page - 1) * 30
                        ),
                    )
                    .await?;
                let tickets: Vec<Value> = list.iter().map(|r| json!({ "userId": r["user_id"], "username": r["username"], "lastMessage": r["last_message"], "status": if r["unread_count"].as_i64().unwrap_or(0) > 0 { "Open" } else { "Resolved" } })).collect();
                Page("admin/support", json!({ "tickets": tickets, "openCount": open, "page": page, "totalPages": pages(total, 30), "total": total, "search": search }))
            }
            "messages" => {
                let mut list = rows(db, "SELECT message, is_admin, created_at FROM chat_messages WHERE sender_id = $1 OR receiver_id = $1 ORDER BY created_at DESC LIMIT 200", &[&id]).await?;
                list.reverse();
                let list: Vec<Value> = list.iter().map(|m| json!({ "from": if m["is_admin"] == true { "admin" } else { "user" }, "text": m["message"], "time": m["created_at"] })).collect();
                Json(json!({ "success": true, "messages": list }))
            }
            "transactions" => {
                let total = counted(a, "SELECT COUNT(*) FROM payment_requests").await?;
                let list = rows(db, &format!("SELECT {PAYMENT}, u.username, u.avatar FROM payment_requests pr JOIN users u ON pr.user_id = u.id ORDER BY pr.created_at DESC LIMIT 40 OFFSET $1"), &[&((page - 1) * 40)]).await?;
                Page("admin/transactions", json!({ "transactions": list, "page": page, "totalPages": pages(total, 40), "total": total }))
            }
            "referrals" => {
                let search = js::trim(q("search"));
                let mut s = Sift::default();
                s.like(search, "(ru.username ILIKE {} OR rd.username ILIKE {})");
                match q("status") {
                    "bonus_paid" => s.plain("rr.status IN ('paid','legacy_paid')"),
                    "held" => s.plain("rr.status = 'pending_review'"),
                    "retry_pending" => s.plain("rr.status = 'retry_pending'"),
                    "rejected" => s.plain("rr.status IN ('rejected','reversed')"),
                    "pending" => s.plain("(rr.status IS NULL OR rr.status NOT IN ('paid','legacy_paid','pending_review','rejected','reversed'))"),
                    _ => {}
                }
                let from = "FROM referrals r JOIN users ru ON r.referrer_id = ru.id JOIN users rd ON r.referred_id = rd.id LEFT JOIN referral_rewards rr ON rr.referred_user_id = r.referred_id {where}";
                let total = s.count(db, &format!("SELECT COUNT(*) {from}")).await?;
                let m = first(
                    db,
                    "SELECT COUNT(*) AS total, (SELECT COUNT(*) FROM referral_rewards WHERE status IN ('paid','legacy_paid')) AS paid, (SELECT COUNT(*) FROM referral_rewards WHERE status = 'pending_review') AS held, (SELECT COALESCE(SUM(amount), 0) FROM referral_commissions) AS commission FROM referrals",
                    &[],
                )
                .await?;
                let list = s
                    .rows(
                        db,
                        &format!(
                            "SELECT r.id, r.referrer_id, r.referred_id, r.first_deposit_done, COALESCE(rr.status IN ('paid','legacy_paid'), false) AS signup_bonus_paid, (rr.status = 'pending_review') AS bonus_held, rr.id AS reward_id, rr.status AS reward_status, rr.review_reason AS hold_reason,
                                    rr.tier AS reward_tier, rr.amount AS reward_amount, r.created_at, ru.username AS referrer_username, ru.referral_code AS referrer_code, rd.username AS referred_username, rd.created_at AS referred_joined_at,
                                    COALESCE((SELECT SUM(amount) FROM referral_commissions WHERE earner_id = r.referrer_id AND from_user_id = r.referred_id), 0) AS commission_earned {from} ORDER BY r.created_at DESC LIMIT 25 OFFSET {}",
                            (page - 1) * 25
                        ),
                    )
                    .await?;
                Page(
                    "admin/referrals",
                    json!({ "referrals": list, "page": page, "totalPages": pages(total, 25), "total": total, "search": search, "status": q("status"),
                        "summary": { "totalReferrals": int(&m["total"])?, "bonusPaidCount": int(&m["paid"])?, "heldCount": int(&m["held"])?, "totalCommissionPaid": num(dec(&m["commission"])?) } }),
                )
            }
            "users" => {
                let search = js::trim(q("search"));
                let mut s = Sift::default();
                if !search.is_empty() {
                    let exact = if search.len() <= 9 && search.bytes().all(|b| b.is_ascii_digit()) { format!(" OR id = {}", search.parse::<i32>().ok()?) } else { String::new() };
                    s.like(search, &format!("(username ILIKE {{}} OR email ILIKE {{}} OR phone ILIKE {{}}{exact})"));
                }
                match q("status") {
                    "banned" => s.plain("is_banned = true"),
                    "active" => s.plain("is_banned = false"),
                    "email_verified" => s.plain("email_verified = true"),
                    "email_unverified" => s.plain("email_verified = false AND email IS NOT NULL"),
                    _ => {}
                }
                let total = s.count(db, "SELECT COUNT(*) FROM users {where}").await?;
                let list = s.rows(db, &format!("SELECT id, username, email, phone, coins, total_points, is_banned, email_verified, created_at FROM users {{where}} ORDER BY id DESC LIMIT 25 OFFSET {}", (page - 1) * 25)).await?;
                if q("format") == "json" {
                    let few: Vec<Value> = list.iter().take(8).map(|u| json!({ "id": u["id"], "username": u["username"], "phone": u["phone"], "is_banned": u["is_banned"] })).collect();
                    return Some(Json(json!({ "success": true, "total": total, "users": few })));
                }
                Page("admin/users", json!({ "users": list, "page": page, "totalPages": pages(total, 25), "total": total, "search": search, "status": q("status") }))
            }
            "user" => user(a, id).await?,
            "security-overview" => {
                let r = first(
                    db,
                    "SELECT COUNT(*) AS \"totalUsers\", COUNT(*) FILTER (WHERE email IS NOT NULL) AS \"emailUsers\", COUNT(*) FILTER (WHERE email IS NOT NULL AND email_verified = true) AS \"emailVerified\", COUNT(*) FILTER (WHERE withdraw_pin_hash IS NOT NULL) AS \"pinConfigured\",
                            (SELECT COUNT(*) FROM device_sessions WHERE revoked_at IS NULL) AS \"activeSessions\", (SELECT COUNT(*) FROM login_logs WHERE is_new_device = true AND created_at >= NOW() - INTERVAL '7 days') AS \"newDeviceLogins7d\",
                            COUNT(*) FILTER (WHERE withdraw_pin_locked_until IS NOT NULL AND withdraw_pin_locked_until > NOW()) AS \"pinLocked\", COUNT(*) FILTER (WHERE totp_enabled = true) AS \"totpEnabled\",
                            (SELECT COUNT(*) FROM failed_login_attempts WHERE created_at >= NOW() - INTERVAL '24 hours') AS \"failedLogins24h\" FROM users",
                    &[],
                )
                .await?;
                let stats: Map<String, Value> = r.as_object()?.iter().map(|(k, v)| Some((k.clone(), int(v)?.into()))).collect::<Option<_>>()?;
                let logs = rows(
                    db,
                    "SELECT * FROM admin_logs WHERE action_type IN ('PASSWORD_CHANGED','WITHDRAW_PIN_CREATED','WITHDRAW_PIN_CHANGED','WITHDRAW_PIN_RESET','NEW_DEVICE_LOGIN','DEVICE_SESSION_REVOKED','ALL_OTHER_SESSIONS_REVOKED','EMAIL_VERIFIED','EMAIL_VERIFICATION_RESEND','EMAIL_VERIFICATION_SENT','2FA_ENABLED','2FA_DISABLED') ORDER BY created_at DESC LIMIT 25",
                    &[],
                )
                .await?;
                Page("admin/security-overview", json!({ "stats": stats, "recentLogs": logs }))
            }
            "bot-logs" => {
                let mut s = Sift::default();
                s.when(q("risk_level"), "risk_level = {}");
                s.when(q("endpoint"), "endpoint = {}");
                s.when(q("ip"), "ip = {}");
                s.range(a, "b.created_at");
                let total = s.count(db, "SELECT COUNT(*) FROM bot_activity_logs b {where}").await?;
                let list = s.rows(db, &format!("SELECT b.*, u.username FROM bot_activity_logs b LEFT JOIN users u ON u.id = b.user_id {{where}} ORDER BY b.created_at DESC LIMIT 25 OFFSET {}", (page - 1) * 25)).await?;
                let sum = first(db, "SELECT COUNT(*) FILTER (WHERE created_at > NOW() - INTERVAL '24 hours') AS last24h, COUNT(*) FILTER (WHERE risk_level = 'high' AND created_at > NOW() - INTERVAL '24 hours') AS high24h, COUNT(*) FILTER (WHERE blocked = true AND created_at > NOW() - INTERVAL '24 hours') AS blocked24h FROM bot_activity_logs", &[]).await?;
                Page("admin/bot-logs", json!({ "logs": list, "page": page, "totalPages": pages(total, 25), "total": total, "filters": filters(a, &["risk_level", "endpoint", "ip", "from", "to"]), "summary": sum }))
            }
            "bot-monitoring" => {
                let today = first(db, "SELECT COUNT(*) AS total, COUNT(*) FILTER (WHERE blocked) AS blocked FROM bot_activity_logs WHERE ((created_at AT TIME ZONE current_setting('TimeZone')) AT TIME ZONE $1::text)::date = (NOW() AT TIME ZONE $1::text)::date", &[&a.tz]).await?;
                Page(
                    "admin/bot-monitoring",
                    json!({
                        "user": a.user?.raw, "statsToday": today,
                        "byRisk": rows(db, "SELECT risk_level, COUNT(*) AS cnt FROM bot_activity_logs WHERE created_at > NOW() - INTERVAL '7 days' GROUP BY risk_level", &[]).await?,
                        "byEndpoint": rows(db, "SELECT endpoint, COUNT(*) AS cnt FROM bot_activity_logs WHERE created_at > NOW() - INTERVAL '7 days' GROUP BY endpoint ORDER BY cnt DESC LIMIT 8", &[]).await?,
                        "ipRuleCounts": first(db, "SELECT COUNT(*) FILTER (WHERE type='block') AS blocked_ips, COUNT(*) FILTER (WHERE type='whitelist') AS whitelisted_ips FROM ip_rules", &[]).await?,
                        "recentLogs": rows(db, "SELECT * FROM bot_activity_logs ORDER BY created_at DESC LIMIT 20", &[]).await?
                    }),
                )
            }
            "ip-rules" => Page("admin/bot-ip-rules", json!({ "user": a.user?.raw, "rules": rows(db, "SELECT * FROM ip_rules ORDER BY created_at DESC", &[]).await? })),
            "matches" => Page("admin/matches", json!({ "matches": rows(db, "SELECT * FROM matches ORDER BY start_time DESC", &[]).await?, "businessTz": a.tz })),
            "markets" => {
                let m = first(db, "SELECT * FROM matches WHERE id = $1", &[&id]).await?;
                m.is_object().then_some(()).or_else(|| a.lost("text", "Match not found"))?;
                let list = rows(db, "SELECT * FROM markets WHERE match_id = $1 ORDER BY id", &[&id]).await?;
                Page("admin/markets", json!({ "match": m, "markets": list, "$runners": true }))
            }
            "bonuses" => Page(
                "admin/bonuses",
                json!({
                    "bonuses": rows(db, "SELECT b.*, u.username FROM bonuses b LEFT JOIN users u ON u.id = b.user_id ORDER BY b.created_at DESC LIMIT 200", &[]).await?,
                    "stats": first(db, "SELECT COUNT(*) FILTER (WHERE status = 'active') AS active, COUNT(*) FILTER (WHERE status = 'completed') AS completed, COUNT(*) FILTER (WHERE status = 'cancelled') AS cancelled, COALESCE(SUM(bonus_amount) FILTER (WHERE status = 'active'), 0) AS total_active_amount FROM bonuses", &[]).await?
                }),
            ),
            "vip" => vip(a).await?,
            "vip-history" => {
                let mut s = Sift::default();
                s.when(q("type"), "h.reward_type = {}");
                let total = s.count(db, "SELECT COUNT(*) FROM vip_reward_history h {where}").await?;
                let list = s.rows(db, &format!("SELECT h.*, u.username FROM vip_reward_history h LEFT JOIN users u ON u.id = h.user_id {{where}} ORDER BY h.created_at DESC LIMIT 50 OFFSET {}", (page - 1) * 50)).await?;
                let ups = counted(a, "SELECT COUNT(*) FROM vip_upgrade_history").await?;
                let up = rows(db, "SELECT h.*, u.username FROM vip_upgrade_history h LEFT JOIN users u ON u.id = h.user_id ORDER BY h.created_at DESC LIMIT 50", &[]).await?;
                Page(
                    "admin/vip-history",
                    json!({ "rewardHistory": { "rows": list, "total": total, "page": page, "totalPages": pages(total, 50) }, "upgradeHistory": { "rows": up, "total": ups, "page": 1, "totalPages": pages(ups, 50) }, "page": page, "rewardType": Some(q("type")).filter(|t| !t.is_empty()), "active": "vip" }),
                )
            }
            "promotions" => Page("admin/promotions", json!({ "promotions": rows(db, "SELECT * FROM promotions ORDER BY position ASC, created_at DESC", &[]).await? })),
            "tournaments" => Page(
                "admin/tournaments",
                json!({
                    "tournaments": rows(db, "SELECT t.*, COUNT(p.id) AS participant_count FROM tournaments t LEFT JOIN tournament_participants p ON p.tournament_id = t.id GROUP BY t.id ORDER BY t.created_at DESC", &[]).await?,
                    "stats": first(db, "SELECT COUNT(*) AS total, COUNT(*) FILTER (WHERE status = 'live') AS live, COUNT(*) FILTER (WHERE status = 'upcoming') AS upcoming, COUNT(*) FILTER (WHERE status = 'completed') AS completed FROM tournaments", &[]).await?
                }),
            ),
            "news" => Page("admin/news", json!({ "newsList": rows(db, "SELECT * FROM news ORDER BY created_at DESC LIMIT 200", &[]).await? })),
            "activity" => {
                let mut s = Sift::default();
                s.when(q("action_type"), "action_type = {}");
                s.like(q("q"), "(admin_username ILIKE {} OR details ILIKE {})");
                let list = s.rows(db, "SELECT * FROM admin_logs {where} ORDER BY created_at DESC LIMIT 300").await?;
                let types: Vec<Value> = rows(db, "SELECT DISTINCT action_type FROM admin_logs ORDER BY action_type", &[]).await?.iter().map(|r| r["action_type"].clone()).collect();
                Page("admin/activity", json!({ "logs": list, "$clean": { "logs": "details" }, "actionTypes": types, "filters": filters(a, &["action_type", "q"]) }))
            }
            "roles" => Page("admin/roles", json!({ "roles": roles(db).await?, "permissionGroups": groups(), "error": null })),
            "roles-matrix" => Page("admin/roles-matrix", json!({ "roles": roles(db).await?, "permissionGroups": groups() })),
            "role" => {
                let r = first(db, "SELECT * FROM roles WHERE id::text = $1 OR key = $1", &[&id.to_string()]).await?;
                r.is_object().then_some(()).or_else(|| a.gone("/admin/roles", "admin_role_not_found"))?;
                Page("admin/role-edit", json!({ "role": r, "permissionGroups": groups() }))
            }
            "user-roles" => {
                let mut s = Sift::default();
                s.plain("role = 'admin'");
                s.like(q("q"), "username ILIKE {}");
                Page("admin/user-roles", json!({ "users": s.rows(db, "SELECT id, username, email, role, role_key FROM users {where} ORDER BY username ASC LIMIT 200").await?, "roles": roles(db).await?, "search": q("q") }))
            }
            "legacy-admins" => Page("admin/legacy-admins", json!({ "users": rows(db, "SELECT id, username, email, phone, created_at, last_login FROM users WHERE role='admin' AND role_key IS NULL AND deleted_at IS NULL ORDER BY username ASC LIMIT 200", &[]).await?, "roles": roles(db).await? })),
            "templates" => {
                let mut s = Sift::default();
                if matches!(q("channel"), "email" | "sms" | "in_app") {
                    s.when(q("channel"), "channel = {}");
                }
                if matches!(q("lang"), "bn" | "en") {
                    s.when(q("lang"), "lang = {}");
                }
                s.like(q("q"), "(template_key ILIKE {} OR name ILIKE {})");
                Page("admin/notification-templates", json!({ "list": s.rows(db, "SELECT * FROM notification_templates {where} ORDER BY template_key, channel, lang").await?, "filters": filters(a, &["channel", "lang", "q"]), "error": null, "success": null }))
            }
            "template-new" => Page("admin/notification-template-form", json!({ "tmpl": null, "error": null })),
            "template" => {
                let t = first(db, "SELECT * FROM notification_templates WHERE id = $1", &[&id]).await?;
                t.is_object().then_some(()).or_else(|| a.gone("/admin/notification-templates", ""))?;
                Page("admin/notification-template-form", json!({ "tmpl": t, "error": null }))
            }
            "fraud-monitoring" => {
                let tally = |list: Vec<Value>, key: &str, names: &[&str]| {
                    let mut m: Map<String, Value> = names.iter().map(|n| (n.to_string(), 0.into())).collect();
                    for r in list {
                        m.insert(r[key].as_str().unwrap_or("null").into(), int(&r["c"])?.into());
                    }
                    Some(m)
                };
                let level = tally(rows(db, "SELECT risk_level, COUNT(*) AS c FROM fraud_flags WHERE status = 'open' GROUP BY risk_level", &[]).await?, "risk_level", &["high", "medium", "low"])?;
                let status = tally(rows(db, "SELECT status, COUNT(*) AS c FROM fraud_flags GROUP BY status", &[]).await?, "status", &["open", "reviewed", "dismissed"])?;
                let signals = rows(db, "SELECT unnest(signal_types) AS type, COUNT(*)::int AS count FROM fraud_flags GROUP BY 1 ORDER BY 2 DESC LIMIT 10", &[]).await?;
                let top = rows(db, "SELECT f.user_id, u.username, COUNT(*) AS flag_count, MAX(f.risk_score) AS max_score, MAX(f.created_at) AS last_flag_at FROM fraud_flags f LEFT JOIN users u ON u.id = f.user_id WHERE f.status = 'open' GROUP BY f.user_id, u.username ORDER BY max_score DESC, flag_count DESC LIMIT 10", &[]).await?;
                let trend = rows(db, "SELECT DATE(created_at) AS day, COUNT(*)::int AS count FROM fraud_flags WHERE created_at >= NOW() - INTERVAL '14 days' GROUP BY DATE(created_at) ORDER BY day ASC", &[]).await?;
                let score = dec(&first(db, "SELECT COALESCE(AVG(risk_score), 0) AS s FROM fraud_flags WHERE status = 'open'", &[]).await?["s"])?;
                Page("admin/fraud-monitoring", json!({ "dashStats": { "riskByLevel": level, "statusCounts": status, "topSignals": signals, "topUsers": top, "trend": trend, "avgOpenRiskScore": num((score + 0.5).floor()) } }))
            }
            "fraud-logs" => {
                let mut s = Sift::default();
                s.when(q("risk_level"), "risk_level = {}");
                s.when(q("status"), "status = {}");
                s.when(digits(q("user_id")), "user_id = ({})::int");
                s.range(a, "f.created_at");
                let total = s.count(db, "SELECT COUNT(*) FROM fraud_flags f {where}").await?;
                let list = s.rows(db, &format!("SELECT f.*, u.username, u.email, u.phone FROM fraud_flags f LEFT JOIN users u ON u.id = f.user_id {{where}} ORDER BY f.created_at DESC LIMIT 25 OFFSET {}", (page - 1) * 25)).await?;
                Page("admin/fraud-logs", json!({ "logs": list, "page": page, "totalPages": pages(total, 25), "total": total, "filters": filters(a, &["risk_level", "status", "user_id", "from", "to"]) }))
            }
            "duplicates" => {
                let mut s = Sift::default();
                s.when(q("status"), "status = {}");
                s.when(digits(q("min_score")), "risk_score >= ({})::int");
                s.when(digits(q("user_id")), "user_id = ({})::int");
                let total = s.count(db, "SELECT COUNT(*) FROM duplicate_account_flags {where}").await?;
                let list = s.rows(db, &format!("SELECT f.*, u.username, u.email, u.phone FROM duplicate_account_flags f LEFT JOIN users u ON u.id = f.user_id {{where}} ORDER BY f.risk_score DESC, f.created_at DESC LIMIT 25 OFFSET {}", (page - 1) * 25)).await?;
                Page("admin/duplicate-accounts", json!({ "logs": list, "page": page, "totalPages": pages(total, 25), "total": total, "filters": filters(a, &["status", "min_score", "user_id"]) }))
            }
            "reports" => reports(a).await?,
            "login-history" => {
                let mut s = Sift::default();
                s.like(q("q"), "(u.username ILIKE {} OR l.ip ILIKE {} OR l.location ILIKE {})");
                if q("new_device") == "1" {
                    s.plain("l.is_new_device = true");
                }
                s.range(a, "l.created_at");
                let total = s.count(db, "SELECT COUNT(*) FROM login_logs l LEFT JOIN users u ON u.id = l.user_id {where}").await?;
                let mut list = s.rows(db, &format!("SELECT l.id, l.user_id, l.ip, l.user_agent, l.created_at, l.is_new_device, l.location, u.username FROM login_logs l LEFT JOIN users u ON u.id = l.user_id {{where}} ORDER BY l.created_at DESC LIMIT 30 OFFSET {}", (page - 1) * 30)).await?;
                agents(&mut list);
                Page("admin/login-history", json!({ "logs": list, "total": total, "page": page, "limit": 30, "totalPages": pages(total, 30), "filters": filters(a, &["q", "new_device", "from", "to"]) }))
            }
            "password-resets" => {
                let status = a.query.get("status").map_or("pending", String::as_str);
                db.execute("UPDATE password_reset_requests SET status = 'expired' WHERE status = 'pending' AND expires_at <= NOW()", &[]).await.noted()?;
                let mut s = Sift::default();
                if matches!(status, "pending" | "used" | "expired" | "locked" | "cancelled") {
                    s.when(status, "r.status = {}");
                }
                let find: String = q("q").chars().take(100).collect();
                s.like(&find, "(u.username ILIKE {} OR u.email ILIKE {} OR u.phone ILIKE {})");
                let total = s.count(db, "SELECT COUNT(*) FROM password_reset_requests r JOIN users u ON u.id = r.user_id {where}").await?;
                let list = s
                    .rows(
                        db,
                        &format!(
                            "SELECT r.id, r.user_id, r.status, r.attempts, r.requested_ip, r.created_at, r.expires_at, r.revealed_at, r.used_at, r.cancelled_at, r.user_note, r.note_at, u.username, u.phone, u.email, ra.username AS revealed_by_name, ca.username AS cancelled_by_name
                               FROM password_reset_requests r JOIN users u ON u.id = r.user_id LEFT JOIN users ra ON ra.id = r.revealed_by LEFT JOIN users ca ON ca.id = r.cancelled_by {{where}} ORDER BY (r.status = 'pending') DESC, r.created_at DESC LIMIT 30 OFFSET {}",
                            (page - 1) * 30
                        ),
                    )
                    .await?;
                let saved: Map<String, Value> = rows(db, "SELECT key, COALESCE(value::text, '') AS value FROM site_settings WHERE key IN ('support_telegram_url','support_whatsapp','support_messenger','support_phone')", &[]).await?.iter().map(|r| Some((r["key"].as_str()?.to_string(), r["value"].clone()))).collect::<Option<_>>()?;
                Page(
                    "admin/password-resets",
                    json!({ "rows": list, "total": total, "page": page, "limit": 30, "totalPages": pages(total, 30), "filters": { "status": status, "q": find }, "ttlMinutes": crate::pages::code_minutes(), "canEdit": who.can("users_edit"), "canReveal": who.can("security_reset"),
                        "canEditSettings": who.can("settings_edit"), "supportSettings": saved, "supportSaved": q("support") == "saved", "supportError": q("support") == "invalid", "revealed": null }),
                )
            }
            "api-keys" => Page("admin/api-keys", json!({ "keys": rows(db, "SELECT k.id, k.name, k.description, k.scopes, k.enabled, k.expires_at, k.last_used, k.created_by, k.created_at, u.username AS created_by_username FROM api_keys k LEFT JOIN users u ON u.id = k.created_by ORDER BY k.created_at DESC", &[]).await?, "newKey": null })),
            "api-logs" => {
                let mut s = Sift::default();
                s.like(q("endpoint"), "l.endpoint ILIKE {}");
                s.when(q("method"), "l.method = {}");
                if q("status").len() == 3 && q("status").bytes().all(|b| b.is_ascii_digit()) {
                    s.when(q("status"), "l.status_code = ({})::int");
                }
                s.when(q("ip"), "l.ip = {}");
                s.when(digits(q("api_key_id")), "l.api_key_id = ({})::int");
                s.range(a, "l.created_at");
                let total = s.count(db, "SELECT COUNT(*) FROM api_usage_logs l {where}").await?;
                let list = s.rows(db, &format!("SELECT l.*, u.username, k.name AS api_key_name FROM api_usage_logs l LEFT JOIN users u ON u.id = l.user_id LEFT JOIN api_keys k ON k.id = l.api_key_id {{where}} ORDER BY l.created_at DESC LIMIT 40 OFFSET {}", (page - 1) * 40)).await?;
                let sum = s.rows(db, "SELECT COUNT(*) AS total_requests, COUNT(*) FILTER (WHERE status_code >= 200 AND status_code < 300) AS success_count, COUNT(*) FILTER (WHERE status_code >= 400) AS error_count, COALESCE(AVG(response_time_ms), 0) AS avg_response_ms, COALESCE(MAX(response_time_ms), 0) AS max_response_ms FROM api_usage_logs l {where}").await?.pop()?;
                let keys = rows(db, "SELECT id, name FROM api_keys ORDER BY name", &[]).await?;
                s.plain("l.api_key_id IS NOT NULL");
                let top = s.rows(db, "SELECT k.name, COUNT(*) AS request_count FROM api_usage_logs l JOIN api_keys k ON k.id = l.api_key_id {where} GROUP BY k.name ORDER BY request_count DESC LIMIT 5").await?;
                Page("admin/api-logs", json!({ "logs": list, "page": page, "totalPages": pages(total, 40), "total": total, "filters": filters(a, &["endpoint", "method", "status", "ip", "api_key_id", "from", "to"]), "analytics": sum, "topKeys": top, "apiKeys": keys }))
            }
            "audit-logs" => {
                let s = crate::panel::audit(a);
                let total = s.count(db, "SELECT COUNT(*) FROM audit_logs {where}").await?;
                let list = s.rows(db, &format!("SELECT * FROM audit_logs {{where}} ORDER BY created_at DESC LIMIT 30 OFFSET {}", (page - 1) * 30)).await?;
                let by = rows(db, "SELECT category, COUNT(*)::int AS count FROM audit_logs GROUP BY category ORDER BY COUNT(*) DESC", &[]).await?;
                let mut risk: Map<String, Value> = RISKS.iter().map(|r| (r.to_string(), 0.into())).collect();
                for r in rows(db, "SELECT risk_level, COUNT(*)::int AS c FROM audit_logs GROUP BY risk_level", &[]).await? {
                    risk.insert(r["risk_level"].as_str().unwrap_or("null").into(), r["c"].clone());
                }
                Page(
                    "admin/audit-logs",
                    json!({ "logs": list, "$clean": { "logs": "details" }, "total": total, "page": page, "totalPages": pages(total, 30), "filters": filters(a, &["q", "actorType", "category", "status", "riskLevel", "action", "from", "to"]), "categoryCounts": by, "riskCounts": risk, "categories": CATEGORIES, "riskLevels": RISKS }),
                )
            }
            _ => return self.more(a, who, raw).await,
        })
    }
}

/// ছাঁকনির সংখ্যা; ভুল বা অসম্ভব বড় হলে -1, যেটা কারো id নয়: পাতা ভাঙে না, তালিকা ফাঁকা থাকে
pub fn digits(v: &str) -> &str {
    if v.is_empty() || (v.len() <= 9 && v.bytes().all(|b| b.is_ascii_digit())) { v } else { "-1" }
}
pub fn filters(a: &Asked<'_>, keys: &[&str]) -> Value {
    keys.iter().map(|k| (k.to_string(), Value::from(a.query.get(*k).map_or("", String::as_str)))).collect::<Map<_, _>>().into()
}
fn agents(list: &mut [Value]) {
    for l in list {
        let (os, browser, kind) = device(l["user_agent"].as_str().unwrap_or(""));
        l["os"] = os.into();
        l["browser"] = browser.into();
        l["deviceType"] = kind.into();
    }
}
/// services/referralRewards.js parseSlabs
fn slabs(raw: &str) -> Option<Value> {
    let v: Value = serde_json::from_str(raw).ok()?;
    let mut before = 0.0;
    let mut out = Vec::new();
    for t in v.as_array().filter(|a| !a.is_empty())? {
        let (min, amount) = (dec(&t["min"])?, dec(&t["amount"])?);
        (min.is_finite() && min > before && amount.is_finite() && amount >= 0.0).then_some(())?;
        before = min;
        out.push(json!({ "min": num(min), "amount": num(amount) }));
    }
    Some(out.into())
}

async fn vip(a: &Asked<'_>) -> Option<Out> {
    let db = a.db;
    let per = rows(db, "SELECT vl.level, vl.name, vl.icon, vl.is_active, COUNT(u.id) AS user_count, COALESCE(SUM(u.total_turnover), 0) AS total_turnover FROM vip_levels vl LEFT JOIN users u ON u.vip_level = vl.level GROUP BY vl.level, vl.name, vl.icon, vl.is_active ORDER BY vl.level ASC", &[]).await?;
    let kinds = [("totalUpgradeBonus", "upgrade_bonus"), ("totalDailyBonus", "daily_bonus"), ("totalWeeklyBonus", "weekly_bonus"), ("totalMonthlyBonus", "monthly_bonus"), ("totalCashback", "cashback")];
    let mut paid: BTreeMap<(i64, String), f64> = BTreeMap::new();
    for r in rows(db, "SELECT vip_level AS level, reward_type, SUM(amount) AS s FROM vip_reward_history WHERE vip_level IS NOT NULL GROUP BY 1, 2", &[]).await? {
        paid.insert((int(&r["level"])?, r["reward_type"].as_str().unwrap_or("").into()), dec(&r["s"]).unwrap_or(0.0));
    }
    let mut list = Vec::new();
    for r in &per {
        let level = int(&r["level"])?;
        let mut o = json!({ "level": r["level"], "name": r["name"], "icon": r["icon"], "isActive": r["is_active"], "userCount": int(&r["user_count"])?, "totalTurnover": num(dec(&r["total_turnover"])?) });
        for (k, t) in kinds {
            o[k] = num(paid.get(&(level, t.to_string())).copied().unwrap_or(0.0));
        }
        o["totalAll"] = num(js::number(&first(db, "SELECT COALESCE(SUM(amount), 0)::text AS s FROM vip_reward_history WHERE vip_level = $1", &[&(level as i32)]).await?["s"].as_str()?.to_string()));
        list.push(o);
    }
    let mut ups = Vec::new();
    for r in rows(db, "SELECT to_level, COUNT(*) AS n, COALESCE(SUM(bonus),0) AS b FROM vip_upgrade_history GROUP BY to_level ORDER BY to_level ASC", &[]).await? {
        ups.push(json!({ "toLevel": r["to_level"], "upgradeCount": int(&r["n"])?, "totalBonusPaid": num(dec(&r["b"])?) }));
    }
    let grand = dec(&first(db, "SELECT COALESCE(SUM(amount),0) AS s FROM vip_reward_history", &[]).await?["s"])?;
    Some(Page("admin/vip", json!({ "levels": rows(db, "SELECT * FROM vip_levels ORDER BY level ASC", &[]).await?, "analytics": { "perLevel": list, "upgradeStats": ups, "grandTotalBonus": num(grand) }, "active": "vip" })))
}

async fn reports(a: &Asked<'_>) -> Option<Out> {
    let db = a.db;
    let get = |k: &str| a.query.get(k).cloned();
    let from = match get("from") {
        Some(f) => f,
        None => day(a, 30).await?,
    };
    let to = match get("to") {
        Some(t) => t,
        None => day(a, 0).await?,
    };
    let within = |c: &str| format!("{c} >= ((($1::text)::date)::timestamp AT TIME ZONE $3::text) AT TIME ZONE current_setting('TimeZone') AND {c} < ((($2::text)::date + 1)::timestamp AT TIME ZONE $3::text) AT TIME ZONE current_setting('TimeZone')");
    let args: [&(dyn ToSql + Sync); 3] = [&from, &to, &a.tz];
    let paid = |kind: &str| format!("SELECT COALESCE(SUM(amount),0) AS total, COUNT(*) AS cnt FROM payment_requests WHERE type = '{kind}' AND status = 'approved' AND {}", within("created_at"));
    let (deposits, withdrawals) = (first(db, &paid("deposit"), &args).await?, first(db, &paid("withdraw"), &args).await?);
    let mut bets = first(db, &format!("SELECT COALESCE(SUM(stake),0) AS total_stake, COUNT(*) AS cnt, 0 AS total_payout FROM bets WHERE COALESCE(is_demo, false) = false AND {}", within("created_at")), &args).await?;
    let users = first(db, &format!("SELECT COUNT(*) AS cnt FROM users WHERE {}", within("created_at")), &args).await?;
    let (staked, back) = house(a, &from, &to).await?;
    bets["total_payout"] = num(back);
    let biz = |c: &str| format!("((({c} AT TIME ZONE current_setting('TimeZone')) AT TIME ZONE $3::text)::date)");
    let days = "FROM generate_series(($1::text)::date, ($2::text)::date, '1 day') d";
    let trend = rows(
        db,
        &format!(
            "SELECT d::date AS day, COALESCE(SUM(b.stake) FILTER (WHERE {c} = d::date),0) AS staked, COALESCE(SUM(b.stake * b.odd) FILTER (WHERE {c} = d::date AND b.status='won'),0) AS payout {days} LEFT JOIN bets b ON {c} = d::date GROUP BY d ORDER BY d",
            c = biz("b.created_at")
        ),
        &args,
    )
    .await?;
    let trend: Vec<Value> = trend.iter().map(|r| Some(json!({ "day": r["day"], "ggr": num(dec(&r["staked"])? - dec(&r["payout"])?) }))).collect::<Option<_>>()?;
    let joined = rows(db, &format!("SELECT d::date AS day, COUNT(u.id)::int AS count {days} LEFT JOIN users u ON {} = d::date GROUP BY d ORDER BY d", biz("u.created_at")), &args).await?;
    Some(Page("admin/reports", json!({ "from": from, "to": to, "deposits": deposits, "withdrawals": withdrawals, "bets": bets, "newUsers": users["cnt"], "netRevenue": num(staked - back), "ggrTrend": trend, "userTrend": joined })))
}

/// এক ইউজারের সব তথ্য
async fn user(a: &Asked<'_>, id: i32) -> Option<Out> {
    let db = a.db;
    let u = first(
        db,
        "SELECT id, username, email, phone, full_name, avatar, role, role_key, coins, total_deposited, total_turnover, total_points, vip_level, referral_code, is_banned, admin_note, last_login, last_ip, login_count, created_at, email_verified, totp_enabled, self_exclude_until, deleted_at, agent_id FROM users WHERE id = $1",
        &[&id],
    )
    .await?;
    u.is_object().then_some(()).or_else(|| a.gone("/admin/users", "admin_user_not_found_x"))?;
    let mut bets = rows(db, &format!("{} SELECT id, tab, title, detail, stake, win, status, at FROM rows ORDER BY at DESC, id DESC LIMIT 50", include_str!("../sql/bet_history.sql")), &[&id]).await?;
    numbers(&mut bets, &["stake", "win"])?;
    let list = |sql: &'static str| async move { rows(db, sql, &[&id]).await };
    let same = match u["last_ip"].as_str().filter(|i| !i.is_empty()) {
        Some(ip) => rows(db, "SELECT id, username, email FROM users WHERE last_ip = $1 AND id <> $2", &[&ip, &id]).await?,
        None => Vec::new(),
    };
    let m = first(
        db,
        "SELECT (SELECT COUNT(*) FROM users WHERE referred_by_id = $1) AS refs, (SELECT COALESCE(SUM(amount),0) FROM payment_requests WHERE user_id=$1 AND type='deposit' AND status='approved') AS \"totalDeposit\", (SELECT COALESCE(SUM(amount),0) FROM payment_requests WHERE user_id=$1 AND type='withdraw' AND status='approved') AS \"totalWithdraw\",
                (SELECT COALESCE(SUM(stake),0) FROM bets WHERE user_id=$1) AS \"totalBet\", (SELECT COUNT(*) FROM bets WHERE user_id=$1) AS \"betCount\"",
        &[&id],
    )
    .await?;
    let reset = "GREATEST(password_reset_at, password_direct_reset_at)";
    let p = first(
        db,
        &format!(
            "SELECT COALESCE(withdraw_pin_hash, '') <> '' AS configured, withdraw_pin_created_at AS made, withdraw_pin_updated_at AS changed, COALESCE(withdraw_pin_locked_until > NOW(), false) AS locked, GREATEST(0, CEIL(EXTRACT(EPOCH FROM withdraw_pin_locked_until - NOW()) * 1000))::float8 AS left,
                    COALESCE({reset} + make_interval(hours => h.n) > NOW() AND (post_reset_hold_cleared_at IS NULL OR post_reset_hold_cleared_at < {reset}), false) AS held, GREATEST(1, CEIL(EXTRACT(EPOCH FROM ({reset} + make_interval(hours => h.n) - NOW())) / 60))::float8 AS minutes
               FROM users, (SELECT CASE WHEN v = '' THEN 0 WHEN v ~ '^[0-9]{{1,3}}$' AND v::int <= 720 THEN v::int ELSE 720 END AS n FROM (SELECT COALESCE((SELECT BTRIM(value::text) FROM site_settings WHERE key = 'post_reset_hold_hours'), '') AS v) s) h WHERE id = $1"
        ),
        &[&id],
    )
    .await?;
    let flags = list("SELECT * FROM fraud_flags WHERE user_id = $1 ORDER BY created_at DESC").await?;
    let open: Vec<&Value> = flags.iter().filter(|f| f["status"] == "open").collect();
    let level = ["high", "medium", "low"].into_iter().find(|l| open.iter().any(|f| f["risk_level"] == *l)).unwrap_or("none");
    let mut logins = list("SELECT l.id, l.user_id, l.ip, l.user_agent, l.created_at, l.is_new_device, l.location FROM login_logs l WHERE l.user_id = $1 ORDER BY l.created_at DESC LIMIT 10").await?;
    agents(&mut logins);
    let sessions = list("SELECT id, device_name, browser, os, device_type, ip, location, is_new_device, is_trusted, trusted_at, device_label, created_at, last_activity, false AS is_current FROM device_sessions WHERE user_id = $1 AND revoked_at IS NULL ORDER BY last_activity DESC").await?;
    let tab = a.query.get("tab").map_or("", String::as_str);
    let tab = ["summary", "transactions", "bets", "bonuses", "devices", "notes"].into_iter().find(|t| *t == tab).unwrap_or("summary");
    let held = p["held"] == true;
    Some(Page(
        "admin/user-detail",
        json!({
            "u": u, "bets": bets, "transactions": list("SELECT * FROM coin_transactions WHERE user_id = $1 ORDER BY created_at DESC LIMIT 50").await?,
            "payments": rows(db, &format!("SELECT {PAYMENT} FROM payment_requests pr WHERE pr.user_id = $1 ORDER BY pr.created_at DESC LIMIT 50"), &[&id]).await?,
            "sameIp": same, "referralCount": int(&m["refs"])?, "stats": { "totalDeposit": m["totalDeposit"], "totalWithdraw": m["totalWithdraw"], "totalBet": m["totalBet"], "betCount": m["betCount"] },
            "pinStatus": { "configured": p["configured"], "createdAt": p["made"], "updatedAt": p["changed"], "locked": p["locked"], "remainingMs": p["left"].as_f64().map_or(0.into(), num) },
            "resetHold": { "blocked": held, "minutesLeft": if held { p["minutes"].as_f64().map_or(0.into(), num) } else { 0.into() } },
            "fraudStatus": { "currentRiskLevel": level, "openCount": open.len(), "flags": flags }, "deviceOverview": { "recentLogins": logins, "activeSessions": sessions },
            "bonuses": list("SELECT * FROM bonuses WHERE user_id = $1 ORDER BY created_at DESC LIMIT 50").await?, "freeBets": list("SELECT * FROM free_bets WHERE user_id = $1 ORDER BY created_at DESC LIMIT 50").await?, "tab": tab
        }),
    ))
}

impl Reads {
    /// দ্বিতীয় মান: after.rs-এর কাজ (সকেটে জানানো)
    pub async fn admin<B>(&self, req: &Request<B>, ip: IpAddr) -> Option<(Response<Body>, Option<Value>)> {
        let path = req.uri().path();
        // ব্যাকআপ ডাউনলোড GET: POST-এ 2FA যাচাইয়ের পর সেশনে ২ মিনিটের অনুমতি থাকে
        if *req.method() == Method::GET {
            let parts: Vec<&str> = path.split('/').collect();
            if let ["", "admin", "backups", n, "download"] = parts.as_slice() {
                let id = crate::desk::number(n)?;
                let h = req.headers();
                let origin = self.same_origin(h)?;
                let db = self.db.get().await?;
                let admin = self.sessions.load_admin(h, &db).await?;
                let user: &User = admin.session.user.as_ref()?;
                let who = self.viewer(user.id, &db).await?;
                who.can("backups_manage").then_some(())?;
                let encoding = accepted(h)?;
                let quota = (&USER, self.general.hit(Who::User(user.id), &USER)?);
                let accept = h.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or("");
                let ok = admin.grant.as_ref().is_some_and(|(g, until)| g == &id.to_string() && crate::session::now_ms() <= *until);
                if !ok {
                    let reply = Reply { origin, cache: Some("no-store, private"), ..Reply::found("/admin/backups".into(), accept) };
                    return self.reply(h, reply, encoding, Some(&admin.session), quota).map(|r| (r, None));
                }
                let (file, at, size) = crate::vault::download_file(&self.db, id).await?;
                let open = tokio::fs::File::open(at).await.ok()?;
                let reply = Reply { origin, content_type: "application/octet-stream", cache: Some("no-store, private"), download: Some(format!("attachment; filename=\"{file}\"")), ..Reply::json("".into()) };
                return self.reply(h, reply, None, Some(&admin.session), quota).map(|mut r| {
                    r.headers_mut().remove(header::ETAG);
                    r.headers_mut().insert(header::CONTENT_LENGTH, size.into());
                    (r.map(|_| crate::file_body(open, size)), None)
                });
            }
        }
        let spot = seek(path)?;
        let plain = *req.method() == Method::GET;
        // ভুল নম্বর হলে আগের পাতায় ফেরত, বার্তাসহ
        (plain && (spot.id != 0 || !crate::turned::counted("get", path))).then_some(())?;
        let h = req.headers();
        let origin = self.same_origin(h)?;
        let mut asked = query(req.uri().query());
        let undated = days(&mut asked);
        let db = self.db.get().await?;
        let admin = self.sessions.load_admin(h, &db).await?;
        let user: &User = admin.session.user.as_ref()?;
        let who = self.viewer(user.id, &db).await?;
        (spot.permission.is_empty() || who.can(spot.permission)).then_some(())?;
        let encoding = accepted(h)?;
        let host = h.get(header::HOST)?.to_str().ok()?;
        let mut general = (&USER, self.general.hit(Who::User(user.id), &USER)?);
        if path.contains("/api/") {
            general = (&API, self.api.hit(Who::User(user.id), &API)?);
        }
        let tally = if spot.side { None } else { Some(Tally::add(&db, vec![format!("rl:adminaction:{}", ip_key(ip)?.strip_prefix("ip:")?)]).await?) };
        let used = tally.as_ref().and_then(|t| t.hits.first().copied());
        let quota = match (used, &tally) {
            (Some(u), _) => (&ADMIN, ((ADMIN.max as i32 - u.0).max(0) as u32, u.1)),
            (None, None) => general,
            _ => return None,
        };
        let english = is_english(Some(&admin.session), h);
        let accept = h.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or("");
        let address = ip.to_string();
        let mut told = None;
        let mut say_next = undated.then(|| self.texts.get(english).map(|t| t.get("admin_date_filter_invalid"))).flatten();
        let mut noted = None;
        let mut mark = Value::Null;
        let work = async {
            (who.top || used.is_none_or(|u| u.0 <= ADMIN.max as i32)).then_some(())?;
            let say = self.texts.get(english)?;
            let proto = h.get("x-forwarded-proto").and_then(|v| v.to_str().ok()).and_then(|v| v.split(',').next()).map_or("http", str::trim);
            let base_url = self.base_url(proto, host);
            let ask = Asked { db: &db, user: Some(user), say: &say, tz: &self.business_tz, query: &asked, sid: Some(admin.session.sid()), base_url, max_age_ms: self.max_age_ms, english, in_app: false, referrer: "", captcha: Value::Null, lobby: &self.lobby, languages: &self.texts, path, from: (&address, h.get("x-forwarded-for").and_then(|v| v.to_str().ok()).unwrap_or("")), away: Default::default() };
            let private = Some("no-store, private");
            let Some(out) = spot.load(&ask, &who, req.uri().query()).await else {
                // সারিটা নেই
                let (to, message) = ask.away.into_inner()?;
                let none = hyper::StatusCode::NOT_FOUND;
                return Some(match to {
                    "text" => Reply { origin, status: none, cache: private, content_type: "text/html; charset=utf-8", ..Reply::json(message.into()) },
                    "json" => Reply { origin, status: none, cache: private, ..Reply::json(json!({ "error": message }).to_string().into()) },
                    to => {
                        say_next = Some(message).filter(|m| !m.is_empty()).or(say_next.take());
                        Reply { origin, cache: private, ..Reply::found(to.into(), accept) }
                    }
                });
            };
            Some(match out {
                Out::Part(view, own) => {
                    let (html, csp) = self.admin_html(view, &own, &admin, &who, path, &asked, english, &say, (proto, host), &db).await?;
                    Reply { origin, content_type: "text/html; charset=utf-8", cache: Some("no-store"), csp: Some(csp), ..Reply::json(html.into()) }
                }
                Json(mut v) => {
                    stamps(&mut v);
                    Reply { origin, cache: private, ..Reply::json(v.to_string().into()) }
                }
                Out::Raw(body, what) => {
                    told = what;
                    Reply { origin, cache: private, ..Reply::json(body.into()) }
                }
                Out::File { kind, name, body, log } => {
                    noted = log;
                    Reply { origin, content_type: kind, cache: private, download: Some(format!("attachment; filename=\"{name}\"")), ..Reply::json(body.into()) }
                }
                Out::Moved(to) => Reply { origin, cache: private, ..Reply::moved(to, accept) },
                Out::Marked(view, own, more) => {
                    mark = more;
                    let (html, csp) = self.admin_html(view, &own, &admin, &who, path, &asked, english, &say, (proto, host), &db).await?;
                    Reply { origin, content_type: "text/html; charset=utf-8", cache: private, csp: Some(csp), ..Reply::json(html.into()) }
                }
                Page(view, own) => {
                    let (html, csp) = self.admin_html(view, &own, &admin, &who, path, &asked, english, &say, (proto, host), &db).await?;
                    Reply { origin, content_type: "text/html; charset=utf-8", cache: private, csp: Some(csp), ..Reply::json(html.into()) }
                }
            })
        };
        let Some(reply) = work.await else {
            if let Some(t) = tally {
                t.undo(&db).await;
            }
            return None;
        };
        if let Some((action, details)) = noted {
            crate::panel::log(&db, Some(user.id), user.raw["username"].as_str().unwrap_or(""), action, &details, Some(&ip.to_string()), false).await;
        }
        self.sessions.remember_admin_and(&admin, say_next.as_deref().map(|m| ("error", m)), &mark, &db).await;
        db.execute("UPDATE device_sessions SET last_activity = NOW() WHERE sid = $1 AND revoked_at IS NULL AND last_activity < NOW() - INTERVAL '5 minutes'", &[&admin.session.sid()]).await.noted();
        self.reply(h, Reply { conditional: true, ..reply }, encoding, Some(&admin.session), quota).map(|r| (r, told))
    }

    /// লগইন করা অ্যাডমিনের পাতা ও তার CSP
    #[allow(clippy::too_many_arguments)]
    pub async fn admin_html(&self, view: &'static str, own: &Value, a: &crate::session::Admin, who: &Viewer, path: &str, asked: &Query, english: bool, say: &crate::texts::Texts, (proto, host): (&str, &str), db: &Client) -> Option<(String, [String; 2])> {
        let mut raw = [0u8; 16];
        getrandom::fill(&mut raw).ok()?;
        let nonce = BASE64_STANDARD.encode(raw);
        let current = path.split('/').find(|p| !p.is_empty())?;
        let mut data = json!({
            "assetVersion": self.asset_version, "cspNonce": nonce, "baseUrl": format!("{proto}://{host}"), "user": a.session.user.as_ref()?.raw, "success": a.flash["success"], "error": a.flash["error"], "siteName": "Bet420", "inApp": false, "communityLinks": self.community,
            "currentPath": path, "canonicalPath": path, "currentPage": current, "activeAnnouncements": [], "csrfToken": a.session.csrf(),
            "$admin": { "boss": who.boss, "permissions": who.permissions, "path": path, "query": asked }
        });
        data.as_object_mut()?.extend(own.as_object()?.clone());
        let html = self.renderer.page(view, data, english, say.stamp()).await?;
        Some((html, policies(&nonce, &self.images.get(db).await?, host, self.production)))
    }

    /// এই অ্যাডমিনের এখনকার অনুমতি (services/rbac.js getUserPermissions ও middleware/auth.js isAdmin)
    pub async fn viewer(&self, id: i32, db: &Client) -> Option<Viewer> {
        let r = db
            .query_opt(
                "SELECT r.key = 'super_admin', COALESCE(r.permissions::jsonb, '{}'::jsonb), EXISTS (SELECT 1 FROM owner_account o WHERE o.user_id = u.id) FROM users u JOIN roles r ON r.key = u.role_key
                  WHERE u.id = $1 AND u.role = 'admin' AND NOT COALESCE(u.is_banned, false) AND u.deleted_at IS NULL AND NOT COALESCE(u.must_reset_password, false)",
                &[&id],
            )
            .await
            .noted()??;
        crate::db::of_staff(db).await?;
        Some(Viewer { boss: r.try_get(0).noted()?, top: r.try_get(2).noted()?, permissions: r.try_get(1).noted()? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(find("/admin/users/12"), Some(Spot { name: "user", permission: "users_view", id: 12, side: false }));
        assert_eq!(find("/admin/roles/3/edit").map(|s| s.name), Some("role"));
        for p in ["/admin/users/012", "/admin/users/x", "/adminx/users", "/admin/users/1/ban", "/admin/roles/export"] {
            assert_eq!(find(p), None, "{p}");
        }
        assert_eq!(["/admin/users/012", "/admin/users/x", "/admin/audit-logs/7x.json", "/admin/users/1/ban"].map(|p| seek(p).map(|s| (s.name, s.id))), [Some(("user", 12)), Some(("user", 0)), Some(("audit-log", 0)), None]);
    }
    #[test]
    fn dates() {
        assert_eq!(js_date(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(js_date(1_798_243_199_987), "2026-12-25T23:59:59.987Z");
        assert_eq!(js_date(951_827_696_000), "2000-02-29T12:34:56.000Z");
        assert_eq!(js_date(-1), "1969-12-31T23:59:59.999Z");
    }
    #[test]
    fn queries() {
        let q = query(Some("search=%E0%A6%95+x&page=2"));
        assert_eq!((q["search"].as_str(), page_of(&q)), ("ক x", 2));
        let q = query(Some("a=1&a=2&b[]=3&q=%3Cx%27%zz&%20=1"));
        assert_eq!((q["a"].as_str(), q["b"].as_str(), q["q"].as_str(), q.len()), ("1", "3", "%3Cx%27%zz", 3));
        assert_eq!([normal_day("2026/3/5"), normal_day("২০২৬-০৩-০৫"), normal_day("2026-02-29"), normal_day("x"), normal_day("2024.2.29 ")], [Some("2026-03-05".into()), Some("2026-03-05".into()), None, None, Some("2024-02-29".into())]);
    }
}
