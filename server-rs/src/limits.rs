//! অনুরোধের সীমা (middleware/rateLimitPolicy.js, gateway.js)। গোনা এই প্রসেসে।
//! সীমা পেরোলে turned.rs ৪২৯ উত্তর দেয়।
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub struct Limit {
    pub max: u32,
    pub window: Duration,
}
pub const USER: Limit = Limit { max: 600, window: Duration::from_secs(900) };
pub const GUEST: Limit = Limit { max: 3000, window: Duration::from_secs(900) };
/// routes/admin.js adminActionLimiter; গোনা ডাটাবেসে, ঠিকানা ধরে
pub const ADMIN: Limit = Limit { max: 150, window: Duration::from_secs(900) };
pub const API: Limit = Limit { max: 60, window: Duration::from_secs(60) };
/// routes/profile.js rewardBadgesLimiter: লাল সংখ্যা ও মোডালের অবস্থা মিলে
pub const REWARDS: Limit = Limit { max: 30, window: Duration::from_secs(60) };
/// routes/profile.js ও routes/coins.js claimLimiter
pub const CLAIMS: Limit = Limit { max: 10, window: Duration::from_secs(60) };
/// routes/matches.js betLimiter ও routes/accumulator.js accaLimiter
pub const BETS: Limit = Limit { max: 60, window: Duration::from_secs(60) };
/// routes/profile.js profileModalLimiter
pub const MODALS: Limit = Limit { max: 120, window: Duration::from_secs(60) };
/// routes/walletCallback.js limiter, ওয়ালেট ও ঠিকানা ধরে
pub const WALLET: Limit = Limit { max: 120, window: Duration::from_secs(60) };
const MAX_KEYS: usize = 60_000;

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Who {
    User(i32),
    Ip(IpAddr),
}
impl Who {
    /// IPv6-তে একই /56 এক ধরা হয় (express-rate-limit ipKeyGenerator)
    pub fn ip(ip: IpAddr) -> Who {
        Who::Ip(match ip {
            IpAddr::V6(v) => IpAddr::V6((u128::from(v) & !(u128::MAX >> 56)).into()),
            v4 => v4,
        })
    }
}

type Once = ((usize, Who), Result<(u32, u64), u64>, (u32, Duration));
tokio::task_local! {
    static ONCE: std::cell::RefCell<Vec<Once>>;
}
/// একটা অনুরোধের পুরোটা এর ভেতরে চলে
pub async fn request<T>(work: impl std::future::Future<Output = T>) -> T {
    ONCE.scope(std::cell::RefCell::default(), work).await
}

/// এই অনুরোধে একই সীমা আগেই গোনা হয়ে থাকলে তার ফল; নইলে কাজ আর পাহারা দুই জায়গায় দুরকম গুনত
pub fn counted(who: &Who, limit: &Limit) -> Option<Result<(u32, u64), u64>> {
    ONCE.try_with(|o| o.borrow().iter().find(|x| x.0 .1 == *who && x.2 == (limit.max, limit.window)).map(|x| x.1)).ok()?
}

/// ডাটাবেসে গোনা, এক ধাপে বাড়ে আর মোট ফেরে: কয়েকটা সার্ভার একসাথে চললেও সীমার একটাও বেশি যায় না।
/// টাকা নড়ে এমন কাজের জন্য। name = turned.rs-এ একই সীমার পুরো চাবি, শেষের নম্বর ছাড়া (assets/routes.json)
pub async fn exact(db: &tokio_postgres::Client, name: &'static str, user: i32, limit: &Limit) -> Option<Result<(u32, u64), u64>> {
    let me = (name.as_ptr() as usize, Who::User(user));
    if let Ok(Some(was)) = ONCE.try_with(|o| o.borrow().iter().find(|x| x.0 == me).map(|x| x.1)) {
        return Some(was);
    }
    let t = crate::accounts::Tally::within(db, vec![format!("{name}{user}")], limit.window.as_secs() as i32).await?;
    let (hits, reset) = *t.hits.first()?;
    let hits = hits.max(0) as u32;
    let out = if hits <= limit.max { Ok((limit.max - hits, reset)) } else { Err(reset) };
    ONCE.try_with(|o| o.borrow_mut().push((me, out, (limit.max, limit.window)))).ok();
    Some(out)
}

#[derive(Default)]
pub struct Counter(Mutex<HashMap<Who, (u32, Instant, u32)>>);

impl Counter {
    /// (বাকি, রিসেট হতে সেকেন্ড); None = সীমা শেষ
    pub fn hit(&self, who: Who, limit: &Limit) -> Option<(u32, u64)> {
        self.count(who, limit)?.ok()
    }
    /// Err = সীমা শেষ, এত সেকেন্ড পরে আবার; None = গোনা গেল না
    pub fn count(&self, who: Who, limit: &Limit) -> Option<Result<(u32, u64), u64>> {
        // একই অনুরোধ দুই ধাপে দেখা হলেও একবারই গোনা
        let me = (std::ptr::from_ref(self) as usize, who.clone());
        if let Ok(Some(was)) = ONCE.try_with(|o| o.borrow().iter().find(|x| x.0 == me).map(|x| x.1)) {
            return Some(was);
        }
        let out = self.add(who, limit)?;
        ONCE.try_with(|o| o.borrow_mut().push((me, out, (limit.max, limit.window)))).ok();
        Some(out)
    }
    fn add(&self, who: Who, limit: &Limit) -> Option<Result<(u32, u64), u64>> {
        let now = Instant::now();
        let mut m = self.0.lock().ok()?;
        if m.len() >= MAX_KEYS {
            m.retain(|_, v| v.1 > now);
            // অসংখ্য ঠিকানা থেকে একসাথে এলে নতুন কেউ আটকাবে না: কম অনুরোধের ঠিকানা ভুলে যাওয়া হয়, বেশি করা ঠিকানা ও ইউজার থাকে
            for few in [2, 20, u32::MAX] {
                if m.len() < MAX_KEYS / 2 {
                    break;
                }
                m.retain(|who, v| v.0 > few || few < u32::MAX && matches!(who, Who::User(_)));
            }
        }
        let e = m.entry(who).or_insert((0, now + limit.window, 0));
        if e.1 <= now {
            *e = (0, now + limit.window, 0);
        }
        e.0 = e.0.saturating_add(1);
        let reset = (e.1 - now).as_secs_f64().ceil() as u64;
        Some(if e.0 <= limit.max { Ok((limit.max - e.0, reset)) } else { Err(reset) })
    }
}

/// এর কম অনুরোধ যাদের তাদের হিসাব ডাটাবেসে যায় না
const WORTH: u32 = 60;
impl Who {
    fn name(&self) -> String {
        match self {
            Who::User(id) => format!("rl:all:u:{id}"),
            Who::Ip(ip) => format!("rl:all:ip:{ip}"),
        }
    }
    fn named(s: &str) -> Option<Who> {
        let s = s.strip_prefix("rl:all:")?;
        s.strip_prefix("u:").and_then(|v| v.parse().ok()).map(Who::User).or_else(|| s.strip_prefix("ip:").and_then(|v| v.parse().ok()).map(Who::Ip))
    }
}
impl Counter {
    /// আগেরবারের পরে যা বেড়েছে: (কে, বাড়তি, মোট, আর কত সেকেন্ড)
    fn news(&self) -> Vec<(Who, i32, u32, i32)> {
        let now = Instant::now();
        let Ok(m) = self.0.lock() else { return Vec::new() };
        let grown = |(w, v): (&Who, &(u32, Instant, u32))| (v.0 >= WORTH && v.0 > v.2 && v.1 > now).then(|| (w.clone(), (v.0 - v.2) as i32, v.0, (v.1 - now).as_secs() as i32 + 1));
        m.iter().filter_map(grown).take(2000).collect()
    }
    /// ডাটাবেসের মোট সংখ্যা মেনে নেওয়া; sent = পাঠানোর সময় এখানকার মোট
    fn learn(&self, who: Who, total: u32, left: u64, sent: u32) {
        let Ok(mut m) = self.0.lock() else { return };
        let e = m.entry(who).or_insert((0, Instant::now(), 0));
        *e = (total.saturating_add(e.0.saturating_sub(sent)), Instant::now() + Duration::from_secs(left), total);
    }
    /// সার্ভার আবার চালু হলে বা কয়েকটা চললেও সীমা একটাই থাকে: বাড়তিটুকু ডাটাবেসে যোগ হয়, মোটটা ফেরে
    async fn share(&self, pool: &crate::db::Db) -> Option<()> {
        use crate::db::Noted;
        let news = self.news();
        if news.is_empty() {
            return Some(());
        }
        let keys: Vec<String> = news.iter().map(|n| n.0.name()).collect();
        let (more, left): (Vec<i32>, Vec<i32>) = news.iter().map(|n| (n.1, n.3)).unzip();
        let db = pool.get().await?;
        let back = db
            .query(
                "INSERT INTO rate_limits AS l (key, hits, reset_at) SELECT k, n, NOW() + s * INTERVAL '1 second' FROM unnest($1::text[], $2::int[], $3::int[]) AS t(k, n, s) ORDER BY k
                 ON CONFLICT (key) DO UPDATE SET hits = CASE WHEN l.reset_at <= NOW() THEN EXCLUDED.hits ELSE l.hits + EXCLUDED.hits END, reset_at = CASE WHEN l.reset_at <= NOW() THEN EXCLUDED.reset_at ELSE l.reset_at END
                 RETURNING key::text, hits::int, GREATEST(1, CEIL(EXTRACT(EPOCH FROM (reset_at - NOW()))))::int",
                &[&keys, &more, &left],
            )
            .await
            .noted()?;
        let sent: HashMap<String, u32> = news.into_iter().map(|n| (n.0.name(), n.2)).collect();
        for r in back {
            let key: String = r.try_get(0).noted()?;
            if let (Some(who), Some(sent)) = (Who::named(&key), sent.get(&key)) {
                self.learn(who, r.try_get::<_, i32>(1).noted()?.max(0) as u32, r.try_get::<_, i32>(2).noted()?.max(1) as u64, *sent);
            }
        }
        Some(())
    }
    /// চালুর সময় আগের হিসাব ফেরানো
    pub async fn recall(&self, pool: &crate::db::Db) -> Option<()> {
        use crate::db::Noted;
        let db = pool.get().await?;
        for r in db.query("SELECT key::text, hits::int, GREATEST(1, CEIL(EXTRACT(EPOCH FROM (reset_at - NOW()))))::int FROM rate_limits WHERE key LIKE 'rl:all:%' AND reset_at > NOW() ORDER BY hits DESC LIMIT 5000", &[]).await.noted()? {
            if let Some(who) = Who::named(&r.try_get::<_, String>(0).noted()?) {
                self.learn(who, r.try_get::<_, i32>(1).noted()?.max(0) as u32, r.try_get::<_, i32>(2).noted()?.max(1) as u64, 0);
            }
        }
        Some(())
    }
    /// থামতে বলা পর্যন্ত ২০ সেকেন্ড পরপর, আর থামার আগে একবার
    pub async fn keep(&self, pool: &crate::db::Db, mut stop: tokio::sync::watch::Receiver<bool>) {
        loop {
            let over = tokio::select! { _ = tokio::time::sleep(Duration::from_secs(20)) => false, _ = stop.wait_for(|s| *s) => true };
            let _ = tokio::time::timeout(Duration::from_secs(5), self.share(pool)).await;
            if over {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_and_resets() {
        let c = Counter::default();
        let two = Limit { max: 2, window: Duration::from_millis(40) };
        assert_eq!([c.hit(Who::User(1), &two).map(|x| x.0), c.hit(Who::User(1), &two).map(|x| x.0), c.hit(Who::User(1), &two).map(|x| x.0)], [Some(1), Some(0), None]);
        assert!(c.hit(Who::User(2), &two).is_some());
        std::thread::sleep(Duration::from_millis(60));
        assert!(c.hit(Who::User(1), &two).is_some());
        // খাতা ভরে গেলেও নতুন ঠিকানা ঢোকে, আর সীমা পেরোনো ঠিকানা ছাড় পায় না
        for w in [Who::User(7), Who::ip("10.1.2.3".parse().unwrap()), Who::ip("2001:db8:5::1".parse().unwrap())] {
            assert!(Who::named(&w.name()) == Some(w));
        }
        // অন্য সার্ভারের ৫০০ যোগ হয়ে ফিরলে মোট সীমা পেরোয়
        let shared = Counter::default();
        for _ in 0..WORTH {
            shared.hit(Who::User(3), &USER);
        }
        assert_eq!(shared.news().iter().map(|n| (n.1, n.2)).collect::<Vec<_>>(), [(60, 60)]);
        shared.hit(Who::User(3), &USER);
        shared.learn(Who::User(3), 599, 300, 60);
        assert_eq!(shared.news().len(), 1);
        assert!(shared.hit(Who::User(3), &USER).is_none());
        let (c, few) = (Counter::default(), Limit { max: 30, window: Duration::from_secs(900) });
        let ip = |n: u32| Who::Ip(IpAddr::V4((0x0a00_0000 + n).into()));
        for _ in 0..40 {
            c.hit(ip(u32::MAX >> 8), &few);
        }
        for n in 0..(MAX_KEYS as u32 * 2) {
            assert!(c.hit(ip(n), &few).is_some());
        }
        assert!(c.hit(ip(u32::MAX >> 8), &few).is_none());
        assert!(c.0.lock().unwrap().len() <= MAX_KEYS);
        assert!(Who::ip("2001:db8:0:1::1".parse().unwrap()) == Who::ip("2001:db8:0:ff::9".parse().unwrap()));
        assert!(Who::ip("2001:db8:0:1::1".parse().unwrap()) != Who::ip("2001:db8:1::1".parse().unwrap()));
    }
}
