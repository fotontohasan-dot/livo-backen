//! সার্ভারের গুরুতর ভুল Sentry-তে পাঠানো (services/sentry.js)। SENTRY_DSN না থাকলে কিছুই হয় না, আর পাঠানো না গেলেও সাইট থামে না।
use serde_json::{json, Value};
use std::sync::LazyLock;
use std::time::Duration;

struct Line {
    host: String,
    path: String,
    key: String,
}
fn read(dsn: &str) -> Option<Line> {
    let u = crate::web::Url::read(dsn).filter(|u| u.tls)?;
    let key = u.login?.split(':').next()?.to_string();
    let (front, project) = u.path.trim_end_matches('/').rsplit_once('/')?;
    (!project.is_empty() && project.bytes().all(|b| b.is_ascii_digit())).then(|| Line { host: u.host.into(), path: format!("{front}/api/{project}/envelope/"), key })
}
static LINE: LazyLock<Option<Line>> = LazyLock::new(|| {
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    (!var("SENTRY_ENABLED").eq_ignore_ascii_case("false")).then(|| read(&var("SENTRY_DSN")))?
});
pub fn on() -> bool {
    LINE.is_some()
}
fn envelope(message: &str, extra: &Value, id: &str, now: &str, dsn_release: (&str, &str)) -> String {
    let event = json!({ "event_id": id, "timestamp": now, "platform": "other", "level": "error", "logger": "livo", "server_name": "livo", "environment": dsn_release.0, "release": format!("bet420-backend@{}", dsn_release.1),
        "exception": { "values": [{ "type": "Error", "value": message }] }, "extra": extra });
    format!("{}\n{}\n{event}\n", json!({ "event_id": id, "sent_at": now }), json!({ "type": "event", "content_type": "application/json" }))
}
pub fn error(message: &str, extra: Value) {
    let Some(l) = LINE.as_ref() else { return };
    let Some(id) = crate::accounts::random_hex(16) else { return };
    let first = |keys: &[&str], usual: &str| keys.iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty()).unwrap_or_else(|| usual.into());
    let (place, release) = (first(&["SENTRY_ENVIRONMENT", "NODE_ENV"], "development"), first(&["SENTRY_RELEASE", "RENDER_GIT_COMMIT"], &crate::state::VERSION));
    let body = envelope(&crate::redact::text(message), &crate::redact::details(&extra), &id, &crate::wire::now_iso(), (&place, &release));
    let path = format!("{}?sentry_version=7&sentry_client=livo%2F1&sentry_key={}", l.path, l.key);
    let Ok(rt) = tokio::runtime::Handle::try_current() else { return };
    rt.spawn(async move {
        let r = crate::web::Ask { host: &l.host, path: &path, body: Some(("application/x-sentry-envelope", body)), wait: Duration::from_secs(8), fake: crate::web::fake("SENTRY_FAKE_PORT") }.send().await;
        match r {
            Ok((s, _)) if (200..300).contains(&s) => {}
            Ok((s, _)) => eprintln!("Sentry নেয়নি: HTTP {s}"),
            Err(e) => eprintln!("Sentry-তে পৌঁছানো যায়নি: {e}"),
        }
    });
}
/// কোথাও কোড হঠাৎ থামলে সেটাও
pub fn watch() {
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        usual(p);
        error(&format!("panic: {p}"), json!({ "source": "panic" }));
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn address() {
        let l = read("https://abc@o1.ingest.sentry.io/42").unwrap();
        assert_eq!((l.host.as_str(), l.path.as_str(), l.key.as_str()), ("o1.ingest.sentry.io", "/api/42/envelope/", "abc"));
        assert!(read("http://abc@x.test/42").is_none() && read("https://x.test/42").is_none() && read("https://a@x.test/abc").is_none());
        assert_eq!(envelope("x", &json!({}), "i", "t", ("e", "r")).lines().count(), 3);
    }
}
