//! ব্রাউজারে যে ঘরগুলো যেতে পারে শুধু সেগুলো (services/responseGuard.js); তালিকা config/responseSchemas.json-এ।
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

static LISTS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../config/responseSchemas.json")).unwrap_or_default());

#[derive(Default)]
struct Tree(HashMap<String, Tree>);
fn tree(kind: &str, key: &str) -> Arc<Tree> {
    static KEPT: LazyLock<Mutex<HashMap<String, Arc<Tree>>>> = LazyLock::new(Mutex::default);
    let id = format!("{kind} {key}");
    if let Some(t) = KEPT.lock().ok().and_then(|k| k.get(&id).cloned()) {
        return t;
    }
    let mut root = Tree::default();
    let common = if kind == "routes" { LISTS["common"].as_array() } else { None };
    for p in common.into_iter().chain(LISTS[kind][key].as_array()).flatten().filter_map(Value::as_str) {
        p.replace("[]", ".[]").split('.').filter(|p| !p.is_empty()).fold(&mut root, |t, part| t.0.entry(part.into()).or_default());
    }
    let t = Arc::new(root);
    if let Ok(mut k) = KEPT.lock() {
        k.insert(id, t.clone());
    }
    t
}
fn prune(v: &mut Value, t: &Tree) {
    if t.0.contains_key("**") {
        return;
    }
    match v {
        Value::Array(a) => match t.0.get("[]") {
            Some(t) => a.iter_mut().for_each(|v| prune(v, t)),
            None => a.clear(),
        },
        // তারিখ একটা মান
        Value::Object(m) if m.len() == 1 && m.contains_key("$d") => {}
        Value::Object(m) => {
            m.retain(|k, _| t.0.contains_key(k) || t.0.contains_key("*"));
            for (k, v) in m {
                if let Some(t) = t.0.get(k).or_else(|| t.0.get("*")) {
                    prune(v, t);
                }
            }
        }
        _ => {}
    }
}
/// key: "GET /api/x" (kind = routes) বা সকেটের ঘটনার নাম (kind = events)
pub fn only(kind: &str, key: &str, v: &mut Value) {
    prune(v, &tree(kind, key));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn keeps_only_listed() {
        let mut v = json!({ "success": true, "main": 5, "walletMode": "single", "transfer": { "amount": 1, "raw": 2 } });
        only("routes", "GET /api/live-casino/balance", &mut v);
        assert_eq!(v, json!({ "success": true, "main": 5, "transfer": { "amount": 1 } }));
        let mut v = json!({ "ok": true, "x": 1 });
        only("routes", "GET /nowhere", &mut v);
        assert_eq!(v, json!({ "ok": true }));
    }
}
