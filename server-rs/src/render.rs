//! EJS পাতা বানানো। টেমপ্লেট (views/*.ejs) আগের মতোই থাকে; ভেতরের ছোট JavaScript QuickJS-এ চলে, Node লাগে না।
//! সেখান থেকে শুধু views/, locales/ আর allowed-এর তিনটা ফাইল পড়া যায়।
use rquickjs::{CatchResultExt, Context, Function, Runtime};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tokio::sync::oneshot;

/// একটা পাতায় এর বেশি সময় লাগলে থামিয়ে Node-এ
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
        self.workers[i].send(Job { view, data: data.to_string(), english, stamp, done }).ok()?;
        wait.await.ok()?
    }
}

/// শুধু এই জায়গার ফাইল
fn allowed(root: &Path, path: &str) -> Option<PathBuf> {
    let p = Path::new(path);
    let inside = ["views", "locales", "utils/adminUi.js", "utils/adminNav.js", "utils/redactSecrets.js", "utils/stripHtmlComments.js", "services/featureRegistry.js"].iter().any(|d| p.starts_with(root.join(d)));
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
                allowed(&base, &p).and_then(|p| std::fs::read_to_string(p).ok()).ok_or_else(|| rquickjs::Error::new_from_js_message("path", "file", p))
            });
            let base = root.to_path_buf();
            let exists = Function::new(ctx.clone(), move |p: String| allowed(&base, &p).is_some_and(|p| p.is_file()));
            g.set("__read", read.map_err(text)?).map_err(text)?;
            g.set("__exists", exists.map_err(text)?).map_err(text)?;
            // utils/numberRules.js parseNumber
            let number = Function::new(ctx.clone(), |v: String| serde_json::from_str::<Value>(&v).map_or_else(|_| "null".into(), |v| livo_core::money::parse_number(&v).to_string()));
            g.set("__number", number.map_err(text)?).map_err(text)?;
            g.set("__ROOT", root.to_string_lossy().into_owned()).map_err(text)?;
            // STRIP_HTML_COMMENTS (app.js)
            let strip = std::env::var("STRIP_HTML_COMMENTS").ok().filter(|v| !v.is_empty()).map_or(production, |v| v == "true");
            g.set("__STRIP", strip).map_err(text)?;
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
            eprintln!("[page] পাতা বানানোর ইঞ্জিন চালু হয়নি, সব পাতা Node দেবে: {e}");
            return;
        }
    };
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
        let _ = job.done.send(html);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_inside() {
        let root = Path::new("/app");
        assert!(allowed(root, "/app/views/a.ejs").is_some() && allowed(root, "/app/utils/adminUi.js").is_some());
        for bad in ["/app/.env", "/app/views/../.env", "/etc/passwd", "/app/utils/money.js", "views/a.ejs"] {
            assert!(allowed(root, bad).is_none(), "{bad}");
        }
    }
}
