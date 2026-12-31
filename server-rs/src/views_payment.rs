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
