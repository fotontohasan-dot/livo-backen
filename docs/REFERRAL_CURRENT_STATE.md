# রেফারেল / বোনাস — বর্তমান অবস্থা (শুধু পড়া-রিপোর্ট, কোড/ডাটা অপরিবর্তিত)

ভিত্তি: ব্রাঞ্চ `feat/referral-v2-engine` @ a77868e1 (main c188991b মার্জসহ)। DB-তে সংযোগ ছিল না, তাই সংখ্যা যাচাই হয়নি।

## কোনটা কার্যকর
- **এই হেডে `services/referral.js` সিনট্যাক্স-ভাঙা (লাইন ~292)** — মার্জে দুটো `teamRes` SELECT মিশেছে; `node --check` ব্যর্থ। `routes/auth`, `routes/profile` ইত্যাদি এটা require করে, তাই এই হেডে অ্যাপ বুট হবে না।
- বুট ঠিক হলে ইচ্ছাকৃত পথ = **V2 ইঞ্জিন** (`services/referralRewards.js`), ডিপোজিট COMMIT-এর পরে `payment.js`/`admin.js`/`gatewayReconcile.js`/`walletCallback.js` থেকে ডাকা। main-এর `processReferralDeposit` (4be1de61) এই ব্রাঞ্চে **কেউ ডাকে না** (মৃত কোড)।
- **main (c188991b) নিজে** পুরোনো পথ চালায়: `payment.js:848` `processReferralDeposit`, `referrals.signup_bonus_paid/bonus_held/hold_reason`, ন্যূনতম ডিপোজিট env `REFERRAL_MIN_DEPOSIT` (না থাকলে ১০০), `same_phone/same_ip/same_device` হলে `bonus_held` (IP-তেও আটকায়)। V2 ও main এক ব্রাঞ্চে মেলেনি।

## ১) টিয়ার
৫ ধাপ, সংখ্যা = আগের paid + ১: ১=১০০, ২–৫=২০০, ৬–১৫=৪০০, ১৬–৫০=৮০০, ৫১+=১৫০০ (কয়েন = BDT ১:১)। নাম নেই (শুধু ক্রমিক)।
- V2: `site_settings.referral_tiers` (JSON) + `referral_min_deposit`=৫০০; অ্যাডমিন সেটিংস ফর্মে নেই। main: হার্ডকোড `signupBonusFor()`।
- ইউজার পাতা `views/profile/referral.ejs`: সফল রেফারেল সংখ্যা ও "পরবর্তী বোনাস" দেখায়, টিয়ার নাম নেই। অ্যাডমিন `views/admin/referrals.ejs`: মোট/pending/held/bonus-paid কার্ড ও তালিকা। লোকেল `referral_bonus` এখনও "প্রতি রেফারেলে ৩০০০" (পুরোনো, ভুল কপি)।
- আলাদা: ৩-লেভেল বেট-কমিশন (settings `referral_commission_tier{1,2,3}_percent` = ২.৫/১.৫/০.৮%), প্রতি বেট/ক্যাসিনো স্টেকে; অ্যাডমিন ফর্মে সম্পাদনযোগ্য।

## ২) রেফারার বোনাস কখন/কত/কোথায়
- রেফার-করা ইউজারের প্রথম যোগ্য approved ডিপোজিটে (V2: ≥৫০০; main: ≥১০০ ডিফল্ট), সাইন-আপে নয়।
- **একটাই ব্যালেন্স**: `users.coins` (বোনাস আলাদা ওয়ালেটে নয়)। `bonuses` সারিতে `referral` টাইপ: স্পোর্টস ৩x, ক্যাসিনো ০x। উত্তোলনযোগ্যতা ওয়েজারিং শেষ না হওয়া পর্যন্ত *উইথড্র-লক* দিয়ে আটকানো, ব্যালেন্স আলাদা নয়।
- রেফার-করা ইউজার রেফারেল বোনাস পায় না (শুধু First Deposit Bonus)।

## ৩) First Deposit Bonus (`payment.js creditApprovedDeposit`)
ইউজার ডিপোজিটে `want_bonus` টিক দিলে: ১ম ডিপোজিট ১০০%, শুক্রবার (১ম-এর পর) ৮০%, অন্য ডিপোজিট ৫০%; ক্যাপ ১৫০০০ (`MAX_BONUS`); ন্যূনতম ডিপোজিট ১০০ (`amount < 100` প্রত্যাখ্যাত); ওয়েজারিং `deposit`: স্পোর্টস ৫x (সেটিং `turnover_multiplier`, ডিফল্ট সিড ৩), ক্যাসিনো ৫x; **স্পোর্টস অথবা ক্যাসিনো — যেকোনো একটা পূরণ হলেই সম্পন্ন**। যায় `users.coins`-এ। (পিএম-এর "১ম ডিপোজিট" ছাড়া রিলোড ৫০%/শুক্র ৮০% ও "১৫%" নিয়মের সঙ্গে মেলে না।)

## ৪) বোনাস ট্র্যাকিং
- টেবিল `bonuses` (`bonus_type`: deposit/daily/referral, `bonus_amount`, `sports_required/done`, `casino_required/done`, `status`: active/completed/forfeited/pending_review)। একই ইউজারের একাধিক active বোনাস একসাথে থাকতে পারে (কোনো সীমা নেই)।
- বেটে কমা: `addTurnover` **প্রতিটি active বোনাসেই পুরো স্টেক যোগ করে** (ভাগ হয় না — একই বেট সব বোনাসের টার্নওভার একসাথে এগোয়)। স্পোর্টস: `matches.js:531` (প্লেসের সময়, `risk`), `accumulator.js:148`; ক্যাসিনো: `queueHandlers.js:141`। lay-বেটে `risk` গোনা হয়। কোনো ফিল্টার নেই: **বোনাস-ফান্ডেড বনাম ক্যাশ-ফান্ডেড বেট আলাদা করা যায় না**, ওডস/বাজির ফলাফলও দেখা হয় না।
- উত্তোলন-লক: `canWithdraw()` — কোনো `active` বোনাস থাকলেই `allowed:false` (বাকি টার্নওভার সহ)। চেক `payment.js` ৫২৬/৫৬২/৬২৫; ন্যূনতম উইথড্র ২০০। `forfeitBonuses` বোনাস বাতিল করে।

## ৫) ফ্রি বেট
আছে: `free_bets` টেবিল (UNIQUE(user_id, reason)), অ্যাডমিন গ্রান্ট (`POST /admin/users/:id/freebet`, সর্বোচ্চ ১০,০০,০০০), ইউজার প্রোফাইল থেকে ক্লেইম। ক্লেইমে **নগদ কয়েন হিসেবে `users.coins`-এ যোগ হয়** + `deposit`-টাইপ বোনাস (৫x)। অর্থাৎ আসল "ফ্রি বেট টোকেন" (স্টেক-ফেরত-নয়) নয়, বোনাস-নগদ। `reason='admin'` একজন ইউজারে একবারই (ডুপ্লিকেট নীরবে বাদ)।

## ৬) রেভ-শেয়ার ডেটা
- আছে: `bets` (stake, status, potential_payout, bet_type, created_at, is_demo), `provider_transactions` (user_id, type bet/win/rollback, amount, balance_before/after, created_at), `coin_transactions`, অ্যাডমিন ড্যাশবোর্ডে দৈনিক GGR (`admin.js ~3048`)। ইউজার-মাসিক মোট বাজি/জেতা/ক্যাসিনো যোগফল এই টেবিল থেকে কোয়েরি করা সম্ভব।
- নেই: ইউজার-মাসিক সামারি টেবিল; **বোনাস-ফান্ডেড স্টেক চিহ্নিত কলাম নেই** (একক ব্যালেন্স)। তাই "বোনাস-ফান্ডেড বাজি বাদ" এখন সম্ভব নয়।

## ৭) বিদ্যমান ডেটা
রেফারেল (মোট/paid/pending/held) ও বোনাস সারি সংখ্যা: **যাচাই হয়নি** (লাইভ/স্টেজিং DB-তে সংযোগ ছিল না)। কোয়েরি:
```sql
SELECT COUNT(*) total, COUNT(*) FILTER (WHERE signup_bonus_paid AND NOT bonus_held) paid,
       COUNT(*) FILTER (WHERE NOT signup_bonus_paid) pending, COUNT(*) FILTER (WHERE bonus_held) held FROM referrals;
SELECT bonus_type, status, COUNT(*) FROM bonuses GROUP BY 1,2;
SELECT status, COUNT(*) FROM referral_rewards GROUP BY 1;  -- V2 মাইগ্রেশনের পর
```

## ৮) নতুন নিয়মের সঙ্গে সংঘর্ষ
1. **দুই রেফারেল বাস্তবায়ন একসাথে** (main-এর `bonus_held` বনাম V2 `referral_rewards`) — আগে একটা বাছতে হবে; ১০০ বনাম ৫০০ ন্যূনতম, IP-তে আটকানো বনাম না।
2. **একক ব্যালেন্স**: "বোনাস ব্যালেন্স" আলাদা নেই, তাই ১৫% ক্যাপ/টার্নওভার-পরে-উত্তোলনযোগ্য হিসাব, রেভ-শেয়ার থেকে বোনাস-ফান্ডেড বাদ দেওয়া — স্কিমা পরিবর্তন লাগবে (বোনাস ওয়ালেট বা বেটে ফান্ডিং-উৎস কলাম)।
3. **টার্নওভার সবার জন্য বাধ্যতামূলক**: বর্তমানে `daily`/`referral`/`deposit` আছে; ফ্রি বেট ক্লেইম `deposit` নিয়মে যায়। প্রতিটা বোনাস আলাদা প্রগ্রেস নয়, একই স্টেক সবগুলোতে গোনা হয়; ডিপোজিট বোনাস "স্পোর্টস অথবা ক্যাসিনো" — নতুন নিয়মে কঠোর করতে হলে `checkAndComplete` বদলাতে হবে।
4. **ফ্রি বেট ২০–৫০ BDT**: বর্তমানে অ্যাডমিন যেকোনো পরিমাণ (১০ লক্ষ পর্যন্ত) দিতে পারে, রেঞ্জ-সীমা নেই; নগদ-কয়েন মডেল, `reason` ইউনিক সীমা।
5. **১৫% ক্যাপ**: বর্তমান ক্যাপ ১৫০০০ টাকা (শতাংশ নয়); শুক্র ৮০%/অন্য ৫০%/১ম ১০০% শতাংশ বর্তমান নিয়মের সঙ্গে সংঘর্ষ।
6. **রেভ-শেয়ার ২% আজীবন**: বিদ্যমান ৩-লেভেল বেট-কমিশন (২.৫/১.৫/০.৮% স্টেকের ওপর) পুরোপুরি আলাদা মডেল — একসাথে চললে ডাবল-পেআউট; আজীবন-ফ্ল্যাগ/মাসিক নেট রেভিনিউ হিসাব নেই।
