//! সদস্যের ছোট কাজ: অন্য ডিভাইস থেকে লগআউট, নিজেকে বিরত রাখা, ইমেইল যাচাই (routes/profile.js, routes/auth.js),
//! সাপোর্ট চ্যাট শুরু (routes/chat.js, services/supportReports.js) ও টিকেট কেনা (routes/tickets.js, services/tickets.js)।
//!
//! ভুল হলে কিছুই বদলায় না, শুধু কারণটা জানানো হয় (Nope)। সকেট, Telegram, ইমেইল ও টিকেট বানানো পরে after.rs করে।
use hyper::http::request::Parts;
use hyper::{Response, StatusCode};
use livo_core::{js, money};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::net::IpAddr;
use std::time::Duration;
use tokio_postgres::Transaction;

use crate::accounts::{form, hex, random_hex, Tally};
use crate::claims::below;
use crate::db::Noted;
use crate::limits::{Limit, Who, GUEST, USER};
use crate::reads::{account, broken, Reads, Reply};
use crate::session::is_english;
use crate::texts::Texts;
use crate::Body;

/// routes/chat.js supportReportLimiter
const REPORTS: Limit = Limit { max: 10, window: Duration::from_secs(600) };
/// routes/auth.js verifyResendLimiter
const RESENDS: Limit = Limit { max: 5, window: Duration::from_secs(900) };
/// services/supportReports.js CATEGORIES: (নাম, লেখার key, অ্যাডমিনের নাম, ফর্মে যা লাগবেই)
const TOPICS: [(&str, &str, &str, Option<&[&str]>); 7] = [
    ("deposit", "chat_deposit_issue", "জমার সমস্যা", Some(&["senderNumber", "receiverNumber", "transactionId", "occurredAt"])),
    ("withdraw", "chat_withdraw_issue", "উত্তোলনের সমস্যা", Some(&["receiverNumber", "occurredAt"])),
    ("bonus", "chat_bonus_issue", "বোনাস সমস্যা", None),
    ("login", "chat_login_issue", "লগইন সমস্যা", None),
    ("ticket", "chat_ticket_issue", "টিকেট ইস্যু", None),
    ("football", "chat_football_issue", "ফুটবল ইস্যু", None),
    ("other", "chat_other_issue", "অন্যান্য সমস্যা", None),
];
const REPORT_FIELDS: [(&str, &str); 4] = [("senderNumber", "chat_report_sender"), ("receiverNumber", "chat_report_receiver"), ("transactionId", "chat_report_trx"), ("occurredAt", "chat_report_time")];
/// JS Date-এর মতো, মিলিসেকেন্ড পর্যন্ত
const STAMP: &str = "to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"')";

/// সংখ্যা নয় এমন ডিভাইস নম্বর
const BAD: i32 = i32::MIN;

#[derive(Clone, PartialEq, Debug)]
pub enum Chore {
    Device(i32),
    OtherDevices,
    Exclude,
    Resend,
    Report,
    Agent,
    Reserve,
    Pay(String),
}
impl Chore {
    pub fn find(path: &str) -> Option<Chore> {
        Some(match path {
            "/profile/devices/logout-all-others" => Chore::OtherDevices,
            "/profile/responsible/self-exclude" => Chore::Exclude,
            "/resend-verification" => Chore::Resend,
            "/chat/report" => Chore::Report,
            "/chat/live-agent" => Chore::Agent,
            "/tickets/reserve" => Chore::Reserve,
            _ => match path.strip_prefix("/profile/devices/").and_then(|p| p.strip_suffix("/logout")) {
                Some(id) if !id.contains('/') => Chore::Device(crate::reads::parse_int(&crate::accounts::lenient(id)).and_then(|n| i32::try_from(n).ok()).unwrap_or(BAD)),
                Some(_) => return None,
                None => {
                    let r = path.strip_prefix("/tickets/checkout/")?.strip_suffix("/pay")?;
                    Chore::Pay(reference(r)?.to_string())
                }
            },
        })
    }
    fn feature(&self) -> Option<&'static str> {
        match self {
            Chore::Report | Chore::Agent => Some("live_chat"),
            Chore::Reserve | Chore::Pay(_) => Some("tickets"),
            _ => None,
        }
    }
    fn fields(&self) -> &'static [&'static str] {
        match self {
            Chore::Exclude => &["_csrf", "days"],
            Chore::Report => &["_csrf", "category", "senderNumber", "receiverNumber", "transactionId", "occurredAt"],
            Chore::Agent => &["_csrf", "category"],
            Chore::Reserve => &["_csrf", "category_id", "qty"],
            _ => &["_csrf"],
        }
    }
}

/// JSON বা ফর্ম; শুধু জানা ঘর, লেখা বা সংখ্যা
fn read(kind: &str, body: &[u8], known: &[&str]) -> Option<HashMap<String, String>> {
    match kind.split(';').next()?.trim() {
        "application/x-www-form-urlencoded" => form(body, known),
        "application/json" => serde_json::from_slice::<Map<String, Value>>(body)
            .ok()?
            .into_iter()
            .filter(|(k, _)| known.contains(&k.as_str()))
            .map(|(k, v)| {
                let v = match v {
                    Value::String(s) => s.replace('\0', ""),
                    // সমস্যার ফর্মে সংখ্যা চলে না, লেখাই লাগে (toAscii)
                    Value::Number(n) if !known.contains(&"senderNumber") => js::num_str(n.as_f64()?),
                    _ => String::new(),
                };
                Some((k, v))
            })
            .collect(),
        "" if body.is_empty() => Some(HashMap::new()),
        _ => None,
    }
}

/// services/supportReports.js toAscii
fn ascii(s: &str) -> String {
    let s: String = s.chars().map(|c| if ('০'..='৯').contains(&c) { char::from(b'0' + (c as u32 - 0x09E6) as u8) } else { c }).collect();
    js::trim(&s).to_string()
}
/// 'YYYY-MM-DDTHH:mm' → 'YYYY-MM-DD HH:mm'; ভবিষ্যৎ কি না ডাটাবেস দেখে
fn moment(s: &str) -> Option<String> {
    let b = s.as_bytes();
    (b.len() == 16 && b.iter().enumerate().all(|(i, c)| match i { 4 | 7 => *c == b'-', 10 => *c == b'T', 13 => *c == b':', _ => c.is_ascii_digit() })).then_some(())?;
    let n = |a: usize, z: usize| s[a..z].parse::<u32>().ok();
    let (y, mo, d, h, mi) = (n(0, 4)?, n(5, 7)?, n(8, 10)?, n(11, 13)?, n(14, 16)?);
    let days = match mo { 4 | 6 | 9 | 11 => 30, 2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29, 2 => 28, 1..=12 => 31, _ => return None };
    (y >= 2020 && (1..=days).contains(&d) && h < 24 && mi < 60).then(|| s.replace('T', " "))
}
/// ফর্মের ঘরগুলো, REPORT_FIELDS-এর ক্রমে; Err = যে ঘরটা ভুল
fn report(f: &HashMap<String, String>, needs: &[&str]) -> Result<[Option<String>; 4], &'static str> {
    let mut out: [Option<String>; 4] = Default::default();
    for (i, (field, _)) in REPORT_FIELDS.iter().enumerate() {
        let v = ascii(f.get(*field).map_or("", String::as_str));
        let v = if i < 2 { v.replace(|c: char| c == '-' || c.is_whitespace(), "") } else { v };
        if v.is_empty() {
            if needs.contains(field) {
                return Err(field);
            }
            continue;
        }
        let good = match i {
            0 | 1 => {
                let d = v.strip_prefix('+').unwrap_or(&v);
                ((6..=20).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit())).then_some(v)
            }
            2 => ((4..=40).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')).then_some(v),
            _ => moment(&v),
        };
        out[i] = Some(good.ok_or(*field)?);
    }
    Ok(out)
}
fn topic(f: &HashMap<String, String>) -> Option<&'static (&'static str, &'static str, &'static str, Option<&'static [&'static str]>)> {
    TOPICS.iter().find(|t| f.get("category").is_some_and(|c| c == t.0))
}
/// ঠিকানায় অর্ডারের নম্বর
pub fn reference(r: &str) -> Option<&str> {
    (!r.is_empty() && !r.contains('/')).then_some(r)
}
/// services/tickets.js randomCode
fn order_ref() -> Option<String> {
    const LETTERS: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let tail: String = (0..10).map(|_| Some(LETTERS[below(32)? as usize] as char)).collect::<Option<_>>()?;
    Some(format!("ORD-{tail}"))
}
pub fn hold_minutes() -> i32 {
    let v = std::env::var("TICKET_RESERVATION_MINUTES").unwrap_or_default();
    let digits: String = v.trim().chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok().filter(|n| *n > 0).unwrap_or(15)
}

/// কাজের ফল
#[derive(Default)]
struct Made {
    /// পাতা ও সেখানে দেখানোর বার্তা; ফাঁকা হলে JSON
    to: &'static str,
    say: String,
    json: Value,
    tell: Option<Value>,
    /// নতুন ব্যালেন্স সেশনে যাবে
    coins: Option<String>,
    /// সেশন শেষ
    leave: bool,
}

/// হয়নি: কারণ
enum Nope {
    Json(u16, Value),
    /// (পাতা, বার্তার ধরন, বার্তা)
    Page(&'static str, &'static str, String),
}
impl Chore {
    /// কারণ জানা না থাকলে: ডাটাবেসের সমস্যা
    fn trouble(&self, say: &Texts) -> Nope {
        let page = |to, key| Nope::Page(to, "error", say.get(key));
        match self {
            Chore::Device(_) => page("/profile/security/devices", "profile_device_logout_failed"),
            Chore::OtherDevices => page("/profile/security/devices", "common_retry_error"),
            Chore::Exclude => page("/profile/responsible", "profile_msg_28"),
            Chore::Resend => page("/profile", "auth_generic_error_retry"),
            Chore::Report => Nope::Json(500, json!({ "error": say.get("chat_report_failed") })),
            Chore::Agent => Nope::Json(500, json!({ "error": say.get("common_server_error_short") })),
            Chore::Reserve | Chore::Pay(_) => Nope::Json(500, json!({ "success": false, "error": "SERVER_ERROR", "message": say.get("common_server_error_short") })),
        }
    }
}

struct Doer<'a> {
    no: &'a std::sync::OnceLock<Nope>,
    tx: &'a Transaction<'a>,
    user: i32,
    sid: &'a str,
    tz: &'a str,
    f: &'a HashMap<String, String>,
    say: &'a Texts,
}
impl Doer<'_> {
    /// সবসময় None, যাতে `?` দিয়ে বেরোনো যায়
    fn no<T>(&self, why: Nope) -> Option<T> {
        self.no.set(why).ok();
        None
    }
    /// ফর্মের ভুল ঘর
    fn wrong<T>(&self, field: &str) -> Option<T> {
        self.no(Nope::Json(400, json!({ "error": self.say.get("chat_report_invalid"), "field": field })))
    }
    /// টিকেটের ভুল (routes/tickets.js fail)
    fn ticket<T>(&self, status: u16, code: &str) -> Option<T> {
        let key = match code {
            "SOLD_OUT" => "tickets_sold_out",
            "LIMIT_EXCEEDED" => "tickets_limit_exceeded",
            "RESERVATION_EXPIRED" => "tickets_reservation_expired",
            "INSUFFICIENT_FUNDS" => "balance_insufficient",
            _ => "common_server_error_short",
        };
        self.no(Nope::Json(status, json!({ "success": false, "error": code, "message": self.say.get(key) })))
    }
    async fn run(&self, sql: &str, args: &[&(dyn tokio_postgres::types::ToSql + Sync)]) -> Option<u64> {
        self.tx.execute(sql, args).await.noted()
    }

    async fn go(&self, c: &Chore) -> Option<Made> {
        match c {
            Chore::Device(BAD) => None,
            Chore::Device(id) => {
                let row = self.tx.query_opt("SELECT sid::text, device_name::text FROM device_sessions WHERE id = $1 AND user_id = $2 AND revoked_at IS NULL FOR UPDATE", &[id, &self.user]).await.noted()?;
                let made = Made { to: "/profile/security/devices", say: self.say.get("profile_device_logged_out"), ..Made::default() };
                let Some(row) = row else { return Some(made) };
                let sid: String = row.try_get(0).noted()?;
                let mine = sid == self.sid;
                self.run("UPDATE device_sessions SET revoked_at = NOW() WHERE id = $1", &[id]).await?;
                self.run("DELETE FROM user_sessions WHERE sid = $1", &[&sid]).await?;
                self.run("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL AND family_id IN (SELECT family_id FROM refresh_tokens WHERE user_id = $1 AND sid = $2)", &[&self.user, &sid]).await?;
                let name = row.try_get::<_, Option<String>>(1).noted()?.filter(|n| !n.is_empty()).unwrap_or_else(|| sid.clone());
                Some(Made { tell: Some(json!({ "what": "device", "gone": [sid], "name": name })), leave: mine, to: if mine { "/login" } else { made.to }, ..made })
            }
            Chore::OtherDevices => {
                self.run("UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL AND family_id NOT IN (SELECT family_id FROM refresh_tokens WHERE user_id = $1 AND sid = $2 AND revoked_at IS NULL)", &[&self.user, &self.sid]).await?;
                let rows = self.tx.query("UPDATE device_sessions SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL AND sid <> $2 RETURNING sid::text", &[&self.user, &self.sid]).await.noted()?;
                let gone: Vec<String> = rows.iter().map(|r| r.try_get(0).noted()).collect::<Option<_>>()?;
                self.run("DELETE FROM user_sessions WHERE sid = ANY($1)", &[&gone]).await?;
                let say = if gone.is_empty() { self.say.get("profile_no_other_devices") } else { self.say.with("profile_devices_logged_out_count", gone.len()) };
                Some(Made { to: "/profile/security/devices", say, tell: (!gone.is_empty()).then(|| json!({ "what": "devices", "gone": gone })), ..Made::default() })
            }
            Chore::Exclude => {
                let days = money::parse_number(&json!({ "raw": self.f.get("days").map_or("", String::as_str), "min": 1, "max": 3650, "decimals": 0 })).as_f64();
                let Some(days) = days.map(|d| d as i32) else { return self.no(Nope::Page("/profile/responsible", "error", self.say.get("profile_msg_29"))) };
                self.run("UPDATE users SET self_exclude_until = (NOW() AT TIME ZONE 'UTC') + make_interval(days => $1) WHERE id = $2", &[&days, &self.user]).await?;
                self.run("DELETE FROM user_sessions WHERE sid = $1", &[&self.sid]).await?;
                Some(Made { to: "/login", tell: Some(json!({ "what": "excluded" })), leave: true, ..Made::default() })
            }
            Chore::Resend => {
                let token = random_hex(32)?;
                let r = self.tx.query_opt("SELECT COALESCE(email, '') <> '', COALESCE(email_verified, false), COALESCE(last_verification_sent_at > (NOW() AT TIME ZONE 'UTC') - INTERVAL '60 seconds', false) FROM users WHERE id = $1 FOR UPDATE", &[&self.user]).await.noted()?;
                let is = |i: usize| r.as_ref().and_then(|r| r.try_get::<_, bool>(i).noted()).unwrap_or(false);
                let why = if !is(0) { Some(("error", "auth_no_email_on_account")) } else if is(1) { Some(("success", "auth_email_already_verified")) } else if is(2) { Some(("error", "auth_resend_cooldown")) } else { None };
                if let Some((kind, key)) = why {
                    return self.no(Nope::Page("/profile", kind, self.say.get(key)));
                }
                let mail: String = self
                    .tx
                    .query_opt(
                        "UPDATE users SET verification_token = $1, verification_token_expiry = (NOW() AT TIME ZONE 'UTC') + INTERVAL '24 hours', last_verification_sent_at = NOW()
                          WHERE id = $2 AND COALESCE(email, '') <> '' AND NOT COALESCE(email_verified, false) AND (last_verification_sent_at IS NULL OR last_verification_sent_at <= (NOW() AT TIME ZONE 'UTC') - INTERVAL '60 seconds')
                         RETURNING email::text",
                        &[&hex(&token), &self.user],
                    )
                    .await
                    .noted()??
                    .try_get(0)
                    .noted()?;
                let line = self.say.with("auth_verification_email_resent", &mail);
                Some(Made { to: "/profile", say: self.say.get("auth_verification_link_resent"), tell: Some(json!({ "what": "verify", "email": mail, "link": format!("/verify-email/{token}"), "line": line })), ..Made::default() })
            }
            Chore::Report => self.report().await,
            Chore::Agent => self.agent().await,
            Chore::Reserve => self.reserve().await,
            Chore::Pay(r) => self.pay(r).await,
        }
    }

    /// কথোপকথনের এখনকার অবস্থা, আর নতুন অনুরোধের পরেরটা; সারি লক থাকে
    async fn status(&self) -> Option<(String, &'static str)> {
        let now: String = self.tx.query_one("SELECT COALESCE(support_status, '')::text FROM users WHERE id = $1 FOR UPDATE", &[&self.user]).await.noted()?.try_get(0).noted()?;
        let next = if now == "connected" { "connected" } else { "waiting" };
        Some((now, next))
    }
    /// আগের কথা মুছে নতুন বার্তা; (id, সময়)
    async fn fresh(&self, message: &str) -> Option<(i32, String)> {
        self.run("DELETE FROM support_report_files WHERE report_id IN (SELECT id FROM support_reports WHERE user_id = $1)", &[&self.user]).await?;
        self.run("DELETE FROM chat_messages WHERE sender_id = $1 OR receiver_id = $1", &[&self.user]).await?;
        self.write(message).await
    }
    async fn write(&self, message: &str) -> Option<(i32, String)> {
        let sql = format!("INSERT INTO chat_messages (sender_id, receiver_id, message, is_admin, created_at) VALUES ($1, NULL, $2, false, date_trunc('milliseconds', clock_timestamp() AT TIME ZONE 'UTC')) RETURNING id, {STAMP}");
        let r = self.tx.query_one(&sql, &[&self.user, &message]).await.noted()?;
        Some((r.try_get(0).noted()?, r.try_get(1).noted()?))
    }
    async fn advance(&self, now: &str, next: &str) -> Option<bool> {
        if now == next {
            return Some(false);
        }
        self.run("UPDATE users SET support_status = $2, support_status_updated_at = NOW() WHERE id = $1", &[&self.user, &next]).await?;
        Some(true)
    }

    async fn report(&self) -> Option<Made> {
        let Some((name, label, _, Some(needs))) = topic(self.f) else { return self.wrong("category") };
        let data = match report(self.f, needs) {
            Ok(d) => d,
            Err(field) => return self.wrong(field),
        };
        let [from, to, trx, at] = &data;
        if let Some(at) = at {
            let past: bool = self.tx.query_one("SELECT $1::text::timestamp <= (NOW() AT TIME ZONE $2::text) + INTERVAL '1 hour'", &[at, &self.tz]).await.noted()?.try_get(0).noted()?;
            if !past {
                return self.wrong("occurredAt");
            }
        }
        let (now, next) = self.status().await?;
        let same = self
            .tx
            .query_opt(
                "SELECT id FROM support_reports WHERE user_id = $1 AND category = $2 AND sender_number IS NOT DISTINCT FROM $3 AND receiver_number IS NOT DISTINCT FROM $4
                    AND transaction_id IS NOT DISTINCT FROM $5 AND occurred_at IS NOT DISTINCT FROM $6::text::timestamp AND created_at > NOW() - INTERVAL '10 minutes' LIMIT 1",
                &[&self.user, name, from, to, trx, at],
            )
            .await
            .noted()?;
        if let Some(r) = same {
            return Some(Made { json: json!({ "reportId": r.try_get::<_, i32>(0).noted()?, "status": next, "duplicate": true, "message": null }), ..Made::default() });
        }
        self.run("DELETE FROM support_report_files WHERE report_id IN (SELECT id FROM support_reports WHERE user_id = $1)", &[&self.user]).await?;
        self.run("DELETE FROM chat_messages WHERE sender_id = $1 OR receiver_id = $1", &[&self.user]).await?;
        let id: i32 = self
            .tx
            .query_one(
                "INSERT INTO support_reports (user_id, category, sender_number, receiver_number, transaction_id, occurred_at) VALUES ($1, $2, $3, $4, $5, $6::text::timestamp) RETURNING id",
                &[&self.user, name, from, to, trx, at],
            )
            .await
            .noted()?
            .try_get(0)
            .noted()?;
        let mut message = format!("📋 {} ({} #R{id})", self.say.get(label), self.say.get("chat_report_ref"));
        for ((_, key), v) in REPORT_FIELDS.iter().zip(&data) {
            message.push_str(&format!("\n{}: {}", self.say.get(key), v.as_deref().unwrap_or("—")));
        }
        let (chat, stamp) = self.write(&message).await?;
        self.run("UPDATE support_reports SET chat_message_id = $2 WHERE id = $1", &[&id, &chat]).await?;
        let changed = self.advance(&now, next).await?;
        let fields: Map<String, Value> = REPORT_FIELDS.iter().zip(&data).map(|((k, _), v)| (k.to_string(), json!(v))).collect();
        Some(Made {
            json: json!({ "reportId": id, "status": next, "duplicate": false, "message": { "message": message, "createdAt": stamp } }),
            tell: Some(json!({ "what": "support", "report": id, "category": name, "data": fields, "chat": { "id": chat, "message": message, "createdAt": stamp }, "status": changed.then_some(next) })),
            ..Made::default()
        })
    }

    async fn agent(&self) -> Option<Made> {
        if !self.f.contains_key("category") {
            let (now, _) = self.status().await?;
            if matches!(now.as_str(), "waiting" | "connected") {
                return Some(Made { json: json!({ "status": now }), ..Made::default() });
            }
            self.advance(&now, "waiting").await?;
            return Some(Made { json: json!({ "status": "waiting", "message": null }), tell: Some(json!({ "what": "support", "status": "waiting", "alert": true, "live": true })), ..Made::default() });
        }
        let Some((_, label, admin, _)) = topic(self.f) else { return self.wrong("category") };
        let message = format!("📌 {}: {}", self.say.get("chat_report_topic"), self.say.get(label));
        let (now, next) = self.status().await?;
        let same = self
            .tx
            .query_opt("SELECT 1 FROM chat_messages WHERE sender_id = $1 AND is_admin = false AND message = $2 AND created_at > (NOW() AT TIME ZONE 'UTC') - INTERVAL '10 minutes' LIMIT 1", &[&self.user, &message])
            .await
            .noted()?
            .is_some();
        let chat = if same { None } else { Some(self.fresh(&message).await?) };
        let changed = self.advance(&now, next).await?;
        let shown = chat.as_ref().map(|(id, at)| json!({ "id": id, "message": message, "createdAt": at }));
        Some(Made {
            json: json!({ "status": next, "message": chat.as_ref().map(|(_, at)| json!({ "message": message, "createdAt": at })) }),
            tell: Some(json!({ "what": "support", "chat": shown, "status": changed.then_some(next), "alert": changed, "live": !same, "topic": admin })),
            ..Made::default()
        })
    }

    async fn reserve(&self) -> Option<Made> {
        let text = |k: &str| self.f.get(k).map_or("", String::as_str);
        let Some(n) = crate::reads::parse_int(text("qty")).filter(|n| (1..=50).contains(n)).map(|n| n as i32) else { return self.ticket(400, "INVALID_QTY") };
        let category: i64 = js::trim(text("category_id")).parse().ok()?;
        // এই লকেই একই শেষ টিকেট দুজনে পায় না
        let c = self
            .tx
            .query_opt(
                "SELECT c.event_id, COALESCE(c.total_qty, 0) - COALESCE(c.sold_qty, 0) >= $2, c.max_per_user, COALESCE(e.status = 'on_sale' AND e.event_date > NOW(), false) FROM ticket_categories c JOIN ticket_events e ON e.id = c.event_id
                  WHERE c.id = $1 FOR UPDATE OF c",
                &[&category, &n],
            )
            .await
            .noted()?;
        let Some(c) = c else { return self.ticket(404, "CATEGORY_NOT_FOUND") };
        if !c.try_get::<_, bool>(3).noted()? {
            return self.ticket(400, "EVENT_NOT_FOUND");
        }
        if !c.try_get::<_, bool>(1).noted()? {
            return self.ticket(400, "SOLD_OUT");
        }
        let mine: i64 = self.tx.query_one("SELECT COALESCE(SUM(qty), 0) FROM ticket_orders WHERE user_id = $1 AND category_id = $2 AND status IN ('reserved', 'paid')", &[&self.user, &category]).await.noted()?.try_get(0).noted()?;
        if mine + i64::from(n) > i64::from(c.try_get::<_, Option<i32>>(2).noted()?.unwrap_or(0)) {
            return self.ticket(400, "LIMIT_EXCEEDED");
        }
        self.run("UPDATE ticket_categories SET sold_qty = sold_qty + $1 WHERE id = $2", &[&n, &category]).await?;
        let r = order_ref()?;
        self.run(
            "INSERT INTO ticket_orders (order_ref, user_id, event_id, category_id, qty, unit_price, total, status, reserved_until)
             SELECT $1, $2, event_id, id, $4::int, price, price * $4::int, 'reserved', NOW() + make_interval(mins => $5) FROM ticket_categories WHERE id = $3",
            &[&r, &self.user, &category, &n, &hold_minutes()],
        )
        .await?;
        Some(Made { json: json!({ "success": true, "orderRef": r, "redirect": format!("/tickets/checkout/{r}") }), ..Made::default() })
    }

    /// টাকা কাটা, খাতা ও অর্ডার এক ট্রানজেকশনে; আগেই দেওয়া থাকলে আর কাটে না
    async fn pay(&self, r: &str) -> Option<Made> {
        let o = self.tx.query_opt("SELECT id, status, reserved_until IS NULL OR reserved_until > NOW(), total::text FROM ticket_orders WHERE order_ref = $1 AND user_id = $2 FOR UPDATE", &[&r, &self.user]).await.noted()?;
        let Some(o) = o else { return self.ticket(404, "ORDER_NOT_FOUND") };
        let (id, status): (i64, String) = (o.try_get(0).noted()?, o.try_get(1).noted()?);
        let mut made = Made { json: json!({ "success": true, "orderRef": r, "redirect": "/tickets/my-tickets" }), ..Made::default() };
        if status == "paid" {
            made.coins = self.tx.query_one("SELECT coins::text FROM users WHERE id = $1", &[&self.user]).await.noted()?.try_get(0).noted()?;
            return Some(made);
        }
        if status != "reserved" {
            return self.ticket(400, "ORDER_NOT_RESERVED");
        }
        if !o.try_get::<_, bool>(2).noted()? {
            return self.ticket(400, "RESERVATION_EXPIRED");
        }
        let total: String = o.try_get(3).noted()?;
        let left = self.tx.query_opt("UPDATE users SET coins = coins - $1::text::numeric WHERE id = $2 AND coins >= $1::text::numeric RETURNING coins::text", &[&total, &self.user]).await.noted()?;
        let Some(left) = left else { return self.ticket(400, "INSUFFICIENT_FUNDS") };
        self.run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, -($2::text::numeric), 'ticket_purchase', $3)", &[&self.user, &total, &format!("টিকেট অর্ডার {r}")]).await?;
        self.run("UPDATE ticket_orders SET status = 'paid', reserved_until = NULL WHERE id = $1", &[&id]).await?;
        made.coins = left.try_get(0).noted()?;
        made.tell = Some(json!({ "what": "ticket", "order": id }));
        Some(made)
    }
}

impl Reads {
    pub async fn chore(&self, c: Chore, req: &Parts, body: &[u8], ip: IpAddr) -> Option<Response<Body>> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let origin = self.same_origin(h)?;
        let accept = text("accept")?;
        let f = read(text("content-type")?, body, c.fields())?;
        let mut db = self.db.get().await?;
        let session = self.sessions.load(h, &db).await??;
        let given = f.get("_csrf").map(String::as_str).filter(|t| !t.is_empty()).unwrap_or(text("x-csrf-token")?);
        let switches = self.switches(&db).await?;
        if c == Chore::Resend && session.user.is_none() {
            (self.sessions.csrf_ok(&session, given) && !switches.maintenance).then_some(())?;
            self.general.hit(Who::ip(ip), &GUEST)?;
            let tally = Tally::add(&db, vec![format!("rl:verifyresend:{}", crate::accounts::ip_key(ip)?)]).await?;
            let (n, left) = tally.hits[0];
            if n > RESENDS.max as i32 {
                tally.undo(&db).await;
                return None;
            }
            let texts = self.texts.get(is_english(Some(&session), h))?;
            self.sessions.remember(&session, Some(("error", &texts.get("auth_login_required_first"))), None, &db).await?;
            return self.reply(h, Reply { origin, ..Reply::found("/login".into(), accept) }, None, Some(&session), (&RESENDS, (RESENDS.max - n as u32, left)));
        }
        let user = session.user.as_ref()?;
        (self.sessions.csrf_ok(&session, given) && !switches.maintenance && c.feature().is_none_or(|f| switches.features.get(f) == Some(&true))).then_some(())?;
        if matches!(c, Chore::Report | Chore::Agent) {
            crate::reads::anyone(user, &db).await.filter(|s| !s.agent)?;
        } else {
            account(user, &db).await?;
        }
        let texts = self.texts.get(is_english(Some(&session), h))?;
        let general = self.general.hit(Who::User(user.id), &USER)?;
        let counted = match c {
            Chore::Report | Chore::Agent => Some((format!("rl:support_report:u:{}", user.id), &REPORTS)),
            Chore::Resend => Some((format!("rl:verifyresend:u:{}", user.id), &RESENDS)),
            _ => None,
        };
        let (limit, seconds) = counted.as_ref().map_or((&USER, 1), |c| (c.1, c.1.window.as_secs() as i32));
        let tally = Tally::within(&db, counted.into_iter().map(|c| c.0).collect(), seconds).await?;
        let quota = match tally.hits.first() {
            Some(m) if m.0 > limit.max as i32 => {
                tally.undo(&db).await;
                return None;
            }
            Some(m) => (limit, (limit.max - m.0 as u32, m.1)),
            None => (&USER, general),
        };
        let mut unsure = false;
        let no = std::sync::OnceLock::new();
        let work = async {
            let tx = db.transaction().await.noted()?;
            let made = Doer { no: &no, tx: &tx, user: user.id, sid: session.sid(), tz: &self.business_tz, f: &f, say: &texts }.go(&c).await?;
            unsure = tx.commit().await.noted().is_none();
            Some(made)
        };
        let Some(mut made) = work.await else {
            return match no.into_inner().unwrap_or_else(|| c.trouble(&texts)) {
                Nope::Json(status, v) => {
                    self.sessions.touch(&session, &db).await;
                    self.reply(h, Reply { origin, status: StatusCode::from_u16(status).ok()?, ..Reply::json(v.to_string().into()) }, None, Some(&session), quota)
                }
                Nope::Page(to, kind, message) => {
                    self.sessions.remember(&session, Some((kind, &message)), None, &db).await;
                    self.reply(h, Reply { origin, ..Reply::found(to.into(), accept) }, None, Some(&session), quota)
                }
            };
        };
        if unsure {
            // হয়েছে কি না জানা নেই: আবার করা নয়
            made = Made { json: json!({ "success": false, "error": "SERVER_ERROR", "message": texts.get("common_server_error_short") }), tell: made.tell.filter(|t| t["what"] == "ticket"), ..Made::default() };
        }

        // এখান থেকে None ফেরানো যাবে না: কাজ শেষ
        if let Some(mut tell) = made.tell.take() {
            tell["kind"] = "edited".into();
            tell["user"] = user.id.into();
            tell["username"] = user.raw["username"].clone();
            tell["ip"] = ip.to_string().into();
            tell["host"] = text("host").unwrap_or("").into();
            tell["english"] = is_english(Some(&session), h).into();
            if made.leave {
                // Node-এর ৩০ সেকেন্ডের স্ট্যাটাস-ক্যাশ উত্তরের আগেই মোছা
                crate::back::account(tell).await;
            } else {
                crate::back::told(tell);
            }
        }
        let paged = !made.to.is_empty();
        let mut reply = if paged { Reply::found(made.to.into(), accept) } else { Reply::json(made.json.to_string().into()) };
        if unsure {
            reply.status = StatusCode::INTERNAL_SERVER_ERROR;
        }
        if !made.leave {
            if paged || made.coins.is_some() {
                self.sessions.remember(&session, paged.then_some(("success", made.say.as_str())), made.coins.as_deref(), &db).await;
            } else {
                self.sessions.touch(&session, &db).await;
            }
        }
        Some(self.reply(h, Reply { origin, ..reply }, None, (!made.leave).then_some(&session), quota).unwrap_or_else(broken))
    }

    /// ইমেইলের লিংকে চাপ (GET /verify-email/<token>)। লগইন না থাকলেও চলে।
    pub async fn verify_email(&self, token: &str, req: &hyper::Request<impl Sized>, ip: IpAddr) -> Option<Response<Body>> {
        let h = req.headers();
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let origin = self.same_origin(h)?;
        let accept = text("accept")?;
        let mut db = self.db.get().await?;
        let session = self.sessions.load(h, &db).await?;
        (!self.switches(&db).await?.maintenance).then_some(())?;
        let me = session.as_ref().and_then(|s| s.user.as_ref());
        let texts = self.texts.get(is_english(session.as_ref(), h))?;
        let quota = match me {
            Some(u) => (&USER, self.general.hit(Who::User(u.id), &USER)?),
            None => (&GUEST, self.general.hit(Who::ip(ip), &GUEST)?),
        };
        let tx = db.transaction().await.noted()?;
        let token = crate::accounts::lenient(&token.replace('+', "%2B"));
        let row = tx
            .query_opt(
                "UPDATE users SET email_verified = true, verification_token = NULL, verification_token_expiry = NULL WHERE verification_token = $1 AND verification_token_expiry > (NOW() AT TIME ZONE 'UTC') RETURNING id, username::text, email::text",
                &[&hex(&token)],
            )
            .await
            .noted()?;
        let Some(row) = row else {
            // লিংকের মেয়াদ শেষ বা আগেই ব্যবহার হয়েছে
            drop(tx);
            let why = texts.get("auth_link_invalid_request_new");
            let own = match &session {
                Some(s) => {
                    self.sessions.remember(s, Some(("error", &why)), None, &db).await?;
                    None
                }
                None => Some(self.sessions.guest(&db, None, &json!({ "flash": { "error": [why] } })).await?),
            };
            let mut r = self.reply(h, Reply { origin, cache: Some("no-store, private"), ..Reply::found("/profile".into(), accept) }, None, own.as_ref().or(session.as_ref()), quota)?;
            r.headers_mut().insert("referrer-policy", hyper::header::HeaderValue::from_static("no-referrer"));
            return Some(r);
        };
        let (id, name, mail): (i32, String, Option<String>) = (row.try_get(0).noted()?, row.try_get(1).noted()?, row.try_get(2).noted()?);
        tx.execute(
            "INSERT INTO admin_logs (admin_id, admin_username, action_type, details, ip_address) VALUES ($1, $2, 'EMAIL_VERIFIED', $3, $4)",
            &[&id, &name, &format!("ইমেইল ভেরিফাই সম্পন্ন হয়েছে: {}", mail.unwrap_or_default()), &ip.to_string()],
        )
        .await
        .noted()?;
        tx.commit().await.noted()?;
        let say = texts.get("auth_email_verified_success");
        let (to, session) = match session {
            Some(s) if s.user.is_some() => {
                let own = if s.user.as_ref().is_some_and(|u| u.id == id) { json!({ "email_verified": true }) } else { json!({}) };
                self.sessions.amend(&s, &own, Some(("success", &say)), &db).await;
                ("/profile", Some(s))
            }
            Some(s) => {
                self.sessions.remember(&s, Some(("success", &say)), None, &db).await;
                ("/login", Some(s))
            }
            None => ("/login", self.sessions.guest(&db, None, &json!({ "flash": { "success": [say] } })).await),
        };
        let mut r = self.reply(h, Reply { origin, cache: Some("no-store, private"), ..Reply::found(to.into(), accept) }, None, session.as_ref(), quota).unwrap_or_else(broken);
        r.headers_mut().insert("referrer-policy", hyper::header::HeaderValue::from_static("no-referrer"));
        Some(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(Chore::find("/profile/devices/12/logout"), Some(Chore::Device(12)));
        assert_eq!(Chore::find("/profile/devices/x/logout"), Some(Chore::Device(BAD)));
        assert_eq!(Chore::find("/tickets/checkout/ORD-ABC234/pay"), Some(Chore::Pay("ORD-ABC234".into())));
        for p in ["/profile/devices/1/2/logout", "/tickets/checkout//pay", "/chat/upload"] {
            assert_eq!(Chore::find(p), None, "{p}");
        }
    }
    #[test]
    fn times() {
        assert_eq!(moment("2026-02-28T23:59").as_deref(), Some("2026-02-28 23:59"));
        assert!(moment("2028-02-29T00:00").is_some());
        for bad in ["2026-02-29T00:00", "2026-13-01T00:00", "2019-01-01T00:00", "2026-01-01 00:00", "2026-01-01T24:00", "2026-01-01T00:60", "2026-1-01T00:000"] {
            assert!(moment(bad).is_none(), "{bad}");
        }
    }
    #[test]
    fn reports() {
        let f = |p: &[(&str, &str)]| p.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<HashMap<_, _>>();
        let good = f(&[("receiverNumber", " ০১৮১২-০০০ ০০০ "), ("occurredAt", "2026-01-15T14:30")]);
        assert_eq!(report(&good, &["receiverNumber", "occurredAt"]).unwrap(), [None, Some("01812000000".into()), None, Some("2026-01-15 14:30".into())]);
        assert_eq!(report(&good, &["senderNumber"]), Err("senderNumber"));
        assert!(report(&f(&[("transactionId", "a b c d")]), &[]).is_err() && report(&f(&[("senderNumber", "123")]), &[]).is_err());
    }
}
