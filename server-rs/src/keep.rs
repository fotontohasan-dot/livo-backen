//! অ্যাডমিনের দেখভালের কাজ: ক্রন চালু-বন্ধ, বাইরের সেবা হাতে থামানো ও চালানো (services/autoSuspend.js), গোপন মান নতুন চাবিতে লেখা
//! (services/keyRotation.js), একই লোকের একাধিক অ্যাকাউন্ট খোঁজা (services/duplicateDetection.js)। নিয়ম desk.rs-এর মতোই: শুধু সফলটা, নইলে None।
use livo_core::js;
use serde_json::{json, Value};
use std::collections::HashMap;

use crate::accounts::unescape;
use crate::admin::int;
use crate::desk::{cut, some, Deed, Desk, Done};
use crate::vault::Act;

pub fn find(path: &str) -> Option<Deed> {
    let parts: Vec<&str> = path.strip_prefix("/admin/")?.split('/').collect();
    let named = |k: &str| unescape(&k.replace('+', "%2B")).filter(|k| !k.is_empty() && k.len() <= 100 && !k.contains('\0'));
    match parts.as_slice() {
        ["cron-jobs", key, "toggle"] => Some(Deed { name: "keep-cron", permission: "cron_jobs_manage", key: named(key)?, twice: true, ..Deed::default() }),
        ["cron-jobs", key, "run"] => crate::cron::job(key).map(|_| Deed { name: "keep-run", permission: "cron_jobs_manage", key: key.to_string(), twice: true, ..Deed::default() }),
        ["duplicate-accounts", "scan"] => Some(Deed { name: "keep-scan", permission: "bot_monitoring_manage", ..Deed::default() }),
        // adminHealthFix.js admin.js-এর আগে বসে, তাই adminActionLimiter নেই
        ["integrations", name, what @ ("suspend" | "resume")] => {
            Some(Deed { name: if *what == "suspend" { "keep-suspend" } else { "keep-resume" }, permission: "system_diagnostics_manage", key: named(name).filter(|n| stoppable(n))?, side: true, ..Deed::default() })
        }
        ["security-status", "re-encrypt"] => Some(Deed { name: "keep-reseal", permission: "system_diagnostics_manage", recent: true, side: true, ..Deed::default() }),
        ["backups", "create"] => vault("vault-create", "BACKUP_CREATE", 0),
        ["backups", "upload"] => vault("vault-upload", "BACKUP_UPLOAD", 0),
        ["backups", n, what] => {
            let id = n.parse::<i32>().ok().filter(|i| *i > 0 && i.to_string() == *n)?;
            match *what {
                "download" => vault("vault-download", "BACKUP_DOWNLOAD", id),
                "restore" => vault("vault-restore", "BACKUP_RESTORE", id),
                "delete" => vault("vault-delete", "BACKUP_DELETE", id),
                _ => None,
            }
        }
        _ => None,
    }
}
fn vault(name: &'static str, code: &'static str, id: i32) -> Option<Deed> {
    Some(Deed { name, permission: "backups_manage", code, id, ..Deed::default() })
}

/// পেমেন্ট ও ওয়ালেট কখনো থামানো যায় না
fn stoppable(name: &str) -> bool {
    name.starts_with("sports:") || name.starts_with("casino:") || matches!(name, "sms" | "email")
}
/// integrationStatus.js sanitizeError-এ বদলায় না এমন সাধারণ লেখা; গোপন মানের মতো কিছু থাকলে None (Node মোছে)
fn harmless(text: &str) -> Option<String> {
    let low = text.to_lowercase();
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    let long = text.split(|c| !word(c)).any(|w| w.len() >= 20);
    (!long && !text.contains([':', '=']) && !low.contains("bearer") && !low.contains("basic")).then_some(())?;
    (!std::env::vars_os().any(|(_, v)| v.to_str().is_some_and(|v| v.len() >= 6 && text.contains(v)))).then_some(())?;
    Some(text.split(js::is_ws).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "))
}

/// টেবিল, চাবির ঘর, গোপন ঘর, বাড়তি শর্ত
const STORES: [(&str, &str, &str, &str); 8] = [
    ("users", "id", "totp_secret", ""),
    ("agents", "id", "totp_secret", ""),
    ("provider_settings", "env_key", "value", " AND is_secret = true"),
    ("telegram_settings", "id", "bot_token_enc", ""),
    ("live_casino_accounts", "id", "login_password_enc", ""),
    ("dbg_accounts", "id", "login_password_enc", ""),
    ("sms_devices", "id", "key_enc", ""),
    ("sms_records", "id", "raw_text", ""),
];

impl Desk<'_> {
    async fn rows(&self, sql: &str) -> Option<Vec<Value>> {
        crate::pg::rows(self.tx, sql, &[]).await
    }
    pub async fn keep(&self, d: &Deed) -> Option<Done> {
        let (f, key) = (self.f, d.key.as_str());
        Some(match d.name {
            "keep-cron" => {
                let on = matches!(f.text("enabled")?, "true" | "1");
                // তালিকার বাইরের কাজ টেবিলে থাকে না (services/scheduler.js চালুর সময় মোছে)
                (self.run("UPDATE cron_jobs SET enabled=$2, updated_at=NOW() WHERE key=$1", &[&key, &on]).await? == 1).then_some(())?;
                let word = self.say.get(if on { "admin_word_active" } else { "admin_word_inactive" });
                Done::to("/admin/cron-jobs").say(self.say.get("admin_cron_job_toggled").replacen("{value1}", key, 1).replacen("{value2}", &word, 1)).log("CRON_JOB_TOGGLE", format!("Cron job \"{key}\" {} করা হয়েছে", if on { "সক্রিয়" } else { "নিষ্ক্রিয়" }))
            }
            "keep-run" => {
                let r = crate::cron::run(self.jobs?, crate::cron::job(key)?, &format!("manual:{}", self.name)).await;
                let say = self.say.get("admin_cron_job_ran").replacen("{value1}", key, 1).replacen("{value2}", &if r.status == "skipped" { "undefined".into() } else { r.ms.to_string() }, 1).replacen("{value3}", &r.message, 1);
                // কাজ হয়ে গেছে, তাই এখান থেকে সবসময় উত্তর
                let ms = if r.status == "skipped" { "undefined".to_string() } else { r.ms.to_string() };
                let mut done = Done::to("/admin/cron-jobs").log("CRON_JOB_RUN_NOW", format!("Cron job \"{key}\" ম্যানুয়ালি রান করা হয়েছে — status: {}, duration: {ms}ms", r.status));
                done.flash = Some((if r.status == "success" { "success" } else { "error" }, say));
                done
            }
            "keep-suspend" => {
                let why = cut(f.text("reason")?, 150)?;
                let why = harmless(some(&why).unwrap_or("অ্যাডমিন হাতে বন্ধ করেছেন"))?;
                let r = self
                    .row(
                        "WITH prev AS (SELECT suspended FROM integration_suspend WHERE name = $1)
                         INSERT INTO integration_suspend AS s (name, suspended, source, reason, detail, suspended_at, success_streak, suspend_count, updated_by, updated_at)
                         VALUES ($1, true, 'manual', 'manual', $2, NOW(), 0, 1, $3, NOW())
                         ON CONFLICT (name) DO UPDATE SET
                           suspended = true, source = EXCLUDED.source, reason = EXCLUDED.reason, detail = EXCLUDED.detail,
                           suspended_at = CASE WHEN s.suspended THEN s.suspended_at ELSE NOW() END, success_streak = 0,
                           suspend_count = s.suspend_count + CASE WHEN s.suspended THEN 0 ELSE 1 END, updated_by = EXCLUDED.updated_by, updated_at = NOW()
                         RETURNING COALESCE((SELECT suspended FROM prev), false) AS was",
                        &[&key, &why, &self.name],
                    )
                    .await?;
                let done = Done::to("/admin/integrations").say(self.say.get("aci_flash_suspended")).job(json!(["suspend", key]));
                let tail = if why.is_empty() { String::new() } else { format!(": {why}") };
                if r["was"] == true { done } else { done.far("INTEGRATION_SUSPENDED", format!("{key} — manual/manual{tail}")) }
            }
            "keep-resume" => {
                let r = self.row("UPDATE integration_suspend SET suspended = false, resumed_at = NOW(), success_streak = 0, updated_by = $2, updated_at = NOW() WHERE name = $1 AND suspended RETURNING reason, detail", &[&key, &self.name]).await?;
                let done = Done::to("/admin/integrations").say(self.say.get("aci_flash_resumed")).job(json!(["suspend", key]));
                let part = |k: &str, front: &str| r[k].as_str().and_then(some).map_or(String::new(), |v| format!("{front}{v}"));
                if r.is_object() { done.far("INTEGRATION_RESUMED", format!("{key} — manual{}{}", part("reason", "/"), part("detail", ": "))) } else { done }
            }
            "keep-reseal" => {
                (std::env::var("SETTINGS_ENCRYPTION_KEY").is_ok_and(|k| js::len16(&k) >= 32)).then_some(())?;
                // সীমিত ডাটাবেস ইউজারে sms_* টেবিল
                self.run("SELECT set_config('app.scope', 'staff', true)", &[]).await?;
                let mut moved = 0;
                for (table, pk, column, more) in STORES {
                    for r in self.rows(&format!("SELECT {pk}::text AS pk, {column} AS value FROM {table} WHERE {column} IS NOT NULL AND {column} <> ''{more}")).await? {
                        let (id, old) = (r["pk"].as_str()?, r["value"].as_str()?);
                        let Some((plain, with)) = crate::settings::opened(old) else { continue };
                        if with == Some("SETTINGS_ENCRYPTION_KEY") {
                            continue;
                        }
                        let new = crate::settings::seal(&plain)?;
                        (crate::settings::opened(&new)? == (plain, Some("SETTINGS_ENCRYPTION_KEY"))).then_some(())?;
                        // একই সময়ের নতুন সেভ যেন মুছে না যায়
                        moved += self.run(&format!("UPDATE {table} SET {column} = $1 WHERE {pk}::text = $2 AND {column} = $3"), &[&new, &id, &old]).await?;
                    }
                }
                Done::to("/admin/security-status").say(self.say.get("asec_reenc_done").replacen("{n}", &moved.to_string(), 1)).job(self.audit("STORED_SECRETS_REENCRYPTED", "security", "high", json!({ "moved": moved })))
            }
            n if n.starts_with("vault-") => {
                self.jobs?;
                let act = match n {
                    "vault-create" => Act::Create(f.text("type")?.into()),
                    "vault-upload" => Act::Upload(f.file("file")?.to_vec()),
                    "vault-download" => Act::Download(d.id),
                    "vault-restore" => Act::Restore(d.id),
                    _ => Act::Delete(d.id),
                };
                Done { later: Some(crate::desk::Later::Vault(act)), ..Done::default() }
            }
            "keep-scan" => self.scan().await?,
            _ => return None,
        })
    }

    /// সব ইউজারের ডিভাইস, IP ও ব্রাউজার মেলানো। কাউকে আটকায় না, শুধু চিহ্ন দেয়।
    async fn scan(&self) -> Option<Done> {
        self.run("SELECT set_config('app.scope', 'job', true)", &[]).await?;
        let index = async |sql: &str| {
            let mut map: HashMap<String, Vec<i32>> = HashMap::new();
            for r in self.rows(sql).await? {
                let users = map.entry(r["k"].as_str()?.to_string()).or_default();
                users.push(int(&r["user_id"])? as i32);
            }
            Some(map)
        };
        let ip = index("SELECT DISTINCT ip AS k, user_id FROM login_logs WHERE ip IS NOT NULL AND user_id IS NOT NULL ORDER BY user_id").await?;
        let print = index("SELECT DISTINCT device_fingerprint AS k, user_id FROM login_logs WHERE device_fingerprint IS NOT NULL AND user_id IS NOT NULL ORDER BY user_id").await?;
        let sign = index("SELECT DISTINCT device_signature AS k, user_id FROM device_sessions WHERE device_signature IS NOT NULL AND user_id IS NOT NULL ORDER BY user_id").await?;
        let browser = index("SELECT DISTINCT browser || E'\\x01' || os AS k, user_id FROM device_sessions WHERE browser IS NOT NULL AND os IS NOT NULL AND user_id IS NOT NULL ORDER BY user_id").await?;
        let users = self
            .rows(
                "SELECT u.id, u.last_ip, l.device_fingerprint, s.device_signature, s.browser, s.os FROM users u
                 LEFT JOIN (SELECT DISTINCT ON (user_id) user_id, device_fingerprint FROM login_logs WHERE device_fingerprint IS NOT NULL ORDER BY user_id, created_at DESC) l ON l.user_id = u.id
                 LEFT JOIN (SELECT DISTINCT ON (user_id) user_id, device_signature, browser, os FROM device_sessions ORDER BY user_id, last_activity DESC) s ON s.user_id = u.id ORDER BY u.id",
            )
            .await?;
        let mut done = Done::to("/admin/duplicate-accounts");
        let mut count = 0;
        for u in &users {
            let id = int(&u["id"])? as i32;
            let word = |k: &str| u[k].as_str().and_then(some);
            let others = |map: &HashMap<String, Vec<i32>>, key: Option<&str>| key.and_then(|k| map.get(k)).into_iter().flatten().copied().filter(|n| *n != id).collect::<Vec<i32>>();
            let mut device = others(&print, word("device_fingerprint"));
            for n in others(&sign, word("device_signature")) {
                if !device.contains(&n) {
                    device.push(n);
                }
            }
            let mut signals: Vec<(&str, i32, Vec<i32>, String)> = Vec::new();
            let mut add = |kind, weight, users: Vec<i32>, say: &dyn Fn(usize) -> String| {
                if !users.is_empty() {
                    let n = users.len();
                    signals.push((kind, weight, users, say(n)));
                }
            };
            add("shared_device", 40, device, &|n| format!("ডিভাইস ফিঙ্গারপ্রিন্ট {n}টি অন্য অ্যাকাউন্টে মিলেছে"));
            add("shared_ip", 25, others(&ip, word("last_ip")), &|n| format!("IP ({}) {n}টি অন্য অ্যাকাউন্টে ব্যবহৃত হয়েছে", word("last_ip").unwrap_or("")));
            if let (Some(b), Some(os)) = (word("browser"), word("os")) {
                add("shared_browser", 15, others(&browser, Some(&format!("{b}\u{1}{os}"))), &|n| format!("একই ব্রাউজার/OS ({b} · {os}) {n}টি অন্য অ্যাকাউন্টে পাওয়া গেছে"));
            }
            if signals.is_empty() {
                continue;
            }
            // একাধিক অ্যাকাউন্টে মিললে প্রতিটা বাড়তির জন্য ৮, সর্বোচ্চ ১০০
            let score = signals.iter().map(|s| i64::from(s.1) + (s.2.len() as i64 - 1) * 8).sum::<i64>().min(100) as i32;
            let mut all: Vec<i32> = Vec::new();
            let mut met = std::collections::HashSet::new();
            all.extend(signals.iter().flat_map(|s| s.2.iter().copied()).filter(|n| met.insert(*n)));
            let kinds: Vec<&str> = signals.iter().map(|s| s.0).collect();
            let why = signals.iter().map(|s| s.3.as_str()).collect::<Vec<_>>().join("; ");
            let more: Vec<Value> = signals.iter().map(|s| json!({ "type": s.0, "relatedUsers": s.2, "description": s.3 })).collect();
            self.run("INSERT INTO duplicate_account_flags (user_id, matched_user_ids, match_types, risk_score, reason, details, status) VALUES ($1, $2, $3, $4, $5, $6, 'open')", &[&id, &all, &kinds, &score, &why, &Value::from(more)]).await?;
            done = done.system("SYSTEM", "DUPLICATE_ACCOUNT_DETECTED", format!("ইউজার #{id} — Risk Score: {score} — {why}"));
            count += 1;
        }
        Some(done.say(self.say.get("admin_scan_complete").replacen("{value}", &count.to_string(), 1)).log("DUPLICATE_ACCOUNT_SCAN_RUN", format!("ম্যানুয়াল স্ক্যান চালানো হয়েছে — {count}টি নতুন ফ্ল্যাগ তৈরি হয়েছে")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(find("/admin/integrations/sports%3Aodds/suspend").map(|d| (d.name, d.key)), Some(("keep-suspend", "sports:odds".into())));
        assert!(find("/admin/integrations/payment%3Asslcommerz/suspend").is_none() && find("/admin/integrations/wallet:bkash/resume").is_none());
        assert_eq!(harmless("  রাতের   কাজ "), Some("রাতের কাজ".into()));
        for bad in ["key=abc", "https://x.test", "Bearer abc", "abcdefghijklmnopqrstuvwxyz"] {
            assert_eq!(harmless(bad), None, "{bad}");
        }
    }
}
