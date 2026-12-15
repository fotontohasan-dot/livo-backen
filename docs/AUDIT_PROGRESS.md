# অডিট অগ্রগতি (হ্যান্ডঅফ ফাইল)

নতুন চ্যাট বা ডেভেলপার কাজ শুরুর আগে এই ফাইল পড়বে।

## অপরিবর্তনীয় নিয়ম
আমার টাকার সব হিসাব ঠিক করা আছে। এগুলো কোনোভাবেই বদলাবে না: টার্নওভারের
শর্ত/গুণক, বোনাস, ফ্রি বেট, ভিআইপি আনলক সীমা, লাকি হুইল, সোনার ডিম, মিশন,
পয়েন্ট, রেফারেল, কমিশন, ক্যাশব্যাকের হার ও অঙ্ক, site_settings ও কনস্ট্যান্টের
সীমা (উইথড্র/ডিপোজিট লিমিট), পরিমাণ মেলানোর tolerance, মাইগ্রেশনের seed ও
ডিফল্ট মান। কোড পড়ে লজিক ঠিক করতে পারবে, কিন্তু কোনো সংখ্যা বদলানো বা
বসানো যাবে না। দরকার মনে হলে থামো, রিপোর্টে "সিদ্ধান্ত দরকার"-এ লেখো।

## সীমানা
- অপ্রয়োজনীয় রিফ্যাক্টর বা ফরম্যাটিং নয়। না দেখা কোড নিয়ে অনুমান নয়।
- মাইগ্রেশন লিখলেও ডাটাবেসে চালানোর কথা বলবে না।
- পুশ শুধু audit-integration ও fix/* ব্রাঞ্চে। main-এ কখনো পুশ বা মার্জ নয়।
  PR খুলবে না। origin/audit-fixes ছোঁবে না (ওটা পুরনো)।
- অস্থায়ী ফাইল (যেমন জেস্ট কনফিগ) রিপোতে কমিট করবে না।

## ব্রাঞ্চ কৌশল
`audit-integration`-এ একটা একটা করে `fix/NN-নাম` মার্জ (`--no-ff`)। main-এ নয়।

## ভাগের তালিকা ও অবস্থা
| ভাগ | কাজ | অবস্থা |
|---|---|---|
| ০১ | উইথড্র পাসওয়ার্ড/পিন fail-closed | শেষ। ব্রাঞ্চ `fix/01-withdraw-auth`, কমিট `836c1ec`, মার্জ `5dc837f` |
| ০২ | SSLCommerz /success-এ rejected না করা | শেষ। ব্রাঞ্চ `fix/02-sslcommerz`, কমিট `38ab8fa`, `c6bb377`, মার্জ `cc9c70d` |
| ০৩ | উইথড্র লেজার ডেবিট ও ব্যাকফিল স্ক্রিপ্ট | শেষ। `fix/03-withdraw-ledger`, মার্জ `7b924f7` |
| ০৪ | উইথড্র লিমিট প্রয়োগ, FOR UPDATE লক, টার্নওভার গেট একই transaction-এ | শেষ। `fix/04-withdraw-limits`, মার্জ `1d73916` |
| ০৫ | কিউ idempotency (effect_log) | শেষ। `fix/05-queue-idempotency`, মার্জ `0c3bf1d` |
| ০৬ | settled_at মাইগ্রেশন ও settlement/accumulator | শেষ। `fix/06-settled-at`, মার্জ `a367efc` |
| ০৭ | ক্যাশব্যাক ও সাপ্তাহিক রিওয়ার্ড নতুন সূত্র | শেষ। `fix/07-cashback-settled`, মার্জ `2f83e95` |
| ০৮ | লাভ-লস সূত্র (Lay, ডেমো, তারিখ) | শেষ (শুধু প্রোফাইল)। `fix/08-profit-loss`, মার্জ `49a8c14` |
| ০৯ | টার্নওভারের ফাঁক | শেষ (নিরাপদ অংশ)। `fix/09-turnover-gaps`, মার্জ `60f73aa` |
| ১০ | বেট হিস্টোরি | শেষ। `fix/10-bet-history`, মার্জ `8530487` |
| ১১ | ডিপোজিট হিস্টোরি + pending ডিপোজিট এডিট/বাতিল | শেষ। `fix/11-deposit-history`, মার্জ `2b5723e` |
| ১ক | Google-লগইন ইউজারের উইথড্র: পাসওয়ার্ড-ধাপ বাদ, উইথড্র পিন বাধ্যতামূলক | শেষ। `fix/01a-google-withdraw`, মার্জ `61b8be8` |


## ভাগ ০২-এর বিবরণ
**যা করা হলো**
- `/success`-এ যাচাই ফেল করলে সারি `pending` থাকে, `gateway_response` সংরক্ষিত হয়, ইউজার «যাচাই চলছে» বার্তা পায়।
- `/success` ও `/ipn`-এ `rejected` হয় শুধু FAILED/CANCELLED/EXPIRED এবং `tran_id` মিললে।
- ক্রেডিটের শর্ত, tolerance, `FOR UPDATE` ও স্ট্যাটাস গার্ড অপরিবর্তিত।

**টেস্ট**
- সংশ্লিষ্ট ৭১টা পাস; পুরনো `payment.js`-এ নতুন আচরণের ১১টা ফেল।
- পুরো স্যুট: `audit-integration` (মার্জের আগে) ও ব্রাঞ্চে একই ৭৮টা ফেল, নতুন ফেল ০।

**জানা সীমাবদ্ধতা**
- আসল বা sandbox SSLCommerz-এ পরীক্ষা হয়নি, সব mock।
- ব্যর্থ পেমেন্টে গেটওয়ে `tran_id` না পাঠালে `/success` ও `/ipn` সারিটা `pending` রাখে।
- `scripts/listRejectedSslcommerzDeposits.sql`-এ অ্যাডমিনের বাতিল করা সারিও আসতে পারে; প্রতিটা গেটওয়ে প্যানেলে মেলাতে হবে।

## ভাগ ১ক ও ০৩–১১-এর বিবরণ (একসাথে করা, প্রতিটি আলাদা fix/* ব্রাঞ্চ)

**১ক Google উইথড্র** — `users.password_unusable` (ডিফল্ট false); শুধু Google দিয়ে নতুন অ্যাকাউন্টে true, লিংক হওয়া লোকাল অ্যাকাউন্টে নয়। change-password, টোকেন রিসেট ও কোড রিসেট সফল হলে false। /withdraw-এ true হলে পাসওয়ার্ড-ধাপ বাদ, PIN বাধ্যতামূলক (না থাকলে `payment_pin_setup_required`); ফর্মে পাসওয়ার্ড ফিল্ড লুকানো। `POST /profile/withdraw-pin/create` পাসওয়ার্ড চায় না — বদল লাগেনি। `/withdraw-pin/reset` অ্যাকাউন্ট পাসওয়ার্ড চায় — ইচ্ছাকৃতভাবে বদলানো হয়নি (ইউজার আগে "পাসওয়ার্ড ভুলে গেছি" দিয়ে পাসওয়ার্ড সেট করবে)।

**০৩ লেজার** — উইথড্র রিকোয়েস্টের একই transaction-এ `coin_transactions` (type `withdraw_request`, −পরিমাণ, বর্ণনা `উইথড্র রিকোয়েস্ট (#id)`)। দুই reject পথই `FOR UPDATE` + `status='pending'` গার্ডে একবার refund করে — ডাবল-রিফান্ড নেই। উইথড্র তৈরির অন্য কোনো পথ নেই (শুধু `routes/payment.js` POST /withdraw)। স্ক্রিপ্ট: `scripts/backfillWithdrawLedger.js` (ডিফল্ট dry-run, `--apply`, idempotent), `scripts/ledgerMismatch.sql`।

**০৪ লিমিট ও race** — একটাই transaction: users FOR UPDATE → `max_withdraw_per_request` / `max_withdraw_per_day` (site_settings থেকে; না পেলে fail-closed) → দৈনিক যোগফল (আজকের pending+approved) → `canWithdraw(userId, client)` → ডেবিট → লেজার → রিকোয়েস্ট → COMMIT। সমান্তরাল উইথড্রের টেস্টে একটি প্রত্যাখ্যাত।

**০৫ কিউ** — `effect_log (ref, step)` ও `services/effectOnce.js` `once()`। provider_wallet_effects-এ ref সবসময় (tx id, নইলে job id); প্রতিটি ধাপ once()। স্পোর্টস বেটের পরের ধাপ `sports_bet_effects` (ref `bet:<id>`): কিউ worker না থাকলে ইনলাইনে, ব্যর্থ হলে কিউতে। ভুল মন্তব্য ঠিক।

**০৬** — `bets.settled_at TIMESTAMPTZ`; settleBet/voidBet-এ NOW()। accumulators-এ settled_at আগে থেকেই ছিল (TIMESTAMP, টাইপ বদলানো হয়নি)।

**০৭ ক্যাশব্যাক** — স্পোর্টসের বাজি/জয় সেটেল হওয়া bets+accumulators থেকে (settled_at, ব্যবসায়িক দিন; Lay = liability; won = potential_payout, ফাঁকা হলে settlementCredit সূত্র; ডেমো ও void বাদ)। দৈনিক ও সাপ্তাহিক দুটোতেই। ক্যাসিনো/লাইভ daily_losses থেকে আগের মতো। হার/সীমা অপরিবর্তিত। মাসিক রিওয়ার্ড ছোঁয়া হয়নি।

**০৮ লাভ-লস** — বিকল্প খ (সেটেল-ভিত্তিক) বেছে নেওয়া: লেজারে বোনাস/রিফান্ড/অন্য ধরন মিশে থাকে, সেটেল-ভিত্তিকে প্রতিটি বাজির ফল সরাসরি। `services/betStats.js`, /profile/stats ও স্ট্যাটস মোডাল। **routes/admin.js (~1716, ~2058)-এ একই ভুল আছে**: Lay-এ stake গোনে (liability নয়), ডেমো বাদ দেয় না, তারিখ created_at, অ্যাকুমুলেটর নেই। (~1887 API-usage, লাভ-লস নয়।) অনুমতি ছাড়া বদলানো হয়নি।

**০৯ টার্নওভার (নিরাপদ অংশ)** — (ক) `addTurnover` opts.placedAt; বেটের পরে তৈরি এন্ট্রি বাদ (settlement ও accumulator থেকে পাঠানো)। (খ) getTurnoverStatus পড়ার সময় আর কাটে না; মেয়াদোত্তীর্ণ এন্ট্রি শুধু তালিকা থেকে বাদ। কাটা হয় ক্রনে (`turnover_expire`, ১০ মিনিট পরপর, `expireAllDue`) ও উইথড্র গেটে (লকের ভেতরে) একবার। (গ) payment.js-এর «Deposit×1» মন্তব্য ঠিক (আসলে ×২ ডিফল্ট); matches.js-এর «একই transaction-এ টার্নওভার» মন্তব্য ০৫-এ ঠিক। HANDOVER.md-এর রেফারেল লাইন ছোঁয়া হয়নি (সিদ্ধান্ত ৬)।

**১০ বেট হিস্টোরি** — `/matches/api/my-bets`-এ অ্যাকুমুলেটর (type `acca`, legs সহ) মার্জ, (created_at, kind, id) কার্সার (পুরনো সংখ্যা-before চলে), কাউন্টে `acca` ও `other`, `services/betStatus.js` শেয়ার্ড, `?demo=0|1`, Lay-এর ফাঁকা payout-এ calcPotentialPayout/settlementCredit।

**১১ ডিপোজিট হিস্টোরি** — `/payment/history`-এ quick/from/to আগে ব্যবহারই হতো না (নিশ্চিত); এখন প্রয়োগ হয়, `?before=<id>` কার্সার, deposit_turnovers থেকে বোনাস ও বাকি টার্নওভার। দৈনিক ডিপোজিট সীমা `status IN ('pending','approved')`। **হিস্টোরির এডিট/ক্যান্সেল বোতামের রুটই ছিল না** (আর ফর্মে CSRF ছিল না) — এখন `GET/POST /payment/deposit/:id/edit` (TrxID, অ্যাকাউন্ট, পরিমাণ; নতুন ডিপোজিটের একই যাচাই) ও `POST /payment/deposit/:id/cancel` (status `cancelled`; payment_requests_status_valid-এ যোগ)।

**টেস্ট (সব ভাগ)** — প্রতিটি ভাগের নতুন টেস্ট নতুন কোডে পাস, পুরনো কোডে ফেল (১ক: ৭, ০৩: ২, ০৪: ৩, ০৫: ৪, ০৬: ৩, ০৭: ৪, ০৯: ৩, ১০: ২, ১১: ৪ ফেল)। পুরো স্যুট: নতুন ফেল ০। পরিবর্তিত পুরনো টেস্ট: withdrawVerifyFailClosed (transaction-এ পৌঁছানো যাচাই), myBetsPage (কাউন্টে acca/other), cashbackBdDay/cashbackDuplicateClaim/rewardModalPart2Routes (daily_losses-এর স্পোর্টস সারির বদলে casino), paymentIntegrity/financialLedgerIntegrity (`cancelled`, `reversed`)।

**জানা সীমাবদ্ধতা**
- `once()`: ধাপ শুরু হয়ে প্রসেস মরে গেলে সেই ধাপ আর চলে না (দুবারের চেয়ে নিরাপদ)।
- PROCESS_ROLE=web হলে কিউ worker নেই: provider_wallet_effects জব জমে থাকে (আগে থেকেই); স্পোর্টস ইফেক্ট ইনলাইনে চলে।
- settled_at মাইগ্রেশনের আগে সেটেল হওয়া বেটে NULL: ক্যাশব্যাক/সাপ্তাহিকে আসে না, লাভ-লসে created_at দিয়ে।
- লোকাল টেস্ট DB-র TimeZone UTC না হলে BD-দিনের অনেক টেস্ট ও বাস্তব-সময়ের হুইল/রিওয়ার্ড টেস্ট সময়ভেদে ফেল করে (বেসলাইনেও একই)।

## মালিকের হাতে শেষে
ক্রমানুসারে:
1. রিপো **private** রাখুন যতক্ষণ সব শেষ না হয় (এই ফাইলে অমীমাংসিত দুর্বলতা আছে)।
2. ডাটাবেস ব্যাকআপ নিন।
3. মাইগ্রেশন: `migrations.js` বুটে নিজে চলে (users.password_unusable, effect_log, bets.settled_at, payment_requests_status_valid-এ 'cancelled')। ডিপ্লয় বা `node scripts/migrate.js`।
4. উইথড্র লেজার ব্যাকফিল: `node scripts/backfillWithdrawLedger.js` (dry-run) → সংখ্যা দেখে `--apply` → `scripts/ledgerMismatch.sql` চালিয়ে বাকি অমিল দেখুন।
5. ক্ষতির SQL (§৩.২) ও `scripts/listRejectedSslcommerzDeposits.sql` — প্রতিটি সারি গেটওয়ে প্যানেলে মেলান (অ্যাডমিনের বাতিল করা সারিও আসে)।
6. `bank_cards.holder_name`: `node scripts/cleanupBankCardHolderName.js` (dry-run, শুধু সংখ্যা) → `--apply` (ব্যাকআপ টেবিল, NULL, আক্রান্তদের must_reset_password ও সেশন বাতিল)। Redis সেশন থাকলে REDIS_URL সেট রেখে চালান।
7. Render: `PROCESS_ROLE=all` (বা আলাদা worker সার্ভিস) — নইলে কিউ ও ক্রন (`turnover_expire` সহ) চলে না।
8. টেস্ট: লোকাল Postgres (TimeZone=UTC) + `.env.test`, `npm test` (~২০ মিনিট)।
9. শেষে PR: `audit-integration` → `main` (নিজে মার্জ করবেন)।

## পরের চ্যাটের জন্য নোট
- মুক্ত প্রশ্ন ও জানা সমস্যা এখানে লেখো।
- সিদ্ধান্ত বাকি: (১) reconcile জব `NOT_FOUND`/`UNATTEMPTED`-এ বাতিল করে (`services/gatewayReconcile.js`) — pending রাখব? (২) আগে বেশি দেওয়া স্পোর্টস ক্যাশব্যাক ফেরত/সমন্বয় নাকি লেখা-বাদ। (৩) Back+Lay হেজিং টার্নওভারে। (৪) Lay-এর টার্নওভার liability নাকি stake (এখন settlement.js refundAmount)। (৫) ক্যাশ-আউট আসছে কিনা। (৬) রেফারেল গুণক (HANDOVER.md sports:3, casino:0) সিদ্ধান্ত নাকি অনুমান। (৭) routes/admin.js-এর লাভ-লস ঠিক করার অনুমতি। (৮) VIP `withdrawal_limit` উইথড্রে প্রয়োগ হবে কিনা (এখন হয় না; শুধু site_settings সীমা)।
- ভাগ ০২-এর বাইরে রাখা: `/fail` ও `/cancel`, ৭ দিনের পুরনো `pending`, অ্যাডমিন approve, দৈনিক ডিপোজিট সীমায় `pending` গণনা।
- পুরো টেস্ট স্যুটে 78 টা টেস্ট আগে থেকেই ফেল করে (Redis সার্ভার ছাড়া চালানো রানে, main `37f8bb58`)। Redis-ই কারণ কিনা যাচাই হয়নি।
- পুরো স্যুটে প্রায় ২০ মিনিট লাগে। চালাতে লোকাল PostgreSQL লাগে (`.env.test`)।

### আগে থেকে ফেল করা টেস্ট
- `tests/integration/cleanupBankCardHolderNameDb.test.js` (7)
  - --apply আবার চালালে থেমে যায় (exit 1), ব্যাকআপ হারায় না, কিছু বদলায় না
  - --apply খালি bank_cards টেবিলে ঠিকমতো শেষ হয় (exit 0), ব্যাকআপ টেবিল বানায় না
  - --apply ব্যাকআপ + NULL + ফ্ল্যাগ (শুধু আক্রান্তদের); Redis সেশন শুধু আক্রান্তদের, SCAN দিয়ে (KEYS নয়)
  - --apply ব্যাকআপ টেবিল আগে থেকে থাকলে থামে: ওভাররাইট/ড্রপ নেই, কার্ড/ফ্ল্যাগ অক্ষত, Redis সেশন বাতিল হয় না
  - dry-run কিছু বদলায় না (কার্ড, ফ্ল্যাগ, ব্যাকআপ টেবিল, Redis সবই অক্ষত); শুধু সংখ্যা ছাপে
  - আক্রান্ত-শর্ত ভ্যালিডেটরের সঙ্গে মিল বৈধ নাম (স্বরচিহ্ন/হসন্ত/ZWJ/ZWNJ সহ) অক্ষত; অবৈধ সব ধরা; শ্রেণি-গণনা মেলে; আউটপুটে মান নেই
  - আক্রান্ত-শর্ত ভ্যালিডেটরের সঙ্গে মিল বৈধ-দেখতে মান ইউজারের নিজের পাসওয়ার্ড হলে (bcrypt মিল) আক্রান্ত; অন্যের পাসওয়ার্ডের সমান হলে নয়
- `tests/integration/mustResetRedisCleanupE2E.test.js` (2)
  - must_reset_password × Redis সেশন স্টোর (আসল Redis + Postgres) (ক)(খ)(গ) ফ্ল্যাগধারীর লগইন → রিডাইরেক্ট; Redis কী-ফরম্যাট; পাসওয়ার্ড বদলে ফ্ল্যাগ মোছে, অন্য সেশন বাতিল, বর্তমান চালু
  - must_reset_password × Redis সেশন স্টোর (আসল Redis + Postgres) (ঘ) cleanupBankCardHolderName --apply — Redis SCAN শুধু আক্রান্তের Redis সেশন মোছে; অন্য ইউজার ও অন্য কী অক্ষত
- `tests/integration/passwordResetRedisSession.test.js` (1)
  - password reset with the Redis session store active (real Redis + Postgres) reset kills every live session of the user in Redis; the old cookie stops working
- `tests/integration/sessionRevokeRedis.test.js` (4)
  - session revocation with the Redis store active (real Redis) empty currentSid (password reset / admin) revokes every session in Redis
  - session revocation with the Redis store active (real Redis) revokeAllOtherSessions removes other sessions from Redis, keeps the current one
  - session revocation with the Redis store active (real Redis) revokeDeviceSession removes that one session from Redis
  - switching the store Postgres -> Redis (existing sessions) a session saved in the Postgres store is NOT visible to the Redis store (user must log in again)
- `tests/integration/sessionStoreRedis.test.js` (6)
  - Redis session store (real Redis) destroy removes the session
  - Redis session store (real Redis) expired-cookie session is not kept
  - Redis session store (real Redis) ids() lists stored sessions (scan path)
  - Redis session store (real Redis) save then load returns same session; stored as JSON with prefix and TTL
  - Redis session store (real Redis) session saved by instance A is readable and destroyable from instance B
  - Redis session store (real Redis) touch refreshes TTL
- `tests/integration/withdrawPin.test.js` (1)
  - Withdraw PIN (services/withdrawPin.js) ব্রুট-ফোর্স লক-আউট লকের মেয়াদ শেষ হলে আবার যাচাই করা যায়
- `tests/regression/adminDashBd2.test.js` (10)
  - (ক) বাস্তব ঘড়ি — BD মধ্যরাতের দুই পাশের সারি S10 revenueTrend: আজকের বাকেটে শুধু AFTER, গতকালেরটায় শুধু BEFORE; ১৪টা দিন, শেষ = BD আজ
  - (ক) বাস্তব ঘড়ি — BD মধ্যরাতের দুই পাশের সারি S11 userGrowth: আজ +১ (AFTER), গতকাল +১ (BEFORE)
  - (ক) বাস্তব ঘড়ি — BD মধ্যরাতের দুই পাশের সারি S13 /api/dashboard-stats: আজ-ডিপোজিট/উইথড্র শুধু AFTER; P&L আজ = ১৭০০০, গতকাল = ১০০০
  - (ক) বাস্তব ঘড়ি — BD মধ্যরাতের দুই পাশের সারি S14 /api/dashboard-stats newUsersToday: শুধু AFTER
  - (ক) বাস্তব ঘড়ি — BD মধ্যরাতের দুই পাশের সারি S9 ড্যাশবোর্ড newUsersToday: শুধু AFTER
  - (খ) স্থির ঘড়ি — "আজ" ব্যবসায়িক ঘড়ি থেকে (BD ১০ মার্চ ২৩:৫৯:৩০ বনাম ১১ মার্চ ০০:০০:৩০) S10 revenueTrend: শেষ দিন ১০ মার্চ → ১১ মার্চ; ১০ মার্চের বাকেটে ১১১ (UTC ৯ মার্চে নয়)
  - (খ) স্থির ঘড়ি — "আজ" ব্যবসায়িক ঘড়ি থেকে (BD ১০ মার্চ ২৩:৫৯:৩০ বনাম ১১ মার্চ ০০:০০:৩০) S11 userGrowth: শেষ দিন ১০ → ১১ মার্চ; ১০ মার্চের বাকেটে +১
  - (খ) স্থির ঘড়ি — "আজ" ব্যবসায়িক ঘড়ি থেকে (BD ১০ মার্চ ২৩:৫৯:৩০ বনাম ১১ মার্চ ০০:০০:৩০) S13 /api/dashboard-stats: ১০ মার্চ ০১:০০(BD)-এর ডিপোজিট/উইথড্র/বেট ২৩:৫৯:৩০-এ আজকের, ০০:০০:৩০-এ গতকালের
  - (খ) স্থির ঘড়ি — "আজ" ব্যবসায়িক ঘড়ি থেকে (BD ১০ মার্চ ২৩:৫৯:৩০ বনাম ১১ মার্চ ০০:০০:৩০) S14 /api/dashboard-stats newUsersToday
  - (খ) স্থির ঘড়ি — "আজ" ব্যবসায়িক ঘড়ি থেকে (BD ১০ মার্চ ২৩:৫৯:৩০ বনাম ১১ মার্চ ০০:০০:৩০) S9 newUsersToday: BD ১০ মার্চ ০১:০০-এর ইউজার ২৩:৫৯:৩০-এ আজকের, ০০:০০:৩০-এ নয়
- `tests/regression/adminDateFormat.test.js` (1)
  - /admin/login-history 2026-3-10 → শুধু BD ১০ মার্চের সারি
- `tests/regression/adminListFiltersBd.test.js` (12)
  - (ক) "আজ"-কার্ড — বাস্তব ঘড়ি, BD মধ্যরাতের দুই পাশ S18 /bets: আজ স্টেক = শুধু AFTER (২৩০০০); আজ GGR = ২৩০০০ − ৬০০০
  - (ক) "আজ"-কার্ড — বাস্তব ঘড়ি, BD মধ্যরাতের দুই পাশ S19 /api/bets-live: একই
  - (ক) "আজ"-কার্ড — বাস্তব ঘড়ি, BD মধ্যরাতের দুই পাশ S20 /bot-monitoring: আজকের bot_activity_logs — শুধু AFTER
  - (খ) "আজ"-কার্ড — স্থির ঘড়ি (BD ১০ মার্চ ২৩:৫৯:৩০ বনাম ১১ মার্চ ০০:০০:৩০) S18 /bets: ১০ মার্চ ০১:০০(BD)-এর বেট ২৩:৫৯:৩০-এ আজকের, ০০:০০:৩০-এ নয়
  - (খ) "আজ"-কার্ড — স্থির ঘড়ি (BD ১০ মার্চ ২৩:৫৯:৩০ বনাম ১১ মার্চ ০০:০০:৩০) S19 /api/bets-live: একই
  - (খ) "আজ"-কার্ড — স্থির ঘড়ি (BD ১০ মার্চ ২৩:৫৯:৩০ বনাম ১১ মার্চ ০০:০০:৩০) S20 /bot-monitoring: ২৩:৫৯:৩০-এ আজকের, ০০:০০:৩০-এ নয়
  - ফিল্টার-রেঞ্জ: from=to=২০২৬-০৩-১০ (BD দিন) — স্থির তারিখ S15 জমা (legacy-disabled): D-তে শুধু AFTER, LATE
  - ফিল্টার-রেঞ্জ: from=to=২০২৬-০৩-১০ (BD দিন) — স্থির তারিখ S15 জমা: শুধু from — D থেকে পরে: AFTER, LATE, EDGE, NEXT (BEFORE নয়)
  - ফিল্টার-রেঞ্জ: from=to=২০২৬-০৩-১০ (BD দিন) — স্থির তারিখ S16 উত্তোলন (legacy-disabled): D-তে শুধু AFTER, LATE
  - ফিল্টার-রেঞ্জ: from=to=২০২৬-০৩-১০ (BD দিন) — স্থির তারিখ S16 উত্তোলন: শুধু to — D পর্যন্ত: BEFORE, AFTER, LATE (EDGE, NEXT নয়)
  - ফিল্টার-রেঞ্জ: from=to=২০২৬-০৩-১০ (BD দিন) — স্থির তারিখ S17 bot-logs: D-তে শুধু AFTER, LATE — মধ্যরাতের ঠিক সারি (EDGE) বাদ
  - ফিল্টার-রেঞ্জ: from=to=২০২৬-০৩-১০ (BD দিন) — স্থির তারিখ S21 fraud-logs: D-তে শুধু AFTER, LATE — মধ্যরাতের ঠিক সারি (EDGE) বাদ
- `tests/regression/adminReportDayBd.test.js` (8)
  - (ক) বাস্তব ঘড়ি — BD মধ্যরাতের দুই পাশের সারি S1 analytics revenue: আজকের বাকেটে শুধু AFTER, গতকালেরটায় শুধু BEFORE
  - (ক) বাস্তব ঘড়ি — BD মধ্যরাতের দুই পাশের সারি S2 analytics userGrowth
  - (ক) বাস্তব ঘড়ি — BD মধ্যরাতের দুই পাশের সারি S3 analytics betStats
  - (ক) বাস্তব ঘড়ি — BD মধ্যরাতের দুই পাশের সারি S4 ড্যাশবোর্ড dateRange: ডিফল্ট to = BD আজ, from = BD আজ−২৯; from=to=আজ হলে betStats/payout/apiUsage শুধু AFTER-এর
  - (ক) বাস্তব ঘড়ি — BD মধ্যরাতের দুই পাশের সারি S5 আজ-ডিপোজিট, S6 আজ-উইথড্র: শুধু AFTER
  - (ক) বাস্তব ঘড়ি — BD মধ্যরাতের দুই পাশের সারি S7 আজ-বেট: শুধু AFTER-এর দুটো (২৩০০০)
  - (ক) বাস্তব ঘড়ি — BD মধ্যরাতের দুই পাশের সারি S8 আজ P&L = (২০০০০+৩০০০) − ৬০০০ = ১৭০০০; গতকাল P&L = ১০০০
  - (খ) স্থির ঘড়ি — নতুন কোডে "আজ" ব্যবসায়িক ঘড়ি থেকে (BD ১০ মার্চ ২৩:৫৯:৩০ বনাম ১১ মার্চ ০০:০০:৩০) S5 আজ-ডিপোজিট: ১০ মার্চ ০১:০০(BD)-এর সারি ২৩:৫৯:৩০-এ আজকের, ০০:০০:৩০-এ নয়
- `tests/regression/adminReportsBd.test.js` (6)
  - S22–S23 /reports S22 রেঞ্জ from=to=D: ডিপোজিট/উইথড্র/বেট/নতুন ইউজার — শুধু AFTER + LATE
  - S22–S23 /reports S23 দৈনিক GGR ট্রেন্ড: ৯ মার্চ = ১; ১০ মার্চ = (২০+৩০০+১০০০) − ২০০০; ১১ মার্চ = ৪০০০+৫০০০০
  - S22–S23 /reports S23 দৈনিক নতুন-ইউজার ট্রেন্ড: ৯ মার্চ +১, ১০ মার্চ +২, ১১ মার্চ +২
  - S24–S26 লগ ফিল্টার/এক্সপোর্ট: from=to=২০২৬-০৩-১০ (BD দিন) S24 login-history: শুধু AFTER, LATE — মধ্যরাতের ঠিক সারি (EDGE) বাদ
  - S24–S26 লগ ফিল্টার/এক্সপোর্ট: from=to=২০২৬-০৩-১০ (BD দিন) S25 api-logs: শুধু AFTER, LATE
  - S24–S26 লগ ফিল্টার/এক্সপোর্ট: from=to=২০২৬-০৩-১০ (BD দিন) S26 api-logs/export.csv: শুধু AFTER, LATE
- `tests/regression/businessDayRewards.test.js` (1)
  - wheel — BD ব্যবসায়িক দিন মধ্যরাতের আগে স্পিন (spin_date=BD ১০ মার্চ); মধ্যরাতের পর নতুন দিন — আগের দিনের ডিপোজিটে লক, "আজ স্পিন করা" নয়
- `tests/regression/chatResolvedTodayBd.test.js` (2)
  - BD ১০ মার্চ ০১:০০-এ (UTC ৯ মার্চ ১৯:০০) resolved: ১০ মার্চ ২৩:৫৯:৩০-এ আজকের গণনায় ঢোকে; ১১ মার্চ ০০:০০:৩০-এ নয়
  - BD ১১ মার্চ ০০:০০:১০-এ (UTC ১০ মার্চ ১৮:০০:১০) resolved: ১০ মার্চ ২৩:৫৯:৩০-এ নয়, ১১ মার্চ ০০:০০:৩০-এ গণনায়
- `tests/regression/contestMonthBd.test.js` (3)
  - getContestWinnersForMonth — আগের মাস BD ১ এপ্রিল ০০:০০:৩০-এ monthsBack=1 → মার্চ (key 2026-03) ও মার্চের ১টা রেফারেল
  - getLeaderboard — চলতি মাস BD ১ এপ্রিল ০০:০০:৩০ (UTC এখনও ৩১ মার্চ) → এপ্রিল: ১টা রেফারেল
  - getLeaderboard — চলতি মাস BD ৩১ মার্চ ২৩:৫৯:৩০ → মার্চ: শুধু ১টা রেফারেল (এপ্রিলের BD-০০:৩০ সারিটা নয়)
- `tests/regression/depositDateRangeBd.test.js` (5)
  - quick=7d / year — রেঞ্জের শেষ ও বছর BD দিনে 7d: BD ১০ মার্চ ২৩:৫৯:৩০-এ ১১ মার্চের সারি আসে না
  - quick=today — BD মধ্যরাতের আগে/পরে BD ১০ মার্চ ২৩:৫৯:৩০ → ১০ মার্চের সারি (UTC-তে ৯ মার্চ ১৯:০০-এরটা সহ), ১১ মার্চের নয়
  - quick=today — BD মধ্যরাতের আগে/পরে BD ১১ মার্চ ০০:০০:৩০ (UTC এখনও ১০ মার্চ) → শুধু ১১ মার্চের সারি
  - quick=year — বছরের সীমা BD দিনে year: BD নববর্ষের মধ্যরাতে (UTC ৩১ ডিসেম্বর ১৮:০০:৩০) বছর = নতুন বছর
  - হাতে দেওয়া from/to — created_at BD দিনে মেলে from=to=2026-03-10 → BD ১০ মার্চের দুটো সারি, ৯/১১ মার্চেরটা নয়
- `tests/regression/profileDateFilterBd.test.js` (5)
  - /profile/history from/to=2026-03-10 → BD ১০ মার্চের দুটো
  - /profile/history today, BD ০০:০০:৩০ (UTC এখনও ১০ মার্চ) → শুধু ১১ মার্চের NEXT
  - /profile/history today, BD ২৩:৫৯:৩০ → ১০ মার্চের দুটো (EARLY সহ), ৯/১১ মার্চের নয়
  - /profile/history yesterday, BD ০০:০০:৩০ → BD ১০ মার্চের দুটো
  - /profile/stats today: BD ২৩:৫৯:৩০ → ২টা; BD ০০:০০:৩০ → ১টা
- `tests/regression/redpacketDepositDayBd.test.js` (2)
  - আজকের ডিপোজিট — BD মধ্যরাতের আগে/পরে (DB সেশন UTC) BD ১০ মার্চ ০১:০০-এর (UTC ৯ মার্চ ১৯:০০) ডিপোজিট: ১০ মার্চ ২৩:৫৯:৩০-এ আনলক
  - আজকের ডিপোজিট — BD মধ্যরাতের আগে/পরে (DB সেশন UTC) BD ১১ মার্চ ০০:০০:১০-এর (UTC ১০ মার্চ ১৮:০০:১০) ডিপোজিট: ১০ মার্চ ২৩:৫৯:৩০-এ লক, ১১ মার্চ ০০:০০:৩০-এ আনলক
- `tests/security/passwordReset.test.js` (1)
  - Password recovery — token lifecycle টোকেন ইস্যু হয়, পাসওয়ার্ড বদলায়, এবং নতুন পাসওয়ার্ডেই লগইন হয়
- `tests/unit/readyWebRole.test.js` (1)
  - /ready × web প্রসেস (DISABLE_BACKGROUND_WORKER=true, PROCESS_ROLE নেই) worker না চললেও /ready 200 (কিউ-হেলথ-এ consumer বন্ধ থাকলেও)
