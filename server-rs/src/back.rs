//! COMMIT হওয়ার পরের কাজ: খোলা পাতায় জানানো, খাতা, ইমেইল, Telegram। উত্তর আটকায় না, আর যে চাইল সে চলে গেলেও শেষ হয়।
use serde_json::{json, Value};

use crate::reads::After;

/// ট্রানজ্যাকশন ধরে রাখা কাজগুলো থ্রেড বদলায় না, তাই নিজের থ্রেডে
fn later(work: impl std::future::Future<Output = ()> + Send + 'static) {
    let here = tokio::runtime::Handle::current();
    tokio::task::spawn_blocking(move || here.block_on(work));
}
pub fn after(a: After) {
    later(async move {
        if !crate::after::paid(a.kind, a.user, a.id, a.ip).await {
            eprintln!("❌ পরের কাজ হয়নি: {} user={} id={}", a.kind, a.user, a.id);
        }
    });
}
async fn run(what: Value) -> Value {
    match crate::after::take(&what).await {
        Ok(v) => v,
        Err(left) => {
            eprintln!("❌ পরের কাজ হয়নি: {left}");
            json!({})
        }
    }
}
pub fn told(what: Value) {
    if !what.is_null() {
        later(async move {
            run(what).await;
        });
    }
}
/// told(), তবে শেষ হওয়া পর্যন্ত অপেক্ষা
pub async fn account(what: Value) -> Option<Value> {
    let (done, answer) = tokio::sync::oneshot::channel();
    later(async move {
        done.send(run(what).await).ok();
    });
    answer.await.ok()
}
