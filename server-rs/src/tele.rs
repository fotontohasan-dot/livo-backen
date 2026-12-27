//! Telegram নোটিফিকেশনের সেটিং ও বট টোকেন (routes/adminTelegram.js, services/telegramConfig.js)।
//! নিয়ম desk.rs-এর মতোই। বার্তা পাঠায় wire.rs, webhook বসায় bot.rs।
use livo_core::js;
use serde_json::{json, Map, Value};

use crate::desk::{some, Deed, Desk, Done};

const KINDS: [&str; 6] = ["deposit", "withdraw", "support", "security", "system", "games"];
const PAGE: &str = "/admin/telegram?saved=1";

pub fn find(path: &str) -> Option<Deed> {
    let deed = |name, code| Some(Deed { name, permission: "settings_edit", code, saves: true, ..Deed::default() });
    match path.strip_prefix("/admin/telegram/")? {
        "settings" => deed("telegram-settings", "TELEGRAM_SETTINGS_UPDATE"),
        "token" => deed("telegram-token", "TELEGRAM_TOKEN_UPDATE"),
        _ => None,
    }
}

fn chat(v: &str) -> bool {
    let digits = v.strip_prefix('-').unwrap_or(v);
    ((1..=20).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit()))
        || v.strip_prefix('@').is_some_and(|n| (5..=32).contains(&n.len()) && n.as_bytes()[0].is_ascii_alphabetic() && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
}
pub fn shaped(token: &str) -> bool {
    mask(js::trim(token)).is_some()
}
/// পাতায় দেখানোর রূপ, ধরন ভুল হলেও (telegramConfig.js maskToken)
pub fn hint(token: Option<&str>) -> String {
    let Some(t) = token.map(js::trim).filter(|t| !t.is_empty()) else { return String::new() };
    let tail: String = t.chars().skip(t.chars().count().saturating_sub(4)).collect();
    match t.find(':') {
        Some(at) if at > 0 => format!("{}:••••••••{tail}", &t[..at]),
        _ if t.chars().count() <= 8 => "••••••••".into(),
        _ => format!("••••••••{tail}"),
    }
}
/// টোকেনের যতটুকু দেখানো যায়: বটের id ও শেষ ৪ অক্ষর। ধরন ভুল হলে None
fn mask(token: &str) -> Option<String> {
    let (bot, secret) = token.split_once(':')?;
    let good = (6..=12).contains(&bot.len()) && bot.bytes().all(|b| b.is_ascii_digit()) && (30..=50).contains(&secret.len()) && secret.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    good.then(|| format!("{bot}:••••••••{}", &secret[secret.len() - 4..]))
}

impl Desk<'_> {
    pub async fn tele(&self, d: &Deed) -> Option<Done> {
        let f = self.f;
        // লুকানো ঘর আর টিক-ঘর/বোতামের নাম এক: শেষেরটাই ব্যবহারকারীর
        let last = |k: &str| f.list(k).map(|l| l.last().cloned().unwrap_or_default());
        let yes = |v: &str| matches!(v.to_lowercase().as_str(), "true" | "on" | "1");
        // কোথায় জানানো হয় সেটা বদলানোর আগেই পুরনো চ্যাটে জানানো
        let warn = async |title: &str| self.ahead(json!([["warn", { "icon": "📵", "title": title }]])).await;
        let no = |key: &str| self.stop::<()>(Done::to(format!("/admin/telegram?error={}", crate::desk::encode(&self.say.get(key)))));
        let usual: Map<String, Value> = KINDS.iter().map(|k| (k.to_string(), true.into())).collect();
        self.run("INSERT INTO telegram_settings (id, enabled, categories) VALUES (1, true, $1) ON CONFLICT (id) DO NOTHING", &[&Value::from(usual.clone())]).await?;
        if d.name == "telegram-settings" {
            let to = js::trim(f.text("chat_id")?);
            (to.is_empty() || chat(to)).then_some(()).or_else(|| no("admin_chat_id_invalid"))?;
            let on = yes(&last("enabled")?);
            let kinds: Map<String, Value> = KINDS.iter().map(|k| Some((k.to_string(), matches!(last(&format!("categories[{k}]"))?.as_str(), "true" | "on" | "1").into()))).collect::<Option<_>>()?;
            let old = self.row("SELECT enabled, chat_id, categories FROM telegram_settings WHERE id = 1 FOR UPDATE", &[]).await?;
            let mut before = usual;
            before.extend(old["categories"].as_object().cloned().unwrap_or_default());
            let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
            let was = old["chat_id"].as_str().and_then(some).map(String::from).or_else(|| env("TELEGRAM_ADMIN_CHAT_ID")).or_else(|| env("TELEGRAM_CHAT_ID"));
            let changed: Vec<&str> = [("enabled", on != (old["enabled"] != false)), ("chat_id", some(to) != was.as_deref()), ("categories", kinds != before)].into_iter().filter(|c| c.1).map(|c| c.0).collect();
            warn("Telegram নোটিফিকেশন সেটিংস (chat id / চালু-বন্ধ / ক্যাটাগরি) বদলানো হচ্ছে").await?;
            self.run("UPDATE telegram_settings SET enabled = $1, chat_id = $2, categories = $3, updated_at = NOW(), updated_by = $4, updated_by_username = $5 WHERE id = 1", &[&on, &some(to), &Value::from(kinds.clone()), &self.me, &self.name]).await?;
            let said = if changed.is_empty() { "কোনো পরিবর্তন নেই".into() } else { changed.join(", ") };
            return Some(
                Done::to(PAGE)
                    .log("TELEGRAM_SETTINGS_UPDATE", format!("Telegram ইন্টিগ্রেশন সেটিংস পরিবর্তন ({said})"))
                    .job(json!(["telegram", false]))
                    .job(self.audit("TELEGRAM_SETTINGS_CHANGED", "settings", "medium", json!({ "changed": changed, "enabled": on, "categories": kinds, "chatIdSet": !to.is_empty() }))),
            );
        }
        let store = async |v: Option<String>| self.run("UPDATE telegram_settings SET bot_token_enc = $1, updated_at = NOW(), updated_by = $2, updated_by_username = $3 WHERE id = 1", &[&v, &self.me, &self.name]).await;
        if last("action")? == "clear" {
            warn("Telegram বট টোকেন মুছে ফেলা হচ্ছে").await?;
            store(None).await?;
            return Some(Done::to(PAGE).log("TELEGRAM_TOKEN_CLEARED", "Telegram bot token ডাটাবেস থেকে মুছে ফেলা হয়েছে (.env ফলব্যাক সক্রিয়)".into()).job(json!(["telegram", true])).job(self.audit("TELEGRAM_TOKEN_CLEARED", "settings", "high", json!({}))));
        }
        let token = js::trim(f.text("bot_token")?);
        let Some(shown) = mask(token) else { return no("admin_bot_token_format_invalid").and(None) };
        let Some(sealed) = crate::settings::seal(token) else { return no("admin_encryption_key_missing").and(None) };
        warn("Telegram বট টোকেন বদলানো হচ্ছে").await?;
        store(Some(sealed)).await?;
        Some(Done::to(PAGE).log("TELEGRAM_TOKEN_ROTATED", format!("Telegram bot token পরিবর্তন করা হয়েছে ({shown})")).job(json!(["telegram", true])).job(self.audit("TELEGRAM_TOKEN_ROTATED", "settings", "high", json!({ "tokenHint": shown }))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes() {
        assert!(chat("-1001234567890") && chat("@bet_420") && chat("5"));
        assert!(!chat("") && !chat("-") && !chat("@1abcd") && !chat("@abc") && !chat("12x"));
        assert_eq!(mask(&format!("123456789:{}wxyz", "A".repeat(31))).as_deref(), Some("123456789:••••••••wxyz"));
        assert_eq!((mask("123456789:short"), mask("abc")), (None, None));
    }
}
