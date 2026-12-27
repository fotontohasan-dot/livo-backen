//! গেম প্রোভাইডারের চাবি ও ঠিকানা: অ্যাডমিন প্যানেলে বসানো মান (provider_settings) আগে, না থাকলে env (services/providerSettings.js)।
//!
//! প্রতিটা কলব্যাকে টেবিল নতুন করে পড়া হয়, তাই প্যানেলে টোকেন বদলালে পুরনোটা সাথে সাথে অচল।
use base64::prelude::{Engine, BASE64_STANDARD};
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use tokio_postgres::Client;

use crate::db::Noted;

const KEYS: [&str; 6] = ["SETTINGS_ENCRYPTION_KEY", "TELEGRAM_SETTINGS_KEY", "BACKUP_ENCRYPTION_KEY", "SESSION_SECRET", "SETTINGS_ENCRYPTION_KEY_PREVIOUS", "BACKUP_ENCRYPTION_KEY_PREVIOUS"];

/// utils/secretBox.js-এর decrypt: "v1:<iv>:<tag>:<লেখা>"; অন্য কিছু হলে সেটাই মান। None = কোনো চাবিতে খোলে না
pub fn unseal(packed: &str) -> Option<String> {
    opened(packed).map(|o| o.0)
}
/// মান আর কোন চাবিতে খুলল (খোলা মান হলে None)
pub fn opened(packed: &str) -> Option<(String, Option<&'static str>)> {
    let parts: Vec<&str> = packed.split(':').collect();
    if packed.is_empty() {
        return None;
    }
    if parts[0] != "v1" || parts.len() != 4 {
        return Some((packed.into(), None));
    }
    let bytes = |s: &str| BASE64_STANDARD.decode(s).ok();
    let (iv, tag, body) = (bytes(parts[1])?, bytes(parts[2])?, bytes(parts[3])?);
    let iv: [u8; 12] = iv.try_into().ok()?;
    (tag.len() == 16).then_some(())?;
    KEYS.iter().filter_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()).map(|v| (*k, v))).find_map(|(name, secret)| {
        let key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &Sha256::digest(secret.as_bytes())).ok()?);
        let mut data = [body.as_slice(), &tag].concat();
        let plain = key.open_in_place(Nonce::assume_unique_for_key(iv), Aad::empty(), &mut data).ok()?;
        String::from_utf8(plain.to_vec()).ok().map(|v| (v, Some(name)))
    })
}

pub struct Settings(HashMap<String, String>);
impl Settings {
    /// prefix দিয়ে শুরু হওয়া মান। None = টেবিল পড়া যায়নি
    pub async fn load(db: &Client, prefix: &str) -> Option<Settings> {
        let rows = db.query("SELECT env_key, value, is_secret FROM provider_settings WHERE starts_with(env_key, $1)", &[&prefix]).await.noted()?;
        let mut kept = HashMap::new();
        for r in rows {
            let (key, value, secret): (String, String, bool) = (r.try_get(0).noted()?, r.try_get(1).noted()?, r.try_get(2).noted()?);
            // যে মান খোলে না তার জায়গায় env
            if let Some(v) = if secret { unseal(&value) } else { Some(value) } {
                kept.insert(key, v);
            }
        }
        Some(Settings(kept))
    }
    /// দুই পাশের ফাঁকা বাদে; না থাকলে খালি
    pub fn get(&self, key: &str) -> String {
        livo_core::js::trim(&self.0.get(key).cloned().unwrap_or_else(|| std::env::var(key).unwrap_or_default())).to_string()
    }
    /// না বসানো আর খালি আলাদা
    pub fn raw(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned().or_else(|| std::env::var(key).ok()).map(|v| livo_core::js::trim(&v).to_string())
    }
    pub fn or(&self, key: &str, usual: &str) -> String {
        Some(self.get(key)).filter(|v| !v.is_empty()).unwrap_or_else(|| usual.into())
    }
}

/// নতুন মান যে চাবিতে লেখা হয় তার নাম
pub fn current() -> Option<&'static str> {
    KEYS[..4].iter().copied().find(|k| std::env::var(k).is_ok_and(|v| !v.is_empty()))
}
/// secretBox.encrypt: প্রথম বসানো চাবি দিয়ে (আগের চাবি দিয়ে কখনো নয়)। None = কোনো চাবি নেই
pub fn seal(plain: &str) -> Option<String> {
    let secret = KEYS[..4].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))?;
    let mut iv = [0u8; 12];
    getrandom::fill(&mut iv).ok()?;
    let key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &Sha256::digest(secret.as_bytes())).ok()?);
    let mut body = plain.as_bytes().to_vec();
    let tag = key.seal_in_place_separate_tag(Nonce::assume_unique_for_key(iv), Aad::empty(), &mut body).ok()?;
    let text = |b: &[u8]| BASE64_STANDARD.encode(b);
    Some(format!("v1:{}:{}:{}", text(&iv), text(tag.as_ref()), text(&body)))
}
