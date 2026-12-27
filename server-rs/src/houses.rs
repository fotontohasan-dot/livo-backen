//! প্রোভাইডার ও Telegram-এর যে কাজে বাইরে কল লাগে (routes/adminGames.js, adminTelegram.js): গেমের তালিকা আনা, জনপ্রিয় গেম খুলে দেখা,
//! প্রোভাইডারের চাবি বসানো, Telegram পরীক্ষা। COMMIT-এর পরে চলে (desk.rs Done::later), তাই বাইরের ধীর উত্তরে ডাটাবেস আটকে থাকে না।
use livo_core::js;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;

use crate::catalog;
use crate::db::{Db, Noted};
use crate::dbg::MODES;
use crate::desk::{Deed, Desk, Done};
use crate::pg::{first, rows};
use crate::play::Vendor;
use crate::purse::House;
use crate::texts::Texts;
use crate::wire::{self, Bot, Event, Letter};

const PAGE: &str = "/admin/games/providers";
const SETUP: &str = "/admin/games/providers/setup";
pub const KINDS: [(&str, &str); 6] = [("deposit", "ডিপোজিট রিকোয়েস্ট"), ("withdraw", "উইথড্র রিকোয়েস্ট"), ("support", "সাপোর্ট মেসেজ"), ("security", "সিকিউরিটি অ্যালার্ট"), ("system", "সিস্টেম হেলথ অ্যালার্ট"), ("games", "গেম/প্রোভাইডার সমস্যা (লঞ্চ, কলব্যাক, sync)")];

pub enum Act {
    Sync(String),
    Popular,
    Setup(Vec<String>, Vec<&'static str>),
    /// getMe; true = বার্তাও
    Test(bool),
    Notice(Option<usize>),
    /// টেমপ্লেটের নমুনা ইমেইল বা SMS-এ
    Sample { mail: bool, to: String, title: String, body: String, said: String },
}

pub fn find(path: &str) -> Option<Deed> {
    let deed = |name, permission| Some(Deed { name, permission, ..Deed::default() });
    match path {
        "/admin/games/sync" => deed("house-sync", "games_manage"),
        "/admin/games/check-popular" => deed("house-popular", "games_manage"),
        "/admin/games/providers/setup" => Some(Deed { name: "house-setup", permission: "settings_edit", code: "PROVIDER_SETTINGS_UPDATE", ..Deed::default() }),
        "/admin/telegram/test" => deed("house-test", "settings_edit"),
        "/admin/telegram/test-notification" => deed("house-notice", "settings_edit"),
        _ => None,
    }
}

#[derive(PartialEq)]
enum Kind {
    Text,
    Secret,
    Url,
    Number,
    Json,
    OneOf(&'static [&'static str]),
}
/// অ্যাডমিন থেকে বসানো যায় এমন ঘর (services/providerSettings.js PROVIDERS)
const FIELDS: [(&str, &[(&str, &str, Kind)]); 5] = [
    ("db-live", &[
        ("DB_LIVE_API_URL", "API URL", Kind::Url),
        ("DB_LIVE_DATA_URL", "Data API URL", Kind::Url),
        ("DB_LIVE_MERCHANT_CODE", "Merchant code", Kind::Text),
        ("DB_LIVE_SECRET_KEY", "AES secret key", Kind::Secret),
        ("DB_LIVE_MD5_KEY", "MD5 key", Kind::Secret),
        ("DB_LIVE_CURRENCY", "Merchant currency", Kind::Text),
        ("DB_LIVE_RATE", "Rate (provider units per 1 BDT)", Kind::Number),
        ("DB_LIVE_WALLET_MODE", "Wallet mode", Kind::OneOf(&["transfer", "single"])),
        ("DB_LIVE_CALLBACK_IPS", "Callback IPs allowed (comma separated)", Kind::Text),
        ("DB_LIVE_RETURN_URL", "Return URL", Kind::Url),
        ("DB_LIVE_LOBBY_ENABLED", "Show in casino lobby", Kind::OneOf(&["true", "false"])),
    ]),
    ("panda-sports", &[
        ("PANDA_SPORTS_API_URL", "API URL", Kind::Url),
        ("PANDA_SPORTS_MERCHANT_CODE", "Sub-merchant code", Kind::Text),
        ("PANDA_SPORTS_MD5_KEY", "MD5 key (md5Key)", Kind::Secret),
        ("PANDA_SPORTS_SECRET_KEY", "Secret key (only if no MD5 key)", Kind::Secret),
        ("PANDA_SPORTS_CURRENCY", "Currency", Kind::Text),
        ("PANDA_SPORTS_RATE", "Rate (provider units per 1 BDT)", Kind::Number),
        ("PANDA_SPORTS_SIGN_MODE", "Sign mode", Kind::OneOf(&MODES)),
        ("PANDA_SPORTS_LOBBY_ENABLED", "Show in lobby", Kind::OneOf(&["true", "false"])),
    ]),
    ("db-esports", &[
        ("DB_ESPORTS_API_URL", "API URL", Kind::Url),
        ("DB_ESPORTS_DATA_URL", "Pull (data) URL", Kind::Url),
        ("DB_ESPORTS_MERCHANT_CODE", "Merchant ID", Kind::Text),
        ("DB_ESPORTS_SECRET_KEY", "Secret key", Kind::Secret),
        ("DB_ESPORTS_CURRENCY", "Currency", Kind::Text),
        ("DB_ESPORTS_RATE", "Rate (provider units per 1 BDT)", Kind::Number),
        ("DB_ESPORTS_SIGN_MODE", "Sign mode", Kind::OneOf(&MODES)),
        ("DB_ESPORTS_LOBBY_ENABLED", "Show in lobby", Kind::OneOf(&["true", "false"])),
    ]),
    ("db-slots", &[
        ("DB_SLOTS_API_URL", "OpenAPI URL", Kind::Url),
        ("DB_SLOTS_DATA_URL", "Bet info URL", Kind::Url),
        ("DB_SLOTS_MERCHANT_CODE", "Merchant code", Kind::Text),
        ("DB_SLOTS_SECRET_KEY", "Secret key", Kind::Secret),
        ("DB_SLOTS_AES_IV", "AES IV (16 characters)", Kind::Secret),
        ("DB_SLOTS_CURRENCY", "Currency", Kind::Text),
        ("DB_SLOTS_RATE", "Rate (provider units per 1 BDT)", Kind::Number),
        ("DB_SLOTS_SIGN_MODE", "Sign mode", Kind::OneOf(&MODES)),
        ("DB_SLOTS_GAMES", "Game list JSON (optional)", Kind::Json),
        ("DB_SLOTS_LOBBY_ENABLED", "Show in lobby", Kind::OneOf(&["true", "false"])),
    ]),
    ("scorpio", &[
        ("SCORPIO_API_URL", "API URL (without /v1)", Kind::Url),
        ("SCORPIO_API_TOKEN", "API token", Kind::Secret),
        ("SCORPIO_CURRENCY", "Currency", Kind::Text),
        ("SCORPIO_LANG", "Game language", Kind::Text),
        ("SCORPIO_RTP", "RTP (0 = back-office setting)", Kind::Text),
        ("SCORPIO_PROVIDER_IDS", "Only these studio IDs (comma separated)", Kind::Text),
        ("SCORPIO_CALLBACK_IPS", "Callback IPs allowed (comma separated)", Kind::Text),
        ("SCORPIO_LAUNCH_MODE", "Open games", Kind::OneOf(&["redirect", "iframe"])),
        ("SCORPIO_LOBBY_ENABLED", "Show in lobby", Kind::OneOf(&["true", "false"])),
    ]),
];
/// কেন এই মান চলে না (services/providerSettings.js validate)
fn wrong(kind: &Kind, v: &str) -> Option<String> {
    let web = |v: &str| v.split_once("://").is_some_and(|(s, rest)| (s.eq_ignore_ascii_case("http") || s.eq_ignore_ascii_case("https")) && !rest.is_empty() && !rest.contains(js::is_ws));
    if js::len16(v) > 4000 {
        return Some("too long".into());
    }
    if *kind != Kind::Json && v.contains(['\r', '\n']) {
        return Some("must be one line".into());
    }
    match kind {
        Kind::Url if !web(v) => Some("must start with http:// or https://".into()),
        Kind::Number if !(js::number(v).is_finite() && js::number(v) > 0.0) => Some("must be a positive number".into()),
        Kind::OneOf(l) if !l.contains(&v) => Some(format!("must be one of {}", l.join(", "))),
        Kind::Json if v != "none" && serde_json::from_str::<Value>(v).is_err() => Some("must be valid JSON".into()),
        _ => None,
    }
}

impl Desk<'_> {
    pub async fn house(&self, d: &Deed) -> Option<Done> {
        self.jobs?;
        let f = self.f;
        let later = |a: Act| Some(Done { later: Some(crate::desk::Later::House(a)), ..Done::default() });
        let raw = |k: &str| f.raw(k).clone();
        match d.name {
            "house-sync" => later(Act::Sync(js::trim(f.text("provider")?).into())),
            "house-popular" => later(Act::Popular),
            "house-test" => {
                let v = raw("send_message");
                later(Act::Test(v == true || matches!(js::string(&v).to_lowercase().as_str(), "true" | "on" | "1")))
            }
            "house-notice" => {
                let v = js::string(&raw("category"));
                later(Act::Notice(KINDS.iter().position(|k| k.0 == v)))
            }
            _ => self.keys().await,
        }
    }
    /// চাবি ও ঠিকানা বসানো; কোনো ঘরে ভুল থাকলে কিছুই জমা হয় না, সব ভুল একসাথে জানায়
    async fn keys(&self) -> Option<Done> {
        let f = self.f;
        let stored = crate::pg::rows(self.tx, "SELECT env_key, value, is_secret FROM provider_settings FOR UPDATE", &[]).await?;
        let old = |k: &str| stored.iter().find(|r| r["env_key"] == k);
        // খোলা না গেলে "আছে, কিন্তু অজানা"
        let plain = |r: &Value| if r["is_secret"] == true { crate::settings::unseal(r["value"].as_str()?) } else { r["value"].as_str().map(String::from) };
        let (mut put, mut drop, mut houses, mut errors) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (id, list) in &FIELDS {
            for (key, label, kind) in *list {
                let (name, clear) = (format!("f__{key}"), f.text(&format!("clear__{key}"))? == "1");
                if !f.has(&name) && !clear {
                    continue;
                }
                let value = js::trim(f.text(&name)?);
                let row = old(key);
                let has = row.and_then(plain);
                if clear || value.is_empty() {
                    if if clear { row.is_some() } else { *kind != Kind::Secret && has.is_some() } {
                        drop.push(*key);
                        houses.push(*id);
                    }
                    continue;
                }
                if let Some(why) = wrong(kind, value) {
                    errors.push(format!("{label}: {why}"));
                    continue;
                }
                if has.as_deref() == Some(value) || (has.is_none() && *kind != Kind::Secret && js::trim(&std::env::var(key).unwrap_or_default()) == value) {
                    continue;
                }
                put.push((*key, value.to_string(), *kind == Kind::Secret));
                houses.push(*id);
            }
        }
        if put.iter().any(|p| p.2) && crate::settings::seal("x").is_none() {
            errors.push("No encryption key on the server (SETTINGS_ENCRYPTION_KEY or SESSION_SECRET) — secrets cannot be saved.".into());
        }
        if !errors.is_empty() {
            return self.tell(SETUP, errors.join("\n"));
        }
        for (key, value, secret) in &put {
            let kept = if *secret { crate::settings::seal(value)? } else { value.clone() };
            self.run("INSERT INTO provider_settings (env_key, value, is_secret, updated_by, updated_at) VALUES ($1, $2, $3, $4, NOW()) ON CONFLICT (env_key) DO UPDATE SET value = EXCLUDED.value, is_secret = EXCLUDED.is_secret, updated_by = EXCLUDED.updated_by, updated_at = NOW()", &[key, &kept, secret, &self.me]).await?;
        }
        // পুরনো চাবিতে লেখা গোপন মান নতুন চাবিতে
        for r in stored.iter().filter(|r| r["is_secret"] == true) {
            let key = r["env_key"].as_str()?;
            if put.iter().any(|p| p.0 == key) {
                continue;
            }
            if let Some((v, Some(which))) = crate::settings::opened(r["value"].as_str().unwrap_or("")) {
                if Some(which) != crate::settings::current() {
                    self.run("UPDATE provider_settings SET value = $2 WHERE env_key = $1", &[&key, &crate::settings::seal(&v)?]).await?;
                }
            }
        }
        if !drop.is_empty() {
            self.run("DELETE FROM provider_settings WHERE env_key = ANY($1)", &[&drop]).await?;
        }
        if put.is_empty() && drop.is_empty() {
            return Some(Done::to(SETUP).say("Nothing changed.".into()));
        }
        // Node-এর ক্রমে: আগে বসানোগুলো, পরে মোছাগুলো
        let changed: Vec<String> = put.iter().map(|p| p.0).chain(drop).map(String::from).collect();
        let mut order = Vec::new();
        for c in &changed {
            let id = FIELDS.iter().find(|(_, l)| l.iter().any(|k| k.0 == c))?.0;
            if !order.contains(&id) {
                order.push(id);
            }
        }
        Some(Done { later: Some(crate::desk::Later::House(Act::Setup(changed, order))), ..Done::default() })
    }
}

/// কেন এই প্রোভাইডার বন্ধ
pub fn problems(v: &Vendor) -> Vec<String> {
    match v {
        Vendor::Scorpio(c) => c.problems(),
        Vendor::House(House::Live(c)) => c.problems(),
        Vendor::House(House::Dbg(c)) => c.problems(),
    }
}
/// "Super Ace", "super-ace" → "superace"
fn plain(s: &str) -> String {
    s.to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect()
}
/// হোম পাতার জনপ্রিয় গেম, তালিকার ক্রমে, শেষ পরীক্ষার ফলসহ (services/gameLaunchStatus.js popularGames)
pub async fn favourites(pool: &Arc<Db>) -> Option<Vec<Value>> {
    let own: Vec<String> = std::env::var("HOME_POPULAR_GAMES").unwrap_or_default().split(',').map(|s| js::trim(s).to_string()).filter(|s| !s.is_empty()).collect();
    let names: Vec<String> = if own.is_empty() { serde_json::from_str(include_str!("../sql/popular_games.json")).unwrap_or_default() } else { own };
    let names: Vec<String> = names.iter().map(|n| plain(n)).collect();
    let list = rows(
        &**pool.get().await?,
        "SELECT g.id, g.name, g.provider_game_id, g.sub_category AS studio, s.ok, s.error, s.checked_at FROM games g LEFT JOIN game_launch_status s ON s.provider = g.provider AND s.provider_game_id = g.provider_game_id
          WHERE g.is_active = true AND g.admin_disabled = false AND g.provider = 'scorpio' AND g.provider_game_id IS NOT NULL",
        &[],
    )
    .await?;
    let text = |g: &Value, k: &str| g[k].as_str().unwrap_or("").to_string();
    let mut list: Vec<(usize, String, i64, Value)> = list.into_iter().filter_map(|g| Some((names.iter().position(|n| !n.is_empty() && *n == plain(&text(&g, "name")))?, text(&g, "studio"), g["id"].as_i64()?, g))).collect();
    list.sort_by(|a, b| (a.0, &a.1, a.2).cmp(&(b.0, &b.1, b.2)));
    list.dedup_by(|b, a| a.0 == b.0 && a.1 == b.1);
    Some(list.into_iter().map(|g| g.3).collect())
}
async fn popular(pool: &Arc<Db>, me: i32) -> Result<(usize, usize, Vec<String>), String> {
    let lost = || String::from("ডাটাবেস");
    let Vendor::Scorpio(c) = crate::sync::vendor(pool, "scorpio").await? else { return Err(lost()) };
    if !c.ready() {
        return Err("Scorpio is not configured".into());
    }
    let text = |g: &Value, k: &str| g[k].as_str().unwrap_or("").to_string();
    let list = favourites(pool).await.ok_or_else(lost)?;
    let (mut ok, mut failed) = (0, Vec::new());
    for g in &list {
        let studio = text(g, "studio");
        let id = text(g, "provider_game_id");
        let shaped = id.split_once(':').is_some_and(|(h, c)| !h.is_empty() && h.bytes().all(|b| b.is_ascii_digit()) && !c.is_empty());
        let error = if shaped { c.launch(pool, me, &id, "en").await.err().map(|e| e.short()) } else { Some("bad game id".into()) };
        let kept: Option<String> = error.as_ref().map(|e| e.chars().take(300).collect());
        if let Some(db) = pool.get().await {
            db.execute("INSERT INTO game_launch_status (provider, provider_game_id, ok, error, source, checked_at) VALUES ('scorpio', $1, $2, $3, 'check', NOW()) ON CONFLICT (provider, provider_game_id) DO UPDATE SET ok = EXCLUDED.ok, error = EXCLUDED.error, source = EXCLUDED.source, checked_at = NOW()", &[&id, &error.is_none(), &kept]).await.noted();
        }
        match error {
            None => ok += 1,
            Some(e) => failed.push(format!("{}{}: {e}", text(g, "name"), if studio.is_empty() { String::new() } else { format!(" ({studio})") })),
        }
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
    Ok((list.len(), ok, failed))
}
/// টোকেন কখনো থাকে না, শুধু শেষ চার অক্ষর (telegramConfig.js getStatus)
pub async fn status(pool: &Arc<Db>) -> Option<Value> {
    let r = first(&**pool.get().await?, "SELECT * FROM telegram_settings WHERE id = 1", &[]).await?;
    let bot = Bot::read(pool).await?;
    let (env, own) = (|k: &str| std::env::var(k).is_ok_and(|v| !v.is_empty()), r["bot_token_enc"].as_str().and_then(crate::settings::opened).is_some_and(|(v, k)| k.is_some() && !v.is_empty()));
    let mut kinds: Value = KINDS.iter().map(|k| (k.0.to_string(), Value::from(true))).collect::<serde_json::Map<_, _>>().into();
    kinds.as_object_mut()?.extend(r["categories"].as_object().cloned().unwrap_or_default());
    let ready = bot.token.is_some() && bot.chat.is_some();
    let mut v = json!({ "enabled": bot.on, "chatId": bot.chat, "categories": kinds, "tokenSource": if own { "database" } else if env("TELEGRAM_BOT_TOKEN") { "env" } else { "none" },
        "chatIdSource": if r["chat_id"].as_str().is_some_and(|c| !c.is_empty()) { "database" } else if bot.chat.is_some() { "env" } else { "none" },
        "lastTestAt": r["last_test_at"], "lastTestStatus": r["last_test_status"], "lastTestError": r["last_test_error"], "lastTestBot": r["last_test_bot"], "updatedAt": r["updated_at"], "updatedByUsername": r["updated_by_username"], "configuredInDb": r.is_object(),
        "tokenSet": bot.token.is_some(), "tokenMasked": crate::tele::hint(bot.token.as_deref()), "encryptionAvailable": crate::settings::seal("x").is_some(), "ready": ready, "active": bot.on && ready, "webhookSecretSet": env("TELEGRAM_WEBHOOK_SECRET") });
    crate::admin::stamps(&mut v);
    Some(v)
}
async fn test(pool: &Arc<Db>, message: bool) -> Value {
    let no = |e: String, bot: Value| if bot == false { json!({ "success": false, "error": e }) } else { json!({ "success": false, "error": e, "botUsername": bot }) };
    let Some(bot) = Bot::read(pool).await else { return no("Telegram API-তে পৌঁছানো যায়নি: ডাটাবেস".into(), false.into()) };
    let Some(token) = bot.token.as_deref() else { return no("Bot token সেট করা নেই।".into(), false.into()) };
    if !crate::tele::shaped(token) {
        return no("Bot token-এর ফরম্যাট সঠিক নয় (<bot_id>:<secret> হওয়া উচিত)।".into(), false.into());
    }
    let said = |s: u16, v: &Value| v["description"].as_str().filter(|d| !d.is_empty()).map_or_else(|| format!("HTTP {s}"), String::from);
    let fine = |s: u16, v: &Value| (200..300).contains(&s) && v["ok"] == true;
    let far = |f: crate::vendor::Fault| no(format!("Telegram API-তে পৌঁছানো যায়নি: {}", f.text), false.into());
    let me = match wire::call(pool, token, "getMe", &json!({})).await {
        Ok((s, v)) if fine(s, &v) => v,
        Ok((s, v)) => return no(format!("Telegram getMe ব্যর্থ: {}", said(s, &v)), false.into()),
        Err(f) => return far(f),
    };
    let name: Value = me["result"]["username"].as_str().filter(|n| !n.is_empty()).map(|n| format!("@{n}")).into();
    if message {
        let Some(chat) = &bot.chat else { return no("Chat ID সেট করা নেই — টেস্ট মেসেজ পাঠানো যায়নি।".into(), name) };
        match wire::call(pool, token, "sendMessage", &json!({ "chat_id": chat, "text": "✅ <b>Bet420 Admin</b> — Telegram ইন্টিগ্রেশন টেস্ট মেসেজ। কানেকশন ঠিক আছে।", "parse_mode": "HTML" })).await {
            Ok((s, v)) if fine(s, &v) => {}
            Ok((s, v)) => return no(format!("টেস্ট মেসেজ পাঠানো যায়নি: {}", said(s, &v)), name),
            Err(f) => return far(f),
        }
    }
    json!({ "success": true, "botUsername": name, "messageSent": message })
}

pub async fn act(pool: &Arc<Db>, a: Act, me: i32, name: &str, ip: &str, say: &Texts) -> Done {
    let audit = |action: &str, good: bool, details: Value| json!(["audit", { "action": action, "category": "settings", "status": if good { "success" } else { "failure" }, "riskLevel": "low", "details": details }]);
    match a {
        Act::Sync(only) => {
            if only.is_empty() {
                catalog::hide(pool).await;
            }
            let list = match catalog::enabled(pool).await {
                Ok(l) => l,
                Err(_) => return Done::to(PAGE).fail(say.get("admin_casino_sync_failed")),
            };
            let mut said = Vec::new();
            for (id, v) in list.iter().filter(|(id, _)| only.is_empty() || *id == only) {
                let s = catalog::one(pool, id, v).await;
                said.push(if s.error.is_none() { format!("{id}: +{}/{}/{}", s.added, s.updated, s.removed) } else { format!("{id}: {}", say.get("admin_casino_sync_failed")) });
            }
            let done = if said.is_empty() { Done::to(PAGE).fail(say.get("admin_casino_no_providers")) } else { Done::to(PAGE).say(say.get("admin_casino_sync_summary").replacen("{value}", &said.join(" | "), 1)) };
            done.log("CASINO_GAME_SYNC", format!("Manual casino game sync{}", if only.is_empty() { String::new() } else { format!(" ({only})") }))
        }
        Act::Sample { mail, to, title, body, said } => {
            let v = if mail {
                match crate::mail::out(pool, &to, &title, &body).await {
                    Ok(()) => json!({ "ok": true, "message": say.get("admin_test_email_sent").replacen("{value}", &to, 1), "success": true }),
                    Err(_) => return Done::coded(500, json!({ "success": false, "error": say.get("admin_test_send_failed") })),
                }
            } else {
                crate::mail::text(pool, &to, &body).await
            };
            Done::json(v).log("TEMPLATE_TEST_SEND", said)
        }
        Act::Popular => match popular(pool, me).await {
            Ok((n, ok, failed)) => {
                let fails = failed.iter().take(15).cloned().collect::<Vec<_>>().join(" | ");
                let text = format!("Popular games: {n} checked, {ok} open, {} failed{}", failed.len(), if fails.is_empty() { String::new() } else { format!(" — {fails}") });
                let done = if failed.is_empty() { Done::to(PAGE).say(text) } else { Done::to(PAGE).fail(text) };
                done.log("POPULAR_GAMES_CHECK", format!("checked {n}, ok {ok}, failed {}", failed.len())).job(json!(["cache", "home:casino:popular"]))
            }
            Err(e) => {
                eprintln!("popular games check error: {e}");
                Done::to(PAGE).fail("Popular games check failed: failed (ERROR) — see server log".into())
            }
        },
        Act::Setup(changed, houses) => {
            let list = changed.join(", ");
            Event { icon: "🎰", title: "গেম প্রোভাইডারের সেটিংস/ক্রেডেনশিয়াল বদলানো হয়েছে", fields: vec![("বদলানো কী".into(), list.clone())], who: Some((name, me)), ip }.send(pool).await.ok();
            let mut notes = Vec::new();
            for id in houses {
                let v = match crate::sync::vendor(pool, id).await {
                    Ok(v) => v,
                    Err(_) => {
                        notes.push(format!("{id}: saved, game sync failed (failed (ERROR) — see server log)"));
                        continue;
                    }
                };
                if let Some(first) = problems(&v).first() {
                    let hidden = match pool.get().await {
                        Some(db) => db.execute("UPDATE games SET is_active = false WHERE provider = $1 AND is_active = true", &[&id]).await.noted().unwrap_or(0),
                        None => 0,
                    };
                    notes.push(format!("{id}: saved, off — {first}{}", if hidden > 0 { format!(" ({hidden} games hidden)") } else { String::new() }));
                    continue;
                }
                if !v.enabled(id) {
                    notes.push(format!("{id}: saved, game sync failed"));
                    continue;
                }
                let s = catalog::one(pool, id, &v).await;
                notes.push(match s.error {
                    None => format!("{id}: live — {} games added, {} updated", s.added, s.updated),
                    Some(e) => format!("{id}: saved, game sync failed ({})", e.chars().take(160).collect::<String>()),
                });
            }
            Done::to(SETUP).say(format!("Saved. {}", notes.join(" | "))).log("PROVIDER_SETTINGS_UPDATE", format!("Provider settings changed: {list}")).job(json!(["providers"])).job(json!(["cache", "home:casino:popular"]))
        }
        Act::Test(message) => {
            let mut r = test(pool, message).await;
            let good = r["success"] == true;
            let (bot, error) = (r["botUsername"].as_str().map(String::from), r["error"].as_str().map(String::from));
            let kept: Option<String> = error.as_ref().map(|e| e.chars().take(500).collect());
            if let Some(db) = pool.get().await {
                let usual: Value = KINDS.iter().map(|k| (k.0.to_string(), Value::from(true))).collect::<serde_json::Map<_, _>>().into();
                db.execute("INSERT INTO telegram_settings (id, enabled, categories) VALUES (1, true, $1) ON CONFLICT (id) DO NOTHING", &[&usual]).await.noted();
                db.execute("UPDATE telegram_settings SET last_test_at = NOW(), last_test_status = $1, last_test_error = $2, last_test_bot = $3 WHERE id = 1", &[&if good { "success" } else { "failure" }, &kept, &bot]).await.noted();
            }
            r["status"] = status(pool).await.unwrap_or_default();
            let said = format!("Telegram কানেকশন টেস্ট: {}{}", if good { "সফল" } else { "ব্যর্থ" }, error.as_ref().map(|e| format!(" — {e}")).unwrap_or_default());
            Done { code: if good { 200 } else { 400 }, ..Done::json(r) }.log("TELEGRAM_CONNECTION_TEST", said).job(json!(["telegram", false])).job(audit("TELEGRAM_CONNECTION_TESTED", good, json!({ "sendMessage": message, "botUsername": bot, "error": error })))
        }
        Act::Notice(kind) => {
            let kind = kind.map(|i| KINDS[i]);
            let text = format!("🧪 <b>Bet420 Admin — টেস্ট নোটিফিকেশন</b>\nপাঠিয়েছেন: {}{}", wire::html(name), kind.map(|k| format!("\nক্যাটাগরি: {}", k.1)).unwrap_or_default());
            let r = wire::send(pool, Letter { text, kind: kind.map_or("", |k| k.0), preview: true, ..Letter::default() }).await;
            let (key, why) = (kind.map(|k| k.0), r.err());
            let said = format!("Telegram টেস্ট নোটিফিকেশন ({}): {}", key.unwrap_or("general"), why.map_or("পাঠানো হয়েছে".to_string(), |w| format!("পাঠানো হয়নি — {w}")));
            let done = match why {
                None => Done::json(json!({ "success": true, "message": say.get("admin_test_notification_sent") })),
                Some(w) => {
                    let text = match w {
                        "disabled" => "ইন্টিগ্রেশন বন্ধ আছে।".into(),
                        "not_configured" => "Bot token বা Chat ID সেট করা নেই।".into(),
                        "category_disabled" => "এই ক্যাটাগরির নোটিফিকেশন বন্ধ আছে।".into(),
                        "api_error" => say.get("admin_telegram_api_rejected"),
                        "network_error" => say.get("admin_telegram_api_unreachable"),
                        "config_error" => say.get("admin_config_load_failed"),
                        _ => say.get("admin_notification_send_failed"),
                    };
                    Done { code: 400, ..Done::json(json!({ "success": false, "error": text, "reason": w })) }
                }
            };
            done.log("TELEGRAM_TEST_NOTIFICATION", said).job(audit("TELEGRAM_TEST_NOTIFICATION_SENT", why.is_none(), json!({ "category": key, "sent": why.is_none(), "reason": why })))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        let good = |k: &Kind, v: &str| wrong(k, v).is_none();
        assert!(good(&Kind::Url, "https://a.test/x") && !good(&Kind::Url, "ftp://a") && !good(&Kind::Url, "https://a b"));
        assert!(good(&Kind::Number, "1.5") && !good(&Kind::Number, "0") && !good(&Kind::Number, "x"));
        assert!(good(&Kind::Json, "[1]") && good(&Kind::Json, "none") && !good(&Kind::Json, "{") && good(&Kind::OneOf(&["a"]), "a") && !good(&Kind::OneOf(&["a"]), "b") && !good(&Kind::Text, "a\nb"));
        assert_eq!(plain("Fire in the Hole xBomb-2"), "fireintheholexbomb2");
    }
    /// নতুন ঘর একদিকে যোগ হলে ধরা পড়ে
    #[test]
    fn same_fields_as_node() {
        let js = include_str!("../../services/providerSettings.js");
        let node: Vec<&str> = js.split("{ key: '").skip(1).map(|s| s.split('\'').next().unwrap_or("")).collect();
        assert_eq!(node, FIELDS.iter().flat_map(|(_, l)| l.iter().map(|k| k.0)).collect::<Vec<_>>());
    }
}
