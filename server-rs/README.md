# Rust সার্ভার

`livo_server` PORT-এ শোনে, ভেতরে `node server.js` চালু করে (127.0.0.1), আর যে অনুরোধ এখনো Rust-এ নেওয়া হয়নি তা Node-এ পাঠায়।

| কে | কী |
|---|---|
| Rust | CSS, JS, ছবি, ফন্ট, ভিডিও (`src/assets.rs`), WebSocket ও বাকি সব Node-এ পাঠানো (`src/proxy.rs`) |
| Node | সব পাতা, API, লগইন, ওয়ালেট, পেমেন্ট, ফায়ারওয়াল, ডাটাবেস |

চালানো: `cd server-rs && cargo build --release && cd .. && ./server-rs/target/release/livo_server`
(`.env` পড়ে শুধু Node; PORT ও TRUST_PROXY_HOPS আসল পরিবেশে বসান।)
Docker: `docker build --target production-rust .`। `render.yaml` এখনো শুধু Node চালায়।

## জানা দরকার

- Node-এর জন্য `TRUST_PROXY_HOPS` নিজে এক বাড়ে। আপনি আগের মানই রাখবেন (সর্বোচ্চ ৪)।
- Node কোনো IP-কে ৪০৩ দিলে ৬০ সেকেন্ড তার ফাইলের অনুরোধও Node ঠিক করে, তাই ব্লক ফাইলেও চলে। ব্লক হওয়া IP শুধু ফাইল চাইলে (কোনো পাতা না খুলে) ফাইলটা পায়।
- ঠিকানায় না-এনকোড করা `"`, `<` বা `>` থাকলে ৪০০ যায়; Node এগুলো মেনে নিত।
- `ORIGIN_VERIFY_SECRET` বসানো থাকলে সব অনুরোধ Node-এ যায়।
- প্রোভাইডারের IP তালিকায় `127.0.0.1` রাখবেন না: Node এখন সব সংযোগ 127.0.0.1 থেকে পায় (`middleware/providerAuth.js`)।
- Node থেমে গেলে Rust-ও থামে, যাতে প্ল্যাটফর্ম দুটোই আবার চালু করে।

মেলানো: `node tests/parity/gateway.js` (দুটো পোর্টে চলা সার্ভারের উত্তর তুলনা করে)।
