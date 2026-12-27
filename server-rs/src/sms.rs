//! পেমেন্ট SMS-এর লেখা ও ব্যালেন্সের শিকলের হিসাব (services/smsDeposit/{parser,ledger}.js)। ডাটাবেস বা নেটওয়ার্ক নেই;
//! ফোনের অনুরোধ ও জমা রাখা ledger.rs-এ, ডিপোজিট মেলানো phones.rs-এ।
use livo_core::{js, sms as parser};
use regex_lite::Regex;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::LazyLock;

/// SMS-এর সময়ে এতটুকু আগে-পরে চলে (ledger.js ORDER_MS)
pub const ORDER: f64 = 120_000.0;

pub fn paisa(v: &str) -> Option<f64> {
    parser::to_paisa_json(&v.into()).as_f64()
}
/// "-12.50" → -1250
pub fn paisa_signed(v: &str) -> f64 {
    v.parse::<f64>().map_or(0.0, |n| (n * 100.0).round())
}
pub fn taka(p: f64) -> String {
    format!("{:.2}", p / 100.0)
}
pub fn hexed(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}
/// `^\+?88(?=01)` বাদ
pub fn number(n: &str) -> &str {
    let t = n.strip_prefix('+').unwrap_or(n);
    t.strip_prefix("88").filter(|r| r.starts_with("01")).unwrap_or(n)
}
/// নিশ্চিত করা ফরম্যাটের ছাপ (parser.js TEMPLATES[].hash)
pub fn template_hash(key: &str) -> Option<String> {
    let c = parser::constants(&Value::Null);
    let t = c["TEMPLATES"].as_array()?.iter().find(|t| t["key"] == key)?;
    Some(hexed(&Sha256::digest(json!([t["text"], t["sign"], t["kind"], t["types"], c["TOKENS"]]).to_string().as_bytes()))[..16].to_string())
}
/// চেনা সব ফরম্যাটের নাম
pub fn formats() -> Vec<String> {
    parser::constants(&Value::Null)["TEMPLATES"].as_array().into_iter().flatten().filter_map(|t| t["key"].as_str().map(String::from)).collect()
}
pub fn normal(s: &str) -> String {
    parser::normalize_json(&s.into()).as_str().unwrap_or("").into()
}

// ---------- লেখা দেখে বোঝা (parser.js) ----------
#[allow(clippy::expect_used)]
fn rule(s: &str) -> Regex {
    Regex::new(s).expect("নিয়মটা কোডেই লেখা, পরীক্ষায় দেখা")
}
/// গ্রাহকের লেখা Ref অংশ বাদ, যদি তার পরে লেনদেনের বাকি ঘরগুলো ঠিকঠাক থাকে
fn without_ref(s: &str) -> String {
    static START: LazyLock<Regex> = LazyLock::new(|| rule(r"\bTk\.? ?\d[^\n]*?[ .]Ref(?: |: ?|-)"));
    static TAIL: LazyLock<Regex> = LazyLock::new(|| rule(r"^(?:[.,]? (?:Fee:? ?Tk\.? ?[\d,.]+|(?:Your A/C )?Balance:? ?(?:Tk\.? ?)?[\d,.]+|T(?:rx|xn)I[Dd]:? ?[A-Z0-9]{8,14})){2,4}(?: at| Date:)? ?\d{1,2}[/-]"));
    let Some(m) = Some(s).filter(|s| js::len16(s) <= 700).and_then(|s| START.find(s)) else { return s.into() };
    let (head, rest) = s.split_at(m.end());
    // সবচেয়ে লম্বা Ref আগে
    let ends: Vec<usize> = rest.char_indices().map(|(i, c)| i + c.len_utf8()).take(120).collect();
    let cut = ends.into_iter().rev().find(|e| TAIL.is_match(&rest[*e..]));
    format!("{head}{}", &rest[cut.unwrap_or(0)..])
}
/// OTP, PIN বা গোপন কোডের SMS কখনো রাখা হয় না
pub fn secret(text: &str) -> bool {
    static VALUE: LazyLock<Regex> = LazyLock::new(|| rule(r"(?i)\b(otp|pin|password|(?:verification|security|activation|login) code|code)\b\s*(?:is|:|-|=)?\s*\d{4,8}\b|\b\d{4,8}\b\s+is\s+(?:your|the)\b|\b(?:otp|pin|password|code)\b.{0,80}?\bis\s*:?\s*\d{4,8}\b"));
    static WORD: LazyLock<Regex> = LazyLock::new(|| rule(r"(?i)\b(otp|one[- ]time|verification code|security code|activation code)\b|ওটিপি|যাচাই কোড"));
    let s = without_ref(&normal(text));
    VALUE.is_match(&s) || WORD.is_match(&s)
}
/// বিলের SMS: ব্যালেন্স লেখা থাকে না
pub fn no_balance(text: &str) -> bool {
    normal(text).starts_with("Bill successfully paid. Biller:")
}
/// লেনদেন ফেরত, ব্যর্থ, বাতিল বা অপেক্ষমাণ লেখা আছে কি না
pub fn outcome(text: &str) -> Option<&'static str> {
    static WORDS: LazyLock<[(Regex, &str); 4]> = LazyLock::new(|| {
        [
            (rule(r"(?i)\b(?:revers(?:ed|al)|refunded)\b"), "reversed"),
            (rule(r"(?i)\bcancell?ed\b"), "cancelled"),
            (rule(r"(?i)\b(?:failed|unsuccessful|declined)\b"), "failed"),
            (rule(r"(?i)\b(?:pending|processing)\b"), "pending"),
        ]
    });
    let s = normal(text);
    WORDS.iter().find(|(r, _)| r.is_match(&s)).map(|w| w.1)
}
/// এগুলোর TrxID দিয়ে আর অটো নয়
pub fn void_text(outcome: Option<&str>) -> Option<&'static str> {
    Some(match outcome? {
        "reversed" => "লেনদেন ফেরত গেছে",
        "failed" => "লেনদেন ব্যর্থ",
        "cancelled" => "লেনদেন বাতিল",
        _ => return None,
    })
}
pub fn trx_ids(text: &str) -> Vec<String> {
    static ID: LazyLock<Regex> = LazyLock::new(|| rule(r"(?i)\bT(?:rx|xn) ?ID:? ?([A-Z0-9]{8,14})\b"));
    let mut out: Vec<String> = Vec::new();
    for m in ID.captures_iter(&normal(text)) {
        let id = m[1].to_uppercase();
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out.truncate(5);
    out
}
/// শব্দের পরে থাকা টাকার অঙ্ক: (শুরু, শেষ, অঙ্ক)। পরে আরও অঙ্ক বা কমা থাকলে ছোট করে দেখা হয়, যেমন JS-এর (?![\d,])
fn sums(s: &str, front: &Regex) -> Vec<(usize, usize, String)> {
    static AMOUNT: LazyLock<Regex> = LazyLock::new(|| rule(r"^(?:(?:\d{1,3}(?:,\d{2,3})+|\d{1,9})(?:\.\d{1,2})?)$"));
    let (mut out, mut at) = (Vec::new(), 0);
    while let Some(m) = front.find_at(s, at) {
        let rest = &s[m.end()..];
        let run = rest.bytes().take_while(|b| b.is_ascii_digit() || matches!(b, b',' | b'.')).count();
        // JS আগে কমাওয়ালা রূপটা লম্বা থেকে ছোট, তারপর সাদামাটা রূপটা দেখে
        let good = |n: usize, comma: bool| rest[..n].contains(',') == comma && AMOUNT.is_match(&rest[..n]) && !rest[n..].starts_with(|c: char| c.is_ascii_digit() || c == ',');
        match (1..=run).rev().find(|n| good(*n, true)).or_else(|| (1..=run).rev().find(|n| good(*n, false))) {
            Some(n) => {
                out.push((m.start(), m.end() + n, rest[..n].to_string()));
                at = m.end() + n;
            }
            None => at = m.start() + 1,
        }
    }
    out
}
/// শুধু ব্যালেন্সের হিসাবের জন্য (পয়সায়); ডিপোজিটে কখনো লাগে না
#[derive(Debug, PartialEq, Clone)]
pub struct Move {
    pub amount: f64,
    pub fee: Option<f64>,
    pub balance: Option<f64>,
    pub delta: f64,
    pub trx: Option<String>,
}
/// অচেনা ফরম্যাটের SMS (কমিশন, বোনাস ইত্যাদি)। current থেকে হুবহু মিললে সেটাই, নইলে লেখার শব্দ দেখে
pub fn loose(text: &str, current: Option<f64>) -> Option<Move> {
    static BALANCE: LazyLock<Regex> = LazyLock::new(|| rule(r"(?i)\bBalance:? ?(?:Tk\.? ?)?"));
    static FEE: LazyLock<Regex> = LazyLock::new(|| rule(r"(?i)\bFee:? ?Tk\.? ?((?:\d{1,3}(?:,\d{2,3})+|\d{1,9})(?:\.\d{1,2})?)"));
    static MONEY: LazyLock<Regex> = LazyLock::new(|| rule(r"(?i)\bTk\.? ?"));
    static COMES: LazyLock<Regex> = LazyLock::new(|| rule(r"(?i)\b(?:received|commission|cash ?back|bonus|reward|credited|added)\b"));
    static GOES: LazyLock<Regex> = LazyLock::new(|| rule(r"(?i)\b(?:sent|send money|paid|payment|cash ?out|transferred|debited|purchased?|recharge|withdrawn?)\b"));
    let s = normal(text);
    let outcome = outcome(&s);
    if js::len16(&s) > 700 || outcome == Some("pending") || trx_ids(&s).len() > 1 {
        return None;
    }
    let found = sums(&s, &BALANCE);
    let [(a, z, balance)] = &found[..] else { return None };
    let mut rest = format!("{} {}", &s[..*a], &s[*z..]);
    let mut cost = 0.0;
    if let Some(m) = FEE.captures(&rest) {
        let (whole, fee) = (m.get(0)?.range(), paisa(&m[1]));
        rest = format!("{} {}", &rest[..whole.start], &rest[whole.end..]);
        cost = fee?;
    }
    let found = sums(&rest, &MONEY);
    let [(_, _, amount)] = &found[..] else { return None };
    let (amount, balance) = (paisa(amount).filter(|n| *n != 0.0)?, paisa(balance)?);
    let (plus, minus) = (amount - cost, -amount - cost);
    let made = |delta| Some(Move { amount, fee: None, balance: Some(balance), delta, trx: None });
    match current {
        Some(now) if now + plus == balance => return made(plus),
        Some(now) if now + minus == balance => return made(minus),
        _ => {}
    }
    // ফেরত বা বাতিল লেখা থাকলে শব্দ দেখে আন্দাজ নয়
    let (comes, goes) = (COMES.is_match(&s), GOES.is_match(&s));
    if outcome.is_some() || comes == goes { None } else { made(if comes { plus } else { minus }) }
}
/// বিল দেওয়ার SMS: ব্যালেন্স নেই, কিন্তু টাকা ও ফি আছে; পরের SMS-এর ব্যালেন্স তা নিশ্চিত করে
pub fn bill(text: &str) -> Option<Move> {
    static AMOUNT: LazyLock<Regex> = LazyLock::new(|| rule(r"\bAmount: ?Tk ?"));
    static FEE: LazyLock<Regex> = LazyLock::new(|| rule(r"\bFee: ?Tk ?"));
    static BALANCE: LazyLock<Regex> = LazyLock::new(|| rule(r"(?i)\bBalance\b"));
    let s = normal(text);
    if !no_balance(&s) || js::len16(&s) > 700 || BALANCE.is_match(&s) {
        return None;
    }
    let (amounts, fees, ids) = (sums(&s, &AMOUNT), sums(&s, &FEE), trx_ids(&s));
    let ([(_, _, amount)], [id]) = (&amounts[..], &ids[..]) else { return None };
    let amount = paisa(amount).filter(|n| *n != 0.0)?;
    let fee = match &fees[..] {
        [] => 0.0,
        [(_, _, f)] => paisa(f)?,
        _ => return None,
    };
    Some(Move { amount, fee: Some(fee), balance: None, delta: -amount - fee, trx: Some(id.clone()) })
}
/// অচেনা SMS-এর গঠন: অঙ্ক ও আইডি ঢাকা
pub fn mask(text: &str) -> String {
    let s = normal(text);
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let (mut out, mut rest) = (String::new(), s.as_str());
    while let Some(c) = rest.chars().next() {
        let n = rest.find(|c| !word(c)).unwrap_or(rest.len());
        let (run, next) = rest.split_at(if n == 0 { c.len_utf8() } else { n });
        if n >= 6 && !run.contains('_') && run.bytes().any(|b| b.is_ascii_digit()) {
            out.push('#');
        } else {
            out.extend(run.chars().map(|c| if c.is_ascii_digit() { '#' } else { c }));
        }
        rest = next;
    }
    out
}

/// শিকলে জোড়া লাগার অপেক্ষায় থাকা SMS (টাকা পয়সায়)
#[derive(Clone)]
pub struct Link {
    pub id: i32,
    /// ব্যালেন্স লেখা আছে কি না; বিলের SMS-এ থাকে না
    pub known: bool,
    pub delta: f64,
    pub from: f64,
    pub to: f64,
    pub at: f64,
    /// লেখা না থাকা কমিশনে ব্যালেন্স এতটুকু বেশি হতে পারে
    pub slack: f64,
}
/// এখনকার ব্যালেন্স থেকে সবচেয়ে লম্বা সাজানো ক্রম (ledger.js longestPath)।
/// fresh: hold-এ থাকা নাম্বারে এইমাত্র আসা SMS; সেটা শুধু তার চেয়ে নতুনকে জোড়া লাগাতে পারে
pub fn longest(balance: f64, items: &[Link], last: Option<f64>, agent: bool, fresh: Option<i32>) -> Vec<Link> {
    struct Walk<'a> {
        items: &'a [Link],
        agent: bool,
        fresh: Option<usize>,
        used: Vec<bool>,
        path: Vec<Link>,
        best: Vec<Link>,
        steps: u32,
    }
    impl Walk<'_> {
        fn go(&mut self, balance: f64, newest: Option<f64>, extra: f64) {
            if self.path.len() > self.best.len() && self.path.last().is_some_and(|x| x.known) {
                self.best = self.path.clone();
            }
            self.steps += 1;
            if self.best.len() == self.items.len() || self.steps > 5000 {
                return;
            }
            for i in 0..self.items.len() {
                let x = &self.items[i];
                let off = if x.known { x.from < balance || x.from > balance + x.slack + extra } else { balance + x.delta < 0.0 };
                if self.used[i] || off || newest.is_some_and(|n| x.at < n - ORDER) || self.fresh.is_some_and(|f| self.used[f] && x.at < self.items[f].at) {
                    continue;
                }
                let to = if x.known { x.to } else { balance + x.delta };
                let more = if x.known { 0.0 } else { extra + if self.agent { ((-x.delta * 5.0) / 1000.0).ceil() } else { 0.0 } };
                let next = Some(newest.map_or(x.at, |n| n.max(x.at)));
                self.used[i] = true;
                self.path.push(Link { to, ..x.clone() });
                self.go(to, next, more);
                self.used[i] = false;
                self.path.pop();
            }
        }
    }
    let fresh = fresh.and_then(|f| items.iter().position(|x| x.id == f));
    let mut w = Walk { items, agent, fresh, used: vec![false; items.len()], path: Vec::new(), best: Vec::new(), steps: 0 };
    w.go(balance, last, 0.0);
    w.best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain() {
        let x = |id, balance: Option<f64>, delta: f64, at| Link { id, known: balance.is_some(), delta, from: balance.unwrap_or(0.0) - delta, to: balance.unwrap_or(0.0), at, slack: 0.0 };
        let ids = |p: Vec<Link>| p.iter().map(|x| x.id).collect::<Vec<_>>();
        // উল্টো ক্রমে আসা
        assert_eq!(ids(longest(1000.0, &[x(1, Some(1800.0), 300.0, 5.0), x(2, Some(1500.0), 500.0, 5.0)], None, false, None)), [2, 1]);
        // মাঝেরটা নেই
        assert_eq!(ids(longest(1000.0, &[x(1, Some(1800.0), 300.0, 5.0)], None, false, None)), [0; 0]);
        // ব্যালেন্সহীন বিল, পরেরটা নিশ্চিত করে
        assert_eq!(ids(longest(1000.0, &[x(1, None, -200.0, 5.0), x(2, Some(900.0), 100.0, 6.0)], None, false, None)), [1, 2]);
        assert_eq!(ids(longest(1000.0, &[x(1, None, -200.0, 5.0)], None, false, None)), [0; 0]);
        // পুরনো সময়ের
        assert_eq!(ids(longest(1000.0, &[x(1, Some(1500.0), 500.0, 5.0)], Some(ORDER + 6.0), false, None)), [0; 0]);
    }
    #[test]
    fn words() {
        assert!(secret("Your bKash PIN is 1234") && secret("123456 is your code") && !secret("You have received Tk 5.00 from 01700000001."));
        assert_eq!((number("+8801711111111"), number("8801711111111"), number("01711111111"), number("8812")), ("01711111111", "01711111111", "01711111111", "8812"));
        assert_eq!((taka(150305.0), paisa_signed("-12.50"), paisa("1503.05")), ("1503.05".into(), -1250.0, Some(150305.0)));
    }    /// প্রতিটা লেখায় Node-এর আসল parser.js যা বলে হুবহু তাই (tests/parity/smsWords.js বানায়)
    #[test]
    fn same_as_node() {
        let cases: Value = serde_json::from_str(include_str!("../../tests/fixtures/smsWords.json")).unwrap();
        assert!(cases.as_array().unwrap().len() > 300);
        for c in cases.as_array().unwrap() {
            let s = c["text"].as_str().unwrap();
            let shown = |m: Option<Move>| m.map_or(Value::Null, |m| json!([m.amount, m.fee, m.balance, m.delta, m.trx]));
            let mine = json!({ "text": s, "secret": secret(s), "outcome": outcome(s), "ids": trx_ids(s), "mask": mask(s), "none": no_balance(s), "bill": shown(bill(s)), "loose": shown(loose(s, None)), "near": shown(loose(s, c["now"].as_f64())), "now": c["now"] });
            let same = |a: &Value, b: &Value| js::string(a) == js::string(b);
            for k in ["secret", "outcome", "mask", "none"] {
                assert_eq!(mine[k], c[k], "{k}: {s}");
            }
            for k in ["ids", "bill", "loose", "near"] {
                assert!(same(&mine[k], &c[k]), "{k}: {s}\n{} {}", mine[k], c[k]);
            }
        }
    }
}
