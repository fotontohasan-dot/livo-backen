//! পাসওয়ার্ড নীতি (utils/passwordPolicy.js-এর হিসাব)
use crate::js;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::OnceLock;

fn data() -> &'static Value {
    static D: OnceLock<Value> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(include_str!("../data/passwords.json")).expect("passwords.json"))
}
fn set(key: &str) -> HashSet<&'static str> {
    data()[key].as_array().into_iter().flatten().filter_map(Value::as_str).collect()
}

pub fn constants(_: &Value) -> Value {
    json!({ "COMMON_PASSWORDS": data()["COMMON_PASSWORDS"] })
}

/// একই অক্ষর বারবার, বা পরপর অক্ষর/সংখ্যা (aaaaaaaa, 12345678, hgfedcba)
fn is_run(v: &str) -> bool {
    let u: Vec<i32> = v.encode_utf16().map(i32::from).collect();
    if u.len() < 2 {
        return true;
    }
    let step = u[1] - u[0];
    step.abs() <= 1 && u.windows(2).all(|w| w[1] - w[0] == step)
}

fn is_common(v: &str) -> bool {
    static P: OnceLock<HashSet<&'static str>> = OnceLock::new();
    static W: OnceLock<HashSet<&'static str>> = OnceLock::new();
    P.get_or_init(|| set("COMMON_PASSWORDS")).contains(v)
        || W.get_or_init(|| set("COMMON_WORDS")).contains(v.trim_end_matches(|c: char| !c.is_ascii_lowercase()))
        || is_run(v)
}

/// নাম, ইমেইলের @-এর আগের অংশ বা ফোনের শেষ ১০ অঙ্ক পাসওয়ার্ডের ভেতরে থাকলে true
fn contains_own(v: &str, own: &[Value]) -> bool {
    own.iter().filter_map(Value::as_str).any(|raw| {
        let lower = raw.to_lowercase();
        let id: String = lower.split('@').next().unwrap_or("").chars().filter(|c| !js::is_ws(*c)).collect();
        let phone = id.len() >= 10 && id.bytes().all(|b| b.is_ascii_digit() || b == b'+' || b == b'-');
        let key = if phone {
            let d: String = id.chars().filter(char::is_ascii_digit).collect();
            d[d.len().saturating_sub(10)..].to_string()
        } else {
            id
        };
        if js::len16(&key) >= 4 { v.contains(&key) } else { !key.is_empty() && v == key }
    })
}

/// { password, own: [string], minLength, minLengthReason } → { valid, reason? }
pub fn validate(i: &Value) -> Value {
    let bad = |reason: &str| json!({ "valid": false, "reason": reason });
    let value = i["password"].as_str().unwrap_or("");
    if (js::len16(value) as f64) < i["minLength"].as_f64().unwrap_or(8.0) {
        return bad(i["minLengthReason"].as_str().unwrap_or("auth_password_min_length"));
    }
    let v = value.to_lowercase();
    if is_common(&v) {
        return bad("auth_password_common");
    }
    if contains_own(&v, i["own"].as_array().map_or(&[], Vec::as_slice)) {
        return bad("auth_password_own_identity");
    }
    json!({ "valid": true })
}
