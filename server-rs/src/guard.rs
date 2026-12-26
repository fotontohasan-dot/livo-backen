//! মূল পাহারাদার: Node-এ পৌঁছানোর আগেই যা থামানো যায়। নিয়ম Node-এর সাথে এক; Node দ্বিতীয় স্তর হিসেবে একই যাচাই রাখে।
//!
//! আক্রমণ চেনা, স্ট্রাইক গোনা, ব্লক বসানো ও Telegram সতর্কতা Node করে (services/securityShield.js);
//! ব্লক হওয়া IP এখানে আটকায়।
use hyper::header::{self, HeaderMap, HeaderValue};
use hyper::{Method, Request, Response, StatusCode};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::env;
use std::net::IpAddr;
use std::sync::RwLock;
use subtle::ConstantTimeEq;

use crate::{full, Body};

/// শুধু Rust ↔ Node; বাইরে থেকে এই পথ নেই
pub const INTERNAL: &str = "/__livo/";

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
    /// None = তালিকায় অচেনা লেখা আছে, Node ঠিক করবে
    admin: Option<Vec<Rule>>,
    banned: RwLock<HashSet<IpAddr>>,
}

/// `/^\/(a|b)(\/|$)/i`
fn under(path: &str, roots: &[&str]) -> bool {
    roots.iter().any(|r| path.get(..r.len()).is_some_and(|p| p.eq_ignore_ascii_case(r)) && matches!(path.as_bytes().get(r.len()), None | Some(b'/')))
}
fn is_probe(path: &str) -> bool {
    matches!(path, "/health" | "/ready" | "/metrics")
}
/// টাকার কলব্যাক ও হেলথচেক কখনো ব্লক হয় না (middleware/edgeFirewall.js NEVER_BAN_RE)
fn never_banned(path: &str) -> bool {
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
            banned: RwLock::default(),
        }
    }

    /// Node থেকে আসা তালিকা (প্রতি লাইনে একটা IP)
    pub fn set_banned(&self, list: &str) {
        let new = list.lines().filter_map(|l| l.trim().parse::<IpAddr>().ok()).map(|ip| ip.to_canonical()).collect();
        if let Ok(mut b) = self.banned.write() {
            *b = new;
        }
    }

    /// Some = এখানেই শেষ; None = এগিয়ে যাবে। ক্রম app.js-এর মতো।
    pub fn check<B>(&self, req: &Request<B>, ip: IpAddr) -> Option<Response<Body>> {
        let (h, path) = (req.headers(), req.uri().path());
        let target = req.uri().path_and_query().map_or("/", |p| p.as_str());
        let read = req.method() == Method::GET || req.method() == Method::HEAD;

        if path.starts_with(INTERNAL) {
            return Some(answer(StatusCode::NOT_FOUND, ""));
        }
        if self.production && self.trusts_client && read && !is_probe(path) && !self.own_host.is_empty() && target.starts_with('/') {
            let proto = text(h, "x-forwarded-proto").split(',').next().unwrap_or("").trim();
            if !proto.is_empty() && proto != "https" {
                return redirect(&self.own_host, target);
            }
        }
        if let Some(expected) = &self.origin {
            let given: [u8; 32] = Sha256::digest(h.get("x-origin-verify").map_or(&b""[..], HeaderValue::as_bytes)).into();
            if !is_probe(path) && !bool::from(given.ct_eq(expected)) {
                return Some(answer(StatusCode::FORBIDDEN, "Forbidden"));
            }
        }
        if !never_banned(path) && self.banned.read().is_ok_and(|b| b.contains(&ip)) {
            let mut r = answer(StatusCode::FORBIDDEN, "");
            r.headers_mut().insert(header::CONNECTION, HeaderValue::from_static("close"));
            return Some(r);
        }
        if let Some(rules) = &self.admin {
            if !rules.is_empty() && under(path, &["/admin", "/payment/admin", "/chat/admin", "/api/admin"]) && !rules.iter().any(|r| r.matches(ip)) {
                return Some(answer(StatusCode::NOT_FOUND, ""));
            }
        }
        if !self.canonical.is_empty() && read && target.starts_with('/') && !under(path, &["/health", "/api", "/webhook", "/webhooks", "/payment", "/wallet", "/socket.io", "/telegram"]) {
            let host = self.hostname(h);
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
        Guard { production: false, trusts_client: true, canonical: String::new(), own_host: String::new(), origin: None, admin: Some(vec![]), banned: RwLock::default() }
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
    fn banned_ip_is_stopped_but_money_callbacks_are_not() {
        let g = guard();
        g.set_banned("9.9.9.9\nbad\n::ffff:8.8.8.8\n");
        for p in ["/", "/css/style.css", "/admin", "/payment/deposit", "/healthy"] {
            assert_eq!(go(&g, "GET", p, &[], "9.9.9.9").unwrap().0, 403, "{p}");
        }
        assert_eq!(go(&g, "GET", "/", &[], "8.8.8.8").unwrap().0, 403);
        for p in ["/health", "/wallet-callback/db-live/x", "/provider/x", "/payment/ipn", "/telegram/hook"] {
            assert_eq!(go(&g, "POST", p, &[], "9.9.9.9"), None, "{p}");
        }
        assert_eq!(go(&g, "GET", "/", &[], "9.9.9.8"), None);
        g.set_banned("");
        assert_eq!(go(&g, "GET", "/", &[], "9.9.9.9"), None);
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
    fn canonical_host_and_internal_path() {
        let g = Guard { canonical: "site.example".into(), ..guard() };
        assert_eq!(go(&g, "GET", "/x?y=1", &[("host", "old.example:443")], "1.1.1.1").unwrap().1, "https://site.example/x?y=1");
        for host in ["site.example", "WWW.site.example", "site.example:8080"] {
            assert_eq!(go(&g, "GET", "/x", &[("host", host)], "1.1.1.1"), None, "{host}");
        }
        assert_eq!(go(&g, "GET", "/api/x", &[("host", "old.example")], "1.1.1.1"), None);
        assert_eq!(go(&g, "GET", "/__livo/bans", &[], "1.1.1.1").unwrap().0, 404);
    }
}
