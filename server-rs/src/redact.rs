//! লগে বা পর্দায় দেওয়ার আগে গোপন মান ঢাকা (utils/redactSecrets.js)।
use regex_lite::Regex;
use serde_json::{Map, Value};
use std::sync::LazyLock;

const HIDDEN: &str = "[REDACTED]";
static KEY: LazyLock<Regex> = LazyLock::new(|| rule(r"(?i)(pass|secret|token|otp|cookie|authorization|api[_-]?key|key[_-]?hash|private[_-]?key|cvv|pin|backup[_-]?code)"));
static VALUE: LazyLock<Regex> = LazyLock::new(|| rule(r"\b[0-9]{8,10}:AA[A-Za-z0-9_-]{30,}|eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.|gh[pousr]_[A-Za-z0-9]{30,}|sk-[A-Za-z0-9-]{20,}|\$2[aby]\$[0-9][0-9]\$[./A-Za-z0-9]{53}"));
static PAIR: LazyLock<Regex> = LazyLock::new(|| {
    let space = r"\s\x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}";
    rule(&format!(r#"(?i)(\b[A-Za-z0-9_-]*(?:password|passwd|secret|token|totp|otp|api[_-]?key|key_hash|authorization|cookie|cvv|pin_hash|backup_codes?)\b["']?[{space}]*[:=][{space}]*)("[^"]*"|'[^']*'|\[[^\]]*\]|[^{space},;&}}]+)"#))
});
#[allow(clippy::expect_used)]
fn rule(s: &str) -> Regex {
    Regex::new(s).expect("নিয়মটা কোডেই লেখা, পরীক্ষায় দেখা")
}

pub fn details(v: &Value) -> Value {
    walk(v, 0)
}
fn walk(v: &Value, depth: u32) -> Value {
    if depth > 6 {
        return HIDDEN.into();
    }
    match v {
        Value::String(s) if VALUE.is_match(s) => HIDDEN.into(),
        // তারিখ
        Value::Object(m) if m.len() == 1 && m.contains_key("$d") => v.clone(),
        Value::Object(m) => m.iter().map(|(k, v)| (k.clone(), if KEY.is_match(k) { HIDDEN.into() } else { walk(v, depth + 1) })).collect::<Map<_, _>>().into(),
        Value::Array(a) => a.iter().map(|v| walk(v, depth + 1)).collect(),
        _ => v.clone(),
    }
}
/// খাতায় বা লগে লেখার ঠিকানা: প্রশ্ন, টোকেন ও লিংকের কোড ছাড়া (utils/redactUrl.js)
pub fn url(raw: &str) -> String {
    static CODES: LazyLock<Regex> = LazyLock::new(|| rule(r"/(reset-password|verify-email|tickets/verify|ag|p)/[^/]+"));
    static LONG: LazyLock<Regex> = LazyLock::new(|| rule(r"/[A-Fa-f0-9]{32,}(/|$)"));
    let s = raw.split(['?', '#']).next().unwrap_or("");
    let s = CODES.replace_all(s, "/$1/[redacted]");
    LONG.replace_all(&s, "/[redacted]$1").chars().take(300).collect()
}
/// কারণ বা ভুলের লেখা থেকে এই সার্ভারের গোপন মান, ঠিকানা ও টোকেন বাদ (services/integrationStatus.js sanitizeError)
pub fn plain(s: &str) -> String {
    static STEPS: LazyLock<[(Regex, &str); 5]> = LazyLock::new(|| {
        [
            (rule(r#"(?i)\b[a-z][a-z0-9+.-]*://[^\s"'<>)]+"#), "[url]"),
            (rule(r"\b\d{6,}:[A-Za-z0-9_-]{20,}\b"), "[redacted]"),
            (rule(r"(?i)\b(Bearer|Basic)\s+[A-Za-z0-9._~+/=-]+"), "$1 [redacted]"),
            (rule(r#"(?i)\b(api[_-]?key|apikey|key|token|secret|password|passwd|pass|sign|signature|authorization|store_passwd)\b\s*[=:]\s*["']?[^\s&"',;]+"#), "$1=[redacted]"),
            (rule(r"\b[A-Za-z0-9_-]{24,}\b"), "[redacted]"),
        ]
    });
    static NAMES: LazyLock<Regex> = LazyLock::new(|| rule(r"(?i)(SECRET|PASS|TOKEN|KEY|PRIVATE|SIGN|DSN|URL)"));
    let mut s = s.to_string();
    for (k, v) in std::env::vars_os() {
        let (Some(k), Some(v)) = (k.to_str(), v.to_str()) else { continue };
        if v.encode_utf16().count() >= 6 && NAMES.is_match(k) && !matches!(k, "PUBLIC_APP_URL" | "CANONICAL_HOST") {
            s = s.replace(v, "[redacted]");
        }
    }
    for (find, put) in STEPS.iter() {
        s = find.replace_all(&s, *put).into_owned();
    }
    let s = s.split(livo_core::js::is_ws).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    if s.encode_utf16().count() > 200 { s.chars().take(199).chain(['…']).collect() } else { s }
}
pub fn text(s: &str) -> String {
    PAIR.replace_all(&VALUE.replace_all(s, HIDDEN), |c: &regex_lite::Captures<'_>| format!("{}{HIDDEN}", &c[1])).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn hides_secrets() {
        assert_eq!(details(&json!({ "a": 1, "Password": "x", "in": [{ "api-key": 1, "shipping": 2 }], "t": "eyJabcdefghijk.abcdefghijk.z", "none": null })), json!({ "a": 1, "Password": HIDDEN, "in": [{ "api-key": HIDDEN, "shipping": HIDDEN }], "t": HIDDEN, "none": null }));
        assert_eq!(text("ঠিক token=abc123 পরে \"new_password\": \"x y\", ok"), "ঠিক token=[REDACTED] পরে \"new_password\": [REDACTED], ok");
        assert_eq!(plain("  রাতের   কাজ "), "রাতের কাজ");
        assert_eq!(plain("key=abc https://x.test/a?b Bearer abc abcdefghijklmnopqrstuvwxyz"), "key=[redacted] [url] Bearer [redacted] [redacted]");
        assert_eq!(text("tokens = 5; otp:12"), "tokens = 5; otp:[REDACTED]");
        assert_eq!(details(&json!([[[[[[[1]]]]]]])), json!([[[[[[[HIDDEN]]]]]]]));
    }
}
