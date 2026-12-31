//! পেমেন্ট SMS পড়া (services/smsDeposit/parser.js-এর হিসাব)। ফরম্যাট: native/data/sms_templates.json
//!
//! ফরম্যাটের লেখা, সূত্র বা TOKENS বদলালে তার হ্যাশ বদলায় এবং মালিকের আগের নিশ্চিতকরণ বাতিল হয় (sms_formats)।
use crate::js;
use regex_lite::Regex;
use serde_json::{json, Map, Value};
use std::sync::OnceLock;
use unicode_normalization::UnicodeNormalization;

struct Template {
    key: String,
    provider: String,
    types: Vec<String>,
    kind: String,
    sign: Vec<(String, i64)>,
    /// প্রথম ঘর বা "Tk"-এর আগের স্থির লেখা: না মিললে regex চালানোর দরকার নেই
    prefix: String,
    re: Regex,
    fields: Vec<String>,
}
struct Data {
    raw: Value,
    templates: Vec<Template>,
}

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| {
        let raw: Value = serde_json::from_str(include_str!("../data/sms_templates.json")).expect("sms_templates.json");
        let s = |v: &Value| v.as_str().unwrap_or("").to_string();
        let templates = raw["TEMPLATES"].as_array().into_iter().flatten().map(|t| {
            let text = s(&t["text"]);
            let (re, fields) = compile(&text, &raw["TOKENS"], &raw["FREE"]);
            let end = ["{", "[", "Tk", ":"].iter().filter_map(|m| text.find(m)).min().unwrap_or(text.len());
            Template {
                key: s(&t["key"]),
                provider: s(&t["provider"]),
                types: t["types"].as_array().into_iter().flatten().map(s).collect(),
                kind: s(&t["kind"]),
                sign: t["sign"].as_object().into_iter().flatten().map(|(k, v)| (k.clone(), v.as_i64().unwrap_or(0))).collect(),
                prefix: text[..end].to_string(),
                re,
                fields,
            }
        }).collect();
        Data { raw, templates }
    })
}
pub fn constants(_: &Value) -> Value {
    data().raw.clone()
}

/// {ঘর} → regex-এর অংশ, [..] → থাকতেও পারে; "Tk" ও ":"-এর পরের ফাঁকা ঐচ্ছিক
fn compile(text: &str, tokens: &Value, free: &Value) -> (Regex, Vec<String>) {
    let (mut out, mut fields, mut rest) = (String::from("^"), Vec::new(), text);
    while let Some(c) = rest.chars().next() {
        match c {
            '{' => {
                let end = rest.find('}').expect("template brace");
                let name = &rest[1..end];
                if let Some(f) = free[name].as_str() {
                    out.push_str(f);
                } else {
                    fields.push(name.to_string());
                    out.push_str(tokens[name].as_str().expect("template token"));
                }
                rest = &rest[end + 1..];
            }
            '[' => {
                out.push_str("(?:");
                rest = &rest[1..];
            }
            ']' => {
                out.push_str(")?");
                rest = &rest[1..];
            }
            _ => {
                let end = rest.find(['{', '[', ']']).unwrap_or(rest.len());
                let mut part = &rest[..end];
                while let Some(c) = part.chars().next() {
                    let spaced = ["Tk.", "Tk", ":"].into_iter().find(|m| part.starts_with(m));
                    if let Some(m) = spaced {
                        out.push_str(&regex_lite::escape(m));
                        out.push_str(" ?");
                        part = part[m.len()..].strip_prefix(' ').unwrap_or(&part[m.len()..]);
                    } else {
                        out.push_str(&regex_lite::escape(c.encode_utf8(&mut [0; 4])));
                        part = &part[c.len_utf8()..];
                    }
                }
                rest = &rest[end..];
            }
        }
    }
    out.push('$');
    (Regex::new(&out).expect("template regex"), fields)
}

/// বাংলা অঙ্ক ইংরেজিতে, অদৃশ্য অক্ষর বাদ, সব ফাঁকা ও লাইন ভাঙা এক ফাঁকায়
fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut gap = false;
    for c in s.nfc() {
        match c {
            '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}' => {}
            c if js::is_ws(c) => gap = !out.is_empty(),
            c => {
                if std::mem::take(&mut gap) {
                    out.push(' ');
                }
                out.push(match c {
                    '০'..='৯' => char::from(b'0' + (c as u32 - '০' as u32) as u8),
                    c => c,
                });
            }
        }
    }
    out
}

/// "1,234.50" → পয়সা
fn to_paisa(v: &str) -> Option<f64> {
    let v = v.replace(',', "");
    let (neg, body) = v.strip_prefix('-').map_or((false, v.as_str()), |b| (true, b));
    let (taka, paisa) = body.split_once('.').map_or((body, None), |(a, b)| (a, Some(b)));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(taka) || paisa.is_some_and(|p| !digits(p) || p.len() > 2) {
        return None;
    }
    let n = taka.parse::<f64>().ok()? * 100.0 + format!("{:0<2}", paisa.unwrap_or("0")).parse::<f64>().ok()?;
    Some(if neg { -n } else { n })
}

/// SMS-এর ভেতরের সময় (দিন/মাস/বছর, বাংলাদেশ সময়) → epoch মিলিসেকেন্ড
fn parse_time(text: &str) -> Option<i64> {
    static T: OnceLock<Regex> = OnceLock::new();
    let re = T.get_or_init(|| Regex::new(r"^([0-9]{1,2})[/-]([0-9]{1,2}|[A-Za-z]{3})[/-]([0-9]{4}|[0-9]{2}),? ([0-9]{1,2}):([0-9]{2})(?::([0-9]{2}))?(?: ?([AaPp])[Mm])?$").expect("time"));
    let m = re.captures(text)?;
    let n = |i: usize| m.get(i).map_or(Some(0), |x| x.as_str().parse::<i64>().ok());
    const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
    let name = m.get(2)?.as_str().to_ascii_lowercase();
    let month = name.parse::<i64>().ok().or_else(|| MONTHS.iter().position(|x| *x == name).map(|i| i as i64 + 1))?;
    let year = if m.get(3)?.as_str().len() == 2 { 2000 + n(3)? } else { n(3)? };
    let year = if year < 100 { year + 1900 } else { year }; // Date.UTC-এর নিয়ম
    let (day, mut hour, min, sec) = (n(1)?, n(4)?, n(5)?, n(6)?);
    if let Some(half) = m.get(7) {
        if !(1..=12).contains(&hour) {
            return None;
        }
        hour = hour % 12 + if half.as_str().eq_ignore_ascii_case("p") { 12 } else { 0 };
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let last = match month { 2 => if leap { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, 1..=12 => 31, _ => return None };
    if day < 1 || day > last || hour > 23 || min > 59 || sec > 59 {
        return None;
    }
    // ১৯৭০-০১-০১ থেকে দিন (Howard Hinnant, days_from_civil)
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some((((days * 24 + hour - 6) * 60 + min) * 60 + sec) * 1000)
}

fn without_country(raw: &str) -> &str {
    let d = raw.strip_prefix('+').unwrap_or(raw);
    d.strip_prefix("88").filter(|r| r.starts_with("01")).unwrap_or(raw)
}
/// 01XXXXXXXXX (Rocket-এ ১২ অঙ্কও); ঢাকা বা অসম্পূর্ণ হলে None
fn normalize_phone(raw: &str) -> Option<&str> {
    let d = without_country(raw);
    let b = d.as_bytes();
    (matches!(b.len(), 11 | 12) && b.iter().all(u8::is_ascii_digit) && d.starts_with("01") && b[2] >= b'3').then_some(d)
}
/// "0170XXXX052" → "0170****052"; ৭ অঙ্কের কম দেখা গেলে None
fn masked_phone(raw: &str) -> Option<String> {
    let d = without_country(raw).replace(['X', 'x'], "*");
    let b = d.as_bytes();
    let ok = b.len() == 11 && d.starts_with("01") && b[2..8].iter().all(|c| c.is_ascii_digit() || *c == b'*') && b[8..].iter().all(u8::is_ascii_digit);
    (ok && d.contains('*') && b.iter().filter(|c| **c != b'*').count() >= 7).then_some(d)
}

/// { provider, accountType: string|null, body } → { ok, formatKey, kind, trxKey, customerNumber, amount, fee, commission, balance, delta, smsTime (ms) }
pub fn parse(i: &Value) -> Value {
    read(i, data().templates.iter()).unwrap_or_else(|| json!({ "ok": false }))
}
fn read<'a>(i: &Value, templates: impl Iterator<Item = &'a Template>) -> Option<Value> {
    let text = normalize(i["body"].as_str()?);
    if text.is_empty() || js::len16(&text) > 700 {
        return None;
    }
    let (provider, account) = (i["provider"].as_str()?, i["accountType"].as_str().filter(|a| !a.is_empty()));
    let mut hits = templates
        .filter(|t| t.provider == provider && account.is_none_or(|a| t.types.iter().any(|x| x == a)) && text.starts_with(&t.prefix))
        .filter_map(|t| t.re.captures(&text).map(|m| (t, m)));
    let (t, m) = hits.next()?;
    if hits.next().is_some() {
        return None; // দুটো ফরম্যাট মিললে কোনোটাই নয়
    }
    let mut f: Map<String, Value> = Map::new();
    for (n, name) in t.fields.iter().enumerate() {
        if let Some(x) = m.get(n + 1) {
            f.insert(name.clone(), x.as_str().into());
        }
    }
    let field = |k: &str| f.get(k).and_then(Value::as_str);
    let money = |k: &str| field(k).and_then(to_paisa);
    let amount = money("amount").filter(|a| *a != 0.0)?;
    let balance = money("balance")?;
    let time = match field("time") {
        Some(x) => Some(parse_time(x)?),
        None => None,
    };
    let delta: f64 = t.sign.iter().map(|(k, s)| *s as f64 * money(k).unwrap_or(0.0)).fold(0.0, |a: f64, b| a + b);
    let phone = field("phone").unwrap_or("");
    let customer = normalize_phone(phone).map(String::from).or_else(|| t.key.ends_with(".agent_cash_out").then(|| masked_phone(phone)).flatten());
    let num = |v: Option<f64>| v.map_or(Value::Null, js::num);
    Some(json!({
        "ok": true, "formatKey": t.key, "kind": t.kind, "trxKey": field("trx")?.to_ascii_uppercase(), "customerNumber": customer,
        "amount": js::num(amount), "fee": num(money("fee")), "commission": num(money("commission")), "balance": js::num(balance),
        "delta": js::num(delta), "smsTime": time
    }))
}

pub fn normalize_json(i: &Value) -> Value {
    normalize(i.as_str().unwrap_or("")).into()
}
pub fn to_paisa_json(i: &Value) -> Value {
    i.as_str().and_then(to_paisa).map_or(Value::Null, js::num)
}
pub fn parse_time_json(i: &Value) -> Value {
    i.as_str().and_then(parse_time).into()
}
pub fn normalize_phone_json(i: &Value) -> Value {
    i.as_str().and_then(normalize_phone).into()
}

/// গ্রাহকের দুই নাম্বার একই কি না। a = SMS-এর নাম্বার; ঢাকা থাকলে দেখা যাওয়া প্রতিটা অঙ্ক একই জায়গায় মেলে।
/// Rocket-এর ১২তম অঙ্ক চেক অঙ্ক: একপাশে না থাকলে প্রথম ১১ অঙ্ক, দুপাশে থাকলে পুরোটা।
pub fn same_number(i: &Value) -> Value {
    let (a, b) = (i["a"].as_str().unwrap_or(""), i["b"].as_str().unwrap_or(""));
    if a.is_empty() || b.is_empty() {
        return false.into();
    }
    if a == b {
        return true.into();
    }
    if a.contains('*') {
        let full = b.len() == 11 && b.starts_with("01") && b.bytes().all(|c| c.is_ascii_digit());
        return (full && a.len() == b.len() && a.bytes().zip(b.bytes()).all(|(x, y)| x == b'*' || x == y)).into();
    }
    let first = |s: &str| s.chars().take(11).collect::<String>();
    (i["provider"] == "rocket" && js::len16(a) != js::len16(b) && first(a) == first(b)).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMS: &str = "You have received Tk 500.00 from 01700000001. Fee Tk 0.00. Balance Tk 1,500.00. TrxID TST1234567 at 24/12/2026 14:05";

    #[test]
    fn two_matching_formats_mean_neither() {
        let i = json!({ "provider": "bkash", "accountType": "personal", "body": SMS });
        let all = &data().templates;
        let one = read(&i, all.iter()).expect("একটা ফরম্যাটে পড়া যায়");
        assert_eq!((one["amount"].as_i64(), one["balance"].as_i64(), one["delta"].as_i64()), (Some(50000), Some(150000), Some(50000)));
        let twin = all.iter().find(|t| t.key == "bkash.receive").unwrap();
        assert!(read(&i, all.iter().chain([twin])).is_none());
    }
}
