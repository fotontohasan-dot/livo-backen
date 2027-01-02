//! অ্যাডমিনের টাকা ও অ্যাকাউন্টের কাজ (routes/admin.js, adminAgents.js, adminTickets.js, adminLeaderboard.js, payment.js): টাকা যোগ-বিয়োগ, ফ্রি বেট, জমা-উত্তোলন মেটানো,
//! এজেন্টের ব্যালেন্স, ডিপোজিট নাম্বার, প্রোফাইল বদল, PIN রিসেট, অ্যাডমিন বানানো ও সরানো। নিয়ম desk.rs-এর মতোই।
use livo_core::{js, money, password};
use serde_json::{json, Map, Value};

use crate::accounts::{good_username, phone, random_hex};
use crate::admin::int;
use crate::approve;
use crate::claims::below;
use crate::db::Noted;
use crate::desk::{cut, sanitize, some, Deed, Desk, Done};
use crate::pg::rows;
use crate::redact;

pub fn find(path: &str) -> Option<Deed> {
    let plain = |name, permission| Some(Deed { name, permission, ..Deed::default() });
    let step = |name, permission| Some(Deed { name, permission, recent: true, ..Deed::default() });
    let twice = |name, permission| Some(Deed { name, permission, recent: true, twice: true, ..Deed::default() });
    let till = |name, permission| Some(Deed { name, permission, recent: true, money: true, ..Deed::default() });
    let code = |name, permission, code| Some(Deed { name, permission, code, ..Deed::default() });
    let id = crate::desk::number;
    let with = |n: &str, d: Option<Deed>| id(n).and_then(|id| d.map(|d| Deed { id, ..d }));
    if let Some(p) = path.strip_prefix("/payment/admin/") {
        let side = |d: Option<Deed>| d.map(|d| Deed { side: true, ..d });
        let parts: Vec<&str> = p.split('/').collect();
        return side(match parts.as_slice() {
            ["withdrawal-window"] => plain("window-save", "withdrawal_window_manage"),
            ["payment-methods"] => code("method-add", "payment_methods_manage", "PAYMENT_METHOD_CREATE"),
            ["payment-methods", n, "update"] => with(n, code("method-edit", "payment_methods_manage", "PAYMENT_METHOD_UPDATE")),
            ["payment-methods", n, "status"] => with(n, code("method-status", "payment_methods_manage", "PAYMENT_METHOD_STATUS")),
            ["payment-methods", n, "delete"] => with(n, code("method-delete", "payment_methods_manage", "PAYMENT_METHOD_DELETE")),
            _ => None,
        });
    }
    let parts: Vec<&str> = path.strip_prefix("/admin/")?.split('/').collect();
    match parts.as_slice() {
        ["notifications", "broadcast"] => plain("broadcast", "settings_edit").map(|d| Deed { money: true, ..d }),
        ["users", n, "edit-profile"] => with(n, twice("user-edit", "users_edit")),
        ["users", n, "delete"] => with(n, plain("user-delete", "users_delete")),
        ["users", n, "clear-reset-hold"] => with(n, twice("hold-clear", "security_reset")),
        ["users", n, "withdraw-pin", "reset"] => with(n, twice("pin-reset", "security_reset")),
        ["users", n, "coins", "add"] => with(n, code("coins-add", "users_edit", "COIN_ADD")),
        ["users", n, "coins", "remove"] => with(n, code("coins-remove", "users_edit", "COIN_REMOVE")),
        ["users", n, "freebet"] => with(n, code("freebet", "users_edit", "FREEBET_GRANT")),
        ["settings", "withdraw-policy"] => code("hold-policy", "settings_edit", "WITHDRAW_POLICY_CHANGE"),
        ["settings", "commission"] => code("commission", "settings_edit", "COMMISSION_ENFORCEMENT_CHANGE"),
        ["settings", "admins", "promote"] => code("promote", "super_admin", "ADMIN_PROMOTE"),
        ["settings", "admins", n, "demote"] => with(n, code("demote", "super_admin", "ADMIN_DEMOTE")),
        ["api", "deposits", n, "approve"] => with(n, till("deposit-yes", "payments_approve")),
        ["api", "deposits", n, "reject"] => with(n, till("deposit-no", "payments_reject")),
        ["api", "withdrawals", n, "approve"] => with(n, till("withdraw-yes", "payments_approve")),
        ["api", "withdrawals", n, "reject"] => with(n, till("withdraw-no", "payments_reject")),
        ["agents", "create"] => step("agent-add", "agents_manage"),
        ["agents", n, "credit"] => with(n, till("agent-credit", "agents_manage")),
        ["agents", n, "debit"] => with(n, till("agent-debit", "agents_manage")),
        ["agents", n, "block"] => with(n, plain("agent-block", "agents_manage")),
        ["agents", n, "delete"] => with(n, step("agent-delete", "agents_manage")),
        ["agents", n, "password"] => with(n, step("agent-password", "agents_manage")),
        ["agents", n, "2fa", "reset"] => with(n, step("agent-2fa", "agents_manage")),
        ["leaderboard", n, "toggle-ban"] => with(n, plain("rank-ban", "users_ban")),
        ["leaderboard", "contest", "payouts", n, "mark-paid"] => with(n, plain("prize-paid", "users_edit")),
        ["tickets", "events"] => plain("event-add", "games_manage"),
        ["tickets", "events", n, "categories"] => with(n, plain("event-seats", "games_manage")),
        ["tickets", "events", n, "status"] => with(n, plain("event-status", "games_manage")),
        ["tickets", "orders", n, "refund"] => with(n, step("ticket-refund", "games_manage")),
        _ => None,
    }
}

const METHODS: [&str; 6] = ["bkash", "nagad", "rocket", "upay", "bank", "crypto"];
/// services/paymentMethods.js normalizeAccountNumber
fn account(method: &str, raw: &str) -> Option<String> {
    let raw = js::trim(raw);
    if !["bkash", "nagad", "rocket", "upay"].contains(&method) {
        let mut out = String::new();
        for c in raw.chars() {
            if !js::is_ws(c) {
                out.push(c);
            } else if !out.ends_with(' ') {
                out.push(' ');
            }
        }
        return ((6..=64).contains(&out.len()) && out.bytes().all(|b| b.is_ascii_alphanumeric() || b" :._-".contains(&b))).then_some(out);
    }
    let d: String = raw.chars().filter(|c| !js::is_ws(*c) && !"-().".contains(*c)).collect();
    let d = match d.strip_prefix('+').unwrap_or(&d).strip_prefix("880") {
        Some(rest) if rest.len() == 10 => format!("0{rest}"),
        _ => d,
    };
    (d.len() == 11 && d.starts_with("01") && matches!(d.as_bytes()[2], b'3'..=b'9') && d.bytes().all(|b| b.is_ascii_digit())).then_some(d)
}
fn masked(s: &str) -> String {
    let n = s.len();
    if n <= 3 { "***".into() } else { format!("{}{}", "*".repeat((n - 3).max(3)), &s[n - 3..]) }
}
/// 'HH:MM', ঘণ্টা এক বা দুই অঙ্ক
fn clock(raw: &str) -> Option<String> {
    let (h, m) = js::trim(raw).split_once(':')?;
    let good = (1..=2).contains(&h.len()) && m.len() == 2 && h.bytes().chain(m.bytes()).all(|b| b.is_ascii_digit());
    (good && h.parse::<u32>().ok()? < 24 && m.parse::<u32>().ok()? < 60).then(|| format!("{h:0>2}:{m}"))
}
/// {নাম} → মান (utils/i18n.js tf)
fn fill(text: String, list: &[(&str, &str)]) -> String {
    list.iter().fold(text, |t, (k, v)| t.replace(&format!("{{{k}}}"), v))
}

impl Desk<'_> {
    /// ফর্মের টাকার ঘর: ১ থেকে max, পূর্ণ সংখ্যা (middleware/validate.js requireAmount)
    /// টাকার ঘর; ঠিক না হলে আগের পাতায় বার্তাসহ
    pub fn amount(&self, max: i32) -> Option<i32> {
        self.taka(max).or_else(|| self.deny(self.back.clone().unwrap_or_else(|| "/admin".into()), "validate_invalid_amount"))
    }
    pub fn taka(&self, max: i32) -> Option<i32> {
        let n = match self.f.raw("amount") {
            serde_json::Value::Null => return None,
            v => js::number(&js::string(v)),
        };
        (n.fract() == 0.0 && (1.0..=f64::from(max)).contains(&n)).then_some(n as i32)
    }
    fn alert(&self, icon: &str, title: &str, fields: Value) -> Value {
        json!(["alert", { "icon": icon, "title": title, "fields": fields }])
    }
    /// একই স্টাফ রিসেট কোড দেখা ও PIN/হোল্ড তোলা দুটোই করতে পারে না (services/securityResetGuard.js)
    async fn claim(&self, user: i32, action: &str) -> Option<()> {
        self.tx.query_one("SELECT pg_advisory_xact_lock(hashtext($1))::text", &[&format!("security-reset:{user}")]).await.noted()?;
        let clash = self
            .row("SELECT 1 AS x FROM security_reset_actions WHERE user_id = $1 AND admin_id = $2 AND action = 'code_viewed' UNION ALL SELECT 1 FROM password_reset_requests WHERE user_id = $1 AND revealed_by = $2 LIMIT 1", &[&user, &self.me])
            .await?;
        // মালিক একাই দুটো করতে পারেন; খাতায় দুটোই লেখা থাকে
        (self.who.top || clash.is_null()).then_some(()).or_else(|| self.deny(if action == "pin_reset" { self.from("/admin") } else { format!("/admin/users/{user}") }, "admin_reset_same_staff"))?;
        self.run("INSERT INTO security_reset_actions (user_id, admin_id, action) VALUES ($1, $2, $3)", &[&user, &self.me, &action]).await.map(|_| ())
    }
    /// ইউজারের সব সেশন বাতিল (services/deviceTracking.js revokeAllOtherSessions); ফেরত: বন্ধ হওয়া সেশনগুলো
    pub async fn sign_off(&self, user: i32) -> Option<Vec<Value>> {
        // এজেন্টের নিজের নামে এই সারিগুলো খোলে না; মালিকানা আগেই যাচাই করা
        crate::db::wide(self.tx, Some("job")).await?;
        self.run("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL", &[&user]).await?;
        let list = rows(self.tx, "UPDATE device_sessions SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL AND sid <> '' RETURNING sid::text", &[&user]).await?;
        let sids: Vec<Value> = list.into_iter().map(|r| r["sid"].clone()).collect();
        self.run("DELETE FROM user_sessions WHERE sid = ANY($1::text[])", &[&sids.iter().filter_map(|s| s.as_str().map(String::from)).collect::<Vec<_>>()]).await?;
        crate::db::wide(self.tx, None).await?;
        Some(sids)
    }
    async fn language(&self, user: i32) -> Option<std::sync::Arc<crate::texts::Texts>> {
        let l = self.row("SELECT preferred_language::text AS l FROM users WHERE id = $1", &[&user]).await?;
        self.languages.get(l["l"] == "en")
    }
    async fn notice(&self, user: i32, title: &str, message: &str, kind: &str) -> Option<Value> {
        Some(self.row("INSERT INTO notifications (user_id, title, message, type) VALUES ($1, $2, $3, $4) RETURNING id", &[&user, &title, &message, &kind]).await?["id"].clone())
    }

    pub async fn cash(&self, d: &Deed) -> Option<Done> {
        let (f, id, me) = (self.f, d.id, self.me);
        let say = |k: &str| self.say.get(k);
        let profile = format!("/admin/users/{id}");
        Some(match d.name {
            "broadcast" => {
                let (title, message) = (f.clean("title", 150)?, f.clean("message", 500)?);
                (!title.is_empty() && !message.is_empty()).then_some(()).or_else(|| self.deny("/admin/notifications", "admin_title_and_message_required"))?;
                let kind = ["announcement", "system", "info", "success", "error"].into_iter().find(|k| f.text("type") == Some(*k)).unwrap_or("announcement");
                let n = self.run("INSERT INTO notifications (user_id, title, message, type, category) SELECT id, $1, $2, $3, 'message' FROM users", &[&title, &message, &kind]).await?;
                self.run("INSERT INTO notification_broadcasts (admin_id, admin_username, title, message, type, recipient_count) VALUES ($1,$2,$3,$4,$5,$6)", &[&me, &self.name, &title, &message, &kind, &(n as i32)]).await?;
                Done::to("/admin/notifications")
                    .say(say("admin_broadcast_sent").replacen("{value}", &n.to_string(), 1))
                    .log("NOTIFICATION_BROADCAST", format!("সব ইউজারকে ({n} জন) ব্রডকাস্ট পাঠানো হয়েছে: \"{title}\""))
                    .job(json!(["broadcast", { "title": title, "message": message, "type": kind, "category": "message" }]))
            }
            "user-edit" => {
                let old = self.row("SELECT username, email, phone FROM users WHERE id = $1 FOR UPDATE", &[&id]).await?;
                if old.is_null() {
                    return self.deny("/admin/users", "admin_user_not_found_x");
                }
                self.may_touch(id, profile.clone()).await?;
                let no = |key: &str| self.deny::<()>(profile.clone(), key);
                let was = |k: &str| old[k].as_str().map(String::from);
                let name = if f.has("username") { js::trim(f.text("username")?).to_string() } else { was("username")? };
                let email = if f.has("email") { some(js::trim(f.text("email")?)).map(String::from) } else { was("email") };
                let number = if f.has("phone") { phone(js::trim(f.text("phone")?)) } else { was("phone") };
                let (new_name, new_mail, new_phone) = (Some(&name) != was("username").as_ref(), email != was("email"), number != was("phone"));
                (!new_name || good_username(&name)).then_some(()).or_else(|| no("auth_username_format_invalid"))?;
                email.as_deref().is_none_or(|e| e.split_once('@').is_some_and(|(a, b)| !a.is_empty() && !b.contains('@') && b.char_indices().any(|(i, c)| c == '.' && i > 0 && i + 1 < b.len())) && !e.chars().any(js::is_ws)).then_some(()).or_else(|| no("auth_email_format_invalid"))?;
                (!new_phone || number.as_deref().is_none_or(|p| (8..=15).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()))).then_some(()).or_else(|| no("admin_phone_format_invalid"))?;
                (email.is_some() || number.is_some()).then_some(()).or_else(|| no("admin_email_or_phone_required"))?;
                let taken = self
                    .row(
                        "SELECT $5 AND EXISTS (SELECT 1 FROM users WHERE id <> $1 AND LOWER(username) = LOWER($2::text)) AS a, $6 AND EXISTS (SELECT 1 FROM users WHERE id <> $1 AND LOWER(email) = LOWER($3::text)) AS b, $7 AND EXISTS (SELECT 1 FROM users WHERE id <> $1 AND phone = $4::text) AS c",
                        &[&id, &name, &email, &number, &new_name, &new_mail, &new_phone],
                    )
                    .await?;
                for (k, key) in [("a", "admin_username_taken"), ("b", "admin_email_taken"), ("c", "admin_phone_taken")] {
                    if taken[k] == true {
                        no(key)?;
                    }
                }
                self.run(
                    "UPDATE users SET username=$1, email=$2, phone=$3, email_verified = CASE WHEN $5 THEN false ELSE email_verified END, verification_token = CASE WHEN $5 THEN NULL ELSE verification_token END, verification_token_expiry = CASE WHEN $5 THEN NULL ELSE verification_token_expiry END, reset_token = CASE WHEN $5 THEN NULL ELSE reset_token END, reset_token_expiry = CASE WHEN $5 THEN NULL ELSE reset_token_expiry END WHERE id=$4",
                    &[&name, &email, &number, &id, &new_mail],
                )
                .await?;
                let dash = |v: Option<String>| v.filter(|v| !v.is_empty()).unwrap_or_else(|| "—".into());
                let mut changed = Vec::new();
                if new_name {
                    changed.push(format!("username: \"{}\" → \"{name}\"", was("username")?));
                }
                if new_mail {
                    changed.push(format!("email: \"{}\" → \"{}\" (re-verification প্রয়োজন)", dash(was("email")), dash(email)));
                }
                if new_phone {
                    changed.push(format!("phone: \"{}\" → \"{}\"", dash(was("phone")), dash(number)));
                }
                if changed.is_empty() {
                    return Some(Done::to(profile).say(say("admin_no_changes")));
                }
                Done::to(profile)
                    .say(say("admin_profile_updated"))
                    .log("USER_PROFILE_EDITED", format!("ইউজার #{id}-এর প্রোফাইল তথ্য পরিবর্তন: {}", changed.join(", ")))
                    .job(self.audit("USER_PROFILE_EDITED", "security", if new_mail { "high" } else { "medium" }, json!({ "targetUserId": id, "changed": changed, "emailReVerificationRequired": new_mail })))
            }
            "user-delete" => {
                (id != me).then_some(()).or_else(|| self.deny("/admin/users", "admin_cannot_delete_self"))?;
                self.may_touch(id, "/admin/users".into()).await?;
                let u = self.row("SELECT username FROM users WHERE id = $1 FOR UPDATE", &[&id]).await?;
                if u.is_null() {
                    return self.deny("/admin/users", "admin_user_not_found_x");
                }
                let name = u["username"].as_str()?.to_string();
                let sids = self.sign_off(id).await?;
                // টাকার বা খেলার কোনো সারি থাকলে ডাটাবেস মুছতে দেয় না; তখন নাম-পরিচয় মুছে অ্যাকাউন্ট বন্ধ
                self.tx.batch_execute("SAVEPOINT gone").await.noted()?;
                let blocked = match self.tx.execute("DELETE FROM users WHERE id = $1", &[&id]).await {
                    Ok(_) => None,
                    Err(e) => {
                        let e = e.as_db_error().filter(|e| e.code().code() == "23503")?;
                        Some(e.constraint().map(String::from))
                    }
                };
                if blocked.is_some() {
                    self.tx.batch_execute("ROLLBACK TO SAVEPOINT gone").await.noted()?;
                    self.run(
                        "UPDATE users SET username = 'deleted_user_' || id, email = NULL, phone = NULL, password = '!deleted-account-no-login-possible!', is_banned = true, role = 'user', role_key = NULL, deleted_at = COALESCE(deleted_at, NOW()) WHERE id = $1",
                        &[&id],
                    )
                    .await?;
                }
                let gone = blocked.is_none();
                let message = if gone { say("admin_user_deleted_permanently").replacen("{value}", &name, 1) } else { format!("{}{}{}", say("admin_user_delete_blocked_records").replacen("{value}", &name, 1), say("admin_user_anonymized"), say("admin_financial_history_preserved")) };
                let mut out = Done::to("/admin/users").say(message);
                if !sids.is_empty() {
                    out = out.system(self.name, "ALL_OTHER_SESSIONS_REVOKED", format!("ইউজার #{id} — {}টি অন্য ডিভাইস থেকে লগআউট করা হয়েছে", sids.len()));
                }
                out.log(if gone { "USER_DELETE" } else { "USER_DEACTIVATE" }, format!("{name} (#{id}) — {} ({}টি সেশন বাতিল)", if gone { "স্থায়ীভাবে ডিলিট" } else { "অ্যানোনিমাইজ ও নিষ্ক্রিয়" }, sids.len()))
                    .job(self.audit(
                        if gone { "USER_DELETED" } else { "USER_DEACTIVATED" },
                        "security",
                        "high",
                        json!({ "targetUserId": id, "targetUsername": name, "mode": if gone { "deleted" } else { "deactivated" }, "sessionsRevoked": sids.len(), "blockedBy": blocked.flatten() }),
                    ))
                    .job(json!(["active", id]))
                    .job(json!(["gone", sids]))
            }
            "hold-clear" => {
                if self.row("SELECT 1 AS x FROM users WHERE id = $1", &[&id]).await?.is_null() {
                    return self.deny("/admin/users", "admin_user_not_found_x");
                }
                self.may_touch(id, profile.clone()).await?;
                let hours = self.row("SELECT value::text AS v FROM site_settings WHERE key = 'post_reset_hold_hours'", &[]).await?;
                let hours = crate::payments::hold_hours(hours["v"].as_str());
                let last = "GREATEST(password_reset_at, password_direct_reset_at)";
                let r = self.row(&format!("SELECT 1 AS x FROM users WHERE id = $1 AND COALESCE({last} + make_interval(hours => $2::int) > NOW() AND (post_reset_hold_cleared_at IS NULL OR post_reset_hold_cleared_at < {last}), false) FOR UPDATE"), &[&id, &hours]).await?;
                r.is_object().then_some(()).or_else(|| self.deny(profile.clone(), "aud_hold_none"))?;
                self.claim(id, "hold_cleared").await?;
                self.run("UPDATE users SET post_reset_hold_cleared_at = clock_timestamp() WHERE id = $1", &[&id]).await?;
                Done::to(profile).say(say("aud_hold_cleared")).job(self.audit("POST_RESET_HOLD_CLEARED", "security", "high", json!({ "targetUserId": id })))
            }
            "pin-reset" => {
                let to = self.back.clone()?;
                self.may_touch(id, to.clone()).await?;
                self.claim(id, "pin_reset").await?;
                let n = self.run("UPDATE users SET withdraw_pin_hash=NULL, withdraw_pin_updated_at=NOW(), withdraw_pin_admin_reset_at=clock_timestamp(), withdraw_pin_failed_attempts=0, withdraw_pin_locked_until=NULL WHERE id=$1", &[&id]).await?;
                (n == 1).then_some(())?;
                let r = self.row("INSERT INTO withdraw_pin_logs (user_id, action_type, actor_type, actor_id, actor_username, ip_address) VALUES ($1,'admin_reset','admin',$2,$3,$4) RETURNING id", &[&id, &me, &self.name, &self.ip]).await?;
                Done::to(to)
                    .say(say("admin_user_pin_reset"))
                    .log("WITHDRAW_PIN_RESET", format!("ইউজার #{id}-এর Withdraw PIN রিসেট করা হয়েছে"))
                    .job(json!(["quiet", { "action": "withdraw_pin_admin_reset", "category": "security", "riskLevel": "low", "details": { "userId": id, "actionType": "admin_reset", "legacyId": r["id"] } }]))
            }
            "coins-add" | "coins-remove" => {
                let to = self.back.clone()?;
                let amount = self.amount(10_000_000)?;
                let reason = cut(js::trim(f.text("reason")?), 200)?;
                let tail = if reason.is_empty() { String::new() } else { format!(" — কারণ: {reason}") };
                if d.name == "coins-add" {
                    let n = self.run("UPDATE users SET coins = coins + $1::int WHERE id = $2", &[&amount, &id]).await?;
                    (n == 1).then_some(())?;
                    self.run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,$2::int,'admin_add',$3)", &[&id, &amount, &some(&reason).unwrap_or("অ্যাডমিন টাকা যোগ")]).await?;
                    return Some(
                        Done::to(to)
                            .say(say("admin_coins_added"))
                            .log("COIN_ADD", format!("ইউজার #{id}-কে {amount} টাকা যোগ{tail}"))
                            .job(self.alert("💰", "অ্যাডমিন ম্যানুয়ালি টাকা যোগ করেছেন", json!([["ইউজার", format!("#{id}")], ["পরিমাণ", format!("৳{amount}")], ["কারণ", reason]]))),
                    );
                }
                let r = self.row("SELECT GREATEST(LEAST($2::int, coins), 0)::text AS n FROM users WHERE id = $1 FOR UPDATE", &[&id, &amount]).await?;
                let taken = js::number(r["n"].as_str()?);
                let shown = js::num_str(taken);
                if taken > 0.0 {
                    self.run("UPDATE users SET coins = coins - $1::text::numeric WHERE id = $2", &[&shown, &id]).await?;
                    self.run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,-($2::text::numeric),'admin_remove',$3)", &[&id, &shown, &some(&reason).unwrap_or("অ্যাডমিন টাকা কমানো")]).await?;
                }
                Done::to(to)
                    .say(say("admin_coins_removed").replacen("{value}", &shown, 1))
                    .log("COIN_REMOVE", format!("ইউজার #{id}-এর {shown} টাকা কমানো{tail}"))
                    .job(self.alert("💸", "অ্যাডমিন ম্যানুয়ালি টাকা কমিয়েছেন", json!([["ইউজার", format!("#{id}")], ["পরিমাণ", format!("৳{shown}")], ["কারণ", reason]])))
            }
            "freebet" => {
                let to = self.back.clone()?;
                let amount = self.amount(1_000_000)?;
                let mark = format!("admin:{me}:{}", random_hex(4)?);
                let n = self.run("INSERT INTO free_bets (user_id, amount, reason, status) SELECT id, $2::int, $3, 'active' FROM users WHERE id = $1", &[&id, &amount, &mark]).await?;
                (n == 1).then_some(())?;
                self.notice(id, "ফ্রি বেট!", &format!("আপনি {amount} টাকার একটি ফ্রি বেট পেয়েছেন! প্রোফাইল থেকে ক্লেইম করুন।"), "success").await?;
                Done::to(to)
                    .say(say("admin_freebet_granted").replacen("{value}", &amount.to_string(), 1))
                    .log("freebet_grant", format!("{amount} taka free bet to user #{id}"))
                    .job(self.alert("🎁", "অ্যাডমিন ফ্রি বেট দিয়েছেন", json!([["ইউজার", format!("#{id}")], ["পরিমাণ", format!("৳{amount}")]])))
            }
            "hold-policy" => {
                let raw = js::trim(f.text("post_reset_hold_hours")?);
                let hours = Some(raw).filter(|r| (1..=3).contains(&r.len()) && r.bytes().all(|b| b.is_ascii_digit())).and_then(|r| r.parse::<i32>().ok()).filter(|h| *h <= 720);
                let next = hours.or_else(|| self.deny("/admin/settings", "adms_wpolicy_invalid"))?.to_string();
                let old = self.set("post_reset_hold_hours", &next).await?.unwrap_or_else(|| "0".into());
                let out = Done::to("/admin/settings").say(say("adms_wpolicy_saved")).job(json!(["settings"]));
                if old == next { out } else { out.job(self.audit("WITHDRAW_POLICY_CHANGED", "settings", "high", json!({ "key": "post_reset_hold_hours", "old": old, "new": next, "secondFactor": self.factor }))) }
            }
            "commission" => {
                let key = "commission_enforcement_enabled";
                let next = f.text(key).and_then(|v| ["true", "false"].into_iter().find(|x| *x == v)).or_else(|| self.deny("/admin/settings", "adms_save_error"))?;
                let old = self.set(key, next).await?;
                Done::to("/admin/settings").say(say("adms_comm_saved")).job(json!(["settings"])).job(self.audit(
                    "COMMISSION_ENFORCEMENT_CHANGED",
                    "settings",
                    "high",
                    json!({ "key": key, "old": if old.as_deref() == Some("true") { "true" } else { "false" }, "new": next, "secondFactor": self.factor }),
                ))
            }
            "promote" => {
                let name = f.text("username").filter(|n| !n.is_empty())?;
                if self.only_owner().await? {
                    return self.deny("/admin/settings", "admin_owner_only");
                }
                // এজেন্ট নিজের ইউজারের পাসওয়ার্ড বদলাতে পারে; সেই ইউজার অ্যাডমিন হলে এজেন্টও প্যানেলে ঢুকত
                if self.row("SELECT 1 AS x FROM users WHERE username = $1 AND agent_id IS NOT NULL", &[&name]).await?.is_object() {
                    return self.deny("/admin/settings", "admin_agent_user_no_staff");
                }
                // মালিক থাকলে নতুন অ্যাডমিন শুরু হয় সবচেয়ে ছোট ভূমিকায়; মালিক পরে বাড়ান
                let r = self
                    .row("UPDATE users SET must_reset_password = (role <> 'admin' OR COALESCE(must_reset_password, false)), role = 'admin', role_key = COALESCE(role_key, CASE WHEN EXISTS (SELECT 1 FROM owner_account) THEN 'support' ELSE 'super_admin' END) WHERE username = $1 RETURNING id, role_key", &[&name])
                    .await?;
                if r.is_null() {
                    return Some(Done::to("/admin/settings"));
                }
                let user = int(&r["id"])?;
                Done::to("/admin/settings")
                    .log("ADMIN_PROMOTE", format!("{name} কে অ্যাডমিন করা হয়েছে"))
                    .job(json!(["cache", format!("auth:active:{user}")]))
                    .job(json!(["socket", user]))
                    .job(json!(["role", r["role_key"]]))
                    .job(self.alert("👑", "নতুন অ্যাডমিন বানানো হয়েছে", json!([["নতুন অ্যাডমিন", format!("{name} (user_id: {user})")]])))
                    .job(self.audit("ROLE_CHANGED", "role", "high", json!({ "targetUserId": user, "targetUsername": name, "newRole": "admin" })))
            }
            "demote" => {
                if id == me {
                    return Some(Done::to("/admin/settings"));
                }
                if self.not_mine(id).await? {
                    return self.deny("/admin/settings", "admin_owner_protected");
                }
                let old = self.row("SELECT role_key FROM users WHERE id = $1 FOR UPDATE", &[&id]).await?;
                if old["role_key"] == "super_admin" && self.only_owner().await? {
                    return self.deny("/admin/settings", "admin_owner_only");
                }
                self.run("UPDATE users SET role = 'user', role_key = NULL WHERE id = $1", &[&id]).await?;
                // ডিভাইসের খাতায় নেই এমন সেশনও (অ্যাডমিন লগইন); আগের কোনোটা যেন এক মুহূর্তও না চলে
                self.run("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL", &[&id]).await?;
                let known = rows(self.tx, "UPDATE device_sessions SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL RETURNING sid::text", &[&id]).await?;
                let live = rows(self.tx, "DELETE FROM user_sessions WHERE sess->'user'->>'id' = $1::text OR sid IN (SELECT sid FROM device_sessions WHERE user_id = $2) RETURNING sid::text", &[&id.to_string(), &id]).await?;
                let mut sids: Vec<Value> = Vec::new();
                for r in known.iter().chain(&live) {
                    if r["sid"].as_str().is_some_and(|s| !s.is_empty()) && !sids.contains(&r["sid"]) {
                        sids.push(r["sid"].clone());
                    }
                }
                let mut out = Done::to("/admin/settings");
                if !sids.is_empty() {
                    out = out.system("ADMIN", "ALL_SESSIONS_REVOKED", format!("ইউজার #{id} — সব সেশন বাতিল করা হয়েছে ({}টি)", sids.len()));
                }
                out.log("ADMIN_DEMOTE", format!("অ্যাডমিন আইডি #{id} থেকে অ্যাডমিন অ্যাক্সেস সরানো হয়েছে"))
                    .job(json!(["socket", id]))
                    .job(json!(["role", old["role_key"]]))
                    .job(json!(["gone", sids]))
                    .job(self.alert("⬇️", "একজন অ্যাডমিনের অ্যাক্সেস সরানো হয়েছে", json!([["সরানো অ্যাডমিন", format!("user_id: {id}")]])))
                    .job(self.audit("ROLE_CHANGED", "role", "high", json!({ "targetUserId": id.to_string(), "newRole": "user" })))
            }
            "deposit-yes" | "deposit-no" | "withdraw-yes" | "withdraw-no" => self.payment(d).await?,
            "method-add" | "method-edit" | "method-status" | "method-delete" => self.method(d).await?,
            "window-save" => {
                let list: [(&str, &str, fn(&str) -> Option<String>); 4] = [
                    ("mode", "withdrawal_window_mode", |m| ["auto", "open", "closed"].contains(&m).then(|| m.to_string())),
                    ("start", "withdrawal_window_start", clock),
                    ("end", "withdrawal_window_end", clock),
                    ("timezone", "withdrawal_window_timezone", |z| Some(js::trim(z).to_string())),
                ];
                let mut seen = Map::new();
                if f.has("timezone") && self.row("SELECT 1 AS x FROM pg_timezone_names WHERE name = $1", &[&js::trim(f.text("timezone")?)]).await?.is_null() {
                    return self.deny("/payment/admin/withdrawal-window", "common_save_failed");
                }
                for (field, key, read) in list {
                    if f.has(field) {
                        let raw = f.text(field)?;
                        self.set(key, &read(raw).or_else(|| self.deny("/payment/admin/withdrawal-window", "common_save_failed"))?).await?;
                        seen.insert(field.into(), raw.into());
                    }
                }
                Done::to("/payment/admin/withdrawal-window").say(say("tg_saved")).job(self.audit("WITHDRAWAL_WINDOW_UPDATED", "settings", "medium", seen.into()))
            }
            n if n.starts_with("agent-") => self.agent(d).await?,
            "rank-ban" => {
                let r = self.row("UPDATE users SET is_banned = NOT COALESCE(is_banned, false), banned_by_agent = false WHERE id = $1 AND role = 'user' AND role_key IS NULL AND NOT EXISTS (SELECT 1 FROM owner_account o WHERE o.user_id = users.id) RETURNING is_banned, username", &[&id]).await?;
                let mut query = String::new();
                for k in ["page", "search", "status"] {
                    if let Some(v) = some(f.text(k)?) {
                        query.push_str(&format!("{k}={}&", crate::panel::encode(v)));
                    }
                }
                if r.is_null() {
                    return self.stop(Done::to(format!("/admin/leaderboard?{query}error={}", crate::desk::encode(&say("admin_user_not_found_dot")))));
                }
                let (banned, name) = (r["is_banned"] == true, r["username"].as_str()?);
                Done::to(format!("/admin/leaderboard?{query}saved=1"))
                    .log(if banned { "USER_BAN" } else { "USER_UNBAN" }, format!("লিডারবোর্ড পেজ থেকে {name} (#{id}) কে {} করা হয়েছে", if banned { "ব্যান" } else { "আনব্যান" }))
                    .job(json!(["cache", "leaderboard:top50"]))
                    .job(self.audit(if banned { "USER_BANNED" } else { "USER_UNBANNED" }, "security", if banned { "high" } else { "medium" }, json!({ "userId": id, "username": name, "source": "admin_leaderboard" })))
            }
            "prize-paid" => {
                let months = crate::reads::parse_int(f.text("months")?).filter(|m| *m != 0).unwrap_or(1);
                let notes = match f.text("notes")? {
                    "" => None,
                    n => Some(cut(js::trim(n), 300)?),
                };
                let r = self
                    .row("UPDATE referral_contest_payouts SET status = 'paid', paid_at = NOW(), paid_by = $2, paid_by_username = $3, notes = $4 WHERE id = $1 AND status = 'pending' RETURNING contest_month, rank, username, prize_label", &[&id, &me, &self.name, &notes])
                    .await?;
                if r.is_null() {
                    return self.stop(Done::to(format!("/admin/leaderboard/contest/payouts?months={months}&error={}", crate::desk::encode(&say("admin_record_not_found_or_paid")))));
                }
                Done::to(format!("/admin/leaderboard/contest/payouts?months={months}&saved=1"))
                    .log("REFERRAL_CONTEST_PAYOUT_MARKED_PAID", format!("রেফারেল কনটেস্ট প্রাইজ প্রদান নিশ্চিত: {} মাসের #{} স্থান ({}, {})", r["contest_month"].as_str().unwrap_or("null"), r["rank"], r["username"].as_str().unwrap_or("null"), r["prize_label"].as_str().and_then(some).unwrap_or("—")))
                    .job(self.audit("REFERRAL_CONTEST_PAYOUT_MARKED_PAID", "financial", "medium", json!({ "payoutId": id, "contestMonth": r["contest_month"], "rank": r["rank"], "username": r["username"], "prize": r["prize_label"] })))
            }
            "event-add" => {
                let title = cut(js::trim(f.text("title")?), 200).filter(|t| !t.is_empty())?;
                let date = f.text("event_date")?;
                let b = date.as_bytes();
                (matches!(b.len(), 10 | 16 | 19) && b.iter().enumerate().all(|(i, c)| match i { 4 | 7 => *c == b'-', 10 => *c == b'T', 13 | 16 => *c == b':', _ => c.is_ascii_digit() })).then_some(())?;
                let t = |k: &str| f.text(k).map(some);
                let r = self
                    .row(
                        "INSERT INTO ticket_events (title, competition, home_team, away_team, venue, city, country, event_date, banner_url) VALUES ($1,$2,$3,$4,$5,$6,$7,($8::text)::timestamptz,$9) RETURNING id, title",
                        &[&title, &t("competition")?, &t("home_team")?, &t("away_team")?, &t("venue")?, &t("city")?, &t("country")?, &date, &t("banner_url")?],
                    )
                    .await?;
                Done::to("/admin/tickets").say(say("admin_ticket_event_created")).log("TICKET_EVENT_CREATED", redact::text(&format!("{title} (#{})", int(&r["id"])?))).job(json!(["hosts"]))
            }
            "event-seats" => {
                let name = cut(js::trim(f.text("name")?), 100)?;
                let read = |k: &str, min: i64, max: i64, decimals: i64| money::parse_number(&json!({ "raw": f.text(k)?, "min": min, "max": max, "decimals": decimals })).as_f64();
                let each = if f.text("max_per_user")?.is_empty() { Some(4.0) } else { read("max_per_user", 1, 100, 0) };
                let (price, seats) = (read("price", 0, 1_000_000, 2), read("total_qty", 1, 1_000_000, 0));
                let (Some(each), Some(price), Some(seats), false) = (each, price, seats, name.is_empty()) else { return self.deny("/admin/tickets", "admin_number_invalid") };
                self.run(
                    "INSERT INTO ticket_categories (event_id, name, price, total_qty, max_per_user) VALUES ($1::int,$2,$3::float8::numeric,$4::float8::int,$5::float8::int)",
                    &[&id, &name, &price, &seats, &each],
                )
                .await?;
                Done::to("/admin/tickets").say(say("admin_ticket_category_added"))
            }
            "event-status" => {
                let status = ["on_sale", "paused", "closed"].into_iter().find(|s| f.text("status") == Some(*s)).unwrap_or("paused");
                self.run("UPDATE ticket_events SET status = $1 WHERE id = $2::int", &[&status, &id]).await?;
                Done::to("/admin/tickets").say(say("admin_ticket_status_changed")).log("TICKET_EVENT_STATUS", format!("Event #{id} -> {status}"))
            }
            "ticket-refund" => {
                let o = self.row("SELECT order_ref, qty, category_id, total, user_id, status FROM ticket_orders WHERE id = $1::int FOR UPDATE", &[&id]).await?;
                (o["status"] == "paid").then_some(())?;
                let (user, total, name) = (int(&o["user_id"])? as i32, o["total"].as_str()?, o["order_ref"].as_str()?);
                self.run("UPDATE issued_tickets SET status = 'void' WHERE order_id = $1::int", &[&id]).await?;
                self.run("UPDATE ticket_categories SET sold_qty = GREATEST(sold_qty - $1::int, 0) WHERE id = $2::bigint", &[&(int(&o["qty"])? as i32), &int(&o["category_id"])?]).await?;
                self.run("UPDATE ticket_orders SET status = 'refunded' WHERE id = $1::int", &[&id]).await?;
                self.run("UPDATE users SET coins = coins + $1::text::numeric WHERE id = $2", &[&total, &user]).await?;
                self.run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,$2::text::numeric,'ticket_refund',$3)", &[&user, &total, &format!("টিকেট রিফান্ড {name}")]).await?;
                Done::to("/admin/tickets").say(say("admin_ticket_refunded").replacen("{value}", name, 1)).log("TICKET_ORDER_REFUNDED", redact::text(&format!("{name} — ৳{total}")))
            }
            _ => return self.judge(d).await,
        })
    }

    /// সেটিং বসিয়ে আগের মানটা ফেরায়
    async fn set(&self, key: &str, value: &str) -> Option<Option<String>> {
        let old = self.row("SELECT value::text AS v FROM site_settings WHERE key = $1 FOR UPDATE", &[&key]).await?;
        self.run("INSERT INTO site_settings (key, value, updated_at) VALUES ($1, $2, NOW()) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()", &[&key, &value]).await?;
        Some(old["v"].as_str().map(String::from))
    }

    /// /admin/api/deposits ও withdrawals: জমা বা উত্তোলন মেটানো
    async fn payment(&self, d: &Deed) -> Option<Done> {
        let (f, id) = (self.f, d.id);
        let till = approve::Desk { tx: self.tx, tz: self.tz };
        let a = till.locked(id).await?.filter(|a| a.deposit == d.name.starts_with("deposit")).or_else(|| self.refuse(400, json!({ "success": false, "error": self.say.get("payment_request_not_found_or_processed") })))?;
        let yes = d.name.ends_with("yes");
        let (word, thing) = if a.deposit { ("Deposit", "depositId") } else { ("Withdrawal", "withdrawId") };
        let mut details = json!({ thing: id, "userId": a.user, "amount": a.amount });
        let (note, action, log) = if yes && a.deposit {
            (till.credit(&a).await?.into(), "DEPOSIT_APPROVED", ("deposit_approve", format!("{word} #{id} approved")))
        } else if yes {
            let txn = match f.text("txn")? {
                "" => None,
                t => Some(sanitize(t, 120)?),
            };
            self.run("UPDATE payment_requests SET status='approved', transaction_id=COALESCE($1, transaction_id), updated_at=NOW() WHERE id=$2", &[&txn.as_deref().and_then(some), &id]).await?;
            let tail = txn.as_deref().and_then(some).map_or(String::new(), |t| format!(" Ref: {t}"));
            details["txn"] = txn.into();
            (self.notice(a.user, "উইথড্র অনুমোদন", &format!("আপনার {} টাকার উইথড্র সম্পন্ন হয়েছে!{tail}", a.amount), "success").await?, "WITHDRAW_APPROVED", ("withdraw_approve", format!("{word} #{id} approved")))
        } else {
            let reason = f.clean("reason", 300)?;
            if !a.deposit {
                let n = self.run("UPDATE users SET coins = coins + $1::text::numeric WHERE id = $2", &[&a.amount, &a.user]).await?;
                (n == 1).then_some(())?;
                self.run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::text::numeric, 'withdraw_refund', 'বাতিলকৃত উইথড্র ফেরত')", &[&a.user, &a.amount]).await?;
            }
            self.run("UPDATE payment_requests SET status='rejected', updated_at=NOW() WHERE id=$1", &[&id]).await?;
            let own = self.language(a.user).await?;
            let (title, text) = if a.deposit { ("admin_deposit_cancelled_title", "notif_deposit_cancelled") } else { ("admin_withdraw_cancelled_title", "notif_withdraw_cancelled") };
            let tail = if reason.is_empty() { String::new() } else { fill(own.get("notif_reason_prefix"), &[("reason", &reason)]) };
            let note = self.notice(a.user, &own.get(title), &format!("{}{tail}", fill(own.get(text), &[("amount", &a.amount)])), "error").await?;
            details["reason"] = reason.clone().into();
            let log = (if a.deposit { "deposit_reject" } else { "withdraw_reject" }, format!("{word} #{id} rejected: {reason}"));
            (note, if a.deposit { "DEPOSIT_REJECTED" } else { "WITHDRAW_REJECTED" }, log)
        };
        let risk = if yes && !a.deposit && a.amount.parse::<f64>().ok()? >= 10_000.0 { "medium" } else { "low" };
        let out = Done::json(json!({ "success": true })).log(log.0, log.1).job(self.audit(action, "financial", risk, details)).job(json!(["push", note]));
        Some(if yes && a.deposit { out.job(json!(["referral", a.user, id])) } else { out })
    }

    /// ডিপোজিট নাম্বার যোগ, বদল, চালু-বন্ধ, মোছা
    async fn method(&self, d: &Deed) -> Option<Done> {
        let (f, me) = (self.f, self.me);
        const PAGE: &str = "/payment/admin/payment-methods";
        let to = Done::to(PAGE);
        if d.name == "method-status" && !["active", "inactive"].contains(&f.text("status")?) {
            return self.tell(PAGE, "অবৈধ স্ট্যাটাস।");
        }
        let old = match d.name {
            "method-add" => Value::Null,
            _ => self.row("SELECT * FROM payment_methods WHERE id = $1 AND deleted_at IS NULL FOR UPDATE", &[&d.id]).await?,
        };
        if old.is_null() && d.name != "method-add" {
            return self.tell(PAGE, "পেমেন্ট মেথড পাওয়া যায়নি।");
        }
        let only = d.name == "method-status";
        let pick = |field: &str, col: &str| if !only && f.has(field) { Some(f.text(field)?.to_string()) } else { Some(old[col].as_str().unwrap_or("").to_string()) };
        let (action, event, new) = if d.name == "method-delete" {
            self.run("UPDATE payment_methods SET deleted_at = NOW(), status = 'inactive', updated_by = $1, updated_at = NOW() WHERE id = $2", &[&me, &d.id]).await?;
            ("deleted", "PAYMENT_METHOD_DELETED", old.clone())
        } else {
            let method = pick("method", "method").filter(|m| METHODS.contains(&m.as_str())).or_else(|| self.tell(PAGE, "অবৈধ পেমেন্ট মেথড।"))?;
            let adding = d.name == "method-add";
            let number = if adding || (!only && f.has("account_number")) {
                let raw = f.text("account_number")?;
                let phone = ["bkash", "nagad", "rocket", "upay"].contains(&method.as_str());
                account(&method, raw).or_else(|| self.tell(PAGE, if js::trim(raw).is_empty() { "অ্যাকাউন্ট নম্বর দিন।" } else if phone { "সঠিক ১১ ডিজিটের নম্বর দিন (01XXXXXXXXX)।" } else { "অ্যাকাউন্ট নম্বরে অবৈধ অক্ষর আছে।" }))?
            } else { old["account_number"].as_str()?.to_string() };
            let name = if adding || (!only && f.has("account_name")) {
                match f.text("account_name")? {
                    "" => None,
                    n => Some(cut(js::trim(n), 60)?),
                }
            } else {
                old["account_name"].as_str().map(String::from)
            };
            let status = if only { f.text("status")?.to_string() } else { pick("status", "status")? };
            let kind = pick("account_type", "account_type")?;
            let (good_status, good_kind) = (["active", "inactive"].contains(&status.as_str()), ["agent", "personal", "merchant"].contains(&kind.as_str()));
            let twin = self.row("SELECT 1 AS x FROM payment_methods WHERE method = $1 AND account_number = $2 AND deleted_at IS NULL AND id <> $3", &[&method, &number, &d.id]).await?.is_object();
            let twin = || (!twin).then_some(()).or_else(|| self.tell::<()>(PAGE, "এই মেথডে এই নম্বরটি ইতিমধ্যে আছে।"));
            if adding {
                twin()?;
                let (status, kind) = (if good_status { status } else { "active".into() }, if good_kind { kind } else { "personal".into() });
                let new = self.row("INSERT INTO payment_methods (method, account_number, account_name, status, account_type, created_by, updated_by) VALUES ($1, $2, $3, $4, $5, $6, $6) RETURNING *", &[&method, &number, &name, &status, &kind, &me]).await?;
                ("created", "PAYMENT_METHOD_CREATED", new)
            } else {
                good_status.then_some(()).or_else(|| self.tell(PAGE, "অবৈধ স্ট্যাটাস।"))?;
                good_kind.then_some(()).or_else(|| self.tell(PAGE, "অবৈধ অ্যাকাউন্ট ক্যাটাগরি।"))?;
                twin()?;
                let new = self.row("UPDATE payment_methods SET method = $1, account_number = $2, account_name = $3, status = $4, account_type = $5, updated_by = $6, updated_at = NOW() WHERE id = $7 RETURNING *", &[&method, &number, &name, &status, &kind, &me, &d.id]).await?;
                if only { ("status", "PAYMENT_METHOD_STATUS_CHANGED", new) } else { ("updated", "PAYMENT_METHOD_UPDATED", new) }
            }
        };
        let number = new["account_number"].as_str().filter(|n| n.is_ascii())?;
        let details = json!({ "recordId": new["id"], "method": new["method"], "accountNumberMasked": masked(number), "secondFactor": self.factor });
        let after = if action == "deleted" { Value::Null } else { new.clone() };
        let out = to.job(json!(["cache", "payment_methods:active"])).job(self.audit(event, "settings", "medium", details)).job(json!(["method", { "action": action, "before": old, "after": after, "secondFactor": self.factor }]));
        Some(match action {
            "created" => out.say(self.say.get("payment_method_created")),
            "updated" => out.say(self.say.get("payment_method_updated")),
            "deleted" => out.say(self.say.get("payment_method_deleted")),
            _ => out,
        })
    }

    /// services/agents.js: এজেন্ট তৈরি, টাকা দেওয়া-নেওয়া, ব্লক, ডিলিট
    async fn agent(&self, d: &Deed) -> Option<Done> {
        let (f, id, me) = (self.f, d.id, self.me);
        let say = |k: &str| self.say.get(k);
        let listed = f.text("back")? == "list";
        let to = |view: &str| if listed { "/admin/agents".to_string() } else { format!("/admin/agents/{id}?view={view}") };
        let secret = |name: &str, to: String| {
            let (p, again) = (f.text("password")?, f.text("confirmPassword")?);
            if p != again {
                return self.deny(to, "agent_err_password_mismatch");
            }
            let v = password::validate(&json!({ "password": p, "own": [name], "minLength": 14, "minLengthReason": "profile_password_min_length_admin" }));
            if v["valid"] == true { Some(p.to_string()) } else { self.deny(to, v["reason"].as_str().unwrap_or("agent_err_generic")) }
        };
        Some(match d.name {
            "agent-add" => {
                let name = js::trim(f.text("username")?);
                const PAGE: &str = "/admin/agents";
                (f.text("password") == f.text("confirmPassword")).then_some(()).or_else(|| self.deny(PAGE, "agent_err_password_mismatch"))?;
                good_username(name).then_some(()).or_else(|| self.deny(PAGE, "agent_err_username_format"))?;
                let hash = self.accounts.hash(&secret(name, PAGE.into())?).await?;
                if self.row("SELECT 1 AS x FROM agents WHERE LOWER(username) = LOWER($1)", &[&name]).await?.is_object() {
                    return self.deny(PAGE, "agent_err_username_taken");
                }
                let link = || (0..10).map(|_| Some(char::from(b"abcdefghjkmnpqrstuvwxyz23456789"[below(31)? as usize]))).collect::<Option<String>>();
                let r = self.row("INSERT INTO agents (username, password_hash, link_code, user_link_code, created_by) VALUES ($1, $2, $3, $4, $5) RETURNING id", &[&name, &hash, &link()?, &link()?, &me]).await?;
                let made = int(&r["id"])?;
                Done::to(format!("/admin/agents/{made}")).say(say("agent_created")).only("AGENT_CREATE", format!("এজেন্ট তৈরি: {name} (#{made})"))
            }
            "agent-credit" | "agent-debit" => {
                let give = d.name == "agent-credit";
                let amount = self.amount(10_000_000)?;
                let note = cut(js::trim(f.text("note")?), 200)?;
                let sql = if give { "UPDATE agents SET balance = balance + $2::int WHERE id = $1 AND deleted_at IS NULL RETURNING balance" } else { "UPDATE agents SET balance = balance - $2::int WHERE id = $1 AND deleted_at IS NULL AND balance >= $2::int RETURNING balance" };
                let r = self.row(sql, &[&id, &amount]).await?;
                if r.is_null() {
                    let there = self.row("SELECT 1 AS x FROM agents WHERE id = $1 AND deleted_at IS NULL", &[&id]).await?.is_object();
                    return self.deny(to("balance"), if there { "agent_err_insufficient" } else { "agent_err_not_found" });
                }
                let after = r["balance"].as_str()?;
                self.run("INSERT INTO agent_ledger (agent_id, kind, amount, balance_after, admin_id, note) VALUES ($1, $2, $3::int, $4::text::numeric, $5, $6)", &[&id, &if give { "admin_credit" } else { "admin_debit" }, &amount, &after, &me, &some(&note)]).await?;
                let after = js::num_str(js::number(after));
                let tail = if note.is_empty() { String::new() } else { format!(" — {note}") };
                let (action, text) = if give { ("AGENT_CREDIT", format!("এজেন্ট #{id}-কে {amount} টাকা দেওয়া হয়েছে (নতুন ব্যালেন্স {after}){tail}")) } else { ("AGENT_DEBIT", format!("এজেন্ট #{id} থেকে {amount} টাকা কেটে নেওয়া হয়েছে (নতুন ব্যালেন্স {after}){tail}")) };
                let (icon, title) = if give { ("💰", "অ্যাডমিন এজেন্টকে ব্যালেন্স দিয়েছেন") } else { ("💸", "অ্যাডমিন এজেন্টের ব্যালেন্স কেটে নিয়েছেন") };
                Done::to(to("balance")).say(say(if give { "agent_credit_done" } else { "agent_debit_done" })).only(action, text).job(self.alert(icon, title, json!([["এজেন্ট", format!("#{id}")], ["পরিমাণ", format!("৳{amount}")], ["নোট", note]])))
            }
            "agent-block" | "agent-delete" => {
                let gone = d.name == "agent-delete";
                let shut = gone || f.text("blocked")? == "1";
                let n = if gone { self.run("UPDATE agents SET deleted_at = NOW(), is_blocked = true, session_version = session_version + 1 WHERE id = $1 AND deleted_at IS NULL", &[&id]).await? } else { self.run("UPDATE agents SET is_blocked = $2, session_version = session_version + 1 WHERE id = $1", &[&id, &shut]).await? };
                (n == 1).then_some(()).or_else(|| self.deny(if gone { "/admin/agents".to_string() } else { to("settings") }, "agent_err_not_found"))?;
                let users: Vec<Value> = rows(self.tx, "SELECT id FROM users WHERE agent_id = $1 ORDER BY id", &[&id]).await?.into_iter().map(|r| r["id"].clone()).collect();
                let mut sids = Vec::new();
                let mut out = Done::to(if gone { "/admin/agents".into() } else { to("settings") });
                if shut {
                    for u in &users {
                        let list = self.sign_off(int(u)? as i32).await?;
                        if !list.is_empty() {
                            out = out.system("AGENT", "ALL_OTHER_SESSIONS_REVOKED", format!("ইউজার #{u} — {}টি অন্য ডিভাইস থেকে লগআউট করা হয়েছে", list.len()));
                        }
                        sids.extend(list);
                    }
                }
                let out = out.job(json!(["forget", users])).job(json!(["gone", sids]));
                if gone {
                    out.say(say("agent_deleted_done")).only("AGENT_DELETE", format!("এজেন্ট #{id} ডিলিট করা হয়েছে")).job(self.alert("🗑️", "অ্যাডমিন এজেন্ট ডিলিট করেছেন", json!([["এজেন্ট", format!("#{id}")]])))
                } else {
                    out.say(say(if shut { "agent_blocked_done" } else { "agent_unblocked_done" })).only(if shut { "AGENT_BLOCK" } else { "AGENT_UNBLOCK" }, format!("এজেন্ট #{id} {}", if shut { "ব্লক" } else { "আনব্লক" }))
                }
            }
            "agent-password" => {
                (f.text("password") == f.text("confirmPassword")).then_some(()).or_else(|| self.deny(to("settings"), "agent_err_password_mismatch"))?;
                let a = self.row("SELECT username FROM agents WHERE id = $1", &[&id]).await?;
                let name = a["username"].as_str().map(String::from).or_else(|| self.deny(to("settings"), "agent_err_not_found"))?;
                let hash = self.accounts.hash(&secret(&name, to("settings"))?).await?;
                self.run("UPDATE agents SET password_hash = $2, session_version = session_version + 1 WHERE id = $1", &[&id, &hash]).await?;
                Done::to(to("settings")).say(say("agent_password_done")).only("AGENT_PASSWORD", format!("এজেন্ট #{id}-এর পাসওয়ার্ড বদলানো হয়েছে"))
            }
            "agent-2fa" => {
                let n = self.run("UPDATE agents SET totp_secret = NULL, totp_enabled = false, totp_last_used_step = NULL, session_version = session_version + 1 WHERE id = $1 AND deleted_at IS NULL", &[&id]).await?;
                (n == 1).then_some(()).or_else(|| self.deny(to("settings"), "agent_err_not_found"))?;
                Done::to(to("settings")).say(say("agent_2fa_reset_done")).only("AGENT_2FA_RESET", format!("এজেন্ট #{id}-এর 2FA রিসেট করা হয়েছে")).job(self.alert("🔐", "এজেন্টের 2FA রিসেট হয়েছে", json!([["এজেন্ট", format!("#{id}")]])))
            }
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(find("/admin/users/5/coins/add").map(|d| (d.name, d.id, d.code)), Some(("coins-add", 5, "COIN_ADD")));
        assert_eq!(find("/admin/agents/3/credit").map(|d| (d.name, d.recent, d.money)), Some(("agent-credit", true, true)));
        assert_eq!(find("/payment/admin/payment-methods/9/delete").map(|d| (d.name, d.side)), Some(("method-delete", true)));
        for p in ["/admin/users/0/coins/add", "/admin/users/5/coins", "/payment/admin/approve/5", "/admin/agents/x/credit"] {
            assert_eq!(find(p), None, "{p}");
        }
    }
    #[test]
    fn numbers_and_clocks() {
        assert_eq!((account("bkash", "+880 1711-111111"), account("nagad", "01211111111"), account("bank", " AC  12-34:5 ")), (Some("01711111111".into()), None, Some("AC 12-34:5".into())));
        assert_eq!((masked("01711111111"), masked("abc"), masked("abcd")), ("********111".into(), "***".into(), "***bcd".into()));
        assert_eq!((clock("7:05"), clock("23:59"), clock("24:00"), clock("7:5")), (Some("07:05".into()), Some("23:59".into()), None, None));
    }
}
