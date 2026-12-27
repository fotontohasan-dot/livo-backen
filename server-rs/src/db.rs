//! PostgreSQL সংযোগ, db.js-এর TLS নিয়মে। শুধু পড়া আর সেশনের মেয়াদ বাড়ানো হয়; সংযোগ না পেলে অনুরোধ Node-এ যায়।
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

/// কেন Rust নিজে ডাটাবেস পড়বে না; None = পড়বে। এসব ক্ষেত্রে সব অনুরোধ আগের মতো Node-এ যায়।
fn why_not() -> Option<&'static str> {
    let set = |k: &str| !var(k).is_empty();
    if var("RUST_READS").eq_ignore_ascii_case("false") {
        return Some("RUST_READS=false");
    }
    if !set("DATABASE_URL") {
        return Some("DATABASE_URL নেই");
    }
    let redis = !var("REDIS_ENABLED").eq_ignore_ascii_case("false") && set("REDIS_URL") && var("SESSION_STORE_TYPE") != "postgres";
    if redis || var("SESSION_STORE_TYPE") == "redis" {
        return Some("সেশন Redis-এ");
    }
    // TIMESTAMP কলাম Node নিজের টাইমজোনে পড়ে
    if !matches!(var("TZ").as_str(), "" | "UTC" | "Etc/UTC") {
        return Some("TZ UTC নয়");
    }
    None
}

/// শুধু staging ও ডেভেলপমেন্টে (db.js resolveSslConfig-এর মতো)
#[derive(Debug)]
struct NoVerify(Arc<rustls::crypto::CryptoProvider>);
impl ServerCertVerifier for NoVerify {
    fn verify_server_cert(&self, _: &CertificateDer<'_>, _: &[CertificateDer<'_>], _: &ServerName<'_>, _: &[u8], _: UnixTime) -> Result<ServerCertVerified, rustls::Error> {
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
        return Ok(Some(builder.dangerous().with_custom_certificate_verifier(Arc::new(NoVerify(provider))).with_no_client_auth()));
    }
    let mut roots = RootCertStore::empty();
    if ca.is_empty() {
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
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

pub struct Db(Pool, /** সবসময় job */ bool);

impl Db {
    pub fn from_env() -> Result<Db, String> {
        Db::with(config()?, 10, 3000, "")
    }
    /// নিয়মিত কাজের আলাদা দুই সংযোগ, যাতে বড় টেবিল পরিষ্কারে অনুরোধ আটকে না থাকে
    pub fn for_jobs() -> Result<Db, String> {
        Db::with(config()?, 3, 300_000, " -c app.scope=job")
    }
    /// সীমিত ইউজার চালু থাকলে মালিকের এক সংযোগ: শুধু খালি সাইটে ব্যাকআপ ফেরাতে (vault.rs)
    pub fn for_owner() -> Option<Result<Db, String>> {
        let url = var("MIGRATION_DATABASE_URL");
        (!url.is_empty() && url != var("DATABASE_URL")).then(|| Db::with(url.parse().map_err(|_| "MIGRATION_DATABASE_URL পড়া যায়নি".to_string())?, 1, 300_000, " -c app.scope=backup"))
    }
    fn with(mut pg: tokio_postgres::Config, size: usize, longest_ms: u32, more: &str) -> Result<Db, String> {
        if let Some(reason) = why_not() {
            return Err(reason.into());
        }
        pg.connect_timeout(Duration::from_secs(3)).application_name("livo_server").options(format!("-c statement_timeout={longest_ms} -c default_transaction_read_only=off{more}"));
        let recycle = ManagerConfig { recycling_method: RecyclingMethod::Fast };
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
        let wait = Some(Duration::from_secs(5));
        let pool = Pool::builder(manager)
            .max_size(size)
            .timeouts(Timeouts { wait, create: Some(Duration::from_secs(3)), recycle: wait })
            .runtime(Runtime::Tokio1)
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Db(pool, !more.is_empty()))
    }

    /// None = এখন সংযোগ নেই (Node মেটাবে)
    /// (মোট সংযোগ, অলস, অপেক্ষায়)
    pub fn crowd(&self) -> (usize, usize, usize) {
        let s = self.0.status();
        (s.size, s.available, s.waiting)
    }
    pub async fn get(&self) -> Option<Object> {
        let db = self.0.get().await.map_err(|e| eprintln!("[reads] ডাটাবেস: {e}")).ok()?;
        if *GUARDED && !self.1 {
            // আগের অনুরোধের পরিচয় মুছে এবারেরটা; অনুরোধের বাইরে হলে পেছনের কাজ
            let w = WHOSE.try_with(|w| w.borrow().clone()).unwrap_or(Whose { scope: "job", ..Whose::default() });
            if say(&db, &w).await.is_none() {
                drop(Object::take(db));
                return None;
            }
        }
        Some(db)
    }
}

/// ব্যর্থ হলে লগে লিখে None: অনুরোধ Node মেটায়, কিন্তু কারণটা চাপা পড়ে না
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
