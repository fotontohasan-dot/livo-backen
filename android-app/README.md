# SMS ব্রিজ (পেমেন্ট ফোনের অ্যাপ)

অফিসিয়াল sender-এর লেনদেনের SMS `https://bet420.net`-এ পাঠায়। আর কিছুই ফোন থেকে বেরোয় না। সাইটে কীভাবে চালু করবেন: `docs/SMS_DEPOSIT.md`।

## একবারের কাজ: signing key (ফোন থেকেই হয়)
Android একই key-তে সই করা অ্যাপেই আপডেট বসতে দেয়। তাই key একবার বানিয়ে GitHub-এ রেখে দিতে হয়। **ক্রম বদলাবেন না।**

1. **দুই PR merge করুন:** আগে সার্ভারেরটা, তারপর অ্যাপেরটা।
2. **রিপো private করুন:** ফোনের ব্রাউজারে রিপো খুলুন (মেনুতে কিছু না পেলে **Desktop site** চালু করুন) → **Settings → General** → একদম নিচে **Danger Zone → Change visibility → Change to private**। private না হলে পরের ধাপ নিজে থেমে যায়।
3. **key বানান:**
   - **Settings → Secrets and variables → Actions → New repository secret**। Name: `ANDROID_KEYSTORE_PASSWORD`, Secret: ৩০ অক্ষরের এলোমেলো পাসওয়ার্ড (পাসওয়ার্ড ম্যানেজারে বানান ও রেখে দিন)।
   - **Actions → android-app → Run workflow** → **signing key বানাও (একবারই)** বেছে চালান।
4. **secret বসান:**
   - রান শেষ হলে সেই পাতার নিচে **signing-key** নামান। জিপ খুলে `signing-key.txt`-এর পুরো লেখা কপি করুন।
   - আবার **New repository secret**। Name: `ANDROID_KEYSTORE_BASE64`, Secret: কপি করা লেখা।
   - `signing-key.txt` পাসওয়ার্ড ম্যানেজারে রেখে ফোন থেকে মুছে দিন।
5. **artifact মুছে ফেলুন:** ওই রানের পাতায় **signing-key**-র পাশের মোছার চিহ্ন (🗑) চাপুন। এটা না মোছা পর্যন্ত রিপো আবার public করবেন না।

key বা পাসওয়ার্ড হারালে নতুন অ্যাপ বসাতে পুরনোটা মুছতে হবে ও ফোন আবার জোড়া লাগাতে হবে। এগুলো কাউকে দেবেন না, চ্যাটেও না।

## APK নামানো
1. **Actions → android-app → Run workflow → APK বানাও**। `android-app/` বদলে main-এ গেলে নিজেও চলে।
2. রানের পাতার নিচে **sms-bridge-apk** নামান, জিপ খুলে `.apk` চাপুন।
3. ফোন "অজানা উৎস" নিয়ে জিজ্ঞেস করলে অনুমতি দিন। Play Protect সতর্ক করলে **More details → Install anyway**।

আপডেটও একইভাবে; পুরনো অ্যাপ মুছবেন না।

## ডেভেলপারের জন্য
- `core/`: Android ছাড়া চলে (ফিল্টার, দুই SIM, সই, এনক্রিপ্ট করা জমা, আবার-পাঠানো)। টেস্ট: `./gradlew :core:test -PcoreOnly`
- `app/`: SMS receiver, `specialUse` foreground service (৫ মিনিটে heartbeat), WorkManager, Keystore, একটাই পাতা।
- দুটো কী-ই Android Keystore-এ। সইয়ের কী ঢোকানোর পরে অ্যাপ নিজেও পড়তে পারে না।
