//! ছবির ফাইলের নাম থেকে গেম চেনা, আর ছবির মাপ পড়া (services/gameThumbMatch.js-এর হিসাব)
use crate::js::{self, WS};
use regex_lite::Regex;
use serde_json::{json, Value};
use std::sync::OnceLock;
use unicode_general_category::{get_general_category, GeneralCategory as G};
use unicode_normalization::UnicodeNormalization;
use unicode_script::{Script, UnicodeScript};

fn names_cn() -> &'static Value {
    static D: OnceLock<Value> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(include_str!("../data/game_names_cn.json")).expect("game_names_cn.json"))
}
pub fn constants(_: &Value) -> Value {
    json!({ "DB_LIVE_CN": names_cn() })
}

/// এই সাধারণ নামগুলো শুধু হুবহু মিললেই চলে ("体育百家乐" যেন Classic Baccarat না হয়)
const EXACT_ONLY: [&str; 2] = ["百家乐", "牌九"];

fn base_name(s: &str) -> &str {
    static EXT: OnceLock<Regex> = OnceLock::new();
    let t = s.rsplit(['\\', '/']).next().unwrap_or("");
    let re = EXT.get_or_init(|| Regex::new(r"(?i)\.[a-z0-9]{2,5}$").expect("ext"));
    re.find(t).map_or(t, |m| &t[..m.start()])
}

fn strip_copy_number(s: &str) -> String {
    static COPY: OnceLock<Regex> = OnceLock::new();
    let re = COPY.get_or_init(|| Regex::new(&format!(r"(?:[{WS}]+|[_-]+|[{WS}]*[(（])[0-9]{{1,2}}[)）]?[{WS}]*$")).expect("copy"));
    re.replace(base_name(s), "").into_owned()
}

fn letter_or_number(c: char) -> bool {
    matches!(
        get_general_category(c),
        G::UppercaseLetter | G::LowercaseLetter | G::TitlecaseLetter | G::ModifierLetter | G::OtherLetter | G::DecimalNumber | G::LetterNumber | G::OtherNumber
    )
}
pub fn normalize(s: &str) -> String {
    base_name(s).nfkc().collect::<String>().to_lowercase().chars().filter(|c| letter_or_number(*c)).collect()
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn keys_for(g: &Value) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    let mut add = |v: &str| {
        let n = normalize(v);
        if js::len16(&n) >= 2 && !keys.contains(&n) {
            keys.push(n);
        }
    };
    let field = |k: &str| g[k].as_str().unwrap_or("");
    add(field("name"));
    add(field("slug"));
    let pid = field("provider_game_id");
    let provider = field("provider");
    if pid == "lobby" {
        add(&format!("{provider} lobby"));
        add("lobby");
        add("大厅");
    } else if !pid.is_empty() {
        add(pid);
        let bare = pid.strip_prefix("type-").or_else(|| pid.strip_prefix("table-")).unwrap_or(pid);
        add(bare);
        if provider == "db-live" && pid.starts_with("type-") && digits(bare) {
            names_cn()[bare].as_array().into_iter().flatten().filter_map(Value::as_str).for_each(&mut add);
        }
    }
    keys
}

fn usable(k: &str) -> bool {
    let n = js::len16(k);
    !digits(k) && !EXACT_ONLY.contains(&k) && (n >= 3 || (n >= 2 && k.chars().any(|c| c.script() == Script::Han)))
}

/// { fileName, games: [{name, slug, provider, provider_game_id}] } → { index: number|null, reason }
pub fn match_game(i: &Value) -> Value {
    let out = |index: Option<usize>, reason: &str| json!({ "index": index, "reason": reason });
    let file = i["fileName"].as_str().unwrap_or("");
    let full = normalize(file);
    if full.is_empty() {
        return out(None, "none");
    }
    let mut variants = vec![full];
    let bare = normalize(&strip_copy_number(file));
    if !bare.is_empty() && bare != variants[0] {
        variants.push(bare);
    }
    let keys: Vec<Vec<String>> = i["games"].as_array().into_iter().flatten().map(keys_for).collect();

    for f in &variants {
        let mut exact = keys.iter().enumerate().filter(|(_, k)| k.contains(f)).map(|(n, _)| n);
        if let Some(first) = exact.next() {
            return if exact.next().is_some() { out(None, "ambiguous") } else { out(Some(first), "exact") };
        }
    }

    // সবচেয়ে লম্বা মিল জেতে; দুই গেম সমান হলে কোনোটাই নয়
    let (mut best, mut hits) = (0, Vec::new());
    for (n, ks) in keys.iter().enumerate() {
        let mut len = 0;
        for k in ks.iter().filter(|k| usable(k)) {
            for f in &variants {
                if f.contains(k.as_str()) || (js::len16(f) >= 3 && k.contains(f.as_str())) {
                    len = len.max(js::len16(k).min(js::len16(f)));
                }
            }
        }
        if len > best {
            best = len;
            hits = vec![n];
        } else if len > 0 && len == best {
            hits.push(n);
        }
    }
    match hits[..] {
        [] => out(None, "none"),
        [one] => out(Some(one), "partial"),
        _ => out(None, "ambiguous"),
    }
}

pub fn normalize_json(i: &Value) -> Value {
    normalize(i.as_str().unwrap_or("")).into()
}
pub fn strip_copy_number_json(i: &Value) -> Value {
    strip_copy_number(i.as_str().unwrap_or("")).into()
}
pub fn keys_for_json(i: &Value) -> Value {
    keys_for(i).into()
}

/// PNG, JPEG, GIF বা WebP-এর মাপ; চেনা না গেলে বা ফাইল কাটা হলে null
pub fn image_size(b: &[u8]) -> Value {
    size(b).map_or(Value::Null, |(w, h)| json!({ "w": w, "h": h }))
}
fn size(b: &[u8]) -> Option<(u32, u32)> {
    let le = |at: usize, n: usize| Some(b.get(at..at + n)?.iter().rev().fold(0u32, |a, x| a << 8 | u32::from(*x)));
    let be = |at: usize, n: usize| Some(b.get(at..at + n)?.iter().fold(0u32, |a, x| a << 8 | u32::from(*x)));
    if b.len() < 24 {
        return None;
    }
    if b[..2] == [0x89, 0x50] {
        return Some((be(16, 4)?, be(20, 4)?));
    }
    if b.starts_with(b"GIF") {
        return Some((le(6, 2)?, le(8, 2)?));
    }
    if b.starts_with(b"RIFF") && &b[8..12] == b"WEBP" {
        return match &b[12..16] {
            b"VP8X" => Some((1 + le(24, 3)?, 1 + le(27, 3)?)),
            b"VP8L" => le(21, 4).map(|v| ((v & 0x3fff) + 1, ((v >> 14) & 0x3fff) + 1)),
            b"VP8 " => Some((le(26, 2)? & 0x3fff, le(28, 2)? & 0x3fff)),
            _ => None,
        };
    }
    if b[..2] == [0xff, 0xd8] {
        let mut i = 2;
        while i + 9 < b.len() {
            if b[i] != 0xff {
                i += 1;
                continue;
            }
            if matches!(b[i + 1], 0xc0..=0xcf) && !matches!(b[i + 1], 0xc4 | 0xc8 | 0xcc) {
                return Some((be(i + 7, 2)?, be(i + 5, 2)?));
            }
            i += 2 + be(i + 2, 2)? as usize;
        }
    }
    None
}
