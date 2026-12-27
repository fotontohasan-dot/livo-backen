//! ব্যাকআপ (services/backupManager.js, restorePlan.js): ডাটাবেস, আপলোড ও সেটিং। ফাইল gzip করে AES-256-GCM-এ বন্ধ; আগের (Node-এর)
//! ফাইলও খোলে। টেবিলের ক্রম আর ঘরের ধরন ডাটাবেস থেকেই পড়া, তাই নতুন টেবিল যোগ হলে কিছু বদলাতে হয় না।
//!
//! ফেরানো: খালি সাইটে হুবহু, এক ট্রানজ্যাকশনে; চালু সাইটে শুধু যে সারি নেই। টাকার টেবিলের একটা সারিও হারালে বাতিল।
use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use livo_core::js;
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio_postgres::Client;

use crate::db::{Db, Noted};
use crate::pg::{first, rows};
use crate::wire::{self, html, Letter};

/// অস্থায়ী বা অন্য জায়গা থেকে আবার আসে
const SKIP: [&str; 3] = ["session", "sms_app_release", "site_app_release"];
const KEEP: [&str; 5] = ["process_heartbeat", "rate_limits", "wallet_move_locks", "step_up_verifications", "refresh_tokens"];
const MONEY: [&str; 19] = [
    "users", "coin_transactions", "payment_requests", "bets", "accumulators", "accumulator_selections", "loyalty_ledger", "bank_cards", "agents", "agent_ledger", "deposit_turnovers", "provider_transactions", "live_wallet_transfers", "dbg_transfers", "live_bad_debts",
    "deposit_reversals", "referral_rewards", "referral_reward_adjustments", "referral_deposit_cycles",
];
const CHUNK: usize = 500;
pub const BIGGEST: u32 = 200 * 1024 * 1024;

static ROOT: OnceLock<PathBuf> = OnceLock::new();
pub fn set_root(p: PathBuf) {
    ROOT.set(p).ok();
}
fn root() -> PathBuf {
    ROOT.get().cloned().unwrap_or_default()
}
fn dir() -> PathBuf {
    std::env::var("BACKUP_DIR").ok().filter(|v| !v.is_empty()).map_or_else(|| root().join("backups"), PathBuf::from)
}
type Res<T> = Result<T, String>;
fn lost() -> String {
    "ডাটাবেস সাড়া দিচ্ছে না".into()
}
fn io(e: std::io::Error) -> String {
    format!("ফাইল: {}", e.kind())
}
fn ident(n: &str) -> String {
    format!("\"{}\"", n.replace('"', "\"\""))
}
fn production() -> bool {
    std::env::var("NODE_ENV").as_deref() == Ok("production")
}

// ---------- তালা ----------
fn key_of(name: &str) -> Res<Option<LessSafeKey>> {
    let raw = std::env::var(name).unwrap_or_default();
    if raw.is_empty() {
        return Ok(None);
    }
    if js::len16(&raw) < 16 && production() {
        return Err("BACKUP_ENCRYPTION_KEY খুব ছোট — অন্তত 16 অক্ষর দরকার।".into());
    }
    let mut k = [0u8; 32];
    let p = scrypt::Params::new(14, 8, 1, 32).map_err(|e| e.to_string())?;
    scrypt::scrypt(raw.as_bytes(), b"bet420-backup-salt", &p, &mut k).map_err(|e| e.to_string())?;
    Ok(Some(LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &k).map_err(|_| "চাবি")?)))
}
pub fn sealed() -> bool {
    key_of("BACKUP_ENCRYPTION_KEY").is_ok_and(|k| k.is_some())
}
/// flag: খোলা ফাইলের প্রথম বাইট; বন্ধ করলে এক বেশি
fn pack(flag: u8, body: Vec<u8>) -> Res<Vec<u8>> {
    let Some(key) = key_of("BACKUP_ENCRYPTION_KEY")? else {
        if production() {
            return Err("BACKUP_ENCRYPTION_KEY সেট করা নেই — প্রোডাকশনে এনক্রিপশন ছাড়া ব্যাকআপ নেওয়া হয় না।".into());
        }
        return Ok([&[flag][..], &body].concat());
    };
    let mut iv = [0u8; 12];
    getrandom::fill(&mut iv).map_err(|e| e.to_string())?;
    let mut body = body;
    let tag = key.seal_in_place_separate_tag(Nonce::assume_unique_for_key(iv), Aad::empty(), &mut body).map_err(|_| "তালা দেওয়া যায়নি")?;
    Ok([&[flag + 1][..], &iv, tag.as_ref(), &body].concat())
}
/// (খোলা অবস্থার flag, ভেতরের gzip)
fn unpack(file: &[u8]) -> Res<(u8, Vec<u8>)> {
    match file.first() {
        Some(f @ (0 | 2)) => Ok((*f, file[1..].to_vec())),
        Some(f @ (1 | 3)) if file.len() > 29 => {
            let mut why = String::from("এই ব্যাকআপটি এনক্রিপ্টেড কিন্তু BACKUP_ENCRYPTION_KEY সেট নেই।");
            for name in ["BACKUP_ENCRYPTION_KEY", "BACKUP_ENCRYPTION_KEY_PREVIOUS"] {
                let Some(key) = key_of(name)? else { continue };
                let iv: [u8; 12] = file[1..13].try_into().map_err(|_| "ফাইল ছোট")?;
                let mut body = [&file[29..], &file[13..29]].concat();
                match key.open_in_place(Nonce::assume_unique_for_key(iv), Aad::empty(), &mut body) {
                    Ok(p) => return Ok((f - 1, p.to_vec())),
                    Err(_) => why = "ফাইলটা এই চাবি দিয়ে খোলে না।".into(),
                }
            }
            Err(why)
        }
        _ => Err("অজানা ব্যাকআপ ফরম্যাট — ফাইল কারাপ্টেড হতে পারে।".into()),
    }
}
fn gunzip(b: &[u8]) -> Res<Vec<u8>> {
    let mut out = Vec::new();
    GzDecoder::new(b).read_to_end(&mut out).map_err(io)?;
    Ok(out)
}
fn print(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|b| format!("{b:02x}")).collect()
}

// ---------- টেবিলের তালিকা ----------
#[derive(Default)]
struct Table {
    /// (নাম, পুরো ধরন, সাধারণ ধরন)
    columns: Vec<(String, String, String)>,
    keys: Vec<String>,
    /// নিজের টেবিলেই বাঁধা ঘর
    own: Vec<String>,
    serials: Vec<(String, String)>,
    parents: BTreeSet<String>,
}
struct Plan {
    order: Vec<String>,
    tables: BTreeMap<String, Table>,
}
fn texts(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(|s| s.as_str().map(String::from)).collect()
}
async fn plan(db: &Client) -> Option<Plan> {
    let mut tables: BTreeMap<String, Table> = BTreeMap::new();
    let cols = "SELECT c.table_name::text AS t, c.column_name::text AS c, c.data_type::text AS d, pg_get_serial_sequence(quote_ident(c.table_schema) || '.' || quote_ident(c.table_name), c.column_name) AS seq,
             (SELECT format_type(a.atttypid, a.atttypmod) FROM pg_attribute a WHERE a.attrelid = (quote_ident(c.table_schema) || '.' || quote_ident(c.table_name))::regclass AND a.attname = c.column_name) AS full
        FROM information_schema.columns c JOIN information_schema.tables t USING (table_schema, table_name)
       WHERE c.table_schema = 'public' AND t.table_type = 'BASE TABLE' AND c.is_generated = 'NEVER' ORDER BY c.table_name, c.ordinal_position";
    for r in rows(db, cols, &[]).await? {
        let t = tables.entry(js::string(&r["t"])).or_default();
        t.columns.push((js::string(&r["c"]), js::string(&r["full"]), js::string(&r["d"])));
        if let Some(s) = r["seq"].as_str() {
            t.serials.push((js::string(&r["c"]), s.into()));
        }
    }
    let keys = "SELECT c.contype::text AS kind, rel.relname::text AS t, ref.relname::text AS parent,
             (SELECT array_agg(a.attname::text ORDER BY k.n) FROM unnest(c.conkey) WITH ORDINALITY k(num, n) JOIN pg_attribute a ON a.attrelid = c.conrelid AND a.attnum = k.num) AS cols
        FROM pg_constraint c JOIN pg_class rel ON rel.oid = c.conrelid JOIN pg_namespace ns ON ns.oid = rel.relnamespace LEFT JOIN pg_class ref ON ref.oid = c.confrelid
       WHERE ns.nspname = 'public' AND c.contype IN ('p', 'f')";
    for r in rows(db, keys, &[]).await? {
        let Some(t) = r["t"].as_str().and_then(|n| tables.get_mut(n)) else { continue };
        if r["kind"] == "p" {
            t.keys = texts(&r["cols"]);
        } else if r["parent"] == r["t"] {
            t.own.extend(texts(&r["cols"]));
        } else if let Some(p) = r["parent"].as_str() {
            t.parents.insert(p.into());
        }
    }
    fn visit(name: &str, tables: &BTreeMap<String, Table>, seen: &mut HashSet<String>, order: &mut Vec<String>) {
        let Some(t) = tables.get(name) else { return };
        if seen.insert(name.into()) {
            t.parents.iter().for_each(|p| visit(p, tables, seen, order));
            order.push(name.into());
        }
    }
    let (mut order, mut seen) = (Vec::new(), HashSet::new());
    tables.keys().for_each(|n| visit(n, &tables, &mut seen, &mut order));
    Some(Plan { order, tables })
}

// ---------- নেওয়া ----------
/// এক মুহূর্তের ছবি: চলমান লেনদেনের মাঝের অবস্থা ধরা পড়ে না
async fn dump(db: &Client) -> Res<Vec<u8>> {
    db.batch_execute("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY; SELECT set_config('app.scope', 'backup', true)").await.noted().ok_or_else(lost)?;
    let work = async {
        let p = plan(db).await.ok_or_else(lost)?;
        let mut z = GzEncoder::new(Vec::new(), Compression::new(6));
        write!(z, "{{\"type\":\"database\",\"generated_at\":\"{}\",\"tables\":{{", wire::now_iso()).map_err(io)?;
        for (i, name) in p.order.iter().filter(|t| !SKIP.contains(&t.as_str())).enumerate() {
            let t = &p.tables[name];
            let list: Vec<String> = t
                .columns
                .iter()
                .map(|(c, _, kind)| {
                    let q = ident(c);
                    match kind.as_str() {
                        "integer" | "bigint" | "smallint" | "numeric" | "real" | "double precision" | "boolean" | "text" | "character varying" | "character" | "json" | "jsonb" => q,
                        "ARRAY" => format!("to_json({q}) AS {q}"),
                        "bytea" => format!("encode({q}, 'hex') AS {q}"),
                        _ => format!("{q}::text AS {q}"),
                    }
                })
                .collect();
            let bytes: Vec<&String> = t.columns.iter().filter(|c| c.2 == "bytea").map(|c| &c.0).collect();
            write!(z, "{}{}:[", if i > 0 { "," } else { "" }, Value::from(name.as_str())).map_err(io)?;
            for (n, mut r) in rows(db, &format!("SELECT {} FROM {}", list.join(", "), ident(name)), &[]).await.ok_or_else(|| format!("{name}: পড়া যায়নি"))?.into_iter().enumerate() {
                for c in &bytes {
                    if let Some(h) = r[c.as_str()].as_str() {
                        let data: Vec<u8> = (0..h.len() / 2).filter_map(|i| u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).ok()).collect();
                        r[c.as_str()] = json!({ "type": "Buffer", "data": data });
                    }
                }
                write!(z, "{}{r}", if n > 0 { "," } else { "" }).map_err(io)?;
            }
            z.write_all(b"]").map_err(io)?;
        }
        z.write_all(b"}}").map_err(io)?;
        z.finish().map_err(io)
    };
    let out = work.await;
    db.batch_execute("ROLLBACK").await.noted();
    out
}
async fn uploads() -> Res<Vec<u8>> {
    let public = root().join("public");
    if !public.join("uploads").is_dir() {
        return Err("public/uploads ফোল্ডার পাওয়া যায়নি — কিছু ব্যাকআপ করার নেই।".into());
    }
    let out = tokio::process::Command::new("tar").arg("-C").arg(public).args(["-czf", "-", "uploads"]).output().await.map_err(io)?;
    if out.status.success() { Ok(out.stdout) } else { Err(format!("tar exited with code {}", out.status.code().unwrap_or(-1))) }
}
async fn config(db: &Client) -> Res<Vec<u8>> {
    let read = |n: &str| std::fs::read_to_string(root().join(n)).unwrap_or_default();
    // শুধু নাম, কোনো গোপন মান নয়
    let names: Vec<String> = read(".env.example").lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).filter_map(|l| l.split_once('=')).map(|(k, _)| k.into()).collect();
    let mut set = rows(db, "SELECT key, value, updated_at FROM site_settings ORDER BY key", &[]).await.ok_or_else(lost)?;
    set.iter_mut().for_each(crate::admin::stamps);
    let version = serde_json::from_str::<Value>(&read("package.json")).unwrap_or_default()["version"].clone();
    let v = json!({ "type": "config", "generated_at": wire::now_iso(), "node_version": null, "app_version": version, "env_var_names": names, "site_settings": set });
    let mut z = GzEncoder::new(Vec::new(), Compression::new(6));
    z.write_all(v.to_string().as_bytes()).map_err(io)?;
    z.finish().map_err(io)
}

pub struct By<'a> {
    /// manual বা scheduled
    pub source: &'a str,
    pub id: Option<i32>,
    pub name: Option<&'a str>,
}
fn fresh_name(kind: &str) -> Res<String> {
    let front = if kind == "database" { "db" } else { kind };
    Ok(format!("{front}-{}-{}.bak", crate::session::now_ms() as i64, crate::accounts::random_hex(3).ok_or("এলোমেলো নাম হয়নি")?))
}
async fn store(kind: &str, packed: &[u8]) -> Res<String> {
    let name = fresh_name(kind)?;
    tokio::fs::create_dir_all(dir()).await.map_err(io)?;
    let path = dir().join(&name);
    tokio::fs::write(&path, packed).await.map_err(io)?;
    Ok(name)
}
async fn record(pool: &Arc<Db>, kind: &str, by: &By<'_>, made: &Res<(String, i64, String)>) -> Option<Value> {
    let (name, size, sum, status, why) = match made {
        Ok((n, s, c)) => (n.as_str(), *s, Some(c.as_str()), "completed", None),
        Err(e) => ("-", 0, None, "failed", Some(e.as_str())),
    };
    first(
        &**pool.get().await?,
        "INSERT INTO backup_history (type, filename, size_bytes, encrypted, compressed, checksum, status, error_message, source, created_by_id, created_by_username) VALUES ($1, $2, $3::int8, $4, true, $5, $6, $7, $8, $9, $10) RETURNING *",
        &[&kind, &name, &size, &sealed(), &sum, &status, &why, &by.source, &by.id, &by.name],
    )
    .await
}
/// kind: database, uploads, config; ব্যর্থ হলেও তালিকায় ওঠে
pub async fn make(pool: &Arc<Db>, kind: &str, by: &By<'_>) -> Option<Value> {
    let work = async {
        let body = match kind {
            "uploads" => uploads().await?,
            "config" => config(&**pool.get().await.ok_or_else(lost)?).await?,
            _ => dump(&**pool.get().await.ok_or_else(lost)?).await?,
        };
        let packed = pack(if kind == "uploads" { 2 } else { 0 }, body)?;
        Ok((store(kind, &packed).await?, packed.len() as i64, print(&packed)))
    };
    record(pool, kind, by, &work.await).await
}

// ---------- তালিকা ও ফাইল ----------
/// ব্যাকআপ ফোল্ডারের বাইরের কোনো পথ নয়
fn path(name: &str) -> Res<PathBuf> {
    let good = !name.is_empty() && !matches!(name, "." | "..") && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b));
    let p = dir().join(name);
    if !good || std::fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("ব্যাকআপ ফাইলের নাম অবৈধ — ব্যাকআপ ডিরেক্টরির বাইরের পাথ গ্রহণ করা হয় না।".into());
    }
    Ok(p)
}
/// প্রতি ধরনের শেষ ৩টা; যেগুলোর ফাইল নেই (ডিপ্লয়ে মুছে গেছে) সেগুলো বাদ
pub async fn list(db: &Client, kind: &str) -> Option<Vec<Value>> {
    let mut count: BTreeMap<String, u32> = BTreeMap::new();
    let all = rows(db, "SELECT * FROM backup_history WHERE $1 = '' OR type = $1 ORDER BY created_at DESC LIMIT 200", &[&kind]).await?;
    Some(
        all.into_iter()
            .filter(|b| {
                let n = count.entry(js::string(&b["type"])).or_default();
                if *n >= 3 || (b["status"] == "completed" && !path(b["filename"].as_str().unwrap_or("")).is_ok_and(|p| p.exists())) {
                    return false;
                }
                *n += 1;
                true
            })
            .collect(),
    )
}
async fn one(pool: &Arc<Db>, id: i32) -> Option<Value> {
    first(&**pool.get().await?, "SELECT * FROM backup_history WHERE id = $1", &[&id]).await
}
async fn remove(pool: &Arc<Db>, r: &Value) -> Option<()> {
    match path(r["filename"].as_str().unwrap_or("")) {
        Ok(p) => drop(tokio::fs::remove_file(p).await),
        Err(e) => eprintln!("[backup] {e}"),
    }
    pool.get().await?.execute("DELETE FROM backup_history WHERE id = $1", &[&(r["id"].as_i64()? as i32)]).await.noted().map(|_| ())
}
async fn read(r: &Value) -> Res<Vec<u8>> {
    let b = tokio::fs::read(path(r["filename"].as_str().unwrap_or(""))?).await.map_err(|_| "ব্যাকআপ ফাইল ডিস্কে পাওয়া যায়নি।")?;
    if r["checksum"].as_str().is_some_and(|c| c != print(&b)) {
        return Err("Checksum মিলছে না — ফাইলটি কারাপ্টেড বা পরিবর্তিত হয়ে থাকতে পারে। রিস্টোর বাতিল।".into());
    }
    Ok(b)
}

// ---------- ফেরানো ----------
#[derive(Default)]
pub struct Back {
    /// টেবিল → কত সারি ঢুকল
    put: Map<String, Value>,
    skipped: Map<String, Value>,
}
impl Back {
    fn lost_money(&self) -> Vec<String> {
        self.skipped.iter().filter(|(t, _)| MONEY.contains(&t.as_str())).map(|(t, n)| format!("{t}: {n}টি সারি")).collect()
    }
}
fn partial() -> bool {
    std::env::var("BACKUP_ALLOW_PARTIAL_RESTORE").is_ok_and(|v| v.eq_ignore_ascii_case("true"))
}
async fn restore(pool: &Arc<Db>, r: &Value) -> Res<Back> {
    if r["status"] != "completed" {
        return Err("শুধু সফলভাবে সম্পন্ন হওয়া ব্যাকআপ রিস্টোর করা যাবে।".into());
    }
    let id = r["id"].as_i64().unwrap_or(0) as i32;
    let (_, body) = unpack(&read(r).await?)?;
    let mut back = Back::default();
    match r["type"].as_str().unwrap_or("") {
        "uploads" => {
            let mut p = tokio::process::Command::new("tar").arg("-C").arg(root().join("public")).args(["-xzf", "-"]).stdin(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn().map_err(io)?;
            if let Some(mut i) = p.stdin.take() {
                tokio::io::AsyncWriteExt::write_all(&mut i, &body).await.map_err(io)?;
            }
            let done = p.wait().await.map_err(io)?;
            if !done.success() {
                return Err(format!("tar extract exited with code {}", done.code().unwrap_or(-1)));
            }
        }
        kind => {
            let v: Value = serde_json::from_slice(&gunzip(&body)?).map_err(|_| "ব্যাকআপ ফাইলের গঠন প্রত্যাশিত ফরম্যাটের সাথে মেলেনি।")?;
            if v["type"] != kind {
                return Err("ব্যাকআপ ফাইলের গঠন প্রত্যাশিত ফরম্যাটের সাথে মেলেনি।".into());
            }
            if kind == "config" {
                let db = pool.get().await.ok_or_else(lost)?;
                for s in v["site_settings"].as_array().ok_or("কনফিগ ব্যাকআপের গঠন মেলেনি।")? {
                    db.execute("INSERT INTO site_settings (key, value, updated_at) VALUES ($1, $2, NOW()) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()", &[&s["key"].as_str(), &s["value"].as_str()]).await.noted().ok_or_else(lost)?;
                }
                back.put.insert("restoredSettings".into(), v["site_settings"].as_array().map_or(0, Vec::len).into());
            } else {
                back = database(pool, v, id).await?;
            }
        }
    }
    let lost_rows = back.lost_money();
    let db = pool.get().await.ok_or_else(lost)?;
    if !lost_rows.is_empty() && !partial() {
        let detail = lost_rows.join(", ");
        db.execute("UPDATE backup_history SET error_message = $2 WHERE id = $1", &[&id, &format!("আর্থিক টেবিলে সারি হারিয়েছে — {detail}")]).await.noted();
        return Err(format!("রিস্টোর বাতিল: আর্থিক টেবিলে সারি রিস্টোর হয়নি ({detail})। ব্যালেন্স ও লেজার অসামঞ্জস্যপূর্ণ থেকে যেত। ব্যাকআপ ফাইল যাচাই করুন, অথবা জেনেশুনে এগোতে চাইলে BACKUP_ALLOW_PARTIAL_RESTORE=true দিন।"));
    }
    db.execute("UPDATE backup_history SET restored_at = NOW() WHERE id = $1", &[&id]).await.noted();
    Ok(back)
}
async fn database(pool: &Arc<Db>, mut v: Value, id: i32) -> Res<Back> {
    // এই সংযোগে ভুল থাকলে সেটা আর কেউ পায় না
    let db = deadpool_postgres::Object::take(pool.get().await.ok_or_else(lost)?);
    db.batch_execute("SELECT set_config('app.scope', 'backup', false); SET statement_timeout = 0").await.noted().ok_or_else(lost)?;
    let p = plan(&db).await.ok_or_else(lost)?;
    let Value::Object(mut data) = v["tables"].take() else { return Err("ব্যাকআপ ফাইলের গঠন প্রত্যাশিত ফরম্যাটের সাথে মেলেনি।".into()) };
    let wanted: Vec<&String> = p.order.iter().filter(|t| data.get(*t).is_some_and(Value::is_array) && !SKIP.contains(&t.as_str()) && !KEEP.contains(&t.as_str())).collect();
    let used = first(&*db, "SELECT EXISTS (SELECT 1 FROM users WHERE role <> 'admin') OR EXISTS (SELECT 1 FROM coin_transactions) OR EXISTS (SELECT 1 FROM payment_requests) AS used", &[]).await.ok_or_else(lost)?["used"] == true;
    if used {
        same_people(&db, &data["users"]).await?;
        // পুরনো অপেক্ষমাণ কাজ চালু সাইটে আবার চলবে না
        let wanted: Vec<&String> = wanted.into_iter().filter(|t| *t != "job_queue").collect();
        return insert(&db, &p, &wanted, &mut data, false).await;
    }
    // খালি সাইটে লগ ও খাতার ডিফল্ট সারিও মুছতে হয়, সীমিত ইউজার তা পারে না; শুধু এই কাজটুকু মালিক ইউজারে
    let db = match Db::for_owner() {
        Some(o) => {
            let o = deadpool_postgres::Object::take(o?.get().await.ok_or_else(lost)?);
            o.batch_execute("SET statement_timeout = 0").await.noted().ok_or_else(lost)?;
            o
        }
        None => db,
    };
    db.batch_execute("BEGIN").await.noted().ok_or_else(lost)?;
    let work = async {
        let mut clear: HashSet<&str> = wanted.iter().map(|t| t.as_str()).filter(|t| *t != "backup_history").collect();
        for t in &p.order {
            if t != "backup_history" && p.tables[t].parents.iter().any(|x| clear.contains(x.as_str())) {
                clear.insert(t);
            }
        }
        for t in p.order.iter().rev().filter(|t| clear.contains(t.as_str())) {
            db.execute(&format!("DELETE FROM {}", ident(t)), &[]).await.map_err(|e| format!("{t}: {}", why(&e)))?;
        }
        let back = insert(&db, &p, &wanted, &mut data, true).await?;
        if !back.lost_money().is_empty() && !partial() {
            return Ok((back, false));
        }
        for t in &wanted {
            for (c, seq) in &p.tables[*t].serials {
                db.execute(&format!("SELECT setval($1::text::regclass, GREATEST((SELECT COALESCE(MAX({}), 0) FROM {}), 1))", ident(c), ident(t)), &[seq]).await.map_err(|e| why(&e))?;
            }
        }
        Ok((back, true))
    };
    match work.await {
        Ok((back, keep)) => {
            db.batch_execute(if keep { "COMMIT" } else { "ROLLBACK" }).await.map_err(|e| why(&e))?;
            Ok(back)
        }
        Err(e) => {
            db.batch_execute("ROLLBACK").await.noted();
            if let Some(c) = pool.get().await {
                c.execute("UPDATE backup_history SET error_message = $2 WHERE id = $1", &[&id, &e]).await.noted();
            }
            Err(e)
        }
    }
}
fn why(e: &tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().into())
}
/// একই নম্বরে এখন অন্য কেউ থাকলে ফেরানো হয় না: একজনের টাকা আরেকজনের কাছে যেত
async fn same_people(db: &Client, users: &Value) -> Res<()> {
    let list: Value = users.as_array().into_iter().flatten().filter(|u| !u["created_at"].is_null()).map(|u| json!({ "id": u["id"], "at": u["created_at"] })).collect();
    let sql = "SELECT COUNT(*)::int AS n FROM jsonb_array_elements($1) e JOIN users u ON u.id = (e->>'id')::int WHERE u.created_at IS NOT NULL AND ABS(EXTRACT(EPOCH FROM u.created_at::timestamp - (e->>'at')::timestamp)) > 1";
    let n = first(db, sql, &[&list]).await.ok_or_else(lost)?["n"].as_i64().unwrap_or(1);
    if n > 0 { Err(format!("রিস্টোর বাতিল: {n}টা ইউজার-নম্বরে এখন অন্য অ্যাকাউন্ট আছে। এই ব্যাকআপ এই সাইটের নয়, বা সাইট খালি হওয়ার পর নতুন ইউজার এসেছে।")) } else { Ok(()) }
}
/// কার্ডের মালিকের নাম: শুধু অক্ষর, নইলে ঘরটা খালি (utils/holderName.js)
fn holder(v: &mut Value) {
    use unicode_normalization::UnicodeNormalization;
    let Some(s) = v.as_str().filter(|s| !js::trim(s).is_empty()) else { return };
    let mut n: String = js::trim(&s.nfc().collect::<String>()).to_string();
    while n.contains("  ") {
        n = n.replace("  ", " ");
    }
    let mark = |c: char| unicode_normalization::char::is_combining_mark(c);
    let good = |c: char| c.is_alphabetic() || mark(c) || " .'’-\u{200c}\u{200d}".contains(c);
    let len = n.chars().count();
    let ok = (2..=60).contains(&len) && n.chars().next().is_some_and(|c| c.is_alphabetic() || mark(c)) && n.chars().all(good) && n.chars().filter(|c| c.is_alphabetic() && !mark(*c)).count() >= 2;
    *v = if ok { n.into() } else { Value::Null };
}
async fn insert(db: &Client, p: &Plan, wanted: &[&String], data: &mut Map<String, Value>, inside: bool) -> Res<Back> {
    let mut back = Back::default();
    // ট্রানজ্যাকশনের ভেতরে একটা সারির ভুলে বাকি সব নষ্ট না হয়
    let attempt = async |sql: &str, list: &Value| -> Result<u64, String> {
        if inside {
            db.batch_execute("SAVEPOINT r").await.map_err(|e| why(&e))?;
        }
        let out = db.execute(sql, &[list]).await.map_err(|e| why(&e));
        if inside {
            db.batch_execute(if out.is_ok() { "RELEASE SAVEPOINT r" } else { "ROLLBACK TO SAVEPOINT r" }).await.map_err(|e| why(&e))?;
        }
        out
    };
    for name in wanted {
        let t = &p.tables[*name];
        let Some(Value::Array(mut list)) = data.remove(*name) else { continue };
        back.put.insert((*name).clone(), 0.into());
        let Some(head) = list.first().and_then(Value::as_object) else { continue };
        let cols: Vec<&(String, String, String)> = t.columns.iter().filter(|c| head.contains_key(&c.0)).collect();
        if cols.is_empty() {
            back.skipped.insert((*name).clone(), list.len().into());
            continue;
        }
        let bytes: Vec<&str> = cols.iter().filter(|c| c.2 == "bytea").map(|c| c.0.as_str()).collect();
        for r in &mut list {
            if *name == "bank_cards" {
                if let Some(h) = r.get_mut("holder_name") {
                    holder(h);
                }
            }
            for c in &bytes {
                if let Some(d) = r[*c]["data"].as_array() {
                    r[*c] = d.iter().filter_map(Value::as_u64).map(|b| format!("{b:02x}")).collect::<String>().into();
                }
            }
        }
        if *name == "sms_settings" {
            db.execute("DELETE FROM sms_settings WHERE updated_by IS NULL", &[]).await.map_err(|e| why(&e))?;
        }
        let keys: Vec<String> = if *name == "roles" { vec!["key".into()] } else { t.keys.clone() };
        let clash = if keys.is_empty() { "ON CONFLICT DO NOTHING".into() } else { format!("ON CONFLICT ({}) DO NOTHING", keys.iter().map(|k| ident(k)).collect::<Vec<_>>().join(", ")) };
        let late: Vec<&str> = t.own.iter().map(String::as_str).filter(|c| cols.iter().any(|x| x.0 == *c)).collect();
        let lit = |c: &str| format!("'{}'", c.replace('\'', "''"));
        let value = |c: &(String, String, String)| {
            let (k, full) = (lit(&c.0), &c.1);
            match c.2.as_str() {
                _ if late.contains(&c.0.as_str()) => format!("NULL::{full}"),
                "json" | "jsonb" => format!("NULLIF(e->{k}, 'null'::jsonb)::{full}"),
                "ARRAY" => format!("CASE jsonb_typeof(e->{k}) WHEN 'array' THEN ARRAY(SELECT jsonb_array_elements_text(e->{k}))::{full} WHEN 'string' THEN (e->>{k})::{full} END"),
                "bytea" => format!("decode(e->>{k}, 'hex')"),
                _ => format!("(e->>{k})::{full}"),
            }
        };
        let sql = format!(
            "INSERT INTO {} ({}) SELECT {} FROM jsonb_array_elements($1) e {clash}",
            ident(name),
            cols.iter().map(|c| ident(&c.0)).collect::<Vec<_>>().join(", "),
            cols.iter().map(|c| value(c)).collect::<Vec<_>>().join(", ")
        );
        let (mut put, mut failed) = (0, 0);
        for part in list.chunks(CHUNK) {
            match attempt(&sql, &part.into()).await {
                Ok(n) => put += n,
                Err(_) => {
                    for r in part {
                        match attempt(&sql, &json!([r])).await {
                            Ok(n) => put += n,
                            Err(e) => {
                                failed += 1;
                                eprintln!("[backup] {name}: সারি বাদ — {e}");
                            }
                        }
                    }
                }
            }
        }
        for c in &late {
            let Some(k) = keys.first() else { continue };
            let links: Vec<Value> = list.iter().filter(|r| !r[*c].is_null()).map(|r| json!([r[k.as_str()], r[*c]])).collect();
            let sql = format!("UPDATE {} AS t SET {c} = (e->>1)::bigint FROM jsonb_array_elements($1) e WHERE t.{} = (e->>0)::bigint AND t.{c} IS NULL", ident(name), ident(k), c = ident(c));
            for part in links.chunks(CHUNK) {
                if attempt(&sql, &part.into()).await.is_err() {
                    for l in part {
                        if let Err(e) = attempt(&sql, &json!([l])).await {
                            eprintln!("[backup] {name}.{c}: {e}");
                        }
                    }
                }
            }
        }
        back.put.insert((*name).clone(), put.into());
        if failed > 0 {
            back.skipped.insert((*name).clone(), failed.into());
        }
    }
    Ok(back)
}

/// নামানো ফাইল আবার তালিকায়; Err = ইউজারকে দেখানোর লেখা
async fn import(pool: &Arc<Db>, file: &[u8], by: &By<'_>) -> Res<Value> {
    let foreign = || String::from("এটা এই সাইটের ব্যাকআপ ফাইল নয়।");
    if !matches!(file.first(), Some(1 | 3)) && (sealed() || production()) {
        return Err(foreign());
    }
    let broken = |_| String::from("ফাইলটা খোলা গেল না: অসম্পূর্ণ, অথবা অন্য কী দিয়ে বানানো।");
    let (flag, body) = unpack(file).map_err(broken)?;
    let kind = if flag == 2 {
        "uploads"
    } else {
        let v: Value = serde_json::from_slice(&gunzip(&body).map_err(broken)?).map_err(|_| broken(String::new()))?;
        ["database", "config"].into_iter().find(|k| v["type"] == *k).ok_or_else(foreign)?
    };
    let name = store(kind, file).await?;
    record(pool, kind, by, &Ok((name, file.len() as i64, print(file)))).await.ok_or_else(lost)
}

// ---------- প্রতিদিন ----------
fn quiet(s: &str) -> String {
    // লম্বা এক টানা লেখা চাবি হতে পারে
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    let mut out = String::new();
    let mut run = String::new();
    for c in s.chars().chain([' ']) {
        if word(c) {
            run.push(c);
            continue;
        }
        out += if run.len() >= 24 { "***" } else { &run };
        run.clear();
        if !(c.is_whitespace() && out.ends_with(' ')) {
            out.push(if c.is_whitespace() { ' ' } else { c });
        }
    }
    out.trim_end().chars().take(160).collect()
}
async fn daily(pool: &Arc<Db>) {
    println!("🗄️ নিয়মিত ব্যাকআপ শুরু");
    let by = By { source: "scheduled", id: None, name: None };
    let mut bad = Vec::new();
    for kind in ["database", "uploads", "config"] {
        let r = make(pool, kind, &by).await.unwrap_or_default();
        if r["status"] != "completed" {
            bad.push(format!("• <b>{kind}</b>: {}", html(&quiet(r["error_message"].as_str().unwrap_or("অজানা ত্রুটি")))));
        }
    }
    for kind in ["database", "uploads", "config"] {
        let old = async { rows(&**pool.get().await?, "SELECT * FROM backup_history WHERE type = $1 AND source = 'scheduled' ORDER BY created_at DESC OFFSET 14", &[&kind]).await };
        for r in old.await.unwrap_or_default() {
            remove(pool, &r).await;
        }
    }
    if bad.is_empty() {
        println!("✅ নিয়মিত ব্যাকআপ শেষ");
        return;
    }
    let text = format!("🚨 <b>Scheduled Backup ব্যর্থ</b>\n{}টি ধাপ ব্যর্থ হয়েছে:\n{}\n\n<i>/admin/backups থেকে বিস্তারিত দেখুন।</i>", bad.len(), bad.join("\n"));
    eprintln!("❌ {text}");
    wire::send(pool, Letter { text, kind: "system", preview: true, ..Letter::default() }).await.ok();
}
/// চালুর ৫ মিনিট পরে, তারপর প্রতি BACKUP_SCHEDULE_HOURS ঘণ্টায় (০ দিলে বন্ধ)
pub async fn every_day(pool: Arc<Db>) {
    let hours = std::env::var("BACKUP_SCHEDULE_HOURS").map_or(24, |v| crate::referral::leading(&v).map_or(0, |n| n as u64));
    if hours == 0 {
        return;
    }
    let lock = i64::from(i32::from_be_bytes(Sha256::digest(b"bet420:scheduled-backup")[..4].try_into().unwrap_or_default()));
    let gap = (hours as f64 * 1800.0).max(60.0);
    tokio::time::sleep(Duration::from_secs(300)).await;
    loop {
        // কয়েকটা সার্ভার থাকলে একটাই নেয়
        let work = async {
            let mut db = pool.get().await?;
            let tx = db.transaction().await.noted()?;
            let mine = first(&*tx, "SELECT pg_try_advisory_xact_lock($1) AS ok", &[&lock]).await?["ok"] == true;
            let recent = first(&*tx, "SELECT 1 AS x FROM backup_history WHERE source = 'scheduled' AND type = 'database' AND status = 'completed' AND created_at > NOW() - make_interval(secs => $1) LIMIT 1", &[&gap]).await?.is_object();
            if mine && !recent {
                daily(&pool).await;
            }
            tx.commit().await.noted()
        };
        work.await;
        tokio::time::sleep(Duration::from_secs(hours * 3600)).await;
    }
}

// ---------- অ্যাডমিনের বোতাম ----------
pub enum Act {
    Create(String),
    Restore(i32),
    Delete(i32),
    Download(i32),
    Upload(Vec<u8>),
}
/// 2FA-র কাজ COMMIT হওয়ার পরে চলে: রিস্টোরে অ্যাডমিনের নিজের সারিও বদলায়
pub async fn act(pool: &Arc<Db>, a: Act, me: i32, name: &str, say: &crate::texts::Texts) -> crate::desk::Done {
    use crate::desk::Done;
    const PAGE: &str = "/admin/backups";
    let by = By { source: "manual", id: Some(me), name: Some(name) };
    let audit = |action: &str, category: &str, bad: bool, risk: &str, details: Value| json!(["audit", { "action": action, "category": category, "status": if bad { "failure" } else { "success" }, "riskLevel": risk, "details": details }]);
    let text = |v: &Value, k: &str| v[k].as_str().unwrap_or("").to_string();
    match a {
        Act::Create(kind) => {
            let kinds: Vec<&str> = ["database", "uploads", "config"].into_iter().filter(|k| kind == *k || kind == "all").collect();
            let (mut done, mut failed) = (Done::default(), 0);
            for k in &kinds {
                let r = make(pool, k, &by).await.unwrap_or_else(|| json!({ "type": k, "status": "failed", "filename": "-", "error_message": lost() }));
                let good = r["status"] == "completed";
                failed += usize::from(!good);
                let how = if good { "সম্পন্ন হয়েছে".to_string() } else { format!("ব্যর্থ হয়েছে: {}", text(&r, "error_message")) };
                done = done.log(if good { "BACKUP_CREATED" } else { "BACKUP_FAILED" }, format!("{k} ব্যাকআপ {how} ({})", text(&r, "filename")));
                done = done.job(audit("BACKUP_CREATED", "backup", !good, if good { "low" } else { "medium" }, json!({ "type": k, "filename": r["filename"], "error": r["error_message"] })));
            }
            done.to = format!("{PAGE}?created={}{}", kinds.len(), if failed > 0 { format!("&error={failed}_failed") } else { String::new() });
            done
        }
        Act::Delete(id) => {
            let r = one(pool, id).await.unwrap_or_default();
            if !r.is_object() || remove(pool, &r).await.is_none() {
                return Done::to(format!("{PAGE}?error=delete_failed"));
            }
            Done::to(PAGE).log("BACKUP_DELETED", format!("{} ব্যাকআপ ডিলিট করা হয়েছে ({})", text(&r, "type"), text(&r, "filename")))
        }
        Act::Download(id) => {
            let r = one(pool, id).await.unwrap_or_default();
            let file = if r["status"] == "completed" { read(&r).await } else { Err(String::new()) };
            match file {
                Ok(b) => Done { file: Some((text(&r, "filename"), b)), ..Done::default() }.log("BACKUP_DOWNLOADED", format!("{} ব্যাকআপ ডাউনলোড হয়েছে ({})", text(&r, "type"), text(&r, "filename"))),
                Err(e) => {
                    eprintln!("[backup] ডাউনলোড #{id}: {e}");
                    Done::to(PAGE).fail(say.get("admin_backup_not_found"))
                }
            }
        }
        Act::Upload(b) => match import(pool, &b, &by).await {
            Ok(r) => Done::to(PAGE).say(say.get("abk_upload_done")).log("BACKUP_UPLOADED", format!("{} ব্যাকআপ ফাইল আপলোড হয়েছে ({})", text(&r, "type"), text(&r, "filename"))),
            Err(e) => Done::to(PAGE).fail(e),
        },
        Act::Restore(id) => {
            let r = one(pool, id).await.unwrap_or_default();
            if !r.is_object() {
                return Done::to(format!("{PAGE}?error=not_found"));
            }
            match restore(pool, &r).await {
                Ok(b) => {
                    let n: i64 = b.skipped.values().filter_map(Value::as_i64).sum();
                    let mut shown = b.put.clone();
                    if n > 0 {
                        shown.insert("_skipped".into(), b.skipped.clone().into());
                    }
                    let action = if n > 0 { "BACKUP_RESTORE_PARTIAL" } else { "BACKUP_RESTORED" };
                    let kind = text(&r, "type");
                    let skipped: Value = if n > 0 { b.skipped.into() } else { Value::Null };
                    Done::to(if n > 0 { format!("{PAGE}?restored={kind}&skipped={n}&error=restore_partial") } else { format!("{PAGE}?restored={kind}") })
                        .log(action, format!("{kind} ব্যাকআপ রিস্টোর করা হয়েছে ({}) — {}", text(&r, "filename"), Value::from(shown).to_string().chars().take(300).collect::<String>()))
                        .job(audit(action, "restore", n > 0, "critical", json!({ "backupId": id.to_string(), "type": kind, "filename": r["filename"], "skipped": skipped })))
                        .job(json!(["settings"]))
                }
                Err(e) => {
                    eprintln!("[backup] রিস্টোর #{id}: {e}");
                    Done::to(format!("{PAGE}?error=restore_failed")).log("BACKUP_RESTORE_FAILED", format!("রিস্টোর ব্যর্থ (#{id}): {e}")).job(audit("BACKUP_RESTORE_FAILED", "restore", true, "critical", json!({ "backupId": id.to_string(), "error": e })))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small() {
        assert!(path("db-1-a.bak").is_ok());
        for bad in ["", ".", "..", "../x", "a/b", "/etc/passwd", "a b"] {
            assert!(path(bad).is_err(), "{bad}");
        }
        assert_eq!(quiet(&format!("ভুল  {}\n শেষ", "a".repeat(30))), "ভুল *** শেষ");
        let name = |s: &str| { let mut v = Value::from(s); holder(&mut v); v };
        assert_eq!((name(" আব্দুল  করিম "), name("X Æ A-12"), name("a"), name("John O'Neil")), ("আব্দুল করিম".into(), Value::Null, Value::Null, "John O'Neil".into()));
        let (flag, body) = unpack(&[2, 9, 9]).unwrap();
        assert_eq!((flag, body), (2, vec![9, 9]));
        assert!(unpack(&[7]).is_err() && unpack(&[]).is_err() && unpack(&[1, 2]).is_err());
    }
}
