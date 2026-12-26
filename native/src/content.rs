//! চ্যাটের গালি, ১৮+ শব্দ ও লিংক ধরা (utils/contentFilter.js-এর হিসাব)। শব্দ তালিকা: native/data/content_filter.json
use crate::js::{self, WS};
use regex_lite::Regex;
use serde_json::{json, Value};
use std::sync::OnceLock;
use unicode_normalization::UnicodeNormalization;

struct Filter {
    data: Value,
    words: Vec<Word>,
    patterns: Vec<(&'static str, Regex)>,
    url: Regex,
}
struct Word {
    original: String,
    lower: String,
    whole: Option<Regex>, // ৩ অক্ষর বা কম হলে শুধু পুরো শব্দ
}

/// (JS regex-এর লেখা, `\s`-এর জায়গায় বসানোর আগের নিয়ম)
const PATTERNS: [&str; 7] = [
    r"\b18\s*\+",
    r"\bxxx\b",
    r"\bnsfw\b",
    r"\bnud[e3]s?\b",
    r"\bp[o0]rn\w*",
    r"\bs[e3]x\s*(video|tape|cam|chat|call)\b",
    r"\bescort(s)?\b",
];

fn filter() -> &'static Filter {
    static F: OnceLock<Filter> = OnceLock::new();
    F.get_or_init(|| {
        let data: Value = serde_json::from_str(include_str!("../data/content_filter.json")).expect("content_filter.json");
        let words = ["BANGLA_BAD_WORDS", "ENGLISH_BAD_WORDS", "ADULT_KEYWORDS"]
            .iter()
            .flat_map(|k| data[*k].as_array().into_iter().flatten().filter_map(Value::as_str))
            .map(|w| {
                let lower = w.to_lowercase();
                let short = lower.len() <= 3 && !lower.is_empty() && lower.bytes().all(|b| b.is_ascii_lowercase());
                let whole = short.then(|| Regex::new(&format!(r"(?i)\b{lower}\b")).expect("word regex"));
                Word { original: w.to_string(), lower, whole }
            })
            .collect();
        let patterns = PATTERNS.iter().map(|p| (*p, Regex::new(&format!("(?i){}", p.replace(r"\s", &format!("[{WS}]")))).expect("pattern"))).collect();
        let url = Regex::new(&format!(r"(?i)(https?://[^{WS}]+|www\.[^{WS}]+|[a-z0-9-]+\.[a-z]{{2,}}(?:/[^{WS}]*)?)")).expect("url regex");
        Filter { data, words, patterns, url }
    })
}

pub fn constants(_: &Value) -> Value {
    filter().data.clone()
}

/// leetspeak ও মাঝখানের ফাঁক সরিয়ে দুই রূপ: "স্বাভাবিক\nচাপা"
fn normalize(raw: &str) -> String {
    let text: String = raw
        .to_lowercase()
        .nfkd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| match c {
            '0' => 'o',
            '1' | '!' => 'i',
            '3' => 'e',
            '4' | '@' => 'a',
            '5' | '$' => 's',
            '7' | '+' => 't',
            c => c,
        })
        .collect::<String>()
        .replace("ph", "f");
    let squashed: String = text.chars().filter(|c| !js::is_ws(*c) && !matches!(c, '.' | '_' | '-' | '*')).collect();
    format!("{text}\n{squashed}")
}

fn hit(reason: &str, matched: &str) -> Option<Value> {
    Some(json!({ "flagged": true, "reason": reason, "matched": matched }))
}

fn bad_content(text: &str) -> Option<Value> {
    if js::trim(text).is_empty() {
        return None;
    }
    let f = filter();
    let normalized = normalize(text);
    for w in &f.words {
        let found = match &w.whole {
            Some(re) => re.is_match(&normalized),
            None => normalized.contains(&w.lower),
        };
        if found {
            return hit("inappropriate_word", &w.original);
        }
    }
    let lower = text.to_lowercase(); // "18+" এখানে মেলে; normalize '1'-কে 'i' করে দেয়
    f.patterns.iter().find(|(_, re)| re.is_match(&lower) || re.is_match(&normalized)).and_then(|(src, _)| hit("adult_content_pattern", src))
}

fn bad_link(text: &str) -> Option<Value> {
    let f = filter();
    let url = f.url.find(text)?.as_str();
    let lower = url.to_lowercase();
    let adult = f.data["ADULT_DOMAINS"].as_array().into_iter().flatten().filter_map(Value::as_str).find(|d| lower.contains(d));
    match adult {
        Some(d) => hit("adult_link", d),
        None => hit("link_not_allowed", url),
    }
}

/// { text, mode: "content" | "link" | "all" }
pub fn check(i: &Value) -> Value {
    let text = i["text"].as_str().unwrap_or("");
    match i["mode"].as_str() {
        Some("content") => bad_content(text),
        Some("link") => bad_link(text),
        _ => bad_content(text).or_else(|| bad_link(text)),
    }
    .unwrap_or_else(|| json!({ "flagged": false, "reason": null, "matched": null }))
}
