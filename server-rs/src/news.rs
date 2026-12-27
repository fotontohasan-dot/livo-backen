//! পেছনের কাজ থেকে মালিককে জানানো: Telegram এখান থেকেই (wire.rs), নিরাপত্তার খাতা ভেতরের Node-এ।
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::db::Db;
use crate::proxy::Node;

static NODE: OnceLock<(Arc<Node>, String)> = OnceLock::new();
static POOL: OnceLock<Arc<Db>> = OnceLock::new();
pub fn start(node: Arc<Node>, token: &str, pool: Option<Arc<Db>>) {
    NODE.set((node, token.into())).ok();
    if let Some(p) = pool {
        POOL.set(p).ok();
    }
}
pub fn tell(what: Value) {
    if let Some((node, token)) = NODE.get() {
        node.told(token, what);
    }
}
/// নোটিফিকেশনের সারি খোলা পাতায় সাথে সাথে দেখানো
pub fn notice(id: i32) {
    if let (true, Some(db)) = (crate::hub::on(), POOL.get()) {
        let db = db.clone();
        tokio::spawn(async move { crate::hub::notice(&db, id).await });
        return;
    }
    tell(json!({ "kind": "edited", "what": "admin", "jobs": [["notice", id]] }));
}
/// গেমের সমস্যা; একই সমস্যা বারবার যায় না
pub fn game(kind: &str, provider: &str, details: Value) {
    if let Some(db) = POOL.get() {
        crate::wire::game(db, kind, provider, details);
    }
}
/// টাকার হিসাবে গরমিল; প্রতিটা লেনদেন আলাদা বার্তা
pub fn mismatch(key: &str, provider: &str, details: Value) {
    eprintln!("{}", serde_json::json!({ "svc": provider, "alert": "money_mismatch", "key": key, "details": details }));
    if let Some(db) = POOL.get() {
        crate::wire::game_as(db, "money_mismatch", provider, details, format!("mm:{key}"));
    }
}
/// একই key ১০ মিনিটে একবার
pub fn owner(front: &str, key: &str, text: &str) {
    static LAST: LazyLock<Mutex<HashMap<String, Instant>>> = LazyLock::new(Mutex::default);
    let key = format!("{front}:{key}");
    {
        let Ok(mut last) = LAST.lock() else { return };
        if last.get(&key).is_some_and(|at| at.elapsed() < Duration::from_secs(600)) {
            return;
        }
        last.insert(key, Instant::now());
    }
    eprintln!("🚨 [{front}] {text}");
    if let Some(db) = POOL.get() {
        crate::wire::post(db, "", format!("🚨 {front}: {text}"), true);
    }
}
/// সীমা পেরোনো, খাতার জন্য
pub fn limited(path: &str, method: &str, name: &str, ip: &str, user: i32, agent: &str) {
    tell(json!({ "kind": "edited", "what": "limited", "path": path, "method": method, "limiter": name, "ip": ip, "user": user, "agent": agent }));
}
