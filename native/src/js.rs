//! JavaScript-এর যেসব আচরণের উপর আগের কোড নির্ভর করত (String.trim, Number(), UTF-16 দৈর্ঘ্য, Array.sort)।
use serde_json::Value;
use std::cmp::Ordering;

/// JS `\s` ও `trim()`-এর অক্ষর। Rust-এর `is_whitespace`-এ U+FEFF নেই, আর U+0085 বাড়তি আছে।
pub fn is_ws(c: char) -> bool {
    c == '\u{FEFF}' || (c != '\u{85}' && c.is_whitespace())
}
/// regex-এর ভেতরে JS `\s`
pub const WS: &str = r"\t\n\x0B\x0C\r \x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}";

pub fn trim(s: &str) -> &str {
    s.trim_matches(is_ws)
}
pub fn len16(s: &str) -> usize {
    s.chars().map(char::len_utf16).sum()
}

/// `/^-?\d+$/` মিললে Number(), নাহলে NaN
pub fn to_int(s: &str) -> f64 {
    let t = trim(s);
    let digits = t.strip_prefix('-').unwrap_or(t);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return f64::NAN;
    }
    t.parse().unwrap_or(f64::NAN)
}

/// JS `Number(string)`
pub fn number(s: &str) -> f64 {
    let t = trim(s);
    if t.is_empty() {
        return 0.0;
    }
    for (prefix, radix) in [("0x", 16), ("0X", 16), ("0o", 8), ("0O", 8), ("0b", 2), ("0B", 2)] {
        if let Some(d) = t.strip_prefix(prefix) {
            if d.is_empty() || !d.chars().all(|c| c.is_digit(radix)) {
                return f64::NAN;
            }
            return d.chars().fold(0.0, |a, c| a * f64::from(radix) + f64::from(c.to_digit(radix).unwrap_or(0)));
        }
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    // Rust "inf", "nan" ও মেনে নেয়; JS নেয় না
    if !t.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-')) {
        return f64::NAN;
    }
    t.parse().unwrap_or(f64::NAN)
}

/// JS `String(number)`
pub fn num_str(n: f64) -> String {
    if n.is_nan() {
        return "NaN".into();
    }
    if n.is_infinite() {
        return if n > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if n == 0.0 {
        return "0".into();
    }
    if n.abs() >= 1e21 || n.abs() < 1e-6 {
        let s = format!("{n:e}");
        return if s.contains("e-") { s } else { s.replace('e', "e+") };
    }
    format!("{n}")
}

/// JSON.stringify-এর মতো: NaN/Infinity → null
pub fn num(n: f64) -> Value {
    if !n.is_finite() {
        Value::Null
    } else if n.fract() == 0.0 && n.abs() < 9e15 {
        Value::from(n as i64)
    } else {
        Value::from(n)
    }
}

/// JS `String(value)`
pub fn string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(|x| if x.is_null() { String::new() } else { string(x) }).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// V8-এর Array.sort (ছোট অ্যারে): তুলনা NaN দিলে "সমান" ধরে, তাই অসংগত তুলনাতেও একই ক্রম পাওয়া যায়।
/// Rust-এর নিজের sort অসংগত তুলনায় panic করতে পারে।
pub fn sort_v8<T: Clone>(a: &mut [T], cmp: impl Fn(&T, &T) -> f64) {
    let lt = |x: &T, y: &T| cmp(x, y).partial_cmp(&0.0) == Some(Ordering::Less);
    if a.len() < 2 {
        return;
    }
    let desc = lt(&a[1], &a[0]);
    let mut run = 2;
    while run < a.len() && lt(&a[run], &a[run - 1]) == desc {
        run += 1;
    }
    if desc {
        a[..run].reverse();
    }
    for start in run..a.len() {
        let pivot = a[start].clone();
        let (mut l, mut r) = (0, start);
        while l < r {
            let mid = l + (r - l) / 2;
            if lt(&pivot, &a[mid]) { r = mid } else { l = mid + 1 }
        }
        a[l..=start].rotate_right(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers() {
        assert_eq!(number(""), 0.0);
        assert_eq!(number(" 0x10 "), 16.0);
        assert!(number("inf").is_nan() && number("1_0").is_nan() && to_int("1.0").is_nan());
        assert_eq!(num_str(1e21), "1e+21");
        assert_eq!(num_str(123456789012345680000.0), "123456789012345680000");
        assert_eq!(num_str(1.5), "1.5");
    }
}
