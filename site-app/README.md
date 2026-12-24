# Bet420 অ্যাপ (খেলোয়াড়দের Android অ্যাপ)

`https://bet420.net` অ্যাপ হিসেবে খোলে: লগইন মনে থাকে, গেম ভেতরেই চলে, নেট না থাকলে নিজের পাতা দেখায়। সাইট বদলালে অ্যাপ আপডেট লাগে না। Android 8 বা নতুন।

- **বানানো:** `site-app/` বদলে main-এ গেলে, বা **Actions → site-app → Run workflow**। APK সই হয়ে নিজে সাইটে যায় (`android-app/tools/publish.py`)।
- **নামানো:** উপরের **APP** বোতাম (`/app/download`), প্রোফাইল → অ্যাপ ডাউনলোড। iPhone-এ Add to Home Screen-এর নিয়ম দেখায়।
- **signing key:** SMS ব্রিজেরটাই (`ANDROID_KEYSTORE_PASSWORD`, `android-app/README.md`)।
- অ্যাপের ভেতরে Google লগইনের বোতাম দেখানো হয় না, কারণ Google অ্যাপের ভেতরের পাতায় লগইন করতে দেয় না।
