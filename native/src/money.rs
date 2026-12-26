//! টাকার সব হিসাব: টার্নওভার, ডিপোজিট বোনাস, ক্যাশব্যাক, রেফারেল, বাজির পেআউট, কমিশন।
//!
//! সংখ্যা (হার, সীমা, ধাপ) শুধু native/data/money.json-এ; অ্যাডমিন সেটিংসের মান কলার পাঠায়।
//! হিসাবের ক্রম JavaScript-এর সাথে হুবহু এক (একই f64 গুণ-ভাগ), তাই এক পয়সাও এদিক-ওদিক হয় না:
//! এখানে কোনো সূত্র "গুছিয়ে" লিখবেন না, tests/parity/money.test.js ধরে ফেলবে।
use serde_json::{json, Value};
use std::sync::OnceLock;

fn data() -> &'static Value {
    static D: OnceLock<Value> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(include_str!("../data/money.json")).expect("money.json"))
}
pub fn constants(_: &Value) -> Value {
    data().clone()
}

/// একবার পড়া সংখ্যাগুলো
struct Rules {
    bonus_first: f64,
    bonus_friday: f64,
    bonus_other: f64,
    bonus_max: f64,
    cashback_rate: f64,
    weekly_rate: f64,
    weekly_max: f64,
    monthly_max: f64,
    monthly_tiers: Vec<(f64, f64)>,
    turnover_cap_rate: f64,
    daily_cap_rate: f64,
    daily_min: f64,
    free_min: f64,
    free_limit: f64,
    free_small: f64,
    free_large: f64,
    streak_min: f64,
    streak_max: f64,
    streak_rate: f64,
    points_per_100: f64,
    point_to_coin: f64,
    max_odd: f64,
    hidden_commission: f64,
}
fn rules() -> &'static Rules {
    static R: OnceLock<Rules> = OnceLock::new();
    R.get_or_init(|| {
        let n = |path: &str| data().pointer(path).and_then(Value::as_f64).unwrap_or_else(|| panic!("money.json {path}"));
        Rules {
            bonus_first: n("/depositBonus/first"),
            bonus_friday: n("/depositBonus/friday"),
            bonus_other: n("/depositBonus/other"),
            bonus_max: n("/depositBonus/max"),
            cashback_rate: n("/cashback/rate"),
            weekly_rate: n("/weekly/rate"),
            weekly_max: n("/weekly/max"),
            monthly_max: n("/monthly/max"),
            monthly_tiers: list(&data()["monthly"]["tiers"], "min", "bonus"),
            turnover_cap_rate: n("/turnoverCapRate"),
            daily_cap_rate: n("/dailyReward/capRate"),
            daily_min: n("/dailyReward/min"),
            free_min: n("/firstDepositFreeBet/minDeposit"),
            free_limit: n("/firstDepositFreeBet/tierLimit"),
            free_small: n("/firstDepositFreeBet/small"),
            free_large: n("/firstDepositFreeBet/large"),
            streak_min: n("/streak/min"),
            streak_max: n("/streak/max"),
            streak_rate: n("/streak/rate"),
            points_per_100: n("/loyalty/pointsPer100"),
            point_to_coin: n("/loyalty/pointToCoin"),
            max_odd: n("/maxOdd"),
            hidden_commission: n("/hiddenCommissionPer1000"),
        }
    })
}
/// [{a, b}] → [(a, b)]; a না থাকলে (null) অসীম
fn list(v: &Value, a: &str, b: &str) -> Vec<(f64, f64)> {
    v.as_array().into_iter().flatten().map(|t| (t[a].as_f64().unwrap_or(f64::INFINITY), t[b].as_f64().unwrap_or(f64::NAN))).collect()
}

// ==================== JavaScript-এর Math ====================

/// Math.round: ঠিক .৫ হলে ওপরের দিকে
fn round(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 { f + 1.0 } else { f }
}
/// Math.min / Math.max: একটা NaN হলে ফল NaN (Rust-এর min/max NaN বাদ দেয়)
fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.min(b) }
}
fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }
}
/// `Number(x) || 0`
fn or0(x: f64) -> f64 {
    if x.is_nan() { 0.0 } else { x }
}
/// parseFloat(x.toFixed(2))। ঠিক মাঝখানের মানে JS ওপরের দিকে যায়, Rust জোড় সংখ্যার দিকে।
fn fixed2(x: f64) -> f64 {
    if !x.is_finite() || x.abs() >= 1e21 {
        return x;
    }
    let part = x.fract();
    if x >= 0.0 && (part * 8.0).fract() == 0.0 {
        // ভগ্নাংশ ঠিক ১/৮-এর গুণিতক হলেই কেবল ঠিক মাঝখানে পড়তে পারে (.১২৫, .৩৭৫ …)
        return format!("{:.0}.{:02.0}", x.trunc(), (part * 100.0 + 0.5).floor()).parse().unwrap_or(f64::NAN);
    }
    format!("{x:.2}").parse().unwrap_or(f64::NAN)
}

// ==================== সরাসরি সংখ্যায় ডাকা হয় ====================

macro_rules! numeric {
    ($($(#[$doc:meta])* fn $name:ident($($arg:ident),*) $body:block)+) => {$(
        $(#[$doc])*
        #[no_mangle]
        pub extern "C" fn $name($($arg: f64),*) -> f64 $body
    )+};
}

numeric! {
    fn money_round2(n) { round(n * 100.0) / 100.0 }
    /// ওপরের দিকে, পয়সা পর্যন্ত (ভাসমান-বিন্দুর সূক্ষ্ম বাড়তি বাদ)
    fn money_ceil2(n) { (n * 100.0 - 1e-9).ceil() / 100.0 }
    fn money_floor2(n) { (n * 100.0 + 1e-9).floor() / 100.0 }

    // ---- টার্নওভার ----
    /// ডিপোজিট বা বোনাস অংশ, পূর্ণ টাকায়; ঋণাত্মক বা ভুল হলে ০
    fn money_turnover_part(n) { max(0.0, round(or0(n))) }
    /// ডিপোজিট × গুণক + বোনাস × গুণক
    fn money_turnover_required(deposit, bonus, deposit_mult, bonus_mult) { deposit * deposit_mult + bonus * bonus_mult }
    /// কার্যকর গড় গুণক, ২ দশমিক
    fn money_turnover_multiplier(required, total) { round((required / total) * 100.0) / 100.0 }
    /// পূরণের শতাংশ (০–১০০, নিচের দিকে)
    fn money_turnover_percent(completed, required) {
        if required > 0.0 { min(100.0, ((completed / required) * 100.0).floor()) } else { 100.0 }
    }
    /// বাতিল বোনাসের যতটুকু ব্যালেন্সে আছে, পয়সা পর্যন্ত
    fn money_deductible(bonus, coins) {
        let paisa = |v: f64| (or0(v) * 100.0 + 1e-6).floor();
        max(0.0, min(paisa(bonus), paisa(coins))) / 100.0
    }

    // ---- ডিপোজিট ও উইথড্র ----
    fn money_deposit_bonus_percent(count_before, is_friday) {
        let r = rules();
        if count_before == 0.0 { r.bonus_first } else if is_friday != 0.0 && !is_friday.is_nan() { r.bonus_friday } else { r.bonus_other }
    }
    fn money_deposit_bonus(amount, percent) { min(rules().bonus_max, (amount * percent / 100.0).floor()) }
    fn money_fee(amount, percent) { (round(amount * 100.0) * round(percent * 100.0) / 10000.0).floor() / 100.0 }
    fn money_first_deposit_free_bet(amount) {
        let r = rules();
        if !amount.is_finite() || amount < r.free_min { 0.0 } else if amount <= r.free_limit { r.free_small } else { r.free_large }
    }

    // ---- ক্যাশব্যাক ও পুরস্কার ----
    fn money_daily_cashback(net_loss) { if net_loss > 0.0 { (net_loss * rules().cashback_rate).floor() } else { 0.0 } }
    fn money_weekly_cashback(net_loss, total_bet) {
        let r = rules();
        let mut amount = if net_loss > 0.0 { (net_loss * r.weekly_rate).floor() } else { 0.0 };
        let cap = (total_bet * r.turnover_cap_rate).floor();
        if amount > cap { amount = cap; }
        if amount > r.weekly_max { amount = r.weekly_max; }
        amount
    }
    fn money_monthly_reward(turnover) {
        let r = rules();
        let mut bonus = r.monthly_tiers.iter().filter(|t| turnover >= t.0).last().map_or(0.0, |t| t.1);
        let cap = (turnover * r.turnover_cap_rate).floor();
        if bonus > cap { bonus = cap; }
        if bonus > r.monthly_max { bonus = r.monthly_max; }
        bonus
    }
    /// হুইল, ডিম, লাল খাম: দিনের ডিপোজিটের অংশ পর্যন্ত, তবে অন্তত সর্বনিম্ন
    fn money_cap_reward(prize, deposit_total, used_today) {
        let r = rules();
        let remaining = (deposit_total * r.daily_cap_rate).floor() - used_today;
        max(r.daily_min, min(prize, remaining))
    }
    fn money_streak_bonus(bet) {
        let r = rules();
        round(min(r.streak_max, max(r.streak_min, bet * r.streak_rate)) * 100.0) / 100.0
    }
    fn money_loyalty_points(stake) { (stake / 100.0).floor() * rules().points_per_100 }
    fn money_loyalty_coins(points) { (points * rules().point_to_coin).floor() }

    // ---- রেফারেল ----
    fn money_loss_commission(deposited, percent) { round(deposited * percent) / 100.0 }
    fn money_level_commission(stake, rate) { (stake * rate).floor() }

    // ---- বাজি ----
    fn money_back_payout(stake, odd) { (stake * odd).floor() }
    /// বৈধ অডস (১-এর বেশি, সর্বোচ্চ সীমা পর্যন্ত), নইলে NaN
    fn money_valid_odd(odd) { if odd > 1.0 && odd <= rules().max_odd { odd } else { f64::NAN } }
    /// bKash এজেন্টের SMS-এ না লেখা কমিশনের সর্বোচ্চ (পয়সা)
    fn money_hidden_commission(amount) { ((amount * rules().hidden_commission) / 1000.0).ceil() }
    /// আগে পয়সায় গোল, তারপর ওপরের দিকে পূর্ণ টাকা
    fn money_lay_liability(stake, odd) { (round(stake * (odd - 1.0) * 100.0) / 100.0).ceil() }
    fn money_acca_boost(count) {
        if count >= 5.0 { 30.0 } else if count == 4.0 { 20.0 } else if count == 3.0 { 10.0 } else { 0.0 }
    }
}

// ==================== তালিকা লাগে এমন হিসাব (JSON) ====================

fn floats(v: &Value) -> Vec<f64> {
    v.as_array().into_iter().flatten().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()
}
fn float(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

/// { raw, min, max|null, decimals } → সংখ্যা | null। শুধু সাধারণ দশমিক রূপ ("12", "12.50"); মান কখনো কাটছাঁট হয় না।
pub fn parse_number(i: &Value) -> Value {
    let s = crate::js::trim(i["raw"].as_str().unwrap_or(""));
    let (whole, frac) = s.split_once('.').map_or((s, None), |(a, b)| (a, Some(b)));
    let digits = |x: &str| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || whole.len() > 15 || frac.is_some_and(|f| !digits(f)) {
        return Value::Null;
    }
    if frac.unwrap_or("").trim_end_matches('0').len() as f64 > float(&i["decimals"]) {
        return Value::Null;
    }
    let n: f64 = s.parse().unwrap_or(f64::NAN);
    if n >= float(&i["min"]) && n <= float(&i["max"]) { crate::js::num(n) } else { Value::Null }
}

/// { stake, odds } → { totalOdd, boost, potentialWin }
pub fn acca_price(i: &Value) -> Value {
    let odds = floats(&i["odds"]);
    let boost = money_acca_boost(odds.len() as f64);
    let total = fixed2(odds.iter().fold(1.0, |a, o| a * o));
    let win = (float(&i["stake"]) * total * (1.0 + boost / 100.0) + 1e-6).floor();
    json!({ "totalOdd": crate::js::num(total), "boost": crate::js::num(boost), "potentialWin": crate::js::num(win) })
}

/// { amount, slabs: [{min, amount}], cap } → { slab, amount } | null
pub fn referral_slab(i: &Value) -> Value {
    let a = float(&i["amount"]);
    let slabs = list(&i["slabs"], "min", "amount");
    match slabs.iter().take_while(|s| a >= s.0).count() {
        0 => Value::Null,
        n => json!({ "slab": n, "amount": crate::js::num(min(slabs[n - 1].1, float(&i["cap"]))) }),
    }
}

/// { ordinal, tiers: [{max|null, amount}] } → { tier, amount }
pub fn referral_tier(i: &Value) -> Value {
    let o = float(&i["ordinal"]);
    let n = max(1.0, if o.is_nan() || o == 0.0 { 1.0 } else { o }.floor());
    let tiers = list(&i["tiers"], "max", "amount");
    let at = tiers.iter().position(|t| n <= t.0).unwrap_or(tiers.len().saturating_sub(1));
    json!({ "tier": at + 1, "amount": crate::js::num(tiers.get(at).map_or(f64::NAN, |t| t.1)) })
}

/// { bonuses: [টাকা], deducted } → প্রতি সারির ভাগ; যোগফল ঠিক `deducted`
pub fn expiry_shares(i: &Value) -> Value {
    let cents = |v: f64| round(or0(v) * 100.0);
    let bonus: Vec<f64> = floats(&i["bonuses"]).into_iter().map(cents).collect();
    let total: f64 = bonus.iter().fold(0.0, |s, c| s + c);
    let deducted = min(cents(float(&i["deducted"])), total);
    let mut share = bonus.clone();
    if deducted < total && !bonus.is_empty() {
        share = bonus.iter().map(|c| ((deducted * c) / total).floor()).collect();
        let last = share.len() - 1;
        share[last] = deducted - share[..last].iter().fold(0.0, |s, c| s + c);
        let mut excess = max(0.0, share[last] - bonus[last]);
        share[last] -= excess;
        for k in 0..last {
            if excess <= 0.0 {
                break;
            }
            let add = min(excess, bonus[k] - share[k]);
            share[k] += add;
            excess -= add;
        }
    }
    share.into_iter().map(|c| crate::js::num(c / 100.0)).collect()
}

/// { players: [[userId, points]], pool, distribution } → { awards, distributed, undistributed, eligibleCount }
/// সমান পয়েন্ট = সমান র‍্যাঙ্ক ও সমান ভাগ; ভাগশেষ সবচেয়ে বড় ভগ্নাংশকে, তাই মোট ঠিক পুলের সমান।
pub fn prize_split(i: &Value) -> Value {
    let total = max(0.0, or0(float(&i["pool"])).floor());
    let mut p: Vec<(f64, f64)> = i["players"].as_array().into_iter().flatten().map(|x| (float(&x[0]), float(&x[1]))).filter(|x| x.0.fract() == 0.0 && x.1 > 0.0).collect();
    p.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.total_cmp(&b.0)));
    let num = crate::js::num;
    if p.is_empty() || total == 0.0 {
        return json!({ "awards": [], "distributed": 0, "undistributed": num(total), "eligibleCount": p.len() });
    }
    let dist = floats(&i["distribution"]);
    let slots = p.len().min(dist.len());
    let sum = dist[..slots].iter().fold(0.0, |a, b| a + b);
    let shares: Vec<f64> = dist[..slots].iter().map(|x| x / sum).collect();
    let (mut raw, mut ranks) = (vec![0.0; p.len()], vec![0; p.len()]);
    let mut from = 0;
    while from < p.len() {
        let to = from + p[from..].iter().take_while(|x| x.1 == p[from].1).count();
        let group = shares.iter().take(to).skip(from).fold(0.0, |a, b| a + b);
        let per = group / (to - from) as f64;
        for k in from..to {
            raw[k] = per * total;
            ranks[k] = from + 1;
        }
        from = to;
    }
    let mut amounts: Vec<f64> = raw.iter().map(|x| x.floor()).collect();
    let mut left = total - amounts.iter().fold(0.0, |a, b| a + b);
    let mut order: Vec<usize> = (0..raw.len()).filter(|k| raw[*k] > 0.0).collect();
    order.sort_by(|a, b| (raw[*b] - raw[*b].floor()).total_cmp(&(raw[*a] - raw[*a].floor())).then(a.cmp(b)));
    for k in order.iter().cycle() {
        if left <= 0.0 {
            break;
        }
        amounts[*k] += 1.0;
        left -= 1.0;
    }
    let distributed = amounts.iter().fold(0.0, |a, b| a + b);
    let awards: Vec<Value> = p.iter().enumerate().map(|(k, x)| json!({ "userId": num(x.0), "points": num(x.1), "rank": ranks[k], "amount": num(amounts[k]) })).collect();
    json!({ "awards": awards, "distributed": num(distributed), "undistributed": num(total - distributed), "eligibleCount": p.len() })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn js_rounding() {
        assert_eq!(round(0.49999999999999994), 0.0);
        assert_eq!((round(2.5), round(-2.5)), (3.0, -2.0));
        assert_eq!((fixed2(2.125), fixed2(1.005), fixed2(1.375)), (2.13, 1.0, 1.38));
        assert!(min(f64::NAN, 1.0).is_nan());
    }
    #[test]
    fn owner_numbers() {
        assert_eq!(money_turnover_required(1000.0, 500.0, 2.0, 5.0), 4500.0);
        assert_eq!(money_deposit_bonus(20000.0, 100.0), 15000.0);
        assert_eq!(money_lay_liability(100.0, 1.85), 85.0);
    }
}
