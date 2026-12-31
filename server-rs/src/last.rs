//! যে অনুরোধ কেউ মেটায়নি: অন্য সাইটের আগাম জিজ্ঞাসা (CORS), খুব বড় বা ভাঙা বডি, আর সার্ভারের নিজের সমস্যা (app.js-এর শেষ দুই ধাপ)।
use hyper::header::{self, HeaderMap, HeaderValue};
use hyper::{Method, Response, StatusCode};
use serde_json::json;
use std::net::IpAddr;

use crate::limits::{Who, GUEST};
use crate::reads::{Reads, Reply};
use crate::Body;

pub struct Asked {
    pub method: Method,
    pub path: String,
    pub headers: HeaderMap,
}
impl Asked {
    pub fn of<B>(req: &hyper::Request<B>) -> Asked {
        Asked { method: req.method().clone(), path: req.uri().path().into(), headers: req.headers().clone() }
    }
}
/// (অবস্থা, কারণ); None = সার্ভারের সমস্যা
fn fault(a: &Asked) -> Option<u16> {
    let text = |k: &str| a.headers.get(k).map(|v| v.to_str().ok());
    if [header::COOKIE, header::ACCEPT, header::HOST, header::CONTENT_TYPE].iter().any(|k| a.headers.get(k).is_some_and(|v| v.to_str().is_err())) || a.path.contains("//") {
        return Some(400);
    }
    if matches!(a.method, Method::GET | Method::HEAD) {
        return None;
    }
    if text("content-encoding").is_some() {
        return Some(415);
    }
    match text("content-length").flatten().map(|n| n.parse::<u64>()) {
        Some(Ok(n)) if n > 100 * 1024 => return Some(413),
        Some(Err(_)) => return Some(400),
        None if text("transfer-encoding").is_some() => return Some(411),
        _ => {}
    }
    let kind = text("content-type").flatten().unwrap_or("").split(';').next().unwrap_or("").trim().to_lowercase();
    // বোঝা যায় না এমন ধরনের বডি
    (!matches!(kind.as_str(), "" | "application/x-www-form-urlencoded" | "application/json" | "multipart/form-data")).then_some(400)
}

impl Reads {
    /// অন্য সাইটের ব্রাউজার আগে জানতে চায় কী পাঠানো যাবে
    pub fn preflight(&self, h: &HeaderMap) -> Response<Body> {
        let mut r = crate::shield::empty(StatusCode::NO_CONTENT, false);
        let v = HeaderValue::from_static;
        let out = r.headers_mut();
        out.insert(header::VARY, v("Origin"));
        if let Some(o) = h.get(header::ORIGIN).filter(|o| o.to_str().is_ok_and(|o| self.origins.iter().any(|a| a == o))) {
            out.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, o.clone());
            out.insert(header::ACCESS_CONTROL_ALLOW_CREDENTIALS, v("true"));
            out.insert(header::ACCESS_CONTROL_ALLOW_METHODS, v("GET,POST,PUT,DELETE,OPTIONS"));
            out.insert(header::ACCESS_CONTROL_ALLOW_HEADERS, v("Content-Type,Authorization,X-Requested-With,Accept"));
        }
        r
    }
    /// broken: বডি পড়া গেছে কিন্তু বোঝা যায়নি
    pub async fn last(&self, a: Asked, ip: IpAddr, broken: bool) -> Response<Body> {
        let h = &a.headers;
        let text = |k: &str| h.get(k).and_then(|v| v.to_str().ok()).unwrap_or("");
        let status = fault(&a).or(broken.then_some(400)).unwrap_or(500);
        let id = crate::reads::request_id();
        let mut why = match status {
            413 => "রিকোয়েস্টের আকার অনুমোদিত সীমার চেয়ে বড়।".to_string(),
            400..500 => "রিকোয়েস্টটি সঠিক ফরম্যাটে নেই।".into(),
            _ => String::new(),
        };
        let place = crate::redact::url(&a.path);
        let english = crate::session::cookie(h, "lang") == Some("en");
        let words = self.texts.get(english);
        if status == 500 {
            why = words.as_ref().map_or_else(|| "Server Error / সার্ভার ত্রুটি".into(), |t| t.get("server_error"));
            let line = format!("উত্তর তৈরি হয়নি: {} {place}", a.method);
            eprintln!("❌ {line} [{}]", id.as_ref().and_then(|i| i.to_str().ok()).unwrap_or(""));
            crate::sentry::error(&line, json!({ "path": place, "method": a.method.as_str() }));
            if let Some(db) = self.jobs.get().await {
                db.execute("INSERT INTO error_logs (message, url, method) VALUES ($1, $2, $3)", &[&line, &place, &a.method.as_str()]).await.map_err(|e| eprintln!("error_logs: {e}")).ok();
            }
        } else {
            eprintln!("⚠️ Client error {status} on {} {place}", a.method);
        }
        let shown = id.as_ref().and_then(|i| i.to_str().ok()).unwrap_or("").to_string();
        let as_json = text("x-requested-with").eq_ignore_ascii_case("xmlhttprequest") || text("accept").contains("application/json") || a.path.starts_with("/api") || text("content-type").contains("json");
        let mut reply = Reply::json(json!({ "success": false, "message": why, "requestId": shown }).to_string().into());
        if !as_json {
            let data = json!({ "message": why, "requestId": shown, "siteName": "Bet420", "assetVersion": self.asset_version });
            let page = match &words {
                Some(t) => self.renderer.page("error", &data, english, t.stamp()).await,
                None => None,
            };
            reply = match page {
                Some(html) => Reply { content_type: "text/html; charset=utf-8", ..Reply::json(html.into()) },
                None => Reply { content_type: "text/plain; charset=utf-8", ..Reply::json(why.into()) },
            };
        }
        let reply = Reply { status: StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR), id, ..reply };
        let quota = self.general.hit(Who::ip(ip), &GUEST).unwrap_or((0, 60));
        self.reply(h, reply, None, None, (&GUEST, quota)).unwrap_or_else(|| crate::shield::empty(StatusCode::INTERNAL_SERVER_ERROR, false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faults() {
        let ask = |m: Method, h: &[(&'static str, &'static str)]| fault(&Asked { method: m, path: "/x".into(), headers: h.iter().map(|(k, v)| (k.parse().unwrap(), HeaderValue::from_static(v))).collect() });
        assert_eq!(ask(Method::GET, &[]), None);
        assert_eq!(ask(Method::POST, &[("content-length", "200000")]), Some(413));
        assert_eq!(ask(Method::POST, &[("content-type", "text/xml")]), Some(400));
        assert_eq!(ask(Method::POST, &[("content-type", "application/json; charset=utf-8"), ("content-length", "5")]), None);
        assert_eq!(ask(Method::PUT, &[("transfer-encoding", "chunked")]), Some(411));
    }
}
