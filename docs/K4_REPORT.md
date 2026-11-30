# K4 — লোকাল লোড/রেজিলিয়েন্স রিপোর্ট

তারিখ: ২০২৬-১১-৩০। সব সংখ্যা সত্যিই চালিয়ে পাওয়া (কাঁচা লগ `/tmp/k4/`-এ ছিল, `scripts/loadtest/results/` git-ignored)।
কোনো সংখ্যা আন্দাজ বা বানানো নয়। যা চালানো যায়নি তা শেষে আলাদা লেখা আছে।

## পরিবেশ (এটাই সীমা)
- একটাই মেশিন: **১ CPU কোর, ~৪ GB RAM**। দুটি `node server.js` (পোর্ট ৩০০১, ৩০০২), Postgres, Redis, লোড-ক্লায়েন্ট সব একসঙ্গে।
- Postgres (লোকাল, `max_connections=100`, `pg_stat_statements` চালু), Redis ৭.০.১৫ (`connect-redis` ১১.০.০, `ioredis` ৬.১.০, `socket.io-client` ৪.৮.৪)।
- দুই প্রসেসেই `SESSION_STORE_TYPE=redis`, একই `DATABASE_URL` ও `REDIS_URL`, `DB_POOL_MAX=10`, `NODE_ENV=development`।
- আসল প্রোভাইডার/Render/staging নয়। worker প্রসেস চালানো হয়নি। এই সংখ্যা Render প্রোডাকশনের ভবিষ্যদ্বাণী নয়।

## ১. দুই প্রসেসে সেশন (আসল Redis)
| পরীক্ষা | ফল |
|---|---|
| প্রসেস A-তে রেজিস্টার/লগইন, একই কুকি দিয়ে প্রসেস B-তে `/profile/api/reward-reset` | A: 200, B: 200 (একই `secondsLeft`) |
| B-তে `/csrf-token` | `authenticated: true` |
| Redis-এ সেশন কী | `livo:sess:<id>` ধরনের, TTL ≈ ২৫,৯১,৯৮৭ সেকেন্ড (≈৩০ দিন) |
| "Session ID unknown" (দুই সার্ভার লগে, পুরো লোডে) | **০** |
| পোলিং ট্রান্সপোর্ট (`/socket.io/?transport=polling`) | `400 Transport unknown`: সার্ভার শুধু websocket নেয়, তাই একাধিক ইনস্ট্যান্সে পোলিং-sid মেলার সমস্যাই ওঠে না |

## ২. Redis restart
**ক. ডেটা হারিয়ে restart (`shutdown nosave`, ফাঁকা Redis ফিরে):**
- Redis বন্ধ থাকাকালীন `/health` টানা **200**; `/ready` দুই প্রসেসেই **503**।
- Redis ফেরার পর প্রায় ৪–৫ সেকেন্ডে `/ready` আবার 200 (দুটোতেই), **অ্যাপ রিস্টার্ট ছাড়া**।
- ফাঁকা Redis-এর পর সেশন, ক্যাশ ও rate-limit কী (`livo:sess:*`, `bet420:settings:all`, `bet420:rl:*`) নতুন করে গড়ে ওঠে।
  rate-limit গণনা শূন্য থেকে শুরু হয়।
- সেশন ডেটা হারালে: শুধু `connect.sid` কুকি দিয়ে অনুরোধ → **302 /login**। কুকিতে `livo_rt` (persistent session) থাকলে → **200**
  (পুরনো কুকি Redis flush-এর পরও সেশন ফিরিয়ে আনে)। অর্থাৎ ফিরে আসা `livo_rt` কুকির কারণে; কুকি-ছাড়া ব্যবহারকারীকে আবার লগইন করতে হয়।
- নতুন রেজিস্টার/লগইন ফাঁকা Redis-এর পরও কাজ করে (A-তে লগইন, B-তে ওই কুকি 200)।

**খ. ডেটা সংরক্ষণ সহ restart (`SHUTDOWN SAVE`, RDB ফেরত):** `dbsize` ৪৫ → ৪৬ (কী ফিরেছে), সেশন কুকি দুই প্রসেসেই 200, `/ready` 200।

## ৩. WebSocket লোড (`scripts/loadtest/ws.js`)
দুই প্রসেসে ৫০০ + ৫০০ = **১০০০ সংযোগ**, ramp ৩০০ সেকেন্ড, hold ৬০০ সেকেন্ড (মোট ৯০১ সেকেন্ড)।

| মাপ | ৩০০১ | ৩০০২ |
|---|---|---|
| সংযোগ (চেষ্টা/সফল) | ৫০০ / ৫০০ | ৫০০ / ৫০০ |
| পিক একসঙ্গে | ৫০০ | ৫০০ |
| শেষে সংযুক্ত | ৫০০ | ৫০০ |
| disconnect | ০ (০.০০%) | ০ (০.০০%) |
| reconnect | ০ | ০ |
| connect error | ০ | ০ |
| "Session ID unknown" | ০ | ০ |
| পাওয়া ইভেন্ট | ৮৬,২৬,৯৫৫ | ৮৬,২৭,১৯৫ |
| ইভেন্ট না-পাওয়া সংযোগ | ০ | ০ |

লক্ষ্য (disconnect < ১%, "Session ID unknown" = ০): দুই রানেই পূরণ। সীমা: এটা **১ কোরে ১০০০** পর্যন্ত। এর বেশি চালাইনি, তাই ঊর্ধ্বসীমা জানা নেই।
নোট: দুই ফিড-ড্রাইভার একসঙ্গে `POST /api/admin/feed-update` পাঠিয়ে ১ বার করে `HTTP 429` পেয়েছে (ফিড রুটের rate-limit)।
লোড শেষে সার্ভারের মেমরি (RSS): ≈ ২৩৯ MB ও ২৩৭ MB। সার্ভার লগে "error" শব্দ ০ বার।

## ৪. একই IP থেকে HTTP মিশ (CGNAT-সদৃশ) (`scripts/loadtest/http.js`)
`VUS=100`, ১২০ সেকেন্ড, `LOADTEST_GENERATOR_IPS=1` (সব অনুরোধ একই IP থেকে)।
- মোট অনুরোধ ১০,৮৪৩; p50 / p95 / p99 = ১.৮১ / ১৬.৭৭ / ৪০.৬৬ ms; ৫xx/নেটওয়ার্ক এরর ০.০০%।
- **৪২৯ হার ৬৯.৫৭%।** রুটভেদে: `POST /login` ৮৪.০২%, `GET /matches/api/live` ৮৫.৮৬%, `GET /` ৬৪.২২%, `GET /login` ৫৭.৭৭%, `POST /matches/:id/bet` ১৫.০৫%।
- **অর্থ:** একই IP-র পেছনে অনেক ব্যবহারকারী (CGNAT) থাকলে এই সার্ভারে তাদের বেশিরভাগ অনুরোধ 429 পাবে।
  এটা `NODE_ENV=development` রানের ফল; প্রোডাকশনে সীমা আলাদা থাকলে সংখ্যা বদলাবে, তাই প্রোডাকশন-কনফিগে (`TRUST_PROXY_HOPS` ঠিক থাকা সহ) স্টেজিং-এ আবার মাপতে হবে।

## ৫. pg_stat_statements রিপোর্ট (`scripts/loadtest/pgStatReport.js`)
- সবচেয়ে বেশি মোট সময়: ফিড আপডেটের চারটি কোয়েরি (`UPDATE matches`, `UPDATE markets`, `SELECT ... FOR UPDATE` দুটি): প্রতিটি ১৮,০২০ কল, গড় ০.০১–০.০২ ms; মোট প্রতিটি ২২৫–৪১২ ms।
- সবচেয়ে ধীর একক কল: `SELECT id, status FROM matches WHERE provider=$1 AND external_id=$2 FOR UPDATE` সর্বোচ্চ ৩৫.৯ ms (গড় ০.০২ ms)। বাকি সব সর্বোচ্চ ≤ ২.১ ms।
- ডেটা ছোট (`matches` ২০টি, `markets` ২৪০টি), তাই কোয়েরির গতি থেকে ইনডেক্সের দরকার প্রমাণ হয় না।

**ইনডেক্স প্রস্তাব (শুধু প্রস্তাব, কোনো migration লেখা হয়নি):**
- `markets`-এ শুধু `markets_pkey` আছে (এই DB-তে)। ফিডের `SELECT ... FROM markets WHERE match_id=$1 AND market_key=$2 FOR UPDATE` প্রতি আপডেটে ডাকা হয় (১৮,০২০ বার)।
  `markets(match_id, market_key)`-এ ইনডেক্স দিলে বড় ডেটায় উপকার হতে পারে। **এই ছোট ডেটায় মাপা হয়নি**, তাই স্টেজিং-এর আসল আকারের ডেটায় `EXPLAIN` করে তবেই সিদ্ধান্ত নিন।
- `matches(provider, external_id)`-এ ইউনিক ইনডেক্স (`uniq_matches_provider_external`) আগে থেকেই আছে।

## ৬. কানেকশন ও Redis মেমরি (প্রতি ৫ সেকেন্ডে স্যাম্পল, ২১৫টি)
- Postgres কানেকশন পিক: **১৩** মোট (অ্যাপের ১২), ১০০-এর সীমায় ১৩%। (দুই প্রসেস × `DB_POOL_MAX=10`)
- Redis `used_memory` পিক: **৩,৯৭৯,৩৬৮ বাইট (≈৩.৮ MB)**; সংযুক্ত ক্লায়েন্ট সর্বোচ্চ ৩১।

## যা চালানো **যায়নি / হয়নি**
- আসল Render/staging, আসল প্রোভাইডার (মক নয়), worker প্রসেস: চালানো হয়নি।
- `scripts/loadtest/drills.js` (provider/redis/web): চালাইনি (README অনুযায়ী ইন্টারেক্টিভ ও Render-নির্ভর)। Redis restart আমি হাতে করেছি (ওপরে ২), প্রোভাইডার ধীর/ফেল ও web-instance kill পরীক্ষা হয়নি।
- ১০০০-এর বেশি সংযোগ, ১ কোরের বেশি, Cloudflare/Render-এর লোড-ব্যালান্সার সহ পরিস্থিতি: পরীক্ষা হয়নি।
- `EXPLAIN` বড় ডেটায়: হয়নি।
