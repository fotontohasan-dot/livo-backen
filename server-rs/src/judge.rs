//! অ্যাডমিনের যে কাজে টাকা ফেরে, বাজি বাতিল হয় বা সাইটের নিয়ম বদলায় (routes/admin.js): মার্কেট ও ম্যাচ বাতিল, একক বাজি মেটানো, টুর্নামেন্ট, ডিপোজিট রিভার্স,
//! আটকে থাকা রেফারেল বোনাস, একসাথে ব্যান, ম্যাচ বানানো ও সাইট সেটিংস। নিয়ম desk.rs-এর মতোই।
use livo_core::{js, money};
use serde_json::{json, Map, Value};

use crate::admin::{dec, int, num};
use crate::claims::bonus_turnover;
use crate::desk::{cut, round, sanitize, some, Deed, Desk, Done};
use crate::pg::rows;
use crate::rewards::{rule, rules};
use crate::settle::Book;

pub fn find(path: &str) -> Option<Deed> {
    let plain = |name, permission| Some(Deed { name, permission, ..Deed::default() });
    let step = |name, permission| Some(Deed { name, permission, recent: true, ..Deed::default() });
    let id = crate::desk::number;
    let with = |n: &str, d: Option<Deed>| id(n).and_then(|id| d.map(|d| Deed { id, ..d }));
    let parts: Vec<&str> = path.strip_prefix("/admin/")?.split('/').collect();
    match parts.as_slice() {
        // bonus_manage থাকলেও চলে, তবে শুধু টার্নওভারের ঘরগুলো (desk.rs)
        ["settings", "update"] => step("settings", "settings_edit"),
        ["api", "deposits", n, "reverse"] => with(n, step("reverse", "deposit_reverse").map(|d| Deed { money: true, ..d })),
        ["referrals", n, "approve"] => with(n, step("referral-approve", "bonus_manage")),
        ["referrals", n, "reject"] => with(n, step("referral-reject", "bonus_manage")),
        ["users", "bulk-ban"] => plain("bulk-ban", "users_ban"),
        ["matches", "add"] => plain("match-add", "matches_manage"),
        ["matches", n, "cancel"] => with(n, step("match-cancel", "matches_manage")),
        ["markets", n, "cricket-template"] => with(n, plain("cricket", "matches_manage")),
        ["markets", n, "void"] => with(n, step("market-void", "matches_manage")),
        ["bets", n, "settle"] => with(n, step("bet-settle", "games_manage")),
        ["tournaments", n, "status"] => with(n, step("tournament-status", "matches_manage")),
        _ => None,
    }
}

/// Math.round(টাকা × ১০০)
fn cents(v: &Value) -> Option<i64> {
    match v {
        Value::Null => Some(0),
        v => Some(round(dec(v)? * 100.0) as i64),
    }
}
fn taka(c: i64) -> Value {
    num(c as f64 / 100.0)
}
/// numeric কলামে পাঠানোর লেখা
fn text(c: i64) -> String {
    js::num_str(c as f64 / 100.0)
}
/// ফাঁকাগুলো এক করে, ছাঁটা, ৫০০ অক্ষর
fn note(s: &str) -> Option<String> {
    cut(&s.split(js::is_ws).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "), 500)
}

// ==================== ম্যাচের তৈরি মার্কেট (services/marketTemplates.js) ====================

fn templates(sport: &str, a: &str, b: &str, about: &str) -> Vec<(&'static str, String, Value)> {
    let mut out: Vec<(&'static str, String, Value)> = Vec::new();
    let mut add = |kind, name: String, odds| out.push((kind, name, odds));
    match sport.to_lowercase().as_str() {
        "football" | "soccer" => {
            add("match_odds", "Match Result (1X2)".into(), json!({ "0": 2.1, "draw": 3.3, "1": 3.2 }));
            add("double_chance", "Double Chance".into(), json!({ "1x": 1.3, "12": 1.28, "x2": 1.6 }));
            for (line, over, under) in [("1.5", 1.38, 2.9), ("2.5", 1.9, 1.9), ("3.5", 2.85, 1.38)] {
                add("over_under", format!("Total Goals Over/Under {line}"), json!({ "over": over, "under": under }));
            }
            add("yes_no", "Both Teams To Score — Yes/No".into(), json!({ "yes": 1.8, "no": 1.95 }));
            add("odd_even", "Total Goals (Odd/Even)".into(), json!({ "odd": 1.95, "even": 1.9 }));
        }
        "tennis" => {
            for set in ["Set 1 Winner", "Set 2 Winner"] {
                add("bookmaker", set.into(), json!({ "0": 1.9, "1": 1.9 }));
            }
            for (name, over, under) in [("Total Games Over/Under 21.5", 1.9, 1.9), ("Total Games Over/Under 22.5", 2.05, 1.75), ("Set 1 Total Games Over/Under 9.5", 1.85, 1.95)] {
                add("over_under", name.into(), json!({ "over": over, "under": under }));
            }
            add("odd_even", "Total Games (Odd/Even)".into(), json!({ "odd": 1.9, "even": 1.9 }));
        }
        _ => {
            let low = about.to_lowercase();
            let word = |w: &str| low.match_indices(w).any(|(i, _)| {
                let edge = |c: Option<char>| c.is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_');
                edge(low[..i].chars().next_back()) && edge(low[i + w.len()..].chars().next())
            });
            // "one day", "oneday", "one-day"
            let one_day = low.match_indices("one").any(|(i, _)| {
                let rest = &low[i + 3..];
                rest.starts_with("day") || rest.chars().next().is_some_and(|c| c != '\n' && rest[c.len_utf8()..].starts_with("day"))
            });
            let (team, whole, first, best) = if word("test") { ("320.5", "900.5", false, "Any batsman to score a Century") } else if word("odi") || one_day { ("270.5", "541.5", true, "Any batsman to score a Century") } else if word("t10") { ("98.5", "197.5", true, "Any batsman to score 30+") } else { ("165.5", "331.5", true, "Any batsman to score 50+") };
            let (even, tilt) = (json!({ "odd": 1.87, "even": 1.87 }), json!({ "over": 1.9, "under": 1.84 }));
            if !first {
                add("match_odds", "Match Result (With Draw)".into(), json!({ "0": 2.4, "draw": 3.2, "1": 2.9 }));
            }
            for t in [a, b] {
                add("over_under", format!("{t} Total Runs Over/Under {team}"), json!({ "over": 1.87, "under": 1.87 }));
            }
            add("over_under", format!("Match Total Runs Over/Under {whole}"), tilt.clone());
            for t in [a, b] {
                add("odd_even", format!("{t} Total Runs (Odd/Even)"), even.clone());
            }
            if first {
                for t in [a, b] {
                    add("odd_even", format!("{t} First Over Total Runs (Odd/Even)"), even.clone());
                }
                for t in [a, b] {
                    add("over_under", format!("{t} First Over Total Runs Over/Under 5.5"), tilt.clone());
                }
            }
            add("yes_no", format!("{best} — Yes/No"), json!({ "yes": 1.45, "no": 2.6 }));
        }
    }
    out
}

// ==================== সাইট সেটিংস ====================

const KEYS: [&str; 55] = [
    "site_name", "support_email", "maintenance_mode", "max_login_attempts", "min_bet", "max_bet", "max_win", "turnover_multiplier", "turnover_no_bonus_multiplier", "turnover_min_odds", "turnover_expiry_hours", "turnover_cashout_counts", "turnover_reset_balance", "turnover_reset_quiet_minutes", "free_bet_turnover_multiplier",
    "max_daily_bets", "deposit_commission_percent", "withdraw_commission_percent", "min_deposit", "max_deposit", "min_withdraw", "referral_commission_tier1_percent", "referral_commission_tier2_percent", "referral_commission_tier3_percent", "referral_bet_commission_enabled", "referral_loss_commission_percent", "referral_min_deposit",
    "referral_bonus_cap", "referral_slabs", "referral_turnover_sports", "referral_turnover_casino", "maintenance_message", "maintenance_eta", "maintenance_allowed_ips", "maintenance_bypass_token", "site_tagline", "support_phone", "smtp_host", "smtp_port", "smtp_secure", "smtp_from_name", "smtp_from_email", "sms_provider", "sms_sender_id",
    "payment_deposit_enabled", "payment_withdraw_enabled", "payment_gateway_live_mode", "api_public_enabled", "api_rate_limit_per_15min", "upload_max_size_mb", "upload_allowed_types", "session_idle_timeout_minutes", "default_language", "default_timezone", "default_currency",
];
/// bonus_manage-এর ঘর ও তাদের সাধারণ মান
const BONUS: [(&str, &str); 8] = [
    ("turnover_multiplier", "5"), ("turnover_no_bonus_multiplier", "2"), ("turnover_min_odds", "1.5"), ("turnover_expiry_hours", "0"), ("turnover_cashout_counts", "0"), ("free_bet_turnover_multiplier", "5"), ("turnover_reset_balance", "10"), ("turnover_reset_quiet_minutes", "5"),
];
/// utils/numberRules.js SETTING_RULES: (সর্বনিম্ন, সর্বোচ্চ, দশমিকের ঘর)
const NUMBERS: [(&str, i64, i64, i64); 10] = [
    ("min_bet", 1, 10_000_000, 2), ("max_bet", 1, 10_000_000, 2), ("max_win", 1, 1_000_000_000, 0), ("min_deposit", 1, 10_000_000, 2), ("max_deposit", 100, 10_000_000, 0), ("min_withdraw", 1, 10_000_000, 2), ("max_daily_bets", 0, 100_000, 0), ("deposit_commission_percent", 0, 100, 2), ("withdraw_commission_percent", 0, 100, 2), ("max_login_attempts", 1, 100, 0),
];

/// দশমিকের আগে সর্বোচ্চ whole অঙ্ক, পরে ১ থেকে part; সীমার ভেতরে হলে JS-এর মতো লেখা
fn digits(raw: &str, whole: usize, part: usize, low: f64, high: f64) -> Option<String> {
    let v = js::trim(raw);
    let (a, b) = v.split_once('.').map_or((v, None), |(a, b)| (a, Some(b)));
    let good = |s: &str, most: usize| (1..=most).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_digit());
    (good(a, whole) && b.is_none_or(|b| good(b, part))).then_some(())?;
    let n: f64 = v.parse().ok()?;
    (low..=high).contains(&n).then(|| js::num_str(n))
}
fn alike(a: &str, b: &str) -> bool {
    let (x, y) = (js::trim(a), js::trim(b));
    let (nx, ny) = (js::number(x), js::number(y));
    x == y || (!x.is_empty() && !y.is_empty() && nx.is_finite() && nx == ny)
}
fn audited(k: &str) -> bool {
    k.starts_with("turnover_") || k.contains("bonus") || BONUS.iter().any(|b| b.0 == k) || k.starts_with("referral_commission_tier") || matches!(k, "referral_bet_commission_enabled" | "referral_loss_commission_percent")
}
fn shown(v: Option<&str>) -> String {
    v.and_then(some).map_or("(খালি)".into(), |v| v.chars().take(200).collect())
}

impl Desk<'_> {
    pub async fn judge(&self, d: &Deed) -> Option<Done> {
        let (f, id, me) = (self.f, d.id, self.me);
        let say = |k: &str| self.say.get(k);
        Some(match d.name {
            "settings" => self.settings().await?,
            "reverse" => self.reverse(id).await?,
            "referral-approve" | "referral-reject" => {
                let good = d.name == "referral-approve";
                let reason = note(f.text("reason")?)?;
                if !good && reason.is_empty() {
                    return self.stop(Done { plain: Some(say("arf_review_reason_required")), bare: true, code: 400, ..Done::default() });
                }
                const PAGE: &str = "/admin/referrals?status=held";
                let r = self.row("SELECT * FROM referral_rewards WHERE id = $1 FOR UPDATE", &[&i64::from(id)]).await?;
                if r.is_null() {
                    return self.deny(PAGE, "arf_review_not_found");
                }
                (r["status"] == "pending_review").then_some(()).or_else(|| self.deny(PAGE, "arf_review_already"))?;
                let (to, from) = (int(&r["referrer_id"])? as i32, int(&r["referred_user_id"])? as i32);
                let reward = i64::from(id);
                let amount = if good {
                    self.run("SELECT pg_advisory_xact_lock(hashtext($1))", &[&format!("referral_rewards:{to}")]).await?;
                    let (tier, amount) = self.earned(&r, to).await?;
                    let t = js::num_str(amount);
                    self.run("UPDATE referral_rewards SET status = 'paid', tier = $2::int, amount = $3::text::numeric, paid_at = NOW(), reviewed_by = $4, reviewed_at = NOW(), review_note = $5 WHERE id = $1", &[&reward, &(tier as i32), &t, &me, &some(&reason)]).await?;
                    self.run("UPDATE users SET coins = coins + $1::text::numeric WHERE id = $2", &[&t, &to]).await?;
                    bonus_turnover(self.tx, to, "referral", amount, None).await?;
                    self.run("INSERT INTO referral_commissions (earner_id, from_user_id, level, amount, reason) VALUES ($1, $2, 0, $3::text::numeric, 'first_deposit')", &[&to, &from, &t]).await?;
                    self.run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::text::numeric, 'referral_bonus', 'রেফারেল প্রথম-ডিপোজিট বোনাস (অ্যাডমিন অনুমোদিত)')", &[&to, &t]).await?;
                    self.run("UPDATE referrals SET first_deposit_done = true WHERE referred_id = $1", &[&from]).await?;
                    self.run("INSERT INTO notifications (user_id, title, message, type) VALUES ($1, 'রেফারেল বোনাস!', $2, 'success')", &[&to, &format!("আপনার রেফারেল বোনাস অনুমোদিত হয়েছে। আপনি {t} কয়েন বোনাস পেয়েছেন। (উইথড্রর আগে টার্নওভার শর্ত পূরণ করতে হবে)")]).await?;
                    num(amount)
                } else {
                    self.run("UPDATE referral_rewards SET status = 'rejected', reviewed_by = $2, reviewed_at = NOW(), review_note = $3 WHERE id = $1", &[&reward, &me, &reason]).await?;
                    json!(0)
                };
                Done::to("/admin/referrals?status=held").say(say(if good { "arf_review_approved" } else { "arf_review_rejected" })).job(self.audit(
                    if good { "REFERRAL_BONUS_APPROVED" } else { "REFERRAL_BONUS_REJECTED" },
                    "financial",
                    "medium",
                    json!({ "reward_id": id, "referrer_id": to, "referred_user_id": from, "old_status": "pending_review", "new_status": if good { "paid" } else { "rejected" }, "reason": some(&reason), "amount": amount }),
                ))
            }
            "bulk-ban" => {
                let mut ids: Vec<i32> = Vec::new();
                let given = match f.raw("ids") {
                    Value::Array(a) => a.clone(),
                    Value::Null => Vec::new(),
                    v => vec![v.clone()],
                };
                for v in &given {
                    let n = match v {
                        Value::Number(n) => n.as_i64(),
                        v => v.as_str().and_then(crate::reads::parse_int),
                    };
                    let Some(n) = n.and_then(|n| i32::try_from(n).ok()) else { continue };
                    if n > 0 && n != me && !ids.contains(&n) {
                        ids.push(n);
                    }
                }
                if !(1..=100).contains(&ids.len()) {
                    return self.refuse(400, json!({ "success": false, "error": say(if ids.is_empty() { "admin_no_valid_user_selected" } else { "admin_user_bulk_limit" }) }));
                }
                let mut out = Done::default();
                let mut list = Vec::new();
                let mut good = 0;
                for n in &ids {
                    let t = self.row("SELECT role, COALESCE(role_key, '') AS k FROM users WHERE id = $1", &[n]).await?;
                    if (t["role"] == "admin" || (t.is_object() && t["k"] != "")) && !self.who.can("roles_manage") {
                        list.push(json!({ "id": n, "success": false, "error": say("admin_staff_edit_denied") }));
                        continue;
                    }
                    let u = self.row("SELECT username, (is_banned IS TRUE AND banned_by_agent IS NOT TRUE) AS shut FROM users WHERE id = $1 FOR UPDATE", &[n]).await?;
                    if u.is_null() {
                        list.push(json!({ "id": n, "success": false, "error": say("common_user_not_found") }));
                        continue;
                    }
                    let mut r = json!({ "id": n, "success": true, "username": u["username"] });
                    if u["shut"] == true {
                        r["alreadyBanned"] = true.into();
                    } else {
                        self.run("UPDATE users SET is_banned = true, banned_by_agent = false WHERE id = $1", &[n]).await?;
                        out = out.job(json!(["active", n]));
                    }
                    good += 1;
                    out = out.job(self.audit("USER_BANNED", "security", "high", json!({ "targetUserId": n, "targetUsername": u["username"], "via": "bulk" })));
                    list.push(r);
                }
                let bad = ids.len() - good;
                out.json = json!({ "success": true, "total": ids.len(), "succeeded": good, "failed": bad, "results": list });
                out.log("BULK_USER_BAN", format!("বাল্ক ব্যান: {good}টা সফল, {bad}টা ব্যর্থ (আইডি: {})", ids.iter().map(i32::to_string).collect::<Vec<_>>().join(",")))
            }
            "match-add" => {
                let (Some(a), Some(b)) = (some(f.text("team_a")?), some(f.text("team_b")?)) else { return self.deny("/admin/matches", "admin_both_team_names_required") };
                let title = some(f.text("title")?).map_or_else(|| format!("{a} vs {b}"), String::from);
                let sport = some(f.text("sport")?).unwrap_or("cricket");
                let at = self.moment("start_time").await?;
                let r = self.row("INSERT INTO matches (title, sport, team_a, team_b, status, start_time) VALUES ($1,$2,$3,$4,'upcoming',$5::text::timestamp) RETURNING id, title, league", &[&title, &sport, &a, &b, &at]).await?;
                let made = int(&r["id"])? as i32;
                let about = format!("{} {title}", r["league"].as_str().unwrap_or(""));
                let mut list = vec![("bookmaker", "Match Winner".to_string(), json!({}))];
                list.extend(templates(sport, a, b, &about));
                for (kind, name, odds) in list {
                    self.run("INSERT INTO markets (match_id, type, name, odds, status) SELECT $1::int, $2::text, $3::text, $4::jsonb, 'closed' WHERE NOT EXISTS (SELECT 1 FROM markets WHERE match_id = $1 AND name = $3::text)", &[&made, &kind, &name, &odds]).await?;
                }
                Done::to("/admin/matches").say(say("admin_match_added"))
            }
            "cricket" => {
                let m = self.row("SELECT id, team_a, team_b FROM matches WHERE id = $1", &[&id]).await?;
                if m.is_null() {
                    return self.stop(Done { plain: Some("Match not found".into()), code: 404, ..Done::default() });
                }
                let wrong = || self.deny::<()>(format!("/admin/markets/{id}"), "admin_cricket_tpl_invalid");
                // Some(None) = দেওয়া হয়নি; None = ভুল
                let read = |k: &str, low: f64, high: f64, places: f64| -> Option<Option<f64>> {
                    let v = js::trim(f.text(k)?);
                    if v.is_empty() {
                        return Some(None);
                    }
                    let n = js::number(v);
                    (n.is_finite() && n > low && n <= high).then(|| Some(round(n * places) / places))
                };
                let odd = |k: &str| read(k, 1.0, rule("/maxOdd")?, 100.0);
                let line = |k: &str| read(k, 0.0, 10_000.0, 10.0);
                let mut list: Vec<(&str, String, f64)> = Vec::new();
                let Some((home, away, over, under)) = (|| Some((odd("home_odds")?, odd("away_odds")?, odd("over_odds")?, odd("under_odds")?)))() else { return wrong().and(None) };
                match (home, away) {
                    (None, None) => {}
                    (Some(h), Some(w)) => {
                        let team = |k: &str, other: &str| Some(some(&cut(js::trim(m[k].as_str().unwrap_or("")), 80)?).unwrap_or(other).to_string());
                        list.push(("match_winner", format!("{} Win", team("team_a", "Team A")?), h));
                        list.push(("match_winner", format!("{} Win", team("team_b", "Team B")?), w));
                    }
                    _ => return wrong().and(None),
                }
                for (kind, name, k) in [("total_runs", "Total Runs", "runs_line"), ("total_wickets", "Total Wickets", "wickets_line"), ("total_overs", "Total Overs", "overs_line")] {
                    let Some(given) = line(k) else { return wrong().and(None) };
                    if let Some(l) = given {
                        let (Some(over), Some(under)) = (over, under) else { return wrong().and(None) };
                        list.push((kind, format!("{name} Over {}", js::num_str(l)), over));
                        list.push((kind, format!("{name} Under {}", js::num_str(l)), under));
                    }
                }
                (!list.is_empty()).then_some(()).or_else(wrong)?;
                let open = matches!(f.text("open_now")?, "1" | "on");
                for (kind, name, odd) in &list {
                    let (odds, status) = (json!({ "yes": num(*odd) }), open.then_some("open"));
                    let n = self.run("UPDATE markets SET odds = $4, status = COALESCE($5, status), updated_at = NOW() WHERE match_id = $1 AND type = $2 AND name = $3 AND COALESCE(status, '') NOT IN ('settled', 'void')", &[&id, kind, name, &odds, &status]).await?;
                    if n == 0 {
                        self.run("INSERT INTO markets (match_id, type, name, odds, status) SELECT $1::int, $2::text, $3::text, $4::jsonb, $5::text WHERE NOT EXISTS (SELECT 1 FROM markets WHERE match_id = $1 AND type = $2::text AND name = $3::text AND status IN ('settled', 'void'))", &[&id, kind, name, &odds, &status.unwrap_or("suspended")]).await?;
                    }
                }
                let all = list.iter().map(|(_, n, o)| format!("{n}@{}", js::num_str(*o))).collect::<Vec<_>>().join(", ");
                Done::to(format!("/admin/markets/{id}")).say(say("admin_market_updated")).job(json!(["match", id])).log("CRICKET_MARKETS_TEMPLATE", cut(&format!("Match #{id}: {} market row(s) {} — {all}", list.len(), if open { "opened" } else { "saved as suspended" }), 900)?)
            }
            "market-void" | "match-cancel" => {
                let whole = d.name == "match-cancel";
                // ফর্ম থেকে এলে পাতায় ফেরত, নইলে JSON (respondVoid)
                let html = self.html.unwrap_or(false);
                let mut book = Book::open(self.tx).await?;
                let (mut count, mut total) = (0, 0.0);
                if whole {
                    self.row("SELECT id FROM matches WHERE id = $1 FOR UPDATE", &[&id]).await?.is_object().then_some(()).or_else(|| self.refuse(404, json!({ "success": false, "message": "Match not found" })))?;
                    self.run("UPDATE matches SET status = 'cancelled' WHERE id = $1", &[&id]).await?;
                    for m in rows(self.tx, "SELECT id FROM markets WHERE match_id = $1 AND status <> 'settled' ORDER BY id", &[&id]).await? {
                        if let Some((n, t)) = book.void(int(&m["id"])? as i32, "match cancelled").await? {
                            count += n;
                            total += t;
                        }
                    }
                } else {
                    let Some(done) = book.void(id, "market voided").await? else {
                        let there = self.row("SELECT 1 AS x FROM markets WHERE id = $1", &[&id]).await?.is_object();
                        let message = say(if there { "admin_market_already_settled" } else { "admin_market_not_found" });
                        return self.stop(if html { Done::to(self.from("/admin/markets")).fail(message) } else { Done::coded(if there { 409 } else { 404 }, json!({ "success": false, "message": message })) });
                    };
                    (count, total) = done;
                }
                let t = js::num_str(total);
                let message = format!("{} — {count} bets{}, {t} BDT refunded", if whole { "Match cancelled" } else { "Market voided" }, if whole { " voided" } else { "" });
                let mut out = if html {
                    Done::to(self.from(if whole { "/admin/matches" } else { "/admin/markets" })).say(message)
                } else {
                    Done::json(json!({ "success": true, "voided": count, "refunded": num(total), "message": message }))
                };
                for (notice, user) in &book.notices {
                    out = out.job(json!(["push", notice])).job(json!(["bets", user, "void"]));
                }
                if whole {
                    out.job(json!(["match", id])).job(json!(["cache", "matches:live"])).log("MATCH_CANCELLED", format!("Match #{id} cancelled — {count} bets voided, {t} refunded"))
                } else {
                    out.log("MARKET_VOIDED", format!("Market #{id} voided — {count} bets, {t} refunded"))
                }
            }
            "bet-settle" => {
                let result = ["won", "lost"].into_iter().find(|r| f.text("result") == Some(*r)).or_else(|| self.deny("/admin/bets", "admin_invalid_result"))?;
                let mut book = Book::open(self.tx).await?;
                let bet = book.bets(None, Some(id)).await?.pop().or_else(|| self.deny("/admin/bets", "admin_bet_not_found_or_settled"))?;
                book.close(&bet, result == "won").await?;
                let user = &bet["user_id"];
                let mut out = Done::to("/admin/bets").say(say("admin_bet_settled"));
                for (notice, _) in &book.notices {
                    out = out.job(json!(["push", notice]));
                }
                out.job(json!(["bets", user, "settled"]))
                    .log("BET_SETTLED", format!("Bet #{id} settled as {result} (user #{user}, stake {})", js::string(&bet["stake"])))
                    .job(self.audit("BET_SETTLED", "financial", "high", json!({ "betId": id.to_string(), "result": result, "userId": user, "stake": bet["stake"], "odd": bet["odd"] })))
            }
            "tournament-status" => self.tournament(id).await?,
            _ => return self.shelf(d).await,
        })
    }

    /// রেফারেল বোনাসের ধাপ ও টাকা (services/referralReview.js amountFor)
    async fn earned(&self, r: &Value, to: i32) -> Option<(i64, f64)> {
        let dep = self.row("SELECT amount, status FROM payment_requests WHERE id = $1", &[&(int(&r["qualifying_deposit_id"])? as i32)]).await?;
        const PAGE: &str = "/admin/referrals?status=held";
        (dep["status"] == "approved").then_some(()).or_else(|| self.tell(PAGE, "যোগ্য ডিপোজিট পাওয়া যায়নি"))?;
        let set = async |k: &str| self.row("SELECT value::text AS v FROM site_settings WHERE key = $1", &[&k]).await.map(|r| r["v"].as_str().map(String::from));
        let usual = &rules()["referral"];
        let list = |v: Option<String>| v.and_then(|v| serde_json::from_str::<Value>(&v).ok());
        let got = if std::env::var("REFERRAL_BONUS_MODE").is_ok_and(|v| v.eq_ignore_ascii_case("tier")) {
            let paid = int(&self.row("SELECT COUNT(*)::int AS n FROM referral_rewards WHERE referrer_id = $1 AND status = 'paid'", &[&to]).await?["n"])?;
            let tiers = list(set("referral_tiers").await?).as_ref().and_then(good_tiers).unwrap_or_else(|| usual["tiers"].clone());
            money::referral_tier(&json!({ "ordinal": paid + 1, "tiers": tiers }))
        } else {
            let slabs = list(set("referral_slabs").await?).as_ref().and_then(good_slabs).unwrap_or_else(|| usual["slabs"].clone());
            let cap = set("referral_bonus_cap").await?.map(|v| js::number(&v)).filter(|n| n.is_finite() && *n > 0.0).or_else(|| usual["cap"].as_f64())?;
            money::referral_slab(&json!({ "amount": dec(&dep["amount"])?, "slabs": slabs, "cap": cap }))
        };
        got["tier"].as_i64().or_else(|| got["slab"].as_i64()).zip(got["amount"].as_f64()).or_else(|| self.tell(PAGE, "বোনাস ধাপ নির্ধারণ করা যায়নি"))
    }

    /// services/depositReversal.js: জমা, বোনাস ও ফ্রি বেট ফেরত; ব্যালেন্স কম পড়লে বাকিটা বকেয়া। ব্যালেন্স কখনো শূন্যের নিচে নামে না
    async fn reverse(&self, id: i32) -> Option<Done> {
        let f = self.f;
        let bad = |code: u16, why: &str| self.refuse(code, json!({ "success": false, "error": why }));
        let why = some(&note(f.text("reason").unwrap_or(""))?).map(String::from).or_else(|| bad(400, "reason_required"))?;
        let full = match f.raw("require_full") {
            Value::Bool(b) => *b,
            v => matches!(v.as_str(), Some("true" | "1")),
        };
        let dep = self.row("SELECT * FROM payment_requests WHERE id = $1 FOR UPDATE", &[&id]).await?;
        (dep["type"] == "deposit").then_some(()).or_else(|| self.refuse(404, json!({ "success": false, "error": "not_found" })))?;
        (dep["status"] == "approved").then_some(()).or_else(|| self.refuse(409, json!({ "success": false, "error": if dep["status"] == "reversed" { "already_reversed" } else { "not_approved" } })))?;
        let user = int(&dep["user_id"])? as i32;
        let before = cents(&self.row("SELECT coins FROM users WHERE id = $1 FOR UPDATE", &[&user]).await?["coins"])?;
        let paid = cents(&dep["amount"])? - cents(&dep["fee_amount"])?;

        let fields = "id, status, bonus_amount, expired_deducted, reset_reason";
        let gift = self.row("SELECT amount, created_at::text AS at FROM coin_transactions WHERE user_id = $1 AND type = 'deposit_bonus' AND description = $2 ORDER BY id LIMIT 1", &[&user, &format!("ডিপোজিট বোনাস (#{id})")]).await?;
        let mut t = self.row(&format!("SELECT {fields} FROM deposit_turnovers WHERE user_id = $1 AND deposit_id = $2 ORDER BY id LIMIT 1 FOR UPDATE"), &[&user, &id]).await?;
        if t.is_null() && gift.is_object() {
            let whole = round(cents(&gift["amount"])? as f64 / 100.0);
            t = self
                .row(
                    &format!("SELECT {fields} FROM deposit_turnovers WHERE user_id = $1 AND source = 'deposit' AND deposit_id IS NULL AND bonus_amount = $2::text::numeric ORDER BY ABS(EXTRACT(EPOCH FROM (created_at - $3::text::timestamp))) ASC, id ASC LIMIT 1 FOR UPDATE"),
                    &[&user, &js::num_str(whole), &gift["at"].as_str()?],
                )
                .await?;
        }
        let mut bonus = 0;
        let mut dropped: Vec<Value> = Vec::new();
        if gift.is_object() {
            bonus = match t["status"].as_str() {
                Some("forfeited") if t["reset_reason"] != "low_balance" => 0,
                Some("expired") => {
                    let all = cents(&t["bonus_amount"])?;
                    let done = if t["expired_deducted"].is_null() { all } else { cents(&t["expired_deducted"])? };
                    (all - done).max(0)
                }
                _ => cents(&gift["amount"])?,
            };
        }
        if matches!(t["status"].as_str(), Some("active" | "pending_review")) {
            self.run("UPDATE deposit_turnovers SET status = 'forfeited', updated_at = NOW() WHERE id = $1", &[&(int(&t["id"])? as i32)]).await?;
            if gift.is_object() {
                dropped.push(t["id"].clone());
            }
        }

        // প্রথম ডিপোজিটের ফ্রি বেট, এই ডিপোজিটেই পাওয়া হলে
        let mut free = 0;
        let mut bets: Vec<Value> = Vec::new();
        let first = self.row("SELECT id FROM payment_requests WHERE user_id = $1 AND type = 'deposit' AND status IN ('approved','reversed') AND amount >= 500 AND COALESCE(want_bonus, false) = false ORDER BY id ASC LIMIT 1", &[&user]).await?;
        if first["id"] == id {
            let b = self.row("SELECT id, amount, status, used_at::text AS at FROM free_bets WHERE user_id = $1 AND reason = 'first_deposit' FOR UPDATE", &[&user]).await?;
            let state = match b["status"].as_str() {
                Some("active") => Some("cancelled"),
                Some("used") => Some("reversed"),
                _ => None,
            };
            if let Some(state) = state {
                self.run("UPDATE free_bets SET status = $2 WHERE id = $1", &[&(int(&b["id"])? as i32), &state]).await?;
                bets.push(b["id"].clone());
            }
            if state == Some("reversed") {
                free = cents(&b["amount"])?;
                let whole = js::num_str(round(free as f64 / 100.0));
                let turn = self
                    .row(
                        "SELECT id FROM deposit_turnovers WHERE user_id = $1 AND source = 'free_bet' AND deposit_id IS NULL AND bonus_amount = $2::text::numeric AND status = 'active' ORDER BY ABS(EXTRACT(EPOCH FROM (created_at - $3::text::timestamp))) ASC, id ASC LIMIT 1 FOR UPDATE",
                        &[&user, &whole, &b["at"].as_str()],
                    )
                    .await?;
                if turn.is_object() {
                    self.run("UPDATE deposit_turnovers SET status = 'forfeited', updated_at = NOW() WHERE id = $1", &[&(int(&turn["id"])? as i32)]).await?;
                    dropped.push(turn["id"].clone());
                }
            }
        }

        // আগে বোনাস কাটে, তারপর জমার টাকা
        let gifts = bonus + free;
        let cut_bonus = gifts.min(before);
        let cut_paid = paid.min(before - cut_bonus);
        let due = paid + gifts - cut_bonus - cut_paid;
        (!full || due <= 0).then_some(()).or_else(|| self.refuse(409, json!({ "success": false, "error": "insufficient_balance", "balance": taka(before), "needed": taka(paid + gifts) })))?;
        let gone = cut_bonus + cut_paid;
        if gone > 0 {
            (self.run("UPDATE users SET coins = coins - $1::text::numeric WHERE id = $2 AND coins >= $1::text::numeric", &[&text(gone), &user]).await? == 1).then_some(())?;
        }
        for (c, kind, about) in [(cut_bonus, "bonus_forfeit", format!("ডিপোজিট রিভার্সালে বোনাস বাতিল (#{id})")), (cut_paid, "deposit_reversal", format!("ডিপোজিট রিভার্স (#{id})"))] {
            if c > 0 {
                self.run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::text::numeric, $3, $4)", &[&user, &text(-c), &kind, &about]).await?;
            }
        }
        let amount = dep["amount"].as_str()?;
        self.run("UPDATE users SET total_deposited = GREATEST(0, COALESCE(total_deposited, 0) - $1::text::numeric) WHERE id = $2", &[&amount, &user]).await?;
        self.run("UPDATE payment_requests SET status = 'reversed', updated_at = NOW() WHERE id = $1 AND status = 'approved'", &[&id]).await?;
        let mut paid_out = rows(self.tx, "SELECT id AS reward_id, referrer_id, referred_user_id, status, amount, tier FROM referral_rewards WHERE qualifying_deposit_id = $1 AND status IN ('paid','pending_review') ORDER BY id", &[&id]).await?;
        for r in &mut paid_out {
            r["amount"] = num(dec(&r["amount"]).unwrap_or(0.0));
        }
        let after = before - gone;
        let (d, b, p) = (Value::from(dropped), Value::from(bets), Value::from(paid_out));
        self.run(
            "INSERT INTO deposit_reversals (deposit_id, user_id, admin_id, reason, deposit_amount, deducted_deposit, deducted_bonus, due_amount, due_status, balance_before, balance_after, old_status, new_status, cancelled_bonus_ids, cancelled_free_bet_ids, referral_payouts)
             VALUES ($1,$2,$3,$4,$5::text::numeric,$6::text::numeric,$7::text::numeric,$8::text::numeric,$9,$10::text::numeric,$11::text::numeric,'approved','reversed',$12,$13,$14)",
            &[&id, &user, &self.me, &why, &amount, &text(cut_paid), &text(cut_bonus), &text(due), &if due > 0 { "open" } else { "none" }, &text(before), &text(after), &d, &b, &p],
        )
        .await?;
        let shown = num(dec(&dep["amount"])?);
        self.run("INSERT INTO notifications (user_id, title, message, type) VALUES ($1, 'ডিপোজিট রিভার্স', $2, 'error')", &[&user, &format!("আপনার {shown} টাকার ডিপোজিট (#{id}) রিভার্স করা হয়েছে।")]).await?;
        Some(
            Done::json(json!({
                "success": true, "ok": true, "result": "reversed", "depositId": id, "userId": user, "reason": why, "oldStatus": "approved", "newStatus": "reversed", "depositAmount": shown, "deductedDeposit": taka(cut_paid), "deductedBonus": taka(cut_bonus),
                "dueAmount": taka(due), "balanceBefore": taka(before), "balanceAfter": taka(after), "cancelledBonusIds": d, "cancelledFreeBetIds": b, "referralPayouts": p
            }))
            .log("deposit_reverse", format!("Deposit #{id} reversed (user #{user}, {shown}) — কারণ: {why}"))
            .job(self.audit(
                "DEPOSIT_REVERSED",
                "financial",
                "high",
                json!({ "deposit_id": id, "user_id": user, "reason": why, "old_status": "approved", "new_status": "reversed", "balance_before": taka(before), "balance_after": taka(after), "deducted_deposit": taka(cut_paid), "deducted_bonus": taka(cut_bonus), "due_amount": taka(due), "cancelled_bonus_ids": d, "cancelled_free_bet_ids": b, "referral_payouts": p }),
            )),
        )
    }

    /// services/tournamentSettlement.js; একবার মেটা বা ফেরত হলে আর হয় না
    async fn tournament(&self, id: i32) -> Option<Done> {
        let status = ["upcoming", "live", "completed", "cancelled"].into_iter().find(|s| self.f.text("status") == Some(*s)).or_else(|| self.deny("/admin/tournaments", "tournaments_invalid_status"))?;
        let to = || Done::to("/admin/tournaments");
        if matches!(status, "upcoming" | "live") {
            let n = self.run("UPDATE tournaments SET status = $1 WHERE id = $2 AND settled_at IS NULL AND refunded_at IS NULL", &[&status, &id]).await?;
            (n == 1).then_some(()).or_else(|| self.deny("/admin/tournaments", "tournaments_status_locked"))?;
            return Some(to().log("TOURNAMENT_STATUS", format!("টুর্নামেন্ট #{id} স্ট্যাটাস {status} করা হয়েছে")));
        }
        let t = self.row("SELECT name, prize_pool, entry_fee, settled_at, refunded_at FROM tournaments WHERE id = $1 FOR UPDATE", &[&id]).await?;
        let (settled, refunded) = (!t["settled_at"].is_null(), !t["refunded_at"].is_null());
        if t.is_null() || settled || refunded {
            // মেটা বা ফেরত হয়ে গেলে আর কিছু নড়ে না, শুধু জানানো ও খাতায় ওঠা
            let done = status == "completed";
            let again = t.is_object() && if done { settled } else { refunded };
            let reason = if t.is_null() { "not_found" } else if done { "already_cancelled" } else { "already_settled" };
            let (action, event, word, key) = match (done, again) {
                (true, true) => ("TOURNAMENT_SETTLE", "TOURNAMENT_SETTLED", format!("টুর্নামেন্ট #{id} settle: আগেই settled"), "tournaments_already_settled"),
                (true, false) => ("TOURNAMENT_SETTLE", "TOURNAMENT_SETTLED", format!("টুর্নামেন্ট #{id} settle: ব্যর্থ — {reason}"), "tournaments_settle_failed"),
                (false, true) => ("TOURNAMENT_CANCEL", "TOURNAMENT_CANCELLED", format!("টুর্নামেন্ট #{id} বাতিল: আগেই ফেরত হয়েছে"), "tournaments_already_cancelled"),
                (false, false) => ("TOURNAMENT_CANCEL", "TOURNAMENT_CANCELLED", format!("টুর্নামেন্ট #{id} বাতিল: ব্যর্থ — {reason}"), if settled { "tournaments_cancel_after_settle" } else { "tournaments_cancel_failed" }),
            };
            let mut details = json!({ "tournamentId": id });
            details[if done { "alreadySettled" } else { "alreadyRefunded" }] = again.into();
            details[if done { "distributed" } else { "refunded" }] = 0.into();
            if !again {
                details["reason"] = reason.into();
            }
            let mut note = self.audit(event, "financial", "high", details);
            if !again {
                note[1]["status"] = "failure".into();
            }
            return self.stop(to().fail(self.say.get(key)).log(action, word).job(note));
        }
        let name = t["name"].as_str().and_then(some).unwrap_or("টুর্নামেন্ট");
        let pay = async |user: i32, amount: &str, kind: &str, about: &str, title: &str, message: &str, tone: &str| {
            self.run("UPDATE users SET coins = coins + $1::text::numeric WHERE id = $2", &[&amount, &user]).await?;
            self.run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::text::numeric, $3, $4)", &[&user, &amount, &kind, &about]).await?;
            self.run("INSERT INTO notifications (user_id, title, message, type) VALUES ($1, $2, $3, $4)", &[&user, &title, &message, &tone]).await
        };
        if status == "completed" {
            let players = rows(self.tx, "SELECT user_id, points FROM tournament_participants WHERE tournament_id = $1 ORDER BY points DESC, user_id ASC", &[&id]).await?;
            let players: Vec<Value> = players.iter().map(|p| Some(json!([int(&p["user_id"])?, dec(&p["points"]).unwrap_or(0.0)]))).collect::<Option<_>>()?;
            let split = money::prize_split(&json!({ "players": players, "pool": dec(&t["prize_pool"]).unwrap_or(0.0), "distribution": rules()["tournamentSplit"] }));
            let mut winners = 0;
            for a in split["awards"].as_array()? {
                let (user, rank, amount) = (int(&a["userId"])? as i32, int(&a["rank"])? as i32, dec(&a["amount"])?);
                let text = js::num_str(amount);
                if amount > 0.0 {
                    winners += 1;
                    pay(user, &text, "tournament_prize", &format!("টুর্নামেন্ট #{id} পুরস্কার (র‍্যাঙ্ক {rank})"), "টুর্নামেন্ট পুরস্কার", &format!("{name} — আপনার র‍্যাঙ্ক {rank}, পুরস্কার {text} টাকা।"), "success").await?;
                }
                self.run("UPDATE tournament_participants SET final_rank = $1, prize_awarded = $2::text::numeric WHERE tournament_id = $3 AND user_id = $4", &[&rank, &text, &id, &user]).await?;
            }
            (self.run("UPDATE tournaments SET status = 'completed', settled_at = NOW() WHERE id = $1 AND settled_at IS NULL", &[&id]).await? == 1).then_some(())?;
            let given = &split["distributed"];
            return Some(
                to().say(self.say.get("tournaments_settled").replacen("{value}", &given.to_string(), 1))
                    .log("TOURNAMENT_SETTLE", format!("টুর্নামেন্ট #{id} settle: {given} টাকা, {winners} জন বিজয়ী"))
                    .job(self.audit("TOURNAMENT_SETTLED", "financial", "high", json!({ "tournamentId": id, "alreadySettled": false, "distributed": given }))),
            );
        }
        let usual = dec(&t["entry_fee"]).unwrap_or(0.0);
        let (mut total, mut people) = (0.0, 0);
        for p in rows(self.tx, "SELECT user_id, entry_fee_paid AS fee FROM tournament_participants WHERE tournament_id = $1 ORDER BY user_id ASC", &[&id]).await? {
            let user = int(&p["user_id"])? as i32;
            let fee = round(if p["fee"].is_null() { usual } else { dec(&p["fee"])? }).max(0.0);
            if fee == 0.0 {
                continue;
            }
            let text = js::num_str(fee);
            pay(user, &text, "tournament_refund", &format!("টুর্নামেন্ট #{id} বাতিল — এন্ট্রি ফি ফেরত"), "টুর্নামেন্ট বাতিল", &format!("{name} বাতিল হয়েছে — {text} টাকা এন্ট্রি ফি ফেরত দেওয়া হয়েছে।"), "info").await?;
            self.run("UPDATE tournament_participants SET refunded_amount = $1::text::numeric WHERE tournament_id = $2 AND user_id = $3", &[&text, &id, &user]).await?;
            total += fee;
            people += 1;
        }
        (self.run("UPDATE tournaments SET status = 'cancelled', refunded_at = NOW() WHERE id = $1 AND refunded_at IS NULL AND settled_at IS NULL", &[&id]).await? == 1).then_some(())?;
        let t = js::num_str(total);
        Some(
            to().say(self.say.get("tournaments_cancelled_refunded").replacen("{value}", &t, 1))
                .log("TOURNAMENT_CANCEL", format!("টুর্নামেন্ট #{id} বাতিল: {t} টাকা {people} জনকে ফেরত"))
                .job(self.audit("TOURNAMENT_CANCELLED", "financial", "high", json!({ "tournamentId": id, "alreadyRefunded": false, "refunded": num(total) }))),
        )
    }

    /// POST /admin/settings/update; কোনো ঘর ভুল হলে কিছুই জমা হয় না
    async fn settings(&self) -> Option<Done> {
        let f = self.f;
        let (edit, bonus) = (self.who.can("settings_edit"), self.who.can("bonus_manage"));
        // একই ঘর কয়েকবার এলে শেষেরটা
        let given = |k: &str| -> Option<Option<String>> {
            match f.raw(k) {
                _ if !f.has(k) => Some(None),
                Value::Array(a) => Some(Some(a.last().map(js::string).unwrap_or_default())),
                Value::Null => Some(Some(String::new())),
                v => Some(Some(js::string(v))),
            }
        };
        let mut old: Map<String, Value> = Map::new();
        for r in rows(self.tx, "SELECT key, value::text AS value FROM site_settings WHERE key = ANY($1::text[]) FOR UPDATE", &[&KEYS.iter().map(|k| k.to_string()).collect::<Vec<_>>()]).await? {
            old.insert(r["key"].as_str()?.into(), r["value"].clone());
        }
        let was = |k: &str| old.get(k).and_then(Value::as_str);

        let page = if f.text("redirect_to")? == "system-settings" { "/admin/system-settings" } else { "/admin/settings" };
        let bad = |key: &str, list: Vec<&str>| if list.is_empty() { Some(()) } else { self.stop(Done::to(format!("{page}?error=1")).fail(self.say.get(key).replacen("{keys}", &list.join(", "), 1))) };
        let wrong = |keys: &[&'static str], good: &dyn Fn(&str, &str) -> bool| -> Option<Vec<&'static str>> {
            let mut out = Vec::new();
            for k in keys {
                if given(k)?.is_some_and(|v| !good(k, &v)) {
                    out.push(*k);
                }
            }
            Some(out)
        };
        const TIMES: [&str; 3] = ["turnover_multiplier", "turnover_no_bonus_multiplier", "free_bet_turnover_multiplier"];
        const TIERS: [&str; 3] = ["referral_commission_tier1_percent", "referral_commission_tier2_percent", "referral_commission_tier3_percent"];
        let usual = |k: &str| if k == "referral_bonus_cap" { "1000" } else { "0.8" };
        let unchanged = |k: &str, v: &str| alike(v, if old.contains_key(k) { was(k).unwrap_or("") } else { usual(k) });
        if bonus {
            bad("admin_turnover_multiplier_invalid", wrong(&TIMES, &|_, v| digits(v, 2, 1, 1.0, 50.0).is_some())?)?;
        }
        if edit {
            bad("admin_referral_tier_invalid", wrong(&TIERS, &|_, v| digits(v, 2, 2, 0.0, 10.0).is_some())?)?;
            bad("admin_referral_loss_cap_invalid", wrong(&["referral_loss_commission_percent", "referral_bonus_cap"], &|k, v| unchanged(k, v) || if k == "referral_bonus_cap" { digits(v, 6, 0, 100.0, 100_000.0) } else { digits(v, 2, 2, 0.0, 10.0) }.is_some())?)?;
            let number = |k: &str, v: &str| NUMBERS.iter().find(|n| n.0 == k).and_then(|(_, low, high, places)| money::parse_number(&json!({ "raw": v, "min": low, "max": high, "decimals": places })).as_f64());
            let mut list = wrong(&NUMBERS.map(|n| n.0), &|k, v| (js::trim(v).is_empty() && was(k).is_none_or(str::is_empty)) || number(k, v).is_some())?;
            // কমটা বেশিটার চেয়ে বড় হতে পারে না
            for (low, high, a, b) in [("min_bet", "max_bet", 10.0, 50_000.0), ("max_bet", "max_win", 50_000.0, 1_000_000.0), ("min_deposit", "max_deposit", 100.0, 500_000.0)] {
                let (new_low, new_high) = (given(low)?.and_then(|v| number(low, &v)), given(high)?.and_then(|v| number(high, &v)));
                if new_low.is_some() || new_high.is_some() {
                    let now = |new: Option<f64>, k: &str, usual: f64| new.or_else(|| was(k).and_then(some).map(js::number)).unwrap_or(usual);
                    if now(new_low, low, a) > now(new_high, high, b) {
                        list.extend([low, high].into_iter().filter(|k| !list.contains(k)).collect::<Vec<_>>());
                    }
                }
            }
            bad("admin_numeric_setting_invalid", list)?;
        }

        let mut fresh: Vec<(&str, String)> = Vec::new();
        let mut denied = Vec::new();
        for key in KEYS.into_iter().filter(|k| *k != "maintenance_mode") {
            let Some(raw) = given(key)? else { continue };
            let mine = BONUS.iter().find(|b| b.0 == key);
            if let Some((_, usual)) = mine.filter(|_| !bonus) {
                if !alike(&raw, if old.contains_key(key) { was(key).unwrap_or("") } else { usual }) {
                    denied.push(key);
                }
                continue;
            }
            if mine.is_none() && !edit {
                continue;
            }
            let value = if let Some((_, low, high, places)) = NUMBERS.iter().find(|n| n.0 == key) {
                if js::trim(&raw).is_empty() && was(key).is_none_or(str::is_empty) {
                    continue;
                }
                js::num_str(money::parse_number(&json!({ "raw": raw, "min": low, "max": high, "decimals": places })).as_f64()?)
            } else {
                match key {
                    "turnover_multiplier" | "turnover_no_bonus_multiplier" | "free_bet_turnover_multiplier" => digits(&raw, 2, 1, 1.0, 50.0)?,
                    k if k.starts_with("referral_commission_tier") => digits(&raw, 2, 2, 0.0, 10.0)?,
                    "referral_bet_commission_enabled" => (raw == "true").to_string(),
                    // সীমার বাইরের পুরনো মান না বদলালে যেমন আছে তেমন
                    "referral_loss_commission_percent" => match digits(&raw, 2, 2, 0.0, 10.0).or_else(|| Some(js::number(&raw)).filter(|n| (0.0..=100.0).contains(n)).map(js::num_str)) {
                        Some(v) => v,
                        None => continue,
                    },
                    "referral_bonus_cap" => match digits(&raw, 6, 0, 100.0, 100_000.0).or_else(|| Some(js::number(&raw)).filter(|n| n.is_finite() && *n > 0.0).map(js::num_str)) {
                        Some(v) => v,
                        None => continue,
                    },
                    "referral_min_deposit" => {
                        let n = js::number(&raw);
                        if !n.is_finite() || n <= 0.0 {
                            continue;
                        }
                        js::num_str(n)
                    }
                    "referral_turnover_sports" | "referral_turnover_casino" => {
                        let n = js::number(&raw);
                        if js::trim(&raw).is_empty() || !n.is_finite() || !(0.0..=1000.0).contains(&n) {
                            continue;
                        }
                        js::num_str(n)
                    }
                    "referral_slabs" => match serde_json::from_str::<Value>(&raw).ok().as_ref().and_then(good_slabs) {
                        Some(v) => v.to_string(),
                        None => continue,
                    },
                    "maintenance_message" => sanitize(&raw, 500)?,
                    "maintenance_allowed_ips" => raw.split(|c: char| js::is_ws(c) || c == ',').filter(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_hexdigit() || b == b':' || b == b'.')).collect::<Vec<_>>().join(","),
                    "maintenance_bypass_token" => raw.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-')).take(128).collect(),
                    _ => raw,
                }
            };
            fresh.push((key, value));
        }
        let mut out = Done::to(format!("{page}?saved=1")).job(json!(["settings"]));
        if !denied.is_empty() {
            out = out.fail(self.say.get("admin_turnover_needs_bonus_manage").replacen("{keys}", &denied.join(", "), 1));
        }
        let save = "INSERT INTO site_settings (key, value, updated_at) VALUES ($1, $2, NOW()) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()";
        for (key, value) in &fresh {
            self.run(save, &[key, value]).await?;
            if audited(key) && !alike(was(key).unwrap_or(""), value) {
                let (a, b) = (shown(was(key)), shown(Some(value)));
                out = out.log("SETTING_CHANGE", format!("সেটিং {key} বদলেছে | পুরোনো: {a} → নতুন: {b}")).job(self.audit("BONUS_SETTING_CHANGED", "settings", "medium", json!({ "key": key, "old": a, "new": b })));
            }
        }
        let on = was("maintenance_mode") == Some("true");
        let next = if edit { matches!(given("maintenance_mode")?.as_deref(), Some("true" | "on" | "1")) } else { on };
        if edit {
            self.run(save, &[&"maintenance_mode", &next.to_string()]).await?;
        }
        Some(match (on, next) {
            (false, true) => {
                let (message, eta) = (sanitize(&given("maintenance_message")?.unwrap_or_default(), 200)?, cut(&given("maintenance_eta")?.unwrap_or_default(), 100)?);
                let tail = |name: &str, v: &str| if v.is_empty() { String::new() } else { format!(" | {name}: {v}") };
                out.log("MAINTENANCE_ON", format!("মেইনটেন্যান্স মোড চালু করা হয়েছে{}{}", tail("আনুমানিক সময়", &eta), tail("বার্তা", &message))).job(self.audit("MAINTENANCE_ENABLED", "maintenance", "high", json!({ "eta": eta, "message": message })))
            }
            (true, false) => out.log("MAINTENANCE_OFF", "মেইনটেন্যান্স মোড বন্ধ করা হয়েছে".into()).job(self.audit("MAINTENANCE_DISABLED", "maintenance", "medium", json!({}))),
            _ => out.log("SETTINGS_UPDATE", "সাইট সেটিংস পরিবর্তন করা হয়েছে".into()).job(self.audit("SETTINGS_CHANGED", "settings", "medium", json!({ "changedKeys": KEYS.into_iter().filter(|k| f.has(k)).collect::<Vec<_>>() }))),
        })
    }
}
/// services/referralRewards.js parseTiers
fn good_tiers(v: &Value) -> Option<Value> {
    let list = v.as_array().filter(|a| !a.is_empty())?;
    let mut before = 0.0;
    for (i, t) in list.iter().enumerate() {
        dec(&t["amount"]).filter(|a| a.is_finite() && *a >= 0.0)?;
        if i + 1 == list.len() {
            t["max"].is_null().then_some(())?;
        } else {
            let max = dec(&t["max"]).filter(|m| m.fract() == 0.0 && *m > before)?;
            before = max;
        }
    }
    Some(list.iter().map(|t| json!({ "max": t["max"].as_f64().or_else(|| dec(&t["max"])).map(num), "amount": dec(&t["amount"]).map(num) })).collect())
}
/// services/referralRewards.js parseSlabs
fn good_slabs(v: &Value) -> Option<Value> {
    let mut before = 0.0;
    let mut out = Vec::new();
    for t in v.as_array().filter(|a| !a.is_empty())? {
        let (min, amount) = (dec(&t["min"])?, dec(&t["amount"])?);
        (min.is_finite() && min > before && amount.is_finite() && amount >= 0.0).then_some(())?;
        before = min;
        out.push(json!({ "min": num(min), "amount": num(amount) }));
    }
    Some(out.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(find("/admin/api/deposits/9/reverse").map(|d| (d.name, d.id, d.recent, d.money)), Some(("reverse", 9, true, true)));
        assert!(find("/admin/markets/9x/void").is_none() && find("/admin/users/bulk-ban").is_some());
    }
    #[test]
    fn formats() {
        let kind = |about: &str| templates("cricket", "A", "B", about)[0].1.clone();
        assert_eq!((kind("ICC Test Series"), kind("contest"), kind("One-Day Cup"), kind("BD ODI"), kind("T10 League")), ("Match Result (With Draw)".into(), "A Total Runs Over/Under 165.5".into(), "A Total Runs Over/Under 270.5".into(), "A Total Runs Over/Under 270.5".into(), "A Total Runs Over/Under 98.5".into()));
        assert_eq!((templates("Football", "A", "B", "").len(), templates("tennis", "A", "B", "").len()), (7, 6));
    }
    #[test]
    fn values() {
        assert_eq!((digits(" 05.0 ", 2, 1, 1.0, 50.0), digits("5.55", 2, 1, 1.0, 50.0), digits("51", 2, 1, 1.0, 50.0), digits("5.", 2, 1, 1.0, 50.0)), (Some("5".into()), None, None, None));
        assert!(alike("5.0", "5") && alike("", " ") && !alike("", "0"));
        assert_eq!((cents(&json!("10.005")), cents(&Value::Null), note("  ক \n খ ")), (Some(1001), Some(0), Some("ক খ".into())));
        // সেটিংসের নাম routes/admin.js-এর সাথে এক
        let file = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../routes/admin.js")).unwrap();
        let list = &file[file.find("const SETTING_KEYS = [").unwrap()..];
        let list = &list[..list.find("];").unwrap()];
        let names: Vec<&str> = list.split('\'').skip(1).step_by(2).collect();
        assert_eq!(names, KEYS);
    }
}
