//! পেমেন্ট ফোনের অ্যাপের অনুরোধ (routes/smsCallback.js) ও প্রতিটা নাম্বারের ব্যালেন্সের শিকল
//! (services/smsDeposit/{ledger,devices,phoneView,appRelease}.js, admin.js saveAccount)।
//!
//! শিকল: পরের SMS সেটাই, যার (নতুন ব্যালেন্স − এই লেনদেনের বদল) = এখনকার ব্যালেন্স। না মিললে অপেক্ষায় থাকে, তা দিয়ে শিকল
//! কখনো এগোয় না। ১ মিনিটেও ফাঁক না ভরলে hold আর মালিককে জানানো (phones.rs)। টাকা জমা শুধু phones.rs-এর সব শর্ত মিললে।
//!
//! সই: HMAC-SHA256(কী, "METHOD\nপথ\ntimestamp\nnonce\nsha256(body)")। সময় ±৫ মিনিট, nonce একবার। যেকোনো সন্দেহে ৪০১।
use hmac::{Hmac, Mac};
use hyper::http::request::Parts;
use hyper::{HeaderMap, Response};
use livo_core::{js, money, sms as parser};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Arc;
use tokio_postgres::Transaction;

use crate::accounts::{hex, ip_key, random_hex, Tally};
use crate::db::{Db, Noted};
use crate::phones::{clear, label, post, raise};
use crate::pg::{first, rows};
use crate::proxy::Node;
use crate::reads::{new_id, weak_etag, Reads};
use crate::session::now_ms;
use crate::settings::{seal, unseal};
use crate::sms::{self, hexed, longest, paisa, paisa_signed, taka, Link, ORDER};
use crate::{full, Body};

const ROOT: &str = "/wallet-callback/sms/";
const FIVE: f64 = 300_000.0;
const COMPANIES: [&str; 4] = ["bkash", "nagad", "rocket", "upay"];
/// নতুন APK এত বড় হতে পারে
pub const LARGEST: usize = 64 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Call {
    Pair,
    Event,
    Heartbeat,
    Balance,
    Number,
    History,
    App,
    Release,
}
impl Call {
    pub fn find(path: &str) -> Option<Call> {
        Some(match path.strip_prefix(ROOT)? {
            "pair" => Call::Pair,
            "event" => Call::Event,
            "heartbeat" => Call::Heartbeat,
            "balance" => Call::Balance,
            "number" => Call::Number,
            "history" => Call::History,
            "app" => Call::App,
            "app-release" => Call::Release,
            _ => return None,
        })
    }
    /// (খাতার নাম, সর্বোচ্চ, সেকেন্ড)
    fn limit(self) -> (&'static str, i32, i32) {
        match self {
            Call::Pair => ("sms-pair", 10, 900),
            Call::Balance | Call::Number => ("sms-change", 30, 900),
            Call::Release => ("sms-release", 10, 900),
            _ => ("sms-device", 240, 60),
        }
    }
}

fn n(v: &Value) -> i32 {
    v.as_i64().unwrap_or(0) as i32
}
fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn when(v: &Value) -> Option<f64> {
    v["$d"].as_f64()
}
fn plain(s: &str, len: std::ops::RangeInclusive<usize>, more: &[u8]) -> bool {
    len.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || more.contains(&b))
}
/// Number.isInteger
fn whole(v: &Value) -> Option<f64> {
    v.as_f64().filter(|n| n.fract() == 0.0 && n.abs() <= 9e15)
}
fn cash(v: Option<f64>) -> Option<String> {
    v.map(taka)
}

// ==================== শিকল ====================
fn link(r: &Value) -> Link {
    let (balance, delta) = (r["balance"].as_str().map(paisa_signed), paisa_signed(text(r, "delta")));
    let hidden = ["bkash.agent_cash_out", "bkash.agent_cash_in"].contains(&text(r, "format_key")) && r["commission"].is_null();
    let slack = if hidden { money::money_hidden_commission(paisa_signed(text(r, "amount"))) } else { 0.0 };
    Link { id: n(&r["id"]), known: balance.is_some(), delta, from: balance.unwrap_or(0.0) - delta, to: balance.unwrap_or(0.0), at: when(&r["phone_time"]).unwrap_or(0.0), slack }
}
fn agent(a: &Value) -> bool {
    a["account_type"] == "agent"
}
/// এই সময়ের SMS শিকলে ঢুকবে কি না: ব্যালেন্স বসানোর আগেরগুলো বাইরে
fn place(a: &Value, at: f64) -> &'static str {
    if a["balance"].is_null() || when(&a["baseline_at"]).is_some_and(|b| at <= b) { "orphan" } else { "waiting" }
}
/// শিকল যতদূর এগোয় এগিয়ে দেয়; নতুন জোড়া লাগা SMS। a আগেই লক করা, বদলে যায়।
async fn advance(tx: &Transaction<'_>, a: &mut Value, fresh: Option<i32>) -> Option<Vec<i32>> {
    let Some(balance) = a["balance"].as_str().map(paisa_signed) else { return Some(Vec::new()) };
    let id = n(&a["id"]);
    let list = rows(tx, "SELECT id, balance, delta, phone_time, format_key, amount, commission, source FROM sms_records WHERE account_id = $1 AND chain_state = 'waiting' ORDER BY phone_time, id LIMIT 60", &[&id]).await?;
    let held = a["hold"] == true;
    let last = when(&a["last_linked_at"]);
    let path = longest(balance, &list.iter().map(link).collect::<Vec<_>>(), last, agent(a), fresh.filter(|_| held));
    let Some(end) = path.last() else { return Some(Vec::new()) };
    let ids: Vec<i32> = path.iter().map(|x| x.id).collect();
    let before: Vec<String> = std::iter::once(balance).chain(path.iter().map(|x| x.to)).take(path.len()).map(taka).collect();
    let after: Vec<String> = path.iter().map(|x| taka(x.to)).collect();
    let start = if n(&a["links"]) == 0 { path.iter().find(|x| x.known).map(|x| x.id) } else { None };
    tx.execute(
        "UPDATE sms_records r SET chain_state = 'linked', balance_ok = true, chain_first = (r.id IS NOT DISTINCT FROM $2::int), prev_balance = b.prev::numeric, balance = b.after::numeric
           FROM unnest($1::int[], $3::text[], $4::text[]) AS b(id, prev, after) WHERE r.id = b.id",
        &[&ids, &start, &before, &after],
    )
    .await
    .noted()?;
    let newest = path.iter().fold(last.unwrap_or(0.0), |t, x| t.max(x.at));
    let live = list.iter().any(|w| w["source"] == "live" && ids.contains(&n(&w["id"])));
    let (links, auto) = (n(&a["links"]) + ids.len() as i32, a["baseline_auto"] == true && !live);
    let total = taka(end.to);
    tx.execute("UPDATE sms_accounts SET balance = $2::text::numeric, links = $3, last_linked_at = to_timestamp($4::float8 / 1000), baseline_auto = $5, updated_at = NOW() WHERE id = $1", &[&id, &total, &links, &newest, &auto]).await.noted()?;
    (a["balance"], a["links"], a["last_linked_at"], a["baseline_auto"]) = (total.into(), links.into(), json!({ "$d": newest }), auto.into());
    // শিকল এগিয়ে গেছে, তাই এর আগের বিল আর কখনো মিলবে না
    tx.execute("UPDATE sms_records SET chain_state = 'orphan' WHERE account_id = $1 AND chain_state = 'waiting' AND balance IS NULL AND phone_time < to_timestamp($2::float8 / 1000) - INTERVAL '2 minutes'", &[&id, &newest]).await.noted()?;
    if held {
        // হিসাব না মেলার সময়ে শিকল এগোলে তার আগের না-মেলা SMS আর জোড়া লাগে না; নাম্বারটা নিজে ঠিক হয়
        tx.execute("UPDATE sms_records SET chain_state = 'orphan' WHERE account_id = $1 AND chain_state = 'waiting' AND phone_time <= to_timestamp($2::float8 / 1000)", &[&id, &newest]).await.noted()?;
    }
    Some(ids)
}
async fn join(tx: &Transaction<'_>, a: &mut Value, record: i32, at: f64) -> Option<Vec<i32>> {
    tx.execute("UPDATE sms_accounts SET last_sms_at = GREATEST(COALESCE(last_sms_at, to_timestamp($2::float8 / 1000)), to_timestamp($2::float8 / 1000)) WHERE id = $1", &[&n(&a["id"]), &at]).await.noted()?;
    advance(tx, a, Some(record)).await
}
/// এই SMS-এর ব্যালেন্স থেকে হিসাব শুরু; এর পরে আসা অপেক্ষমাণ SMS থাকলে জোড়া লাগে
async fn start_from(tx: &Transaction<'_>, a: &mut Value, balance: f64, at: f64, auto: bool) -> Option<Vec<i32>> {
    let (id, links, total) = (n(&a["id"]), n(&a["links"]).max(1), taka(balance));
    tx.execute("UPDATE sms_records SET chain_state = 'orphan' WHERE account_id = $1 AND chain_state = 'waiting' AND phone_time <= to_timestamp($2::float8 / 1000)", &[&id, &at]).await.noted()?;
    tx.execute("UPDATE sms_accounts SET balance = $2::text::numeric, baseline_at = to_timestamp($3::float8 / 1000), last_linked_at = to_timestamp($3::float8 / 1000), links = $4, baseline_auto = $5, updated_at = NOW() WHERE id = $1", &[&id, &total, &at, &links, &auto])
        .await
        .noted()?;
    let t = json!({ "$d": at });
    (a["balance"], a["baseline_at"], a["last_linked_at"], a["links"], a["baseline_auto"]) = (total.into(), t.clone(), t, links.into(), auto.into());
    advance(tx, a, None).await
}

// ==================== একটা SMS জমা ====================
struct Event {
    id: String,
    sender: String,
    text: String,
    at: f64,
    live: bool,
    /// (SIM, ঘর)
    sim: Option<(String, Option<i64>)>,
}
fn sims(list: &Value) -> Option<Vec<Value>> {
    let clean = |s: &Value| {
        let id = s["id"].as_str().filter(|i| plain(i, 1..=64, b"_:.-"))?;
        let slot = whole(&s["slot"]).filter(|n| (0.0..8.0).contains(n)).map(|n| n as i64);
        let label = match &s["label"] {
            Value::Null | Value::Bool(false) => String::new(),
            v => js::string(v),
        };
        let label: String = label.chars().filter(|c| !matches!(c, '<' | '>') && *c >= ' ').take(40).collect();
        Some(json!({ "id": id, "slot": slot, "label": label }))
    };
    Some(list.as_array()?.iter().take(4).filter_map(clean).collect())
}
fn event(b: &Value) -> Option<Event> {
    let id = b["event_id"].as_str().filter(|v| plain(v, 16..=64, b"_-"))?;
    let sender = b["sender"].as_str().filter(|v| (1..=40).contains(&js::len16(v)) && !v.chars().any(|c| c < ' '))?;
    let words = b["body"].as_str().filter(|v| (1..=2000).contains(&js::len16(v)))?;
    let at = whole(&b["received_at"]).filter(|t| *t > 1.5e12 && *t <= now_ms() + FIVE)?;
    let live = match b["source"].as_str()? {
        "live" => true,
        "catchup" => false,
        _ => return None,
    };
    let sim = sims(&json!([b["sim"]])).and_then(|l| l.into_iter().next()).map(|s| (text(&s, "id").to_string(), s["slot"].as_i64()));
    Some(Event { id: id.into(), sender: sender.into(), text: words.replace('\0', ""), at, live, sim })
}

#[derive(Default)]
struct Kept {
    /// duplicate, conflict, unknown, stored
    result: &'static str,
    linked: Vec<i32>,
    record: Option<i32>,
    account: Value,
    hold: Option<bool>,
    /// ফেরত যাওয়া TrxID-র আগের সারি
    cancelled: Vec<Value>,
}
fn already(record: &Value) -> Kept {
    Kept { result: "duplicate", record: record["id"].as_i64().map(|n| n as i32), ..Kept::default() }
}
/// দুই লেখায় টাকা একই কি না (দুটোই ফাঁকা হলেও)
fn alike(old: &Value, new: &Value) -> bool {
    old.as_str().map(paisa_signed) == new.as_f64()
}
async fn trx_lock(tx: &Transaction<'_>, provider: &str, trx: &str) -> Option<()> {
    tx.execute("SELECT pg_advisory_xact_lock(hashtext($1))", &[&format!("sms_trx:{provider}:{trx}")]).await.noted().map(|_| ())
}

/// None = ডাটাবেসের সমস্যা, কিছুই জমা হয়নি; ফোন আবার পাঠায়
async fn store(tx: &Transaction<'_>, device: &Value, e: &Event, provider: &str, found: Option<i32>, p: &Value, voids: &[String]) -> Option<Kept> {
    let dev = n(&device["id"]);
    let mut a = match found {
        Some(id) => first(tx, "SELECT * FROM sms_accounts WHERE id = $1 FOR UPDATE", &[&id]).await?,
        None => Value::Null,
    };
    let known = a.is_object();
    let seen = first(tx, "SELECT id FROM sms_records WHERE device_id = $1 AND event_id = $2", &[&dev, &e.id]).await?;
    if seen.is_object() {
        return Some(already(&seen));
    }
    let good = p["ok"] == true;
    let mut status = if good { "unused" } else { "unknown" };
    let mut trx = p["trxKey"].as_str().filter(|_| good).map(String::from);
    if let Some(key) = trx.clone() {
        trx_lock(tx, provider, &key).await?;
        let old = first(tx, "SELECT * FROM sms_records WHERE provider = $1 AND trx_key = $2 FOR UPDATE", &[&provider, &key]).await?;
        if old.is_object() {
            let same = old["kind"] == p["kind"] && old["customer_number"] == p["customerNumber"] && ["amount", "balance", "fee", "commission"].iter().all(|k| alike(&old[*k], &p[*k]));
            let id = n(&old["id"]);
            let homeless = old["account_id"].is_null();
            // নাম্বারটা সরিয়ে আবার জোড়া হয়েছে, ফোন আগের SMS আবার পাঠিয়েছে
            let gone = same && !homeless && first(tx, "SELECT 1 AS x FROM sms_accounts WHERE id = $1 AND removed_at IS NOT NULL", &[&n(&old["account_id"])]).await?.is_object();
            if same && known && homeless && old["status"] != "conflict" {
                // আগে SIM চেনা যায়নি, এখন গেছে: আগের সারিটাই এই নাম্বারের শিকলে বসে। শুধু হিসাবে লাগে, অটো হয় না।
                let at = when(&old["phone_time"])?;
                tx.execute(
                    "UPDATE sms_records SET account_id = $2, format_key = $3, delta = $4::text::numeric, chain_state = $5, source = 'catchup', received_at = NOW() WHERE id = $1",
                    &[&id, &n(&a["id"]), &p["formatKey"].as_str(), &cash(p["delta"].as_f64()), &place(&a, at)],
                )
                .await
                .noted()?;
                let linked = join(tx, &mut a, id, at).await?;
                let hold = crate::phones::refresh(tx, &mut a).await?;
                return Some(Kept { result: "stored", linked, record: Some(id), account: a, hold, ..Kept::default() });
            }
            if same && (!known || gone || homeless || old["account_id"] == a["id"]) {
                return Some(already(&old));
            }
            // নিজের দুই নাম্বারের মধ্যে টাকা সরানো: একই TrxID-তে এক পাশে যাওয়া, আরেক পাশে আসা। কোনো ডিপোজিটে লাগবে না।
            let own = known && !homeless && old["account_id"] != a["id"] && old["kind"] != p["kind"] && alike(&old["amount"], &p["amount"]);
            trx = None;
            status = if own { "used" } else { "conflict" };
            tx.execute("UPDATE sms_records SET status = $2 WHERE id = $1 AND status IN ('unused','expired')", &[&id, &status]).await.noted()?;
        }
    }
    // ফেরত বা ব্যর্থ হওয়ার SMS আগে এসে গেছে, আসলটা পরে
    let voided = good && status == "unused" && p["kind"] == "in" && first(tx, "SELECT 1 AS x FROM sms_records WHERE provider = $1 AND void_trx @> ARRAY[$2]::text[] LIMIT 1", &[&provider, &trx]).await?.is_object();
    // conflict ও অচেনা কখনো শিকলে ঢোকে না
    let mut chain = if !known || !good || status == "conflict" { "excluded" } else { place(&a, e.at) };
    let read = known && !good;
    let bill = if read { sms::bill(&e.text) } else { None };
    let loose = if read && bill.is_none() { sms::loose(&e.text, a["balance"].as_str().map(paisa_signed)) } else { None };
    if let Some(b) = &bill {
        // একই টাকার দুটো আলাদা বিল হতে পারে, তাই চেনা হয় TrxID দিয়ে
        let key = b.trx.clone()?;
        trx_lock(tx, provider, &key).await?;
        let old = first(tx, "SELECT id FROM sms_records WHERE provider = $1 AND trx_key = $2", &[&provider, &key]).await?;
        if old.is_object() {
            return Some(already(&old));
        }
        (trx, status, chain) = (Some(key), "used", place(&a, e.at));
    } else if let Some(m) = &loose {
        let twin = first(
            tx,
            "SELECT 1 AS x FROM sms_records WHERE account_id = $1 AND status = 'unknown' AND amount = $2::text::numeric AND balance = $3::text::numeric AND delta = $4::text::numeric AND phone_time > to_timestamp($5::float8 / 1000) - INTERVAL '1 day' LIMIT 1",
            &[&n(&a["id"]), &taka(m.amount), &cash(m.balance), &taka(m.delta), &e.at],
        )
        .await?;
        if twin.is_null() {
            chain = place(&a, e.at);
        }
    }
    let part = |k: &str| p[k].as_f64().filter(|_| good);
    let (amount, balance, delta) = bill.as_ref().or(loose.as_ref()).map_or_else(|| (part("amount"), part("balance"), part("delta")), |m| (Some(m.amount), m.balance, Some(m.delta)));
    let fee = bill.as_ref().map_or_else(|| part("fee"), |b| b.fee);
    let kind = p["kind"].as_str().filter(|_| good).or(bill.as_ref().map(|_| "out"));
    let new = first(
        tx,
        "INSERT INTO sms_records (device_id, account_id, event_id, provider, sender, format_key, kind, trx_key, customer_number, amount, fee, commission, balance, delta, sms_time, phone_time, raw_text, source, chain_state, status, sim_id)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10::text::numeric,$11::text::numeric,$12::text::numeric,$13::text::numeric,$14::text::numeric,to_timestamp($15::float8 / 1000),to_timestamp($16::float8 / 1000),$17,$18,$19,$20,$21)
         ON CONFLICT (device_id, event_id) DO NOTHING RETURNING id",
        &[
            &dev, &known.then(|| n(&a["id"])), &e.id, &provider, &e.sender, &p["formatKey"].as_str(), &kind, &trx, &p["customerNumber"].as_str(), &cash(amount), &cash(fee), &cash(part("commission")), &cash(balance), &cash(delta), &p["smsTime"].as_f64(), &e.at, &seal(&e.text)?,
            &if e.live { "live" } else { "catchup" }, &chain, &if voided { "conflict" } else { status }, &e.sim.as_ref().map(|s| s.0.as_str()),
        ],
    )
    .await?;
    if new.is_null() {
        return Some(Kept { result: "duplicate", ..Kept::default() });
    }
    let record = n(&new["id"]);
    let mut cancelled = Vec::new();
    if !voids.is_empty() {
        // ওই TrxID দিয়ে আর অটো নয়। আগে জমা হওয়া টাকায় হাত পড়ে না, শুধু জানানো হয়।
        for k in voids {
            trx_lock(tx, provider, k).await?;
        }
        tx.execute("UPDATE sms_records SET void_trx = $2 WHERE id = $1", &[&record, &voids]).await.noted()?;
        cancelled = rows(tx, "SELECT trx_key, matched_request_id, matched_user_id FROM sms_records WHERE provider = $1 AND trx_key = ANY($2::text[]) AND kind = 'in' ORDER BY id FOR UPDATE", &[&provider, &voids]).await?;
        tx.execute("UPDATE sms_records SET status = 'conflict' WHERE provider = $1 AND trx_key = ANY($2::text[]) AND kind = 'in' AND status IN ('unused','expired')", &[&provider, &voids]).await.noted()?;
    }
    let (mut linked, mut hold) = (Vec::new(), None);
    if known {
        linked = join(tx, &mut a, record, e.at).await?;
        // হিসাব শুরু: প্রথম পাওয়া ব্যালেন্স। আগের SMS তোলার সময় মাঝেরটা মুছে গিয়ে থাকলে পরেরটা থেকে আবার।
        // সরাসরি আসা SMS একবার মিললে আর নিজে বদলায় না: তারপর গরমিল মানে মালিক দেখবেন।
        let restart = a["balance"].is_null() || (a["baseline_auto"] == true && !e.live && when(&a["baseline_at"]).is_some_and(|b| e.at > b));
        if let Some(b) = balance.filter(|_| status != "conflict" && !linked.contains(&record) && restart) {
            linked.extend(start_from(tx, &mut a, b, e.at, !e.live).await?);
        }
        hold = crate::phones::refresh(tx, &mut a).await?;
    }
    Some(Kept { result: if matches!(status, "conflict" | "unknown") { status } else { "stored" }, linked, record: Some(record), account: a, hold, cancelled })
}

/// আগেই জমা হওয়া ডিপোজিটের টাকা ফেরত গেছে: খাতায় লেখা ও মালিককে জানানোর লেখা। টাকা কাটে না।
async fn after_void(pool: &Arc<Db>, c: &Value, outcome: &str) -> Vec<String> {
    let (id, user) = (n(&c["matched_request_id"]), n(&c["matched_user_id"]));
    let ask = async |sql: &str, id: i32| first(&**pool.get().await?, sql, &[&id]).await;
    if ask("SELECT status FROM payment_requests WHERE id = $1", id).await.unwrap_or_default()["status"] != "approved" {
        return Vec::new();
    }
    crate::wire::audit(pool, "sms-deposit", "PAYMENT_VOID_SMS", "financial", false, "high", &json!({ "requestId": id, "userId": user, "trx": c["trx_key"], "outcome": outcome })).await;
    let mut out = vec![format!("ডিপোজিট #{id}-এ এই টাকা আগেই জমা হয়েছে (user_id: {user})। কোম্পানির অ্যাপে মিলিয়ে দেখুন; ফেরত গেলে ডিপোজিটটা রিভার্স করুন।")];
    let waiting = n(&ask("SELECT COUNT(*)::int AS n FROM payment_requests WHERE user_id = $1 AND type = 'withdraw' AND status = 'pending'", user).await.unwrap_or_default()["n"]);
    if waiting > 0 {
        out.push(format!("এই ইউজারের {waiting}টা উইথড্রয়াল অপেক্ষায় আছে, আগে এটা দেখুন।"));
    }
    out
}

/// ফেরত: ফোনকে যা বলা হয় (invalid হলে ভেতরের None)
async fn ingest(pool: &Arc<Db>, tz: &str, device: &Value, body: &Value) -> Option<Option<&'static str>> {
    let Some(e) = event(body) else { return Some(None) };
    let (dev, phone) = (n(&device["id"]), format!("ফোন: {}", text(device, "name")));
    let senders = first(&**pool.get().await?, "SELECT senders FROM sms_settings WHERE id = 1", &[]).await.filter(Value::is_object)?["senders"].take();
    let mut names = COMPANIES.into_iter().filter(|c| senders[*c].as_array().is_some_and(|l| l.iter().any(|s| *s == e.sender)));
    let provider = names.next().filter(|_| names.next().is_none());
    let Some(provider) = provider.filter(|_| !sms::secret(&e.text)) else {
        touch(pool, device).await?;
        return Some(Some("accepted"));
    };
    let found = match &e.sim {
        Some((sim, _)) => first(&**pool.get().await?, "SELECT id, account_type FROM sms_accounts WHERE device_id = $1 AND sim_id = $2 AND provider = $3 AND removed_at IS NULL", &[&dev, sim, &provider]).await?,
        None => Value::Null,
    };
    let company = provider.to_uppercase();
    if found.is_null() {
        if let Some((sim, Some(slot))) = &e.sim {
            // একই ঘরে অন্য SIM: আগের নাম্বারের অটো বন্ধ
            let moved = rows(&**pool.get().await?, "UPDATE sms_accounts SET sim_ok = false, updated_at = NOW() WHERE device_id = $1 AND sim_slot = $2::int4 AND sim_id <> $3 AND removed_at IS NULL RETURNING *", &[&dev, &(*slot as i32), sim]).await?;
            for a in &moved {
                raise(pool, &format!("sim:{}", a["id"]), &format!("{}: SIM বদলেছে, অটো বন্ধ", label(a)), std::slice::from_ref(&phone)).await;
            }
        }
        let sim = e.sim.as_ref().map_or("none", |s| s.0.as_str());
        raise(pool, &format!("nosim:{dev}:{provider}:{sim}"), &format!("{company} SMS এসেছে, কিন্তু কোন SIM/নাম্বার তা চেনা যায়নি"), &[phone.clone(), "অ্যাডমিন → SMS ডিপোজিট পাতায় SIM-এর সাথে নাম্বার জুড়ুন।".into()]).await;
    }
    let p = parser::parse(&json!({ "provider": provider, "accountType": found["account_type"], "body": e.text }));
    let good = p["ok"] == true;
    let outcome = if good { None } else { sms::outcome(&e.text) };
    let says = sms::void_text(outcome);
    let mut voids = if says.is_some() { sms::trx_ids(&e.text) } else { Vec::new() };
    voids.sort();

    let kept = {
        let mut db = pool.get().await?;
        let tx = db.transaction().await.noted()?;
        let kept = store(&tx, device, &e, provider, found["id"].as_i64().map(|n| n as i32), &p, &voids).await?;
        tx.commit().await.noted()?;
        kept
    };

    if let Some(held) = kept.hold {
        crate::phones::announce(pool, &kept.account, held).await;
    }
    let trx = text(&p, "trxKey");
    match kept.result {
        "conflict" => {
            let lines = [format!("TrxID: {trx}"), phone, "এই TrxID-তে অটো হবে না, হাতে মিলিয়ে দেখুন। বাকি লেনদেন চলবে।".into()];
            raise(pool, &format!("conflict:{provider}:{trx}"), &format!("একই TrxID, আলাদা তথ্য ({company})"), &lines).await;
        }
        "unknown" if !voids.is_empty() => {
            let mut lines = vec![format!("TrxID: {}", voids.join(", "))];
            for c in kept.cancelled.iter().filter(|c| !c["matched_request_id"].is_null()) {
                lines.extend(after_void(pool, c, outcome.unwrap_or("")).await);
            }
            lines.push("এই TrxID দিয়ে আর অটো হবে না।".into());
            raise(pool, &format!("outcome:{provider}:{}", voids.join(",")), &format!("{company}: {}", says.unwrap_or("")), &lines).await;
        }
        // আগের SMS তোলার সময় পুরনো অচেনা SMS নিয়ে জানানো হয় না; অ্যাডমিন পাতায় থাকে
        "unknown" if now_ms() - e.at <= 3.0 * 3_600_000.0 => {
            let mask = sms::mask(&e.text);
            let mut lines = vec![format!("গঠন: {}", mask.chars().take(400).collect::<String>()), "পুরো লেখা অ্যাডমিন → SMS ডিপোজিট পাতায়। এই SMS দিয়ে অটো হবে না।".into()];
            if kept.record.is_some_and(|r| kept.linked.contains(&r)) {
                lines.push("ব্যালেন্সের হিসাবে ধরা হয়েছে।".into());
            }
            if sms::no_balance(&e.text) {
                lines.push("বিলের SMS, কিন্তু টাকা বা TrxID পড়া যায়নি। পরের SMS-গুলোর হিসাব না মিললে আসল ব্যালেন্স আবার বসান।".into());
            }
            raise(pool, &format!("unknown:{provider}:{}", &hex(&mask)[..16]), &format!("অচেনা ফরম্যাটের SMS ({company})"), &lines).await;
        }
        "stored" if good => {
            let format = text(&p, "formatKey");
            let hash = sms::template_hash(format).unwrap_or_default();
            let sure = first(&**pool.get().await?, "SELECT 1 AS x FROM sms_formats WHERE format_key = $1 AND template_hash = $2", &[&format, &hash]).await?;
            if sure.is_null() {
                raise(pool, &format!("format:{format}:{hash}"), &format!("নতুন ফরম্যাটের আসল SMS এসেছে: {format}"), &["অ্যাডমিন → SMS ডিপোজিট পাতায় মূল লেখা ও পড়া তথ্য মিলিয়ে \"ঠিক আছে\" দিন। না দেওয়া পর্যন্ত অটো হবে না।".into()]).await;
            }
        }
        _ => {}
    }
    touch(pool, device).await?;
    if kept.result == "duplicate" {
        return Some(Some("duplicate"));
    }
    // SMS জমা হয়ে গেছে; মিলানোয় ভুল হলেও ঠিক আছে, প্রতি মিনিটের কাজ আবার চেষ্টা করে
    if let Some(record) = kept.record {
        crate::phones::after_sms(pool, tz, &kept.linked, record).await;
    }
    Some(Some("accepted"))
}

// ==================== ফোনের অবস্থা ====================
/// ফোনের সাথে যোগাযোগ হয়েছে; চুপ থাকার কথা জানানো হয়ে থাকলে ফিরেছে বলে জানায়
async fn touch(pool: &Arc<Db>, device: &Value) -> Option<()> {
    let id = n(&device["id"]);
    pool.get().await?.execute("UPDATE sms_devices SET last_seen_at = NOW() WHERE id = $1", &[&id]).await.noted()?;
    clear(pool, &format!("silent:{id}"), &format!("ফোন \"{}\" আবার যুক্ত হয়েছে", text(device, "name")), &[]).await;
    Some(())
}
/// অ্যাপের পাঠানো অনুমতি ও সেটিংয়ের তালিকা; শুধু চেনা ঘর। আগের ভার্সনে নেই, তখন null
fn checks(c: &Value) -> Value {
    if !c.is_object() {
        return Value::Null;
    }
    let mut out = Map::new();
    for k in ["sms", "phone", "notes", "battery", "updates", "unused", "autostart"] {
        if c[k].is_boolean() {
            out.insert(k.into(), c[k].clone());
        }
    }
    for k in ["model", "android"] {
        if let Some(v) = c[k].as_str() {
            out.insert(k.into(), v.chars().filter(|c| c.is_ascii_alphanumeric() || "_ .()+-".contains(*c)).take(40).collect::<String>().into());
        }
    }
    out.into()
}
fn version(v: &Value) -> Option<&str> {
    v.as_str().filter(|v| plain(v, 1..=20, b"_.+-"))
}
async fn heartbeat(pool: &Arc<Db>, d: &Value, b: &Value) -> Option<()> {
    let (id, sims) = (n(&d["id"]), sims(&b["sims"]));
    let int = |k: &str, max: f64| whole(&b[k]).filter(|v| (0.0..=max).contains(v)).map(|v| v as i32);
    let now = version(&b["app_version"]);
    pool.get()
        .await?
        .execute(
            "UPDATE sms_devices SET battery = $2::int4, charging = $3, app_version = COALESCE($4, app_version), queue_count = $5::int4, permissions_ok = $6, sims = $7, checks = $8 WHERE id = $1",
            &[&id, &int("battery", 100.0), &b["charging"].as_bool(), &now, &int("queue", 1e6), &b["permissions_ok"].as_bool(), &Value::from(sims.clone().unwrap_or_default()), &checks(&b["checks"])],
        )
        .await
        .noted()?;
    touch(pool, d).await?;

    // যে নাম্বারের সিম ফোনে নেই বা বদলেছে সেগুলোয় অটো বন্ধ; ফিরলে আবার ঠিক
    let name = text(d, "name");
    let phone = [format!("ফোন: {name}")];
    let here: Vec<&str> = sims.iter().flatten().filter_map(|s| s["id"].as_str()).collect();
    for a in &rows(&**pool.get().await?, "SELECT * FROM sms_accounts WHERE device_id = $1 AND removed_at IS NULL ORDER BY id", &[&id]).await? {
        let ok = here.contains(&text(a, "sim_id"));
        let key = format!("sim:{}", a["id"]);
        if a["sim_ok"] != ok {
            pool.get().await?.execute("UPDATE sms_accounts SET sim_ok = $2, updated_at = NOW() WHERE id = $1", &[&n(&a["id"]), &ok]).await.noted()?;
        }
        if !ok {
            raise(pool, &key, &format!("{}: SIM পাওয়া যাচ্ছে না বা বদলেছে, অটো বন্ধ", label(a)), &phone).await;
        } else if a["sim_ok"] == false {
            clear(pool, &key, &format!("{}: SIM আবার পাওয়া গেছে", label(a)), &phone).await;
        }
    }

    // অনুমতি উঠে গেলে SMS আসা থেমে যায়, অথচ heartbeat চলতে থাকে; চার্জ কমলেও একবার জানানো
    let phone = format!("ফোন \"{name}\"");
    match b["permissions_ok"].as_bool() {
        Some(false) => {
            raise(pool, &format!("perm:{id}"), &format!("{phone}: অ্যাপের অনুমতি বন্ধ, SMS আসবে না"), &["ফোনে SMS Bridge অ্যাপ খুলে Settings থেকে Allow চাপুন।".into()]).await;
        }
        Some(true) => clear(pool, &format!("perm:{id}"), &format!("{phone}: অনুমতি আবার ঠিক আছে"), &[]).await,
        None => {}
    }
    if let Some(left) = whole(&b["battery"]) {
        let key = format!("battery:{id}");
        if left <= 15.0 && b["charging"] == false {
            raise(pool, &key, &format!("{phone}: চার্জ {}%, চার্জে নেই", js::num_str(left)), &["বন্ধ হয়ে গেলে ওই ফোনের নাম্বারে অটো হবে না। চার্জে দিন।".into()]).await;
        } else if b["charging"] == true || left >= 30.0 {
            clear(pool, &key, "", &[]).await;
        }
    }
    if let (Some(new), Some(old)) = (now, d["app_version"].as_str().filter(|v| !v.is_empty())) {
        if new != old {
            post(pool, &format!("updated:{id}:{new}"), json!({ "security": { "icon": "📲", "title": "পেমেন্ট ফোনের অ্যাপ আপডেট হয়েছে", "fields": [["ফোন", name], ["ভার্সন", new]] } })).await;
        }
    }
    Some(())
}

/// প্রতিটা নাম্বারের ব্যালেন্স, গরমিল, আর আজ কত এলো-গেল
async fn accounts(pool: &Arc<Db>, tz: &str, d: &Value) -> Option<Vec<Value>> {
    let list = own(pool, d).await?;
    let ids: Vec<i32> = list.iter().map(|a| n(&a["id"])).collect();
    let today: HashMap<i32, Value> = rows(
        &**pool.get().await?,
        "SELECT account_id, COALESCE(SUM(delta) FILTER (WHERE delta > 0), 0)::numeric(14,2) AS a, COALESCE(-SUM(delta) FILTER (WHERE delta < 0), 0)::numeric(14,2) AS b
           FROM sms_records WHERE account_id = ANY($1::int[]) AND balance_ok AND phone_time >= date_trunc('day', NOW() AT TIME ZONE $2::text) AT TIME ZONE $2::text GROUP BY 1",
        &[&ids, &tz],
    )
    .await?
    .into_iter()
    .map(|r| (n(&r["account_id"]), r))
    .collect();
    let none = json!({ "a": "0.00", "b": "0.00" });
    let mut out = Vec::new();
    for a in &list {
        let (want, got, diff) = crate::phones::gap(pool, a, None).await.map_or((None, None, None), |(_, w, g, d)| (Some(w), Some(g), Some(d)));
        let t = today.get(&n(&a["id"])).unwrap_or(&none);
        out.push(json!({ "id": a["id"], "provider": a["provider"], "type": a["account_type"], "number": a["account_number"], "slot": a["sim_slot"], "mode": a["mode"], "balance": a["balance"], "expected": want, "actual": got, "diff": diff, "inToday": t["a"], "outToday": t["b"] }));
    }
    Some(out)
}
async fn own(pool: &Arc<Db>, d: &Value) -> Option<Vec<Value>> {
    rows(&**pool.get().await?, "SELECT * FROM sms_accounts WHERE device_id = $1 AND removed_at IS NULL ORDER BY sim_slot, id", &[&n(&d["id"])]).await
}

// ==================== অ্যাপের পাতা: ইতিহাস, ব্যালেন্স, নাম্বার ====================
/// অ্যাপ ছোট ইংরেজি শব্দ দেখায়
fn title(r: &Value) -> String {
    const NAMES: [(&str, &str); 17] = [
        ("receive", "Received"), ("cash_in", "Cash In received"), ("add_money", "Added from bank"), ("cash_out", "Cash Out"), ("send_money", "Sent"), ("payment", "Payment"), ("payment_of", "Payment"), ("payment_reserved", "Payment"), ("to_bank", "Sent to bank"),
        ("receive_business", "Received"), ("cashback", "Cashback"), ("recharge", "Mobile recharge"), ("recharge_request", "Mobile recharge"), ("agent_cash_out", "Cash Out from customer"), ("agent_cash_in", "Cash In to customer"), ("merchant_payment", "Payment received"),
        ("merchant_refund", "Refund sent"),
    ];
    if let Some(f) = r["format_key"].as_str().filter(|f| !f.is_empty()) {
        let what = f.split('.').nth(1).unwrap_or("");
        return NAMES.iter().find(|x| x.0 == what).map_or(if r["kind"] == "in" { "Received" } else { "Sent" }, |x| x.1).into();
    }
    let words = r["raw_text"].as_str().and_then(unseal).map(|t| sms::normal(&t).to_lowercase()).unwrap_or_default();
    let has = |list: &[&str]| list.iter().any(|w| words.contains(w));
    let name = if words.starts_with("bill ") {
        "Bill paid"
    } else if has(&["commission"]) {
        "Commission"
    } else if has(&["refund", "revers"]) {
        "Refund"
    } else if has(&["bonus", "reward", "cashback", "cash back"]) {
        "Bonus"
    } else if paisa_signed(text(r, "delta")) >= 0.0 {
        "Other money in"
    } else {
        "Other money out"
    };
    name.into()
}
fn state(r: &Value) -> &'static str {
    let matched = !r["matched_request_id"].is_null();
    if matched && r["deposit_status"] == "approved" {
        return if r["auto_approved_at"].is_null() { "approved_admin" } else { "approved_bot" };
    }
    if matched && r["deposit_status"] == "reversed" {
        return "reversed";
    }
    let comes = r["kind"] == "in";
    if r["status"] == "conflict" {
        "review"
    } else if comes && !r["pending_id"].is_null() {
        "waiting"
    } else if r["chain_state"] == "waiting" && !r["balance"].is_null() {
        "mismatch"
    } else if comes && r["status"] == "unused" {
        "no_deposit"
    } else {
        "saved"
    }
}
const PAGE: usize = 30;
async fn history(pool: &Arc<Db>, d: &Value, f: &Value) -> Option<Value> {
    let ids: Vec<i32> = own(pool, d).await?.iter().map(|a| n(&a["id"])).collect();
    let one = whole(&f["account_id"]);
    let only: Vec<i32> = ids.into_iter().filter(|i| one.is_none_or(|o| f64::from(*i) == o)).collect();
    let limit = whole(&f["limit"]).filter(|l| *l > 0.0).map_or(PAGE, |l| (l as usize).min(PAGE));
    let trx: String = f["trx"].as_str().unwrap_or("").to_uppercase().chars().filter(char::is_ascii_alphanumeric).take(14).collect();
    // সীমার বাইরের id কোনো সারির নয়, তাই তালিকা ফাঁকা
    let before = whole(&f["before"]).map(|b| i32::try_from(b as i64).unwrap_or(0));
    let which = match f["show"].as_str() {
        Some("in") => "AND r.delta > 0",
        Some("out") => "AND r.delta < 0",
        Some("pending") => "AND r.kind = 'in' AND d.id IS NOT NULL",
        _ => "",
    };
    let list = rows(
        &**pool.get().await?,
        &format!(
            "SELECT r.*, m.status AS deposit_status, d.id AS pending_id FROM sms_records r LEFT JOIN payment_requests m ON m.id = r.matched_request_id
               LEFT JOIN LATERAL (SELECT p.id FROM payment_requests p WHERE p.type = 'deposit' AND p.status = 'pending' AND p.method = r.provider AND p.trx_key = r.trx_key LIMIT 1) d ON r.trx_key IS NOT NULL
              WHERE r.account_id = ANY($1::int[]) AND r.delta IS NOT NULL {which} AND ($2 = '' OR r.trx_key LIKE $2 || '%')
                AND ($3::int IS NULL OR (r.phone_time, r.id) < (SELECT b.phone_time, b.id FROM sms_records b WHERE b.id = $3 AND b.account_id = ANY($1::int[])))
              ORDER BY r.phone_time DESC, r.id DESC LIMIT {}",
            limit + 1
        ),
        &[&only, &trx, &before],
    )
    .await?;
    let item = |r: &Value| {
        let deposit = if r["matched_request_id"].is_null() { &r["pending_id"] } else { &r["matched_request_id"] };
        json!({ "id": r["id"], "account_id": r["account_id"], "title": title(r), "incoming": paisa_signed(text(r, "delta")) >= 0.0, "amount": r["amount"], "fee": r["fee"], "before": r["prev_balance"], "after": r["balance"],
            "at": when(&r["phone_time"]).map(js::num), "other": r["customer_number"], "trx": r["trx_key"], "state": state(r), "deposit": deposit })
    };
    Some(json!({ "more": list.len() > limit, "items": list.iter().take(limit).map(item).collect::<Vec<_>>() }))
}
/// ফোন থেকে করা কাজ খাতায় ও Telegram-এ
async fn record(pool: &Arc<Db>, d: &Value, action: &str, title: &str, mut fields: Vec<Value>, mut details: Value) {
    (details["deviceId"], details["device"]) = (d["id"].clone(), d["name"].clone());
    crate::wire::audit(pool, "sms-deposit", action, "financial", false, "high", &details).await;
    fields.push(json!(["ফোন", d["name"]]));
    let once = random_hex(16).unwrap_or_default();
    post(pool, &format!("phone:{action}:{once}"), json!({ "security": { "icon": "📱", "title": title, "fields": fields } })).await;
}
/// ব্যালেন্স যেমন 1234.50
fn money_text(v: &str) -> Option<f64> {
    let (a, b) = v.split_once('.').map_or((v, None), |(a, b)| (a, Some(b)));
    let digits = |s: &str, most: usize| (1..=most).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
    (digits(a, 10) && b.is_none_or(|b| digits(b, 2))).then(|| paisa(v)).flatten()
}
type Told<T> = Option<Result<T, &'static str>>;
/// এখনকার আসল ব্যালেন্স বসানো: শিকল সেখান থেকে শুরু, আগের না-মেলা SMS বাদ, hold ওঠে
async fn set_balance(pool: &Arc<Db>, d: &Value, account: &Value, given: &Value) -> Told<()> {
    const BAD: &str = "INVALID_BALANCE";
    let (Some(id), Some(p)) = (whole(account), given.as_str().and_then(|b| money_text(js::trim(b)))) else { return Some(Err(BAD)) };
    if !own(pool, d).await?.iter().any(|a| a["id"].as_f64() == Some(id)) {
        return Some(Err(BAD));
    }
    let (id, after) = (id as i32, taka(p));
    let a = {
        let mut db = pool.get().await?;
        let tx = db.transaction().await.noted()?;
        let a = first(&*tx, "SELECT * FROM sms_accounts WHERE id = $1 FOR UPDATE", &[&id]).await?;
        if a.is_null() || !a["removed_at"].is_null() {
            return Some(Err(BAD));
        }
        tx.execute("UPDATE sms_records SET chain_state = 'orphan' WHERE account_id = $1 AND chain_state = 'waiting'", &[&id]).await.noted()?;
        tx.execute("UPDATE sms_accounts SET balance = $2::text::numeric, baseline_at = NOW(), links = 0, last_linked_at = NULL, baseline_auto = false, hold = false, hold_reason = NULL, hold_at = NULL, updated_at = NOW() WHERE id = $1", &[&id, &after]).await.noted()?;
        tx.commit().await.noted()?;
        a
    };
    clear(pool, &format!("hold:{id}"), "", &[]).await;
    let before = a["balance"].as_str().unwrap_or("—");
    record(pool, d, "SMS_ACCOUNT_BALANCE_PHONE", "ফোনের অ্যাপ থেকে ব্যালেন্স বসানো হয়েছে", vec![json!(["নাম্বার", label(&a)]), json!(["আগে", before]), json!(["এখন", after])], json!({ "account": label(&a), "before": a["balance"], "after": after })).await;
    Some(Ok(()))
}
fn digits(v: &str) -> String {
    let d: String = sms::normal(v).chars().filter(char::is_ascii_digit).collect();
    d.strip_prefix("88").filter(|r| r.starts_with("01")).map(String::from).unwrap_or(d)
}
/// ফোনের একটা SIM-এ ডিপোজিট নাম্বার জোড়া। নাম্বারটা আগে সাইটের পেমেন্ট মেথডে থাকতে হয় (সেখানে 2FA লাগে), তাই ফোন যার হাতে
/// সে নিজের নাম্বার বসাতে পারে না। জোড়ার পরে অটো বন্ধ থাকে, চালু হয় শুধু অ্যাডমিন পাতা থেকে।
async fn add_number(pool: &Arc<Db>, tz: &str, d: &Value, b: &Value) -> Told<()> {
    let wanted = match &b["number"] {
        Value::Null | Value::Bool(_) => String::new(),
        v => digits(&js::string(v)),
    };
    let (provider, kind) = (text(b, "provider"), text(b, "type"));
    let shaped = matches!(wanted.len(), 11 | 12) && wanted.starts_with("01") && wanted.as_bytes()[2] >= b'3';
    if !COMPANIES.contains(&provider) || !["personal", "agent", "merchant"].contains(&kind) || !shaped {
        return Some(Err("INVALID_NUMBER"));
    }
    let balance = &b["balance"];
    if !balance.is_null() && balance.as_str().and_then(money_text).is_none() {
        return Some(Err("INVALID_BALANCE"));
    }
    let sim = text(b, "sim_id");
    if sim.is_empty() || !d["sims"].as_array().is_some_and(|l| l.iter().any(|s| s["id"] == sim)) {
        return Some(Err("SIM_NOT_FOUND"));
    }
    let methods = rows(&**pool.get().await?, "SELECT id, account_number FROM payment_methods WHERE deleted_at IS NULL AND method = $1 AND account_type = $2 ORDER BY id", &[&provider, &kind]).await?;
    let Some(m) = methods.iter().find(|m| digits(text(m, "account_number")) == wanted) else { return Some(Err("NUMBER_NOT_ON_SITE")) };
    let near = rows(
        &**pool.get().await?,
        "SELECT a.id, a.device_id, a.sim_id, a.payment_method_id, d.status FROM sms_accounts a JOIN sms_devices d ON d.id = a.device_id
          WHERE a.removed_at IS NULL AND (a.payment_method_id = $1 OR (a.device_id = $2 AND a.sim_id = $3 AND a.provider = $4))",
        &[&n(&m["id"]), &n(&d["id"]), &sim, &provider],
    )
    .await?;
    let same = near.iter().find(|a| a["payment_method_id"] == m["id"]);
    if same.is_some_and(|s| s["device_id"] != d["id"] && s["status"] == "active") {
        return Some(Err("NUMBER_ON_OTHER_PHONE"));
    }
    if near.iter().any(|a| a["payment_method_id"] != m["id"]) {
        return Some(Err("SIM_BUSY"));
    }
    let id = match same.filter(|s| s["device_id"] == d["id"] && s["sim_id"] == sim) {
        Some(s) => s["id"].clone(),
        None => {
            let a = match attach(pool, tz, n(&d["id"]), sim, n(&m["id"]), None).await? {
                Ok((a, _)) => a,
                // এর মধ্যে অন্য কেউ বদলে দিয়েছে
                Err(_) => return None,
            };
            record(pool, d, "SMS_ACCOUNT_SAVED_PHONE", "ফোনের অ্যাপ থেকে নাম্বার জোড়া হয়েছে (অটো বন্ধ, অ্যাডমিন পাতা থেকে চালু করুন)", vec![json!(["নাম্বার", label(&a)])], json!({ "account": label(&a) })).await;
            a["id"].clone()
        }
    };
    if text(b, "balance").is_empty() { Some(Ok(())) } else { set_balance(pool, d, &id, balance).await }
}

// ==================== SIM-এর সাথে নাম্বার জোড়া ====================
/// আগে জোড়া থাকলে নতুন ফোন/SIM-এ যায়; তখন অটো বন্ধ ও ব্যালেন্স আবার বসাতে হয়। ফেরত: (নাম্বার, ফোনের নাম) বা কারণ
pub async fn attach(pool: &Arc<Db>, tz: &str, device: i32, sim: &str, method: i32, by: Option<i32>) -> Option<Result<(Value, String), &'static str>> {
    let d = first(&**pool.get().await?, "SELECT id, name, sims FROM sms_devices WHERE id = $1 AND status = 'active'", &[&device]).await?;
    let Some(s) = d["sims"].as_array().and_then(|l| l.iter().find(|s| s["id"] == sim)).cloned() else { return Some(Err("এই SIM ফোনে এখন পাওয়া যাচ্ছে না। অ্যাপ খুলে এক মিনিট পরে আবার দেখুন।")) };
    if method == 0 {
        return Some(Err("পাওয়া যায়নি।"));
    }
    let m = first(&**pool.get().await?, "SELECT id, method, account_number, account_type FROM payment_methods WHERE id = $1 AND deleted_at IS NULL AND method = ANY($2::text[])", &[&method, &COMPANIES.as_slice()]).await?;
    if m.is_null() {
        return Some(Err("ডিপোজিট নাম্বার বেছে নিন।"));
    }
    let busy = first(&**pool.get().await?, "SELECT 1 AS x FROM sms_accounts WHERE device_id = $1 AND sim_id = $2 AND provider = $3 AND payment_method_id <> $4 AND removed_at IS NULL LIMIT 1", &[&device, &sim, &text(&m, "method"), &method]).await?;
    if busy.is_object() {
        return Some(Err("এই SIM-এ এই কোম্পানির আরেকটা নাম্বার জোড়া আছে। আগে সেটা সরান।"));
    }
    let mut a = first(
        &**pool.get().await?,
        "INSERT INTO sms_accounts (device_id, sim_id, sim_slot, provider, payment_method_id, account_number, account_type, created_by) VALUES ($1,$2,$3::int4,$4,$5,$6,$7,$8)
         ON CONFLICT (payment_method_id) WHERE removed_at IS NULL DO UPDATE SET device_id = EXCLUDED.device_id, sim_id = EXCLUDED.sim_id, sim_slot = EXCLUDED.sim_slot,
           provider = EXCLUDED.provider, account_number = EXCLUDED.account_number, account_type = EXCLUDED.account_type, mode = 'off', balance = NULL,
           baseline_at = NULL, links = 0, last_linked_at = NULL, baseline_auto = false, hold = false, hold_reason = NULL, hold_at = NULL, sim_ok = true, updated_at = NOW()
         RETURNING *",
        &[&device, &sim, &s["slot"].as_i64().map(|n| n as i32), &text(&m, "method"), &method, &text(&m, "account_number"), &text(&m, "account_type"), &by],
    )
    .await?;
    let (balance, linked) = import(pool, n(&a["id"])).await?;
    a["balance"] = balance;
    // জোড়ার আগেই আসা SMS-এর ডিপোজিট
    crate::phones::after_sms(pool, tz, &linked, 0).await;
    Some(Ok((a, text(&d, "name").into())))
}
/// জোড়ার পরে: ফোনের আগের SMS (৭ দিন) এই নাম্বারের হিসাবে নেওয়া। পরপর যেগুলোর ব্যালেন্স মেলে সেগুলো জোড়া লাগে, আর
/// শেষ SMS-এর ব্যালেন্স থেকে হিসাব শুরু হয়। ফেরত: (ব্যালেন্স, জোড়া লাগা SMS)
async fn import(pool: &Arc<Db>, id: i32) -> Option<(Value, Vec<i32>)> {
    let mut db = pool.get().await?;
    let tx = db.transaction().await.noted()?;
    let mut a = first(&*tx, "SELECT * FROM sms_accounts WHERE id = $1 FOR UPDATE", &[&id]).await?;
    if a.is_null() || !a["removed_at"].is_null() || !a["balance"].is_null() {
        return Some((a["balance"].clone(), Vec::new()));
    }
    let mut list = rows(
        &*tx,
        "SELECT * FROM sms_records WHERE provider = $2 AND status <> 'conflict' AND phone_time > NOW() - INTERVAL '7 days'
            AND (account_id = $1 OR (account_id IS NULL AND device_id = $3 AND sim_id = $4)
              OR account_id IN (SELECT id FROM sms_accounts WHERE provider = $2 AND account_number = $5 AND account_type = $6 AND removed_at IS NOT NULL))
            AND (device_id <> $3 OR sim_id = $4) -- ভুল SIM-এ জুড়ে পরে ঠিক করলে আগের SIM-এর SMS অন্য নাম্বারের
          ORDER BY phone_time, id LIMIT 5000 FOR UPDATE",
        &[&id, &text(&a, "provider"), &n(&a["device_id"]), &text(&a, "sim_id"), &text(&a, "account_number"), &text(&a, "account_type")],
    )
    .await?;
    let agent = agent(&a);
    // id → (আগের, পরের) ব্যালেন্স
    let mut linked: Vec<(i32, f64, f64)> = Vec::new();
    let take = |linked: &mut Vec<(i32, f64, f64)>, from: f64, path: &[Link]| {
        let mut prev = from;
        for x in path {
            linked.retain(|l| l.0 != x.id);
            linked.push((x.id, prev, x.to));
            prev = x.to;
        }
    };
    let (mut balance, mut last, mut bills, mut known): (Option<f64>, Option<Link>, Vec<Link>, Vec<Link>) = (None, None, Vec::new(), Vec::new());
    for r in &mut list {
        if r["account_id"].is_null() && !r["raw_text"].is_null() {
            read_again(&tx, &a, r, balance).await?;
        }
        if r["delta"].is_null() {
            continue;
        }
        let x = link(r);
        if !x.known {
            bills.push(x);
            continue;
        }
        if let Some(b) = balance {
            let mut all = bills.clone();
            all.push(x.clone());
            let path = longest(b, &all, None, agent, None);
            if path.last().is_some_and(|p| p.id == x.id) {
                take(&mut linked, b, &path);
            }
        }
        (balance, last) = (Some(x.to), Some(x.clone()));
        bills.clear();
        known.push(x);
    }
    let ids: Vec<i32> = list.iter().map(|r| n(&r["id"])).collect();
    if let (Some(b), Some(l)) = (balance, &last) {
        // শেষ কয়েকটা উল্টো ক্রমে এসে থাকলে সবশেষ ব্যালেন্সটা ঠিক করা
        let near: Vec<Link> = known.iter().filter(|x| x.id != l.id && !linked.iter().any(|k| k.0 == x.id) && l.at - x.at <= ORDER).cloned().collect();
        let path = longest(b, &near, None, agent, None);
        if let Some(end) = path.last() {
            take(&mut linked, b, &path);
            balance = Some(end.to);
        }
    }
    tx.execute("UPDATE sms_records SET account_id = $2, chain_state = 'orphan', balance_ok = false WHERE id = ANY($1::int[]) AND delta IS NOT NULL", &[&ids, &id]).await.noted()?;
    let joined: Vec<i32> = linked.iter().map(|l| l.0).collect();
    let (before, after): (Vec<String>, Vec<String>) = linked.iter().map(|l| (taka(l.1), taka(l.2))).unzip();
    tx.execute(
        "UPDATE sms_records r SET chain_state = 'linked', balance_ok = true, prev_balance = b.prev::numeric, balance = b.after::numeric FROM unnest($1::int[], $2::text[], $3::text[]) AS b(id, prev, after) WHERE r.id = b.id",
        &[&joined, &before, &after],
    )
    .await
    .noted()?;
    let (Some(balance), Some(l)) = (balance, last) else {
        tx.commit().await.noted()?;
        return Some((Value::Null, Vec::new()));
    };
    let bills: Vec<i32> = bills.iter().map(|b| b.id).collect();
    tx.execute("UPDATE sms_records SET chain_state = 'waiting' WHERE id = ANY($1::int[])", &[&bills]).await.noted()?;
    let newest = list.last().and_then(|r| when(&r["phone_time"]))?;
    tx.execute("UPDATE sms_accounts SET last_sms_at = to_timestamp($2::float8 / 1000) WHERE id = $1", &[&id, &newest]).await.noted()?;
    start_from(&tx, &mut a, balance, l.at, true).await?;
    tx.commit().await.noted()?;
    Some((a["balance"].clone(), joined))
}
/// নাম্বার জানা না থাকায় আগে ঠিকমতো পড়া যায়নি এমন SMS, এখন ধরন জেনে আবার পড়া; r বদলে যায়
async fn read_again(tx: &Transaction<'_>, a: &Value, r: &mut Value, balance: Option<f64>) -> Option<()> {
    let Some(words) = unseal(text(r, "raw_text")) else { return Some(()) };
    let provider = text(a, "provider");
    let p = parser::parse(&json!({ "provider": provider, "accountType": a["account_type"], "body": words }));
    let good = p["ok"] == true;
    let m = if good {
        sms::Move { amount: p["amount"].as_f64()?, fee: p["fee"].as_f64(), balance: p["balance"].as_f64(), delta: p["delta"].as_f64()?, trx: p["trxKey"].as_str().map(String::from) }
    } else {
        match sms::bill(&words).or_else(|| sms::loose(&words, balance)) {
            Some(m) => m,
            None => return Some(()),
        }
    };
    if let Some(key) = m.trx.as_ref().filter(|_| r["trx_key"].is_null()) {
        if first(tx, "SELECT 1 AS x FROM sms_records WHERE provider = $1 AND trx_key = $2", &[&provider, key]).await?.is_object() {
            return Some(());
        }
        r["trx_key"] = key.as_str().into();
        r["status"] = if good && p["kind"] == "in" { "unused" } else { "used" }.into();
    }
    let kind = if good { p["kind"].clone() } else if m.delta < 0.0 { "out".into() } else { Value::Null };
    let commission = p["commission"].as_f64().filter(|_| good);
    for (k, v) in [("format_key", p["formatKey"].clone()), ("kind", kind), ("customer_number", p["customerNumber"].clone()), ("amount", taka(m.amount).into()), ("fee", cash(m.fee).into()), ("commission", cash(commission).into()), ("balance", cash(m.balance).into()), ("delta", taka(m.delta).into())] {
        r[k] = v;
    }
    tx.execute(
        "UPDATE sms_records SET trx_key = $2, status = $3, format_key = $4, kind = $5, customer_number = $6, amount = $7::text::numeric, fee = $8::text::numeric, commission = $9::text::numeric, balance = $10::text::numeric, delta = $11::text::numeric,
           sms_time = COALESCE(sms_time, to_timestamp($12::float8 / 1000)) WHERE id = $1",
        &[&n(&r["id"]), &r["trx_key"].as_str(), &r["status"].as_str(), &r["format_key"].as_str(), &r["kind"].as_str(), &r["customer_number"].as_str(), &r["amount"].as_str(), &r["fee"].as_str(), &r["commission"].as_str(), &r["balance"].as_str(), &r["delta"].as_str(), &p["smsTime"].as_f64()],
    )
    .await
    .noted()
    .map(|_| ())
}

// ==================== ফোন জোড়া, সই, অ্যাপের নতুন ভার্সন ====================
/// একবারের কোড ঠিক হলে (ফোনের id, নাম, পরিচয়, কী)। ভুল চেষ্টা গোনা হয়, কোড একবারই চলে; ফোন সব ভুলে একই উত্তর পায়।
async fn pair(pool: &Arc<Db>, given: &Value, version: Option<&str>) -> Option<Option<(i32, String, String, String)>> {
    let code: String = match given {
        Value::Null | Value::Bool(false) => String::new(),
        v => js::string(v),
    }
    .to_uppercase()
    .chars()
    .filter(|c| !js::is_ws(*c) && *c != '-')
    .collect();
    if code.len() != 12 || !code.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()) {
        return Some(None);
    }
    let mut db = pool.get().await?;
    let tx = db.transaction().await.noted()?;
    let r = first(&*tx, "SELECT id, code_hash, device_name, created_by, used_at, attempts::int AS attempts, expires_at <= NOW() AS late FROM sms_pair_codes WHERE selector = $1 FOR UPDATE", &[&&code[..4]]).await?;
    let same = r["code_hash"].as_str().is_some_and(|h| hex(&hex(&code)) == hex(h));
    let (tries, late, id) = (n(&r["attempts"]), r["late"] == true, r["id"].as_i64().unwrap_or(0) as i32);
    let locked = r.is_object() && tries >= 5;
    if r.is_null() || !r["used_at"].is_null() || locked || late || !same {
        // কেন ঢুকতে পারল না তা অ্যাডমিন পাতায় দেখা যায়
        if r.is_null() || !r["used_at"].is_null() {
            tx.execute("UPDATE sms_settings SET unknown_code_at = NOW() WHERE id = 1", &[]).await.noted()?;
        } else {
            let result = if locked || (!same && !late && tries + 1 >= 5) { "locked" } else if same { "expired" } else { "wrong" };
            let more = i32::from(!same && !locked && !late);
            tx.execute("UPDATE sms_pair_codes SET attempts = attempts + $2::int4, last_try = $3, last_try_at = NOW() WHERE id = $1", &[&id, &more, &result]).await.noted()?;
        }
        tx.commit().await.noted()?;
        return Some(None);
    }
    let (uid, key, name) = (new_id()?.to_str().ok()?.to_string(), random_hex(32)?, text(&r, "device_name").to_string());
    let d = first(&*tx, "INSERT INTO sms_devices (device_uid, name, key_enc, app_version, created_by) VALUES ($1::text::uuid, $2, $3, $4, $5) RETURNING id", &[&uid, &name, &seal(&key)?, &version, &r["created_by"].as_i64().map(|n| n as i32)]).await?;
    let device = n(&d["id"]);
    tx.execute("UPDATE sms_pair_codes SET used_at = NOW(), device_id = $2 WHERE id = $1", &[&id, &device]).await.noted()?;
    tx.commit().await.noted()?;
    Some(Some((device, name, uid, key)))
}
/// সই ঠিক হলে ফোনের সারি। nonce জমা হয় সই মেলার পরে, তাই কী ছাড়া কেউ টেবিল ভরাতে পারে না।
async fn signed(pool: &Arc<Db>, req: &Parts, body: &[u8]) -> Option<Result<Value, &'static str>> {
    let head = |k: &str| req.headers.get(k).and_then(|v| v.to_str().ok()).unwrap_or("");
    let (uid, ts, nonce, sig) = (head("x-sms-device"), head("x-sms-timestamp"), head("x-sms-nonce"), head("x-sms-signature"));
    let low = |s: &str| s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    let uuid = uid.len() == 36 && uid.char_indices().all(|(i, c)| if [8, 13, 18, 23].contains(&i) { c == '-' } else { c.is_ascii_digit() || ('a'..='f').contains(&c) }) && uid.as_bytes()[14] == b'4' && b"89ab".contains(&uid.as_bytes()[19]);
    if body.is_empty() || !uuid || ts.len() != 13 || !ts.bytes().all(|b| b.is_ascii_digit()) || !plain(nonce, 16..=64, b"_-") || sig.len() != 64 || !low(sig) {
        return Some(Err("headers"));
    }
    if ts.parse::<f64>().is_ok_and(|t| (now_ms() - t).abs() > FIVE) {
        return Some(Err("timestamp"));
    }
    let d = first(&**pool.get().await?, "SELECT * FROM sms_devices WHERE device_uid::text = $1 AND status = 'active'", &[&uid]).await?;
    let key = d["key_enc"].as_str().and_then(unseal).filter(|k| k.len() == 64 && low(k));
    // অচেনা ফোনেও একই পরিমাণ কাজ হয়
    let used = key.clone().or_else(|| random_hex(32))?;
    let bytes = |s: &str| (0..32).map(|i| u8::from_str_radix(s.get(i * 2..i * 2 + 2)?, 16).ok()).collect::<Option<Vec<u8>>>();
    let path = req.uri.path_and_query().map_or("", |p| p.as_str());
    let mut mac = Hmac::<Sha256>::new_from_slice(&bytes(&used)?).ok()?;
    mac.update([req.method.as_str(), path, ts, nonce, &hexed(&Sha256::digest(body))].join("\n").as_bytes());
    if mac.verify_slice(&bytes(sig)?).is_err() || key.is_none() {
        return Some(Err(if d.is_object() { "signature" } else { "device" }));
    }
    let once = pool.get().await?.execute("INSERT INTO sms_nonces (device_id, nonce, expires_at) VALUES ($1, $2, NOW() + INTERVAL '15 minutes') ON CONFLICT DO NOTHING", &[&n(&d["id"]), &nonce]).await.noted()?;
    Some(if once == 1 { Ok(d) } else { Err("nonce") })
}

/// অ্যাপের signing key-র public ভাগ (P-256, certificate SHA-256: 9b796f0f…7ca574f88)। গোপন নয়।
const PUBLIC: &str = "04ecfd020db54c7ea49dc5e6d07ad7cd433d5c2210e04f53d8a2bea52d54916266e801fdee933b3010d62066809d2c093a6c7446e81e67e5540edbeab743f4cc66";
fn table(app: &str) -> Option<&'static str> {
    match app {
        "sms-bridge" => Some("sms_app_release"),
        "bet420" => Some("site_app_release"),
        _ => None,
    }
}
pub struct Release {
    app: String,
    version: i32,
    sha: String,
}
/// হেডারের সই ঠিক কি না, ফাইল পড়ার আগেই। কে দিতে পারে: শুধু অ্যাপের signing key যার কাছে।
fn release(h: &HeaderMap) -> Option<Release> {
    let head = |k: &str| h.get(k).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let (version, sha, sig, app) = (head("x-app-version"), head("x-app-sha256"), head("x-app-signature"), Some(head("x-app-name")).filter(|a| !a.is_empty()).unwrap_or_else(|| "sms-bridge".into()));
    table(&app)?;
    let shaped = (1..=9).contains(&version.len()) && version.bytes().all(|b| b.is_ascii_digit()) && !version.starts_with('0') && sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) && (40..=200).contains(&sig.len());
    shaped.then_some(())?;
    let sig = base64::Engine::decode(&base64::prelude::BASE64_STANDARD, sig).ok()?;
    let key: Vec<u8> = (0..PUBLIC.len() / 2).map(|i| u8::from_str_radix(&PUBLIC[i * 2..i * 2 + 2], 16).ok()).collect::<Option<_>>()?;
    ring::signature::UnparsedPublicKey::new(&ring::signature::ECDSA_P256_SHA256_ASN1, key).verify(format!("{app}-release\n{version}\n{sha}").as_bytes(), &sig).ok()?;
    Some(Release { app, version: version.parse().ok()?, sha })
}
/// saved, old (একই বা আগের ভার্সন), mismatch (ফাইল সই করা ছাপের সাথে মেলে না)
async fn save(pool: &Arc<Db>, r: &Release, apk: &[u8]) -> Option<&'static str> {
    if hexed(&Sha256::digest(apk)) != r.sha {
        return Some("mismatch");
    }
    let t = table(&r.app)?;
    let sql = format!(
        "INSERT INTO {t} (id, version, sha256, size, apk) VALUES (1, $1, $2, $3::int4, $4) ON CONFLICT (id) DO UPDATE SET version = EXCLUDED.version, sha256 = EXCLUDED.sha256, size = EXCLUDED.size, apk = EXCLUDED.apk, created_at = NOW()
          WHERE {t}.version < EXCLUDED.version"
    );
    let done = pool.get().await?.execute(&sql, &[&r.version, &r.sha, &(apk.len() as i32), &apk]).await.noted()?;
    Some(if done == 1 { "saved" } else { "old" })
}
pub async fn latest(pool: &Arc<Db>) -> Option<Value> {
    first(&**pool.get().await?, "SELECT version, sha256, size FROM sms_app_release WHERE id = 1", &[]).await
}

// ==================== উত্তর ====================
/// (সীমা, সেকেন্ড, কতবার হলো, কত সেকেন্ডে শেষ)
struct Meter(i32, i32, i32, u64);
fn answer(status: u16, body: Value, m: &Meter) -> Response<Body> {
    let mut body = body;
    body["serverTime"] = (now_ms() as i64).into();
    let shown = body.to_string();
    let mut r = Response::builder()
        .status(status)
        .header("cache-control", "no-store")
        .header("ratelimit-policy", format!("{};w={}", m.0, m.1))
        .header("ratelimit-limit", m.0)
        .header("ratelimit-remaining", (m.0 - m.2).max(0))
        .header("ratelimit-reset", m.3)
        .header("content-type", "application/json; charset=utf-8")
        .header("content-length", shown.len())
        .header("etag", weak_etag(shown.as_bytes()))
        .header("vary", "Accept-Encoding");
    if m.2 > m.0 {
        r = r.header("retry-after", m.3);
    }
    r.body(full(shown)).unwrap_or_else(|_| crate::reads::broken())
}
fn deny(status: u16, code: &str, m: &Meter) -> Response<Body> {
    answer(status, json!({ "success": false, "error": code }), m)
}

/// বডি পড়ার আগের ধাপ: সীমা, আর নতুন APK হলে সই। Err = এখানেই শেষ
pub struct Ready {
    call: Call,
    meter: Meter,
    release: Option<Release>,
}
impl Ready {
    /// এর চেয়ে বড় বডি পড়া হয় না
    pub fn most(&self) -> usize {
        if self.release.is_some() { LARGEST } else { 8192 }
    }
    pub fn too_big(&self) -> Response<Body> {
        deny(413, "INVALID_BODY", &self.meter)
    }
}
impl Reads {
    pub async fn ring(&self, call: Call, h: &HeaderMap, ip: IpAddr) -> Result<Ready, Response<Body>> {
        let (name, max, window) = call.limit();
        let count = async {
            let key = ip_key(ip)?;
            let t = Tally::within(&**self.jobs.get().await?, vec![format!("rl:{name}:{}", key.strip_prefix("ip:")?)], window).await?;
            t.hits.first().copied()
        };
        let Some((hits, reset)) = count.await else { return Err(deny(500, "INTERNAL_ERROR", &Meter(max, window, 0, 0))) };
        let meter = Meter(max, window, hits, reset);
        if hits > max {
            return Err(deny(429, "RATE_LIMITED", &meter));
        }
        let release = if call == Call::Release {
            match release(h) {
                Some(r) => Some(r),
                None => return Err(deny(401, "UNAUTHORIZED", &meter)),
            }
        } else {
            None
        };
        Ok(Ready { call, meter, release })
    }
    pub async fn phone(&self, r: Ready, req: &Parts, body: &[u8], ip: IpAddr, node: &Arc<Node>, token: &str) -> Response<Body> {
        let meter = &r.meter;
        self.spoken(&r, req, body, ip, node, token).await.unwrap_or_else(|| {
            eprintln!("[sms] {:?}: কাজটা হয়নি, ফোন পরে আবার পাঠাবে", r.call);
            deny(500, "INTERNAL_ERROR", meter)
        })
    }
    async fn spoken(&self, r: &Ready, req: &Parts, body: &[u8], ip: IpAddr, node: &Arc<Node>, token: &str) -> Option<Response<Body>> {
        let (pool, tz, m) = (&self.jobs, self.business_tz.as_str(), &r.meter);
        let agent = req.headers.get("user-agent").and_then(|v| v.to_str().ok()).unwrap_or("");
        let noted = |action: &str, details: Value| node.told(token, json!({ "kind": "system", "name": "sms-deposit", "action": action, "category": "security", "risk": "high", "details": details, "ip": ip.to_string(), "agent": agent }));
        let settings = async || first(&**pool.get().await?, "SELECT senders, gate_pin_hash FROM sms_settings WHERE id = 1", &[]).await.filter(Value::is_object);
        if let Some(new) = &r.release {
            let result = save(pool, new, body).await?;
            if result == "mismatch" {
                return Some(deny(400, "INVALID_FILE", m));
            }
            if result == "saved" {
                noted("SMS_APP_RELEASED", json!({ "app": new.app, "version": new.version }));
                let title = if new.app == "bet420" { "Bet420 অ্যাপের নতুন ভার্সন সাইটে এসেছে" } else { "SMS ব্রিজ অ্যাপের নতুন ভার্সন, ফোনগুলো নিজে আপডেট হবে" };
                post(pool, &format!("app:{}:{}", new.app, new.version), json!({ "security": { "icon": "📲", "title": title, "fields": [["ভার্সন", new.version]], "ip": ip.to_string() } })).await;
            }
            return Some(answer(200, json!({ "success": true, "result": result }), m));
        }
        let object = || serde_json::from_slice::<Value>(body).ok().filter(Value::is_object);
        if r.call == Call::Pair {
            let Some(b) = object() else { return Some(deny(400, "INVALID_JSON", m)) };
            let Some((id, name, uid, key)) = pair(pool, &b["code"], version(&b["app_version"])).await? else { return Some(deny(401, "INVALID_CODE", m)) };
            noted("SMS_DEVICE_PAIRED", json!({ "deviceId": id, "name": name }));
            post(pool, &format!("paired:{id}"), json!({ "security": { "icon": "📱", "title": "পেমেন্ট ফোন জোড়া লেগেছে", "fields": [["ফোন", name]], "ip": ip.to_string() } })).await;
            let s = settings().await.unwrap_or_default();
            return Some(answer(200, json!({ "success": true, "device_id": uid, "key": key, "senders": s["senders"], "gate_pin": s["gate_pin_hash"] }), m));
        }
        let d = match signed(pool, req, body).await? {
            Ok(d) => d,
            Err(why) => {
                eprintln!("[sms] প্রত্যাখ্যাত ({why}) ip={ip}");
                return Some(deny(401, "UNAUTHORIZED", m));
            }
        };
        let Some(b) = object() else { return Some(deny(400, "INVALID_JSON", m)) };
        let told = |t: Result<(), &'static str>| match t {
            Ok(()) => answer(200, json!({ "success": true }), m),
            Err(code) => deny(400, code, m),
        };
        Some(match r.call {
            Call::Event => match ingest(pool, tz, &d, &b).await? {
                None => deny(400, "INVALID_EVENT", m),
                Some(what) => answer(200, json!({ "success": true, "outcome": what }), m),
            },
            Call::Heartbeat => {
                heartbeat(pool, &d, &b).await?;
                let s = settings().await?;
                answer(200, json!({ "success": true, "senders": s["senders"], "gate_pin": s["gate_pin_hash"], "app": latest(pool).await?, "accounts": accounts(pool, tz, &d).await? }), m)
            }
            Call::Balance => told(set_balance(pool, &d, &b["account_id"], &b["balance"]).await?),
            Call::Number => told(add_number(pool, tz, &d, &b).await?),
            Call::History => {
                let v = history(pool, &d, &b).await?;
                answer(200, json!({ "success": true, "more": v["more"], "items": v["items"] }), m)
            }
            _ => {
                let row = pool.get().await?.query_opt("SELECT apk FROM sms_app_release WHERE id = 1", &[]).await.noted()?;
                let Some(row) = row else { return Some(deny(404, "NO_RELEASE", m)) };
                let apk: Vec<u8> = row.try_get(0).noted()?;
                let mut out = answer(200, json!({}), m);
                let h = out.headers_mut();
                h.insert("content-type", hyper::header::HeaderValue::from_static("application/vnd.android.package-archive"));
                h.insert("content-length", apk.len().into());
                h.insert("etag", weak_etag(&apk).parse().ok()?);
                h.remove("vary");
                *out.body_mut() = full(apk);
                out
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small() {
        assert_eq!((Call::find("/wallet-callback/sms/event"), Call::find("/wallet-callback/sms/x"), Call::find("/wallet-callback/smsx/event")), (Some(Call::Event), None, None));
        assert_eq!((money_text("1234.5"), money_text("1,234"), money_text("12345678901"), money_text("5.123")), (Some(123_450.0), None, None, None));
        assert_eq!((digits("+880 1711-111111"), digits("০১৭১১১১১১১১")), ("01711111111".into(), "01711111111".into()));
        assert_eq!(checks(&json!({ "sms": true, "phone": 1, "x": true, "model": "SM <A>-1" })), json!({ "sms": true, "model": "SM A-1" }));
        assert_eq!(sims(&json!([{ "id": "1", "slot": 0, "label": "<b>GP" }, { "id": "ক" }, { "slot": 9, "id": "a:b" }])), Some(vec![json!({ "id": "1", "slot": 0, "label": "bGP" }), json!({ "id": "a:b", "slot": null, "label": "" })]));
        assert_eq!((title(&json!({ "format_key": "bkash.cash_in", "kind": "in" })), title(&json!({ "format_key": "x.y", "kind": "out" })), title(&json!({ "delta": "-5.00" }))), ("Cash In received".into(), "Sent".into(), "Other money out".into()));
    }
    /// অ্যাপের আসল public key-টাই কি না (services/smsDeposit/appRelease.js)
    #[test]
    fn same_key_as_node() {
        let js = include_str!("../../services/smsDeposit/appRelease.js");
        let pem: String = js.split("-----").nth(2).unwrap().split_whitespace().collect();
        let der = base64::Engine::decode(&base64::prelude::BASE64_STANDARD, pem).unwrap();
        assert_eq!(hexed(&der[der.len() - 65..]), PUBLIC);
        assert!(release(&HeaderMap::new()).is_none());
    }
}
