# Alerts and monitors (PROPOSAL — owner approves the final numbers)

`.github/workflows/uptime.yml` checks both sites every 15 minutes from outside (every 4 hours once the repository is private, to stay inside the free Actions minutes) and GitHub emails the owner on failure. GitHub does not guarantee that schedule: measured on 2 January 2027, 3 runs came in 18 hours instead of about 70, so do not rely on it alone; add an outside monitor with a fixed interval. The server itself sends Telegram alerts when the database is unreachable for about 2 minutes (even though the database is down), when it is back, and, on start, when the site had been off for more than 5 minutes (`vigil.rs` `lifeline`, `state.rs` `beat`). Thresholds are starting points; tune them after the first staging load test.
Metrics come from the metrics endpoint (needs `METRICS_TOKEN` in a header). Scrape each web
instance separately (Render exposes them behind one URL, so use Render metrics or a scraper that can address instances). The worker has no metrics endpoint; its queue depth is visible through the web instance.

## External monitors (create these two separately)
| Monitor | URL | Check | Alert when |
|---|---|---|---|
| Uptime | `https://<prod>/health` | every 1 min, expect 200 | 2 consecutive failures (≈2 min) |
| Readiness | `https://<prod>/ready` | every 1 min, expect 200 | 2 consecutive non-200. This is the **Redis down / DB down / migrations not complete** signal (`/ready` returns 503 when the session Redis PING fails). Page the owner, but do not use `/ready` as the Render health check (it would pull every instance when Redis blips). |

Create the same two against staging first and fire a test alert (acceptance 6): pause the staging web service or block its database access, confirm the notification arrives, record the time.
Free options: UptimeRobot / Better Stack / Render's own notifications. Alert channel: Telegram bot already used by the app (`TELEGRAM_*`) or email, owner's choice.

## Proposed thresholds
| # | Signal | Source / expression | Threshold | For | Severity |
|---|---|---|---|---|---|
| 1 | 5xx rate | `sum(rate(bet420_http_requests_total{status_code=~"5.."}[5m])) / sum(rate(bet420_http_requests_total[5m]))` | > 1% | 5 min | page |
| 2 | DB pool waiting | `bet420_db_pool_waiting` (existing) | > 0 | 2 min | page |
| 3 | DB pool in use | `bet420_db_pool_in_use / 10` (web pool max 10) | > 80% | 5 min | warn |
| 4 | DB connections vs plan | Render DB metrics: connections | > 70 of 100 | 5 min | warn |
| 8 | Queue depth growing | `deriv(bet420_bullmq_jobs{state="waiting"}[10m]) > 0` and `bet420_queue_pending_jobs` (job_queue) same | growing | 10 min | warn |
| 9 | Failed jobs | `increase(bet420_queue_failed_jobs[10m])` | > 0 | 10 min | warn |
| 10 | api-log drops | `increase(bet420_apilog_dropped[5m])` | > 0 | 5 min | warn (audit-log loss; see below) |
| 11 | Breaker open | `bet420_circuit_breaker_state == 2` | any | 2 min | warn |
| 12 | Event loop lag | `bet420_nodejs_eventloop_lag_p99_seconds` | > 0.2 s | 5 min | warn |
| 13 | Memory | `bet420_process_resident_memory_bytes` | > 400 MB (512 MB plan) | 10 min | warn |
| 14 | p95 latency | `histogram_quantile(0.95, sum(rate(bet420_http_request_duration_seconds_bucket[5m])) by (le))` | target agreed with owner | 10 min | warn |
| 15 | 429 spike | `rate(bet420_http_requests_total{status_code="429"}[5m]) / total` | > 5% | 10 min | warn (possible CGNAT blocking real users) |
| 16 | Worker down | `bet420_queue_worker_up == 0` | — | 2 min | page |
| 17 | API অটো-সাসপেন্ড (K10) | `bet420_integration_suspended == 1` | যেকোনো `name` | 2 min | warn (casino/sports), info (email/sms) |
| 18 | সাসপেন্ড flapping | `increase(bet420_integration_suspend_count[1h]) >= 3` | যেকোনো `name` | — | warn |
| 19 | API অথ ত্রুটি (401/403, K10) — API key মেয়াদ শেষ/ভুল | অ্যাডমিন প্যানেল → Integrations → `integrations[].authError.active == true` (অ্যাডমিন সেশন; **Prometheus মেট্রিক এখনো নেই**) | যেকোনো `id` | ১৫ মিনিট | page (`payment:*`, `casino:*`, `sports:*` — key ভুল মানে ফিচার অচল), warn (`email`, `sms`) |
| 20 | আটকে থাকা ক্যাসিনো রাউন্ড | `bet420_casino_stuck_rounds > 0` (এবং `== -1` = গণনা ব্যর্থ, আলাদা অ্যালার্ট) | সংখ্যা > 0 | 10 min | page (আসল টাকা আটকে) — রানবুক: `docs/STUCK_ROUNDS.md` |
| 21 | ফ্রি বেট দিতে ব্যর্থ (K8) | `increase(bet420_freebet_grant_failures_total[1h]) > 0` — এবং অ্যাপ নিজেই অ্যাডমিন টেলিগ্রামে (category `system`) সর্বোচ্চ **ঘণ্টায় ১টি** অ্যালার্ট পাঠায়: "ফ্রি বেট দিতে ব্যর্থ" | যেকোনো | — | warn (ডিপোজিট অনুমোদন চলে যায়, শুধু প্রথম-ডিপোজিট ফ্রি বেট বাদ পড়ে) |

## অ্যাপ নিজেই যে অ্যালার্ট পাঠায় (Telegram, কিছু সেট করতে হয় না)
| ঘটনা | কখন | কোথা থেকে |
|---|---|---|
| ব্যালেন্স ও লেজারে অমিল | দিনে একবার | `server-rs/src/vigil.rs` |
| অনেক ভুল লগইন (ইউজার বা অ্যাডমিন) | ৫ সেকেন্ডের মধ্যে, আর প্রতি ১০ মিনিটে | `sentinel.rs`, `vigil.rs` |
| এক IP থেকে ২০+ আলাদা অ্যাকাউন্টে ভুল, ২৪ ঘণ্টায় একটাও সফল নয় | সাথে সাথে; IP ৩০ মিনিট ব্লক, আবার করলে ৬ ঘণ্টা, ১ দিন, ৭ দিন | `sentinel.rs`, `shield.rs` |
| অনেক ভুলের পরে নতুন যন্ত্রে সফল লগইন (দখল?) | সাথে সাথে; আটকায় না | `sentinel.rs` |
| এক ইউজার ১০ মিনিটে ২৫টা আলাদা নম্বরের পাতায় ব্যর্থ | সাথে সাথে; ৪০টা হলে নম্বরের পাতা ১০ মিনিট থামে, বাকি সাইট চলে | `sentinel.rs` |
| এক ইউজার ১০ মিনিটে ২০০ বার সীমায় আটকেছে | সাথে সাথে | `sentinel.rs` |
| অ্যাডমিন অনুমতির বাইরে: ১০ মিনিটে ৫ বার খবর, ১০ বারে সেশন বাতিল | সাথে সাথে | `sentinel.rs` |
| অ্যাডমিনের কুকি অন্য ধরনের যন্ত্রে | সাথে সাথে; সেশন বাতিল | `sentinel.rs` |
| অ্যাডমিনের ঝুঁকির কাজ হঠাৎ বেশি, ডাটাবেসের সংযোগ ৮০% বা ১ মিনিটের ক্যোয়ারি | প্রতি ১০ মিনিটে | `vigil.rs` |
| ব্যাকআপ ব্যর্থ, যাচাইয়ে পাস না করা, বা দেরি | সাথে সাথে / ১০ মিনিটে | `vault.rs`, `vigil.rs` |
| বড় উইথড্র অনুরোধ | সাথে সাথে (`LARGE_WITHDRAW_ALERT`) | `server-rs/src/vigil.rs` |
| অ্যাডমিন বা ভূমিকা পরিবর্তন | সাথে সাথে | `server-rs/src/wire.rs` |

প্রতিটা বার্তার শেষে গুরুত্ব, সময় ও ঘটনার নম্বর (`SEC-…`) থাকে। ওই নম্বর অ্যাডমিন → অডিট লগে `SECURITY_ALERT`-এর ভেতরে খুঁজলে বাকিটা পাওয়া যায়।
Telegram না নিলে বার্তা কিউতে থাকে ও প্রায় ১০ মিনিট ধরে আবার চেষ্টা হয়; তৃতীয়বার থেকে সুপার অ্যাডমিনের ইমেইলেও। কোনোটাই না গেলে অ্যাডমিন → সিকিউরিটি স্ট্যাটাসে `alert delivery` দেখায়।
একই খবর ৬ ঘণ্টায় একবার। পরীক্ষা: `npm run test:hard -- watch`।

Notes
- #19 (প্রস্তাব, মালিক অনুমোদন করবেন): 401/403 অটো-সাসপেন্ডে গোনা হয় না, তাই #17/#18 এটা ধরবে না — এই API-গুলো নীরবে ব্যর্থ হতে পারে। এখন উৎস শুধু ইন্টিগ্রেশন পেজ/JSON-এর `authError` (সক্রিয় = শেষ অথ ত্রুটি শেষ সফল কলের পরে; কী ঠিক করে একটা সফল কল এলে নিজে মেটে)। স্বয়ংক্রিয় অ্যালার্ট চাইলে দুটো পথ: (ক) `bet420_integration_auth_error{name}` গেজ যোগ (অন্য `bet420_integration_*` গেজের মতো; নতুন কাজ — এখনো করা হয়নি), অথবা (খ) বিদ্যমান scheduler জবে সক্রিয় `authError` থাকলে Telegram সতর্কতা। কোনোটাই কনফিগার/চালু করা হয়নি।
- #21 (ফ্রি বেট ব্যর্থতা): `server-rs/src/claims.rs`-এর SAVEPOINT catch থেকে `server-rs/src/claims.rs` কল হয়। কাউন্টার per-process (রিস্টার্টে শূন্য), তাই `increase()` ব্যবহার করুন। টেলিগ্রাম অ্যালার্টের থ্রটল-ও per-process (web ×২ হলে সর্বোচ্চ ঘণ্টায় ২টি আসতে পারে); মেসেজে শুধু ইউজার-আইডি ও সংখ্যা থাকে, কোনো সিক্রেট নয়। কারণ খুঁজতে সার্ভার লগে `grantFirstDepositFreeBet` দেখুন।
- `bet420_apilog_dropped` and `_failed` are per-process counters that reset on restart; alert on `increase()`, not the absolute value.
- Metric names follow the existing `bet420_` prefix; labels contain only fixed names (`instance`, `queue`, `state`, `name`), never URLs or secrets.
- If no Prometheus is available, use Render's built-in metrics/alerts for CPU, memory, DB connections, Redis memory, and the external monitors for #1/#7; the rest can be checked by hand from the metrics endpoint during load tests.

## Financial audit

The `financial_audit` job (`server-rs/src/books.rs`) runs once a day, the first time about three minutes after the deploy that adds it. It opens one READ ONLY, REPEATABLE READ transaction and compares balances, the ledger, deposits, bonuses, reversals, withdrawals, refunds, bets, accumulators, referral payouts, agents and game transfers. It never changes a row.

- The owner's chat gets the result the first time, and again only when the list of mismatches changes.
- The full result is in Admin, Cron Jobs, "Financial Audit"; it can be run there at any time.
- `security_watch` only reports balances that moved since its first run. This job also shows mismatches that already existed.
- A mismatch is a place to look, not proof of theft: rows written by the old server can lack a request number. Do not edit money rows to make it pass.
