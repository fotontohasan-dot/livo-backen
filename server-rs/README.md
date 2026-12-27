# Rust সার্ভার

`livo_server` PORT-এ শোনে, ভেতরে `node server.js` চালু করে (127.0.0.1), আর যে অনুরোধ এখনো Rust-এ নেওয়া হয়নি তা Node-এ পাঠায়।

| কে | কী |
|---|---|
| Rust | পাহারা (`src/guard.rs`): ব্লক করা IP, HTTPS ও ডোমেইন রিডাইরেক্ট, `ORIGIN_VERIFY_SECRET`, `ADMIN_ALLOWED_IPS` |
| Rust | শুধু-পড়া রুট (`src/reads.rs`): `/matches/api/live`, `/api/ticker/active`, `/profile/api/balance`, `/coins/balance`, `/notifications/badges`, `/notifications/count`, `/games/api/recent-wins`, `/tournaments/api/list`, `/tournaments/api/:id/summary`, `/profile/api/vip-progress`, `/profile/daily-rewards/status`, `/profile/reward-badges`, `/profile/api/modal/{cashback,periodic,missions,freebet,contest}` (হিসাব `src/rewards.rs`-এ), `/matches/:id/markets`, `/matches/api/my-bets` (`src/matches.rs`), `/chat/status`, `/chat/history`, `/csrf-token`, `/payment/deposit/methods`, `/payment/withdraw/turnover-status` |
| Rust | পুরস্কার নেওয়া (`src/claims.rs`): চাকা, লাল খাম, সোনার ডিম, মিশন, দৈনিক ধাপ, ক্যাশব্যাক, সাপ্তাহিক, মাসিক, পয়েন্ট, ব্যাজ, টানা জয়, ফ্রি বেট, শেয়ার, VIP কার্ড, লগইন বোনাস |
| Rust | বাজি বসানো (`src/bets.rs`): `POST /matches/:id/bet`, `POST /accumulator/place`। শুধু সফল বাজি; প্রত্যাখ্যানের বার্তা, কমিশন, VIP, মিশন ও সেটেলমেন্ট Node-এ |
| Rust | লগইন-সেশন যাচাই ও মেয়াদ বাড়ানো (`src/session.rs`) |
| Rust | পাতা (`src/pages.rs`, সদস্যের পাতা ও পপ-আপ `src/member.rs`, টাকা ও ম্যাচের পাতা `src/wallet.rs`, হোম ও গেমের তালিকা `src/lobby.rs`; লগইন, রেজিস্ট্রেশন ও পাসওয়ার্ড ভোলার পাতাও, নতুন অতিথির সেশনসহ): তথ্য Rust পড়ে, HTML বানায় `src/render.rs`। `views/*.ejs` একই থাকে, ভেতরের ছোট JavaScript QuickJS-এ চলে, Node লাগে না। ফেরাতে `RUST_PAGES=false`; মেলাতে `node tests/parity/pages.js` |
| Rust | ডিপোজিট ও উইথড্র অনুমোদন বা বাতিল, একটা বা একসাথে অনেক (`src/approve.rs`); ফেরাতে `RUST_PAYMENTS=false` |
| Rust | SSLCommerz-এর IPN: গেটওয়ের কাছে যাচাই করে ডিপোজিট জমা (`src/gateway.rs`)। টাকা দেওয়া শুরু ও ব্রাউজারের success/fail/cancel-ও এখানে; লগইনের কুকিসহ ফিরলে Node। ফেরাতে `RUST_PAYMENTS=false`, মেলাতে `node tests/parity/ipn.js` (নকল গেটওয়ে, শুধু ডেভেলপমেন্ট মোডে) |
| Rust | পেমেন্ট ফোনের SMS (`src/sms.rs`): সই, ব্যালেন্সের শিকল, আর ২১টা শর্ত মিললে ডিপোজিট জমা। না মিললে, দ্বন্দ্ব, ফেরত, hold বা অচেনা SMS হলে Node; জোড়া লাগানো ও heartbeat-ও Node-এ। ফেরাতে `RUST_PAYMENTS=false`, মেলাতে `node tests/parity/sms.js` |
| Rust | bKash, Nagad, Rocket, Upay-এর কলব্যাক (`src/ewallet.rs`), শুধু ডিফল্ট নিয়মে; ভুল সই বা env-এ বদলানো নিয়মে Node। ফেরাতে `RUST_PAYMENTS=false`, মেলাতে `node tests/parity/ewallet.js` |
| Rust | ক্যাসিনোর ওয়ালেট কলব্যাক: Scorpio-র ব্যালেন্স, বাজি, জয়, বাতিল (`src/casino.rs`); DB Slots, DB eSports, Panda Sports (`src/seamless.rs`); DB Live (`src/live.rs`; বাজির রেকর্ড আর রিবেট Node-এ)। চাবি অ্যাডমিন প্যানেলের `provider_settings` থেকে, না থাকলে env (`src/settings.rs`)। সই না মিললে বা মালিককে জানাতে হলে Node মেটায়। ফেরাতে `RUST_CASINO=false`, মেলাতে `node tests/parity/casino.js`, `seamless.js` ও `live.js` |
| Rust | বাজির ফল মেটানো: অ্যাডমিন বিজয়ী বাছলে মার্কেটের সব বাজি ও অ্যাকুমুলেটর (`src/settle.rs`)। অ্যাডমিনের সেশন, অনুমতি ও দ্বিতীয় ধাপ Rust দেখে; ফেরাতে `RUST_BETS=false` |
| Rust | ডিপোজিটের অনুরোধ, উইথড্র, ডিপোজিট বাতিল, টুর্নামেন্টে ঢোকা (`src/payments.rs`)। অনুমোদন, SMS মিলানো ও গেটওয়ে Node-এ |
| Rust | রিসেট লিংক বা অ্যাডমিনের কোড দিয়ে নতুন পাসওয়ার্ড (`src/recover.rs`), শুধু সফলটা; নম্বর, ইমেইল বা ইউজার আইডি দিয়ে সরাসরি রিসেট (`src/accounts.rs` `forgot`) ও রিসেট পাতার সাপোর্ট-বার্তা। ফেরাতে `RUST_LOGIN=false`, মেলাতে `node tests/parity/recover.js` |
| Rust | নিজের তথ্য বদল (`src/edit.rs`): নাম, ফোন, কার্ড, পাসওয়ার্ড, ট্রানজেকশন পাসওয়ার্ড, উত্তোলন PIN, ডিপোজিটের সীমা, মতামত, ছবি; শুধু সফলটা। ডিভাইস থেকে লগআউট ও নিজেকে বন্ধ রাখা Node-এ। ফেরাতে `RUST_LOGIN=false`, মেলাতে `node tests/parity/edit.js` |
| Rust | ছোট কাজ (`src/chores.rs`): ডিভাইস লগআউট, নিজেকে বিরত রাখা, ইমেইল যাচাই ও আবার পাঠানো, সাপোর্ট চ্যাট শুরু, টিকেট রিজার্ভ ও টাকা দেওয়া; টিকেটের পাতা (`src/pages.rs`)। শুধু সফলটা; সকেট, Telegram, ইমেইল ও টিকেট বানানো Node-এ। ফেরাতে `RUST_LOGIN=false`, মেলাতে `node tests/parity/chores.js` |
| Rust | লগইন, রেজিস্ট্রেশন, লগআউট (`src/accounts.rs`)। CAPTCHA, ব্যান, অ্যাডমিন, 2FA, Google Node-এ |
| Rust | CSS, JS, ছবি, ফন্ট, ভিডিও (`src/assets.rs`); WebSocket ও বাকি সব Node-এ পাঠানো (`src/proxy.rs`) |
| Rust | অ্যাডমিন প্যানেলের পড়ার পাতা (`src/admin.rs`): সদস্য, বাজি, লেনদেন, সাপোর্ট, রিপোর্ট, জালিয়াতি, রোল, লগ, সেটিংস ইত্যাদি; আর `src/panel.rs`: এজেন্ট, গেম, টিকেট, লিডারবোর্ড, পেমেন্টের রিপোর্ট, চ্যাট, ফ্ল্যাগ, ভাষা, পপ-আপ, CSV/JSON নামানো। অনুমতি না থাকলে বা অস্বাভাবিক ঠিকানা হলে Node। মেলানো: `node tests/parity/admin.js` |
| Rust | অ্যাডমিন প্যানেলের কাজ (`src/desk.rs`): ব্যান, নোট, সাপোর্ট উত্তর, বাজার খোলা-বন্ধ ও অডস, বোনাস, VIP, প্রমোশন, খবর, টুর্নামেন্ট, ঘোষণা, পপ-আপ, রোল, IP নিয়ম, টেমপ্লেট, ফ্ল্যাগ, API চাবি। শুধু সফলটা; ভুল মান, অনুমতি না থাকা বা 2FA বাকি থাকলে Node। মেলানো: `node tests/parity/desk.js` |
| Rust | অ্যাডমিনের টাকা ও অ্যাকাউন্টের কাজ (`src/cash.rs`, কোড যাচাই `src/totp.rs`): টাকা যোগ-বিয়োগ, ফ্রি বেট, জমা-উত্তোলন মেটানো (API), এজেন্ট তৈরি ও ব্যালেন্স, ডিপোজিট নাম্বার, প্রোফাইল বদল, ইউজার মোছা, PIN রিসেট, অ্যাডমিন বানানো-সরানো, টিকেট ফেরত, সবাইকে নোটিফিকেশন। ভুল বা ব্যাকআপ কোড হলে Node। মেলানো: `node tests/parity/cash.js` |
| Rust | অ্যাডমিনের বিচার (`src/judge.rs`): মার্কেট ও ম্যাচ বাতিল, একক বাজি মেটানো, টুর্নামেন্টের পুরস্কার ও ফেরত, ডিপোজিট রিভার্স, আটকে থাকা রেফারেল বোনাস, একসাথে ব্যান, ম্যাচ বানানো, ক্রিকেট মার্কেট, সাইট সেটিংস |
| Rust | অ্যাডমিনের বাকি ছোট কাজ (`src/shelf.rs`): গেমের তালিকা, সাপোর্ট চ্যাট ধরা ও শেষ করা, রিসেট কোড দেখা, নতুন API key, টেমপ্লেটের নমুনা ও টেস্ট, নিজের Telegram ID, আটকে থাকা কাজ মোছা |
| Rust | SMS দিয়ে ডিপোজিট মেলানোর সেটিং (`src/till.rs`): ফোন জোড়ার কোড ও বাতিল, নাম্বারের অবস্থা, ব্যালেন্স, সীমা, sender, ফরম্যাট, গেট পিন। নাম্বার জোড়া Node করে, কারণ তখন পুরনো SMS মেলানো হয় |
| Rust | ভাষার লেখা যোগ, বদল, মোছা ও ফাইল আনা, রোলের JSON ফাইল আনা (`src/words.rs`) |
| Rust | Telegram নোটিফিকেশনের সেটিং ও বট টোকেন (`src/tele.rs`) |
| Rust | ক্রন চালু-বন্ধ, বাইরের সেবা হাতে থামানো ও চালানো, গোপন মান নতুন চাবিতে লেখা, একাধিক অ্যাকাউন্ট খোঁজা (`src/keep.rs`) |
| Rust | প্রোভাইডারের সাথে লেনদেনের তালিকা, আটকে থাকা লেনদেন হাতে নিষ্পত্তি, মন্দ দেনা, খেলার হিসাব গোনার যাচাই (`src/moves.rs`) |
| Rust | Google দিয়ে লগইন ও নতুন অ্যাকাউন্ট (`src/google.rs`); বাইরের HTTPS অনুরোধ `src/web.rs` |
| Rust | এজেন্টের ইউজারের সীমিত সাইট: খোলা পাতা, নিজের প্রোফাইল, বাজি ও লগআউট; এজেন্ট ব্লক হলে Node বের করে দেয় (`src/reads.rs` standing) |
| Rust | robots, sitemap, service worker, ভাষা বদল, অ্যাপের ফাইল ও বোনাস, ঘোষণা সরানো, API key-র `/api/v1` (`src/bits.rs`) |
| Rust | গেম খোলা (`src/play.rs`), গেমের আলাদা ওয়ালেটে জমা, ফেরত আর খেলা শেষে নিজে ফেরা (`src/purse.rs`), সদস্যের `/api/live-casino` ও `/api/db-gaming` (`src/wallets.rs`), DB Live-এর কল (`src/dock.rs`), Panda, eSports ও Slots-এর কল (`src/dbg.rs`)। বাইরের কলে সময়সীমা, সার্কিট ব্রেকার, নিজে সাসপেন্ড ও স্থায়ী-IP প্রক্সি (`src/vendor.rs`)। মেলাতে `node tests/parity/launch.js` (দুইভাবে: `*_WALLET_MODE=single` আর `transfer`) |
| Rust | প্রোভাইডারের নিয়মিত কাজ: অনিশ্চিত ট্রান্সফার, বাজির রেকর্ড (`src/sync.rs`), গেমের তালিকা ও সাসপেন্ড যাচাই (`src/catalog.rs`)। মেলাতে `node tests/parity/syncJobs.js` |
| Rust | নিয়মিত কাজ সব ২৪টা (`src/cron.rs`; টাকার `src/referral.rs`, `src/dues.rs`, `src/phones.rs`, নজরদারি `src/vigil.rs`)। `RUST_CRON=false` দিলে এগুলো, কিউ ও নিয়মিত ব্যাকআপ Node চালায়। মেলাতে `node tests/parity/moneyJobs.js` |
| Rust | কিউ (`src/queue.rs`): বাজির গৌণ হিসাব (`src/effects.rs`), জালিয়াতি খোঁজা (`src/fraud.rs`), ইমেইল (`src/mail.rs`, Brevo বা SMTP), টিকেট। মেলাতে `node tests/parity/queueWork.js` |
| Rust | সকেট: চ্যাট, নোটিফিকেশন, লাইভ খবর (`src/hub.rs`), COMMIT-এর পরের কাজ (`src/after.rs`), Telegram-এ পাঠানো (`src/wire.rs`) ও বট (`src/bot.rs`)। Node-এর খবর `/__livo/events` দিয়ে আসে। ফেরাতে `RUST_SOCKET=false`; মেলাতে `node tests/parity/live-room.js` |
| Rust | অ্যাডমিনের যে বোতামে বাইরে কল লাগে (`src/houses.rs`): গেমের তালিকা আনা, জনপ্রিয় গেম খুলে দেখা, প্রোভাইডারের চাবি বসানো, Telegram পরীক্ষা। মেলাতে `node tests/parity/houses.js` |
| Rust | ব্যাকআপ নেওয়া, নামানো, তোলা, ফেরানো, মোছা ও প্রতিদিনের ব্যাকআপ (`src/vault.rs`)। Node-এর পুরনো ফাইলও খোলে। মেলাতে `node tests/parity/vault.js` |
| Rust | ডাটাবেসের গঠন (`sql/schema.sql`, `src/schema.rs`) ও সীমিত ইউজার তৈরি; Node চালু হওয়ার আগে চলে, ব্যর্থ হলে সার্ভার চালু হয় না। শুধু এটুকু চালাতে `livo_server migrate`। মেলাতে `node tests/parity/schema.js` |
| Rust | ড্যাশবোর্ড, বিশ্লেষণ, পেমেন্ট তালিকা, কনটেস্টের প্রাইজ, অডিটের Excel, আর সার্ভার, কিউ, ক্যাশ, ক্রন, ব্যাকআপ, প্রোভাইডার, SMS ও Telegram-এর অবস্থা পাতা (`src/watch.rs`)। ডাটাবেসের হিসাব Rust-এ; Node প্রসেসের নিজের অবস্থাটুকু `middleware/gatewayReports.js` থেকে আসে |
| Rust | অ্যাডমিনের লগইন (`src/entry.rs`): পাসওয়ার্ড, দ্বিতীয় ধাপ, ব্যাকআপ কোড, বাধ্যতামূলক 2FA চালু (QR), 2FA নিশ্চিত করা ও বন্ধ, লগআউট। অডিট, ঠিকানা ব্লক ও Telegram Node করে |
| Rust | এজেন্টের নিজের পাতা (`src/portal.rs`, QR `src/qr.rs`): লগইন, 2FA ও প্রথমবারের QR, প্যানেল, নিজের ইউজার বানানো, টাকা দেওয়া-নেওয়া, ব্লক, মোছা, পাসওয়ার্ড, আর এজেন্টের ইউজারদের লগইন। ভুল পাসওয়ার্ড ও কোডের উত্তরও Rust দেয়; অচেনা লিংক, সীমা পেরোনো ও রক্ষণাবেক্ষণে Node |
| Node | সব পাতা, API, লগইন, ডাটাবেস; আক্রমণ চেনা, স্ট্রাইক গোনা ও ব্লক বসানো (`services/securityShield.js`) |

চালানো: `cd server-rs && cargo build --release && cd .. && ./server-rs/target/release/livo_server`
(`.env` পড়ে শুধু Node; PORT ও TRUST_PROXY_HOPS আসল পরিবেশে বসান।)
Docker: `docker build --target production-rust .`।

## Render-এ চালু করা

`render.yaml` এখনো শুধু Node চালায়। চালু করতে সার্ভিসে `runtime: docker` ও `dockerCommand: livo_server` বসাতে হবে,
`buildCommand` ও `startCommand` বাদ যাবে, বাকি সব একই। আগে staging-এ দেখুন।
ফেরার পথ: `dockerCommand: node server.js`।

## শুধু-পড়া রুট

Rust শুধু স্বাভাবিক সেশনের অনুরোধ মেটায়। ব্যান, অ্যাডমিন, এজেন্ট, মেয়াদ শেষ, ভুল কুকি, ব্যালেন্স বদলানো, রক্ষণাবেক্ষণ মোড বা
ডাটাবেসে সমস্যা হলে অনুরোধ Node-এ যায়। পুরোটা বন্ধ করতে: `RUST_READS=false`।

এগুলো থাকলে নিজে থেকেই বন্ধ থাকে (চালুর লগে কারণ লেখা থাকে): Redis-এ সেশন,
`TZ` UTC ছাড়া অন্য কিছু, `SESSION_SECRET` নেই। `APP_DB_PASSWORD` থাকলে Rust-ও সীমিত ডাটাবেস ইউজারেই ঢোকে, আর
`RLS_TABLES` থাকলে প্রতিটা অনুরোধে কার সারি তা নিজে বসায় (`src/db.rs`)। শুধু খালি সাইটে ব্যাকআপ ফেরানো মালিক ইউজারে চলে।

- অ্যাডমিন প্যানেলে ফিচার বা রক্ষণাবেক্ষণ বদলালে এই রুটগুলোতে সর্বোচ্চ ৫ সেকেন্ড লাগে।
- এই অনুরোধগুলো Node-এর মেট্রিক ও `[API]` লগে আসে না।
- সীমা Node-এর সমান, কিন্তু গোনা আলাদা; সীমা পেরোলে Node-এর গণনা শুরু হয়।
- ডাটাবেসে সর্বোচ্চ ৭টা বাড়তি সংযোগ লাগে (৪টা অনুরোধের, ৩টা পেছনের কাজের)।

মেলানো: `node tests/parity/reads.js` (শুধু পরীক্ষার ডাটাবেসে)।

## লগইন ও রেজিস্ট্রেশন

- ব্যর্থ চেষ্টার গোনা Node-এর একই খাতায় (`rate_limits`), আর গোনা বাড়ে পাসওয়ার্ড মেলানোর আগে। সীমা পেরোলে বা সন্দেহ হলে Node।
- ফেরাতে `RUST_LOGIN=false`। Redis চালু থাকলে বা `ARGON2_WRITE=true` হলে নিজে থেকেই Node চালায়।
- ডিভাইসের খাতা, জালিয়াতি-খোঁজা ও ইমেইল `src/after.rs`-এ।

মেলানো: `node tests/parity/accounts.js`।

## পুরস্কার নেওয়া

- প্রতিটা দাবি এক ট্রানজেকশনে। COMMIT-এর আগে কোনো সমস্যা হলে সব ফিরে যায়, আর একই অনুরোধ Node প্রথম থেকে মেটায়।
- COMMIT-এর ফল জানা না গেলে Node-এ পাঠানো হয় না, "সার্ভার ত্রুটি" দেখানো হয়, যাতে একই দাবি দুবার না চলে।
- CSRF টোকেন, Origin, সেশন, ব্যান, ফিচার-সুইচ ও মিনিটে ১০ বারের সীমা এখানেই যাচাই হয়। সন্দেহজনক বডি, ভুল টোকেন ইত্যাদি Node পায়, সে আগের মতো গোনে ও ব্লক করে।
- COMMIT-এর পরের কাজ (সকেটে জানানো, বাজির গৌণ হিসাব, নিরাপত্তা-লগ) `src/after.rs` করে; `RUST_SOCKET=false` হলে Node (`/__livo/after`, শুধু ভেতর থেকে)।
- শুধু এগুলো Node-এ ফেরাতে: `RUST_CLAIMS=false`। সংখ্যা সব `native/data/money.json`-এ, দুই পক্ষের একই।

মেলানো: `node tests/parity/claims.js` ও `node tests/parity/bets.js` (শুধু পরীক্ষার ডাটাবেসে)।

বাজি একই নিয়মে চলে; ফেরাতে `RUST_BETS=false`। ডিপোজিট ও উইথড্র: `RUST_PAYMENTS=false`, মেলানো `node tests/parity/payments.js`।

## জানা দরকার

- Node-এর জন্য `TRUST_PROXY_HOPS` নিজে এক বাড়ে। আপনি আগের মানই রাখবেন (সর্বোচ্চ ৪)।
- Rust ব্লক তালিকা Node থেকে নেয় ১৫ সেকেন্ড পরপর, আর কেউ ৪০৩ পেলে সাথে সাথে। টাকার কলব্যাক ও হেলথচেক কখনো আটকায় না।
- ঠিকানায় না-এনকোড করা `"`, `<` বা `>` থাকলে ৪০০ যায়; Node এগুলো মেনে নিত।
- প্রোভাইডারের IP তালিকায় `127.0.0.1` রাখবেন না: Node এখন সব সংযোগ 127.0.0.1 থেকে পায় (`middleware/providerAuth.js`)।
- Node থেমে গেলে Rust-ও থামে, যাতে প্ল্যাটফর্ম দুটোই আবার চালু করে।

মেলানো: `node tests/parity/gateway.js` (দুটো পোর্টে চলা সার্ভারের উত্তর তুলনা করে)।
