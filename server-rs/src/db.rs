//! PostgreSQL সংযোগ, db.js-এর TLS নিয়মে। TIMESTAMP কলাম সবসময় UTC।
use deadpool_postgres::{Manager, ManagerConfig, Object, Pool, RecyclingMethod, Runtime, Timeouts};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{pem::PemObject, CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, RootCertStore, SignatureScheme};
use std::env;
use std::sync::Arc;
use std::time::Duration;
use tokio_postgres::config::SslMode;
use tokio_postgres::NoTls;
use tokio_postgres_rustls::MakeRustlsConnect;

pub fn var(k: &str) -> String {
    env::var(k).unwrap_or_default().trim().to_string()
}
fn on(k: &str) -> bool {
    matches!(var(k).to_lowercase().as_str(), "true" | "1" | "on")
}

/// শুধু staging ও ডেভেলপমেন্টে (db.js resolveSslConfig-এর মতো)
/// যাচাই না করলেও দেখে রাখে, যাচাই চালু থাকলে সংযোগ হতো কি না; লগে একবার লেখে
#[derive(Debug)]
struct NoVerify(Arc<rustls::crypto::CryptoProvider>, Option<Arc<rustls::client::WebPkiServerVerifier>>);
static TOLD: std::sync::Once = std::sync::Once::new();
impl ServerCertVerifier for NoVerify {
    fn verify_server_cert(&self, cert: &CertificateDer<'_>, more: &[CertificateDer<'_>], name: &ServerName<'_>, ocsp: &[u8], now: UnixTime) -> Result<ServerCertVerified, rustls::Error> {
        TOLD.call_once(|| match self.1.as_ref().map(|v| v.verify_server_cert(cert, more, name, ocsp, now)) {
            Some(Ok(_)) => println!("⚠️ ডাটাবেসের সার্টিফিকেট যাচাই বন্ধ, কিন্তু সার্টিফিকেট আসল: যাচাই চালু করলেও সংযোগ হবে (docs/DATABASE_TLS.md)"),
            Some(Err(e)) => println!("⚠️ ডাটাবেসের সার্টিফিকেট যাচাই বন্ধ, আর চালু করলে এখন সংযোগ হবে না: {e}"),
            None => {}
        });
        Ok(ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(m, c, d, &self.0.signature_verification_algorithms)
    }
    fn verify_tls13_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(m, c, d, &self.0.signature_verification_algorithms)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}

fn public_roots() -> RootCertStore {
    RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() }
}

/// None = TLS ছাড়া
pub fn tls() -> Result<Option<ClientConfig>, String> {
    if matches!(var("DATABASE_SSL").to_lowercase().as_str(), "false" | "0" | "off") || var("NODE_ENV") == "test" {
        return Ok(None);
    }
    #[allow(deprecated)] // ডাটাবেস সংযোগে post-quantum লাগে না; aws-lc আনলে Alpine বিল্ডে cmake লাগত
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let builder = ClientConfig::builder_with_provider(provider.clone()).with_safe_default_protocol_versions().map_err(|e| e.to_string())?;
    let production = var("NODE_ENV") == "production";
    let staging = var("APP_ENV").eq_ignore_ascii_case("staging") || var("NODE_ENV").eq_ignore_ascii_case("staging");
    let ca = var("DATABASE_CA_CERT");
    if production && !staging && on("DATABASE_SSL_INSECURE") {
        return Err("DATABASE_SSL_INSECURE প্রোডাকশনে চলে না".into());
    }
    let insecure = (production && on("DATABASE_SSL_INSECURE")) || (ca.is_empty() && (staging || !production));
    if insecure {
        return Ok(Some(builder.dangerous().with_custom_certificate_verifier(Arc::new(NoVerify(provider.clone(), rustls::client::WebPkiServerVerifier::builder_with_provider(Arc::new(public_roots()), provider).build().ok()))).with_no_client_auth()));
    }
    let mut roots = RootCertStore::empty();
    if ca.is_empty() {
        roots = public_roots();
    } else {
        for cert in CertificateDer::pem_slice_iter(ca.as_bytes()) {
            roots.add(cert.map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        }
    }
    Ok(Some(builder.with_root_certificates(roots).with_no_client_auth()))
}

/// সীমিত ইউজার থাকলে schema.rs আগেই তার ঠিকানা এখানে বসিয়েছে; মালিক ইউজারে অনুরোধ কখনো চলে না।
fn config() -> Result<tokio_postgres::Config, String> {
    var("DATABASE_URL").parse().map_err(|_| "DATABASE_URL পড়া যায়নি".to_string())
}

/// সারি-ভিত্তিক সুরক্ষা (RLS_TABLES, services/dbContext.js): এই অনুরোধ কার হয়ে চলছে। ডাটাবেস এটা দেখে ঠিক করে কোন সারি আসবে।
#[derive(Clone, Default)]
pub struct Whose {
    user: String,
    agent: String,
    scope: &'static str,
    missed: bool,
}
/// এই অনুরোধে কখনো সংযোগ পাওয়া যায়নি
pub fn missed() -> bool {
    WHOSE.try_with(|w| w.borrow().missed).unwrap_or(false)
}
fn miss() {
    WHOSE.try_with(|w| w.borrow_mut().missed = true).ok();
}
tokio::task_local! {
    static WHOSE: std::cell::RefCell<Whose>;
}
/// সীমিত ইউজার আর RLS_TABLES দুটোই থাকলে তবেই; নইলে বাড়তি কোয়েরি চলে না
static GUARDED: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
    let user = |u: String| u.parse::<tokio_postgres::Config>().ok().and_then(|c| c.get_user().map(String::from));
    let owner = var("MIGRATION_DATABASE_URL");
    !var("RLS_TABLES").is_empty() && !owner.is_empty() && user(owner) != user(var("DATABASE_URL"))
});
const SAY: &str = "SELECT set_config('app.user_id', $1, false), set_config('app.agent_id', $2, false), set_config('app.scope', $3, false)";

/// একটা অনুরোধের পুরোটা এর ভেতরে চলে। শুরুতে কেউ নয়: সেশন পড়লে ইউজার, অনুমতি দেখলে staff, আর ঠিকানা দেখে কিছু scope আগেই।
pub async fn request<T>(path: &str, work: impl std::future::Future<Output = T>) -> T {
    let scope = if path.starts_with("/wallet-callback") || path.starts_with("/provider/") || path.starts_with("/payment/sslcommerz/") {
        "callback"
    } else if ["/login", "/register", "/logout", "/forgot-password", "/reset-password", "/auth/", "/admin/login", "/p/"].iter().any(|p| path.starts_with(p)) {
        // এখানে নাম, টোকেন বা কোড দিয়ে মানুষটাকে খোঁজা হয়
        "job"
    } else {
        ""
    };
    WHOSE.scope(std::cell::RefCell::new(Whose { scope, ..Whose::default() }), work).await
}
async fn say(db: &tokio_postgres::Client, w: &Whose) -> Option<()> {
    db.execute(SAY, &[&w.user, &w.agent, &w.scope]).await.noted().map(|_| ())
}
async fn change(db: &tokio_postgres::Client, f: impl FnOnce(&mut Whose)) -> Option<()> {
    let Some(w) = WHOSE.try_with(|w| { f(&mut w.borrow_mut()); w.borrow().clone() }).ok().filter(|_| *GUARDED) else { return Some(()) };
    say(db, &w).await
}
pub async fn of_user(db: &tokio_postgres::Client, id: i32) -> Option<()> {
    change(db, |w| w.user = id.to_string()).await
}
pub async fn of_agent(db: &tokio_postgres::Client, id: i64) -> Option<()> {
    change(db, |w| w.agent = id.to_string()).await
}
/// অ্যাডমিনের অনুমতি দেখার পরে
pub async fn of_staff(db: &tokio_postgres::Client) -> Option<()> {
    change(db, |w| w.scope = "staff").await
}
/// শুধু এই কাজটুকু অন্য scope-এ: সবার জন্য দেখানো হিসাব "public", একাধিক ইউজারের সারি মেলানো "job"
pub async fn within<T>(db: &tokio_postgres::Client, scope: &'static str, work: impl std::future::Future<Output = Option<T>>) -> Option<T> {
    let Some(was) = WHOSE.try_with(|w| w.borrow().clone()).ok().filter(|_| *GUARDED) else { return work.await };
    say(db, &Whose { scope, ..was.clone() }).await?;
    let out = work.await;
    say(db, &was).await?;
    out
}
/// ট্রানজ্যাকশনের এইটুকুতে অন্যের সারিও লাগে (একই TrxID আর কেউ দিয়েছে কি না); None দিলে আবার আগের মতো
pub async fn wide(tx: &impl tokio_postgres::GenericClient, scope: Option<&'static str>) -> Option<()> {
    if !*GUARDED {
        return Some(());
    }
    let scope = scope.unwrap_or_else(|| WHOSE.try_with(|w| w.borrow().scope).unwrap_or("job"));
    tx.execute("SELECT set_config('app.scope', $1, true)", &[&scope]).await.noted().map(|_| ())
}

/// সংযোগ হতে বা সাড়া দিতে সর্বোচ্চ এতক্ষণ
const ANSWER: Duration = Duration::from_secs(3);
pub struct Db(Pool, /** সবসময় job */ bool);

impl Db {
    pub fn from_env() -> Result<Db, String> {
        Db::with(config()?, 10, 3000, "")
    }
    /// টাকার কলব্যাকের নিজের সংযোগ: সাইটে যত চাপই থাক, পাতার লাইনে দাঁড়াতে হয় না
    pub fn for_money() -> Result<Db, String> {
        Db::with(config()?, 4, 3000, "")
    }
    /// নিয়মিত কাজের আলাদা কয়েকটা সংযোগ, যাতে বড় টেবিল পরিষ্কারে অনুরোধ আটকে না থাকে
    pub fn for_jobs() -> Result<Db, String> {
        Db::with(config()?, 6, 300_000, " -c app.scope=job")
    }
    /// সীমিত ইউজার চালু থাকলে মালিকের এক সংযোগ: শুধু খালি সাইটে ব্যাকআপ ফেরাতে (vault.rs)
    pub fn for_owner() -> Option<Result<Db, String>> {
        let url = var("MIGRATION_DATABASE_URL");
        (!url.is_empty() && url != var("DATABASE_URL")).then(|| Db::with(url.parse().map_err(|_| "MIGRATION_DATABASE_URL পড়া যায়নি".to_string())?, 1, 300_000, " -c app.scope=backup"))
    }
    fn with(mut pg: tokio_postgres::Config, size: usize, longest_ms: u32, more: &str) -> Result<Db, String> {
        pg.connect_timeout(Duration::from_secs(3)).application_name("livo_server").options(format!("-c statement_timeout={longest_ms} -c default_transaction_read_only=off{more}"));
        // পথের মাঝে সংযোগ মরে গেলে কার্নেল নিজে ধরে; নইলে চলতি কোয়েরি অনেকক্ষণ ঝুলে থাকত
        pg.keepalives_idle(Duration::from_secs(30)).keepalives_interval(Duration::from_secs(10)).keepalives_retries(3).tcp_user_timeout(Duration::from_secs(20));
        // সারি-সুরক্ষায় get() নিজেই প্রতিবার একটা কোয়েরি চালায়; বাকিগুলো নেওয়ার আগে দেখে নেয় সংযোগটা সাড়া দেয় কি না
        let job = !more.is_empty();
        let recycle = ManagerConfig { recycling_method: if *GUARDED && !job { RecyclingMethod::Fast } else { RecyclingMethod::Verified } };
        let manager = match tls()? {
            Some(cfg) => {
                pg.ssl_mode(SslMode::Require);
                Manager::from_config(pg, MakeRustlsConnect::new(cfg), recycle)
            }
            None => {
                pg.ssl_mode(SslMode::Disable);
                Manager::from_config(pg, NoTls, recycle)
            }
        };
        let wait = Some(Duration::from_secs(8));
        let pool = Pool::builder(manager)
            .max_size(size)
            .timeouts(Timeouts { wait, create: Some(ANSWER), recycle: Some(ANSWER) })
            .runtime(Runtime::Tokio1)
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Db(pool, job))
    }

    /// None = এখন সংযোগ নেই
    /// (মোট সংযোগ, অলস, অপেক্ষায়)
    pub fn crowd(&self) -> (usize, usize, usize) {
        let s = self.0.status();
        (s.size, s.available, s.waiting)
    }
    pub async fn get(&self) -> Option<Object> {
        let db = self.0.get().await.map_err(|e| {
            miss();
            eprintln!("[reads] ডাটাবেস: {e}");
        }).ok()?;
        if *GUARDED && !self.1 {
            // আগের অনুরোধের পরিচয় মুছে এবারেরটা; অনুরোধের বাইরে হলে পেছনের কাজ
            let w = WHOSE.try_with(|w| w.borrow().clone()).unwrap_or(Whose { scope: "job", ..Whose::default() });
            // সাড়া না দেওয়া সংযোগ ফেলে দেওয়া হয়, পরের অনুরোধ নতুন পায়
            if tokio::time::timeout(ANSWER, say(&db, &w)).await.ok().flatten().is_none() {
                drop(Object::take(db));
                miss();
                return None;
            }
        }
        Some(db)
    }
}

/// ব্যর্থ হলে লগে লিখে None, যাতে কারণটা চাপা না পড়ে
pub trait Noted<T> {
    fn noted(self) -> Option<T>;
}
impl<T> Noted<T> for Result<T, tokio_postgres::Error> {
    #[track_caller]
    fn noted(self) -> Option<T> {
        let at = std::panic::Location::caller();
        // as_db_error: শুধু বার্তা, ক্যোয়ারির মান নয়
        self.map_err(|e| eprintln!("[reads] {}:{} {}", at.file(), at.line(), e.as_db_error().map_or_else(|| e.to_string(), |d| d.message().to_string()))).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::FutureExt;

    /// টাকার কাজের মাঝখানে panic হলে কিছুই জমা হয় না, আর একই সংযোগে পরের কাজ পরিষ্কার শুরু হয়।
    ///   TEST_DATABASE_URL=… cargo test -- --ignored panic_mid_payment
    #[tokio::test]
    #[ignore = "ডাটাবেস লাগে; CI চালায়"]
    async fn panic_mid_payment() {
        let url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL");
        // একটাই সংযোগ, যাতে ভাঙা কাজের সংযোগটাই আবার আসে
        let db = Db::with(url.parse().unwrap(), 1, 3000, "").unwrap();
        let name = format!("panic_probe_{}", std::process::id());
        db.get().await.unwrap().batch_execute(&format!("CREATE TABLE {name} (id INT PRIMARY KEY, coins NUMERIC NOT NULL); CREATE TABLE {name}_log (amount NUMERIC); INSERT INTO {name} VALUES (1, 100)")).await.unwrap();
        for stop in 0..4 {
            let work = async {
                let mut c = db.get().await.unwrap();
                let tx = c.transaction().await.unwrap();
                tx.query_one(&format!("SELECT coins::text FROM {name} WHERE id = 1 FOR UPDATE"), &[]).await.unwrap();
                assert!(stop != 0, "ইচ্ছাকৃত");
                tx.execute(&format!("UPDATE {name} SET coins = coins - 40 WHERE id = 1"), &[]).await.unwrap();
                assert!(stop != 1, "ইচ্ছাকৃত");
                tx.execute(&format!("INSERT INTO {name}_log VALUES (-40)"), &[]).await.unwrap();
                assert!(stop != 2, "ইচ্ছাকৃত");
                tx.commit().await.unwrap();
            };
            assert_eq!(std::panic::AssertUnwindSafe(work).catch_unwind().await.is_err(), stop < 3);
            let c = db.get().await.unwrap();
            let r = c.query_one(&format!("SELECT coins::text, (SELECT COUNT(*) FROM {name}_log)::int, txid_current_if_assigned() IS NULL FROM {name}"), &[]).await.unwrap();
            let want = if stop < 3 { ("100", 0) } else { ("60", 1) };
            assert_eq!((r.get::<_, &str>(0), r.get::<_, i32>(1), r.get::<_, bool>(2)), (want.0, want.1, true), "{stop}");
        }
        db.get().await.unwrap().batch_execute(&format!("DROP TABLE {name}, {name}_log")).await.unwrap();
    }
}
