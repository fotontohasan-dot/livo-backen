# Render এনভায়রনমেন্ট ভেরিয়েবল (livo-web)

`render.yaml` একটাই সার্ভিস (`livo-web`, এক ইনস্ট্যান্স) চালায়, Redis ছাড়া। তাতে `livo-shared` Environment Group সংযুক্ত করে। **গ্রুপের ভেতরের মান এই রিপোতে নেই** —
মালিক Render ড্যাশবোর্ডে (Environment Groups → `livo-shared`) বসাবেন। গ্রুপটা `render.yaml`-এ ইচ্ছাকৃতভাবে
খালি: Blueprint গ্রুপে `sync: false` সমর্থন করে না, আর ফাঁকা `""` দিলে পরের sync-এ ড্যাশবোর্ডের মান মুছে
যাওয়ার ঝুঁকি থাকে।

## SESSION_SECRET ও এনক্রিপশন কী

`utils/secretBox.js` (2FA সিক্রেট, provider key, Telegram token) **লেখে** এই ক্রমের প্রথম সেট করা কী দিয়ে:
`SETTINGS_ENCRYPTION_KEY` → `TELEGRAM_SETTINGS_KEY` → `BACKUP_ENCRYPTION_KEY` → `SESSION_SECRET`।
**পড়ার** সময় একে একে সবগুলো চেষ্টা করে। তাই `SESSION_SECRET` বদলানোর আগে পুরনো মানগুলো আলাদা কী-তে সরাতে হয়।

### ছোট (৩২ অক্ষরের কম) বা পুরোনো কী বদলানোর ধাপ
`SETTINGS_ENCRYPTION_KEY` বা `BACKUP_ENCRYPTION_KEY` ৩২ অক্ষরের কম হলে সার্ভার বুট হয় না। আগের মান না রেখে বদলালে সেভ করা তথ্য আর খোলে না।
1. আগের মান হুবহু `SETTINGS_ENCRYPTION_KEY_PREVIOUS` ও `BACKUP_ENCRYPTION_KEY_PREVIOUS`-এ রাখুন। এগুলো শুধু পড়ার জন্য, দৈর্ঘ্যের শর্ত নেই।
2. `SETTINGS_ENCRYPTION_KEY` ও `BACKUP_ENCRYPTION_KEY`-এ নতুন, আলাদা ৬৪ অক্ষরের মান দিন। একবারে সেভ করে ডিপ্লয় করুন।
3. অ্যাডমিন প্যানেল → **সিকিউরিটি স্ট্যাটাস** → **"সেভ করা মান নতুন কী-তে সরান"**। "অন্য পুরনো কী-তে" ও "খোলা যাচ্ছে না" দুটোই **০** হলে `SETTINGS_ENCRYPTION_KEY_PREVIOUS` মোছা যায়।
4. `BACKUP_ENCRYPTION_KEY_PREVIOUS` রাখুন, যতদিন পুরোনো ব্যাকআপ দরকার।

### SESSION_SECRET বদলানোর ধাপ (এই ক্রমেই)
1. `SETTINGS_ENCRYPTION_KEY` না থাকলে নতুন এলোমেলো মান (৬৪ অক্ষর) `livo-shared` গ্রুপে বসান, তারপর ডিপ্লয় করুন।
   আগে থেকে থাকলে মানটা বদলাবেন না।
2. অ্যাডমিন প্যানেল → **সিকিউরিটি স্ট্যাটাস** → **"সেভ করা মান নতুন কী-তে সরান"** চাপুন (2FA কোড লাগে)।
3. একই পাতায় "এখনো SESSION_SECRET-এ আছে", "এখনো অন্য পুরনো কী-তে আছে" ও "খোলা যাচ্ছে না" তিনটাই **০** কি না দেখুন। ০ না হলে এখানেই থামুন।
4. নতুন `SESSION_SECRET` (৬৪+ অক্ষর) গ্রুপে বসিয়ে ডিপ্লয় করুন। সবাই একবার লগআউট হবে।
5. অ্যাডমিন হিসেবে লগইন করে 2FA চলে কি না এবং গেম প্রোভাইডার পাতায় key-র পাশে "OK" দেখুন।

- `REFERRAL_CLICK_SECRET` আলাদা বসালে রেফারেল ক্লিকের হিসাব `SESSION_SECRET` বদলালেও একই থাকে (ঐচ্ছিক)।
- অপেক্ষমাণ পাসওয়ার্ড-রিসেট কোড থাকলে সেগুলো আবার নিতে হবে।
- `KYC_ENCRYPTION_KEY` ও `BACKUP_ENCRYPTION_KEY`-এ লেখা তথ্যের ফলব্যাক নেই: বসানোর পর বদলালে বা হারালে পুরনো তথ্য খোলে না।

## প্রথমবার তিনটি কী বসানো
`KYC_ENCRYPTION_KEY`, `SETTINGS_ENCRYPTION_KEY` ও `BACKUP_ENCRYPTION_KEY`-এর কোনোটা না থাকলে, ৩২ অক্ষরের কম হলে বা দুটো একই হলে production সার্ভার ওঠে না। ডিপ্লয়ের **আগে**:
1. অ্যাডমিন প্যানেল → **Backups** থেকে ব্যাকআপ নিন ও নামিয়ে রাখুন।
2. যে কী নেই সেটির জন্য নতুন এলোমেলো মান দিন (৬৪ অক্ষর, তিনটি আলাদা)। যে কী আগে থেকে আছে সেটি বদলাবেন না; দুটো একই হলে উপরের `_PREVIOUS` ধাপ মেনে একটি বদলান।
3. ডিপ্লয়ের পর অ্যাডমিন প্যানেল → **Settings** → KYC এনক্রিপশনের বোতাম চাপুন, যতক্ষণ না বাকি সংখ্যা **০** হয়। তারপর নতুন ব্যাকআপ নিন।

## সীমিত ডাটাবেস ইউজার
শুধু `APP_DB_PASSWORD` বসিয়ে ডিপ্লয় দিন: নতুন, ৩২ বা বেশি অক্ষর, শুধু ইংরেজি অক্ষর ও সংখ্যা। `DATABASE_URL`-এ হাত দেবেন না, Shell-ও লাগে না। বুটে অ্যাপ নিজেই `livo_app` ইউজার বানিয়ে তাতে চলে (`services/appRole.js`), migration চলে মালিক ইউজারে। ভেরিয়েবলটা রেখে দিন, মুছলে পরের ডিপ্লয়ে অ্যাপ আবার মালিক ইউজারে চলে।

- সফল হলে লগে `✅ সীমিত ডাটাবেস ইউজার "livo_app" প্রস্তুত` আসে।
- ব্যর্থ হলে সাইট মালিক ইউজারেই চলে ও RLS বন্ধ থাকে। লগে লাল 🔴 সতর্কতা আসে, অ্যাডমিন → সিকিউরিটি পাতাতেও লাল দেখায়।
- ফেরাতে `APP_DB_PASSWORD` মুছে ডিপ্লয় দিন।

হাতে বসানোর পুরনো উপায়ও চলে: `scripts/sql/app_role.sql` মালিক ইউজার দিয়ে চালিয়ে `DATABASE_URL`-এ `livo_app`-এর ঠিকানা, `MIGRATION_DATABASE_URL`-এ মালিক ইউজারের ঠিকানা দিন।

চালু হলে অ্যাপ লগ ও টাকার খাতা (`services/logPrivileges.js`-এর তালিকা) শুধু পড়তে ও লিখতে পারে, বদলাতে বা মুছতে পারে না।

## লগ কে দেখে, কতদিন থাকে
| লগ | কে দেখে | কতদিন |
|---|---|---|
| Render-এর সার্ভার লগ | Render অ্যাকাউন্টে যাদের ঢোকার অনুমতি আছে | Render প্ল্যান অনুযায়ী |
| `error_logs`, `bot_activity_logs`, `cron_job_logs` | অনুমতিওয়ালা অ্যাডমিন | ৯০ দিন |
| `admin_logs` | অনুমতিওয়ালা অ্যাডমিন | ৯০ দিন, মোছে আলাদা ডাটাবেস role |
| `audit_logs`, `coin_transactions`, `agent_ledger`, `withdraw_pin_logs` | অনুমতিওয়ালা অ্যাডমিন | মোছা হয় না |
| Sentry (চালু থাকলে) | Sentry অ্যাকাউন্টের সদস্য | Sentry প্ল্যান অনুযায়ী |

ইউজার সমস্যার পাতায় একটা নম্বর দেখে। সার্ভার লগে সেই নম্বর খুঁজলে আসল ত্রুটি পাওয়া যায়।

## অ্যাডমিন ঢুকতে না পারলে
`NEW_ADMIN_EMAIL` ও `NEW_ADMIN_PASSWORD` (১৪+ অক্ষর) বসিয়ে Render → `livo-web` → **Shell**-এ `npm run admin:reset -- --yes` চালান, তারপর দুটো ভেরিয়েবলই মুছুন।

## `livo-shared` গ্রুপে যা বসাবেন

| ভেরিয়েবল | বিবরণ |
|---|---|
| `SESSION_SECRET` | সেশন সাইনিং, ৬৪+ অক্ষর। বদলানোর ধাপ ওপরে। |
| `SETTINGS_ENCRYPTION_KEY` | সংরক্ষিত গোপন মানের আলাদা কী (৬৪ অক্ষর)। বসানোর পর বদলাবেন না। |
| `LARGE_WITHDRAW_ALERT` | ঐচ্ছিক; এই অঙ্ক বা বেশি উইথড্রতে Telegram অ্যালার্ট (ডিফল্ট ২০০০০)। |
| `ARGON2_WRITE` | ঐচ্ছিক; `true` দিলে নতুন পাসওয়ার্ড ও PIN Argon2id-তে জমা হয়, পুরনোগুলো সফল লগইনে বদলায় (`services/passwordHash.js`)। **দ্বিতীয় ধাপ:** আগে এই কোড ডিপ্লয় করে লগইন ও উইথড্র ঠিক দেখে তারপর বসান। তখন আগের ডিপ্লয়ে ফিরতে হলেও শুধু যে সংস্করণ দুটোই পড়তে পারে সেখানে ফিরবেন। |
| `ORIGIN_VERIFY_SECRET` | ঐচ্ছিক; শুধু CDN বসানোর পর (`docs/CLOUDFLARE.md`)। |
| `KYC_ENCRYPTION_KEY` | আবশ্যক; KYC নম্বর ও জন্মতারিখের আলাদা কী (৩২+ অক্ষর)। |
| `BACKUP_ENCRYPTION_KEY` | আবশ্যক; ব্যাকআপ ফাইলের আলাদা কী (৩২+ অক্ষর)। |
| `APP_DB_PASSWORD` | ঐচ্ছিক; সীমিত ডাটাবেস ইউজারের পাসওয়ার্ড, ৩২+ অক্ষর (ওপরে)। |
| `MIGRATION_DATABASE_URL` | ঐচ্ছিক; মালিক ডাটাবেস ইউজার, শুধু হাতে বসানোর পুরনো উপায়ে লাগে (ওপরে)। |
| `TURNSTILE_SITE_KEY`, `TURNSTILE_SECRET_KEY` | Cloudflare Turnstile (রেজিস্ট্রেশন ও সন্দেহজনক লগইন)। `TURNSTILE_HOSTNAMES` ঐচ্ছিক। |
| `RLS_TABLES` | ঐচ্ছিক; সারি-ভিত্তিক সুরক্ষার টেবিলের তালিকা। ধাপ ও ফেরানো: `docs/ROW_SECURITY.md`। |
| `PUBLIC_APP_URL` | সাইটের পাবলিক URL, production-এ অবশ্যই `https://…` (ইমেইল লিংক/টিকেট verify URL)। |
| `CANONICAL_HOST` | মূল হোস্টনেম (রিডাইরেক্ট/হোস্ট যাচাই)। |
| `ADMIN_HOST` | ঐচ্ছিক; আলাদা অ্যাডমিন ডোমেইন (যেমন `adminbet.tech`)। বসালে `/admin` জাতীয় পাথ শুধু ওই ডোমেইনে খোলে, মূল সাইটে 404। মুছে দিলে আগের মতো মূল ডোমেইনেই অ্যাডমিন ফিরে আসে (lockout fallback)। |
| `CASINO_PROVIDERS` | সক্রিয় ক্যাসিনো প্রোভাইডারের তালিকা (worker-এর casinoBootSync)। |
| `PROVIDER_<NAME>_*` | প্রতিটা প্রোভাইডারের `API_URL`, `AGENT_ID`, `SECRET`, `IPS`, `CURRENCY`, `BDT_RATE` (যেমন `PROVIDER_DB_GAMES_*`)। নাম ডাইনামিক — `services/casinoProviders/*`। |
| `WALLET_CALLBACK_<WALLET>_SECRET` / `_PUBLIC_KEY` / `_IPS` | ওয়ালেট callback যাচাই (`services/walletCallback.js`)। |
| `EMAIL_USER`, `EMAIL_PASS` | SMTP ইমেইল। |
| `SMS_API_URL`, `SMS_API_KEY` | SMS গেটওয়ে। |
| `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID`, `TELEGRAM_ADMIN_CHAT_ID`, `TELEGRAM_ADMIN_USER_IDS`, `TELEGRAM_WEBHOOK_SECRET`, `TELEGRAM_SETTINGS_KEY` | টেলিগ্রাম বট/অ্যালার্ট। `TELEGRAM_SETTINGS_KEY` এনক্রিপশন চেইনের অংশ — নতুন মান বসাবেন না। |

কোড থেকে পাওয়া অন্যান্য ঐচ্ছিক ভেরিয়েবল (প্রয়োজনে গ্রুপে যোগ করুন): `BACKUP_ENCRYPTION_KEY`, `SENTRY_DSN`,
`SENTRY_ENVIRONMENT`, `SENTRY_ENABLED`, `SSLCZ_STORE_ID`, `SSLCZ_STORE_PASSWD`, `SSLCZ_IS_LIVE`, `VAPID_PUBLIC_KEY`,
`VAPID_PRIVATE_KEY`, `VAPID_SUBJECT`, `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`, `FEED_API_KEY`, `METRICS_TOKEN`,
`SPORTS_PROVIDERS`, `BUSINESS_TIMEZONE`, `ALLOWED_ORIGINS`, `MATCH_SYNC_INTERVAL_MINUTES`,
`CASINO_SYNC_INTERVAL_MINUTES`, `BACKUP_SCHEDULE_HOURS`। (এই তালিকা `process.env.*` কোড-সার্চ থেকে; সম্পূর্ণ
তালিকা পাওয়া যাবে `grep -rhoE "process\.env\.[A-Z0-9_]+"` দিয়ে।)

## সার্ভিস-নির্দিষ্ট (গ্রুপে নয়, `render.yaml`-এ)

| ভেরিয়েবল | মান | বিবরণ |
|---|---|---|
| `REDIS_ENABLED` | `false` | Redis লাগে না। রেট-লিমিট PostgreSQL-এর `rate_limits` টেবিলে। |
| `SESSION_STORE_TYPE` | `postgres` | সেশন PostgreSQL-এর `user_sessions` টেবিলে। |
| `PROCESS_ROLE` | `all` | ওয়েব, settlement, ব্যাকআপ ও শিডিউল এক প্রসেসে। `DISABLE_BACKGROUND_WORKER` বসাবেন না। |
| `DATABASE_URL` | স্বয়ংক্রিয় | `livo-postgres` থেকে। |
| `DB_POOL_MAX` | `15` | ডিপ্লয়ের ওভারল্যাপে ~৩০; ১০০ সীমার ভেতরে। |
| `TRUST_PROXY_HOPS` | ড্যাশবোর্ড | **মালিককে জানাতে হবে**: Cloudflare + Render হলে `2`, শুধু Render হলে `1`। ড্যাশবোর্ডে বসান। |

## TRUST_PROXY_HOPS যাচাই (staging)

ভুল মান বসালে `req.ip` প্রক্সির IP হয়ে যায় (সবার রেট-লিমিট একসাথে) বা স্পুফ করা `X-Forwarded-For` গৃহীত হয়।
সেট করার পর আলাদা নেটওয়ার্ক/মোবাইল ডেটা থেকে একটা টেস্ট এন্ডপয়েন্ট (যেখান থেকে `req.ip` দেখা যায়) কল করে
নিজের আসল IP-র সাথে মিলান।

## ঐচ্ছিক টিউনিং ভেরিয়েবল (Step 2) — ডিফল্ট ঠিক আছে, না বসালেও চলে

| ভেরিয়েবল | ডিফল্ট | বিবরণ |
|---|---|---|
| `REDIS_RETRY_BASE_MS` / `REDIS_RETRY_CAP_MS` | `500` / `30000` | ক্যাশ Redis রিকানেক্ট backoff (দ্বিগুণ হয়ে ক্যাপে থামে, অনির্দিষ্টকাল রিট্রাই)। |
| `CACHE_FALLTHROUGH_CONCURRENCY` | `4` | Redis ডাউনে একসাথে সর্বোচ্চ কতগুলো ক্যাশ-মিস DB-তে যাবে (DB_POOL_MAX-এর অর্ধেকের কম রাখুন)। |
| `CACHE_FALLTHROUGH_QUEUE_MAX` | `1000` | অপেক্ষমাণ সারির সীমা; ছাড়ালে রিকোয়েস্ট shed হয়। |
| `CACHE_LOCAL_FALLBACK_TTL_SECONDS` / `CACHE_LOCAL_FALLBACK_MAX` | `5` / `500` | শুধু Redis ডাউনে ব্যবহৃত ছোট in-process ক্যাশ। |
| `API_LOG_MAX_PENDING` | `500` | API লগ enqueue-এর সীমা; ছাড়ালে লগ ফেলে দেওয়া হয় ও গোনা হয় (রিকোয়েস্ট আটকায় না)। |
| `READY_TIMEOUT_MS` | `1500` | `/ready`-র DB `SELECT 1` ও Redis `PING` টাইমআউট। |

**নোট:** `/ready` এখন Redis `PING` সাড়া না দিলে 503 দেয়। Render-এর `healthCheckPath` `/health` (তুচ্ছ) — `/ready` শুধু বাইরের প্রোব/মনিটরের জন্য।
