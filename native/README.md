# Rust কোর

`native/src` → `native/livo_core.wasm`, যা `utils/rustCore.js` চালায়। wasm ফাইলটা কমিট করা থাকে, তাই Render ও Docker-এ Rust লাগে না।

| Rust | ডাকে |
|---|---|
| `live_cards.rs` | `utils/liveCardParser.js` |
| `password.rs` | `utils/passwordPolicy.js` |
| `content.rs` | `utils/contentFilter.js` |
| `game_match.rs` | `services/gameThumbMatch.js` |
| `sms.rs` | `services/smsDeposit/parser.js` (টাকা পড়ার অংশ; OTP চেনা ও অচেনা SMS আন্দাজ JavaScript-এ) |
| `money.rs` | `utils/money.js` (টার্নওভার, ডিপোজিট বোনাস, ক্যাশব্যাক, রেফারেল, বাজি, কমিশন) |

সোর্স বা `native/data` বদলালে `npm run build:rust` চালিয়ে wasm ও `livo_core.source.sha256` কমিট করুন।

`tests/parity` Rust-এর ফল আগের JavaScript-এর (`tests/parity/legacy`) সাথে মেলায়। নিয়ম ইচ্ছা করে বদলালে (যেমন নতুন শব্দ যোগ) legacy কপিতেও একই বদল দিন।

টাকার সংখ্যা `native/data/money.json`-এ। `tests/unit/moneyRules.test.js` সেগুলো আটকে রাখে: একটা বদলালে টেস্ট ফেল করে।
