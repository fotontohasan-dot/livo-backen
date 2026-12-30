//! EJS পাতা বানানো। টেমপ্লেট (views/*.ejs) আগের মতোই থাকে; ভেতরের ছোট JavaScript QuickJS-এ চলে, Node লাগে না।
//! সেখান থেকে শুধু views/, locales/ আর allowed-এর তিনটা ফাইল পড়া যায়।
use rquickjs::{CatchResultExt, Context, Function, Runtime};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tokio::sync::oneshot;

/// একটা পাতায় এর বেশি সময় লাগলে থামিয়ে দেওয়া হয়
const LONGEST: Duration = Duration::from_secs(2);
const MEMORY: usize = 256 * 1024 * 1024;

struct Job {
    view: &'static str,
    data: String,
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
    /// production না হলে টেমপ্লেট বদলালে প্রতিবার নতুন করে পড়ে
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

    pub async fn page(&self, view: &'static str, data: &Value, english: bool, stamp: String) -> Option<String> {
        let (done, wait) = oneshot::channel();
        let i = self.next.fetch_add(1, Ordering::Relaxed) % self.workers.len();
        self.workers[i].send(Job { view, data: clean(data).to_string(), english, stamp, done }).ok()?;
        wait.await.ok()?
    }
}

/// `$clean`: { তালিকা: ঘর } — ওই ঘরের গোপন মান Rust-এই ঢাকা হয় (আগে views/_lib/redactSecrets.js)।
fn clean(data: &Value) -> Value {
    let Some(map) = data.as_object() else { return data.clone() };
    let mut out = map.clone();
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
    serde_json::json!({"SETTING_RULES":{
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
        return serde_json::json!([{"key":"","label":m["name"],"odd":odds}]);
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
        serde_json::json!({"key":key,"label":label,"odd":odds.get(key).cloned().unwrap_or(Value::Null)})
    }).collect::<Vec<_>>().into()
}

/// শুধু এই জায়গার ফাইল
fn allowed(root: &Path, path: &str) -> Option<PathBuf> {
    let p = Path::new(path);
    let inside = ["views", "locales"].iter().any(|d| p.starts_with(root.join(d)));
    (inside && !path.contains("..")).then(|| p.to_path_buf())
}

fn work(root: &Path, production: bool, jobs: &mpsc::Receiver<Job>) {
    let started = std::rc::Rc::new(std::cell::Cell::new(Instant::now()));
    let ready = (|| -> Result<(Runtime, Context), String> {
        let text = |e: rquickjs::Error| e.to_string();
        let runtime = Runtime::new().map_err(text)?;
        runtime.set_memory_limit(MEMORY);
        runtime.set_max_stack_size(4 * 1024 * 1024);
        let clock = started.clone();
        runtime.set_interrupt_handler(Some(Box::new(move || clock.get().elapsed() > LONGEST)));
        let context = Context::full(&runtime).map_err(text)?;
        started.set(Instant::now() + Duration::from_secs(10));
        context.with(|ctx| -> Result<(), String> {
            let g = ctx.globals();
            let base = root.to_path_buf();
            let read = Function::new(ctx.clone(), move |p: String| -> rquickjs::Result<String> {
                if let Some(name) = crate::partials::name_for_path(&p) { return Ok(crate::partials::shim(name)); }
                allowed(&base, &p).and_then(|p| std::fs::read_to_string(p).ok()).ok_or_else(|| rquickjs::Error::new_from_js_message("path", "file", p))
            });
            let base = root.to_path_buf();
            let exists = Function::new(ctx.clone(), move |p: String| crate::partials::name_for_path(&p).is_some() || allowed(&base, &p).is_some_and(|p| p.is_file()));
            g.set("__read", read.map_err(text)?).map_err(text)?;
            g.set("__exists", exists.map_err(text)?).map_err(text)?;
            let number = Function::new(ctx.clone(), |v: String| serde_json::from_str::<Value>(&v).map_or_else(|_| "null".into(), |v| livo_core::money::parse_number(&v).to_string()));
            g.set("__number", number.map_err(text)?).map_err(text)?;
            let ui = Function::new(ctx.clone(), |v: String| serde_json::from_str::<Value>(&v).map_or_else(|_| "null".into(), |v| crate::admin_ui::call(&v).to_string()));
            g.set("__adminUi", ui.map_err(text)?).map_err(text)?;
            let nav = Function::new(ctx.clone(), |v: String| serde_json::from_str::<Value>(&v).map_or_else(|_| "null".into(), |v| crate::admin_nav::call(&v).to_string()));
            g.set("__adminNav", nav.map_err(text)?).map_err(text)?;
            let base = root.to_path_buf();
            let partial = Function::new(ctx.clone(), move |name: String, locals: String, lang: String, stamp: String| crate::partials::render(&base, &name, &locals, &lang, &stamp));
            g.set("__partial", partial.map_err(text)?).map_err(text)?;
            g.set("__ROOT", root.to_string_lossy().into_owned()).map_err(text)?;
            g.set("__EJS", include_str!("../js/ejs.cjs")).map_err(text)?;
            g.set("__EJS_UTILS", include_str!("../js/ejs-utils.cjs")).map_err(text)?;
            for source in [include_str!("../js/intl.js"), include_str!("../js/page.js")] {
                ctx.eval::<(), _>(source).catch(&ctx).map_err(|e| e.to_string())?;
            }
            Ok(())
        })?;
        Ok((runtime, context))
    })();
    let (_runtime, context) = match ready {
        Ok(r) => r,
        Err(e) => {
            eprintln!("[page] পাতা বানানোর ইঞ্জিন চালু হয়নি: {e}");
            return;
        }
    };
    // STRIP_HTML_COMMENTS: production-এ HTML comment পাঠানো হয় না
    let strip = std::env::var("STRIP_HTML_COMMENTS").ok().filter(|v| !v.is_empty()).map_or(production, |v| v == "true");
    while let Ok(job) = jobs.recv() {
        started.set(Instant::now());
        let html = context.with(|ctx| {
            let page: Function = ctx.globals().get("__page").ok()?;
            match page.call::<_, String>((job.view, job.data, if job.english { "en" } else { "bn" }, job.stamp, !production)).catch(&ctx) {
                Ok(html) => Some(html),
                Err(e) => {
                    eprintln!("[page] {}: {}", job.view, e.to_string().replace('\n', " ⏎ ").chars().take(900).collect::<String>());
                    None
                }
            }
        });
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
    while i < html.len() {
        let rest = &lower[i..];
        let comment = rest.find("<!--");
        let protected = ["<script", "<style", "<textarea", "<pre"].iter().filter_map(|t| rest.find(t).map(|p| (p, *t))).min_by_key(|(p, _)| *p);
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
        let data = serde_json::json!({"logs":[{"details":"token=abc123 ok"},{"details":{"password":"x","n":1}},{"details":null}],"$clean":{"logs":"details"}});
        assert_eq!(clean(&data), serde_json::json!({"logs":[{"details":"token=[REDACTED] ok"},{"details":{"password":"[REDACTED]","n":1}},{"details":null}]}));
        assert_eq!(clean(&serde_json::json!({"a":1})), serde_json::json!({"a":1}));
    }

    #[test]
    fn runners_and_rules_in_rust() {
        let d = clean(&serde_json::json!({"match":{"team_a":"A","team_b":"B"},"markets":[{"type":"double_chance","odds":{"1x":1.5,"x2":2}}],"$runners":true,"$rules":true}));
        assert_eq!(d["markets"][0]["runners"][0]["label"], serde_json::json!("A or Draw"));
        assert_eq!(d["numberRules"]["SETTING_DEFAULTS"]["min_bet"], serde_json::json!("10"));
    }

    #[tokio::test]
    async fn native_partial_through_ejs_include() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let r = Renderer::new(root, false);
        let html = r.page("partials/flash", &serde_json::json!({"success":["hi"],"lang":"bn"}), false, "1".into()).await.unwrap();
        assert!(html.contains("alert-success") && html.contains("hi"), "{html}");
        let html = r.page("admin/partials/ui/badge", &serde_json::json!({"badgeStatus":"pending","lang":"bn"}), false, "1".into()).await.unwrap();
        assert!(html.contains("ui-badge--warning"), "{html}");
    }
    #[test]
    fn stays_inside() {
        let root = Path::new("/app");
        assert!(allowed(root, "/app/views/a.ejs").is_some() && allowed(root, "/app/views/_lib/adminUi.js").is_some());
        for bad in ["/app/.env", "/app/views/../.env", "/etc/passwd", "/app/utils/money.js", "views/a.ejs"] {
            assert!(allowed(root, bad).is_none(), "{bad}");
        }
    }
}
