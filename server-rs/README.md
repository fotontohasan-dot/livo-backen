# Rust সার্ভার

`livo_server` PORT-এ শোনে, ভেতরে `node server.js` চালু করে (127.0.0.1), আর যে অনুরোধ এখনো Rust-এ নেওয়া হয়নি তা Node-এ পাঠায়।

| কে | কী |
|---|---|
| Rust | পাহারা (`src/guard.rs`): ব্লক করা IP, HTTPS ও ডোমেইন রিডাইরেক্ট, `ORIGIN_VERIFY_SECRET`, `ADMIN_ALLOWED_IPS` |
| Rust | CSS, JS, ছবি, ফন্ট, ভিডিও (`src/assets.rs`); WebSocket ও বাকি সব Node-এ পাঠানো (`src/proxy.rs`) |
| Node | সব পাতা, API, লগইন, ডাটাবেস; আক্রমণ চেনা, স্ট্রাইক গোনা ও ব্লক বসানো (`services/securityShield.js`) |

চালানো: `cd server-rs && cargo build --release && cd .. && ./server-rs/target/release/livo_server`
(`.env` পড়ে শুধু Node; PORT ও TRUST_PROXY_HOPS আসল পরিবেশে বসান।)
Docker: `docker build --target production-rust .`।

## Render-এ চালু করা

`render.yaml` এখনো শুধু Node চালায়। চালু করতে সার্ভিসে `runtime: docker` ও `dockerCommand: livo_server` বসাতে হবে,
`buildCommand` ও `startCommand` বাদ যাবে, বাকি সব একই। আগে staging-এ দেখুন।
ফেরার পথ: `dockerCommand: node server.js`।

## জানা দরকার

- Node-এর জন্য `TRUST_PROXY_HOPS` নিজে এক বাড়ে। আপনি আগের মানই রাখবেন (সর্বোচ্চ ৪)।
- Rust ব্লক তালিকা Node থেকে নেয় ১৫ সেকেন্ড পরপর, আর কেউ ৪০৩ পেলে সাথে সাথে। টাকার কলব্যাক ও হেলথচেক কখনো আটকায় না।
- ঠিকানায় না-এনকোড করা `"`, `<` বা `>` থাকলে ৪০০ যায়; Node এগুলো মেনে নিত।
- প্রোভাইডারের IP তালিকায় `127.0.0.1` রাখবেন না: Node এখন সব সংযোগ 127.0.0.1 থেকে পায় (`middleware/providerAuth.js`)।
- Node থেমে গেলে Rust-ও থামে, যাতে প্ল্যাটফর্ম দুটোই আবার চালু করে।

মেলানো: `node tests/parity/gateway.js` (দুটো পোর্টে চলা সার্ভারের উত্তর তুলনা করে)।
