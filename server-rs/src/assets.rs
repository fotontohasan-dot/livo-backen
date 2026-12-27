//! public/ ও build/public-এর ফাইল। এখানে শুধু সেই অনুরোধ মেটানো হয় যার উত্তর Node-এর সাথে নিশ্চিত এক;
//! বাকি সবকিছুতে None, অর্থাৎ Node ঠিক করবে (ফায়ারওয়াল, রিডাইরেক্ট, ৪০৪, Range)।
use bytes::Bytes;
use flate2::write::GzEncoder;
use hyper::header::{self, HeaderMap, HeaderValue};
use hyper::{Method, Request, Response, StatusCode};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use crate::{file_body, full, Body};

/// (এক্সটেনশন, Content-Type, সংকোচনযোগ্য)। এর বাইরের ফাইল Node দেয়।
const TYPES: [(&str, &str, bool); 11] = [
    ("css", "text/css; charset=utf-8", true),
    ("js", "text/javascript; charset=utf-8", true),
    ("json", "application/json; charset=utf-8", true),
    ("svg", "image/svg+xml", true),
    ("ico", "image/vnd.microsoft.icon", true),
    ("txt", "text/plain; charset=utf-8", true),
    ("webp", "image/webp", false),
    ("png", "image/png", false),
    ("jpg", "image/jpeg", false),
    ("woff2", "font/woff2", false),
    ("mp4", "video/mp4", false),
];
const COMPRESS_MIN: u64 = 1024;
const READ_WHOLE: u64 = 256 * 1024;
const REVALIDATE: [&str; 3] = ["pwa.js", "manifest.json", "admin-manifest.json"];

struct Asset {
    path: PathBuf,
    mime: &'static str,
    compressible: bool,
    revalidate: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Encoding {
    Brotli,
    Gzip,
}
impl Encoding {
    pub fn name(self) -> &'static str {
        match self {
            Encoding::Brotli => "br",
            Encoding::Gzip => "gzip",
        }
    }
}

/// (ফাইল, সংকোচন) → (ফাইলের ETag, সংকুচিত বাইট)
type Packed = HashMap<(String, Encoding), (String, Bytes)>;

type Job = (PathBuf, Encoding, tokio::sync::oneshot::Sender<std::io::Result<Bytes>>);

pub struct Assets {
    files: HashMap<String, Asset>,
    packed: Mutex<Packed>,
    /// সংকোচনের একমাত্র থ্রেড। প্রতিটায় কয়েক MB লাগে; অনেক থ্রেডে করলে প্রতিটা নিজের মেমরি ধরে রাখে।
    packer: tokio::sync::Mutex<std::sync::mpsc::Sender<Job>>,
}

fn safe_name(p: &str) -> bool {
    p.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_' | b'.')) && !p.contains("/.") && !p.contains("..") && !p.contains("//")
}

fn walk(dir: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) -> std::io::Result<()> {
    for e in std::fs::read_dir(dir)? {
        let e = e?;
        let Ok(name) = e.file_name().into_string() else { continue };
        let url = format!("{prefix}/{name}");
        // আপলোড ফোল্ডার চলার সময় বদলায়, তাই Node-এর হাতে
        if url == "/uploads" {
            continue;
        }
        let kind = e.file_type()?;
        if kind.is_dir() {
            walk(&e.path(), &url, out)?;
        } else if kind.is_file() {
            out.push((url, e.path()));
        }
    }
    Ok(())
}

impl Assets {
    pub fn load(root: &Path, built_js: bool) -> std::io::Result<Assets> {
        let mut found = Vec::new();
        walk(&root.join("public"), "", &mut found)?;
        if built_js {
            // প্রোডাকশনে public/-এর JS সোর্স কখনো যায় না; শুধু বিল্ড করা কপি (utils/clientJsGate.js)
            found.retain(|(url, _)| !url.ends_with(".js"));
            walk(&root.join("build/public"), "", &mut found)?;
        }
        let files = found
            .into_iter()
            .filter(|(url, _)| safe_name(url))
            .filter_map(|(url, path)| {
                let ext = url.rsplit('.').next()?;
                let (_, mime, compressible) = TYPES.iter().find(|t| t.0 == ext)?;
                let base = url.rsplit('/').next()?;
                let revalidate = ext == "js" || ext == "css" || REVALIDATE.contains(&base);
                Some((url.clone(), Asset { path, mime, compressible: *compressible, revalidate }))
            })
            .collect();
        let (packer, jobs) = std::sync::mpsc::channel::<Job>();
        std::thread::Builder::new().name("packer".into()).spawn(move || {
            for (path, enc, reply) in jobs {
                let _ = reply.send(std::fs::read(path).and_then(|raw| compress(&raw, enc, 9))); // একবার বানিয়ে মেমরিতে থাকে, তাই Node-এর মান ৪-এর বদলে বেশি
            }
        })?;
        Ok(Assets { files, packed: Mutex::default(), packer: tokio::sync::Mutex::new(packer) })
    }

    pub fn len(&self) -> usize {
        self.files.len()
    }

    pub async fn serve<B>(self: &Arc<Self>, req: &Request<B>) -> Option<Response<Body>> {
        if req.method() != Method::GET || !plain_query(req.uri().query()) {
            return None;
        }
        let h = req.headers();
        if h.contains_key(header::RANGE) || h.contains_key(header::IF_RANGE) || h.contains_key(header::IF_MATCH) || h.contains_key(header::IF_UNMODIFIED_SINCE) {
            return None;
        }
        let url = req.uri().path();
        let asset = self.files.get(url)?;
        let meta = std::fs::metadata(&asset.path).ok()?;
        // Node ফাইলের সময় কাছের মিলিসেকেন্ডে গোল করে; ETag এক রাখতে এখানেও তাই
        let nanos = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
        let ms = u64::try_from((nanos + 500_000) / 1_000_000).ok()?;
        let modified = UNIX_EPOCH + Duration::from_millis(ms);
        let etag = format!("W/\"{:x}-{:x}\"", meta.len(), ms);

        let cache_control = if asset.revalidate { "no-cache" } else { "public, max-age=2592000, immutable" };
        let builder = Response::builder()
            .header("X-Content-Type-Options", "nosniff")
            .header(header::CACHE_CONTROL, cache_control)
            .header(header::ACCEPT_RANGES, "bytes")
            .header(header::LAST_MODIFIED, httpdate::fmt_http_date(modified))
            .header(header::ETAG, &etag);
        match not_modified(h, &etag) {
            Some(true) => return builder.status(StatusCode::NOT_MODIFIED).body(full("")).ok(),
            Some(false) => {}
            None => return None,
        }
        let mut builder = builder.header(header::CONTENT_TYPE, asset.mime);
        if asset.compressible {
            builder = builder.header(header::VARY, "Accept-Encoding");
            if meta.len() >= COMPRESS_MIN {
                if let Some(enc) = accepted(h)? {
                    let bytes = self.packed(url, asset, enc, &etag).await?;
                    return builder.header(header::CONTENT_ENCODING, enc.name()).header(header::CONTENT_LENGTH, bytes.len()).body(full(bytes)).ok();
                }
            }
        }
        if meta.len() <= READ_WHOLE {
            // ছোট ফাইল OS-এর ক্যাশ থেকে একবারে পড়া, আলাদা থ্রেডে পাঠানোর চেয়ে সস্তা
            let bytes = std::fs::read(&asset.path).ok()?;
            return builder.header(header::CONTENT_LENGTH, bytes.len()).body(full(bytes)).ok();
        }
        let file = tokio::fs::File::open(&asset.path).await.ok()?;
        builder.header(header::CONTENT_LENGTH, meta.len()).body(file_body(file, meta.len())).ok()
    }

    async fn packed(self: &Arc<Self>, url: &str, asset: &Asset, enc: Encoding, etag: &str) -> Option<Bytes> {
        let key = (url.to_string(), enc);
        if let Some(bytes) = self.ready(&key, etag) {
            return Some(bytes);
        }
        let packer = self.packer.lock().await; // একই ফাইল দুবার বানানো হয় না
        if let Some(bytes) = self.ready(&key, etag) {
            return Some(bytes);
        }
        let (reply, done) = tokio::sync::oneshot::channel();
        packer.send((asset.path.clone(), enc, reply)).ok()?;
        let bytes = done.await.ok()?.ok()?;
        self.packed.lock().ok()?.insert(key, (etag.to_string(), bytes.clone()));
        Some(bytes)
    }

    fn ready(&self, key: &(String, Encoding), etag: &str) -> Option<Bytes> {
        self.packed.lock().ok()?.get(key).filter(|(tag, _)| tag == etag).map(|(_, b)| b.clone())
    }
}

pub fn compress(raw: &[u8], enc: Encoding, brotli_quality: u32) -> std::io::Result<Bytes> {
    let mut out = Vec::new();
    match enc {
        Encoding::Brotli => {
            let mut w = brotli::CompressorWriter::new(&mut out, 4096, brotli_quality, 18);
            w.write_all(raw)?;
            w.flush()?;
        }
        Encoding::Gzip => {
            let mut w = GzEncoder::new(&mut out, flate2::Compression::new(8));
            w.write_all(raw)?;
            w.finish()?;
        }
    }
    out.shrink_to_fit();
    Ok(out.into())
}

/// খালি বা শুধু ?v=<ভার্সন>। অন্য কিছু থাকলে Node-এর URL-স্ক্যান দেখবে।
fn plain_query(q: Option<&str>) -> bool {
    match q {
        None | Some("") => true,
        Some(q) => q.strip_prefix("v=").is_some_and(|v| v.len() <= 80 && v.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-')) && !v.contains("..")),
    }
}

/// None = এখানে ঠিক করা হবে না
pub fn not_modified(h: &HeaderMap, etag: &str) -> Option<bool> {
    let tag = h.get(header::IF_NONE_MATCH);
    if tag.is_none() && !h.contains_key(header::IF_MODIFIED_SINCE) {
        return Some(false);
    }
    if h.get(header::CACHE_CONTROL).is_some_and(|v| v.to_str().map_or(true, |s| s.to_ascii_lowercase().contains("no-cache"))) {
        return Some(false);
    }
    let tag = tag?.to_str().ok()?; // শুধু If-Modified-Since থাকলে Node
    Some(tag == "*" || tag.split(',').map(str::trim).any(|t| t == etag || etag.strip_prefix("W/") == Some(t)))
}

/// বাইরের None = q-মান বা অচেনা কিছু আছে, Node দেখবে। ভেতরের None = সংকোচন ছাড়া।
pub fn accepted(h: &HeaderMap) -> Option<Option<Encoding>> {
    let mut values = h.get_all(header::ACCEPT_ENCODING).iter();
    let Some(v) = values.next().map(HeaderValue::to_str) else { return Some(None) };
    let v = v.ok()?;
    if values.next().is_some() || v.contains(';') || v.contains('*') {
        return None;
    }
    let list: Vec<String> = v.split(',').map(|s| s.trim().to_ascii_lowercase()).collect();
    if list.iter().any(|x| x == "br") {
        Some(Some(Encoding::Brotli))
    } else if list.iter().any(|x| x == "gzip") {
        Some(Some(Encoding::Gzip))
    } else {
        Some(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_harmless_queries_stay_here() {
        for q in [None, Some(""), Some("v=dev"), Some("v=458561a.b_c-1")] {
            assert!(plain_query(q), "{q:?}");
        }
        for q in ["v=../x", "v=1&x=2", "v=<script>", "x=1", "v=%27", "v=a b"] {
            assert!(!plain_query(Some(q)), "{q}");
        }
    }

    #[test]
    fn hidden_or_odd_names_are_never_indexed() {
        assert!(safe_name("/css/style.css"));
        for n in ["/.env", "/a/.git", "/a/../b.css", "/a b.css", "/ক.css", "/a//b.css"] {
            assert!(!safe_name(n), "{n}");
        }
    }

    #[test]
    fn conditional_requests() {
        let tag = "W/\"a-b\"";
        let mut h = HeaderMap::new();
        assert_eq!(not_modified(&h, tag), Some(false));
        h.insert(header::IF_MODIFIED_SINCE, HeaderValue::from_static("Sat, 26 Dec 2026 08:27:18 GMT"));
        assert_eq!(not_modified(&h, tag), None);
        h.insert(header::IF_NONE_MATCH, HeaderValue::from_static("\"x\", \"a-b\""));
        assert_eq!(not_modified(&h, tag), Some(true));
        h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
        assert_eq!(not_modified(&h, tag), Some(false));
    }
}
