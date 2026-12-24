# SMS ব্রিজ (পেমেন্ট ফোনের অ্যাপ)

অফিসিয়াল sender-এর লেনদেনের SMS `https://bet420.net`-এ পাঠায়। আর কিছুই ফোন থেকে বেরোয় না। সাইটে কীভাবে চালু করবেন: `docs/SMS_DEPOSIT.md`।

## একবারের কাজ: signing key (ফোন থেকেই হয়)
Android একই key-তে সই করা অ্যাপেই আপডেট বসতে দেয়। তাই key একবার বানিয়ে GitHub-এ রেখে দিতে হয়।

1. ফোনের ব্রাউজারে GitHub-এ রিপো খুলুন। মেনুতে কিছু না পেলে ব্রাউজারের **Desktop site** চালু করুন।
2. **Settings → Secrets and variables → Actions → New repository secret**
   - Name: `ANDROID_KEYSTORE_PASSWORD`
   - Secret: ৩০ অক্ষরের একটা এলোমেলো পাসওয়ার্ড (ফোনের পাসওয়ার্ড ম্যানেজার দিয়ে বানান ও সেখানেই রেখে দিন)।
3. **Actions → android-app → Run workflow** → **signing key বানাও (একবারই)** বেছে চালান।
4. শেষ হলে ওই রানের পাতার নিচে **signing-key** নামান। জিপ খুলে `signing-key.txt`-এর পুরো লেখা কপি করুন।
5. আবার **New repository secret**
   - Name: `ANDROID_KEYSTORE_BASE64`
   - Secret: কপি করা লেখা।
6. `signing-key.txt` পাসওয়ার্ড ম্যানেজারে রেখে ফোন থেকে মুছে দিন। GitHub-এর কপি ১ দিন পরে নিজে মুছে যায়।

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
