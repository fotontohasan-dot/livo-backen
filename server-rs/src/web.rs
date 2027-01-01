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
    #[cfg(test)]
    if let Some((_, ca)) = OUTSIDER.get() {
        roots.add(ca.clone()).ok()?;
    }
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let c = ClientConfig::builder_with_provider(provider).with_safe_default_protocol_versions().ok()?;
    Some(Arc::new(c.with_root_certificates(roots).with_no_client_auth()))
});

/// শুধু টেস্টে: "bahir.test" নামের একটা বাইরের সার্ভার, তার আসল ঠিকানা ও certificate-এর CA
#[cfg(test)]
pub static OUTSIDER: std::sync::OnceLock<(std::net::SocketAddr, rustls::pki_types::CertificateDer<'static>)> = std::sync::OnceLock::new();

pub struct Ask<'a> {
    pub host: &'a str,
    pub path: &'a str,
    /// (ধরন, লেখা); না থাকলে GET
    pub body: Option<(&'static str, String)>,
    pub wait: Duration,
    /// শুধু ডেভেলপমেন্টের পরীক্ষায়: নিজের কম্পিউটারের নকল সেবার পোর্ট
    pub fake: Option<u16>,
}
/// নিজের সার্ভার বা নেটওয়ার্কের ঠিকানা (localhost, ভেতরের IP, ক্লাউডের metadata), IPv6-এর মোড়কে থাকলেও
pub fn inner(ip: std::net::IpAddr) -> bool {
    use std::net::{IpAddr, Ipv4Addr};
    match ip.to_canonical() {
        IpAddr::V4(v) => {
            let [a, b, c, _] = v.octets();
            v.is_private() || v.is_loopback() || v.is_link_local() || a == 0 || (a == 100 && (64..=127).contains(&b)) || (a == 192 && b == 0 && c == 0) || (a == 198 && (b == 18 || b == 19)) || a >= 224
        }
        IpAddr::V6(v) => {
            let s = v.segments();
            let v4 = |hi: u16, lo: u16| inner(Ipv4Addr::from((u32::from(hi) << 16) | u32::from(lo)).into());
            v.is_unspecified() || v.is_loopback() || v.is_multicast() || (s[0] & 0xffc0) == 0xfe80 || (s[0] & 0xfe00) == 0xfc00 || (s[..2] == [0x64, 0xff9b] && v4(s[6], s[7])) || (s[0] == 0x2002 && v4(s[1], s[2])) || (s[..6] == [0; 6] && v4(s[6], s[7]))
        }
    }
}
/// নামটা যেসব ঠিকানায় যায়; একটাও ভেতরের হলে কোনোটাই নয়। যা ফেরত আসে সংযোগ সেটাতেই করতে হবে, নইলে মাঝে নাম বদলে দেওয়া যায়
pub async fn outside(host: &str, port: u16) -> Result<Vec<std::net::SocketAddr>, String> {
    let host = host.trim_start_matches('[').trim_end_matches(']');
    #[cfg(test)]
    if let Some((at, _)) = OUTSIDER.get().filter(|_| host == "bahir.test") {
        return Ok(vec![*at]);
    }
    let all: Vec<_> = tokio::net::lookup_host((host, port)).await.map_err(|e| e.to_string())?.collect();
    if all.is_empty() || all.iter().any(|a| inner(a.ip())) {
        return Err("blocked address".into());
    }
    Ok(all)
}
/// পরীক্ষার নকল প্রোভাইডার এই মেশিনেই থাকে; প্রোডাকশনে কখনো নয়
fn at_home() -> bool {
    std::env::var("NODE_ENV").as_deref() == Ok("development")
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

/// ভাঙা ঠিকানা
pub struct Url<'a> {
    pub tls: bool,
    pub host: &'a str,
    pub port: u16,
    /// নাম:পাসওয়ার্ড, যেমন লেখা
    pub login: Option<&'a str>,
    /// পথ আর প্রশ্ন; অন্তত "/"
    pub path: String,
}
impl<'a> Url<'a> {
    pub fn read(url: &'a str) -> Option<Url<'a>> {
        let (scheme, rest) = url.split_once("://")?;
        let tls = match scheme {
            "https" => true,
            "http" => false,
            _ => return None,
        };
        let cut = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (front, path) = rest.split_at(cut);
        let path = path.split('#').next().unwrap_or("");
        let (login, place) = front.rsplit_once('@').map_or((None, front), |(l, p)| (Some(l), p));
        let (host, port) = match place.rsplit_once(':') {
            Some((h, p)) => (h, p.parse().ok()?),
            None => (place, if tls { 443 } else { 80 }),
        };
        let good = !host.is_empty() && host.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b));
        good.then(|| Url { tls, host, port, login, path: if path.starts_with('/') { path.into() } else { format!("/{path}") } })
    }
    fn place(&self) -> String {
        if self.port == if self.tls { 443 } else { 80 } { self.host.into() } else { format!("{}:{}", self.host, self.port) }
    }
}

pub trait Pipe: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send {}
impl<T: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send> Pipe for T {}

async fn secure(io: Box<dyn Pipe>, host: &str) -> Result<Box<dyn Pipe>, String> {
    let name = ServerName::try_from(host.to_string()).map_err(|e| e.to_string())?;
    let tls = TLS.clone().ok_or("TLS")?;
    Ok(Box::new(tokio_rustls::TlsConnector::from(tls).connect(name, io).await.map_err(|e| e.to_string())?))
}

/// ছোট ছবি, ঠিক এই IP থেকেই। ফেরত: (অবস্থা, নতুন ঠিকানা, বডি)
pub async fn picture(to: &Url<'_>, at: std::net::SocketAddr) -> Result<(u16, Option<String>, Vec<u8>), String> {
    let tcp: Box<dyn Pipe> = Box::new(tokio::net::TcpStream::connect(at).await.map_err(|e| e.to_string())?);
    let (mut send, line) = hyper::client::conn::http1::handshake(TokioIo::new(secure(tcp, to.host).await?)).await.map_err(|e| e.to_string())?;
    tokio::spawn(line);
    let req = Request::builder().uri(to.path.as_str()).header("host", to.host).header("accept", "image/*").body(full("")).map_err(|_| "ঠিকানা".to_string())?;
    let res = send.send_request(req).await.map_err(|e| e.to_string())?;
    let (status, next) = (res.status().as_u16(), res.headers().get("location").and_then(|v| v.to_str().ok()).map(String::from));
    if status != 200 {
        return Ok((status, next, Vec::new()));
    }
    let body = Limited::new(res.into_body(), 200 * 1024).collect().await.map_err(|_| "too large".to_string())?.to_bytes();
    Ok((status, None, body.to_vec()))
}

/// যেকোনো ঠিকানায় একবার অনুরোধ, দরকারে স্থায়ী-IP প্রক্সি দিয়ে (utils/providerProxy.js)। অন্য ঠিকানায় পাঠালে অনুসরণ করা হয় না।
#[derive(Clone)]
pub struct Call {
    pub method: &'static str,
    pub url: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: Option<String>,
}
impl Call {
    pub async fn send(mut self, proxy: Option<String>) -> Result<(u16, Vec<u8>), String> {
        let body = self.body.take().unwrap_or_default().into();
        self.send_bytes(proxy, body).await
    }
    pub async fn send_bytes(self, proxy: Option<String>, body: hyper::body::Bytes) -> Result<(u16, Vec<u8>), String> {
        self.full(proxy, body).await.map(|(status, _, body)| (status, body))
    }
    /// সাথে Location হেডার; সেখানে যাওয়া হবে কি না যে ডাকে তার সিদ্ধান্ত
    pub async fn full(self, proxy: Option<String>, body: hyper::body::Bytes) -> Result<(u16, Option<String>, Vec<u8>), String> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let text = |e: std::io::Error| e.to_string();
        let to = Url::read(&self.url).ok_or("ঠিকানা")?;
        // অ্যাডমিনের বসানো API ঠিকানাও ভেতরের কিছুতে যেতে পারে না; প্রক্সির ঠিকানা শুধু env-এ, মালিকের
        let dial = async |host: &str, port: u16, own: bool| {
            let tcp = if own || at_home() { tokio::net::TcpStream::connect((host, port)).await } else { tokio::net::TcpStream::connect(outside(host, port).await?.as_slice()).await }.map_err(text)?;
            tcp.set_nodelay(true).ok();
            let io: Box<dyn Pipe> = Box::new(tcp);
            Ok::<_, String>(io)
        };
        let mut io = match &proxy {
            None => dial(to.host, to.port, false).await?,
            Some(p) => {
                let p = Url::read(p).ok_or("PROVIDER_PROXY_URL")?;
                if to.host.parse::<std::net::IpAddr>().is_ok_and(inner) || to.host.eq_ignore_ascii_case("localhost") {
                    return Err("blocked address".into());
                }
                let mut io = dial(p.host, p.port, true).await?;
                if p.tls {
                    io = secure(io, p.host).await?;
                }
                let login = match p.login {
                    Some(l) => {
                        let plain = |s: &str| crate::accounts::unescape(&s.replace('+', "%2B")).ok_or("PROVIDER_PROXY_URL");
                        let (name, pass) = l.split_once(':').unwrap_or((l, ""));
                        use base64::prelude::{Engine, BASE64_STANDARD};
                        format!("Proxy-Authorization: Basic {}\r\n", BASE64_STANDARD.encode(format!("{}:{}", plain(name)?, plain(pass)?)))
                    }
                    None => String::new(),
                };
                let at = format!("{}:{}", to.host, to.port);
                io.write_all(format!("CONNECT {at} HTTP/1.1\r\nHost: {at}\r\n{login}\r\n").as_bytes()).await.map_err(text)?;
                let mut said = Vec::new();
                while !said.ends_with(b"\r\n\r\n") {
                    said.push(io.read_u8().await.map_err(text)?);
                    if said.len() > 8192 {
                        return Err("প্রক্সির উত্তর বোঝা যায়নি".into());
                    }
                }
                let line = String::from_utf8_lossy(&said).lines().next().unwrap_or("").to_string();
                if line.split(' ').nth(1) != Some("200") {
                    return Err(format!("প্রক্সি রাজি হয়নি: {line}"));
                }
                io
            }
        };
        if to.tls {
            io = secure(io, to.host).await?;
        }
        let (mut send, line) = hyper::client::conn::http1::handshake(TokioIo::new(io)).await.map_err(|e| e.to_string())?;
        tokio::spawn(line);
        let mut req = Request::builder().method(self.method).uri(to.path.as_str()).header("host", to.place()).header("user-agent", "livo");
        for (k, v) in &self.headers {
            req = req.header(*k, v);
        }
        let req = req.body(full(body)).map_err(|_| "ঠিকানা".to_string())?;
        let res = send.send_request(req).await.map_err(|e| e.to_string())?;
        let status = res.status().as_u16();
        let next = res.headers().get("location").and_then(|v| v.to_str().ok()).map(String::from);
        // গেমের তালিকা কয়েক মেগাবাইট হতে পারে
        let body = Limited::new(res.into_body(), 32 * 1024 * 1024).collect().await.map_err(|e| e.to_string())?.to_bytes();
        Ok((status, next, body.to_vec()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        let u = Url::read("http://me:p%40ss@10.0.0.1:3128").expect("url");
        assert_eq!((u.tls, u.host, u.port, u.login, u.path.as_str(), u.place()), (false, "10.0.0.1", 3128, Some("me:p%40ss"), "/", "10.0.0.1:3128".into()));
        let u = Url::read("https://a.test?x=1#y").expect("url");
        assert_eq!((u.tls, u.port, u.path.as_str(), u.place()), (true, 443, "/?x=1", "a.test".into()));
        for bad in ["ftp://a", "a.test", "https://", "https://a b/", "https://a:x/"] {
            assert!(Url::read(bad).is_none(), "{bad}");
        }
    }
}
