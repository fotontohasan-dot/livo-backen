// services/scheduler.js
// ---------------------------------------------------------------------------
// কেন্দ্রীয় Cron/Scheduler সিস্টেম। কোনো নতুন npm dependency ছাড়াই (setInterval-ভিত্তিক)
// প্রতিটা Job-এর enable/disable, last-run, next-run, execution history DB-তে
// (cron_jobs, cron_job_logs) রাখা হয়, যাতে অ্যাডমিন প্যানেল থেকে ম্যানেজ করা যায় এবং
// সার্ভার রিস্টার্ট করলেও অবস্থা হারিয়ে না যায়।
//
// প্রোডাকশন-রেডি ফিচার:
//  - প্রতিটা Job ব্যর্থ হলে স্বয়ংক্রিয়ভাবে রিট্রাই হয় (exponential backoff), শেষ পর্যন্ত
//    ব্যর্থ হলে error হিসেবে লগ হয় — একটা Job ব্যর্থ হলেও বাকি Job-গুলো চলতে থাকে।
//  - প্রতিটা রানের Duration, Status, Attempt সংখ্যা ও Error message cron_job_logs-এ যায়।
//  - অ্যাডমিন প্যানেল থেকে Enable/Disable/Run Now — সার্ভার রিস্টার্ট ছাড়াই কাজ করে
//    (প্রতিবার চালানোর আগে DB থেকে enabled ফ্ল্যাগ ফ্রেশ পড়া হয়)।
//  - app.js-এর server.listen() কলব্যাকে start() কল হয়, তাই সার্ভার রিস্টার্টের পর
//    স্বয়ংক্রিয়ভাবে আবার চালু হয়ে যায় — আলাদা কোনো ম্যানুয়াল স্টেপ লাগে না।
// ---------------------------------------------------------------------------

const { pool } = require('../db');

const SEC = 1000;
const MIN = 60 * SEC;
const HOUR = 60 * MIN;
const DAY = 24 * HOUR;

// ব্যর্থ হলে Telegram (category 'games') — services/gameAlerts.js
const GAME_JOBS = ['casino_game_sync', 'casino_game_sync_missing', 'live_transfer_resolver', 'game_balance_return', 'live_bet_sync', 'dbg_transfer_resolver', 'dbg_bet_sync'];

function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

// ==================== Job সংজ্ঞা ====================
// handler() থ্রো করলেও runJob() নিজে থেকে ধরে, রিট্রাই করে, লগ করে — বাকি সিস্টেমে প্রভাব ফেলে না।
// এখানে শুধু বর্তমান কোডবেসে সত্যিকারভাবে বিদ্যমান মডিউল/টেবিলের ওপর নির্ভরশীল Job রাখা হয়েছে।
// note: ডেইলি ব্যাকআপ ইতিমধ্যে services/backup.js-এর scheduleDailyBackup() দিয়ে স্বতন্ত্রভাবে
// শিডিউল করা আছে (app.js-এ কল করা হয়) — এখানে আলাদা কোনো ব্যাকআপ Job রাখা হয়নি, যাতে
// দ্বৈত (duplicate) ব্যাকআপ শিডিউল তৈরি না হয়।
function buildJobDefinitions() {
  return {
    daily_cleanup: {
      label: 'Daily Cleanup',
      description: 'পুরনো (৩০ দিনের বেশি) পড়া নোটিফিকেশন ও রিভোকড ডিভাইস সেশন মুছে ফেলে',
      defaultIntervalMs: DAY,
      defaultEnabled: true,
      maxRetries: 1,
      handler: async () => {
        const notif = await pool.query(`DELETE FROM notifications WHERE is_read = true AND created_at < NOW() - INTERVAL '30 days'`);
        const devices = await pool.query(`DELETE FROM device_sessions WHERE revoked_at IS NOT NULL AND revoked_at < NOW() - INTERVAL '60 days'`);
        return `${notif.rowCount}টা পুরনো নোটিফিকেশন, ${devices.rowCount}টা পুরনো ডিভাইস-সেশন মোছা হয়েছে`;
      }
    },

    gateway_deposit_reconcile: {
      label: 'Gateway Deposit Reconcile',
      description: 'আটকে থাকা pending গেটওয়ে (SSLCommerz) ডিপোজিট গেটওয়েতে যাচাই করে ক্রেডিট/reject করে',
      defaultIntervalMs: 15 * MIN,
      defaultEnabled: true,
      maxRetries: 1,
      handler: async () => {
        const { reconcileStuckDeposits } = require('./gatewayReconcile');
        const s = await reconcileStuckDeposits();
        if (s.skipped) return 'SSLCommerz ক্রেডেনশিয়াল সেট নেই — কিছু করা হয়নি (fail-closed)';
        return `${s.scanned}টা আটকে থাকা রিকোয়েস্ট দেখা হলো — ${s.credited} ক্রেডিট, ${s.rejected} reject, ${s.unchanged} অপরিবর্তিত, ${s.errors} এরর`;
      }
    },

    sms_deposit: {
      label: 'SMS Deposit',
      description: 'পেমেন্ট ফোনের SMS: ব্যালেন্সের ফাঁকে hold, চুপ ফোনের অ্যালার্ট, বাদ পড়া মিল আবার, পুরনো লেখা মোছা',
      defaultIntervalMs: MIN,
      defaultEnabled: true,
      maxRetries: 0,
      handler: () => require('./smsDeposit/jobs').tick()
    },

    pending_deposit_reminder: {
      label: 'Pending Deposit Reminder',
      description: '১০ মিনিটের বেশি আটকে থাকা pending ডিপোজিট থাকলে প্রতি ঘণ্টায় Telegram-এ তালিকা পাঠায় (services/pendingDepositReminder.js)। শুধু জানায়, কিছু বদলায় না',
      defaultIntervalMs: 5 * MIN,
      defaultEnabled: true,
      maxRetries: 0,
      handler: () => require('./pendingDepositReminder').remind()
    },

    expired_token_cleanup: {
      label: 'Expired Token Cleanup',
      description: 'মেয়াদ শেষ হওয়া পাসওয়ার্ড-রিসেট ও ইমেইল-ভেরিফিকেশন টোকেন সাফ করে',
      defaultIntervalMs: HOUR,
      defaultEnabled: true,
      maxRetries: 1,
      handler: async () => {
        const reset = await pool.query(`UPDATE users SET reset_token = NULL, reset_token_expiry = NULL WHERE reset_token_expiry IS NOT NULL AND reset_token_expiry < NOW()`);
        const verify = await pool.query(`UPDATE users SET verification_token = NULL, verification_token_expiry = NULL WHERE verification_token_expiry IS NOT NULL AND verification_token_expiry < NOW()`);
        return `${reset.rowCount}টা মেয়াদ-শেষ reset token, ${verify.rowCount}টা verification token সাফ হয়েছে`;
      }
    },

    old_log_cleanup: {
      label: 'Old Log Cleanup',
      description: 'admin_logs, error_logs, bot_activity_logs, cron_job_logs — ৯০ দিনের বেশি পুরনো এন্ট্রি মুছে ফেলে',
      defaultIntervalMs: DAY,
      defaultEnabled: true,
      maxRetries: 1,
      handler: async () => {
        const { purgeOldRows } = require('./logPrivileges');
        const tables = ['admin_logs', 'error_logs', 'bot_activity_logs'];
        let total = 0;
        const parts = [];
        for (const t of tables) {
          try {
            const n = await purgeOldRows(t);
            total += n;
            parts.push(`${t}: ${n}`);
          } catch (e) {
            parts.push(`${t}: skip (${e.message})`);
          }
        }
        // নিজের লগ টেবিলও পরিষ্কার রাখা হচ্ছে, কিন্তু সাম্প্রতিক ইতিহাস (৯০ দিন) রেখে দেওয়া হয়
        const cronLogs = await pool.query(`DELETE FROM cron_job_logs WHERE started_at < NOW() - INTERVAL '90 days'`);
        parts.push(`cron_job_logs: ${cronLogs.rowCount}`);
        return `মোট ${total + cronLogs.rowCount} রো মোছা হয়েছে (${parts.join(', ')})`;
      }
    },

    fraud_scan: {
      label: 'Fraud Scan (নিষ্ক্রিয় — বাস্তবায়ন বাকি)',
      description: 'পর্যায়ক্রমিক জেনেরিক fraud স্ক্যান এখনো বাস্তবায়িত হয়নি। ইভেন্ট-ভিত্তিক fraud যাচাই (রেজিস্ট্রেশন/লগইন/লেনদেন) আলাদাভাবে চালু আছে।',
      defaultIntervalMs: 6 * HOUR,
      // আগে defaultEnabled: true ছিল, অথচ হ্যান্ডলার শুধু "স্কিপ করা হয়েছে"
      // ফেরত দিত। অ্যাডমিন প্যানেলে জবটা সক্রিয় ও সফল দেখাত, বাস্তবে কোনো
      // স্ক্যান হতো না — অর্থাৎ একটা নিরাপত্তা ফিচার আছে বলে ভুল আশ্বাস দিত।
      // বাস্তবায়ন না হওয়া পর্যন্ত নিষ্ক্রিয়, নাম ও বিবরণেও সেটা স্পষ্ট।
      defaultEnabled: false,
      maxRetries: 2,
      handler: async () => {
        // নোট: পুরনো BullMQ কিউ (services/queue/queues.js -> queueFraudScan) ২৮ জুলাই
        // সরানো হয়েছে। বর্তমান সক্রিয় কিউ (services/queue.js)-এর fraud_scan হ্যান্ডলার
        // (services/queueHandlers.js) শুধু event-ভিত্তিক kind (registration/login/
        // failed_login/transaction) নেয় — এই cron-এর "সব সাম্প্রতিক সক্রিয় ইউজারের
        // পর্যায়ক্রমিক জেনেরিক স্ক্যান" আচরণের কোনো সরাসরি সমতুল্য এখন নেই। ভুল kind
        // দিয়ে জোর করে enqueue করলে প্রতিটা জব ব্যর্থ (dead-letter) হয়ে জমবে, তাই
        // সিদ্ধান্ত না হওয়া পর্যন্ত এই টাস্কটা নিষ্ক্রিয় রাখা হলো।
        return 'স্কিপ করা হয়েছে: এই জেনেরিক periodic fraud scan-এর জন্য বর্তমান fraud_scan হ্যান্ডলারে (event-ভিত্তিক kind প্রয়োজন) কোনো সমতুল্য নেই — পুনর্লিখন দরকার';
      }
    },

    referral_loss_settle: {
      label: 'Referral Loss Commission',
      description: 'রেফার-করা ইউজারের ডিপোজিট করা টাকা সম্পূর্ণ হারলে রেফারারকে ডিপোজিটের ০.৮% কমিশন দেয়',
      defaultIntervalMs: 2 * MIN,
      defaultEnabled: true,
      maxRetries: 1,
      handler: async () => {
        const { settleLossCycles } = require('./referralRewards');
        const r = await settleLossCycles();
        return `${r.scanned}টা খোলা সাইকেল দেখা হলো — ${JSON.stringify(r.tally)}`;
      }
    },

    queue_cleanup: {
      label: 'Queue Cleanup',
      description: 'job_queue-এর পুরনো completed (২৪ ঘণ্টা+) রো ও পুরনো dead-letter (৭ দিন+) জব মুছে ফেলে',
      defaultIntervalMs: HOUR,
      defaultEnabled: true,
      maxRetries: 1,
      handler: async () => {
        // নোট: পুরনো BullMQ-নির্ভর ভার্সন ২৮ জুলাই সরানো হয়েছে। বর্তমান সক্রিয় কিউ
        // (services/queue.js, Postgres job_queue টেবিল) অনুযায়ী নতুন করে লেখা হলো।
        const { purgeAllDeadLetter } = require('./queue');
        const completed = await pool.query(
          `DELETE FROM job_queue WHERE status = 'completed' AND completed_at < NOW() - INTERVAL '24 hours'`
        );
        const deadLettered = await purgeAllDeadLetter(7);
        const cleaned = completed.rowCount + deadLettered;
        return `job_queue থেকে ${completed.rowCount}টা পুরনো completed জব ও ${deadLettered}টা পুরনো dead-letter জব মুছে মোট ${cleaned}টা মোছা হয়েছে`;
      }
    },

    cache_health_check: {
      label: 'Cache Health Check',
      description: 'Redis সংযোগ ও স্ট্যাটাস যাচাই করে (মূলত একটা হেলথ-রিপোর্ট, TTL-ভিত্তিক key expiry Redis নিজেই সামলায়)',
      defaultIntervalMs: HOUR,
      defaultEnabled: true,
      maxRetries: 1,
      handler: async () => {
        const cache = require('./cache');
        const status = cache.getStatus();
        if (!status.enabled) return 'Redis কনফিগার করা নেই (ঐচ্ছিক, DB fallback দিয়ে চলছে)';
        if (!status.connected) return `Redis সংযুক্ত নয়: ${status.lastError || 'অজানা কারণ'}`;
        return 'Redis সংযুক্ত ও সুস্থ';
      }
    },

    session_cleanup: {
      label: 'Session Cleanup',
      description: 'মেয়াদ শেষ হওয়া express-session এন্ট্রি (user_sessions টেবিল) মুছে ফেলে',
      defaultIntervalMs: HOUR,
      defaultEnabled: true,
      maxRetries: 1,
      handler: async () => {
        // লগইন ছাড়া পুরনো সেশনের ৩০ দিনের মেয়াদ এখনকার সীমায় (২ ঘণ্টা) নামে, পরের বার মোছে
        const { GUEST_MS } = require('../middleware/sessionLifetime');
        await pool.query(
          `UPDATE user_sessions SET expire = NOW() + make_interval(secs => $1)
            WHERE expire > NOW() + make_interval(secs => $1 + 60) AND sess->'user' IS NULL AND sess->'agent' IS NULL`, [GUEST_MS / 1000]);
        const r = await pool.query(`DELETE FROM user_sessions WHERE expire < NOW()`);
        return `${r.rowCount}টা মেয়াদ-শেষ সেশন মোছা হয়েছে`;
      }
    },

    ticket_reservation_expiry: {
      label: 'Ticket Reservation Expiry',
      description: 'মেয়াদোত্তীর্ণ অপরিশোধিত টিকেট রিজার্ভেশন বাতিল করে ইনভেন্টরি ছেড়ে দেয়',
      // ঘন ঘন চালানো দরকার: একটা আটকে থাকা reservation মানে একটা টিকেট
      // বিক্রি না হয়ে পড়ে থাকা। ১ মিনিটের গ্রানুলারিটি যথেষ্ট।
      defaultIntervalMs: 2 * MIN,
      defaultEnabled: true,
      maxRetries: 1,
      handler: async () => {
        const { expireReservations } = require('./tickets');
        const r = await expireReservations();
        return `${r.orders}টা মেয়াদোত্তীর্ণ রিজার্ভেশন বাতিল, ${r.released}টা টিকেট ইনভেন্টরিতে ফেরত`;
      }
    },

    casino_game_sync: {
      label: 'Casino Game Sync',
      description: 'সক্রিয় ক্যাসিনো প্রোভাইডারের গেম ক্যাটালগ sync করে (services/casinoGameSync.js)',
      // ইন্টারভালটা CASINO_SYNC_INTERVAL_MINUTES থেকে আসে (ডিফল্ট ৬ ঘণ্টা) —
      // গেম ক্যাটালগ দিনে কয়েকবারের বেশি বদলায় না, আর প্রোভাইডারদের
      // list-games এন্ডপয়েন্টে সাধারণত কড়া rate limit থাকে।
      defaultIntervalMs: require('./casinoProviders').getSyncIntervalMs(),
      defaultEnabled: true,
      maxRetries: 2,
      handler: async () => {
        const { syncAll } = require('./casinoGameSync');
        const out = await syncAll();
        if (out.skipped) return 'কোনো ক্যাসিনো প্রোভাইডার কনফিগার করা নেই — কিছু করা হয়নি';
        return out.results
          .map(r => r.status === 'success'
            ? `${r.provider}: +${r.added}/${r.updated} হালনাগাদ/${r.removed} নিষ্ক্রিয়`
            : `${r.provider}: ব্যর্থ (${r.error})`)
          .join('; ');
      }
    },

    turnover_expire: {
      label: 'Turnover Expiry',
      description: 'মেয়াদ পেরোনো ডিপোজিট-টার্নওভারের বোনাস কাটা ও লক খোলা (services/turnover.js expireAllDue)। আগে এটা ইউজারের পেজ পড়ার সময় হতো',
      defaultIntervalMs: 10 * MIN,
      defaultEnabled: true,
      maxRetries: 1,
      handler: async () => {
        const { expireAllDue } = require('./turnover');
        const r = await expireAllDue();
        return `${r.users} জন ইউজার, ${r.entries}টা এন্ট্রি মেয়াদোত্তীর্ণ`;
      }
    },

    turnover_low_balance_reset: {
      label: 'Turnover Reset (Low Balance)',
      description: 'ব্যালেন্স turnover_reset_balance-এর নিচে, কোথাও খোলা বাজি নেই আর turnover_reset_quiet_minutes ধরে কোনো খেলা নেই → চালু টার্নওভার বাতিল (services/turnoverLowBalanceReset.js)',
      defaultIntervalMs: 1 * MIN,
      defaultEnabled: true,
      maxRetries: 1,
      handler: async () => {
        const { resetLowBalanceTurnovers } = require('./turnoverLowBalanceReset');
        const r = await resetLowBalanceTurnovers();
        if (r.disabled) return 'বন্ধ (turnover_reset_balance = 0)';
        return `${r.scanned} জন দেখা হলো, ${r.reset} জনের টার্নওভার বাতিল — ${JSON.stringify(r.tally)}`;
      }
    },

    casino_game_sync_missing: {
      label: 'Casino Lobby Self-Heal',
      description: 'যে প্রোভাইডার সক্রিয় কিন্তু লবিতে গেম নেই, শুধু সেটা sync করে (services/casinoGameSync.js syncMissingProviders)',
      defaultIntervalMs: 10 * MIN,
      defaultEnabled: true,
      maxRetries: 0,
      handler: async () => {
        const { syncMissingProviders } = require('./casinoGameSync');
        const out = await syncMissingProviders();
        if (out.skipped) return 'কোনো ক্যাসিনো প্রোভাইডার কনফিগার করা নেই';
        if (!out.results.length) return 'সব সক্রিয় প্রোভাইডারের গেম লবিতে আছে';
        return out.results.map(r => r.status === 'success' ? `${r.provider}: +${r.added}` : `${r.provider}: ব্যর্থ (${r.error})`).join('; ');
      }
    },

    integration_suspend_probe: {
      label: 'Auto-Suspend Probe',
      description: 'অটো-সাসপেন্ড থাকা ক্যাসিনো ও স্পোর্টস API-তে হালকা শুধু-পড়া probe কল (প্রতি ২ মিনিটে একবার) (ফলাফল breaker/outcome দিয়ে নিজে চালু করার সিদ্ধান্তে যায়)। payment/wallet কখনো নয়',
      defaultIntervalMs: 1 * MIN,
      defaultEnabled: true,
      maxRetries: 0,
      handler: async () => {
        const autoSuspend = require('./autoSuspend');
        const { ADAPTERS } = require('./casinoProviders');
        for (const a of ADAPTERS) {
          if (a && a.name && !/^mock/i.test(a.name) && typeof a.fetchGames === 'function') {
            autoSuspend.registerProbe(`casino:${a.name}`, () => (typeof a.probe === 'function' ? a.probe() : a.fetchGames()));
          }
        }
        const n = await autoSuspend.runProbes();
        return n ? `${n}টি probe চালানো হয়েছে` : 'কোনো probe লাগেনি';
      }
    },

    live_transfer_resolver: {
      label: 'Live Casino Transfer Resolver',
      description: 'Live casino deposit/withdraw যেগুলোর ফল অনিশ্চিত (timeout / 98888) — /transfer/v1 দিয়ে যাচাই করে success/refund/manual_review (workers/dbLiveBetSync.js)',
      defaultIntervalMs: 30 * SEC,
      defaultEnabled: true,
      maxRetries: 0,
      handler: async () => {
        const out = await require('../workers/dbLiveBetSync').resolvePendingTransfers();
        if (out.skipped) return 'Live casino কনফিগার করা নেই — কিছু করা হয়নি';
        return `checked ${out.checked}: success ${out.success}, refunded ${out.refunded}, failed ${out.failed}, unknown ${out.unknown}, manual_review ${out.manual_review}`;
      }
    },

    game_balance_return: {
      label: 'Game Balance Return',
      description: 'সাইটে ফেরা ইউজারের গেম-ওয়ালেটের টাকা মূল ওয়ালেটে ফেরায় — খোলা বাজি বা অমীমাংসিত ট্রান্সফার না থাকলে ও ব্যালেন্স স্থির থাকলে তবেই (services/gameBalanceReturn.js)',
      defaultIntervalMs: 30 * SEC,
      defaultEnabled: true,
      maxRetries: 0,
      handler: async () => {
        const out = await require('./gameBalanceReturn').runDue();
        return Object.entries(out).map(([k, v]) => `${k} ${v}`).join(', ') || 'কিছু বাকি নেই';
      }
    },

    live_bet_sync: {
      label: 'Live Casino Bet Sync',
      description: 'DB Live বেট রেকর্ড (betHistoryRecord/v1, ৩০ মিনিটের উইন্ডো, ৪০ সেকেন্ড ল্যাগ) sync, judgeResult decode, এবং settled বেটের turnover/VIP/rebate একবার করে প্রয়োগ',
      defaultIntervalMs: (Number(process.env.LIVE_SYNC_INTERVAL_SECONDS) || 45) * SEC,
      defaultEnabled: true,
      maxRetries: 1,
      handler: async () => {
        const w = require('../workers/dbLiveBetSync');
        const bets = await w.syncBetRecords();
        if (bets.skipped && bets.reason === 'not_configured') return 'Live casino কনফিগার করা নেই — কিছু করা হয়নি';
        const fx = await w.applyBetEffects();
        if (bets.skipped) return `sync window not ready yet; effects applied to ${fx.applied}`;
        return `${bets.fetched} records (${bets.inserted} new, ${bets.updated} updated) in ${bets.pages} page(s); effects applied to ${fx.applied}`;
      }
    },

    dbg_transfer_resolver: {
      label: 'DB Gaming Transfer Resolver',
      description: 'Panda Sports / DB eSports / DB Slots deposit-withdraw যেগুলোর ফল অনিশ্চিত — transfer query দিয়ে যাচাই করে success/refund/manual_review (services/dbGaming/wallet.js)',
      defaultIntervalMs: 30 * SEC,
      defaultEnabled: true,
      maxRetries: 0,
      handler: async () => {
        const out = await require('../workers/dbGamingSync').resolvePendingTransfers();
        if (out.skipped) return 'DB Gaming প্রোভাইডার কনফিগার করা নেই — কিছু করা হয়নি';
        return `checked ${out.checked}: success ${out.success}, refunded ${out.refunded}, failed ${out.failed}, unknown ${out.unknown}, manual_review ${out.manual_review}`;
      }
    },

    dbg_bet_sync: {
      label: 'DB Gaming Bet Sync',
      description: 'Panda Sports / DB eSports / DB Slots বেট রেকর্ড sync এবং settled বেটের turnover/VIP/cashback একবার করে প্রয়োগ (workers/dbGamingSync.js)',
      defaultIntervalMs: (Number(process.env.DB_GAMING_SYNC_INTERVAL_SECONDS) || 120) * SEC,
      defaultEnabled: true,
      maxRetries: 1,
      handler: async () => {
        const w = require('../workers/dbGamingSync');
        const bets = await w.syncBetRecords();
        if (bets.skipped) return 'DB Gaming প্রোভাইডার কনফিগার করা নেই — কিছু করা হয়নি';
        for (const r of bets.results) {
          if (r.error) require('./gameAlerts').alert('bet_sync_failed', r.provider, { error: r.error }, { key: `bet_sync:${r.provider}` });
        }
        const fx = await w.applyBetEffects();
        return bets.results.map((r) => (r.error ? `${r.provider}: error ${r.error}` : r.skipped ? `${r.provider}: ${r.reason}` : `${r.provider}: ${r.fetched} records (${r.inserted} new)`)).join('; ') + `; effects ${fx.applied}`;
      }
    },

    security_watch: {
      label: 'Security Watch',
      description: 'বারবার ভুল লগইন, হঠাৎ অনেক রেজিস্ট্রেশন/রিসেট/ডিপোজিট/উইথড্র, আর দিনে একবার ব্যালেন্স বনাম লেজারের অমিল, আর ডাটাবেসের অনুমতি বা সংযোগে বদল হলে Telegram-এ জানায় (কিছু বদলায় না)',
      defaultIntervalMs: 10 * MIN,
      defaultEnabled: true,
      maxRetries: 1,
      handler: async () => {
        const watch = require('./moneyWatch');
        const l = await watch.checkLogins(10);
        const a = await watch.checkActivity(10);
        const b = await watch.checkBalancesDaily();
        const d = await require('./dbAccessWatch').check();
        return `ভুল লগইন: অ্যাডমিন ${l.admin}, মোট ${l.total}; হঠাৎ বেড়েছে: ${a.seen.join(', ') || 'কিছু না'}; লেজার: ${b ? (b.baseline ? 'ভিত্তি লেখা হয়েছে' : `নতুন অমিল ${b.mismatches}`) : 'আজ দেখা হয়েছে'}; ডাটাবেসের অনুমতি: ${d.changes.length + d.direct.length ? 'বদল পাওয়া গেছে' : 'একই'}`;
      }
    },

    system_health_check: {
      label: 'System Health Check',
      description: 'DB/Redis/Queue/Email চেক করে; overall status "error" হলে Telegram-এ অ্যাডমিনকে সতর্ক করে',
      defaultIntervalMs: 15 * MIN,
      defaultEnabled: true,
      maxRetries: 1,
      handler: async () => {
        const { runAllChecks } = require('./healthCheck');
        const result = await runAllChecks();
        if (result.overall === 'error') {
          try {
            const { notifyTelegram } = require('./telegramNotify');
            const failed = Object.entries(result.checks || {})
              .filter(([, v]) => v.status === 'error')
              .map(([k]) => k).join(', ');
            await notifyTelegram(`🚨 <b>System Health: ERROR</b>\nসমস্যাযুক্ত সার্ভিস: ${failed}`, { category: 'system' });
          } catch (e) { /* টেলিগ্রাম না পাঠাতে পারলেও হেলথ চেক নিজে ব্যর্থ ধরা হবে না */ }
        }
        return `Overall: ${result.overall}`;
      }
    }
  };
}

const JOB_DEFINITIONS = buildJobDefinitions();
const intervalHandles = {};
// start()-এ প্রতিটা জব stagger করে রেজিস্টার হয় (setTimeout)। ওই টাইমআউটগুলোর হ্যান্ডল
// আগে কোথাও রাখা হতো না, ফলে stagger উইন্ডোর ভেতরে stop() ডাকলে পেন্ডিং টাইমআউটগুলো
// পরে ফায়ার করে নতুন setInterval বানাত — stop() সেগুলো আর কখনো clear করতে পারত না
// (orphan interval), আর started=false হয়ে যাওয়ায় পরের start() দ্বিতীয় সেট রেজিস্টার করত।
const staggerHandles = [];
// একই জব একসাথে দুইবার চলা ঠেকানোর ইন-ফ্লাইট গার্ড। প্রয়োজন হয় কারণ (ক) হ্যান্ডলার
// ইন্টারভালের চেয়ে বেশি সময় নিলে পরের টিক আগেরটা চলা অবস্থাতেই শুরু হয়ে যায়, আর
// (খ) অ্যাডমিন ম্যানুয়ালি ট্রিগার করলে শিডিউলড রানের সাথে একসাথে চলতে পারে।
// দ্রষ্টব্য: এটা প্রসেস-লোকাল। একাধিক অ্যাপ ইনস্ট্যান্স চললে ক্রস-ইনস্ট্যান্স ডুপ্লিকেশন
// এতে আটকাবে না — সেটার জন্য ডিস্ট্রিবিউটেড লক লাগবে।
const inFlight = new Set();
let started = false;
let stopping = false; // drain(): সার্ভার বন্ধ হচ্ছে
const running = new Set(); // চলমান রানের promise (drain-এ অপেক্ষার জন্য)

async function ensureJobsSeeded() {
  for (const [key, def] of Object.entries(JOB_DEFINITIONS)) {
    await pool.query(
      `INSERT INTO cron_jobs (key, label, description, interval_ms, enabled, max_retries)
       VALUES ($1, $2, $3, $4, $5, $6)
       ON CONFLICT (key) DO UPDATE SET label = $2, description = $3
       WHERE cron_jobs.label IS DISTINCT FROM $2 OR cron_jobs.description IS DISTINCT FROM $3`,
      [key, def.label, def.description, def.defaultIntervalMs, def.defaultEnabled, def.maxRetries || 1]
    ).catch((e) => console.error(`cron seed (${key}) error:`, e.message));
  }

  // ==================== Dead Job ক্লিনআপ ====================
  // DB-তে এমন কোনো cron_jobs রেকর্ড থাকলে যেটার key বর্তমান JOB_DEFINITIONS-এ নেই
  // (পুরনো/মুছে ফেলা job), সেগুলো "dead" — এদের মুছে ফেলা হয় না (হিস্ট্রি হারানোর ঝুঁকি
  // এড়াতে), তবে অ্যাডমিন প্যানেলে আলাদাভাবে "Dead" ট্যাগ দেখানোর জন্য চিহ্নিত করা হয়।
  try {
    const keys = Object.keys(JOB_DEFINITIONS);
    const r = await pool.query(
      `SELECT key FROM cron_jobs WHERE NOT (key = ANY($1::text[]))`,
      [keys]
    );
    if (r.rows.length > 0) {
      console.warn(`⚠️ Dead cron job(s) পাওয়া গেছে (কোডে সংজ্ঞায়িত নেই, অ্যাডমিন প্যানেলে "Dead" দেখাবে): ${r.rows.map(x => x.key).join(', ')}`);
    }
  } catch (e) {
    console.error('dead job check error:', e.message);
  }
}

async function isJobEnabled(key) {
  try {
    const r = await pool.query('SELECT enabled FROM cron_jobs WHERE key = $1', [key]);
    return r.rows[0] ? r.rows[0].enabled : (JOB_DEFINITIONS[key]?.defaultEnabled ?? false);
  } catch (e) {
    return false; // DB পড়া না গেলে নিরাপদভাবে স্কিপ করাই ভালো
  }
}

/** একটা Job রান করে — ব্যর্থ হলে maxRetries অনুযায়ী exponential backoff দিয়ে রিট্রাই করে।
 *  প্রতিটা ফাইনাল ফলাফল (সব রিট্রাই শেষে) cron_job_logs-এ attempts সহ লগ হয়। */
function runJob(key, opts) {
  const p = runJobNow(key, opts);
  const done = p.catch(() => {}).finally(() => running.delete(done));
  running.add(done);
  return p;
}

async function runJobNow(key, { triggeredBy = 'schedule' } = {}) {
  const def = JOB_DEFINITIONS[key];
  if (!def) throw new Error(`অজানা cron job: ${key}`);
  if (stopping) return { skipped: true, status: 'skipped', message: 'সার্ভার বন্ধ হচ্ছে' };

  // একই জব ইতিমধ্যে চলছে — দ্বিতীয় ইনস্ট্যান্স চালানো হয় না। আগে কোনো গার্ড ছিল না,
  // তাই হ্যান্ডলার ইন্টারভালের চেয়ে বেশি সময় নিলে বা অ্যাডমিন ম্যানুয়ালি ট্রিগার করলে
  // একই জব একসাথে দুইবার চলত (যাচাই করে দেখা হয়েছে)। ক্লিনআপ/DELETE জবের ক্ষেত্রে
  // এতে একই সারিতে দুটো ট্রানজেকশন লড়ত, আর রিট্রাই ব্যাকঅফ (সর্বোচ্চ ৩০ সেকেন্ড ঘুম)
  // রান সময় আরও বাড়িয়ে ওভারল্যাপের সম্ভাবনা বাড়াত।
  if (inFlight.has(key)) {
    const skipMsg = `আগের রান এখনো চলছে — এই ${triggeredBy} ট্রিগার স্কিপ করা হলো`;
    console.warn(`cron "${key}": ${skipMsg}`);
    // নীরবে গিলে ফেলা হয় না — লগে থাকে, যাতে বারবার স্কিপ হলে অ্যাডমিন দেখতে পান
    try {
      await pool.query(
        `INSERT INTO cron_job_logs (job_key, started_at, finished_at, duration_ms, status, attempts, message, triggered_by)
         VALUES ($1, NOW(), NOW(), 0, 'skipped', 0, $2, $3)`,
        [key, skipMsg, triggeredBy]
      );
    } catch (e) {
      console.error('cron skip log error:', e.message);
    }
    return { skipped: true, status: 'skipped', message: skipMsg };
  }
  inFlight.add(key);

  // উপরের `inFlight` গার্ড শুধু **এই প্রসেসের** ভেতরে কাজ করে। একাধিক
  // অ্যাপ ইনস্ট্যান্স চললে (Render-এ স্কেল আপ, ব্লু-গ্রিন ডিপ্লয়ের সময়
  // ওভারল্যাপ) প্রতিটা ইনস্ট্যান্সের নিজের setInterval থাকে, তাই একই জব
  // একই সময়ে দুই জায়গায় চলত — ক্লিনআপ জব একই সারি দুবার মুছত, বোনাস জব
  // দুবার ক্রেডিট করত।
  //
  // PostgreSQL advisory lock পুরো ডাটাবেস জুড়ে কাজ করে, তাই যেকোনো এক
  // ইনস্ট্যান্সই জবটা চালায়। লক সেশন-স্কোপড — প্রসেস মারা গেলে কানেকশন
  // বন্ধ হয়ে লক নিজেই ছেড়ে যায়, কোনো stale লক পড়ে থাকে না।
  //
  // ম্যানুয়াল (অ্যাডমিন-ট্রিগারড) রানেও একই লক প্রযোজ্য — নাহলে শিডিউলড
  // রানের সাথে সংঘর্ষ হতে পারত।
  let lockClient = null;
  try {
    lockClient = await pool.connect();
    const lockId = advisoryLockId(key);
    const got = await lockClient.query('SELECT pg_try_advisory_lock($1) AS locked', [lockId]);
    if (!got.rows[0] || got.rows[0].locked !== true) {
      const skipMsg = `অন্য একটি ইনস্ট্যান্স এই জবটি চালাচ্ছে — এই ${triggeredBy} ট্রিগার স্কিপ করা হলো`;
      console.warn(`cron "${key}": ${skipMsg}`);
      // না ছাড়লে জবটা এই প্রসেসে আর কখনো চলত না, সংযোগটাও আটকে থাকত
      lockClient.release();
      inFlight.delete(key);
      return { skipped: true, status: 'skipped', message: skipMsg };
    }
  } catch (e) {
    // লক নিতে না পারলে (DB সমস্যা) জবটা চালানো হয় না — ডুপ্লিকেট চালানোর
    // চেয়ে একটা রান বাদ যাওয়া নিরাপদ, পরের ইন্টারভালে আবার চেষ্টা হবে।
    console.error(`cron "${key}": advisory lock নেওয়া যায়নি —`, e.message);
    if (lockClient) lockClient.release();
    inFlight.delete(key);
    return { skipped: true, status: 'skipped', message: 'advisory lock নেওয়া যায়নি' };
  }

  try {
    return await executeJob(key, def, triggeredBy);
  } finally {
    inFlight.delete(key); // ব্যর্থ হলেও গার্ড আটকে থাকে না
    try {
      await lockClient.query('SELECT pg_advisory_unlock($1)', [advisoryLockId(key)]);
    } catch (e) {
      console.error(`cron "${key}": advisory unlock ব্যর্থ —`, e.message);
    }
    lockClient.release();
  }
}

/** জব-কী থেকে স্থিতিশীল 32-bit লক আইডি (pg_try_advisory_lock int নেয়)। */
function advisoryLockId(key) {
  let hash = 0;
  const prefixed = `bet420:cron:${key}`;
  for (let i = 0; i < prefixed.length; i++) {
    hash = ((hash << 5) - hash + prefixed.charCodeAt(i)) | 0;
  }
  return hash;
}

/** সার্ভার বন্ধ হওয়ার সময় মাঝপথে থামা রান: ব্যর্থতা নয়, নতুন সার্ভারে পরের সময়ে আবার চলে; তাই রিট্রাই বা অ্যালার্ট নেই */
function interrupted(key, startedAt, attempts, message) {
  console.log(`ℹ️ cron job "${key}" সার্ভার বন্ধ হওয়ায় থামল, পরের সময়ে আবার চলবে (${message})`);
  return { status: 'interrupted', message, durationMs: Date.now() - startedAt, attempts };
}

async function executeJob(key, def, triggeredBy) {
  const maxAttempts = Math.max(1, (def.maxRetries || 0) + 1);
  const startedAt = new Date();
  let status = 'success';
  let message = '';
  let attempts = 0;

  for (attempts = 1; attempts <= maxAttempts; attempts++) {
    try {
      message = (await def.handler()) || 'সম্পন্ন';
      status = 'success';
      break;
    } catch (err) {
      status = 'error';
      message = err.message;
      if (stopping) return interrupted(key, startedAt, attempts, message);
      console.error(`cron job "${key}" ব্যর্থ (attempt ${attempts}/${maxAttempts}):`, err.message);
      if (attempts < maxAttempts) {
        // Exponential backoff: 2s, 4s, 8s ... (সর্বোচ্চ ৩০ সেকেন্ড)
        const backoffMs = Math.min(30 * SEC, 2 * SEC * Math.pow(2, attempts - 1));
        await sleep(backoffMs);
        if (stopping) return interrupted(key, startedAt, attempts, message);
      }
    }
  }

  if (status === 'error') {
    message = `(${attempts}/${maxAttempts} বার চেষ্টার পরও ব্যর্থ) ${message}`;
    if (GAME_JOBS.includes(key)) require('./gameAlerts').alert('job_failed', null, { job: key, error: message }, { key: `job:${key}` });
  }

  const finishedAt = new Date();
  const durationMs = finishedAt - startedAt;
  const nextRunAt = new Date(finishedAt.getTime() + def.defaultIntervalMs);

  try {
    await pool.query(
      `INSERT INTO cron_job_logs (job_key, started_at, finished_at, duration_ms, status, attempts, message, triggered_by)
       VALUES ($1,$2,$3,$4,$5,$6,$7,$8)`,
      [key, startedAt, finishedAt, durationMs, status, attempts, message, triggeredBy]
    );
    await pool.query(
      `UPDATE cron_jobs SET last_run_at=$2, last_finished_at=$3, last_status=$4, last_message=$5, last_attempts=$6, next_run_at=$7, updated_at=NOW() WHERE key=$1`,
      [key, startedAt, finishedAt, status, message, attempts, nextRunAt]
    );
  } catch (e) {
    console.error(`cron job "${key}" লগ সেভ করতে ব্যর্থ:`, e.message);
  }

  return { status, message, durationMs, attempts };
}

/** সব Job-এর জন্য setInterval সেট করে; প্রতিবার চালানোর আগে DB থেকে enabled/disabled ফ্রেশ
 *  চেক করে, তাই সার্ভার রিস্টার্ট না করেই অ্যাডমিন প্যানেল থেকে toggle করলে কাজ করে।
 *  এই ফাংশনটাই app.js-এর server.listen() কলব্যাকে কল হয়, ফলে সার্ভার রিস্টার্ট হলে
 *  স্বয়ংক্রিয়ভাবে আবার শিডিউল রেজিস্টার হয়ে যায়। */
async function start() {
  if (started) {
    console.log('ℹ️ Scheduler আগে থেকেই চালু আছে, দ্বিতীয়বার শুরু করা হলো না (duplicate scheduler প্রতিরোধ)।');
    return;
  }
  // started ফ্ল্যাগটা আগে seeding-এর *আগে* সেট করা হতো। ensureJobsSeeded() ব্যর্থ হলে
  // (যেমন বুটের সময় DB না ওঠা) start() reject করত, অথচ started=true থেকে যেত — ফলে
  // কোনো জব রেজিস্টার না হয়েও স্কিডিউলার চিরতরে "চালু" হিসেবে চিহ্নিত থাকত এবং পরে
  // আবার start() ডাকলেও কিছুই হতো না। এখন seeding সফল হলে তবেই started সেট হয়,
  // তাই ব্যর্থ স্টার্টআপের পর পুনরায় চেষ্টা করা যায়। সফল স্টার্টআপের আচরণ অপরিবর্তিত।
  try {
    await ensureJobsSeeded();
  } catch (err) {
    started = false;
    throw err;
  }

  started = true;
  stopping = false;

  // সামনের Rust সার্ভার যেগুলো নিজে চালায় (server-rs/src/cron.rs), সেগুলোর টাইমার এখানে নয়
  const elsewhere = new Set(String(process.env.LIVO_CRON || '').split(',').filter(Boolean));
  Object.entries(JOB_DEFINITIONS).filter(([key]) => !elsewhere.has(key)).forEach(([key, def], index) => {
    // সব জব একসাথে না চালিয়ে সামান্য stagger করা হচ্ছে
    const staggerMs = index * 5000;
    const staggerHandle = setTimeout(() => {
      const handle = setInterval(async () => {
        if (await isJobEnabled(key)) {
          runJob(key, { triggeredBy: 'schedule' }).catch((e) => console.error(`cron "${key}" runtime error:`, e.message));
        }
      }, def.defaultIntervalMs);
      intervalHandles[key] = handle;
    }, staggerMs);
    staggerHandles.push(staggerHandle);
  });

  console.log(`✅ Scheduler চালু হয়েছে (${Object.keys(JOB_DEFINITIONS).length}টা job রেজিস্টার করা হয়েছে)`);
}

/** টেস্ট/গ্রেসফুল-শাটডাউনের জন্য — সব ইন্টারভাল বন্ধ করে দেয়। */
function stop() {
  // পেন্ডিং stagger টাইমআউটগুলোও বাতিল করতে হয়। নাহলে stop() করার পরেও ওগুলো ফায়ার করে
  // নতুন ইন্টারভাল বানাত যেগুলো আর কখনো clear করা যেত না।
  staggerHandles.forEach((h) => clearTimeout(h));
  staggerHandles.length = 0;
  Object.values(intervalHandles).forEach((h) => clearInterval(h));
  for (const k of Object.keys(intervalHandles)) delete intervalHandles[k];
  inFlight.clear();
  started = false;
  console.log('🛑 Scheduler বন্ধ করা হয়েছে।');
}

/** গ্রেসফুল শাটডাউন: নতুন রান বন্ধ, চলমান রান শেষ হওয়ার অপেক্ষা (সর্বোচ্চ timeoutMs), যাতে তার আগে ডাটাবেস বন্ধ না হয় */
async function drain(timeoutMs = 5000) {
  stopping = true;
  if (!running.size) return true;
  let timer;
  const late = new Promise((resolve) => { timer = setTimeout(() => resolve(false), timeoutMs); });
  try { return await Promise.race([Promise.all([...running]).then(() => true), late]); } finally { clearTimeout(timer); }
}

async function setEnabled(key, enabled) {
  if (!JOB_DEFINITIONS[key]) throw new Error(`অজানা cron job: ${key}`);
  await pool.query('UPDATE cron_jobs SET enabled=$2, updated_at=NOW() WHERE key=$1', [key, enabled]);
}

async function listJobs() {
  const r = await pool.query('SELECT * FROM cron_jobs ORDER BY key ASC');
  return r.rows.map((row) => ({
    ...row,
    description: row.description || JOB_DEFINITIONS[row.key]?.description || '',
    isDead: !JOB_DEFINITIONS[row.key] // কোডে আর সংজ্ঞায়িত নেই এমন dead job চিহ্নিতকরণ
  }));
}

async function getJobLogs(key, limit = 30) {
  const r = await pool.query('SELECT * FROM cron_job_logs WHERE job_key = $1 ORDER BY started_at DESC LIMIT $2', [key, limit]);
  return r.rows;
}

async function getRecentLogs(limit = 100) {
  const r = await pool.query('SELECT * FROM cron_job_logs ORDER BY started_at DESC LIMIT $1', [limit]);
  return r.rows;
}

module.exports = {
  isStarted: () => started,
  JOB_DEFINITIONS, start, stop, drain, runJob, setEnabled, listJobs, getJobLogs, getRecentLogs, ensureJobsSeeded, isJobEnabled
};
