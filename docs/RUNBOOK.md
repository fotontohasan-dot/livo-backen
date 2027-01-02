# Bet420 — প্রোডাকশন রানবুক

ডিপ্লয়, ভেরিফিকেশন, ব্যাকআপ/রিস্টোর, রিকভারি ও রোলব্যাক — এক জায়গায়।
পূর্ণ Environment Variable তালিকা ও Docker ব্যাখ্যা `README.md`-এ আছে; এই ফাইলটা
অপারেশনাল ধাপগুলোর সংক্ষিপ্ত চেকলিস্ট।

> এখানে কোনো আসল সিক্রেট নেই এবং কখনো রাখা যাবে না। সব মান `.env` থেকে আসে,
> আর `.env` কমিট করা হয় না (`.gitignore`-এ আছে)।

---

## ১. ফ্রেশ ডিপ্লয়মেন্ট

```bash
git clone <repo-url> && cd bet420-backen
cp .env.example .env      # তারপর .env-এ আসল মান বসাও (নিচের ধাপ ২)
docker compose -f docker-compose.yml up -d --build
```

---

## ২. আবশ্যক Environment Variables

`docker-compose.yml` এগুলো `${VAR:?}` সিনট্যাক্সে পড়ে — অর্থাৎ **সেট না থাকলে Compose
শুরুই হবে না** (fail-closed, ভুল করে ডিফল্ট পাসওয়ার্ডে চলার ঝুঁকি নেই):

| Variable | কী কাজে |
|---|---|
| `DB_PASSWORD` | PostgreSQL পাসওয়ার্ড (`DATABASE_URL`-এ ব্যবহৃত) |
| `SESSION_SECRET` | express-session কুকি সাইনিং |
| `METRICS_TOKEN` | `/metrics` স্ক্র্যাপ অথেন্টিকেশন (Prometheus) |
| `GRAFANA_ADMIN_PASSWORD` | Grafana অ্যাডমিন লগইন |

ঐচ্ছিক কিন্তু প্রোডাকশনে সুপারিশকৃত: `PORT` (ডিফল্ট `3000`),
`BACKUP_SCHEDULE_HOURS` (ডিফল্ট `24`, `0` দিলে অটো-ব্যাকআপ বন্ধ),
`TELEGRAM_BOT_TOKEN` + `TELEGRAM_ADMIN_CHAT_ID` (অ্যালার্ট পেতে হলে আবশ্যক)।

চেক:

```bash
docker compose -f docker-compose.yml config >/dev/null && echo "compose config OK"
```

---

## ৩. ডাটাবেজ ইনিশিয়ালাইজেশন / মাইগ্রেশন

মাইগ্রেশন **আলাদা করে চালাতে হয় না** — `server-rs/src/main.rs` বুট হওয়ার সময় `runMigrations()` চালায়,
আর প্রতিটা স্টেটমেন্ট `IF NOT EXISTS` ভিত্তিক, তাই বারবার চললেও নিরাপদ (idempotent)।

ডিপ্লয়ের পর লগে এই লাইনগুলো দেখা উচিত:

```bash
docker compose -f docker-compose.yml logs app | grep "✅"
# ... ✅ RBAC (Role & Permission) tables ready
# ... ✅ Hot-path indexes ready
```

`❌ Migration error:` দেখলে ডিপ্লয় **সফল ধরা যাবে না** — লগ দেখে কারণ ঠিক করতে হবে।

---

## ৪. Redis

Redis লাগে না; সেশন, সীমা ও কিউ সব PostgreSQL-এ।

---

## ৫. প্রোডাকশন স্ট্যাক চালু করা

```bash
docker compose -f docker-compose.yml up -d --build          # app + db + monitoring
docker compose -f docker-compose.yml up -d --build app db   # মনিটরিং ছাড়া
docker compose -f docker-compose.yml ps
```

---

## ৬. হেলথ ভেরিফিকেশন (ডিপ্লয়ের পরেই)

```bash
curl -f http://localhost:${PORT:-3000}/health      # অ্যাপ + নির্ভরতার অবস্থা
curl -f http://localhost:${PORT:-3000}/ready       # 200 = ট্রাফিক নেওয়ার জন্য প্রস্তুত, 503 = নয়
curl -i http://localhost:${PORT:-3000}/metrics     # টোকেন ছাড়া 401 আসা **উচিত**
curl -f -H "Authorization: Bearer $METRICS_TOKEN" http://localhost:${PORT:-3000}/metrics
```

`/ready` 503 দিলে লোড ব্যালান্সারে যুক্ত করার আগে ডাটাবেসের সংযোগ ঠিক করতে হবে।

---

## ৭. ব্যাকআপ ভেরিফিকেশন

- অটো-ব্যাকআপ সার্ভার স্টার্টের ৫ মিনিট পর প্রথমবার, তারপর প্রতি `BACKUP_SCHEDULE_HOURS`
  ঘণ্টায় (database + uploads + config), প্রতি টাইপে সর্বশেষ ১৪টা রাখা হয়।
- Telegram উত্তর না দিলে বা ভুল দিলে পাঠানো ৩ বার চেষ্টা হয় (প্রতিবার সর্বোচ্চ ৩ মিনিট)। একই ফাইল দুবার আসতে পারে, ক্ষতি নেই।
- **ব্যর্থ হলে** `system` ক্যাটাগরিতে একবার Telegram অ্যালার্ট যায়; সফল হলে কোনো
  নোটিফিকেশন যায় না।
- তালিকা ও স্ট্যাটাস: অ্যাডমিন প্যানেল → **Backups** (permission: `backups_manage`)।

কনটেইনারে ব্যাকআপ ডিরেক্টরি লেখা যাচ্ছে কি না:

```bash
docker compose -f docker-compose.yml exec app sh -c 'touch /app/backups/.probe && rm /app/backups/.probe && echo writable'
```

ভলিউম মাউন্ট-পাথ (`/app/backups`, `/app/public/uploads`) ইমেজেই তৈরি ও `livo`
ইউজারের মালিকানায় দেওয়া আছে — না হলে Docker সেগুলো `root:root` বানাত এবং
নন-রুট কনটেইনার লিখতে পারত না।

---

- প্রতিটা ব্যাকআপ লেখার পরে সাথে সাথে চাবি দিয়ে খুলে আগাগোড়া পড়া হয়; না পারলে "ব্যর্থ" ওঠে ও Telegram-এ খবর যায়।
- **লক্ষ্য:** সবচেয়ে বেশি ৬ ঘণ্টার তথ্য হারাতে পারে (RPO; Render-এ `BACKUP_SCHEDULE_HOURS=6`), আর ৩০ মিনিটে সাইট ফেরে (RTO)। মাপা (১ জানুয়ারি ২০২৭): আসল ৫.২ MB ব্যাকআপ দিয়ে নতুন PostgreSQL ১৮ থেকে সাইট চালু পর্যন্ত ১৫ সেকেন্ড। আবার মাপা (২ জানুয়ারি ২০২৭, লাইভের আকারের বানানো তথ্য: ২,০১৫ ইউজার, ৬২,০০৪ লেনদেন, ২,০৬,০০০ cron সারি): নতুন সার্ভার চালু, ফেরানো ও লগইন মিলিয়ে ৬৯ সেকেন্ড, ইউজার, লেনদেন ও মোট ব্যালেন্স হুবহু। বাকি সময় Render-এ নতুন ডাটাবেস বানানো, `DATABASE_URL` বদলানো ও ডিপ্লয়ের; সেটুকু মাপা হয়নি।
- সার্ভারের ডিস্কের ফাইল প্রতি ডিপ্লয়ে মোছে। তাই চালু হওয়ার ৫ মিনিট পরে আগের ফাইল না থাকলে সার্ভার নিজে নতুন একটা নেয়। তাই হয় নিজে Download করে রাখুন, নয়তো `BACKUP_TO_TELEGRAM=true` দিন: শুধু এনক্রিপ্ট করা ফাইল যায়, `BACKUP_ENCRYPTION_KEY` ছাড়া খোলে না। চাবিটা আলাদা জায়গায় রাখুন।

## ৮. রিস্টোর

অ্যাডমিন প্যানেল → **Backups** → নির্দিষ্ট ব্যাকআপে **Restore**।

- শুধু সুপার অ্যাডমিন পারে, 2FA কোড লাগে।
- আগে checksum ও AES-GCM যাচাই হয়; ফাইল বদলানো বা ভাঙা হলে কিছুই বদলায় না।
- তারপর এখনকার অবস্থার একটা ব্যাকআপ নিজে থেকে রাখা হয় ("রিস্টোরের আগের কপি", শেষ ৩টা)। কপি না হলে রিস্টোর হয় না।
- ⚠️ ডাটাবেস রিস্টোর এখনকার তথ্য **সরিয়ে** ব্যাকআপের তথ্য বসায়। মাঝপথে ভুল হলে সবটা আগের মতো থাকে।
- ভুল ব্যাকআপ ফিরিয়ে ফেললে তালিকার "রিস্টোরের আগের কপি"-টা Restore দিন। Render-এর ডিস্ক স্থায়ী নয়: সার্ভার আবার চালু হলে ফাইল থাকে না, তাই রিস্টোরের আগে একটা কপি Download করে রাখুন।
- ডাউনলোড করে বাইরে যাচাই করতে চাইলে: Backups পেজের Download বাটন।

---

## ৯. রিস্টার্ট / রিকভারি

```bash
docker compose -f docker-compose.yml restart app
docker compose -f docker-compose.yml logs -f app        # বুট লগ দেখো
curl -f http://localhost:${PORT:-3000}/ready            # সুস্থ হয়েছে কি না
```

- অ্যাপ কনটেইনার `db` **healthy** না হওয়া পর্যন্ত অপেক্ষা করে
  (`condition: service_healthy`), তাই রিস্টার্টের ক্রম নিয়ে ভাবতে হয় না।
- ডেটা `postgres_data` / `uploads_data` / `backups_data` ভলিউমে থাকে —
  কনটেইনার রিক্রিয়েট করলেও থাকে। `docker compose down -v` **ভলিউমসহ মুছে ফেলে** —
  প্রোডাকশনে এটা চালানো যাবে না।
- অ্যাডমিন পাসওয়ার্ড হারালে: `livo_server reset-admin --yes` (`docs/ENV_RENDER.md`)।

---

## ১০. রোলব্যাক

```bash
git log --oneline -10
git checkout <আগের-known-good-sha>
docker compose -f docker-compose.yml up -d --build
curl -f http://localhost:${PORT:-3000}/ready
```

**Render-এ:** service → **Events** বা **Deploys** → আগের সফল deploy → **Rollback**। তারপর `/ready` দেখুন।

PR #53 থেকে তার আগের Rust সংস্করণে (`4edcf75a`) ফেরা পরীক্ষা করা হয়েছে: Argon2id হয়ে যাওয়া পাসওয়ার্ডেও লগইন হয়। ফিরলে পাসওয়ার্ড রিসেট আবার চালু হয়ে যায়, কারণ ওই সংস্করণে বন্ধের নিয়মটা নেই। Node সংস্করণে ফেরা পরীক্ষা করা হয়নি।

⚠️ **মাইগ্রেশন রোলব্যাক হয় না।** মাইগ্রেশনগুলো শুধু যোগ করে (`CREATE TABLE/INDEX/COLUMN
IF NOT EXISTS`), কিছু ড্রপ করে না — তাই পুরনো কোডে ফিরে গেলে অতিরিক্ত কলাম/ইনডেক্স
থেকে যায়, যা নিরীহ। কিন্তু নতুন কলামের উপর নির্ভরশীল ডেটা পুরনো কোড পড়বে না।
ডেটা-ক্ষতির ঝুঁকি থাকলে রোলব্যাকের **আগে** অ্যাডমিন প্যানেল → **Backups** থেকে ম্যানুয়াল ব্যাকআপ নাও।

---

## ১১. ডিপ্লয়ের পর যা যা দেখতে হবে

- [ ] `docker compose -f docker-compose.yml ps` — সব সার্ভিস `Up (healthy)`
- [ ] `/health` ও `/ready` — দুটোই 200
- [ ] `/metrics` — টোকেন ছাড়া 401, টোকেনসহ 200
- [ ] অ্যাপ লগে `❌ Migration error:` নেই
- [ ] অ্যাডমিন লগইন হয় এবং ড্যাশবোর্ড লোড হয়
- [ ] অ্যাডমিন প্যানেল → **Cron Jobs** — জবগুলো seeded ও enabled
- [ ] অ্যাডমিন প্যানেল → **Backups** — প্রথম শিডিউলড ব্যাকআপ (৫ মিনিট পর) `completed`
- [ ] Telegram অ্যালার্ট কনফিগার করা থাকলে অ্যাডমিন প্যানেল → **Telegram** থেকে টেস্ট মেসেজ যায়
- [ ] Grafana ড্যাশবোর্ডে ডেটা আসছে (মনিটরিং স্ট্যাক চালু থাকলে)

---

## ১২. কিছু ভেঙে গেলে কোথায় দেখব

হ্যাক সন্দেহ হলে: `docs/INCIDENT_PLAN.md`। ডাটাবেসের সীমিত ইউজার: `scripts/sql/app_role.sql`।

| উপসর্গ | প্রথমে দেখো |
|---|---|
| অ্যাপ উঠছে না | `docker compose -f docker-compose.yml logs app` |
| `/ready` 503 | ডাটাবেসের health, `DATABASE_URL` |
| ব্যাকআপ ব্যর্থ | Telegram অ্যালার্ট, অ্যাডমিন প্যানেল → **Backups** error column, ডিস্ক স্পেস |
| ৫০০ এরর বাড়ছে | অ্যাডমিন প্যানেল → **Logs** (error_logs), Sentry, Grafana Error Rate |
| সাইট ধীর | Grafana Response Time, অ্যাডমিন প্যানেল → **Cache** |
| লগইন/সিকিউরিটি সন্দেহ | অ্যাডমিন প্যানেল → **Login History**, অ্যাডমিন প্যানেল → **Fraud Logs**, অ্যাডমিন প্যানেল → **Audit Logs** |
