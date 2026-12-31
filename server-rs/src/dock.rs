//! DB Live ক্যাসিনোকে করা কল (Live Client Dock API): কনফিগ, খাম, আবার চেষ্টা ও ভুলের কোড
//! (services/liveCasinoService.js, utils/liveErrorHandler.js)।
use base64::prelude::{Engine, BASE64_STANDARD};
use livo_core::{js, money};
use serde_json::{json, Map, Value};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use crate::db::Db;
use crate::dbg::{balance_of, big, cut, open, seal, Done, Oops, Refusal};
use crate::seamless::digest;
use crate::session::now_ms;
use crate::settings::Settings;
use crate::vendor::{self, How};
use crate::web::Call;

/// প্রোভাইডারের একটা কোডের মানে
pub struct Code {
    pub code: &'static str,
    pub text: &'static str,
    pub kind: &'static str,
    pub http: u16,
    pub uncertain: bool,
    pub action: &'static str,
    /// ইউজারকে দেখানো কথা; খালি হলে SORRY
    pub shown: &'static str,
}
pub const SORRY: &str = "Live casino is temporarily unavailable. Please try again shortly.";
const CODES: [Code; 63] = [
    Code { code: "200", text: "Success", kind: "success", http: 200, uncertain: false, action: "", shown: "" },
    Code { code: "10000", text: "Login ID must start with Prefix", kind: "account", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "20000", text: "Login ID already exists", kind: "account", http: 409, uncertain: false, action: "account_exists", shown: "" },
    Code { code: "20001", text: "Login ID does not exist", kind: "account", http: 404, uncertain: false, action: "create_account", shown: "" },
    Code { code: "20002", text: "Login ID must be between 8-50 characters", kind: "account", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "20003", text: "Login Password must be between 6-32 characters", kind: "account", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "20004", text: "Type of account must be between 0 and 1", kind: "account", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "20005", text: "Account betting status must be between 0 and 1", kind: "account", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "20006", text: "Special characters not allowed in Login ID", kind: "account", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "20007", text: "Special characters not allowed in password", kind: "account", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "20008", text: "Account is suspended", kind: "account", http: 403, uncertain: false, action: "", shown: "Your live casino account is suspended. Please contact support." },
    Code { code: "20009", text: "Wrong password found", kind: "account", http: 500, uncertain: false, action: "reset_password", shown: "" },
    Code { code: "30000", text: "Input amount is abnormal and should be greater than 0", kind: "finance", http: 400, uncertain: false, action: "", shown: "Amount must be greater than 0." },
    Code { code: "30001", text: "Player's balance is insufficient", kind: "finance", http: 400, uncertain: false, action: "", shown: "Insufficient live casino balance." },
    Code { code: "30002", text: "Merchant's balance is insufficient", kind: "finance", http: 503, uncertain: false, action: "admin_alert", shown: "" },
    Code { code: "30003", text: "Player's bank account is unavailable", kind: "finance", http: 503, uncertain: false, action: "", shown: "" },
    Code { code: "30004", text: "Merchant's bank account is unavailable", kind: "finance", http: 503, uncertain: false, action: "admin_alert", shown: "" },
    Code { code: "30005", text: "Serial number exceeds 50 characters", kind: "finance", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "30006", text: "Serial number is already used", kind: "finance", http: 409, uncertain: true, action: "verify_transfer", shown: "" },
    Code { code: "30007", text: "Transaction number does not exist", kind: "finance", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "30008", text: "API error", kind: "finance", http: 502, uncertain: true, action: "verify_transfer", shown: "" },
    Code { code: "30009", text: "Language error", kind: "param", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "30010", text: "Devices error", kind: "param", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "30011", text: "Player's account Error", kind: "finance", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "30012", text: "Player's bank account Error", kind: "finance", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "30016", text: "Current wallet type doesn't support the interface", kind: "finance", http: 500, uncertain: false, action: "admin_alert", shown: "" },
    Code { code: "30017", text: "tableId and gameTypeId can't exist at the same time", kind: "param", http: 400, uncertain: false, action: "", shown: "" },
    Code { code: "40443", text: "Single-service instance overall rate limiting exceeded", kind: "rate_limit", http: 429, uncertain: false, action: "", shown: "" },
    Code { code: "40444", text: "Default rate limiting for all interfaces failed", kind: "rate_limit", http: 429, uncertain: false, action: "", shown: "" },
    Code { code: "40445", text: "Fixed interface rate limiting failed", kind: "rate_limit", http: 429, uncertain: false, action: "", shown: "" },
    Code { code: "40446", text: "Dynamic interface rate limiting failed", kind: "rate_limit", http: 429, uncertain: false, action: "", shown: "" },
    Code { code: "40447", text: "Fixed IP, fixed interface rate limiting failed", kind: "rate_limit", http: 429, uncertain: false, action: "", shown: "" },
    Code { code: "90000", text: "Parameter error", kind: "param", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "90001", text: "Missing parameter", kind: "param", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "90002", text: "Missing request header parameter", kind: "param", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "90003", text: "Date Format Error (yyyy-MM-dd HH:mm:ss)", kind: "param", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "90004", text: "Date Format Error (yyyyMMdd)", kind: "param", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "90005", text: "Timestamp should be 13 digits", kind: "param", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "90006", text: "Index Page error", kind: "param", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "90007", text: "Request header parameter does not match encrypted parameter value", kind: "param", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "90010", text: "Date and Time Error", kind: "param", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "91110", text: "JSON format parsing error", kind: "param", http: 500, uncertain: false, action: "", shown: "" },
    Code { code: "91111", text: "Business logic error", kind: "system", http: 502, uncertain: true, action: "verify_transfer", shown: "" },
    Code { code: "92222", text: "Access denied (IP not whitelisted)", kind: "security", http: 503, uncertain: false, action: "admin_alert", shown: "" },
    Code { code: "93333", text: "Merchant status is not available", kind: "security", http: 503, uncertain: false, action: "admin_alert", shown: "" },
    Code { code: "93334", text: "Merchant has no secret key available", kind: "security", http: 503, uncertain: false, action: "admin_alert", shown: "" },
    Code { code: "93335", text: "Domain does not exist", kind: "security", http: 503, uncertain: false, action: "admin_alert", shown: "" },
    Code { code: "94444", text: "Too many simultaneous requests", kind: "rate_limit", http: 429, uncertain: false, action: "", shown: "" },
    Code { code: "95555", text: "Access timeout", kind: "system", http: 504, uncertain: true, action: "verify_transfer", shown: "" },
    Code { code: "96666", text: "System error", kind: "system", http: 502, uncertain: true, action: "verify_transfer", shown: "" },
    Code { code: "97777", text: "Decryption failed (check aesKey / PKCS5Padding)", kind: "security", http: 500, uncertain: false, action: "admin_alert", shown: "" },
    Code { code: "97778", text: "Verification signature failed (check md5Key / raw JSON)", kind: "security", http: 500, uncertain: false, action: "admin_alert", shown: "" },
    Code { code: "97779", text: "System is under maintenance", kind: "system", http: 503, uncertain: false, action: "maintenance", shown: "Live casino is under maintenance. Please try again later." },
    Code { code: "97780", text: "Recharged amount is less than lowest configuration", kind: "finance", http: 400, uncertain: false, action: "", shown: "Amount is below the minimum transfer." },
    Code { code: "97781", text: "Recharged amount is less than 1 game currency", kind: "finance", http: 400, uncertain: false, action: "", shown: "Amount is below the minimum transfer." },
    Code { code: "97788", text: "Bonus turnover not completed", kind: "finance", http: 400, uncertain: false, action: "", shown: "Your live casino bonus turnover is not completed yet, so the balance cannot be withdrawn." },
    Code { code: "98888", text: "Service unavailable / Request timed out", kind: "system", http: 504, uncertain: true, action: "verify_transfer", shown: "" },
    Code { code: "99999", text: "Others / Unknown error", kind: "system", http: 502, uncertain: true, action: "verify_transfer", shown: "" },
    Code { code: "TIMEOUT", text: "Request timed out (no response)", kind: "transport", http: 504, uncertain: true, action: "verify_transfer", shown: "" },
    Code { code: "NETWORK", text: "Network error talking to provider", kind: "transport", http: 502, uncertain: true, action: "verify_transfer", shown: "" },
    Code { code: "BAD_RESPONSE", text: "Unparseable provider response", kind: "transport", http: 502, uncertain: true, action: "verify_transfer", shown: "" },
    Code { code: "CONFIG", text: "Live casino is not configured (missing env vars)", kind: "config", http: 503, uncertain: false, action: "", shown: "" },
    Code { code: "CIRCUIT_OPEN", text: "Provider circuit breaker open (request not sent)", kind: "transport", http: 503, uncertain: false, action: "", shown: "" },
];
/// অচেনা কোডে টাকার ব্যাপারে সবচেয়ে খারাপটাই ধরা হয়
pub fn describe(code: &str) -> (Code, String) {
    if let Some(c) = CODES.iter().find(|c| c.code == code) {
        return (Code { ..*c }, c.text.into());
    }
    let http = code.strip_prefix("HTTP_").and_then(|s| s.parse::<u16>().ok());
    let uncertain = http.is_none_or(|s| s >= 500);
    let c = Code { code: "", text: "", kind: if http.is_some() { "transport" } else { "system" }, http: 502, uncertain, action: if uncertain { "verify_transfer" } else { "" }, shown: "" };
    (c, http.map_or("Unknown provider code".into(), |s| format!("Provider HTTP {s}")))
}
/// নিজের যাচাইয়ে আটকানো: অনুরোধ যায়নি
const LOCAL: &str = "local-validate";
pub fn refuse(op: &'static str, code: &str, said: Option<String>, response: Value) -> Oops {
    let (c, text) = describe(code);
    let full = format!("[live-casino] {op} → {code}: {}", said.as_deref().filter(|s| !s.is_empty()).unwrap_or(&text));
    Oops::Api(Refusal { code: code.into(), op, uncertain: c.uncertain, said: said.filter(|s| !s.is_empty()), full, response, moved: Value::Null })
}
pub fn never_sent(r: &Refusal) -> bool {
    r.op == LOCAL || r.code == "CONFIG"
}

/// (নাম, পথ, v2-তেও আছে, টাকার কল, তথ্যের সার্ভার, পাতার হেডার লাগে না)
type End = (&'static str, &'static str, bool, bool, bool, bool);
const ENDS: [End; 25] = [
    ("create", "/api/merchant/create/v1", true, false, false, false),
    ("fastGame", "/api/merchant/fastGame/v1", true, true, false, false),
    ("balance", "/api/merchant/balance/v1", false, false, false, false),
    ("deposit", "/api/merchant/deposit/v1", false, true, false, false),
    ("withdraw", "/api/merchant/withdraw/v1", false, true, false, false),
    ("transfer", "/api/merchant/transfer/v1", false, true, false, false),
    ("forwardGame", "/api/merchant/forwardGame/v1", true, false, false, false),
    ("tryPlay", "/api/merchant/tryPlay/v1", false, false, false, false),
    ("enableUserBetd", "/api/merchant/enableUserBetd/v1", false, false, false, false),
    ("resetLoginPwd", "/api/merchant/resetLoginPwd/v1", false, false, false, false),
    ("checkMaintaince", "/api/merchant/checkMaintaince/v1", false, false, false, false),
    ("betLimit", "/api/merchant/betLimit", false, false, false, false),
    ("foreLeaveTable", "/api/merchant/foreLeaveTable/v1", false, false, false, false),
    ("agentTableNumber", "/api/merchant/agentTableNumber/v1", false, false, false, false),
    ("betHistoryRecord", "/data/merchant/betHistoryRecord/v1", false, false, true, false),
    ("reportAgent", "/data/merchant/reportAgent/v1", false, false, true, false),
    ("reportPlayer", "/data/merchant/reportPlayer/v1", false, false, true, false),
    ("matchAccountChange", "/data/merchant/matchAccountChange/v1", false, false, true, false),
    ("onlineUsers", "/data/merchant/onlineUsers/v1", false, false, true, false),
    ("activityRecord", "/data/merchant/activityRecord/v1", false, false, true, false),
    ("rewardRecordList", "/data/merchant/rewardRecordList/v1", false, false, true, false),
    ("lives", "/data/merchant/lives/v2", false, false, true, false),
    ("queryAbnormalBettingData", "/data/merchant/queryAbnormalBettingData/v1", false, false, true, false),
    ("goodRoadTables", "/data/merchant/goodRoadTables/v1", false, false, true, false),
    ("playerIsOnline", "/data/merchant/playerIsOnline/v1", false, false, true, true),
];
/// মুদ্রা অনুযায়ী সবচেয়ে ছোট জমা (নথির ৪.৪)
const LEAST: [(&str, f64); 32] = [
    ("CNY", 1.0), ("KRW", 200.0), ("MYR", 1.0), ("USD", 1.0), ("JPY", 20.0), ("THB", 5.0), ("BTC", 1.0), ("VND", 5000.0), ("EUR", 1.0), ("HKD", 1.0), ("AUD", 1.0), ("TWD", 5.0), ("DBZ", 1.0), ("MOP", 1.0), ("GBP", 1.0), ("OBGC", 1.0),
    ("USDT", 1.0), ("BND", 1.0), ("IDR", 2500.0), ("INR", 13.0), ("CBO", 1.0), ("VNDONETH", 1000.0), ("IDRONETH", 1000.0), ("MMK", 400.0), ("BDT", 16.0), ("BRL", 1.0), ("ZMW", 3.0), ("KES", 20.0), ("TSTWD", 720.0), ("ETB", 8.0), ("PKR", 40.0),
    ("LKR", 40.0),
];
const BUSY: [&str; 6] = ["40443", "40444", "40445", "40446", "40447", "94444"];

pub struct Config {
    pub api: String,
    pub data: String,
    pub merchant: String,
    parents: Vec<String>,
    pub aes: String,
    pub cbc: bool,
    pub iv: String,
    pub md5: String,
    pub prefix: String,
    pub odd: String,
    pub currency: String,
    pub rate: f64,
    pub single: bool,
    /// খেলা শেষে ফেরার ঠিকানা
    pub back: String,
    /// নিজে বসানো থাকলে তবেই; দ্রুত খোলা আর চেষ্টা করে দেখায়
    pub own_back: String,
    wait_ms: u64,
    data_wait_ms: u64,
    busy_retries: u32,
    read_retries: u32,
    pause_ms: u64,
    headers: bool,
    pub zone: String,
    log: bool,
    pub v1: bool,
    language: String,
    data_path: String,
    pub lobby_on: bool,
    pub auto: bool,
    least: Option<f64>,
}
fn root(url: &str) -> String {
    let mut u = js::trim(url).trim_end_matches('/').to_string();
    for tail in ["/api/data/merchant", "/api/data", "/api/merchant", "/api"] {
        if u.len() > tail.len() && u.is_char_boundary(u.len() - tail.len()) && u[u.len() - tail.len()..].eq_ignore_ascii_case(tail) {
            u.truncate(u.len() - tail.len());
            break;
        }
    }
    u
}
impl Config {
    pub fn read(s: &Settings, site: &str) -> Config {
        let one = |names: &[&str]| names.iter().map(|k| s.get(k)).find(|v| !v.is_empty()).unwrap_or_default();
        let or = |v: String, usual: &str| if v.is_empty() { usual.to_string() } else { v };
        let number = |v: String| Some(js::number(&v)).filter(|n| !v.is_empty() && n.is_finite());
        let some = |v: String, usual: f64| number(v).filter(|n| *n != 0.0).unwrap_or(usual);
        let currency = one(&["DB_LIVE_CURRENCY", "LIVE_CURRENCY"]).to_uppercase();
        let rate = one(&["DB_LIVE_RATE"]);
        let md5 = one(&["DB_LIVE_MD5_KEY", "LIVE_MD5_KEY"]);
        let parent = one(&["DB_LIVE_PARENT_CODE"]);
        Config {
            api: root(&or(one(&["DB_LIVE_API_URL", "LIVE_API_ROOT"]), "https://api.obothapi.com")),
            data: root(&or(one(&["DB_LIVE_DATA_URL", "LIVE_DATA_API_ROOT"]), "https://api-data.obothapi.com")),
            merchant: one(&["DB_LIVE_MERCHANT_CODE", "LIVE_MERCHANT_CODE"]),
            parents: ["9JENAA".to_string(), parent].into_iter().filter(|p| !p.is_empty()).collect(),
            aes: one(&["DB_LIVE_SECRET_KEY", "LIVE_AES_KEY"]),
            cbc: one(&["DB_LIVE_AES_MODE"]).eq_ignore_ascii_case("cbc"),
            iv: one(&["DB_LIVE_AES_IV"]),
            md5,
            prefix: one(&["DB_LIVE_PREFIX", "LIVE_MERCHANT_PREFIX"]),
            odd: one(&["DB_LIVE_ODD_TYPE", "LIVE_DEFAULT_ODD_TYPE"]),
            rate: if !rate.is_empty() { js::number(&rate) } else if currency.is_empty() || currency == "BDT" { 1.0 } else { f64::NAN },
            currency,
            single: one(&["DB_LIVE_WALLET_MODE"]).eq_ignore_ascii_case("single"),
            own_back: one(&["DB_LIVE_RETURN_URL", "LIVE_BACK_URL"]),
            back: or(one(&["DB_LIVE_RETURN_URL", "LIVE_BACK_URL"]), &format!("{}/games?from=db-live", site.trim_end_matches('/'))),
            wait_ms: some(one(&["DB_LIVE_TIMEOUT_MS", "LIVE_API_TIMEOUT_MS"]), 30_000.0) as u64,
            data_wait_ms: some(one(&["DB_LIVE_DATA_TIMEOUT_MS", "LIVE_DATA_TIMEOUT_MS"]), 30_000.0) as u64,
            busy_retries: number(one(&["LIVE_RATE_LIMIT_MAX_RETRIES"])).unwrap_or(4.0) as u32,
            read_retries: number(one(&["DB_LIVE_READ_RETRIES"])).unwrap_or(2.0) as u32,
            pause_ms: some(one(&["LIVE_RATE_LIMIT_BASE_MS"]), 500.0) as u64,
            headers: one(&["LIVE_DATA_SEND_HEADERS"]) != "false",
            zone: or(one(&["LIVE_API_TZ"]), "+08:00"),
            log: one(&["DB_LIVE_LOG_CALLS"]) != "false",
            v1: one(&["DB_LIVE_API_VERSION", "LIVE_API_VERSION"]).eq_ignore_ascii_case("v1"),
            language: or(one(&["DB_LIVE_PLAYER_LANGUAGE"]), "en"),
            data_path: or(one(&["DB_LIVE_DATA_PATH_PREFIX"]), "/data/merchant").trim_end_matches('/').into(),
            lobby_on: one(&["DB_LIVE_LOBBY_ENABLED"]) != "false",
            auto: or(one(&["DB_LIVE_AUTO_TRANSFER"]), "all").eq_ignore_ascii_case("all"),
            least: number(one(&["DB_LIVE_MIN_DEPOSIT"])).filter(|n| *n >= 0.0),
        }
    }
    pub fn problems(&self) -> Vec<String> {
        let mut p = Vec::new();
        if self.api.is_empty() {
            p.push("DB_LIVE_API_URL missing".into());
        }
        if self.merchant.is_empty() {
            p.push("DB_LIVE_MERCHANT_CODE missing".into());
        } else if self.parents.iter().any(|c| c.eq_ignore_ascii_case(&self.merchant)) {
            p.push(format!("DB_LIVE_MERCHANT_CODE is the Line Provider parent code ({}); use the activated Standard Sub-Merchant code", self.merchant));
        }
        if ![16, 24, 32].contains(&self.aes.len()) {
            p.push("DB_LIVE_SECRET_KEY must be 16, 24 or 32 characters".into());
        }
        if self.cbc && self.iv.len() != 16 {
            p.push("DB_LIVE_AES_IV must be 16 characters when DB_LIVE_AES_MODE=cbc".into());
        }
        if self.md5.is_empty() {
            p.push("DB_LIVE_MD5_KEY missing".into());
        }
        if !(self.rate > 0.0) {
            p.push(format!("DB_LIVE_RATE required when DB_LIVE_CURRENCY={} (provider units per 1 BDT)", self.currency));
        }
        p
    }
    /// নিজের চাবিতে সই ও গোপন লেখা খুলে মেলানো, নেট ছাড়া
    pub fn self_test(&self) -> Value {
        let source = json!({ "loginName": format!("{}selftest", self.prefix), "timestamp": 1_700_000_000_000_i64 }).to_string();
        let back = seal(source.as_bytes(), self.aes.as_bytes(), self.iv()).and_then(|s| crate::dbg::open(&s, self.aes.as_bytes(), self.iv()));
        match back {
            Some(b) => json!({ "ok": b == source, "aes": format!("aes-{}-{}", self.aes.len() * 8, if self.cbc { "cbc" } else { "ecb" }), "envelopeFields": ["merchantCode", "params", "signature"] }),
            None => json!({ "ok": false, "error": "DB_LIVE_SECRET_KEY must be 16, 24 or 32 bytes" }),
        }
    }
    pub fn ready(&self) -> bool {
        self.problems().is_empty()
    }
    pub fn to_provider(&self, taka: f64) -> f64 {
        money::money_round2(if self.rate == 1.0 { taka } else { taka * self.rate })
    }
    /// প্রোভাইডার যত নাড়িয়েছে তার বেশি কখনো নয়
    pub fn from_provider(&self, n: f64) -> f64 {
        if self.rate == 1.0 { money::money_round2(n) } else { money::money_floor2(n / self.rate) }
    }
    pub fn least(&self) -> f64 {
        let currency = if self.currency.is_empty() { "BDT" } else { &self.currency };
        self.least.unwrap_or_else(|| LEAST.iter().find(|(c, _)| *c == currency).map_or(1.0, |(_, n)| *n))
    }
    pub fn login_name(&self, user: i32) -> String {
        let id = user.to_string();
        let width = 8usize.saturating_sub(self.prefix.len()).max(id.len());
        format!("{}{id:0>width$}", self.prefix)
    }

    fn iv(&self) -> Option<&[u8]> {
        self.cbc.then_some(self.iv.as_bytes())
    }
    fn read_data(&self, v: &Value) -> Value {
        let Some(s) = v.as_str().filter(|s| !s.is_empty()) else { return v.clone() };
        if s.trim_start().starts_with(['[', '{']) {
            return big(s).unwrap_or_else(|| v.clone());
        }
        let coded = s.len() % 4 == 0 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=\r\n".contains(&b));
        let plain = coded.then(|| open(&BASE64_STANDARD.decode(s.replace(['\r', '\n'], "")).ok()?, self.aes.as_bytes(), self.iv())).flatten();
        plain.map_or_else(|| v.clone(), |p| big(&p).unwrap_or_else(|| p.into()))
    }

    /// (তথ্য, পুরো উত্তর); কোড ২০০ না হলে ভুল। params-এর Null বাদ যায়
    pub async fn call(&self, db: &Arc<Db>, op: &'static str, params: &[(&str, Value)]) -> Done<(Value, Value)> {
        let at = Instant::now();
        let r = self.send(db, op, params).await;
        if self.log {
            let of = |k: &str| params.iter().find(|(n, _)| *n == k).map_or(Value::Null, |(_, v)| v.clone());
            let mut v = json!({ "svc": "db-live", "method": op, "code": r.as_ref().err().map_or("200", Oops::code), "ms": at.elapsed().as_millis() as u64 });
            if let Some(n) = of("loginName").as_str() {
                v["loginName"] = mask(n).into();
            }
            if !of("transferNo").is_null() {
                v["transferNo"] = of("transferNo");
            }
            if let Err(Oops::Api(e)) = &r {
                v["outcome"] = if e.uncertain { "uncertain" } else { "rejected" }.into();
                v["msg"] = e.said.as_deref().map(|s| cut(s, 120)).into();
            }
            println!("{v}");
        }
        r
    }
    fn pause(&self, n: u32) -> Duration {
        let mut b = [0u8; 8];
        getrandom::fill(&mut b).ok();
        let base = self.pause_ms.saturating_mul(1 << n.min(16)) + u64::from_be_bytes(b) % self.pause_ms.max(1);
        Duration::from_millis(base.min(15_000))
    }
    async fn send(&self, db: &Arc<Db>, op: &'static str, params: &[(&str, Value)]) -> Done<(Value, Value)> {
        // একসাথে এতগুলোর বেশি কল নয়
        static SLOTS: LazyLock<tokio::sync::Semaphore> = LazyLock::new(|| tokio::sync::Semaphore::new(std::env::var("LIVE_API_MAX_CONCURRENCY").ok().and_then(|v| v.trim().parse().ok()).filter(|n| *n > 0).unwrap_or(8)));
        let (_, path, versions, money, data, pageless) = *ENDS.iter().find(|e| e.0 == op).ok_or_else(|| refuse(op, "CONFIG", None, Value::Null))?;
        if !self.ready() {
            return Err(refuse(op, "CONFIG", None, Value::Null));
        }
        let mut inner: Map<String, Value> = params.iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| ((*k).to_string(), v.clone())).collect();
        inner.entry("timestamp").or_insert_with(|| (now_ms() as i64).into());
        let page = inner.get("pageIndex").map(js::string);
        let source = Value::Object(inner).to_string();
        let sealed = seal(source.as_bytes(), self.aes.as_bytes(), self.iv()).ok_or_else(|| refuse(op, "CONFIG", None, Value::Null))?;
        let body = json!({ "merchantCode": self.merchant, "params": BASE64_STANDARD.encode(sealed), "signature": digest(&format!("{source}{}", self.md5)).to_uppercase() }).to_string();
        let path = if versions && !self.v1 { format!("{}/v2", path.trim_end_matches("/v1")) } else { path.into() };
        let url = if data { format!("{}{}{}", self.data, self.data_path, &path["/data/merchant".len()..]) } else { format!("{}{path}", self.api) };
        let mut headers = vec![("content-type", "application/json".to_string()), ("accept", "application/json".into())];
        if data && self.headers {
            headers.push(("merchantCode", self.merchant.clone()));
            if let Some(p) = page.filter(|_| !pageless) {
                headers.push(("pageIndex", p));
            }
        }
        let name = if money { "wallet:live-casino" } else { "live-casino" };
        let (mut again, mut dropped) = (0, 0);
        loop {
            let c = Call { method: "POST", url: url.clone(), headers: headers.clone(), body: Some(body.clone()) };
            let slot = SLOTS.acquire().await;
            let sent = vendor::call(db, How { name, breaker: !money, wait_ms: if data { self.data_wait_ms } else { self.wait_ms } }, c).await;
            drop(slot);
            let (status, body) = match sent {
                Ok(r) => r,
                Err(f) if f.code == "CIRCUIT_OPEN" => return Err(refuse(op, "CIRCUIT_OPEN", None, Value::Null)),
                Err(_) if !money && dropped < self.read_retries => {
                    tokio::time::sleep(self.pause(dropped)).await;
                    dropped += 1;
                    again += 1;
                    continue;
                }
                Err(f) => return Err(refuse(op, if f.code.ends_with("TIMEOUT") { "TIMEOUT" } else { "NETWORK" }, Some(f.text), Value::Null)),
            };
            if status == 429 && again < self.busy_retries {
                tokio::time::sleep(self.pause(again)).await;
                again += 1;
                continue;
            }
            let text = String::from_utf8_lossy(&body);
            if !(200..300).contains(&status) {
                return Err(refuse(op, &format!("HTTP_{status}"), Some(cut(&text, 200)), Value::Null));
            }
            let Some(v) = big(&text) else { return Err(refuse(op, "BAD_RESPONSE", Some(cut(&text, 200)), Value::Null)) };
            let code = if v["code"].is_null() { "BAD_RESPONSE".into() } else { js::string(&v["code"]) };
            if code == "200" {
                return Ok((self.read_data(&v["data"]), v));
            }
            if BUSY.contains(&code.as_str()) && again < self.busy_retries {
                tokio::time::sleep(self.pause(again)).await;
                again += 1;
                continue;
            }
            let said = ["message", "msg"].iter().find_map(|k| v[*k].as_str().filter(|s| !s.is_empty()).map(String::from));
            return Err(refuse(op, &code, said, v));
        }
    }

    pub fn name(&self, login: &str) -> Done<Value> {
        let bad = |code: &str| Err(refuse(LOCAL, code, None, Value::Null));
        if !self.prefix.is_empty() && !login.starts_with(&self.prefix) {
            return bad("10000");
        }
        if !(8..=50).contains(&login.len()) {
            return bad("20002");
        }
        if !login.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return bad("20006");
        }
        Ok(login.into())
    }
    fn word(password: &str) -> Done<Value> {
        let bad = |code: &str| Err(refuse(LOCAL, code, None, Value::Null));
        if !(6..=32).contains(&password.len()) {
            return bad("20003");
        }
        if password.bytes().all(|b| b.is_ascii_alphanumeric()) { Ok(password.into()) } else { bad("20007") }
    }
    /// v1-এ লাগে, v2-তে পাঠানো যায় না
    fn odd(&self, own: &str) -> Value {
        Some(if own.is_empty() { &self.odd } else { own }).filter(|o| self.v1 && !o.is_empty()).map_or(Value::Null, |o| o.into())
    }
    pub async fn create(&self, db: &Arc<Db>, login: &str, password: &str, odd: &str) -> Done<(Value, Value)> {
        self.call(db, "create", &[("loginName", self.name(login)?), ("loginPassword", Config::word(password)?), ("oddType", self.odd(odd)), ("lang", 1.into())]).await
    }
    pub async fn password(&self, db: &Arc<Db>, login: &str, password: &str) -> Done<(Value, Value)> {
        self.call(db, "resetLoginPwd", &[("loginName", self.name(login)?), ("newPassword", Config::word(password)?)]).await
    }
    pub async fn balance(&self, db: &Arc<Db>, login: &str) -> Done<f64> {
        let (data, _) = self.call(db, "balance", &[("loginName", self.name(login)?)]).await?;
        balance_of(&data).ok_or_else(|| refuse("balance", "BAD_RESPONSE", None, Value::Null))
    }
    /// op: deposit বা withdraw
    pub async fn transfer(&self, db: &Arc<Db>, op: &'static str, login: &str, no: &str, amount: f64) -> Done<(Value, Value)> {
        self.call(db, op, &[("loginName", self.name(login)?), ("transferNo", Config::number(no)?), ("amount", Config::amount(amount)?), ("showBalance", 1.into())]).await
    }
    pub async fn query(&self, db: &Arc<Db>, login: &str, no: &str) -> Done<(Value, Value)> {
        self.call(db, "transfer", &[("transferNo", Config::number(no)?), ("loginName", self.name(login)?)]).await
    }
    pub fn number(no: &str) -> Done<Value> {
        if no.is_empty() || no.len() > 50 { Err(refuse(LOCAL, "30005", None, Value::Null)) } else { Ok(no.into()) }
    }
    fn amount(n: f64) -> Done<Value> {
        if n.is_finite() && n > 0.0 { Ok(js::num(money::money_round2(n))) } else { Err(refuse(LOCAL, "30000", None, Value::Null)) }
    }
    /// op: forwardGame বা fastGame; extra: টাকাসহ fastGame-এ amount ও transferNo
    pub async fn launch(&self, db: &Arc<Db>, op: &'static str, login: &str, password: &str, odd: &str, seat: &Seat, extra: &[(&str, Value)]) -> Done<(Value, Value)> {
        if !seat.table.is_null() && !seat.kind.is_null() {
            return Err(refuse(LOCAL, "30017", None, Value::Null));
        }
        let mut p = vec![("loginName", self.name(login)?), ("loginPassword", Config::word(password)?), ("oddType", self.odd(odd)), ("lang", 1.into())];
        let back = if op == "fastGame" { &self.own_back } else { &self.back };
        p.extend([("deviceType", js::num(seat.device)), ("backurl", text(back)), ("gameTypeId", seat.kind.clone()), ("tableId", seat.table.clone()), ("ip", seat.ip.as_str().into()), ("playerLanguageV2", self.language.as_str().into())]);
        p.extend(extra.iter().cloned());
        self.call(db, op, &p).await
    }
}
/// খালি হলে বাদ
pub fn text(s: &str) -> Value {
    if s.is_empty() { Value::Null } else { s.into() }
}
/// কোথায় বসে খেলবে
#[derive(Clone, Default)]
pub struct Seat {
    pub device: f64,
    /// গেমের ধরন, সংখ্যা; Null = লবি
    pub kind: Value,
    pub table: Value,
    pub ip: String,
}
impl Seat {
    pub fn device(mobile: bool) -> f64 {
        let (k, usual) = if mobile { ("LIVE_DEVICE_TYPE_MOBILE", 2.0) } else { ("LIVE_DEVICE_TYPE_PC", 1.0) };
        Some(js::number(&std::env::var(k).unwrap_or_default())).filter(|n| n.is_finite() && *n != 0.0).unwrap_or(usual)
    }
}
/// (ঠিকানা, টোকেন)
pub fn link_of(data: &Value) -> (Option<String>, Value) {
    if let Some(s) = data.as_str() {
        return (Some(s.into()).filter(|s: &String| !s.is_empty()), Value::Null);
    }
    let pick = |names: &[&str]| names.iter().find_map(|k| data[*k].as_str().filter(|s| !s.is_empty()).map(String::from));
    (pick(&["URL", "url", "gameUrl", "forwardUrl"]), pick(&["token", "Token"]).into())
}
pub fn mask(s: &str) -> String {
    if s.len() <= 4 || !s.is_ascii() { "****".into() } else { format!("{}***{}", &s[..3], &s[s.len() - 2..]) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_and_codes() {
        for (a, b) in [("https://x.test/api/data/merchant/", "https://x.test"), (" https://x.test/API ", "https://x.test"), ("https://x.test", "https://x.test"), ("https://x.test/other", "https://x.test/other")] {
            assert_eq!(root(a), b);
        }
        assert_eq!((describe("30001").0.uncertain, describe("77").0.uncertain, describe("HTTP_404").0.uncertain, describe("HTTP_502").1), (false, true, false, "Provider HTTP 502".into()));
        assert_eq!(describe("20008").0.http, 403);
        assert_eq!(link_of(&json!({ "URL": "https://a", "token": "t" })), (Some("https://a".into()), "t".into()));
    }
}
