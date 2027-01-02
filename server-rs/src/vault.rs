//! ব্যাকআপ (services/backupManager.js, restorePlan.js): ডাটাবেস, আপলোড ও সেটিং। ফাইল gzip করে AES-256-GCM-এ বন্ধ; আগের (Node-এর)
//! ফাইলও খোলে। টেবিলের ক্রম আর ঘরের ধরন ডাটাবেস থেকেই পড়া, তাই নতুন টেবিল যোগ হলে কিছু বদলাতে হয় না।
//!
//! ফেরানো: খালি সাইটে হুবহু, চালু সাইটে শুধু যে সারি নেই; দুটোই এক ট্রানজ্যাকশনে। টাকার টেবিলের একটা সারিও হারালে বাতিল।
//! ফাইল কখনো পুরোটা মেমোরিতে ওঠে না: অল্প অল্প করে পড়া হয়। যে টেবিলগুলো একে অন্যকে ধরে রাখে (users ও agents), তাদের সেই ঘরগুলো শেষে বসে।
use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use livo_core::js;
use serde::de::{DeserializeSeed, Error as _, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::{json, value::RawValue, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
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
fn raw_key(name: &str) -> Res<Option<[u8; 32]>> {
    let raw = std::env::var(name).unwrap_or_default();
    if raw.is_empty() {
        return Ok(None);
    }
    if js::len16(&raw) < 16 && production() {
        return Err("BACKUP_ENCRYPTION_KEY খুব ছোট — অন্তত 16 অক্ষর দরকার।".into());
    }
    let mut k = <[u8; 32]>::default();
    let p = scrypt::Params::new(14, 8, 1, 32).map_err(|e| e.to_string())?;
    scrypt::scrypt(raw.as_bytes(), b"bet420-backup-salt", &p, &mut k).map_err(|e| e.to_string())?;
    Ok(Some(k))
}
pub fn sealed() -> bool {
    raw_key("BACKUP_ENCRYPTION_KEY").is_ok_and(|k| k.is_some())
}
/// AES-256-GCM, টুকরো টুকরো করে: ring পুরো ফাইল একসাথে মেমোরিতে চায়, তাতে ছোট সার্ভার (৫১২ MB) পড়ে যায়
struct Lock {
    stream: ctr::Ctr32BE<aes::Aes256>,
    hash: ghash::GHash,
    /// স্বাক্ষরে মেশে
    mask: [u8; 16],
    /// ১৬ বাইট পুরো হয়নি এমন শেষটুকু
    rest: Vec<u8>,
    size: u64,
}
impl Lock {
    fn new(key: &[u8; 32], iv: &[u8; 12]) -> Lock {
        use ctr::cipher::{BlockCipherEncrypt, KeyIvInit, StreamCipher};
        use ghash::universal_hash::KeyInit;
        // স্বাক্ষরের চাবি: ফাঁকা খণ্ডের তালা (GCM-এর নিয়ম)
        let mut hash_key = aes::Block::default();
        aes::Aes256::new(key.into()).encrypt_block(&mut hash_key);
        let first: [u8; 16] = std::array::from_fn(|i| iv.get(i).copied().unwrap_or(u8::from(i == 15)));
        // প্রথম খণ্ড স্বাক্ষরের, পরেরগুলো লেখার
        let mut stream = ctr::Ctr32BE::<aes::Aes256>::new(key.into(), &first.into());
        let mut mask = <[u8; 16]>::default();
        stream.apply_keystream(&mut mask);
        Lock { stream, hash: ghash::GHash::new(&hash_key), mask, rest: Vec::with_capacity(16), size: 0 }
    }
    fn seal(&mut self, part: &mut [u8]) {
        use ctr::cipher::StreamCipher;
        self.stream.apply_keystream(part);
        self.count(part);
    }
    /// খোলা: স্বাক্ষর বন্ধ লেখার উপর, তাই আগে গোনা
    fn open(&mut self, part: &mut [u8]) {
        use ctr::cipher::StreamCipher;
        self.count(part);
        self.stream.apply_keystream(part);
    }
    fn count(&mut self, mut part: &[u8]) {
        use ghash::universal_hash::UniversalHash;
        self.size += part.len() as u64;
        if !self.rest.is_empty() {
            let n = part.len().min(16 - self.rest.len());
            self.rest.extend_from_slice(&part[..n]);
            part = &part[n..];
            if self.rest.len() < 16 {
                return;
            }
            self.hash.update_padded(&self.rest);
            self.rest.clear();
        }
        let whole = part.len() / 16 * 16;
        self.hash.update_padded(&part[..whole]);
        self.rest.extend_from_slice(&part[whole..]);
    }
    fn tag(mut self) -> [u8; 16] {
        use ghash::universal_hash::UniversalHash;
        self.hash.update_padded(&self.rest);
        let mut end = [0u8; 16];
        end[8..].copy_from_slice(&(self.size * 8).to_be_bytes());
        self.hash.update_padded(&end);
        let mut out: [u8; 16] = self.hash.finalize().into();
        out.iter_mut().zip(self.mask).for_each(|(a, b)| *a ^= b);
        out
    }
}
/// ব্যাকআপ ফাইল, লেখা হতে হতেই ডিস্কে যায়: [flag][iv][স্বাক্ষর][ভেতরটা]; কী না থাকলে (ডেভেলপমেন্ট) [flag][ভেতরটা]
struct Out {
    file: BufWriter<std::fs::File>,
    lock: Option<Lock>,
    part: Vec<u8>,
}
impl Out {
    /// flag: খোলা ফাইলের প্রথম বাইট; বন্ধ করলে এক বেশি
    fn new(path: &Path, flag: u8) -> Res<Out> {
        let key = raw_key("BACKUP_ENCRYPTION_KEY")?;
        if key.is_none() && production() {
            return Err("BACKUP_ENCRYPTION_KEY সেট করা নেই — প্রোডাকশনে এনক্রিপশন ছাড়া ব্যাকআপ নেওয়া হয় না।".into());
        }
        let mut file = BufWriter::with_capacity(64 * 1024, std::fs::File::create(path).map_err(io)?);
        let lock = match key {
            Some(k) => {
                let mut iv = [0u8; 12];
                getrandom::fill(&mut iv).map_err(|e| e.to_string())?;
                file.write_all(&[&[flag + 1][..], &iv, &[0; 16]].concat()).map_err(io)?;
                Some(Lock::new(&k, &iv))
            }
            None => {
                file.write_all(&[flag]).map_err(io)?;
                None
            }
        };
        Ok(Out { file, lock, part: Vec::new() })
    }
    fn close(self) -> Res<()> {
        let mut f = self.file.into_inner().map_err(|e| io(e.into_error()))?;
        if let Some(l) = self.lock {
            f.seek(SeekFrom::Start(13)).map_err(io)?;
            f.write_all(&l.tag()).map_err(io)?;
        }
        f.sync_all().map_err(io)
    }
}
impl Write for Out {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        let b = &b[..b.len().min(64 * 1024)];
        match &mut self.lock {
            Some(l) => {
                self.part.clear();
                self.part.extend_from_slice(b);
                l.seal(&mut self.part);
                self.file.write_all(&self.part)?;
            }
            None => self.file.write_all(b)?,
        }
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}
/// যাচাই করা ফাইল: স্বাক্ষর মিলেছে, চাবি জানা
#[derive(Clone)]
struct Sealed {
    path: PathBuf,
    /// খোলা অবস্থার flag
    flag: u8,
    lock: Option<([u8; 32], [u8; 12])>,
}
impl Sealed {
    /// পুরো ফাইলের স্বাক্ষর আগে মিলিয়ে নেওয়া হয়, তার আগে ভেতরের কিছুই কাজে লাগে না
    fn check(path: &Path) -> Res<Sealed> {
        let odd = || String::from("অজানা ব্যাকআপ ফরম্যাট — ফাইল কারাপ্টেড হতে পারে।");
        let mut f = std::fs::File::open(path).map_err(io)?;
        let mut head = [0u8; 29];
        f.read_exact(&mut head[..1]).map_err(|_| odd())?;
        match head[0] {
            flag @ (0 | 2) => return Ok(Sealed { path: path.into(), flag, lock: None }),
            1 | 3 => f.read_exact(&mut head[1..]).map_err(|_| odd())?,
            _ => return Err(odd()),
        }
        let iv: [u8; 12] = head[1..13].try_into().map_err(|_| odd())?;
        let mut why = String::from("এই ব্যাকআপটি এনক্রিপ্টেড কিন্তু BACKUP_ENCRYPTION_KEY সেট নেই।");
        let mut part = vec![0u8; 64 * 1024];
        for name in ["BACKUP_ENCRYPTION_KEY", "BACKUP_ENCRYPTION_KEY_PREVIOUS"] {
            let Some(key) = raw_key(name)? else { continue };
            f.seek(SeekFrom::Start(29)).map_err(io)?;
            let mut lock = Lock::new(&key, &iv);
            loop {
                let n = f.read(&mut part).map_err(io)?;
                if n == 0 {
                    break;
                }
                lock.count(&part[..n]);
            }
            if lock.tag() == head[13..29] {
                return Ok(Sealed { path: path.into(), flag: head[0] - 1, lock: Some((key, iv)) });
            }
            why = "ফাইলটা এই চাবি দিয়ে খোলে না।".into();
        }
        Err(why)
    }
    /// ভেতরের gzip, পড়তে পড়তে খোলে
    fn inside(&self) -> Res<Inside> {
        let mut file = std::fs::File::open(&self.path).map_err(io)?;
        file.seek(SeekFrom::Start(if self.lock.is_some() { 29 } else { 1 })).map_err(io)?;
        Ok(Inside { file, lock: self.lock.map(|(k, iv)| Lock::new(&k, &iv)) })
    }
}
struct Inside {
    file: std::fs::File,
    lock: Option<Lock>,
}
impl Read for Inside {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        let n = self.file.read(b)?;
        if let Some(l) = &mut self.lock {
            l.open(&mut b[..n]);
        }
        Ok(n)
    }
}

/// (আকার, sha256), ফাইলটা মেমোরিতে না তুলে
fn measure(path: &Path) -> std::io::Result<(i64, String)> {
    let (mut f, mut h, mut part, mut size) = (std::fs::File::open(path)?, Sha256::new(), vec![0u8; 64 * 1024], 0);
    loop {
        let n = f.read(&mut part)?;
        if n == 0 {
            return Ok((size, h.finalize().iter().map(|b| format!("{b:02x}")).collect()));
        }
        h.update(&part[..n]);
        size += n as i64;
    }
}

// ---------- টেবিলের তালিকা ----------
#[derive(Default)]
struct Table {
    /// (নাম, পুরো ধরন, সাধারণ ধরন)
    columns: Vec<(String, String, String)>,
    keys: Vec<String>,
    serials: Vec<(String, String)>,
    parents: BTreeSet<String>,
    /// (ঘর, কোন টেবিলে বাঁধা, ফাঁকা রাখা যায় কি না); নিজের টেবিলও
    links: Vec<(String, String, bool)>,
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
             (SELECT format_type(a.atttypid, a.atttypmod) FROM pg_attribute a WHERE a.attrelid = (quote_ident(c.table_schema) || '.' || quote_ident(c.table_name))::regclass AND a.attname = c.column_name) AS full, c.is_nullable = 'YES' AS free
        FROM information_schema.columns c JOIN information_schema.tables t USING (table_schema, table_name)
       WHERE c.table_schema = 'public' AND t.table_type = 'BASE TABLE' AND c.is_generated = 'NEVER' ORDER BY c.table_name, c.ordinal_position";
    let mut free: HashSet<(String, String)> = HashSet::new();
    for r in rows(db, cols, &[]).await? {
        if r["free"] == true {
            free.insert((js::string(&r["t"]), js::string(&r["c"])));
        }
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
        } else if let Some(p) = r["parent"].as_str() {
            for c in texts(&r["cols"]) {
                let empty = free.contains(&(js::string(&r["t"]), c.clone()));
                t.links.push((c, p.into(), empty));
            }
            if r["parent"] != r["t"] {
                t.parents.insert(p.into());
            }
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
/// একবারে মোটামুটি এতটুকু লেখা মেমোরিতে
const BITE: usize = 1024 * 1024;

/// এক সারি; bytes ঘরগুলো Node-এর Buffer-এর মতো
fn line(out: &mut Vec<u8>, r: &Value, bytes: &[&String]) -> Res<()> {
    let bad = |e: serde_json::Error| e.to_string();
    let Some(r) = r.as_object().filter(|_| !bytes.is_empty()) else { return serde_json::to_writer(out, r).map_err(bad) };
    for (i, (k, v)) in r.iter().enumerate() {
        out.push(if i > 0 { b',' } else { b'{' });
        serde_json::to_writer(&mut *out, k).map_err(bad)?;
        out.push(b':');
        match v.as_str().filter(|_| bytes.contains(&k)) {
            Some(hex) => {
                out.extend_from_slice(b"{\"type\":\"Buffer\",\"data\":[");
                for i in 0..hex.len() / 2 {
                    write!(out, "{}{}", if i > 0 { "," } else { "" }, u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).map_err(|e| e.to_string())?).map_err(io)?;
                }
                out.extend_from_slice(b"]}");
            }
            None => serde_json::to_writer(&mut *out, v).map_err(bad)?,
        }
    }
    out.extend_from_slice(if r.is_empty() { b"{}" } else { b"}" });
    Ok(())
}
/// এক মুহূর্তের ছবি: চলমান লেনদেনের মাঝের অবস্থা ধরা পড়ে না। সারি আসে অল্প অল্প করে, পুরো টেবিল কখনো মেমোরিতে ওঠে না
/// ব্যাকআপে যা থাকার কথা, ডাটাবেসের ঠিক সেই মুহূর্তের হিসাব: টেবিলে কত সারি, ব্যালেন্স ও খাতার যোগফল (পয়সা)
#[derive(Default, PartialEq, Debug, Clone)]
struct Tally {
    rows: BTreeMap<String, u64>,
    coins: i128,
    ledger: i128,
}
/// "12.50" বা 12.5 → পয়সা; ভগ্নাংশ হারায় না, তাই float নয়
fn paisa(v: &Value) -> Option<i128> {
    let t = match v {
        Value::Null => return Some(0),
        Value::String(s) => s.clone(),
        n => n.to_string(),
    };
    let (minus, t) = t.strip_prefix('-').map_or((false, t.as_str()), |r| (true, r));
    let (whole, part) = t.split_once('.').unwrap_or((t, ""));
    if part.len() > 2 && part[2..].bytes().any(|b| b != b'0') {
        return None;
    }
    let n = whole.parse::<i128>().ok()? * 100 + format!("{part:0<2}").get(..2)?.parse::<i128>().ok()?;
    Some(if minus { -n } else { n })
}
async fn dump(db: &Client, to: &mut Out) -> Res<Tally> {
    db.batch_execute("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY; SELECT set_config('app.scope', 'backup', true)").await.noted().ok_or_else(lost)?;
    let work = async {
        let p = plan(db).await.ok_or_else(lost)?;
        // দ্রুতটা: ছোট সার্ভারে CPU-ই সবচেয়ে কম
        let mut z = GzEncoder::new(to, Compression::fast());
        let mut sizes: Vec<(usize, usize, &str)> = Vec::new();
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
            let unread = || format!("{name}: পড়া যায়নি");
            write!(z, "{}{}:[", if i > 0 { "," } else { "" }, Value::from(name.as_str())).map_err(io)?;
            db.batch_execute(&format!("DECLARE vault_rows NO SCROLL CURSOR FOR SELECT {} FROM {}", list.join(", "), ident(name))).await.noted().ok_or_else(unread)?;
            // ফাইল রাখা টেবিলে এক সারিই অনেক বড় হতে পারে
            let (mut take, mut count, mut size, mut text) = (if bytes.is_empty() { 50 } else { 1 }, 0, 0, Vec::new());
            loop {
                let some = rows(db, &format!("FETCH {take} FROM vault_rows"), &[]).await.ok_or_else(unread)?;
                if some.is_empty() {
                    break;
                }
                let got = some.len();
                text.clear();
                for r in some {
                    if count > 0 {
                        text.push(b',');
                    }
                    line(&mut text, &r, &bytes)?;
                    count += 1;
                }
                z.write_all(&text).map_err(io)?;
                size += text.len();
                if got < take {
                    break;
                }
                if bytes.is_empty() {
                    take = (BITE / (text.len() / got).max(1)).clamp(1, take * 4).min(2000);
                }
            }
            db.batch_execute("CLOSE vault_rows").await.noted().ok_or_else(unread)?;
            z.write_all(b"]").map_err(io)?;
            sizes.push((size, count, name));
        }
        z.write_all(b"}}").map_err(io)?;
        z.finish().map_err(io)?;
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        let big: Vec<String> = sizes.iter().take(5).map(|(b, n, t)| format!("{t} {:.1} MB ({n} সারি)", *b as f64 / 1048576.0)).collect();
        println!("🗄️ ব্যাকআপে সবচেয়ে বড় টেবিল: {}", big.join(", "));
        // একই মুহূর্তের ছবিতে ডাটাবেস নিজে গোনে; ফাইলে লেখা সংখ্যার ওপর ভরসা নয়
        let mut all = Tally::default();
        for (_, _, name) in &sizes {
            let n = first(db, &format!("SELECT COUNT(*)::text AS n FROM {}", ident(name)), &[]).await.and_then(|r| r["n"].as_str()?.parse().ok()).ok_or_else(|| format!("{name}: গোনা যায়নি"))?;
            all.rows.insert((*name).into(), n);
        }
        let sums = first(db, "SELECT (SELECT COALESCE(SUM(coins), 0) FROM users)::text AS a, (SELECT COALESCE(SUM(amount), 0) FROM coin_transactions)::text AS b", &[]).await.ok_or_else(lost)?;
        (all.coins, all.ledger) = paisa(&sums["a"]).zip(paisa(&sums["b"])).ok_or_else(lost)?;
        Ok(all)
    };
    let out = work.await;
    db.batch_execute("ROLLBACK").await.noted();
    out
}
async fn uploads(to: &mut Out) -> Res<()> {
    let public = root().join("public");
    if !public.join("uploads").is_dir() {
        return Err("public/uploads ফোল্ডার পাওয়া যায়নি — কিছু ব্যাকআপ করার নেই।".into());
    }
    let mut tar = tokio::process::Command::new("tar").arg("-C").arg(public).args(["-czf", "-", "uploads"]).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).kill_on_drop(true).spawn().map_err(io)?;
    let mut from = tar.stdout.take().ok_or("tar")?;
    let mut part = vec![0u8; 64 * 1024];
    loop {
        let n = tokio::io::AsyncReadExt::read(&mut from, &mut part).await.map_err(io)?;
        if n == 0 {
            break;
        }
        to.write_all(&part[..n]).map_err(io)?;
    }
    let done = tar.wait().await.map_err(io)?;
    if done.success() { Ok(()) } else { Err(format!("tar exited with code {}", done.code().unwrap_or(-1))) }
}
async fn config(db: &Client, to: &mut Out) -> Res<()> {
    // শুধু নাম, কোনো গোপন মান নয়
    let names: Vec<String> = std::fs::read_to_string(root().join(".env.example")).unwrap_or_default().lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).filter_map(|l| l.split_once('=')).map(|(k, _)| k.into()).collect();
    let mut set = rows(db, "SELECT key, value, updated_at FROM site_settings ORDER BY key", &[]).await.ok_or_else(lost)?;
    set.iter_mut().for_each(crate::admin::stamps);
    let v = json!({ "type": "config", "generated_at": wire::now_iso(), "node_version": null, "app_version": *crate::state::VERSION, "env_var_names": names, "site_settings": set });
    let mut z = GzEncoder::new(to, Compression::new(6));
    z.write_all(v.to_string().as_bytes()).map_err(io)?;
    z.finish().map(|_| ()).map_err(io)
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
fn proved(path: &Path, kind: &str, want: Option<&Tally>) -> Res<()> {
    let f = Sealed::check(path)?;
    if kind == "uploads" {
        return Ok(());
    }
    let s = survey(&f)?;
    let has = |t: &str| s.tables.iter().any(|n| n == t);
    if s.kind != kind || (kind == "database" && !(has("users") && has("coin_transactions") && has("payment_requests"))) {
        return Err("দরকারি টেবিল নেই".into());
    }
    let Some(want) = want else { return Ok(()) };
    if let Some((t, n)) = want.rows.iter().find(|(t, n)| s.tally.rows.get(*t).copied().unwrap_or(0) != **n) {
        return Err(format!("{t}: ডাটাবেসে {n} সারি, ফাইলে {}", s.tally.rows.get(t).copied().unwrap_or(0)));
    }
    if (s.tally.coins, s.tally.ledger) != (want.coins, want.ledger) {
        return Err("ব্যালেন্স বা খাতার যোগফল ডাটাবেসের সাথে মেলে না".into());
    }
    println!("🗄️ ব্যাকআপ চাবি দিয়ে খুলে মেলানো: {} টেবিল, {} সারি, ব্যালেন্স ও খাতার যোগফল ডাটাবেসের সমান", want.rows.len(), want.rows.values().sum::<u64>());
    Ok(())
}
/// সার্ভারের ডিস্ক প্রতি ডিপ্লয়ে মোছে, তাই ইচ্ছা করলে (BACKUP_TO_TELEGRAM=true) এনক্রিপ্ট করা ফাইলটা মালিকের Telegram-এ
async fn away(pool: &Arc<Db>, r: &Value) -> Res<()> {
    if !sealed() {
        return Err("এনক্রিপ্ট করা নয়, তাই পাঠানো হয়নি".into());
    }
    let (path, size) = ready(r)?;
    // Telegram বটের সীমা ৫০ MB
    if size > 49 * 1024 * 1024 {
        return Err("ফাইল ৪৯ MB-র বড়".into());
    }
    let bytes = tokio::fs::read(path).await.map_err(io)?;
    let (name, note) = (r["filename"].as_str().unwrap_or("backup.bak"), format!("🗄️ এনক্রিপ্ট করা ডাটাবেস ব্যাকআপ {}", wire::now_iso()));
    // উত্তর না এলে ফাইল গেছে কি না জানা যায় না; একই ফাইল দুবার যাওয়া একবারও না যাওয়ার চেয়ে ভালো
    let mut tried = 0;
    loop {
        tried += 1;
        match wire::file(pool, name, &bytes, &note).await {
            Ok(()) => return Ok(()),
            Err((why, again)) if !again || tried == 3 => return Err(format!("{why} ({tried} বার চেষ্টা)")),
            Err((why, _)) => {
                eprintln!("⚠️ ব্যাকআপ পাঠানো যায়নি ({tried}/3): {why}; আবার চেষ্টা হবে");
                tokio::time::sleep(Duration::from_secs(20 * tried)).await;
            }
        }
    }
}
/// kind: database, uploads, config; ব্যর্থ হলেও তালিকায় ওঠে
pub async fn make(pool: &Arc<Db>, kind: &str, by: &By<'_>) -> Option<Value> {
    let work = async {
        let name = fresh_name(kind)?;
        tokio::fs::create_dir_all(dir()).await.map_err(io)?;
        // শেষ না হওয়া ফাইল আসল নামে কখনো থাকে না
        let (path, half) = (dir().join(&name), dir().join(format!("{name}.part")));
        let fill = async {
            let mut out = Out::new(&half, if kind == "uploads" { 2 } else { 0 })?;
            let mut want = None;
            match kind {
                "uploads" => uploads(&mut out).await?,
                "config" => config(&**pool.get().await.ok_or_else(lost)?, &mut out).await?,
                _ => want = Some(dump(&**pool.get().await.ok_or_else(lost)?, &mut out).await?),
            }
            out.close()?;
            let (size, sum) = measure(&half).map_err(io)?;
            // যা লেখা হলো তা চাবি দিয়ে খোলে ও পুরোটা পড়া যায় কি না; নইলে দরকারের দিনে জানা যেত
            let (look, is) = (half.clone(), kind.to_string());
            aside(move || proved(&look, &is, want.as_ref())).await.map_err(|e| format!("ব্যাকআপ যাচাইয়ে পাস করেনি: {e}"))?;
            std::fs::rename(&half, &path).map_err(io)?;
            Ok((size, sum))
        };
        match fill.await {
            Ok((size, sum)) => Ok((name, size, sum)),
            Err(e) => {
                std::fs::remove_file(&half).ok();
                Err(e)
            }
        }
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
/// নামানোর জন্য: শুধু মিলিয়ে দেখা, মেমোরিতে তোলা নয়
fn ready(r: &Value) -> Res<(PathBuf, u64)> {
    let p = path(r["filename"].as_str().unwrap_or(""))?;
    let (size, sum) = measure(&p).map_err(|_| "ব্যাকআপ ফাইল ডিস্কে পাওয়া যায়নি।")?;
    if r["checksum"].as_str().is_some_and(|c| c != sum) {
        return Err("Checksum মিলছে না — ফাইলটি কারাপ্টেড বা পরিবর্তিত হয়ে থাকতে পারে।".into());
    }
    Ok((p, size as u64))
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
    let (file, _) = ready(r)?;
    let file = aside(move || Sealed::check(&file)).await?;
    let mut back = Back::default();
    match r["type"].as_str().unwrap_or("") {
        "uploads" => {
            aside(move || {
                let mut tar = std::process::Command::new("tar").arg("-C").arg(root().join("public")).args(["-xzf", "-"]).stdin(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn().map_err(io)?;
                let sent = tar.stdin.take().map(|mut to| std::io::copy(&mut file.inside()?, &mut to).map_err(io));
                let done = tar.wait().map_err(io)?;
                if !done.success() {
                    return Err(format!("tar extract exited with code {}", done.code().unwrap_or(-1)));
                }
                sent.transpose().map(|_| ())
            })
            .await?;
        }
        "config" => {
            let v: Value = aside(move || serde_json::from_reader(GzDecoder::new(file.inside()?)).map_err(|_| misshapen())).await?;
            if v["type"] != "config" {
                return Err(misshapen());
            }
            let db = pool.get().await.ok_or_else(lost)?;
            for s in v["site_settings"].as_array().ok_or("কনফিগ ব্যাকআপের গঠন মেলেনি।")? {
                db.execute("INSERT INTO site_settings (key, value, updated_at) VALUES ($1, $2, NOW()) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()", &[&s["key"].as_str(), &s["value"].as_str()]).await.noted().ok_or_else(lost)?;
            }
            back.put.insert("restoredSettings".into(), v["site_settings"].as_array().map_or(0, Vec::len).into());
        }
        _ => back = database(pool, file, id).await?,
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
const SPARE: &str = "রিস্টোরের আগের কপি";
/// রিস্টোরের ঠিক আগে একই ধরনের ব্যাকআপ; এমন শেষ ৩টা থাকে
async fn spare(pool: &Arc<Db>, r: &Value, by: &By<'_>) -> Res<()> {
    let kind = r["type"].as_str().unwrap_or("database");
    ready(r)?;
    let name = format!("{} ({SPARE})", by.name.unwrap_or("admin"));
    let made = make(pool, kind, &By { source: "manual", id: by.id, name: Some(&name) }).await.ok_or_else(lost)?;
    if made["status"] != "completed" {
        return Err(format!("রিস্টোরের আগে এখনকার অবস্থার কপি রাখা যায়নি, তাই কিছুই বদলানো হয়নি: {}", made["error_message"].as_str().unwrap_or("")));
    }
    let old = async { rows(&**pool.get().await?, "SELECT * FROM backup_history WHERE type = $1 AND created_by_username LIKE $2 AND id <> $3 ORDER BY created_at DESC OFFSET 3", &[&kind, &format!("%({SPARE})"), &(r["id"].as_i64()? as i32)]).await };
    for o in old.await.unwrap_or_default() {
        remove(pool, &o).await;
    }
    Ok(())
}
fn misshapen() -> String {
    "ব্যাকআপ ফাইলের গঠন প্রত্যাশিত ফরম্যাটের সাথে মেলেনি।".into()
}
/// ফাইল পড়া ও খোলার ভারী কাজ অনুরোধের থ্রেডের বাইরে
async fn aside<T: Send + 'static>(f: impl FnOnce() -> Res<T> + Send + 'static) -> Res<T> {
    tokio::task::spawn_blocking(f).await.map_err(|_| "কাজটা মাঝপথে থেমে গেছে".to_string())?
}

/// ডাটাবেসের ব্যাকআপ একবার আগাগোড়া পড়া। start: টেবিল শুরু, false দিলে তার সারি বাদ; row: প্রতিটা সারি। উত্তর: ফাইলের ধরন
struct Walk<'a> {
    start: &'a mut dyn FnMut(&str) -> Res<bool>,
    row: &'a mut dyn FnMut(&str, &RawValue) -> Res<()>,
    kind: String,
}
struct Tables<'a, 'b>(&'a mut Walk<'b>);
struct Rows<'a, 'b>(&'a mut Walk<'b>, String);
impl Walk<'_> {
    fn go(mut self, file: &Sealed) -> Res<String> {
        let mut d = serde_json::Deserializer::from_reader(std::io::BufReader::with_capacity(64 * 1024, GzDecoder::new(file.inside()?)));
        let whole = serde::Deserializer::deserialize_map(&mut d, &mut self).and_then(|()| d.end());
        // নিজের কাজের ভুল হলে সেই লেখাটাই ফেরে
        whole.map_err(|e| if e.is_data() && !e.to_string().starts_with("invalid") { e.to_string().split(" at line ").next().unwrap_or("").into() } else { misshapen() })?;
        Ok(self.kind)
    }
}
impl<'de> Visitor<'de> for &mut Walk<'_> {
    type Value = ();
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("backup")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<(), A::Error> {
        while let Some(k) = m.next_key::<String>()? {
            match k.as_str() {
                "type" => self.kind = m.next_value()?,
                "tables" => m.next_value_seed(Tables(self))?,
                _ => m.next_value::<IgnoredAny>().map(|_| ())?,
            }
        }
        Ok(())
    }
}
impl<'de> DeserializeSeed<'de> for Tables<'_, '_> {
    type Value = ();
    fn deserialize<D: serde::Deserializer<'de>>(self, d: D) -> Result<(), D::Error> {
        d.deserialize_map(self)
    }
}
impl<'de> Visitor<'de> for Tables<'_, '_> {
    type Value = ();
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("tables")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<(), A::Error> {
        while let Some(name) = m.next_key::<String>()? {
            if (self.0.start)(&name).map_err(A::Error::custom)? {
                m.next_value_seed(Rows(self.0, name))?;
            } else {
                m.next_value::<IgnoredAny>()?;
            }
        }
        Ok(())
    }
}
impl<'de> DeserializeSeed<'de> for Rows<'_, '_> {
    type Value = ();
    fn deserialize<D: serde::Deserializer<'de>>(self, d: D) -> Result<(), D::Error> {
        d.deserialize_seq(self)
    }
}
impl<'de> Visitor<'de> for Rows<'_, '_> {
    type Value = ();
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("rows")
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut q: A) -> Result<(), A::Error> {
        while let Some(r) = q.next_element::<Box<RawValue>>()? {
            (self.0.row)(&self.1, &r).map_err(A::Error::custom)?;
        }
        Ok(())
    }
}

/// ডাটাবেসে হাত দেওয়ার আগে পুরো ফাইল একবার দেখা: ধরন, টেবিলের ক্রম, আর কে কোন নম্বরে
#[derive(Default)]
struct Survey {
    kind: String,
    tables: Vec<String>,
    people: Vec<Value>,
    tally: Tally,
}
fn survey(file: &Sealed) -> Res<Survey> {
    let mut out = Survey::default();
    let (tables, people, tally) = (&mut out.tables, &mut out.people, &mut out.tally);
    out.kind = Walk {
        kind: String::new(),
        start: &mut |t| {
            tables.push(t.into());
            Ok(true)
        },
        row: &mut |t, r| {
            match tally.rows.get_mut(t) {
                Some(n) => *n += 1,
                None => {
                    tally.rows.insert(t.into(), 1);
                }
            }
            // পুরনো বা অন্য রকম ফাইলে ঘর না থাকলে বা না মিললে এখানে থামে না; তৈরির সময় যোগফল মেলানোতেই ধরা পড়ে
            if t == "coin_transactions" {
                let line: BTreeMap<&str, &RawValue> = serde_json::from_str(r.get()).unwrap_or_default();
                tally.ledger += line.get("amount").and_then(|v| serde_json::from_str(v.get()).ok()).and_then(|v: Value| paisa(&v)).unwrap_or(0);
            }
            if t == "users" {
                let u: Value = serde_json::from_str(r.get()).map_err(|_| misshapen())?;
                tally.coins += paisa(&u["coins"]).unwrap_or(0);
                if !u["created_at"].is_null() {
                    people.push(json!({ "id": u["id"], "at": u["created_at"] }));
                }
            }
            Ok(())
        },
    }
    .go(file)?;
    Ok(out)
}
type Row = Map<String, Value>;
enum Piece {
    Table(String),
    Rows(Vec<Row>),
}
/// bytes ঘর Node-এর Buffer হয়ে আসে, [1,2,…]; বড় ছবিতে প্রতিটা বাইট আলাদা Value হলে মেমোরি ভরে যায়, তাই লেখা থেকেই hex
fn unpacked(r: &RawValue, bytes: &[String]) -> Res<Row> {
    if bytes.is_empty() {
        return serde_json::from_str(r.get()).map_err(|_| misshapen());
    }
    let cells: BTreeMap<String, Box<RawValue>> = serde_json::from_str(r.get()).map_err(|_| misshapen())?;
    let mut out = Row::new();
    for (k, v) in cells {
        let list = v.get().find('[').zip(v.get().rfind(']')).filter(|_| bytes.contains(&k)).map(|(a, b)| &v.get()[a + 1..b]);
        let v = match list {
            Some(l) => {
                let mut hex = String::with_capacity(l.len() / 2);
                for n in l.split(',').map(str::trim).filter(|n| !n.is_empty()) {
                    let n: u8 = n.parse().map_err(|_| misshapen())?;
                    hex.push(char::from(b"0123456789abcdef"[usize::from(n >> 4)]));
                    hex.push(char::from(b"0123456789abcdef"[usize::from(n & 15)]));
                }
                hex.into()
            }
            None => serde_json::from_str(v.get()).map_err(|_| misshapen())?,
        };
        out.insert(k, v);
    }
    Ok(out)
}
/// চাওয়া টেবিলগুলোর সারি অল্প অল্প করে পাঠায়; যে নেয় সে পিছিয়ে থাকলে পড়াও থামে
fn pieces(file: Sealed, now: HashSet<String>, bytes: BTreeMap<String, Vec<String>>) -> (tokio::sync::mpsc::Receiver<Piece>, tokio::task::JoinHandle<Res<()>>) {
    let (to, from) = tokio::sync::mpsc::channel(1);
    let none = Vec::new();
    let work = tokio::task::spawn_blocking(move || {
        let held: std::cell::RefCell<(Vec<Row>, usize)> = Default::default();
        let send = |p: Piece| to.blocking_send(p).map_err(|_| "থেমে গেছে".to_string());
        let flush = || -> Res<()> {
            let (rows, _) = held.take();
            if rows.is_empty() { Ok(()) } else { send(Piece::Rows(rows)) }
        };
        Walk {
            kind: String::new(),
            start: &mut |t| {
                flush()?;
                let on = now.contains(t);
                if on {
                    send(Piece::Table(t.into()))?;
                }
                Ok(on)
            },
            row: &mut |t, r| {
                let row = unpacked(r, bytes.get(t).unwrap_or(&none))?;
                let full = {
                    let mut h = held.borrow_mut();
                    h.0.push(row);
                    h.1 += r.get().len();
                    h.0.len() >= CHUNK || h.1 >= BITE
                };
                if full { flush() } else { Ok(()) }
            },
        }
        .go(&file)?;
        flush()
    });
    (from, work)
}
/// এক দফায় কোন টেবিলগুলো, আর কোনটার কোন ঘর শেষে বসবে
struct Turn {
    now: HashSet<String>,
    late: BTreeMap<String, Vec<String>>,
}
/// ফাইলের ক্রমে। যে ঘর এখনো না-ঢোকা টেবিলে (বা নিজেরটাতেই) বাঁধা সেটা ফাঁকা রেখে পরে বসে; ঘরটা ফাঁকা রাখা না গেলে টেবিলটা পরের দফায়
fn turns(p: &Plan, wanted: &[String]) -> Vec<Turn> {
    let (mut left, mut done, mut out): (Vec<&String>, HashSet<&str>, Vec<Turn>) = (wanted.iter().collect(), HashSet::new(), Vec::new());
    while !left.is_empty() {
        let mut turn = Turn { now: HashSet::new(), late: BTreeMap::new() };
        let mut force = false;
        loop {
            for t in &left {
                let waits = |parent: &String| *parent != **t && wanted.contains(parent) && !done.contains(parent.as_str());
                let links = &p.tables[*t].links;
                if !force && links.iter().any(|(_, parent, free)| !free && waits(parent)) {
                    continue;
                }
                let late: Vec<String> = links.iter().filter(|(_, parent, free)| *free && (parent == *t || waits(parent))).map(|(c, ..)| c.clone()).collect::<BTreeSet<_>>().into_iter().collect();
                turn.late.insert((*t).clone(), late);
                turn.now.insert((*t).clone());
                done.insert(t.as_str());
            }
            if !turn.now.is_empty() {
                break;
            }
            force = true;
        }
        left.retain(|t| !turn.now.contains(*t));
        out.push(turn);
    }
    out
}

async fn database(pool: &Arc<Db>, file: Sealed, id: i32) -> Res<Back> {
    let seen = {
        let file = file.clone();
        aside(move || survey(&file)).await?
    };
    if seen.kind != "database" || !seen.tables.iter().any(|t| t == "users") {
        return Err(misshapen());
    }
    // এই সংযোগে ভুল থাকলে সেটা আর কেউ পায় না
    let db = deadpool_postgres::Object::take(pool.get().await.ok_or_else(lost)?);
    db.batch_execute("SELECT set_config('app.scope', 'backup', false); SET statement_timeout = 0").await.noted().ok_or_else(lost)?;
    let p = plan(&db).await.ok_or_else(lost)?;
    let mut wanted: Vec<String> = seen.tables.into_iter().filter(|t| p.tables.contains_key(t) && !SKIP.contains(&t.as_str()) && !KEEP.contains(&t.as_str())).collect();
    let used = first(&*db, "SELECT EXISTS (SELECT 1 FROM users WHERE role <> 'admin') OR EXISTS (SELECT 1 FROM coin_transactions) OR EXISTS (SELECT 1 FROM payment_requests) AS used", &[]).await.ok_or_else(lost)?["used"] == true;
    let db = if used {
        same_people(&db, seen.people).await?;
        // পুরনো অপেক্ষমাণ কাজ চালু সাইটে আবার চলবে না
        // মালিক বসে শুধু Render থেকে; সীমিত ইউজার ওই টেবিলে লিখতেও পারে না
        wanted.retain(|t| t != "job_queue" && t != "owner_account");
        db
    } else {
        // খালি সাইটে লগ ও খাতার ডিফল্ট সারিও মুছতে হয়, সীমিত ইউজার তা পারে না; শুধু এই কাজটুকু মালিক ইউজারে
        match Db::for_owner() {
            Some(o) => {
                let o = deadpool_postgres::Object::take(o?.get().await.ok_or_else(lost)?);
                o.batch_execute("SET statement_timeout = 0").await.noted().ok_or_else(lost)?;
                o
            }
            None => db,
        }
    };
    db.batch_execute("BEGIN").await.noted().ok_or_else(lost)?;
    let work = async {
        if !used {
            clear(&db, &p, &wanted).await?;
        }
        let back = insert(&db, &p, &wanted, &file).await?;
        if !back.lost_money().is_empty() && !partial() {
            return Ok((back, false));
        }
        for t in wanted.iter().filter(|_| !used) {
            for (c, seq) in &p.tables[t].serials {
                db.execute(&format!("SELECT setval($1::text::regclass, GREATEST((SELECT COALESCE(MAX({}), 0) FROM {}), 1))", ident(c), ident(t)), &[seq]).await.map_err(|e| why(&e))?;
            }
        }
        Ok((back, true))
    };
    match work.await {
        Ok((back, keep)) => {
            db.batch_execute(if keep { "COMMIT" } else { "ROLLBACK" }).await.map_err(|e| why(&e))?;
            // মালিক বসার আগের ব্যাকআপ হলে পুরনো অ্যাডমিনেরা ফিরত; Render-এর মান থাকলে মালিক এখনই আবার বসে
            if keep && !used {
                crate::owner::ready(pool).await;
            }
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
/// ফাইলে যে টেবিল আছে সেগুলো, আর যারা সেগুলোতে বাঁধা, খালি করা
async fn clear(db: &Client, p: &Plan, wanted: &[String]) -> Res<()> {
    let mut gone: HashSet<&str> = wanted.iter().map(String::as_str).filter(|t| *t != "backup_history").collect();
    for t in &p.order {
        if t != "backup_history" && p.tables[t].parents.iter().any(|x| gone.contains(x.as_str())) {
            gone.insert(t);
        }
    }
    // একে অন্যকে ধরে রাখা টেবিলে আগে বাঁধন খোলা
    for (i, t) in p.order.iter().enumerate().filter(|(_, t)| gone.contains(t.as_str())) {
        for (c, parent, free) in &p.tables[t].links {
            if *free && p.order.iter().position(|x| x == parent).is_some_and(|n| n > i) {
                db.execute(&format!("UPDATE {} SET {c} = NULL WHERE {c} IS NOT NULL", ident(t), c = ident(c)), &[]).await.map_err(|e| format!("{t}: {}", why(&e)))?;
            }
        }
    }
    for t in p.order.iter().rev().filter(|t| gone.contains(t.as_str())) {
        db.execute(&format!("DELETE FROM {}", ident(t)), &[]).await.map_err(|e| format!("{t}: {}", why(&e)))?;
    }
    Ok(())
}
fn why(e: &tokio_postgres::Error) -> String {
    e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().into())
}
/// একই নম্বরে এখন অন্য কেউ থাকলে ফেরানো হয় না: একজনের টাকা আরেকজনের কাছে যেত
async fn same_people(db: &Client, people: Vec<Value>) -> Res<()> {
    let list = Value::from(people);
    let sql = "SELECT COUNT(*)::int AS n FROM jsonb_array_elements($1) e JOIN users u ON u.id = (e->>'id')::int WHERE u.created_at IS NOT NULL AND ABS(EXTRACT(EPOCH FROM u.created_at::timestamp - (e->>'at')::timestamp)) > 1";
    let n = first(db, sql, &[&list]).await.ok_or_else(lost)?["n"].as_i64().unwrap_or(1);
    if n > 0 { Err(format!("রিস্টোর বাতিল: {n}টা ইউজার-নম্বরে এখন অন্য অ্যাকাউন্ট আছে। এই ব্যাকআপ এই সাইটের নয়, বা সাইট খালি হওয়ার পর নতুন ইউজার এসেছে।")) } else { Ok(()) }
}
/// কার্ডের মালিকের নাম: শুধু অক্ষর, নইলে ঘরটা খালি (utils/holderName.js)
pub fn holder(v: &mut Value) {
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
/// ট্রানজ্যাকশনের ভেতরে একটা সারির ভুলে বাকি সব নষ্ট না হয়
async fn attempt(db: &Client, sql: &str, list: &Value) -> Res<u64> {
    db.batch_execute("SAVEPOINT r").await.map_err(|e| why(&e))?;
    let out = db.execute(sql, &[list]).await.map_err(|e| why(&e));
    db.batch_execute(if out.is_ok() { "RELEASE SAVEPOINT r" } else { "ROLLBACK TO SAVEPOINT r" }).await.map_err(|e| why(&e))?;
    out
}
/// যে টেবিলের সারি এখন আসছে
struct Now<'a> {
    name: String,
    table: &'a Table,
    late: Vec<String>,
    /// প্রথম সারি দেখে বানানো
    sql: Option<String>,
}
impl Now<'_> {
    fn keys(&self) -> Vec<String> {
        if self.name == "roles" { vec!["key".into()] } else { self.table.keys.clone() }
    }
    fn sql(&self, head: &Row) -> Option<String> {
        let cols: Vec<&(String, String, String)> = self.table.columns.iter().filter(|c| head.contains_key(&c.0)).collect();
        let keys = self.keys();
        let clash = if keys.is_empty() { "ON CONFLICT DO NOTHING".into() } else { format!("ON CONFLICT ({}) DO NOTHING", keys.iter().map(|k| ident(k)).collect::<Vec<_>>().join(", ")) };
        let value = |c: &&(String, String, String)| {
            let (k, full) = (format!("'{}'", c.0.replace('\'', "''")), &c.1);
            match c.2.as_str() {
                _ if self.late.contains(&c.0) => format!("NULL::{full}"),
                "json" | "jsonb" => format!("NULLIF(e->{k}, 'null'::jsonb)::{full}"),
                "ARRAY" => format!("CASE jsonb_typeof(e->{k}) WHEN 'array' THEN ARRAY(SELECT jsonb_array_elements_text(e->{k}))::{full} WHEN 'string' THEN (e->>{k})::{full} END"),
                "bytea" => format!("decode(e->>{k}, 'hex')"),
                _ => format!("(e->>{k})::{full}"),
            }
        };
        (!cols.is_empty()).then(|| {
            format!(
                "INSERT INTO {} ({}) SELECT {} FROM jsonb_array_elements($1) e {clash}",
                ident(&self.name),
                cols.iter().map(|c| ident(&c.0)).collect::<Vec<_>>().join(", "),
                cols.iter().map(value).collect::<Vec<_>>().join(", ")
            )
        })
    }
}
fn count(m: &mut Map<String, Value>, t: &str, n: u64) {
    let old = m.get(t).and_then(Value::as_u64).unwrap_or(0);
    m.insert(t.into(), (old + n).into());
}
async fn insert(db: &Client, p: &Plan, wanted: &[String], file: &Sealed) -> Res<Back> {
    let mut back = Back::default();
    // (টেবিল, ঘর) → (সারির নম্বর, যাকে ধরে)
    let mut links: BTreeMap<(String, String), Vec<(i64, i64)>> = BTreeMap::new();
    let number = |v: &Value| v.as_i64().or_else(|| v.as_str()?.parse().ok());
    for turn in turns(p, wanted) {
        let bytes = turn.now.iter().map(|t| (t.clone(), p.tables[t].columns.iter().filter(|c| c.2 == "bytea").map(|c| c.0.clone()).collect())).collect();
        let (mut from, reading) = pieces(file.clone(), turn.now.clone(), bytes);
        let mut now: Option<Now> = None;
        while let Some(piece) = from.recv().await {
            let mut list = match piece {
                Piece::Table(name) => {
                    back.put.insert(name.clone(), 0.into());
                    now = Some(Now { table: &p.tables[&name], late: turn.late.get(&name).cloned().unwrap_or_default(), sql: None, name });
                    continue;
                }
                Piece::Rows(l) => l,
            };
            let Some(t) = now.as_mut() else { continue };
            if t.sql.is_none() {
                t.sql = list.first().and_then(|head| t.sql(head));
                if t.name == "sms_settings" {
                    db.execute("DELETE FROM sms_settings WHERE updated_by IS NULL", &[]).await.map_err(|e| why(&e))?;
                }
            }
            let Some(sql) = &t.sql else {
                count(&mut back.skipped, &t.name, list.len() as u64);
                continue;
            };
            let key = t.keys().into_iter().next();
            for r in &mut list {
                if t.name == "bank_cards" {
                    if let Some(h) = r.get_mut("holder_name") {
                        holder(h);
                    }
                }
                for c in &t.late {
                    if let Some((k, v)) = key.as_ref().and_then(|k| number(r.get(k)?)).zip(r.get(c).and_then(number)) {
                        links.entry((t.name.clone(), c.clone())).or_default().push((k, v));
                    }
                }
            }
            let list: Vec<Value> = list.into_iter().map(Value::from).collect();
            let (rows, list) = (list.len(), Value::from(list));
            let mut put = 0;
            match attempt(db, sql, &list).await {
                Ok(n) => put = n,
                Err(e) if rows == 1 => {
                    eprintln!("[backup] {}: সারি বাদ — {e}", t.name);
                    count(&mut back.skipped, &t.name, 1);
                }
                Err(_) => {
                    for r in list.as_array().into_iter().flatten() {
                        match attempt(db, sql, &json!([r])).await {
                            Ok(n) => put += n,
                            Err(e) => {
                                eprintln!("[backup] {}: সারি বাদ — {e}", t.name);
                                count(&mut back.skipped, &t.name, 1);
                            }
                        }
                    }
                }
            }
            count(&mut back.put, &t.name, put);
        }
        reading.await.map_err(|_| "ফাইল পড়া মাঝপথে থেমে গেছে".to_string())??;
    }
    // সব টেবিল ঢোকার পরে বাকি ঘরগুলো
    for ((name, c), list) in &links {
        let Some(k) = p.tables[name].keys.first() else { continue };
        let sql = format!("UPDATE {} AS t SET {c} = (e->>1)::bigint FROM jsonb_array_elements($1) e WHERE t.{} = (e->>0)::bigint AND t.{c} IS NULL", ident(name), ident(k), c = ident(c));
        for part in list.chunks(CHUNK) {
            if attempt(db, &sql, &json!(part)).await.is_err() {
                for l in part {
                    if let Err(e) = attempt(db, &sql, &json!([l])).await {
                        eprintln!("[backup] {name}.{c}: {e}");
                        count(&mut back.skipped, name, 1);
                    }
                }
            }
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
    tokio::fs::create_dir_all(dir()).await.map_err(io)?;
    let half = dir().join(format!("{}.part", fresh_name("upload")?));
    let look = async {
        tokio::fs::write(&half, file).await.map_err(io)?;
        let path = half.clone();
        let kind = aside(move || {
            let f = Sealed::check(&path).map_err(broken)?;
            if f.flag == 2 {
                return Ok("uploads");
            }
            let kind = survey(&f).map_err(broken)?.kind;
            ["database", "config"].into_iter().find(|k| kind == *k).ok_or_else(foreign)
        })
        .await?;
        let name = fresh_name(kind)?;
        let (size, sum) = measure(&half).map_err(io)?;
        std::fs::rename(&half, dir().join(&name)).map_err(io)?;
        Ok((kind, name, size, sum))
    };
    let (kind, name, size, sum) = match look.await {
        Ok(v) => v,
        Err(e) => {
            std::fs::remove_file(&half).ok();
            return Err(e);
        }
    };
    record(pool, kind, by, &Ok((name, size, sum))).await.ok_or_else(lost)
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
        if kind == "database" && r["status"] == "completed" && std::env::var("BACKUP_TO_TELEGRAM").as_deref() == Ok("true") {
            if let Err(e) = away(pool, &r).await {
                bad.push(format!("• <b>সার্ভারের বাইরে কপি</b>: {}", html(&e)));
            }
        }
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
    wire::send(pool, Letter { text, kind: "system", preview: true, level: "critical", ..Letter::default() }).await.ok();
}
/// চালুর ৫ মিনিট পরে, তারপর প্রতি BACKUP_SCHEDULE_HOURS ঘণ্টায় (০ দিলে বন্ধ)
pub async fn every_day(pool: Arc<Db>) {
    let hours = std::env::var("BACKUP_SCHEDULE_HOURS").map_or(24, |v| crate::referral::leading(&v).map_or(0, |n| n as u64));
    if hours == 0 {
        return;
    }
    let lock = i64::from(i32::from_be_bytes(Sha256::digest(b"bet420:scheduled-backup")[..4].try_into().unwrap_or_default()));
    let gap = (hours as f64 * 1800.0).max(60.0);
    let soon = std::env::var("BACKUP_FIRST_AFTER_SECONDS").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    tokio::time::sleep(Duration::from_secs(soon)).await;
    loop {
        // কয়েকটা সার্ভার থাকলে একটাই নেয়
        let work = async {
            let mut db = pool.get().await?;
            let tx = db.transaction().await.noted()?;
            let mine = first(&*tx, "SELECT pg_try_advisory_xact_lock($1) AS ok", &[&lock]).await?["ok"] == true;
            // ফাইলটা সত্যিই আছে কি না সেটাও: ডিপ্লয়ে ডিস্ক মুছে যায়, তখন সারি থাকলেও ব্যাকআপ নেই
            let last = rows(&*tx, "SELECT filename FROM backup_history WHERE source = 'scheduled' AND type = 'database' AND status = 'completed' AND created_at > NOW() - make_interval(secs => $1)", &[&gap]).await?;
            let recent = last.iter().any(|r| path(r["filename"].as_str().unwrap_or("")).is_ok_and(|p| p.exists()));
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
/// GET ডাউনলোডের ফাইল: (নাম, কোথায়, আকার)
pub async fn download_file(pool: &Arc<Db>, id: i32) -> Option<(String, PathBuf, u64)> {
    let r = one(pool, id).await?;
    if r["status"] != "completed" { return None; }
    let (path, size) = ready(&r).ok()?;
    Some((r["filename"].as_str().unwrap_or("").to_string(), path, size))
}
pub enum Act {
    Create(String),
    Restore(i32),
    Delete(i32),
    Download(i32),
    Upload(Vec<u8>),
}
static BUSY: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const WAIT: Duration = Duration::from_secs(60);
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
            // একসাথে দুটো নয়: ছোট সার্ভারে দুটোই ধীর হতো
            let Ok(turn) = BUSY.try_lock() else { return Done::to(PAGE).say(say.get("abk_running")) };
            let work = tokio::spawn({
                let (pool, kinds, name) = (pool.clone(), kinds.iter().map(|k| k.to_string()).collect::<Vec<_>>(), name.to_string());
                async move {
                    let _turn = turn;
                    let mut out = Vec::new();
                    for k in kinds {
                        let by = By { source: "manual", id: Some(me), name: Some(&name) };
                        out.push(make(&pool, &k, &by).await.unwrap_or_else(|| json!({ "type": k, "status": "failed", "filename": "-", "error_message": lost() })));
                    }
                    println!("🗄️ হাতে নেওয়া ব্যাকআপ শেষ: {}", out.iter().map(|r| format!("{} {}", js::string(&r["type"]), js::string(&r["status"]))).collect::<Vec<_>>().join(", "));
                    out
                }
            });
            // Cloudflare ১০০ সেকেন্ডের বেশি অপেক্ষা করে না; কাজটা পেছনে চলতে থাকে, শেষে তালিকায় ওঠে
            let made = match tokio::time::timeout(WAIT, work).await {
                Ok(r) => r.unwrap_or_default(),
                Err(_) => return Done::to(PAGE).say(say.get("abk_running")).log("BACKUP_STARTED", format!("{} ব্যাকআপ পেছনে চলছে", kinds.join(", "))),
            };
            let (mut done, mut failed) = (Done::default(), kinds.len() - made.len());
            for (k, r) in kinds.iter().zip(&made) {
                let good = r["status"] == "completed";
                failed += usize::from(!good);
                let how = if good { "সম্পন্ন হয়েছে".to_string() } else { format!("ব্যর্থ হয়েছে: {}", text(r, "error_message")) };
                done = done.log(if good { "BACKUP_CREATED" } else { "BACKUP_FAILED" }, format!("{k} ব্যাকআপ {how} ({})", text(r, "filename")));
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
            let file = if r["status"] == "completed" { ready(&r) } else { Err(String::new()) };
            match file {
                Ok((path, size)) => Done { file: Some((text(&r, "filename"), path, size)), ..Done::default() }.log("BACKUP_DOWNLOADED", format!("{} ব্যাকআপ ডাউনলোড হয়েছে ({})", text(&r, "type"), text(&r, "filename"))),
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
            // ভুল ব্যাকআপ ফেরালেও এখনকার অবস্থায় ফেরার পথ থাকে; কপি না হলে রিস্টোরই হয় না
            let done = match spare(pool, &r, &by).await {
                Ok(()) => restore(pool, &r).await,
                Err(e) => Err(e),
            };
            match done {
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
    use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};

    #[test]
    fn money_is_exact() {
        let p = |v: Value| paisa(&v);
        assert_eq!([p(json!("12.50")), p(json!("-0.05")), p(json!(7)), p(json!("3.1")), p(json!("1.2000")), p(Value::Null)], [Some(1250), Some(-5), Some(700), Some(310), Some(120), Some(0)]);
        assert_eq!([p(json!("1.234")), p(json!("x")), p(json!(""))], [None; 3]);
    }

    /// ফাইলে একটা সারি কম বা এক পয়সা আলাদা হলেও ব্যাকআপ "সফল" হয় না
    #[test]
    fn contents_must_match_the_database() {
        let file = std::env::temp_dir().join(format!("livo-tally-{}.bak", std::process::id()));
        let mut out = Out::new(&file, 0).unwrap();
        let mut z = GzEncoder::new(&mut out, Compression::fast());
        z.write_all(r#"{"type":"database","tables":{"users":[{"id":1,"coins":"12.50","created_at":null},{"id":2,"coins":"0.05","created_at":null}],"coin_transactions":[{"amount":"20.00"},{"amount":"-7.45"}],"payment_requests":[]}}"#.as_bytes()).unwrap();
        z.finish().unwrap();
        out.close().unwrap();
        let want = Tally { rows: [("users", 2), ("coin_transactions", 2), ("payment_requests", 0)].map(|(t, n)| (t.to_string(), n)).into(), coins: 1255, ledger: 1255 };
        assert_eq!(proved(&file, "database", Some(&want)), Ok(()));
        let mut short = want.clone();
        short.rows.insert("payment_requests".into(), 1);
        for bad in [Tally { coins: 1254, ..want.clone() }, Tally { ledger: 1256, ..want.clone() }, short] {
            assert!(proved(&file, "database", Some(&bad)).is_err());
        }
        std::fs::remove_file(&file).ok();
    }

    #[test]
    fn small() {
        assert!(path("db-1-a.bak").is_ok());
        for bad in ["", ".", "..", "../x", "a/b", "/etc/passwd", "a b"] {
            assert!(path(bad).is_err(), "{bad}");
        }
        assert_eq!(quiet(&format!("ভুল  {}\n শেষ", "a".repeat(30))), "ভুল *** শেষ");
        let name = |s: &str| { let mut v = Value::from(s); holder(&mut v); v };
        assert_eq!((name(" আব্দুল  করিম "), name("X Æ A-12"), name("a"), name("John O'Neil")), ("আব্দুল করিম".into(), Value::Null, Value::Null, "John O'Neil".into()));
        // টুকরো করে লেখা তালা ring-ও খোলে, টুকরো যেভাবেই পড়ুক
        let mut iv = <[u8; 12]>::default();
        let mut k = <[u8; 32]>::default();
        ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut k).unwrap();
        ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut iv).unwrap();
        let open = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &k).unwrap());
        for (len, step) in [(0, 1), (1, 1), (15, 4), (16, 16), (17, 5), (4096, 31), (100_003, 4099)] {
            let plain: Vec<u8> = (0..len).map(|i| (i * 31 % 251) as u8).collect();
            let (mut sealed, mut l) = (plain.clone(), Lock::new(&k, &iv));
            sealed.chunks_mut(step).for_each(|c| l.seal(c));
            sealed.extend(l.tag());
            let mut again = sealed[..len].to_vec();
            let mut l = Lock::new(&k, &iv);
            again.chunks_mut(step + 2).for_each(|c| l.open(c));
            assert_eq!((again, &l.tag()[..]), (plain.clone(), &sealed[len..]));
            assert_eq!(open.open_in_place(Nonce::assume_unique_for_key(iv), Aad::empty(), &mut sealed).unwrap(), plain, "{len}/{step}");
        }
        let mut text = Vec::new();
        let (r, data) = (json!({ "id": 1, "data": "00ff10", "x": null }), "data".to_string());
        line(&mut text, &r, &[&data]).unwrap();
        assert_eq!(String::from_utf8(text).unwrap(), r#"{"id":1,"data":{"type":"Buffer","data":[0,255,16]},"x":null}"#);
        let bytes = [data];
        let row = unpacked(&RawValue::from_string(r#"{"id":1,"data":{"type":"Buffer","data":[0,255,16]},"x":null}"#.into()).unwrap(), &bytes).unwrap();
        assert_eq!(Value::from(row), json!({ "data": "00ff10", "id": 1, "x": null }));
        let at = std::env::temp_dir().join(format!("vault-{}", std::process::id()));
        for bad in [&[7][..], &[], &[1, 2]] {
            std::fs::write(&at, bad).unwrap();
            assert!(Sealed::check(&at).is_err());
        }
        // আধখানা বা ভুল গঠনের ফাইল ডাটাবেসে হাত দেওয়ার আগেই ধরা পড়ে
        let zip = |t: &str| { let mut z = GzEncoder::new(vec![0u8], Compression::fast()); z.write_all(t.as_bytes()).unwrap(); z.finish().unwrap() };
        let good = r#"{"type":"database","tables":{"b":[{"id":1}],"users":[{"id":"7","created_at":"2026-01-01"},{"id":8,"created_at":null}]}}"#;
        let see = |f: &[u8]| { std::fs::write(&at, f).unwrap(); Sealed::check(&at).and_then(|f| survey(&f)) };
        let v = see(&zip(good)).unwrap();
        assert_eq!((v.kind.as_str(), v.tables, v.people), ("database", vec!["b".to_string(), "users".into()], vec![json!({ "id": "7", "at": "2026-01-01" })]));
        let whole = zip(good);
        assert!(see(&whole[..whole.len() - 6]).is_err() && see(&zip(&good[..good.len() - 1])).is_err() && see(&zip(&good.replace("[{\"id\":1}]", "5"))).is_err());
        std::fs::remove_file(&at).ok();
    }
    #[test]
    fn order() {
        // users ও agents একে অন্যকে ধরে; c-র ঘর ফাঁকা রাখা যায় না, অথচ ফাইলে আগে
        let table = |links: &[(&str, &str, bool)]| Table { links: links.iter().map(|(c, p, f)| (c.to_string(), p.to_string(), *f)).collect(), ..Table::default() };
        let tables = BTreeMap::from([("agents".to_string(), table(&[("created_by", "users", true), ("parent_id", "agents", true)])), ("c".into(), table(&[("user_id", "users", false)])), ("users".into(), table(&[("agent_id", "agents", true), ("gone", "elsewhere", true)]))]);
        let p = Plan { order: vec![], tables };
        let t = turns(&p, &["c".into(), "agents".into(), "users".into()]);
        assert_eq!(t.len(), 2);
        assert_eq!((t[0].now.len(), &t[0].late["agents"], &t[0].late["users"]), (2, &vec!["created_by".to_string(), "parent_id".into()], &vec![]));
        assert!(t[1].now.contains("c") && t[1].late["c"].is_empty());
    }
}
