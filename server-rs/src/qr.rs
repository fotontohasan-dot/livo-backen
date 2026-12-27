//! অথেন্টিকেটর অ্যাপে যোগ করার QR (services/twofactor.js): নতুন সিক্রেট, otpauth ঠিকানা ও PNG ছবি।
use base64::prelude::{Engine, BASE64_STANDARD};
use flate2::{write::ZlibEncoder, Compression, Crc};
use qrcodegen::{QrCode, QrCodeEcc};
use std::io::Write;

const ISSUER: &str = "Bet420%20Admin";
const DOT: usize = 4;
const EDGE: usize = 4;

/// ১৬০ বিটের এলোমেলো সিক্রেট, base32-এ
pub fn secret() -> Option<String> {
    let mut b = [0u8; 20];
    getrandom::fill(&mut b).ok()?;
    let at = |i: usize| b.get(i / 8).is_some_and(|v| v >> (7 - i % 8) & 1 == 1);
    Some((0..32).map(|g| char::from(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"[(0..5).fold(0usize, |n, i| n << 1 | usize::from(at(g * 5 + i)))])).collect())
}
/// data:image/png;base64,...
pub fn image(secret: &str, name: &str) -> Option<String> {
    let url = format!("otpauth://totp/{ISSUER}%20({})?secret={secret}&issuer={ISSUER}", crate::member::encode(name));
    picture(&url)
}
pub fn picture(text: &str) -> Option<String> {
    let code = QrCode::encode_text(text, QrCodeEcc::Medium).ok()?;
    let side = (code.size() as usize + 2 * EDGE) * DOT;
    let mut raw = Vec::with_capacity(side * (side + 1));
    for y in 0..side {
        raw.push(0); // প্রতি সারির ফিল্টার: কিছু না
        raw.extend((0..side).map(|x| if code.get_module((x / DOT) as i32 - EDGE as i32, (y / DOT) as i32 - EDGE as i32) { 0u8 } else { 255 }));
    }
    let mut z = ZlibEncoder::new(Vec::new(), Compression::new(6));
    z.write_all(&raw).ok()?;
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut part = |kind: &[u8; 4], data: &[u8]| {
        png.extend((data.len() as u32).to_be_bytes());
        let mut crc = Crc::new();
        crc.update(kind);
        crc.update(data);
        png.extend(kind);
        png.extend(data);
        png.extend(crc.sum().to_be_bytes());
    };
    let wide = (side as u32).to_be_bytes();
    // ৮ বিট, সাদা-কালো
    part(b"IHDR", &[&wide[..], &wide[..], &[8, 0, 0, 0, 0]].concat());
    part(b"IDAT", &z.finish().ok()?);
    part(b"IEND", b"");
    Some(format!("data:image/png;base64,{}", BASE64_STANDARD.encode(png)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets() {
        let (a, b) = (secret().unwrap(), secret().unwrap());
        assert!(a.len() == 32 && a != b && a.bytes().all(|c| c.is_ascii_uppercase() || (b'2'..=b'7').contains(&c)));
        assert!(image(&a, "sakib_1").unwrap().starts_with("data:image/png;base64,iVBORw0KGgo"));
    }
}
