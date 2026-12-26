//! অ্যাডমিনের বাকি ছোট কাজ: গেমের তালিকা (routes/adminGames.js), সাপোর্ট চ্যাট ধরা ও শেষ করা (routes/chat.js), পাসওয়ার্ড রিসেটের কোড দেখা, নতুন API key,
//! টেমপ্লেটের নমুনা, নিজের Telegram ID আর আটকে থাকা কাজ মোছা (routes/admin.js, adminTelegram.js)। নিয়ম desk.rs-এর মতোই: শুধু সফলটা, নইলে None।
use livo_core::js;
use serde_json::{json, Map, Value};

use crate::accounts::{hex, random_hex};
use crate::admin::int;
use crate::desk::{cut, encode, some, Deed, Desk, Done};

const KINDS: [&str; 7] = ["slots", "live", "sports", "poker", "casino", "fishing", "table"];

pub fn find(path: &str) -> Option<Deed> {
    let plain = |name, permission| Some(Deed { name, permission, ..Deed::default() });
    let step = |name, permission| Some(Deed { name, permission, recent: true, ..Deed::default() });
    let id = |s: &str| s.parse::<i32>().ok().filter(|n| *n > 0 && n.to_string() == s);
    let with = |n: &str, d: Option<Deed>| id(n).and_then(|id| d.map(|d| Deed { id, ..d }));
    if let Some(p) = path.strip_prefix("/chat/admin/") {
        let (what, n) = p.split_once('/')?;
        let d = match what {
            "accept" => plain("chat-accept", "support_view"),
            "resolve" => plain("chat-resolve", "support_view"),
            _ => None,
        };
        return with(n, d.map(|d| Deed { side: true, ..d }));
    }
    let parts: Vec<&str> = path.strip_prefix("/admin/")?.split('/').collect();
    match parts.as_slice() {
        ["games", "add"] => plain("game-add", "games_manage"),
        ["games", "bulk-toggle"] => plain("game-bulk", "games_manage"),
        ["games", "sort"] => plain("game-sort", "games_manage"),
        ["games", n, "edit"] => with(n, plain("game-edit", "games_manage")),
        ["games", n, "toggle"] => with(n, plain("game-toggle", "games_manage")),
        ["games", n, "delete"] => with(n, plain("game-delete", "games_manage")),
        ["games", n, "admin-disabled"] => with(n, plain("game-disable", "games_manage")),
        ["password-resets", n, "reveal"] => with(n, step("reveal", "security_reset")),
        ["api-keys", "create"] => step("key-add", "settings_edit"),
        ["notification-templates", n, "preview"] => with(n, plain("template-preview", "settings_edit")),
        ["notification-templates", n, "test-send"] => with(n, plain("template-send", "settings_edit")),
        ["queues", "dead-letter", n, "delete"] => with(n, plain("dead-delete", "cron_jobs_manage")),
        ["telegram", "my-link"] => Some(Deed { name: "telegram-link", code: "TELEGRAM_ACCOUNT_LINK", saves: true, ..Deed::default() }),
        _ => None,
    }
}

struct Game {
    name: String,
    slug: String,
    emoji: String,
    kind: &'static str,
    provider: String,
    badge: Option<&'static str>,
}
/// routes/adminGames.js validateGame; ভুল হলে None, বার্তা Node দেয়
fn game(f: &crate::desk::Fields) -> Option<Game> {
    let get = |k: &str| f.text(k).map(js::trim);
    let safe = |s: &str| !s.contains(['<', '>', '"', '\'', '&']);
    let name = some(get("name")?).filter(|n| js::len16(n) <= 100 && safe(n))?.to_string();
    let provider = some(get("provider")?).filter(|p| js::len16(p) <= 80 && safe(p))?.to_string();
    let slug = match get("slug")? {
        "" => {
            let mut out = String::new();
            for c in name.to_lowercase().chars() {
                if c.is_ascii_lowercase() || c.is_ascii_digit() {
                    out.push(c);
                } else if !out.ends_with('-') {
                    out.push('-');
                }
            }
            out.trim_matches('-').chars().take(80).collect()
        }
        s => s.to_string(),
    };
    (!slug.is_empty() && slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')).then_some(())?;
    let emoji = if f.text("emoji")?.is_empty() { "🎮".into() } else { some(&cut(get("emoji")?, 4)?).unwrap_or("🎮").to_string() };
    let badge = match get("badge")? {
        "" => None,
        b => Some(["hot", "pop", "new", "live"].into_iter().find(|x| *x == b)?),
    };
    safe(&emoji).then_some(Game { name, slug, emoji, kind: KINDS.into_iter().find(|k| Some(*k) == get("category"))?, provider, badge })
}
/// services/templates.js interpolate
fn fill(text: &str, values: &Map<String, Value>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find("{{") {
        let inner = rest[i + 2..].trim_start_matches(js::is_ws);
        let n = inner.bytes().take_while(|b| b.is_ascii_alphanumeric() || *b == b'_').count();
        let tail = inner[n..].trim_start_matches(js::is_ws);
        match tail.strip_prefix("}}").filter(|_| n > 0) {
            Some(after) => {
                out += &rest[..i];
                match values.get(&inner[..n]) {
                    Some(v) => out += &js::string(v),
                    None => out += &rest[i..rest.len() - after.len()],
                }
                rest = after;
            }
            // "{{{ক}}": এক ঘর এগিয়ে আবার
            None => {
                out += &rest[..i + 1];
                rest = &rest[i + 1..];
            }
        }
    }
    out + rest
}

impl Desk<'_> {
    pub async fn shelf(&self, d: &Deed) -> Option<Done> {
        let (f, id, me) = (self.f, d.id, self.me);
        let say = |k: &str| self.say.get(k);
        let list = || Done::to("/admin/games");
        Some(match d.name {
            "game-add" => {
                let g = game(f)?;
                // একই slug থাকলে UNIQUE ভাঙে: Node জানায়
                let r = self
                    .row("INSERT INTO games (name, slug, emoji, category, provider, badge, sort_order, is_active) SELECT $1,$2,$3,$4,$5,$6, COALESCE(MAX(sort_order),0)+1, true FROM games RETURNING id", &[&g.name, &g.slug, &g.emoji, &g.kind, &g.provider, &g.badge])
                    .await?;
                list().say(say("admin_game_added").replacen("{value}", &g.name, 1)).log("GAME_ADDED", format!("নতুন গেম যোগ: \"{}\" (slug: {}, category: {}, id: {})", g.name, g.slug, g.kind, r["id"]))
            }
            "game-edit" => {
                let g = game(f)?;
                (self.run("UPDATE games SET name=$1, slug=$2, emoji=$3, category=$4, provider=$5, badge=$6 WHERE id=$7", &[&g.name, &g.slug, &g.emoji, &g.kind, &g.provider, &g.badge, &id]).await? == 1).then_some(())?;
                list()
                    .say(say("admin_game_updated").replacen("{value}", &g.name, 1))
                    .log("GAME_EDITED", format!("গেম এডিট: id={id} নাম=\"{}\" slug=\"{}\" category=\"{}\" provider=\"{}\" badge=\"{}\"", g.name, g.slug, g.kind, g.provider, g.badge.unwrap_or("-")))
            }
            "game-toggle" => {
                let r = self.row("UPDATE games SET is_active = NOT is_active WHERE id = $1 RETURNING name, is_active", &[&id]).await?;
                let (name, on) = (r["name"].as_str()?, r["is_active"].as_bool()?);
                let word = say(if on { "admin_word_active" } else { "admin_word_inactive" });
                Done::to(self.back.clone().filter(|b| b != "/admin").unwrap_or_else(|| "/admin/games".into()))
                    .say(say("admin_game_toggled").replacen("{value1}", name, 1).replacen("{value2}", &word, 1))
                    .log("GAME_STATUS_CHANGED", format!("গেম status পরিবর্তন: \"{name}\" (id={id}) → {}", if on { "সক্রিয়" } else { "নিষ্ক্রিয়" }))
            }
            "game-delete" => {
                let r = self.row("DELETE FROM games WHERE id = $1 RETURNING name, slug", &[&id]).await?;
                let name = r["name"].as_str()?;
                list().say(say("admin_game_deleted").replacen("{value}", name, 1)).log("GAME_DELETED", format!("গেম মুছে ফেলা হয়েছে: \"{name}\" (slug={}, id={id})", r["slug"].as_str().unwrap_or("null")))
            }
            "game-disable" => {
                let r = self.row("UPDATE games SET admin_disabled = NOT COALESCE(admin_disabled, false) WHERE id = $1 RETURNING name, admin_disabled", &[&id]).await?;
                let off = r["admin_disabled"].as_bool()?;
                Done::json(json!({ "ok": true, "adminDisabled": off })).log("GAME_ADMIN_DISABLED_TOGGLED", format!("{} -> {}", r["name"].as_str()?, if off { "disabled" } else { "enabled" }))
            }
            "game-bulk" => {
                let on = match f.text("action")? {
                    "activate" => true,
                    "deactivate" => false,
                    _ => return None,
                };
                let mut ids = Vec::new();
                for n in self.numbers("ids")? {
                    if n > 0 && !ids.contains(&n) {
                        ids.push(n);
                    }
                }
                (1..=500).contains(&ids.len()).then_some(())?;
                self.run("UPDATE games SET is_active = $1 WHERE id = ANY($2::bigint[])", &[&on, &ids]).await?;
                let (n, word) = (ids.len(), say(if on { "admin_word_active" } else { "admin_word_inactive" }));
                list()
                    .say(say("admin_games_bulk_toggled").replacen("{value1}", &n.to_string(), 1).replacen("{value2}", &word, 1))
                    .log("GAME_BULK_TOGGLE", format!("{n}টি গেম {} করা হয়েছে (ids: {})", if on { "সক্রিয়" } else { "নিষ্ক্রিয়" }, ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",")))
            }
            "game-sort" => {
                f.raw("order").is_array().then_some(())?;
                let ids = self.numbers("order")?;
                let once: std::collections::HashSet<_> = ids.iter().collect();
                (ids.len() <= 5000 && ids.iter().all(|n| *n > 0) && once.len() == ids.len()).then_some(())?;
                self.run("UPDATE games g SET sort_order = o.pos - 1 FROM UNNEST($1::bigint[]) WITH ORDINALITY AS o(id, pos) WHERE g.id = o.id", &[&ids]).await?;
                Done::json(json!({ "ok": true })).log("GAME_SORT_CHANGED", format!("গেম সর্ট অর্ডার পরিবর্তন করা হয়েছে ({}টি গেম)", ids.len()))
            }
            "chat-accept" => {
                let n = self.run("UPDATE users SET support_status = 'connected', support_status_updated_at = NOW() WHERE id = $1 AND support_status IN ('ai', 'waiting')", &[&id]).await?;
                if n == 1 {
                    Done::json(json!({ "status": "connected" })).job(json!(["support", id, "connected"]))
                } else {
                    let r = self.row("SELECT support_status::text AS s FROM users WHERE id = $1", &[&id]).await?;
                    Done::json(json!({ "status": r["s"].as_str().and_then(some).unwrap_or("connected"), "alreadyHandled": true }))
                }
            }
            "chat-resolve" => {
                self.run("UPDATE users SET support_status = 'resolved', support_status_updated_at = NOW() WHERE id = $1", &[&id]).await?;
                Done::json(json!({ "status": "resolved" })).job(json!(["support", id, "resolved"]))
            }
            "reveal" => self.reveal(id).await?,
            "key-add" => {
                let name = some(&f.clean("name", 2000).map(|n| cut(&n, 100))??)?.to_string();
                let about = f.clean("description", 2000).map(|n| cut(&n, 500))??;
                let given = f.list("scopes")?;
                let scopes: Vec<String> = given.into_iter().filter(|s| ["read:matches", "read:leaderboard", "read:tournaments"].contains(&s.as_str())).collect();
                (!scopes.is_empty()).then_some(())?;
                let days = match js::trim(f.text("expires_in_days")?) {
                    "" => None,
                    d if d.len() <= 5 && d.bytes().all(|b| b.is_ascii_digit()) => Some(d.parse::<i32>().ok()?).filter(|n| *n > 0),
                    _ => return None,
                };
                let raw = format!("lvo_{}", random_hex(32)?);
                let r = self.row("INSERT INTO api_keys (key_hash, name, description, scopes, expires_at, created_by) VALUES ($1,$2,$3,$4,NOW() + $5::int * INTERVAL '1 day',$6) RETURNING id", &[&hex(&raw), &name, &some(&about), &scopes, &days, &me]).await?;
                Done { page: Some(("/admin/api-keys", json!({ "newKey": raw }))), ..Done::default() }
                    .log("API_KEY_CREATED", format!("নতুন API key তৈরি: \"{name}\" (scopes: {})", scopes.join(", ")))
                    .job(self.audit("API_KEY_CREATED", "api", "medium", json!({ "keyId": r["id"], "name": name, "scopes": scopes })))
            }
            "template-preview" | "template-send" => {
                let t = self.row("SELECT * FROM notification_templates WHERE id = $1", &[&id]).await?;
                t.is_object().then_some(())?;
                let send = d.name == "template-send";
                (send || !f.has("variables")).then_some(())?;
                let mut values = Map::new();
                for v in t["variables"].as_array().into_iter().flatten() {
                    let k = v.as_str()?;
                    // আজকের তারিখের বাংলা লেখা Node বানায়
                    (k != "date").then_some(())?;
                    let sample = match k {
                        "name" if send => self.name.to_string(),
                        "name" => say("admin_template_preview_sample_name"),
                        "otp" => "123456".into(),
                        "amount" => "৫,০০০".into(),
                        "username" if send => self.name.to_string(),
                        "username" => "demo_user".into(),
                        k => format!("[{k}]"),
                    };
                    values.insert(k.into(), sample.into());
                }
                let shown = |k: &str| t[k].as_str().filter(|s| !s.is_empty()).map_or_else(|| t[k].clone(), |s| fill(s, &values).into());
                if !send {
                    return Some(Done::json(json!({ "success": true, "subject": shown("subject"), "body": shown("body"), "sampleVars": values })));
                }
                // ইমেইল ও SMS Node পাঠায়
                (!matches!(t["channel"].as_str()?, "email" | "sms")).then_some(())?;
                let target = js::trim(f.text("target")?);
                let user = target.parse::<i32>().ok().filter(|n| *n > 0 && n.to_string() == target)?;
                self.run("INSERT INTO notifications (user_id, title, message, type) VALUES ($1, $2, $3, 'info')", &[&user, &format!("[TEST] {}", t["name"].as_str()?), &shown("body").as_str()]).await?;
                Done::json(json!({ "ok": true, "message": say("admin_test_notification_sent_user").replacen("{value}", &user.to_string(), 1), "success": true }))
                    .log("TEMPLATE_TEST_SEND", format!("টেমপ্লেট টেস্ট-সেন্ড: {} ({}/{}) → {target}", t["template_key"].as_str()?, t["channel"].as_str()?, t["lang"].as_str()?))
            }
            "dead-delete" => {
                self.run("DELETE FROM queue_dead_letter WHERE id = $1::int", &[&id]).await?;
                Done::json(json!({ "success": true })).log("QUEUE_DLQ_DELETE", format!("Dead-letter job #{id} মুছে ফেলা হয়েছে")).job(self.audit("QUEUE_DLQ_DELETED", "queue", "medium", json!({ "jobId": id })))
            }
            "telegram-link" => {
                let raw = js::trim(f.text("telegram_user_id")?);
                (raw.is_empty() || ((5..=15).contains(&raw.len()) && raw.bytes().all(|b| b.is_ascii_digit()) && !raw.starts_with('0'))).then_some(())?;
                // অন্য কারো সাথে জোড়া থাকলে UNIQUE ভাঙে: Node জানায়
                self.run("UPDATE users SET telegram_user_id = $1::text::bigint WHERE id = $2", &[&some(raw), &me]).await?;
                let linked = !raw.is_empty();
                Done::to("/admin/telegram/my-link")
                    .say(say("tg_link_saved"))
                    .log("TELEGRAM_ACCOUNT_LINK", if linked { format!("Telegram ID {raw} যুক্ত") } else { "Telegram ID সরানো".into() })
                    .job(self.audit(if linked { "TELEGRAM_ACCOUNT_LINKED" } else { "TELEGRAM_ACCOUNT_UNLINKED" }, "settings", "high", json!({ "telegramUserId": some(raw) })))
                    .job(json!(["alert", { "icon": "📵", "title": if linked { format!("অ্যাডমিন নিজের Telegram ID যুক্ত করেছে: {raw}") } else { "অ্যাডমিন নিজের Telegram ID সরিয়েছে".into() } }]))
            }
            _ => return self.till(d).await,
        })
    }

    /// পূর্ণ সংখ্যার তালিকা, ফর্ম বা JSON থেকে
    fn numbers(&self, k: &str) -> Option<Vec<i64>> {
        let one = |v: &Value| match v {
            Value::Number(n) => n.as_i64(),
            v => v.as_str().filter(|s| !s.is_empty() && s.len() <= 15 && s.bytes().all(|b| b.is_ascii_digit()))?.parse().ok(),
        };
        match self.f.raw(k) {
            Value::Null => None,
            Value::Array(a) => a.iter().map(one).collect(),
            v => Some(vec![one(v)?]),
        }
    }

    /// রিসেট কোড শুধু এই উত্তরেই দেখা যায়; সেশন, ঠিকানা বা খাতায় যায় না (services/passwordResetCodes.js revealCode)
    async fn reveal(&self, id: i32) -> Option<Done> {
        let r = self.row("SELECT user_id FROM password_reset_requests WHERE id = $1", &[&id]).await?;
        let user = int(&r["user_id"])? as i32;
        let fine = self.row("SELECT LOWER(COALESCE(role, 'user')) = 'user' AND COALESCE(role_key, '') = '' AND agent_id IS NULL AND deleted_at IS NULL AND NOT COALESCE(is_banned, false) AS good FROM users WHERE id = $1 FOR UPDATE", &[&user]).await?;
        (fine["good"] == true).then_some(())?;
        // একই স্টাফ PIN রিসেট বা হোল্ড তোলা আর কোড দেখা, দুটোই করতে পারে না
        self.run("SELECT pg_advisory_xact_lock(hashtext($1))", &[&format!("security-reset:{user}")]).await?;
        let clash = self.row("SELECT 1 AS x FROM security_reset_actions WHERE user_id = $1 AND admin_id = $2 AND action IN ('pin_reset', 'hold_cleared') LIMIT 1", &[&user, &self.me]).await?;
        clash.is_null().then_some(())?;
        self.run("INSERT INTO security_reset_actions (user_id, admin_id, action) VALUES ($1, $2, 'code_viewed')", &[&user, &self.me]).await?;
        let r = self
            .row(
                "UPDATE password_reset_requests r SET revealed_by = COALESCE(r.revealed_by, $2), revealed_at = COALESCE(r.revealed_at, NOW()) FROM users u
                  WHERE r.id = $1 AND u.id = r.user_id AND r.status = 'pending' AND r.expires_at > NOW() RETURNING r.code_encrypted::text AS sealed, r.expires_at, u.username, u.phone",
                &[&id, &self.me],
            )
            .await?;
        let code: String = crate::settings::unseal(r["sealed"].as_str()?)?.to_uppercase().chars().filter(char::is_ascii_alphanumeric).collect();
        let code = if code.len() == 8 { format!("{}-{}", &code[..4], &code[4..]) } else { code };
        let name = r["username"].as_str()?;
        let phone = r["phone"].as_str().and_then(some);
        let text = self
            .say
            .get("admin_pwr_send_text")
            .replacen("{code}", &code, 1)
            .replacen("{n}", &crate::pages::code_minutes().to_string(), 1)
            .replacen("{url}", &format!("{}/reset-password/code?u={}", self.site.as_deref()?, encode(name)), 1);
        let digits: String = phone.unwrap_or("").chars().filter(char::is_ascii_digit).collect();
        let mobile = |d: &str| d.len() == 10 && d.starts_with('1') && matches!(d.as_bytes()[1], b'3'..=b'9');
        let abroad = if digits.strip_prefix('0').is_some_and(mobile) { format!("88{digits}") } else if mobile(&digits) { format!("880{digits}") } else { digits.strip_prefix("00").unwrap_or(&digits).to_string() };
        let wa = (8..=15).contains(&abroad.len()).then(|| format!("https://wa.me/{abroad}?text={}", encode(&text)));
        let dial: String = phone.unwrap_or("").chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
        let sms = (dial.len() >= 8).then(|| format!("sms:{dial}?body={}", encode(&text)));
        Some(
            Done { page: Some(("/admin/password-resets", json!({ "revealed": { "id": id, "code": code, "username": name, "phone": phone, "expiresAt": r["expires_at"], "waUrl": wa, "smsUrl": sms } }))), ..Done::default() }
                .log("PASSWORD_RESET_CODE_REVEALED", format!("রিসেট কোড দেখা হয়েছে — ইউজার {name} (#{user}), অনুরোধ #{id}"))
                .job(self.audit("PASSWORD_RESET_CODE_REVEALED", "auth", "high", json!({ "requestId": id, "targetUserId": user, "targetUsername": name }))),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(find("/chat/admin/accept/7").map(|d| (d.name, d.id, d.side)), Some(("chat-accept", 7, true)));
        assert_eq!((find("/admin/games/4/toggle").map(|d| d.name), find("/admin/games/04/toggle").map(|d| d.name), find("/chat/admin/accept/x").map(|d| d.name)), (Some("game-toggle"), None, None));
    }
    #[test]
    fn filling() {
        let v = json!({ "a": "১", "b": 5 });
        assert_eq!(fill("{{a}}-{{ b }}-{{c}}-{{{a}}}-{{ a b }} {{", v.as_object().unwrap()), "১-5-{{c}}-{১}-{{ a b }} {{");
    }
}
