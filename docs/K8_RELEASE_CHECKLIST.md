# K8 — রিলিজ চেকলিস্ট (ফোনে পড়ার মতো, ধাপে ধাপে)

কোনো লম্বা SQL বা Render Shell-এ কপি-পেস্ট লাগে না। সব ধাপ ড্যাশবোর্ড বা অ্যাডমিন পাতা থেকে।
এখানে কোনো পাসওয়ার্ড/কী-এর মান নেই, শুধু নাম।

> নোট: `docs/RUNBOOK.md` Docker Compose ও পুরনো নামের (Bet420) ধাপে লেখা। Render-এ চললে নিচের ধাপ ধরুন;
> RUNBOOK-এর ব্যাকআপ/রিস্টোর ব্যাখ্যা (ধারা ৭–৮) এখনও খাটে।

---

## (ক) রিলিজের আগে DB ব্যাকআপ

1. অ্যাডমিনে `/admin/backups` খুলুন (permission: `backups_manage`)।
2. রিলিজের ঠিক আগে একটা **ম্যানুয়াল ব্যাকআপ** নিন (RUNBOOK ধারা ১০ এটাই বলে)।
3. তালিকায় নতুন সারির অবস্থা `completed` কিনা দেখুন; ব্যর্থ হলে error column পড়ুন।
4. ফাইলটি `/admin/backups/:id/download` দিয়ে নামিয়ে ফোনের বাইরে (নিজের নিরাপদ জায়গায়) রাখুন।

**সাবধান:** ব্যাকআপ ফাইল `BACKUP_DIR`-এ (সার্ভারের লোকাল ডিস্ক) লেখা হয় (`services/backupManager.js`)।
`render.yaml`-এ ডিস্ক বা `BACKUP_DIR` নেই। তাই ডিপ্লয়/রিস্টার্টে ফাইল হারাতে পারে। ডাউনলোড করে বাইরে রাখা তাই জরুরি।
Render Postgres-এর নিজস্ব ব্যাকআপ আছে কিনা ড্যাশবোর্ডে দেখুন (আমি যাচাই করিনি)।

**ফেরত (restore):** `/admin/backups` → নির্দিষ্ট ব্যাকআপে **Restore**।
- আগে SHA-256 checksum যাচাই হয়; না মিললে রিস্টোর বাতিল।
- রিস্টোর **নন-ডেস্ট্রাক্টিভ**: শুধু অনুপস্থিত সারি যোগ করে, বিদ্যমান সারি মোছে/বদলায় না।
  তাই "ভুল ডেটা মুছে ফেলতে" রিস্টোর কাজে লাগবে না।

**Restore drill — এই টেস্টগুলো পাস থাকলে নিশ্চিন্ত (`tests/backup-restore.test.js`):**
- ব্যাকআপ ফাইল তৈরি হয়, খালি নয়, checksum মেলে।
- ডাম্পে ইউজার, সেটিংস ও পেমেন্ট ডেটা থাকে; session টেবিল বাদ যায়।
- checksum না মিললে রিস্টোর বাতিল।
- ইউজার, ওয়ালেট লেজার ও সেটিংস তিনটাই রিস্টোর হয়।
- পরে আসা রেফারার ও রেফার করা ইউজারের লিংক ঠিক থাকে।
- কাস্টম role সহ স্টাফ অ্যাকাউন্ট হারায় না।
- ট্রাভার্সাল/সিমলিংক ফাইলনেম দিয়ে রিস্টোর করা যায় না।

---

## (খ) Rollback

1. Render ড্যাশবোর্ড → `livo-web` → আগের known-good কমিট **ম্যানুয়াল ডিপ্লয়**।
2. `livo-worker`-এও একই কমিট ডিপ্লয় করুন (দুটো আলাদা কোডে থাকলে ভুল হবে)।
3. `/health` ও `/ready` দুটোই 200 কিনা দেখুন।

**যা rollback-এ ফেরে না (কোড ফিরলেও ডেটা থাকে):**
- মাইগ্রেশন শুধু যোগ করে; পুরনো কোডে ফিরলে বাড়তি কলাম/ইনডেক্স থেকে যায়।
- `system_diagnostics_manage` অনুমতি: `migrations.js` (লাইন ২০৭৬–২০৮৫) `super_admin` ছাড়া সব role থেকে এটা **সরিয়ে** দেয়
  এবং `super_admin`-এ বসায়। সরানো অনুমতি আপনাআপনি ফেরে না; লাগলে হাতে role-এ দিতে হবে।
- `turnover_rules_2x_5x_applied` (`migrations.js` ~২৯৭৩): একবারই চলে, টার্নওভার নিয়ম বসায় (ডিপোজিট ২x, বোনাস ৫x, ফ্রি বেট ৫x)।
  মার্কার থাকলে আর চলে না। কোড rollback করলেও সেটিং-এর মান ফেরে না।
- `reward_amounts_v2_applied` (`migrations.js` ~২৯৮৫): একবারই চলে, পুরনো পুরস্কারের অঙ্ক কমিয়ে নতুন মানে বদলায়
  (দৈনিক টায়ার ও কিছু মিশন)। শুধু সেই সারি বদলায় যার মান তখনও পুরনো ছিল। ফেরানো যায় না।
- যেকোনো ক্লিনআপ/ডেটা-সংশোধন যা সারি বদলায় বা মোছে: ব্যাকআপ রিস্টোর ওগুলো ফেরাবে না (ওপরে নন-ডেস্ট্রাক্টিভ দেখুন)।
  তাই ডেটা-বদলানো কাজের **আগে** ব্যাকআপ নিন।

---

## (গ) DB পাসওয়ার্ড রোটেট (Render ড্যাশবোর্ডে)

`SECURITY_INCIDENT.md` (ধাপ ১) ও `docs/ENV_RENDER.md` মিলিয়ে:
1. Render ড্যাশবোর্ডে `livo-postgres`-এর credential রোটেট করুন।
2. `DATABASE_URL` আপডেট করুন (`livo-web` ও `livo-worker` দুটোতেই; `render.yaml` ডেটাবেস থেকে স্বয়ংক্রিয় নেয়,
   তবু রোটেটের পর দুই সার্ভিসে নতুন মান পৌঁছেছে কিনা দেখুন)।
3. দুই সার্ভিস রিস্টার্ট করুন; `/ready` 200 দেখুন।
4. সাইটে লগইন করে একটা সাধারণ পাতা খুলে দেখুন।

**`SESSION_SECRET` কখনো রোটেট করবেন না।** `utils/secretBox.js` এনক্রিপশন কী না থাকলে `SESSION_SECRET` ধরে; বদলালে
DB-তে এনক্রিপ্ট করা সিক্রেট (যেমন 2FA) আর খুলবে না। `SETTINGS_ENCRYPTION_KEY`-এও নতুন মান বসাবেন না (`docs/ENV_RENDER.md`)।
(`SECURITY_INCIDENT.md` ২০২৬-০৮-২৯-এর ঘটনায় এটা রোটেট করার কথা বলেছে; এই ডকের নিয়ম পরবর্তী।
ঘটনার সেই রোটেট এখন আর করবেন না।)

---

## (ঘ) প্রোডাকশন env গ্রুপ `livo-shared`-এর কী-তালিকা (শুধু নাম)

`docs/ENV_RENDER.md` থেকে। web ও worker দুজনেই পড়ে।
- `SESSION_SECRET`
- `SETTINGS_ENCRYPTION_KEY` (ঐচ্ছিক; নিয়ম ওপরে)
- `PUBLIC_APP_URL`, `CANONICAL_HOST`
- `RAPIDAPI_KEY`, `CRICKET_API_KEY`
- `CASINO_PROVIDERS`
- `PROVIDER_<NAME>_API_URL`, `_AGENT_ID`, `_SECRET`, `_IPS`, `_CURRENCY`, `_BDT_RATE`
- `WALLET_CALLBACK_<WALLET>_SECRET`, `_PUBLIC_KEY`, `_IPS`
- `CLOUDINARY_CLOUD_NAME`, `CLOUDINARY_API_KEY`, `CLOUDINARY_API_SECRET`
- `EMAIL_USER`, `EMAIL_PASS`
- `SMS_API_URL`, `SMS_API_KEY`
- `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID`, `TELEGRAM_ADMIN_CHAT_ID`, `TELEGRAM_ADMIN_USER_IDS`, `TELEGRAM_WEBHOOK_SECRET`, `TELEGRAM_SETTINGS_KEY`

গ্রুপের বাইরে (`render.yaml`-এ): `REDIS_URL`, `CACHE_REDIS_URL`, `DATABASE_URL`, `DB_POOL_MAX`, `TRUST_PROXY_HOPS`
(`TRUST_PROXY_HOPS` মালিককে ড্যাশবোর্ডে বসাতে হয়: Cloudflare + Render হলে `2`, শুধু Render হলে `1`)।

---

## (ঙ) ক্যাসিনো আসল টাকায় চালুর শর্ত

- আটকে থাকা রাউন্ড শনাক্তকারী আছে: `services/stuckCasinoRounds.js`, অ্যাডমিন পাতা `/stuck-rounds`, রিপোর্ট স্ক্রিপ্ট
  `node scripts/reportStuckCasinoRounds.js` (শুধু-পড়া; কিছু বদলায় না)। রানবুক: `docs/STUCK_ROUNDS.md`।
- মেট্রিক `bet420_casino_stuck_rounds > 0` হলে অ্যালার্ট (`docs/ALERTS.md` #20) আগে থেকেই আছে, নতুন করে যোগ করিনি।
  অ্যালার্ট **কনফিগার** করা হয়েছে কিনা আলাদা: `docs/ALERTS.md` বলছে এখনও কিছু কনফিগার হয়নি (প্রস্তাব)।
- **শর্ত:** প্রোভাইডারের স্টাক-রাউন্ড/রিফান্ড নীতি মালিক না জানা পর্যন্ত আসল টাকায় ক্যাসিনো চালু নয়।
  রিপোতে প্রোভাইডারের রাউন্ড-স্ট্যাটাস API-র ডক নেই (`docs/STUCK_ROUNDS.md`), তাই আটকা রাউন্ড নিজে মীমাংসা হয় না;
  মীমাংসা হাতে, প্রোভাইডারের সঙ্গে।

---

## (চ) ওয়ালেট callback

- চেকলিস্ট: `docs/WALLET_CALLBACKS.md` ("চালুর আগে চেকলিস্ট")। প্রোভাইডারের লিখিত ডক ছাড়া চালু নয়
  (ওই ডকের ডিফল্ট মানগুলো আন্দাজ-করা)।
- env না থাকলে callback প্রত্যাখ্যাত হয়: secret না থাকলে `no_secret_configured`, RSA হলে `no_key_configured`
  (`services/walletCallback.js`), উত্তর 401। IP allow-list খালি থাকলে IP আটকায় না, শুধু স্বাক্ষর যাচাই হয়।
- **ম্যানুয়াল TrxID + অ্যাডমিন approve পথ আলাদা ও অক্ষুণ্ণ।** callback চালু বা বন্ধ থাকলেও সেটা বদলায় না।

---

## (ছ) ক্রিকেট ও ফুটবল আসল API: ঝুঁকি ও সীমা

কোড থেকে (`services/sportsAPI.js`, `services/providers/*`):
- ক্রিকেট (cricapi) ও ফুটবল (RapidAPI) দুটোর কী `livo-shared`-এ: `CRICKET_API_KEY`, `RAPIDAPI_KEY`।
  কী না থাকলে ক্রিকেট খালি তালিকা দেয়, ফুটবল স্কিপ করে।
- ক্যাশ: প্রতি প্রসেসে মেমরি-ক্যাশ, **৫ মিনিট** (`CACHE_TTL`)। API ব্যর্থ হলে পুরনো (stale) ক্যাশ বা খালি তালিকা ফেরে।
- সিঙ্ক ব্যবধান: `MATCH_SYNC_INTERVAL_MINUTES`, ডিফল্ট **১৫**; ৫-এর কম দিলে ১৫-এ ফেরে।
- ক্রিকেট সিঙ্ক প্রতিবার `currentMatches` **১টি** কল করে (`services/providers/cricApi.js`)।
  ১৫ মিনিটে ৯৬ কল/দিন। আপনার ১০০ কল/দিন সীমার খুব কাছে।
- **ঝুঁকি:** ব্যবধান ১৫ মিনিটের নিচে (৫–১৪) করলে ক্রিকেটে সীমা ছাড়ায় (৫ মিনিটে ২৮৮ কল/দিন)।
  সিঙ্ক একাধিক প্রসেসে চললে কলও গুণ হয় (ক্যাশ প্রসেসের ভেতরের, শেয়ার্ড নয়)।
- ফুটবলের দৈনিক সীমা রিপোতে নেই (RapidAPI প্ল্যানের ওপর নির্ভর); প্ল্যানের সীমা ড্যাশবোর্ডে দেখুন।
- লোড টেস্টে পেইড API যেন না লাগে: staging-এ `ALLOW_PROVIDER_BASE_URL_OVERRIDE=true` ও মক URL (`scripts/loadtest/README.md`)।
