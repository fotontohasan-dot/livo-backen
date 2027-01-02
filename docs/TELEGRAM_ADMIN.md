# Telegram অ্যাডমিন অপারেশন

## Environment Variables (Render)

| নাম | বিবরণ |
|---|---|
| `TELEGRAM_BOT_TOKEN` | BotFather থেকে পাওয়া টোকেন |
| `TELEGRAM_WEBHOOK_SECRET` | শুধু `A-Z a-z 0-9 _ -` (যেমন `openssl rand -hex 24`) |
| `TELEGRAM_ADMIN_CHAT_ID` | নোটিফিকেশন ও কমান্ডের চ্যাট |
| `TELEGRAM_TEAM_CHAT_ID` | ঐচ্ছিক; সহকর্মীদের গ্রুপ। দিলে ডিপোজিট ও উইথড্রর অনুরোধ, আটকে থাকা ডিপোজিটের মনে করানো আর সাপোর্টের বার্তা শুধু এখানে, বাকি সব `TELEGRAM_ADMIN_CHAT_ID`-এ (ব্যাকআপ, নিরাপত্তা, লগইন, গেম, SMS অ্যাপ, অটো অনুমোদন, পাসওয়ার্ড রিসেট)। গ্রুপ বার্তা না নিলে অনুরোধ অ্যাডমিন চ্যাটে যায় |
| `TELEGRAM_ADMIN_USER_IDS` | অনুমোদিত numeric user id, কমা দিয়ে |
| `ANTHROPIC_API_KEY` | AI assistant |
| `ANTHROPIC_MODEL` | ঐচ্ছিক |
| `PUBLIC_APP_URL` | সাইটের আসল ঠিকানা; না থাকলে Render-এর `RENDER_EXTERNAL_URL` |

### কে কী করতে পারে

| চ্যাট | পেমেন্ট বাটন, সাপোর্ট রিপ্লাই, `/pending` | AI assistant (GitHub অ্যাক্সেসসহ) |
|---|---|---|
| প্রাইভেট | অ্যাডমিন চ্যাট, **অথবা** `USER_IDS`-এ থাকা user | `CHAT_ID` ও `USER_IDS` দুটোই |
| গ্রুপ | অ্যাডমিন চ্যাট বা `TEAM_CHAT_ID`, **এবং** `USER_IDS` | `CHAT_ID` ও `USER_IDS` দুটোই |

অ্যাডমিন চ্যাট = `TELEGRAM_ADMIN_CHAT_ID` (না থাকলে `TELEGRAM_CHAT_ID`)। env-এ কোনো id না থাকলে তবেই Admin প্যানেলের chat id ধরা হয়।

### পেমেন্ট বাটন: অ্যাডমিন সংযোগ

Approve/Reject বাটনে ওপরের নিয়মের সাথে আরও লাগে: চাপা Telegram অ্যাকাউন্টটা একজন সক্রিয় অ্যাডমিনের সাথে যুক্ত, এবং সেই অ্যাডমিনের `payments_approve` / `payments_reject` অনুমতি আছে। প্রতি ক্লিকে ডাটাবেস থেকে দেখা হয়।

যুক্ত করতে: অ্যাডমিন প্যানেল → **Telegram** → **আমার Telegram যুক্ত করুন** (`/admin/telegram/my-link`) → নিজের Telegram user ID ও 2FA কোড → সেভ। প্রত্যেক অ্যাডমিন শুধু নিজেরটা যুক্ত করতে পারে।

2FA কোড লাগে শুধু ID যুক্ত করা, বদলানো বা সরানোর সময়; Approve/Reject চাপলে আর কোড চাওয়া হয় না। যুক্ত অ্যাডমিনের 2FA চালু থাকতে হবে, বন্ধ করলে বাটনও বন্ধ হয়।

## Webhook রেজিস্টার

অ্যাপ বুট হলে স্বয়ংক্রিয় হয়। হাতে করতে (Render Shell):

```bash
npm run telegram:webhook            # ${PUBLIC_APP_URL}/api/telegram/webhook + secret_token
npm run telegram:webhook -- --info  # বর্তমান অবস্থা
```

## ব্যবহার

- **ডিপোজিট/উইথড্র:** নোটিফিকেশনের Approve/Reject বাটন চাপুন। উইথড্র Approve করার **আগে** টাকা পাঠান।
- **সাপোর্ট:** `🎫 SUPPORT` মেসেজে Reply দিন, অথবা `/reply <userId> <উত্তর>`।
- **অপেক্ষমাণ তালিকা:** `/pending` লিখলে বাটনসহ আসে।
- **AI:** অন্য যেকোনো মেসেজের উত্তর Claude দেয়।

## জানা দরকার

- রিকোয়েস্ট থাকে `payment_requests` টেবিলে (`type` = deposit/withdraw), সাপোর্ট `chat_messages`-এ। নতুন মাইগ্রেশন লাগে না।
- Admin প্যানেলে (অ্যাডমিন প্যানেল → **Telegram**) সেভ করা bot token থাকলে সেটাই ব্যবহার হয় (webhook-ও ওই বটে বসে)।
- বাটন বন্ধ থাকার কারণ (যেমন অবৈধ webhook secret) নোটিফিকেশনেই লেখা থাকে।
- অ্যাডমিন তালিকা ছোট রাখুন ও Telegram-এ 2FA চালু রাখুন।
- পেমেন্ট বাটনের অ্যাকশন `audit_logs`-এ যুক্ত অ্যাডমিনের নামে, বাকিগুলো `TELEGRAM:<userId>` নামে লেখা হয়।

## ফাইল

| ফাইল | কাজ |
|---|---|
| `server-rs/src/bot.rs` | Webhook, secret যাচাই |
| `server-rs/src/bot.rs` | বাটন, সাপোর্ট রিপ্লাই, রাউটিং |
| `server-rs/src/wire.rs` | অ্যাডমিন নোটিফিকেশন |
| `server-rs/src/bot.rs` | অনুমোদনের নিয়ম |
| `server-rs/src/wire.rs` | `sendTelegramMessage` |
| `server-rs/src/bot.rs` | Webhook সেটআপ |
| `server-rs/src/bot.rs` | Claude AI assistant |

## লাইভ চ্যাট মেনু ও রিপোর্ট ফর্ম

- `/chat`-এ আগে ক্যাটাগরি মেনু আসে; সব অপশন লাইভ এজেন্টের কাছে যায় (ওয়েবসাইট চ্যাটে কোনো AI নেই)।
- জমা/উত্তোলন সমস্যায় ফর্ম: প্রেরকের নম্বর, রিসিভার নম্বর, ট্রানজ্যাকশন আইডি, সময় (বাংলাদেশ সময়)। উত্তোলনে প্রেরকের নম্বর ও ট্রানজ্যাকশন আইডি ঐচ্ছিক। ক্যাটাগরি ও বাধ্যতামূলক ঘর: `server-rs/src/recover.rs`।
- তথ্য `support_reports` টেবিল ও চ্যাট হিস্ট্রিতে জমা হয়, তারপর Telegram-এ যায়; নোটিফিকেশনে Reply দিলে ইউজার ওয়েবসাইটে উত্তর পান।
- ফর্ম/মেনু রিকোয়েস্টের সীমা: ইউজারপ্রতি ১০ মিনিটে ১০টি।

