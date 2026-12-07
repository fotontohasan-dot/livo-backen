# DB Gaming — Panda Sports, DB eSports, DB Slots (Duobao / "DZ")

DB Live Casino-র আলাদা, আগে থেকে সম্পূর্ণ স্ট্যাক আছে (`docs/LIVE_CASINO.md`)। এই নথি বাকি তিনটা DB প্রোডাক্টের।

| প্রোভাইডার | id | env প্রিফিক্স | লবি ক্যাটাগরি | কার্ড |
|---|---|---|---|---|
| Panda Sports | `panda-sports` | `PANDA_SPORTS_` | sports | একটা লবি কার্ড |
| DB eSports | `db-esports` | `DB_ESPORTS_` | esports | একটা লবি কার্ড |
| DB Slots (DB Duobao Electronics) | `db-slots` | `DB_SLOTS_` | slots | প্রতি গেমে একটা (গেম-লিস্ট API বা `DB_SLOTS_GAMES`) |

## কাঠামো

```
services/dbGaming/definitions.js   প্রোভাইডার-ভিত্তিক path, প্যারামিটার নাম (⚠️ UNVERIFIED ডিফল্ট)
services/dbGaming/config.js        env পড়া, problems/warnings, parent-code গার্ড
services/dbGaming/signer.js        ৭টা সাইন পদ্ধতি (<P>_SIGN_MODE)
services/dbGaming/client.js        সাইন করা HTTP কল, ফলাফল ব্যাখ্যা, টাকার কলে "uncertain" নিয়ম
services/dbGaming/wallet.js        ট্রান্সফার ওয়ালেট (DB Live-এর একই সোনালি নিয়ম)
services/dbGaming/index.js         launch / sweep / balances / health / resolver
services/casinoProviders/{pandaSports,dbEsports,dbSlots}.js   লবি অ্যাডাপ্টার (dbGamingAdapter.js ফ্যাক্টরি)
workers/dbGamingSync.js            বেট রেকর্ড sync + turnover/VIP/cashback ইফেক্ট + ট্রান্সফার যাচাই
routes/dbGaming.js                 /api/db-gaming  (প্লেয়ার)
routes/dbGamingAdmin.js            /api/admin/db-gaming  (অ্যাডমিন, অন্যদের কাছে 404)
public/js/db-gaming-return.js      গেম থেকে ফিরলে ব্যালেন্স মেইন ওয়ালেটে ফেরত
migrations/db_gaming.sql           dbg_accounts, dbg_transfers, dbg_bet_records, dbg_sync_state
```

## টাকার প্রবাহ (ট্রান্সফার ওয়ালেট)

1. লঞ্চ → প্লেয়ার রেজিস্টার (একবার) → মেইন ওয়ালেটের পুরো ব্যালেন্স প্রোভাইডারে (`<P>_AUTO_TRANSFER=all`) → গেম URL → প্রোভাইডারের পেজে redirect।
2. ডিপোজিট: আগে লোকাল ডেবিট + `pending` সারি (এক ট্রানজেকশনে), তারপর API কল।
3. উইথড্র: প্রোভাইডার নিশ্চিত করলে তবেই মেইন ওয়ালেটে ক্রেডিট।
4. অনিশ্চিত উত্তর (timeout, 5xx, অচেনা কোড) → `unknown` → `dbg_transfer_resolver` (৩০ সেকেন্ড পরপর) transfer query দিয়ে যাচাই → success / refund / `manual_review` (Telegram সতর্কবার্তা)।
5. ফিরে এলে (`/games?from=<id>`) বা লবি/ওয়ালেট পেজে এলে sweep — পুরো ব্যালেন্স মেইন ওয়ালেটে।

লেজার টাইপ: `dbg_transfer_in` (−), `dbg_refund` (+), `dbg_transfer_out` (+)।

## অ্যাডমিন প্যানেল থেকে সেটআপ (রিডিপ্লয় ছাড়া)

**Admin → Games → Providers → DB Provider Setup** (`/admin/games/providers/setup`, পারমিশন `settings_edit`)।
DB Live, Panda Sports, DB eSports, DB Slots — প্রতিটার merchant code, key, currency, rate, sign mode এখানে বসানো যায়।

- সেভ করা মান `provider_settings` টেবিলে থাকে; key/secret AES-256-GCM-এ এনক্রিপ্টেড (`utils/secretBox`, `SETTINGS_ENCRYPTION_KEY` বা `SESSION_SECRET` লাগে) এবং ব্রাউজারে কখনো ফেরত যায় না।
- অ্যাডমিনের মান server env-এর ওপরে চলে; মুছে দিলে আগের env মান ফিরে আসে। শুধু তালিকাভুক্ত key সেভ করা যায়।
- সেভের পর যে প্রোভাইডারের আর কোনো সমস্যা নেই সেটা সাথে সাথে sync হয় — গেম লবিতে চলে আসে। web ও worker প্রতি ৬০ সেকেন্ডে টেবিল আবার পড়ে।
- "Fill from DB 260908" বোতাম whitelisting ইমেইলের URL/merchant code খালি ঘরে বসায় (key নয়)।

## চালু করা

1. env বসান (`.env.example`-এর "DB Gaming" সেকশন): `<P>_API_URL`, `<P>_MERCHANT_CODE`, `<P>_SECRET_KEY` (বা `<P>_MD5_KEY`), `<P>_CURRENCY`।
2. সার্ভারের outbound IP প্রোভাইডারকে whitelist করতে দিন (হেলথ চেকে `egressIp`)।
3. হেলথ চেক: `GET /api/admin/db-gaming/<id>/health` — `config.problems` খালি, `signedCall.ok` সত্য হওয়া চাই। `sampleRequest` দেখায় ঠিক কী পাঠানো হচ্ছে (সাইন মাস্ক করা) — API ডকের সাথে মিলিয়ে নিন।
4. মিললে `<P>_SIGN_VERIFIED=true`।

## Panda Sports — প্রোভাইডারের নমুনা (tyDemo.java) অনুযায়ী মেলানো

প্রোভাইডারের Java নমুনা `POST /api/user/create` দেখায়; সেই অনুযায়ী Panda Sports-এর ডিফল্ট (`definitions.js` → `defaults`):

| বিষয় | মান |
|---|---|
| বডি | `application/x-www-form-urlencoded`: `merchantCode`, `userName`, `timestamp` (ms), `currency=1`, `signature` |
| signature | `md5( md5(userName + "&" + merchantCode + "&" + timestamp) + "&" + md5Key )`, ৩২ অক্ষর ছোট হাতের (`SIGN_MODE=md5-double`) |
| key | `PANDA_SPORTS_MD5_KEY` (বা `PANDA_SPORTS_SECRET_KEY`) |
| পাসওয়ার্ড | পাঠানো হয় না (`SEND_PASSWORD=false`) |
| currency | `44` = BDT (API ডক → Appendix → Supported currency; নমুনার `1` অন্য মুদ্রা) |
| User Login | `/api/user/login` (প্রথম লগইনেই প্লেয়ার তৈরি হয়, তাই `currency` লাগে); `terminal` = `pc` / `mobile`; `language`, `ip`, `callbackUrl`; signature `md5( md5(merchantCode&userName&terminal&timestamp) & key )`; গেমের লিংক `url` / `loginUrl` |
| সফল কোড | `"0000"` (`SUCCESS_CODES`) |

ফলে Render-এ শুধু তিনটা বসালেই চালু: `PANDA_SPORTS_API_URL`, `PANDA_SPORTS_MERCHANT_CODE`, `PANDA_SPORTS_MD5_KEY`। নমুনায় শুধু user/create আছে —
লগইন/ব্যালেন্স/ট্রান্সফার API-র signature-এ অন্য ফিল্ড লাগলে `PANDA_SPORTS_SIGN_FIELDS_<OP>` দিয়ে (কোড না বদলে) দিন।
টেস্ট: `tests/unit/pandaSportsSignature.test.js`।

## Panda Sports — Single Wallet (প্রোভাইডার নিশ্চিত করেছে)

Panda Sports-এর ডিফল্ট `PANDA_SPORTS_WALLET_MODE=single`: লঞ্চে টাকা পাঠানো হয় না, sweep হয় না। প্রোভাইডার নিজেই কলব্যাক দিয়ে টাকা কাটে/যোগ করে।
কোড: `services/dbGaming/pandaSeamless.js`, রুট: `routes/pandaSportsCallback.js`, টেস্ট: `tests/integration/pandaSingleWallet.test.js`।

প্রোভাইডারকে যে তিনটা URL দিতে হবে:

| প্রোভাইডারের নাম | আমাদের URL |
|---|---|
| Credit/Debit API URL (Add/Deduct) | `https://<domain>/wallet-callback/panda-sports/transfer` |
| Credit/Debit Callback URL (Callback Trade) | `https://<domain>/wallet-callback/panda-sports/status` |
| Balance Callback URL (Callback Player Bal) | `https://<domain>/wallet-callback/panda-sports/balance` |

- `transferType` 1 = যোগ, 2 = কাটা। bizType (ডকের উদাহরণ): 1 বেট, 2 সেটেলমেন্ট পেআউট, 3 বাতিল-ফেরত, 5 সেটেলমেন্ট রোলব্যাক। দিক শুধু `transferType` থেকে, তাই ২য় সেটেলমেন্টও কাজ করে।
- একই `transferId` আবার এলে টাকা একবারই নড়ে, আগের উত্তরই ফেরত যায়। `transferId` (≤১৯ অঙ্ক) স্ট্রিং হিসেবেই রাখা হয়।
- Callback Trade `status=0` → আমাদের করা কাটা/যোগ উল্টে দেওয়া হয়। `transferId` আগে না দেখে থাকলে মনে রাখা হয় (`panda_wallet_closed`), পরে সেই add/deduct এলে প্রত্যাখ্যাত (6002)।
- ডকে Callback Trade-এ signature নেই → সুরক্ষা IP whitelist (`middleware/walletIpWhitelist.js`, টেস্ট IP `16.163.151.167`, `34.150.27.205`; প্রোডাকশনে `WALLET_ALLOWED_IPS`) + merchantCode।
- ত্রুটি কোড ডকের Status Code টেবিল থেকে: 1003 sign fail, 2001 no merchant, 2002 no player, 2004 restricted, 3001 lack fund, 6001 invalid amount, 6002 transfer incorrect, 6004 transact no. unexist, 9001 system error।
- নজরদারি (Render লগে খুঁজুন `panda-wallet`): `status-1-unknown-transfer` (প্রোভাইডার সফল বলছে কিন্তু আমরা পাইনি) আর `credit-reversal-shortfall` (ফেরত নেওয়ার মতো ব্যালেন্স ছিল না) — দুটোই হাতে দেখতে হবে।

## DB eSports — ডক অনুযায়ী সম্পূর্ণ (Single Wallet)

উৎস: প্রোভাইডারের ডক (doc.p4x6n.com, v2.2.7)। ডিফল্ট `DB_ESPORTS_WALLET_MODE=single`।

| অংশ | কোড |
|---|---|
| Single Wallet কলব্যাক | `services/dbGaming/esportsSeamless.js`, `routes/dbEsportsCallback.js` |
| register / login (বাইরের API) | `definitions.js` (`opFields`, `opExtras`, `transform`), `client.js` (`REQUEST_FORMAT=query`) |
| বেট রেকর্ড pull | `services/dbGaming/esportsPull.js`, `workers/dbGamingSync.js` → `syncEsports()` |
| টেস্ট | `tests/integration/esportsSingleWallet.test.js` |

eSports merchant ব্যাকএন্ড → Merchant Management-এ বসাতে হবে:

| প্রোভাইডারের নাম | আমাদের URL |
|---|---|
| Credit/Debit API URL | `https://<domain>/wallet-callback/db-esports/transfer` |
| Balance Callback URL | `https://<domain>/wallet-callback/db-esports/balance` |

- **signature (ডক §2.3):** sign ছাড়া সব প্যারামিটার + `key=<DB_ESPORTS_SECRET_KEY>`, নাম অনুযায়ী সাজিয়ে `k=v&…`, MD5 ছোট হাতের। ডকের উদাহরণ (`e84ef8ea…7885`) টেস্টে মেলানো।
- **বাইরের API (সব GET, query string):**
  - `register` → `/api/member/register` (`username, password, tester=0, merchant, time, currency_code=44`)
  - `login` → `/api/v2/member/login` (`username, password, merchant, time, client_ip`(IPv4 → long), `lang`)। উত্তর `{pc, h5}`, মোবাইলে `h5`।
  - সফল `{status:"true"}`; ব্যর্থতায় ত্রুটির লেখা `data`-তে (`the username is already registered` = আগেই আছে)।
- **কলব্যাক `type`:** 1 বেট কাটা, 2 সেটেলমেন্ট যোগ, 3 রোলব্যাক কাটা, 8 অন্যান্য কাটা, 9 অন্যান্য যোগ। বদলাতে হলে `DB_ESPORTS_SW_DEBIT_TYPES` / `DB_ESPORTS_SW_CREDIT_TYPES`। `time` মিলিসেকেন্ডে, `merOrderId` ১২–৩২ অঙ্ক, amount ≥ 0.001 (৩ দশমিক; কাটায় উপরে, যোগে নিচে রাউন্ড)। একই `merOrderId`-এ টাকা একবারই নড়ে।
- **উত্তর:** সফল `{status:"true",code:0,message:"",retry:0,account_balance}`; 101 sign, 600 ব্যালেন্স কম, 601 প্লেয়ার নেই। ব্যালেন্স কলব্যাক `{status:"true",data,message:"success"}` (২ দশমিকে নিচে রাউন্ড)।
- **বেট রেকর্ড:** `/v2/pull/order/queryScroll` (বেট) + `/pull/ticketOrder/query` (Hero Summoning, id-র আগে `t:`)। সেকেন্ডে সময়, ≤৩০ মিনিটের উইন্ডো, শেষ সময় এখন − ৫ মিনিট, `last_order_id` কার্সর, sign-এ ৯ ও ১৭ নম্বর অক্ষরের পরে এবং শুরু/শেষে ২টা করে এলোমেলো অক্ষর (মোট ৪০)। settled: 4–10; বাতিল (void) 4, 7; ড্র (10) turnover-এ গোনা হয় না।

## DB Slots (DB多寳电子) — ডক অনুযায়ী সম্পূর্ণ (Single Wallet)

উৎস: "DB多寳电子API接入文档-单一钱包" V1.1.9। ডিফল্ট `DB_SLOTS_SIGN_MODE=slots-aes`, `DB_SLOTS_WALLET_MODE=single`।

| অংশ | কোড |
|---|---|
| এনভেলপ, লঞ্চ, গেম তালিকা, বেট রেকর্ড | `services/dbGaming/slotsApi.js` |
| Single Wallet কলব্যাক | `services/dbGaming/slotsSeamless.js`, `routes/dbSlotsCallback.js` |
| বেট sync | `workers/dbGamingSync.js` → `syncSlots()` |
| টেস্ট | `tests/integration/slotsSingleWallet.test.js` |

- **এনভেলপ (উভয় দিকে):** `POST <path>?agent=&timestamp=(সেকেন্ড)&randno=(১০ অঙ্ক)&sign=`, বডি `text/plain` = Base64(AES-CBC/PKCS5(JSON, key=`DB_SLOTS_SECRET_KEY` ১৬ অক্ষর, iv=`DB_SLOTS_AES_IV`))। sign = MD5(agent+timestamp+key), শুরু/৯/১৭/শেষে ২টা করে এলোমেলো অক্ষর (৪০)। আমাদের callback-এর উত্তর `{code:1000,msg,data}` একই AES খামে এনক্রিপ্ট করে `text/plain` হিসেবে যায় (প্রোভাইডারের নির্দেশ: Electronic/Live এনক্রিপ্টেড, Sports/eSports plain); `DB_SLOTS_CALLBACK_RESPONSE=plain` দিলে সাধারণ JSON। প্রোভাইডারের API উত্তর JSON বা এনক্রিপ্টেড দুটোই পড়া যায়। টাকা **পয়সায় (分)**।
- **আমাদের কল:** `/launchGame` (লবি) / `/launchGameById` (একটা গেম) — প্লেয়ারও এতেই তৈরি হয় (`memberPwd` = MD5, `deviceType` 0 win/1 mac/2 ios/3 android)। `/gameConfig` → লবিতে প্রতিটা গেমের কার্ড (status 2 = বন্ধ)। `/queryGameOrders` (Bet Info host) → ≤৩০ মিনিট, বেইজিং-দিনের সীমা পেরোয় না, ≤১ মাস।
- **কলব্যাক (প্ল্যাটফর্মকে দেওয়ার URL):**
  - `https://<domain>/wallet-callback/db-slots/balanceChange` — tradeType 1 বেট −, 2 পেআউট +, 3 বাতিল (refTradeId উল্টায়; অজানা হলে 1000 আর পরে সেই trade এলে প্রত্যাখ্যান), 4 অ্যাক্টিভিটি +। একই tradeId → প্রথম code, বর্তমান ব্যালেন্স। ত্রুটি 10001/10002/10003/10004।
  - `https://<domain>/wallet-callback/db-slots/queryBalance` — ব্যালেন্স পয়সায় (10101/10102/10103)।
  - `https://<domain>/wallet-callback/db-slots/queryOrderStatus` — status 1 / 10201 না পেলে।
- **IV:** ডক বলে IV প্ল্যাটফর্ম দেয় (প্রতি মার্চেন্ট আলাদা) — `DB_SLOTS_AES_IV` না দিলে প্রোভাইডার বন্ধ থাকে।

## ⚠️ যা এখনো ডক দেখে মেলাতে হবে

API ডকুমেন্টগুলো (api-doc-2.dbsporxxxw1box.com, doc.p4x6n.com, Duobao Google Drive) কোড লেখার সময় খোলা যায়নি। তাই নিচেরগুলো ডিফল্ট অনুমান — কোড না বদলেই env দিয়ে ঠিক করা যায়:

- সাইন পদ্ধতি: `<P>_SIGN_MODE`, `<P>_SIGN_CASE`, `<P>_SIGN_FIELD`
- এন্ডপয়েন্ট: `<P>_PATH_REGISTER|LOGIN|BALANCE|DEPOSIT|WITHDRAW|TRANSFER_QUERY|GAMES|BET_RECORDS`
- প্যারামিটারের নাম: `<P>_FIELD_ACCOUNT|AMOUNT|ORDER_NO|…`
- কোড: `<P>_SUCCESS_CODES`, `<P>_EXISTS_CODES`, `<P>_REJECTED_CODES`, `<P>_NOT_FOUND_CODES`, `<P>_TRANSFER_SUCCESS_STATUSES`

ডক পাওয়া গেলে ডিফল্টগুলো `services/dbGaming/definitions.js`-এ বসিয়ে দেওয়া ভালো।

## অ্যাডমিন এন্ডপয়েন্ট

| | |
|---|---|
| `GET /api/admin/db-gaming/status` | তিনটার কনফিগ অবস্থা |
| `GET /api/admin/db-gaming/<id>/health` | পূর্ণ ডায়াগনস্টিক |
| `GET /api/admin/db-gaming/transfers?status=unknown,manual_review` | আটকে থাকা ট্রান্সফার |
| `POST /api/admin/db-gaming/transfers/<id>/check` | এখনই আবার যাচাই |
| `POST /api/admin/db-gaming/transfers/<id>/resolve` `{ "outcome": "success" \| "failed" }` | হাতে সিদ্ধান্ত (অডিট লগ হয়) |

## টেস্ট

```bash
npx jest tests/unit/dbGamingClient.test.js tests/integration/dbGamingWallet.test.js tests/integration/dbGamingRoutes.test.js
```
ইন্টিগ্রেশন টেস্ট আসল Postgres ও একটা নকল প্রোভাইডার (প্রতিটা রিকোয়েস্টের সাইন যাচাই করে) ব্যবহার করে।
