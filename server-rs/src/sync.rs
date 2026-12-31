//! পেছনে চলা গেমের কাজ: অনিশ্চিত ট্রান্সফার মেটানো, খেলা শেষে টাকা ফেরানো, আর প্রোভাইডার থেকে বাজির রেকর্ড আনা
//! (workers/dbLiveBetSync.js, workers/dbGamingSync.js, services/recordEffects.js, services/dbGaming/esportsPull.js)।
use livo_core::{js, live_cards, money};
use serde_json::{json, Value};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use crate::db::{Db, Noted};
use crate::dbg::{self, big, cut, deep, form, list_of, Done, Oops};
use crate::dock;
use crate::news;
use crate::pg::{first, rows};
use crate::play::Vendor;
use crate::purse::{House, Purse};
use crate::seamless::digest;
use crate::session::now_ms;
use crate::vendor::{self, How};
use crate::web::Call;

static SITE: OnceLock<String> = OnceLock::new();
/// নিজের ঠিকানা, পেছনের কাজের জন্য
pub fn set_site(url: Option<&str>, production: bool) {
    SITE.set(url.unwrap_or(if production { "" } else { "http://localhost:3000" }).into()).ok();
}
pub fn site() -> &'static str {
    SITE.get().map_or("", String::as_str)
}

/// অ্যাডমিনের ঠিকানা: আলাদা ডোমেইন (ADMIN_HOST) থাকলে সেটা, মূল ডোমেইনে তখন অ্যাডমিন খোলে না
pub fn admin_site() -> String {
    crate::guard::admin_origin(&std::env::var("ADMIN_HOST").unwrap_or_default()).unwrap_or_else(|| site().into())
}

pub async fn vendor(pool: &Arc<Db>, id: &str) -> Result<Vendor, String> {
    let db = pool.get().await.ok_or("ডাটাবেস সংযোগ পাওয়া যায়নি")?;
    Vendor::read(&db, id, site()).await.ok_or_else(|| format!("{id}: কনফিগ পড়া যায়নি"))
}
async fn house(pool: &Arc<Db>, id: &str) -> Result<House, String> {
    match vendor(pool, id).await? {
        Vendor::House(h) => Ok(h),
        Vendor::Scorpio(_) => Err(id.into()),
    }
}
pub fn purse(pool: &Arc<Db>, h: House) -> Purse {
    Purse { db: pool.clone(), jobs: pool.clone(), house: Arc::new(h) }
}
fn lost(_: ()) -> String {
    "ডাটাবেস".into()
}

/// লাইভ ক্যাসিনোর ওয়ালেটে এতটা টাকা আছে, বা আছে কি না জানা যায়নি
pub async fn live_held(pool: &Arc<Db>, user: i32, least: f64) -> bool {
    match house(pool, "db-live").await {
        Ok(h) => purse(pool, h).still_has(user, least).await.unwrap_or(true),
        Err(_) => true,
    }
}
/// কোনো গেমের ওয়ালেটে টাকা থাকলে বা জানা না গেলে কারণটা (services/turnoverLowBalanceReset.js walletHoldReason)
pub async fn held(pool: &Arc<Db>, user: i32, least: f64) -> Option<&'static str> {
    if live_held(pool, user, least).await {
        return Some("live_casino_wallet");
    }
    let list = async {
        rows(
            &**pool.get().await?,
            "SELECT a.provider FROM dbg_accounts a WHERE a.user_id = $1 AND a.provider_created = true AND EXISTS (SELECT 1 FROM dbg_transfers t WHERE t.user_id = a.user_id AND t.provider = a.provider AND t.direction = 'in' AND t.status = 'success')",
            &[&user],
        )
        .await
    };
    let Some(list) = list.await else { return Some("dbg_wallet_unknown") };
    for a in list {
        let Ok(h) = house(pool, a["provider"].as_str().unwrap_or("")).await else { return Some("dbg_wallet_unknown") };
        if !h.moves() {
            continue;
        }
        match purse(pool, h).still_has(user, least).await {
            Ok(false) => {}
            Ok(true) => return Some("dbg_wallet"),
            Err(()) => return Some("dbg_wallet_unknown"),
        }
    }
    None
}

// ---------- অনিশ্চিত ট্রান্সফার ----------
#[derive(Default)]
struct Tally([usize; 6]);
const ENDS: [&str; 6] = ["checked", "success", "refunded", "failed", "unknown", "manual_review"];
impl Tally {
    fn add(&mut self, status: &str) {
        self.0[0] += 1;
        if let Some(i) = ENDS.iter().position(|e| *e == status) {
            self.0[i] += 1;
        }
    }
    fn text(&self) -> String {
        let [checked, rest @ ..] = &self.0;
        format!("checked {checked}: {}", ENDS[1..].iter().zip(rest).map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", "))
    }
}
pub async fn live_transfers(pool: &Arc<Db>) -> Result<String, String> {
    let h = house(pool, "db-live").await?;
    if !h.ready() {
        return Ok("Live casino কনফিগার করা নেই — কিছু করা হয়নি".into());
    }
    let p = purse(pool, h);
    let stale = std::env::var("LIVE_TRANSFER_STALE_PENDING_MS").ok().and_then(|v| v.trim().parse::<f64>().ok()).filter(|n| *n > 0.0).unwrap_or(120_000.0) / 1000.0;
    let list = {
        let db = pool.get().await.ok_or_else(|| lost(()))?;
        // মাঝপথে সার্ভার বন্ধ হলে উত্তর কেউ জানে না: ধরে নেওয়া নয়, যাচাই
        db.execute(
            "UPDATE live_wallet_transfers SET status = 'unknown', provider_code = 'STALE_PENDING', provider_message = 'in-flight request never completed', next_check_at = NOW(), updated_at = NOW() WHERE status = 'pending' AND updated_at < NOW() - make_interval(secs => $1)",
            &[&stale],
        )
        .await
        .noted();
        rows(&**db, "SELECT id FROM live_wallet_transfers WHERE status = 'unknown' AND (next_check_at IS NULL OR next_check_at <= NOW()) ORDER BY created_at ASC LIMIT 50", &[]).await.ok_or_else(|| lost(()))?
    };
    Ok(settle(&p, &list).await.text())
}
async fn settle(p: &Purse, list: &[Value]) -> Tally {
    let mut t = Tally::default();
    for id in list.iter().filter_map(|r| r["id"].as_str()?.parse().ok()) {
        match p.resolve(id, "worker").await {
            Ok(r) => t.add(r["status"].as_str().unwrap_or("")),
            Err(e) => {
                t.add("unknown");
                eprintln!("[{}] resolve {id}: {}", p.house.id(), e.line());
            }
        }
    }
    t
}
pub async fn gaming_transfers(pool: &Arc<Db>) -> Result<String, String> {
    let (mut all, mut any) = (Tally::default(), false);
    for id in dbg::IDS {
        let h = house(pool, id).await?;
        if !h.ready() {
            continue;
        }
        any = true;
        let list = {
            let db = pool.get().await.ok_or_else(|| lost(()))?;
            rows(
                &**db,
                "SELECT id FROM dbg_transfers WHERE provider = $1 AND (status = 'unknown' OR (status = 'pending' AND created_at < NOW() - INTERVAL '2 minutes')) AND (next_check_at IS NULL OR next_check_at <= NOW()) ORDER BY next_check_at NULLS FIRST LIMIT 50",
                &[&id],
            )
            .await
            .ok_or_else(|| lost(()))?
        };
        let t = settle(&purse(pool, h), &list).await;
        for (a, b) in all.0.iter_mut().zip(t.0) {
            *a += b;
        }
    }
    Ok(if any { all.text() } else { "DB Gaming প্রোভাইডার কনফিগার করা নেই — কিছু করা হয়নি".into() })
}
/// সাইটে ফেরা ইউজারদের টাকা; এক রানে ২০ জন, এক মিনিট পর্যন্ত
pub async fn returns(pool: &Arc<Db>) -> Result<String, String> {
    let list = {
        let db = pool.get().await.ok_or_else(|| lost(()))?;
        rows(&**db, "SELECT user_id, provider FROM game_balance_returns WHERE arrived_at > NOW() - INTERVAL '7 days' AND next_check_at <= NOW() ORDER BY next_check_at LIMIT 20", &[]).await.ok_or_else(|| lost(()))?
    };
    let mut out: Vec<(String, usize)> = Vec::new();
    let until = tokio::time::Instant::now() + Duration::from_secs(60);
    for r in list {
        if tokio::time::Instant::now() > until {
            break;
        }
        let (Some(user), Some(id)) = (r["user_id"].as_i64(), r["provider"].as_str()) else { continue };
        let Ok(h) = house(pool, id).await else { continue };
        let state = purse(pool, h).bring_back(user as i32).await["state"].as_str().unwrap_or("").to_string();
        match out.iter_mut().find(|(s, _)| *s == state) {
            Some((_, n)) => *n += 1,
            None => out.push((state, 1)),
        }
    }
    Ok(if out.is_empty() { "কিছু বাকি নেই".into() } else { out.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", ") })
}

// ---------- সময় ----------
fn minutes(zone: &str) -> i64 {
    let digits = zone.get(1..).map(|z| z.replace(':', "")).filter(|z| z.len() == 4).and_then(|z| z.parse::<i64>().ok());
    digits.map_or(480, |n| (n / 100 * 60 + n % 100) * if zone.starts_with('-') { -1 } else { 1 })
}
/// মিলিসেকেন্ড → "yyyy-MM-dd HH:mm:ss", প্রোভাইডারের সময়ে
pub fn clock(ms: f64, zone: &str) -> String {
    crate::admin::js_date(ms as i64 + minutes(zone) * 60_000)[..19].replace('T', " ")
}
/// প্রোভাইডারের লেখা সময় → মিলিসেকেন্ড। zone: লেখায় না থাকলে
pub fn moment(v: &Value, zone: &str) -> Option<f64> {
    let s = js::trim(&js::string(v)).to_string();
    if v.is_null() || s.is_empty() {
        return None;
    }
    if s.len() <= 13 && s.bytes().all(|b| b.is_ascii_digit()) {
        let n: f64 = s.parse().ok()?;
        return (n > 0.0).then_some(if n < 1e12 { n * 1000.0 } else { n });
    }
    let b = s.as_bytes();
    let n = |a: usize, z: usize| s.get(a..z)?.parse::<i64>().ok();
    (b.len() >= 19 && b[4] == b'-' && b[7] == b'-' && matches!(b[10], b' ' | b'T') && b[13] == b':' && b[16] == b':').then_some(())?;
    let (y, m, d, h, i, sec) = (n(0, 4)?, n(5, 7)?, n(8, 10)?, n(11, 13)?, n(14, 16)?, n(17, 19)?);
    ((1..=12).contains(&m) && (1..=31).contains(&d) && h < 24 && i < 60 && sec < 60).then_some(())?;
    // ১ মার্চ থেকে বছর ধরে দিন গোনা
    let (yy, mm) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
    let days = yy * 365 + yy.div_euclid(4) - yy.div_euclid(100) + yy.div_euclid(400) + (mm * 153 + 2) / 5 + d - 1 - 719_468;
    let mut rest = &s[19..];
    let mut part = 0.0;
    if let Some(r) = rest.strip_prefix('.') {
        let digits = r.bytes().take_while(u8::is_ascii_digit).count();
        part = (format!("0.{}", &r[..digits]).parse::<f64>().ok()? * 1000.0).floor();
        rest = &r[digits..];
    }
    let zone = match rest {
        "" => zone,
        "Z" | "z" => "+00:00",
        z => z,
    };
    Some((days * 86_400 + h * 3600 + i * 60 + sec - minutes(zone) * 60) as f64 * 1000.0 + part)
}

/// এক জানালার সব পাতা; পাতার সীমা পেরোলে বাকিগুলো না হারিয়ে জানালা অর্ধেক। যে পর্যন্ত সত্যিই আনা হয়েছে
async fn window(start: f64, end: f64, overlap: f64, mut all: impl AsyncFnMut(f64) -> Done<bool>) -> Done<f64> {
    let mut until = end;
    while !all(until).await? {
        let half = ((until - start) / 2.0).floor();
        if half <= overlap * 1.5 {
            return Err(Oops::User(0, "SYNC_OVERFLOW", "too many records in one window".into()));
        }
        until = start + half;
    }
    Ok(until)
}

// ---------- বাজির রেকর্ড ----------
/// একটা বাজি, আমাদের খাতার ঘরে; টাকা BDT-তে
#[derive(Debug, PartialEq, Default)]
struct Bet {
    id: String,
    login: Option<String>,
    game: Option<String>,
    bet: Option<f64>,
    valid: Option<f64>,
    payout: Option<f64>,
    net: Option<f64>,
    status: Option<String>,
    settled: bool,
    void: bool,
    at: Option<f64>,
    done: Option<f64>,
    raw: Value,
}
fn cash(n: Option<f64>) -> Option<String> {
    n.map(js::num_str)
}
fn number(v: &Value) -> Option<f64> {
    let s = js::string(v);
    (!v.is_null() && !s.is_empty()).then(|| js::number(&s)).filter(|n| n.is_finite())
}
fn some(v: Value, most: usize) -> Option<String> {
    (!v.is_null()).then(|| cut(&js::string(&v), most))
}
/// সাধারণ আকার (Panda Sports)
fn general(rec: &Value, c: &dbg::Config) -> Option<Bet> {
    let own = c.fields.iter().find(|(k, _)| *k == "account").map_or("userName", |(_, v)| v.as_str());
    let id = some(deep(rec, &["orderId", "betId", "orderNo", "betOrderNo", "billNo", "id"]), 100)?;
    let bet = number(&deep(rec, &["betAmount", "betMoney", "stake", "amount", "orderAmount"]));
    let valid = number(&deep(rec, &["validBetAmount", "validAmount", "validBet", "effectiveBet", "effectiveAmount", "validOrderAmount"]));
    let mut payout = number(&deep(rec, &["payoutAmount", "payout", "winAmount", "prize", "returnAmount", "settleAmount"]));
    let mut net = number(&deep(rec, &["netAmount", "winLoss", "winLose", "netWin", "profit", "profitAmount"]));
    if let (None, Some(p), Some(b)) = (net, payout, bet) {
        net = Some(p - b);
    }
    if let (None, Some(n), Some(b)) = (payout, net, bet) {
        payout = Some(b + n);
    }
    let status = some(deep(rec, &["betStatus", "settleStatus", "orderStatus", "status"]), 1000).unwrap_or_default().to_lowercase();
    let has = |l: &[String]| l.iter().any(|s| s.to_lowercase() == status);
    let void = has(&c.sync.void);
    // Math.round, শূন্যের নিচেও উপরের দিকে
    let taka = |v: Option<f64>| v.map(|v| ((if c.rate == 1.0 { v } else { v / c.rate }) * 100.0 + 0.5).floor() / 100.0);
    Some(Bet {
        id,
        login: some(deep(rec, &[own, "userName", "username", "loginName", "playerName", "account", "memberName"]), 50),
        game: some(deep(rec, &["gameId", "gameCode", "gameType", "gameName"]), 100),
        bet: taka(bet),
        valid: taka(valid.or(bet)),
        payout: taka(payout),
        net: taka(net),
        settled: void || has(&c.sync.settled),
        void,
        status: Some(cut(&status, 30)).filter(|s| !s.is_empty()),
        at: moment(&deep(rec, &["betTime", "createTime", "createdAt", "orderTime"]), &c.sync.zone),
        done: moment(&deep(rec, &["settleTime", "updateTime", "settledAt", "payoutTime"]), &c.sync.zone),
        raw: rec.clone(),
    })
}
/// DB eSports-এর নিজের আকার; ticket: Hero Summoning
fn esports(rec: &Value, ticket: bool) -> Option<Bet> {
    let id = some(rec[if ticket { "order_id" } else { "id" }].clone(), 1000)?;
    let status = some(rec["bet_status"].clone(), 100).unwrap_or_default();
    let (bet, payout) = (number(&rec["bet_amount"]), number(&rec["win_amount"]));
    let void = matches!(status.as_str(), "4" | "7");
    let r2 = |n: Option<f64>| n.map(|n| money::money_round2(n));
    let time = |k: &str| moment(&rec[k], "+00:00");
    Some(Bet {
        id: cut(&format!("{}{id}", if ticket { "t:" } else { "" }), 100),
        login: some(rec["member_account"].clone(), 50).filter(|s| !s.is_empty()),
        game: some(rec["game_id"].clone(), 100),
        bet: r2(bet),
        // ড্র হলে বাজি ফেরত আসে, টার্নওভার নেই
        valid: if void || status == "10" { Some(0.0) } else { r2(bet) },
        payout: r2(payout),
        net: bet.zip(payout).map(|(b, p)| money::money_round2(p - b)),
        settled: matches!(status.as_str(), "4" | "5" | "6" | "7" | "8" | "9" | "10"),
        void,
        status: Some(status).filter(|s| !s.is_empty()),
        at: time("bet_time"),
        done: time("settle_time").or_else(|| time("update_time")),
        raw: rec.clone(),
    })
}
/// DB Slots; টাকা পয়সায়
fn slots(rec: &Value) -> Option<Bet> {
    let id = some(rec["bi"].clone(), 100)?;
    let taka = |k: &str| number(&rec[k]).map(|n| (n + 0.5).floor() / 100.0);
    let (bet, net) = (taka("tb"), taka("mw"));
    let void = js::string(&rec["brt"]) == "4";
    let time = |k: &str| number(&rec[k]).filter(|n| *n > 0.0).map(|n| n * 1000.0);
    Some(Bet {
        id,
        login: some(rec["mmi"].clone(), 50).filter(|s| !s.is_empty()),
        game: some(rec["gi"].clone(), 100),
        bet,
        valid: if void { Some(0.0) } else { taka("bc") },
        payout: bet.zip(net).map(|(b, n)| ((b + n) * 100.0 + 0.5).floor() / 100.0),
        net,
        status: some(rec["brt"].clone(), 30),
        settled: true,
        void,
        at: time("st").or_else(|| time("bt")),
        done: time("et").or_else(|| time("bt")),
        raw: rec.clone(),
    })
}
const TIME: &str = "to_timestamp({}::float8 / 1000)";
fn at(n: usize) -> String {
    TIME.replace("{}", &format!("${n}"))
}
/// (নতুন, বদলানো)
async fn keep(pool: &Db, provider: &str, list: &[Bet]) -> Done<(usize, usize)> {
    let db = pool.get().await.ok_or(Oops::Db)?;
    let (mut new, mut old) = (0, 0);
    let sql = format!(
        "INSERT INTO dbg_bet_records (provider, bet_id, user_id, login_name, game_id, bet_amount, valid_bet_amount, payout_amount, net_amount, status, is_settled, is_void, bet_time, settle_time, raw)
         VALUES ($1::varchar, $2, (SELECT user_id FROM dbg_accounts WHERE provider = $1::varchar AND login_name = $3::varchar), $3::varchar, $4, $5::text::numeric, $6::text::numeric, $7::text::numeric, $8::text::numeric, $9, $10, $11, {}, {}, $14)
         ON CONFLICT (provider, bet_id) DO UPDATE SET user_id = COALESCE(dbg_bet_records.user_id, EXCLUDED.user_id), valid_bet_amount = EXCLUDED.valid_bet_amount, payout_amount = EXCLUDED.payout_amount, net_amount = EXCLUDED.net_amount,
           status = EXCLUDED.status, is_settled = EXCLUDED.is_settled OR dbg_bet_records.is_settled, is_void = EXCLUDED.is_void, settle_time = EXCLUDED.settle_time, raw = EXCLUDED.raw, updated_at = NOW()
         WHERE dbg_bet_records.raw IS DISTINCT FROM EXCLUDED.raw OR dbg_bet_records.user_id IS NULL RETURNING (xmax = 0) AS inserted",
        at(12),
        at(13)
    );
    for b in list {
        let r = db
            .query_opt(&sql, &[&provider, &b.id, &b.login, &b.game, &cash(b.bet), &cash(b.valid), &cash(b.payout), &cash(b.net), &b.status, &b.settled, &b.void, &b.at, &b.done, &b.raw])
            .await
            .noted()
            .ok_or(Oops::Db)?;
        match r.map(|r| r.try_get::<_, bool>(0)) {
            Some(Ok(true)) => new += 1,
            Some(_) => old += 1,
            None => {}
        }
    }
    Ok((new, old))
}
/// কোথা পর্যন্ত আনা হয়েছে
async fn cursor(pool: &Db, table: &str, column: &str, key: &str) -> Done<Option<f64>> {
    let db = pool.get().await.ok_or(Oops::Db)?;
    Ok(first(&**db, &format!("SELECT cursor_time FROM {table} WHERE {column} = $1"), &[&key]).await.ok_or(Oops::Db)?["cursor_time"]["$d"].as_f64())
}
async fn mark(pool: &Db, table: &str, column: &str, key: &str, to: Option<f64>, status: &str, message: &str) {
    let Some(db) = pool.get().await else { return };
    let updated = if table == "live_sync_state" { ", updated_at = NOW()" } else { "" };
    db.execute(
        &format!("INSERT INTO {table} AS s ({column}, cursor_time, last_run_at, last_status, last_message) VALUES ($1, {0}, NOW(), $3, $4) ON CONFLICT ({column}) DO UPDATE SET cursor_time = COALESCE(EXCLUDED.cursor_time, s.cursor_time), last_run_at = NOW(), last_status = $3, last_message = $4{updated}", at(2)),
        &[&key, &to, &status, &cut(message, 500)],
    )
    .await
    .noted();
}
fn fault(e: &Oops) -> String {
    match e {
        Oops::Api(r) => js::trim(&format!("{} {}", r.code, r.said.as_deref().unwrap_or(""))).into(),
        e => e.line(),
    }
}

/// একটা প্রোভাইডার; ফল যেভাবে রিপোর্টে যায়
struct Pulled {
    fetched: usize,
    new: usize,
    skipped: Option<&'static str>,
    error: Option<String>,
}
async fn gaming_bets(pool: &Arc<Db>, c: &dbg::Config) -> Pulled {
    let mut out = Pulled { fetched: 0, new: 0, skipped: None, error: None };
    let (id, now, s) = (c.def.id, now_ms(), &c.sync);
    if !s.on || c.path("betRecords").is_empty() {
        out.skipped = Some("disabled");
        return out;
    }
    if id == "db-esports" && c.sign_mode == "md5-sorted-inline" {
        // শেষ সময় এখন থেকে অন্তত ৫ মিনিট আগের, জানালা ৩০ মিনিট পর্যন্ত, ৯০ দিনের বেশি পুরনো নয়
        let (lag, most, size) = (s.lag_ms.max(330_000.0), s.window_ms.min(1_800_000.0), s.size.clamp(1000.0, 10_000.0));
        for ticket in [false, true] {
            let key = if ticket { format!("{id}:ticket") } else { id.into() };
            let work = async {
                let start = cursor(pool, "dbg_sync_state", "provider", &key).await?.map_or(now - s.first_ms, |t| t - s.overlap_ms).max(now - 89.0 * 86_400_000.0);
                let end = (start + most).min(now - lag);
                if end <= start {
                    return Ok(None);
                }
                window(start, end, s.overlap_ms, async |until| {
                    let mut last = "0".to_string();
                    for _ in 0..s.pages as usize {
                        let (list, next) = esports_page(pool, c, ticket, start, until, &last, size).await?;
                        let bets: Vec<Bet> = list.iter().filter_map(|r| esports(r, ticket)).collect();
                        out.fetched += list.len();
                        out.new += keep(pool, id, &bets).await?.0;
                        if (list.len() as f64) < size || next == "0" || next == last {
                            return Ok(true);
                        }
                        last = next;
                        tokio::time::sleep(Duration::from_secs(1)).await;
                    }
                    Ok(false)
                })
                .await
                .map(Some)
            };
            match work.await {
                Ok(None) => {}
                Ok(Some(to)) => mark(pool, "dbg_sync_state", "provider", &key, Some(to), "ok", if ticket { "tickets: ok" } else { "bets: ok" }).await,
                Err(e) => {
                    mark(pool, "dbg_sync_state", "provider", &key, None, "error", &fault(&e)).await;
                    out.error = Some(e.code().to_string()).filter(|c| !c.is_empty()).or_else(|| Some(e.line()));
                }
            }
        }
        return out;
    }
    let slot = c.slots();
    let work = async {
        let kept = cursor(pool, "dbg_sync_state", "provider", id).await?;
        let mut start = kept.map_or(now - s.first_ms, |t| t - s.overlap_ms);
        let mut end;
        let size = if slot { s.size.clamp(1000.0, 10_000.0) } else { s.size };
        if slot {
            // জানালা বেইজিং-এর দিনের সীমা পেরোয় না, এক মাসের বেশি পুরনো নয়
            const DAY: f64 = 86_400_000.0;
            const BEIJING: f64 = 28_800_000.0;
            start = start.max(now - 29.0 * DAY);
            let midnight = |t: f64| (((t + BEIJING) / DAY).floor() + 1.0) * DAY - BEIJING;
            let close = |t: f64| (t + s.window_ms.min(1_800_000.0)).min(now - s.lag_ms).min(midnight(t) - 1000.0);
            end = close(start);
            // মধ্যরাতের ঠিক আগে থাকলে একই জানালা বারবার ঘুরত: তখন পরের দিন থেকে
            if kept.is_some_and(|k| end <= k) {
                start = midnight(start);
                end = close(start);
            }
        } else {
            end = (start + s.window_ms).min(now - s.lag_ms);
        }
        if end <= start {
            return Ok(None);
        }
        window(start, end, s.overlap_ms, async |until| {
            for page in 1..=s.pages as usize {
                let (list, bets): (Vec<Value>, Vec<Bet>) = if slot {
                    let body = json!({ "beginTime": (start / 1000.0).floor() as i64, "endTime": (until / 1000.0).floor() as i64, "pageNum": page, "pageSize": js::num(size), "lang": "EN" });
                    let d = c.slots_call(pool, "betRecords", "/queryGameOrders", Some(body), true).await?;
                    let l = d["list"].as_array().cloned().unwrap_or_default();
                    let b = l.iter().filter_map(slots).collect();
                    (l, b)
                } else {
                    let time = |t: f64| match s.time.as_str() {
                        "ms" => json!(t as i64),
                        "s" => json!((t / 1000.0).floor() as i64),
                        _ => clock(t, &s.zone).into(),
                    };
                    let (d, _) = c.call(pool, "betRecords", &[("startTime", time(start)), ("endTime", time(until)), ("page", page.into()), ("pageSize", js::num(size))]).await?;
                    let l = list_of(&d);
                    let b = l.iter().filter_map(|r| general(r, c)).collect();
                    (l, b)
                };
                out.fetched += list.len();
                out.new += keep(pool, id, &bets).await?.0;
                if (list.len() as f64) < size {
                    return Ok(true);
                }
                tokio::time::sleep(Duration::from_secs(if slot { 2 } else { 1 })).await;
            }
            Ok(false)
        })
        .await
        .map(Some)
    };
    match work.await {
        Ok(None) => out.skipped = Some("window_not_ready"),
        Ok(Some(to)) => mark(pool, "dbg_sync_state", "provider", id, Some(to), "ok", &format!("{} records", out.fetched)).await,
        Err(e) => {
            mark(pool, "dbg_sync_state", "provider", id, None, "error", &fault(&e)).await;
            out.error = Some(e.code().to_string()).filter(|c| !c.is_empty()).or_else(|| Some(e.line()));
        }
    }
    out
}
/// DB eSports-এর নিজের পাতা: চলে last_order_id ধরে, সইয়ের ভেতরে এলোমেলো অক্ষর
async fn esports_page(pool: &Arc<Db>, c: &dbg::Config, ticket: bool, start: f64, until: f64, last: &str, size: f64) -> Done<(Vec<Value>, String)> {
    let (path, field) = if ticket { ("/pull/ticketOrder/query", "ticketOrder") } else { ("/v2/pull/order/queryScroll", "bet") };
    let mut p = vec![
        ("merchant", c.merchant.clone()), ("query_type", "1".into()), ("start_time", ((start / 1000.0).floor() as i64).to_string()), ("end_time", ((until / 1000.0).floor() as i64).to_string()), ("last_order_id", last.into()), ("page_size", js::num_str(size)),
        ("agency", "false".into()), ("currency_code", "0".into()),
    ];
    let mut sorted = p.clone();
    sorted.push(("key", c.secret.clone()));
    sorted.sort();
    let hex = digest(&sorted.iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("&"));
    p.push(("sign", dbg::noisy(&hex).ok_or(Oops::Db)?));
    let url = format!("{}{path}?{}", c.data, p.iter().map(|(k, v)| format!("{k}={}", form(v))).collect::<Vec<_>>().join("&"));
    let name = format!("casino:{}:records", c.def.id);
    let bad = |code: &str| Oops::Api(dbg::Refusal { code: code.into(), op: "betRecords", uncertain: false, said: Some(code.into()), full: code.into(), response: Value::Null, moved: Value::Null });
    let (status, body) = vendor::call(pool, How { name: &name, breaker: true, wait_ms: c.wait_ms }, Call { method: "GET", url, headers: vec![("accept", "application/json".into())], body: None })
        .await
        .map_err(|f| Oops::Api(dbg::Refusal { code: f.code.into(), op: "betRecords", uncertain: false, said: Some(f.text.clone()), full: f.text, response: Value::Null, moved: Value::Null }))?;
    if !(200..300).contains(&status) {
        return Err(bad(&format!("HTTP_{status}")));
    }
    let v = big(&String::from_utf8_lossy(&body)).ok_or_else(|| bad("BAD_RESPONSE"))?;
    let ok = js::string(if v["status"].is_null() { &v["state"] } else { &v["status"] }) == "true";
    if !ok {
        return Err(bad(&some(v["data"].clone(), 200).filter(|d| !d.is_empty()).unwrap_or_else(|| "failed".into())));
    }
    Ok((v[field].as_array().cloned().unwrap_or_default(), if v["lastOrderID"].is_null() { "0".into() } else { js::string(&v["lastOrderID"]) }))
}
pub async fn gaming(pool: &Arc<Db>) -> Result<String, String> {
    let mut said = Vec::new();
    for id in dbg::IDS {
        let h = house(pool, id).await?;
        let House::Dbg(c) = &h else { continue };
        if !c.ready() {
            continue;
        }
        let r = gaming_bets(pool, c).await;
        said.push(match (&r.error, r.skipped) {
            (Some(e), _) => {
                news::game("bet_sync_failed", id, json!({ "error": e }));
                format!("{id}: error {e}")
            }
            (None, Some(why)) => format!("{id}: {why}"),
            _ => format!("{id}: {} records ({} new)", r.fetched, r.new),
        });
    }
    if said.is_empty() {
        return Ok("DB Gaming প্রোভাইডার কনফিগার করা নেই — কিছু করা হয়নি".into());
    }
    let n = effects(pool, false, None).await?;
    Ok(format!("{}; effects {n}", said.join("; ")))
}

// ---------- DB Live ----------
fn pick(v: &Value, names: &[&str]) -> Value {
    names.iter().map(|k| &v[*k]).find(|v| !v.is_null() && **v != "").cloned().unwrap_or_default()
}
fn words(k: &str, usual: &str) -> Vec<String> {
    dbg::csv(&std::env::var(k).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| usual.into()))
}
fn or(k: &str, usual: f64) -> f64 {
    std::env::var(k).ok().map(|v| js::number(&v)).filter(|n| n.is_finite() && *n > 0.0).unwrap_or(usual)
}
/// একটা রেকর্ড live_bet_records-এর ঘরে; নতুন, বদলানো, না আগের মতোই
pub async fn keep_live(pool: &Db, c: &dock::Config, rec: &Value, settled: bool) -> Done<Option<(String, &'static str)>> {
    let (id, login) = (pick(rec, &["id", "betId", "orderId", "betOrderNo", "orderNo"]), pick(rec, &["loginName", "playerName", "userName", "account", "memberName"]));
    if !js::truthy(&id) || !js::truthy(&login) {
        return Ok(None);
    }
    let (id, login) = (js::string(&id), js::string(&login));
    // প্রোভাইডারের টাকা → BDT; ঋণাত্মকেও একই গোল
    let taka = |v: Value| {
        let n = number(&v).map_or(0.0, |n| (n * 100.0 + 0.5).floor() / 100.0);
        if n < 0.0 { -c.from_provider(-n) } else { c.from_provider(n) }
    };
    let status = pick(rec, &["betStatus", "status", "settleStatus"]);
    let time = |names: &[&str]| moment(&pick(rec, names), &c.zone);
    let mut done = time(&["netAt", "settleTime", "payoutTime", "settledAt", "payTime"]);
    let is = |v: &Value, list: Vec<String>| !v.is_null() && list.contains(&js::string(v));
    let void = is(&status, words("LIVE_BET_VOID_STATUSES", "2")) || is(&pick(rec, &["betFlag"]), words("LIVE_BET_VOID_FLAGS", "1,2"));
    let mut over = !void && (is(&status, words("LIVE_BET_SETTLED_STATUSES", "1")) || done.is_some());
    if settled {
        over = !void;
        done = done.or_else(|| Some(now_ms()));
    }
    let (kind_id, kind_name) = (some(pick(rec, &["gameTypeId", "gameType", "gameId"]), 50), some(pick(rec, &["gameTypeName", "gameName", "gameTypeNameEn"]), 100));
    let cards = some(pick(rec, &["cardInfo", "judgeResult", "gameResult", "result"]), 100_000);
    let kind = live_cards::resolve_game_kind(&json!({ "gameTypeId": kind_id, "gameTypeName": kind_name.as_deref().unwrap_or(""), "overrides": std::env::var("LIVE_GAME_TYPE_MAP").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "{}".into()) }));
    let parsed = match (&cards, kind.as_str()) {
        (Some(raw), Some(k)) if js::trim(raw).is_empty() => Some(json!({ "kind": k, "raw": raw, "empty": true })),
        (Some(raw), Some(k)) => {
            let patterns = if js::truthy(&rec["patterns"]) { &rec["patterns"] } else { &rec["cardPattern"] };
            Some(live_cards::parse_result(&json!({ "kind": k, "raw": raw, "extra": { "blackjackResultMap": rec["blackjackResultMap"], "patterns": patterns, "text": rec["addstr1"], "points": rec["addstr2"] } })))
        }
        _ => None,
    };
    let (bet, net) = (taka(pick(rec, &["betAmount", "bet", "amount"])), taka(pick(rec, &["netAmount", "winLoss", "winOrLoss", "profit"])));
    let or_else = |names: &[&str], usual: f64| Some(pick(rec, names)).filter(|v| !v.is_null()).map_or(usual, taka);
    let valid = or_else(&["validBetAmount", "validAmount", "validBet"], bet);
    let payout = or_else(&["payAmount", "payoutAmount", "winAmount", "payout"], if over { ((bet + net) * 100.0 + 0.5).floor() / 100.0 } else { 0.0 });
    let (table, round, point) = (some(pick(rec, &["tableCode", "tableId", "tableName"]), 50), some(pick(rec, &["roundNo", "round", "gameRoundId", "roundId"]), 64), some(pick(rec, &["betPointName", "betPointId", "playType", "betType"]), 100));
    let placed = time(&["createdAt", "betTime", "createTime", "betAt"]);
    let db = pool.get().await.ok_or(Oops::Db)?;
    // আগে গোল হয়ে যাওয়া আইডিতে জমা একই বাজি আসল আইডিতে আনা, যাতে দুবার না গোনা হয়
    if id.len() >= 16 && id.bytes().all(|b| b.is_ascii_digit()) {
        let rounded = js::num_str(js::number(&id));
        if rounded != id {
            db.execute(
                &format!(
                    "UPDATE live_bet_records SET bet_id = $1, updated_at = NOW() WHERE bet_id = $2 AND LOWER(login_name) = LOWER($3) AND round_no IS NOT DISTINCT FROM $4 AND bet_point IS NOT DISTINCT FROM $5 AND bet_time IS NOT DISTINCT FROM {}
                        AND NOT EXISTS (SELECT 1 FROM live_bet_records x WHERE x.bet_id = $1)",
                    at(6)
                ),
                &[&id, &rounded, &login, &round, &point, &placed],
            )
            .await
            .noted()
            .ok_or(Oops::Db)?;
        }
    }
    let r = db
        .query_opt(
            &format!(
                "INSERT INTO live_bet_records (bet_id, user_id, login_name, game_type_id, game_type_name, game_kind, table_code, round_no, bet_point, bet_amount, valid_bet_amount, net_amount, payout_amount, currency, bet_status, is_settled, is_void, card_info, parsed_result, bet_time, settle_time, raw)
                 VALUES ($1, (SELECT user_id FROM live_casino_accounts WHERE LOWER(login_name) = LOWER($2) LIMIT 1), $2, $3, $4, $5, $6, $7, $8, $9::text::numeric, $10::text::numeric, $11::text::numeric, $12::text::numeric, $13, $14, $15, $16, $17, $18, {}, {}, $21)
                 ON CONFLICT (bet_id) DO UPDATE SET user_id = COALESCE(live_bet_records.user_id, EXCLUDED.user_id), game_kind = EXCLUDED.game_kind, bet_amount = EXCLUDED.bet_amount, valid_bet_amount = EXCLUDED.valid_bet_amount, net_amount = EXCLUDED.net_amount,
                   payout_amount = EXCLUDED.payout_amount, bet_status = EXCLUDED.bet_status, is_settled = EXCLUDED.is_settled, is_void = EXCLUDED.is_void, card_info = EXCLUDED.card_info, parsed_result = EXCLUDED.parsed_result, settle_time = EXCLUDED.settle_time, raw = EXCLUDED.raw, updated_at = NOW()
                 WHERE live_bet_records.raw IS DISTINCT FROM EXCLUDED.raw RETURNING (xmax = 0) AS inserted",
                at(19),
                at(20)
            ),
            &[
                &id, &login, &kind_id, &kind_name, &kind.as_str(), &table, &round, &point, &js::num_str(bet), &js::num_str(valid), &js::num_str(net), &js::num_str(payout), &some(pick(rec, &["currency"]), 10), &some(status, 20), &over, &void, &cards, &parsed, &placed, &done, rec,
            ],
        )
        .await
        .noted()
        .ok_or(Oops::Db)?;
    Ok(Some((id, match r.map(|r| r.try_get::<_, bool>(0)) {
        None => "unchanged",
        Some(Ok(true)) => "new",
        Some(_) => "changed",
    })))
}
pub async fn live(pool: &Arc<Db>) -> Result<String, String> {
    let h = house(pool, "db-live").await?;
    let House::Live(c) = &h else { return Err(lost(())) };
    if !c.ready() {
        return Ok("Live casino কনফিগার করা নেই — কিছু করা হয়নি".into());
    }
    let key = "bet_history";
    let (overlap, lag, most) = (or("LIVE_SYNC_OVERLAP_MS", 40_000.0), or("LIVE_SYNC_LAG_MS", 40_000.0), or("LIVE_SYNC_MAX_WINDOW_MS", 1_800_000.0).min(1_800_000.0));
    let (first_ms, pages) = (or("LIVE_SYNC_INITIAL_LOOKBACK_MS", 3_600_000.0), or("LIVE_SYNC_MAX_PAGES", 50.0) as usize);
    // ১০ সেকেন্ডে সর্বোচ্চ ৪টা অনুরোধ
    let gap = std::env::var("LIVE_SYNC_PAGE_DELAY_MS").ok().filter(|v| !v.is_empty()).map(|v| js::number(&v)).filter(|n| n.is_finite()).unwrap_or(2600.0);
    let now = now_ms();
    let (mut fetched, mut new, mut changed, mut last) = (0, 0, 0, 0);
    let work = async {
        let start = cursor(pool, "live_sync_state", "key", key).await?.unwrap_or(now - first_ms) - overlap;
        let end = (now - lag).min(start + most);
        if end <= start {
            return Ok(None);
        }
        window(start, end, overlap, async |until| {
            for page in 1..=pages {
                if page > 1 && gap > 0.0 {
                    tokio::time::sleep(Duration::from_millis(gap as u64)).await;
                }
                let (d, _) = c.call(pool, "betHistoryRecord", &[("startTime", clock(start, &c.zone).into()), ("endTime", clock(until, &c.zone).into()), ("pageIndex", page.into())]).await?;
                let list = d.as_array().or_else(|| ["record", "records", "list", "rows", "data", "betList"].iter().find_map(|k| Some(&d[*k]).filter(|v| js::truthy(v)))?.as_array()).cloned().unwrap_or_default();
                let total = ["totalPage", "totalPages", "pages", "pageCount"].iter().map(|k| &d[*k]).find(|v| js::truthy(v)).and_then(number).unwrap_or(0.0);
                last = page;
                for rec in &list {
                    if let Some((_, how)) = keep_live(pool, c, rec, false).await? {
                        fetched += 1;
                        new += usize::from(how == "new");
                        changed += usize::from(how == "changed");
                    }
                }
                if list.is_empty() || (total > 0.0 && page as f64 >= total) {
                    return Ok(true);
                }
            }
            Ok(false)
        })
        .await
        .map(Some)
    };
    match work.await {
        Ok(None) => Ok(format!("sync window not ready yet; effects applied to {}", effects(pool, true, None).await?)),
        Ok(Some(to)) => {
            mark(pool, "live_sync_state", "key", key, Some(to), "success", &format!("{fetched} records ({new} new, {changed} updated)")).await;
            Ok(format!("{fetched} records ({new} new, {changed} updated) in {last} page(s); effects applied to {}", effects(pool, true, None).await?))
        }
        Err(e) => {
            // চিহ্ন এগোয় না: পরের বার একই জানালা
            let text = match &e {
                Oops::Api(r) => r.full.clone(),
                e => e.line(),
            };
            mark(pool, "live_sync_state", "key", key, None, "error", &format!("{} {text}", e.code())).await;
            Err(text)
        }
    }
}

// ---------- মেটা বাজির টার্নওভার, VIP, ক্যাশব্যাক: ঠিক একবার ----------
/// চিহ্ন আর কিউ একই ট্রানজ্যাকশনে, তাই একটা হয়ে অন্যটা বাদ পড়ে না। only: শুধু এই বাজি
pub async fn effects(pool: &Db, live: bool, only: Option<&str>) -> Result<usize, String> {
    let table = if live { "live_bet_records" } else { "dbg_bet_records" };
    let base = |b: &Value| {
        let (user, id) = (b["user_id"].clone(), b["bet_id"].as_str().unwrap_or(""));
        if live { json!({ "userId": user, "provider": "live", "providerTxId": format!("live:{id}"), "category": "live" }) } else { json!({ "userId": user, "provider": b["provider"], "providerTxId": format!("{}:{id}", b["provider"].as_str().unwrap_or("")), "gameId": b["game_id"], "category": "casino" }) }
    };
    let tries = std::env::var("QUEUE_MAX_ATTEMPTS").ok().and_then(|v| v.trim().parse::<i32>().ok()).filter(|n| *n > 0).unwrap_or(3);
    let taka = |v: &Value| js::number(&js::string(v));
    let mut db = pool.get().await.ok_or_else(|| lost(()))?;
    let due = rows(&**db, &format!("SELECT * FROM {table} WHERE is_settled = true AND effects_applied_at IS NULL AND user_id IS NOT NULL AND ($1::text IS NULL OR bet_id = $1) ORDER BY id ASC LIMIT 200"), &[&only]).await.ok_or_else(|| lost(()))?;
    let mut applied = 0;
    for b in &due {
        let Some(id) = b["id"].as_str().and_then(|i| i.parse::<i64>().ok()) else { continue };
        let done = async {
            let tx = db.transaction().await.noted()?;
            if tx.execute(&format!("UPDATE {table} SET effects_applied_at = NOW() WHERE id = $1 AND effects_applied_at IS NULL"), &[&id]).await.noted()? == 0 {
                return Some(false);
            }
            let amount = taka(&b["valid_bet_amount"]);
            let counts = b["is_void"] != true && amount > 0.0;
            if counts {
                let net = if b["net_amount"].is_null() { None } else { Some(taka(&b["net_amount"])) };
                // ক্যাশব্যাকের জন্য কত ফিরেছে; আংশিক ফেরত বাদ দিলে ক্ষতি বেশি ধরা হতো
                let back = net.map_or(0.0, |n| money::money_round2(amount + n).max(0.0));
                let job = |more: Value| {
                    let mut v = base(b);
                    if let (Some(v), Value::Object(m)) = (v.as_object_mut(), more) {
                        v.extend(m);
                    }
                    v
                };
                for payload in [job(json!({ "kind": "bet", "amount": js::num(amount) })), job(json!({ "kind": "win", "amount": js::num(back), "won": net.is_some_and(|n| n > 0.0) }))] {
                    tx.execute("INSERT INTO job_queue (type, payload, max_attempts, available_at) VALUES ('provider_wallet_effects', $1, $2, NOW())", &[&payload, &tries]).await.noted()?;
                }
                tx.execute(&format!("UPDATE {table} SET effects_amount = $2::text::numeric, effects_returned = $3::text::numeric WHERE id = $1"), &[&id, &js::num_str(amount), &js::num_str(back)]).await.noted()?;
            }
            tx.commit().await.noted()?;
            Some(counts)
        };
        applied += usize::from(done.await == Some(true));
    }
    if only.is_none() {
        // গোনার পরে বাতিল হওয়া বাজি: হিসাব উল্টানো
        let void = rows(&**db, &format!("SELECT * FROM {table} WHERE is_void AND effects_amount IS NOT NULL AND effects_reversed_at IS NULL ORDER BY id LIMIT 200"), &[]).await.ok_or_else(|| lost(()))?;
        for b in &void {
            let Some(id) = b["id"].as_str().and_then(|i| i.parse::<i64>().ok()) else { continue };
            let mut payload = base(b);
            payload["amount"] = js::num(taka(&b["effects_amount"]));
            payload["returned"] = js::num(number(&b["effects_returned"]).unwrap_or(0.0));
            let _ = async {
                let tx = db.transaction().await.noted()?;
                if tx.execute(&format!("UPDATE {table} SET effects_reversed_at = NOW() WHERE id = $1 AND effects_reversed_at IS NULL"), &[&id]).await.noted()? == 1 {
                    tx.execute("INSERT INTO job_queue (type, payload, max_attempts, available_at) VALUES ('casino_bet_reversal', $1, $2, NOW() + INTERVAL '30 seconds')", &[&payload, &tries]).await.noted()?;
                }
                tx.commit().await.noted()
            }
            .await;
        }
    }
    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times() {
        for (v, zone, ms) in [
            (json!("2026-01-02 03:04:05"), "+08:00", Some(1_767_294_245_000.0)), (json!("2026-01-02T03:04:05Z"), "+08:00", Some(1_767_323_045_000.0)), (json!("2026-01-02T03:04:05.25+06:00"), "", Some(1_767_301_445_250.0)), (json!(1_767_323_045), "", Some(1_767_323_045_000.0)),
            (json!("1767323045000"), "", Some(1_767_323_045_000.0)), (json!(0), "", None), (json!(""), "", None), (json!("কাল"), "", None), (Value::Null, "", None),
        ] {
            assert_eq!(moment(&v, zone), ms, "{v}");
        }
        assert_eq!(clock(1_767_294_245_000.0, "+08:00"), "2026-01-02 03:04:05");
        assert_eq!((minutes("-05:30"), minutes("+0800"), minutes("x")), (-330, 480, 480));
    }
    #[test]
    fn records() {
        let b = slots(&json!({ "bi": "9", "tb": 1000, "mw": -255, "bc": 1000, "brt": 1, "bt": 5, "mmi": "livo1" })).unwrap();
        assert_eq!((b.bet, b.net, b.payout, b.void, b.at), (Some(10.0), Some(-2.55), Some(7.45), false, Some(5000.0)));
        let b = esports(&json!({ "id": "1", "bet_status": 10, "bet_amount": "5", "win_amount": "5", "bet_time": 1_767_323_045 }), false).unwrap();
        assert_eq!((b.valid, b.net, b.settled, b.void), (Some(0.0), Some(0.0), true, false));
        assert_eq!(esports(&json!({ "order_id": 7, "bet_status": 4 }), true).map(|b| (b.id, b.void, b.valid)), Some(("t:7".into(), true, Some(0.0))));
    }
}
