//! public/ ও build/public-এর ফাইল: পুরনো কপি চলে কি না, টুকরো করে চাওয়া (ভিডিও), আর সংকোচন।
use bytes::Bytes;
use flate2::write::GzEncoder;
use hyper::header::{self, HeaderMap};
use hyper::{Method, Request, Response, StatusCode};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use crate::{file_body, full, Body};

/// (এক্সটেনশন, Content-Type, সংকোচনযোগ্য)
const TYPES: [(&str, &str, bool); 12] = [
    ("html", "text/html; charset=utf-8", true),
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
        // আপলোড ফোল্ডার চলার সময় বদলায়, তাই তালিকায় নেই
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

const VENDOR: &str = "/js/vendor/";
const LIBRARIES: [(&str, &str); 4] = [("chart.umd.min.js", "chart.js/dist/chart.umd.min.js"), ("confetti.browser.js", "canvas-confetti/dist/confetti.browser.js"), ("three.module.js", "three/build/three.module.js"), ("three.core.js", "three/build/three.core.js")];

impl Assets {
    pub fn load(root: &Path, built_js: bool) -> std::io::Result<Assets> {
        let mut found = Vec::new();
        walk(&root.join("public"), "", &mut found)?;
        if built_js {
            // প্রোডাকশনে public/-এর JS সোর্স কখনো যায় না; শুধু বিল্ড করা কপি (utils/clientJsGate.js)
            found.retain(|(url, _)| !url.ends_with(".js"));
            walk(&root.join("build/public"), "", &mut found)?;
        }
        // ব্রাউজারের বাইরের লাইব্রেরি: বিল্ড করা কপি, না থাকলে (ডেভেলপমেন্ট) প্যাকেজ থেকে
        for (name, from) in LIBRARIES {
            if let Some(p) = [root.join("build/vendor").join(name), root.join("node_modules").join(from)].into_iter().find(|p| p.is_file()) {
                found.push((format!("{VENDOR}{name}"), p));
            }
        }
        let files = found
            .into_iter()
            .filter(|(url, _)| safe_name(url))
            .filter_map(|(url, path)| {
                let ext = url.rsplit('.').next()?;
                let (_, mime, compressible) = TYPES.iter().find(|t| t.0 == ext)?;
                let base = url.rsplit('/').next()?;
                let revalidate = !url.starts_with(VENDOR) && (ext == "js" || ext == "css" || REVALIDATE.contains(&base));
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

    /// None = এই নামে কোনো ফাইল নেই
    pub async fn serve<B>(self: &Arc<Self>, req: &Request<B>) -> Option<Response<Body>> {
        let head = req.method() == Method::HEAD;
        if !head && req.method() != Method::GET {
            return None;
        }
        let h = req.headers();
        let url = req.uri().path();
        let asset = self.files.get(url)?;
        let meta = std::fs::metadata(&asset.path).ok()?;
        // ETag এক রাখতে ফাইলের সময় কাছের মিলিসেকেন্ডে গোল
        let nanos = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
        let ms = u64::try_from((nanos + 500_000) / 1_000_000).ok()?;
        let modified = UNIX_EPOCH + Duration::from_millis(ms);
        let etag = format!("W/\"{:x}-{:x}\"", meta.len(), ms);

        let cache_control = if asset.revalidate { "no-cache" } else { "public, max-age=2592000, immutable" };
        let builder = || {
            Response::builder()
                .header("X-Content-Type-Options", "nosniff")
                .header(header::CACHE_CONTROL, cache_control)
                .header(header::ACCEPT_RANGES, "bytes")
                .header(header::LAST_MODIFIED, httpdate::fmt_http_date(modified))
                .header(header::ETAG, &etag)
        };
        // হেডারের সময় সেকেন্ডে
        let since = |name: header::HeaderName| h.get(name).and_then(|v| v.to_str().ok()).and_then(|v| httpdate::parse_http_date(v).ok()).map(|t| t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()));
        let written = ms / 1000;
        let stale = h.get(header::IF_MATCH).and_then(|v| v.to_str().ok()).is_some_and(|m| m != "*" && !same_tag(m, &etag)) || (!h.contains_key(header::IF_MATCH) && since(header::IF_UNMODIFIED_SINCE).is_some_and(|t| written > t));
        if stale {
            return Response::builder().status(StatusCode::PRECONDITION_FAILED).body(full("")).ok();
        }
        let fresh = if h.contains_key(header::IF_NONE_MATCH) { not_modified(h, &etag) == Some(true) } else { !no_cache(h) && since(header::IF_MODIFIED_SINCE).is_some_and(|t| written <= t) };
        if fresh {
            return builder().status(StatusCode::NOT_MODIFIED).body(full("")).ok();
        }
        let mut builder = builder().header(header::CONTENT_TYPE, asset.mime);
        if asset.compressible {
            builder = builder.header(header::VARY, "Accept-Encoding");
        }
        let whole = h.get(header::IF_RANGE).and_then(|v| v.to_str().ok()).is_some_and(|v| if v.contains('"') { !v.contains(etag.as_str()) } else { since(header::IF_RANGE).is_none_or(|t| written > t) });
        if let Some(asked) = h.get(header::RANGE).and_then(|v| v.to_str().ok()).filter(|_| !whole) {
            match part(asked, meta.len()) {
                Part::Whole => {}
                Part::Never => return Response::builder().status(StatusCode::RANGE_NOT_SATISFIABLE).header(header::CONTENT_RANGE, format!("bytes */{}", meta.len())).body(full("")).ok(),
                Part::Some(a, z) => {
                    use tokio::io::{AsyncReadExt, AsyncSeekExt};
                    let mut file = tokio::fs::File::open(&asset.path).await.ok()?;
                    file.seek(std::io::SeekFrom::Start(a)).await.ok()?;
                    // ভিডিওর টুকরো; একসাথে সর্বোচ্চ ৪ MB, বাকিটা প্লেয়ার আবার চায়
                    let z = z.min(a + 4 * 1024 * 1024 - 1);
                    let mut bytes = vec![0; (z - a + 1) as usize];
                    file.read_exact(&mut bytes).await.ok()?;
                    return builder.status(StatusCode::PARTIAL_CONTENT).header(header::CONTENT_RANGE, format!("bytes {a}-{z}/{}", meta.len())).header(header::CONTENT_LENGTH, bytes.len()).body(full(bytes)).ok();
                }
            }
        }
        if head {
            return builder.header(header::CONTENT_LENGTH, meta.len()).body(full("")).ok();
        }
        if asset.compressible && meta.len() >= COMPRESS_MIN {
            if let Some(enc) = accepted(h)? {
                let bytes = self.packed(url, asset, enc, &etag).await?;
                return builder.header(header::CONTENT_ENCODING, enc.name()).header(header::CONTENT_LENGTH, bytes.len()).body(full(bytes)).ok();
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

enum Part {
    Whole,
    /// ফাইলের বাইরে
    Never,
    /// প্রথম ও শেষ বাইট
    Some(u64, u64),
}
/// "bytes=a-z"; একাধিক টুকরো চাইলে পুরো ফাইলই যায়
fn part(asked: &str, len: u64) -> Part {
    let Some(list) = asked.trim_start().strip_prefix("bytes=") else { return Part::Whole };
    let one = |r: &str| {
        let (a, z) = r.trim().split_once('-')?;
        let n = |s: &str| s.trim().parse::<u64>().ok();
        let (a, z) = match (n(a), n(z)) {
            (None, Some(last)) if a.trim().is_empty() => (len.saturating_sub(last), len.checked_sub(1)?),
            (Some(a), None) if z.trim().is_empty() => (a, len.checked_sub(1)?),
            (Some(a), Some(z)) => (a, z.min(len.checked_sub(1)?)),
            _ => return None,
        };
        (a <= z && a < len).then_some((a, z))
    };
    let good: Vec<(u64, u64)> = list.split(',').filter_map(one).collect();
    match good[..] {
        [] => Part::Never,
        [(a, z)] => Part::Some(a, z),
        _ => Part::Whole,
    }
}
fn no_cache(h: &HeaderMap) -> bool {
    h.get(header::CACHE_CONTROL).is_some_and(|v| v.to_str().map_or(true, |s| s.to_ascii_lowercase().contains("no-cache")))
}
fn same_tag(list: &str, etag: &str) -> bool {
    list.split(',').map(str::trim).any(|t| t == etag || etag.strip_prefix("W/") == Some(t))
}
/// পাতার পুরনো কপিটাই চলে কি না; শুধু সময় দেখে নয়
pub fn not_modified(h: &HeaderMap, etag: &str) -> Option<bool> {
    let tag = h.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok());
    Some(!no_cache(h) && tag.is_some_and(|t| t == "*" || same_tag(t, etag)))
}

/// কোন সংকোচনে পাঠানো হবে, q-মান দেখে; সমান হলে br আগে
pub fn accepted(h: &HeaderMap) -> Option<Option<Encoding>> {
    let mut quality = [None::<f32>; 3];
    let mut any = None;
    for v in h.get_all(header::ACCEPT_ENCODING).iter().filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(',')) {
        let mut bits = v.split(';').map(str::trim);
        let name = bits.next().unwrap_or("").to_ascii_lowercase();
        let q = bits.find_map(|b| b.strip_prefix("q=")).map_or(1.0, |q| q.trim().parse().unwrap_or(0.0));
        match name.as_str() {
            "br" => quality[0] = Some(q),
            "gzip" => quality[1] = Some(q),
            "identity" => quality[2] = Some(q),
            "*" => any = Some(q),
            _ => {}
        }
    }
    let of = |i: usize| quality[i].or(any).unwrap_or(0.0);
    let plain = quality[2].unwrap_or(0.0);
    Some(if of(0) > 0.0 && of(0) >= of(1) && of(0) >= plain {
        Some(Encoding::Brotli)
    } else if of(1) > 0.0 && of(1) >= plain {
        Some(Encoding::Gzip)
    } else {
        None
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use hyper::header::HeaderValue;

    #[test]
    fn parts() {
        let p = |s: &str| match part(s, 100) {
            Part::Whole => "whole".into(),
            Part::Never => "never".into(),
            Part::Some(a, z) => format!("{a}-{z}"),
        };
        assert_eq!([p("bytes=0-9"), p("bytes=90-"), p("bytes=-5"), p("bytes=50-500"), p("bytes=100-"), p("bytes=9-3"), p("bytes=0-1,5-6"), p("items=1-2")], ["0-9", "90-99", "95-99", "50-99", "never", "never", "whole", "whole"].map(String::from));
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
        assert_eq!(not_modified(&h, tag), Some(false));
        h.insert(header::IF_NONE_MATCH, HeaderValue::from_static("\"x\", \"a-b\""));
        assert_eq!(not_modified(&h, tag), Some(true));
        h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
        assert_eq!(not_modified(&h, tag), Some(false));
    }
}
