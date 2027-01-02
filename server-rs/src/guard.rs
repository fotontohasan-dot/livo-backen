//! মূল পাহারাদার: রুটে পৌঁছানোর আগেই যা থামানো যায়।
//!
//! আক্রমণ চেনা, স্ট্রাইক গোনা ও ব্লক বসানো shield.rs-এ; ব্লক হওয়া IP এখানে আটকায়।
use hyper::header::{self, HeaderMap, HeaderValue};
use hyper::{Method, Request, Response, StatusCode};
use sha2::{Digest, Sha256};
use std::env;
use std::net::IpAddr;
use subtle::ConstantTimeEq;

use crate::{full, Body};


pub enum Rule {
    Exact(IpAddr),
    Net { base: u32, mask: u32 },
}
impl Rule {
    pub fn matches(&self, ip: IpAddr) -> bool {
        match (self, ip) {
            (Rule::Exact(a), _) => *a == ip,
            (Rule::Net { base, mask }, IpAddr::V4(v)) => u32::from(v) & mask == *base,
            _ => false,
        }
    }
    /// কমা বা ফাঁকা দিয়ে আলাদা করা তালিকা (utils/ipList.js)। None = অচেনা লেখা আছে
    pub fn list(s: &str) -> Option<Vec<Rule>> {
        s.split(|c: char| c == ',' || livo_core::js::is_ws(c)).filter(|p| !p.is_empty()).map(|p| if p.ends_with("/0") { None } else { Rule::parse(p) }).collect()
    }
    fn parse(s: &str) -> Option<Rule> {
        match s.split_once('/') {
            None => s.parse::<IpAddr>().ok().map(|ip| Rule::Exact(ip.to_canonical())),
            Some((addr, bits)) => {
                let ip: std::net::Ipv4Addr = addr.trim().parse().ok()?;
                let bits: u32 = bits.trim().parse().ok().filter(|b| *b <= 32)?;
                let mask = u32::MAX.checked_shl(32 - bits).unwrap_or(0);
                Some(Rule::Net { base: u32::from(ip) & mask, mask })
            }
        }
    }
}

pub struct Guard {
    production: bool,
    trusts_client: bool,
    canonical: String,
    /// রিডাইরেক্টের গন্তব্য: শুধু কনফিগ থেকে, অনুরোধের Host থেকে নয়
    own_host: String,
    origin: Option<[u8; 32]>,
    /// None = তালিকায় অচেনা লেখা আছে
    admin: Option<Vec<Rule>>,
    /// ADMIN_HOST: আলাদা অ্যাডমিন ডোমেইন। খালি = বন্ধ (আগের আচরণ, লকআউট ফলব্যাক)
    admin_host: String,
}

/// `/^\/(a|b)(\/|$)/i`
fn under(path: &str, roots: &[&str]) -> bool {
    roots.iter().any(|r| path.get(..r.len()).is_some_and(|p| p.eq_ignore_ascii_case(r)) && matches!(path.as_bytes().get(r.len()), None | Some(b'/')))
}
fn is_probe(path: &str) -> bool {
    matches!(path, "/health" | "/ready" | "/metrics")
}
/// টাকার কলব্যাক ও হেলথচেক কখনো ব্লক হয় না (middleware/edgeFirewall.js NEVER_BAN_RE)
pub fn never_banned(path: &str) -> bool {
    under(path, &["/health", "/provider", "/wallet-callback", "/webhook", "/webhooks", "/telegram", "/payment/callback", "/payment/ipn", "/payment/success", "/payment/fail", "/payment/cancel"])
}
fn text(h: &HeaderMap, name: impl header::AsHeaderName) -> &str {
    h.get(name).and_then(|v| v.to_str().ok()).unwrap_or("")
}

fn answer(status: StatusCode, body: &'static str) -> Response<Body> {
    let mut r = Response::new(full(body));
    *r.status_mut() = status;
    if !body.is_empty() {
        r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/plain; charset=utf-8"));
    }
    r
}
fn redirect(host: &str, target: &str) -> Option<Response<Body>> {
    let mut r = answer(StatusCode::MOVED_PERMANENTLY, "Moved Permanently");
    r.headers_mut().insert(header::LOCATION, HeaderValue::from_str(&format!("https://{host}{target}")).ok()?);
    Some(r)
}
pub fn redirect302(location: &str) -> Option<Response<Body>> {
    let mut r = answer(StatusCode::FOUND, "");
    r.headers_mut().insert(header::LOCATION, HeaderValue::from_str(location).ok()?);
    Some(r)
}
/// হোস্টনেম স্বাভাবিক করা: ছোট হাতের, পোর্ট ও শেষের ডট বাদ
fn norm_host(raw: &str) -> String {
    let h = raw.trim().to_ascii_lowercase();
    let h = h.strip_suffix('.').unwrap_or(&h);
    match h.rsplit_once(':') {
        Some((name, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => name.to_string(),
        _ => h.to_string(),
    }
}
/// ADMIN_HOST → https://…; বসানো না থাকলে None
pub fn admin_origin(raw: &str) -> Option<String> {
    Some(norm_host(raw)).filter(|h| !h.is_empty()).map(|h| format!("https://{h}"))
}
fn is_static(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    [".css", ".js", ".mjs", ".png", ".jpg", ".jpeg", ".gif", ".svg", ".ico", ".webp", ".woff", ".woff2", ".ttf", ".map", ".json", ".txt", ".webmanifest"].iter().any(|e| lower.ends_with(e))
}

impl Guard {
    pub fn from_env(hops: u8) -> Guard {
        let var = |k: &str| env::var(k).unwrap_or_default().trim().to_string();
        let canonical = var("CANONICAL_HOST").to_lowercase();
        let own_host = if canonical.is_empty() {
            let url = var("PUBLIC_APP_URL");
            url.strip_prefix("https://").and_then(|r| r.split(['/', '?', '#']).next()).filter(|h| !h.contains('@')).unwrap_or("").to_lowercase()
        } else {
            canonical.clone()
        };
        let secret = var("ORIGIN_VERIFY_SECRET");
        Guard {
            production: var("NODE_ENV") == "production",
            trusts_client: hops > 0,
            canonical,
            own_host,
            origin: (secret.encode_utf16().count() >= 32).then(|| Sha256::digest(secret.as_bytes()).into()),
            admin: var("ADMIN_ALLOWED_IPS").split(',').map(str::trim).filter(|s| !s.is_empty()).map(Rule::parse).collect(),
            admin_host: norm_host(&var("ADMIN_HOST")),
        }
    }

    /// Some = এখানেই শেষ; None = এগিয়ে যাবে। ক্রম app.js-এর মতো।
    pub fn check<B>(&self, req: &Request<B>, ip: IpAddr) -> Option<Response<Body>> {
        let (h, path) = (req.headers(), req.uri().path());
        let target = req.uri().path_and_query().map_or("/", |p| p.as_str());
        let read = req.method() == Method::GET || req.method() == Method::HEAD;

        let host = self.hostname(h);
        let on_admin_host = !self.admin_host.is_empty() && (host == self.admin_host || host.strip_prefix("www.") == Some(&self.admin_host));
        if self.production && self.trusts_client && read && !is_probe(path) && !self.own_host.is_empty() && target.starts_with('/') {
            let proto = text(h, "x-forwarded-proto").split(',').next().unwrap_or("").trim();
            if !proto.is_empty() && proto != "https" {
                return redirect(if on_admin_host { &self.admin_host } else { &self.own_host }, target);
            }
        }
        if let Some(expected) = &self.origin {
            let given: [u8; 32] = Sha256::digest(h.get("x-origin-verify").map_or(&b""[..], HeaderValue::as_bytes)).into();
            if !is_probe(path) && !bool::from(given.ct_eq(expected)) {
                return Some(answer(StatusCode::FORBIDDEN, "Forbidden"));
            }
        }
        if !never_banned(path) && crate::shield::blocked(ip) {
            let mut r = answer(StatusCode::FORBIDDEN, "");
            r.headers_mut().insert(header::CONNECTION, HeaderValue::from_static("close"));
            return Some(r);
        }
        if let Some(rules) = &self.admin {
            if !rules.is_empty() && under(path, &["/admin", "/payment/admin", "/chat/admin", "/api/admin"]) && !rules.iter().any(|r| r.matches(ip)) {
                return Some(answer(StatusCode::NOT_FOUND, ""));
            }
        }
        // আলাদা অ্যাডমিন ডোমেইন (ADMIN_HOST): অ্যাডমিন পাথ শুধু ওই হোস্টে,
        // অন্য হোস্টে খালি 404। ADMIN_HOST না থাকলে কিছুই করে না (ফলব্যাক)।
        if !self.admin_host.is_empty() {
            if under(path, &["/admin", "/payment/admin", "/chat/admin", "/api/admin"]) {
                return if on_admin_host { None } else { Some(answer(StatusCode::NOT_FOUND, "")) };
            }
            if on_admin_host {
                // অ্যাডমিন পাতা নিজের ডোমেইন থেকেই টোকেন নতুন করে ও লাইভ খবর পায়
                if under(path, &["/health", "/ready", "/metrics", "/favicon.ico", "/robots.txt", "/csrf-token", "/socket.io"]) || is_static(path) {
                    return None;
                }
                // নতুন অ্যাডমিনকে প্রথমবার পাসওয়ার্ড বদলাতে হয় (must_reset_password); পাতাটা এখানে না খুললে তিনি আর ঢুকতেই পারেন না
                if (read && path == "/profile/security/login-password") || (!read && path == "/profile/change-password") {
                    return None;
                }
                if path == "/" {
                    return redirect302("/admin/login");
                }
                if read && !self.canonical.is_empty() && self.canonical != self.admin_host {
                    return redirect302(&format!("https://{}{target}", self.canonical));
                }
                return Some(answer(StatusCode::NOT_FOUND, ""));
            }
        }
        if !self.canonical.is_empty() && read && target.starts_with('/') && !under(path, &["/health", "/api", "/webhook", "/webhooks", "/payment", "/wallet", "/socket.io", "/telegram"]) {
            if !host.is_empty() && host != self.canonical && host.strip_prefix("www.") != Some(&self.canonical) {
                return redirect(&self.canonical, target);
            }
        }
        None
    }

    /// Express-এর req.hostname (পোর্ট বাদে)
    fn hostname(&self, h: &HeaderMap) -> String {
        let forwarded = if self.trusts_client { text(h, "x-forwarded-host").split(',').next().unwrap_or("").trim() } else { "" };
        let host = if forwarded.is_empty() { text(h, header::HOST) } else { forwarded };
        let end = match host.find(']') {
            Some(i) if host.starts_with('[') => i + 1,
            _ => host.find(':').unwrap_or(host.len()),
        };
        host[..end].to_ascii_lowercase()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guard() -> Guard {
        Guard { production: false, trusts_client: true, canonical: String::new(), own_host: String::new(), origin: None, admin: Some(vec![]), admin_host: String::new() }
    }
    fn go(g: &Guard, method: &str, uri: &str, headers: &[(&str, &str)], ip: &str) -> Option<(u16, String)> {
        let mut b = Request::builder().method(method).uri(uri);
        for (k, v) in headers {
            b = b.header(*k, *v);
        }
        let r = g.check(&b.body(()).unwrap(), ip.parse().unwrap())?;
        Some((r.status().as_u16(), text(r.headers(), header::LOCATION).to_string()))
    }

    #[test]
    fn https_only_to_our_own_host() {
        let g = Guard { production: true, own_host: "site.example".into(), ..guard() };
        let http = [("x-forwarded-proto", "http"), ("host", "evil.example")];
        assert_eq!(go(&g, "GET", "/login?a=1", &http, "1.1.1.1"), Some((301, "https://site.example/login?a=1".into())));
        assert_eq!(go(&g, "POST", "/login", &http, "1.1.1.1"), None);
        assert_eq!(go(&g, "GET", "/health", &http, "1.1.1.1"), None);
        assert_eq!(go(&g, "GET", "/login", &[("x-forwarded-proto", "https")], "1.1.1.1"), None);
    }

    #[test]
    fn cdn_secret() {
        let key = "k".repeat(40);
        let g = Guard { origin: Some(Sha256::digest(key.as_bytes()).into()), ..guard() };
        assert_eq!(go(&g, "GET", "/", &[], "1.1.1.1").unwrap().0, 403);
        assert_eq!(go(&g, "GET", "/", &[("x-origin-verify", &key[1..])], "1.1.1.1").unwrap().0, 403);
        assert_eq!(go(&g, "GET", "/", &[("x-origin-verify", &key)], "1.1.1.1"), None);
        assert_eq!(go(&g, "GET", "/health", &[], "1.1.1.1"), None);
    }

    #[test]
    fn money_callbacks_are_never_banned() {
        for p in ["/", "/css/style.css", "/admin", "/payment/deposit", "/healthy"] {
            assert!(!never_banned(p), "{p}");
        }
        for p in ["/health", "/wallet-callback/db-live/x", "/provider/x", "/payment/ipn", "/telegram/hook"] {
            assert!(never_banned(p), "{p}");
        }
    }

    #[test]
    fn admin_allow_list() {
        let g = Guard { admin: ["103.12.34.56", "203.0.113.0/24"].into_iter().map(Rule::parse).collect(), ..guard() };
        for p in ["/admin", "/Admin/users", "/payment/admin/x", "/api/admin"] {
            assert_eq!(go(&g, "GET", p, &[], "1.1.1.1").unwrap().0, 404, "{p}");
            assert_eq!(go(&g, "GET", p, &[], "203.0.113.200"), None, "{p}");
        }
        assert_eq!(go(&g, "GET", "/administrator", &[], "1.1.1.1"), None);
        assert!(["x", "1.2.3.4/33"].into_iter().map(Rule::parse).collect::<Option<Vec<_>>>().is_none());
    }

    #[test]
    fn admin_host_routing() {
        let g = Guard { canonical: "bet420.net".into(), admin_host: "adminbet.tech".into(), ..guard() };
        let admin = [("host", "adminbet.tech")];
        let main = [("host", "bet420.net")];
        // অ্যাডমিন পাথ অ্যাডমিন হোস্টে চলবে, মূল হোস্টে খালি 404
        for p in ["/admin/login", "/payment/admin/x", "/chat/admin", "/api/admin/db-live"] {
            assert_eq!(go(&g, "GET", p, &admin, "1.1.1.1"), None, "{p}");
            assert_eq!(go(&g, "GET", p, &main, "1.1.1.1").unwrap().0, 404, "{p}");
        }
        assert_eq!(go(&g, "GET", "/admin", &[("host", "www.adminbet.tech:443")], "1.1.1.1"), None);
        assert_eq!(go(&g, "POST", "/payment/admin/x", &admin, "1.1.1.1"), None);
        // অ্যাডমিন হোস্টের রুট -> লগইন; ইউজার পেজ -> মূল সাইট
        assert_eq!(go(&g, "GET", "/", &admin, "1.1.1.1"), Some((302, "/admin/login".into())));
        assert_eq!(go(&g, "GET", "/casino?x=1", &admin, "1.1.1.1"), Some((302, "https://bet420.net/casino?x=1".into())));
        assert_eq!(go(&g, "POST", "/casino", &admin, "1.1.1.1").unwrap().0, 404);
        // পাসওয়ার্ড বদলানো দুই হোস্টেই; প্রোফাইলের বাকি কিছু নয়
        assert_eq!(go(&g, "GET", "/profile/security/login-password", &admin, "1.1.1.1"), None);
        assert_eq!(go(&g, "POST", "/profile/change-password", &admin, "1.1.1.1"), None);
        assert_eq!(go(&g, "GET", "/profile", &admin, "1.1.1.1"), Some((302, "https://bet420.net/profile".into())));
        assert_eq!(go(&g, "POST", "/profile/update-personal", &admin, "1.1.1.1").unwrap().0, 404);
        // হেলথ ও স্ট্যাটিক অ্যাডমিন হোস্টে চলবে; মূল সাইট অপরিবর্তিত
        assert_eq!(go(&g, "GET", "/health", &admin, "1.1.1.1"), None);
        assert_eq!(go(&g, "GET", "/css/app.css", &admin, "1.1.1.1"), None);
        assert_eq!(go(&g, "GET", "/csrf-token", &admin, "1.1.1.1"), None);
        for m in ["GET", "POST"] {
            assert_eq!(go(&g, m, "/socket.io/?EIO=4&transport=polling", &admin, "1.1.1.1"), None);
        }
        assert_eq!(go(&g, "GET", "/", &main, "1.1.1.1"), None);
        assert_eq!(go(&g, "GET", "/casino", &main, "1.1.1.1"), None);
        // ADMIN_HOST না থাকলে ফলব্যাক: সব আগের মতো
        let off = Guard { canonical: "bet420.net".into(), ..guard() };
        assert_eq!(go(&off, "GET", "/admin/login", &main, "1.1.1.1"), None);
        assert_eq!(norm_host(" AdminBet.Tech:8443 "), "adminbet.tech");
        assert_eq!(norm_host("adminbet.tech."), "adminbet.tech");
        assert_eq!((admin_origin(" AdminBet.tech "), admin_origin(" ")), (Some("https://adminbet.tech".into()), None));
    }

    #[test]
    fn canonical_host() {
        let g = Guard { canonical: "site.example".into(), ..guard() };
        assert_eq!(go(&g, "GET", "/x?y=1", &[("host", "old.example:443")], "1.1.1.1").unwrap().1, "https://site.example/x?y=1");
        for host in ["site.example", "WWW.site.example", "site.example:8080"] {
            assert_eq!(go(&g, "GET", "/x", &[("host", host)], "1.1.1.1"), None, "{host}");
        }
        assert_eq!(go(&g, "GET", "/api/x", &[("host", "old.example")], "1.1.1.1"), None);
    }
}
