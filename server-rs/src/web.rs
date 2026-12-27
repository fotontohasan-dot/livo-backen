//! বাইরের সেবায় HTTPS অনুরোধ: একবারই, সময় ও আকারের সীমাসহ। সার্টিফিকেট সবসময় যাচাই হয়।
use http_body_util::{BodyExt, Limited};
use hyper::Request;
use hyper_util::rt::TokioIo;
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, RootCertStore};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use crate::full;

static TLS: LazyLock<Option<Arc<ClientConfig>>> = LazyLock::new(|| {
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let c = ClientConfig::builder_with_provider(provider).with_safe_default_protocol_versions().ok()?;
    Some(Arc::new(c.with_root_certificates(roots).with_no_client_auth()))
});

pub struct Ask<'a> {
    pub host: &'a str,
    pub path: &'a str,
    /// (ধরন, লেখা); না থাকলে GET
    pub body: Option<(&'static str, String)>,
    pub wait: Duration,
    /// শুধু ডেভেলপমেন্টের পরীক্ষায়: নিজের কম্পিউটারের নকল সেবার পোর্ট
    pub fake: Option<u16>,
}
/// পরীক্ষার নকল পোর্ট; ডেভেলপমেন্ট ছাড়া সবসময় None
pub fn fake(name: &str) -> Option<u16> {
    (std::env::var("NODE_ENV").as_deref() == Ok("development")).then(|| std::env::var(name).ok()?.parse().ok())?
}

impl Ask<'_> {
    /// (অবস্থা, বডি)। ভুলের লেখায় ঠিকানা থাকে না: তাতে টোকেন থাকতে পারে
    pub async fn send(self) -> Result<(u16, Vec<u8>), String> {
        let wait = self.wait;
        tokio::time::timeout(wait, self.go()).await.unwrap_or_else(|_| Err("সময়মতো সাড়া দেয়নি".into()))
    }
    async fn go(self) -> Result<(u16, Vec<u8>), String> {
        let text = |e: &dyn std::fmt::Display| e.to_string();
        if let Some(port) = self.fake {
            let tcp = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.map_err(|e| text(&e))?;
            return self.talk(tcp).await;
        }
        let tcp = tokio::net::TcpStream::connect((self.host, 443)).await.map_err(|e| text(&e))?;
        let name = ServerName::try_from(self.host.to_string()).map_err(|e| text(&e))?;
        let tls = TLS.clone().ok_or("TLS")?;
        let tls = tokio_rustls::TlsConnector::from(tls).connect(name, tcp).await.map_err(|e| text(&e))?;
        self.talk(tls).await
    }
    async fn talk(self, io: impl tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static) -> Result<(u16, Vec<u8>), String> {
        let (mut send, line) = hyper::client::conn::http1::handshake(TokioIo::new(io)).await.map_err(|e| e.to_string())?;
        tokio::spawn(line);
        let mut req = Request::builder().method(if self.body.is_some() { "POST" } else { "GET" }).uri(self.path).header("host", self.host).header("accept", "application/json").header("user-agent", "livo");
        if let Some((kind, _)) = &self.body {
            req = req.header("content-type", *kind);
        }
        let req = req.body(full(self.body.map(|b| b.1).unwrap_or_default())).map_err(|_| "ঠিকানা".to_string())?;
        let res = send.send_request(req).await.map_err(|e| e.to_string())?;
        let status = res.status().as_u16();
        let body = Limited::new(res.into_body(), 1024 * 1024).collect().await.map_err(|e| e.to_string())?.to_bytes();
        Ok((status, body.to_vec()))
    }
}
