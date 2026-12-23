# ডাটাবেসের সারি-ভিত্তিক সুরক্ষা (RLS)

কোডে ভুল হলেও এক ইউজারের কার্ড, KYC, ডিপোজিট/উইথড্র, লেনদেন, চ্যাট, বেট বা ডিভাইসের তথ্য আরেকজনের কাছে যায় না। ডাটাবেস নিজেই আটকায়।

**ডিফল্টে বন্ধ।** চালু করতে দুটো জিনিস লাগে: সীমিত ডাটাবেস ইউজার (`docs/ENV_RENDER.md`) ও `RLS_TABLES`।

## চালু করার ধাপ (আগে staging, পরে production)
1. Render → `livo-web` → **Manual Backup** নিন (অ্যাডমিন → Backup) ও ডাউনলোড করুন।
2. `scripts/sql/app_role.sql` চালানো আছে এবং `DATABASE_URL` ও `MIGRATION_DATABASE_URL` আলাদা ইউজারে, দেখে নিন।
3. একবারে একটা টেবিল যোগ করে ডিপ্লয় দিন, এই ক্রমে:
   `RLS_TABLES=bank_cards` → `,kyc_requests` → `,chat_messages` → `,payment_requests` → `,coin_transactions` → `,device_sessions` → `,bets`
4. প্রতিবার দেখুন: লগইন, কার্ড যোগ, ডিপোজিট, Telegram-এ Approve, উইথড্র, গেমে ঢোকা, একটা settlement, অ্যাডমিনের তালিকা। এক দিন চললে পরেরটা।
5. লগে `ইউজার বা scope ছাড়া সুরক্ষিত টেবিলের কোয়েরি` এলে সেই টেবিল তালিকা থেকে সরান ও লগের লাইনটা জানান।

## ফেরানো
টেবিলের নাম `RLS_TABLES` থেকে মুছে আবার ডিপ্লয় দিন (সব বন্ধ করতে খালি রাখুন)। বুটের migration সেই টেবিলের সুরক্ষা ও policy তুলে নেয়। কোনো তথ্য বদলায় না।

## কে কী দেখে
| কাজ | যা দেখে |
|---|---|
| লগইন করা ইউজার | শুধু নিজের সারি |
| এজেন্ট | শুধু নিজের ইউজারদের লেনদেন |
| `staff`: অ্যাডমিন প্যানেল (অনুমতি যাচাইয়ের পরে), Telegram-এর বোতাম | সব সারি |
| `callback`: গেটওয়ে ও গেম প্রোভাইডার | `payment_requests`, `coin_transactions`, `bets` |
| `job`: settlement, রেফারেল, প্রতারণা যাচাই, শিডিউল | সব সারি |
| `backup` | সব সারি |
| `public`: সাম্প্রতিক জয় ও মোট হিসাব | `coin_transactions`, `bets`, শুধু পড়া |
| কিছুই বলা নেই | **কোনো সারি নয়** |

## কোডে নিয়ম
- কার হয়ে কাজ হচ্ছে তা `services/dbContext.js` থেকে আসে; প্রতিটা transaction-এর ভেতরে `set_config(…, true)` দিয়ে বসে, তাই pool-এর সংযোগে থেকে যায় না। কোথাও সাধারণ `SET` লিখবেন না।
- অন্য ইউজারের সারি লাগে এমন নতুন ফাংশন `runAs('job', …)` বা `scoped('job', …)` দিয়ে চালাবেন, পুরো রুট নয়।
- নতুন টেবিল যোগ: `services/rowSecurity.js`-এর `TABLES`।

## নজরদারি
`security_watch` কাজটা ডাটাবেসের ইউজার, টেবিলের অনুমতি, policy বা নতুন সরাসরি সংযোগে বদল দেখলে অডিট লগে লেখে ও Telegram-এ জানায়।
কে কোন SQL চালিয়েছে তার পূর্ণ লগ (`pgaudit`, `log_statement`, `log_connections`) ডাটাবেস সার্ভারের সেটিং। অ্যাপ থেকে তা চালু করা যায় না, আর Render-এ এটা চালু করা যায় কি না তা **যাচাই করা হয়নি**: Render Support-এ জিজ্ঞেস করতে হবে।

## গতি (লোকাল মাপ: প্রতি টেবিলে ২ লাখ সারি, ৪ CPU; Render-এ মাপা হয়নি)
| কাজ | বন্ধ | চালু |
|---|---|---|
| ইউজারের লেনদেন, পেমেন্ট ও বাজির তালিকা | ০.৩–০.৬ ms | ০.৫–০.৮ ms |
| খাতায় একটা লেনদেন লেখা | ০.৫ ms | ০.৮ ms |
| ডিপোজিটে TrxID আগে ব্যবহার হয়েছে কি না | ০.৬ ms | ১.০ ms |
| ওয়ালেট callback-এ TrxID দিয়ে ডিপোজিট খোঁজা | ০.৭ ms | ১.২ ms |
| সেকেন্ডে অনুরোধ (৫০টা একসাথে) | ৪,৪৭৪ | ৩,৩৬৭ |

TrxID খোঁজা চলে `payment_requests.trx_key` কলামে। ডাটাবেস নিজে এটা `transaction_id` থেকে বানায়, হাতে লেখা যায় না। কোন ইউজার কোন সারি দেখবে তার নিয়ম একই। প্রথম ডিপ্লয়ে কলামটা যোগ হওয়ার সময় টেবিলটা অল্পক্ষণ আটকে থাকে (লোকালে ২ লাখ সারিতে ১.৮ সেকেন্ড)।
ফেরাতে: `ALTER TABLE payment_requests DROP COLUMN trx_key;`, তবে আগে পুরনো সংস্করণ ডিপ্লয় করে। পুরনো সংস্করণ কলামটা থাকলেও চলে।

## ডাটাবেসের বাকি সুরক্ষা ও প্রমাণ
| বিষয় | অবস্থা | কোথায় যাচাই |
|---|---|---|
| TLS সার্টিফিকেট যাচাই | production-এ বন্ধ করা যায় না | `docs/DATABASE_TLS.md`, `tests/unit/dbSslStaging.test.js` |
| Parameterized query | নতুন কাঁচা `${}` SQL ঢুকলে CI আটকায় | `tests/security/rawOutputBaseline.test.js` |
| Transaction অক্ষত থাকা | একসাথে অনেক উইথড্র, বাজি ও callback-এ টাকা একবারই নড়ে | `moneyConcurrency20`, `concurrentDebitRace`, `providerWalletIdempotency` |
| এনক্রিপ্টেড ব্যাকআপ ও ফেরানো | `BACKUP_ENCRYPTION_KEY` লাগে | `tests/integration/backup.test.js`, `backupRestoreDrill.test.js`; staging-এ আসলটা করা হয়নি |
| বাইরে থেকে ডাটাবেসে ঢোকা | **মালিকের কাজ:** Render → PostgreSQL → Networking/Access Control-এ বাইরের সব ঠিকানা (`0.0.0.0/0`) সরান, অ্যাপে Internal URL দিন | Render-এর পাতায় দেখে |
