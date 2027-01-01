//! অথেন্টিকেটর অ্যাপের কোড (services/twofactor.js, services/adminSecondFactor.js): ৩০ সেকেন্ডের ৬ অঙ্ক, আগে-পরে এক ধাপ; একই কোড দুবার চলে না।
use hmac::{Hmac, KeyInit, Mac};
use sha1::Sha1;
use tokio_postgres::Transaction;

use crate::db::Noted;

/// base32 (A-Z, 2-7); অন্য কিছু হলে None
fn base32(s: &str) -> Option<Vec<u8>> {
    let (mut out, mut hold, mut bits) = (Vec::new(), 0u32, 0u32);
    for b in s.trim_end_matches('=').bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'2'..=b'7' => b - b'2' + 26,
            _ => return None,
        };
        hold = (hold << 5 | u32::from(v)) & 0xfff;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((hold >> bits) as u8);
        }
    }
    (!out.is_empty()).then_some(out)
}
fn code_at(key: &[u8], step: i64) -> Option<u32> {
    let mut m = Hmac::<Sha1>::new_from_slice(key).ok()?;
    m.update(&step.to_be_bytes());
    let h = m.finalize().into_bytes();
    let at = usize::from(h[19] & 15);
    let n = u32::from_be_bytes([h[at], h[at + 1], h[at + 2], h[at + 3]]) & 0x7fff_ffff;
    Some(n % 1_000_000)
}
/// মিললে কোন ধাপের কোড
pub fn step_of(secret: &str, code: &str, now: i64) -> Option<i64> {
    let code: String = code.chars().filter(|c| !livo_core::js::is_ws(*c)).collect();
    (code.len() == 6 && code.bytes().all(|b| b.is_ascii_digit())).then_some(())?;
    let (key, want, step) = (base32(secret)?, code.parse::<u32>().ok()?, now / 30);
    (step - 1..=step + 1).find(|s| code_at(&key, *s) == Some(want))
}
/// কোড ঠিক হলে খরচ করে (users বা agents)। ভুল, পুরনো বা ব্যাকআপ কোড হলে None: কিছুই লেখা হয় না
pub async fn spend(tx: &Transaction<'_>, table: &str, id: i32, code: &str) -> Option<()> {
    let r = tx.query_opt(&format!("SELECT totp_secret::text FROM {table} WHERE id = $1 AND totp_enabled = true AND deleted_at IS NULL FOR UPDATE"), &[&id]).await.noted()??;
    let sealed: String = r.try_get::<_, Option<String>>(0).noted()??;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
    let step = step_of(&crate::settings::unseal(&sealed)?, code, now)?;
    let n = tx.execute(&format!("UPDATE {table} SET totp_last_used_step = $1 WHERE id = $2 AND (totp_last_used_step IS NULL OR totp_last_used_step < $1)"), &[&step, &id]).await.noted()?;
    (n == 1).then_some(())
}

/// "A1B2C-3D4E5" আকারের আটটা ব্যাকআপ কোড, আর ডাটাবেসে রাখার hash-এর তালিকা
pub async fn backups() -> Option<(Vec<String>, String)> {
    let codes: Vec<String> = (0..8)
        .map(|_| {
            let c = crate::accounts::random_hex(5)?.to_uppercase();
            Some(format!("{}-{}", &c[..5], &c[5..]))
        })
        .collect::<Option<_>>()?;
    let list = codes.clone();
    let hashes = tokio::task::spawn_blocking(move || list.iter().map(|c| bcrypt::hash(c, 10).ok()).collect::<Option<Vec<_>>>()).await.ok()??;
    Some((codes, serde_json::to_string(&hashes).ok()?))
}
/// ব্যাকআপ কোড একবারই চলে: মিললে তালিকা থেকে মোছে। ভেতরের false = মেলেনি; বাইরের None = turned.rs দেখবে দেখবে
pub async fn backup(tx: &Transaction<'_>, id: i32, code: &str) -> Option<bool> {
    let row = tx.query_opt("SELECT totp_backup_codes::text FROM users WHERE id = $1 FOR UPDATE", &[&id]).await.noted()?;
    let stored: Option<String> = row.and_then(|r| r.try_get(0).noted()).flatten();
    let Some(list) = stored.and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok()) else { return Some(false) };
    let (code, hashes) = (livo_core::js::trim(code).to_uppercase(), list.clone());
    let at = tokio::task::spawn_blocking(move || hashes.iter().position(|h| crate::accounts::fits(&code, h))).await.ok()?;
    let Some(at) = at else { return Some(false) };
    let left: Vec<&String> = list.iter().enumerate().filter(|(i, _)| *i != at).map(|(_, h)| h).collect();
    tx.execute("UPDATE users SET totp_backup_codes = $1 WHERE id = $2", &[&serde_json::to_string(&left).ok()?, &id]).await.noted()?;
    Some(true)
}
/// "a1b2c 3d4e5" → "A1B2C-3D4E5"; ব্যাকআপ কোডের মতো না হলে None (services/adminSecondFactor.js)
pub fn spare(raw: &str) -> Option<String> {
    let c: String = raw.chars().filter(|c| !livo_core::js::is_ws(*c)).collect::<String>().to_uppercase();
    let hex: String = c.chars().enumerate().filter(|(i, c)| !(*i == 5 && *c == '-')).map(|(_, c)| c).collect();
    (hex.len() == 10 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then(|| format!("{}-{}", &hex[..5], &hex[5..]))
}
/// ব্যাকআপ কোডটা চলে কি না, খরচ না করে
pub async fn has_spare(db: &tokio_postgres::Client, id: i32, code: String) -> Option<bool> {
    let row = db.query_opt("SELECT totp_backup_codes::text FROM users WHERE id = $1", &[&id]).await.noted()?;
    let stored: Option<String> = row.and_then(|r| r.try_get(0).noted()).flatten();
    let list = stored.and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok()).unwrap_or_default();
    tokio::task::spawn_blocking(move || list.iter().any(|h| crate::accounts::fits(&code, h))).await.ok()
}
/// বড় কাজের আগের কোড: অ্যাপের বা ব্যাকআপ; কোনটা চলল
pub async fn second(tx: &Transaction<'_>, id: i32, raw: &str) -> Option<&'static str> {
    let digits: String = raw.chars().filter(|c| !livo_core::js::is_ws(*c)).collect();
    if digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_digit()) {
        return spend(tx, "users", id, &digits).await.map(|()| "totp");
    }
    let code = spare(raw)?;
    tx.query_opt("SELECT 1 FROM users WHERE id = $1 AND totp_enabled = true AND COALESCE(totp_secret, '') <> '' AND deleted_at IS NULL", &[&id]).await.noted()??;
    backup(tx, id, &code).await?.then_some("backup_code")
}
/// সিক্রেট মিলিয়ে কোড খরচ; Err = "invalid_code" বা "totp_replay"
pub async fn tried(tx: &Transaction<'_>, id: i32, sealed: &str, code: &str) -> Option<Result<(), &'static str>> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
    let Some(step) = step_of(&crate::settings::unseal(sealed)?, code, now) else { return Some(Err("invalid_code")) };
    let n = tx.execute("UPDATE users SET totp_last_used_step = $1 WHERE id = $2 AND (totp_last_used_step IS NULL OR totp_last_used_step < $1)", &[&step, &id]).await.noted()?;
    Some(if n == 1 { Ok(()) } else { Err("totp_replay") })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc_6238() {
        // "12345678901234567890"-এর base32; RFC 6238-এর নমুনার শেষ ৬ অঙ্ক
        let key = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
        for (at, code) in [(59, "287082"), (1_111_111_109, "081804"), (1_234_567_890, "005924"), (2_000_000_000, "279037")] {
            assert_eq!(step_of(key, code, at), Some(at / 30), "{at}");
            assert_eq!(step_of(key, code, at + 30), Some(at / 30));
            assert_eq!(step_of(key, code, at + 90), None);
        }
        assert_eq!(step_of(key, "287 082", 59), Some(1));
        for bad in ["", "28708", "2870822", "28708a"] {
            assert_eq!(step_of(key, bad, 59), None, "{bad}");
        }
        assert_eq!(step_of("not base32!", "287082", 59), None);
    }
}
