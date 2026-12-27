//! পেমেন্ট ফোনের SMS (routes/smsCallback.js /event) ও তা দিয়ে ডিপোজিট জমা (services/smsDeposit/{ledger,match}.js)।
//!
//! Rust শুধু পরিষ্কার পথটা মেটায়: চেনা ফোন, SIM ও নিশ্চিত ফরম্যাট, নতুন TrxID, ব্যালেন্সের শিকল চালু। গোপন কোডের মতো কিছু,
//! দ্বন্দ্ব, ফেরত, hold বা সতর্কবার্তা লাগলে None: কিছুই লেখা হয় না, একই অনুরোধ Node মেটায়।
//! ডিপোজিট জমা হয় শুধু ২১টা শর্তের সবগুলো মিললে; একটাও না মিললে সিদ্ধান্ত ও জানানো Node-এর।
use hmac::{Hmac, Mac};
use hyper::http::request::Parts;
use hyper::Response;
use livo_core::{js, money, sms as parser};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::net::IpAddr;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio_postgres::{Client, Transaction};

use crate::accounts::Tally;
use crate::approve::Desk;
use crate::db::Noted;
use crate::reads::{weak_etag, Reads};
use crate::settings::{seal, unseal};
use crate::{full, Body};

pub const PATH: &str = "/wallet-callback/sms/event";
const HOUR: f64 = 3_600_000.0;
const FIVE: f64 = 300_000.0;
/// SMS-এর সময়ে এতটুকু আগে-পরে চলে (ledger.js ORDER_MS)
const ORDER: f64 = 120_000.0;
const PER_MINUTE: i32 = 240;

fn now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_millis() as f64)
}
pub fn paisa(v: &str) -> Option<f64> {
    parser::to_paisa_json(&v.into()).as_f64()
}
pub fn taka(p: f64) -> String {
    format!("{:.2}", p / 100.0)
}
fn hexed(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}
fn plain(s: &str, len: std::ops::RangeInclusive<usize>, more: &[u8]) -> bool {
    len.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || more.contains(&b))
}

struct Event {
    id: String,
    sender: String,
    text: String,
    at: f64,
    live: bool,
    sim: String,
}
/// ledger.js cleanEvent; SIM না থাকলে None
fn event(b: &Map<String, Value>) -> Option<Event> {
    let word = |k: &str| b.get(k)?.as_str();
    let (id, sender, text) = (word("event_id")?, word("sender")?, word("body")?);
    let at = b.get("received_at")?.as_i64()? as f64;
    let sim = b.get("sim")?.get("id")?.as_str()?;
    let good = plain(id, 16..=64, b"_-")
        && (1..=40).contains(&js::len16(sender))
        && !sender.chars().any(|c| c < ' ' || c == '\u{2028}' || c == '\u{2029}')
        && (1..=2000).contains(&js::len16(text))
        && !text.contains('\0')
        && at > 1.5e12
        && at <= now() + FIVE
        && plain(sim, 1..=64, b"_:.-");
    good.then_some(())?;
    let live = match word("source")? {
        "live" => true,
        "catchup" => false,
        _ => return None,
    };
    Some(Event { id: id.into(), sender: sender.into(), text: text.into(), at, live, sim: sim.into() })
}
/// parser.js looksSecret-এর চেয়ে বেশি কড়া: সন্দেহ হলেই Node দেখে, আর গোপন কোড হলে সে জমা রাখে না
fn may_be_secret(text: &str) -> bool {
    let t = parser::normalize_json(&text.into()).as_str().map(str::to_lowercase).unwrap_or_default();
    ["otp", "pin", "password", "code", "one-time", "one time", "ওটিপি", "যাচাই কোড", " is your", " is the"].iter().any(|w| t.contains(w))
}
/// নিশ্চিত করা ফরম্যাটের ছাপ (parser.js TEMPLATES[].hash)
pub fn template_hash(key: &str) -> Option<String> {
    let c = parser::constants(&Value::Null);
    let t = c["TEMPLATES"].as_array()?.iter().find(|t| t["key"] == key)?;
    Some(hexed(&Sha256::digest(json!([t["text"], t["sign"], t["kind"], t["types"], c["TOKENS"]]).to_string().as_bytes()))[..16].to_string())
}

/// শিকলে জোড়া লাগার অপেক্ষায় থাকা SMS (টাকা পয়সায়)
#[derive(Clone)]
struct Link {
    id: i32,
    known: bool,
    delta: f64,
    from: f64,
    to: f64,
    at: f64,
    slack: f64,
}
/// ledger.js longestPath: এখনকার ব্যালেন্স থেকে সবচেয়ে লম্বা সাজানো ক্রম
fn longest(balance: f64, items: &[Link], last: Option<f64>, agent: bool) -> Vec<Link> {
    struct Walk<'a> {
        items: &'a [Link],
        agent: bool,
        used: Vec<bool>,
        path: Vec<Link>,
        best: Vec<Link>,
        steps: u32,
    }
    impl Walk<'_> {
        fn go(&mut self, balance: f64, newest: Option<f64>, extra: f64) {
            if self.path.len() > self.best.len() && self.path.last().is_some_and(|x| x.known) {
                self.best = self.path.clone();
            }
            self.steps += 1;
            if self.best.len() == self.items.len() || self.steps > 5000 {
                return;
            }
            for i in 0..self.items.len() {
                let x = &self.items[i];
                let off = if x.known { x.from < balance || x.from > balance + x.slack + extra } else { balance + x.delta < 0.0 };
                if self.used[i] || off || newest.is_some_and(|n| x.at < n - ORDER) {
                    continue;
                }
                let to = if x.known { x.to } else { balance + x.delta };
                let more = if x.known { 0.0 } else { extra + if self.agent { ((-x.delta * 5.0) / 1000.0).ceil() } else { 0.0 } };
                let next = Some(newest.map_or(x.at, |n| n.max(x.at)));
                self.used[i] = true;
                self.path.push(Link { to, ..x.clone() });
                self.go(to, next, more);
                self.used[i] = false;
                self.path.pop();
            }
        }
    }
    let mut w = Walk { items, agent, used: vec![false; items.len()], path: Vec::new(), best: Vec::new(), steps: 0 };
    w.go(balance, last, 0.0);
    w.best
}

const MS: &str = "ROUND(EXTRACT(EPOCH FROM";

/// ফেরত: এই SMS-এর id আর এর কারণে জোড়া লাগা সব id
async fn store(tx: &Transaction<'_>, device: i32, nonce: &str, e: &Event) -> Option<(i32, Vec<i32>)> {
    tx.execute("SELECT set_config('app.scope', 'callback', true)", &[]).await.noted()?;
    let once = tx.execute("INSERT INTO sms_nonces (device_id, nonce, expires_at) VALUES ($1, $2, NOW() + INTERVAL '15 minutes') ON CONFLICT DO NOTHING", &[&device, &nonce]).await.noted()?;
    // ফোন চুপ থাকার সতর্কতা চালু থাকলে "আবার যুক্ত হয়েছে" জানাতে হয়
    let quiet = tx.query_opt("SELECT 1 FROM sms_alerts WHERE key = $1 AND active", &[&format!("silent:{device}")]).await.noted()?.is_none();
    (once == 1 && quiet).then_some(())?;
    let senders: Value = tx.query_one("SELECT senders FROM sms_settings WHERE id = 1", &[]).await.noted()?.try_get(0).noted()?;
    let mut names = ["bkash", "nagad", "rocket", "upay"].into_iter().filter(|p| senders[*p].as_array().is_some_and(|l| l.iter().any(|s| *s == e.sender)));
    let provider = names.next().filter(|_| names.next().is_none())?;
    let find = format!(
        "SELECT id, account_type::text, balance::text, {MS} baseline_at) * 1000)::float8, {MS} last_linked_at) * 1000)::float8, links, hold, COALESCE(baseline_auto, false)
           FROM sms_accounts WHERE device_id = $1 AND sim_id = $2 AND provider = $3 AND removed_at IS NULL FOR UPDATE"
    );
    let a = tx.query_opt(&find, &[&device, &e.sim, &provider]).await.noted()??;
    let (account, kind): (i32, String) = (a.try_get(0).noted()?, a.try_get(1).noted()?);
    // হিসাব এখনো শুরু হয়নি বা hold-এ: Node
    let balance = paisa(&a.try_get::<_, Option<String>>(2).noted()??)?;
    let (base, last): (f64, Option<f64>) = (a.try_get::<_, Option<f64>>(3).noted()??, a.try_get(4).noted()?);
    let (links, hold, auto): (i32, bool, bool) = (a.try_get(5).noted()?, a.try_get(6).noted()?, a.try_get(7).noted()?);
    (!hold && e.at > base).then_some(())?;
    let p = parser::parse(&json!({ "provider": provider, "accountType": kind, "body": e.text }));
    (p["ok"] == true).then_some(())?;
    let (trx, format) = (p["trxKey"].as_str()?, p["formatKey"].as_str()?);
    tx.execute("SELECT pg_advisory_xact_lock(hashtext($1))", &[&format!("sms_trx:{provider}:{trx}")]).await.noted()?;
    let clean = tx
        .query_one(
            "SELECT NOT EXISTS (SELECT 1 FROM sms_records WHERE device_id = $1 AND event_id = $2)
                AND NOT EXISTS (SELECT 1 FROM sms_records WHERE provider = $3 AND trx_key = $4)
                AND NOT EXISTS (SELECT 1 FROM sms_records WHERE provider = $3 AND void_trx @> ARRAY[$4]::text[])
                AND EXISTS (SELECT 1 FROM sms_formats WHERE format_key = $5 AND template_hash = $6)",
            &[&device, &e.id, &provider, &trx, &format, &template_hash(format)?],
        )
        .await
        .noted()?;
    clean.try_get::<_, bool>(0).noted()?.then_some(())?;
    let cash = |k: &str| p[k].as_f64().map(taka);
    let source = if e.live { "live" } else { "catchup" };
    let id: i32 = tx
        .query_one(
            "INSERT INTO sms_records (device_id, account_id, event_id, provider, sender, format_key, kind, trx_key, customer_number, amount, fee, commission, balance, delta, sms_time, phone_time, raw_text, source, chain_state, status, sim_id)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10::text::numeric,$11::text::numeric,$12::text::numeric,$13::text::numeric,$14::text::numeric,to_timestamp($15::float8 / 1000),to_timestamp($16::float8 / 1000),$17,$18,'waiting','unused',$19) RETURNING id",
            &[&device, &account, &e.id, &provider, &e.sender, &format, &p["kind"].as_str(), &trx, &p["customerNumber"].as_str(), &cash("amount"), &cash("fee"), &cash("commission"), &cash("balance"), &cash("delta"), &p["smsTime"].as_f64(), &e.at, &seal(&e.text)?, &source, &e.sim],
        )
        .await
        .noted()?
        .try_get(0)
        .noted()?;
    tx.execute("UPDATE sms_accounts SET last_sms_at = GREATEST(COALESCE(last_sms_at, to_timestamp($2::float8 / 1000)), to_timestamp($2::float8 / 1000)) WHERE id = $1", &[&account, &e.at]).await.noted()?;

    // ---- শিকল (ledger.js advance) ----
    let sql = format!("SELECT id, balance::text, delta::text, {MS} phone_time) * 1000)::float8, format_key, amount::text, commission::text, source::text FROM sms_records WHERE account_id = $1 AND chain_state = 'waiting' ORDER BY phone_time, id LIMIT 60");
    let (mut waiting, mut fresh) = (Vec::new(), Vec::new());
    for r in tx.query(&sql, &[&account]).await.noted()? {
        let text = |i: usize| r.try_get::<_, Option<String>>(i).noted();
        let (to, delta, format) = (text(1)?.map(|b| paisa_signed(&b)), paisa_signed(&text(2)?.unwrap_or_default()), text(4)?);
        let slack = match (&format, text(5)?, text(6)?) {
            (Some(f), Some(amount), None) if ["bkash.agent_cash_out", "bkash.agent_cash_in"].contains(&f.as_str()) => money::money_hidden_commission(paisa(&amount)?),
            _ => 0.0,
        };
        let id: i32 = r.try_get(0).noted()?;
        if text(7)?.as_deref() == Some("live") {
            fresh.push(id);
        }
        waiting.push(Link { id, known: to.is_some(), delta, from: to.unwrap_or(0.0) - delta, to: to.unwrap_or(0.0), at: r.try_get(3).noted()?, slack });
    }
    let path = longest(balance, &waiting, last, kind == "agent");
    let ids: Vec<i32> = path.iter().map(|x| x.id).collect();
    // আগের SMS তোলার সময় মাঝেরটা না পেলে হিসাব নতুন করে শুরু হয়: Node
    (ids.contains(&id) || !auto || e.live).then_some(())?;
    if let Some(end) = path.last() {
        let before: Vec<String> = std::iter::once(balance).chain(path.iter().map(|x| x.to)).take(path.len()).map(taka).collect();
        let after: Vec<String> = path.iter().map(|x| taka(x.to)).collect();
        let first = if links == 0 { path.iter().find(|x| x.known).map(|x| x.id) } else { None };
        tx.execute(
            "UPDATE sms_records r SET chain_state = 'linked', balance_ok = true, chain_first = (r.id IS NOT DISTINCT FROM $2::int), prev_balance = b.prev::numeric, balance = b.after::numeric
               FROM unnest($1::int[], $3::text[], $4::text[]) AS b(id, prev, after) WHERE r.id = b.id",
            &[&ids, &first, &before, &after],
        )
        .await
        .noted()?;
        let newest = path.iter().fold(last.unwrap_or(0.0), |n, x| n.max(x.at));
        let auto = auto && !ids.iter().any(|i| fresh.contains(i));
        tx.execute(
            "UPDATE sms_accounts SET balance = $2::text::numeric, links = $3, last_linked_at = to_timestamp($4::float8 / 1000), baseline_auto = $5, updated_at = NOW() WHERE id = $1",
            &[&account, &taka(end.to), &(links + ids.len() as i32), &newest, &auto],
        )
        .await
        .noted()?;
        tx.execute(
            "UPDATE sms_records SET chain_state = 'orphan' WHERE account_id = $1 AND chain_state = 'waiting' AND balance IS NULL AND phone_time < to_timestamp($2::float8 / 1000) - INTERVAL '2 minutes'",
            &[&account, &newest],
        )
        .await
        .noted()?;
    }
    // ফাঁক ১ মিনিটের বেশি: hold বসানো ও জানানো Node-এর
    let late = tx.query_opt("SELECT 1 FROM sms_records WHERE account_id = $1 AND chain_state = 'waiting' AND balance IS NOT NULL AND received_at < NOW() - INTERVAL '60 seconds' LIMIT 1", &[&account]).await.noted()?;
    late.is_none().then_some(())?;
    tx.execute("UPDATE sms_devices SET last_seen_at = NOW() WHERE id = $1", &[&device]).await.noted()?;
    Some((id, ids))
}
/// "-12.50" → -1250
pub fn paisa_signed(v: &str) -> f64 {
    v.parse::<f64>().map_or(0.0, |n| (n * 100.0).round())
}

/// `^\+?88(?=01)` বাদ
pub fn number(n: &str) -> &str {
    let t = n.strip_prefix('+').unwrap_or(n);
    t.strip_prefix("88").filter(|r| r.starts_with("01")).unwrap_or(n)
}
/// match.js tryMatch: সব শর্ত মিললে SMS ব্যবহৃত আর ডিপোজিট জমা, একই ট্রানজেকশনে। ফেরত: ইউজারের বার্তার id
async fn credit(tx: &Transaction<'_>, tz: &str, record: i32, request: i32) -> Option<i32> {
    tx.execute("SELECT set_config('app.scope', 'callback', true)", &[]).await.noted()?;
    let desk = Desk { tx, tz };
    let a = desk.locked(request).await??;
    (a.deposit && ["bkash", "nagad", "rocket", "upay"].contains(&a.method.as_str()) && !a.key.is_empty()).then_some(())?;
    // লকের ক্রম Node-এর মতোই: ইউজার, সীমা, নাম্বার, SMS
    let user = tx.query_one("SELECT NOT COALESCE(is_banned, false) AND deleted_at IS NULL FROM users WHERE id = $1 FOR UPDATE", &[&a.user]).await.noted()?;
    tx.execute("SELECT pg_advisory_xact_lock(hashtext('sms_auto_limits'))", &[]).await.noted()?;
    tx.execute("SELECT 1 FROM sms_accounts WHERE id = (SELECT account_id FROM sms_records WHERE id = $1) FOR UPDATE", &[&record]).await.noted()?;
    let sql = format!(
        "SELECT r.customer_number, r.amount::text, r.format_key, {MS} r.phone_time) * 1000)::float8, {MS} r.sms_time) * 1000)::float8, {MS} p.created_at::timestamptz) * 1000)::float8, p.account_number,
                r.kind = 'in' AND r.status = 'unused' AND r.matched_request_id IS NULL AND r.source = 'live' AND r.balance_ok AND r.chain_state = 'linked'
                  AND (NOT a.hold OR a.hold_reason = 'gap') AND a.removed_at IS NULL AND a.sim_ok AND a.mode = 'on' AND d.status = 'active'
                  AND pm.deleted_at IS NULL AND pm.method = a.provider AND pm.account_number = a.account_number AND pm.account_type = a.account_type
                  AND COALESCE(p.gateway, '') = '' AND COALESCE(p.gateway_tran_id, '') = ''
                  AND NOT EXISTS (SELECT 1 FROM payment_requests x WHERE x.type = 'deposit' AND x.status = 'rejected' AND x.gateway IS NULL AND x.trx_key = r.trx_key)
                  AND NOT EXISTS (SELECT 1 FROM sms_records v JOIN sms_records m ON m.provider = v.provider AND m.trx_key = ANY(v.void_trx)
                                   WHERE v.void_trx IS NOT NULL AND v.received_at > NOW() - INTERVAL '1 day' AND m.matched_user_id = p.user_id)
           FROM sms_records r JOIN payment_requests p ON p.id = $2 JOIN sms_devices d ON d.id = r.device_id JOIN sms_accounts a ON a.id = r.account_id JOIN payment_methods pm ON pm.id = a.payment_method_id
          WHERE r.id = $1 AND r.provider = p.method AND r.trx_key = $3 FOR UPDATE OF r"
    );
    let r = tx.query_opt(&sql, &[&record, &request, &a.key]).await.noted()??;
    let text = |i: usize| r.try_get::<_, Option<String>>(i).noted();
    let ms = |i: usize| r.try_get::<_, Option<f64>>(i).noted();
    let (customer, amount, format, given) = (text(0)?, paisa(&text(1)??)?, text(2)??, text(6)?.unwrap_or_default());
    let (phone, sent, asked, at) = (ms(3)??, ms(4)??, ms(5)??, now());
    let own = number(&given);
    let good = user.try_get::<_, Option<bool>>(0).noted()? == Some(true)
        && r.try_get::<_, Option<bool>>(7).noted()? == Some(true)
        && parser::same_number(&json!({ "provider": a.method, "a": customer, "b": own })) == true
        && paisa(&a.amount) == Some(amount)
        && at - phone.min(sent) <= HOUR
        && phone.max(sent) - at <= FIVE
        && sent <= phone + FIVE
        && sent <= asked + FIVE;
    good.then_some(())?;
    // এই নাম্বার আগে অন্য ইউজারের জমা হওয়া ডিপোজিটে আছে কি না, যত রূপে লেখা থাকতে পারে
    let eleven: String = own.chars().take(11).collect();
    if !format.ends_with(".cash_in") && eleven.len() == 11 && eleven.starts_with("01") && eleven.bytes().all(|b| b.is_ascii_digit()) {
        let all: Vec<String> = std::iter::once(eleven.clone()).chain((0..10).map(|d| format!("{eleven}{d}"))).flat_map(|n| [format!("88{n}"), format!("+88{n}"), n]).collect();
        let taken = tx
            .query_opt("SELECT 1 FROM payment_requests WHERE type = 'deposit' AND status IN ('approved','reversed') AND account_number = ANY($1::text[]) AND user_id <> $2 LIMIT 1", &[&all, &a.user])
            .await
            .noted()?;
        taken.is_none().then_some(())?;
    }
    let l = tx
        .query_one(
            "SELECT s.max_per_deposit::float8, s.max_user_day::float8, s.max_total_day::float8,
                    COALESCE((SELECT SUM(amount) FROM sms_records WHERE auto_approved_at >= date_trunc('day', NOW() AT TIME ZONE $1::text) AT TIME ZONE $1::text AND matched_user_id = $2), 0)::text,
                    COALESCE((SELECT SUM(amount) FROM sms_records WHERE auto_approved_at >= date_trunc('day', NOW() AT TIME ZONE $1::text) AT TIME ZONE $1::text), 0)::text,
                    EXISTS (SELECT 1 FROM sms_formats WHERE format_key = $3 AND template_hash = $4)
               FROM sms_settings s WHERE s.id = 1",
            &[&tz, &a.user, &format, &template_hash(&format)?],
        )
        .await
        .noted()?;
    let limit = |i: usize| l.try_get::<_, f64>(i).noted();
    let spent = |i: usize| l.try_get::<_, String>(i).noted().map(|s| paisa_signed(&s));
    let fits = amount <= limit(0)? * 100.0 && spent(3)? + amount <= limit(1)? * 100.0 && spent(4)? + amount <= limit(2)? * 100.0;
    (fits && l.try_get::<_, bool>(5).noted()?).then_some(())?;
    let used = tx
        .execute("UPDATE sms_records SET status = 'used', matched_request_id = $2, matched_user_id = $3, auto_approved_at = NOW() WHERE id = $1 AND status = 'unused' AND matched_request_id IS NULL", &[&record, &request, &a.user])
        .await
        .noted()?;
    (used == 1).then_some(())?;
    desk.credit(&a).await
}

impl Reads {
    /// দ্বিতীয় মান: Node-এর ভাগ (রেফারেল, নোটিফিকেশন, অডিট, Telegram; না-মেলা ডিপোজিটের সিদ্ধান্ত)
    pub async fn sms(&self, req: &Parts, body: &[u8], ip: IpAddr) -> Option<(Response<Body>, Vec<Value>)> {
        let head = |k: &str| req.headers.get(k)?.to_str().ok();
        let (uid, ts, nonce, sig) = (head("x-sms-device")?, head("x-sms-timestamp")?, head("x-sms-nonce")?, head("x-sms-signature")?);
        let digits = ts.len() == 13 && ts.bytes().all(|b| b.is_ascii_digit());
        (uid.len() == 36 && digits && plain(nonce, 16..=64, b"_-") && sig.len() == 64 && ip.is_ipv4() && body.len() <= 8192).then_some(())?;
        ((now() - ts.parse::<f64>().ok()?).abs() <= FIVE).then_some(())?;
        let Value::Object(b) = serde_json::from_slice(body).ok()? else { return None };
        let e = event(&b)?;
        (!may_be_secret(&e.text)).then_some(())?;
        let mut db = self.db.get().await?;
        let tally = Tally::within(&db, vec![format!("rl:sms-device:{ip}")], 60).await?;
        let (hits, reset) = tally.hits[0];
        let out = if hits > PER_MINUTE { None } else { self.take(&mut db, uid, ts, nonce, sig, body, &e).await };
        let Some((record, linked)) = out else {
            tally.undo(&db).await;
            return None;
        };
        // এখান থেকে SMS জমা হয়ে গেছে: উত্তর Rust-ই দেয়
        let told = self.settle_sms(&mut db, record, linked).await;
        let shown = json!({ "success": true, "outcome": "accepted", "serverTime": now() as i64 }).to_string();
        let r = Response::builder()
            .header("cache-control", "no-store")
            .header("ratelimit-policy", format!("{PER_MINUTE};w=60"))
            .header("ratelimit-limit", PER_MINUTE)
            .header("ratelimit-remaining", PER_MINUTE - hits)
            .header("ratelimit-reset", reset)
            .header("content-type", "application/json; charset=utf-8")
            .header("content-length", shown.len())
            .header("etag", weak_etag(shown.as_bytes()))
            .header("vary", "Accept-Encoding")
            .body(full(shown))
            .unwrap_or_else(|_| crate::reads::broken());
        Some((r, told))
    }
    #[allow(clippy::too_many_arguments)]
    async fn take(&self, db: &mut Client, uid: &str, ts: &str, nonce: &str, sig: &str, body: &[u8], e: &Event) -> Option<(i32, Vec<i32>)> {
        let tx = db.transaction().await.noted()?;
        tx.execute("SELECT set_config('app.scope', 'callback', true)", &[]).await.noted()?;
        let d = tx.query_opt("SELECT id, key_enc FROM sms_devices WHERE device_uid::text = $1 AND status = 'active'", &[&uid]).await.noted()??;
        let key = unseal(&d.try_get::<_, Option<String>>(1).noted()??)?;
        let bytes = |s: &str| (s.len() == 64).then(|| (0..32).map(|i| s.get(i * 2..i * 2 + 2).and_then(|h| u8::from_str_radix(h, 16).ok())).collect::<Option<Vec<u8>>>())?;
        let mut mac = Hmac::<Sha256>::new_from_slice(&bytes(&key)?).ok()?;
        mac.update(["POST", PATH, ts, nonce, &hexed(&Sha256::digest(body))].join("\n").as_bytes());
        // ভুল সইয়ের উত্তর ও লগ Node-এর
        (sig == sig.to_ascii_lowercase() && mac.verify_slice(&bytes(sig)?).is_ok()).then_some(())?;
        let out = store(&tx, d.try_get(0).noted()?, nonce, e).await?;
        tx.commit().await.noted()?;
        Some(out)
    }
    /// match.js afterSms
    async fn settle_sms(&self, db: &mut Client, record: i32, linked: Vec<i32>) -> Vec<Value> {
        let mut ids = linked.clone();
        if !ids.contains(&record) {
            ids.push(record);
        }
        let mut told = Vec::new();
        for id in &ids {
            if let Some((request, notice)) = self.pay_sms(db, *id).await {
                told.push(json!({ "kind": "smspaid", "request": request, "record": id, "notice": notice }));
            }
        }
        // মেটানো SMS আর ধরা পড়ে না; বাকিগুলোর ডিপোজিট থাকলে Node দেখে
        if told.len() < ids.len() {
            told.push(json!({ "kind": "sms", "linked": linked, "record": record }));
        }
        told
    }
    async fn pay_sms(&self, db: &mut Client, record: i32) -> Option<(i32, i32)> {
        let tx = db.transaction().await.noted()?;
        tx.execute("SELECT set_config('app.scope', 'callback', true)", &[]).await.noted()?;
        let r = tx
            .query_opt(
                "SELECT p.id FROM sms_records r JOIN payment_requests p ON p.type = 'deposit' AND p.method = r.provider AND p.trx_key = r.trx_key
                  WHERE r.id = $1 AND r.kind = 'in' AND r.status = 'unused' AND p.status = 'pending' LIMIT 1",
                &[&record],
            )
            .await
            .noted()??;
        let request: i32 = r.try_get(0).noted()?;
        let notice = credit(&tx, &self.business_tz, record, request).await?;
        tx.commit().await.noted()?;
        Some((request, notice))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain() {
        let x = |id, balance: Option<f64>, delta: f64, at| Link { id, known: balance.is_some(), delta, from: balance.unwrap_or(0.0) - delta, to: balance.unwrap_or(0.0), at, slack: 0.0 };
        let ids = |p: Vec<Link>| p.iter().map(|x| x.id).collect::<Vec<_>>();
        // উল্টো ক্রমে আসা
        assert_eq!(ids(longest(1000.0, &[x(1, Some(1800.0), 300.0, 5.0), x(2, Some(1500.0), 500.0, 5.0)], None, false)), [2, 1]);
        // মাঝেরটা নেই
        assert_eq!(ids(longest(1000.0, &[x(1, Some(1800.0), 300.0, 5.0)], None, false)), [0; 0]);
        // ব্যালেন্সহীন বিল, পরেরটা নিশ্চিত করে
        assert_eq!(ids(longest(1000.0, &[x(1, None, -200.0, 5.0), x(2, Some(900.0), 100.0, 6.0)], None, false)), [1, 2]);
        assert_eq!(ids(longest(1000.0, &[x(1, None, -200.0, 5.0)], None, false)), [0; 0]);
        // পুরনো সময়ের
        assert_eq!(ids(longest(1000.0, &[x(1, Some(1500.0), 500.0, 5.0)], Some(ORDER + 6.0), false)), [0; 0]);
    }
    #[test]
    fn words() {
        assert!(may_be_secret("Your bKash PIN is 1234") && may_be_secret("123456 is your code") && !may_be_secret("You have received Tk 5.00 from 01700000001."));
        assert_eq!((number("+8801711111111"), number("8801711111111"), number("01711111111"), number("8812")), ("01711111111", "01711111111", "01711111111", "8812"));
        assert_eq!((taka(150305.0), paisa_signed("-12.50"), paisa("1503.05")), ("1503.05".into(), -1250.0, Some(150305.0)));
    }
}
