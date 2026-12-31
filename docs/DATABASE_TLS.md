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

## চালু করার আগে জানা
যাচাই বন্ধ থাকলে সার্ভার চালুর সময় লগে একটা লাইন আসে:
- `যাচাই চালু করলেও সংযোগ হবে`: সার্টিফিকেট আসল। `DATABASE_SSL_INSECURE` মুছে ও `APP_ENV=production` দিয়ে ডিপ্লয় করা যায়।
- `চালু করলে এখন সংযোগ হবে না`: আগে `DATABASE_CA_CERT` লাগবে। এ অবস্থায় বদলালে সাইট উঠবে না।
