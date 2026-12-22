# KYC ডকুমেন্ট স্টোরেজ

KYC ডকুমেন্ট আমাদের নিজস্ব media store-এ থাকে (`services/mediaStore.js`):
Cloudflare R2 প্রাইভেট বাকেট অথবা `MEDIA_STORE=db` হলে নিজের Postgres।
নতুন আপলোড যায় `kyc/` ফোল্ডারে, যা public `/media/<key>` রুটে কখনোই
পরিবেশন হয় না — লগইন করা ইউজারও সরাসরি খুলতে পারে না।

অ্যাডমিন প্যানেল ডকুমেন্ট দেখায় প্রমাণীকৃত প্রক্সি রুট দিয়ে
(`kyc_view` পারমিশন লাগে): RBAC যাচাই, অডিট লগ, `no-store` ক্যাশ হেডার,
এবং ব্রাউজারে আসল স্টোরেজ ঠিকানা যায় না। বাইরের URL-এর ডকুমেন্ট
গ্রহণ করা হয় না — শুধু নিজস্ব media store-এর ছবি (jpg/png/webp),
আর জমা দেওয়ার আগে ফাইলটা store-এ সত্যিই আছে কিনা যাচাই হয়।

Media store configured না থাকলে আপলোড friendly error দেয়, crash করে না।
সেট করতে হয় যেকোনো একটা: `MEDIA_STORE=db`, অথবা
`R2_ACCOUNT_ID` + `R2_ACCESS_KEY_ID` + `R2_SECRET_ACCESS_KEY` + `R2_BUCKET`।
