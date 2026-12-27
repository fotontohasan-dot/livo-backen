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

fn var(k: &str) -> String {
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
    // সারি-ভিত্তিক সুরক্ষায় কার সারি তা প্রতি কোয়েরির আগে Node বসায় (services/rowSecurity.js); পাশ কাটানো যাবে না
    if set("RLS_TABLES") {
        return Some("RLS_TABLES চালু");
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
fn tls() -> Result<Option<ClientConfig>, String> {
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

/// সীমিত ডাটাবেস ইউজার (services/appRole.js): role Node বুটে বানায়, Rust-ও তাতেই ঢোকে, মালিক ইউজারে কখনো নয়।
/// তৈরির আগে সংযোগ হয় না, তখন Node মেটায়।
fn config() -> Result<tokio_postgres::Config, String> {
    let read = |url: String| url.parse::<tokio_postgres::Config>().map_err(|_| "DATABASE_URL পড়া যায়নি".to_string());
    let password = var("APP_DB_PASSWORD");
    if password.is_empty() {
        return read(var("DATABASE_URL"));
    }
    let owner = Some(var("MIGRATION_DATABASE_URL")).filter(|v| !v.is_empty()).unwrap_or_else(|| var("DATABASE_URL"));
    let role = Some(var("APP_DB_USER")).filter(|v| !v.is_empty()).unwrap_or_else(|| "livo_app".into());
    let mut pg = read(owner)?;
    let named = role.len() <= 58 && role.starts_with(|c: char| c.is_ascii_lowercase() || c == '_') && role.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if !(32..=128).contains(&password.len()) || !password.bytes().all(|b| b.is_ascii_alphanumeric()) || !named || pg.get_user().is_none_or(|u| u == role) {
        return Err("APP_DB_PASSWORD বা APP_DB_USER-এর ধরন ঠিক নয়".into());
    }
    pg.user(&role).password(&password);
    Ok(pg)
}

pub struct Db(Pool);

impl Db {
    pub fn from_env() -> Result<Db, String> {
        Db::with(4, 3000)
    }
    /// নিয়মিত কাজের আলাদা দুই সংযোগ, যাতে বড় টেবিল পরিষ্কারে অনুরোধ আটকে না থাকে
    pub fn for_jobs() -> Result<Db, String> {
        Db::with(3, 300_000)
    }
    fn with(size: usize, longest_ms: u32) -> Result<Db, String> {
        if let Some(reason) = why_not() {
            return Err(reason.into());
        }
        let mut pg = config()?;
        pg.connect_timeout(Duration::from_secs(3)).application_name("livo_server").options(format!("-c statement_timeout={longest_ms} -c default_transaction_read_only=off"));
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
        let wait = Some(Duration::from_secs(1));
        let pool = Pool::builder(manager)
            .max_size(size)
            .timeouts(Timeouts { wait, create: Some(Duration::from_secs(3)), recycle: wait })
            .runtime(Runtime::Tokio1)
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Db(pool))
    }

    /// None = এখন সংযোগ নেই (Node মেটাবে)
    pub async fn get(&self) -> Option<Object> {
        self.0.get().await.map_err(|e| eprintln!("[reads] ডাটাবেস: {e}")).ok()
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
