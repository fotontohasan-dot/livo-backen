# Cloudflare (CDN/WAF) বসানোর পরিকল্পনা

ডোমেইন ও Cloudflare অ্যাকাউন্ট মালিকের। ক্রম মেনে করুন; প্রতিটা ধাপের পর সাইট খুলে লগইন দেখুন।

1. Cloudflare-এ সাইট যোগ করুন, ডোমেইনের nameserver বদলান, ওয়েব রেকর্ডে কমলা মেঘ (Proxied) চালু করুন।
2. SSL/TLS → মোড **Full (strict)**। Flexible নয়, তাতে রিডাইরেক্ট ঘুরতে থাকে।
3. SSL/TLS → Edge Certificates: **Minimum TLS Version 1.2**, **Always Use HTTPS** চালু।
4. Caching: ডিফল্ট রাখুন। "Cache Everything" নিয়ম বানাবেন না, ব্যক্তিগত পাতা জমা হতে পারে।
5. Security → WAF: Managed Rules চালু। Rate limiting: `/login`, `/register`, `/admin/login`।
   দেশ, VPN বা IP ধরে ব্লক করবেন না। `/wallet-callback/` পথে challenge বসাবেন না, প্রোভাইডার আটকে যাবে।
6. **আসল IP যাচাই:** ফোনের ডেটা দিয়ে অ্যাডমিন → সিকিউরিটি স্ট্যাটাস খুলে "সাইট আপনার যে IP দেখছে" ঘরটা "what is my IP" সাইটের সাথে মিলান।
   মিললে `TRUST_PROXY_HOPS`-এ হাত দেবেন না। না মিললে ডেভেলপারকে জানান; আন্দাজে বদলাবেন না।
7. **সরাসরি origin আটকানো:**
   - Render → web সার্ভিস → Settings → Custom Domains-এ `onrender.com` সাবডোমেইন বন্ধ করুন।
   - Cloudflare → Rules → Transform Rules → Modify Request Header: সব অনুরোধে `x-origin-verify` = একটা এলোমেলো ৪০+ অক্ষর।
   - সাইট চালু আছে দেখে **তারপর** Render-এ `ORIGIN_VERIFY_SECRET`-এ একই মান বসান। আগে বসালে সাইট 403 দেবে।
   - ফেরত: `ORIGIN_VERIFY_SECRET` মুছে দিলেই আগের মতো।
   - প্রোভাইডারের callback ঠিকানা যেন নিজের ডোমেইনের হয়, `onrender.com` নয়।
