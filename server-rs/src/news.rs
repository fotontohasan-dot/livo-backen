//! পেছনের কাজ থেকে মালিককে জানানো। পাঠায় ভেতরের Node (services/telegramNotify.js, services/gameAlerts.js)।
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::proxy::Node;

static NODE: OnceLock<(Arc<Node>, String)> = OnceLock::new();
pub fn start(node: Arc<Node>, token: &str) {
    NODE.set((node, token.into())).ok();
}
fn tell(what: Value) {
    if let Some((node, token)) = NODE.get() {
        node.told(token, what);
    }
}
/// গেমের সমস্যা; একই সমস্যা বারবার যাওয়া Node আটকায়
pub fn game(kind: &str, provider: &str, details: Value) {
    tell(json!({ "kind": "edited", "what": "gamealert", "alert": kind, "provider": provider, "details": details }));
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
    tell(json!({ "kind": "edited", "what": "owner", "text": format!("🚨 {front}: {text}") }));
}
/// সীমা পেরোনো, খাতার জন্য
pub fn limited(path: &str, method: &str, name: &str, ip: &str, user: i32, agent: &str) {
    tell(json!({ "kind": "edited", "what": "limited", "path": path, "method": method, "limiter": name, "ip": ip, "user": user, "agent": agent }));
}
