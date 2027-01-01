# ডাটাবেস TLS যাচাই (Render)

## আচরণ (server-rs/src/db.rs → `resolveSslConfig`)
| পরিবেশ | `DATABASE_SSL_INSECURE=true` হলে |
|---|---|
| প্রোডাকশন (`NODE_ENV=production`, `APP_ENV` staging নয়) | **বুট ব্যর্থ** (throw) — অ্যাপ চালু হবে না |
| staging (`APP_ENV=staging`) | শুধু সতর্কতা লগ; যাচাই বন্ধ থাকে |
| ডিফল্ট (ভ্যারিয়েবল খালি) | যাচাই চালু (প্রোডাকশন), `rejectUnauthorized: true` |

`DATABASE_SSL=false` এবং `NODE_ENV=test` সবকিছুর ওপরে — SSL বন্ধ।

## Render PostgreSQL
1. সম্ভব হলে Internal Database URL ব্যবহার করুন।
2. External URL-এ self-signed হলে CA সার্টিফিকেট (PEM) পুরোটা `DATABASE_CA_CERT`-এ বসান (Environment → Add; নতুন লাইনসহ)। তখন `{ rejectUnauthorized: true, ca }` কাজ করে।
3. `DATABASE_SSL_INSECURE` মুছুন, ডিপ্লয় করে লগে `PostgreSQL connected` দেখুন।

## staging
staging-এ CA না দিলে যাচাই বন্ধ থাকে (সতর্কতাসহ)। `DATABASE_CA_CERT` দিলে staging-ও যাচাইসহ চলে।

## এখনকার অবস্থা (১ জানুয়ারি ২০২৭)
লাইভে যাচাই **চালু**: `APP_ENV=production`, `DATABASE_SSL_INSECURE=false`। ডাটাবেসের সার্টিফিকেট আসল, `DATABASE_CA_CERT` লাগেনি। ডাটাবেস বদলে সংযোগ না হলে নতুন ডিপ্লয় উঠবে না, পুরনোটা চলতে থাকবে।

## চালু করার আগে জানা
যাচাই বন্ধ থাকলে সার্ভার চালুর সময় লগে একটা লাইন আসে:
- `যাচাই চালু করলেও সংযোগ হবে`: সার্টিফিকেট আসল। `DATABASE_SSL_INSECURE` মুছে ও `APP_ENV=production` দিয়ে ডিপ্লয় করা যায়।
- `চালু করলে এখন সংযোগ হবে না`: আগে `DATABASE_CA_CERT` লাগবে। এ অবস্থায় বদলালে সাইট উঠবে না।

## ডাটাবেসে কে ঢুকতে পারবে (IP সীমা)
Web service ও ডাটাবেস আলাদা workspace-এ, তাই সাইট ডাটাবেসের বাইরের ঠিকানা দিয়ে ঢোকে আর IP সীমা সাইটের ওপরও খাটে। ক্রমটা মানতে হবে, নইলে সাইট বন্ধ হবে:
1. Render → web service → উপরে ডানে **Connect** → **Outbound** → সব ঠিকানা কপি।
2. Render → অন্য workspace → ডাটাবেস → **Networking** → আগে ওই ঠিকানাগুলো যোগ করে Save।
3. `https://bet420.net/ready` 200 কি না দেখে তবেই `0.0.0.0/0` মুছে Save। `/ready` 200 না হলে সাথে সাথে `0.0.0.0/0` ফিরিয়ে দিন।

ঠিকানাগুলো ওই এলাকার Render-এর সবার জন্য এক, তাই এটা পুরো দেয়াল নয়, তবে বাকি ইন্টারনেট বন্ধ হয়। পুরো সমাধান: দুটোকে এক workspace-এ এনে ভেতরের ঠিকানা ব্যবহার করা।
