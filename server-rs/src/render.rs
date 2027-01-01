//! পাতা বানানো: পাঠানো তথ্যের সাথে ভাষা, মেনু ও অনুমতি জুড়ে partials.rs-এর Rust কোডে দেয়।
use crate::partials;
use serde_json::{json, Map, Number, Value};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use tokio::sync::oneshot;

struct Job {
    view: &'static str,
    data: Value,
    english: bool,
    /// ভাষার ফাইলের সংস্করণ
    stamp: String,
    done: oneshot::Sender<Option<String>>,
}

pub struct Renderer {
    workers: Vec<mpsc::Sender<Job>>,
    next: AtomicUsize,
}

impl Renderer {
    pub fn new(root: &Path, production: bool) -> Renderer {
        let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        let count = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(2, 4);
        let workers = (0..count)
            .map(|_| {
                let (tx, rx) = mpsc::channel::<Job>();
                let root = root.clone();
                let _ = std::thread::Builder::new().name("page".into()).stack_size(8 * 1024 * 1024).spawn(move || work(&root, production, &rx));
                tx
            })
            .collect();
        Renderer { workers, next: AtomicUsize::new(0) }
    }

    pub async fn page(&self, view: &'static str, data: Value, english: bool, stamp: String) -> Option<String> {
        let (done, wait) = oneshot::channel();
        let i = self.next.fetch_add(1, Ordering::Relaxed) % self.workers.len();
        self.workers[i].send(Job { view, data, english, stamp, done }).ok()?;
        wait.await.ok()?
    }
}

/// `$clean`: { তালিকা: ঘর } — ওই ঘরের গোপন মান Rust-এই ঢাকা হয় (আগে views/_lib/redactSecrets.js)।
fn clean(data: Value) -> Value {
    let Value::Object(mut out) = data else { return data };
    if let Some(flags) = out.remove("$features") { out.insert("features".into(), crate::features::enabled_map(&flags)); }
    if out.remove("$rules").is_some() { out.insert("numberRules".into(), number_rules()); }
    if out.remove("$runners").is_some() {
        let m = out.get("match").cloned().unwrap_or(Value::Null);
        if let Some(markets) = out.get_mut("markets").and_then(Value::as_array_mut) {
            for market in markets { let r = runners(market, &m); market["runners"] = r; }
        }
    }
    if let Some(rows) = out.remove("$flags") { let (flags, groups) = crate::features::flag_groups(&rows); out.insert("flags".into(), flags); out.insert("groups".into(), groups); }
    let Some(spec) = out.remove("$clean") else { return out.into() };
    let Some(spec) = spec.as_object() else { return out.into() };
    for (list, key) in spec {
        let Some(key) = key.as_str() else { continue };
        if let Some(rows) = out.get_mut(list).and_then(Value::as_array_mut) {
            for row in rows {
                if let Some(cell) = row.get_mut(key) {
                    *cell = match cell.as_str() {
                        Some(s) => crate::redact::text(s).into(),
                        None => crate::redact::details(cell),
                    };
                }
            }
        }
    }
    out.into()
}

fn number_rules() -> Value {
    json!({"SETTING_RULES":{
      "min_bet":{"min":1,"max":10000000,"decimals":2},"max_bet":{"min":1,"max":10000000,"decimals":2},
      "max_win":{"min":1,"max":1000000000,"decimals":0},"min_deposit":{"min":1,"max":10000000,"decimals":2},
      "max_deposit":{"min":100,"max":10000000,"decimals":0},"min_withdraw":{"min":1,"max":10000000,"decimals":2},
      "max_daily_bets":{"min":0,"max":100000,"decimals":0},"deposit_commission_percent":{"min":0,"max":100,"decimals":2},
      "withdraw_commission_percent":{"min":0,"max":100,"decimals":2},"max_login_attempts":{"min":1,"max":100,"decimals":0}},
     "SETTING_DEFAULTS":{"min_bet":"10","max_bet":"50000","max_win":"1000000","min_deposit":"100","max_deposit":"500000","min_withdraw":"200"}})
}
/// market runner তালিকা (আগে page.js runners)
fn runners(m: &Value, mtch: &Value) -> Value {
    let odds = &m["odds"];
    if odds.is_number() || odds.is_string() {
        return json!([{"key":"","label":m["name"],"odd":odds}]);
    }
    let a = mtch["team_a"].as_str().filter(|x| !x.is_empty()).unwrap_or("Team A");
    let b = mtch["team_b"].as_str().filter(|x| !x.is_empty()).unwrap_or("Team B");
    let ty = m["type"].as_str().unwrap_or("");
    let mut keys: Vec<String> = odds.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    if keys.is_empty() && ty == "bookmaker" { keys = vec!["0".into(), "1".into()]; }
    keys.iter().map(|key| {
        let label = match (ty, key.as_str()) {
            ("bookmaker" | "match_odds", "0") => a.to_string(),
            ("bookmaker" | "match_odds", "1") => b.to_string(),
            ("double_chance", "1x") => format!("{a} or Draw"),
            ("double_chance", "12") => format!("{a} or {b}"),
            ("double_chance", "x2") => format!("Draw or {b}"),
            ("player_h2h", k) if k.chars().all(|c| c.is_ascii_digit()) && !k.is_empty() =>
                format!("Player {}", k.parse::<i64>().unwrap_or(0) + 1),
            (_, "over") => "Over".into(), (_, "under") => "Under".into(), (_, "odd") => "Odd".into(),
            (_, "even") => "Even".into(), (_, "yes") => "Yes".into(), (_, "no") => "No".into(),
            (_, "draw") => "Draw".into(), _ => key.clone(),
        };
        json!({"key":key,"label":label,"odd":odds.get(key).cloned().unwrap_or(Value::Null)})
    }).collect::<Vec<_>>().into()
}

/// JavaScript-এর মতো সংখ্যা: 5.0 → 5, -0 → 0, 2^53-এর বড় পূর্ণ সংখ্যা কাছাকাছি মানে
fn number(n: &Number) -> Value {
    const SAFE: f64 = 9_007_199_254_740_992.0;
    let Some(f) = n.as_f64() else { return n.clone().into() };
    if (n.is_i64() || n.is_u64()) && f.abs() < SAFE {
        return n.clone().into();
    }
    if f == 0.0 {
        return 0.into();
    }
    match f {
        _ if f.fract() != 0.0 => n.clone().into(),
        f if f.abs() < i64::MAX as f64 => (f as i64).into(),
        f if f > 0.0 && f < u64::MAX as f64 => (f as u64).into(),
        _ => f.into(),
    }
}
/// তারিখ `{"$d": মিলিসেকেন্ড}` → "2026-01-02T03:04:05.000Z", সংখ্যার মতো চাবি আগে (JavaScript-এর নিয়ম)
fn plain(v: Value) -> Value {
    match v {
        Value::Number(n) => number(&n),
        Value::Array(a) => a.into_iter().map(plain).collect(),
        Value::Object(o) => {
            if let Some(d) = o.get("$d") {
                return match d { Value::Null => Some(0), d => d.as_f64().map(|ms| ms.trunc() as i64) }.map_or(Value::Null, |ms| crate::partials::iso_time(&json!(ms)).into());
            }
            let index = |k: &str| k.parse::<u32>().ok().filter(|n| *n != u32::MAX && n.to_string() == k);
            let (mut first, rest): (Vec<_>, Vec<_>) = o.into_iter().map(|(k, v)| (k, plain(v))).partition(|(k, _)| index(k).is_some());
            first.sort_by_key(|(k, _)| index(k));
            Value::Object(first.into_iter().chain(rest).collect())
        }
        v => v,
    }
}

/// পাতা যা যা দেখে: ভাষার `rm_` লেখা, মেনু, অনুমতি আর পাঠানো তথ্য
fn locals(root: &Path, name: &str, data: Value, lang: &str, stamp: &str) -> Value {
    let table = partials::locale(root, lang, stamp);
    let some = |prefix: &str| -> Value { table.as_object().into_iter().flatten().filter(|(k, _)| k.starts_with(prefix)).map(|(k, v)| (k.clone(), v.clone())).collect::<Map<_, _>>().into() };
    let mut l = Map::new();
    l.insert("rmLabels".into(), some("rm_"));
    l.insert("lang".into(), lang.into());
    if let Value::Object(o) = plain(data) { l.extend(o); }
    let admin = l.shift_remove("$admin").filter(Value::is_object);
    let boss = admin.as_ref().is_some_and(|a| a["boss"].as_bool() == Some(true));
    let can = |key: &str| admin.as_ref().is_none_or(|a| boss || a["permissions"][key].as_bool() == Some(true));
    let menu = admin.as_ref().map(|a| Menu::new(root, a, boss, lang, stamp));
    if let Some(m) = &menu {
        l.insert("adminJsLabels".into(), some("ajs_"));
        l.insert("adminNav".into(), m.nav.clone());
        l.insert("adminFullPath".into(), m.path.clone().into());
        l.insert("adminIsSuperAdmin".into(), boss.into());
    }
    l.insert("__canHealth".into(), can("system_diagnostics_view").into());
    if let Some((active, close, cans)) = partials::menu_of(name) {
        let active = if name == "payment-admin" && l.get("tab").and_then(Value::as_str) == Some("withdraw") { "payments-withdraw" } else { active };
        let at = |active: Value| menu.as_ref().map_or(Value::Null, |m| m.place(&active));
        l.insert("__palette".into(), menu.as_ref().map_or(Value::Null, |m| m.palette(&can)));
        l.insert("__resolved".into(), at(active.into()));
        if close {
            let own = l.get("active").cloned().unwrap_or(Value::Null);
            l.insert("__resolvedClose".into(), at(own));
        }
        if !cans.is_empty() {
            l.insert("__can".into(), cans.iter().map(|k| (k.to_string(), can(k).into())).collect::<Map<_, _>>().into());
        }
    }
    l.into()
}

/// অ্যাডমিনের মেনু: কাঠামো admin_nav.rs-এ, লেখা এখানে বসে
struct Menu {
    nav: Value,
    path: String,
    query: Value,
    permissions: Value,
    boss: bool,
    own: std::sync::Arc<Value>,
    bn: std::sync::Arc<Value>,
    en: std::sync::Arc<Value>,
}
fn nav(op: &str, args: Value) -> Value {
    crate::admin_nav::call(&json!({ "op": op, "args": args }))
}
/// লেখা না থাকলে চাবিটাই
fn word(table: &Value, key: &Value) -> Value {
    key.as_str().map_or(Value::Null, |k| table.get(k).and_then(Value::as_str).filter(|v| !v.is_empty()).unwrap_or(k).into())
}
impl Menu {
    fn new(root: &Path, admin: &Value, boss: bool, lang: &str, stamp: &str) -> Menu {
        let path = admin["path"].as_str().unwrap_or("").trim_end_matches('/');
        let permissions = if admin["permissions"].is_object() { admin["permissions"].clone() } else { json!({}) };
        let query = if admin["query"].is_object() { admin["query"].clone() } else { json!({}) };
        let table = |lang| partials::locale(root, lang, stamp);
        Menu { nav: nav("navFor", json!([boss, permissions])), path: if path.is_empty() { "/" } else { path }.into(), query, permissions, boss, own: table(lang), bn: table("bn"), en: table("en") }
    }
    /// এই পাতা মেনুর কোথায়: ট্যাব, উপরের পথ, নাম, বর্ণনা
    fn place(&self, active: &Value) -> Value {
        let t = |k: &Value| word(&self.own, k);
        let active = if active.as_str() == Some("") { &Value::Null } else { active };
        let cur = nav("resolve", json!([self.nav, self.path, self.query, active]));
        let tabs: Vec<Value> = nav("tabsFor", json!([cur])).as_array().into_iter().flatten()
            .map(|tb| json!({ "href": tb["href"], "label": if tb["labelKey"].is_string() { t(&tb["labelKey"]) } else { tb["label"].clone() }, "icon": tb["icon"], "active": tb["active"], "badge": tb["badge"] })).collect();
        let (mut crumbs, mut title, mut desc) = (Vec::new(), Value::Null, Value::Null);
        if cur.is_object() {
            let tab = !cur["tab"].is_null();
            crumbs.push(json!({ "label": t(&cur["group"]["labelKey"]) }));
            if tab || cur["group"]["items"].as_array().is_some_and(|i| i.len() > 1) {
                let href = Some(cur["item"]["href"].clone()).filter(|h| h.as_str().is_some_and(|h| !h.is_empty())).unwrap_or_else(|| nav("hrefOf", json!([cur["item"]])));
                crumbs.push(json!({ "label": t(&cur["item"]["labelKey"]), "href": href }));
            }
            if tab { crumbs.push(json!({ "label": t(&cur["tab"]["labelKey"]) })); }
            title = t(&cur["item"]["labelKey"]);
            desc = t(&cur["item"]["descKey"]);
        }
        json!({ "current": cur, "tabs": tabs, "breadcrumb": crumbs, "title": title, "desc": desc })
    }
    /// খোঁজার তালিকা
    fn palette(&self, can: &dyn Fn(&str) -> bool) -> Value {
        let t = |k: &Value| word(&self.own, k);
        let both = |keys: &[Value]| keys.iter().flat_map(|k| [word(&self.bn, k), word(&self.en, k)]).map(|w| w.as_str().unwrap_or("").to_string()).collect::<Vec<_>>().join(" ").to_lowercase();
        let items: Vec<Value> = nav("paletteIndex", json!([self.nav])).as_array().into_iter().flatten().map(|e| {
            let named = |key: &str, plain: &str| if e[key].is_string() { t(&e[key]) } else { e[plain].clone() };
            json!({ "kind": e["kind"], "href": e["href"], "label": named("labelKey", "label"), "group": named("groupKey", "group"), "icon": e["icon"], "words": both(e["wordKeys"].as_array().map_or(&[], Vec::as_slice)) })
        }).collect();
        let actions: Vec<Value> = nav("quickActionsFor", json!([self.boss, self.permissions])).as_array().into_iter().flatten().map(|a| {
            json!({ "id": a["id"], "type": a["type"], "href": a["href"], "icon": a["icon"], "danger": a["danger"].as_bool() == Some(true), "label": t(&a["labelKey"]), "words": both(std::slice::from_ref(&a["labelKey"])), "confirm": t(&a["confirmKey"]) })
        }).collect();
        json!({ "items": items, "actions": actions, "canSearchUsers": can("users_view"), "canSearchTx": can("payments_view") || can("reports_view") })
    }
}

/// নিজেদের JS ও CSS-এর ঠিকানায় ডিপ্লয়ের চিহ্ন: `<script src="/js/a.js"` → `/js/a.js?v=…`
fn stamped(html: &str, version: &str) -> String {
    let version = partials::encode_uri(version);
    let mut out = String::with_capacity(html.len() + 2048);
    let mut from = 0;
    for (at, _) in html.match_indices('<') {
        if at < from || !["<script", "<link"].iter().any(|t| html[at..].starts_with(t) && !html[at + t.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_')) {
            continue;
        }
        let end = html[at..].find('>').map_or(html.len(), |e| at + e);
        if let Some(close) = own_file(&html[at..end]).map(|n| at + n) {
            out.push_str(&html[from..close]);
            out.push_str("?v=");
            out.push_str(&version);
            from = close;
        }
    }
    out.push_str(&html[from..]);
    out
}
/// ট্যাগের ভেতরে src বা href-এ নিজেদের .js বা .css থাকলে তার শেষের উদ্ধৃতির জায়গা
fn own_file(tag: &str) -> Option<usize> {
    tag.match_indices("=\"").find_map(|(i, _)| {
        let name = ["src", "href"].iter().find(|n| tag[..i].ends_with(**n))?;
        let free = !tag[..i - name.len()].ends_with(|c: char| c.is_alphanumeric() || c == '_');
        let value = &tag[i + 2..];
        let value = &value[..value.find('"')?];
        let inner = value.strip_prefix("/js/").or_else(|| value.strip_prefix("/css/"))?;
        let stem = inner.strip_suffix(".js").or_else(|| inner.strip_suffix(".css"))?;
        (free && !stem.is_empty() && !value.contains('?')).then_some(i + 2 + value.len())
    })
}

fn build(root: &Path, job: &mut Job) -> Option<String> {
    let name = partials::name_of(job.view)?;
    let lang = if job.english { "en" } else { "bn" };
    let l = locals(root, name, clean(std::mem::take(&mut job.data)), lang, &job.stamp);
    let own = l["lang"].as_str().filter(|l| !l.is_empty()).unwrap_or("bn");
    let version = l["assetVersion"].as_str().unwrap_or("undefined");
    Some(stamped(&partials::render_value(root, name, &l, own, &job.stamp), version))
}

fn work(root: &Path, production: bool, jobs: &mpsc::Receiver<Job>) {
    // STRIP_HTML_COMMENTS: production-এ HTML comment পাঠানো হয় না
    let strip = std::env::var("STRIP_HTML_COMMENTS").ok().filter(|v| !v.is_empty()).map_or(production, |v| v == "true");
    while let Ok(mut job) = jobs.recv() {
        // একটা পাতা ভাঙলে শুধু সেটাই ব্যর্থ হয়, পরেরগুলো চলে
        let html = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| build(root, &mut job))).ok().flatten();
        if html.is_none() {
            eprintln!("[page] {}: পাতা বানানো যায়নি", job.view);
        }
        let _ = job.done.send(html.map(|h| if strip { strip_html_comments(&h) } else { h }));
    }
}

/// HTML comment সরায়; script/style/textarea/pre ব্লক ও conditional comment রাখে।
fn strip_html_comments(html: &str) -> String {
    if !html.contains("<!--") {
        return html.to_string();
    }
    let lower = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len());
    let mut i = 0;
    // প্রতিটার পরের জায়গা মনে থাকে, পেরিয়ে গেলে তবেই আবার খোঁজা
    const MARKS: [&str; 5] = ["<!--", "<script", "<style", "<textarea", "<pre"];
    let mut next = MARKS.map(|m| lower.find(m));
    while i < html.len() {
        let rest = &lower[i..];
        for (n, m) in next.iter_mut().zip(MARKS) {
            if n.is_some_and(|p| p < i) {
                *n = rest.find(m).map(|p| i + p);
            }
        }
        let comment = next[0].map(|p| p - i);
        let protected = next.iter().zip(MARKS).skip(1).filter_map(|(n, m)| n.map(|p| (p - i, m))).min_by_key(|(p, _)| *p);
        match (comment, protected) {
            (None, _) => {
                out.push_str(&html[i..]);
                break;
            }
            (Some(c), Some((p, tag))) if p < c => {
                let close = format!("</{}", &tag[1..]);
                match rest[p..].find(&close).and_then(|e| rest[p + e..].find('>').map(|g| p + e + g + 1)) {
                    Some(end) => {
                        out.push_str(&html[i..i + end]);
                        i += end;
                    }
                    None => {
                        out.push_str(&html[i..]);
                        break;
                    }
                }
            }
            (Some(c), _) => {
                out.push_str(&html[i..i + c]);
                match rest[c + 4..].find("-->") {
                    Some(e) => {
                        let token = &html[i + c..i + c + 4 + e + 3];
                        let t = token.to_ascii_lowercase();
                        let conditional = t.starts_with("<!--<!") || ["<!--[if", "<!-- [if", "<!--[endif", "<!-- [endif"].iter().any(|p| t.starts_with(p));
                        if conditional {
                            out.push_str(token);
                        }
                        i += c + 4 + e + 3;
                    }
                    None => {
                        out.push_str(&html[i + c..]);
                        break;
                    }
                }
            }
        }
    }
    // nested comment থেকে তৈরি হওয়া comment-ও সরাতে আবার
    if out.contains("<!--") && out != html {
        strip_html_comments(&out)
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_comments() {
        assert_eq!(strip_html_comments("a<!--x-->b<script><!--y--></script>c"), "ab<script><!--y--></script>c");
        assert_eq!(strip_html_comments("<!--[if IE]>x<![endif]-->"), "<!--[if IE]>x<![endif]-->");
        assert_eq!(strip_html_comments("<!--a<!--b-->c-->"), "c-->");
        assert_eq!(strip_html_comments("<pre><!--x--></pre>"), "<pre><!--x--></pre>");
    }

    #[test]
    fn cleans_secrets_in_rust() {
        let data = json!({"logs":[{"details":"token=abc123 ok"},{"details":{"password":"x","n":1}},{"details":null}],"$clean":{"logs":"details"}});
        assert_eq!(clean(data), json!({"logs":[{"details":"token=[REDACTED] ok"},{"details":{"password":"[REDACTED]","n":1}},{"details":null}]}));
        assert_eq!(clean(json!({"a":1})), json!({"a":1}));
    }

    #[test]
    fn runners_and_rules_in_rust() {
        let d = clean(json!({"match":{"team_a":"A","team_b":"B"},"markets":[{"type":"double_chance","odds":{"1x":1.5,"x2":2}}],"$runners":true,"$rules":true}));
        assert_eq!(d["markets"][0]["runners"][0]["label"], json!("A or Draw"));
        assert_eq!(d["numberRules"]["SETTING_DEFAULTS"]["min_bet"], json!("10"));
    }

    fn root() -> &'static Path { Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap() }

    #[tokio::test]
    async fn every_part_answers() {
        let r = Renderer::new(root(), false);
        let html = r.page("partials/flash", json!({"success":["hi"],"lang":"bn"}), false, "1".into()).await.unwrap();
        assert!(html.contains("alert-success") && html.contains("hi"));
        let html = r.page("admin/partials/ui/badge", json!({"badgeStatus":"pending","lang":"bn"}), false, "1".into()).await.unwrap();
        assert!(html.contains("ui-badge--warning"));
        assert!(r.page("admin/নেই", json!({}), false, "1".into()).await.is_none());
    }
    #[test]
    fn like_javascript() {
        let v = plain(json!({"b":1.0,"10":"x","2":{"$d":1767323045000i64},"n":-0.0,"big":9007199254740993i64,"half":0.5,"when":[{"$d":null}]}));
        assert_eq!(v.to_string(), r#"{"2":"2026-01-02T03:04:05.000Z","10":"x","b":1,"n":0,"big":9007199254740992,"half":0.5,"when":["1970-01-01T00:00:00.000Z"]}"#);
    }
    #[test]
    fn stamps_own_files_only() {
        let html = r#"<script nonce="n" src="/js/a.js"></script><link rel="x" href="/css/b.css"><script src="https://x/js/a.js"></script><a href="/js/a.js">"#;
        let odd = r#"<script data-src="/js/a.js"></script><linked href="/css/b.css"><link href="/css/.css"><link href="/css/c.css?x"><script defer src="/js/v/d.js" id="q">"#;
        assert_eq!(stamped(odd, "1"), odd.replace("data-src=\"/js/a.js", "data-src=\"/js/a.js?v=1").replace("d.js", "d.js?v=1"));
        assert_eq!(stamped(html, "v 1"), r#"<script nonce="n" src="/js/a.js?v=v%201"></script><link rel="x" href="/css/b.css?v=v%201"><script src="https://x/js/a.js"></script><a href="/js/a.js">"#);
    }
    #[test]
    fn menu_follows_permissions() {
        let of = |boss: bool, p: Value| locals(root(), "admin-users", json!({"$admin":{"boss":boss,"permissions":p,"path":"/admin/users/","query":{}}}), "en", "1");
        let low = of(false, json!({"users_view":true}));
        assert_eq!((&low["adminFullPath"], &low["__can"]["users_ban"], &low["__canHealth"]), (&json!("/admin/users"), &json!(false), &json!(false)));
        assert!(low["$admin"].is_null() && !low["__resolved"]["title"].is_null() && low["__palette"]["canSearchTx"] == json!(false));
        assert!(of(true, json!({}))["adminNav"].as_array().unwrap().len() > low["adminNav"].as_array().unwrap().len());
        assert!(locals(root(), "admin-users", json!({}), "en", "1")["__palette"].is_null());
    }
}
