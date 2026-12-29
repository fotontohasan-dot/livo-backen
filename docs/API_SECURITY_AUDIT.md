# API ও Socket তালিকা

এই ফাইল কোড থেকে নিজে তৈরি হয় (`npm run audit:routes`), হাতে বদলাবেন না। মোট রুট: 584, Socket event: 21।

- **Authentication / Authorization**: `tests/fixtures/routeAccess.json` থেকে। `tests/security/routeAccessMatrix.test.js` আসল অনুরোধ পাঠিয়ে প্রতিটা ঘর মেলায়।
- **Request, Database, Response, Logging**: হ্যান্ডলারের কোডে সরাসরি যা আছে। সার্ভিসের ভেতরের টেবিল আলাদা করে লেখা নেই, সার্ভিসের নাম আছে।
- **Privacy**: কার তথ্য ফেরত যায়। দুই ইউজারের পরীক্ষা: `twoUserOwnership`, `routeOwnershipSweep`, `userJsonLeakSweep`।
- "HTTP লগ" মানে আলাদা audit সারি নেই, শুধু সাধারণ অনুরোধের লগ।
- `+2fa` = প্রতিবার নতুন কোড, `+recent2fa` = সম্প্রতি কোড দেওয়া থাকতে হবে।

নতুন রুট বা Socket event এখানে না থাকলে `tests/security/apiAudit.test.js` ব্যর্থ হয়।

## Admin (329)

| রুট | Request | Authentication | Authorization | Database | Response | Privacy | Logging |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GET /admin` | query: from, to | অ্যাডমিন সেশন + 2FA | dashboard_view | admin_logs, users, matches, bets, payment_requests, chat_messages, kyc_requests, generate_series +4; সার্ভিস: adminStatus.systemStatus, adminStatus.providerStates | পাতা admin/dashboard, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/2fa/backup-codes/acknowledge` | CSRF | অ্যাডমিন সেশন + 2FA | admin | users | redirect | কর্মীর অনুমতি অনুযায়ী | ত্রুটির লগ |
| `GET /admin/2fa/confirm` | query: next | অ্যাডমিন সেশন + 2FA | admin | সরাসরি নয় | পাতা admin/2fa-confirm | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `POST /admin/2fa/confirm` | body: next, twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | admin | সরাসরি নয় | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | ত্রুটির লগ |
| `POST /admin/2fa/disable` | body: password, token; CSRF | অ্যাডমিন সেশন + 2FA | admin | users, refresh_tokens; সার্ভিস: passwordHash.verify | পাতা admin/2fa-setup, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/2fa/mandatory-setup` | কিছু না | খোলা | লাগে না | users | পাতা admin/2fa-setup, redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /admin/2fa/mandatory-setup/verify` | body: token; CSRF | খোলা | লাগে না | users | পাতা admin/2fa-setup, admin/2fa-backup-codes, redirect | শুধু নিজের (id সেশন থেকে) | admin_logs, ত্রুটির লগ |
| `GET /admin/2fa/setup` | কিছু না | অ্যাডমিন সেশন + 2FA | admin | users | পাতা admin/2fa-setup | কর্মীর অনুমতি অনুযায়ী | ত্রুটির লগ |
| `POST /admin/2fa/setup/verify` | body: token; CSRF | অ্যাডমিন সেশন + 2FA | admin | users | পাতা admin/2fa-setup, admin/2fa-backup-codes, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/activity` | কিছু না | অ্যাডমিন সেশন + 2FA | activity_log_view | admin_logs | পাতা admin/activity, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/activity/export.csv` | কিছু না | অ্যাডমিন সেশন + 2FA | activity_log_view | admin_logs | JSON, redirect, ফাইল | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/agents` | query: from, to, view, q | অ্যাডমিন সেশন + 2FA | agents_manage | admin_logs | পাতা admin/agents, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/agents/:id` | path: id; query: view | অ্যাডমিন সেশন + 2FA | agents_manage | admin_logs; সার্ভিস: agents.getAgent | পাতা admin/agent-detail, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/agents/:id/2fa/reset` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | agents_manage +recent2fa | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/agents/:id/block` | path: id; body: blocked; CSRF | অ্যাডমিন সেশন + 2FA | agents_manage | admin_logs; সার্ভিস: agents.setBlocked | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/agents/:id/credit` | path: id; body: amount, note; CSRF | অ্যাডমিন সেশন + 2FA | agents_manage +recent2fa | admin_logs; সার্ভিস: agents.creditAgent | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/agents/:id/debit` | path: id; body: amount, note; CSRF | অ্যাডমিন সেশন + 2FA | agents_manage +recent2fa | admin_logs; সার্ভিস: agents.debitAgent | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/agents/:id/delete` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | agents_manage +recent2fa | admin_logs; সার্ভিস: agents.deleteAgent | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/agents/:id/password` | path: id; body: password, confirmPassword; CSRF | অ্যাডমিন সেশন + 2FA | agents_manage +recent2fa | admin_logs; সার্ভিস: agents.setPassword | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/agents/create` | body: username, password, confirmPassword; CSRF | অ্যাডমিন সেশন + 2FA | agents_manage +recent2fa | admin_logs; সার্ভিস: agents.createAgent | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/announcements` | query: error, created | অ্যাডমিন সেশন + 2FA | content_manage | admin_logs, announcements | পাতা admin/announcements, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/announcements/:id/delete` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | content_manage | admin_logs, announcements | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/announcements/:id/expire-now` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | content_manage | admin_logs, announcements | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/announcements/:id/toggle` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | content_manage | admin_logs, announcements | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/announcements/:id/update` | path: id; body: type, title_bn, title_en, message_bn, message_en, target_type, target_role, target_user_id +2; CSRF | অ্যাডমিন সেশন + 2FA | content_manage | admin_logs, announcements | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/announcements/create` | body: type, title_bn, title_en, message_bn, message_en, target_type, target_role, target_user_id +2; CSRF | অ্যাডমিন সেশন + 2FA | content_manage | admin_logs, announcements | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/api-keys` | কিছু না | অ্যাডমিন সেশন + 2FA | settings_view | admin_logs, api_keys, users | পাতা admin/api-keys, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/api-keys/:id/revoke` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit +recent2fa | admin_logs, api_keys | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/api-keys/:id/toggle` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit +recent2fa | admin_logs, api_keys | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/api-keys/create` | body: name, description, scopes, expires_in_days; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit +recent2fa | admin_logs, api_keys, users | পাতা admin/api-keys, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/api-logs` | query: page | অ্যাডমিন সেশন + 2FA | reports_view | admin_logs, api_usage_logs, users, api_keys | পাতা admin/api-logs, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/api-logs/export.csv` | কিছু না | অ্যাডমিন সেশন + 2FA | reports_view | admin_logs, api_usage_logs, users, api_keys | JSON, redirect, ফাইল | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/api/analytics` | query: days | অ্যাডমিন সেশন + 2FA | dashboard_view | users, admin_logs, payment_requests, generate_series, bets | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/api/bets-live` | query: page, status | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs, bets, users, matches | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/api/dashboard-stats` | কিছু না | অ্যাডমিন সেশন + 2FA | dashboard_view | admin_logs, users, payment_requests, chat_messages, bets, matches | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/api/demo-stats` | কিছু না | অ্যাডমিন সেশন + 2FA | dashboard_view | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/api/deposits/:id/approve` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | payments_approve +recent2fa | admin_logs, payment_requests | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/api/deposits/:id/reject` | path: id; body: reason; CSRF | অ্যাডমিন সেশন + 2FA | payments_reject +recent2fa | admin_logs, payment_requests, notifications | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/api/deposits/:id/reverse` | path: id; body: reason, require_full; CSRF | অ্যাডমিন সেশন + 2FA | deposit_reverse +recent2fa | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/api/integrations` | কিছু না | অ্যাডমিন সেশন + 2FA | system_diagnostics_view | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/api/notification-counts` | কিছু না | অ্যাডমিন সেশন + 2FA | admin | সার্ভিস: adminStatus.pendingCounts | JSON | কর্মীর অনুমতি অনুযায়ী | ত্রুটির লগ |
| `GET /admin/api/notification-feed` | কিছু না | অ্যাডমিন সেশন + 2FA | dashboard_view | admin_logs; সার্ভিস: rbac.getUserPermissions, adminStatus.notificationFeed | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/api/palette/transactions` | query: q | অ্যাডমিন সেশন + 2FA | payments_view | admin_logs, payment_requests, users; সার্ভিস: rbac.getUserPermissions | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/api/support/:userId/messages` | path: userId | অ্যাডমিন সেশন + 2FA | support_view | admin_logs, chat_messages | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/api/support/:userId/reply` | path: userId; body: message; CSRF | অ্যাডমিন সেশন + 2FA | support_reply | admin_logs, chat_messages | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/api/support/:userId/resolve` | path: userId; CSRF | অ্যাডমিন সেশন + 2FA | support_reply | admin_logs, chat_messages | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/api/system-diagnostics` | কিছু না | অ্যাডমিন সেশন + 2FA | system_diagnostics_view | users, admin_logs; সার্ভিস: healthCheck.runAllChecks | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/api/system-status` | কিছু না | অ্যাডমিন সেশন + 2FA | system_diagnostics_view | admin_logs; সার্ভিস: adminStatus.systemStatus | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/api/withdrawals/:id/approve` | path: id; body: txn; CSRF | অ্যাডমিন সেশন + 2FA | payments_approve +recent2fa | admin_logs, payment_requests, notifications | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/api/withdrawals/:id/reject` | path: id; body: reason; CSRF | অ্যাডমিন সেশন + 2FA | payments_reject +recent2fa | admin_logs, payment_requests, users, coin_transactions, notifications | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/audit-logs` | query: page | অ্যাডমিন সেশন + 2FA | activity_log_view | admin_logs | পাতা admin/audit-logs, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/audit-logs/:id.json` | path: id | অ্যাডমিন সেশন + 2FA | activity_log_view | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/audit-logs/export.csv` | কিছু না | অ্যাডমিন সেশন + 2FA | activity_log_view | admin_logs | JSON, redirect, ফাইল | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/audit-logs/export.xlsx` | কিছু না | অ্যাডমিন সেশন + 2FA | activity_log_view | admin_logs | JSON, redirect, ফাইল | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/backups` | query: created, restored, skipped, error | অ্যাডমিন সেশন + 2FA | backups_manage | admin_logs; সার্ভিস: backupManager.listUsableBackups | পাতা admin/backups, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/backups/:id/delete` | path: id; body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | backups_manage +2fa | admin_logs; সার্ভিস: backupManager.getBackupById, backupManager.deleteBackup | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/backups/:id/download` | path: id | অ্যাডমিন সেশন + 2FA | backups_manage | admin_logs; সার্ভিস: backupManager.getBackupById | JSON, redirect, ফাইল | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/backups/:id/download` | path: id; body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | backups_manage +2fa | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/backups/:id/restore` | path: id; body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | backups_manage +2fa | admin_logs; সার্ভিস: backupManager.getBackupById, backupManager.restoreBackup | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/backups/create` | body: twofa_code, type; CSRF | অ্যাডমিন সেশন + 2FA | backups_manage +2fa | admin_logs; সার্ভিস: backupManager.createDatabaseBackup, backupManager.createUploadsBackup, backupManager.createConfigBackup | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/backups/upload` | body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | backups_manage +2fa | admin_logs; সার্ভিস: backupManager.importBackupFile | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/bets` | query: page, status | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs, bets | পাতা admin/bets, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/bets/:id/settle` | path: id; body: result; CSRF | অ্যাডমিন সেশন + 2FA | games_manage +recent2fa | admin_logs, bets | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/bonuses` | কিছু না | অ্যাডমিন সেশন + 2FA | bonus_manage | admin_logs, bonuses, users | পাতা admin/bonuses, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/bonuses/:id/cancel` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | bonus_manage +recent2fa | admin_logs, bonuses | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/bonuses/add` | body: bonus_type, bonus_amount, sports_required, casino_required, username; CSRF | অ্যাডমিন সেশন + 2FA | bonus_manage +recent2fa | admin_logs, users, bonuses | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/bot-logs` | query: page | অ্যাডমিন সেশন + 2FA | bot_monitoring_manage | admin_logs, bot_activity_logs, users | পাতা admin/bot-logs, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/bot-monitoring` | কিছু না | অ্যাডমিন সেশন + 2FA | bot_monitoring_manage | admin_logs, bot_activity_logs, ip_rules | পাতা admin/bot-monitoring, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/bot-monitoring/ip-rules` | কিছু না | অ্যাডমিন সেশন + 2FA | bot_monitoring_manage | admin_logs | পাতা admin/bot-ip-rules, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/bot-monitoring/ip-rules` | body: ip, type, reason; CSRF | অ্যাডমিন সেশন + 2FA | bot_monitoring_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/bot-monitoring/ip-rules/:ip/remove` | path: ip; CSRF | অ্যাডমিন সেশন + 2FA | bot_monitoring_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/cache` | query: cleared | অ্যাডমিন সেশন + 2FA | system_diagnostics_view | admin_logs | পাতা admin/cache, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/cache/clear` | body: pattern; CSRF | অ্যাডমিন সেশন + 2FA | cron_jobs_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/cron-jobs` | কিছু না | অ্যাডমিন সেশন + 2FA | cron_jobs_manage | admin_logs; সার্ভিস: scheduler.listJobs, scheduler.getRecentLogs | পাতা admin/cron-jobs, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/cron-jobs/:key/logs` | path: key | অ্যাডমিন সেশন + 2FA | cron_jobs_manage | admin_logs; সার্ভিস: scheduler.getJobLogs, scheduler.listJobs | পাতা admin/cron-job-logs, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/cron-jobs/:key/run` | path: key; CSRF | অ্যাডমিন সেশন + 2FA | cron_jobs_manage | admin_logs; সার্ভিস: scheduler.runJob | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/cron-jobs/:key/toggle` | path: key; body: enabled; CSRF | অ্যাডমিন সেশন + 2FA | cron_jobs_manage | admin_logs; সার্ভিস: scheduler.setEnabled | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/cron-jobs/status/json` | কিছু না | অ্যাডমিন সেশন + 2FA | cron_jobs_manage | admin_logs; সার্ভিস: scheduler.listJobs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/dashboard` | কিছু না | অ্যাডমিন সেশন + 2FA | admin | সরাসরি নয় | redirect | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /admin/deposits` | কিছু না | অ্যাডমিন সেশন + 2FA | payments_view | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/deposits/legacy-disabled` | কিছু না | অ্যাডমিন সেশন + 2FA | payments_view | admin_logs, payment_requests, users | পাতা admin/deposits, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/diagnostics` | কিছু না | অ্যাডমিন সেশন + 2FA | system_diagnostics_view | admin_logs | পাতা admin/diagnostics, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/diagnostics/json` | কিছু না | অ্যাডমিন সেশন + 2FA | system_diagnostics_view | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/duplicate-accounts` | query: page | অ্যাডমিন সেশন + 2FA | bot_monitoring_manage | admin_logs | পাতা admin/duplicate-accounts, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/duplicate-accounts/:id/review` | path: id; body: action; CSRF | অ্যাডমিন সেশন + 2FA | bot_monitoring_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/duplicate-accounts/scan` | CSRF | অ্যাডমিন সেশন + 2FA | bot_monitoring_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/feature-flags` | কিছু না | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/feature-flags/:id/delete` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs, feature_flags; সার্ভিস: featureFlags.deleteFlag | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/feature-flags/:id/toggle` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs, feature_flags; সার্ভিস: featureFlags.setFlag | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/feature-flags/create` | body: key, label, category, description; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs; সার্ভিস: featureFlags.createFlag | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/features` | query: created, toggled, error | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs; সার্ভিস: featureFlags.getManagementView | পাতা admin/feature-flags, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/fraud-logs` | query: page | অ্যাডমিন সেশন + 2FA | bot_monitoring_manage | admin_logs, fraud_flags, users | পাতা admin/fraud-logs, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/fraud-logs/:id/review` | path: id; body: action; CSRF | অ্যাডমিন সেশন + 2FA | bot_monitoring_manage | admin_logs, fraud_flags | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/fraud-monitoring` | কিছু না | অ্যাডমিন সেশন + 2FA | bot_monitoring_manage | admin_logs | পাতা admin/fraud-monitoring, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/games` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs, games | পাতা admin/games, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/games/:id/admin-disabled` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs, games | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/games/:id/delete` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs, games | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/games/:id/edit` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs, games | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/games/:id/thumbnail` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/games/:id/toggle` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs, games | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/games/add` | CSRF | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs, games | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/games/bulk-toggle` | body: ids, action; CSRF | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs, games | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/games/check-popular` | CSRF | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/games/providers` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs, games | পাতা admin/gameProviders, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/games/providers/setup` | কিছু না | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs | পাতা admin/gameProviderSetup, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/games/providers/setup` | body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit +2fa | admin_logs; সার্ভিস: providerSettings.saveFromForm | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/games/sort` | body: order; CSRF | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs, games | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/games/sync` | body: provider; CSRF | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/games/thumbnails/bulk` | CSRF | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/integrations` | কিছু না | অ্যাডমিন সেশন + 2FA | system_diagnostics_view | users, admin_logs; সার্ভিস: rbac.getUserPermissions, rbac.hasPermission | পাতা admin/integrations, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/integrations/:name/resume` | path: name; body: reason; CSRF | অ্যাডমিন সেশন + 2FA | system_diagnostics_manage | users, admin_logs; সার্ভিস: svc.manualSuspend, svc.manualResume | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/integrations/:name/suspend` | path: name; body: reason; CSRF | অ্যাডমিন সেশন + 2FA | system_diagnostics_manage | users, admin_logs; সার্ভিস: svc.manualSuspend, svc.manualResume | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/kyc` | query: status, q | অ্যাডমিন সেশন + 2FA | kyc_view | admin_logs, kyc_requests, users | পাতা admin/kyc, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/kyc/:id` | path: id | অ্যাডমিন সেশন + 2FA | kyc_view | admin_logs, kyc_requests, users | পাতা admin/kyc-detail, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/kyc/:id/approve` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | kyc_approve +recent2fa | admin_logs, kyc_requests, users | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/kyc/:id/document` | path: id | অ্যাডমিন সেশন + 2FA | kyc_view | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/kyc/:id/reject` | path: id; body: reason; CSRF | অ্যাডমিন সেশন + 2FA | kyc_reject | admin_logs, kyc_requests, users | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/kyc/bulk-approve` | body: ids; CSRF | অ্যাডমিন সেশন + 2FA | kyc_approve +recent2fa | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/kyc/bulk-reject` | body: ids, reason; CSRF | অ্যাডমিন সেশন + 2FA | kyc_reject | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/leaderboard` | query: page, search, status, saved, error | অ্যাডমিন সেশন + 2FA | reports_view | admin_logs, users, bets, base, ranked | পাতা admin/leaderboard, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/leaderboard/:id/toggle-ban` | path: id; body: page, search, status; CSRF | অ্যাডমিন সেশন + 2FA | users_ban | admin_logs, users | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/leaderboard/contest/history` | query: months | অ্যাডমিন সেশন + 2FA | reports_view | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/leaderboard/contest/payouts` | query: months, saved, error | অ্যাডমিন সেশন + 2FA | reports_view | admin_logs, referral_contest_payouts | পাতা admin/contest-payouts, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/leaderboard/contest/payouts/:id/mark-paid` | path: id; body: months, notes; CSRF | অ্যাডমিন সেশন + 2FA | users_edit | admin_logs, referral_contest_payouts | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/legacy-admins` | কিছু না | অ্যাডমিন সেশন + 2FA | roles_manage | admin_logs, users; সার্ভিস: rbac.listRoles | পাতা admin/legacy-admins, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/localization` | query: q, saved | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs | পাতা admin/localization, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/localization/create` | body: key, bn, en; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/localization/delete` | body: key; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/localization/export/:lang` | path: lang | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs | JSON, redirect, ফাইল | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/localization/import/:lang` | path: lang; body: json; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/localization/refresh-cache` | CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/localization/update` | body: key, bn, en; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/login` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা admin/login, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `POST /admin/login` | body: username, password; CSRF | খোলা | লাগে না | সার্ভিস: passwordHash.verifyLogin, passwordHash.verify, passwordHash.upgrade | পাতা admin/login, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /admin/login-history` | query: page | অ্যাডমিন সেশন + 2FA | activity_log_view | admin_logs, login_logs, users | পাতা admin/login-history, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/login/2fa` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা admin/2fa-verify, redirect | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /admin/login/2fa` | body: token, backupCode; CSRF | খোলা | লাগে না | users | পাতা admin/login, admin/2fa-verify, redirect | শুধু নিজের (id সেশন থেকে) | admin_logs, ত্রুটির লগ |
| `GET /admin/logout` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা admin/logout-confirm, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `POST /admin/logout` | CSRF | খোলা | লাগে না | সরাসরি নয় | redirect | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /admin/markets/:marketId/odds` | path: marketId; CSRF | অ্যাডমিন সেশন + 2FA | matches_manage | admin_logs, markets, matches | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/markets/:marketId/runner-status` | path: marketId; body: runner, status; CSRF | অ্যাডমিন সেশন + 2FA | matches_manage | admin_logs, markets | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/markets/:marketId/settle` | path: marketId; body: winning_runner; CSRF | অ্যাডমিন সেশন + 2FA | matches_manage +recent2fa | admin_logs, markets | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/markets/:marketId/toggle` | path: marketId; body: status; CSRF | অ্যাডমিন সেশন + 2FA | matches_manage | admin_logs, markets, matches | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/markets/:marketId/void` | path: marketId; CSRF | অ্যাডমিন সেশন + 2FA | matches_manage +recent2fa | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/markets/:matchId` | path: matchId | অ্যাডমিন সেশন + 2FA | matches_manage | admin_logs, matches, markets | পাতা admin/markets, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/markets/:matchId/cricket-template` | path: matchId; body: open_now; CSRF | অ্যাডমিন সেশন + 2FA | matches_manage | admin_logs, matches | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/markets/update` | body: match_id, type, name, odds, status; CSRF | অ্যাডমিন সেশন + 2FA | matches_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/matches` | কিছু না | অ্যাডমিন সেশন + 2FA | matches_manage | admin_logs, matches | পাতা admin/matches, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/matches/:id/cancel` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | matches_manage +recent2fa | admin_logs, matches, markets | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/matches/:id/delete` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | matches_manage | admin_logs, matches | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/matches/add` | body: title, sport, team_a, team_b, start_time; CSRF | অ্যাডমিন সেশন + 2FA | matches_manage | admin_logs, matches | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/news` | কিছু না | অ্যাডমিন সেশন + 2FA | content_manage | admin_logs, news | পাতা admin/news, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/news/:id/delete` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | content_manage | admin_logs, news | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/news/add` | body: title, content, image_url, sport; CSRF | অ্যাডমিন সেশন + 2FA | content_manage | admin_logs, news | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/notification-templates` | কিছু না | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs; সার্ভিস: templates.listTemplates | পাতা admin/notification-templates, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/notification-templates` | body: template_key, channel, lang, name, subject, body, is_active; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs; সার্ভিস: templates.createTemplate | পাতা admin/notification-template-form, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/notification-templates/:id` | path: id; body: name, subject, body, is_active; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs; সার্ভিস: templates.updateTemplate, templates.getTemplateById | পাতা admin/notification-template-form, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/notification-templates/:id/delete` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs; সার্ভিস: templates.deleteTemplate | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/notification-templates/:id/edit` | path: id | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs; সার্ভিস: templates.getTemplateById | পাতা admin/notification-template-form, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/notification-templates/:id/preview` | path: id; body: variables; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs; সার্ভিস: templates.getTemplateById | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/notification-templates/:id/test-send` | path: id; body: target; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs, notifications; সার্ভিস: templates.getTemplateById, transporter.sendMail | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/notification-templates/new` | কিছু না | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs | পাতা admin/notification-template-form, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/notifications` | কিছু না | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs, notification_broadcasts, users | পাতা admin/notifications, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/notifications/broadcast` | body: title, message, type; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs, notification_broadcasts | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/password-resets` | কিছু না | অ্যাডমিন সেশন + 2FA | users_view | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/password-resets/:id/cancel` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | users_edit | admin_logs; সার্ভিস: resetCodes.cancelRequest | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/password-resets/:id/reveal` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | security_reset +recent2fa | admin_logs; সার্ভিস: resetCodes.revealCode | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/password-resets/support` | body: support_telegram_url, support_whatsapp, support_messenger, support_phone; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs, site_settings | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/pending-counts` | কিছু না | অ্যাডমিন সেশন + 2FA | admin | সার্ভিস: adminStatus.pendingCounts | JSON | কর্মীর অনুমতি অনুযায়ী | ত্রুটির লগ |
| `GET /admin/popups` | query: error, saved | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs | পাতা admin/popups, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/popups/reset-views` | CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs; সার্ভিস: promoPopup.bumpResetVersion | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/popups/settings` | CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs; সার্ভিস: promoPopup.getSettings, promoPopup.saveSettings | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/popups/slides/:id/delete` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs, promo_popup_slides | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/popups/slides/:id/move` | path: id; body: dir; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs, promo_popup_slides | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/popups/slides/:id/toggle` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs, promo_popup_slides | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/popups/slides/:id/update` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs, promo_popup_slides | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/popups/slides/create` | CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs, promo_popup_slides | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/popups/upload` | CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/promotions` | কিছু না | অ্যাডমিন সেশন + 2FA | content_manage | admin_logs, promotions | পাতা admin/promotions, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/promotions/:id/delete` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | content_manage | admin_logs, promotions | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/promotions/:id/toggle` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | content_manage | admin_logs, promotions | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/promotions/add` | body: title, image_url, link_url, position; CSRF | অ্যাডমিন সেশন + 2FA | content_manage | admin_logs, promotions | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/queues` | কিছু না | অ্যাডমিন সেশন + 2FA | cron_jobs_manage | admin_logs, queue_dead_letter | পাতা admin/queues, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/queues/api/jobs/:queueName` | path: queueName; query: state | অ্যাডমিন সেশন + 2FA | cron_jobs_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/queues/api/stats` | কিছু না | অ্যাডমিন সেশন + 2FA | cron_jobs_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/queues/dead-letter/:id/delete` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | cron_jobs_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/queues/dead-letter/:id/retry` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | cron_jobs_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/queues/fraud-scan/:userId` | path: userId; CSRF | অ্যাডমিন সেশন + 2FA | cron_jobs_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/referrals` | query: page, search, status | অ্যাডমিন সেশন + 2FA | reports_view | admin_logs, referrals, users, referral_rewards, referral_commissions | পাতা admin/referrals, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/referrals/:id/approve` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | bonus_manage +recent2fa | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/referrals/:id/reject` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | bonus_manage +recent2fa | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/reports` | query: from, to | অ্যাডমিন সেশন + 2FA | reports_view | admin_logs, payment_requests, bets, users, generate_series | পাতা admin/reports, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/roles` | কিছু না | অ্যাডমিন সেশন + 2FA | roles_manage | admin_logs; সার্ভিস: rbac.listRoles | পাতা admin/roles, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/roles` | body: name, description; CSRF | অ্যাডমিন সেশন + 2FA | roles_manage +recent2fa | admin_logs; সার্ভিস: rbac.createRole | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/roles/:id` | path: id; body: name, description; CSRF | অ্যাডমিন সেশন + 2FA | roles_manage +recent2fa | admin_logs; সার্ভিস: rbac.getRole, rbac.updateRole | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/roles/:id/clone` | path: id; body: name; CSRF | অ্যাডমিন সেশন + 2FA | roles_manage +recent2fa | admin_logs; সার্ভিস: rbac.getRole, rbac.cloneRole | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/roles/:id/delete` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | roles_manage +recent2fa | admin_logs; সার্ভিস: rbac.getRole, rbac.deleteRole | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/roles/:id/edit` | path: id | অ্যাডমিন সেশন + 2FA | roles_manage | admin_logs; সার্ভিস: rbac.getRole | পাতা admin/role-edit, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/roles/bulk-permission-update` | body: role_ids, perm_key, perm_value; CSRF | অ্যাডমিন সেশন + 2FA | roles_manage +recent2fa | admin_logs; সার্ভিস: rbac.bulkUpdatePermission | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/roles/export` | কিছু না | অ্যাডমিন সেশন + 2FA | roles_manage | admin_logs; সার্ভিস: rbac.listRoles | JSON, redirect, ফাইল | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/roles/import` | CSRF | অ্যাডমিন সেশন + 2FA | roles_manage +recent2fa | admin_logs; সার্ভিস: rbac.importRoles | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/roles/matrix` | কিছু না | অ্যাডমিন সেশন + 2FA | roles_manage | admin_logs; সার্ভিস: rbac.listRoles | পাতা admin/roles-matrix, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/security-overview` | কিছু না | অ্যাডমিন সেশন + 2FA | activity_log_view | admin_logs, users, device_sessions, login_logs, failed_login_attempts | পাতা admin/security-overview, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/security-status` | কিছু না | অ্যাডমিন সেশন + 2FA | system_diagnostics_view | users, admin_logs; সার্ভিস: rbac.getUserPermissions, rbac.hasPermission | পাতা admin/security-status, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/security-status/re-encrypt` | CSRF | অ্যাডমিন সেশন + 2FA | system_diagnostics_manage +recent2fa | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/sentry-status` | query: test | অ্যাডমিন সেশন + 2FA | system_diagnostics_view | admin_logs | পাতা admin/sentry-status, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/sentry-status/test-error` | CSRF | অ্যাডমিন সেশন + 2FA | system_diagnostics_view | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/settings` | query: saved, error | অ্যাডমিন সেশন + 2FA | settings_view | admin_logs, users; সার্ভিস: launchPolicy.blocksProxy, kycEncryption.counts | পাতা admin/settings, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/settings/admins/:id/demote` | path: id; body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | super_admin +2fa | admin_logs, users; সার্ভিস: rbac.invalidateRoleCache | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/settings/admins/promote` | body: twofa_code, username; CSRF | অ্যাডমিন সেশন + 2FA | super_admin +2fa | admin_logs, users; সার্ভিস: rbac.invalidateRoleCache | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/settings/commission` | body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit +2fa | admin_logs, site_settings | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/settings/game-launch` | body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit +2fa | admin_logs, site_settings; সার্ভিস: launchPolicy.blocksProxy | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/settings/kyc-encrypt` | body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit +2fa | admin_logs; সার্ভিস: kycEncryption.encryptBatch | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/settings/update` | body: redirect_to, maintenance_mode, maintenance_message, maintenance_eta; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit বা bonus_manage +recent2fa | site_settings | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/settings/withdraw-policy` | body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit +2fa | admin_logs, site_settings | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/stuck-rounds` | কিছু না | অ্যাডমিন সেশন + 2FA | system_diagnostics_manage | users, admin_logs; সার্ভিস: rbac.getUserPermissions, svc.findStuckRounds | পাতা admin/stuck-rounds, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/support` | query: page, search | অ্যাডমিন সেশন + 2FA | support_view | admin_logs, users, chat_messages | পাতা admin/support, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/system-diagnostics` | কিছু না | অ্যাডমিন সেশন + 2FA | system_diagnostics_view | users, admin_logs; সার্ভিস: rbac.getUserPermissions, healthCheck.runAllChecks | পাতা admin/system-diagnostics, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/system-settings` | query: saved | অ্যাডমিন সেশন + 2FA | settings_view | admin_logs | পাতা admin/system-settings, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/telegram` | query: saved, error | অ্যাডমিন সেশন + 2FA | settings_view | admin_logs; সার্ভিস: telegramConfig.getStatus | পাতা admin/telegram, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/telegram/my-link` | কিছু না | অ্যাডমিন সেশন + 2FA | admin | users | পাতা admin/telegram-link, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | ত্রুটির লগ |
| `POST /admin/telegram/my-link` | body: twofa_code, telegram_user_id; CSRF | অ্যাডমিন সেশন + 2FA | admin +2fa | users | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | ত্রুটির লগ |
| `POST /admin/telegram/settings` | body: twofa_code, chat_id, enabled, categories; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit +2fa | admin_logs; সার্ভিস: telegramConfig.saveConfig | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/telegram/status` | কিছু না | অ্যাডমিন সেশন + 2FA | settings_view | admin_logs; সার্ভিস: telegramConfig.getStatus | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/telegram/test` | body: send_message; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs; সার্ভিস: telegramConfig.testConnection, telegramConfig.recordTestResult, telegramConfig.getStatus | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/telegram/test-notification` | body: category; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/telegram/token` | body: twofa_code, action, bot_token; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit +2fa | admin_logs; সার্ভিস: telegramConfig.saveConfig | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/tickets` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs, ticket_events, ticket_categories, ticket_orders, users | পাতা admin/tickets, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/tickets/events` | body: title, competition, home_team, away_team, venue, city, country, event_date +1; CSRF | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs, ticket_events | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/tickets/events/:id/categories` | path: id; body: name, price, total_qty, max_per_user; CSRF | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs, ticket_categories | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/tickets/events/:id/status` | path: id; body: status; CSRF | অ্যাডমিন সেশন + 2FA | games_manage | admin_logs, ticket_events | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/tickets/orders/:id/refund` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | games_manage +recent2fa | admin_logs; সার্ভিস: tickets.refundOrder | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/tournaments` | কিছু না | অ্যাডমিন সেশন + 2FA | matches_manage | admin_logs, tournaments, tournament_participants | পাতা admin/tournaments, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/tournaments/:id/delete` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | matches_manage | admin_logs, tournament_participants, tournaments | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/tournaments/:id/status` | path: id; body: status; CSRF | অ্যাডমিন সেশন + 2FA | matches_manage +recent2fa | admin_logs, tournaments | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/tournaments/add` | body: name, sport, description, entry_fee, prize_pool, max_participants, start_date, end_date; CSRF | অ্যাডমিন সেশন + 2FA | matches_manage | admin_logs, tournaments | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/transactions` | query: page | অ্যাডমিন সেশন + 2FA | reports_view | admin_logs, payment_requests, users | পাতা admin/transactions, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/user-roles` | query: q | অ্যাডমিন সেশন + 2FA | roles_manage | admin_logs, users; সার্ভিস: rbac.listRoles | পাতা admin/user-roles, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/user-roles/:userId/assign` | path: userId; body: role_key; CSRF | অ্যাডমিন সেশন + 2FA | roles_manage +recent2fa | admin_logs, users; সার্ভিস: rbac.getUserPermissions, rbac.getRole, rbac.assignUserRole | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/users` | query: page, search, status, format | অ্যাডমিন সেশন + 2FA | users_view | admin_logs, users | পাতা admin/users, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/users/:id` | path: id; query: tab | অ্যাডমিন সেশন + 2FA | users_view | admin_logs, users, coin_transactions, payment_requests, bets, bonuses, free_bets; সার্ভিস: withdrawPolicy.resetHold | পাতা admin/user-detail, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/users/:id/ban` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | users_ban | admin_logs, users | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/users/:id/clear-reset-hold` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | security_reset +recent2fa | admin_logs, users; সার্ভিস: rbac.hasPermission, withdrawPolicy.clearHold | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/users/:id/coins/add` | path: id; body: twofa_code, amount, reason; CSRF | অ্যাডমিন সেশন + 2FA | users_edit +2fa | admin_logs, users, coin_transactions | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/users/:id/coins/remove` | path: id; body: twofa_code, amount, reason; CSRF | অ্যাডমিন সেশন + 2FA | users_edit +2fa | admin_logs, users, coin_transactions | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/users/:id/delete` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | users_delete | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/users/:id/edit-profile` | path: id; body: username, email, phone; CSRF | অ্যাডমিন সেশন + 2FA | users_edit +recent2fa | admin_logs, users; সার্ভিস: rbac.hasPermission | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/users/:id/freebet` | path: id; body: twofa_code, amount; CSRF | অ্যাডমিন সেশন + 2FA | users_edit +2fa | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/users/:id/note` | path: id; body: note; CSRF | অ্যাডমিন সেশন + 2FA | users_edit | admin_logs, users | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/users/:id/notify` | path: id; body: title, message; CSRF | অ্যাডমিন সেশন + 2FA | settings_edit | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/users/:id/withdraw-pin/reset` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | security_reset +recent2fa | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/users/bulk-ban` | body: ids; CSRF | অ্যাডমিন সেশন + 2FA | users_ban | admin_logs, users | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/vip` | কিছু না | অ্যাডমিন সেশন + 2FA | vip_manage | admin_logs | পাতা admin/vip, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/vip/:level/toggle` | path: level; body: is_active; CSRF | অ্যাডমিন সেশন + 2FA | vip_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/vip/history` | query: page, type | অ্যাডমিন সেশন + 2FA | vip_manage | admin_logs | পাতা admin/vip-history, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /admin/vip/save` | body: level, name, min_turnover, upgrade_bonus, daily_bonus, weekly_bonus, monthly_bonus, cashback_percent +7; CSRF | অ্যাডমিন সেশন + 2FA | vip_manage | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/withdrawals` | কিছু না | অ্যাডমিন সেশন + 2FA | payments_view | admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /admin/withdrawals/legacy-disabled` | কিছু না | অ্যাডমিন সেশন + 2FA | payments_view | admin_logs, payment_requests, users | পাতা admin/withdrawals, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /api/admin/db-gaming/:provider/health` | path: provider | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | সার্ভিস থেকে | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/admin/db-gaming/casino-effects-check` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | সার্ভিস থেকে | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/admin/db-gaming/db-slots/orders-probe` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | সার্ভিস থেকে | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/admin/db-gaming/egress-ip` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | সার্ভিস থেকে | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/admin/db-gaming/status` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/admin/db-gaming/transfers` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | সার্ভিস থেকে | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `POST /api/admin/db-gaming/transfers/:id/check` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | games_manage +recent2fa | সরাসরি নয় | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `POST /api/admin/db-gaming/transfers/:id/resolve` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | games_manage +recent2fa | সরাসরি নয় | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/admin/db-live/health` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সার্ভিস: dbLive.health | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `POST /api/admin/feed-update` | CSRF | খোলা | লাগে না | matches, markets | JSON | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /api/admin/scorpio/health` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/admin/scorpio/images` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/admin/scorpio/popular` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `POST /api/admin/scorpio/sync` | CSRF | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/live-casino/admin/abnormal-bets` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/live-casino/admin/account-changes` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/live-casino/admin/activity-rebates` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/live-casino/admin/activity-records` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/live-casino/admin/anchors` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/live-casino/admin/bad-debts` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `POST /api/live-casino/admin/bad-debts/:id/resolve` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | games_manage +recent2fa | সরাসরি নয় | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/live-casino/admin/good-road-tables` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/live-casino/admin/online-users` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/live-casino/admin/ping` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/live-casino/admin/reports/agent` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/live-casino/admin/reports/player` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `POST /api/live-casino/admin/sync-now` | CSRF | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/live-casino/admin/table-count` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/live-casino/admin/tips` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/live-casino/admin/transfers` | কিছু না | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `POST /api/live-casino/admin/transfers/:id/recheck` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | games_manage +recent2fa | সরাসরি নয় | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `POST /api/live-casino/admin/transfers/:id/resolve` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | games_manage +recent2fa | সরাসরি নয় | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `POST /api/live-casino/admin/users/:userId/bet-limit` | path: userId; CSRF | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `POST /api/live-casino/admin/users/:userId/bet-status` | path: userId; CSRF | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `POST /api/live-casino/admin/users/:userId/kick` | path: userId; CSRF | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /api/live-casino/admin/users/:userId/online` | path: userId | অ্যাডমিন সেশন + 2FA | games_manage | সরাসরি নয় | JSON | কর্মীর অনুমতি অনুযায়ী | HTTP লগ |
| `GET /chat/admin` | কিছু না | অ্যাডমিন সেশন + 2FA | support_view | users, admin_logs | পাতা admin/chat, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /chat/admin/accept/:userId` | path: userId; CSRF | অ্যাডমিন সেশন + 2FA | support_view | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /chat/admin/conversations` | কিছু না | অ্যাডমিন সেশন + 2FA | support_view | users, admin_logs, chat_messages | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /chat/admin/history/:userId` | path: userId | অ্যাডমিন সেশন + 2FA | support_view | users, admin_logs, chat_messages | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /chat/admin/resolve/:userId` | path: userId; CSRF | অ্যাডমিন সেশন + 2FA | support_view | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /chat/admin/stats` | কিছু না | অ্যাডমিন সেশন + 2FA | support_view | users, admin_logs, chat_messages | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /payment/admin/approve/:id` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | payments_approve +recent2fa | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /payment/admin/deposits` | query: method, quick | অ্যাডমিন সেশন + 2FA | payments_view | users, admin_logs, payment_requests | পাতা payment/deposits, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /payment/admin/payment-methods` | কিছু না | অ্যাডমিন সেশন + 2FA | payment_methods_manage | users, admin_logs; সার্ভিস: paymentMethods.listForAdmin | পাতা payment/admin-payment-methods, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /payment/admin/payment-methods` | body: twofa_code, method, account_number, account_name, status, account_type; CSRF | অ্যাডমিন সেশন + 2FA | payment_methods_manage +2fa | users, admin_logs; সার্ভিস: paymentMethods.create | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /payment/admin/payment-methods/:id/delete` | path: id; body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | payment_methods_manage +2fa | users, admin_logs; সার্ভিস: paymentMethods.remove | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /payment/admin/payment-methods/:id/status` | path: id; body: twofa_code, status; CSRF | অ্যাডমিন সেশন + 2FA | payment_methods_manage +2fa | users, admin_logs; সার্ভিস: paymentMethods.setStatus | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /payment/admin/payment-methods/:id/update` | path: id; body: twofa_code, method, account_number, account_name, status, account_type; CSRF | অ্যাডমিন সেশন + 2FA | payment_methods_manage +2fa | users, admin_logs; সার্ভিস: paymentMethods.update | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /payment/admin/payments` | query: format | অ্যাডমিন সেশন + 2FA | payments_view | users, admin_logs, payment_requests | পাতা payment/admin, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /payment/admin/payments/bulk-approve` | CSRF | অ্যাডমিন সেশন + 2FA | payments_approve +recent2fa | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /payment/admin/payments/bulk-reject` | CSRF | অ্যাডমিন সেশন + 2FA | payments_reject +recent2fa | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /payment/admin/reject/:id` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | payments_reject +recent2fa | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /payment/admin/sms-deposit` | কিছু না | অ্যাডমিন সেশন + 2FA | sms_deposit_manage | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /payment/admin/sms-deposit/accounts` | body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | sms_deposit_manage +2fa | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | audit_logs, admin_logs, ত্রুটির লগ |
| `POST /payment/admin/sms-deposit/accounts/:id/balance` | path: id; body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | sms_deposit_manage +2fa | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | audit_logs, admin_logs, ত্রুটির লগ |
| `POST /payment/admin/sms-deposit/accounts/:id/mode` | path: id; body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | sms_deposit_manage +2fa | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | audit_logs, admin_logs, ত্রুটির লগ |
| `POST /payment/admin/sms-deposit/accounts/:id/off` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | sms_deposit_manage | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | audit_logs, admin_logs, ত্রুটির লগ |
| `POST /payment/admin/sms-deposit/accounts/:id/remove` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | sms_deposit_manage | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | audit_logs, admin_logs, ত্রুটির লগ |
| `POST /payment/admin/sms-deposit/devices/:id/revoke` | path: id; CSRF | অ্যাডমিন সেশন + 2FA | sms_deposit_manage | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | audit_logs, admin_logs, ত্রুটির লগ |
| `POST /payment/admin/sms-deposit/formats/confirm` | body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | sms_deposit_manage +2fa | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | audit_logs, admin_logs, ত্রুটির লগ |
| `POST /payment/admin/sms-deposit/formats/unconfirm` | CSRF | অ্যাডমিন সেশন + 2FA | sms_deposit_manage | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | audit_logs, admin_logs, ত্রুটির লগ |
| `POST /payment/admin/sms-deposit/gate-pin` | body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | sms_deposit_manage +2fa | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | audit_logs, admin_logs, ত্রুটির লগ |
| `POST /payment/admin/sms-deposit/limits` | body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | sms_deposit_manage +2fa | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | audit_logs, admin_logs, ত্রুটির লগ |
| `POST /payment/admin/sms-deposit/pair-code` | body: twofa_code, device_name; CSRF | অ্যাডমিন সেশন + 2FA | sms_deposit_manage +2fa | users, admin_logs; সার্ভিস: devices.createPairCode | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | audit_logs, admin_logs, ত্রুটির লগ |
| `POST /payment/admin/sms-deposit/senders` | body: twofa_code; CSRF | অ্যাডমিন সেশন + 2FA | sms_deposit_manage +2fa | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | audit_logs, admin_logs, ত্রুটির লগ |
| `GET /payment/admin/sms-deposit/status` | কিছু না | অ্যাডমিন সেশন + 2FA | sms_deposit_manage | users, admin_logs; সার্ভিস: health.overview | পাতা admin/partials/sms-health, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /payment/admin/sms-deposit/stop-all` | CSRF | অ্যাডমিন সেশন + 2FA | sms_deposit_manage | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | audit_logs, admin_logs, ত্রুটির লগ |
| `GET /payment/admin/summary` | query: quick, from, to | অ্যাডমিন সেশন + 2FA | reports_view | users, admin_logs, payment_requests | পাতা payment/summary, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /payment/admin/withdrawal-window` | কিছু না | অ্যাডমিন সেশন + 2FA | withdrawal_window_manage | users, admin_logs; সার্ভিস: withdrawalWindowSvc.readConfig, withdrawalWindowSvc.getState | পাতা admin/withdrawal-window, JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /payment/admin/withdrawal-window` | body: mode, start, end, timezone; CSRF | অ্যাডমিন সেশন + 2FA | withdrawal_window_manage | users, admin_logs; সার্ভিস: withdrawalWindowSvc.saveConfig | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |

## Agent (13)

| রুট | Request | Authentication | Authorization | Database | Response | Privacy | Logging |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GET /ag/:code` | path: code | খোলা | লাগে না | সার্ভিস: agents.getAgentByCode | পাতা agent/login, redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /ag/:code/2fa` | path: code | খোলা | লাগে না | সার্ভিস: agents.getAgentByCode | পাতা agent/2fa, redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /ag/:code/2fa` | path: code; body: token; CSRF | খোলা | লাগে না | সার্ভিস: agents.getAgentByCode, agents.markLogin | redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /ag/:code/login` | path: code; body: username, password; CSRF | খোলা | লাগে না | সার্ভিস: agents.getAgentByCode, agents.authenticate | redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /ag/:code/logout` | path: code; CSRF | খোলা | লাগে না | সরাসরি নয় | redirect | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /ag/:code/panel` | path: code | এজেন্ট সেশন | agent | সার্ভিস: agents.getAgentByCode | পাতা agent/panel, redirect | শুধু নিজের ইউজার | ত্রুটির লগ |
| `POST /ag/:code/users` | path: code; body: username, password, confirmPassword; CSRF | এজেন্ট সেশন | agent | সার্ভিস: agents.getAgentByCode, agents.createAgentUser | redirect | শুধু নিজের ইউজার | ত্রুটির লগ |
| `GET /ag/:code/users/:uid` | path: code, uid | এজেন্ট সেশন | agent | coin_transactions; সার্ভিস: agents.getAgentByCode, agents.getAgentUser | পাতা agent/user, redirect | শুধু নিজের ইউজার | ত্রুটির লগ |
| `POST /ag/:code/users/:uid/block` | path: code, uid; body: blocked; CSRF | এজেন্ট সেশন | agent | সার্ভিস: agents.getAgentByCode, agents.setUserBlocked | redirect | শুধু নিজের ইউজার | ত্রুটির লগ |
| `POST /ag/:code/users/:uid/credit` | path: code, uid; body: amount; CSRF | এজেন্ট সেশন | agent | সার্ভিস: agents.getAgentByCode, agents.creditUser | redirect | শুধু নিজের ইউজার | ত্রুটির লগ |
| `POST /ag/:code/users/:uid/debit` | path: code, uid; body: amount; CSRF | এজেন্ট সেশন | agent | সার্ভিস: agents.getAgentByCode, agents.debitUser | redirect | শুধু নিজের ইউজার | ত্রুটির লগ |
| `POST /ag/:code/users/:uid/delete` | path: code, uid; CSRF | এজেন্ট সেশন | agent | সার্ভিস: agents.getAgentByCode, agents.deleteAgentUser | redirect | শুধু নিজের ইউজার | ত্রুটির লগ |
| `POST /ag/:code/users/:uid/password` | path: code, uid; body: password, confirmPassword; CSRF | এজেন্ট সেশন | agent | সার্ভিস: agents.getAgentByCode, agents.setUserPassword | redirect | শুধু নিজের ইউজার | ত্রুটির লগ |

## Payment callback (23)

| রুট | Request | Authentication | Authorization | Database | Response | Privacy | Logging |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `POST /api/telegram/webhook` | CSRF | খোলা | লাগে না | সরাসরি নয় | সার্ভিস থেকে | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /auth/google/callback` | কিছু না | খোলা | লাগে না | সার্ভিস: googleAuth.exchangeCodeForProfile | redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /telegram-webhook` | CSRF | খোলা | লাগে না | সরাসরি নয় | সার্ভিস থেকে | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /wallet-callback/:provider` | path: provider; CSRF | খোলা | লাগে না | সার্ভিস: walletCallback.reconcile | JSON | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /wallet-callback/db-esports/balance` | CSRF | খোলা | লাগে না | সরাসরি নয় | সার্ভিস থেকে | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/db-esports/transfer` | CSRF | খোলা | লাগে না | সরাসরি নয় | সার্ভিস থেকে | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/db-live` | CSRF | খোলা | লাগে না | সার্ভিস: seamless.handle | JSON | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/db-live/:action` | path: action; CSRF | খোলা | লাগে না | সার্ভিস: seamless.handle | JSON | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/db-slots/balanceChange` | CSRF | খোলা | লাগে না | সরাসরি নয় | সার্ভিস থেকে | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/db-slots/queryBalance` | CSRF | খোলা | লাগে না | সরাসরি নয় | সার্ভিস থেকে | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/db-slots/queryOrderStatus` | CSRF | খোলা | লাগে না | সরাসরি নয় | সার্ভিস থেকে | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/panda-sports/balance` | CSRF | খোলা | লাগে না | সরাসরি নয় | সার্ভিস থেকে | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/panda-sports/status` | CSRF | খোলা | লাগে না | সরাসরি নয় | সার্ভিস থেকে | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/panda-sports/transfer` | CSRF | খোলা | লাগে না | সরাসরি নয় | সার্ভিস থেকে | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/plexaris` | body: toString; CSRF | খোলা | লাগে না | সার্ভিস: wallet.handle | JSON | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/sms/app` | body: length; CSRF | খোলা | লাগে না | সার্ভিস: devices.authenticate, appRelease.file | সার্ভিস থেকে | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/sms/app-release` | CSRF | খোলা | লাগে না | সার্ভিস: appRelease.save, alerts.post | JSON | প্রকাশ্য তথ্য | audit_logs |
| `POST /wallet-callback/sms/balance` | body: length; CSRF | খোলা | লাগে না | সার্ভিস: devices.authenticate | JSON | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/sms/event` | body: length; CSRF | খোলা | লাগে না | সার্ভিস: devices.authenticate, ledger.ingest, ledger.touch, match.afterSms | JSON | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /wallet-callback/sms/heartbeat` | body: length; CSRF | খোলা | লাগে না | সার্ভিস: devices.authenticate, ledger.heartbeat, config.getConfig, config.getGatePinHash +2 | JSON | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/sms/history` | body: length; CSRF | খোলা | লাগে না | সার্ভিস: devices.authenticate | JSON | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/sms/number` | body: length; CSRF | খোলা | লাগে না | সার্ভিস: devices.authenticate | JSON | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /wallet-callback/sms/pair` | CSRF | খোলা | লাগে না | সার্ভিস: devices.pair, alerts.post, config.getConfig, config.getGatePinHash | JSON | প্রকাশ্য তথ্য | audit_logs |

## KYC (4)

| রুট | Request | Authentication | Authorization | Database | Response | Privacy | Logging |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GET /extra/kyc` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | kyc_requests | পাতা kyc, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /extra/kyc` | body: date_of_birth; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | kyc_requests, users | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /extra/kyc/upload` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /kyc` | কিছু না | খোলা | লাগে না | সরাসরি নয় | redirect | প্রকাশ্য তথ্য | HTTP লগ |

## Withdrawal (7)

| রুট | Request | Authentication | Authorization | Database | Response | Privacy | Logging |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `POST /api/live-casino/withdraw` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `GET /payment/withdraw` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | users, bank_cards; সার্ভিস: featureFlags.isEnabled, withdrawalWindow.getState, withdrawPolicy.resetHold, depositRules.getMinWithdraw | পাতা payment/withdraw, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /payment/withdraw` | body: amount, wallet_id, withdraw_pin; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | users, kyc_requests, bank_cards, site_settings, payment_requests, coin_transactions; সার্ভিস: featureFlags.isEnabled, withdrawalWindow.getState, depositRules.getMinWithdraw, withdrawPolicy.resetHold | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /payment/withdraw/turnover-status` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/withdraw-pin/change` | body: currentPin, newPin, confirmNewPin; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | admin_logs, ত্রুটির লগ |
| `POST /profile/withdraw-pin/create` | body: pin, confirmPin; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | admin_logs, ত্রুটির লগ |
| `POST /profile/withdraw-pin/reset` | body: accountPassword, newPin, confirmNewPin; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | users; সার্ভিস: passwordHash.verify | JSON, redirect | শুধু নিজের (id সেশন থেকে) | admin_logs, ত্রুটির লগ |

## Deposit ও Payment (13)

| রুট | Request | Authentication | Authorization | Database | Response | Privacy | Logging |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `POST /api/live-casino/deposit` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: wallet.getMaintenanceStatus | JSON | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `GET /payment/deposit` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled, paymentMethods.listActivePublic, depositRules.getMinDeposit | পাতা payment/deposit, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /payment/deposit` | body: want_bonus, amount, channel_id, transaction_id, account_number, method; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | payment_channels, payment_requests; সার্ভিস: featureFlags.isEnabled, depositRules.amountProblem, trxIds.findDuplicate, depositRules.lockAndCheckUser +3 | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /payment/deposit/:id/cancel` | path: id; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | payment_requests | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /payment/deposit/methods` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: paymentMethods.listActivePublic | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /payment/history` | query: type, quick, from, to, before | লগইন সেশন | চালু অ্যাকাউন্ট | payment_requests, deposit_turnovers | পাতা payment/history, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /payment/sslcommerz/cancel` | body: tran_id; CSRF | খোলা | লাগে না | সরাসরি নয় | redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /payment/sslcommerz/fail` | body: tran_id; CSRF | খোলা | লাগে না | সরাসরি নয় | redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /payment/sslcommerz/init` | body: want_bonus, amount; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | payment_requests; সার্ভিস: featureFlags.isEnabled, depositRules.amountProblem, depositRules.lockAndCheckUser, sslcommerz.initPayment | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /payment/sslcommerz/ipn` | body: tran_id, val_id; CSRF | খোলা | লাগে না | payment_requests; সার্ভিস: sslcommerz.validatePayment | সার্ভিস থেকে | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /payment/sslcommerz/success` | body: tran_id, val_id; CSRF | খোলা | লাগে না | payment_requests, users; সার্ভিস: sslcommerz.validatePayment | redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /payment/wallet` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | users, bank_cards, payment_requests | পাতা payment/wallet, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/responsible/deposit-limit` | body: limit; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | users | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |

## Prediction (17)

| রুট | Request | Authentication | Authorization | Database | Response | Privacy | Logging |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GET /accumulator` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা accumulator, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /accumulator/place` | body: client_ref, stake, selections; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /matches` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা matches | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /matches/:id` | path: id | খোলা | লাগে না | matches, markets | পাতা match-detail, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /matches/:id/bet` | path: id; body: bet_type, side, stake, client_ref, odd, market_id, runner, demo; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | bets, matches, markets, users, coin_transactions; সার্ভিস: featureFlags.isEnabled, queue.hasLiveQueueWorker, queue.enqueue | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /matches/:id/markets` | path: id; query: tab | খোলা | লাগে না | matches, markets | JSON | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /matches/api/live` | কিছু না | খোলা | লাগে না | matches | JSON | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /matches/api/my-bets` | query: limit, before, status, demo | লগইন সেশন | চালু অ্যাকাউন্ট | bets, matches, markets, accumulators, accumulator_selections | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /matches/cricket` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা matches | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /matches/football` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা matches | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /matches/tennis` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা matches | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /matches/worldcup` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা matches | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /my-bets` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা my-bets, JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /sports` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা sports/index | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /sports/cricket` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা matches | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /sports/football` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা sports/index | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /sports/tennis` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা sports/index | প্রকাশ্য তথ্য | HTTP লগ |

## Referral (1)

| রুট | Request | Authentication | Authorization | Database | Response | Privacy | Logging |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GET /profile/referral` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | users; সার্ভিস: featureFlags.isEnabled | পাতা profile/referral, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |

## Game (16)

| রুট | Request | Authentication | Authorization | Database | Response | Privacy | Logging |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `POST /api/live-casino/arrived` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `GET /api/live-casino/balance` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `GET /api/live-casino/bets` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `POST /api/live-casino/exit` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `POST /api/live-casino/fast-launch` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: wallet.getMaintenanceStatus | JSON | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `POST /api/live-casino/launch` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: wallet.getMaintenanceStatus | JSON | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `GET /api/live-casino/status` | কিছু না | খোলা | লাগে না | সরাসরি নয় | JSON | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /api/live-casino/sweep` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `GET /api/live-casino/transfers` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `GET /api/live-casino/transfers/:transferNo` | path: transferNo | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `POST /api/live-casino/try-play` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: wallet.getMaintenanceStatus | JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /games` | query: from, category, provider, q | খোলা | লাগে না | games | পাতা games/lobby, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /games/api/list` | কিছু না | খোলা | লাগে না | সরাসরি নয় | JSON | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /games/api/recent-wins` | কিছু না | খোলা | লাগে না | coin_transactions, users | JSON | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /games/launch/:provider/:gameId` | path: provider, gameId | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `POST /games/launch/:provider/:gameId` | path: provider, gameId; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |

## Balance (7)

| রুট | Request | Authentication | Authorization | Database | Response | Privacy | Logging |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GET /api/db-gaming/balance` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | সার্ভিস থেকে | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `GET /coins` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | coin_transactions, users | পাতা coins, JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /coins/balance` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | users | JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `POST /coins/daily-bonus` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | users, coin_transactions, notifications; সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /coins/history` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | coin_transactions | পাতা coins, JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /profile/api/balance` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | users | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /provider/:provider/balance` | path: provider; body: timestamp, signature | স্বাক্ষর/গোপন কী | provider | সার্ভিস: wallet.getBalance | সার্ভিস থেকে | প্রোভাইডারের দরকারি ঘর | ত্রুটির লগ |

## Profile (66)

| রুট | Request | Authentication | Authorization | Database | Response | Privacy | Logging |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GET /profile` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | users | পাতা profile/index, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/account-record` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | coin_transactions | পাতা profile/transactions, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/add-bank-card` | body: wallet_kind, bank_name; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/api/daily-turnover` | query: fresh | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/api/modal/cashback` | query: fresh | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/api/modal/contest` | query: fresh | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/api/modal/freebet` | query: fresh | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/api/modal/missions` | query: fresh | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/api/modal/periodic` | query: fresh | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/api/reward-reset` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/api/vip-progress` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/api/wheel-status` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/app-download` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা profile/app-download, JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /profile/badges` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা profile/badges, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/badges/:code/claim` | path: code; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /profile/cards` | query: from | লগইন সেশন | চালু অ্যাকাউন্ট | bank_cards | পাতা profile/cards, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/cards/add` | body: from, wallet_kind, bank_name; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/cards/delete/:id` | path: id; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | bank_cards | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/cashback` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | পাতা profile/cashback, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/cashback/claim` | body: category; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/change-password` | body: current_password, new_password, currentPassword, newPassword, confirmPassword; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | users; সার্ভিস: passwordHash.verify, passwordHash.hash | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/chat` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা profile/chat, JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /profile/claim-center` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা profile/claim-center, JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /profile/contest` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা profile/contest, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/daily-rewards/golden-egg/claim` | body: pickedIndex; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | users; সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/daily-rewards/red-packet/claim` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | users; সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/daily-rewards/status` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/delete-bank-card/:id` | path: id; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | bank_cards | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/devices/:id/logout` | path: id; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/devices/logout-all-others` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/feedback` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা profile/feedback, JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `POST /profile/feedback` | body: message; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | coin_transactions | JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /profile/freebet` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | পাতা profile/freebet, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/freebet/claim/:id` | path: id; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/history` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা profile/history, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/login-history` | query: page | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা profile/login-history, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/loyalty` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা profile/loyalty, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/loyalty/redeem` | body: points; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/missions` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | পাতা profile/missions, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/missions/claim/:id` | path: id; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/modal/:name` | path: name | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: def.load | পাতা profile/modals/, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/periodic` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা profile/periodic, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/periodic/monthly` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/periodic/weekly` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/responsible` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | users | পাতা profile/responsible, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/responsible/self-exclude` | body: days; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | users | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/reward-badges` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/rewards` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | পাতা profile/rewards, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/rewards/claim` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/security{/:tab}` | path: tab | লগইন সেশন | চালু অ্যাকাউন্ট | bank_cards, users, login_logs, payment_requests, coin_transactions; সার্ভিস: withdrawPolicy.resetHold | পাতা profile/security, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/set-transaction-password` | body: loginPassword, current_password, currentPassword, newPassword, confirmPassword; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | users; সার্ভিস: passwordHash.verify, passwordHash.hash | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/share` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা profile/share, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/share/claim` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/stats` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা profile/history, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/streak` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা profile/streak, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/streak/claim/:id` | path: id; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /profile/support` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | পাতা profile/support, JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /profile/transactions` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | coin_transactions | পাতা profile/transactions, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/update` | body: username; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | users | JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `POST /profile/update-avatar` | body: avatar; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | users | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/update-personal` | body: full_name, phone, current_password, currentPassword; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | users; সার্ভিস: withdrawPolicy.resetHold, passwordHash.verify | JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /profile/vip` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | পাতা profile/vip, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/vip/scratch/:id` | path: id; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | users; সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/wheel` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | পাতা profile/wheel, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /profile/wheel/result` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /profile/wheel/spin` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |

## অন্যান্য (88)

| রুট | Request | Authentication | Authorization | Database | Response | Privacy | Logging |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GET /` | কিছু না | খোলা | লাগে না | সার্ভিস: homeCasino.getHomeCasino | পাতা index | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /announcements/:id/dismiss` | path: id; CSRF | খোলা | লাগে না | সরাসরি নয় | JSON | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `POST /api/db-gaming/:provider/launch` | path: provider; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | সার্ভিস থেকে | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `POST /api/db-gaming/:provider/sweep` | path: provider; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | সার্ভিস থেকে | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `POST /api/db-gaming/arrived` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | সার্ভিস থেকে | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `GET /api/db-gaming/providers` | কিছু না | খোলা | লাগে না | সরাসরি নয় | JSON | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /api/db-gaming/sweep` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | সার্ভিস থেকে | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `GET /api/db-gaming/transfers` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | সার্ভিস থেকে | সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য | HTTP লগ |
| `GET /api/docs.json` | কিছু না | অ্যাডমিন সেশন + 2FA | admin | users | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | ত্রুটির লগ |
| `GET /api/ticker/active` | কিছু না | খোলা | লাগে না | সরাসরি নয় | JSON | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /api/v1/leaderboard` | query: limit, offset | খোলা | লাগে না | api_keys, bets, users | JSON | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /api/v1/matches` | query: limit, offset, status | খোলা | লাগে না | api_keys, matches | JSON | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /api/v1/status` | কিছু না | খোলা | লাগে না | সরাসরি নয় | JSON | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /api/v1/tournaments` | query: limit, offset | খোলা | লাগে না | api_keys, tournaments | JSON | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /app/bet420.apk` | কিছু না | খোলা | লাগে না | সরাসরি নয় | redirect, ফাইল | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /app/download` | কিছু না | খোলা | লাগে না | সরাসরি নয় | redirect | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /app/installed` | body: standalone; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: appInstall.record | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /app/update` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা app/update | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /auth/google` | কিছু না | খোলা | লাগে না | সরাসরি নয় | redirect | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /auth/refresh` | CSRF | খোলা | লাগে না | users | JSON | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /bonus` | কিছু না | খোলা | লাগে না | সরাসরি নয় | redirect | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /chat` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | পাতা profile/chat, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /chat/history` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | chat_messages; সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /chat/live-agent` | body: category; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | users; সার্ভিস: featureFlags.isEnabled, supportReports.startCategoryChat | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /chat/report` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled, supportReports.createReport | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /chat/report/:id/files` | path: id | অ্যাডমিন সেশন + 2FA | support_view | users, admin_logs; সার্ভিস: supportReports.getReportFiles | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /chat/status` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | users; সার্ভিস: featureFlags.isEnabled | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /chat/upload` | CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `POST /csp-report` | CSRF | খোলা | লাগে না | সরাসরি নয় | সার্ভিস থেকে | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /csrf-token` | কিছু না | খোলা | লাগে না | সরাসরি নয় | JSON | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /extra/faq` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা extra/faq | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /extra/invitation` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | users; সার্ভিস: featureFlags.isEnabled | পাতা extra/invitation, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /extra/promotion` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: featureFlags.isEnabled | পাতা extra/promotion, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /forgot-password` | কিছু না | খোলা | লাগে না | সার্ভিস: resetCodes.getSupportContact | পাতা forgot-password | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /forgot-password` | body: identifier, email, website, form_rendered_at, captcha_answer, password, confirmPassword; CSRF | খোলা | লাগে না | সার্ভিস: passwordHash.hash | redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /forgot-password/message` | body: identifier, message, website; CSRF | খোলা | লাগে না | সার্ভিস: resetCodes.findUserByIdentifier, resetCodes.createRequest, resetCodes.addUserNote | redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /health` | কিছু না | খোলা | লাগে না | সরাসরি নয় | JSON | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /help-center` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা help-center | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /lang/:code` | path: code | খোলা | লাগে না | users | redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /leaderboard` | কিছু না | খোলা | লাগে না | users, bets | পাতা leaderboard | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /login` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা login | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /login` | body: identifier, password, website, form_rendered_at; CSRF | খোলা | লাগে না | step_up_verifications; সার্ভিস: passwordHash.verifyLogin, passwordHash.upgrade | redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /logout` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা logout-confirm, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `POST /logout` | CSRF | খোলা | লাগে না | device_sessions; সার্ভিস: persistentSession.revokeForLogout | redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /metrics` | কিছু না | metrics টোকেন | metrics | users; সার্ভিস: appMetrics.refreshAsyncMetrics | সার্ভিস থেকে | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /news` | কিছু না | খোলা | লাগে না | news, users | পাতা news | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /news/:id` | path: id | খোলা | লাগে না | news, users | পাতা news-detail, redirect | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /notifications` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | notifications | পাতা notifications, JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /notifications/badges` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সরাসরি নয় | JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /notifications/count` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | notifications | JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /p/:code` | path: code | খোলা | লাগে না | সার্ভিস: agents.getAgentByUserCode | পাতা agent/user-login, redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /p/:code/login` | path: code; body: username, password; CSRF | খোলা | লাগে না | সার্ভিস: agents.getAgentByUserCode, agents.authenticateAgentUser | redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /privacy` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা privacy | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /promotions` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা promotions | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /provider/:provider/account/activate` | path: provider; body: timestamp, signature | স্বাক্ষর/গোপন কী | provider | users | সার্ভিস থেকে | প্রোভাইডারের দরকারি ঘর | ত্রুটির লগ |
| `POST /provider/:provider/bet` | path: provider; body: timestamp, signature | স্বাক্ষর/গোপন কী | provider | সার্ভিস: wallet.debit | সার্ভিস থেকে | প্রোভাইডারের দরকারি ঘর | ত্রুটির লগ |
| `POST /provider/:provider/rollback` | path: provider; body: timestamp, signature | স্বাক্ষর/গোপন কী | provider | সার্ভিস: wallet.rollback | সার্ভিস থেকে | প্রোভাইডারের দরকারি ঘর | ত্রুটির লগ |
| `GET /provider/:provider/transaction/:txId` | path: provider, txId; body: timestamp, signature | স্বাক্ষর/গোপন কী | provider | সার্ভিস: wallet.getTransaction | সার্ভিস থেকে | প্রোভাইডারের দরকারি ঘর | ত্রুটির লগ |
| `POST /provider/:provider/win` | path: provider; body: timestamp, signature | স্বাক্ষর/গোপন কী | provider | সার্ভিস: wallet.credit | সার্ভিস থেকে | প্রোভাইডারের দরকারি ঘর | ত্রুটির লগ |
| `GET /ready` | কিছু না | খোলা | লাগে না | সরাসরি নয় | JSON | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /register` | query: ref | খোলা | লাগে না | সরাসরি নয় | পাতা registration | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /register` | query: ref; body: username, email, phone, password, confirmPassword, referralCode, website, form_rendered_at; CSRF | খোলা | লাগে না | users; সার্ভিস: passwordHash.hash, persistentSession.issueForLogin | redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /resend-verification` | CSRF | খোলা | লাগে না | users | redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /reset-password/:token` | path: token | খোলা | লাগে না | users | পাতা reset-password, redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `POST /reset-password/:token` | path: token; body: password, confirmPassword; CSRF | খোলা | লাগে না | users; সার্ভিস: passwordHash.hash | redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /reset-password/code` | query: u | খোলা | লাগে না | সার্ভিস: resetCodes.getSupportContact | পাতা reset-password-code | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /reset-password/code` | body: identifier, code, password, confirmPassword; CSRF | খোলা | লাগে না | সার্ভিস: resetCodes.findUserByIdentifier, resetCodes.redeem | redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /robots.txt` | কিছু না | খোলা | লাগে না | সরাসরি নয় | সার্ভিস থেকে | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /rules` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা rules | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /service-worker.js` | কিছু না | খোলা | লাগে না | সরাসরি নয় | সার্ভিস থেকে | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /sitemap.xml` | কিছু না | খোলা | লাগে না | সরাসরি নয় | সার্ভিস থেকে | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /terms` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা terms | প্রকাশ্য তথ্য | HTTP লগ |
| `GET /tickets` | কিছু না | খোলা | লাগে না | সার্ভিস: tickets.listEvents | পাতা tickets/index | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /tickets/checkout/:ref` | path: ref | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: tickets.myOrders | পাতা tickets/checkout, JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `POST /tickets/checkout/:ref/pay` | path: ref; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | users; সার্ভিস: tickets.payWithBalance | JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /tickets/event/:id` | path: id | খোলা | লাগে না | সার্ভিস: tickets.getEvent | পাতা tickets/event | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /tickets/my-tickets` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: tickets.myOrders | পাতা tickets/my-tickets, JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `POST /tickets/reserve` | body: category_id, qty; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | সার্ভিস: tickets.reserve | JSON, redirect | শুধু নিজের (id সেশন থেকে) | HTTP লগ |
| `GET /tickets/verify/:code` | path: code | অ্যাডমিন সেশন + 2FA | tickets_verify | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `POST /tickets/verify/:code` | path: code; CSRF | অ্যাডমিন সেশন + 2FA | tickets_verify | users, admin_logs | JSON, redirect | কর্মীর অনুমতি অনুযায়ী | admin_logs, ত্রুটির লগ |
| `GET /tournaments` | কিছু না | খোলা | লাগে না | tournaments, tournament_participants | পাতা tournaments | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /tournaments/:id` | path: id | লগইন সেশন | চালু অ্যাকাউন্ট | tournaments, tournament_participants, users | পাতা tournament-detail, JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `POST /tournaments/:id/join` | path: id; CSRF | লগইন সেশন | চালু অ্যাকাউন্ট | tournaments, tournament_participants, users, coin_transactions | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /tournaments/api/:id/summary` | path: id | লগইন সেশন | চালু অ্যাকাউন্ট | tournament_participants, tournaments | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /tournaments/api/list` | কিছু না | লগইন সেশন | চালু অ্যাকাউন্ট | tournaments, tournament_participants | JSON, redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |
| `GET /verify-access` | কিছু না | খোলা | লাগে না | সরাসরি নয় | পাতা verify-access, redirect | প্রকাশ্য তথ্য | HTTP লগ |
| `POST /verify-access` | body: code; CSRF | খোলা | লাগে না | step_up_verifications, users | redirect | প্রকাশ্য তথ্য | ত্রুটির লগ |
| `GET /verify-email/:token` | path: token | খোলা | লাগে না | users | redirect | শুধু নিজের (id সেশন থেকে) | ত্রুটির লগ |

## Socket

| Event | Request | Authentication | Authorization | Database | Response | Privacy | Logging |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `in disconnect` | কিছু না | লাগে না | লাগে না | নেই | কিছু না | কিছু না | সংযোগের লগ |
| `in join` | কিছু না (id নেওয়া হয় না) | সেশন, DB-তে যাচাই | চালু অ্যাকাউন্ট, শুধু নিজের room | users | কিছু না | শুধু নিজের room | ত্রুটির লগ |
| `in joinMatch` | ম্যাচ id, শুধু ধনাত্মক পূর্ণসংখ্যা | লাগে না | লাগে না | নেই | কিছু না | প্রকাশ্য স্কোর | লাগে না |
| `in join_admin` | কিছু না | সেশন, role DB-তে যাচাই | অ্যাডমিন; support room-এ support_view | users, roles | কিছু না | অ্যাডমিন room | ত্রুটির লগ |
| `in join_matches` | কিছু না | লাগে না | লাগে না | নেই | কিছু না | প্রকাশ্য তালিকা | লাগে না |
| `in leave_matches` | কিছু না | লাগে না | লাগে না | নেই | কিছু না | কিছু না | লাগে না |
| `in send_message` | message (লেখা, সর্বোচ্চ ৪০০০), অ্যাডমিন হলে receiverId; ১০ সেকেন্ডে ১৫টা | সেশন, DB-তে যাচাই | ইউজার: শুধু সাপোর্টে; অ্যাডমিন: support_reply | chat_messages, users | new_message | প্রেরকের id সেশন থেকে | chat_messages, ত্রুটির লগ |
| `out admin_alert` | সার্ভার থেকে | room-এ ঢোকার সময় যাচাই | admins room; চ্যাট হলে support room | নেই | type, title, message, createdAt | শুধু কর্মী | ত্রুটির লগ |
| `out demo_stats_update` | সার্ভার থেকে | room-এ ঢোকার সময় যাচাই | admins room | users, bets, coin_transactions | totalDemo, userHeldDemo, casinoDemoWagered, sportsDemoWagered | শুধু মোট সংখ্যা | ত্রুটির লগ |
| `out liveUpdate` | সার্ভার থেকে | room-এ ঢোকার সময় যাচাই | ম্যাচ room (প্রকাশ্য) | matches | matchId, live, timestamp | প্রকাশ্য | ত্রুটির লগ |
| `out marketStatusChange` | সার্ভার থেকে | room-এ ঢোকার সময় যাচাই | ম্যাচ room (প্রকাশ্য) | markets | matchId, marketId, status | প্রকাশ্য | ত্রুটির লগ |
| `out marketUpdate` | সার্ভার থেকে | room-এ ঢোকার সময় যাচাই | ম্যাচ room (প্রকাশ্য) | markets | matchId, markets | প্রকাশ্য | ত্রুটির লগ |
| `out matchListUpdate` | সার্ভার থেকে | room-এ ঢোকার সময় যাচাই | matches room (প্রকাশ্য) | matches | ম্যাচের স্কোর ও অবস্থা | প্রকাশ্য | ত্রুটির লগ |
| `out messages_seen` | সার্ভার থেকে | room-এ ঢোকার সময় যাচাই | ওই ইউজার বা support room | নেই | by | দেখা হয়েছে শুধু | ত্রুটির লগ |
| `out new_message` | সার্ভার থেকে | room-এ ঢোকার সময় যাচাই | ওই ইউজার ও support room | chat_messages | senderId, receiverId, message, isAdmin, fileUrl, fileType, createdAt | শুধু ওই কথোপকথন | ত্রুটির লগ |
| `out new_notice` | সার্ভার থেকে | room-এ ঢোকার সময় যাচাই | সব সংযোগ (প্রকাশ্য) | নেই | updatedAt, id, type | ব্যক্তিগত কিছু নেই | ত্রুটির লগ |
| `out oddsUpdate` | সার্ভার থেকে | room-এ ঢোকার সময় যাচাই | ম্যাচ room (প্রকাশ্য) | markets | matchId, markets, timestamp | প্রকাশ্য | ত্রুটির লগ |
| `out payment-methods:updated` | সার্ভার থেকে | room-এ ঢোকার সময় যাচাই | সব সংযোগ (প্রকাশ্য) | নেই | updatedAt | নম্বর নেই | ত্রুটির লগ |
| `out runnerStatusChange` | সার্ভার থেকে | room-এ ঢোকার সময় যাচাই | ম্যাচ room (প্রকাশ্য) | markets | matchId, marketId, runner, status | প্রকাশ্য | ত্রুটির লগ |
| `out scoreUpdate` | সার্ভার থেকে | room-এ ঢোকার সময় যাচাই | ম্যাচ room (প্রকাশ্য) | matches | ম্যাচের স্কোর ও অবস্থা | প্রকাশ্য | ত্রুটির লগ |
| `out support_status` | সার্ভার থেকে | room-এ ঢোকার সময় যাচাই | ওই ইউজার; support room-এ userId সহ | users | status, userId | শুধু নিজের অবস্থা | ত্রুটির লগ |
