//! ছোট JSON রুট, যেগুলোর পাহারাদার turned.rs-এ আগেই পার হয়েছে: গেম প্রোভাইডারের পরীক্ষা ও রিপোর্ট
//! (routes/{liveCasinoRoutes,dbLiveAdmin,dbGamingAdmin,scorpioAdmin}.js), টিকেট যাচাই, ক্যাশ, কিউ, Sentry পরীক্ষা, বন্ধ আপলোড।
use livo_core::js;
use serde_json::{json, Map, Value};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::admin::stamps;
use crate::db::Db;
use crate::dbg::{self, cut, Done, Oops};
use crate::dock;
use crate::pg::{first, rows};
use crate::play::{Scorpio, Vendor};
use crate::purse::House;
use crate::session::now_ms;
use crate::sync::{clock, site, vendor};
use crate::turned::{Case, End};

const LIVE: &str = "/api/live-casino/admin/";
const GAMES: &str = "/api/admin/db-gaming/";
const SCORPIO: &str = "/api/admin/scorpio/";

type Said = (u16, Value);

/// প্রোভাইডার যা বলেছে; ভেতরের কারণ শুধু লগে (utils/safeError.js providerErrorText)
fn plainly(e: &Oops, place: &str) -> String {
    match e {
        Oops::Api(r) if r.said.is_some() && r.code != "NETWORK" => cut(r.said.as_deref().unwrap_or(""), 200),
        Oops::User(_, _, text) => text.clone(),
        _ => {
            eprintln!("{place} error: {}", e.line());
            format!("failed ({}) — see server log", if e.code().is_empty() { "ERROR" } else { e.code() })
        }
    }
}
fn hint(code: &str) -> Value {
    match code {
        "92222" => "Server IP is not whitelisted — send the egress IP below to DB Live.",
        "93333" => "Sub-merchant is not active — check DB_LIVE_MERCHANT_CODE (must be the Standard Sub-Merchant, not 9JENAA).",
        "93334" => "Sub-merchant has no secret key — generate it in Key Management.",
        "93335" => "Domain does not exist — check DB_LIVE_API_URL.",
        "97777" => "Decryption failed — DB_LIVE_SECRET_KEY / DB_LIVE_AES_MODE is wrong.",
        "97778" => "Signature failed — DB_LIVE_MD5_KEY is wrong.",
        "97779" => "Provider maintenance.",
        "TIMEOUT" => "No answer — usually the IP is not whitelisted (connection dropped) or the URL is wrong.",
        "NETWORK" => "Network error reaching the provider.",
        _ => return Value::Null,
    }
    .into()
}
/// কত সময় লাগল, আর ঠিক না হলে কেন
async fn timed(live: bool, work: impl std::future::Future<Output = Done<Value>>) -> Value {
    let at = Instant::now();
    let r = work.await;
    let mut v = json!({ "ok": r.is_ok(), "ms": at.elapsed().as_millis() as u64 });
    match r {
        Ok(more) => {
            if let (Some(v), Value::Object(m)) = (v.as_object_mut(), more) {
                v.extend(m);
            }
        }
        Err(e) => {
            v["code"] = if e.code().is_empty() { "ERROR" } else { e.code() }.into();
            v["error"] = if live { dock::describe(e.code()).1.into() } else { e.short().into() };
            if live {
                v["hint"] = hint(e.code());
            }
        }
    }
    v
}
/// প্রোভাইডার আমাদের কোন IP দেখে; proxied: PROVIDER_PROXY_URL দিয়ে
async fn our_ip(proxied: bool, wait: u64) -> Result<Value, String> {
    let proxy = proxied.then(|| std::env::var("PROVIDER_PROXY_URL").ok().filter(|v| !v.is_empty())).flatten();
    let c = crate::web::Call { method: "GET", url: "https://api.ipify.org/?format=json".into(), headers: vec![("accept", "application/json".into())], body: None };
    let (_, b) = tokio::time::timeout(Duration::from_secs(wait), c.send(proxy)).await.map_err(|_| "TIMEOUT".to_string())??;
    Ok(serde_json::from_slice::<Value>(&b).map_err(|e| e.to_string())?["ip"].clone())
}
/// GET /api/merchant/ok: "fine. your ip is x.x.x.x"
async fn ping(c: &dock::Config) -> Done<Value> {
    let bad = |code: &str, said: Option<String>| dock::refuse("ok", code, said, Value::Null);
    let call = crate::web::Call { method: "GET", url: format!("{}/api/merchant/ok", c.api), headers: vec![("accept", "application/json".into())], body: None };
    let (status, b) = match tokio::time::timeout(Duration::from_secs(10), call.send(crate::vendor::proxy("live-casino"))).await {
        Err(_) => return Err(bad("TIMEOUT", None)),
        Ok(Err(e)) => return Err(bad("NETWORK", Some(e))),
        Ok(Ok(r)) => r,
    };
    if !(200..300).contains(&status) {
        return Err(bad(&format!("HTTP_{status}"), Some(cut(&String::from_utf8_lossy(&b), 200))));
    }
    let v: Value = serde_json::from_slice(&b).map_err(|_| bad("BAD_RESPONSE", None))?;
    let said = v["message"].as_str().unwrap_or("");
    if js::string(&v["code"]) != "200" {
        return Err(bad(&js::string(&v["code"]), Some(said.into())));
    }
    let ip = said.to_lowercase().find("ip is ").map(|at| js::trim(&said[at + 6..]).chars().take_while(|c| c.is_ascii_hexdigit() || matches!(c, ':' | '.')).collect::<String>()).filter(|s| !s.is_empty());
    Ok(json!({ "egressIp": ip, "message": v["message"] }))
}

async fn live_house(pool: &Arc<Db>) -> Done<dock::Config> {
    match vendor(pool, "db-live").await {
        Ok(Vendor::House(House::Live(c))) => Ok(*c),
        _ => Err(Oops::Db),
    }
}
async fn small(pool: &Arc<Db>, sql: &str, args: &crate::pg::Args<'_>) -> Vec<Value> {
    match pool.get().await {
        Some(db) => rows(&**db, sql, args).await.unwrap_or_default(),
        None => Vec::new(),
    }
}

fn skipped() -> Value {
    json!({ "ok": false, "skipped": true })
}
async fn when(ready: bool, work: impl std::future::Future<Output = Done<Value>>) -> Value {
    if ready { timed(true, work).await } else { skipped() }
}
/// services/dbLiveService.js health
async fn live_health(pool: &Arc<Db>) -> Done<Said> {
    let c = live_house(pool).await?;
    let problems = c.problems();
    let ready = problems.is_empty();
    let signature = c.self_test();
    let (reach, merchant, signed, data) = tokio::join!(
        async { if c.api.is_empty() { skipped() } else { timed(true, ping(&c)).await } },
        when(ready, async {
            let d = match c.call(pool, "checkMaintaince", &[]).await {
                Ok((d, _)) => d,
                // রক্ষণাবেক্ষণ চলছে, মার্চেন্ট ঠিক আছে
                Err(e) if e.code() == "97779" => json!({ "maintenance": 1 }),
                Err(e) => return Err(e),
            };
            let flag = if d.is_object() { ["maintaince", "maintenance", "status"].iter().map(|k| &d[*k]).find(|v| !v.is_null()).cloned().unwrap_or_default() } else { d };
            Ok(json!({ "active": true, "maintenance": matches!(js::string(&flag).to_lowercase().as_str(), "1" | "true") }))
        }),
        when(ready, async { Ok(json!({ "tables": c.call(pool, "agentTableNumber", &[]).await?.0 })) }),
        when(ready, async {
            let end = now_ms() - 60_000.0;
            let (d, _) = c.call(pool, "betHistoryRecord", &[("startTime", clock(end - 60_000.0, &c.zone).into()), ("endTime", clock(end, &c.zone).into()), ("pageIndex", 1.into())]).await?;
            let list = d.as_array().or_else(|| ["record", "records", "list", "rows", "data", "betList"].iter().find_map(|k| d[*k].as_array()));
            Ok(json!({ "records": list.map_or(0, Vec::len) }))
        }),
    );
    let ip = if reach["egressIp"].is_string() { reach["egressIp"].clone() } else { our_ip(true, 3).await.unwrap_or_default() };
    let transfers = small(pool, "SELECT status, COUNT(*)::int n FROM live_wallet_transfers WHERE status IN ('pending','unknown','manual_review') GROUP BY status", &[]).await;
    let sync = small(pool, "SELECT key, cursor_time, last_run_at, last_status, last_message FROM live_sync_state", &[]).await;
    let ok = ready && [&signature, &reach, &merchant, &signed, &data].iter().all(|v| v["ok"] == true);
    let some = |s: &str| (!s.is_empty()).then(|| s.to_string());
    let back = format!("{}/wallet-callback/db-live", site());
    let mut v = json!({
        "success": ok, "ok": ok,
        "config": { "apiUrl": c.api, "dataUrl": c.data, "merchantCode": some(&c.merchant).map(|m| dock::mask(&m)), "walletMode": if c.single { "single" } else { "transfer" }, "currency": some(&c.currency),
            "rate": if c.rate.is_finite() { js::num(c.rate) } else { Value::Null }, "prefix": some(&c.prefix), "apiVersion": if c.v1 { "v1" } else { "v2" }, "problems": problems, "warnings": [] },
        "signature": signature, "reachability": reach, "merchant": merchant, "signedCall": signed, "dataApi": data, "egressIp": ip, "callbackUrl": back,
        "callbackUrls": if c.single { crate::live::NAMES.iter().map(|n| ((*n).to_string(), Value::from(format!("{back}/{n}")))).collect::<Map<_, _>>().into() } else { Value::Null },
        "transfers": transfers, "sync": sync,
    });
    stamps(&mut v);
    Ok((if ok { 200 } else { 503 }, v))
}

fn game_house(v: Vendor) -> Option<dbg::Config> {
    match v {
        Vendor::House(House::Dbg(c)) => Some(*c),
        _ => None,
    }
}
/// services/dbGaming/index.js health
async fn game_health(pool: &Arc<Db>, id: &str) -> Done<Said> {
    if dbg::def(id).is_none() {
        return Err(Oops::User(404, "UNKNOWN_PROVIDER", "Unknown game provider.".into()));
    }
    let c = vendor(pool, id).await.ok().and_then(game_house).ok_or(Oops::Db)?;
    let problems = c.problems();
    let ready = problems.is_empty();
    let player = c.login_name(1);
    let (mut sample, mut signature) = (Value::Null, json!({ "ok": false }));
    if !c.secret.is_empty() && !c.path("register").is_empty() {
        if let Some(r) = c.build("register", &[("account", player.as_str().into()), ("currency", c.currency_code.as_str().into()), ("timestamp", 1_700_000_000_000_i64.into())]) {
            let (url, query) = r.url.split_once('?').unwrap_or((&r.url, ""));
            let raw = r.body.clone().unwrap_or_else(|| query.into());
            let mut body = if raw.starts_with('{') { serde_json::from_str::<Value>(&raw).unwrap_or_default() } else { crate::desk::Fields::read("application/x-www-form-urlencoded", raw.as_bytes()).map(|f| f.whole()).unwrap_or_default() };
            for (k, v) in body.as_object_mut().into_iter().flatten() {
                let k = k.to_lowercase();
                if k.contains("sign") || k.contains("params") {
                    *v = format!("{}…", cut(&js::string(v), 6)).into();
                }
            }
            let kind = r.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("content-type")).map(|h| h.1.clone());
            sample = json!({ "url": url, "method": r.method, "contentType": kind, "body": body });
            signature = if c.sign_mode == "aes-md5-envelope" { json!({ "ok": true, "mode": c.sign_mode }) } else { json!({ "ok": true, "mode": c.sign_mode, "field": c.sign_field, "case": if c.upper { "upper" } else { "lower" } }) };
        }
    }
    let op = if c.path("probe").is_empty() { "balance" } else { "probe" };
    let signed = if ready {
        timed(false, async {
            match c.call(pool, op, &[("account", player.as_str().into()), ("currency", c.currency_code.as_str().into())]).await {
                Ok(_) => Ok(json!({ "answer": "success" })),
                // "ইউজার নেই" জাতীয় উত্তরও প্রমাণ যে ঠিকানা, IP আর সই ঠিক
                Err(Oops::Api(r)) if !matches!(r.code.as_str(), "TIMEOUT" | "NETWORK" | "HTTP_5XX" | "BAD_RESPONSE" | "CIRCUIT_OPEN" | "CONFIG") && !r.code.starts_with("HTTP_") => Ok(json!({ "answer": format!("business code {}", r.code), "message": r.said })),
                Err(e) => Err(e),
            }
        })
        .await
    } else {
        json!({ "ok": false, "skipped": true })
    };
    let ip = our_ip(false, 3).await.unwrap_or_default();
    let transfers = small(pool, "SELECT status, COUNT(*)::int n FROM dbg_transfers WHERE provider = $1 AND status IN ('pending','unknown','manual_review') GROUP BY status", &[&id]).await;
    let sync = small(pool, "SELECT cursor_time, last_run_at, last_status, last_message FROM dbg_sync_state WHERE provider = $1", &[&id]).await.into_iter().next();
    let ok = ready && signature["ok"] == true && signed["ok"] == true;
    let some = |s: &str| (!s.is_empty()).then(|| s.to_string());
    let fields: Map<String, Value> = c.fields.iter().map(|(k, v)| ((*k).to_string(), v.as_str().into())).collect();
    let mut v = json!({
        "success": ok, "ok": ok, "provider": id, "label": c.def.label,
        "config": { "apiUrl": some(&c.api), "dataUrl": some(&c.data), "backendUrl": some(&c.backend), "merchantCode": some(&c.merchant).map(|m| dbg::mask(&m)), "currency": c.currency, "currencyParam": c.currency_code, "rate": js::num(c.rate), "prefix": c.prefix,
            "signMode": c.sign_mode, "signVerified": c.verified, "paths": c.paths, "fields": fields, "problems": problems, "warnings": c.warnings() },
        "signature": signature, "sampleRequest": sample, "signedCall": signed, "egressIp": ip, "returnUrl": c.back, "transfers": transfers, "sync": sync,
    });
    stamps(&mut v);
    Ok((if ok { 200 } else { 503 }, v))
}

/// উত্তরের গঠন: ধরন, ঘরের নাম ও প্রথম সারি
fn shape(data: &Value) -> Value {
    let kind = |v: &Value| match v {
        Value::Null => "null".into(),
        Value::Bool(_) => "boolean".into(),
        Value::Number(_) => "number".into(),
        Value::String(_) => "string".into(),
        Value::Array(a) => format!("array({})", a.len()),
        Value::Object(_) => "object".to_string(),
    };
    let mut out = json!({ "type": kind(data) });
    let mut list = data.as_array();
    if let Some(o) = data.as_object() {
        out["keys"] = o.iter().map(|(k, v)| (k.clone(), Value::from(kind(v)))).collect::<Map<_, _>>().into();
        if let Some((k, v)) = o.iter().find(|(_, v)| v.as_array().is_some_and(|a| !a.is_empty())) {
            out["recordsIn"] = k.as_str().into();
            list = v.as_array();
        }
    }
    if let Some(one) = list.and_then(|l| l.first()) {
        out["recordFields"] = one.as_object().map_or_else(|| kind(one).into(), |o| o.keys().cloned().collect::<Vec<_>>().into());
        out["sampleRecord"] = one.clone();
    }
    out
}
async fn orders(pool: &Arc<Db>, minutes: Option<&String>) -> Done<Said> {
    const DAY: f64 = 86_400_000.0;
    const BEIJING: f64 = 8.0 * 3_600_000.0;
    let c = vendor(pool, "db-slots").await.ok().and_then(game_house).ok_or(Oops::Db)?;
    let n = minutes.and_then(|m| js::trim(m).chars().take_while(char::is_ascii_digit).collect::<String>().parse::<f64>().ok()).filter(|n| *n != 0.0).unwrap_or(30.0).clamp(1.0, 30.0);
    let end = now_ms() - 60_000.0;
    // প্রোভাইডারের নিয়ম: বেইজিংয়ের দিন পেরোনো যায় না
    let start = (end - n * 60_000.0).max(((end + BEIJING) / DAY).floor() * DAY - BEIJING);
    let state = small(pool, "SELECT cursor_time, last_run_at, last_status, last_message FROM dbg_sync_state WHERE provider = 'db-slots'", &[]).await.into_iter().next();
    let body = json!({ "beginTime": (start / 1000.0).floor() as i64, "endTime": (end / 1000.0).floor() as i64, "pageNum": 1, "pageSize": 1000, "lang": "EN" });
    let mut v = json!({ "success": true, "window": { "begin": crate::admin::js_date(start as i64), "end": crate::admin::js_date(end as i64) }, "dataUrlSet": !c.data.is_empty(), "syncState": state });
    match c.slots_call(pool, "betRecords", "/queryGameOrders", Some(body), true).await {
        Ok(d) => {
            v["shape"] = shape(&d);
            v["codeReadsFrom"] = "data.list".into();
            v["codeWouldRead"] = d["list"].as_array().map_or(0, Vec::len).into();
        }
        Err(e) => {
            v["success"] = false.into();
            v["error"] = json!({ "code": e.code(), "message": plainly(&e, "orders-probe") });
        }
    }
    stamps(&mut v);
    Ok((200, v))
}

async fn scorpio_house(pool: &Arc<Db>) -> Done<Scorpio> {
    match vendor(pool, "scorpio").await {
        Ok(Vendor::Scorpio(c)) => Ok(c),
        _ => Err(Oops::Db),
    }
}
async fn scorpio(pool: &Arc<Db>, what: &str, raw: &str) -> Done<Value> {
    let c = scorpio_house(pool).await?;
    let problems = c.problems();
    let list = async |path: String| c.call(pool, "GET", &path, None).await.map(|v| v.as_array().cloned().unwrap_or_default());
    Ok(match what {
        "health" => {
            let base = if site().is_empty() { "https://bet420.net" } else { site() };
            let back = format!("{base}/wallet-callback/plexaris");
            let mut out = json!({ "success": problems.is_empty(), "configured": problems.is_empty(), "problems": problems, "apiUrl": (!c.api.is_empty()).then_some(&c.api), "currency": c.currency, "ourCallbackUrl": back });
            if !c.ready() {
                return Ok(out);
            }
            let (info, studios) = tokio::join!(c.call(pool, "GET", "/v1/operator/info", None), list("/v1/provider/list".into()));
            out["success"] = (info.is_ok() && studios.is_ok()).into();
            match info {
                Ok(v) if !v.is_null() => {
                    let mut o: Map<String, Value> = ["id", "name", "level", "rtp", "ggrRate", "paymentMethod", "balance", "callbackURL", "allowedIPs"].iter().filter_map(|k| Some(((*k).to_string(), v.get(*k)?.clone()))).collect();
                    o.insert("callbackMatches".into(), (v["callbackURL"].as_str().unwrap_or("").trim_end_matches('/') == back).into());
                    out["operator"] = o.into();
                }
                Ok(_) => {}
                Err(e) => out["operatorError"] = plainly(&e, "scorpio").into(),
            }
            match studios {
                Ok(l) => out["providers"] = l.iter().map(|p| json!({ "id": p["providerId"], "name": p["providerName"], "active": js::number(&js::string(&p["status"])) == 1.0 })).collect::<Vec<_>>().into(),
                Err(e) => out["providersError"] = plainly(&e, "scorpio").into(),
            }
            out["lastTransactions"] = small(pool, "SELECT type, status, amount, created_at FROM provider_transactions WHERE provider = 'scorpio' ORDER BY id DESC LIMIT 10", &[]).await.into();
            stamps(&mut out);
            out
        }
        "sync" => {
            if !c.ready() || !c.lobby_on {
                return Ok(json!({ "success": false, "error": "Scorpio is not enabled" }));
            }
            let s = crate::catalog::one(pool, "scorpio", &Vendor::Scorpio(c)).await;
            let mut r = json!({ "provider": s.provider, "added": s.added, "updated": s.updated, "removed": s.removed });
            if let Some(e) = s.error {
                r["error"] = e.into();
            }
            json!({ "success": true, "result": r })
        }
        "popular" => {
            let l = crate::houses::favourites(pool).await.ok_or(Oops::Db)?;
            let n = |ok: &Value| l.iter().filter(|g| g["ok"] == *ok).count();
            let mut v = json!({ "success": true, "total": l.len(), "open": n(&true.into()), "failed": n(&false.into()), "unchecked": n(&Value::Null),
                "games": l.iter().map(|g| { let mut o = json!({ "name": g["name"], "studio": g["studio"], "ok": g["ok"], "error": g["error"], "checkedAt": g["checked_at"] }); if !js::truthy(&g["error"]) { if let Some(o) = o.as_object_mut() { o.shift_remove("error"); } } o }).collect::<Vec<_>>() });
            stamps(&mut v);
            v
        }
        _ => {
            if !problems.is_empty() {
                return Ok(json!({ "success": false, "problems": problems }));
            }
            let mut total = json!({ "games": 0, "ok": 0, "noImage": 0, "rejected": 0, "httpOnly": 0 });
            let add = |v: &mut Value, k: &str| v[k] = (v[k].as_i64().unwrap_or(0) + 1).into();
            let raw = js::trim(raw).to_lowercase();
            let mut out = Vec::new();
            for p in list("/v1/provider/list".into()).await? {
                let id = js::number(&js::string(&p["providerId"]));
                if js::number(&js::string(&p["status"])) != 1.0 || !(c.providers.is_empty() || c.providers.iter().any(|n| *n as f64 == id)) {
                    continue;
                }
                let mut row = json!({ "studio": p["providerName"], "games": 0, "ok": 0, "noImage": 0, "rejected": 0, "httpOnly": 0, "hosts": {}, "samples": { "noImage": [], "rejected": [], "httpOnly": [] } });
                let games = match list(format!("/v1/game/list/{}", crate::desk::encode(&js::string(&p["providerId"])))).await {
                    Ok(g) => g,
                    Err(e) => {
                        row["error"] = plainly(&e, "scorpio games").into();
                        out.push(row);
                        continue;
                    }
                };
                if !raw.is_empty() && js::string(&p["providerName"]).to_lowercase() == raw {
                    row["raw"] = games[..games.len().min(3)].to_vec().into();
                }
                for g in games.iter().filter(|g| js::truthy(&g["gameName"])) {
                    let link = crate::catalog::picture(g).unwrap_or_default();
                    let kind = if link.is_empty() { "noImage" } else if crate::catalog::safe_picture(&link).is_none() { "rejected" } else if link.to_lowercase().starts_with("http://") { "httpOnly" } else { "ok" };
                    for k in ["games", kind] {
                        add(&mut row, k);
                        add(&mut total, k);
                    }
                    let full = link.strip_prefix("//").map_or_else(|| link.clone(), |l| format!("https://{l}"));
                    if let Some(u) = crate::web::Url::read(&full) {
                        add(&mut row["hosts"], &u.host.to_lowercase());
                    }
                    if let Some(l) = row["samples"][kind].as_array_mut().filter(|l| l.len() < 5) {
                        l.push(json!({ "name": g["gameName"], "image": Some(cut(&link, 300)).filter(|l| !l.is_empty()) }));
                    }
                }
                out.push(row);
            }
            let db = small(pool, "SELECT COUNT(*)::int AS n, COUNT(*) FILTER (WHERE thumbnail_url IS NULL OR thumbnail_url = '')::int AS none FROM games WHERE provider = 'scorpio'", &[]).await.into_iter().next().unwrap_or_default();
            json!({ "success": true, "total": total, "db": { "games": db["n"], "withoutImage": db["none"] }, "studios": out })
        }
    })
}

async fn member(pool: &Arc<Db>, user: &str) -> Done<Value> {
    let missing = || Oops::User(404, "NO_ACCOUNT", "User has no live casino account.".into());
    let id = js::number(user);
    let id = if id.fract() == 0.0 && id > 0.0 && id <= f64::from(i32::MAX) { id as i32 } else { return Err(missing()) };
    let r = first(&**pool.get().await.ok_or(Oops::Db)?, "SELECT id, login_name FROM live_casino_accounts WHERE user_id = $1", &[&id]).await.ok_or(Oops::Db)?;
    if r.is_null() { Err(missing()) } else { Ok(r) }
}
async fn keep(pool: &Arc<Db>, a: &Value, column: &str, v: &(dyn tokio_postgres::types::ToSql + Sync)) -> Done<()> {
    let id = a["id"].as_i64().ok_or(Oops::Db)? as i32;
    let r = pool.get().await.ok_or(Oops::Db)?.execute(&format!("UPDATE live_casino_accounts SET {column} = $2, updated_at = NOW() WHERE id = $1"), &[&id, v]).await;
    r.map(|_| ()).map_err(|e| {
        eprintln!("live casino account: {e}");
        Oops::Db
    })
}
/// লাইভ ক্যাসিনোর রিপোর্ট ও হাতে নিয়ন্ত্রণ (routes/liveCasinoRoutes.js)
async fn live(pool: &Arc<Db>, what: &str, q: &std::collections::HashMap<String, String>, form: &Value, me: i32) -> Done<Said> {
    let c = live_house(pool).await?;
    if !c.ready() {
        return Ok((503, json!({ "success": false, "code": "NOT_CONFIGURED", "error": "Live casino is not available." })));
    }
    let g = |k: &str| q.get(k).filter(|v| !v.is_empty());
    let page = g("page").map(|p| js::number(p)).filter(|n| n.is_finite() && *n != 0.0).map_or(json!(1), js::num);
    let ago = |ms: f64| Value::from(clock(now_ms() - ms, &c.zone));
    let ask = async |op: &'static str, p: Vec<(&str, Value)>| c.call(pool, op, &p).await.map(|(d, _)| (200, json!({ "success": true, "data": d })));
    let day = |k: &str| -> Value {
        let given = g(k).or_else(|| g("date"));
        let s = given.map_or_else(|| ago(86_400_000.0).as_str().unwrap_or("")[..10].to_string(), Clone::clone);
        js::num(js::number(&s.replace('-', "")))
    };
    let window = || vec![("startTime", g("start").map_or_else(|| ago(31.0 * 60_000.0), |v| v.as_str().into())), ("endTime", g("end").map_or_else(|| ago(60_000.0), |v| v.as_str().into())), ("pageIndex", page.clone())];
    if let Some((user, deed)) = what.strip_prefix("users/").and_then(|r| r.split_once('/')) {
        let a = member(pool, user).await?;
        let login = || c.name(a["login_name"].as_str().unwrap_or(""));
        return Ok(match deed {
            "online" => ask("playerIsOnline", vec![("loginName", login()?)]).await?,
            "bet-status" => {
                let on = matches!(&form["enabled"], v if *v == true || *v == "true" || *v == 1);
                c.call(pool, "enableUserBetd", &[("loginName", login()?), ("enabled", i32::from(!on).into())]).await?;
                keep(pool, &a, "bet_enabled", &on).await?;
                (200, json!({ "success": true, "betEnabled": on }))
            }
            "kick" => {
                let table = Some(&form["tableId"]).filter(|v| js::truthy(v)).map_or(Value::Null, |v| js::num(js::number(&js::string(v))));
                c.call(pool, "foreLeaveTable", &[("tableId", table), ("loginName", login()?)]).await?;
                (200, json!({ "success": true }))
            }
            _ => {
                let kind = Some(&form["oddType"]).filter(|v| js::truthy(v)).map(js::string).unwrap_or_default();
                let kind = js::trim(&kind).to_string();
                if !(1..=10).contains(&kind.len()) || !kind.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(Oops::User(400, "BAD_ODD_TYPE", "oddType must be numeric.".into()));
                }
                c.call(pool, "betLimit", &[("loginName", login()?), ("oddType", kind.as_str().into())]).await?;
                keep(pool, &a, "odd_type", &kind).await?;
                (200, json!({ "success": true, "oddType": kind }))
            }
        });
    }
    if let Some(id) = what.strip_prefix("transfers/").and_then(|r| r.strip_suffix("/recheck")) {
        return recheck(pool, "db-live", id, &format!("admin:{me}")).await;
    }
    Ok(match what {
        "ping" => {
            let at = Instant::now();
            ping(&c).await?;
            (200, json!({ "success": true, "ms": at.elapsed().as_millis() as u64 }))
        }
        "reports/agent" => ask("reportAgent", vec![("startDate", day("startDate")), ("endDate", day("endDate")), ("pageIndex", page)]).await?,
        "reports/player" => ask("reportPlayer", vec![("startDate", day("startDate")), ("endDate", day("endDate")), ("pageIndex", page)]).await?,
        "online-users" => ask("onlineUsers", vec![("pageIndex", page)]).await?,
        "account-changes" => ask("matchAccountChange", vec![("startTime", g("start").map_or_else(|| ago(3_600_000.0), |v| v.as_str().into())), ("endTime", g("end").map_or_else(|| ago(0.0), |v| v.as_str().into())), ("pageIndex", page)]).await?,
        "table-count" => ask("agentTableNumber", vec![]).await?,
        "activity-records" => {
            let mut p = window();
            p.push(("activityType", g("activityType").map_or(Value::Null, |v| js::num(js::number(v)))));
            ask("activityRecord", p).await?
        }
        "tips" => ask("rewardRecordList", window()).await?,
        "abnormal-bets" => {
            if g("id").is_none() && g("roundNo").is_none() {
                return Err(Oops::User(400, "BAD_REQUEST", "id or roundNo is required.".into()));
            }
            ask("queryAbnormalBettingData", vec![("id", g("id").map_or(Value::Null, |v| js::num(js::number(v)))), ("roundNo", g("roundNo").map_or(Value::Null, |v| v.as_str().into())), ("pageIndex", page)]).await?
        }
        "good-road-tables" => ask("goodRoadTables", vec![("goodRoadTypes", g("types").map_or(Value::Null, |v| v.as_str().into()))]).await?,
        "anchors" => {
            let size = g("size").map(|v| js::number(v)).filter(|n| n.is_finite() && *n != 0.0).unwrap_or(10.0).min(50.0);
            ask("lives", vec![("clientType", 1.into()), ("pageIndex", page), ("pageSize", js::num(size))]).await?
        }
        // তিনটাই সময়মতো নিজে চলে; এখানে এখনই একবার
        _ => {
            let (here, pool) = (tokio::runtime::Handle::current(), pool.clone());
            let work = move || here.block_on(async move {
                let said = |r: Result<String, String>| r.unwrap_or_else(|e| e);
                let transfers = said(crate::sync::live_transfers(&pool).await);
                let bets = said(crate::sync::live(&pool).await);
                (transfers, bets, crate::sync::effects(&pool, true, None).await.map_or_else(Value::from, |n| json!({ "applied": n })))
            });
            let (transfers, bets, applied) = tokio::task::spawn_blocking(work).await.map_err(|_| Oops::Db)?;
            (200, json!({ "success": true, "transfers": transfers, "bets": bets, "effects": applied }))
        }
    })
}
async fn recheck(pool: &Arc<Db>, house: &str, id: &str, by: &str) -> Done<Said> {
    let live = house == "db-live";
    let lost = |live: bool| if live { Err(Oops::User(404, "NOT_FOUND", "Transfer not found.".into())) } else { Ok((404, json!({ "success": false, "error": "Transfer not found" }))) };
    let n = js::number(id);
    if n.fract() != 0.0 || !(1.0..9e15).contains(&n) {
        return lost(live);
    }
    let n = n as i64;
    let house = if live {
        house.to_string()
    } else {
        let r = first(&**pool.get().await.ok_or(Oops::Db)?, "SELECT provider FROM dbg_transfers WHERE id::bigint = $1", &[&n]).await.ok_or(Oops::Db)?;
        match r["provider"].as_str() {
            Some(p) => p.into(),
            None => return lost(false),
        }
    };
    if live && first(&**pool.get().await.ok_or(Oops::Db)?, "SELECT 1 AS x FROM live_wallet_transfers WHERE id::bigint = $1", &[&n]).await.ok_or(Oops::Db)?.is_null() {
        return lost(true);
    }
    let Ok(Vendor::House(h)) = vendor(pool, &house).await else { return Err(Oops::Db) };
    let t = crate::sync::purse(pool, h).resolve(n, by).await?;
    let mut v = if live { crate::moves::pick(&t, &crate::moves::MOVE) } else { crate::moves::shown(&t).ok_or(Oops::Db)?.into() };
    stamps(&mut v);
    Ok((200, json!({ "success": true, "transfer": v })))
}

async fn games(pool: &Arc<Db>, what: &str, q: &std::collections::HashMap<String, String>) -> Done<Said> {
    Ok(match what {
        "status" => {
            let mut l = Vec::new();
            for id in dbg::IDS {
                let c = vendor(pool, id).await.ok().and_then(game_house).ok_or(Oops::Db)?;
                l.push(json!({ "id": id, "label": c.def.label, "configured": c.ready(), "problems": c.problems(), "warnings": c.warnings() }));
            }
            (200, json!({ "success": true, "providers": l }))
        }
        "egress-ip" => {
            let proxy = std::env::var("PROVIDER_PROXY_URL").ok().filter(|v| !v.is_empty());
            let one = async |proxied| match our_ip(proxied, 10).await {
                Ok(ip) => json!({ "ip": ip }),
                Err(e) => {
                    eprintln!("egress-ip error: {e}");
                    json!({ "error": format!("failed ({}) — see server log", if e == "TIMEOUT" { "TIMEOUT" } else { "ERROR" }) })
                }
            };
            let (direct, via) = tokio::join!(one(false), async { if proxy.is_some() { one(true).await } else { Value::Null } });
            let masked = proxy.as_deref().map(|p| match (crate::web::Url::read(p), p.split_once("://")) {
                (Some(u), Some((scheme, rest))) => format!("{scheme}://{}{}", if u.login.is_some() { "***@" } else { "" }, rest.rsplit_once('@').map_or(rest, |r| r.1).trim_end_matches('/')),
                _ => "(invalid PROVIDER_PROXY_URL)".into(),
            });
            let scope = proxy.is_some().then(|| std::env::var("PROVIDER_PROXY_SCOPE").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "casino:,live-casino,wallet:live-casino".into()));
            (200, json!({ "success": true, "proxy": masked, "scope": scope, "direct": direct, "viaProxy": via }))
        }
        "db-slots/orders-probe" => orders(pool, q.get("minutes")).await?,
        w => match w.strip_prefix("transfers/").and_then(|r| r.strip_suffix("/check")) {
            Some(id) => recheck(pool, "", id, "admin_check").await?,
            None => game_health(pool, w.strip_suffix("/health").ok_or(Oops::Db)?).await?,
        },
    })
}

/// কর্মী দরজায় টিকেট দেখছে (POST হলে ব্যবহৃত বলে চিহ্ন)
async fn ticket(c: &Case<'_>, code: &str) -> Option<Said> {
    let no = |status: u16, why: &str| Some((status, json!({ "success": false, "valid": false, "error": why })));
    let t = first(
        c.db,
        "SELECT it.seat_label, it.status, o.order_ref, e.title, e.event_date, e.venue, c.name AS category_name FROM issued_tickets it JOIN ticket_orders o ON o.id = it.order_id JOIN ticket_events e ON e.id = o.event_id JOIN ticket_categories c ON c.id = o.category_id WHERE it.ticket_code = $1",
        &[&code],
    )
    .await;
    let Some(t) = t else { return no(500, "SERVER_ERROR") };
    match t["status"].as_str() {
        None => return no(404, "TICKET_NOT_FOUND"),
        Some("void") => return no(400, "TICKET_VOID"),
        Some("used") => return no(400, "TICKET_ALREADY_USED"),
        _ => {}
    }
    let mark = c.method != "GET";
    if mark {
        // দুজন একসাথে স্ক্যান করলেও একজনই পাবে
        use crate::db::Noted;
        match c.db.execute("UPDATE issued_tickets SET status = 'used', used_at = NOW() WHERE ticket_code = $1 AND status = 'valid'", &[&code]).await.noted() {
            Some(1) => {}
            Some(_) => return no(400, "TICKET_ALREADY_USED"),
            None => return no(500, "SERVER_ERROR"),
        }
    }
    let mut v = json!({ "success": true, "valid": true, "used": mark, "event": t["title"], "date": t["event_date"], "venue": t["venue"], "category": t["category_name"], "seat": t["seat_label"], "order": t["order_ref"], "csrfToken": c.s.sess["csrfSecret"].as_str() });
    stamps(&mut v);
    Some((200, v))
}
/// হাতে চালানো ঝুঁকি যাচাই (queues/processors/fraudScan.js)
async fn risk(c: &Case<'_>, user: i32) -> Option<()> {
    let r = first(
        c.db,
        "SELECT (SELECT COUNT(*) FROM users o WHERE u.last_ip <> '' AND o.last_ip = u.last_ip AND o.id <> u.id)::int AS ip,
                (SELECT COUNT(*) FROM users o WHERE u.last_device <> '' AND o.last_device = u.last_device AND o.id <> u.id)::int AS device,
                (SELECT COUNT(*) FROM coin_transactions w WHERE w.user_id = u.id AND w.type = 'withdraw' AND w.created_at > NOW() - INTERVAL '24 hours'
                    AND EXISTS (SELECT 1 FROM coin_transactions d WHERE d.user_id = u.id AND d.type = 'deposit' AND d.created_at BETWEEN w.created_at - INTERVAL '30 minutes' AND w.created_at))::int AS rapid
           FROM users u WHERE u.id = $1",
        &[&user],
    )
    .await?;
    let (mut flags, mut score) = (Vec::new(), 0);
    for (k, name, each, most) in [("ip", "same_ip_accounts", 15, 45), ("device", "same_device_accounts", 15, 45), ("rapid", "rapid_deposit_withdraw", 10, 30)] {
        let n = r[k].as_i64()?;
        if n > 0 {
            flags.push(format!("{name}:{n}"));
            score += (n * each).min(most);
        }
    }
    let score = score.min(100) as i32;
    let level = if score >= 60 { "high" } else if score >= 25 { "medium" } else { "low" };
    use crate::db::Noted;
    c.db.execute("INSERT INTO fraud_scan_logs (user_id, risk_score, risk_level, flags, triggered_by) VALUES ($1, $2, $3, $4, 'admin')", &[&user, &score, &level, &json!(flags)]).await.noted()?;
    Some(())
}

fn boxed<'a, T>(f: impl std::future::Future<Output = T> + Send + 'a) -> std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>> {
    Box::pin(f)
}
impl Case<'_> {
    /// অ্যাডমিনের খাতা, আর চাইলে অডিট
    async fn noted(&mut self, action: &str, says: &str, audit: Option<Value>) {
        let (id, name) = (self.user(), self.s.sess["user"]["username"].as_str().unwrap_or("").to_string());
        self.db.execute(
            "WITH a AS (INSERT INTO admin_logs (admin_id, admin_username, action_type, details, ip_address) VALUES ($1, $2, $3, $4, $5)) INSERT INTO activity_logs (user_id, username, action_type, details, ip_address) VALUES ($1, $2, $3, $4, $5)",
            &[&id, &name, &action, &says, &self.ip.to_string()],
        )
        .await
        .map_err(|e| eprintln!("{action}: {e}"))
        .ok();
        if let Some(a) = audit {
            self.told.push(json!({ "kind": "edited", "what": "admin", "request": self.id.to_str().ok(), "admin": { "id": id, "username": name }, "ip": self.ip.to_string(), "agent": self.h.get("user-agent").and_then(|v| v.to_str().ok()), "jobs": [["audit", a]] }));
        }
    }
    /// প্রোভাইডারের কাজ (বাজি বন্ধ, বের করে দেওয়া, সিঙ্ক): কে চাইল আর কী হলো খাতায় থাকে
    async fn acted(&mut self, read: bool, status: Option<u16>) {
        if !read {
            let line = format!("{} → {}", self.path.chars().take(200).collect::<String>(), status.map_or_else(|| "হয়নি".into(), |s| s.to_string()));
            self.noted("ADMIN_ACTION", &line, None).await;
        }
    }
    /// পাতা থেকে কিছুক্ষণ পরপর: দীর্ঘ লগইনের কুকি নতুন করা (middleware/persistentSession.js)
    async fn renew(&mut self) -> Option<Said> {
        self.headers.push((hyper::header::CACHE_CONTROL, hyper::header::HeaderValue::from_static("no-store, private")));
        let sessions = self.r.sessions.clone();
        let Some(id) = self.user() else { return Some((401, json!({ "ok": false, "code": "NO_SESSION" }))) };
        let boss = self.s.sess["user"]["role"].as_str().is_some_and(|r| r.eq_ignore_ascii_case("admin"));
        if !sessions.persistent || boss {
            return Some((200, json!({ "ok": true, "persistent": false })));
        }
        let u = first(self.db, "SELECT NOT COALESCE(is_banned, false) AND (self_exclude_until IS NULL OR self_exclude_until <= NOW()) AS fine FROM users WHERE id = $1", &[&id]).await?;
        if u["fine"] != true {
            return Some((401, json!({ "ok": false, "code": "NOT_ACTIVE" })));
        }
        let (visit, sid) = (crate::session::visit(), self.s.sid.clone()?);
        let state = match crate::session::cookie(self.h, "livo_rt").filter(|c| !c.is_empty()) {
            Some(raw) => sessions.rotate_if_due(&mut self.s.sess, raw, self.h, &visit, &sid, self.db).await,
            None => match sessions.issue(id, &sid, self.h, &visit, self.db).await {
                Some(t) => {
                    sessions.hand_refresh(&t);
                    self.s.sess["rtRotatedAt"] = (now_ms() as i64).into();
                    "issued"
                }
                None => "skipped",
            },
        };
        Some((200, json!({ "ok": true, "persistent": matches!(state, "fresh" | "rotated" | "renewed" | "issued"), "state": state })))
    }
    /// None = এই ঠিকানার কাজ এখানে নয়
    pub async fn leaf(&mut self) -> Option<End> {
        let path = self.path;
        let (read, pool) = (self.method == "GET", self.r.jobs.clone());
        let query = crate::admin::query(self.full.split_once('?').map(|p| p.1));
        let json = |(status, v): Said| Some(End::Json(status, v));
        let done = |r: Done<Said>, live: bool| json(r.unwrap_or_else(|e| crate::wallets::sorry(e, live, path)));
        if let Some(what) = path.strip_prefix(LIVE) {
            const READS: [&str; 11] = ["abnormal-bets", "account-changes", "activity-records", "anchors", "good-road-tables", "online-users", "ping", "reports/agent", "reports/player", "table-count", "tips"];
            let tail = what.strip_prefix("users/").and_then(|r| r.split_once('/')).map(|r| r.1);
            let known = if read { READS.contains(&what) || tail == Some("online") } else { what == "sync-now" || matches!(tail, Some("bet-limit" | "bet-status" | "kick")) || (what.starts_with("transfers/") && what.ends_with("/recheck")) };
            known.then_some(())?;
            let r = boxed(live(&pool, what, &query, self.form, self.user().unwrap_or(0))).await;
            self.acted(read, r.as_ref().ok().map(|s| s.0)).await;
            return done(r, true);
        }
        if let Some(what) = path.strip_prefix(GAMES) {
            let known = if read { matches!(what, "status" | "egress-ip" | "db-slots/orders-probe") || what.ends_with("/health") } else { what.starts_with("transfers/") && what.ends_with("/check") };
            known.then_some(())?;
            let r = boxed(games(&pool, what, &query)).await;
            self.acted(read, r.as_ref().ok().map(|s| s.0)).await;
            return done(r, false);
        }
        if let Some(what) = path.strip_prefix(SCORPIO) {
            (if read { matches!(what, "health" | "popular" | "images") } else { what == "sync" }).then_some(())?;
            let r = boxed(scorpio(&pool, what, query.get("raw").map_or("", String::as_str))).await;
            self.acted(read, r.is_ok().then_some(200)).await;
            return json((200, r.unwrap_or_else(|e| json!({ "success": false, "error": plainly(&e, "scorpio admin") }))));
        }
        if read && path == "/api/admin/db-live/health" {
            return json(boxed(live_health(&pool)).await.unwrap_or_else(|e| (500, json!({ "success": false, "error": plainly(&e, "db-live health") }))));
        }
        if let Some(code) = path.strip_prefix("/tickets/verify/") {
            let code = crate::accounts::unescape(&code.replace('+', "%2B"))?;
            return json(ticket(self, &code).await?);
        }
        if let Some(id) = path.strip_prefix("/chat/report/").and_then(|r| r.strip_suffix("/files")).filter(|_| read) {
            let n = js::number(&crate::accounts::unescape(&id.replace('+', "%2B"))?);
            if n.fract() != 0.0 || !(1.0..=9_007_199_254_740_991.0).contains(&n) {
                return json((400, json!({ "error": "invalid id" })));
            }
            let l = if n > f64::from(i32::MAX) { Some(Vec::new()) } else { rows(self.db, "SELECT id, file_url, file_type, original_name, size_bytes, created_at FROM support_report_files WHERE report_id = $1 ORDER BY id", &[&(n as i32)]).await };
            return json(match l {
                Some(l) => {
                    let mut v = Value::from(l);
                    stamps(&mut v);
                    (200, v)
                }
                None => (500, json!({ "error": self.say.get("common_server_error_short") })),
            });
        }
        if read {
            let docs = match crate::machine::docs() {
                Some(d) => d,
                None if path.starts_with("/api/docs") => return json((404, json!({ "success": false, "error": "Not found" }))),
                None => return None,
            };
            return match path {
                "/api/docs.json" => json((200, docs)),
                _ => None,
            };
        }
        if path == "/auth/refresh" {
            return json(self.renew().await.unwrap_or_else(|| (500, json!({ "ok": false, "code": "REFRESH_FAILED" }))));
        }
        // এজেন্টের বানানো অ্যাকাউন্টে ইমেইল যাচাইয়ের কিছু নেই
        if path == "/resend-verification" {
            return Some(End::Go("/profile".into()));
        }
        // যেসব আপলোড বন্ধ (middleware/uploadsDisabled.js)
        if matches!(path, "/admin/popups/upload" | "/admin/games/thumbnails/bulk" | "/chat/upload") || (path.starts_with("/admin/games/") && path.ends_with("/thumbnail")) {
            return json((503, json!({ "error": self.say.get("uploads_disabled"), "code": "UPLOADS_DISABLED" })));
        }
        if path == "/admin/cache/clear" {
            // এই সার্ভারের ক্যাশ শুধু নিজের মেমরিতে, কয়েক সেকেন্ডের; সাইটের সুইচগুলো এখনই আবার পড়া হয়
            self.r.forget_switches();
            let pattern = Some(&self.form["pattern"]).filter(|p| js::truthy(p)).map_or_else(|| "সব".into(), js::string);
            self.noted("CACHE_CLEARED", &format!("ক্যাশ পরিষ্কার করা হয়েছে (pattern: {pattern}) — 0 টি কী মুছে গেছে"), Some(json!({ "action": "CACHE_CLEARED", "category": "cache", "status": "success", "riskLevel": "medium", "details": { "pattern": Some(pattern).filter(|p| p != "সব").unwrap_or_else(|| "*".into()), "deletedCount": 0 } }))).await;
            return Some(End::Go("/admin/cache?cleared=0".into()));
        }
        if path == "/admin/sentry-status/test-error" {
            if !crate::sentry::on() {
                let m = self.say.get("admin_sentry_disabled");
                self.flash("error", m);
                return Some(End::Go("/admin/sentry-status".into()));
            }
            let name = self.s.sess["user"]["username"].clone();
            crate::sentry::error("Sentry টেস্ট এরর — অ্যাডমিন প্যানেল থেকে ম্যানুয়ালি পাঠানো হয়েছে", json!({ "triggeredBy": name, "testEvent": true }));
            self.noted("SENTRY_TEST_ERROR", "অ্যাডমিন প্যানেল থেকে Sentry টেস্ট এরর পাঠানো হয়েছে", None).await;
            return Some(End::Go("/admin/sentry-status?test=1".into()));
        }
        // পুরনো Redis কিউয়ের ব্যর্থ কাজ: সেই কিউ আর নেই, তাই আবার চালানো যায় না
        if path.starts_with("/admin/queues/dead-letter/") && path.ends_with("/retry") {
            return json((200, json!({ "success": false, "error": self.say.get("admin_job_retry_failed") })));
        }
        if let Some(id) = path.strip_prefix("/admin/queues/fraud-scan/") {
            let user = js::number(&crate::accounts::unescape(id)?);
            if user <= f64::from(i32::MAX) && risk(self, user as i32).await.is_none() {
                eprintln!("fraud scan: user {user} হয়নি");
            }
            self.noted("QUEUE_FRAUD_SCAN_TRIGGERED", &format!("ইউজার #{id}-এর জন্য ম্যানুয়ালি fraud scan ট্রিগার করা হয়েছে"), Some(json!({ "action": "QUEUE_FRAUD_SCAN_TRIGGERED", "category": "queue", "status": "success", "riskLevel": "low", "details": { "targetUserId": user as i64 } }))).await;
            return json((200, json!({ "success": true, "queued": false, "jobId": null })));
        }
        None
    }
}

/// তারিখ লেখা প্রোভাইডারের ঘড়িতে; পরীক্ষার জন্য
#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::moment;

    #[test]
    fn shapes() {
        assert_eq!(shape(&json!({ "a": 1, "list": [{ "x": null }] })), json!({ "type": "object", "keys": { "a": "number", "list": "array(1)" }, "recordsIn": "list", "recordFields": ["x"], "sampleRecord": { "x": null } }));
        assert_eq!(shape(&Value::Null), json!({ "type": "null" }));
        assert_eq!(clock(moment(&json!("2026-01-02 03:04:05"), "+08:00").unwrap(), "+08:00"), "2026-01-02 03:04:05");
    }
}
