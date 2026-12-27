//! DB Gaming-এর তিন প্রোভাইডার (Panda Sports, DB eSports, DB Slots)-কে করা কল: কনফিগ, সই, অনুরোধ ও উত্তর পড়া
//! (services/dbGaming/{definitions,config,signer,client,slotsApi}.js)। টাকা নড়ার নিয়ম purse.rs-এ।
use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, BlockEncryptMut, KeyInit, KeyIvInit};
use base64::prelude::{Engine, BASE64_STANDARD};
use hmac::{Hmac, Mac};
use livo_core::js;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::db::Db;
use crate::seamless::digest;
use crate::session::now_ms;
use crate::settings::Settings;
use crate::vendor::{self, How};
use crate::web::Call;

/// কল ব্যর্থ। uncertain: টাকার কলে প্রোভাইডার কাজটা করে থাকতেও পারে, তাই নিজে থেকে ফেরত বা জমা নয়
#[derive(Clone, Debug)]
pub struct Refusal {
    pub code: String,
    pub op: &'static str,
    pub uncertain: bool,
    /// প্রোভাইডারের নিজের কথা
    pub said: Option<String>,
    pub full: String,
    pub response: Value,
    /// টাকা নড়ার চেষ্টা নিশ্চিতভাবে ব্যর্থ হলে সেই সারি, ইউজারকে দেখানোর মতো
    pub moved: Value,
}
#[derive(Clone, Debug)]
pub enum Oops {
    /// ডাটাবেস; কারণ লগে আছে
    Db,
    /// ইউজারকে দেখানোর মতো ভুল
    User(u16, &'static str, String),
    Api(Refusal),
}
impl Oops {
    /// গেমের শেষ অবস্থায় ও সতর্কবার্তায় যা লেখা হয়
    pub fn line(&self) -> String {
        match self {
            Oops::Db => "ডাটাবেস".into(),
            Oops::User(_, code, text) => format!("{code} {text}"),
            Oops::Api(r) => js::trim(&format!("{} {}", r.code, r.said.as_deref().unwrap_or(&r.full))).to_string(),
        }
    }
    /// প্রোভাইডার যা বলেছে, না বললে নিজেদের লেখা
    pub fn short(&self) -> String {
        match self {
            Oops::Api(r) => r.said.clone().unwrap_or_else(|| r.full.clone()),
            other => other.line(),
        }
    }
    pub fn code(&self) -> &str {
        match self {
            Oops::Db => "",
            Oops::User(_, c, _) => c,
            Oops::Api(r) => &r.code,
        }
    }
}
pub type Done<T> = Result<T, Oops>;

/// AES, PKCS7; iv থাকলে CBC, না থাকলে ECB
pub fn seal(plain: &[u8], key: &[u8], iv: Option<&[u8]>) -> Option<Vec<u8>> {
    macro_rules! go {
        ($size:ty) => {
            match iv {
                Some(iv) => cbc::Encryptor::<$size>::new_from_slices(key, iv).ok()?.encrypt_padded_vec_mut::<Pkcs7>(plain),
                None => ecb::Encryptor::<$size>::new_from_slice(key).ok()?.encrypt_padded_vec_mut::<Pkcs7>(plain),
            }
        };
    }
    Some(match key.len() {
        16 => go!(aes::Aes128),
        24 => go!(aes::Aes192),
        32 => go!(aes::Aes256),
        _ => return None,
    })
}
pub fn open(data: &[u8], key: &[u8], iv: Option<&[u8]>) -> Option<String> {
    macro_rules! go {
        ($size:ty) => {
            match iv {
                Some(iv) => cbc::Decryptor::<$size>::new_from_slices(key, iv).ok()?.decrypt_padded_vec_mut::<Pkcs7>(data),
                None => ecb::Decryptor::<$size>::new_from_slice(key).ok()?.decrypt_padded_vec_mut::<Pkcs7>(data),
            }
        };
    }
    let out = match key.len() {
        16 => go!(aes::Aes128),
        24 => go!(aes::Aes192),
        32 => go!(aes::Aes256),
        _ => return None,
    };
    String::from_utf8(out.ok()?).ok()
}

pub const IDS: [&str; 3] = ["panda-sports", "db-esports", "db-slots"];
const OPS: [&str; 9] = ["register", "login", "balance", "deposit", "withdraw", "transferQuery", "games", "betRecords", "probe"];
type Pairs = &'static [(&'static str, &'static str)];

pub struct Def {
    pub id: &'static str,
    /// env-এর নামের শুরু
    pub env: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub lobby: &'static str,
    pub catalogue: bool,
    parent: &'static str,
    paths: [&'static str; 9],
    fields: Pairs,
    /// প্রোভাইডারের নথিতে যে ঘরগুলো আছে শুধু সেগুলো; বাড়তি ঘর থাকলে সই মেলে না
    allowed: &'static [(&'static str, &'static [&'static str])],
    defaults: Pairs,
}
const FIELDS: Pairs = &[
    ("merchantCode", "merchantCode"), ("account", "loginName"), ("password", "loginPassword"), ("currency", "currency"), ("amount", "amount"), ("orderNo", "transferNo"), ("gameId", "gameId"), ("lang", "lang"), ("device", "deviceType"), ("ip", "ip"),
    ("returnUrl", "backurl"), ("timestamp", "timestamp"), ("startTime", "startTime"), ("endTime", "endTime"), ("page", "pageIndex"), ("pageSize", "pageSize"),
];
static DEFS: [Def; 3] = [
    Def {
        id: "panda-sports",
        env: "PANDA_SPORTS",
        label: "Panda Sports",
        category: "sports",
        lobby: "Panda Sports",
        catalogue: false,
        parent: "V266",
        paths: ["/api/user/create", "/api/user/login", "/api/fund/balance", "/api/fund/deposit", "/api/fund/withdraw", "/api/fund/getTransferRecord", "", "/api/bet/queryBetListV2", "/api/user/checkUserOnline"],
        fields: &[("account", "userName"), ("orderNo", "transferId"), ("device", "terminal"), ("lang", "language"), ("returnUrl", "callbackUrl"), ("page", "pageNum")],
        allowed: &[
            ("register", &["userName", "merchantCode", "currency", "timestamp"]),
            ("login", &["userName", "merchantCode", "terminal", "currency", "timestamp", "language", "ip", "callbackUrl"]),
            ("transferQuery", &["merchantCode", "transferId", "timestamp"]),
            ("betRecords", &["merchantCode", "startTime", "endTime", "pageNum", "pageSize", "timestamp"]),
            ("probe", &["userName", "merchantCode", "timestamp"]),
        ],
        defaults: &[
            ("SIGN_MODE", "md5-double"), ("SIGN_CASE", "lower"), ("SIGN_FIELD", "signature"), ("SIGN_FIELDS", "userName,merchantCode,timestamp"), ("SIGN_FIELDS_LOGIN", "merchantCode,userName,terminal,timestamp"),
            ("SIGN_FIELDS_TRANSFER_QUERY", "merchantCode,transferId,timestamp"), ("SIGN_FIELDS_BET_RECORDS", "merchantCode,startTime,endTime,timestamp"), ("SIGN_FIELDS_PROBE", "merchantCode,userName,timestamp"), ("SYNC_TIME_FORMAT", "ms"),
            ("EXISTS_CODES", "2003"), ("REQUEST_FORMAT", "form"), ("SEND_PASSWORD", "false"), ("CURRENCY_CODE", "44"), ("SUCCESS_CODES", "0000"), ("WALLET_MODE", "single"), ("DEVICE_PC", "pc"), ("DEVICE_MOBILE", "mobile"),
        ],
    },
    Def {
        id: "db-esports",
        env: "DB_ESPORTS",
        label: "DB eSports",
        category: "esports",
        lobby: "DB eSports",
        catalogue: false,
        parent: "",
        paths: ["/api/member/register", "/api/v2/member/login", "/api/fund/getBalance", "/api/fund/transfer", "/api/fund/transfer", "/api/fund/transferQuery", "", "/v2/pull/order/queryScroll", ""],
        fields: &[("merchantCode", "merchant"), ("account", "username"), ("orderNo", "merOrderId"), ("timestamp", "time"), ("currency", "currency_code"), ("password", "password"), ("ip", "client_ip")],
        allowed: &[
            ("register", &["username", "password", "merchant", "time", "currency_code"]),
            ("login", &["username", "password", "merchant", "time", "client_ip", "lang"]),
            ("balance", &["username", "merchant", "time"]),
            ("deposit", &["username", "merchant", "merOrderId", "amount", "time", "currency_code"]),
            ("withdraw", &["username", "merchant", "merOrderId", "amount", "time", "currency_code"]),
            ("transferQuery", &["merOrderId", "merchant", "time"]),
        ],
        defaults: &[
            ("SIGN_MODE", "md5-sorted-inline"), ("SIGN_CASE", "lower"), ("SIGN_FIELD", "sign"), ("TIMESTAMP_UNIT", "s"), ("REQUEST_FORMAT", "query"), ("CODE_FIELD", "status"), ("SUCCESS_CODES", "true"), ("EXISTS_CODES", "the username is already registered"),
            ("NOT_FOUND_CODES", "merOrderId not found"), ("MEMBER_MISSING_CODES", "username not exist,username or password is wrong"), ("TRANSFER_SUCCESS_STATUSES", "3"), ("TRANSFER_FAILED_STATUSES", "2"), ("CURRENCY_CODE", "44"), ("LANG", "en"), ("PREFIX", "livo"),
            ("WALLET_MODE", "single"),
        ],
    },
    Def {
        id: "db-slots",
        env: "DB_SLOTS",
        label: "DB Slots (Duobao)",
        category: "slots",
        lobby: "DB Slots",
        catalogue: true,
        parent: "l1e44n01u80wzs2u5y",
        paths: ["/launchGame", "/launchGame", "/queryBalance", "/transferIn", "/transferOut", "/queryOrderStatus", "/gameConfig", "/queryGameOrders", ""],
        fields: &[("merchantCode", "agent"), ("account", "memberId")],
        allowed: &[],
        defaults: &[("SIGN_MODE", "slots-aes"), ("WALLET_MODE", "single"), ("PREFIX", "livo")],
    },
];
pub fn def(id: &str) -> Option<&'static Def> {
    DEFS.iter().find(|d| d.id == id)
}

pub const MODES: [&str; 9] = ["slots-aes", "md5-sorted-inline", "md5-double", "md5-sorted-key", "md5-sorted-concat", "md5-values", "md5-json", "hmac-sha256-sorted", "aes-md5-envelope"];

pub struct Config {
    pub def: &'static Def,
    pub api: String,
    pub data: String,
    pub backend: String,
    pub merchant: String,
    pub secret: String,
    md5_key: String,
    iv: String,
    cbc: bool,
    pub sign_mode: String,
    pub upper: bool,
    pub sign_field: String,
    sign_fields: Vec<String>,
    sign_by_op: HashMap<&'static str, Vec<String>>,
    pub verified: bool,
    pub format: String,
    seconds: bool,
    code_field: String,
    strict: bool,
    success: Vec<String>,
    pub exists: Vec<String>,
    rejected: Vec<String>,
    pub not_found: Vec<String>,
    pub missing: Vec<String>,
    pub paid: Vec<String>,
    pub unpaid: Vec<String>,
    pub currency: String,
    pub currency_code: String,
    pub rate: f64,
    pub prefix: String,
    shortest: usize,
    pub send_password: bool,
    pub lang: String,
    pub pc: String,
    pub mobile: String,
    pub iframe: bool,
    pub back: String,
    pub single: bool,
    pub auto: bool,
    pub least: f64,
    pub most: f64,
    pub wait_ms: u64,
    retries: u32,
    pub query_after_ms: f64,
    pub grace_ms: f64,
    pub checks: f64,
    pub lobby_on: bool,
    pub lobby_name: String,
    pub lobby_picture: String,
    pub games: String,
    pub sync: Sync,
    log: bool,
    pub paths: HashMap<&'static str, String>,
    pub fields: Vec<(&'static str, String)>,
}
/// বাজির রেকর্ড আনার নিয়ম
pub struct Sync {
    pub on: bool,
    pub time: String,
    pub window_ms: f64,
    pub lag_ms: f64,
    pub overlap_ms: f64,
    pub first_ms: f64,
    pub size: f64,
    pub pages: f64,
    pub settled: Vec<String>,
    pub void: Vec<String>,
    pub zone: String,
}

/// transferQuery → TRANSFER_QUERY
fn shout(s: &str) -> String {
    s.chars().flat_map(|c| if c.is_ascii_uppercase() { vec!['_', c] } else { vec![c.to_ascii_uppercase()] }).collect()
}
pub fn csv(s: &str) -> Vec<String> {
    s.split(',').map(|x| js::trim(x).to_string()).filter(|x| !x.is_empty()).collect()
}
fn bare(s: String) -> String {
    s.trim_end_matches('/').to_string()
}

impl Config {
    /// site: নিজের ঠিকানা (utils/publicUrl.js)
    pub fn read(s: &Settings, id: &str, site: &str) -> Option<Config> {
        let def = def(id)?;
        let p = def.env;
        let usual = |k: &str| def.defaults.iter().find(|(n, _)| *n == k).map(|(_, v)| *v);
        let e = |k: &str, d: &str| Some(s.get(&format!("{p}_{k}"))).filter(|v| !v.is_empty()).unwrap_or_else(|| usual(k).unwrap_or(d).to_string());
        let n = |k: &str, d: f64| Some(e(k, "")).filter(|v| !v.is_empty()).map(|v| js::number(&v)).filter(|n| n.is_finite() && *n >= 0.0).unwrap_or(d);
        let currency = e("CURRENCY", "BDT").to_uppercase();
        let rate = e("RATE", "");
        let api = bare(e("API_URL", ""));
        let or = |a: String, b: String| if a.is_empty() { b } else { a };
        let mut fields: Vec<(&'static str, String)> = FIELDS.iter().map(|(k, v)| (*k, def.fields.iter().find(|(n, _)| n == k).map_or(*v, |(_, v)| *v).to_string())).collect();
        for (k, v) in &mut fields {
            *v = e(&format!("FIELD_{}", shout(k)), v);
        }
        Some(Config {
            def,
            data: or(bare(e("DATA_URL", "")), api.clone()),
            backend: bare(e("BACKEND_URL", "")),
            api,
            merchant: e("MERCHANT_CODE", ""),
            secret: or(e("SECRET_KEY", ""), e("MD5_KEY", "")),
            md5_key: e("MD5_KEY", ""),
            iv: e("AES_IV", ""),
            cbc: e("AES_MODE", "ecb").eq_ignore_ascii_case("cbc"),
            sign_mode: e("SIGN_MODE", "md5-sorted-key").to_lowercase(),
            upper: !e("SIGN_CASE", "upper").eq_ignore_ascii_case("lower"),
            sign_field: e("SIGN_FIELD", "sign"),
            sign_fields: csv(&e("SIGN_FIELDS", "")),
            sign_by_op: OPS.iter().map(|op| (*op, csv(&e(&format!("SIGN_FIELDS_{}", shout(op)), "")))).filter(|(_, l)| !l.is_empty()).collect(),
            verified: e("SIGN_VERIFIED", "false") == "true",
            format: Some(e("REQUEST_FORMAT", "json").to_lowercase()).filter(|v| v == "form" || v == "query").unwrap_or_else(|| "json".into()),
            seconds: e("TIMESTAMP_UNIT", "ms") == "s",
            code_field: e("CODE_FIELD", ""),
            strict: e("STRICT_FIELDS", "true") != "false",
            success: csv(&e("SUCCESS_CODES", "0,200")),
            exists: csv(&e("EXISTS_CODES", "")),
            rejected: csv(&e("REJECTED_CODES", "")),
            not_found: csv(&e("NOT_FOUND_CODES", "")),
            missing: csv(&e("MEMBER_MISSING_CODES", "")),
            paid: csv(&e("TRANSFER_SUCCESS_STATUSES", "success")),
            unpaid: csv(&e("TRANSFER_FAILED_STATUSES", "failed,fail")),
            currency_code: or(e("CURRENCY_CODE", ""), currency.clone()),
            rate: if currency == "BDT" && rate.is_empty() { 1.0 } else { js::number(&rate) },
            currency,
            prefix: e("PREFIX", "livo"),
            shortest: n("ACCOUNT_MIN_LENGTH", 8.0) as usize,
            send_password: e("SEND_PASSWORD", "true") != "false",
            lang: e("LANG", "en"),
            pc: e("DEVICE_PC", "1"),
            mobile: e("DEVICE_MOBILE", "2"),
            iframe: e("LAUNCH_MODE", "redirect") == "iframe",
            back: or(e("RETURN_URL", ""), format!("{}/games?from={id}", site.trim_end_matches('/'))),
            single: e("WALLET_MODE", "transfer") == "single",
            auto: e("AUTO_TRANSFER", "all") != "none",
            least: n("MIN_TRANSFER", 1.0),
            most: n("MAX_TRANSFER", 0.0),
            wait_ms: Some(n("TIMEOUT_MS", 30_000.0) as u64).filter(|n| *n > 0).unwrap_or(5000),
            retries: n("READ_RETRIES", 1.0) as u32,
            query_after_ms: n("TRANSFER_QUERY_DELAY_MS", 30_000.0),
            grace_ms: n("NOT_FOUND_GRACE_MS", 120_000.0),
            checks: n("MAX_CHECKS", 30.0),
            lobby_on: e("LOBBY_ENABLED", "true") != "false",
            lobby_name: e("LOBBY_NAME", def.lobby),
            lobby_picture: e("LOBBY_THUMBNAIL", ""),
            games: e("GAMES", ""),
            sync: Sync {
                on: e("BET_SYNC_ENABLED", "true") != "false",
                time: e("SYNC_TIME_FORMAT", "datetime").to_lowercase(),
                window_ms: n("SYNC_MAX_WINDOW_MS", 1_800_000.0),
                lag_ms: n("SYNC_LAG_MS", 60_000.0),
                overlap_ms: n("SYNC_OVERLAP_MS", 60_000.0),
                first_ms: n("SYNC_INITIAL_LOOKBACK_MS", 3_600_000.0),
                size: n("SYNC_PAGE_SIZE", 200.0),
                pages: n("SYNC_MAX_PAGES", 30.0),
                settled: csv(&e("BET_SETTLED_STATUSES", "1,settled")),
                void: csv(&e("BET_VOID_STATUSES", "2,cancel,cancelled,void")),
                zone: e("TZ", "+08:00"),
            },
            log: e("LOG_CALLS", "true") != "false",
            paths: OPS.iter().zip(def.paths).map(|(op, usual)| (*op, s.raw(&format!("{p}_PATH_{}", shout(op))).unwrap_or_else(|| usual.into()))).collect(),
            fields,
        })
    }

    /// যে কারণে প্রোভাইডার বন্ধ; খালি হলে চালানো যায়
    pub fn problems(&self) -> Vec<String> {
        let p = self.def.env;
        let mut out = Vec::new();
        let mut bad = |wrong: bool, text: String| {
            if wrong {
                out.push(text);
            }
        };
        bad(!(self.api.starts_with("http://") || self.api.starts_with("https://")), format!("{p}_API_URL missing or not a URL"));
        bad(self.merchant.is_empty(), format!("{p}_MERCHANT_CODE missing"));
        bad(self.secret.is_empty(), format!("{p}_MD5_KEY (or {p}_SECRET_KEY) missing"));
        bad(!self.def.parent.is_empty() && self.merchant == self.def.parent, format!("{p}_MERCHANT_CODE {} is the parent/channel code — use the sub-merchant code", self.merchant));
        bad(!MODES.contains(&self.sign_mode.as_str()), format!("{p}_SIGN_MODE must be one of {}", MODES.join(", ")));
        bad(self.sign_mode == "md5-double" && self.sign_fields.is_empty(), format!("{p}_SIGN_FIELDS required for md5-double"));
        if self.sign_mode == "slots-aes" {
            bad(self.secret.len() != 16, format!("{p}_SECRET_KEY must be the 16-character key from the back office"));
            bad(self.iv.len() != 16, format!("{p}_AES_IV (16 characters, given by the platform) missing"));
        }
        if self.sign_mode == "aes-md5-envelope" {
            bad(![16, 24, 32].contains(&self.secret.len()), format!("{p}_SECRET_KEY must be 16, 24 or 32 characters for aes-md5-envelope"));
            bad(self.cbc && self.iv.len() != 16, format!("{p}_AES_IV must be 16 characters when {p}_AES_MODE=cbc"));
        }
        bad(!(self.rate.is_finite() && self.rate > 0.0), format!("{p}_RATE required when {p}_CURRENCY is not BDT (provider units per 1 BDT)"));
        bad(self.prefix.len() > 10 || !self.prefix.bytes().all(|b| b.is_ascii_alphanumeric()), format!("{p}_PREFIX must be 0–10 letters/digits"));
        for op in ["register", "login", "balance", "deposit", "withdraw"] {
            bad(self.path(op).is_empty(), format!("{p}_PATH_{} missing", op.to_uppercase()));
        }
        out
    }
    pub fn warnings(&self) -> Vec<String> {
        let p = self.def.env;
        let mut w = Vec::new();
        if !self.verified {
            w.push(format!("Request format (paths, field names, {p}_SIGN_MODE={}) not yet confirmed against the provider API document — set {p}_SIGN_VERIFIED=true once a signed call succeeds.", self.sign_mode));
        }
        if self.path("transferQuery").is_empty() {
            w.push("No transfer-query path: uncertain transfers can only be resolved by an admin.".into());
        }
        if self.exists.is_empty() {
            w.push(format!("{p}_EXISTS_CODES empty: a \"player already exists\" answer on register will be treated as an error."));
        }
        w
    }
    pub fn ready(&self) -> bool {
        self.problems().is_empty()
    }
    pub fn slots(&self) -> bool {
        self.sign_mode == "slots-aes"
    }
    pub fn path(&self, op: &str) -> &str {
        self.paths.get(op).map_or("", String::as_str)
    }
    pub fn login_name(&self, user: i32) -> String {
        let id = user.to_string();
        let width = self.shortest.saturating_sub(self.prefix.len()).max(id.len());
        format!("{}{id:0>width$}", self.prefix)
    }

    fn cased(&self, hex: String) -> String {
        if self.upper { hex.to_uppercase() } else { hex }
    }
    /// ঘরগুলোর সই (aes-md5-envelope আর slots-aes বাদে)
    pub fn sign(&self, p: &Map<String, Value>, op: &str) -> String {
        let key = &self.secret;
        // "a=1&b=2": খালি মান বাদে, নামের ক্রমে
        let sorted = |p: &Map<String, Value>| {
            let mut l: Vec<(&String, String)> = p.iter().filter(|(k, _)| **k != self.sign_field).map(|(k, v)| (k, written(v))).filter(|(_, v)| !v.is_empty()).collect();
            l.sort();
            l.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("&")
        };
        let out = match self.sign_mode.as_str() {
            "md5-double" => {
                let names = self.sign_by_op.get(op).unwrap_or(&self.sign_fields);
                let inner = digest(&names.iter().map(|k| p.get(k).map_or(String::new(), written)).collect::<Vec<_>>().join("&"));
                digest(&format!("{inner}&{}", if self.md5_key.is_empty() { key } else { &self.md5_key }))
            }
            "md5-sorted-inline" => {
                let mut p = p.clone();
                p.insert("key".into(), key.as_str().into());
                digest(&sorted(&p))
            }
            "md5-sorted-concat" => digest(&format!("{}{key}", sorted(p))),
            "md5-values" => {
                let mut l: Vec<_> = p.iter().filter(|(k, _)| **k != self.sign_field).collect();
                l.sort_by_key(|(k, _)| k.as_str());
                digest(&format!("{}{key}", l.iter().map(|(_, v)| written(v)).collect::<String>()))
            }
            "md5-json" => digest(&format!("{}{key}", Value::Object(p.clone()))),
            "hmac-sha256-sorted" => {
                let Ok(mut m) = <Hmac<sha2::Sha256> as Mac>::new_from_slice(key.as_bytes()) else { return String::new() };
                m.update(sorted(p).as_bytes());
                m.finalize().into_bytes().iter().map(|b| format!("{b:02x}")).collect()
            }
            _ => digest(&format!("{}&key={key}", sorted(p))),
        };
        self.cased(out)
    }

    /// params: সাধারণ নামে; Null = বাদ
    pub fn build(&self, op: &str, params: &[(&str, Value)]) -> Option<Call> {
        let path = Some(self.path(op)).filter(|p| !p.is_empty())?;
        let base = if op == "betRecords" { &self.data } else { &self.api };
        let mut generic: Vec<(&str, Value)> = Vec::new();
        let sealed = self.sign_mode == "aes-md5-envelope";
        if !sealed {
            generic.push(("merchantCode", self.merchant.as_str().into()));
        }
        generic.extend(params.iter().filter(|(k, v)| *k != "timestamp" && !v.is_null()).cloned());
        let now = now_ms() as i64;
        generic.push(("timestamp", params.iter().find(|(k, _)| *k == "timestamp").map_or_else(|| (if self.seconds { now / 1000 } else { now }).into(), |(_, v)| v.clone())));
        let mut p = Map::new();
        for (k, v) in generic {
            p.insert(self.fields.iter().find(|(n, _)| *n == k).map_or(k, |(_, f)| f.as_str()).into(), v);
        }
        if self.strict {
            if let Some((_, allow)) = self.def.allowed.iter().find(|(o, _)| *o == op) {
                p.retain(|k, _| allow.contains(&k.as_str()));
            }
            if self.def.id == "db-esports" {
                match op {
                    "register" => drop(p.insert("tester".into(), 0.into())),
                    "deposit" => drop(p.insert("type".into(), 1.into())),
                    "withdraw" => drop(p.insert("type".into(), 2.into())),
                    // IPv4 ঠিকানা একটা পূর্ণ সংখ্যা হিসেবে; অন্য কিছু হলে বাদ
                    "login" if p.contains_key("client_ip") => match written(&p["client_ip"]).trim_start_matches("::ffff:").parse::<std::net::Ipv4Addr>() {
                        Ok(ip) => drop(p.insert("client_ip".into(), u32::from(ip).into())),
                        Err(_) => drop(p.shift_remove("client_ip")),
                    },
                    _ => {}
                }
            }
        }
        let body = if sealed {
            let source = Value::Object(p).to_string();
            let iv = self.cbc.then_some(self.iv.as_bytes());
            let key = if self.md5_key.is_empty() { &self.secret } else { &self.md5_key };
            json!({ "merchantCode": self.merchant, "params": BASE64_STANDARD.encode(seal(source.as_bytes(), self.secret.as_bytes(), iv)?), "signature": self.cased(digest(&format!("{source}{key}"))) })
        } else {
            let sign = self.sign(&p, op);
            p.insert(self.sign_field.clone(), sign.into());
            Value::Object(p)
        };
        let url = if path.starts_with("http://") || path.starts_with("https://") { path.to_string() } else { format!("{base}{}{path}", if path.starts_with('/') { "" } else { "/" }) };
        let mut headers = vec![("accept", "application/json".to_string())];
        let form = || body.as_object().into_iter().flatten().map(|(k, v)| format!("{}={}", form(k), form(&written(v)))).collect::<Vec<_>>().join("&");
        Some(match self.format.as_str() {
            "query" => Call { method: "GET", url: format!("{url}{}{}", if url.contains('?') { '&' } else { '?' }, form()), headers, body: None },
            "form" => {
                headers.push(("content-type", "application/x-www-form-urlencoded".into()));
                Call { method: "POST", url, headers, body: Some(form()) }
            }
            _ => {
                headers.push(("content-type", "application/json".into()));
                Call { method: "POST", url, headers, body: Some(body.to_string()) }
            }
        })
    }

    /// উত্তরের কোড, কাজ হয়েছে কি না, বার্তা ও তথ্য
    pub fn interpret(&self, v: &Value) -> (bool, String, Option<String>, Value) {
        let plain = |v: &Value| (!v.is_null() && !v.is_object() && !v.is_array()).then(|| js::string(v));
        let names: Vec<&str> = if self.code_field.is_empty() { vec!["code", "status", "errorCode", "resultCode", "retCode", "errCode"] } else { vec![&self.code_field] };
        let mut code = names.iter().find_map(|k| plain(&v[*k]));
        let ok = code.as_ref().map_or(v["success"] == true, |c| self.success.contains(c));
        let text = v["data"].as_str().filter(|s| !s.is_empty());
        // {status:"false", data:"<ভুলের লেখা>"}: এটাই একমাত্র কোড (DB eSports)
        if !ok && self.code_field == "status" && text.is_some() {
            code = text.map(String::from);
        }
        let said = ["msg", "message", "errorMsg", "errMsg", "desc"].iter().map(|k| &v[*k]).find(|m| !m.is_null()).map(js::string).or_else(|| (v["status"] == "false").then(|| text.map(String::from)).flatten());
        let mut data = if v.get("data").is_some() { v["data"].clone() } else if v.get("result").is_some() { v["result"].clone() } else { v.clone() };
        if self.sign_mode == "aes-md5-envelope" {
            if let Some(s) = data.as_str().filter(|s| !s.is_empty()) {
                if let Some(plain) = BASE64_STANDARD.decode(s).ok().and_then(|b| open(&b, self.secret.as_bytes(), self.cbc.then_some(self.iv.as_bytes()))) {
                    data = serde_json::from_str(&plain).unwrap_or_else(|_| plain.into());
                }
            }
        }
        (ok, code.unwrap_or_else(|| if ok { "OK" } else { "BAD_RESPONSE" }.into()), said.map(|s| cut(&s, 300)), data)
    }

    fn refuse(&self, op: &'static str, code: &str, said: Option<String>, response: Value) -> Oops {
        let money = matches!(op, "deposit" | "withdraw");
        let full = format!("{} {op} failed: {code}{}", self.def.id, said.as_ref().map_or(String::new(), |m| format!(" ({m})")));
        Oops::Api(Refusal { uncertain: money && !self.rejected.iter().any(|c| c == code), code: code.into(), op, said, full, response, moved: Value::Null })
    }

    /// (তথ্য, পুরো উত্তর)। পড়ার কল নেটওয়ার্কের ভুলে আবার চলে, টাকার কল কখনো নয়
    pub async fn call(&self, db: &Arc<Db>, op: &'static str, params: &[(&str, Value)]) -> Done<(Value, Value)> {
        let money = matches!(op, "deposit" | "withdraw");
        let mut tries = 0;
        loop {
            let r = self.once(db, op, params, money).await;
            let again = !money && tries < self.retries && matches!(&r, Err(Oops::Api(e)) if matches!(e.code.as_str(), "TIMEOUT" | "NETWORK" | "HTTP_5XX"));
            if !again {
                return r;
            }
            tries += 1;
            tokio::time::sleep(Duration::from_millis(300 * u64::from(tries))).await;
        }
    }
    fn name(&self, op: &str) -> String {
        format!("casino:{}{}", self.def.id, if op == "betRecords" { ":records" } else { "" })
    }
    async fn once(&self, db: &Arc<Db>, op: &'static str, params: &[(&str, Value)], money: bool) -> Done<(Value, Value)> {
        let c = self.build(op, params).ok_or_else(|| self.refuse(op, "NO_PATH", Some(format!("{}_PATH_{} not set", self.def.env, op.to_uppercase())), Value::Null))?;
        let at = Instant::now();
        let name = self.name(op);
        let sent = vendor::call(db, How { name: &name, breaker: !money, wait_ms: self.wait_ms }, c).await;
        let tell = |more: Value| {
            if self.log {
                let mut v = json!({ "tag": "db-gaming", "provider": self.def.id, "merchant": mask(&self.merchant), "op": op, "path": self.path(op), "ms": at.elapsed().as_millis() as u64 });
                if let (Some(v), Some(m)) = (v.as_object_mut(), more.as_object()) {
                    v.extend(m.clone());
                }
                println!("{v}");
            }
        };
        let (status, body) = sent.map_err(|f| {
            let code = if f.code.ends_with("TIMEOUT") { "TIMEOUT" } else { "NETWORK" };
            tell(json!({ "error": code }));
            self.refuse(op, code, Some(f.text), Value::Null)
        })?;
        let text = String::from_utf8_lossy(&body);
        let v: Option<Value> = serde_json::from_str::<Value>(&text).ok().filter(|v| v.is_object() || v.is_array());
        let read = v.as_ref().map(|v| self.interpret(v));
        tell(json!({ "http": status, "code": read.as_ref().map(|r| r.1.clone()) }));
        let raw = || Value::from(cut(&text, 500));
        if status >= 500 {
            return Err(self.refuse(op, "HTTP_5XX", None, raw()));
        }
        if !(200..300).contains(&status) {
            return Err(self.refuse(op, &format!("HTTP_{status}"), None, raw()));
        }
        let (Some(v), Some((ok, code, said, data))) = (v, read) else { return Err(self.refuse(op, "BAD_RESPONSE", None, raw())) };
        if ok { Ok((data, v)) } else { Err(self.refuse(op, &code, said, v)) }
    }

    /// DB Slots-এর নিজের খাম: সই ঠিকানায়, বডি AES-এ
    pub async fn slots_call(&self, db: &Arc<Db>, op: &'static str, path: &str, body: Option<Value>, records: bool) -> Done<Value> {
        let base = if records { &self.data } else { &self.api };
        let fail = |code: &str, said: String| Oops::Api(Refusal { code: code.into(), op, uncertain: false, full: format!("{} {op} failed: {code} ({said})", self.def.id), said: Some(said), response: Value::Null, moved: Value::Null });
        let ready = || {
            let at = (now_ms() / 1000.0).floor() as i64;
            let sign = noisy(&digest(&format!("{}{at}{}", self.merchant, self.secret)))?;
            let mut b = [0u8; 8];
            getrandom::fill(&mut b).ok()?;
            let number = 1_000_000_000 + u64::from_be_bytes(b) % 8_999_999_999;
            let body = match &body {
                None => String::new(),
                Some(v) => BASE64_STANDARD.encode(seal(v.to_string().as_bytes(), self.secret.as_bytes(), Some(self.iv.as_bytes()))?),
            };
            let url = format!("{base}{path}?agent={}&timestamp={at}&randno={number}&sign={sign}", form(&self.merchant));
            Some(Call { method: "POST", url, headers: vec![("content-type", "text/plain".into()), ("accept", "application/json".into())], body: Some(body) })
        };
        let c = ready().ok_or_else(|| fail("BAD_KEY", "DB_SLOTS_SECRET_KEY must be 16 characters".into()))?;
        let name = self.name(if records { "betRecords" } else { "" });
        let (status, body) = vendor::call(db, How { name: &name, breaker: true, wait_ms: self.wait_ms }, c).await.map_err(|f| fail(if f.code.is_empty() { "BAD_RESPONSE" } else { f.code }, f.text))?;
        let text = String::from_utf8_lossy(&body);
        if !(200..300).contains(&status) {
            return Err(fail(&format!("HTTP_{status}"), cut(&text, 200)));
        }
        // উত্তরও অনুরোধের মতো খামে আসতে পারে
        let v = big(&text).or_else(|| big(&open(&BASE64_STANDARD.decode(text.trim()).ok()?, self.secret.as_bytes(), Some(self.iv.as_bytes()))?)).ok_or_else(|| fail("BAD_RESPONSE", cut(&text, 200)))?;
        if js::number(&js::string(&v["code"])) != 1000.0 {
            let said = Some(js::string(&v["msg"])).filter(|_| js::truthy(&v["msg"])).unwrap_or_else(|| "error".into());
            return Err(fail(&if v["code"].is_null() { "undefined".into() } else { js::string(&v["code"]) }, said));
        }
        Ok(v["data"].clone())
    }
}

/// ১৬+ অঙ্কের পূর্ণ সংখ্যা লেখা হিসেবে (parseBigJson)
pub fn big(text: &str) -> Option<Value> {
    fn walk(v: &mut Value) {
        match v {
            Value::Number(n) if n.to_string().trim_start_matches('-').len() >= 16 && !n.is_f64() => *v = n.to_string().into(),
            Value::Array(a) => a.iter_mut().for_each(walk),
            Value::Object(o) => o.values_mut().for_each(walk),
            _ => {}
        }
    }
    let mut v = serde_json::from_str(text).ok()?;
    walk(&mut v);
    Some(v)
}
/// সইয়ের ভেতরে এলোমেলো অক্ষর: শুরুতে, ৯ ও ১৭-র পরে আর শেষে
pub fn noisy(h: &str) -> Option<String> {
    let mut out = String::new();
    for part in [&h[..0], &h[..9], &h[9..17], &h[17..]] {
        out += part;
        out += &letters(b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789", 2)?;
    }
    Some(out)
}
/// এলোমেলো n অক্ষর, সবগুলোর সম্ভাবনা সমান
pub fn letters(from: &[u8], n: usize) -> Option<String> {
    let most = 256 - 256 % from.len();
    let mut out = String::with_capacity(n);
    while out.len() < n {
        let mut b = [0u8; 32];
        getrandom::fill(&mut b).ok()?;
        out.extend(b.iter().filter(|b| usize::from(**b) < most).take(n - out.len()).map(|b| char::from(from[usize::from(*b) % from.len()])));
    }
    Some(out)
}
pub fn written(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        v => v.to_string(),
    }
}
/// URLSearchParams যেভাবে লেখে
pub fn form(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"*-._".contains(&b) { char::from(b).to_string() } else if b == b' ' { "+".into() } else { format!("%{b:02X}") }).collect()
}
pub fn cut(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}
pub fn mask(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    if c.len() <= 4 { "****".into() } else { format!("{}****{}", c[..2].iter().collect::<String>(), c[c.len() - 2..].iter().collect::<String>()) }
}

/// নাম মেলা প্রথম ভরা ঘর, ভেতরের বস্তুতেও
pub fn deep(v: &Value, names: &[&str]) -> Value {
    fn go(v: &Value, names: &[&str], depth: u8) -> Option<Value> {
        let o = v.as_object().filter(|_| depth <= 3)?;
        names.iter().filter_map(|k| o.get(*k)).find(|v| !v.is_null() && **v != "").cloned().or_else(|| o.values().find_map(|v| go(v, names, depth + 1)))
    }
    go(v, names, 0).unwrap_or_default()
}
pub fn is_link(s: &str) -> bool {
    ["http://", "https://"].iter().any(|p| s.starts_with(p))
}
pub fn link_of(data: &Value, mobile: bool) -> Option<String> {
    if let Some(s) = data.as_str().filter(|s| is_link(s)) {
        return Some(s.into());
    }
    // DB eSports দুটোই দেয় { pc, h5 }: যন্ত্র অনুযায়ী
    let device: &[&str] = if mobile { &["h5", "h5Url", "mobileUrl", "pc", "pcUrl"] } else { &["pc", "pcUrl", "h5", "h5Url", "mobileUrl"] };
    let names = [&["url", "gameUrl", "loginUrl"], device, &["link", "launchUrl", "gameLink"]].concat();
    deep(data, &names).as_str().filter(|s| is_link(s)).map(String::from)
}
pub fn balance_of(data: &Value) -> Option<f64> {
    let plain = data.is_number() || data.as_str().is_some_and(|s| js::number(s).is_finite() && s.bytes().all(|b| b.is_ascii_digit() || b == b'.' || b == b'-') && !s.is_empty());
    let v = if plain { data.clone() } else { deep(data, &["balance", "money", "amount", "credit", "userBalance", "availableBalance"]) };
    (!v.is_null()).then(|| js::number(&js::string(&v))).filter(|n| n.is_finite())
}
pub fn list_of(data: &Value) -> Vec<Value> {
    fn go(v: &Value, depth: u8) -> Vec<Value> {
        const KNOWN: [&str; 9] = ["list", "records", "record", "rows", "data", "items", "games", "gameList", "result"];
        if let Some(a) = v.as_array() {
            return a.clone();
        }
        let Some(o) = v.as_object().filter(|_| depth <= 3) else { return Vec::new() };
        if let Some(a) = KNOWN.iter().find_map(|k| o.get(*k)?.as_array()) {
            return a.clone();
        }
        KNOWN.iter().copied().chain(o.keys().map(String::as_str)).filter_map(|k| o.get(k)).filter(|v| v.is_object()).map(|v| go(v, depth + 1)).find(|l| !l.is_empty()).unwrap_or_default()
    }
    go(data, 0)
}
