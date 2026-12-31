//! payment পেজসমূহ native Rust-এ; registration partials.rs-এ।

pub(crate) mod night2 {
//! night-batch-2 payment পেজ — native Rust rendering (partials.rs থেকে সরানো, helper এখানে duplicate)।
use serde_json::{json, Value};
use std::path::Path;

/// payment/history data-pm-row JSON
fn nb_tx_row(tx: &Value, status_text: &str, en: bool, t: &dyn Fn(&str) -> String) -> String {
    let deposit = get(tx, "type").as_str() == Some("deposit");
    let tone = match get(tx, "status").as_str() {
        Some("approved") => "won", Some("rejected") | Some("cancelled") => "lost", _ => "pending" };
    let mut rows: Vec<Value> = vec![
        json!([t("amount"), format!("৳{}", locale_num(tx.get("amount"), en))]),
        json!([t("payment_method_label"), or(get(tx, "method"), "-")]),
    ];
    if js_num(tx.get("fee_amount")) > 0.0 {
        rows.push(json!([t("hist_fee"), format!("৳{}", locale_num(tx.get("fee_amount"), en))]));
    }
    rows.push(json!([t("status_label"), status_text]));
    if truthy(get(tx, "transaction_id")) {
        rows.push(json!([t("dp_trx_label"), string_of(tx.get("transaction_id"))]));
    }
    if js_num(tx.get("bonus")) > 0.0 {
        rows.push(json!([t("hist_bonus"), format!("৳{}", locale_num(tx.get("bonus"), en))]));
    }
    if js_num(tx.get("turnoverLeft")) > 0.0 {
        rows.push(json!([t("hist_turnover_left"), format!("৳{}", locale_num(tx.get("turnoverLeft"), en))]));
    }
    rows.push(json!([t("date"), locale_date(tx.get("created_at"), en)]));
    js_json(&json!({"title": if deposit { format!("⬇️ {}", t("hist_deposit")) } else { format!("⬆️ {}", t("hist_withdraw")) },
        "tone": tone, "rows": rows}))
}

fn nb_hist_qs(filter: &Value, next: &Value) -> String {
    let mut parts: Vec<String> = Vec::new();
    for k in ["type", "quick", "from", "to"] {
        if truthy(get(filter, k)) { parts.push(format!("{k}={}", encode_uri(&text(get(filter, k))))); }
    }
    parts.push(format!("before={}", text(next)));
    parts.join("&")
}

fn nb_logo(m: &str) -> Option<&'static str> {
    match m { "bkash" => Some("/images/bkash.png"), "nagad" => Some("/images/nagad.png"),
        "rocket" => Some("/images/rocket.png"), "upay" => Some("/images/upay.png"),
        "crypto" | "usdt" => Some("/images/usdt.png"), _ => None }
}

fn nb_method_name(m: &str, t: &dyn Fn(&str) -> String) -> Option<String> {
    match m { "bkash" => Some("bKash".into()), "nagad" => Some("Nagad".into()),
        "rocket" => Some("Rocket".into()), "upay" => Some("Upay".into()),
        "bank" => Some(t("apay_method_bank")), "crypto" => Some("USDT".into()), _ => None }
}

fn truthy(v: &Value) -> bool {
    match v { Value::Null => false, Value::Bool(b) => *b, Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0), Value::String(s) => !s.is_empty(), _ => true }
}

fn text(v: &Value) -> String {
    match v { Value::Null => String::new(), Value::String(s) => s.clone(), Value::Bool(b) => b.to_string(),
        Value::Number(n) => { let f = n.as_f64().unwrap_or(0.0); if f == f.trunc() && f.abs() < 1e15 { format!("{}", f as i64) } else { n.to_string() } }
        Value::Array(a) => a.iter().map(|x| if x.is_null() { String::new() } else { text(x) }).collect::<Vec<_>>().join(","),
        _ => "[object Object]".into() }
}

/// EJS <%= %> escape (ejs-utils escapeXML)
fn esc(v: &Value) -> String {
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&#34;").replace('\'', "&#39;")
}

fn get<'a>(l: &'a Value, k: &str) -> &'a Value { l.get(k).unwrap_or(&Value::Null) }

fn or<'a>(v: &'a Value, fallback: &'a str) -> String { if truthy(v) { text(v) } else { fallback.into() } }

fn ui_str(op: &str, args: Value) -> String { text(&ui_call(op, args)) }

fn initials(v: &Value) -> String { ui_str("initials", json!([v])) }

/// adminCan(key); shim __can-এ না থাকলে আগের মতো true
fn can(l: &Value, k: &str) -> bool { get(get(l, "__can"), k) != &json!(false) }

/// Date#toISOString
fn iso_time(v: &Value) -> String {
    let Some(ms) = date_ms(Some(v)) else { return String::new() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{min:02}:{sec:02}.{:03}Z", ms.rem_euclid(1000))
}

/// adminUi.relTime (page.js)
fn rel_time(v: &Value, t: &dyn Fn(&str) -> String) -> String {
    let ms = date_ms(Some(v));
    let r = ui_call("relTime", json!([ms, now_ms()]));
    let Some(kind) = r.get("kind").and_then(Value::as_str) else { return text(&r) };
    let tr = |k: &str, fb: &str| { let v = t(k); if v != k { v } else { fb.into() } };
    match kind {
        "just_now" => tr("aui_time_just_now", "just now"),
        "date" => iso_time(&json!(r.get("ms").cloned().unwrap_or(Value::Null))).chars().take(10).collect(),
        _ => {
            let fb = match kind { "min" => "{n} min ago", "hr" => "{n} h ago", _ => "{n} d ago" };
            js_replace(&tr(&format!("aui_time_{kind}_ago"), fb), "{n}", &text(get(&r, "n")))
        }
    }
}

/// include() — মূল locals-এর ওপর মান বসিয়ে
fn inc(root: &Path, l: &Value, lang: &str, stamp: &str, name: &str, extra: Value) -> String {
    crate::partials::render(root, name, &merged(l, extra).to_string(), lang, stamp)
}

/// intl.js Number#toLocaleString('en-US'|'bn-BD') (ভগ্নাংশ সর্বোচ্চ ৩ ঘর)
fn locale_num(v: Option<&Value>, en: bool) -> String {
    let n = js_num(v);
    if n.is_nan() { return "NaN".into(); }
    if !n.is_finite() { return format!("{}∞", if n < 0.0 { "-" } else { "" }); }
    let s = format!("{:.3}", n.abs());
    let (whole, frac) = s.split_once('.').unwrap_or((&s, ""));
    let frac = frac.trim_end_matches('0');
    let out = format!("{}{}{}", if n.is_sign_negative() { "-" } else { "" }, group_num(whole, en),
        if frac.is_empty() { String::new() } else { format!(".{frac}") });
    if en { out } else { bangla_digits(&out) }
}

/// intl.js new Date(v).toLocaleString('en-US'|'bn-BD') (UTC); v JSON-এ ISO লেখা হয়ে আসে
fn locale_date(v: Option<&Value>, en: bool) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    let date = if en { format!("{m}/{d}/{y}") } else { format!("{d}/{m}/{y}") };
    let out = format!("{date}, {h12}:{min:02}:{sec:02} {}", if h < 12 { "AM" } else { "PM" });
    if en { out } else { bangla_digits(&out) }
}

/// JS Number(v); ঘর না থাকলে undefined → NaN
fn js_num(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(x)) => x.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => js_num_str(s),
        Some(Value::Array(a)) => js_num_str(&a.iter()
            .map(|x| if x.is_null() { String::new() } else { text(x) })
            .collect::<Vec<_>>().join(",")),
        Some(_) => f64::NAN,
    }
}

fn num_str(n: f64) -> String {
    if n.is_nan() { "NaN".into() }
    else if n.is_infinite() { if n < 0.0 { "-Infinity".into() } else { "Infinity".into() } }
    else { text(&json!(n)) }
}

/// JS String#replace(লেখা, লেখা): প্রথম মিল, $&, $$, $`, $' সহ
fn js_replace(s: &str, pat: &str, repl: &str) -> String {
    let Some(i) = s.find(pat) else { return s.into() };
    let (pre, post) = (&s[..i], &s[i + pat.len()..]);
    let mut r = String::new();
    let mut chars = repl.chars();
    while let Some(c) = chars.next() {
        if c != '$' { r.push(c); continue; }
        match chars.next() {
            Some('$') => r.push('$'),
            Some('&') => r += pat,
            Some('`') => r += pre,
            Some('\'') => r += post,
            Some(other) => { r.push('$'); r.push(other); }
            None => r.push('$'),
        }
    }
    format!("{pre}{r}{post}")
}

/// intl.js toLocaleString('en-US', { timeZone: 'Asia/Dhaka' })
fn us_dhaka(v: Option<&Value>) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms + 6 * 3_600_000);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    format!("{m}/{d}/{y}, {h12}:{min:02}:{sec:02} {}", if h < 12 { "AM" } else { "PM" })
}

/// JS === (ঘর না থাকলে undefined, null থেকে আলাদা)
fn strict_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// JS String(v); ঘর না থাকলে "undefined", null হলে "null"
fn string_of(v: Option<&Value>) -> String {
    match v { None => "undefined".into(), Some(Value::Null) => "null".into(), Some(x) => text(x) }
}

/// admin-layout include
fn admin_layout(root: &Path, l: &Value, lang: &str, stamp: &str, extra: Value) -> String {
    crate::partials::render(root, "admin-layout", &merged(l, extra).to_string(), lang, stamp)
}

fn json_safe(v: Value) -> String {
    crate::admin_ui::call(&json!({"op": "jsonScriptSafe", "args": [v]})).as_str().unwrap_or("").to_string()
}

/// JS JSON.stringify
fn js_json(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into()),
        Value::Array(a) => format!("[{}]", a.iter().map(js_json).collect::<Vec<_>>().join(",")),
        Value::Object(o) => format!("{{{}}}", o.iter().map(|(k, x)| format!("{}:{}", js_json(&json!(k)), js_json(x))).collect::<Vec<_>>().join(",")),
    }
}

fn encode_uri(s: &str) -> String { s.bytes().map(|b| match b { b'A'..=b'Z'|b'a'..=b'z'|b'0'..=b'9'|b'-'|b'_'|b'.'|b'~'|b'!'|b'*'|b'\''|b'('|b')' => (b as char).to_string(), _ => format!("%{b:02X}") }).collect() }

/// adminUi.* (page.js) — হিসাব admin_ui.rs-এ
fn ui_call(op: &str, args: Value) -> Value { crate::admin_ui::call(&json!({"op": op, "args": args})) }

/// new Date(v).getTime(); v JSON-এ ISO লেখা হয়ে আসে
fn date_ms(v: Option<&Value>) -> Option<i64> {
    match v {
        None => None,
        Some(Value::Null) => Some(0),
        Some(Value::Bool(b)) => Some(i64::from(*b)),
        Some(Value::Number(x)) => x.as_f64().filter(|f| f.is_finite()).map(|f| f as i64),
        Some(Value::String(s)) => parse_iso_ms(s),
        Some(_) => None,
    }
}

/// (বছর, মাস, দিন, ঘণ্টা, মিনিট, সেকেন্ড) UTC
fn ymd_hms(ms: i64) -> (i64, i64, i64, i64, i64, i64) {
    let (days, rest) = (ms.div_euclid(86_400_000), ms.rem_euclid(86_400_000));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d, rest / 3_600_000, rest / 60_000 % 60, rest / 1000 % 60)
}

fn now_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

/// মূল locals-এর ওপর include-এর মান বসিয়ে
fn merged(l: &Value, extra: Value) -> Value {
    let mut inner = l.clone();
    if let (Some(o), Some(e)) = (inner.as_object_mut(), extra.as_object()) {
        for (k, v) in e { o.insert(k.clone(), v.clone()); }
    }
    inner
}

fn bangla_digits(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_digit() { char::from_u32('০' as u32 + c as u32 - '0' as u32).unwrap() } else { c }).collect()
}

/// সংখ্যার পূর্ণ অংশে কমা: en হলে হাজার, নইলে লাখ (en-IN/bn-BD)
fn group_num(whole: &str, en: bool) -> String {
    if en {
        let mut g = String::new();
        for (i, c) in whole.chars().enumerate() {
            if i > 0 && (whole.len() - i) % 3 == 0 { g.push(','); }
            g.push(c);
        }
        g
    } else if whole.len() > 3 {
        let (head, tail) = whole.split_at(whole.len() - 3);
        let mut g = String::new();
        for (i, c) in head.chars().enumerate() {
            if i > 0 && (head.len() - i) % 2 == 0 { g.push(','); }
            g.push(c);
        }
        format!("{g},{tail}")
    } else { whole.to_string() }
}

/// JS Number(লেখা)
fn js_num_str(s: &str) -> f64 {
    let s = s.trim();
    if s.is_empty() { return 0.0; }
    match s {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    for (prefix, radix) in [("0x", 16), ("0X", 16), ("0b", 2), ("0B", 2), ("0o", 8), ("0O", 8)] {
        if let Some(rest) = s.strip_prefix(prefix) {
            return i64::from_str_radix(rest, radix).map_or(f64::NAN, |n| n as f64);
        }
    }
    s.parse().unwrap_or(f64::NAN)
}

fn parse_iso_ms(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    let num = |a: usize, z: usize| -> Option<i64> {
        let t = s.get(a..z)?;
        if t.is_empty() || !t.bytes().all(|c| c.is_ascii_digit()) { return None; }
        t.parse().ok()
    };
    if b.len() < 10 || b.get(4) != Some(&b'-') || b.get(7) != Some(&b'-') { return None; }
    let (y, mo, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let last = match mo { 2 => if leap { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, 1..=12 => 31, _ => return None };
    if d < 1 || d > last { return None; }
    let (mut h, mut min, mut sec, mut ms, mut off) = (0i64, 0i64, 0i64, 0i64, 0i64);
    if b.len() > 10 {
        if !matches!(b[10], b'T' | b' ') || b.get(13) != Some(&b':') { return None; }
        h = num(11, 13)?;
        min = num(14, 16)?;
        let mut i = 16;
        if b.get(i) == Some(&b':') { sec = num(17, 19)?; i = 19; }
        if b.get(i) == Some(&b'.') {
            let start = i + 1;
            let mut end = start;
            while b.get(end).is_some_and(u8::is_ascii_digit) { end += 1; }
            if end == start { return None; }
            ms = format!("{:0<3}", &s[start..end.min(start + 3)]).parse().ok()?;
            i = end;
        }
        match b.get(i) {
            None => {}
            Some(b'Z') if i + 1 == b.len() => {}
            Some(&sign @ (b'+' | b'-')) => {
                let rest = s.get(i + 1..)?.replace(':', "");
                if rest.len() != 4 || !rest.bytes().all(|c| c.is_ascii_digit()) { return None; }
                off = rest[..2].parse::<i64>().ok()? * 60 + rest[2..].parse::<i64>().ok()?;
                if sign == b'-' { off = -off; }
            }
            _ => return None,
        }
        if h > 23 || min > 59 || sec > 59 { return None; }
    }
    let yy = if mo <= 2 { y - 1 } else { y };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * (mo + if mo > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some((((days * 24 + h) * 60 + min - off) * 60 + sec) * 1000 + ms)
}


#[inline(never)]
pub(crate) fn render(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str,
                   t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let l = l.clone();
    match name {
        "payment-deposits" => {
            let methods = get(&l, "methods").as_array().cloned().unwrap_or_default();
            let totals = get(&l, "totals").clone();
            let totals = &totals;
            let requests = get(&l, "requests").as_array().cloned().unwrap_or_default();
            let mut out = String::new();
            out += &admin_layout(root, &l, lang, stamp, json!({"pageId": "payment-deposits", "part": "open", "title": t("dep_title"), "active": "deposits", "pageHeader": {"phTitle": t("dep_page_title"), "phSubtitle": t("dep_page_sub")}}));
            out += "\n  \n    \n    \n      \n      \n\n      <!-- মেথড ট্যাব — routes/payment.js-এর VALID_METHODS থেকে আসে, এখানে আর হার্ডকোড নেই -->\n      <div class=\"dep-tabs\">\n        ";
            for mth in &methods {
            out += "\n        <a href=\"/payment/admin/deposits?method=";
            out += &(esc(get(mth, "key")));
            out += "&quick=";
            out += &(esc(get(&l, "quick")));
            out += "&from=";
            out += &(esc(get(&l, "from")));
            out += "&to=";
            out += &(esc(get(&l, "to")));
            out += "\" class=\"dep-tab ";
            out += &(if strict_eq(l.get("method"), mth.get("key")) { "active".to_string() } else { String::new() });
            out += "\">\n          <i class=\"fas ";
            out += &(esc(get(mth, "icon")));
            out += "\"></i> ";
            out += &(esc(get(mth, "label")));
            out += " <span class=\"cnt\">";
            out += &(esc(get(&totals.get(text(get(mth, "key"))).cloned().unwrap_or_else(|| json!({"cnt": 0})), "cnt")));
            out += "</span>\n        </a>\n        ";
            }
            out += "\n      </div>\n\n      <!-- প্রতিটা মেথডের টোটাল (একসাথে) -->\n      <div class=\"dep-totals\">\n        ";
            for mth in &methods { let tt = totals.get(text(get(mth, "key"))).cloned().unwrap_or_else(|| json!({"total": 0, "cnt": 0})); let tt = &tt;
            out += "\n        <div class=\"dep-total-card ";
            out += &(if strict_eq(l.get("method"), mth.get("key")) { "active".to_string() } else { String::new() });
            out += "\">\n          <div class=\"label\">";
            out += &(esc(get(mth, "label")));
            out += " — Total Deposit</div>\n          <div class=\"value\">৳";
            out += &(esc(&json!(locale_num(tt.get("total"), true))));
            out += "</div>\n          <div class=\"sub\">";
            out += &(esc(&json!(js_replace(&t("dep_approved_count"), "{count}", &string_of(tt.get("cnt"))))));
            out += "</div>\n        </div>\n        ";
            }
            out += "\n      </div>\n\n      <!-- ডেট ফিল্টার -->\n      <form class=\"dep-filters\" method=\"GET\" action=\"/payment/admin/deposits\">\n        <input type=\"hidden\" name=\"method\" value=\"";
            out += &(esc(get(&l, "method")));
            out += "\">\n        <a class=\"dep-preset ";
            out += &(if get(&l, "quick").as_str() == Some("today") { "active".to_string() } else { String::new() });
            out += "\" href=\"/payment/admin/deposits?method=";
            out += &(esc(get(&l, "method")));
            out += "&quick=today\">";
            out += &(te("dep_quick_today"));
            out += "</a>\n        <a class=\"dep-preset ";
            out += &(if get(&l, "quick").as_str() == Some("7d") { "active".to_string() } else { String::new() });
            out += "\" href=\"/payment/admin/deposits?method=";
            out += &(esc(get(&l, "method")));
            out += "&quick=7d\">";
            out += &(te("dep_quick_7d"));
            out += "</a>\n        <a class=\"dep-preset ";
            out += &(if get(&l, "quick").as_str() == Some("30d") { "active".to_string() } else { String::new() });
            out += "\" href=\"/payment/admin/deposits?method=";
            out += &(esc(get(&l, "method")));
            out += "&quick=30d\">";
            out += &(te("dep_quick_30d"));
            out += "</a>\n        <a class=\"dep-preset ";
            out += &(if get(&l, "quick").as_str() == Some("90d") { "active".to_string() } else { String::new() });
            out += "\" href=\"/payment/admin/deposits?method=";
            out += &(esc(get(&l, "method")));
            out += "&quick=90d\">";
            out += &(te("dep_quick_90d"));
            out += "</a>\n        <a class=\"dep-preset ";
            out += &(if get(&l, "quick").as_str() == Some("year") { "active".to_string() } else { String::new() });
            out += "\" href=\"/payment/admin/deposits?method=";
            out += &(esc(get(&l, "method")));
            out += "&quick=year\">";
            out += &(te("dep_quick_year"));
            out += "</a>\n        <span class=\"dz97-1\"></span>\n        <input class=\"ui-input\" type=\"date\" name=\"from\" value=\"";
            out += &(esc(get(&l, "from")));
            out += "\">\n        <input class=\"ui-input\" type=\"date\" name=\"to\" value=\"";
            out += &(esc(get(&l, "to")));
            out += "\">\n        <input type=\"hidden\" name=\"quick\" value=\"custom\">\n        <button type=\"submit\">";
            out += &(te("dep_apply_range"));
            out += "</button>\n      </form>\n\n      <!-- ট্রানজেকশন লিস্ট -->\n      <table class=\"ui-table ui-table--cards dep-table\">\n        <thead>\n          <tr>\n            <th>";
            out += &(te("dep_col_user"));
            out += "</th>\n            <th>";
            out += &(te("dep_col_amount"));
            out += "</th>\n            <th>";
            out += &(te("dep_col_txid"));
            out += "</th>\n            <th>";
            out += &(te("dep_col_account"));
            out += "</th>\n            <th>";
            out += &(te("dep_col_status"));
            out += "</th>\n            <th>";
            out += &(te("dep_col_time"));
            out += "</th>\n            <th>";
            out += &(te("dep_col_action"));
            out += "</th>\n          </tr>\n        </thead>\n        <tbody>\n          ";
            if truthy(get(&l, "loadError")) {
            out += "\n            <tr><td colspan=\"7\" class=\"dep-empty data-load-error-cell\" role=\"alert\">";
            out += &(te("common_stats_load_failed"));
            out += "</td></tr>\n          ";
            } else if requests.is_empty() {
            out += "\n            <tr><td colspan=\"7\" class=\"dep-empty\">";
            out += &(esc(&json!(js_replace(&t("dep_empty"), "{method}", &string_of(l.get("method"))))));
            out += "</td></tr>\n          ";
            }
            out += "\n          ";
            for r in &requests {
            out += "\n            <tr>\n              <td>";
            out += &(esc(get(r, "username")));
            out += "</td>\n              <td>৳";
            out += &(esc(&json!(locale_num(r.get("amount"), true))));
            out += "</td>\n              <td>";
            if truthy(get(r, "transaction_id")) {
            out += "<span class=\"trx-id\" role=\"button\" tabindex=\"0\" title=\"";
            out += &(te("tap_to_copy"));
            out += "\">";
            out += &(esc(get(r, "transaction_id")));
            out += "</span>";
            } else {
            out += "-";
            }
            out += "</td>\n              <td>";
            out += &(esc(&json!(or(get(r, "account_number"), "-"))));
            out += "</td>\n              <td><span class=\"dep-status ";
            out += &(esc(get(r, "status")));
            out += "\">";
            out += &(esc(get(r, "status")));
            out += "</span></td>\n              <td>";
            out += &(esc(&json!(us_dhaka(r.get("created_at")))));
            out += "</td>\n              <td class=\"dep-actions\">\n                ";
            if get(r, "status").as_str() == Some("pending") {
            out += "\n                  <form action=\"/payment/admin/approve/";
            out += &(esc(get(r, "id")));
            out += "\" method=\"POST\">\n                    <button type=\"submit\" class=\"dep-btn-approve\"><i class=\"fas fa-check\"></i> ";
            out += &(te("dep_approve"));
            out += "</button>\n                  </form>\n                  <form action=\"/payment/admin/reject/";
            out += &(esc(get(r, "id")));
            out += "\" method=\"POST\" data-confirm=\"";
            out += &(te("dep_reject_confirm"));
            out += "\">\n                    <button type=\"submit\" class=\"dep-btn-reject\"><i class=\"fas fa-xmark\"></i> ";
            out += &(te("dep_reject"));
            out += "</button>\n                  </form>\n                ";
            } else {
            out += "\n                  —\n                ";
            }
            out += "\n              </td>\n            </tr>\n          ";
            }
            out += "\n        </tbody>\n      </table>\n    \n  \n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out += "\n";
            out
        }
        "payment-history" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let filter = get(&l, "filter").clone();
            let filter = &filter;
            let requests = get(&l, "requests").as_array().cloned().unwrap_or_default();
            let mut out = String::new();
            out += &inc(root, &l, lang, stamp, "head", json!({}));
            out += "\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz95-1 { padding: 15px; padding-bottom: 100px; }\n  .dz95-2 { color: var(--text-main); text-decoration: none; width: 40px; height: 40px; background: rgba(255,255,255,0.05); border-radius: 50%; display: flex; align-items: center; justify-content: center; }\n  .dz95-3 { color: var(--text-main); font-size: 20px; font-weight: 800; }\n  .dz95-4 { display: flex; gap: 8px; overflow-x: auto; padding-bottom: 4px; margin-bottom: 10px; }\n  .dz95-5 { white-space: nowrap; padding: 8px 16px; border-radius: 20px; font-size: 12px; font-weight: 700; border: 1px solid var(--border-glass); background: var(--bg-card); color: var(--text-main); text-decoration: none; }\n  .dz95-6 { flex: 1; background: var(--bg-card); border: 1px solid var(--border-glass); border-radius: 10px; padding: 8px 10px; color: var(--text-main); font-size: 12px; }\n  .dz95-7 { color: var(--text-muted); font-size: 12px; }\n  .dz95-8 { background: var(--grad-gold); border: none; color: #000; padding: 8px 14px; border-radius: 10px; font-size: 12px; font-weight: 800; }\n  .dz95-9 { background: rgba(239,68,68,0.08); border: 1px solid rgba(239,68,68,0.35); border-radius: 14px; padding: 14px; margin-bottom: 12px; color: #f87171; font-size: 13px; font-weight: 600; text-align: center; }\n  .dz95-10 { background: var(--bg-card); border: 1px solid var(--border-glass); border-radius: 14px; padding: 14px 16px; }\n  .dz95-11 { color: var(--text-main); font-size: 14px; font-weight: 700; }\n  .dz95-12 { font-size: 10px; color: var(--text-accent); font-weight: 600; }\n  .dz95-13 { color: var(--text-muted); font-size: 11px; margin-top: 3px; }\n  .dz95-14 { color: var(--text-muted); font-size: 11px; margin-top: 2px; }\n  .dz95-15 { color: var(--text-accent); font-size: 15px; font-weight: 800; }\n  .dz95-16 { display: flex; gap: 8px; margin-top: 10px; border-top: 1px solid var(--border-glass); padding-top: 10px; }\n  .dz95-17 { flex: 1; text-align: center; padding: 7px 0; border-radius: 8px; font-size: 12px; font-weight: 700; background: var(--bg-glass); color: var(--text-main); text-decoration: none; border: 1px solid var(--border-glass); }\n  .dz95-18 { flex: 1; }\n  .dz95-19 { width: 100%; padding: 7px 0; border-radius: 8px; font-size: 12px; font-weight: 700; background: rgba(239,68,68,0.12); color: var(--red-text); border: 1px solid rgba(239,68,68,0.3); }\n  .dz95-20 { text-align: center; padding: 40px 0; color: var(--text-muted); font-size: 13px; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im96-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 20px; }\n  .im96-2 { margin-bottom: 16px; }\n  .im96-3 { display: flex; gap: 8px; align-items: center; }\n  .im96-4 { display: flex; flex-direction: column; gap: 10px; }\n  .im96-5 { display: flex; justify-content: space-between; align-items: center; }\n  .im96-6 { text-align: right; }\n</style>\n\n\n<div class=\"container dz95-1\">\n  <div class=\"im96-1\">\n    <a class=\"dz95-2\" href=\"/profile\">\n      <i class=\"fas fa-chevron-left\"></i>\n    </a>\n    <h1 class=\"dz95-3\">\n      ";
            out += &(esc(&json!(match get(filter, "type").as_str() { Some("deposit") => t("hist_deposit_record"), Some("withdraw") => t("hist_withdraw_record"), _ => t("hist_tx_record") })));
            out += "\n    </h1>\n  </div>\n\n  ";
            out += &inc(root, &l, lang, stamp, "flash", json!({}));
            out += "\n\n  <!-- কুইক ডেট ফিল্টার -->\n  <form class=\"im96-2\" method=\"GET\" action=\"/payment/history\">\n    ";
            if truthy(get(filter, "type")) {
            out += "<input type=\"hidden\" name=\"type\" value=\"";
            out += &(esc(get(filter, "type")));
            out += "\">";
            }
            out += "\n    <div class=\"dz95-4\">\n      <button type=\"submit\" name=\"quick\" value=\"today\" style=\"white-space:nowrap; padding: 8px 16px; border-radius: 20px; font-size: 12px; font-weight: 700; border: 1px solid var(--border-glass); background: ";
            out += &(if get(filter, "quick").as_str() == Some("today") { "var(--grad-gold)".to_string() } else { "var(--bg-card)".to_string() });
            out += "; color: ";
            out += &(if get(filter, "quick").as_str() == Some("today") { "#000".to_string() } else { "var(--text-main)".to_string() });
            out += ";\">";
            out += &(te("hist_today"));
            out += "</button>\n      <button type=\"submit\" name=\"quick\" value=\"yesterday\" style=\"white-space:nowrap; padding: 8px 16px; border-radius: 20px; font-size: 12px; font-weight: 700; border: 1px solid var(--border-glass); background: ";
            out += &(if get(filter, "quick").as_str() == Some("yesterday") { "var(--grad-gold)".to_string() } else { "var(--bg-card)".to_string() });
            out += "; color: ";
            out += &(if get(filter, "quick").as_str() == Some("yesterday") { "#000".to_string() } else { "var(--text-main)".to_string() });
            out += ";\">";
            out += &(te("hist_yesterday"));
            out += "</button>\n      <button type=\"submit\" name=\"quick\" value=\"7days\" style=\"white-space:nowrap; padding: 8px 16px; border-radius: 20px; font-size: 12px; font-weight: 700; border: 1px solid var(--border-glass); background: ";
            out += &(if get(filter, "quick").as_str() == Some("7days") { "var(--grad-gold)".to_string() } else { "var(--bg-card)".to_string() });
            out += "; color: ";
            out += &(if get(filter, "quick").as_str() == Some("7days") { "#000".to_string() } else { "var(--text-main)".to_string() });
            out += ";\">";
            out += &(te("hist_7days"));
            out += "</button>\n      <a class=\"dz95-5\" href=\"/payment/history";
            out += &(esc(&json!(if truthy(get(filter, "type")) { format!("?type={}", text(get(filter, "type"))) } else { String::new() })));
            out += "\">";
            out += &(te("hist_all"));
            out += "</a>\n    </div>\n    <div class=\"im96-3\">\n      <input class=\"dz95-6\" type=\"date\" name=\"from\" value=\"";
            out += &(esc(get(filter, "from")));
            out += "\">\n      <span class=\"dz95-7\">";
            out += &(te("hist_from"));
            out += "</span>\n      <input class=\"dz95-6\" type=\"date\" name=\"to\" value=\"";
            out += &(esc(get(filter, "to")));
            out += "\">\n      <button class=\"dz95-8\" type=\"submit\">";
            out += &(te("hist_filter"));
            out += "</button>\n    </div>\n  </form>\n\n  <!-- লোড ব্যর্থ হলে: রুট এখানে খালি তালিকা পাঠায়, তাই এই ব্যানারটা না\n       থাকলে \"ডেটাবেস ডাউন\" আর \"এই সময়ে সত্যিই কোনো লেনদেন নেই\" ইউজারের\n       কাছে হুবহু একরকম দেখাত। টাকার পেজে ওই দুটো গুলিয়ে ফেলা বিপজ্জনক। -->\n  ";
            if truthy(get(&l, "loadError")) {
            out += "\n    <div class=\"dz95-9\" id=\"historyLoadError\" role=\"alert\">\n      <i class=\"fas fa-triangle-exclamation\"></i> ";
            out += &(te("common_history_load_failed"));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <!-- রেকর্ড লিস্ট -->\n  <div class=\"im96-4\">\n    ";
            if !requests.is_empty() {
            out += "\n      ";
            for tx in &requests {
            out += "\n        ";
            let status_color = match get(tx, "status").as_str() { Some("approved") => "#10b981", Some("rejected") | Some("cancelled") => "#ef4444", _ => "#f59e0b" };
            out += "\n        ";
            let status_text = match get(tx, "status").as_str() { Some("approved") => t("hist_status_success"), Some("rejected") => t("hist_status_rejected"), Some("cancelled") => t("hist_status_cancelled"), _ => t("hist_status_pending") };
            out += "\n        ";
            out += "\n        <div class=\"dz95-10 pm-rowlink\" role=\"button\" tabindex=\"0\" data-pm-row=\"";
            out += &(esc(&json!(nb_tx_row(tx, &status_text, en, &t))));
            out += "\">\n          <div class=\"im96-5\">\n            <div>\n              <div class=\"dz95-11\">\n                ";
            out += &(esc(&json!(if get(tx, "type").as_str() == Some("deposit") { format!("⬇️ {}", t("hist_deposit")) } else { format!("⬆️ {}", t("hist_withdraw")) })));
            out += "\n                ";
            if get(tx, "gateway").as_str() == Some("sslcommerz") {
            out += "<span class=\"dz95-12\"> (";
            out += &(te("hist_auto"));
            out += ")</span>";
            }
            out += "\n              </div>\n              <div class=\"dz95-13\">";
            out += &(esc(&json!(or(get(tx, "method"), "-"))));
            out += " · ";
            out += &(esc(&json!(locale_date(tx.get("created_at"), en))));
            out += "</div>\n              ";
            if truthy(get(tx, "transaction_id")) {
            out += "<div class=\"dz95-14\">TrxID: ";
            out += &(esc(get(tx, "transaction_id")));
            out += "</div>";
            }
            out += "\n            </div>\n            <div class=\"im96-6\">\n              <div class=\"dz95-15\">৳";
            out += &(esc(&json!(locale_num(tx.get("amount"), en))));
            out += "</div>\n              <div style=\"color: ";
            out += &(esc(&json!(status_color)));
            out += "; font-size: 11px; font-weight: 700; margin-top: 3px;\">";
            out += &(esc(&json!(status_text.clone())));
            out += "</div>\n            </div>\n          </div>\n          ";
            if get(tx, "type").as_str() == Some("deposit") && get(tx, "status").as_str() == Some("pending") && !truthy(get(tx, "gateway")) && !truthy(get(tx, "gateway_tran_id")) {
            out += "\n            <div class=\"dz95-16\">\n              <form class=\"dz95-18\" method=\"POST\" action=\"/payment/deposit/";
            out += &(esc(get(tx, "id")));
            out += "/cancel\" data-confirm=\"";
            out += &(te("hist_cancel_confirm"));
            out += "\">\n                <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(or(get(&l, "csrfToken"), ""))));
            out += "\">\n                <button class=\"dz95-19\" type=\"submit\">✖ ";
            out += &(te("hist_cancel"));
            out += "</button>\n              </form>\n            </div>\n          ";
            }
            out += "\n        </div>\n      ";
            }
            out += "\n      ";
            if truthy(get(&l, "nextBefore")) {
            out += "\n        <a class=\"dz95-5\" href=\"/payment/history?";
            out += &(esc(&json!(nb_hist_qs(filter, get(&l, "nextBefore")))));
            out += "\">";
            out += &(te("hist_load_more"));
            out += "</a>\n      ";
            }
            out += "\n    ";
            } else if !truthy(get(&l, "loadError")) {
            out += "\n      <div class=\"dz95-20\">";
            out += &(te("hist_no_records"));
            out += "</div>\n    ";
            }
            out += "\n  </div>\n</div>\n\n";
            out += &inc(root, &l, lang, stamp, "profile-modal-assets", json!({}));
            out += "\n";
            out += &inc(root, &l, lang, stamp, "navbar", json!({}));
            out += "\n";
            out += &inc(root, &l, lang, stamp, "bottom-nav", json!({}));
            out += "\n</body></html>\n";
            out
        }
        "payment-admin" => {
            let tab = if get(&l, "tab").as_str() == Some("withdraw") { "withdraw" } else { "deposit" };
            let dir = if tab == "withdraw" { "out" } else { "in" };
            let reqs = get(&l, "requests").as_array().cloned().unwrap_or_default();
            let pend: Vec<&Value> = reqs.iter().filter(|r| get(r, "status").as_str() == Some("pending")).collect();
            let pend_len = pend.len();
            let pending_total: f64 = pend.iter().map(|r| { let n = js_num(r.get("amount")); if n.is_nan() { 0.0 } else { n } }).sum();
            let sms = get(&l, "sms").clone();
            let sms = &sms;
            let mut out = String::new();
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "open", "title": t("anav_payment_approval"), "active": if tab == "withdraw" { "payments-withdraw" } else { "payments" }, "pageHeader": {"phActions": if can(&l, "reports_view") { json!([{"btnLabel": t("anav_finance_reports"), "btnVariant": "secondary", "btnIcon": "fa-chart-pie", "btnHref": "/payment/admin/summary"}]) } else { Value::Null }}}));
            out += "\n\n<script type=\"application/json\" id=\"apay-config\">";
            out += &(json_safe(json!({"tab": tab, "dir": dir, "csrf": or(get(&l, "csrfToken"), ""),
              "logos": {"bkash": "/images/bkash.png", "nagad": "/images/nagad.png", "rocket": "/images/rocket.png", "upay": "/images/upay.png", "crypto": "/images/usdt.png", "usdt": "/images/usdt.png"},
              "names": {"bkash": "bKash", "nagad": "Nagad", "rocket": "Rocket", "upay": "Upay", "bank": t("apay_method_bank"), "crypto": "USDT"},
              "i18n": {"approve_title": t("apay_approve_title"), "approve_msg": t("apay_approve_msg"), "approve": t("apay_approve"),
                "reject_title": t("apay_reject_title"), "reject_msg": t("apay_reject_msg"), "reject": t("apay_reject"),
                "reason": t("apay_reason"), "reason_ph": t("apay_reason_ph"),
                "user": t("aui_confirm_user"), "amount": t("aui_confirm_amount"), "method": t("apay_method"), "trx": "TrxID",
                "bulk_approve_title": t("apay_bulk_approve_title"), "bulk_reject_title": t("apay_bulk_reject_title"),
                "bulk_msg": t("apay_bulk_msg"), "count": t("apay_bulk_count"), "total": t("apay_bulk_total"),
                "bulk_done": t("apay_bulk_done"), "network": t("apay_network_error"), "new_one": t("apay_new_request"),
                "copy": t("aui_copy_trx"), "pending": t("aui_status_pending"), "account": t("apay_account"), "sms": t("smsd_match"), "view_user": t("apay_view_user")}})));
            out += "</script>\n\n<section class=\"u-grid u-grid--kpi u-mb-5\" aria-label=\"";
            out += &(te("apay_summary"));
            out += "\">\n  ";
            out += &inc(root, &l, lang, stamp, "kpi-card", json!({"kpiLabel": t("apay_pending_here"), "kpiValue": pend_len, "kpiFormat": "int", "kpiSub": null, "kpiIcon": "fa-hourglass-half", "kpiIconTone": "gold", "kpiDelta": null, "kpiSpark": null, "kpiHero": true, "kpiHref": null, "kpiDeltaInvert": false}));
            out += "\n  ";
            out += &inc(root, &l, lang, stamp, "kpi-card", json!({"kpiLabel": t("apay_pending_amount"), "kpiValue": pending_total, "kpiFormat": "money", "kpiSub": null, "kpiIcon": if tab == "withdraw" { "fa-arrow-up" } else { "fa-arrow-down" }, "kpiIconTone": if tab == "withdraw" { "danger" } else { "success" }, "kpiDelta": null, "kpiSpark": null, "kpiHero": false, "kpiHref": null, "kpiDeltaInvert": false}));
            out += "\n  ";
            out += &inc(root, &l, lang, stamp, "kpi-card", json!({"kpiLabel": t("anav_tab_deposits"), "kpiValue": if truthy(get(get(&l, "pending"), "deposit")) { get(get(&l, "pending"), "deposit").clone() } else { json!(0) }, "kpiFormat": "int", "kpiSub": t("apay_waiting"), "kpiIcon": "fa-arrow-down", "kpiIconTone": "success", "kpiDelta": null, "kpiSpark": null, "kpiHero": false, "kpiHref": "/payment/admin/payments?tab=deposit", "kpiDeltaInvert": false}));
            out += "\n  ";
            out += &inc(root, &l, lang, stamp, "kpi-card", json!({"kpiLabel": t("anav_tab_withdrawals"), "kpiValue": if truthy(get(get(&l, "pending"), "withdraw")) { get(get(&l, "pending"), "withdraw").clone() } else { json!(0) }, "kpiFormat": "int", "kpiSub": t("apay_waiting"), "kpiIcon": "fa-arrow-up", "kpiIconTone": "danger", "kpiDelta": null, "kpiSpark": null, "kpiHero": false, "kpiHref": "/payment/admin/payments?tab=withdraw", "kpiDeltaInvert": false}));
            out += "\n</section>\n\n<div class=\"ui-filterbar apay-filter\" role=\"search\">\n  <div class=\"ui-filterbar__search\">\n    <label class=\"sr-only\" for=\"apay-q\">";
            out += &(te("apay_search"));
            out += "</label>\n    <i class=\"fas fa-magnifying-glass\" aria-hidden=\"true\"></i>\n    <input class=\"ui-input\" type=\"search\" id=\"apay-q\" placeholder=\"";
            out += &(te("apay_search"));
            out += "\" autocomplete=\"off\">\n  </div>\n  <div class=\"ui-filterbar__chips\" role=\"group\" aria-label=\"";
            out += &(te("aui_status_filter"));
            out += "\">\n    <button type=\"button\" class=\"ui-chip is-active\" data-apay-filter=\"pending\" aria-pressed=\"true\"><span>";
            out += &(te("aui_status_pending"));
            out += "</span><span class=\"ui-chip__count\" id=\"apay-count-pending\">";
            out += &(esc(&json!(pend_len)));
            out += "</span></button>\n    <button type=\"button\" class=\"ui-chip\" data-apay-filter=\"approved\" aria-pressed=\"false\"><span>";
            out += &(te("aui_status_approved"));
            out += "</span></button>\n    <button type=\"button\" class=\"ui-chip\" data-apay-filter=\"rejected\" aria-pressed=\"false\"><span>";
            out += &(te("aui_status_rejected"));
            out += "</span></button>\n    <button type=\"button\" class=\"ui-chip\" data-apay-filter=\"\" aria-pressed=\"false\"><span>";
            out += &(te("aui_all"));
            out += "</span></button>\n  </div>\n</div>\n\n<div class=\"apay-grid\" id=\"apay-list\" aria-live=\"polite\">\n  ";
            for r in &reqs { let m = text(get(r, "method")).to_lowercase(); let is_pending = get(r, "status").as_str() == Some("pending"); let sms_r = sms.get(text(get(r, "id"))).cloned().unwrap_or(Value::Null); let sms_r = &sms_r;
            out += "  <article class=\"ui-card apay-card";
            out += &(if is_pending { " is-pending".to_string() } else { String::new() });
            out += "\" data-pr-id=\"";
            out += &(esc(get(r, "id")));
            out += "\" data-status=\"";
            out += &(esc(get(r, "status")));
            out += "\" data-amount=\"";
            out += &(esc(&json!(num_str(if truthy(&json!(js_num(r.get("amount")))) { js_num(r.get("amount")) } else { 0.0 }))));
            out += "\" data-user=\"";
            out += &(esc(get(r, "username")));
            out += "\" data-search=\"";
            out += &(esc(&json!(format!("{} {} {} {}", string_of(r.get("username")), or(get(r, "transaction_id"), ""), or(get(r, "account_number"), ""), m).to_lowercase())));
            out += "\"";
            if !is_pending {
            out += " hidden";
            }
            out += ">\n    <header class=\"apay-card__head\">\n      ";
            if is_pending && (can(&l, "payments_approve") || can(&l, "payments_reject")) {
            out += "<label class=\"apay-card__check\"><input type=\"checkbox\" data-apay-select=\"";
            out += &(esc(get(r, "id")));
            out += "\" aria-label=\"";
            out += &(esc(&json!(js_replace(&t("apay_select"), "{user}", &string_of(r.get("username"))))));
            out += "\"></label>";
            }
            out += "\n      <span class=\"ui-avatar\" aria-hidden=\"true\">";
            if truthy(get(r, "avatar")) && text(get(r, "avatar")).starts_with('/') && !text(get(r, "avatar")).starts_with("//") {
            out += "<img src=\"";
            out += &(esc(get(r, "avatar")));
            out += "\" alt=\"\" loading=\"lazy\">";
            } else {
            out += &(esc(&json!(initials(get(r, "username")))));
            }
            out += "</span>\n      <div class=\"u-grow\">\n        <a class=\"apay-card__user\" href=\"/admin/users/";
            out += &(esc(get(r, "user_id")));
            out += "\">";
            out += &(esc(get(r, "username")));
            out += "</a>\n        <div class=\"u-small u-text-2\"><time datetime=\"";
            out += &(esc(&json!(iso_time(get(r, "created_at")))));
            out += "\" data-reltime>";
            out += &(esc(&json!(rel_time(get(r, "created_at"), &t))));
            out += "</time> · #";
            out += &(esc(get(r, "id")));
            out += "</div>\n      </div>\n      ";
            out += &inc(root, &l, lang, stamp, "badge", json!({"badgeStatus": get(r, "status"), "badgeLabel": null, "badgeTone": null, "badgeSize": "sm", "badgeIcon": null}));
            out += "\n    </header>\n    <div class=\"apay-card__amount\">";
            out += &(ui_str("moneyHtml", json!([get(r, "amount"), dir, "ui-money--lg"])));
            out += "</div>\n    ";
            if js_num(r.get("fee_amount")) > 0.0 {
            out += "<div class=\"u-small u-text-2\">";
            out += &(esc(&json!(js_replace(&js_replace(&t("apay_fee_line"), "{fee}", &num_str(js_num(r.get("fee_amount")))), "{net}", &format!("{:.2}", js_num(r.get("amount")) - js_num(r.get("fee_amount")))))));
            out += "</div>";
            }
            out += "\n    <dl class=\"apay-card__meta\">\n      <div><dt>";
            out += &(te("apay_method"));
            out += "</dt><dd class=\"u-row\">";
            if nb_logo(&m).is_some() {
            out += "<img class=\"apay-logo\" src=\"";
            out += &(esc(&json!(nb_logo(&m).unwrap_or(""))));
            out += "\" alt=\"\" width=\"20\" height=\"20\">";
            } else {
            out += "<i class=\"fas fa-building-columns u-text-2\" aria-hidden=\"true\"></i>";
            }
            out += "<span>";
            out += &(esc(&json!(nb_method_name(&m, &t).unwrap_or_else(|| or(get(r, "method"), "—")))));
            out += "</span></dd></div>\n      <div><dt>TrxID</dt><dd>";
            out += &inc(root, &l, lang, stamp, "trx", json!({"trxValue": if truthy(get(r, "transaction_id")) { get(r, "transaction_id").clone() } else { Value::Null }}));
            out += "</dd></div>\n      ";
            if truthy(get(r, "account_number")) {
            out += "<div><dt>";
            out += &(te("apay_account"));
            out += "</dt><dd class=\"u-mono\">";
            out += &(esc(get(r, "account_number")));
            out += "</dd></div>";
            }
            out += "\n      ";
            if is_pending && truthy(sms_r) {
            out += "<div><dt>";
            out += &(te("smsd_match"));
            out += "</dt><dd><b class=\"";
            out += &(if truthy(get(sms_r, "ok")) { "u-success".to_string() } else { "u-warning".to_string() });
            out += "\">";
            out += &(esc(get(sms_r, "text")));
            out += "</b></dd></div>";
            }
            out += "\n    </dl>\n    ";
            if is_pending && truthy(sms_r) && get(sms_r, "checks").as_array().is_some_and(|a| !a.is_empty()) {
            out += "<ul class=\"smsd-checks u-small\">";
            for c in get(sms_r, "checks").as_array().cloned().unwrap_or_default() { let c = &c;
            out += "<li class=\"";
            out += &(if truthy(get(c, "ok")) { "is-ok".to_string() } else { "is-no".to_string() });
            out += "\">";
            out += &(if truthy(get(c, "ok")) { "✓".to_string() } else { "✗".to_string() });
            out += " ";
            out += &(esc(get(c, "label")));
            out += "</li>";
            }
            out += "</ul>";
            }
            out += "\n    ";
            if is_pending {
            out += "    <footer class=\"apay-card__actions\">\n      <form method=\"POST\" action=\"/payment/admin/approve/";
            out += &(esc(get(r, "id")));
            out += "\" data-apay-approve>\n        <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(or(get(&l, "csrfToken"), ""))));
            out += "\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--success ui-btn--lg ui-btn--block\"><i class=\"fas fa-check\" aria-hidden=\"true\"></i><span>";
            out += &(te("apay_approve"));
            out += "</span></button>\n      </form>\n      <form method=\"POST\" action=\"/payment/admin/reject/";
            out += &(esc(get(r, "id")));
            out += "\" data-apay-reject>\n        <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(or(get(&l, "csrfToken"), ""))));
            out += "\">\n        <input type=\"hidden\" name=\"reason\" value=\"\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--soft-danger ui-btn--lg ui-btn--block\"><i class=\"fas fa-xmark\" aria-hidden=\"true\"></i><span>";
            out += &(te("apay_reject"));
            out += "</span></button>\n      </form>\n    </footer>\n    ";
            }
            out += "  </article>\n  ";
            }
            out += "</div>\n<div id=\"apay-empty\"";
            if pend_len > 0 {
            out += " hidden";
            }
            out += ">\n  ";
            out += &inc(root, &l, lang, stamp, "empty-state", json!({"emptyIcon": "fa-circle-check", "emptyTitle": t("apay_empty_title"), "emptyText": t("apay_empty_text"), "emptyTone": "success"}));
            out += "\n</div>\n\n";
            out += "\n<div class=\"apay-bulk\" id=\"apay-bulk\" hidden role=\"region\" aria-label=\"";
            out += &(te("apay_bulk_label"));
            out += "\">\n  <div class=\"apay-bulk__info\"><strong id=\"apay-bulk-count\">0</strong> <span>";
            out += &(te("apay_bulk_selected"));
            out += "</span> · <span id=\"apay-bulk-total\" class=\"u-num\">৳0</span></div>\n  <div class=\"u-row\">\n    <button type=\"button\" class=\"ui-btn ui-btn--ghost ui-btn--sm\" data-apay-bulk=\"clear\">";
            out += &(te("apay_bulk_clear"));
            out += "</button>\n    ";
            if can(&l, "payments_reject") {
            out += "<button type=\"button\" class=\"ui-btn ui-btn--soft-danger ui-btn--sm\" data-apay-bulk=\"reject\"><i class=\"fas fa-xmark\" aria-hidden=\"true\"></i><span>";
            out += &(te("apay_reject"));
            out += "</span></button>";
            }
            out += "\n    ";
            if can(&l, "payments_approve") {
            out += "<button type=\"button\" class=\"ui-btn ui-btn--success ui-btn--sm\" data-apay-bulk=\"approve\"><i class=\"fas fa-check\" aria-hidden=\"true\"></i><span>";
            out += &(te("apay_approve"));
            out += "</span></button>";
            }
            out += "\n  </div>\n</div>\n\n<script src=\"/js/payment-admin.js?v=";
            out += &(esc(&json!(or(get(&l, "assetVersion"), "dev"))));
            out += "\"></script>\n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out += "\n";
            out
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};
    use std::path::Path;
    fn r(name: &str, locals: Value) -> String { crate::partials::render(Path::new("/nonexistent"), name, &locals.to_string(), "bn", "") }
    #[test]
    fn parity_night2() {
        // payment/deposits
        let out = r("payment-deposits", json!({"methods":[{"key":"bkash","icon":"fa-mobile","label":"bKash"}],
            "totals":{"bkash":{"total":12345,"cnt":3}},"method":"bkash","quick":"today","from":"2026-01-01","to":"2026-01-31",
            "requests":[{"id":5,"username":"<u1>","amount":1000,"transaction_id":"TX1","account_number":"017","status":"pending",
                "created_at":"2026-01-02T00:00:00.000Z"}]}));
        assert!(out.contains("dep-tab active") && out.contains("12,345") && out.contains("&lt;u1&gt;")
            && out.contains("/payment/admin/approve/5") && out.contains("1/2/2026, 6:00:00 AM"), "{out}");
        // payment/history
        let out = r("payment-history", json!({"lang":"en","filter":{"type":"deposit","quick":"today","from":"","to":""},
            "csrfToken":"tok","nextBefore":99,
            "requests":[{"id":5,"type":"deposit","status":"pending","amount":1000,"method":"bkash","transaction_id":"TX<x>",
                "created_at":"2026-01-02T03:04:05.000Z","fee_amount":10,"bonus":50}]}));
        assert!(out.contains("hist_deposit_record") && out.contains("TrxID: TX&lt;x&gt;")
            && out.contains("/payment/deposit/5/cancel") && out.contains("before=99"), "{out}");
        assert!(out.contains("&quot;rows&quot;") || out.contains("rows"), "{out}");
        // payment/admin
        let out = r("payment-admin", json!({"tab":"deposit","csrfToken":"tok","pending":{"deposit":2,"withdraw":1},
            "sms":{"5":{"ok":true,"text":"match","checks":[{"ok":true,"label":"amt"}]}},
            "requests":[{"id":5,"status":"pending","amount":1000,"fee_amount":10,"username":"<u1>","user_id":7,"method":"bkash",
                "transaction_id":"TX1","account_number":"017","created_at":"2026-01-02T00:00:00.000Z","avatar":"/a.png"},
                {"id":6,"status":"approved","amount":500,"username":"u2","user_id":8,"method":"bank","transaction_id":"","account_number":"",
                "created_at":"2026-01-02T00:00:00.000Z"}]}));
        assert!(out.contains("data-pr-id=\"5\"") && out.contains("&lt;u1&gt;") && out.contains("apay-logo")
            && out.contains("/payment/admin/approve/5") && out.contains("smsd-checks"), "{out}");
        assert!(out.contains("hidden>") && out.contains("\"tab\":\"deposit\""), "{out}");
        assert_eq!(crate::partials::name_for_path("/app/views/payment/deposits.ejs"), Some("payment-deposits"));
        assert_eq!(crate::partials::name_for_path("/app/views/payment/history.ejs"), Some("payment-history"));
        assert_eq!(crate::partials::name_for_path("/app/views/payment/admin.ejs"), Some("payment-admin"));
    }
}

}

pub(crate) mod night3 {
//! night-batch-3 views_payment পেজ — native Rust rendering (partials.rs থেকে সরানো; helper duplicate, existing function অপরিবর্তিত)।
use serde_json::{json, Value};
use std::path::Path;

#[inline(never)]
pub(crate) fn render(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str,
                 t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let l = l.clone();
    match name {
        "payment-wallet" => {

let en = get(&l, "lang").as_str() == Some("en");
let num = |v: Option<&Value>| locale_num(Some(&json!(js_num(v))), en);
let ws = get(&l, "walletStats");
let recent = get(&l, "recentTx").as_array().cloned().unwrap_or_default();
let short_dt = |v: Option<&Value>| -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (_, m, d, h, min, _) = ymd_hms(ms);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    if en {
        const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
        format!("{} {d}, {h12:02}:{min:02} {}", MON[(m - 1) as usize], if h < 12 { "AM" } else { "PM" })
    } else {
        const MON: [&str; 12] = ["জানু", "ফেব", "মার্চ", "এপ্রি", "মে", "জুন", "জুল", "আগ", "সেপ", "অক্টো", "নভে", "ডিসে"];
        bangla_digits(&format!("{d} {}, {h12:02}:{min:02} {}", MON[(m - 1) as usize], if h < 12 { "AM" } else { "PM" }))
    }
};
let mut out = String::new();
out += &inc(root, &l, lang, stamp, "head", json!({}));
out += "\n\n<div class=\"container wh-wrap\">\n  ";
out += &inc(root, &l, lang, stamp, "flash", json!({}));
out += "\n\n  <div class=\"wh-topbar\">\n    <a href=\"/profile\" data-back class=\"wh-back\"><i class=\"fas fa-arrow-left\"></i></a>\n    <span class=\"wh-title\">";
out += &(te("wallet_hub"));
out += "</span>\n    <span class=\"im93-1\"></span>\n  </div>\n\n  <!-- ==================== WALLET SUMMARY CARD ==================== -->\n  <div class=\"wh-card wh-summary-card\">\n    <div class=\"wh-card-title-row\">\n      <div class=\"wh-card-title\"><i class=\"fas fa-wallet dz92-1\"></i> ";
out += &(te("wallet_summary"));
out += "</div>\n      <button data-refresh-wallet id=\"whRefreshBtn\" title=\"";
out += &(te("refresh"));
out += "\" class=\"wh-icon-btn\"><i class=\"fas fa-sync-alt\" id=\"whRefreshIcon\"></i></button>\n    </div>\n    <div id=\"whBalanceText\" class=\"wh-total-balance\">৳ ";
out += &(esc(&json!(num(l.get("coins")))));
out += "</div>\n\n    <div class=\"wh-grid-4\">\n      <div class=\"wh-mini\">\n        <span class=\"wh-mini-label\">";
out += &(te("main_balance"));
out += "</span>\n        <span class=\"wh-mini-value\">৳ ";
out += &(esc(&json!(num(l.get("coins")))));
out += "</span>\n      </div>\n      <div class=\"wh-mini\">\n        <span class=\"wh-mini-label\">";
out += &(te("bonus_balance"));
out += "</span>\n        <span class=\"wh-mini-value\">৳ 0</span>\n      </div>\n      <div class=\"wh-mini\">\n        <span class=\"wh-mini-label\">";
out += &(te("locked_bonus"));
out += "</span>\n        <span class=\"wh-mini-value\">৳ 0</span>\n      </div>\n      <div class=\"wh-mini\">\n        <span class=\"wh-mini-label\">";
out += &(te("withdrawable"));
out += "</span>\n        <span class=\"wh-mini-value\">৳ ";
out += &(esc(&json!(num(l.get("coins")))));
out += "</span>\n      </div>\n    </div>\n    <div class=\"wh-updated\">";
out += &(te("last_updated"));
out += " <span id=\"whUpdatedText\">";
out += &(te("just_now"));
out += "</span></div>\n  </div>\n\n  <!-- ==================== QUICK ACTIONS ==================== -->\n  <div class=\"wh-quick-actions\">\n    <a href=\"/payment/deposit\" class=\"wh-qa wh-qa-primary\"><i class=\"fas fa-plus-circle\"></i><span>";
out += &(te("deposit"));
out += "</span></a>\n    <a href=\"/payment/withdraw\" class=\"wh-qa\"><i class=\"fas fa-hand-holding-usd\"></i><span>";
out += &(te("withdraw"));
out += "</span></a>\n    <a href=\"/profile/cards\" class=\"wh-qa\"><i class=\"fas fa-credit-card\"></i><span>";
out += &(te("my_cards_count"));
if js_num(l.get("cardCount")) > 0.0 {
out += " (";
out += &(esc(get(&l, "cardCount")));
out += ")";
}
out += "</span></a>\n    <a href=\"/payment/history\" class=\"wh-qa\"><i class=\"fas fa-clock-rotate-left\"></i><span>";
out += &(te("transaction_history"));
out += "</span></a>\n  </div>\n\n  <!-- ==================== MERGED WALLET PAGES ==================== -->\n  <div class=\"wh-card\">\n    <div class=\"wh-card-title-row\">\n      <div class=\"wh-card-title\"><i class=\"fas fa-layer-group dz92-1\"></i> ";
out += &(te("all_wallet_pages"));
out += "</div>\n    </div>\n    <div class=\"wh-link-list\">\n      <a href=\"/payment/deposit\" class=\"wh-link-item\"><i class=\"fas fa-plus-circle\"></i><span>";
out += &(te("deposit"));
out += "</span><i class=\"fas fa-chevron-right wh-chev\"></i></a>\n      <a href=\"/payment/withdraw\" class=\"wh-link-item\"><i class=\"fas fa-hand-holding-usd\"></i><span>";
out += &(te("withdraw"));
out += "</span><i class=\"fas fa-chevron-right wh-chev\"></i></a>\n      <a href=\"/profile/cards\" class=\"wh-link-item\"><i class=\"fas fa-credit-card\"></i><span>";
out += &(te("bank_cards"));
out += "</span><i class=\"fas fa-chevron-right wh-chev\"></i></a>\n      <a href=\"/payment/history\" class=\"wh-link-item\"><i class=\"fas fa-receipt\"></i><span>";
out += &(te("transaction_history"));
out += "</span><i class=\"fas fa-chevron-right wh-chev\"></i></a>\n      <a href=\"/payment/history?type=deposit\" class=\"wh-link-item\"><i class=\"fas fa-file-arrow-up\"></i><span>";
out += &(te("deposit_history"));
out += "</span><i class=\"fas fa-chevron-right wh-chev\"></i></a>\n      <a href=\"/payment/history?type=withdraw\" class=\"wh-link-item\"><i class=\"fas fa-file-arrow-down\"></i><span>";
out += &(te("withdraw_history"));
out += "</span><i class=\"fas fa-chevron-right wh-chev\"></i></a>\n    </div>\n  </div>\n\n  <!-- ==================== WALLET STATISTICS ==================== -->\n  <div class=\"wh-card\">\n    <div class=\"wh-card-title-row\">\n      <div class=\"wh-card-title\"><i class=\"fas fa-chart-pie dz92-1\"></i> ";
out += &(te("wallet_stats"));
out += "</div>\n    </div>\n    <div class=\"wh-grid-3\">\n      <div class=\"wh-stat-box\">\n        <span class=\"wh-stat-label\">";
out += &(te("total_deposit"));
out += "</span>\n        <span class=\"wh-stat-value\">৳ ";
out += &(esc(&json!(num(ws.get("totalDeposit")))));
out += "</span>\n      </div>\n      <div class=\"wh-stat-box\">\n        <span class=\"wh-stat-label\">";
out += &(te("total_withdraw"));
out += "</span>\n        <span class=\"wh-stat-value\">৳ ";
out += &(esc(&json!(num(ws.get("totalWithdraw")))));
out += "</span>\n      </div>\n      <div class=\"wh-stat-box\">\n        <span class=\"wh-stat-label\">";
out += &(te("current_balance"));
out += "</span>\n        <span class=\"wh-stat-value\">৳ ";
out += &(esc(&json!(num(l.get("coins")))));
out += "</span>\n      </div>\n    </div>\n    <div class=\"wh-30d-row\">\n      <div class=\"wh-30d-title\">";
out += &(te("last_30_days"));
out += "</div>\n      <div class=\"wh-30d-grid\">\n        <div><span class=\"wh-mini-label\">";
out += &(te("deposit"));
out += "</span><span class=\"wh-mini-value\">৳ ";
out += &(esc(&json!(num(ws.get("deposit30d")))));
out += "</span></div>\n        <div><span class=\"wh-mini-label\">";
out += &(te("withdraw"));
out += "</span><span class=\"wh-mini-value\">৳ ";
out += &(esc(&json!(num(ws.get("withdraw30d")))));
out += "</span></div>\n        <div><span class=\"wh-mini-label\">";
out += &(te("pending"));
out += "</span><span class=\"wh-mini-value\">";
out += &(esc(get(ws, "pendingCount")));
out += "</span></div>\n      </div>\n    </div>\n  </div>\n\n  <!-- ==================== RECENT TRANSACTIONS ==================== -->\n  <div class=\"wh-card\">\n    <div class=\"wh-card-title-row\">\n      <div class=\"wh-card-title\"><i class=\"fas fa-list-ul dz92-1\"></i> ";
out += &(te("recent_transactions"));
out += "</div>\n      <a href=\"/payment/history\" class=\"wh-mini-btn\">";
out += &(te("view_all"));
out += " <i class=\"fas fa-chevron-right im93-2\"></i></a>\n    </div>\n    ";
if truthy(get(&l, "recentTx")) && !recent.is_empty() {
out += "\n    <div class=\"wh-tx-list\">\n      ";
for tx in &recent {
    let badge_class = match get(tx, "status").as_str() { Some("approved") => "ok", Some("rejected") => "bad", _ => "pending" };
    let badge_text = match get(tx, "status").as_str() { Some("approved") => "Completed", Some("rejected") => "Failed", _ => "Pending" };
    let type_icon = if get(tx, "type").as_str() == Some("deposit") { "fa-plus-circle" } else { "fa-hand-holding-usd" };
out += "\n      <a href=\"/payment/history?type=";
out += &(esc(get(tx, "type")));
out += "\" class=\"wh-tx-item\">\n        <span class=\"wh-tx-icon\"><i class=\"fas ";
out += &(esc(&json!(type_icon)));
out += "\"></i></span>\n        <span class=\"wh-tx-mid\">\n          <span class=\"wh-tx-type\">";
out += &(esc(&json!(if get(tx, "type").as_str() == Some("deposit") { t("wal_tx_deposit") } else { t("wal_tx_withdraw") })));
out += " <span class=\"wh-tx-method\">";
out += &(esc(&json!(or(get(tx, "method"), ""))));
out += "</span></span>\n          <span class=\"wh-tx-date\">";
out += &(esc(&json!(short_dt(tx.get("created_at")))));
out += "</span>\n        </span>\n        <span class=\"wh-tx-right\">\n          <span class=\"wh-tx-amount\">৳ ";
out += &(esc(&json!(num(tx.get("amount")))));
out += "</span>\n          <span class=\"wh-badge ";
out += &(esc(&json!(badge_class)));
out += "\">";
out += &(esc(&json!(badge_text)));
out += "</span>\n        </span>\n      </a>\n      ";
}
out += "\n    </div>\n    ";
} else {
out += "\n    <div class=\"wh-empty\">";
out += &(te("no_transactions_yet"));
out += "</div>\n    ";
}
out += "\n  </div>\n\n</div>\n\n<style nonce=\"";
out += &(esc(get(&l, "cspNonce")));
out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz92-1 { color: var(--text-accent); }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im93-1 { width: 40px; }\n  .im93-2 { font-size: 9px; }\n.wh-wrap { padding: 15px; padding-bottom: 100px; }\n.wh-topbar { display: flex; align-items: center; justify-content: space-between; margin-bottom: 16px; }\n.wh-back { color: var(--text-main); text-decoration: none; width: 40px; height: 40px; background: rgba(255,255,255,0.05); border-radius: 50%; display: flex; align-items: center; justify-content: center; }\n.wh-title { color: var(--text-main); font-size: 17px; font-weight: 800; }\n\n.wh-card { background: var(--bg-card); border: 1px solid var(--border-glass); border-radius: 18px; padding: 16px; margin-bottom: 14px; box-shadow: 0 6px 20px rgba(0,0,0,0.18); }\n.wh-card-title-row { display: flex; align-items: center; justify-content: space-between; margin-bottom: 12px; gap: 10px; }\n.wh-card-title { color: var(--text-main); font-size: 14.5px; font-weight: 800; display: flex; align-items: center; gap: 8px; }\n.wh-mini-btn { color: var(--text-accent); font-size: 11.5px; font-weight: 700; text-decoration: none; display: flex; align-items: center; gap: 4px; white-space: nowrap; }\n.wh-icon-btn { background: rgba(245,158,11,0.12); border: none; width: 28px; height: 28px; border-radius: 50%; display: flex; align-items: center; justify-content: center; cursor: pointer; color: var(--text-accent); font-size: 12px; }\n\n.wh-summary-card { background: linear-gradient(135deg, #0A2A1D, #143324); border: 1px solid rgba(245, 158, 11, 0.25); }\n.wh-total-balance { color: var(--text-accent); font-size: 32px; font-weight: 800; font-family: 'Teko', sans-serif; line-height: 1.2; }\n#whRefreshIcon.spinning { animation: whspin 0.7s linear infinite; }\n@keyframes whspin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }\n.wh-grid-4 { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin-top: 14px; }\n.wh-grid-3 { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }\n.wh-mini, .wh-stat-box { background: rgba(0,0,0,0.22); border-radius: 12px; padding: 10px 12px; display: flex; flex-direction: column; gap: 3px; }\n.wh-mini-label, .wh-stat-label { font-size: 10.5px; color: rgba(255,255,255,0.55); text-transform: uppercase; letter-spacing: 0.5px; }\n.wh-mini-value, .wh-stat-value { font-size: 15px; font-weight: 800; color: var(--text-main); }\n.wh-summary-card .wh-mini-label { color: rgba(255,255,255,0.55); }\n.wh-summary-card .wh-mini-value { color: #fff; }\n.wh-updated { margin-top: 10px; font-size: 11px; color: rgba(255,255,255,0.5); text-align: right; }\n\n.wh-quick-actions { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; margin-bottom: 14px; }\n.wh-qa { background: rgba(255,255,255,0.06); border: 1px solid rgba(255,255,255,0.08); color: var(--text-main); text-decoration: none; border-radius: 14px; padding: 12px 4px; display: flex; flex-direction: column; align-items: center; gap: 6px; font-size: 10.5px; font-weight: 700; text-align: center; }\n.wh-qa i { font-size: 17px; color: var(--text-accent); }\n.wh-qa-primary { background: var(--grad-gold); color: #1a1200; border-color: transparent; }\n.wh-qa-primary i { color: #1a1200; }\n\n.wh-link-list { display: flex; flex-direction: column; }\n.wh-link-item { display: flex; align-items: center; gap: 12px; padding: 13px 6px; color: var(--text-main); text-decoration: none; font-size: 13.5px; font-weight: 700; border-bottom: 1px solid var(--border-glass); }\n.wh-link-item:last-child { border-bottom: none; }\n.wh-link-item i:first-child { width: 20px; text-align: center; color: var(--text-accent); font-size: 15px; }\n.wh-link-item span { flex: 1; }\n.wh-chev { font-size: 11px; color: var(--text-muted); }\n\n.wh-30d-row { margin-top: 14px; padding-top: 12px; border-top: 1px solid var(--border-glass); }\n.wh-30d-title { font-size: 12px; font-weight: 700; color: var(--text-muted); margin-bottom: 8px; }\n.wh-30d-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; }\n.wh-30d-grid > div { display: flex; flex-direction: column; gap: 2px; }\n\n.wh-tx-list { display: flex; flex-direction: column; }\n.wh-tx-item { display: flex; align-items: center; gap: 10px; padding: 10px 2px; border-bottom: 1px solid var(--border-glass); text-decoration: none; }\n.wh-tx-item:last-child { border-bottom: none; }\n.wh-tx-icon { width: 34px; height: 34px; border-radius: 50%; background: rgba(245,158,11,0.12); color: var(--text-accent); display: flex; align-items: center; justify-content: center; font-size: 13px; flex-shrink: 0; }\n.wh-tx-mid { flex: 1; display: flex; flex-direction: column; gap: 2px; min-width: 0; }\n.wh-tx-type { font-size: 12.5px; font-weight: 700; color: var(--text-main); }\n.wh-tx-method { font-size: 10.5px; color: var(--text-muted); font-weight: 500; margin-left: 4px; }\n.wh-tx-date { font-size: 11px; color: var(--text-muted); }\n.wh-tx-right { display: flex; flex-direction: column; align-items: flex-end; gap: 4px; }\n.wh-tx-amount { font-size: 13px; font-weight: 800; color: var(--text-main); }\n.wh-badge { font-size: 10px; font-weight: 800; padding: 2px 9px; border-radius: 20px; }\n.wh-badge.ok { background: rgba(61,220,132,0.15); color: #3ddc84; }\n.wh-badge.pending { background: rgba(245,158,11,0.15); color: #f59e0b; }\n.wh-badge.bad { background: rgba(240,85,77,0.15); color: #f0554d; }\n.wh-empty { text-align: center; color: var(--text-muted); font-size: 13px; padding: 20px 0; }\n\nbody.light-mode .wh-card:not(.wh-summary-card) { background: #ffffff; border-color: rgba(0,0,0,0.05); box-shadow: 0 6px 24px rgba(0,0,0,0.08); }\nbody.light-mode .wh-mini:not(.wh-summary-card .wh-mini), body.light-mode .wh-stat-box { background: #f3f4f6; }\nbody.light-mode .wh-qa { background: #f3f4f6; border-color: #e5e7eb; }\nbody.light-mode .wh-link-item, body.light-mode .wh-tx-type, body.light-mode .wh-tx-amount { color: #374151; }\n\n@media (min-width: 640px) {\n  .wh-grid-4, .wh-grid-3 { grid-template-columns: repeat(4, 1fr); }\n}\n</style>\n\n<script src=\"/js/views/payment-wallet.js\"></script>\n\n";
out += &inc(root, &l, lang, stamp, "navbar", json!({}));
out += "\n";
out += &inc(root, &l, lang, stamp, "bottom-nav", json!({}));
out += "\n";
out
        }
        _ => String::new(),
    }
}

fn truthy(v: &Value) -> bool {
    match v { Value::Null => false, Value::Bool(b) => *b, Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0), Value::String(s) => !s.is_empty(), _ => true }
}

fn text(v: &Value) -> String {
    match v { Value::Null => String::new(), Value::String(s) => s.clone(), Value::Bool(b) => b.to_string(),
        Value::Number(n) => { let f = n.as_f64().unwrap_or(0.0); if f == f.trunc() && f.abs() < 1e15 { format!("{}", f as i64) } else { n.to_string() } }
        Value::Array(a) => a.iter().map(|x| if x.is_null() { String::new() } else { text(x) }).collect::<Vec<_>>().join(","),
        _ => "[object Object]".into() }
}

fn esc(v: &Value) -> String {
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&#34;").replace('\'', "&#39;")
}

fn get<'a>(l: &'a Value, k: &str) -> &'a Value { l.get(k).unwrap_or(&Value::Null) }

fn or<'a>(v: &'a Value, fallback: &'a str) -> String { if truthy(v) { text(v) } else { fallback.into() } }

fn inc(root: &Path, l: &Value, lang: &str, stamp: &str, name: &str, extra: Value) -> String {
    super::super::render(root, name, &merged(l, extra).to_string(), lang, stamp)
}

fn locale_num(v: Option<&Value>, en: bool) -> String {
    let n = js_num(v);
    if n.is_nan() { return "NaN".into(); }
    if !n.is_finite() { return format!("{}∞", if n < 0.0 { "-" } else { "" }); }
    let s = format!("{:.3}", n.abs());
    let (whole, frac) = s.split_once('.').unwrap_or((&s, ""));
    let frac = frac.trim_end_matches('0');
    let out = format!("{}{}{}", if n.is_sign_negative() { "-" } else { "" }, group_num(whole, en),
        if frac.is_empty() { String::new() } else { format!(".{frac}") });
    if en { out } else { bangla_digits(&out) }
}

fn bangla_digits(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_digit() { char::from_u32('০' as u32 + c as u32 - '0' as u32).unwrap() } else { c }).collect()
}

fn parse_iso_ms(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    let num = |a: usize, z: usize| -> Option<i64> {
        let t = s.get(a..z)?;
        if t.is_empty() || !t.bytes().all(|c| c.is_ascii_digit()) { return None; }
        t.parse().ok()
    };
    if b.len() < 10 || b.get(4) != Some(&b'-') || b.get(7) != Some(&b'-') { return None; }
    let (y, mo, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let last = match mo { 2 => if leap { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, 1..=12 => 31, _ => return None };
    if d < 1 || d > last { return None; }
    let (mut h, mut min, mut sec, mut ms, mut off) = (0i64, 0i64, 0i64, 0i64, 0i64);
    if b.len() > 10 {
        if !matches!(b[10], b'T' | b' ') || b.get(13) != Some(&b':') { return None; }
        h = num(11, 13)?;
        min = num(14, 16)?;
        let mut i = 16;
        if b.get(i) == Some(&b':') { sec = num(17, 19)?; i = 19; }
        if b.get(i) == Some(&b'.') {
            let start = i + 1;
            let mut end = start;
            while b.get(end).is_some_and(u8::is_ascii_digit) { end += 1; }
            if end == start { return None; }
            ms = format!("{:0<3}", &s[start..end.min(start + 3)]).parse().ok()?;
            i = end;
        }
        match b.get(i) {
            None => {}
            Some(b'Z') if i + 1 == b.len() => {}
            Some(&sign @ (b'+' | b'-')) => {
                let rest = s.get(i + 1..)?.replace(':', "");
                if rest.len() != 4 || !rest.bytes().all(|c| c.is_ascii_digit()) { return None; }
                off = rest[..2].parse::<i64>().ok()? * 60 + rest[2..].parse::<i64>().ok()?;
                if sign == b'-' { off = -off; }
            }
            _ => return None,
        }
        if h > 23 || min > 59 || sec > 59 { return None; }
    }
    let yy = if mo <= 2 { y - 1 } else { y };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * (mo + if mo > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some((((days * 24 + h) * 60 + min - off) * 60 + sec) * 1000 + ms)
}

fn js_num(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(x)) => x.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => js_num_str(s),
        Some(Value::Array(a)) => js_num_str(&a.iter()
            .map(|x| if x.is_null() { String::new() } else { text(x) })
            .collect::<Vec<_>>().join(",")),
        Some(_) => f64::NAN,
    }
}

fn js_num_str(s: &str) -> f64 {
    let s = s.trim();
    if s.is_empty() { return 0.0; }
    match s {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    for (prefix, radix) in [("0x", 16), ("0X", 16), ("0b", 2), ("0B", 2), ("0o", 8), ("0O", 8)] {
        if let Some(rest) = s.strip_prefix(prefix) {
            return i64::from_str_radix(rest, radix).map_or(f64::NAN, |n| n as f64);
        }
    }
    s.parse().unwrap_or(f64::NAN)
}

fn group_num(whole: &str, en: bool) -> String {
    if en {
        let mut g = String::new();
        for (i, c) in whole.chars().enumerate() {
            if i > 0 && (whole.len() - i) % 3 == 0 { g.push(','); }
            g.push(c);
        }
        g
    } else if whole.len() > 3 {
        let (head, tail) = whole.split_at(whole.len() - 3);
        let mut g = String::new();
        for (i, c) in head.chars().enumerate() {
            if i > 0 && (head.len() - i) % 2 == 0 { g.push(','); }
            g.push(c);
        }
        format!("{g},{tail}")
    } else { whole.to_string() }
}

fn date_ms(v: Option<&Value>) -> Option<i64> {
    match v {
        None => None,
        Some(Value::Null) => Some(0),
        Some(Value::Bool(b)) => Some(i64::from(*b)),
        Some(Value::Number(x)) => x.as_f64().filter(|f| f.is_finite()).map(|f| f as i64),
        Some(Value::String(s)) => parse_iso_ms(s),
        Some(_) => None,
    }
}

fn ymd_hms(ms: i64) -> (i64, i64, i64, i64, i64, i64) {
    let (days, rest) = (ms.div_euclid(86_400_000), ms.rem_euclid(86_400_000));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d, rest / 3_600_000, rest / 60_000 % 60, rest / 1000 % 60)
}

fn merged(l: &Value, extra: Value) -> Value {
    let mut inner = l.clone();
    if let (Some(o), Some(e)) = (inner.as_object_mut(), extra.as_object()) {
        for (k, v) in e { o.insert(k.clone(), v.clone()); }
    }
    inner
}


#[cfg(test)]
mod tests {
    use super::*;

    fn r(name: &str, locals: Value) -> String { super::super::super::render(Path::new("/nonexistent"), name, &locals.to_string(), "bn", "") }

    #[test]
    fn parity_night3_payment() {
        let out = r("payment-wallet", json!({"lang": "en", "coins": 1234567.891, "cardCount": 2,
            "walletStats": {"totalDeposit": 1000, "totalWithdraw": 400, "deposit30d": 100,
                "withdraw30d": 50, "pendingCount": 1},
            "recentTx": [{"type": "deposit", "status": "approved", "method": "bKash<x>", "amount": 500,
                "created_at": "2026-01-02T15:04:05.000Z"}]}));
        assert!(out.contains("1,234,567.891") && out.contains("bKash&lt;x&gt;")
            && out.contains("Jan 2, 03:04 PM") && out.contains("Completed") && out.contains("(2)"), "{out}");
        for p in ["payment/wallet"] {
            assert!(super::super::super::name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }
}

}

pub(crate) mod night5 {
//! views_payment পেজ — native Rust rendering (আগে views/*.ejs ছিল)। partials::render থেকে ডাকা হয়।
use super::super::*;
use serde_json::{json, Value};
use std::path::Path;

#[inline(never)]
#[allow(unused_variables)]
pub(crate) fn page(root: &Path, name: &str, l: &Value, locals_json: &str, lang: &str, stamp: &str,
                     table: &Value, t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> Option<String> {
    let l = l.clone();
    Some(match name {
        "payment-admin-payment-methods" => {

            let eh = |v: &Value| esc_html_q(v);
            let method_options = |selected: &Value| -> String {
                get(&l, "methodKeys").as_array().cloned().unwrap_or_default().iter().map(|m|
                    format!("<option value=\"{0}\"{1}>{0}</option>", eh(m),
                        if strict_eq(Some(m), Some(selected)) { " selected" } else { "" })).collect() };
            let account_type_options = |selected: &Value| -> String {
                get(&l, "accountTypes").as_array().cloned().unwrap_or_default().iter().map(|a|
                    format!("<option value=\"{0}\"{1}>{2}</option>", eh(a),
                        if strict_eq(Some(a), Some(selected)) { " selected" } else { "" },
                        eh(&json!(t(&format!("account_type_{}", text(a))))))).collect() };
            let table_rows = {
                let mut s = String::new();
                for m in get(&l, "methods").as_array().cloned().unwrap_or_default() {
                    let active = get(&m, "status").as_str() == Some("active");
                    s += &format!("<tr><td><form class=\"pm-inline-form\" method=\"POST\" action=\"/payment/admin/payment-methods/{0}/update\" data-pm-2fa-form><input type=\"hidden\" name=\"twofa_code\" value=\"\" data-pm-2fa-target><select class=\"ui-select\" name=\"method\" aria-label=\"{1}\">{2}</select></td><td><input class=\"ui-input\" type=\"text\" name=\"account_number\" value=\"{3}\" aria-label=\"{4}\"></td><td><input class=\"ui-input\" type=\"text\" name=\"account_name\" value=\"{5}\" placeholder=\"—\"></td><td><select class=\"ui-select\" name=\"account_type\">{6}</select></td><td><span class=\"pm-badge {7}\">{8}</span></td><td class=\"pm-actions\"><input type=\"text\" class=\"ui-input pm-2fa-input pm-2fa-row\" data-pm-2fa-row inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"11\" placeholder=\"🔐 {9}\" aria-label=\"{10}\"><input type=\"hidden\" name=\"status\" value=\"{11}\"><button type=\"submit\" class=\"ui-btn ui-btn-ghost pm-btn-sm\">{12}</button></form><form class=\"pm-inline-form\" method=\"POST\" action=\"/payment/admin/payment-methods/{0}/status\" data-pm-2fa-form><input type=\"hidden\" name=\"twofa_code\" value=\"\" data-pm-2fa-target><input type=\"hidden\" name=\"status\" value=\"{13}\"><button type=\"submit\" class=\"ui-btn ui-btn-ghost pm-btn-sm\">{14}</button></form><form class=\"pm-inline-form\" method=\"POST\" action=\"/payment/admin/payment-methods/{0}/delete\" data-pm-2fa-form data-confirm=\"{15}\"><input type=\"hidden\" name=\"twofa_code\" value=\"\" data-pm-2fa-target><button type=\"submit\" class=\"ui-btn ui-btn-danger pm-btn-sm\">{16}</button></form></td></tr>",
                        string_of(m.get("id")), eh(&json!(t("payment_method_label"))),
                        method_options(get(&m, "method")), eh(get(&m, "account_number")),
                        eh(&json!(t("account_number_label"))), eh(&json!(or(get(&m, "account_name"), ""))),
                        account_type_options(get(&m, "account_type")),
                        if active { "pm-badge-on" } else { "pm-badge-off" },
                        eh(&json!(t(if active { "status_active" } else { "status_inactive" }))),
                        eh(&json!(t("admin_2fa_stepup_placeholder"))), eh(&json!(t("admin_2fa_stepup_label"))),
                        eh(get(&m, "status")), eh(&json!(t("update_label"))),
                        if active { "inactive" } else { "active" },
                        eh(&json!(t(if active { "disable_label" } else { "enable_label" }))),
                        eh(&json!(t("confirm_delete_payment_method"))), eh(&json!(t("delete_label"))));
                }
                if s.is_empty() { format!("<tr><td colspan=\"6\" class=\"ui-empty\">{}</td></tr>", eh(&json!(t("no_payment_methods")))) } else { s }
            };
            let flash_success = get(&l, "success").as_array().and_then(|a| a.first()).cloned().unwrap_or(Value::Null);
            let flash_error = get(&l, "error").as_array().and_then(|a| a.first()).cloned().unwrap_or(Value::Null);
            let body = { let mut out = String::new();
                out += "\n<div class=\"pm-wrap\">\n  <div class=\"pm-head\">\n    <div>\n      <p class=\"pm-sub\">";
                out += &(esc_html_q(&json!(t("admin_payment_methods_subtitle"))));
                out += "</p>\n    </div>\n  </div>\n\n  ";
                out += &(if truthy(&flash_success) { format!("<div class=\"pm-alert pm-alert-ok\">✅ {}</div>", eh(&flash_success)) } else { String::new() });
                out += "\n  ";
                out += &(if truthy(&flash_error) { format!("<div class=\"pm-alert pm-alert-err\">⚠️ {}</div>", eh(&flash_error)) } else { String::new() });
                out += "\n\n  <p class=\"pm-note\">";
                out += &(esc_html_q(&json!(t("payment_methods_display_only_note"))));
                out += "</p>\n\n  <div class=\"ui-card pm-create-card\">\n    <h2 class=\"pm-h2\">";
                out += &(esc_html_q(&json!(t("add_payment_method"))));
                out += "</h2>\n    <form method=\"POST\" action=\"/payment/admin/payment-methods\" class=\"pm-create-form\" data-pm-2fa-form>\n      <select class=\"ui-select\" name=\"method\" aria-label=\"";
                out += &(esc_html_q(&json!(t("payment_method_label"))));
                out += "\" required>";
                out += &(method_options(&json!("")));
                out += "</select>\n      <input class=\"ui-input\" type=\"text\" name=\"account_number\" placeholder=\"";
                out += &(esc_html_q(&json!(t("account_number_label"))));
                out += "\" required>\n      <input class=\"ui-input\" type=\"text\" name=\"account_name\" placeholder=\"";
                out += &(esc_html_q(&json!(t("payment_method_label"))));
                out += " — name (optional)\">\n      <select class=\"ui-select\" name=\"account_type\" aria-label=\"";
                out += &(t("ap5_account_type"));
                out += "\">";
                out += &(account_type_options(&json!("personal")));
                out += "</select>\n      <select class=\"ui-select\" name=\"status\" aria-label=\"";
                out += &(esc_html_q(&json!(t("status_label"))));
                out += "\">\n        <option value=\"active\">";
                out += &(esc_html_q(&json!(t("status_active"))));
                out += "</option>\n        <option value=\"inactive\">";
                out += &(esc_html_q(&json!(t("status_inactive"))));
                out += "</option>\n      </select>\n      <div class=\"pm-2fa-submit\">\n        <input type=\"text\" name=\"twofa_code\" class=\"ui-input pm-2fa-input\" data-pm-2fa-input inputmode=\"numeric\" autocomplete=\"one-time-code\"\n               maxlength=\"11\" placeholder=\"🔐 ";
                out += &(esc_html_q(&json!(t("admin_2fa_stepup_placeholder"))));
                out += "\" aria-label=\"";
                out += &(esc_html_q(&json!(t("admin_2fa_stepup_label"))));
                out += "\">\n        <button type=\"submit\" class=\"ui-btn ui-btn-primary\">";
                out += &(esc_html_q(&json!(t("add_payment_method"))));
                out += "</button>\n      </div>\n    </form>\n    <p class=\"pm-2fa-hint\">";
                out += &(esc_html_q(&json!(t("admin_2fa_stepup_hint"))));
                out += "</p>\n  </div>\n  <p class=\"pm-2fa-missing\" id=\"pm-2fa-missing\" hidden>";
                out += &(esc_html_q(&json!(t("admin_2fa_stepup_required"))));
                out += "</p>\n\n  <div class=\"ui-card ui-table-wrap pm-table-card\">\n    <table class=\"ui-table ui-table--cards\">\n      <thead>\n        <tr>\n          <th>";
                out += &(esc_html_q(&json!(t("payment_method_label"))));
                out += "</th>\n          <th>";
                out += &(esc_html_q(&json!(t("account_number_label"))));
                out += "</th>\n          <th>";
                out += &(t("ap5_name"));
                out += "</th>\n          <th>";
                out += &(t("ap5_type"));
                out += "</th>\n          <th>";
                out += &(esc_html_q(&json!(t("status_label"))));
                out += "</th>\n          <th>";
                out += &(esc_html_q(&json!(t("actions_label"))));
                out += "</th>\n        </tr>\n      </thead>\n      <tbody>\n        ";
                out += &(table_rows.clone());
                out += "\n      </tbody>\n    </table>\n  </div>\n</div>\n\n<script src=\"/js/views/payment-admin-2fa.js\"></script>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "payment-admin-payment-methods", "title": t("admin_payment_methods_title"), "active": "payment-methods", "body": body}));
            format!("\n{out}\n")
        }
        _ => return None,
    })
}

}

pub(crate) mod night7 {
//! night-batch-7 payment পেজ — native Rust rendering (partials.rs থেকে আলাদা ফাইল)।
//! helper গুলো partials.rs থেকে হুবহু নকল করা, যাতে এই ফাইল নিজে নিজেই সম্পূর্ণ থাকে।
use serde_json::{json, Value};
use std::path::Path;

fn truthy(v: &Value) -> bool {
    match v { Value::Null => false, Value::Bool(b) => *b, Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0), Value::String(s) => !s.is_empty(), _ => true }
}

fn text(v: &Value) -> String {
    match v { Value::Null => String::new(), Value::String(s) => s.clone(), Value::Bool(b) => b.to_string(),
        Value::Number(n) => { let f = n.as_f64().unwrap_or(0.0); if f == f.trunc() && f.abs() < 1e15 { format!("{}", f as i64) } else { n.to_string() } }
        Value::Array(a) => a.iter().map(|x| if x.is_null() { String::new() } else { text(x) }).collect::<Vec<_>>().join(","),
        _ => "[object Object]".into() }
}
/// EJS <%= %> escape (ejs-utils escapeXML)

/// EJS <%= %> escape (ejs-utils escapeXML)
fn esc(v: &Value) -> String {
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&#34;").replace('\'', "&#39;")
}

fn get<'a>(l: &'a Value, k: &str) -> &'a Value { l.get(k).unwrap_or(&Value::Null) }

fn or<'a>(v: &'a Value, fallback: &'a str) -> String { if truthy(v) { text(v) } else { fallback.into() } }

/// include() — মূল locals-এর ওপর মান বসিয়ে
fn inc(root: &Path, l: &Value, lang: &str, stamp: &str, name: &str, extra: Value) -> String {
    super::super::render(root, name, &merged(l, extra).to_string(), lang, stamp)
}

/// JS Number(v); ঘর না থাকলে undefined → NaN
fn js_num(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(x)) => x.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => js_num_str(s),
        Some(Value::Array(a)) => js_num_str(&a.iter()
            .map(|x| if x.is_null() { String::new() } else { text(x) })
            .collect::<Vec<_>>().join(",")),
        Some(_) => f64::NAN,
    }
}
/// JS Number(লেখা)

/// JS Number(লেখা)
fn js_num_str(s: &str) -> f64 {
    let s = s.trim();
    if s.is_empty() { return 0.0; }
    match s {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    for (prefix, radix) in [("0x", 16), ("0X", 16), ("0b", 2), ("0B", 2), ("0o", 8), ("0O", 8)] {
        if let Some(rest) = s.strip_prefix(prefix) {
            return i64::from_str_radix(rest, radix).map_or(f64::NAN, |n| n as f64);
        }
    }
    s.parse().unwrap_or(f64::NAN)
}
/// JS String(obj[k]); ঘর না থাকলে "undefined", null হলে "null"

fn num_str(n: f64) -> String {
    if n.is_nan() { "NaN".into() }
    else if n.is_infinite() { if n < 0.0 { "-Infinity".into() } else { "Infinity".into() } }
    else { text(&json!(n)) }
}
/// JS String#replace(লেখা, লেখা): প্রথম মিল, $&, $$, $`, $' সহ

/// JS String#replace(লেখা, লেখা): প্রথম মিল, $&, $$, $`, $' সহ
fn js_replace(s: &str, pat: &str, repl: &str) -> String {
    let Some(i) = s.find(pat) else { return s.into() };
    let (pre, post) = (&s[..i], &s[i + pat.len()..]);
    let mut r = String::new();
    let mut chars = repl.chars();
    while let Some(c) = chars.next() {
        if c != '$' { r.push(c); continue; }
        match chars.next() {
            Some('$') => r.push('$'),
            Some('&') => r += pat,
            Some('`') => r += pre,
            Some('\'') => r += post,
            Some(other) => { r.push('$'); r.push(other); }
            None => r.push('$'),
        }
    }
    format!("{pre}{r}{post}")
}
/// JS parseInt(v, 10) || 1 (ডাকার জায়গায় Math.max(1, …))

/// cards walletLogo
fn wallet_logo(v: &Value) -> &'static str {
    let n = if truthy(v) { text(v).to_lowercase() } else { String::new() };
    for name in ["bkash", "nagad", "rocket", "upay"] {
        if n.contains(name) { return name; }
    }
    if n.contains("usdt") || n.contains("tether") { "usdt" } else { "" }
}


/// মূল locals-এর ওপর include-এর মান বসিয়ে

/// মূল locals-এর ওপর include-এর মান বসিয়ে
fn merged(l: &Value, extra: Value) -> Value {
    let mut inner = l.clone();
    if let (Some(o), Some(e)) = (inner.as_object_mut(), extra.as_object()) {
        for (k, v) in e { o.insert(k.clone(), v.clone()); }
    }
    inner
}
/// admin-layout include

/// night-batch-7 পেজ — আলাদা function, নইলে render()-এর stack frame বড় হয়
#[inline(never)]
pub(crate) fn render(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str,
                 t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let l = l.clone();
    match name {
        "payment-withdraw" => {
            let cards_v = get(&l, "cards").as_array().cloned().unwrap_or_default();
            let crypto_v = get(&l, "cryptoCards").as_array().cloned().unwrap_or_default();
            let window_closed = truthy(get(&l, "withdrawalWindow")) && !truthy(get(get(&l, "withdrawalWindow"), "open"));
            let no_destination = cards_v.is_empty() && crypto_v.is_empty();
            let lock_info = { let v = get(&l, "withdrawLock"); if truthy(v) { v.clone() } else { json!({"allowed": true, "pending": []}) } };
            let turnover_locked = get(&lock_info, "allowed") == &json!(false);
            let other_gates = window_closed || !truthy(get(&l, "hasWithdrawPin")) || no_destination;
            let form_gated = turnover_locked || other_gates;
            let locked_rows: Vec<Value> = get(&lock_info, "pending").as_array().cloned().unwrap_or_default()
                .into_iter().filter(|p| js_num(p.get("remaining")) > 0.0).collect();
            let to_sum = |k: &str| locked_rows.iter().map(|p| { let v = js_num(p.get(k)); if v.is_nan() { 0.0 } else { v } }).sum::<f64>();
            let to_total_required = to_sum("required");
            let to_total_completed = to_sum("completed");
            let to_total_remaining = to_sum("remaining");
            let to_total_percent = if to_total_required > 0.0 { (to_total_completed / to_total_required * 100.0).floor() } else { 0.0 };
            let to_type_label = |ty: &str| { let k = format!("to_type_{ty}"); let v = t(&k); if v != k { v } else { ty.to_string() } };
            let withdraw_wallets: Vec<Value> = cards_v.iter().chain(crypto_v.iter()).cloned().collect();
            let mut out = String::new();
            out += &(inc(root, &l, lang, stamp, "head", json!({})));
            out += "\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Class selectors are repeated so the generated rules keep\n     the specificity the inline declarations had, without !important —\n     JS-set element.style still wins. */\n  .rt2-1.rt2-1.rt2-1 { background:#E6007E; }\n  .rt2-2.rt2-2.rt2-2 { background:#F7931A; }\n  .rt2-3.rt2-3.rt2-3 { font-size:40px; opacity:0.2; margin-bottom:8px; }\n  .rt2-4.rt2-4.rt2-4 { margin-top:10px; }\n  .rt2-5.rt2-5.rt2-5 { color:#fbbf24; }\n  .rt2-6.rt2-6.rt2-6 { color:#60a5fa; }\n</style>\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n\n  body { background-color: var(--bg-dark) !important; color: var(--text-main) !important; font-family: 'Hind Siliguri', sans-serif; }\n  .wd-wrap { max-width: 480px; margin: 0 auto; padding-bottom: 110px; position: relative; }\n  .wd-topbar { background: #000; color: #fff; padding: 14px 16px; display: flex; align-items: center; justify-content: space-between; position: sticky; top: 0; z-index: 50; }\n  .wd-topbar .left { display: flex; align-items: center; gap: 14px; }\n  .wd-topbar a, .wd-topbar i { color: #fff; }\n  .wd-topbar h1 { font-size: 16px; font-weight: 700; margin: 0; }\n  .wd-icons { display: flex; gap: 14px; font-size: 16px; }\n\n  .wd-tabs { display: flex; background: var(--bg-surface); }\n  .wd-tab { flex: 1; text-align: center; padding: 12px 0; font-weight: 700; color: var(--text-muted); border-bottom: 3px solid transparent; cursor: pointer; display: flex; align-items: center; justify-content: center; gap: 6px; }\n  .wd-tab.active { color: #e61e26; border-color: #e61e26; }\n  .wd-tab .dot { width: 22px; height: 22px; border-radius: 6px; display: inline-flex; align-items: center; justify-content: center; font-size: 11px; color: #fff; }\n\n  .fab-add { position: absolute; right: 16px; top: 130px; width: 44px; height: 44px; background: #e61e26; color: #fff; border-radius: 50%; display: flex; align-items: center; justify-content: center; font-size: 20px; box-shadow: 0 4px 10px rgba(230,30,38,0.35); z-index: 10; text-decoration: none; }\n\n  .wd-section { padding: 16px; }\n  .wd-label { color: var(--text-muted); font-weight: 700; margin-bottom: 10px; }\n  .wallet-card { background: var(--bg-surface); border: 1px solid var(--border-glass); border-radius: 12px; padding: 14px; display: flex; align-items: center; justify-content: space-between; margin-bottom: 10px; }\n  .wallet-card .info { display: flex; align-items: center; gap: 10px; }\n  .wallet-card .ic { width: 38px; height: 38px; border-radius: 8px; background: rgba(230,30,38,0.12); color: #e61e26; display: flex; align-items: center; justify-content: center; }\n  .wallet-card b { font-size: 14px; }\n  .wallet-card small { color: var(--text-muted); display: block; }\n  .wallet-card .del { color: #e61e26; cursor: pointer; background: none; border: none; font-size: 18px; }\n\n  .empty-wallet { display: flex; flex-direction: column; align-items: center; padding: 30px 0; color: var(--text-muted); }\n\n  .instr { font-size: 13px; line-height: 1.7; padding: 0 16px; }\n  .instr .muted { color: var(--text-muted); }\n  .instr .bold { font-weight: 700; }\n  .refresh-btn { width: 100%; margin-top: 14px; padding: 10px; border-radius: 30px; border: none; background: rgba(59,130,246,0.15); color: #60a5fa; font-weight: 700; }\n  a.refresh-btn { display: block; text-align: center; text-decoration: none; }\n\n  .field-group { padding: 0 16px; margin-bottom: 16px; }\n  .field-group label { display: block; font-weight: 700; margin-bottom: 6px; font-size: 14px; }\n  .field-group select, .field-group input {\n    width: 100%; padding: 13px; border: 2px solid var(--border-glass); border-radius: 12px;\n    background: var(--bg-surface); color: var(--text-main); font-weight: 700;\n  }\n  .field-group select:focus, .field-group input:focus { outline: none; border-color: #e61e26; }\n  .field-with-icon { position: relative; }\n  .field-with-icon .toggle-eye { position: absolute; right: 14px; top: 50%; transform: translateY(-50%); background: none; border: none; color: var(--text-muted); }\n\n  .submit-btn { display: block; width: calc(100% - 32px); margin: 8px 16px 0; background: #e61e26; color: #fff; border: none; padding: 15px; border-radius: 14px; font-size: 16px; font-weight: 800; }\n  .pin-note { font-size: 12px; color: var(--text-muted); padding: 0 16px 8px; }\n  .rounded-msg-box { background: rgba(230,30,38,0.15); border: 1px solid rgba(230,30,38,0.55); color: #fff; border-radius: 14px; padding: 12px 16px; font-size: 13px; font-weight: 600; margin: 16px; line-height: 1.6; }\n  .ic.has-logo { background: transparent; overflow: hidden; padding: 0; }\n  .ic.has-logo img { width: 100%; height: 100%; object-fit: cover; border-radius: inherit; display: block; }\n  #withdrawSubmitBtn:disabled { opacity: 0.55; cursor: not-allowed; }\n\n  /* ===== টার্নওভার লক: ব্যানার + পপআপ ===== */\n  .to-banner { display: flex; align-items: center; gap: 10px; margin: 12px 16px; padding: 12px 14px; border-radius: 14px; background: rgba(230,30,38,0.15); border: 1px solid rgba(230,30,38,0.55); color: #fff; font-size: 13px; font-weight: 600; line-height: 1.5; }\n  .to-banner i { color: #ff5a60; }\n  .to-banner-btn { margin-left: auto; flex-shrink: 0; background: #e61e26; color: #fff; border: 0; border-radius: 10px; padding: 7px 12px; font-size: 12px; font-weight: 700; cursor: pointer; }\n  .to-modal { display: none; position: fixed; inset: 0; z-index: 1000; background: rgba(0,0,0,0.72); align-items: center; justify-content: center; padding: 16px; }\n  .to-modal.show { display: flex; }\n  .to-card { width: 100%; max-width: 420px; max-height: 88vh; overflow-y: auto; background: var(--bg-card, #171b23); color: var(--text-main, #fff); border: 1px solid rgba(230,30,38,0.5); border-radius: 18px; padding: 18px 16px; box-shadow: 0 16px 48px rgba(0,0,0,0.5); }\n  .to-head { display: flex; align-items: center; gap: 10px; }\n  .to-head i { color: #ff5a60; font-size: 20px; }\n  .to-head h3 { margin: 0; font-size: 18px; font-weight: 800; }\n  .to-sub { margin: 8px 0 12px; font-size: 13px; opacity: 0.85; line-height: 1.5; }\n  .to-row { background: rgba(255,255,255,0.05); border-radius: 12px; padding: 10px 12px; margin-bottom: 10px; }\n  .to-row-title { font-weight: 800; font-size: 13px; margin-bottom: 6px; color: #fbbf24; }\n  .to-line { display: flex; justify-content: space-between; font-size: 13px; margin-top: 4px; }\n  .to-bar { width: 100%; height: 8px; margin-top: 4px; accent-color: #22c55e; }\n  .to-meta { font-size: 11px; opacity: 0.7; margin-top: 2px; }\n  .to-actions { display: flex; gap: 8px; margin: 12px 0 8px; }\n  .to-btn { flex: 1; text-align: center; border: 0; border-radius: 12px; padding: 11px 8px; font-size: 14px; font-weight: 700; cursor: pointer; text-decoration: none; display: block; }\n  .to-btn-primary { background: #e61e26; color: #fff; }\n  .to-btn-ghost { width: 100%; background: rgba(255,255,255,0.1); color: inherit; }\n  .to-unlocked { background: rgba(34,197,94,0.15); border: 1px solid rgba(34,197,94,0.6); border-radius: 12px; padding: 12px; font-weight: 700; font-size: 14px; text-align: center; margin-bottom: 8px; }\n</style>\n<link rel=\"stylesheet\" href=\"/css/payment-pages.css?v=";
            out += &(esc(&json!(or(get(&l, "assetVersion"), "dev"))));
            out += "\">\n\n";
            out += "\n<div class=\"wd-wrap\">\n  <div class=\"wd-topbar\">\n    <div class=\"left\"><a href=\"/profile\" data-back><i class=\"fas fa-chevron-left\"></i></a><h1>";
            out += &(te("wd2_title"));
            out += "</h1></div>\n    <div class=\"wd-icons\"><i class=\"fas fa-file-alt\"></i><i class=\"fas fa-headset\"></i></div>\n  </div>\n\n  <div class=\"wd-tabs\">\n    <div class=\"wd-tab active\" id=\"tabEwallet\">\n      <span class=\"dot rt2-1\">e</span> ";
            out += &(te("wd2_ewallet_label"));
            out += "\n    </div>\n    <div class=\"wd-tab\" id=\"tabCrypto\">\n      <span class=\"dot rt2-2\">₿</span> ";
            out += &(te("wd2_crypto_wallet"));
            out += "\n    </div>\n  </div>\n\n  <a href=\"/profile/cards?from=withdraw\" class=\"fab-add\"><i class=\"fas fa-plus\"></i></a>\n\n  ";
            out += &(inc(root, &l, lang, stamp, "flash", json!({})));
            out += "\n  ";
            if ((l.get("resetHoldMessage").is_some()) && truthy(get(&l, "resetHoldMessage"))) {
            out += "<div class=\"alert alert-error\" role=\"status\" data-reset-hold>";
            out += &(esc(get(&l, "resetHoldMessage")));
            out += "</div>";
            }
            out += "\n\n  <div class=\"wd-section\" id=\"panelEwallet\">\n    <div class=\"wd-label\">";
            out += &(te("wd2_linked_ewallet"));
            out += " (";
            out += &(esc(&json!(if truthy(get(&l, "cards")) { (get(&l, "cards").as_array().map_or(0, |a| a.len())).to_string() } else { "0".to_string() })));
            out += "/5)</div>\n    ";
            if (truthy(get(&l, "cards")) && (get(&l, "cards").as_array().map_or(0, |a| a.len()) as f64 > 0.0)) {
            out += "\n      ";
            for c in &get(&l, "cards").as_array().cloned().unwrap_or_default() { let c = c;
            out += "\n        <div class=\"wallet-card\">\n          <div class=\"info\">\n            <div class=\"ic";
            if !(wallet_logo(get(c, "bank_name")).to_string()).is_empty() {
            out += " has-logo";
            }
            out += "\">";
            if !(wallet_logo(get(c, "bank_name")).to_string()).is_empty() {
            out += "<img src=\"/images/";
            out += &(esc(&json!(wallet_logo(get(c, "bank_name")).to_string())));
            out += ".png\" alt=\"";
            out += &(esc(get(c, "bank_name")));
            out += "\">";
            } else {
            out += "<i class=\"fas fa-wallet\"></i>";
            }
            out += "</div>\n            <div><b>";
            out += &(esc(get(c, "bank_name")));
            out += "</b><small>";
            out += &(esc(get(c, "account_number")));
            out += "</small></div>\n          </div>\n          <form action=\"/profile/cards/delete/";
            out += &(esc(get(c, "id")));
            out += "\" method=\"POST\" class=\"card-delete-form\" data-confirm=\"";
            out += &(te("wd_confirm_delete"));
            out += "\" data-confirm-danger>\n            <button type=\"submit\" class=\"del\"><i class=\"far fa-times-circle\"></i></button>\n          </form>\n        </div>\n      ";
            }
            out += "\n    ";
            } else {
            out += "\n      <div class=\"empty-wallet\"><i class=\"fas fa-wallet rt2-3\"></i><span>";
            out += &(te("wd2_empty_ewallet"));
            out += "</span></div>\n    ";
            }
            out += "\n  </div>\n\n  <div class=\"wd-section\" id=\"panelCrypto\" style=\"display:none;\">\n    <div class=\"wd-label\">";
            out += &(te("wd2_crypto_wallet"));
            out += " (";
            out += &(esc(&json!(if truthy(get(&l, "cryptoCards")) { (get(&l, "cryptoCards").as_array().map_or(0, |a| a.len())).to_string() } else { "0".to_string() })));
            out += "/5)</div>\n    ";
            if (truthy(get(&l, "cryptoCards")) && (get(&l, "cryptoCards").as_array().map_or(0, |a| a.len()) as f64 > 0.0)) {
            out += "\n      ";
            for c in &get(&l, "cryptoCards").as_array().cloned().unwrap_or_default() { let c = c;
            out += "\n        <div class=\"wallet-card\">\n          <div class=\"info\">\n            <div class=\"ic";
            if !(wallet_logo(get(c, "bank_name")).to_string()).is_empty() {
            out += " has-logo";
            }
            out += "\">";
            if !(wallet_logo(get(c, "bank_name")).to_string()).is_empty() {
            out += "<img src=\"/images/";
            out += &(esc(&json!(wallet_logo(get(c, "bank_name")).to_string())));
            out += ".png\" alt=\"";
            out += &(esc(get(c, "bank_name")));
            out += "\">";
            } else {
            out += "<i class=\"fab fa-bitcoin\"></i>";
            }
            out += "</div>\n            <div><b>";
            out += &(esc(get(c, "bank_name")));
            out += "</b><small>";
            out += &(esc(get(c, "account_number")));
            out += "</small></div>\n          </div>\n          <form action=\"/profile/cards/delete/";
            out += &(esc(get(c, "id")));
            out += "\" method=\"POST\" class=\"card-delete-form\" data-confirm=\"";
            out += &(te("wd_confirm_delete"));
            out += "\" data-confirm-danger>\n            <button type=\"submit\" class=\"del\"><i class=\"far fa-times-circle\"></i></button>\n          </form>\n        </div>\n      ";
            }
            out += "\n    ";
            } else {
            out += "\n      <div class=\"empty-wallet\"><i class=\"fab fa-bitcoin rt2-3\"></i><span>";
            out += &(te("wd2_empty_wallets"));
            out += "</span></div>\n    ";
            }
            out += "\n  </div>\n\n  <div class=\"instr\">\n    <p class=\"muted\">";
            out += &(te("wd2_hours"));
            out += "</p>\n    <p class=\"bold\">";
            out += &(te("wd2_greeting"));
            out += "</p>\n    <p class=\"bold\">";
            out += &(esc(&json!(js_replace(&(t("wd2_verify_wallet_note")), "{site}", &(text(get(&l, "siteName")))))));
            out += "</p>\n    <p class=\"bold\">";
            out += &(te("wd2_check_again"));
            out += "</p>\n    <p class=\"muted\">";
            out += &(te("wd2_daily_limits"));
            out += "</p>\n    <p class=\"muted\">";
            out += &(te("wd2_main_wallet"));
            out += "৳ <span id=\"mainWalletAmt\">";
            out += &(esc(&json!(format!("{:.2}", if truthy(get(&l, "coins")) { js_num(Some(get(&l, "coins"))) } else { 0.0 }))));
            out += "</span></p>\n    <p class=\"muted\">";
            out += &(te("wd2_available"));
            out += "৳ <span id=\"availableAmt\">";
            out += &(esc(&json!(format!("{:.2}", if truthy(get(&l, "coins")) { js_num(Some(get(&l, "coins"))) } else { 0.0 }))));
            out += "</span></p>\n    <button type=\"button\" id=\"refreshBalanceBtn\" class=\"refresh-btn\"><i class=\"fas fa-sync-alt\" id=\"refreshIcon\"></i> ";
            out += &(te("wd2_refresh_balance"));
            out += "</button>\n  </div>\n\n  ";
            out += "\n  ";
            if turnover_locked {
            out += "\n    <div class=\"to-banner\" id=\"turnoverBanner\">\n      <i class=\"fas fa-lock\"></i>\n      <span>";
            out += &(esc(&json!(if truthy(get(&lock_info, "checkFailed")) { t("to_check_failed") } else { t("withdraw_turnover_notice") })));
            out += "</span>\n      <button type=\"button\" class=\"to-banner-btn\" data-modal-open=\"turnoverModal\">";
            out += &(te("to_view_details"));
            out += "</button>\n    </div>\n  ";
            }
            out += "\n  <div class=\"to-modal";
            out += &(esc(&json!(if turnover_locked { " show".to_string() } else { "".to_string() })));
            out += "\" id=\"turnoverModal\" role=\"dialog\" aria-modal=\"true\" aria-labelledby=\"turnoverModalTitle\"\n       data-locked=\"";
            out += &(esc(&json!(if turnover_locked { "1".to_string() } else { "0".to_string() })));
            out += "\"\n       data-status-url=\"/payment/withdraw/turnover-status\"\n       data-l-total=\"";
            out += &(te("to_total_label"));
            out += "\" data-l-sports=\"";
            out += &(te("to_sports_label"));
            out += "\" data-l-casino=\"";
            out += &(te("to_casino_label"));
            out += "\"\n       data-l-left=\"";
            out += &(te("to_left_label"));
            out += "\" data-l-done=\"";
            out += &(te("to_done_of"));
            out += "\"\n       data-l-type-deposit=\"";
            out += &(te("to_type_deposit"));
            out += "\" data-l-type-daily=\"";
            out += &(te("to_type_daily"));
            out += "\" data-l-type-referral=\"";
            out += &(te("to_type_referral"));
            out += "\"\n       data-l-type-free_bet=\"";
            out += &(te("to_type_free_bet"));
            out += "\" data-l-type-referral_commission=\"";
            out += &(te("to_type_referral_commission"));
            out += "\" data-l-type-first_deposit=\"";
            out += &(te("to_type_first_deposit"));
            out += "\" data-l-type-other=\"";
            out += &(te("to_type_other"));
            out += "\"\n       data-l-unlocked=\"";
            out += &(te("to_unlocked"));
            out += "\" data-l-failed=\"";
            out += &(te("to_check_failed"));
            out += "\">\n    <div class=\"to-card\">\n      <div class=\"to-head\">\n        <i class=\"fas fa-lock\"></i>\n        <h3 id=\"turnoverModalTitle\">";
            out += &(te("to_modal_title"));
            out += "</h3>\n      </div>\n      <p class=\"to-sub\" id=\"turnoverSub\">";
            out += &(esc(&json!(if truthy(get(&lock_info, "checkFailed")) { t("to_check_failed") } else { t("to_modal_sub") })));
            out += "</p>\n      <div id=\"turnoverList\">\n        ";
            if (locked_rows.len() != 0) {
            out += "\n          <div class=\"to-row\">\n            <div class=\"to-line\"><span>";
            out += &(te("to_total_label"));
            out += "</span><b>৳ ";
            out += &(esc(&json!(format!("{:.2}", { let v = to_total_remaining; if v == 0.0 || v.is_nan() { 0.0 } else { v } }))));
            out += " ";
            out += &(te("to_left_label"));
            out += "</b></div>\n            <progress class=\"to-bar\" max=\"";
            out += &(esc(&json!(format!("{:.2}", { let v = to_total_required; if v == 0.0 || v.is_nan() { 0.0 } else { v } }))));
            out += "\" value=\"";
            out += &(esc(&json!(format!("{:.2}", { let v = to_total_completed; if v == 0.0 || v.is_nan() { 0.0 } else { v } }))));
            out += "\"></progress>\n            <div class=\"to-meta\">৳ ";
            out += &(esc(&json!(format!("{:.2}", { let v = to_total_completed; if v == 0.0 || v.is_nan() { 0.0 } else { v } }))));
            out += " / ৳ ";
            out += &(esc(&json!(format!("{:.2}", { let v = to_total_required; if v == 0.0 || v.is_nan() { 0.0 } else { v } }))));
            out += " ";
            out += &(te("to_done_of"));
            out += " (";
            out += &(esc(&json!(num_str(to_total_percent))));
            out += "%)</div>\n          </div>\n        ";
            }
            out += "\n      </div>\n      <div class=\"to-actions\" id=\"turnoverActions\">\n        <a class=\"to-btn to-btn-primary\" href=\"/sports\">";
            out += &(te("to_play_sports"));
            out += "</a>\n        <a class=\"to-btn to-btn-primary\" href=\"/games\">";
            out += &(te("to_play_casino"));
            out += "</a>\n      </div>\n      <button type=\"button\" class=\"to-btn to-btn-ghost\" data-modal-close=\"turnoverModal\">";
            out += &(te("to_close"));
            out += "</button>\n    </div>\n  </div>\n  ";
            if !(truthy(get(&l, "hasWithdrawPin"))) {
            out += "\n    <div class=\"instr rt2-4\" id=\"pinNotConfiguredNotice\">\n      <p class=\"rt2-5\">⚠️ ";
            out += &(te("wd2_set_pin_first"));
            out += " <a class=\"rt2-6\" href=\"/profile/security\">";
            out += &(te("wd2_set_here"));
            out += "</a></p>\n    </div>\n  ";
            }
            out += "\n\n  ";
            if no_destination {
            out += "\n    <div class=\"instr rt2-4\" id=\"noWalletNotice\">\n      <p class=\"bold\">";
            out += &(te("wd2_add_wallet_first"));
            out += "</p>\n      <a class=\"refresh-btn\" id=\"addWalletLink\" href=\"/profile/cards?from=withdraw\"><i class=\"fas fa-plus\"></i> ";
            out += &(te("wd2_add_wallet_btn"));
            out += "</a>\n    </div>\n  ";
            }
            out += "\n\n  <form class=\"rt2-4\" action=\"/payment/withdraw\" method=\"POST\" id=\"withdrawForm\"\n        data-loading-target=\"withdrawSubmitBtn\" data-loading-label=\"";
            out += &(te("awd_sending"));
            out += "\"\n        data-confirm=\"";
            out += &(te("withdraw_submit_confirm"));
            out += "\">\n    ";
            out += "\n    <div class=\"field-group\">\n      <label>";
            out += &(te("select_ewallet"));
            out += "</label>\n      <select id=\"walletSelect\" name=\"wallet_id\" required>\n        <option value=\"\" disabled";
            out += &(esc(&json!(if (withdraw_wallets.len() != 0) { "".to_string() } else { " selected".to_string() })));
            out += ">";
            out += &(te("choose_linked_wallet"));
            out += "</option>\n        ";
            for (i, c) in withdraw_wallets.clone().iter().enumerate() { let i = i as i64; let c = c;
            out += "\n          <option value=\"";
            out += &(esc(get(c, "id")));
            out += "\"";
            out += &(esc(&json!(if (i as f64 == 0.0) { " selected".to_string() } else { "".to_string() })));
            out += ">\n            ";
            out += &(esc(get(c, "bank_name")));
            out += " — ";
            out += &(esc(get(c, "account_number")));
            out += "\n          </option>\n        ";
            }
            out += "\n      </select>\n    </div>\n\n    <div class=\"field-group\">\n      <label>";
            out += &(te("wd2_amount_label"));
            out += "</label>\n      <input type=\"number\" name=\"amount\" placeholder=\"";
            out += &(te("wd2_amount_placeholder"));
            out += "\" min=\"";
            out += &(esc(get(&l, "minWithdraw")));
            out += "\" max=\"";
            out += &(esc(&json!(num_str((50000.0_f64).max(js_num(Some(get(&l, "minWithdraw"))))))));
            out += "\" required>\n      <p class=\"pin-note\">";
            out += &(esc(&json!(js_replace(&(t("payment_min_withdraw")), "{value}", &(text(get(&l, "minWithdraw")))))));
            if (js_num(Some(get(&l, "feePct"))) > 0.0) {
            out += " · ";
            out += &(esc(&json!(js_replace(&(t("payment_fee_note_withdraw")), "{value}", &(text(get(&l, "feePct")))))));
            }
            out += "</p>\n    </div>\n\n    ";
            if truthy(get(&l, "hasWithdrawPin")) {
            out += "\n      <div class=\"field-group field-with-icon\">\n        <label>";
            out += &(te("ui_withdraw_pin"));
            out += "</label>\n        <input type=\"password\" id=\"withdrawPinField\" name=\"withdraw_pin\" inputmode=\"numeric\" pattern=\"\\d{6}\" maxlength=\"6\" minlength=\"6\" autocomplete=\"off\" placeholder=\"";
            out += &(te("wd2_pin_placeholder"));
            out += "\" required>\n        <button type=\"button\" class=\"toggle-eye\" data-reveal-field=\"withdrawPinField\" data-reveal-icon=\"withdrawPinEye\"><i class=\"fas fa-eye-slash\" id=\"withdrawPinEye\"></i></button>\n      </div>\n      <p class=\"pin-note\">";
            out += &(te("wd2_pin_note"));
            out += "</p>\n    ";
            }
            out += "\n\n    ";
            out += "\n\n    <button type=\"submit\" id=\"withdrawSubmitBtn\" class=\"submit-btn\"\n            data-other-gates=\"";
            out += &(esc(&json!(if other_gates { "1".to_string() } else { "0".to_string() })));
            out += "\"\n            data-label-ready=\"";
            out += &(te("wd2_submit_btn"));
            out += "\"\n            ";
            if form_gated {
            out += " disabled";
            }
            out += ">";
            out += &(esc(&json!(if turnover_locked { t("wd_complete_turnover") } else { t("wd2_submit_btn") })));
            out += "</button>\n  </form>\n</div>\n\n<script src=\"/js/payment-withdraw.js\"></script>\n\n";
            out += &(inc(root, &l, lang, stamp, "bottom-nav", json!({})));
            out += "\n</body></html>\n";
            out
        }
        _ => String::new(),
    }
}

}

pub(crate) mod night6 {
//! night-batch-6 পেজসমূহ native Rust-এ; registration partials.rs-এ।
use super::super::*;

/// t.xxx (locale table-এর ঘর, <%= %> escape সহ); ঘর না থাকলে খালি
fn tp(table: &Value, key: &str) -> String { esc(table.get(key).unwrap_or(&Value::Null)) }
/// t.xxx-এর কাঁচা মান; ঘর না থাকলে খালি
fn tval(table: &Value, key: &str) -> String { text(table.get(key).unwrap_or(&Value::Null)) }
/// String(t.xxx): ঘর না থাকলে "undefined", null হলে "null"
fn tval_undef(table: &Value, key: &str) -> String { string_of(table.get(key)) }
/// new Date(v).toLocaleString('en-GB'|'bn-BD')
fn gb_bn(v: Option<&Value>, en: bool) -> String { if en { gb_datetime(v) } else { locale_date(v, false) } }
/// new Date(v).toLocaleString('en-GB'|'bn-BD', { timeZone: 'Asia/Dhaka' })
fn dhaka_locale(v: &Value, en_gb: bool) -> String {
    let Some(ms) = date_ms(Some(v)) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms + 6 * 3_600_000);
    if en_gb { format!("{d:02}/{m:02}/{y}, {h:02}:{min:02}:{sec:02}") }
    else {
        let h12 = if h % 12 == 0 { 12 } else { h % 12 };
        bangla_digits(&format!("{d}/{m}/{y}, {h12}:{min:02}:{sec:02} {}", if h < 12 { "AM" } else { "PM" }))
    }
}
/// admin/tickets dt(): en-GB অথবা —
fn dt_gb(v: &Value) -> String { if truthy(v) { gb_datetime(Some(v)) } else { "—".into() } }
/// s[0].toUpperCase()
fn first_upper(v: &Value) -> String {
    text(v).chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default()
}
/// Number(v).toLocaleString('en-US'|'bn-BD', { minimumFractionDigits: 2, maximumFractionDigits: 2 })
fn fmt2(v: &Value, en: bool) -> String {
    let n = js_num(Some(v));
    if n.is_nan() { return "NaN".into(); }
    if !n.is_finite() { return format!("{}∞", if n < 0.0 { "-" } else { "" }); }
    let s = format!("{:.2}", n.abs());
    let (whole, frac) = s.split_once('.').unwrap_or((&s, "00"));
    let out = format!("{}{}.{frac}", if n < 0.0 { "-" } else { "" }, group_num(whole, en));
    if en { out } else { bangla_digits(&out) }
}
/// Number#toFixed(0)
fn to_fixed0(n: f64) -> String {
    if n.is_nan() { return "NaN".into(); }
    if n.is_infinite() { return if n < 0.0 { "-Infinity".into() } else { "Infinity".into() }; }
    format!("{}", (n + 0.5).floor() as i64)
}
/// toLocaleDateString('en-GB'|'bn-BD', { timeZone: 'Asia/Dhaka', weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }); ms ঢাকার সময়ে সরানো
fn long_day(ms: i64, en: bool) -> String {
    let (y, m, d, ..) = ymd_hms(ms);
    let wd = ((ms.div_euclid(86_400_000) % 7) + 11) % 7;
    if en {
        const WD: [&str; 7] = ["Sunday","Monday","Tuesday","Wednesday","Thursday","Friday","Saturday"];
        const MO: [&str; 12] = ["January","February","March","April","May","June","July","August","September","October","November","December"];
        format!("{}, {d} {} {y}", WD[wd as usize], MO[(m - 1) as usize])
    } else {
        const WD: [&str; 7] = ["রবিবার","সোমবার","মঙ্গলবার","বুধবার","বৃহস্পতিবার","শুক্রবার","শনিবার"];
        const MO: [&str; 12] = ["জানুয়ারি","ফেব্রুয়ারি","মার্চ","এপ্রিল","মে","জুন","জুলাই","আগস্ট","সেপ্টেম্বর","অক্টোবর","নভেম্বর","ডিসেম্বর"];
        bangla_digits(&format!("{}, {d} {}, {y}", WD[wd as usize], MO[(m - 1) as usize]))
    }
}

/// night-batch-6 পেজসমূহ — আলাদা function, নইলে render()-এর stack frame overflow হয়
#[inline(never)]
pub(crate) fn render_night6(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str, table: &Value,
                 t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let mut out = String::new();
    match name {
        "payment-deposit" => {
            out += &(inc(root,l,lang,stamp,"head",json!({})));
            out += "\n<style nonce=\"";
            out += &(esc(get(l,"cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Class selectors are repeated so the generated rules keep\n     the specificity the inline declarations had, without !important —\n     JS-set element.style still wins. */\n  .rt1-1.rt1-1.rt1-1 { background:#F47321; }\n  .rt1-2.rt1-2.rt1-2 { background:#D12053; }\n  .rt1-3.rt1-3.rt1-3 { background:#6C2EB5; }\n  .rt1-4.rt1-4.rt1-4 { background:#8FCB2E; }\n  .rt1-5.rt1-5.rt1-5 { background:#26A17B; }\n  .rt1-6.rt1-6.rt1-6 { margin-top:18px; }\n  .rt1-7.rt1-7.rt1-7 { color:var(--text-muted); font-size:13px; margin-bottom:10px; }\n  .rt1-8.rt1-8.rt1-8 { margin-top:14px; font-size:13px; color:var(--text-muted); }\n  .rt1-9.rt1-9.rt1-9 { font-size:12px; color:#f87171; }\n</style>\n<style nonce=\"";
            out += &(esc(get(l,"cspNonce")));
            out += "\">\n\n  body {\n    background-color: var(--bg-dark) !important;\n    color: var(--text-main) !important;\n    font-family: 'Hind Siliguri', sans-serif;\n  }\n  .dep-wrap { max-width: 480px; margin: 0 auto; padding-bottom: 110px; }\n  .dep-topbar {\n    background: #000; color: #fff; padding: 14px 16px; display: flex; align-items: center; gap: 14px;\n    position: sticky; top: 0; z-index: 50;\n  }\n  .dep-topbar a { color: #fff; font-size: 18px; text-decoration: none; }\n  .dep-topbar h1 { font-size: 16px; font-weight: 700; margin: 0; }\n\n  .dep-section { padding: 16px 16px 0; }\n  .dep-label { color: var(--text-muted); font-size: 13px; font-weight: 700; margin-bottom: 10px; }\n\n  .method-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; }\n  .method-tile {\n    border: 2px solid var(--border-glass); border-radius: 12px; background: var(--bg-surface);\n    padding: 10px 6px; text-align: center; cursor: pointer; position: relative;\n  }\n  .method-tile.selected { border-color: #e61e26; }\n  .method-tile.selected::after {\n    content: '✓'; position: absolute; top: -1px; right: -1px; background: #e61e26; color: #fff;\n    width: 16px; height: 16px; border-radius: 0 10px 0 10px; font-size: 10px; line-height: 16px;\n  }\n  .method-icon { width: 44px; height: 44px; border-radius: 10px; margin: 0 auto 6px; display: flex; align-items: center; justify-content: center; font-weight: 800; color: #fff; font-size: 13px; }\n  .method-name { font-size: 11px; font-weight: 700; color: var(--text-main); }\n  /* লোগো ছবি লোড হলে (has-logo) টেক্সট-ব্যাজ লুকিয়ে ছবি দেখায়; ছবি না থাকলে রঙিন টেক্সট-ব্যাজই থাকে */\n  .method-icon { overflow: hidden; }\n  .method-icon img { display: none; width: 100%; height: 100%; object-fit: contain; }\n  .method-icon.has-logo.has-logo.has-logo.has-logo { background: transparent; }\n  .method-icon.has-logo img { display: block; }\n  .method-icon.has-logo .method-txt { display: none; }\n\n  .warn-box { background: transparent; border: none; color: #e61e26; font-size: 14px; font-weight: 600; padding: 0; margin: 16px; line-height: 1.7; }\n\n  .rounded-msg-box { background: #fef2f2; color: #b91c1c; border-radius: 14px; padding: 12px 16px; font-size: 13px; font-weight: 600; margin: 16px; }\n\n  .channel-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }\n  .channel-btn {\n    border: 2px solid var(--border-glass); background: var(--bg-surface); color: var(--text-main);\n    border-radius: 10px; padding: 10px 4px; font-size: 13px; font-weight: 700; text-align: center; cursor: pointer;\n  }\n  .channel-btn.selected { background: var(--bg-surface); border-color: #e61e26; color: #e61e26; }\n\n  .amount-grid { display: grid; grid-template-columns: repeat(5, 1fr); gap: 6px; margin-bottom: 12px; }\n  .amount-btn {\n    border: 2px solid var(--border-glass); background: var(--bg-surface); color: var(--text-main);\n    border-radius: 10px; padding: 10px 2px; font-size: 12px; font-weight: 700; text-align: center; cursor: pointer;\n  }\n  .amount-btn.selected { border-color: #e61e26; color: #e61e26; }\n\n  .amount-input-wrap { position: relative; }\n  .amount-input-wrap span { position: absolute; left: 14px; top: 50%; transform: translateY(-50%); font-weight: 700; color: var(--text-muted); }\n  .amount-input {\n    width: 100%; padding: 14px 14px 14px 30px; border: 2px solid var(--border-glass); border-radius: 14px;\n    background: var(--bg-surface); color: var(--text-main); font-size: 16px; font-weight: 700;\n  }\n  .amount-input:focus { outline: none; border-color: #e61e26; }\n\n  .activity-row { display: flex; align-items: center; gap: 10px; background: var(--bg-surface); border: 1px solid var(--border-glass); border-radius: 12px; padding: 12px; margin-bottom: 8px; }\n  .activity-row input[type=radio] { accent-color: #e61e26; width: 18px; height: 18px; }\n  .activity-row .amt { margin-left: auto; color: var(--text-muted); font-size: 12px; white-space: nowrap; }\n\n  .next-btn { display: block; width: calc(100% - 32px); margin: 20px 16px; background: #e61e26; color: #fff; border: none; padding: 15px; border-radius: 14px; font-size: 16px; font-weight: 800; }\n  .next-btn:active { opacity: 0.9; }\n\n  .step-2 { display: none; }\n  .trx-box { background: var(--bg-surface); border: 1px solid var(--border-glass); border-radius: 16px; padding: 18px; margin: 0 16px 16px; text-align: center; }\n  .trx-number { font-size: 26px; font-weight: 900; letter-spacing: 2px; color: var(--text-main); }\n  .copy-btn { margin-top: 10px; background: transparent; border: 1px solid var(--border-glass); color: #60a5fa; padding: 6px 14px; border-radius: 20px; font-size: 12px; font-weight: 700; }\n  .field-group { margin: 0 16px 16px; }\n  .field-group label { display: block; font-weight: 700; margin-bottom: 6px; font-size: 14px; }\n  .field-group input {\n    width: 100%; padding: 13px; border: 2px solid var(--border-glass); border-radius: 14px;\n    background: var(--bg-surface); color: var(--text-main); font-weight: 700;\n  }\n  .field-group input:focus { outline: none; border-color: #e61e26; }\n  .step2-btns { display: flex; gap: 10px; margin: 16px; }\n  .step2-btns button { flex: 1; padding: 15px; border-radius: 14px; font-weight: 800; font-size: 15px; border: none; }\n  .btn-back { background: var(--bg-surface); color: var(--text-main); border: 1px solid var(--border-glass) !important; }\n  .btn-submit { background: #e61e26; color: #fff; flex: 2 !important; }\n  .method-sub { font-size: 10px; font-weight: 800; letter-spacing: .4px; margin-top: 2px; padding: 1px 8px; border-radius: 999px; display: inline-block; }\n  .method-sub.agent { background: rgba(59,130,246,.15); color: #3b82f6; }\n  .method-sub.merchant { background: rgba(16,185,129,.15); color: #059669; }\n  .method-tile[hidden] { display: none; }\n  .method-sub.personal { background: rgba(230,30,38,.12); color: #e61e26; }\n  .next-btn[disabled] { opacity: .5; cursor: not-allowed; }\n</style>\n<link rel=\"stylesheet\" href=\"/css/payment-pages.css?v=";
            out += &(esc(&json!(or(get(l,"assetVersion"),"dev"))));
            out += "\">\n\n<div class=\"dep-wrap\">\n  <div class=\"dep-topbar\">\n    <a href=\"/profile\" data-back><i class=\"fas fa-chevron-left\"></i></a>\n    <h1>";
            out += &(tp(table,"dp_title"));
            out += "</h1>\n  </div>\n\n  ";
            out += &(inc(root,l,lang,stamp,"flash",json!({})));
            out += "\n\n  ";
            if truthy(get(l,"loadError")) {
            out += "\n    <!-- payment_methods ক্যোয়ারি ব্যর্থ হলে: আগে পেজ payNumber ছাড়াই নীরবে\n         রেন্ডার হতো, ইউজার বুঝতে পারত না কেন নম্বর নেই। -->\n    <div id=\"methodError\" class=\"rounded-msg-box dep-section\" role=\"alert\">\n      <i class=\"fas fa-triangle-exclamation\"></i> ";
            out += &(te("payment_methods_load_error"));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <form action=\"/payment/deposit\" method=\"POST\" id=\"depositForm\">\n    <input type=\"hidden\" name=\"method\" id=\"methodInput\" value=\"nagad\">\n\n    <div id=\"step1\">\n      <div class=\"dep-section\">\n        <div class=\"dep-label\">";
            out += &(tp(table,"dp_mode_label"));
            out += "</div>\n        <div class=\"method-grid\" id=\"methodGrid\">\n          <div class=\"method-tile selected\" data-method=\"nagad\" data-type=\"agent\">\n            <div class=\"method-icon rt1-1\"><span class=\"method-txt\">";
            out += &(tp(table,"dp_cash_label"));
            out += "</span><img src=\"/images/nagad.png\" alt=\"Nagad\"></div>\n            <div class=\"method-name\">NAGAD</div>\n            <div class=\"method-sub agent\">Agent</div>\n          </div>\n          <div class=\"method-tile\" data-method=\"bkash\" data-type=\"agent\">\n            <div class=\"method-icon rt1-2\"><span class=\"method-txt\">bK</span><img src=\"/images/bkash.png\" alt=\"Bkash\"></div>\n            <div class=\"method-name\">Bkash</div>\n            <div class=\"method-sub agent\">Agent</div>\n          </div>\n          <div class=\"method-tile\" data-method=\"rocket\" data-type=\"agent\">\n            <div class=\"method-icon rt1-3\"><span class=\"method-txt\">RK</span><img src=\"/images/rocket.png\" alt=\"Rocket\"></div>\n            <div class=\"method-name\">ROCKET</div>\n            <div class=\"method-sub agent\">Agent</div>\n          </div>\n          <div class=\"method-tile\" data-method=\"upay\" data-type=\"agent\">\n            <div class=\"method-icon rt1-4\"><span class=\"method-txt\">Up</span><img src=\"/images/upay.png\" alt=\"Upay\"></div>\n            <div class=\"method-name\">Upay</div>\n            <div class=\"method-sub agent\">Agent</div>\n          </div>\n          <div class=\"method-tile\" data-method=\"nagad\" data-type=\"personal\">\n            <div class=\"method-icon rt1-1\"><span class=\"method-txt\">SM</span><img src=\"/images/nagad.png\" alt=\"Nagad\"></div>\n            <div class=\"method-name\">Send Money<br>Nagad</div>\n            <div class=\"method-sub personal\">Personal</div>\n          </div>\n          <div class=\"method-tile\" data-method=\"bkash\" data-type=\"personal\">\n            <div class=\"method-icon rt1-2\"><span class=\"method-txt\">SM</span><img src=\"/images/bkash.png\" alt=\"Bkash\"></div>\n            <div class=\"method-name\">Send Money<br>Bkash</div>\n            <div class=\"method-sub personal\">Personal</div>\n          </div>\n          ";
            out += "\n          ";
            for m in [("nagad","Nagad","rt1-1"),("bkash","Bkash","rt1-2"),("rocket","Rocket","rt1-3"),("upay","Upay","rt1-4")] {
            out += "\n          <div class=\"method-tile\" data-method=\"";
            out += &(esc(&json!(m.0)));
            out += "\" data-type=\"merchant\" hidden>\n            <div class=\"method-icon ";
            out += &(esc(&json!(m.2)));
            out += "\"><span class=\"method-txt\">PM</span><img src=\"/images/";
            out += &(esc(&json!(m.0)));
            out += ".png\" alt=\"";
            out += &(esc(&json!(m.1)));
            out += "\"></div>\n            <div class=\"method-name\">Payment<br>";
            out += &(esc(&json!(m.1)));
            out += "</div>\n            <div class=\"method-sub merchant\">Merchant</div>\n          </div>\n          ";
            }
            out += "\n          <div class=\"method-tile\" data-method=\"crypto\">\n            <div class=\"method-icon rt1-5\"><span class=\"method-txt\">₮</span><img src=\"/images/usdt.png\" alt=\"USDT\"></div>\n            <div class=\"method-name\">USDT<br>+5%</div>\n          </div>\n        </div>\n      </div>\n\n      <div class=\"warn-box\">\n        ";
            out += &(te("dep_xfer_1"));
            out += "<span id=\"methodLabelText\">Nagad</span>";
            out += &(te("dep_xfer_2"));
            out += "\n        ";
            out += &(tp(table,"dp_trx_warning"));
            out += "\n      </div>\n\n      <div class=\"dep-section\">\n        <div class=\"dep-label\">";
            out += &(tp(table,"dp_channel_label"));
            out += "</div>\n        <div class=\"channel-grid\" id=\"channelGrid\"></div>\n      </div>\n\n      <div class=\"dep-section rt1-6\">\n        <div class=\"dep-label\">";
            out += &(tp(table,"dp_amount_label"));
            out += "</div>\n        <div class=\"amount-grid\" id=\"amountGrid\">\n          ";
            let min_dep = js_num(l.get("minDeposit")); for amt in [100i64,200,300,500,1000,3000,5000,10000,20000,30000,50000].into_iter().filter(|a| *a as f64 >= min_dep) {
            out += "\n            <div class=\"amount-btn ";
            out += &(esc(&json!(if amt==200 {"selected"} else {""})));
            out += "\" data-amt=\"";
            out += &(esc(&json!(amt)));
            out += "\">";
            out += &(esc(&json!(locale_num(Some(&json!(amt)), true))));
            out += "</div>\n          ";
            }
            out += "\n        </div>\n        <div class=\"amount-input-wrap\">\n          <span>৳</span>\n          <input type=\"number\" name=\"amount\" id=\"amountInput\" class=\"amount-input\" value=\"";
            out += &(esc(&json!(num_str(200f64.max(min_dep)))));
            out += "\" min=\"";
            out += &(esc(get(l,"minDeposit")));
            out += "\" max=\"";
            out += &(esc(&json!(num_str(50000f64.max(min_dep)))));
            out += "\" placeholder=\"";
            out += &(esc(&json!(locale_num(Some(&json!(min_dep)), true))));
            out += " - ";
            out += &(esc(&json!(locale_num(Some(&json!(50000f64.max(min_dep))), true))));
            out += "\" required>\n        </div>\n        ";
            if js_num(l.get("feePct")) > 0.0 {
            out += "<p class=\"rt1-8\">";
            out += &(esc(&json!(js_replace(&t("payment_fee_note_deposit"),"{value}",&string_of(l.get("feePct"))))));
            out += "</p>";
            }
            out += "\n      </div>\n\n      <div class=\"dep-section rt1-6\">\n        <div class=\"dep-label\">";
            out += &(tp(table,"dp_activity_label"));
            out += "</div>\n        <label class=\"activity-row\">\n          <input type=\"radio\" name=\"want_bonus_choice\" value=\"bonus\">\n          <span>";
            out += &(esc(&json!(if strict_eq(l.get("bonusPct"), Some(&json!(100))) { tval(table,"dp_first_bonus") }
                else { js_replace(&tval_undef(table,"dp_repeat_bonus"),"{pct}",&if l.get("bonusPct").is_some() { string_of(l.get("bonusPct")) } else { "50".into() }) })));
            out += "</span>\n          <span class=\"amt\">≥ ৳ 100.00</span>\n        </label>\n        <label class=\"activity-row\">\n          <input type=\"radio\" name=\"want_bonus_choice\" value=\"none\" checked>\n          <span>";
            out += &(tp(table,"dp_no_promo"));
            out += "</span>\n        </label>\n        <input type=\"hidden\" name=\"want_bonus\" id=\"wantBonusHidden\" value=\"no\">\n      </div>\n\n      <button type=\"button\" class=\"next-btn\" id=\"depNextBtn\">";
            out += &(tp(table,"dp_next_btn"));
            out += "</button>\n    </div>\n\n    <div id=\"step2\" class=\"step-2\">\n      <div class=\"trx-box\">\n        <p class=\"rt1-7\">";
            out += &(tp(table,"dp_send_to_number"));
            out += "</p>\n        <div class=\"trx-number\" id=\"displayNumber\">—</div>\n        <button type=\"button\" id=\"depCopyBtn\" class=\"copy-btn\"><i class=\"far fa-copy\"></i> ";
            out += &(tp(table,"dp_copy_btn"));
            out += "</button>\n        <p class=\"rt1-8\">📲 <b id=\"selectedMethodName\">Nagad</b> <span id=\"selectedTypeName\">Agent</span></p>\n        <p class=\"rt1-9\" id=\"depSendHint\" data-agent=\"";
            out += &(tp(table,"dp_cashout_then_fill"));
            out += "\" data-personal=\"";
            out += &(tp(table,"dp_send_then_fill"));
            out += "\" data-merchant=\"";
            out += &(tp(table,"dp_payment_then_fill"));
            out += "\">";
            out += &(tp(table,"dp_cashout_then_fill"));
            out += "</p>\n      </div>\n\n      <div class=\"field-group\">\n        <label>";
            out += &(tp(table,"dp_trx_label"));
            out += "</label>\n        <input type=\"text\" name=\"transaction_id\" placeholder=\"";
            out += &(tp(table,"dp_trx_placeholder"));
            out += "\" required>\n      </div>\n      <div class=\"field-group\">\n        <label>";
            out += &(tp(table,"dp_your_number_label"));
            out += "</label>\n        <input type=\"text\" name=\"account_number\" placeholder=\"01XXXXXXXXX\" required>\n      </div>\n\n      <div class=\"step2-btns\">\n        <button type=\"button\" class=\"btn-back\" id=\"depBackBtn\">";
            out += &(tp(table,"dp_back_btn"));
            out += "</button>\n        <button type=\"submit\" class=\"btn-submit\" id=\"depSubmitBtn\">";
            out += &(tp(table,"dp_submit_btn"));
            out += "</button>\n      </div>\n    </div>\n  </form>\n</div>\n\n<script nonce=\"";
            out += &(esc(get(l,"cspNonce")));
            out += "\">\n  // নম্বরের একমাত্র উৎস: অ্যাডমিনের payment_methods (সার্ভার-রেন্ডার করা প্রাথমিক তালিকা,\n  // এরপর /payment/deposit/methods থেকে নিয়মিত রিফ্রেশ — অ্যাডমিন নম্বর যোগ/বদলালে\n  // পেজ রিলোড ছাড়াই কয়েক সেকেন্ডে ইউজারের স্ক্রিনে আপডেট হয়)।\n  var ACCOUNTS = ";
            out += &(js_json(&if truthy(get(l,"accounts")) { get(l,"accounts").clone() } else { json!([]) }).replace('<', "\\u003c"));
            out += ";\n  var METHOD_LABELS = { nagad: 'Nagad', bkash: 'Bkash', rocket: 'Rocket', upay: 'Upay', crypto: 'USDT' };\n  var TYPE_LABELS = { agent: 'Agent', personal: 'Personal', merchant: 'Merchant' };\n  var current = { method: 'nagad', type: 'agent' };\n  var selectedAccountId = null;\n  var REFRESH_MS = 15000;\n\n  function accountsFor(method, type) {\n    return (Array.isArray(ACCOUNTS) ? ACCOUNTS : []).filter(function (a) {\n      if (!a || a.method !== method) return false;\n      // crypto-র কোনো Agent/Personal ধারণা নেই — যেকোনো টাইপ চলবে\n      return method === 'crypto' || a.accountType === type;\n    });\n  }\n\n  function setNumberText(text) {\n    var disp = document.getElementById('displayNumber');\n    if (disp) disp.textContent = text;\n  }\n\n  function renderAccounts() {\n    var grid = document.getElementById('channelGrid');\n    var nextBtn = document.getElementById('depNextBtn');\n    var list = accountsFor(current.method, current.type);\n    document.querySelectorAll('.method-tile[data-type=\"merchant\"]').forEach(function (tile) {\n      tile.hidden = accountsFor(tile.getAttribute('data-method'), 'merchant').length === 0;\n    });\n\n    if (grid) grid.innerHTML = '';\n\n    if (list.length === 0) {\n      selectedAccountId = null;\n      setNumberText('—');\n      if (nextBtn) nextBtn.disabled = true;\n      if (grid) {\n        var msg = document.createElement('div');\n        msg.style.cssText = 'grid-column:1/-1; color:var(--text-muted); font-size:12px; padding:8px 0;';\n        msg.textContent = '";
            out += &(tp(table,"dp_no_channel"));
            out += "';\n        grid.appendChild(msg);\n      }\n      return;\n    }\n\n    // আগে বেছে নেওয়া নম্বর এখনো active থাকলে সেটাই রাখি, না হলে প্রথমটা\n    var selected = list.filter(function (a) { return a.id === selectedAccountId; })[0] || list[0];\n    selectedAccountId = selected.id;\n    setNumberText(selected.accountNumber || '—');\n    if (nextBtn) nextBtn.disabled = false;\n\n    // একাধিক নম্বর থাকলেই কেবল বাছাইয়ের বাটন দেখাই\n    if (grid && list.length > 1) {\n      list.forEach(function (a, idx) {\n        var btn = document.createElement('div');\n        btn.className = 'channel-btn' + (a.id === selectedAccountId ? ' selected' : '');\n        btn.textContent = a.accountName || ('#' + (idx + 1) + ' ••' + String(a.accountNumber || '').slice(-3));\n        btn.addEventListener('click', function () {\n          selectedAccountId = a.id;\n          renderAccounts();\n        });\n        grid.appendChild(btn);\n      });\n    }\n  }\n\n  function selectMethod(method, type, el) {\n    current.method = method;\n    current.type = type || 'agent';\n    document.querySelectorAll('.method-tile').forEach(function (t) { t.classList.remove('selected'); });\n    el.classList.add('selected');\n    var label = METHOD_LABELS[method] || method;\n    var typeLabel = method === 'crypto' ? '' : (TYPE_LABELS[current.type] || '');\n    document.getElementById('methodLabelText').textContent = label;\n    document.getElementById('selectedMethodName').textContent = label;\n    var typeEl = document.getElementById('selectedTypeName');\n    if (typeEl) typeEl.textContent = typeLabel;\n    // এজেন্ট নাম্বারে Cash Out, পার্সোনাল (আর ক্রিপ্টো)-তে Send Money/পাঠান\n    var hintEl = document.getElementById('depSendHint');\n    if (hintEl) hintEl.textContent = hintEl.getAttribute(method === 'crypto' ? 'data-personal' : 'data-' + current.type) || hintEl.textContent;\n    document.getElementById('methodInput').value = method; // method was previously never sent in the POST body\n    selectedAccountId = null;\n    try { renderAccounts(); } catch (e) { /* UI silently skipped */ }\n  }\n\n  function refreshAccounts() {\n    fetch('/payment/deposit/methods', {\n      credentials: 'same-origin',\n      cache: 'no-store',\n      headers: { 'Accept': 'application/json' }\n    })\n      .then(function (r) { return r.ok ? r.json() : null; })\n      .then(function (d) {\n        if (d && d.success && Array.isArray(d.methods)) {\n          ACCOUNTS = d.methods;\n          renderAccounts();\n        }\n      })\n      .catch(function () { /* নেটওয়ার্ক ব্যর্থ হলে আগের তালিকাই থাকবে */ });\n  }\n\n  document.addEventListener('DOMContentLoaded', function(){\n    // ==================== প্রতিটা ফিচার আলাদাভাবে বাইন্ড করা হচ্ছে ====================\n    // আগে সব কটা হ্যান্ডলার একটাই try ছাড়া ব্লকে পরপর বাঁধা হতো — শুরুর দিকে\n    // renderChannels('nagad') বা যেকোনো একটা getElementById কল ব্যর্থ/থ্রো\n    // করলে (যেমন অপ্রত্যাশিত payment_channels ডেটা শেপ) পুরো\n    // DOMContentLoaded কলব্যাক থেমে যেত, ফলে নিচের method-tile, amount-btn,\n    // এবং depNextBtn — এই তিনটার কোনোটাই আর বাইন্ড হতো না। ইউজারের কাছে এটা\n    // দেখাত যেন পেমেন্ট মেথড ট্যাপ, অ্যামাউন্ট সিলেক্ট, আর Next বাটন —\n    // তিনটাই একসাথে \"কাজ করছে না\"। প্রতিটা ব্লক এখন নিজের try/catch-এ\n    // আলাদা, তাই একটা ব্যর্থ হলেও বাকিগুলো ঠিকই কাজ করবে।\n    try { renderAccounts(); } catch (e) { console.error('renderAccounts init error:', e); }\n    try {\n      setInterval(refreshAccounts, REFRESH_MS);\n      document.addEventListener('visibilitychange', function () { if (!document.hidden) refreshAccounts(); });\n      window.addEventListener('focus', refreshAccounts);\n    } catch (e) { console.error('refresh bind error:', e); }\n\n    try {\n      document.querySelectorAll('.method-icon img').forEach(function(img){\n        var ok = function(){ img.parentNode.classList.add('has-logo'); };\n        if (img.complete && img.naturalWidth > 0) ok();\n        else img.addEventListener('load', ok);\n      });\n    } catch (e) { console.error('logo init error:', e); }\n\n    try {\n      document.querySelectorAll('.method-tile').forEach(function(tile){\n        tile.addEventListener('click', function(){\n          selectMethod(tile.getAttribute('data-method'), tile.getAttribute('data-type'), tile);\n        });\n      });\n    } catch (e) { console.error('method-tile bind error:', e); }\n\n    try {\n      document.querySelectorAll('input[name=\"want_bonus_choice\"]').forEach(function(radio){\n        radio.addEventListener('click', function(){\n          document.getElementById('wantBonusHidden').value = radio.value === 'bonus' ? 'yes' : 'no';\n        });\n      });\n    } catch (e) { console.error('bonus radio bind error:', e); }\n\n    try {\n      document.querySelectorAll('.amount-btn').forEach(function(b){\n        b.addEventListener('click', function(){\n          document.getElementById('amountInput').value = b.getAttribute('data-amt');\n          document.querySelectorAll('.amount-btn').forEach(function(x){ x.classList.remove('selected'); });\n          b.classList.add('selected');\n        });\n      });\n    } catch (e) { console.error('amount-btn bind error:', e); }\n\n    try {\n      var nextBtn = document.getElementById('depNextBtn');\n      if (nextBtn) nextBtn.addEventListener('click', function(){\n        var amt = document.getElementById('amountInput').value;\n        if (!amt || amt < ";
            out += &(esc(&json!(num_str(min_dep))));
            out += ") { if (window.Bet420UI) window.Bet420UI.notify(";
            out += &(js_json(&json!(js_replace(&tval_undef(table,"dp_min_amount_alert"),"{value}",&string_of(l.get("minDeposit"))))).replace('<', "\\u003c"));
            out += ", 'error', 5000); return; }\n        document.getElementById('step1').style.display = 'none';\n        document.getElementById('step2').style.display = 'block';\n        window.scrollTo(0,0);\n      });\n    } catch (e) { console.error('next-btn bind error:', e); }\n\n    try {\n      var backBtn = document.getElementById('depBackBtn');\n      if (backBtn) backBtn.addEventListener('click', function(){\n        document.getElementById('step1').style.display = 'block';\n        document.getElementById('step2').style.display = 'none';\n      });\n    } catch (e) { console.error('back-btn bind error:', e); }\n\n    try {\n      var copyBtn = document.getElementById('depCopyBtn');\n      if (copyBtn) copyBtn.addEventListener('click', function(){\n        var num = document.getElementById('displayNumber').textContent;\n        navigator.clipboard.writeText(num).then(function(){ if (window.Bet420UI) window.Bet420UI.notify(";
            out += &(js_json(&json!(tval_undef(table,"dp_number_copied"))).replace('<', "\\u003c"));
            out += " + num, 'success'); });\n      });\n    } catch (e) { console.error('copy-btn bind error:', e); }\n  });\n</script>\n\n";
            out += &(inc(root,l,lang,stamp,"bottom-nav",json!({})));
            out += "\n</body></html>\n";
        }
        _ => {}
    }
    out
}

}