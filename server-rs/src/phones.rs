//! পেমেন্ট ফোনের SMS দিয়ে ডিপোজিট মেলানোর পুরো নিয়ম ও মালিককে জানানো (services/smsDeposit/{match,alerts,jobs}.js, ledger.js-এর hold,
//! services/pendingDepositReminder.js)। SMS নেওয়ার পথ sms.rs-এ।
//!
//! ডিপোজিট নিজে জমা হয় শুধু সব শর্ত মিললে আর নাম্বারটা "চালু" থাকলে, SMS ও অনুরোধ দুটোই লক করে, এক ট্রানজ্যাকশনে।
use livo_core::{js, sms as parser};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tokio_postgres::{GenericClient, Transaction};

use crate::approve::Desk;
use crate::db::{Db, Noted};
use crate::pg::{first, rows};
use crate::session::now_ms;
use crate::sms::{number, paisa, paisa_signed, taka, template_hash};
use crate::wire::{self, clip, html, in_words, Event, Letter};

const COMPANIES: [&str; 4] = ["bkash", "nagad", "rocket", "upay"];
const HOUR: f64 = 3_600_000.0;
const FIVE: f64 = 300_000.0;

fn n(v: &Value) -> i32 {
    v.as_i64().unwrap_or(0) as i32
}
fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn when(v: &Value) -> Option<f64> {
    v["$d"].as_f64()
}

// ---------- জানানো: আগে ডাটাবেসে, পরে পাঠানো; না গেলে প্রতি মিনিটে আবার ----------
async fn transmit(pool: &Arc<Db>, p: &Value) -> Result<(), &'static str> {
    if let Some(id) = p["requestId"].as_i64() {
        return wire::ask(pool, id as i32, text(p, "note")).await;
    }
    if p["security"].is_object() {
        let s = &p["security"];
        let fields = s["fields"].as_array().into_iter().flatten().map(|f| (js::string(&f[0]), if f[1].is_null() { String::new() } else { js::string(&f[1]) })).collect();
        return Event { icon: text(s, "icon"), title: text(s, "title"), fields, ip: text(s, "ip"), ..Event::default() }.send(pool).await;
    }
    wire::send(pool, Letter { text: text(p, "text").into(), kind: "deposit", ..Letter::default() }).await
}
/// false = যায়নি, পরে আবার
async fn deliver(pool: &Arc<Db>, key: &str) -> bool {
    let take = async { first(&**pool.get().await?, "UPDATE sms_alerts SET next_try_at = NOW() + INTERVAL '1 minute' WHERE key = $1 AND payload IS NOT NULL AND next_try_at <= NOW() RETURNING payload", &[&key]).await };
    let Some(row) = take.await else { return false };
    if !row.is_object() {
        return true;
    }
    if let Err("network_error" | "api_error" | "config_error" | "error") = transmit(pool, &row["payload"]).await {
        return false;
    }
    let done = async { pool.get().await?.execute("UPDATE sms_alerts SET payload = NULL WHERE key = $1 AND payload = $2", &[&key, &row["payload"]]).await.noted() };
    done.await.is_some()
}
fn later(pool: &Arc<Db>, key: &str) {
    let (pool, key) = (pool.clone(), key.to_string());
    tokio::spawn(async move { deliver(&pool, &key).await });
}
/// নতুন হলে তবেই পাঠায়
pub async fn post(pool: &Arc<Db>, key: &str, payload: Value) -> bool {
    let sql = "INSERT INTO sms_alerts (key, payload) VALUES ($1, $2) ON CONFLICT (key) DO UPDATE SET active = true, at = NOW(), payload = EXCLUDED.payload, next_try_at = NOW() WHERE NOT sms_alerts.active RETURNING key";
    let work = async { first(&**pool.get().await?, sql, &[&key, &payload]).await };
    let fresh = work.await.is_some_and(|r| r.is_object());
    if fresh {
        later(pool, key);
    }
    fresh
}
fn letter(icon: &str, title: &str, lines: &[String]) -> Value {
    json!({ "text": std::iter::once(format!("{icon} <b>{}</b>", html(title))).chain(lines.iter().map(|l| html(l))).collect::<Vec<_>>().join("\n") })
}
pub async fn raise(pool: &Arc<Db>, key: &str, title: &str, lines: &[String]) -> bool {
    post(pool, key, letter("⚠️", title, lines)).await
}
/// আগে জানানো হয়ে থাকলে মিটেছে বলে একবার; title খালি হলে চুপচাপ
pub async fn clear(pool: &Arc<Db>, key: &str, title: &str, lines: &[String]) {
    let says = (!title.is_empty()).then(|| letter("✅", title, lines));
    let work = async { first(&**pool.get().await?, "UPDATE sms_alerts SET active = false, at = NOW(), payload = $2, next_try_at = NOW() WHERE key = $1 AND active RETURNING key", &[&key, &says]).await };
    if work.await.is_some_and(|r| r.is_object()) && says.is_some() {
        later(pool, key);
    }
}
async fn flush(pool: &Arc<Db>) -> Option<()> {
    let due = {
        let db = pool.get().await?;
        db.execute("UPDATE sms_alerts SET payload = NULL, active = false WHERE payload IS NOT NULL AND at < NOW() - INTERVAL '1 day'", &[]).await.noted()?;
        rows(&**db, "SELECT key FROM sms_alerts WHERE payload IS NOT NULL AND next_try_at <= NOW() ORDER BY at LIMIT 20", &[]).await?
    };
    for r in &due {
        // Telegram বন্ধ থাকলে প্রথমটাতেই থামে
        if !deliver(pool, text(r, "key")).await {
            break;
        }
    }
    pool.get().await?.execute("DELETE FROM sms_alerts WHERE payload IS NULL AND at < NOW() - INTERVAL '7 days' AND key ~ '^(approved|pending|paired|app|updated|fake|phone):'", &[]).await.noted()?;
    Some(())
}

// ---------- একটা ডিপোজিটের সব শর্ত ----------
const WHY: [(&str, &str); 23] = [
    ("busy", "একই সময়ে SMS এসেছে, আবার চেষ্টা হবে"),
    ("sms", "SMS এখনো আসেনি"),
    ("provider", "অন্য কোম্পানির SMS"),
    ("number", "গ্রাহকের নাম্বার মেলেনি"),
    ("amount", "টাকার পরিমাণ মেলেনি"),
    ("incoming", "টাকা আসার SMS নয়"),
    ("unused", "SMS আগেই ব্যবহার হয়েছে, মেয়াদ শেষ বা দ্বন্দ্বে আছে"),
    ("live", "SMS পরে তোলা (সরাসরি আসেনি)"),
    ("fresh", "SMS ৬০ মিনিটের বেশি পুরনো"),
    ("clock", "SMS-এ লেখা সময় ফোনে আসার সময়ের পরের"),
    ("submitted", "জমা দেওয়ার পরে লেনদেন হয়েছে"),
    ("returned", "ইউজারের আগের একটা ডিপোজিটের টাকা ফেরত যাওয়ার SMS এসেছে"),
    ("balance", "ব্যালেন্সের শিকল মেলেনি"),
    ("format", "SMS-এর ফরম্যাট এখনো নিশ্চিত করা হয়নি"),
    ("hold", "নাম্বারটা hold-এ"),
    ("device", "ফোন, SIM বা নাম্বার চেনা নয় বা বন্ধ"),
    ("user", "ইউজার ব্যান বা মুছে ফেলা"),
    ("gateway", "গেটওয়ের ডিপোজিট"),
    ("rejected", "এই TrxID আগে রিজেক্ট করা হয়েছে"),
    ("reuse", "এই নাম্বার আগে অন্য ইউজারের ডিপোজিটে আছে"),
    ("limit_deposit", "এক ডিপোজিটের সীমার বেশি"),
    ("limit_user", "ইউজারের দৈনিক অটো-সীমা শেষ"),
    ("limit_day", "সব মিলিয়ে দৈনিক অটো-সীমা শেষ"),
];
pub fn known(key: &str) -> bool {
    WHY.iter().any(|w| w.0 == key)
}
pub fn why(failed: &[&str]) -> String {
    failed.iter().filter_map(|k| WHY.iter().find(|w| w.0 == *k)).map(|w| w.1).collect::<Vec<_>>().join("; ")
}
pub struct Checked {
    pub failed: Vec<&'static str>,
    /// সব শর্ত, দেখার ক্রমে
    pub all: Vec<(&'static str, bool)>,
    /// on, watch, off, none
    pub mode: String,
    record: Value,
}
impl Checked {
    pub fn ok(&self) -> bool {
        self.failed.is_empty()
    }
}
/// নাম্বারটা যত রূপে জমা থাকতে পারে
fn forms(given: &str) -> Vec<String> {
    let d: String = number(given).chars().take(11).collect();
    if d.len() != 11 || !d.starts_with("01") || !d.bytes().all(|b| b.is_ascii_digit()) {
        return Vec::new();
    }
    std::iter::once(d.clone()).chain((0..10).map(|x| format!("{d}{x}"))).flat_map(|x| [format!("88{x}"), format!("+88{x}"), x]).collect()
}
/// p: payment_requests-এর সারি
pub async fn check(db: &impl GenericClient, tz: &str, p: &Value) -> Option<Checked> {
    let (key, method, user, request) = (js::trim(text(p, "transaction_id")).to_uppercase(), text(p, "method"), n(&p["user_id"]), n(&p["id"]));
    let r = first(
        db,
        "SELECT r.*, a.mode, a.hold, a.hold_reason, a.sim_ok, a.removed_at, d.status AS device_status,
                (pm.id IS NOT NULL AND pm.deleted_at IS NULL AND pm.method = a.provider AND pm.account_number = a.account_number AND pm.account_type = a.account_type) AS method_ok
           FROM sms_records r JOIN sms_devices d ON d.id = r.device_id LEFT JOIN sms_accounts a ON a.id = r.account_id LEFT JOIN payment_methods pm ON pm.id = a.payment_method_id
          WHERE r.trx_key = $1 AND $1 <> '' ORDER BY r.provider = $2 DESC, r.id LIMIT 1",
        &[&key, &method],
    )
    .await?;
    if !r.is_object() {
        return Some(Checked { failed: vec!["sms"], all: vec![("sms", false)], mode: "none".into(), record: Value::Null });
    }
    let f = first(
        db,
        "SELECT s.max_per_deposit::float8 AS one, s.max_user_day::float8 AS mine, s.max_total_day::float8 AS everyone,
                COALESCE((SELECT SUM(amount) FROM sms_records WHERE auto_approved_at >= date_trunc('day', NOW() AT TIME ZONE $1::text) AT TIME ZONE $1::text AND matched_user_id = $2), 0) AS spent,
                COALESCE((SELECT SUM(amount) FROM sms_records WHERE auto_approved_at >= date_trunc('day', NOW() AT TIME ZONE $1::text) AT TIME ZONE $1::text), 0) AS total,
                EXISTS (SELECT 1 FROM users WHERE id = $2 AND NOT COALESCE(is_banned, false) AND deleted_at IS NULL) AS good,
                (SELECT created_at::timestamptz FROM payment_requests WHERE id = $3) AS asked,
                EXISTS (SELECT 1 FROM payment_requests WHERE type = 'deposit' AND status = 'rejected' AND gateway IS NULL AND trx_key = $4) AS rejected,
                EXISTS (SELECT 1 FROM sms_records v JOIN sms_records m ON m.provider = v.provider AND m.trx_key = ANY(v.void_trx) WHERE v.void_trx IS NOT NULL AND v.received_at > NOW() - INTERVAL '1 day' AND m.matched_user_id = $2) AS returned,
                EXISTS (SELECT 1 FROM payment_requests WHERE type = 'deposit' AND status IN ('approved','reversed') AND account_number = ANY($5::text[]) AND user_id <> $2) AS reused,
                (SELECT template_hash FROM sms_formats WHERE format_key = $6) AS format
           FROM sms_settings s WHERE s.id = 1",
        &[&tz, &user, &request, &key, &forms(text(p, "account_number")), &text(&r, "format_key")],
    )
    .await
    .filter(Value::is_object)?;
    let amount = paisa(text(p, "amount")).unwrap_or(f64::NAN);
    let phone = when(&r["phone_time"]).unwrap_or(f64::NAN);
    let sent = when(&r["sms_time"]);
    let (now, said) = (now_ms(), sent.unwrap_or(phone));
    let limit = |k: &str| f[k].as_f64().unwrap_or(0.0) * 100.0;
    let format = text(&r, "format_key");
    let here = !r["account_id"].is_null();
    let checks = [
        ("provider", r["provider"] == p["method"]),
        ("number", parser::same_number(&json!({ "provider": r["provider"], "a": r["customer_number"], "b": number(text(p, "account_number")) })) == true),
        ("amount", paisa(text(&r, "amount")) == Some(amount)),
        ("incoming", r["kind"] == "in"),
        ("unused", r["status"] == "unused" && r["matched_request_id"].is_null()),
        ("live", r["source"] == "live"),
        ("fresh", now - phone.min(said) <= HOUR && phone.max(said) - now <= FIVE),
        ("clock", said <= phone + FIVE),
        ("submitted", sent.is_some_and(|s| when(&f["asked"]).is_some_and(|a| s <= a + FIVE))),
        ("balance", r["balance_ok"] == true && r["chain_state"] == "linked"),
        ("format", !format.is_empty() && template_hash(format).is_some_and(|h| f["format"] == h.as_str())),
        ("hold", here && (r["hold"] == false || r["hold_reason"] == "gap")),
        ("device", here && r["removed_at"].is_null() && r["device_status"] == "active" && r["sim_ok"] == true && r["method_ok"] == true),
        ("user", f["good"] == true),
        ("gateway", text(p, "gateway").is_empty() && text(p, "gateway_tran_id").is_empty()),
        ("rejected", f["rejected"] == false),
        ("returned", f["returned"] == false),
        ("reuse", format.ends_with(".cash_in") || f["reused"] == false),
        ("limit_deposit", amount <= limit("one")),
        ("limit_user", paisa_signed(text(&f, "spent")) + amount <= limit("mine")),
        ("limit_day", paisa_signed(text(&f, "total")) + amount <= limit("everyone")),
    ];
    let mode = Some(text(&r, "mode")).filter(|m| !m.is_empty()).unwrap_or("none").into();
    Some(Checked { failed: checks.iter().filter(|c| !c.1).map(|c| c.0).collect(), all: [("sms", true)].into_iter().chain(checks).collect(), mode, record: r })
}

// ---------- মেলানো ও জমা ----------
#[derive(Default)]
pub struct Matched {
    /// approved, would, pending, skip
    pub outcome: &'static str,
    failed: Vec<&'static str>,
    mode: String,
    record: Option<i32>,
}
pub async fn matched(pool: &Arc<Db>, tz: &str, request: i32) -> Option<Matched> {
    for _ in 0..3 {
        if let Some(m) = attempt(pool, tz, request).await? {
            return Some(m);
        }
    }
    Some(Matched { outcome: "pending", failed: vec!["busy"], mode: "none".into(), record: None })
}
/// Some(None) = লক করা আর যাচাই করা SMS এক নয়, আবার
async fn attempt(pool: &Arc<Db>, tz: &str, request: i32) -> Option<Option<Matched>> {
    let mut db = pool.get().await?;
    let tx = db.transaction().await.noted()?;
    let p = first(&*tx, "SELECT * FROM payment_requests WHERE id = $1 AND type = 'deposit' FOR UPDATE", &[&request]).await?;
    if p["status"] != "pending" || !COMPANIES.contains(&text(&p, "method")) {
        return Some(Some(Matched { outcome: "skip", ..Matched::default() }));
    }
    let key = js::trim(text(&p, "transaction_id")).to_uppercase();
    let known = first(&*tx, "SELECT id, account_id FROM sms_records WHERE provider = $1 AND trx_key = $2", &[&text(&p, "method"), &key]).await?;
    if known.is_object() {
        // লকের ক্রম সবখানে এক: ইউজার, সীমা, নাম্বার, SMS
        let lock = async |sql: &str, id: i32| tx.execute(sql, &[&id]).await.noted();
        lock("SELECT id FROM users WHERE id = $1 FOR UPDATE", n(&p["user_id"])).await?;
        tx.execute("SELECT pg_advisory_xact_lock(hashtext('sms_auto_limits'))", &[]).await.noted()?;
        if !known["account_id"].is_null() {
            lock("SELECT id FROM sms_accounts WHERE id = $1 FOR UPDATE", n(&known["account_id"])).await?;
        }
        lock("SELECT id FROM sms_records WHERE id = $1 FOR UPDATE", n(&known["id"])).await?;
    }
    let c = check(&*tx, tz, &p).await?;
    if c.record["provider"] == p["method"] && (c.record["id"] != known["id"] || c.record["account_id"] != known["account_id"]) {
        return Some(None);
    }
    let record = c.record["id"].as_i64().map(|n| n as i32);
    if c.ok() && c.mode == "on" {
        let used = tx
            .execute("UPDATE sms_records SET status = 'used', matched_request_id = $2, matched_user_id = $3, auto_approved_at = NOW() WHERE id = $1 AND status = 'unused' AND matched_request_id IS NULL", &[&record, &request, &n(&p["user_id"])])
            .await
            .noted()?;
        (used == 1).then_some(())?;
        let desk = Desk { tx: &tx, tz };
        let a = desk.locked(request).await??;
        let notice = desk.credit(&a).await?;
        tx.commit().await.noted()?;
        drop(db);
        paid(pool, request, record?, notice).await;
        return Some(Some(Matched { outcome: "approved", mode: "on".into(), ..Matched::default() }));
    }
    let would = c.ok() && c.mode == "watch";
    if would {
        tx.execute("UPDATE sms_records SET would_request_id = $2, would_approve_at = COALESCE(would_approve_at, NOW()) WHERE id = $1", &[&record, &request]).await.noted()?;
    }
    tx.commit().await.noted()?;
    Some(Some(Matched { outcome: if would { "would" } else { "pending" }, failed: c.failed, mode: c.mode, record: if would { None } else { record } }))
}
/// জমা হওয়ার পরে: রেফারেল, ইউজারকে জানানো, খাতা, Telegram। কোনোটার ভুলে টাকা বদলায় না।
pub async fn paid(pool: &Arc<Db>, request: i32, record: i32, notice: i32) {
    let read = async { first(&**pool.get().await?, &format!("{} WHERE pr.id = $1 AND pr.status = 'approved'", wire::REQUESTS), &[&request]).await };
    let Some(p) = read.await.filter(Value::is_object) else { return };
    crate::referral::after_deposit(pool, n(&p["user_id"]), request).await;
    crate::news::notice(notice);
    let details = json!({ "requestId": request, "userId": p["user_id"], "amount": p["amount"], "method": p["method"], "smsRecordId": record });
    wire::audit(pool, "sms-deposit", "PAYMENT_AUTO_APPROVED", "financial", false, "high", &details).await;
    let says = [
        "🤖✅ <b>অটো অ্যাপ্রুভ হয়েছে (SMS মিলেছে)</b>".to_string(),
        format!("রেফারেন্স: <code>#{request}</code>"),
        format!("ইউজার: {} (user_id: {})", html(text(&p, "username")), p["user_id"]),
        format!("পরিমাণ: {} টাকা{}", html(text(&p, "amount")), in_words(text(&p, "amount"))),
        format!("মেথড: {}", html(text(&p, "method"))),
        format!("ট্রানজ্যাকশন আইডি: <code>{}</code>", html(text(&p, "transaction_id"))),
    ];
    post(pool, &format!("approved:{request}"), json!({ "text": says.join("\n") })).await;
}
/// হাতে আগেই অনুমোদিত, SMS পরে এসেছে: SMS আর কোথাও লাগে না
async fn used(pool: &Arc<Db>, request: i32) -> Option<()> {
    let mut db = pool.get().await?;
    let tx = db.transaction().await.noted()?;
    let p = first(&*tx, "SELECT user_id, method, UPPER(TRIM(COALESCE(transaction_id, ''))) AS key FROM payment_requests WHERE id = $1 AND type = 'deposit' AND status IN ('approved','reversed') FOR UPDATE", &[&request]).await?;
    if COMPANIES.contains(&text(&p, "method")) && !text(&p, "key").is_empty() {
        tx.execute("UPDATE sms_records SET status = 'used', matched_request_id = $1, matched_user_id = $2 WHERE provider = $3 AND trx_key = $4 AND kind = 'in' AND matched_request_id IS NULL", &[&request, &n(&p["user_id"]), &text(&p, "method"), &text(&p, "key")]).await.noted()?;
    }
    tx.commit().await.noted()
}
/// অটো না হলে কোন শর্ত মেলেনি
async fn noted(pool: &Arc<Db>, request: i32, m: &Matched) {
    if ["pending", "would"].contains(&m.outcome) {
        wire::audit(pool, "sms-deposit", "PAYMENT_AUTO_CHECKED", "financial", false, "low", &json!({ "requestId": request, "outcome": m.outcome, "mode": m.mode, "failed": m.failed })).await;
    }
}
async fn reason(pool: &Arc<Db>, m: &Matched, record: Option<i32>) -> String {
    if m.outcome == "would" {
        return "সব মিলেছে: \"চালু\" থাকলে অ্যাপ্রুভ হতো".into();
    }
    format!("অটো হয়নি: {}{}{}", why(&m.failed), gap_note(pool, record).await, received(pool, record).await)
}
/// SMS জমা হওয়ার পরে; মেলেনি বলে জানানো হয় শুধু এইমাত্র আসাটার জন্য
pub async fn after_sms(pool: &Arc<Db>, tz: &str, linked: &[i32], fresh: i32) {
    let mut ids = linked.to_vec();
    if !ids.contains(&fresh) {
        ids.push(fresh);
    }
    for id in ids {
        let find = async {
            first(
                &**pool.get().await?,
                "SELECT p.id, p.status FROM sms_records r JOIN payment_requests p ON p.type = 'deposit' AND p.method = r.provider AND p.trx_key = r.trx_key
                  WHERE r.id = $1 AND r.kind = 'in' AND r.status IN ('unused','expired') AND p.status IN ('pending','approved','reversed') LIMIT 1",
                &[&id],
            )
            .await
        };
        let Some(d) = find.await.filter(Value::is_object) else { continue };
        let request = n(&d["id"]);
        if d["status"] != "pending" {
            used(pool, request).await;
            continue;
        }
        let Some(m) = matched(pool, tz, request).await.filter(|_| id == fresh) else { continue };
        noted(pool, request, &m).await;
        if ["pending", "would"].contains(&m.outcome) && ["on", "watch"].contains(&m.mode.as_str()) {
            let note = reason(pool, &m, Some(fresh)).await;
            post(pool, &format!("pending:{request}:{fresh}"), json!({ "requestId": request, "note": note })).await;
        }
    }
}
/// ইউজার ডিপোজিট জমা দেওয়ার পরে: (জমা হয়ে গেছে কি না, অ্যাডমিনের জন্য লেখা)
pub async fn asked(pool: &Arc<Db>, tz: &str, request: i32, method: &str) -> (bool, String) {
    let no = (false, String::new());
    if !COMPANIES.contains(&method) {
        return no;
    }
    let watched = async { first(&**pool.get().await?, "SELECT 1 AS x FROM sms_accounts WHERE provider = $1 AND mode <> 'off' AND removed_at IS NULL LIMIT 1", &[&method]).await };
    if !watched.await.is_some_and(|r| r.is_object()) {
        return no;
    }
    let Some(m) = matched(pool, tz, request).await else { return no };
    noted(pool, request, &m).await;
    match m.outcome {
        "approved" => (true, String::new()),
        "skip" => no,
        _ => (false, reason(pool, &m, m.record).await),
    }
}

// ---------- ব্যালেন্সের হিসাব না মেলা ----------
pub fn label(a: &Value) -> String {
    let num: Vec<char> = text(a, "account_number").chars().collect();
    format!("{} …{} ({})", text(a, "provider").to_uppercase(), num[num.len().saturating_sub(3)..].iter().collect::<String>(), text(a, "account_type"))
}
/// প্রথম (বা record-এর) না-মেলা SMS: (TrxID, থাকার কথা, SMS-এ, ফারাক)
pub async fn gap(pool: &Arc<Db>, a: &Value, record: Option<i32>) -> Option<(String, String, String, String)> {
    let balance = paisa_signed(a["balance"].as_str()?);
    let id = n(&a["id"]);
    let db = pool.get().await?;
    let w = first(&**db, "SELECT trx_key, balance, delta FROM sms_records WHERE account_id = $1 AND chain_state = 'waiting' AND balance IS NOT NULL AND ($2::int IS NULL OR id = $2) ORDER BY phone_time, id LIMIT 1", &[&id, &record]).await.filter(Value::is_object)?;
    let bills = first(&**db, "SELECT COALESCE(SUM(delta), 0)::numeric(14,2) AS s FROM sms_records WHERE account_id = $1 AND chain_state = 'waiting' AND balance IS NULL", &[&id]).await?;
    let expected = balance + paisa_signed(text(&w, "delta")) + paisa_signed(text(&bills, "s"));
    Some((text(&w, "trx_key").into(), taka(expected), text(&w, "balance").into(), taka(paisa_signed(text(&w, "balance")) - expected)))
}
async fn gap_note(pool: &Arc<Db>, record: Option<i32>) -> String {
    let find = async { first(&**pool.get().await?, "SELECT a.* FROM sms_accounts a JOIN sms_records r ON r.account_id = a.id WHERE r.id = $1", &[&record?]).await.filter(Value::is_object) };
    let Some(a) = find.await else { return String::new() };
    gap(pool, &a, record).await.map_or_else(String::new, |(_, want, got, _)| format!("; ব্যালেন্স থাকার কথা {want}, SMS-এ {got}। আসল ব্যালেন্স ফোনের SMS Bridge অ্যাপে (Numbers) বা অ্যাডমিন পাতায় বসান"))
}
/// SMS কোন নাম্বারে এসেছে
async fn received(pool: &Arc<Db>, record: Option<i32>) -> String {
    let find = async { first(&**pool.get().await?, "SELECT a.provider, a.account_number, a.account_type FROM sms_records r JOIN sms_accounts a ON a.id = r.account_id WHERE r.id = $1", &[&record?]).await.filter(Value::is_object) };
    let Some(a) = find.await else { return String::new() };
    let kind = match text(&a, "account_type") {
        "agent" => "এজেন্ট",
        "personal" => "পার্সোনাল",
        _ => "মার্চেন্ট",
    };
    format!("; যে নাম্বারে এসেছে: {} ({} {kind})", text(&a, "account_number"), text(&a, "provider"))
}
/// account: সারি বদলানোর পরের অবস্থা
pub async fn announce(pool: &Arc<Db>, a: &Value, held: bool) {
    let key = format!("hold:{}", a["id"]);
    if !held {
        return clear(pool, &key, &format!("{}: ব্যালেন্স আবার মিলছে", label(a)), &[]).await;
    }
    let mut lines = vec![if a["hold_reason"] == "conflict" { "একই TrxID-তে আলাদা তথ্যের SMS এসেছে।".to_string() } else { "ব্যালেন্স মিলছে না: মাঝের কোনো SMS আসেনি, বা কোনো SMS জাল।".into() }];
    if a["hold_reason"] == "gap" {
        if let Some((trx, _, _, diff)) = gap(pool, a, None).await {
            let trx = if trx.is_empty() { trx } else { format!("TrxID {trx}: ") };
            let side = if diff.starts_with('-') { "কম। মাঝে টাকা বেরিয়েছে কি না দেখুন।" } else { "বেশি। মাঝে টাকা ঢুকেছে কি না দেখুন।" };
            lines.push(format!("{trx}হিসাবের চেয়ে {} টাকা {side}", diff.trim_start_matches('-')));
        }
    }
    lines.push("শুধু না-মেলা লেনদেন আটকে আছে। পরেরগুলোও না মিললে আসল ব্যালেন্স বসান: ফোনের SMS Bridge অ্যাপে (Numbers), বা অ্যাডমিন → SMS ডিপোজিট পাতায়।".into());
    raise(pool, &key, &format!("{}: ব্যালেন্স মিলছে না", label(a)), &lines).await;
}
/// ফাঁক ১ মিনিটের বেশি থাকলে hold; ফাঁকের hold ফাঁক ভরলে নিজে ওঠে। Some(true) = বসল, Some(false) = উঠল
pub async fn refresh(tx: &Transaction<'_>, a: &mut Value) -> Option<Option<bool>> {
    let id = n(&a["id"]);
    let w = first(tx, "SELECT COUNT(*)::int AS n, COALESCE(MIN(received_at) < NOW() - INTERVAL '60 seconds', false) AS late FROM sms_records WHERE account_id = $1 AND chain_state = 'waiting' AND balance IS NOT NULL", &[&id]).await?;
    if a["hold"] == false && w["late"] == true {
        tx.execute("UPDATE sms_accounts SET hold = true, hold_at = COALESCE(hold_at, NOW()), hold_reason = 'gap', updated_at = NOW() WHERE id = $1", &[&id]).await.noted()?;
        (a["hold"], a["hold_reason"]) = (true.into(), "gap".into());
        return Some(Some(true));
    }
    if a["hold"] == true && a["hold_reason"] == "gap" && w["n"] == 0 {
        tx.execute("UPDATE sms_accounts SET hold = false, hold_reason = NULL, hold_at = NULL, updated_at = NOW() WHERE id = $1", &[&id]).await.noted()?;
        a["hold"] = false.into();
        return Some(Some(false));
    }
    Some(None)
}
async fn holds(pool: &Arc<Db>) -> Option<usize> {
    let due = rows(&**pool.get().await?, "SELECT DISTINCT a.id FROM sms_accounts a JOIN sms_records r ON r.account_id = a.id AND r.chain_state = 'waiting' AND r.balance IS NOT NULL WHERE NOT a.hold AND r.received_at < NOW() - INTERVAL '60 seconds'", &[]).await?;
    for d in &due {
        let (a, change) = {
            let mut db = pool.get().await?;
            let tx = db.transaction().await.noted()?;
            let mut a = first(&*tx, "SELECT * FROM sms_accounts WHERE id = $1 FOR UPDATE", &[&n(&d["id"])]).await?;
            let change = refresh(&tx, &mut a).await?;
            tx.commit().await.noted()?;
            (a, change)
        };
        if let Some(held) = change {
            announce(pool, &a, held).await;
        }
    }
    // আগের বার না গিয়ে থাকলে আবার
    let held = rows(&**pool.get().await?, "SELECT * FROM sms_accounts WHERE hold AND removed_at IS NULL", &[]).await?;
    for a in &held {
        announce(pool, a, true).await;
    }
    Some(due.len())
}

// ---------- প্রতি মিনিটে ----------
async fn retry(pool: &Arc<Db>, tz: &str) -> Option<usize> {
    let list = rows(
        &**pool.get().await?,
        "SELECT DISTINCT p.id, p.status FROM sms_records r
           JOIN payment_requests p ON p.type = 'deposit' AND p.method = r.provider AND p.trx_key = r.trx_key LEFT JOIN sms_accounts a ON a.id = r.account_id
          WHERE r.kind = 'in' AND r.matched_request_id IS NULL AND r.received_at > NOW() - INTERVAL '1 day'
            AND ((p.status IN ('approved','reversed') AND r.status IN ('unused','expired'))
              OR (p.status = 'pending' AND r.status = 'unused' AND r.balance_ok AND r.source = 'live'
                  AND (a.mode = 'on' OR (a.mode = 'watch' AND r.would_approve_at IS NULL)) AND r.phone_time > NOW() - INTERVAL '1 hour'))
          ORDER BY p.id LIMIT 50",
        &[],
    )
    .await?;
    for r in &list {
        if r["status"] == "pending" {
            matched(pool, tz, n(&r["id"])).await;
        } else {
            used(pool, n(&r["id"])).await;
        }
    }
    Some(list.len())
}
/// সম্ভবত ফেক ডিপোজিট একবার জানানো; ডিপোজিট pending-ই থাকে
async fn fakes(pool: &Arc<Db>) -> Option<usize> {
    let list = rows(
        &**pool.get().await?,
        "SELECT p.id, r.id AS sms FROM payment_requests p LEFT JOIN sms_records r ON r.provider = p.method AND r.trx_key = p.trx_key LEFT JOIN sms_accounts a ON a.id = r.account_id
          WHERE p.type = 'deposit' AND p.status = 'pending' AND p.gateway IS NULL AND p.created_at > NOW() - INTERVAL '1 day'
            AND NOT EXISTS (SELECT 1 FROM sms_alerts x WHERE x.key = 'fake:' || p.id)
            AND EXISTS (SELECT 1 FROM sms_accounts w WHERE w.provider = p.method AND w.mode <> 'off' AND w.removed_at IS NULL AND w.baseline_at < p.created_at)
            AND ((r.kind = 'in' AND NOT r.balance_ok AND r.chain_state IN ('waiting','orphan') AND a.balance IS NOT NULL AND r.phone_time > a.baseline_at AND r.received_at < NOW() - INTERVAL '2 minutes')
              OR (r.id IS NULL AND p.created_at < NOW() - INTERVAL '10 minutes'
                  AND NOT EXISTS (SELECT 1 FROM sms_accounts w JOIN sms_devices d ON d.id = w.device_id WHERE w.provider = p.method AND w.mode <> 'off' AND w.removed_at IS NULL
                      AND (d.status <> 'active' OR d.last_seen_at IS NULL OR d.last_seen_at < NOW() - INTERVAL '10 minutes' OR d.permissions_ok IS FALSE OR NOT w.sim_ok))))
          ORDER BY p.id LIMIT 20",
        &[],
    )
    .await?;
    for x in &list {
        let sms = x["sms"].as_i64().map(|n| n as i32);
        let says = if sms.is_some() { "🚨 ফেক হতে পারে: SMS এসেছে, কিন্তু টাকাটা ব্যালেন্সে যোগ হয়নি (বা মাঝের কোনো SMS আসেনি)। অ্যাপে মিলিয়ে দেখুন।" } else { "🚨 ফেক হতে পারে: ১০ মিনিটেও এই TrxID-র কোনো SMS আপনার কোনো জোড়া নাম্বারে আসেনি। অ্যাপে মিলিয়ে দেখুন।" };
        let note = format!("{says}{}", received(pool, sms).await);
        post(pool, &format!("fake:{}", x["id"]), json!({ "requestId": x["id"], "note": note })).await;
    }
    Some(list.len())
}
async fn silent(pool: &Arc<Db>) -> Option<usize> {
    let list = rows(
        &**pool.get().await?,
        "SELECT id, name, battery, to_char(COALESCE(last_seen_at, created_at)::timestamptz AT TIME ZONE 'Asia/Dhaka', 'DD/MM/YYYY, HH24:MI:SS') AS seen FROM sms_devices WHERE status = 'active' AND COALESCE(last_seen_at, created_at) < NOW() - INTERVAL '15 minutes'",
        &[],
    )
    .await?;
    for d in &list {
        let mut lines = vec![format!("শেষ যোগাযোগ: {}", text(d, "seen"))];
        if let Some(b) = d["battery"].as_i64() {
            lines.push(format!("শেষ ব্যাটারি: {b}%"));
        }
        lines.push("ফোন চালু, নেট ও অ্যাপ দেখুন।".into());
        raise(pool, &format!("silent:{}", d["id"]), &format!("ফোন \"{}\" 15 মিনিট ধরে চুপ", text(d, "name")), &lines).await;
    }
    Some(list.len())
}
pub async fn tick(pool: &Arc<Db>, tz: &str) -> Result<String, String> {
    let run = async |sql: &str| pool.get().await?.execute(sql, &[]).await.noted();
    let work = async {
        if !first(&**pool.get().await?, "SELECT 1 AS x FROM sms_devices LIMIT 1", &[]).await?.is_object() {
            return Some("কোনো ফোন জোড়া নেই".to_string());
        }
        let held = holds(pool).await?;
        let again = retry(pool, tz).await?;
        let fake = fakes(pool).await?;
        let expired = run("UPDATE sms_records SET status = 'expired' WHERE status = 'unused' AND phone_time < NOW() - INTERVAL '60 minutes'").await?;
        let quiet = silent(pool).await?;
        flush(pool).await?;
        run("DELETE FROM sms_nonces WHERE expires_at < NOW()").await?;
        run("DELETE FROM sms_pair_codes WHERE expires_at < NOW() - INTERVAL '1 day'").await?;
        let purged = run("UPDATE sms_records SET raw_text = NULL WHERE raw_text IS NOT NULL AND received_at < NOW() - INTERVAL '90 days'").await?;
        Some(format!("hold {held}, আবার চেষ্টা {again}, সন্দেহজনক {fake}, মেয়াদ শেষ {expired}, চুপ ফোন {quiet}, মূল লেখা মোছা {purged}"))
    };
    work.await.ok_or_else(|| "ডাটাবেস".into())
}

// ---------- আটকে থাকা ডিপোজিট মনে করানো ----------
fn waited(minutes: f64) -> String {
    let m = minutes.floor() as i64;
    match m {
        ..60 => format!("{m} মিনিট"),
        60..1440 => format!("{} ঘণ্টা {} মিনিট", m / 60, m % 60),
        _ => format!("{} দিন {} ঘণ্টা", m / 1440, (m % 1440) / 60),
    }
}
/// বট কেন নিজে অনুমোদন করেনি
async fn reasons(pool: &Arc<Db>, tz: &str, list: &[Value]) -> Option<HashMap<i32, String>> {
    let mut out = HashMap::new();
    let db = pool.get().await?;
    if !first(&**db, "SELECT 1 AS x FROM sms_accounts WHERE removed_at IS NULL LIMIT 1", &[]).await?.is_object() {
        return Some(out);
    }
    for p in list.iter().filter(|p| COMPANIES.contains(&text(p, "method"))) {
        let c = check(&**db, tz, p).await?;
        out.insert(n(&p["id"]), if c.ok() { "সব মিলেছে, কিন্তু এই নাম্বারে অটো অনুমোদন চালু নেই".into() } else { why(&c.failed) });
    }
    Some(out)
}
pub async fn remind(pool: &Arc<Db>, tz: &str) -> Result<String, String> {
    const KEY: &str = "reminder:pending-deposits";
    let lost = || String::from("ডাটাবেস");
    let list = rows(
        &**pool.get().await.ok_or_else(lost)?,
        "SELECT p.*, u.username, (EXTRACT(EPOCH FROM (NOW() - p.created_at)) / 60)::float8 AS minutes, COUNT(*) OVER ()::int AS total FROM payment_requests p JOIN users u ON u.id = p.user_id
          WHERE p.type = 'deposit' AND p.status = 'pending' AND p.gateway IS NULL AND p.created_at <= NOW() - INTERVAL '10 minutes' ORDER BY p.created_at, p.id LIMIT 10",
        &[],
    )
    .await
    .ok_or_else(lost)?;
    let Some(total) = list.first().map(|r| n(&r["total"])) else { return Ok("আটকে থাকা ডিপোজিট নেই".into()) };
    let turn = first(&**pool.get().await.ok_or_else(lost)?, "INSERT INTO sms_alerts (key) VALUES ($1) ON CONFLICT (key) DO UPDATE SET at = NOW() WHERE sms_alerts.at <= NOW() - INTERVAL '59 minutes' RETURNING key", &[&KEY]).await.ok_or_else(lost)?;
    if !turn.is_object() {
        return Ok(format!("{total}টা আটকে আছে, এই ঘণ্টায় জানানো হয়েছে"));
    }
    let why = reasons(pool, tz, &list).await.unwrap_or_default();
    let mut l = vec![format!("⏰ <b>{total}টা ডিপোজিট pending-এ আটকে আছে</b>"), "টাকা এসেছে কি না ঠিকমতো যাচাই করে Approve বা Reject করুন।".into()];
    for (i, p) in list.iter().enumerate() {
        let trx = text(p, "transaction_id");
        l.extend([
            String::new(),
            format!("{}) <code>#{}</code> {}: <b>{} টাকা</b>{}, {}", i + 1, p["id"], html(&clip(text(p, "username"), 30)), html(text(p, "amount")), in_words(text(p, "amount")), html(&clip(text(p, "method"), 20))),
            format!("TrxID: {}, অপেক্ষা: {}", if trx.is_empty() { "নেই".into() } else { format!("<code>{}</code>", html(&clip(trx, 40))) }, waited(p["minutes"].as_f64().unwrap_or(0.0))),
        ]);
        if let Some(w) = why.get(&n(&p["id"])).filter(|w| !w.is_empty()) {
            l.push(format!("কারণ: {}", html(&clip(w, 150))));
        }
    }
    if total as usize > list.len() {
        l.extend([String::new(), format!("আরও {}টা আছে, অ্যাডমিন প্যানেলে দেখুন।", total as usize - list.len())]);
    }
    l.extend([String::new(), "Approve ও Reject বোতাম পেতে চাপুন: /pending".into()]);
    match wire::send(pool, Letter { text: l.join("\n"), kind: "deposit", team: true, ..Letter::default() }).await {
        Ok(()) => Ok(format!("{total}টা আটকে আছে, Telegram-এ জানানো হলো")),
        Err(e) => {
            if ["network_error", "api_error", "config_error"].contains(&e) {
                if let Some(db) = pool.get().await {
                    db.execute("UPDATE sms_alerts SET at = NOW() - INTERVAL '55 minutes' WHERE key = $1", &[&KEY]).await.noted();
                }
            }
            Ok(format!("{total}টা আটকে আছে, Telegram-এ যায়নি ({e})"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small() {
        assert_eq!((waited(59.9), waited(61.0), waited(1500.0)), ("59 মিনিট".into(), "1 ঘণ্টা 1 মিনিট".into(), "1 দিন 1 ঘণ্টা".into()));
        assert_eq!((forms("+8801712345678").len(), forms("0171234").len()), (33, 0));
        assert_eq!(why(&["sms", "x", "busy"]), "SMS এখনো আসেনি; একই সময়ে SMS এসেছে, আবার চেষ্টা হবে");
        assert_eq!(label(&json!({ "provider": "bkash", "account_number": "01700000123", "account_type": "agent" })), "BKASH …123 (agent)");
    }
}
