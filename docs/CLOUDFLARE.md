# Cloudflare (CDN/WAF) বসানোর পরিকল্পনা

ডোমেইন ও Cloudflare অ্যাকাউন্ট মালিকের। ক্রম মেনে করুন; প্রতিটা ধাপের পর সাইট খুলে লগইন দেখুন।

1. Cloudflare-এ সাইট যোগ করুন, ডোমেইনের nameserver বদলান, ওয়েব রেকর্ডে কমলা মেঘ (Proxied) চালু করুন।
2. SSL/TLS → মোড **Full (strict)**। Flexible নয়, তাতে রিডাইরেক্ট ঘুরতে থাকে।
3. SSL/TLS → Edge Certificates: **Minimum TLS Version 1.2**, **Always Use HTTPS** চালু।
4. Caching: ডিফল্ট রাখুন। "Cache Everything" নিয়ম বানাবেন না, ব্যক্তিগত পাতা জমা হতে পারে।
5. Security → WAF: Managed Rules চালু। Rate limiting: `/login`, `/register`, `/admin/login`।
   DDoS protection ডিফল্টেই চালু, বন্ধ করবেন না। Bot rules-এ শুধু "Definitely automated"-এ challenge।
   VPN, মোবাইল নেটওয়ার্ক, শেয়ার করা IP, দেশ বা User-Agent দেখে ব্লক করবেন না।
   এই পথগুলোতে challenge বা bot rule বসাবেন না (WAF → Custom rules → Skip), নইলে টাকা ও নোটিফিকেশন আটকে যাবে:
   `/wallet-callback/`, `/provider/`, `/payment/sslcommerz/`, `/api/telegram/webhook`, `/telegram-webhook`।
6. **আসল IP যাচাই:** ফোনের ডেটা দিয়ে অ্যাডমিন → সিকিউরিটি স্ট্যাটাস খুলে "সাইট আপনার যে IP দেখছে" ঘরটা "what is my IP" সাইটের সাথে মিলান।
   মিললে `TRUST_PROXY_HOPS`-এ হাত দেবেন না। না মিললে ডেভেলপারকে জানান; আন্দাজে বদলাবেন না।
7. **সরাসরি origin আটকানো:**
   - Render → web সার্ভিস → Settings → Custom Domains-এ `onrender.com` সাবডোমেইন বন্ধ করুন।
   - Cloudflare → Rules → Transform Rules → Modify Request Header: সব অনুরোধে `x-origin-verify` = একটা এলোমেলো ৪০+ অক্ষর।
   - সাইট চালু আছে দেখে **তারপর** Render-এ `ORIGIN_VERIFY_SECRET`-এ একই মান বসান। আগে বসালে সাইট 403 দেবে।
   - ৩২ অক্ষরের কম দিলে সার্ভার উঠবে না।
   - ফেরত: `ORIGIN_VERIFY_SECRET` মুছে দিলেই আগের মতো।
   - প্রোভাইডারের callback ঠিকানা যেন নিজের ডোমেইনের হয়, `onrender.com` নয়।
8. **শেষ পরীক্ষা:** Render → web সার্ভিস → অ্যাডমিন → **সিকিউরিটি স্ট্যাটাস**। বাকি থাকা সেটিংয়ের শুধু নাম দেখায়। একই তালিকা অ্যাডমিন → সিকিউরিটি স্ট্যাটাসের ওপরে থাকে।
   মোবাইল ডেটা থেকে `https://<সার্ভিস>.onrender.com` খুলে 403 বা বন্ধ পাতা আসে কি না দেখুন।

## অ্যাডমিন ডোমেইন (adminbet.tech)

১ জানুয়ারি ২০২৭-এ পড়া অবস্থা: SSL **Full**, minimum TLS **1.0**, Always Use HTTPS **বন্ধ**, WAF custom rule ও rate limit **একটাও নেই**।
একবারে একটা বদলান, প্রতিবার অ্যাডমিনে লগইন দেখুন। উপরে সাইট বাছার সময় **adminbet.tech** নিন।

1. **SSL/TLS → Overview → Full (strict)**। 526 এলে সাথে সাথে **Full**-এ ফিরুন।
2. **SSL/TLS → Edge Certificates**: Minimum TLS Version **1.2**; Always Use HTTPS **On**। bet420.net-এও এই দুটো বাকি।
3. **Security → Security rules → Create rule → Rate limiting rule**, নাম `admin-login`:
   - Expression: `(http.request.uri.path eq "/admin/login")`
   - ১০ সেকেন্ডে **10**টা, গোনা IP ধরে, কাজ **Block**, ১০ সেকেন্ড। ফ্রি প্ল্যানে নিয়ম একটাই।
   - এটা সার্ভারের বোঝা কমায়। পাসওয়ার্ড আন্দাজ ঠেকায় সার্ভারের নিজের সীমা (ডাটাবেসে হুবহু গোনা)।
4. **Custom rule**, নাম `scanner`, কাজ **Block**:
   `(http.request.uri.path contains "/.env") or (http.request.uri.path contains "/.git") or (starts_with(http.request.uri.path, "/wp-")) or (ends_with(http.request.uri.path, ".php"))`
   `ends_with` প্ল্যানে না নিলে শেষ অংশটা বাদ দিন।
5. **Access (ইচ্ছামতো):** অ্যাডমিন পাতার আগে Cloudflare-এর নিজের লগইন বসায়, অর্থাৎ অ্যাডমিনদের জন্য **আরেকটা ধাপ**। মালিক চাইলে তবেই।
   - Zero Trust → Access → Applications → Self-hosted, ডোমেইন `adminbet.tech`; Policy **Allow**, শুধু অ্যাডমিনদের ইমেইল।
   - সাথে `/health` ও `/ready`-এর জন্য আলাদা application, policy **Bypass**; নইলে `uptime.yml` সাইট বন্ধ ভাববে।
   - আটকে গেলে application মুছলেই আগের অবস্থা।
