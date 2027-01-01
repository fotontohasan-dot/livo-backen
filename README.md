# Bet420

> **এই সাইট Rust-এ লেখা। সার্ভারের সব কাজ Rust-এ করতে হবে, Node.js বা অন্য ভাষায় নয়।** AI বা ডেভেলপার, যে-ই হোন, আগে [`AGENTS.md`](AGENTS.md) পড়ুন।
>
> **This site is written in Rust. All server work must be done in Rust.** Read [`AGENTS.md`](AGENTS.md) first.

স্পোর্টস বাজি, ক্যাসিনো (বাইরের প্রোভাইডারের গেম), টিকেট ও ওয়ালেটের সাইট। সার্ভার Rust-এ, ডাটাবেস PostgreSQL।

| ফোল্ডার | কী |
|---|---|
| `server-rs/` | পুরো সার্ভার (`livo_server`): পাতা, API, টাকা, সকেট, Telegram, নিয়মিত কাজ, ব্যাকআপ |
| `native/` | হিসাবের নিয়ম: টাকা, পাসওয়ার্ড, SMS পড়া, লেখা ছাঁকা। টাকার সংখ্যা `native/data/money.json`-এ |
| `locales/` | ভাষা। পাতার HTML `server-rs/src/partials.rs` ও `views_*.rs`-এ |
| `public/`, `assets/` | ব্রাউজারের CSS, JS ও ছবি |
| `android-app/`, `site-app/` | Android অ্যাপ (Kotlin) |
| `scripts/` | ব্রাউজারের ফাইল বিল্ড ও ছোট সরঞ্জাম (Node, শুধু বিল্ডের সময়) |
| `tests/` | পুরনো Node সার্ভারের সাথে মেলানো ও ব্রাউজারের টেস্ট (`docs/TESTING.md`) |

## চালানো

লাগে: Rust (`server-rs/rust-toolchain.toml`-এর ভার্সন), Node 22, PostgreSQL ১৬।

```bash
cp .env.example .env          # মান বসান
npm ci && npm run build       # ব্রাউজারের CSS ও JS
(cd server-rs && cargo build --release)
npm start                     # রিপোর মূল ফোল্ডার থেকে
```

টেবিল সার্ভার নিজেই বানায়। আবশ্যক মান: `DATABASE_URL`, `SESSION_SECRET`; production-এ আরও `SETTINGS_ENCRYPTION_KEY`, `BACKUP_ENCRYPTION_KEY`, `PUBLIC_APP_URL`। বাকিগুলো `.env.example` ও `docs/ENV_RENDER.md`-এ।

## আলাদা নির্দেশ

| নির্দেশ | কাজ |
|---|---|
| `livo_server` | সাইট চালায় |
| `livo_server migrate` | শুধু টেবিল ঠিক করে |
| `livo_server reset-admin --yes` | অ্যাডমিনে ঢোকার পথ না থাকলে; `NEW_ADMIN_EMAIL` ও `NEW_ADMIN_PASSWORD` লাগে |
| `livo_server clean-holder-names [--apply]` | `docs/BANK_CARD_HOLDER_NAME_CLEANUP.md` |
| `livo_server fill-withdraw-ledger [--apply]` | পুরনো উইথড্র-এর খাতার সারি না থাকলে বসায় |

## Docker

`.env`-এ `DB_PASSWORD`, `SESSION_SECRET`, `METRICS_TOKEN` ও `GRAFANA_ADMIN_PASSWORD` দিন, তারপর:

```bash
docker compose up -d --build              # সাইট, ডাটাবেস, Prometheus ও Grafana
docker compose up -d --build app db       # শুধু সাইট ও ডাটাবেস
curl -f http://localhost:3000/health
```

Render-এ চালানো: `render.yaml`, `docs/STAGING_SETUP.md`, `docs/GO_LIVE.md`। চালু সাইটের কাজ: `docs/RUNBOOK.md`।

## নিরাপত্তা

আসল পাসওয়ার্ড, টোকেন বা কী git-এ বা চ্যাটে দেবেন না। ফাঁস হলে শুধু মুছলে হয় না, বদলাতে হয়। কমিটের আগে `npm run scan:secrets`।
