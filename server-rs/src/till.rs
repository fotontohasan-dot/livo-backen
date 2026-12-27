//! SMS দিয়ে ডিপোজিট মেলানোর সেটিং (routes/smsAdmin.js): ফোন জোড়া ও বাতিল, নাম্বারের অটো চালু-বন্ধ, ব্যালেন্স, সীমা, sender ও ফরম্যাট।
//! নিয়ম desk.rs-এর মতোই: শুধু সফলটা, নইলে None। নাম্বার জোড়ার সময় পুরনো SMS মেলানো হয়, সেটা Node করে।
use livo_core::{js, money};
use serde_json::{json, Map, Value};

use crate::accounts::hex;
use crate::admin::dec;
use crate::claims::below;
use crate::desk::{cut, some, Deed, Desk, Done};

const PAGE: &str = "/payment/admin/sms-deposit";
const BRANDS: [&str; 4] = ["bkash", "nagad", "rocket", "upay"];

pub fn find(path: &str) -> Option<Deed> {
    let plain = |name| Some(Deed { name, permission: "sms_deposit_manage", side: true, ..Deed::default() });
    let code = |name, code| plain(name).map(|d| Deed { code, ..d });
    let id = |s: &str| s.parse::<i32>().ok().filter(|n| *n > 0 && n.to_string() == s);
    let with = |n: &str, d: Option<Deed>| id(n).and_then(|id| d.map(|d| Deed { id, ..d }));
    let parts: Vec<&str> = path.strip_prefix("/payment/admin/sms-deposit/")?.split('/').collect();
    match parts.as_slice() {
        ["pair-code"] => code("sms-pair", "SMS_PAIR_CODE"),
        ["gate-pin"] => code("sms-pin", "SMS_GATE_PIN"),
        ["stop-all"] => plain("sms-stop"),
        ["devices", n, "revoke"] => with(n, plain("sms-revoke")),
        ["accounts", n, "off"] => with(n, plain("sms-off")),
        ["accounts", n, "mode"] => with(n, code("sms-mode", "SMS_ACCOUNT_MODE")),
        ["accounts", n, "balance"] => with(n, code("sms-balance", "SMS_ACCOUNT_BALANCE")),
        ["accounts", n, "remove"] => with(n, plain("sms-remove")),
        ["limits"] => code("sms-limits", "SMS_LIMITS"),
        ["senders"] => code("sms-senders", "SMS_SENDERS"),
        ["formats", "confirm"] => code("sms-confirm", "SMS_FORMAT_CONFIRM"),
        ["formats", "unconfirm"] => plain("sms-unconfirm"),
        _ => None,
    }
}

/// পড়তে ভুল হয় না এমন অক্ষরে এলোমেলো কোড
fn letters(n: usize, from: &[u8]) -> Option<String> {
    (0..n).map(|_| Some(char::from(from[below(from.len() as u64)? as usize]))).collect()
}
/// ledger.js label
fn label(a: &Value) -> Option<String> {
    let number: Vec<char> = a["account_number"].as_str()?.chars().collect();
    Some(format!("{} …{} ({})", a["provider"].as_str()?.to_uppercase(), number[number.len().saturating_sub(3)..].iter().collect::<String>(), a["account_type"].as_str()?))
}

impl Desk<'_> {
    pub async fn till(&self, d: &Deed) -> Option<Done> {
        if !d.name.starts_with("sms-") {
            return if d.name.starts_with("moves-") { self.moves(d).await } else if d.name.starts_with("keep-") || d.name.starts_with("vault-") { self.keep(d).await } else if d.name.starts_with("house-") { self.house(d).await } else if d.name.starts_with("telegram-") { self.tele(d).await } else { self.words(d).await };
        }
        let (f, id, me) = (self.f, d.id, self.me);
        // সীমিত ডাটাবেস ইউজারে sms_* টেবিল শুধু নির্দিষ্ট কাজের জন্য খোলে (services/rowSecurity.js)
        self.run("SELECT set_config('app.scope', 'staff', true)", &[]).await?;
        let factor = if d.code.is_empty() { Value::Null } else { "totp".into() };
        let done = |action: &str, title: &str, details: Value| {
            let shown: Vec<Value> = details.as_object().into_iter().flatten().map(|(k, v)| json!([k, if v.is_object() || v.is_array() { v.to_string().into() } else { v.clone() }])).collect();
            let mut full = details.clone();
            full["secondFactor"] = factor.clone();
            Done::to(PAGE).say(self.say.get("smsd_saved")).job(self.audit(action, "financial", "high", full)).job(json!(["alert", { "icon": "📩", "title": title, "fields": shown }]))
        };
        let mode = async |id: i32, mode: &str| {
            let a = self
                .row(
                    "UPDATE sms_accounts a SET mode = $2, updated_at = NOW() FROM (SELECT id, mode FROM sms_accounts WHERE id = $1 FOR UPDATE) old
                      WHERE a.id = old.id AND a.removed_at IS NULL AND ($2 = 'off' OR a.balance IS NOT NULL) RETURNING a.provider, a.account_number, a.account_type, a.mode, old.mode AS before",
                    &[&id, &mode],
                )
                .await?;
            Some(json!({ "account": label(&a)?, "before": a["before"], "after": a["mode"] }))
        };
        Some(match d.name {
            "sms-pair" => {
                let name: String = f.text("device_name")?.chars().map(|c| if c < ' ' || matches!(c, '<' | '>' | '\u{7f}') { ' ' } else { c }).collect();
                let name = some(&cut(&name.split(js::is_ws).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "), 60)?)?.to_string();
                let letter = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
                let (selector, secret) = (letters(4, letter)?, letters(8, letter)?);
                let r = self.row("INSERT INTO sms_pair_codes (selector, code_hash, device_name, created_by, expires_at) VALUES ($1, $2, $3, $4, NOW() + INTERVAL '10 minutes') ON CONFLICT (selector) DO NOTHING RETURNING expires_at", &[&selector, &hex(&format!("{selector}{secret}")), &name, &me]).await?;
                r.is_object().then_some(())?;
                let code = json!({ "code": format!("{selector}-{}-{}", &secret[..4], &secret[4..]), "expiresAt": r["expires_at"], "name": name });
                Done { page: Some((PAGE, json!({ "pairCode": code }))), ..Done::default() }.job(self.audit("SMS_PAIR_CODE_CREATED", "security", "high", json!({ "device": name })))
            }
            "sms-pin" => {
                let pin = f.text("pin")?;
                ((4..=8).contains(&pin.len()) && pin.bytes().all(|b| b.is_ascii_digit())).then_some(())?;
                (self.run("UPDATE sms_settings SET gate_pin_hash = $1, updated_by = $2, updated_at = NOW() WHERE id = 1", &[&hex(&format!("bet420.gate.v1\n{pin}")), &me]).await? == 1).then_some(())?;
                done("SMS_GATE_PIN_SET", "অনুবাদ অ্যাপের গেট পিন বদলানো হয়েছে", json!({ "note": "পিন বদলানো হয়েছে (পিন লগে নেই)" }))
            }
            "sms-stop" => {
                let n = self.run("UPDATE sms_accounts SET mode = 'off', updated_at = NOW() WHERE mode <> 'off'", &[]).await?;
                done("SMS_AUTO_STOP_ALL", "SMS ডিপোজিট: সব অটো বন্ধ", json!({ "stopped": n }))
            }
            "sms-revoke" => {
                let r = self.row("UPDATE sms_devices SET status = 'revoked', key_enc = NULL, revoked_at = NOW(), revoked_by = $2 WHERE id = $1 AND status = 'active' RETURNING id, name", &[&id, &me]).await?;
                r.is_object().then_some(())?;
                self.run("UPDATE sms_accounts SET mode = 'off', updated_at = NOW() WHERE device_id = $1 AND mode <> 'off'", &[&id]).await?;
                done("SMS_DEVICE_REVOKED", "পেমেন্ট ফোন বাতিল", json!({ "deviceId": r["id"], "device": r["name"] }))
            }
            "sms-off" => done("SMS_ACCOUNT_OFF", "SMS ডিপোজিট: একটা নাম্বারে অটো বন্ধ", mode(id, "off").await?),
            "sms-mode" => {
                let to = ["off", "watch", "on"].into_iter().find(|m| f.text("mode") == Some(*m))?;
                done("SMS_ACCOUNT_MODE", "SMS ডিপোজিট: নাম্বারের অবস্থা বদল", mode(id, to).await?)
            }
            "sms-balance" => {
                let raw = js::trim(f.text("balance")?);
                let (a, b) = raw.split_once('.').map_or((raw, None), |(a, b)| (a, Some(b)));
                let good = |s: &str, most: usize| (1..=most).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_digit());
                (good(a, 10) && b.is_none_or(|b| good(b, 2))).then_some(())?;
                let after = format!("{}.{:0<2}", a.trim_start_matches('0').parse::<u64>().unwrap_or(0), b.unwrap_or(""));
                let old = self.row("SELECT * FROM sms_accounts WHERE id = $1 AND removed_at IS NULL FOR UPDATE", &[&id]).await?;
                old.is_object().then_some(())?;
                self.run("UPDATE sms_records SET chain_state = 'orphan' WHERE account_id = $1 AND chain_state = 'waiting'", &[&id]).await?;
                self.run("UPDATE sms_accounts SET balance = $2::text::numeric, baseline_at = NOW(), links = 0, last_linked_at = NULL, baseline_auto = false, hold = false, hold_reason = NULL, hold_at = NULL, updated_at = NOW() WHERE id = $1", &[&id, &after]).await?;
                self.run("UPDATE sms_alerts SET active = false, at = NOW(), payload = NULL, next_try_at = NOW() WHERE key = $1 AND active", &[&format!("hold:{id}")]).await?;
                done("SMS_ACCOUNT_BALANCE", "SMS ডিপোজিট: ব্যালেন্স বসানো", json!({ "account": label(&old)?, "before": old["balance"], "after": after }))
            }
            "sms-remove" => {
                let a = self.row("UPDATE sms_accounts SET mode = 'off', removed_at = NOW(), updated_at = NOW() WHERE id = $1 AND removed_at IS NULL RETURNING provider, account_number, account_type", &[&id]).await?;
                done("SMS_ACCOUNT_REMOVED", "SMS ডিপোজিট: নাম্বার সরানো", json!({ "account": label(&a)? }))
            }
            "sms-limits" => {
                let keys = ["max_per_deposit", "max_user_day", "max_total_day"];
                let read = |k: &&str| money::parse_number(&json!({ "raw": f.text(k)?, "min": 0, "max": 10_000_000, "decimals": 0 })).as_f64();
                let next: Vec<f64> = keys.iter().map(read).collect::<Option<_>>()?;
                let old = self.row("SELECT max_per_deposit, max_user_day, max_total_day FROM sms_settings WHERE id = 1 FOR UPDATE", &[]).await?;
                let before: Vec<Value> = keys.iter().map(|k| Some(js::num(dec(&old[*k])?))).collect::<Option<_>>()?;
                let text: Vec<String> = next.iter().map(|n| js::num_str(*n)).collect();
                self.run("UPDATE sms_settings SET max_per_deposit = $1::text::numeric, max_user_day = $2::text::numeric, max_total_day = $3::text::numeric, updated_by = $4, updated_at = NOW() WHERE id = 1", &[&text[0], &text[1], &text[2], &me]).await?;
                done("SMS_LIMITS_CHANGED", "SMS ডিপোজিট: অটো-সীমা বদল", json!({ "before": before, "after": next.iter().map(|n| js::num(*n)).collect::<Vec<_>>() }))
            }
            "sms-senders" => {
                let mut next = Map::new();
                let mut all: Vec<String> = Vec::new();
                for b in BRANDS {
                    let mut list: Vec<String> = Vec::new();
                    for s in f.text(&format!("senders_{b}"))?.split(',').map(js::trim).filter(|s| !s.is_empty()) {
                        let shape = (2..=20).contains(&s.len()) && s.as_bytes()[0].is_ascii_alphanumeric() && s.bytes().all(|c| c.is_ascii_alphanumeric() || b" ._-".contains(&c));
                        // সাধারণ ফোন নাম্বার sender হতে পারে না
                        (shape && !(s.len() >= 9 && s.bytes().all(|c| c.is_ascii_digit()))).then_some(())?;
                        if !list.iter().any(|x| x == s) {
                            list.push(s.into());
                        }
                    }
                    (list.len() <= 10 && !list.iter().any(|s| all.contains(s))).then_some(())?;
                    all.extend(list.clone());
                    next.insert(b.into(), list.into());
                }
                let (next, old) = (Value::from(next), self.row("SELECT senders FROM sms_settings WHERE id = 1 FOR UPDATE", &[]).await?);
                old.is_object().then_some(())?;
                self.run("UPDATE sms_settings SET senders = $1, updated_by = $2, updated_at = NOW() WHERE id = 1", &[&next, &me]).await?;
                done("SMS_SENDERS_CHANGED", "SMS ডিপোজিট: অফিসিয়াল sender বদল", json!({ "before": old["senders"], "after": next }))
            }
            "sms-confirm" => {
                let key = f.text("format_key")?;
                let hash = crate::sms::template_hash(key)?;
                let record = f.text("record_id")?.parse::<i32>().ok().filter(|n| *n > 0)?;
                self.row("SELECT 1 AS x FROM sms_records WHERE id = $1 AND format_key = $2 AND status <> 'unknown'", &[&record, &key]).await?.is_object().then_some(())?;
                self.run(
                    "INSERT INTO sms_formats (format_key, template_hash, confirmed_by, record_id) VALUES ($1, $2, $3, $4)
                     ON CONFLICT (format_key) DO UPDATE SET template_hash = EXCLUDED.template_hash, confirmed_by = EXCLUDED.confirmed_by, record_id = EXCLUDED.record_id, confirmed_at = NOW()",
                    &[&key, &hash, &me, &record],
                )
                .await?;
                done("SMS_FORMAT_CONFIRMED", "SMS ডিপোজিট: ফরম্যাট নিশ্চিত", json!({ "format": key }))
            }
            "sms-unconfirm" => {
                let key = cut(f.text("format_key")?, 60)?;
                self.run("DELETE FROM sms_formats WHERE format_key = $1", &[&key]).await?;
                done("SMS_FORMAT_UNCONFIRMED", "SMS ডিপোজিট: ফরম্যাটের নিশ্চিতকরণ তুলে নেওয়া", json!({ "format": key }))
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
        assert_eq!(find("/payment/admin/sms-deposit/accounts/3/mode").map(|d| (d.name, d.id, d.code, d.side)), Some(("sms-mode", 3, "SMS_ACCOUNT_MODE", true)));
        assert!(find("/payment/admin/sms-deposit/accounts").is_none() && find("/payment/admin/sms-deposit/stop-all").is_some_and(|d| d.code.is_empty()));
        assert_eq!(label(&json!({ "provider": "bkash", "account_number": "01711111123", "account_type": "agent" })).as_deref(), Some("BKASH …123 (agent)"));
    }
}
