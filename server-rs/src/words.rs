//! ভাষার লেখা বদলানো (locales/*.json) আর রোলের JSON ফাইল আনা (routes/admin.js, services/rbac.js importRoles)।
//! নিয়ম desk.rs-এর মতোই।
use livo_core::js;
use serde_json::{json, Map, Value};

use crate::admin::int;
use crate::desk::{some, Deed, Desk, Done};
use crate::panel::SUPER_ONLY;

const PAGE: &str = "/admin/localization";
/// রোলের ফাইল ও পুরো ভাষার ফাইল ছোট ফর্মের সীমায় ধরে না
pub const LARGEST: u32 = 3 * 1024 * 1024;
/// multer-এর fileSize
const FILE: usize = 2 * 1024 * 1024;

pub fn find(path: &str) -> Option<Deed> {
    let plain = |name| Some(Deed { name, permission: "settings_edit", ..Deed::default() });
    match path.strip_prefix("/admin/")? {
        "localization/create" => plain("word-add"),
        "localization/update" => plain("word-edit"),
        "localization/delete" => plain("word-delete"),
        "localization/refresh-cache" => plain("words-refresh"),
        "localization/import/bn" => plain("words-bn"),
        "localization/import/en" => plain("words-en"),
        "roles/import" => Some(Deed { name: "roles-import", permission: "roles_manage", recent: true, ..Deed::default() }),
        _ => None,
    }
}
pub fn roomy(path: &str) -> bool {
    path.starts_with("/admin/localization/import/") || path == "/admin/roles/import"
}

/// JSON.stringify(…, null, 2)-এর মতো: নাম ধরে সাজানো, তবে সংখ্যার মতো নাম আগে, আর __proto__ থাকে না
fn sorted(map: &Map<String, Value>) -> Option<Vec<u8>> {
    let index = |k: &str| k.parse::<u32>().ok().filter(|n| *n < u32::MAX && n.to_string() == k);
    let mut keys: Vec<&String> = map.keys().filter(|k| *k != "__proto__").collect();
    keys.sort_by(|a, b| match (index(a), index(b)) {
        (Some(x), Some(y)) => x.cmp(&y),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        _ => a.encode_utf16().cmp(b.encode_utf16()),
    });
    let out: Map<String, Value> = keys.into_iter().map(|k| (k.clone(), map[k].clone())).collect();
    let mut bytes = serde_json::to_vec_pretty(&out).ok()?;
    bytes.push(b'\n');
    Some(bytes)
}

/// ফাইল লেখা: আগে পাশে লিখে তারপর নাম বদল, যাতে অন্য কেউ আধা ফাইল না পড়ে
pub fn save(file: &std::path::Path, map: &Map<String, Value>) -> Option<()> {
    let bytes = sorted(map)?;
    let side = file.with_extension("json.new");
    let ok = std::fs::write(&side, bytes).and_then(|()| std::fs::rename(&side, file));
    if ok.is_err() {
        let _ = std::fs::remove_file(&side);
    }
    ok.ok()
}

/// multipart/form-data: লেখার ঘর আর একটাই ফাইল। একটু অন্য রকম হলেই None, তখন Node পড়ে।
pub fn parts(kind: &str, body: &[u8]) -> Option<(Vec<(String, String)>, Option<(String, Vec<u8>)>)> {
    let mark = kind.strip_prefix("multipart/form-data;")?.trim().strip_prefix("boundary=")?;
    let mark = mark.strip_prefix('"').and_then(|m| m.strip_suffix('"')).unwrap_or(mark);
    ((1..=70).contains(&mark.len()) && mark.bytes().all(|b| b.is_ascii_alphanumeric() || b"'()+_,-./:=?".contains(&b))).then_some(())?;
    let (first, next) = (format!("--{mark}"), format!("\r\n--{mark}"));
    let seek = |from: &[u8], what: &[u8]| from.windows(what.len()).position(|w| w == what);
    let mut rest = body.strip_prefix(first.as_bytes())?;
    let (mut fields, mut file) = (Vec::new(), None);
    while rest != b"--\r\n" && rest != b"--" {
        rest = rest.strip_prefix(b"\r\n")?;
        let end = seek(rest, b"\r\n\r\n")?;
        let head = std::str::from_utf8(&rest[..end]).ok()?;
        rest = &rest[end + 4..];
        let end = seek(rest, next.as_bytes())?;
        let data = &rest[..end];
        rest = &rest[end + next.len()..];
        let mut about = None;
        for line in head.split("\r\n") {
            let (k, v) = line.split_once(':')?;
            match k.to_ascii_lowercase().as_str() {
                "content-disposition" if about.is_none() => about = Some(v.trim()),
                "content-type" => (!v.to_ascii_lowercase().contains("charset")).then_some(())?,
                _ => return None,
            }
        }
        let about = about?.strip_prefix("form-data; name=\"")?;
        let (name, tail) = about.split_once('"')?;
        (!name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')).then_some(())?;
        if tail.is_empty() {
            fields.push((name.to_string(), std::str::from_utf8(data).ok()?.to_string()));
        } else {
            let title = tail.strip_prefix("; filename=\"")?.strip_suffix('"')?;
            (!title.is_empty() && !title.contains(['"', '\\', '%']) && file.is_none()).then_some(())?;
            file = Some((name.to_string(), data.to_vec()));
        }
    }
    Some((fields, file))
}

impl Desk<'_> {
    pub async fn words(&self, d: &Deed) -> Option<Done> {
        if d.name == "roles-import" {
            return self.take_roles().await;
        }
        let f = self.f;
        let done = |say: String, action: &'static str, line: String| Done::to(PAGE).say(say).log(action, line).job(json!(["words"]));
        if d.name == "words-refresh" {
            return Some(done(self.say.get("admin_cache_refreshed"), "LOCALIZATION_CACHE_REFRESHED", "Translation cache রিফ্রেশ করা হয়েছে".into()));
        }
        if let Some(lang) = d.name.strip_prefix("words-") {
            let new = match serde_json::from_str(some(f.text("json")?).unwrap_or("{}")) {
                Ok(Value::Object(new)) => new,
                Ok(_) => return self.deny(PAGE, "admin_json_must_be_object"),
                Err(_) => return self.deny(PAGE, "admin_invalid_json"),
            };
            let n = new.len();
            self.languages.write(|bn, en| {
                if lang == "en" { en } else { bn }.extend(new);
                [lang == "bn", lang == "en"]
            })?;
            let say = self.say.get("admin_keys_imported").replacen("{value1}", &n.to_string(), 1).replacen("{value2}", lang, 1);
            return Some(done(say, "LOCALIZATION_IMPORTED", format!("{lang}.json import ({n}টি key)")));
        }
        let key = js::trim(f.text("key")?);
        let (b, e) = (f.text("bn")?, f.text("en")?);
        if d.name == "word-add" && (key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')) {
            return self.deny(PAGE, "admin_key_format");
        }
        if d.name == "word-edit" && key.is_empty() {
            return self.deny(PAGE, "admin_key_not_found");
        }
        self.languages.write(|bn, en| {
            for (map, v) in [(bn, b), (en, e)] {
                if d.name == "word-delete" {
                    map.shift_remove(key);
                } else {
                    map.insert(key.into(), v.into());
                }
            }
            [true, true]
        })?;
        Some(match d.name {
            "word-add" => done(self.say.get("admin_key_created"), "LOCALIZATION_KEY_CREATED", format!("Key তৈরি: {key}")),
            "word-edit" => done(self.say.get("admin_key_updated"), "LOCALIZATION_KEY_UPDATED", format!("Key আপডেট: {key}")),
            _ => done(self.say.get("admin_key_deleted"), "LOCALIZATION_KEY_DELETED", format!("Key ডিলিট: {key}")),
        })
    }

    async fn take_roles(&self) -> Option<Done> {
        let data: Value = serde_json::from_slice(self.f.file("file").filter(|b| b.len() <= FILE)?).ok()?;
        let mut asked = Map::new();
        for i in data.as_array().into_iter().flatten() {
            asked.extend(i["permissions"].as_object().into_iter().flatten().filter(|(_, v)| **v == true).map(|(k, v)| (k.clone(), v.clone())));
        }
        self.within(&asked, "Role import", "/admin/roles")?;
        let Value::Array(list) = data else { return self.tell("/admin/roles", format!("{}সঠিক ফরম্যাটে JSON array দিন।", self.say.get("admin_import_failed_prefix"))) };
        let (mut made, mut changed, mut skipped, mut keys) = (0, 0, 0, Vec::new());
        for i in &list {
            let word = |k: &str| match &i[k] {
                Value::Null => Some(""),
                Value::String(s) if !s.contains('\0') => Some(s.as_str()),
                Value::Bool(false) => Some(""),
                _ => None,
            };
            let (key, name, about) = (word("key")?, word("name")?, some(word("description")?));
            if key.is_empty() || name.is_empty() {
                skipped += 1;
                continue;
            }
            let given = match &i["permissions"] {
                Value::Null => Map::new(),
                Value::Object(m) => m.clone(),
                _ => return None,
            };
            let kept: Map<String, Value> = given.into_iter().filter(|(k, _)| key == "super_admin" || !SUPER_ONLY.contains(&k.as_str())).collect();
            let old = self.row("SELECT id, is_system FROM roles WHERE key = $1 FOR UPDATE", &[&key]).await?;
            if old["is_system"] == true {
                skipped += 1;
            } else if old.is_object() {
                self.run("UPDATE roles SET name=$2, description=$3, permissions=$4, updated_at=NOW() WHERE id=$1", &[&(int(&old["id"])? as i32), &name, &about, &Value::from(kept)]).await?;
                keys.push(key.to_string());
                changed += 1;
            } else {
                self.run("INSERT INTO roles (key, name, description, is_system, permissions) VALUES ($1,$2,$3,false,$4)", &[&key, &name, &about, &Value::from(kept)]).await?;
                made += 1;
            }
        }
        let say = self.say.get("admin_import_done").replacen("{value1}", &made.to_string(), 1).replacen("{value2}", &changed.to_string(), 1).replacen("{value3}", &skipped.to_string(), 1);
        let done = Done::to("/admin/roles").say(say).log("ROLES_IMPORTED", format!("Import: {made} তৈরি, {changed} আপডেট, {skipped} স্কিপ"));
        Some(keys.into_iter().fold(done, |d, k| d.job(json!(["role", k]))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files() {
        let body = b"--x\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n1\r\n--x\r\nContent-Disposition: form-data; name=\"file\"; filename=\"r.json\"\r\nContent-Type: application/json\r\n\r\n[\r\n]\r\n--x--\r\n";
        let (f, file) = parts("multipart/form-data; boundary=x", body).unwrap();
        assert_eq!((f, file), (vec![("a".into(), "1".into())], Some(("file".into(), b"[\r\n]".to_vec()))));
        for bad in [&body[..body.len() - 6], b"--y", b"--x\r\n\r\n\r\n--x--"] {
            assert!(parts("multipart/form-data; boundary=x", bad).is_none());
        }
    }
    #[test]
    fn order() {
        let m = |v: Value| v.as_object().unwrap().clone();
        assert_eq!(sorted(&m(json!({ "b": "১", "a_": "x\"", "a": "" }))).unwrap(), "{\n  \"a\": \"\",\n  \"a_\": \"x\\\"\",\n  \"b\": \"১\"\n}\n".as_bytes());
        assert_eq!(sorted(&m(json!({ "b": 1, "12": "x", "2": "y", "012": "z", "__proto__": 5 }))).unwrap(), b"{\n  \"2\": \"y\",\n  \"12\": \"x\",\n  \"012\": \"z\",\n  \"b\": 1\n}\n");
    }
}
