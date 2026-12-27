//! অনুরোধ Node-এ পাঠানো। বডি স্ট্রিম হয়; WebSocket (Socket.IO) দুই দিকে জোড়া লাগে।
use http_body_util::BodyExt;
use hyper::header::{self, HeaderMap, HeaderName, HeaderValue};
use hyper::{Request, Response, StatusCode, Uri};
use hyper_util::client::legacy::{connect::HttpConnector, Client};
use hyper_util::rt::{TokioExecutor, TokioIo};
use std::net::IpAddr;
use std::time::Duration;

use crate::{full, Body};

pub struct Node {
    client: Client<HttpConnector, Body>,
    authority: String,
    trusts_client: bool,
}

/// শুধু এক সংযোগের জন্য প্রযোজ্য হেডার
const HOP: [&str; 6] = ["connection", "keep-alive", "proxy-connection", "te", "trailer", "upgrade"];
const XFF: HeaderName = HeaderName::from_static("x-forwarded-for");

/// Rust → Node, টোকেনসহ; বাইরে থেকে এলে বাদ
pub const GATEWAY: HeaderName = HeaderName::from_static("x-livo-gateway");
pub const SEEN: HeaderName = HeaderName::from_static("x-livo-seen");
pub fn drop_internal(h: &mut HeaderMap) {
    h.remove(GATEWAY);
    h.remove(SEEN);
}

fn strip_hop(h: &mut HeaderMap) {
    let named: Vec<HeaderName> = h
        .get_all(header::CONNECTION)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .filter_map(|n| n.trim().parse().ok())
        .filter(|n: &HeaderName| *n != header::CONTENT_LENGTH && *n != header::TRANSFER_ENCODING && *n != header::HOST)
        .collect();
    for n in named {
        h.remove(n);
    }
    for n in HOP {
        h.remove(n);
    }
}

/// Node যেন আগের মতোই আসল ক্লায়েন্ট IP পায়: এই সংযোগের ঠিকানা তালিকার শেষে বসে, Node এক hop বেশি বিশ্বাস করে।
fn forward_ip(h: &mut HeaderMap, peer: IpAddr, trusts_client: bool) {
    if !trusts_client {
        // সামনে কোনো প্রক্সি নেই: ক্লায়েন্টের নিজের লেখা X-Forwarded-* জাল হতে পারে
        for n in ["x-forwarded-for", "x-forwarded-proto", "x-forwarded-host"] {
            h.remove(n);
        }
    }
    let mut chain: Vec<String> = h.get_all(&XFF).iter().filter_map(|v| v.to_str().ok()).map(String::from).collect();
    chain.push(peer.to_string());
    if let Ok(v) = HeaderValue::from_str(&chain.join(", ")) {
        h.insert(XFF, v);
    }
}

fn wants_upgrade(h: &HeaderMap) -> bool {
    h.contains_key(header::UPGRADE) && h.get(header::CONNECTION).and_then(|v| v.to_str().ok()).is_some_and(|v| v.to_ascii_lowercase().contains("upgrade"))
}

fn unavailable() -> Response<Body> {
    let mut r = Response::new(full("Service Unavailable"));
    *r.status_mut() = StatusCode::SERVICE_UNAVAILABLE;
    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/plain; charset=utf-8"));
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("5"));
    r
}

/// ট্রানজ্যাকশন ধরে রাখা কাজগুলো থ্রেড বদলায় না, তাই নিজের থ্রেডে; যে চাইল সে চলে গেলেও শেষ হয়
fn later(work: impl std::future::Future<Output = ()> + Send + 'static) {
    let here = tokio::runtime::Handle::current();
    tokio::task::spawn_blocking(move || here.block_on(work));
}
impl Node {
    /// চালু হয়ে শুনছে কি না
    pub async fn up(&self) -> bool {
        tokio::net::TcpStream::connect(&self.authority).await.is_ok()
    }
    pub fn new(port: u16, hops: u8) -> Node {
        let mut c = HttpConnector::new();
        c.set_nodelay(true);
        c.set_connect_timeout(Some(Duration::from_secs(5)));
        let client = Client::builder(TokioExecutor::new())
            // Node ৫ সেকেন্ডে অলস সংযোগ কাটে; তার আগেই এ পাশে বাদ, যাতে কাটা সংযোগে POST না যায়
            .pool_idle_timeout(Duration::from_secs(3))
            .pool_timer(hyper_util::rt::TokioTimer::new())
            // টাকার অনুরোধ যেন কখনো দুবার না যায়
            .retry_canceled_requests(false)
            .http1_preserve_header_case(true)
            .build(c);
        Node { client, authority: format!("127.0.0.1:{port}"), trusts_client: hops > 0 }
    }

    /// ব্লক করা IP-র তালিকা (middleware/gatewayBans.js); Node এখনো চালু না হলে None
    pub async fn bans(&self, token: &str) -> Option<String> {
        let uri = format!("http://{}{}bans", self.authority, crate::guard::INTERNAL);
        let req = Request::builder().uri(uri).header("x-livo-gateway", token).body(full("")).ok()?;
        let ask = async {
            let res = self.client.request(req).await.ok()?;
            if res.status() != StatusCode::OK {
                return None;
            }
            String::from_utf8(res.into_body().collect().await.ok()?.to_bytes().to_vec()).ok()
        };
        tokio::time::timeout(Duration::from_secs(5), ask).await.ok()?
    }

    /// Node-এর ভেতরের খবরের লাইন (services/rustBus.js); ছিঁড়ে গেলে ফেরে
    pub async fn events(&self, token: &str, mut each: impl FnMut(&str)) -> Option<()> {
        let uri = format!("http://{}{}events", self.authority, crate::guard::INTERNAL);
        let req = Request::builder().uri(uri).header("x-livo-gateway", token).body(full("")).ok()?;
        let res = self.client.request(req).await.ok().filter(|r| r.status() == StatusCode::OK)?;
        let (mut body, mut left) = (res.into_body(), Vec::new());
        // ১৫ সেকেন্ডে অন্তত একটা খালি লাইন আসে
        while let Ok(Some(Ok(f))) = tokio::time::timeout(Duration::from_secs(40), body.frame()).await {
            let Ok(data) = f.into_data() else { continue };
            left.extend_from_slice(&data);
            while let Some(at) = left.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = left.drain(..=at).collect();
                if let Ok(t) = std::str::from_utf8(&line) {
                    each(t);
                }
            }
        }
        Some(())
    }

    /// COMMIT-এর পরের কাজ Node-কে দেওয়া (middleware/gatewayBans.js)। না পৌঁছালে আবার চেষ্টা; প্রতিটা ধাপ Node একবারই চালায়।
    pub fn after(&self, token: &str, a: crate::reads::After) {
        let uri = format!("http://{}{}after?kind={}&user={}&id={}&ip={}", self.authority, crate::guard::INTERNAL, a.kind, a.user, a.id, a.ip.map(|i| i.to_string()).unwrap_or_default());
        let (client, token) = (self.client.clone(), token.to_string());
        later(async move {
            if crate::after::paid(a.kind, a.user, a.id, a.ip).await {
                return;
            }
            for wait in [0, 1, 3, 10, 30] {
                tokio::time::sleep(Duration::from_secs(wait)).await;
                let Ok(req) = Request::builder().uri(&uri).header("x-livo-gateway", &token).body(full("")) else { return };
                if let Ok(Ok(r)) = tokio::time::timeout(Duration::from_secs(10), client.request(req)).await {
                    if r.status().is_success() {
                        return;
                    }
                }
            }
            eprintln!("❌ [gateway] পরের কাজ হয়নি: {} user={} id={}", a.kind, a.user, a.id);
        });
    }

    /// account(), তবে উত্তরের অপেক্ষা ছাড়া; Node না পেলে আবার
    pub fn told(self: &std::sync::Arc<Self>, token: &str, what: serde_json::Value) {
        if what.is_null() {
            return;
        }
        let (me, token) = (self.clone(), token.to_string());
        later(async move {
            let what = match crate::after::take(&what).await {
                Ok(_) => return,
                Err(left) => left,
            };
            for wait in [0, 1, 3, 10, 30] {
                tokio::time::sleep(Duration::from_secs(wait)).await;
                if me.ask(&token, what.clone()).await.is_some() {
                    return;
                }
            }
            eprintln!("❌ [gateway] পরের কাজ হয়নি: {what}");
        });
    }

    /// লগইন ও রেজিস্ট্রেশনে Node-এর ভাগ: ডিভাইসের খাতা, জালিয়াতি খোঁজা, ইমেইল, সকেট বন্ধ। না পেলে None, কাজ আটকায় না।
    pub async fn account(&self, token: &str, what: serde_json::Value) -> Option<serde_json::Value> {
        if what["kind"] == "report" {
            return self.ask(token, what).await;
        }
        let (done, answer) = tokio::sync::oneshot::channel();
        later(async move {
            done.send(crate::after::take(&what).await).ok();
        });
        match answer.await.ok()? {
            Ok(v) => Some(v),
            Err(left) => self.ask(token, left).await,
        }
    }
    async fn ask(&self, token: &str, what: serde_json::Value) -> Option<serde_json::Value> {
        let uri = format!("http://{}{}account", self.authority, crate::guard::INTERNAL);
        let req = Request::builder().method("POST").uri(uri).header(GATEWAY, token).header(header::CONTENT_TYPE, "application/json").body(full(what.to_string())).ok()?;
        let ask = async {
            let res = self.client.request(req).await.ok()?;
            let good = res.status() == StatusCode::OK;
            let body = res.into_body().collect().await.ok()?.to_bytes();
            good.then(|| serde_json::from_slice(&body).ok())?
        };
        let out = tokio::time::timeout(Duration::from_secs(8), ask).await.ok().flatten();
        if out.is_none() {
            eprintln!("[gateway] Node এই কাজটা করেনি: {}", what["kind"]);
        }
        out
    }

    pub async fn forward<B>(&self, mut req: Request<B>, peer: IpAddr) -> Response<Body>
    where
        B: hyper::body::Body<Data = bytes::Bytes> + Send + Sync + 'static,
        B::Error: Into<crate::BoxError>,
    {
        let target = req.uri().path_and_query().map_or("/", |p| p.as_str());
        let Ok(uri) = Uri::builder().scheme("http").authority(self.authority.as_str()).path_and_query(target).build() else {
            let mut r = Response::new(full(""));
            *r.status_mut() = StatusCode::BAD_REQUEST;
            return r;
        };
        let upgrade = wants_upgrade(req.headers()).then(|| (hyper::upgrade::on(&mut req), req.headers().get(header::UPGRADE).cloned()));
        *req.uri_mut() = uri;
        strip_hop(req.headers_mut());
        forward_ip(req.headers_mut(), peer, self.trusts_client);
        if let Some((_, Some(proto))) = &upgrade {
            req.headers_mut().insert(header::CONNECTION, HeaderValue::from_static("Upgrade"));
            req.headers_mut().insert(header::UPGRADE, proto.clone());
        }

        let req = req.map(|b| b.map_err(Into::into).boxed());
        let mut res = match self.client.request(req).await {
            Ok(r) => r,
            Err(e) => {
                eprintln!("[gateway] Node সাড়া দেয়নি: {e}");
                return unavailable();
            }
        };
        if res.status() == StatusCode::SWITCHING_PROTOCOLS {
            if let Some((client_side, _)) = upgrade {
                let node_side = hyper::upgrade::on(&mut res);
                tokio::spawn(async move {
                    if let (Ok(a), Ok(b)) = tokio::join!(client_side, node_side) {
                        let _ = tokio::io::copy_bidirectional(&mut TokioIo::new(a), &mut TokioIo::new(b)).await;
                    }
                });
            }
            return res.map(|_| full(""));
        }
        // Node "Connection: close" বললে (ফায়ারওয়াল) ক্লায়েন্টের সংযোগও বন্ধ হয়
        let close = res.headers().get(header::CONNECTION).is_some_and(|v| v.as_bytes().eq_ignore_ascii_case(b"close"));
        strip_hop(res.headers_mut());
        if close {
            res.headers_mut().insert(header::CONNECTION, HeaderValue::from_static("close"));
        }
        res.map(|b| b.map_err(|e| -> crate::BoxError { e.into() }).boxed())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xff(existing: Option<&'static str>, trusts: bool) -> String {
        let mut h = HeaderMap::new();
        if let Some(v) = existing {
            h.insert(XFF, HeaderValue::from_static(v));
        }
        forward_ip(&mut h, "10.0.0.9".parse().unwrap(), trusts);
        h[XFF].to_str().unwrap().to_string()
    }

    #[test]
    fn client_ip_chain() {
        assert_eq!(xff(None, true), "10.0.0.9");
        assert_eq!(xff(Some("1.2.3.4, 5.6.7.8"), true), "1.2.3.4, 5.6.7.8, 10.0.0.9");
        assert_eq!(xff(Some("1.2.3.4"), false), "10.0.0.9", "জাল হেডার বাদ");
    }

    #[test]
    fn connection_header_cannot_remove_framing() {
        let mut h = HeaderMap::new();
        h.insert(header::CONNECTION, HeaderValue::from_static("close, content-length, x-secret"));
        h.insert(header::CONTENT_LENGTH, HeaderValue::from_static("5"));
        h.insert("x-secret", HeaderValue::from_static("1"));
        strip_hop(&mut h);
        assert!(h.contains_key(header::CONTENT_LENGTH) && !h.contains_key("x-secret") && !h.contains_key(header::CONNECTION));
    }
}
