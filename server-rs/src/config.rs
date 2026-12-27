//! পরিবেশের মান ও চালু হওয়ার আগের যাচাই (services/envValidator.js, utils/{trustProxy,publicUrl,clientJsGate}.js)
use std::env;
use std::path::PathBuf;

pub struct Config {
    pub port: u16,
    pub root: PathBuf,
    /// সামনের প্রক্সির সংখ্যা
    pub hops: u8,
    pub built_js: bool,
    /// PROCESS_ROLE=web বা DISABLE_BACKGROUND_WORKER=true হলে শিডিউল ও কিউ চলে না
    pub background: bool,
}

/// মূল ফোল্ডারের .env; আসল পরিবেশে যা আছে সেটাই থাকে। থ্রেড চালু হওয়ার আগে একবার ডাকতে হয়।
pub fn dotenv() {
    let Ok(text) = std::fs::read_to_string(env::var_os("APP_ROOT").map_or_else(|| PathBuf::from("."), PathBuf::from).join(".env")) else { return };
    for (k, v) in pairs(&text) {
        if env::var_os(&k).is_none() {
            unsafe { env::set_var(k, v) };
        }
    }
}
fn pairs(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.starts_with('#')) {
        let Some((k, v)) = line.strip_prefix("export ").unwrap_or(line).split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        if k.is_empty() || !k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            continue;
        }
        let quote = v.chars().next().filter(|c| matches!(c, '"' | '\''));
        let v = match quote.and_then(|q| v[1..].split_once(q).map(|(inside, _)| (q, inside))) {
            Some(('"', inside)) => inside.replace("\\n", "\n"),
            Some((_, inside)) => inside.to_string(),
            None => v.split(" #").next().unwrap_or("").trim().to_string(),
        };
        out.push((k.to_string(), v));
    }
    out
}
fn var(k: &str) -> String {
    env::var(k).unwrap_or_default().trim().to_string()
}

impl Config {
    pub fn from_env() -> Result<Config, String> {
        let port: u16 = match var("PORT").as_str() {
            "" => 3000,
            p => p.parse().ok().filter(|p| *p > 0).ok_or("PORT ১–৬৫৫৩৫ এর মধ্যে পূর্ণসংখ্যা হতে হবে")?,
        };
        let role = var("PROCESS_ROLE").to_lowercase();
        if !matches!(role.as_str(), "" | "all" | "web") {
            return Err(format!("PROCESS_ROLE={role} চলে না: এই সার্ভারে সাইট ও পেছনের কাজ একসাথে (all), অথবা শুধু সাইট (web)"));
        }
        let hops = var("TRUST_PROXY_HOPS").parse::<u8>().ok().filter(|n| *n <= 5).unwrap_or(1);
        let production = var("NODE_ENV") == "production";
        let (errors, warnings) = check(production, &var);
        for w in &warnings {
            eprintln!("⚠️ {w}");
        }
        if !errors.is_empty() {
            for e in &errors {
                eprintln!("❌ {e}");
            }
            if production {
                return Err("পরিবেশের মান ঠিক নেই (উপরের তালিকা)".into());
            }
        }
        Ok(Config {
            port,
            root: env::var_os("APP_ROOT").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".")),
            hops,
            built_js: production || var("SERVE_BUILT_JS") == "true",
            background: role != "web" && !matches!(var("DISABLE_BACKGROUND_WORKER").as_str(), "true" | "1"),
        })
    }
}

/// (ভুল, সতর্কতা)। গোপন মান কখনো দেখানো হয় না
fn check(production: bool, var: &dyn Fn(&str) -> String) -> (Vec<String>, Vec<String>) {
    let (mut hard, mut soft) = (Vec::new(), Vec::new());
    let set = |k: &str| !var(k).is_empty();
    if !set("DATABASE_URL") {
        hard.push("DATABASE_URL সেট করা নেই (আবশ্যক)".into());
    } else if !["postgres://", "postgresql://"].iter().any(|p| var("DATABASE_URL").to_lowercase().starts_with(p)) {
        hard.push("DATABASE_URL ফরম্যাট সঠিক নয় — postgres:// অথবা postgresql:// দিয়ে শুরু হতে হবে".into());
    }
    let mut graded: Vec<String> = Vec::new();
    if production && !set("SESSION_SECRET") {
        hard.push("SESSION_SECRET প্রোডাকশনে সেট করা আবশ্যক".into());
    } else if set("SESSION_SECRET") && var("SESSION_SECRET").len() < 64 {
        graded.push("SESSION_SECRET দুর্বল — অন্তত ৬৪ ক্যারেক্টার লম্বা হতে হবে (openssl rand -hex 32)".into());
    }
    const SEALS: [&str; 2] = ["SETTINGS_ENCRYPTION_KEY", "BACKUP_ENCRYPTION_KEY"];
    for k in SEALS {
        if production && !set(k) {
            hard.push(format!("{k} প্রোডাকশনে সেট করা আবশ্যক (openssl rand -hex 32)"));
        }
    }
    for k in [SEALS[0], SEALS[1], "TELEGRAM_SETTINGS_KEY"] {
        if set(k) && var(k).len() < 32 {
            graded.push(format!("{k} দুর্বল — অন্তত ৩২ ক্যারেক্টার লম্বা হতে হবে (openssl rand -hex 32)"));
        }
    }
    if set(SEALS[0]) && var(SEALS[0]) == var(SEALS[1]) {
        graded.push(format!("{} ও {} একই — দুটো আলাদা হতে হবে", SEALS[0], SEALS[1]));
    }
    let feed = var("FEED_API_KEY");
    if !feed.is_empty() && (feed.len() < 32 || feed.chars().collect::<std::collections::HashSet<_>>().len() < 8) {
        graded.push("FEED_API_KEY দুর্বল — অন্তত ৩২ ক্যারেক্টারের র‍্যান্ডম কী দিন (openssl rand -hex 32)".into());
    }
    if set("ORIGIN_VERIFY_SECRET") && var("ORIGIN_VERIFY_SECRET").len() < 32 {
        graded.push("ORIGIN_VERIFY_SECRET ছোট — অন্তত ৩২ ক্যারেক্টার লাগবে, নইলে এটা কাজ করে না (docs/CLOUDFLARE.md)".into());
    }
    if production { hard.extend(graded) } else { soft.extend(graded) }
    if production && !set("PUBLIC_APP_URL") && !set("BASE_URL") {
        hard.push("PUBLIC_APP_URL সেট করা নেই। ইমেইলের লিংক Host হেডার থেকে বানানো হয় না, তাই প্রোডাকশনে এটি বাধ্যতামূলক।".into());
    }
    for (name, keys) in [
        ("Email", &["EMAIL_USER", "EMAIL_PASS"][..]),
        ("SSLCommerz", &["SSLCZ_STORE_ID", "SSLCZ_STORE_PASSWD"]),
        ("Google OAuth", &["GOOGLE_CLIENT_ID", "GOOGLE_CLIENT_SECRET"]),
        ("Web Push (VAPID)", &["VAPID_PUBLIC_KEY", "VAPID_PRIVATE_KEY"]),
        ("Telegram", &["TELEGRAM_BOT_TOKEN", "TELEGRAM_WEBHOOK_SECRET"]),
    ] {
        let missing: Vec<&str> = keys.iter().copied().filter(|k| !set(k)).collect();
        if !missing.is_empty() && missing.len() < keys.len() {
            soft.push(format!("{name}: আংশিক কনফিগার করা — অনুপস্থিত: {}", missing.join(", ")));
        }
    }
    if !var("REDIS_ENABLED").eq_ignore_ascii_case("false") && (set("REDIS_URL") || set("CACHE_REDIS_URL")) {
        soft.push("REDIS_URL দেওয়া আছে, কিন্তু এই সার্ভার Redis ব্যবহার করে না: সেশন ও সীমা PostgreSQL-এ".into());
    }
    if !matches!(var("TZ").as_str(), "" | "UTC" | "Etc/UTC") {
        soft.push("TZ মানা হয় না: পাতার তারিখ UTC-তে, ব্যবসার দিন BUSINESS_TIMEZONE-এ".into());
    }
    if production {
        if !set("TURNSTILE_SITE_KEY") || !set("TURNSTILE_SECRET_KEY") {
            soft.push("🔴 Turnstile: TURNSTILE_SITE_KEY ও TURNSTILE_SECRET_KEY দুটোই দিন। না থাকলে লগইন ও রেজিস্ট্রেশনে শুধু অঙ্কের প্রশ্ন থাকে".into());
        }
        if !set("ORIGIN_VERIFY_SECRET") {
            soft.push("🔴 ORIGIN_VERIFY_SECRET সেট নেই — Cloudflare এড়িয়ে সরাসরি সার্ভারে ঢোকা যায় (docs/CLOUDFLARE.md)".into());
        }
        if !set("METRICS_TOKEN") {
            soft.push("METRICS_TOKEN সেট করা নেই — Prometheus /metrics পড়তে পারবে না".into());
        }
    }
    (hard, soft)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_file() {
        let got = pairs("# মন্তব্য\nA=1\nexport B = \"x # y\\nz\" # w\nC='a b'\nD=ab # নোট\nE=\nভুল লাইন\nF=a=b#c");
        let want = [("A", "1"), ("B", "x # y\nz"), ("C", "a b"), ("D", "ab"), ("E", ""), ("F", "a=b#c")];
        assert_eq!(got, want.map(|(k, v)| (k.to_string(), v.to_string())));
    }
    #[test]
    fn checks() {
        let of = |list: &'static [(&'static str, &'static str)]| move |k: &str| list.iter().find(|p| p.0 == k).map_or(String::new(), |p| p.1.to_string());
        const LONG: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        assert_eq!(check(false, &of(&[("DATABASE_URL", "postgres://x")])).0.len(), 0);
        assert_eq!(check(true, &of(&[("DATABASE_URL", "mysql://x")])).0.len(), 5);
        let good = check(true, &of(&[("DATABASE_URL", "postgres://x"), ("SESSION_SECRET", LONG), ("SETTINGS_ENCRYPTION_KEY", "a0123456789abcdef0123456789abcdef"), ("BACKUP_ENCRYPTION_KEY", LONG), ("PUBLIC_APP_URL", "https://x")]));
        assert!(good.0.is_empty() && good.1.len() == 3, "{good:?}");
    }
}
