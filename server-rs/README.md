# Rust সার্ভার

`livo_server` একাই পুরো সাইট চালায়। একটা অনুরোধ এই ক্রমে যায় (`src/main.rs`):

1. `guard.rs`, `shield.rs`, `doorman.rs`: ব্লক করা ঠিকানা, HTTPS, আক্রমণের চিহ্ন, বট
2. `assets.rs`: CSS, JS, ছবি; `hub.rs`: সকেট
3. নিজের দরজা আছে এমন পথ: `bot.rs` (Telegram), `ewallet.rs`, `gateway.rs`, `casino.rs`, `seamless.rs`, `live.rs`, `machine.rs` (প্রোভাইডার, ফিড, হেলথ, মেট্রিক্স), `ledger.rs` (পেমেন্ট ফোন)
4. পাতা ও তথ্য পড়া; তারপর কাজ করা (POST)
5. কোনো শর্ত না মিললে `turned.rs`: `assets/routes.json`-এ লেখা পাহারা ধরে ঠিক কারণটা জানায়
6. শেষে `leaf.rs` (ছোট রুট), তাও না হলে `last.rs` (404, 500 ইত্যাদি)

| কাজ | ফাইল |
|---|---|
| লগইন, রেজিস্ট্রেশন, 2FA, পাসওয়ার্ড | `accounts.rs`, `entry.rs`, `google.rs`, `recover.rs`, `session.rs`, `totp.rs` |
| পাতা | `pages.rs`, `member.rs`, `wallet.rs`, `lobby.rs`, `reads.rs`; HTML বানায় `render.rs`, `partials.rs`, `views_*.rs` |
| ডিপোজিট, উইথড্র | `payments.rs`, `approve.rs`, `gateway.rs`, `ewallet.rs`, `sms.rs`, `ledger.rs`, `till.rs` |
| বাজি ও ফল | `bets.rs`, `matches.rs`, `settle.rs`, `judge.rs`, `feed.rs` |
| পুরস্কার, রেফারেল, টার্নওভার | `claims.rs`, `rewards.rs`, `referral.rs`, `dues.rs`, `effects.rs` |
| ক্যাসিনো | `play.rs`, `purse.rs`, `wallets.rs`, `dock.rs`, `dbg.rs`, `catalog.rs`, `sync.rs`, `vendor.rs`, `moves.rs`, `houses.rs` |
| অ্যাডমিন | `admin.rs`, `panel.rs`, `watch.rs`, `state.rs`, `desk.rs`, `cash.rs`, `shelf.rs`, `words.rs`, `tele.rs`, `keep.rs` |
| এজেন্ট | `portal.rs` |
| পেছনের কাজ | `cron.rs`, `queue.rs`, `phones.rs`, `vigil.rs`, `books.rs` (টাকার হিসাব মেলানো, শুধু পড়ে), `mail.rs`, `after.rs`, `wire.rs` (Telegram পাঠানো) |
| ডাটাবেস, ব্যাকআপ | `db.rs`, `schema.rs` ও `sql/schema.sql`, `vault.rs` |
| চালু হওয়া, হাতে চালানোর কাজ | `config.rs`, `owner.rs` (মালিকের অ্যাকাউন্ট), `rescue.rs`, `sentry.rs` |

## জেনে রাখা দরকার

- **এক ইনস্ট্যান্স।** সকেট, নিয়মিত কাজ ও ক্যাশ এক প্রসেসে; Redis নেই।
- **টেবিল বদলানো:** `sql/schema.sql`-এর শেষে বারবার চালানো যায় এমন SQL লিখুন। চালু হওয়ার সময় চলে; ব্যর্থ হলে সার্ভার ওঠে না।
- **নতুন রুট:** `assets/routes.json`-এ পাহারাসহ যোগ করুন, নইলে ঠিকানাটা 404।
- **পাতা** `partials.rs` (তালিকা `PAGES`, সাধারণ অংশ) ও `views_*.rs`-এ, সরাসরি Rust। ইউজারের দেওয়া লেখা `esc()` ছাড়া বসাবেন না। সংখ্যা ও টাকা সাজাতে `grouped()` ও `to_fixed()`।
- `.env` পড়ে রিপোর মূল ফোল্ডার থেকে; আসল পরিবেশের মান আগে।
