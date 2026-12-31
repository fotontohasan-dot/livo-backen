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

#[derive(Default)]
pub struct Counter(Mutex<HashMap<Who, (u32, Instant)>>);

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
        let e = m.entry(who).or_insert((0, now + limit.window));
        if e.1 <= now {
            *e = (0, now + limit.window);
        }
        e.0 = e.0.saturating_add(1);
        let reset = (e.1 - now).as_secs_f64().ceil() as u64;
        Some(if e.0 <= limit.max { Ok((limit.max - e.0, reset)) } else { Err(reset) })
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
