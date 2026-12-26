//! ইউজারকে দেখানো লেখা: locales/bn.json ও en.json (utils/i18n.js)। ফাইল বদলালে নিজে থেকে আবার পড়ে।
use serde_json::{Map, Value};
use std::fmt::Display;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

pub struct Texts(Map<String, Value>, String);
impl Texts {
    /// ফাইল বদলালে বদলায়
    pub fn stamp(&self) -> String {
        self.1.clone()
    }
    pub fn all(&self) -> &Map<String, Value> {
        &self.0
    }
    /// না থাকলে নামটাই
    pub fn get(&self, key: &str) -> String {
        self.0.get(key).and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or(key).to_string()
    }
    pub fn with(&self, key: &str, value: impl Display) -> String {
        self.get(key).replacen("{value}", &value.to_string(), 1)
    }
}

type Loaded = Option<(SystemTime, Arc<Texts>)>;
pub struct Languages {
    dir: PathBuf,
    /// [বাংলা, ইংরেজি]
    loaded: Mutex<[Loaded; 2]>,
}
impl Languages {
    pub fn new(root: &std::path::Path) -> Languages {
        Languages { dir: root.join("locales"), loaded: Mutex::default() }
    }
    pub fn get(&self, english: bool) -> Option<Arc<Texts>> {
        let file = self.dir.join(if english { "en.json" } else { "bn.json" });
        let changed = std::fs::metadata(&file).and_then(|m| m.modified()).ok()?;
        let slot = &mut self.loaded.lock().ok()?[usize::from(english)];
        if let Some((at, t)) = slot.as_ref().filter(|(at, _)| *at == changed) {
            let _ = at;
            return Some(t.clone());
        }
        let Value::Object(map) = serde_json::from_slice(&std::fs::read(&file).ok()?).ok()? else { return None };
        let t = Arc::new(Texts(map, format!("{changed:?}")));
        *slot = Some((changed, t.clone()));
        Some(t)
    }
}
