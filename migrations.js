const { Pool } = require('pg');
const { pool: appPool, resolveSslConfig } = require('./db');

// ---------------------------------------------------------------------------
// মাইগ্রেশন মিউচুয়াল-এক্সক্লুশন (Task 2.4)
//
// web x2 + worker একসাথে ডিপ্লয় হলে একাধিক প্রসেস একই সময়ে DDL চালাত
// (খালি DB-তে ৩টি একসাথে চালালে `pg_type_typname_nsp_index` duplicate key দিয়ে ব্যর্থ হতো)।
// এখন একটা dedicated কানেকশনে SESSION-স্কোপড advisory lock নেওয়া হয়, এবং মাইগ্রেশনের সব
// কুয়েরি (merchants backfill-এর BEGIN/COMMIT সহ) সেই একই কানেকশনেই চলে — তাই লক আর
// কুয়েরি কখনো আলাদা pooled কানেকশনে ভাগ হয় না। `finally`-তে unlock + কানেকশন ফেরত।
//
// সীমাবদ্ধতা: session লক শুধু direct/session-mode PostgreSQL কানেকশনে নিরাপদ।
// PgBouncer transaction-mode চালু করলে এই পদ্ধতি বদলাতে হবে (pg_advisory_xact_lock + একক ট্রানজেকশন)।
// কী-টা scheduler-এর 32-bit cron লক-আইডির (services/scheduler.js) রেঞ্জের বাইরে রাখা হয়েছে।
// ---------------------------------------------------------------------------
const MIGRATION_LOCK_KEY = '4200420420420'; // bigint, text হিসেবে পাঠানো হয়
const MIGRATION_LOCK_POLL_MS = 250;

function sleep(ms) { return new Promise((r) => setTimeout(r, ms)); }

async function acquireMigrationLock(client, timeoutMs) {
  const deadline = Date.now() + timeoutMs;
  let announced = false;
  for (;;) {
    const r = await client.query('SELECT pg_try_advisory_lock($1::bigint) AS locked', [MIGRATION_LOCK_KEY]);
    if (r.rows[0] && r.rows[0].locked === true) return;
    if (!announced) {
      console.log('⏳ অন্য একটি প্রসেস মাইগ্রেশন চালাচ্ছে — লকের জন্য অপেক্ষা...');
      announced = true;
    }
    if (Date.now() >= deadline) {
      throw new Error(`migration lock পাওয়া যায়নি (${timeoutMs}ms) — অন্য প্রসেস এখনো মাইগ্রেশন চালাচ্ছে`);
    }
    await sleep(MIGRATION_LOCK_POLL_MS);
  }
}

// `pool`-এর মতো দেখতে একটা অ্যাডাপ্টার যা সবকিছু একটাই কানেকশনে পাঠায়। connect() একই
// ক্লায়েন্ট ফেরত দেয় (release no-op) — backfill ক্রমানুসারে চলে, তাই BEGIN/COMMIT নিরাপদ।
function singleConnectionPool(client) {
  const q = (...args) => client.query(...args);
  return {
    query: q,
    connect: async () => ({ query: q, release() {} }),
  };
}

async function applyMigrations(pool) {
  try {
    console.log("🚀 Running database migrations...");

    // ==================== মূল টেবিল (আগে হাতে বানানো ছিল, এখানে কখনো ছিল না) ====================
    await pool.query(`
      CREATE TABLE IF NOT EXISTS users (
        id SERIAL PRIMARY KEY,
        username VARCHAR(50) UNIQUE NOT NULL,
        email TEXT UNIQUE,
        phone TEXT UNIQUE,
        password TEXT NOT NULL,
        full_name TEXT,
        avatar TEXT,
        role VARCHAR(20) DEFAULT 'user',
        coins NUMERIC(14,2) DEFAULT 0,
        total_deposited NUMERIC(14,2) DEFAULT 0,
        total_turnover NUMERIC(14,2) DEFAULT 0,
        total_points NUMERIC(14,2) DEFAULT 0,
        loyalty_points NUMERIC(14,2) DEFAULT 0,
        vip_level INTEGER DEFAULT 0,
        win_streak INTEGER DEFAULT 0,
        best_streak INTEGER DEFAULT 0,
        referral_code VARCHAR(20) UNIQUE,
        referred_by_id INTEGER REFERENCES users(id),
        is_banned BOOLEAN DEFAULT false,
        admin_note TEXT,
        kyc_status VARCHAR(20) DEFAULT 'none',
        daily_deposit_limit NUMERIC(14,2),
        self_exclude_until TIMESTAMP,
        last_login TIMESTAMP,
        last_ip TEXT,
        last_device TEXT,
        login_count INTEGER DEFAULT 0,
        reset_token TEXT,
        reset_token_expiry TIMESTAMP,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_users_referral ON users(referral_code);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_users_referred_by ON users(referred_by_id);`);

    // ==================== ইমেইল ভেরিফিকেশন ====================
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS email_verified BOOLEAN DEFAULT false;`);
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS verification_token TEXT;`);
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS verification_token_expiry TIMESTAMP;`);
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS last_verification_sent_at TIMESTAMP;`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_users_verification_token ON users(verification_token);`);

    // ==================== ট্রানজেকশন (ফান্ডস) পাসওয়ার্ড ====================
    // লগইন পাসওয়ার্ড থেকে আলাদা — হ্যাশ করে সংরক্ষণ (bcrypt), NULL মানে এখনো সেট করা হয়নি।
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS transaction_password TEXT;`);

    // ==================== ওয়ালেট প্রোভাইডার একাউন্ট অ্যাক্টিভেশন ====================
    // প্রোভাইডার প্রথমবার callback পাঠালে (একাউন্ট activate) এই flag সেট হয়।
    // email_verified-এর মতোই — এক-দিকমুখী (false → true), আবার false-এ ফেরে না।
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS provider_wallet_activated BOOLEAN DEFAULT false;`);
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS provider_wallet_activated_at TIMESTAMP;`);

    // ==================== Google Sign-In (OAuth 2.0 / OpenID Connect) ====================
    // google_id = Google-এর 'sub' (স্থায়ী, ইউনিক আইডেন্টিফায়ার) — কখনো Google পাসওয়ার্ড স্টোর করা হয় না।
    // auth_provider শুধু তথ্যমূলক (কোন মাধ্যমে অ্যাকাউন্ট তৈরি হয়েছিল), লগইন-যোগ্যতা নির্ধারণ করে না —
    // Google দিয়ে সাইন-ইন করা অ্যাকাউন্টও পরে চাইলে ইমেইল/ফোন+পাসওয়ার্ড দিয়ে লগইন করতে পারবে (password কলাম
    // তখনও পূরণ থাকে, শুধু একটা র‍্যান্ডম আনইউজেবল ভ্যালু দিয়ে — ইউজার কখনো সেটা জানে না/ব্যবহার করতে পারে না)।
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS google_id TEXT UNIQUE;`);
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS auth_provider VARCHAR(20) DEFAULT 'local';`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_users_google_id ON users(google_id);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS matches (
        id SERIAL PRIMARY KEY,
        title TEXT,
        sport VARCHAR(30) NOT NULL,
        team_a TEXT,
        team_b TEXT,
        status VARCHAR(20) DEFAULT 'upcoming',
        score_a TEXT,
        score_b TEXT,
        overs TEXT,
        start_time TIMESTAMP,
        league TEXT,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_matches_status ON matches(status);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_matches_sport ON matches(sport);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS payment_requests (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        type VARCHAR(20) NOT NULL,
        method VARCHAR(20),
        amount NUMERIC(14,2) NOT NULL,
        transaction_id TEXT,
        account_number TEXT,
        status VARCHAR(20) DEFAULT 'pending',
        want_bonus BOOLEAN DEFAULT false,
        created_at TIMESTAMP DEFAULT NOW(),
        updated_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_pr_user ON payment_requests(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_pr_status ON payment_requests(status);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_pr_type_method_created ON payment_requests(type, method, created_at);`);

    await pool.query(`
      CREATE UNIQUE INDEX IF NOT EXISTS idx_pr_deposit_trxid_unique
      ON payment_requests (method, transaction_id)
      WHERE type = 'deposit' AND status != 'rejected';
    `);

    // মেথড-নিরপেক্ষ, case/whitespace-অসংবেদনশীল ইউনিকনেস: একই TrxID bkash-এ ব্যবহার হয়ে
    // থাকলে nagad/rocket/bank/crypto-তে আর জমা দেওয়া যাবে না। এক্সপ্রেশনটা
    // services/transactionId.js-এর KEY_SQL-এর সাথে হুবহু মিলতে হবে।
    // আগে থেকেই ডুপ্লিকেট থাকলে ইনডেক্স বানানো যায় না (আর বানাতে গিয়ে ব্যর্থ হলে অ্যাপ বুট
    // আটকে যেত) — তাই আগে যাচাই; ডুপ্লিকেট থাকলে ইতিহাস অক্ষত রেখে সতর্কবার্তা দিয়ে বাদ
    // দেওয়া হয়। অ্যাপ-স্তরের চেক (routes/payment.js) তখনও নতুন ডুপ্লিকেট আটকায়।
    {
      const dupRows = await pool.query(`
        SELECT COUNT(*)::int AS c FROM (
          SELECT 1 FROM payment_requests
          WHERE type = 'deposit' AND status != 'rejected' AND transaction_id IS NOT NULL
          GROUP BY UPPER(BTRIM(transaction_id)) HAVING COUNT(*) > 1
        ) d
      `);
      const dupCount = dupRows.rows[0] ? Number(dupRows.rows[0].c) : 0;
      if (dupCount > 0) {
        console.warn(
          `⚠️ payment_requests: ${dupCount}টি TrxID একাধিক ডিপোজিটে ব্যবহৃত — ` +
          `idx_pr_deposit_trxid_global_unique বানানো হয়নি। ডুপ্লিকেটগুলো পর্যালোচনা করে ` +
          `(একটা রেখে বাকিগুলো reject করে) মাইগ্রেশন আবার চালান।`
        );
      } else {
        await pool.query(`
          CREATE UNIQUE INDEX IF NOT EXISTS idx_pr_deposit_trxid_global_unique
          ON payment_requests ((UPPER(BTRIM(transaction_id))))
          WHERE type = 'deposit' AND status != 'rejected' AND transaction_id IS NOT NULL;
        `);
      }
    }

    // ডিসেম্বর ২০২৬ (মালিকের নিয়ম): ইউজার নিজে বাতিল (cancelled) করলেও একই TrxID আবার দেওয়া
    // যায়, rejected-এর মতো (মোট ৩ বার পর্যন্ত — services/transactionId.js)। তাই দুই unique
    // index থেকেই cancelled বাদ। ইনডেক্স একবারই নতুন করে বানানো হয় (সংজ্ঞায় cancelled না থাকলে)।
    for (const [name, cols, extra] of [
      ['idx_pr_deposit_trxid_unique', '(method, transaction_id)', ''],
      ['idx_pr_deposit_trxid_global_unique', '((UPPER(BTRIM(transaction_id))))', ' AND transaction_id IS NOT NULL']
    ]) {
      const def = await pool.query('SELECT indexdef FROM pg_indexes WHERE indexname = $1', [name]);
      if (!def.rows.length || /cancelled/.test(def.rows[0].indexdef)) continue;
      await pool.query(`DROP INDEX IF EXISTS ${name}`);
      await pool.query(`CREATE UNIQUE INDEX IF NOT EXISTS ${name} ON payment_requests ${cols}
                         WHERE type = 'deposit' AND status NOT IN ('rejected', 'cancelled')${extra}`);
    }

    // TrxID খোঁজার কলাম: transaction_id থেকে ডাটাবেস নিজে বানায়, হাতে লেখা যায় না। সারি-ভিত্তিক সুরক্ষা চালু থাকলে
    // UPPER(…)-এর index চলে না, সাধারণ কলামের = চলে। ফেরাতে: ALTER TABLE payment_requests DROP COLUMN trx_key;
    await pool.query('ALTER TABLE payment_requests ADD COLUMN IF NOT EXISTS trx_key TEXT GENERATED ALWAYS AS (UPPER(BTRIM(transaction_id))) STORED');
    await pool.query('CREATE INDEX IF NOT EXISTS idx_pr_trx_key ON payment_requests (trx_key) WHERE trx_key IS NOT NULL');

    // ওয়ালেট কলব্যাকের একই paymentId দিয়ে দুইটা ডিপোজিট অনুমোদিত হয় না
    await pool.query('ALTER TABLE payment_requests ADD COLUMN IF NOT EXISTS gateway_val_id TEXT');
    {
      const where = `type = 'deposit' AND status = 'approved' AND gateway_val_id IS NOT NULL AND method IN ('bkash', 'nagad', 'rocket', 'upay')`;
      const dup = await pool.query(`SELECT 1 FROM payment_requests WHERE ${where} GROUP BY method, gateway_val_id HAVING COUNT(*) > 1 LIMIT 1`);
      if (dup.rows.length) console.warn('⚠️ payment_requests: একই paymentId একাধিক অনুমোদিত ডিপোজিটে আছে — idx_pr_wallet_payment_unique বানানো হয়নি, পর্যালোচনা দরকার।');
      else await pool.query(`CREATE UNIQUE INDEX IF NOT EXISTS idx_pr_wallet_payment_unique ON payment_requests (method, gateway_val_id) WHERE ${where}`);
    }

    await pool.query(`
      CREATE TABLE IF NOT EXISTS notifications (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        title TEXT,
        message TEXT,
        type VARCHAR(20) DEFAULT 'info',
        is_read BOOLEAN DEFAULT false,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_notif_user ON notifications(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_notif_user_unread ON notifications(user_id) WHERE is_read = false;`);

    // রিয়েল-টাইম ব্যাজ সিস্টেম: প্রতিটা নোটিফিকেশন কোন আইকনের ব্যাজে গণনা হবে তা চিহ্নিত করতে
    // 'category' যোগ করা হলো — 'reward' (গেম স্পিন/মিশন/অ্যাডমিন পুরস্কার), 'mission' (মিশন সংক্রান্ত),
    // 'message' (অ্যাডমিন থেকে পাঠানো ইনটারনাল/ঘোষণা বার্তা), 'general' (বাকি সব, ডিফল্ট)।
    await pool.query(`
      ALTER TABLE notifications
      ADD COLUMN IF NOT EXISTS category VARCHAR(20) DEFAULT 'general';
    `);
    await pool.query(`
      CREATE INDEX IF NOT EXISTS idx_notif_user_category_unread
      ON notifications(user_id, category) WHERE is_read = false;
    `);

    // অ্যাডমিন ব্রডকাস্ট নোটিফিকেশনের আলাদা অডিট লগ (কে কখন কী পাঠিয়েছে, কতজনকে)
    await pool.query(`
      CREATE TABLE IF NOT EXISTS notification_broadcasts (
        id SERIAL PRIMARY KEY,
        admin_id INTEGER REFERENCES users(id),
        admin_username VARCHAR(100),
        title TEXT NOT NULL,
        message TEXT NOT NULL,
        type VARCHAR(20) DEFAULT 'announcement',
        recipient_count INTEGER DEFAULT 0,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS markets (
        id SERIAL PRIMARY KEY,
        match_id INTEGER REFERENCES matches(id) ON DELETE CASCADE,
        type VARCHAR(50) NOT NULL,
        name TEXT NOT NULL,
        odds JSONB DEFAULT '{}',
        status VARCHAR(20) DEFAULT 'open',
        created_at TIMESTAMP DEFAULT NOW(),
        updated_at TIMESTAMP DEFAULT NOW()
      );
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS bets (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        match_id INTEGER REFERENCES matches(id),
        market_id INTEGER REFERENCES markets(id),
        market_type VARCHAR(50),
        runner TEXT,
        odd NUMERIC(10,2),
        stake INTEGER NOT NULL,
        status VARCHAR(20) DEFAULT 'pending',
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS chat_messages (
        id SERIAL PRIMARY KEY,
        sender_id INTEGER,
        receiver_id INTEGER,
        message TEXT,
        is_admin BOOLEAN DEFAULT false,
        file_url TEXT,
        file_type VARCHAR(20),
        is_read BOOLEAN DEFAULT false,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`
      ALTER TABLE chat_messages
      ADD COLUMN IF NOT EXISTS is_bot BOOLEAN DEFAULT false;
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_chat_sender ON chat_messages(sender_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_chat_receiver ON chat_messages(receiver_id);`);

    // লাইভ সাপোর্ট চ্যাটের জন্য প্রতিটি user-এর একটাই lightweight support-status। নতুন conversation টেবিল তৈরি করা হয়নি —
    // বিদ্যমান users/chat_messages কাঠামোর উপরেই ভিত্তি করা হয়েছে।
    // ai        → কোনো সক্রিয় সাপোর্ট অনুরোধ নেই (নামটি পুরনো ডেটার সাথে সামঞ্জস্যের জন্য)
    // waiting   → ইউজার লাইভ এজেন্ট চেয়েছে/মেসেজ করেছে, কোনো admin এখনো accept করেনি
    // connected → কোনো admin conversation-টা খুলে/accept করেছে
    // resolved  → admin conversation resolve/close করেছে
    await pool.query(`
      ALTER TABLE users
      ADD COLUMN IF NOT EXISTS support_status VARCHAR(20) NOT NULL DEFAULT 'ai';
    `);
    await pool.query(`
      ALTER TABLE users
      ADD COLUMN IF NOT EXISTS support_status_updated_at TIMESTAMP;
    `);

    // লাইভ চ্যাটের ডিপোজিট/উইথড্র সমস্যার ফর্ম (services/supportReports.js)।
    // occurred_at ইউজারের দেওয়া ঘড়ির সময়, তাই টাইমজোন ছাড়া।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS support_reports (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
        category VARCHAR(20) NOT NULL,
        sender_number VARCHAR(30),
        receiver_number VARCHAR(30),
        transaction_id VARCHAR(40),
        occurred_at TIMESTAMP,
        chat_message_id INTEGER,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_support_reports_user ON support_reports(user_id, created_at);`);

    // ফর্মের প্রমাণ (স্ক্রিনশট + ভিডিও): ফাইল media store-তে থাকে, এখানে লিংক ও মেটাডেটা —
    // এজেন্ট রিপোর্টের সাথে সরাসরি দেখতে পায়। রিপোর্ট মুছলে এই সারিগুলোও মুছে যায়।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS support_report_files (
        id SERIAL PRIMARY KEY,
        report_id INTEGER NOT NULL REFERENCES support_reports(id) ON DELETE CASCADE,
        file_url TEXT NOT NULL,
        file_type VARCHAR(10) NOT NULL,
        public_id TEXT,
        original_name VARCHAR(255),
        size_bytes INTEGER,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_support_report_files_report ON support_report_files(report_id);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS media_file_owners (
        key TEXT PRIMARY KEY,
        owner_id INTEGER NOT NULL,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);

    // আগের আপলোড-করা ফাইলের টেবিল — অ্যাপ আর পড়ে বা লেখে না; পুরনো ডেটা যেন না হারায় তাই রাখা হয়েছে
    await pool.query(`
      CREATE TABLE IF NOT EXISTS media_files (
        key TEXT PRIMARY KEY,
        content_type VARCHAR(60) NOT NULL,
        size_bytes INTEGER NOT NULL,
        data BYTEA NOT NULL,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS news (
        id SERIAL PRIMARY KEY,
        title TEXT NOT NULL,
        content TEXT,
        image_url TEXT,
        sport VARCHAR(50),
        author_id INTEGER,
        views INTEGER DEFAULT 0,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS kyc_requests (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        full_name TEXT NOT NULL,
        document_type VARCHAR(50),
        document_number TEXT,
        document_url TEXT,
        status VARCHAR(20) DEFAULT 'pending',
        created_at TIMESTAMP DEFAULT NOW(),
        updated_at TIMESTAMP DEFAULT NOW()
      );
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS error_logs (
        id SERIAL PRIMARY KEY,
        message TEXT,
        stack TEXT,
        url TEXT,
        method VARCHAR(10),
        user_id INTEGER,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS login_logs (
        id SERIAL PRIMARY KEY,
        user_id INTEGER,
        ip TEXT,
        user_agent TEXT,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_login_user ON login_logs(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_login_ip ON login_logs(ip);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS bonuses (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        bonus_type VARCHAR(20) NOT NULL,
        bonus_amount INTEGER NOT NULL,
        sports_required NUMERIC(12,2) DEFAULT 0,
        sports_done NUMERIC(12,2) DEFAULT 0,
        casino_required NUMERIC(12,2) DEFAULT 0,
        casino_done NUMERIC(12,2) DEFAULT 0,
        status VARCHAR(20) DEFAULT 'active',
        created_at TIMESTAMP DEFAULT NOW(),
        updated_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bonus_user ON bonuses(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bonus_status ON bonuses(status);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS daily_reward_tiers (
        id SERIAL PRIMARY KEY,
        min_turnover NUMERIC(14,2) NOT NULL,
        bonus_amount INTEGER NOT NULL,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    const tierCount = await pool.query(`SELECT COUNT(*) FROM daily_reward_tiers`);
    if (parseInt(tierCount.rows[0].count) === 0) {
      await pool.query(`
        INSERT INTO daily_reward_tiers (min_turnover, bonus_amount) VALUES
        (5000, 150),
        (10000, 300),
        (20000, 600),
        (50000, 1500);
      `);
    }

    await pool.query(`
      CREATE TABLE IF NOT EXISTS user_daily_rewards (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        reward_date DATE NOT NULL,
        sports_turnover NUMERIC(14,2) DEFAULT 0,
        claimed BOOLEAN DEFAULT false,
        claimed_amount INTEGER DEFAULT 0,
        claimed_at TIMESTAMP,
        UNIQUE (user_id, reward_date)
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_udr_user_date ON user_daily_rewards(user_id, reward_date);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS referrals (
        id SERIAL PRIMARY KEY,
        referrer_id INTEGER REFERENCES users(id),
        referred_id INTEGER REFERENCES users(id),
        first_deposit_done BOOLEAN DEFAULT false,
        signup_bonus_paid BOOLEAN DEFAULT false,
        created_at TIMESTAMP DEFAULT NOW(),
        UNIQUE (referred_id)
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_ref_referrer ON referrals(referrer_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_ref_referred ON referrals(referred_id);`);

    // রেফারেল বোনাস: রেফার-করা ইউজারের প্রথম নিশ্চিত ডিপোজিটে রেফারারকে। আটকানো (অ্যাডমিন রিভিউ) অবস্থা ও
    // পরিমাণ রেকর্ড। idempotent; ব্যালেন্স/সেটেলমেন্টের সাথে সম্পর্ক নেই।
    await pool.query(`ALTER TABLE referrals ADD COLUMN IF NOT EXISTS bonus_held BOOLEAN NOT NULL DEFAULT false;`);
    await pool.query(`ALTER TABLE referrals ADD COLUMN IF NOT EXISTS hold_reason TEXT;`);
    await pool.query(`ALTER TABLE referrals ADD COLUMN IF NOT EXISTS bonus_amount NUMERIC(12,2);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS referral_commissions (
        id SERIAL PRIMARY KEY,
        earner_id INTEGER REFERENCES users(id),
        from_user_id INTEGER REFERENCES users(id),
        level INTEGER DEFAULT 1,
        amount NUMERIC(12,2) NOT NULL,
        reason VARCHAR(40),
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_refcom_earner ON referral_commissions(earner_id);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS daily_losses (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        loss_date DATE NOT NULL,
        total_bet NUMERIC(14,2) DEFAULT 0,
        total_win NUMERIC(14,2) DEFAULT 0,
        cashback_claimed BOOLEAN DEFAULT false,
        UNIQUE (user_id, loss_date)
      );
    `);
    await pool.query(`ALTER TABLE daily_losses ADD COLUMN IF NOT EXISTS category VARCHAR(20) NOT NULL DEFAULT 'sports';`);
    await pool.query(`ALTER TABLE daily_losses DROP CONSTRAINT IF EXISTS daily_losses_user_id_loss_date_key;`);
    await pool.query(`ALTER TABLE daily_losses DROP CONSTRAINT IF EXISTS daily_losses_user_id_loss_date_category_key;`);
    await pool.query(`ALTER TABLE daily_losses ADD CONSTRAINT daily_losses_user_id_loss_date_category_key UNIQUE (user_id, loss_date, category);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_loss_user_date ON daily_losses(user_id, loss_date);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS vip_levels (
        id SERIAL PRIMARY KEY,
        level INTEGER NOT NULL,
        name VARCHAR(40) NOT NULL,
        min_turnover NUMERIC(16,2) NOT NULL,
        upgrade_bonus INTEGER DEFAULT 0,
        weekly_bonus INTEGER DEFAULT 0,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    const vipCount = await pool.query(`SELECT COUNT(*) FROM vip_levels`);
    if (parseInt(vipCount.rows[0].count) === 0) {
      await pool.query(`
        INSERT INTO vip_levels (level, name, min_turnover, upgrade_bonus, weekly_bonus) VALUES
        (0, 'Bronze', 0, 0, 0),
        (1, 'Silver', 50000, 200, 50),
        (2, 'Gold', 200000, 800, 200),
        (3, 'Platinum', 500000, 2000, 500),
        (4, 'Diamond', 1500000, 6000, 1500),
        (5, 'Elite', 5000000, 20000, 5000);
      `);
    }

    // ==================== VIP SYSTEM UPGRADE (Premium) ====================
    // নিচের সব ALTER/CREATE সম্পূর্ণ additive — বিদ্যমান vip_levels টেবিল, কলাম বা ডেটা
    // মোছা বা পরিবর্তন হয় না, শুধু নতুন কলাম/টেবিল যোগ হয়। পুরনো সব ফিচার (addVipTurnover,
    // getVipStatus, /profile/vip পেজ) অপরিবর্তিত থাকে ও আগের মতোই চলবে।
    await pool.query(`ALTER TABLE vip_levels ADD COLUMN IF NOT EXISTS icon VARCHAR(10) DEFAULT '👑';`);
    await pool.query(`ALTER TABLE vip_levels ADD COLUMN IF NOT EXISTS cashback_percent NUMERIC(5,2) DEFAULT 0;`); // % পয়েন্ট, দৈনিক ক্যাশব্যাক রেটের সাথে যোগ হয়
    await pool.query(`ALTER TABLE vip_levels ADD COLUMN IF NOT EXISTS daily_bonus NUMERIC(12,2) DEFAULT 0;`);
    await pool.query(`ALTER TABLE vip_levels ADD COLUMN IF NOT EXISTS monthly_bonus NUMERIC(12,2) DEFAULT 0;`);
    await pool.query(`ALTER TABLE vip_levels ADD COLUMN IF NOT EXISTS withdrawal_limit NUMERIC(14,2) DEFAULT 0;`); // 0 = সীমাহীন
    await pool.query(`ALTER TABLE vip_levels ADD COLUMN IF NOT EXISTS deposit_bonus_percent NUMERIC(5,2) DEFAULT 0;`);
    await pool.query(`ALTER TABLE vip_levels ADD COLUMN IF NOT EXISTS birthday_bonus NUMERIC(12,2) DEFAULT 0;`);
    await pool.query(`ALTER TABLE vip_levels ADD COLUMN IF NOT EXISTS priority_support BOOLEAN DEFAULT false;`);
    await pool.query(`ALTER TABLE vip_levels ADD COLUMN IF NOT EXISTS exclusive_events TEXT DEFAULT '';`);
    await pool.query(`ALTER TABLE vip_levels ADD COLUMN IF NOT EXISTS is_active BOOLEAN DEFAULT true;`);
    await pool.query(`ALTER TABLE vip_levels ADD COLUMN IF NOT EXISTS updated_at TIMESTAMP DEFAULT NOW();`);
    await pool.query(`CREATE UNIQUE INDEX IF NOT EXISTS idx_vip_levels_level ON vip_levels(level);`);

    // প্রথমবার এই আপগ্রেডের পর ডিফল্ট প্রিমিয়াম ভ্যালু বসানো — শুধু যেসব রো এখনো
    // touch করা হয়নি (cashback_percent ও daily_bonus উভয়ই ডিফল্ট 0) তাদের জন্যই,
    // যাতে অ্যাডমিন পরে যা কাস্টমাইজ করবে তা কখনো ওভাররাইট না হয়।
    await pool.query(`
      UPDATE vip_levels SET
        icon = CASE level WHEN 0 THEN '🥉' WHEN 1 THEN '🥈' WHEN 2 THEN '🥇' WHEN 3 THEN '💎' WHEN 4 THEN '👑' ELSE '🏆' END,
        cashback_percent = CASE level WHEN 0 THEN 0 WHEN 1 THEN 1 WHEN 2 THEN 2 WHEN 3 THEN 3 WHEN 4 THEN 5 ELSE 8 END,
        daily_bonus = CASE level WHEN 0 THEN 0 WHEN 1 THEN 20 WHEN 2 THEN 60 WHEN 3 THEN 150 WHEN 4 THEN 400 ELSE 1000 END,
        monthly_bonus = CASE level WHEN 0 THEN 0 WHEN 1 THEN 300 WHEN 2 THEN 1000 WHEN 3 THEN 3000 WHEN 4 THEN 8000 ELSE 20000 END,
        withdrawal_limit = CASE level WHEN 0 THEN 20000 WHEN 1 THEN 50000 WHEN 2 THEN 150000 WHEN 3 THEN 400000 WHEN 4 THEN 1000000 ELSE 0 END,
        deposit_bonus_percent = CASE level WHEN 0 THEN 0 WHEN 1 THEN 2 WHEN 2 THEN 5 WHEN 3 THEN 8 WHEN 4 THEN 12 ELSE 20 END,
        birthday_bonus = CASE level WHEN 0 THEN 0 WHEN 1 THEN 100 WHEN 2 THEN 300 WHEN 3 THEN 800 WHEN 4 THEN 2000 ELSE 5000 END,
        priority_support = CASE WHEN level >= 2 THEN true ELSE false END,
        exclusive_events = CASE WHEN level >= 3 THEN 'এক্সক্লুসিভ VIP ইভেন্ট ও টুর্নামেন্টে অগ্রাধিকার প্রবেশ' ELSE '' END
      WHERE cashback_percent = 0 AND daily_bonus = 0;
    `);

    // ==================== VIP Reward History (সব ধরনের VIP বোনাস/ক্যাশব্যাক ক্লেইমের একীভূত হিস্ট্রি) ====================
    await pool.query(`
      CREATE TABLE IF NOT EXISTS vip_reward_history (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
        vip_level INTEGER NOT NULL DEFAULT 0,
        reward_type VARCHAR(30) NOT NULL, -- upgrade_bonus | daily_bonus | weekly_bonus | monthly_bonus | cashback | birthday_bonus
        amount NUMERIC(14,2) NOT NULL DEFAULT 0,
        description TEXT,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_vip_reward_history_user ON vip_reward_history(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_vip_reward_history_type ON vip_reward_history(reward_type);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_vip_reward_history_created ON vip_reward_history(created_at DESC);`);

    // ==================== VIP Upgrade History (লেভেল পরিবর্তনের আলাদা লগ — from → to) ====================
    await pool.query(`
      CREATE TABLE IF NOT EXISTS vip_upgrade_history (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
        from_level INTEGER NOT NULL DEFAULT 0,
        to_level INTEGER NOT NULL,
        bonus NUMERIC(14,2) NOT NULL DEFAULT 0,
        total_turnover_at_upgrade NUMERIC(16,2) DEFAULT 0,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_vip_upgrade_history_user ON vip_upgrade_history(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_vip_upgrade_history_created ON vip_upgrade_history(created_at DESC);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS mission_defs (
        id SERIAL PRIMARY KEY,
        title TEXT NOT NULL,
        target_type VARCHAR(20) NOT NULL,
        target_value NUMERIC(14,2) NOT NULL,
        reward INTEGER NOT NULL,
        active BOOLEAN DEFAULT true,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`ALTER TABLE mission_defs ADD COLUMN IF NOT EXISTS period VARCHAR(10) NOT NULL DEFAULT 'daily';`);
    await pool.query(`ALTER TABLE mission_defs ADD COLUMN IF NOT EXISTS start_date DATE;`);
    await pool.query(`ALTER TABLE mission_defs ADD COLUMN IF NOT EXISTS end_date DATE;`);
    // ডেইলি মিশন **শুধু প্রথমবার** সিড করা হয়।
    //
    // আগে প্রতিটা স্টার্টআপে গোনা হতো: ঠিক ৪টা মিশন আর মোট রিওয়ার্ড ১২৫ না
    // হলে `DELETE FROM mission_defs WHERE period = 'daily'` চালিয়ে ডিফল্ট
    // আবার বসানো হতো। অর্থাৎ অ্যাডমিন প্যানেল থেকে একটা মিশনের রিওয়ার্ড
    // বদলালে, নতুন মিশন যোগ করলে, বা পুরনো একটা নিষ্ক্রিয় করলে — পরের
    // ডিপ্লয় বা রিস্টার্টেই সেই কাজ নিঃশব্দে মুছে যেত।
    //
    // মাইগ্রেশনের কাজ স্কিমা ও প্রথম ডেটা তৈরি করা, অ্যাডমিনের কনফিগারেশন
    // ফিরিয়ে নেওয়া নয়। টেবিল খালি থাকলেই কেবল সিড হয় — অন্য সব সিডিংয়ের
    // (weekly, special) মতোই।
    const dailyCount = await pool.query(`SELECT COUNT(*) AS c FROM mission_defs WHERE period = 'daily'`);
    if (parseInt(dailyCount.rows[0].c) === 0) {
      await pool.query(`
        INSERT INTO mission_defs (title, target_type, target_value, reward, period) VALUES
        ('আজ ৩টি বাজি ধরুন', 'bet_count', 3, 10, 'daily'),
        ('আজ ৫,০০০ টাকা টার্নওভার করুন', 'turnover', 5000, 20, 'daily'),
        ('আজ ১০টি বাজি ধরুন', 'bet_count', 10, 35, 'daily'),
        ('আজ ১৫,০০০ টাকা টার্নওভার করুন', 'turnover', 15000, 60, 'daily');
      `);
    }
    const weeklyCount = await pool.query(`SELECT COUNT(*) AS c FROM mission_defs WHERE period = 'weekly'`);
    if (parseInt(weeklyCount.rows[0].c) === 0) {
      await pool.query(`
        INSERT INTO mission_defs (title, target_type, target_value, reward, period) VALUES
        ('এই সপ্তাহে ২০টি বাজি ধরুন', 'bet_count', 20, 400, 'weekly'),
        ('এই সপ্তাহে ৫০,০০০ টাকা টার্নওভার করুন', 'turnover', 50000, 800, 'weekly');
      `);
    }
    const specialCount = await pool.query(`SELECT COUNT(*) AS c FROM mission_defs WHERE period = 'special'`);
    if (parseInt(specialCount.rows[0].c) === 0) {
      await pool.query(`
        INSERT INTO mission_defs (title, target_type, target_value, reward, period, start_date, end_date) VALUES
        ('স্পেশাল: এই মাসে ১০০টি বাজি ধরুন', 'bet_count', 100, 2000, 'special', date_trunc('month', CURRENT_DATE), (date_trunc('month', CURRENT_DATE) + INTERVAL '1 month - 1 day'));
      `);
    }

    await pool.query(`
      CREATE TABLE IF NOT EXISTS user_missions (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        mission_date DATE NOT NULL,
        bet_count INTEGER DEFAULT 0,
        turnover NUMERIC(14,2) DEFAULT 0,
        claimed_ids INTEGER[] DEFAULT '{}',
        UNIQUE (user_id, mission_date)
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_umission_user_date ON user_missions(user_id, mission_date);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS mission_claims (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        mission_id INTEGER REFERENCES mission_defs(id),
        period_key VARCHAR(20) NOT NULL,
        claimed_at TIMESTAMP DEFAULT NOW(),
        UNIQUE (user_id, mission_id, period_key)
      );
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS wheel_spins (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        spin_date DATE NOT NULL,
        prize INTEGER NOT NULL,
        created_at TIMESTAMP DEFAULT NOW(),
        UNIQUE (user_id, spin_date)
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_wheel_user_date ON wheel_spins(user_id, spin_date);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS loyalty_ledger (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        points INTEGER NOT NULL,
        reason VARCHAR(40),
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_loyalty_user ON loyalty_ledger(user_id);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS user_badges (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        badge_code VARCHAR(40) NOT NULL,
        earned_at TIMESTAMP DEFAULT NOW(),
        UNIQUE (user_id, badge_code)
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_badge_user ON user_badges(user_id);`);
    // ব্যাজের টাকা আর নিজে থেকে যোগ হয় না — ইউজার ব্যাজ পাতায় "ক্লেম" চাপলে (services/badges.js claimBadgeReward)।
    // reward = অর্জনের সময়ের টাকা; reward IS NULL মানে পুরোনো সারি, যার টাকা আগেই দেওয়া হয়েছে → ক্লেম-করা ধরা হয়।
    await pool.query(`ALTER TABLE user_badges ADD COLUMN IF NOT EXISTS reward NUMERIC(14,2)`);
    await pool.query(`ALTER TABLE user_badges ADD COLUMN IF NOT EXISTS reward_claimed_at TIMESTAMP`);
    await pool.query(`UPDATE user_badges SET reward_claimed_at = earned_at WHERE reward IS NULL AND reward_claimed_at IS NULL`);
    // টানা-জয় বোনাস: জমা থাকে, ইউজার স্ট্রিক পাতায় ক্লেম করে (services/streak.js claimStreakBonus)
    await pool.query(`
      CREATE TABLE IF NOT EXISTS streak_bonuses (
        id SERIAL PRIMARY KEY,
        user_id INTEGER NOT NULL REFERENCES users(id),
        streak INTEGER NOT NULL,
        amount NUMERIC(14,2) NOT NULL,
        created_at TIMESTAMP DEFAULT NOW(),
        claimed_at TIMESTAMP
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_streak_bonus_open ON streak_bonuses(user_id) WHERE claimed_at IS NULL`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS free_bets (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        amount INTEGER NOT NULL,
        reason VARCHAR(40),
        status VARCHAR(20) DEFAULT 'active',
        created_at TIMESTAMP DEFAULT NOW(),
        used_at TIMESTAMP
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_freebet_user ON free_bets(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_freebet_status ON free_bets(status);`);

    // services/freebet.js-এর grantFreeBet() `ON CONFLICT DO NOTHING` দিয়ে ডুপ্লিকেট
    // আটকানোর দাবি করে, কিন্তু (user_id, reason)-এ কোনো unique constraint ছিল না —
    // ON CONFLICT DO NOTHING তখন কোনো কিছুতেই সংঘর্ষ পায় না, প্রতিটা কল নতুন সারি
    // ঢোকায় এবং rowCount সবসময় ১ থাকে। ফলে সমান্তরাল/পুনরাবৃত্ত কল একই কারণে
    // একাধিক ফ্রি বেট (ও একাধিক নোটিফিকেশন) দিয়ে দিত।
    // ইনডেক্স তৈরির আগে পুরনো ডুপ্লিকেট সরানো দরকার, নইলে CREATE UNIQUE INDEX ব্যর্থ হবে।
    // সবচেয়ে পুরোনো সারিটা (MIN(id)) রাখা হয় — সেটাই ইউজার আসলে পেয়েছিল।
    await pool.query(`
      DELETE FROM free_bets a
      USING free_bets b
      WHERE a.reason IS NOT NULL
        AND a.user_id IS NOT NULL
        AND a.user_id = b.user_id
        AND a.reason = b.reason
        AND a.id > b.id;
    `);
    await pool.query(`
      CREATE UNIQUE INDEX IF NOT EXISTS uniq_free_bet_user_reason
        ON free_bets(user_id, reason)
        WHERE reason IS NOT NULL;
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS periodic_claims (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        claim_type VARCHAR(20) NOT NULL,
        period_key VARCHAR(20) NOT NULL,
        amount INTEGER NOT NULL,
        created_at TIMESTAMP DEFAULT NOW(),
        UNIQUE (user_id, claim_type, period_key)
      );
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS daily_rewards (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        reward_type VARCHAR(20) NOT NULL,
        amount DECIMAL(12,2) NOT NULL,
        claim_date DATE NOT NULL,
        created_at TIMESTAMP DEFAULT NOW(),
        UNIQUE (user_id, reward_type, claim_date)
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_dr_user_date ON daily_rewards(user_id, claim_date);`);

    await pool.query(`CREATE INDEX IF NOT EXISTS idx_periodic_user ON periodic_claims(user_id);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS social_shares (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        share_date DATE NOT NULL,
        bonus INTEGER NOT NULL,
        created_at TIMESTAMP DEFAULT NOW(),
        UNIQUE (user_id, share_date)
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_social_user ON social_shares(user_id);`);

    await pool.query(`
      ALTER TABLE users
      ADD COLUMN IF NOT EXISTS kyc_status VARCHAR(20) DEFAULT 'none',
      ADD COLUMN IF NOT EXISTS last_login TIMESTAMP,
      ADD COLUMN IF NOT EXISTS last_ip TEXT,
      ADD COLUMN IF NOT EXISTS last_device TEXT,
      ADD COLUMN IF NOT EXISTS login_count INTEGER DEFAULT 0,
      ADD COLUMN IF NOT EXISTS admin_note TEXT,
      ADD COLUMN IF NOT EXISTS last_reward_date DATE,
      ADD COLUMN IF NOT EXISTS first_deposit_done BOOLEAN DEFAULT false,
      ADD COLUMN IF NOT EXISTS total_deposited NUMERIC(14,2) DEFAULT 0,
      ADD COLUMN IF NOT EXISTS total_turnover NUMERIC(16,2) DEFAULT 0,
      ADD COLUMN IF NOT EXISTS vip_level INTEGER DEFAULT 0,
      ADD COLUMN IF NOT EXISTS daily_deposit_limit NUMERIC(14,2),
      ADD COLUMN IF NOT EXISTS self_exclude_until TIMESTAMP,
      ADD COLUMN IF NOT EXISTS loyalty_points INTEGER DEFAULT 0,
      ADD COLUMN IF NOT EXISTS win_streak INTEGER DEFAULT 0,
      ADD COLUMN IF NOT EXISTS best_streak INTEGER DEFAULT 0;
    `);

    await pool.query(`
      ALTER TABLE payment_requests
      ADD COLUMN IF NOT EXISTS want_bonus BOOLEAN DEFAULT false;
    `);

    await pool.query(`
      ALTER TABLE matches
      ADD COLUMN IF NOT EXISTS start_time TIMESTAMP,
      ADD COLUMN IF NOT EXISTS league TEXT;
    `);

    // ==================== ম্যাচ আইডেন্টিটি (provider + external_id) ====================
    // সমস্যা: matches টেবিলে কোনো UNIQUE কনস্ট্রেইন্ট ছিল না, অথচ services/matchUpdater.js
    // `INSERT ... ON CONFLICT DO NOTHING` ব্যবহার করত। কনস্ট্রেইন্ট না থাকায় কোনো কনফ্লিক্টই
    // কখনো ঘটত না — প্রতি ১৫ মিনিটের প্রতিটা পোলে একই ম্যাচের জন্য নতুন রো ঢুকত
    // (দিনে ৯৬ বার × প্রতিটা ম্যাচ)। এখন প্রতিটা এক্সটার্নাল ম্যাচের স্থায়ী পরিচয়
    // (provider, external_id) — টিমের নাম নয়, কারণ নামের বানান/সংক্ষেপ প্রোভাইডারভেদে বদলায়।
    // provider কলামটা আইডেন্টিটির অংশ, তাই দুটো ভিন্ন প্রোভাইডার একই external_id দিলেও
    // সেগুলো আলাদা রো থাকে, সংঘর্ষ হয় না।
    await pool.query(`
      ALTER TABLE matches
      ADD COLUMN IF NOT EXISTS provider VARCHAR(40),
      ADD COLUMN IF NOT EXISTS external_id TEXT,
      ADD COLUMN IF NOT EXISTS provider_metadata JSONB,
      ADD COLUMN IF NOT EXISTS synced_at TIMESTAMP;
    `);

    // Back/Lay depth per runner, fed by /api/admin/feed-update:
    // { "<runnerKey>": { name, back, lay, back_size, lay_size } }
    // markets.odds keeps the back price per runner (oddsResolver reads only that).
    await pool.query(`
      ALTER TABLE markets
      ADD COLUMN IF NOT EXISTS depth JSONB,
      ADD COLUMN IF NOT EXISTS market_key TEXT;
    `);
    // Match Center: structured live scoreboard + local team logos
    await pool.query(`
      ALTER TABLE matches
        ADD COLUMN IF NOT EXISTS live_data JSONB,
        ADD COLUMN IF NOT EXISTS logo_a TEXT,
        ADD COLUMN IF NOT EXISTS logo_b TEXT,
        ADD COLUMN IF NOT EXISTS logo_a_src TEXT,
        ADD COLUMN IF NOT EXISTS logo_b_src TEXT
    `);
    // per-runner status: { "<runnerKey>": "open" | "suspended" }
    await pool.query(`ALTER TABLE markets ADD COLUMN IF NOT EXISTS runner_status JSONB DEFAULT '{}'::jsonb`);

    // Back/Lay: bets.side ('back' | 'lay'), লে-বাজির ঝুঁকি (liability) আলাদা কলামে।
    // পুরনো সব বাজি 'back' ধরা হয় (DEFAULT), তাই আগের সেটেলমেন্ট অপরিবর্তিত থাকে।
    await pool.query(`
      ALTER TABLE bets
      ADD COLUMN IF NOT EXISTS side VARCHAR(4) NOT NULL DEFAULT 'back',
      ADD COLUMN IF NOT EXISTS liability NUMERIC(14,2);
    `);

    // PARTIAL unique index — শুধু সেই রোগুলোর উপর যেগুলোর provider ও external_id দুটোই আছে।
    // এটা ইচ্ছাকৃত ও প্রোডাকশন-সেফ: পুরনো (legacy) রোগুলোতে এই দুটো কলাম NULL, তাই
    // ইনডেক্স তৈরির সময় বিদ্যমান ডুপ্লিকেটে মাইগ্রেশন ব্যর্থ হয় না এবং কোনো ঐতিহাসিক
    // রেকর্ড মুছতে হয় না। অ্যাডমিনের হাতে তৈরি ম্যাচেও (provider NULL) কোনো বাধা আসে না।
    await pool.query(`
      CREATE UNIQUE INDEX IF NOT EXISTS uniq_matches_provider_external
      ON matches(provider, external_id)
      WHERE provider IS NOT NULL AND external_id IS NOT NULL;
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_matches_provider ON matches(provider);`);
    console.log("✅ Match provider identity columns ready");

    await pool.query(`
      CREATE TABLE IF NOT EXISTS bank_cards (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        bank_name TEXT,
        account_number TEXT,
        holder_name TEXT,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);

    // routes/profile.js (/security SELECT) ও routes/payment.js wallet_kind পড়ে; কোনো migration কলামটা বানাত না
    // (bd8b1b2e-তে কোড এসেছিল)। idempotent: কলাম আগে থেকে থাকলে (যেমন হাতে যোগ করা প্রোডাকশন) কিছুই বদলায় না।
    // কোড 'crypto' ছাড়া সবকিছুকে ewallet ধরে — তাই ডিফল্ট 'ewallet'। ব্যালেন্স/সেটেলমেন্টের সাথে সম্পর্ক নেই।
    await pool.query(`ALTER TABLE bank_cards ADD COLUMN IF NOT EXISTS wallet_kind TEXT NOT NULL DEFAULT 'ewallet';`);

    await pool.query(`
      ALTER TABLE payment_requests
      ADD COLUMN IF NOT EXISTS gateway TEXT,
      ADD COLUMN IF NOT EXISTS gateway_tran_id TEXT,
      ADD COLUMN IF NOT EXISTS gateway_val_id TEXT,
      ADD COLUMN IF NOT EXISTS gateway_response JSONB;
    `);
    await pool.query(`CREATE UNIQUE INDEX IF NOT EXISTS idx_pr_gateway_tran ON payment_requests(gateway_tran_id) WHERE gateway_tran_id IS NOT NULL;`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS site_settings (
        key TEXT PRIMARY KEY,
        value TEXT,
        updated_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`
      INSERT INTO site_settings (key, value) VALUES
      ('min_bet', '10'),
      ('max_bet', '50000'),
      ('turnover_multiplier', '5'),
      ('deposit_commission_percent', '0'),
      ('withdraw_commission_percent', '0'),
      ('max_withdraw_per_request', '50000'),
      ('max_withdraw_per_day', '100000')
      ON CONFLICT (key) DO NOTHING;
    `);

    // প্রথম-ডিপোজিট ফ্রি বেট ক্লেইমের টার্নওভার গুণক (শুধু reason='first_deposit' সারির জন্য); বিদ্যমান মান অক্ষত
    await pool.query(`
      INSERT INTO site_settings (key, value) VALUES ('free_bet_turnover_multiplier', '5')
      ON CONFLICT (key) DO NOTHING
    `);

    // maintenance_mode আগে প্রতিটা স্টার্টআপে জোর করে 'false' করা হতো
    // (`DO UPDATE SET value = 'false'`)। ফলে অ্যাডমিন মেইনটেন্যান্স চালু করার
    // পর সার্ভার রিস্টার্ট হলেই — ডিপ্লয়, ক্র্যাশ রিকভারি বা Render-এর
    // অটো-রিস্টার্টে — সাইট নিঃশব্দে আবার লাইভ হয়ে যেত, ঠিক যে মুহূর্তে
    // অ্যাডমিন সেটা বন্ধ রাখতে চেয়েছিলেন।
    //
    // সিডিং শুধু প্রথমবারের জন্য; বিদ্যমান মান অ্যাডমিনের সিদ্ধান্ত, মাইগ্রেশনের নয়।
    await pool.query(`
      INSERT INTO site_settings (key, value, updated_at) VALUES ('maintenance_mode', 'false', NOW())
      ON CONFLICT (key) DO NOTHING;
    `);

    await pool.query(`
      INSERT INTO site_settings (key, value) VALUES
      ('maintenance_message', 'আমরা সেবার মান উন্নত করার কাজ করছি। অনুগ্রহ করে কিছুক্ষণ পর আবার চেষ্টা করুন।'),
      ('maintenance_eta', ''),
      ('maintenance_allowed_ips', ''),
      ('maintenance_bypass_token', '')
      ON CONFLICT (key) DO NOTHING;
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS promotions (
        id SERIAL PRIMARY KEY,
        title TEXT,
        image_url TEXT NOT NULL,
        link_url TEXT,
        position INTEGER DEFAULT 0,
        active BOOLEAN DEFAULT true,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS tournaments (
        id SERIAL PRIMARY KEY,
        name TEXT NOT NULL,
        sport VARCHAR(30),
        description TEXT,
        entry_fee INTEGER DEFAULT 0,
        prize_pool INTEGER DEFAULT 0,
        max_participants INTEGER DEFAULT 100,
        start_date TIMESTAMP,
        end_date TIMESTAMP,
        status VARCHAR(20) DEFAULT 'upcoming',
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`
      CREATE TABLE IF NOT EXISTS tournament_participants (
        id SERIAL PRIMARY KEY,
        tournament_id INTEGER REFERENCES tournaments(id) ON DELETE CASCADE,
        user_id INTEGER REFERENCES users(id),
        points NUMERIC(12,2) DEFAULT 0,
        joined_at TIMESTAMP DEFAULT NOW(),
        UNIQUE(tournament_id, user_id)
      );
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS admin_logs (
        id SERIAL PRIMARY KEY,
        admin_id INTEGER REFERENCES users(id),
        admin_username VARCHAR(100),
        action_type VARCHAR(100) NOT NULL,
        details TEXT,
        ip_address VARCHAR(50),
        created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
      );
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS coin_transactions (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
        amount NUMERIC(14,2) NOT NULL,
        type VARCHAR(50),
        description TEXT,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_coin_tx_user ON coin_transactions(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_coin_tx_type ON coin_transactions(type);`);

    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS demo_balance NUMERIC(14,2) DEFAULT 1000`);
    await pool.query(`ALTER TABLE bets ADD COLUMN IF NOT EXISTS is_demo BOOLEAN DEFAULT false`);
    // কখন সেটেল/void হলো (ক্যাশব্যাক, লাভ-লস, টার্নওভারের তারিখ এটা দিয়ে); পুরনো সারিতে NULL
    await pool.query(`ALTER TABLE bets ADD COLUMN IF NOT EXISTS settled_at TIMESTAMPTZ`);

    // Back/Lay betting: bet_type, liability (coins reserved for a Lay bet) and
    // potential_payout (total credited if the bet wins). Legacy rows are Back bets.
    await pool.query(`
      ALTER TABLE bets
        ADD COLUMN IF NOT EXISTS bet_type VARCHAR(4) NOT NULL DEFAULT 'back',
        ADD COLUMN IF NOT EXISTS liability INTEGER NOT NULL DEFAULT 0,
        ADD COLUMN IF NOT EXISTS potential_payout INTEGER NOT NULL DEFAULT 0
    `);
    // দুটো মাইগ্রেশন ব্লক একই `liability` কলাম বানায়: আগেরটা NUMERIC(14,2) (nullable), পরেরটা
    // INTEGER NOT NULL DEFAULT 0। `ADD COLUMN IF NOT EXISTS`-এ প্রথমটাই টেকে, ফলে Back বাজিতে
    // liability '0.00' (স্ট্রিং) বা NULL আসত। লায়াবিলিটি সবসময় পূর্ণসংখ্যা (calcLiability ceil করে),
    // তাই কলামটাকে canonical INTEGER NOT NULL DEFAULT 0-তে আনা হলো। idempotent: ইতিমধ্যে integer হলে কিছুই করে না।
    {
      const col = await pool.query(
        `SELECT data_type, is_nullable FROM information_schema.columns
          WHERE table_name = 'bets' AND column_name = 'liability' AND table_schema = current_schema()`
      );
      if (col.rows[0] && (col.rows[0].data_type !== 'integer' || col.rows[0].is_nullable === 'YES')) {
        await pool.query(`UPDATE bets SET liability = 0 WHERE liability IS NULL`);
        await pool.query(`
          ALTER TABLE bets
            ALTER COLUMN liability TYPE INTEGER USING CEIL(liability)::int,
            ALTER COLUMN liability SET DEFAULT 0,
            ALTER COLUMN liability SET NOT NULL
        `);
      }
    }
    await pool.query(`ALTER TABLE bets DROP CONSTRAINT IF EXISTS bets_bet_type_check`);
    await pool.query(`ALTER TABLE bets ADD CONSTRAINT bets_bet_type_check CHECK (bet_type IN ('back','lay'))`);
    // backfill legacy Back bets so potential_payout is never 0 for old rows
    await pool.query(`UPDATE bets SET potential_payout = FLOOR(stake * odd) WHERE potential_payout = 0 AND bet_type = 'back' AND odd IS NOT NULL`);

    // Ledger linkage + immutability: every bet placement/settlement row carries
    // ref_bet_id; (ref_bet_id, type) is unique (no double settlement) and such rows
    // cannot be UPDATEd afterwards.
    await pool.query(`ALTER TABLE coin_transactions ADD COLUMN IF NOT EXISTS ref_bet_id INTEGER`);
    await pool.query(`CREATE UNIQUE INDEX IF NOT EXISTS uq_coin_tx_bet_ref ON coin_transactions(ref_bet_id, type) WHERE ref_bet_id IS NOT NULL`);
    await pool.query(`
      CREATE OR REPLACE FUNCTION coin_tx_block_update() RETURNS trigger AS $$
      BEGIN
        IF OLD.ref_bet_id IS NOT NULL THEN
          RAISE EXCEPTION 'coin_transactions rows tied to a bet are immutable';
        END IF;
        RETURN NEW;
      END; $$ LANGUAGE plpgsql
    `);
    // Team logos fetched from the feed (services/teamLogo.js): local web path on the match + a URL cache.
    await pool.query(`ALTER TABLE matches ADD COLUMN IF NOT EXISTS team_a_logo TEXT, ADD COLUMN IF NOT EXISTS team_b_logo TEXT`);
    await pool.query(`
      CREATE TABLE IF NOT EXISTS team_logos (
        url_hash CHAR(64) PRIMARY KEY,
        file VARCHAR(64),
        status VARCHAR(10) NOT NULL,
        error VARCHAR(60),
        fetched_at TIMESTAMP NOT NULL DEFAULT NOW()
      )`);
    // Idempotent bet placement: one (user, client_ref) can only ever create one bet.
    await pool.query(`ALTER TABLE bets ADD COLUMN IF NOT EXISTS client_ref VARCHAR(64)`);
    await pool.query(`CREATE UNIQUE INDEX IF NOT EXISTS uq_bets_user_client_ref ON bets(user_id, client_ref) WHERE client_ref IS NOT NULL`);
    // `bets.side` (older contract) and `bets.bet_type` (canonical) must agree. Report, then repair
    // only the dangerous direction: a Lay row stuck as 'back' would be settled as a Back bet.
    {
      const mismatch = await pool.query(`SELECT COUNT(*)::int AS n FROM bets WHERE side IS DISTINCT FROM bet_type`);
      if (mismatch.rows[0].n > 0) {
        console.warn(`⚠️  bets.side/bet_type mismatch on ${mismatch.rows[0].n} row(s) — aligning to the stricter value`);
        await pool.query(`UPDATE bets SET bet_type = 'lay' WHERE side = 'lay' AND bet_type = 'back'`);
        await pool.query(`UPDATE bets SET side = bet_type WHERE side IS DISTINCT FROM bet_type`);
      }
    }
    await pool.query(`DROP TRIGGER IF EXISTS trg_coin_tx_block_update ON coin_transactions`);
    await pool.query(`CREATE TRIGGER trg_coin_tx_block_update BEFORE UPDATE ON coin_transactions FOR EACH ROW EXECUTE FUNCTION coin_tx_block_update()`);
    await pool.query(`
      CREATE TABLE IF NOT EXISTS demo_transactions (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
        category VARCHAR(20) NOT NULL,
        type VARCHAR(20) NOT NULL,
        amount NUMERIC(14,2) NOT NULL,
        description TEXT,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);

    await pool.query(`
      ALTER TABLE users
      ADD COLUMN IF NOT EXISTS totp_secret TEXT,
      ADD COLUMN IF NOT EXISTS totp_enabled BOOLEAN DEFAULT false,
      ADD COLUMN IF NOT EXISTS totp_backup_codes TEXT,
      ADD COLUMN IF NOT EXISTS backup_codes_viewed BOOLEAN DEFAULT false,
      ADD COLUMN IF NOT EXISTS totp_last_used_step BIGINT,
      ADD COLUMN IF NOT EXISTS permissions JSONB DEFAULT '{}'::jsonb;
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS games (
        id SERIAL PRIMARY KEY,
        name TEXT NOT NULL,
        slug TEXT UNIQUE NOT NULL,
        emoji TEXT,
        category TEXT NOT NULL,
        provider TEXT,
        badge TEXT,
        is_active BOOLEAN DEFAULT true,
        sort_order INT DEFAULT 0,
        created_at TIMESTAMPTZ DEFAULT NOW()
      );
    `);
    // PHASE 1 — ইন-হাউস গেম অপসারণ
    // ------------------------------------------------------------------
    // আগে এখানে ৪টি গেম seed করা হতো এবং routes/games.js-এর ক্যাটালগে আরও
    // ১১৮টি হার্ডকোড ছিল। সব ইন-হাউস গেম সরে যাওয়ায় এই seed-ও অর্থহীন —
    // লবি এখন সম্পূর্ণভাবে প্রোভাইডার sync-নির্ভর (PHASE 3)।
    //
    // পুরনো ইনস্টলেশনে টেবিলে যে legacy সারিগুলো আছে সেগুলো একবারই মুছতে হবে।
    // শর্তহীন `DELETE FROM games` প্রতিটা বুটে চললে PHASE 3-এর sync করা
    // গেমও মুছে যেত, তাই একটা site_settings মার্কার দিয়ে এটা ঠিক একবার চলে।
    // টেবিল নিজে থাকছে — PHASE 3-এ নতুন কলাম পাবে। game_rounds / bets /
    // demo_transactions-এর ঐতিহাসিক ডেটা ইচ্ছাকৃতভাবে অক্ষত রাখা হয়েছে
    // (অডিট ও রিপোর্টের জন্য), শুধু নতুন লেখা বন্ধ।
    const inhousePurged = await pool.query(
      `SELECT 1 FROM site_settings WHERE key = 'inhouse_games_purged_at'`
    );
    if (inhousePurged.rowCount === 0) {
      const purged = await pool.query('DELETE FROM games');
      await pool.query(
        `INSERT INTO site_settings (key, value) VALUES ('inhouse_games_purged_at', NOW()::text)
         ON CONFLICT (key) DO NOTHING`
      );
      console.log(`✅ ইন-হাউস গেম সারি মুছে ফেলা হয়েছে (${purged.rowCount}টি)`);
    }

    // ==================== PHASE 4 — ইভেন্ট টিকেট ====================
    // সম্পূর্ণ নতুন মডিউল। এই রিপোতে আগে "ticket" শব্দটা শুধু সাপোর্ট
    // টিকেট ও bet slip আইকনে ছিল — ইভেন্ট টিকেট বিক্রির কোনো কোড ছিল না।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS ticket_events (
        id BIGSERIAL PRIMARY KEY,
        provider TEXT, provider_event_id TEXT,
        title TEXT NOT NULL, competition TEXT,
        home_team TEXT, away_team TEXT,
        venue TEXT, city TEXT, country TEXT,
        event_date TIMESTAMPTZ NOT NULL,
        banner_url TEXT, status TEXT DEFAULT 'on_sale',
        created_at TIMESTAMPTZ DEFAULT NOW(),
        UNIQUE (provider, provider_event_id)
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_ticket_events_date ON ticket_events(event_date);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS ticket_categories (
        id BIGSERIAL PRIMARY KEY,
        event_id BIGINT NOT NULL REFERENCES ticket_events(id) ON DELETE CASCADE,
        name TEXT NOT NULL, price NUMERIC(12,2) NOT NULL,
        currency TEXT DEFAULT 'BDT',
        total_qty INTEGER NOT NULL, sold_qty INTEGER DEFAULT 0,
        max_per_user INTEGER DEFAULT 4
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_ticket_cat_event ON ticket_categories(event_id);`);

    // ইনভেন্টরির সবচেয়ে গুরুত্বপূর্ণ গার্ড: sold_qty কখনো total_qty ছাড়াতে
    // পারবে না। অ্যাপ্লিকেশন-লেভেল চেক (SELECT ... FOR UPDATE) মূল প্রতিরক্ষা,
    // কিন্তু ভবিষ্যতের কোনো নতুন কোড-পথ ওই চেক ভুলে গেলে ডাটাবেসই থামাবে।
    await pool.query(`
      DO $$
      BEGIN
        IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ticket_categories_qty_check') THEN
          ALTER TABLE ticket_categories ADD CONSTRAINT ticket_categories_qty_check
            CHECK (sold_qty >= 0 AND sold_qty <= total_qty);
        END IF;
      END $$;
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS ticket_orders (
        id BIGSERIAL PRIMARY KEY,
        order_ref TEXT UNIQUE NOT NULL,
        user_id INTEGER NOT NULL REFERENCES users(id),
        event_id BIGINT NOT NULL REFERENCES ticket_events(id),
        category_id BIGINT NOT NULL REFERENCES ticket_categories(id),
        qty INTEGER NOT NULL, unit_price NUMERIC(12,2) NOT NULL,
        total NUMERIC(12,2) NOT NULL,
        status TEXT DEFAULT 'reserved',
        reserved_until TIMESTAMPTZ,
        payment_request_id BIGINT REFERENCES payment_requests(id),
        created_at TIMESTAMPTZ DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_ticket_orders_user ON ticket_orders(user_id, created_at DESC);`);
    // expiry worker-এর কোয়েরি — মেয়াদোত্তীর্ণ reserved অর্ডার খোঁজা
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_ticket_orders_expiry ON ticket_orders(status, reserved_until);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS issued_tickets (
        id BIGSERIAL PRIMARY KEY,
        order_id BIGINT NOT NULL REFERENCES ticket_orders(id) ON DELETE CASCADE,
        ticket_code TEXT UNIQUE NOT NULL,
        qr_url TEXT, seat_label TEXT,
        status TEXT DEFAULT 'valid',
        used_at TIMESTAMPTZ
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_issued_tickets_order ON issued_tickets(order_id);`);
    console.log('✅ ইভেন্ট টিকেট টেবিলগুলো ready');

    // ==================== PHASE 3 — প্রোভাইডার গেম ক্যাটালগ ====================
    // games টেবিল আগে ইন-হাউস গেমের জন্য ছিল (name/slug/emoji/category)।
    // এখন এটাই প্রোভাইডার sync-এর গন্তব্য, তাই কলামগুলো যোগ করা হচ্ছে।
    // ধ্বংসাত্মক কিছু নয় — সব ADD COLUMN IF NOT EXISTS, পুরনো কলাম অটুট।
    await pool.query(`
      ALTER TABLE games
        ADD COLUMN IF NOT EXISTS provider         TEXT,
        ADD COLUMN IF NOT EXISTS provider_game_id TEXT,
        ADD COLUMN IF NOT EXISTS sub_category     TEXT,
        ADD COLUMN IF NOT EXISTS thumbnail_url    TEXT,
        ADD COLUMN IF NOT EXISTS thumbnail_locked BOOLEAN DEFAULT FALSE,
        ADD COLUMN IF NOT EXISTS rtp              NUMERIC(5,2),
        ADD COLUMN IF NOT EXISTS has_demo         BOOLEAN DEFAULT FALSE,
        ADD COLUMN IF NOT EXISTS is_mobile        BOOLEAN DEFAULT TRUE,
        ADD COLUMN IF NOT EXISTS admin_disabled   BOOLEAN DEFAULT FALSE,
        ADD COLUMN IF NOT EXISTS last_synced_at   TIMESTAMPTZ,
        ADD COLUMN IF NOT EXISTS raw_meta         JSONB;
    `);

    // sync worker-এর UPSERT ঠিক এই কনস্ট্রেইন্টের উপর দাঁড়িয়ে
    // (ON CONFLICT (provider, provider_game_id))। এটা ছাড়া প্রতিটা sync
    // ডুপ্লিকেট সারি তৈরি করত।
    await pool.query(`
      CREATE UNIQUE INDEX IF NOT EXISTS uniq_provider_game
        ON games(provider, provider_game_id);
    `);
    // লবির প্রধান কোয়েরির (ক্যাটাগরি + সক্রিয় + সাজানো) জন্য কভারিং ইনডেক্স
    await pool.query(`
      CREATE INDEX IF NOT EXISTS idx_games_lobby
        ON games(category, is_active, admin_disabled, sort_order);
    `);
    // হোম (ক্যাসিনো-প্রথম) ফিল্টারের জন্য: প্রোভাইডার ফিল্টার ও A-Z অক্ষর/নাম-ক্রম। শুধু ইনডেক্স, ডেটা অক্ষত।
    await pool.query(`
      CREATE INDEX IF NOT EXISTS idx_games_home_provider
        ON games(provider, sort_order, name)
        WHERE is_active = true AND admin_disabled = false;
    `);
    await pool.query(`
      CREATE INDEX IF NOT EXISTS idx_games_home_letter
        ON games((UPPER(LEFT(LTRIM(name), 1))), name, id)
        WHERE is_active = true AND admin_disabled = false;
    `);
    // হোমের প্রোভাইডার ফিল্টার ও A-Z (ইংরেজি নামের প্রথম অক্ষর) ফিল্টারের জন্য ইনডেক্স
    await pool.query(`
      CREATE INDEX IF NOT EXISTS idx_games_provider_lobby
        ON games(provider, is_active, admin_disabled, sort_order);
    `);
    await pool.query(`
      CREATE INDEX IF NOT EXISTS idx_games_sub_category
        ON games(provider, sub_category, name);
      CREATE INDEX IF NOT EXISTS idx_games_name_letter
        ON games((UPPER(LEFT(name, 1))), is_active, admin_disabled);
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS provider_sync_log (
        id            BIGSERIAL PRIMARY KEY,
        provider      TEXT NOT NULL,
        started_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        finished_at   TIMESTAMPTZ,
        status        TEXT,
        games_added   INTEGER DEFAULT 0,
        games_updated INTEGER DEFAULT 0,
        games_removed INTEGER DEFAULT 0,
        error_message TEXT
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_sync_log_provider ON provider_sync_log(provider, started_at DESC);`);
    console.log('✅ games প্রোভাইডার কলাম ও provider_sync_log ready');

    // ==================== PHASE 2 — Seamless Wallet ====================
    // প্রোভাইডার গেমের প্রতিটা আর্থিক কলব্যাকের সম্পূর্ণ trail। এটাই
    // idempotency-র ভিত্তি: UNIQUE (provider, provider_tx_id) না থাকলে
    // ডুপ্লিকেট কলে দুবার ব্যালেন্স বদলে যেত (services/wallet/idempotency.js
    // দেখুন — SELECT-চেক race condition-এ যথেষ্ট নয়)।
    //
    // balance_before / balance_after ইচ্ছাকৃতভাবে সংরক্ষিত: প্রোভাইডারের সাথে
    // রিকনসিলিয়েশনে "আমাদের হিসাবে তখন ব্যালেন্স কত ছিল" প্রশ্নটা সবচেয়ে
    // বেশি আসে, আর সেটা পরে পুনর্গণনা করা যায় না।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS provider_transactions (
        id                BIGSERIAL PRIMARY KEY,
        provider          TEXT NOT NULL,
        provider_tx_id    TEXT NOT NULL,
        round_id          TEXT,
        user_id           INTEGER NOT NULL REFERENCES users(id),
        game_id           TEXT,
        type              TEXT NOT NULL,
        amount            NUMERIC(18,2) NOT NULL,
        currency          TEXT NOT NULL DEFAULT 'BDT',
        balance_before    NUMERIC(18,2) NOT NULL,
        balance_after     NUMERIC(18,2) NOT NULL,
        status            TEXT NOT NULL DEFAULT 'completed',
        raw_payload       JSONB,
        created_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        UNIQUE (provider, provider_tx_id)
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_provider_tx_round ON provider_transactions(provider, round_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_provider_tx_user  ON provider_transactions(user_id, created_at DESC);`);

    // গেম লঞ্চের সময় তৈরি টোকেন। প্রোভাইডার কলব্যাকে এই টোকেনই ফেরত পাঠায়,
    // তাই একটা কলব্যাক কখনো নিজের ইচ্ছেমতো user_id দাবি করতে পারে না।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS game_sessions (
        id             BIGSERIAL PRIMARY KEY,
        session_token  TEXT UNIQUE NOT NULL,
        user_id        INTEGER NOT NULL REFERENCES users(id),
        provider       TEXT NOT NULL,
        game_id        TEXT NOT NULL,
        mode           TEXT NOT NULL DEFAULT 'real',
        ip             TEXT,
        expires_at     TIMESTAMPTZ NOT NULL,
        closed_at      TIMESTAMPTZ,
        created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_game_sessions_user ON game_sessions(user_id, created_at DESC);`);
    console.log('✅ provider_transactions ও game_sessions ready');

    await pool.query(`ALTER TABLE kyc_requests ADD COLUMN IF NOT EXISTS reject_reason TEXT`);
    // জন্মতারিখ ছাড়া ১৮+ যাচাই করার কোনো উপায় ছিল না — age-gate কেবল একটা কুকি,
    // আইনি অর্থে বয়স যাচাই নয়। KYC অ্যাপ্রুভালে এই মাঠ থেকেই users.age_verified সেট হবে।
    await pool.query(`ALTER TABLE kyc_requests ADD COLUMN IF NOT EXISTS date_of_birth DATE`);
    // এনক্রিপ্ট করা রূপ (utils/kycCrypto.js); পুরনো কলাম থাকে, কোনো সারি এখানে বদলায় না
    await pool.query(`ALTER TABLE kyc_requests ADD COLUMN IF NOT EXISTS document_number_enc TEXT,
                                               ADD COLUMN IF NOT EXISTS date_of_birth_enc TEXT,
                                               ADD COLUMN IF NOT EXISTS document_number_last4 VARCHAR(4),
                                               ADD COLUMN IF NOT EXISTS enc_key_version VARCHAR(20)`);
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS age_verified BOOLEAN DEFAULT false`);

    // একজন ইউজারের একসাথে একটাই pending KYC রিকোয়েস্ট থাকতে পারে।
    //
    // routes/extra.js-এ আগে শুধু SELECT করে দেখা হতো pending আছে কি না, তারপর
    // INSERT — দুটোর মাঝে কোনো লক ছিল না। দুটো রিকোয়েস্ট একসাথে এলে দুটোই
    // SELECT-এ খালি পেত এবং দুটোই ঢুকে যেত। ফলে একজনের দুটো pending KYC
    // থাকত; অ্যাডমিন পুরনোটা approve করলে ইউজার approved হয়ে যেত অথচ নতুন
    // (হয়তো ভিন্ন ডকুমেন্টের) রিকোয়েস্ট তখনো pending — স্ট্যাটাস মিথ্যা বলত।
    //
    // partial index — শুধু pending সারিতে প্রযোজ্য, তাই একই ইউজারের অনেক
    // approved/rejected ইতিহাস আগের মতোই থাকতে পারে।
    await pool.query(`
      CREATE UNIQUE INDEX IF NOT EXISTS uniq_kyc_pending_per_user
      ON kyc_requests (user_id) WHERE status = 'pending'
    `).catch(e => console.error('kyc pending unique index:', e.message));

    await pool.query(`
      ALTER TABLE users
      ADD COLUMN IF NOT EXISTS withdraw_pin_hash TEXT,
      ADD COLUMN IF NOT EXISTS withdraw_pin_created_at TIMESTAMP,
      ADD COLUMN IF NOT EXISTS withdraw_pin_updated_at TIMESTAMP,
      ADD COLUMN IF NOT EXISTS withdraw_pin_failed_attempts INTEGER DEFAULT 0,
      ADD COLUMN IF NOT EXISTS withdraw_pin_locked_until TIMESTAMP;
    `);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS withdraw_pin_logs (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id),
        action_type VARCHAR(30) NOT NULL,
        actor_type VARCHAR(10) NOT NULL DEFAULT 'user',
        actor_id INTEGER,
        actor_username VARCHAR(100),
        ip_address VARCHAR(50),
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_wpl_user ON withdraw_pin_logs(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_wpl_action ON withdraw_pin_logs(action_type);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_wpl_created ON withdraw_pin_logs(created_at);`);

    await pool.query(`ALTER TABLE login_logs ADD COLUMN IF NOT EXISTS device_fingerprint TEXT`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_login_device ON login_logs(device_fingerprint);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS fraud_flags (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
        risk_level VARCHAR(10) NOT NULL CHECK (risk_level IN ('low','medium','high')),
        signal_types TEXT[] NOT NULL DEFAULT '{}',
        reason TEXT NOT NULL,
        related_user_ids INTEGER[] NOT NULL DEFAULT '{}',
        details JSONB,
        status VARCHAR(20) NOT NULL DEFAULT 'open' CHECK (status IN ('open','reviewed','dismissed')),
        reviewed_by INTEGER REFERENCES users(id),
        reviewed_at TIMESTAMP,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_fraud_flags_user ON fraud_flags(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_fraud_flags_risk ON fraud_flags(risk_level);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_fraud_flags_status ON fraud_flags(status);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_fraud_flags_created ON fraud_flags(created_at);`);

    // ==================== Background Queue System (BullMQ + Redis) সাপোর্ট টেবিল ====================
    // এই টেবিলগুলো Queue-এর সাথে সম্পর্কিত ডেটা persist করার জন্য — Redis অনুপলব্ধ/রিস্টার্ট হলেও
    // ইতিহাস হারিয়ে যায় না, এবং অ্যাডমিন প্যানেল Postgres থেকে সরাসরি রিপোর্ট বানাতে পারে।

    // Activity Log — সাধারণ ইউজার/সিস্টেম অ্যাক্টিভিটি (লগইন, বেট, প্রোফাইল আপডেট ইত্যাদি)
    await pool.query(`
      CREATE TABLE IF NOT EXISTS activity_logs (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
        username TEXT,
        action_type VARCHAR(50) NOT NULL,
        details TEXT,
        ip_address TEXT,
        user_agent TEXT,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_activity_logs_user ON activity_logs(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_activity_logs_created ON activity_logs(created_at DESC);`);

    // API Log — প্রতিটা API রিকোয়েস্টের মেথড/পাথ/স্ট্যাটাস/রেসপন্স টাইম
    await pool.query(`
      CREATE TABLE IF NOT EXISTS api_logs (
        id SERIAL PRIMARY KEY,
        method VARCHAR(10),
        path TEXT,
        status_code INTEGER,
        response_time_ms INTEGER,
        user_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
        ip_address TEXT,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_api_logs_created ON api_logs(created_at DESC);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_api_logs_status ON api_logs(status_code);`);

    // Fraud Scan Log — heuristic fraud detection স্ক্যানের ফলাফল
    await pool.query(`
      CREATE TABLE IF NOT EXISTS fraud_scan_logs (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
        risk_score INTEGER DEFAULT 0,
        risk_level VARCHAR(10) DEFAULT 'low',
        flags JSONB DEFAULT '[]',
        triggered_by VARCHAR(30) DEFAULT 'system',
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_fraud_logs_user ON fraud_scan_logs(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_fraud_logs_risk ON fraud_scan_logs(risk_level);`);

    // Dead Letter Queue — সব রিট্রাই শেষ হয়ে যাওয়া ব্যর্থ জব স্থায়ীভাবে সেভ থাকে এখানে
    await pool.query(`
      CREATE TABLE IF NOT EXISTS queue_dead_letter (
        id SERIAL PRIMARY KEY,
        queue_name VARCHAR(50) NOT NULL,
        job_id TEXT NOT NULL,
        job_name TEXT,
        job_data JSONB,
        failed_reason TEXT,
        attempts_made INTEGER DEFAULT 0,
        stacktrace TEXT,
        status VARCHAR(20) DEFAULT 'dead',
        retried_at TIMESTAMP,
        created_at TIMESTAMP DEFAULT NOW(),
        UNIQUE(queue_name, job_id)
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_dead_letter_queue ON queue_dead_letter(queue_name);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_dead_letter_status ON queue_dead_letter(status);`);

    // ==================== Announcement / Broadcast সিস্টেম ====================
    await pool.query(`
      CREATE TABLE IF NOT EXISTS announcements (
        id SERIAL PRIMARY KEY,
        type VARCHAR(20) NOT NULL DEFAULT 'banner',
        title_bn TEXT, title_en TEXT,
        message_bn TEXT NOT NULL, message_en TEXT,
        target_type VARCHAR(20) NOT NULL DEFAULT 'all',
        target_role VARCHAR(20),
        target_user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
        active BOOLEAN DEFAULT true,
        starts_at TIMESTAMP DEFAULT NOW(),
        expires_at TIMESTAMP,
        created_by INTEGER,
        created_by_username TEXT,
        created_at TIMESTAMP DEFAULT NOW(),
        updated_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_announcements_active ON announcements(active, starts_at, expires_at);`);
    await pool.query(`
      CREATE TABLE IF NOT EXISTS announcement_dismissals (
        id SERIAL PRIMARY KEY,
        announcement_id INTEGER REFERENCES announcements(id) ON DELETE CASCADE,
        user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
        dismissed_at TIMESTAMP DEFAULT NOW(),
        UNIQUE(announcement_id, user_id)
      );
    `);

    // ==================== অ্যাডমিন-নিয়ন্ত্রিত হোমপেজ পপআপ ====================
    // আগে ৪টা ছবি/টেক্সট কোডে হার্ডকোড ছিল। এখন ছবি, সময়, ফ্রেম সবই অ্যাডমিন প্যানেল (/admin/popups) থেকে।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS promo_popup_settings (
        id INTEGER PRIMARY KEY DEFAULT 1 CHECK (id = 1),
        settings JSONB NOT NULL DEFAULT '{}'::jsonb,
        updated_at TIMESTAMP DEFAULT NOW()
      );
    `);
    // অ্যাপ বসানো ইউজার ও অ্যাপ নামানোর একবারের বোনাস (services/appInstall.js)
    await pool.query(`
      CREATE TABLE IF NOT EXISTS app_installs (
        user_id INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
        platform VARCHAR(10) NOT NULL,
        bonus NUMERIC(14,2) NOT NULL DEFAULT 0,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
      );
    `);
    await pool.query(`INSERT INTO promo_popup_settings (id, settings) VALUES (1, '{}'::jsonb) ON CONFLICT (id) DO NOTHING;`);
    await pool.query(`
      CREATE TABLE IF NOT EXISTS promo_popup_slides (
        id SERIAL PRIMARY KEY,
        image_url TEXT NOT NULL,
        title_bn TEXT, title_en TEXT,
        text_bn TEXT, text_en TEXT,
        link_url TEXT,
        duration_seconds INTEGER,
        sort_order INTEGER NOT NULL DEFAULT 0,
        active BOOLEAN NOT NULL DEFAULT true,
        starts_at TIMESTAMP,
        expires_at TIMESTAMP,
        created_at TIMESTAMP DEFAULT NOW(),
        updated_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_promo_popup_slides_order ON promo_popup_slides(active, sort_order);`);
    // টেবিল ফাঁকা থাকলে আগের ৪টা ডিফল্ট স্লাইড বসানো — যাতে ডিপ্লয়ের পর পপআপ আগের মতোই চলে
    {
      const cnt = await pool.query('SELECT COUNT(*)::int AS c FROM promo_popup_slides');
      if (cnt.rows[0].c === 0) {
        const seed = [{"img": "/images/popups/popup_01_500cr_mystery.png", "t": "রহস্যময় পুরস্কার — ৫০০ কোটি টাকা!", "x": "প্রতি মাসের ২০ তারিখ — ৫০০ কোটি টাকার ফ্রি এক্সক্লুসিভ পুরস্কার, পরবর্তী সৌভাগ্যবান ব্যক্তি হতে পারেন আপনি।"}, {"img": "/images/popups/popup_02_800cr_member_day.png", "t": "সদস্য উদযাপন দিবস", "x": "প্রতি মাসের ১০ তারিখ — ৮০০ কোটি টাকার নগদ পুরস্কার, যত বেশি বাজি তত বেশি ভাগ্যবান।"}, {"img": "/images/popups/popup_03_first_deposit_100pct.png", "t": "প্রথম ডিপোজিটে ১০০% বোনাস", "x": ""}, {"img": "/images/popups/popup_04_invite_500taka.png", "t": "বন্ধুকে আমন্ত্রণ জানান, পান ৫০০ টাকা", "x": "প্রতিটি বন্ধুর প্রথম ডিপোজিটে আপনি পাবেন ৫০০ টাকা বোনাস, এজেন্ট কমিশন সর্বোচ্চ ১.০% পর্যন্ত।"}];
        for (let i = 0; i < seed.length; i++) {
          await pool.query(
            'INSERT INTO promo_popup_slides (image_url, title_bn, text_bn, sort_order) VALUES ($1, $2, $3, $4)',
            [seed[i].img, seed[i].t, seed[i].x, i + 1]
          );
        }
      }
    }

    // পপআপের ছবি নতুন করে কাটা হয়েছে; নতুন নাম, কারণ ব্রাউজার পুরনো নামের ছবি ৩০ দিন মনে রাখে
    await pool.query(`UPDATE promo_popup_slides SET image_url = REPLACE(image_url, '_modal.', '.')
      WHERE image_url ~ '^/images/popups/popup_0[1-4]_[a-z0-9_]+_modal[.](png|webp)$'`);
    // প্রথম ডিপোজিটের পপআপ: ৫০% নয়, ১০০%
    await pool.query(`UPDATE promo_popup_slides SET image_url = '/images/popups/popup_03_first_deposit_100pct.png', title_bn = 'প্রথম ডিপোজিটে ১০০% বোনাস', text_bn = ''
      WHERE image_url ~ '^/images/popups/popup_03_first_deposit_50pct[.](png|webp)$'`);

    console.log("✅ All tables migration completed successfully");

    await pool.query(`ALTER TABLE login_logs ADD COLUMN IF NOT EXISTS device_signature VARCHAR(64)`);
    await pool.query(`ALTER TABLE login_logs ADD COLUMN IF NOT EXISTS is_new_device BOOLEAN DEFAULT FALSE`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_login_signature ON login_logs(user_id, device_signature);`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS device_sessions (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
        sid VARCHAR(255) UNIQUE NOT NULL,
        device_signature VARCHAR(64),
        device_name VARCHAR(100),
        browser VARCHAR(50),
        os VARCHAR(50),
        device_type VARCHAR(20),
        ip VARCHAR(45),
        user_agent TEXT,
        is_new_device BOOLEAN DEFAULT FALSE,
        created_at TIMESTAMP DEFAULT NOW(),
        last_activity TIMESTAMP DEFAULT NOW(),
        revoked_at TIMESTAMP
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_device_sessions_user ON device_sessions(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_device_sessions_active ON device_sessions(user_id, revoked_at);`);

    await pool.query(`ALTER TABLE login_logs ADD COLUMN IF NOT EXISTS location VARCHAR(120)`);
    await pool.query(`ALTER TABLE device_sessions ADD COLUMN IF NOT EXISTS location VARCHAR(120)`);

    // ==================== Trusted Devices Management ====================
    // is_trusted/trusted_at — ইউজার নিজে কোনো ডিভাইসকে "Trusted" মার্ক করলে সেট হয়;
    // device_label — ইউজারের নিজের দেওয়া নাম (রিনেম), সেট থাকলে অটো-ডিটেক্টেড device_name-এর
    // বদলে এটাই দেখানো হয়, যাতে অটো-ডিটেকশন লজিক/কলাম অপরিবর্তিত থাকে (backward compatible)
    await pool.query(`
      ALTER TABLE device_sessions
      ADD COLUMN IF NOT EXISTS is_trusted BOOLEAN DEFAULT false,
      ADD COLUMN IF NOT EXISTS trusted_at TIMESTAMP,
      ADD COLUMN IF NOT EXISTS device_label VARCHAR(100);
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_device_sessions_trusted ON device_sessions(user_id, is_trusted);`);

    console.log("✅ Device tracking tables ready");

    await pool.query(`
      CREATE TABLE IF NOT EXISTS job_queue (
        id SERIAL PRIMARY KEY,
        type VARCHAR(50) NOT NULL,
        payload JSONB NOT NULL DEFAULT '{}',
        status VARCHAR(20) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','processing','completed','failed')),
        attempts INTEGER NOT NULL DEFAULT 0,
        max_attempts INTEGER NOT NULL DEFAULT 3,
        last_error TEXT,
        available_at TIMESTAMP NOT NULL DEFAULT NOW(),
        created_at TIMESTAMP NOT NULL DEFAULT NOW(),
        started_at TIMESTAMP,
        completed_at TIMESTAMP
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_job_queue_poll ON job_queue(status, available_at);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_job_queue_type ON job_queue(type);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_job_queue_created ON job_queue(created_at);`);
    // Add missing duration_ms column if not present
    await pool.query(`ALTER TABLE job_queue ADD COLUMN IF NOT EXISTS duration_ms INTEGER;`);
    // services/queue.js প্রতিটা জব ধরার সময় lease টোকেন হিসেবে worker_id লেখে
    // (`UPDATE job_queue SET status='processing', worker_id = $2 ...`) এবং stalled
    // রিকভারিতে worker_id = NULL করে। কলামটা কোথাও তৈরি হতো না, তাই প্রতিটা claim
    // কোয়েরি `column "worker_id" does not exist` দিয়ে ব্যর্থ হতো — অর্থাৎ ওয়ার্কার
    // একটাও জব প্রক্রিয়া করতে পারত না।
    await pool.query(`ALTER TABLE job_queue ADD COLUMN IF NOT EXISTS worker_id VARCHAR(120);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_job_queue_worker ON job_queue(worker_id);`);

    // ==================== Dead Letter Queue (services/queue.js) ====================
    // max_attempts শেষ হয়ে স্থায়ীভাবে ব্যর্থ হওয়া জব এখানে আর্কাইভ হয়, যাতে পরে
    // পরীক্ষা করে requeue বা purge করা যায়। এই টেবিলটা আগে কোথাও তৈরি করা হতো না,
    // ফলে (ক) প্রতিটা স্থায়ীভাবে ব্যর্থ জবের পেলোড হারিয়ে যেত এবং (খ) getQueueStats()
    // এর COUNT কোয়েরি ব্যর্থ হয়ে queue-এর সব Prometheus মেট্রিক আপডেট বন্ধ হয়ে যেত।
    // কলামগুলো services/queue.js এর moveToDeadLetter/getDeadLetterJobs/requeueDeadLetter/
    // purgeAllDeadLetter কোয়েরির সাথে হুবহু মিলিয়ে রাখা হয়েছে।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS dead_letter_jobs (
        id SERIAL PRIMARY KEY,
        original_job_id INTEGER,
        type VARCHAR(50) NOT NULL,
        payload JSONB NOT NULL DEFAULT '{}',
        attempts INTEGER NOT NULL DEFAULT 0,
        max_attempts INTEGER NOT NULL DEFAULT 3,
        last_error TEXT,
        job_created_at TIMESTAMP,
        dead_lettered_at TIMESTAMP NOT NULL DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_dead_letter_jobs_type ON dead_letter_jobs(type);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_dead_letter_jobs_at ON dead_letter_jobs(dead_lettered_at);`);

    console.log("✅ Job queue table ready");

    // ==================== Accumulator (multi-selection বাজি) ====================
    // services/accumulator.js ও routes/accumulator.js (app.js-এ /accumulator পাথে মাউন্ট করা)
    // এই দুইটা টেবিলে INSERT/SELECT/UPDATE করে, কিন্তু কোথাও টেবিল তৈরি করা হতো না —
    // ফলে অ্যাকুমুলেটর ফিচারের প্রতিটা কোয়েরি "relation does not exist" এরর দিত।
    // কলামগুলো ওই ফাইলের কোয়েরির সাথে হুবহু মিলিয়ে রাখা হয়েছে।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS accumulators (
        id SERIAL PRIMARY KEY,
        user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        stake NUMERIC(14,2) NOT NULL,
        total_odd NUMERIC(12,4) NOT NULL,
        boost_percent NUMERIC(6,2) DEFAULT 0,
        potential_win NUMERIC(14,2) NOT NULL,
        selection_count INTEGER NOT NULL DEFAULT 0,
        status VARCHAR(20) NOT NULL DEFAULT 'pending',
        settled_at TIMESTAMP,
        created_at TIMESTAMP NOT NULL DEFAULT NOW()
      );
    `);
    await pool.query(`
      CREATE TABLE IF NOT EXISTS accumulator_selections (
        id SERIAL PRIMARY KEY,
        acca_id INTEGER NOT NULL REFERENCES accumulators(id) ON DELETE CASCADE,
        match_id INTEGER,
        market_id INTEGER,
        market_name VARCHAR(120),
        runner VARCHAR(120),
        odd NUMERIC(12,4) NOT NULL,
        status VARCHAR(20) NOT NULL DEFAULT 'pending',
        created_at TIMESTAMP NOT NULL DEFAULT NOW()
      );
    `);
    await pool.query(`ALTER TABLE accumulators ADD COLUMN IF NOT EXISTS client_ref VARCHAR(64)`);
    await pool.query(`CREATE UNIQUE INDEX IF NOT EXISTS uq_accumulators_user_client_ref ON accumulators(user_id, client_ref) WHERE client_ref IS NOT NULL`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_accumulators_user ON accumulators(user_id, created_at DESC);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_acca_sel_acca ON accumulator_selections(acca_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_acca_sel_market ON accumulator_selections(market_id, status);`);

    console.log("✅ Accumulator tables ready");

    // ==================== Web Push সাবস্ক্রিপশন ====================
    // services/push.js (queues/processors/notification.js থেকে ব্যবহৃত) এই টেবিলে
    // INSERT ... ON CONFLICT (endpoint) করে, তাই endpoint-এ UNIQUE থাকা আবশ্যক।
    // টেবিলটা আগে কোথাও তৈরি হতো না, ফলে সব পুশ-সাবস্ক্রিপশন অপারেশন ব্যর্থ হতো।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS push_subscriptions (
        id SERIAL PRIMARY KEY,
        user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        endpoint TEXT NOT NULL UNIQUE,
        p256dh TEXT NOT NULL,
        auth TEXT NOT NULL,
        created_at TIMESTAMP NOT NULL DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_push_subs_user ON push_subscriptions(user_id);`);

    console.log("✅ Push subscription table ready");

    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS password_changed_at TIMESTAMP;`);
    // বাধ্যতামূলক পাসওয়ার্ড রিসেট ফ্ল্যাগ (scripts/cleanupBankCardHolderName.js বসায়; পাসওয়ার্ড বদলালে মুছে যায়)।
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS must_reset_password BOOLEAN NOT NULL DEFAULT false;`);
    // কিউ পার্শ্ব-প্রতিক্রিয়া ঠিক একবার (services/effectOnce.js)
    await pool.query(`CREATE TABLE IF NOT EXISTS effect_log (
      ref TEXT NOT NULL, step TEXT NOT NULL, created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), PRIMARY KEY (ref, step))`);
    // শুধু Google দিয়ে তৈরি অ্যাকাউন্টের পাসওয়ার্ড র‍্যান্ডম, ইউজার জানে না → উইথড্রে পাসওয়ার্ড-ধাপ বাদ, PIN বাধ্যতামূলক।
    // ইউজার নিজে পাসওয়ার্ড সেট/রিসেট করলে false হয়।
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS password_unusable BOOLEAN NOT NULL DEFAULT false;`);

    // routes/coins.js-এর POST /coins/daily-bonus এই কলামটা SET ও WHERE দুই জায়গাতেই ব্যবহার করে
    // ("দিনে একবার" গার্ড হিসেবে), কিন্তু কলামটা কোথাও তৈরি করা হতো না — ফলে ডেইলি বোনাস
    // ক্লেইম করতে গেলেই "column last_bonus_date does not exist" এরর হতো।
    // ADD COLUMN IF NOT EXISTS — বিদ্যমান ডেটা অপরিবর্তিত থাকে (নতুন কলাম NULL)।
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS last_bonus_date TIMESTAMP;`);

    console.log("✅ Security Center columns ready");

    await pool.query(`
      CREATE TABLE IF NOT EXISTS failed_login_attempts (
        id SERIAL PRIMARY KEY,
        identifier TEXT,
        user_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
        ip VARCHAR(45),
        user_agent TEXT,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_failed_login_user ON failed_login_attempts(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_failed_login_ip ON failed_login_attempts(ip);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_failed_login_created ON failed_login_attempts(created_at);`);

    console.log("✅ Fraud detection tables ready");

    await pool.query(`ALTER TABLE login_logs ADD COLUMN IF NOT EXISTS is_vpn BOOLEAN DEFAULT FALSE`);
    await pool.query(`ALTER TABLE login_logs ADD COLUMN IF NOT EXISTS is_proxy BOOLEAN DEFAULT FALSE`);
    await pool.query(`ALTER TABLE login_logs ADD COLUMN IF NOT EXISTS is_tor BOOLEAN DEFAULT FALSE`);
    await pool.query(`ALTER TABLE login_logs ADD COLUMN IF NOT EXISTS is_hosting BOOLEAN DEFAULT FALSE`);
    await pool.query(`ALTER TABLE login_logs ADD COLUMN IF NOT EXISTS ip_risk_score INTEGER DEFAULT 0`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS step_up_verifications (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
        code VARCHAR(10) NOT NULL,
        purpose VARCHAR(30) NOT NULL DEFAULT 'vpn_login',
        ip VARCHAR(45),
        attempts INTEGER NOT NULL DEFAULT 0,
        verified_at TIMESTAMP,
        expires_at TIMESTAMP NOT NULL,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_step_up_user ON step_up_verifications(user_id);`);

    console.log("✅ VPN & Proxy Detection tables ready");

    await pool.query(`
      CREATE TABLE IF NOT EXISTS bot_activity_logs (
        id SERIAL PRIMARY KEY,
        ip VARCHAR(45),
        user_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
        endpoint VARCHAR(60),
        signal_types TEXT[] NOT NULL DEFAULT '{}',
        risk_level VARCHAR(10) NOT NULL CHECK (risk_level IN ('low','medium','high')),
        reason TEXT NOT NULL,
        user_agent TEXT,
        blocked BOOLEAN NOT NULL DEFAULT FALSE,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bot_logs_ip ON bot_activity_logs(ip);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bot_logs_risk ON bot_activity_logs(risk_level);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bot_logs_created ON bot_activity_logs(created_at);`);
    // Request Fingerprinting — একই ব্রাউজার/হেডার-প্রোফাইল একাধিক IP থেকে এলে ধরার জন্য
    await pool.query(`ALTER TABLE bot_activity_logs ADD COLUMN IF NOT EXISTS fingerprint VARCHAR(32);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bot_logs_fingerprint ON bot_activity_logs(fingerprint);`);

    console.log("✅ Bot Detection tables ready");

    await pool.query(`
      CREATE TABLE IF NOT EXISTS duplicate_account_flags (
        id SERIAL PRIMARY KEY,
        user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
        matched_user_ids INTEGER[] NOT NULL DEFAULT '{}',
        match_types TEXT[] NOT NULL DEFAULT '{}',
        risk_score INTEGER NOT NULL DEFAULT 0,
        reason TEXT NOT NULL,
        details JSONB,
        status VARCHAR(20) NOT NULL DEFAULT 'open' CHECK (status IN ('open','reviewed','dismissed')),
        reviewed_by INTEGER REFERENCES users(id),
        reviewed_at TIMESTAMP,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_dup_flags_user ON duplicate_account_flags(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_dup_flags_score ON duplicate_account_flags(risk_score);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_dup_flags_status ON duplicate_account_flags(status);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_dup_flags_created ON duplicate_account_flags(created_at);`);

    console.log("✅ Duplicate Account Detection tables ready");

    // ==================== API KEY MANAGEMENT ====================
    await pool.query(`
      CREATE TABLE IF NOT EXISTS api_keys (
        id SERIAL PRIMARY KEY,
        key_hash TEXT UNIQUE NOT NULL,
        name VARCHAR(100) NOT NULL,
        description TEXT,
        scopes TEXT[] DEFAULT '{}',
        enabled BOOLEAN DEFAULT true,
        expires_at TIMESTAMP,
        last_used TIMESTAMP,
        created_by INTEGER REFERENCES users(id),
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_api_keys_enabled ON api_keys(enabled);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_api_keys_expires ON api_keys(expires_at);`);

    // ==================== API USAGE LOGS & ANALYTICS ====================
    await pool.query(`
      CREATE TABLE IF NOT EXISTS api_usage_logs (
        id SERIAL PRIMARY KEY,
        api_key_id INTEGER REFERENCES api_keys(id) ON DELETE SET NULL,
        user_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
        ip VARCHAR(45),
        endpoint TEXT NOT NULL,
        method VARCHAR(10) NOT NULL,
        status_code INTEGER,
        response_time_ms INTEGER,
        user_agent TEXT,
        created_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_api_usage_key ON api_usage_logs(api_key_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_api_usage_user ON api_usage_logs(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_api_usage_endpoint ON api_usage_logs(endpoint);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_api_usage_created ON api_usage_logs(created_at);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_api_usage_status ON api_usage_logs(status_code);`);

    console.log("✅ API Keys and API Usage Logs tables ready");

    // ==================== Fraud Detection Engine — numeric Risk Score (Feature: Fraud Monitoring Dashboard) ====================
    // বিদ্যমান risk_level (low/medium/high) এর পাশাপাশি একটা numeric 0-100 স্কোর যোগ করা হচ্ছে,
    // পুরনো রো-গুলোর জন্য 0 ডিফল্ট (backward compatible, কিছু ভাঙে না)।
    await pool.query(`ALTER TABLE fraud_flags ADD COLUMN IF NOT EXISTS risk_score INTEGER NOT NULL DEFAULT 0`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_fraud_flags_score ON fraud_flags(risk_score);`);

    console.log("✅ Fraud Detection risk_score column ready");

    // ==================== Bot Detection — IP Block/Whitelist ====================
    await pool.query(`
      CREATE TABLE IF NOT EXISTS ip_rules (
        id SERIAL PRIMARY KEY,
        ip TEXT NOT NULL UNIQUE,
        type TEXT NOT NULL CHECK (type IN ('block', 'whitelist')),
        reason TEXT,
        created_by TEXT,
        created_at TIMESTAMPTZ DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_ip_rules_ip ON ip_rules(ip);`);

    console.log("✅ IP Block/Whitelist table ready");

    // ==================== Cron / Scheduler System (Production-Ready) ====================
    await pool.query(`
      CREATE TABLE IF NOT EXISTS cron_jobs (
        key TEXT PRIMARY KEY,
        label TEXT NOT NULL,
        description TEXT,
        interval_ms BIGINT NOT NULL,
        enabled BOOLEAN NOT NULL DEFAULT true,
        max_retries INTEGER NOT NULL DEFAULT 1,
        last_run_at TIMESTAMPTZ,
        last_finished_at TIMESTAMPTZ,
        last_status TEXT,
        last_message TEXT,
        last_attempts INTEGER,
        next_run_at TIMESTAMPTZ,
        updated_at TIMESTAMPTZ DEFAULT NOW()
      );
    `);
    // পুরনো ইনস্টলেশনে টেবিল আগে থেকে থাকলেও max_retries/last_attempts কলাম যোগ করা হচ্ছে (additive)
    await pool.query(`ALTER TABLE cron_jobs ADD COLUMN IF NOT EXISTS max_retries INTEGER NOT NULL DEFAULT 1;`);
    await pool.query(`ALTER TABLE cron_jobs ADD COLUMN IF NOT EXISTS last_attempts INTEGER;`);

    await pool.query(`
      CREATE TABLE IF NOT EXISTS cron_job_logs (
        id SERIAL PRIMARY KEY,
        job_key TEXT NOT NULL,
        started_at TIMESTAMPTZ NOT NULL,
        finished_at TIMESTAMPTZ,
        duration_ms INTEGER,
        status TEXT NOT NULL,
        attempts INTEGER NOT NULL DEFAULT 1,
        message TEXT,
        triggered_by TEXT DEFAULT 'schedule'
      );
    `);
    await pool.query(`ALTER TABLE cron_job_logs ADD COLUMN IF NOT EXISTS attempts INTEGER NOT NULL DEFAULT 1;`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_cron_job_logs_key ON cron_job_logs(job_key, started_at DESC);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_cron_job_logs_status ON cron_job_logs(status);`);

    console.log("✅ Cron/Scheduler tables ready");

    // ==================== Backup & Restore System ====================
    await pool.query(`
      CREATE TABLE IF NOT EXISTS backup_history (
        id SERIAL PRIMARY KEY,
        type TEXT NOT NULL CHECK (type IN ('database', 'uploads', 'config')),
        filename TEXT NOT NULL,
        size_bytes BIGINT DEFAULT 0,
        encrypted BOOLEAN NOT NULL DEFAULT FALSE,
        compressed BOOLEAN NOT NULL DEFAULT TRUE,
        checksum TEXT,
        status TEXT NOT NULL DEFAULT 'completed' CHECK (status IN ('completed', 'failed')),
        error_message TEXT,
        source TEXT NOT NULL DEFAULT 'manual' CHECK (source IN ('manual', 'scheduled')),
        created_by_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
        created_by_username TEXT,
        restored_at TIMESTAMPTZ,
        created_at TIMESTAMPTZ DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_backup_history_type ON backup_history(type);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_backup_history_created ON backup_history(created_at DESC);`);

    console.log("✅ Backup & Restore System table ready");

    // ==================== Advanced Audit Log System ====================
    // বিদ্যমান admin_logs টেবিলের পাশাপাশি (সেটা অপরিবর্তিত থাকছে, backward compatible) —
    // এই টেবিলে ইউজার/অ্যাডমিন/সিস্টেম তিন ধরনের actor-এর সব গুরুত্বপূর্ণ action সমৃদ্ধ মেটাডেটাসহ (IP,
    // ডিভাইস, ব্রাউজার, লোকেশন, রিকোয়েস্ট ID, ঝুঁকির মাত্রা) সংরক্ষিত হয়।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS audit_logs (
        id BIGSERIAL PRIMARY KEY,
        actor_type VARCHAR(10) NOT NULL DEFAULT 'system' CHECK (actor_type IN ('user', 'admin', 'system')),
        actor_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
        actor_username VARCHAR(100),
        action VARCHAR(100) NOT NULL,
        category VARCHAR(30) NOT NULL DEFAULT 'other' CHECK (category IN (
          'auth', 'financial', 'settings', 'role', 'security', 'maintenance',
          'backup', 'restore', 'cron', 'queue', 'cache', 'api', 'other'
        )),
        status VARCHAR(10) NOT NULL DEFAULT 'success' CHECK (status IN ('success', 'failure')),
        risk_level VARCHAR(10) NOT NULL DEFAULT 'low' CHECK (risk_level IN ('low', 'medium', 'high', 'critical')),
        details JSONB DEFAULT '{}',
        ip_address VARCHAR(45),
        device_name VARCHAR(150),
        browser VARCHAR(50),
        os VARCHAR(50),
        location VARCHAR(150),
        request_id VARCHAR(64),
        created_at TIMESTAMPTZ DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_audit_logs_actor ON audit_logs(actor_type, actor_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_audit_logs_category ON audit_logs(category);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_audit_logs_action ON audit_logs(action);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_audit_logs_risk ON audit_logs(risk_level);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_audit_logs_status ON audit_logs(status);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_audit_logs_created ON audit_logs(created_at DESC);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_audit_logs_request_id ON audit_logs(request_id);`);

    console.log("✅ Advanced Audit Log System table ready");

    // ==================== Feature Flags & Configuration Management ====================
    await pool.query(`
      CREATE TABLE IF NOT EXISTS feature_flags (
        id SERIAL PRIMARY KEY,
        key TEXT NOT NULL UNIQUE,
        label TEXT NOT NULL,
        category TEXT NOT NULL CHECK (category IN ('feature', 'maintenance', 'beta', 'security', 'api')),
        enabled BOOLEAN NOT NULL DEFAULT FALSE,
        description TEXT,
        updated_by_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
        updated_by_username TEXT,
        created_at TIMESTAMPTZ DEFAULT NOW(),
        updated_at TIMESTAMPTZ DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_feature_flags_category ON feature_flags(category);`);

    // মূল টেবিলের CHECK কনস্ট্রেইন্ট শুধু feature/maintenance/beta/security/api
    // অনুমোদন করত। কেন্দ্রীয় Feature Management-এর জন্য বাস্তব প্রোডাক্ট গ্রুপ
    // (gaming/sports/wallet/rewards/communication) দরকার, তাই কনস্ট্রেইন্টটা
    // প্রসারিত করা হচ্ছে। পুরনো পাঁচটা মান রাখা হয়েছে — ইতিমধ্যে DB-তে থাকা
    // ফ্ল্যাগগুলো (beta_new_dashboard ইত্যাদি) যেন অবৈধ হয়ে না যায়।
    await pool.query(`ALTER TABLE feature_flags DROP CONSTRAINT IF EXISTS feature_flags_category_check;`);
    await pool.query(`
      ALTER TABLE feature_flags ADD CONSTRAINT feature_flags_category_check
      CHECK (category IN ('feature','maintenance','beta','security','api',
                          'gaming','sports','wallet','rewards','communication'));
    `);

    await pool.query(`
      INSERT INTO feature_flags (key, label, category, enabled, description) VALUES
      ('beta_new_dashboard', 'New Dashboard UI', 'beta', false, 'নতুন ড্যাশবোর্ড ডিজাইন (টেস্টিং)'),
      ('security_force_2fa_admin', 'Force 2FA for Admins', 'security', false, 'সব অ্যাডমিনের জন্য 2FA বাধ্যতামূলক করবে'),
      ('api_public_stats', 'Public Stats API', 'api', true, 'পাবলিক /api/stats এন্ডপয়েন্ট চালু/বন্ধ')
      ON CONFLICT (key) DO NOTHING;
    `);

    // ==================== ইউজার-ফেসিং ফিচার ফ্ল্যাগ (কেন্দ্রীয় রেজিস্ট্রি) ====================
    // services/featureRegistry.js-ই একমাত্র সত্যের উৎস — এখানে হাতে করে key
    // লেখা হয় না, রেজিস্ট্রি থেকেই seed হয়। ফলে রেজিস্ট্রিতে নতুন ফিচার যোগ
    // করলে পরের ডিপ্লয়ে সেটা আপনাআপনি seed হবে।
    //
    // ON CONFLICT DO NOTHING — অ্যাডমিন যে ফিচার ইতিমধ্যে বন্ধ করেছেন,
    // মাইগ্রেশন সেটা আবার চালু করে দেবে না।
    {
      const featureRegistry = require('./services/featureRegistry');
      for (const f of featureRegistry.FEATURES) {
        await pool.query(
          `INSERT INTO feature_flags (key, label, category, enabled, description)
           VALUES ($1,$2,$3,$4,$5) ON CONFLICT (key) DO NOTHING`,
          [f.key, f.label, f.category, f.defaultEnabled !== false, f.description || null]
        );
      }
    }
    // হেল্প সেন্টারের বট সরানো হয়েছে — তার ফ্ল্যাগ ম্যানেজমেন্ট তালিকায় অনাথ হয়ে থাকবে না
    await pool.query(`DELETE FROM feature_flags WHERE key = 'ai_chatbot'`);
    console.log("✅ Feature Flags table ready");

    // ==================== Notification Template Management ====================
    await pool.query(`
      CREATE TABLE IF NOT EXISTS notification_templates (
        id SERIAL PRIMARY KEY,
        template_key TEXT NOT NULL,
        channel TEXT NOT NULL CHECK (channel IN ('email', 'sms', 'in_app')),
        lang TEXT NOT NULL DEFAULT 'bn' CHECK (lang IN ('bn', 'en')),
        name TEXT NOT NULL,
        subject TEXT,
        body TEXT NOT NULL,
        variables JSONB DEFAULT '[]',
        is_active BOOLEAN NOT NULL DEFAULT true,
        created_by_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
        created_by_username TEXT,
        updated_by_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
        updated_by_username TEXT,
        created_at TIMESTAMPTZ DEFAULT NOW(),
        updated_at TIMESTAMPTZ DEFAULT NOW(),
        UNIQUE(template_key, channel, lang)
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_notif_tmpl_key ON notification_templates(template_key);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_notif_tmpl_channel ON notification_templates(channel);`);
    await pool.query(`
      INSERT INTO notification_templates (template_key, channel, lang, name, subject, body, variables) VALUES
      ('otp_verification', 'email', 'bn', 'OTP ভেরিফিকেশন (ইমেইল)', 'BET420 - আপনার OTP কোড', '<div style="font-family:sans-serif;max-width:400px;margin:auto;padding:20px;border:1px solid #eee;border-radius:10px"><h2 style="color:#e53e3e">BET420</h2><p>হ্যালো {{name}},</p><p>আপনার OTP কোড:</p><h1 style="color:#e53e3e;letter-spacing:10px">{{otp}}</h1><p>এই কোড ৫ মিনিটের মধ্যে ব্যবহার করুন।</p></div>', '["name","otp"]'),
      ('otp_verification', 'email', 'en', 'OTP Verification (Email)', 'BET420 - Your OTP Code', '<div style="font-family:sans-serif;max-width:400px;margin:auto;padding:20px;border:1px solid #eee;border-radius:10px"><h2 style="color:#e53e3e">BET420</h2><p>Hello {{name}},</p><p>Your OTP code:</p><h1 style="color:#e53e3e;letter-spacing:10px">{{otp}}</h1><p>This code expires in 5 minutes.</p></div>', '["name","otp"]'),
      ('deposit_success', 'in_app', 'bn', 'ডিপোজিট সফল (ইন-অ্যাপ)', NULL, 'আপনার {{amount}} টাকা ডিপোজিট সফলভাবে সম্পন্ন হয়েছে।', '["amount"]'),
      ('deposit_success', 'in_app', 'en', 'Deposit Successful (In-app)', NULL, 'Your deposit of {{amount}} BDT has been completed successfully.', '["amount"]'),
      ('withdraw_success', 'sms', 'bn', 'উইথড্র সফল (SMS)', NULL, 'প্রিয় {{name}}, আপনার {{amount}} টাকা উইথড্র সফল হয়েছে। - Bet420', '["name","amount"]'),
      ('withdraw_success', 'sms', 'en', 'Withdraw Successful (SMS)', NULL, 'Dear {{name}}, your withdrawal of {{amount}} BDT was successful. - Bet420', '["name","amount"]')
      ON CONFLICT (template_key, channel, lang) DO NOTHING;
    `);
    console.log("✅ Notification Templates table ready");

    // ==================== Role & Permission Management (RBAC) ====================
    await pool.query(`
      CREATE TABLE IF NOT EXISTS roles (
        id SERIAL PRIMARY KEY,
        key TEXT NOT NULL UNIQUE,
        name TEXT NOT NULL,
        description TEXT,
        is_system BOOLEAN NOT NULL DEFAULT false,
        permissions JSONB NOT NULL DEFAULT '{}'::jsonb,
        created_at TIMESTAMPTZ DEFAULT NOW(),
        updated_at TIMESTAMPTZ DEFAULT NOW()
      );
    `);
    // users.role (TEXT: 'admin'/'user') বিদ্যমান সব isAdmin/গেট লজিক অপরিবর্তিত রাখতে স্পর্শ করা হয়নি।
    // role_key নতুন, ঐচ্ছিক, granular permission layer — role_key না থাকলে (NULL) সেই admin-এর
    // কোনো permission নেই (services/rbac.js); পুরনো অ্যাডমিনদের রোল নিচে একবার বসে।
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS role_key TEXT REFERENCES roles(key) ON DELETE SET NULL;`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_users_role_key ON users(role_key);`);

    const ALL_PERMISSIONS_TRUE = {
      dashboard_view: true, users_view: true, users_edit: true, users_ban: true, users_delete: true,
      payments_view: true, payments_approve: true, payments_reject: true,
      kyc_view: true, kyc_approve: true, kyc_reject: true,
      support_view: true, support_reply: true,
      games_manage: true, matches_manage: true, content_manage: true,
      settings_view: true, settings_edit: true,
      roles_manage: true, activity_log_view: true,
      bot_monitoring_manage: true, backups_manage: true, cron_jobs_manage: true, reports_view: true
    };

    const DEFAULT_ROLES = [
      { key: 'super_admin', name: 'Super Admin', description: 'সব পারমিশন — কোনো রেস্ট্রিকশন ওভাররাইড করতে পারে', is_system: true, permissions: ALL_PERMISSIONS_TRUE },
      { key: 'admin', name: 'Admin', description: 'roles_manage বাদে প্রায় সব পারমিশন', is_system: true, permissions: { ...ALL_PERMISSIONS_TRUE, roles_manage: false } },
      { key: 'moderator', name: 'Moderator', description: 'ইউজার/সাপোর্ট/KYC মডারেশন', is_system: true, permissions: {
        dashboard_view: true, users_view: true, users_ban: true, support_view: true, support_reply: true,
        kyc_view: true, kyc_approve: true, kyc_reject: true, activity_log_view: true
      } },
      { key: 'support', name: 'Support', description: 'শুধু সাপোর্ট টিকিট ও ইউজার তথ্য দেখা', is_system: true, permissions: {
        dashboard_view: true, users_view: true, support_view: true, support_reply: true
      } },
      { key: 'finance', name: 'Finance', description: 'ডিপোজিট/উইথড্র অনুমোদন ও রিপোর্ট', is_system: true, permissions: {
        dashboard_view: true, payments_view: true, payments_approve: true, payments_reject: true,
        users_view: true, reports_view: true
      } }
    ];

    for (const role of DEFAULT_ROLES) {
      await pool.query(
        `INSERT INTO roles (key, name, description, is_system, permissions)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (key) DO NOTHING`,
        [role.key, role.name, role.description, role.is_system, JSON.stringify(role.permissions)]
      );
    }

    console.log("✅ RBAC (Role & Permission) tables ready");

    // K10: system_diagnostics_manage (Integration হাতে সাসপেন্ড/রিজিউম) শুধু super_admin রোলে। অন্য কোনো রোলের permissions-এ
    // থাকলে (যেমন ভুলে কাস্টম রোলে বসানো) সরানো হয়; super_admin-এ স্পষ্ট true। idempotent — বারবার চালালে একই ফল।
    // দ্রষ্টব্য: roles ক্যাশ (role:<key>) TTL শেষে বা রিস্টার্টে নতুন মান পায়।
    await pool.query(`
      UPDATE roles SET permissions = permissions - 'system_diagnostics_manage', updated_at = NOW()
      WHERE key <> 'super_admin' AND permissions ? 'system_diagnostics_manage'
    `);
    await pool.query(`
      UPDATE roles SET permissions = jsonb_set(permissions, '{system_diagnostics_manage}', 'true'::jsonb, true)
      WHERE key = 'super_admin' AND COALESCE(permissions->>'system_diagnostics_manage','') <> 'true'
    `);

    // ==================== content_manage (অ্যাডমিন রিডিজাইন) ====================
    // প্রোমোশন/ঘোষণা/খবরের নিজস্ব permission। আগে মেনু এগুলোকে games_manage-এ আর রুট
    // settings_edit-এ রাখত, তাই এই দুইয়ের যেকোনোটা যে রোলে ছিল তাকে content_manage দেওয়া
    // হয় — কারো অ্যাক্সেস হঠাৎ চলে যায় না। শুধু যেখানে key-টা এখনো নেই (`? 'content_manage'`
    // মিথ্যা) সেখানেই বসে, তাই পরে কেউ ইচ্ছা করে বন্ধ (false) করলে আবার চালু হয় না।
    // super_admin সবসময় সব permission পায় (services/rbac.js), তবু স্পষ্ট true রাখা হয়।
    await pool.query(`
      UPDATE roles
         SET permissions = jsonb_set(permissions, '{content_manage}', 'true'::jsonb, true), updated_at = NOW()
       WHERE NOT (permissions ? 'content_manage')
         AND (key = 'super_admin'
              OR permissions->>'games_manage' = 'true'
              OR permissions->>'settings_edit' = 'true')
    `);

    // ==================== Telegram Integration Settings ====================
    // এক-সারির কনফিগ টেবিল (id সবসময় 1)। bot_token_enc-এ টোকেন AES-256-GCM দিয়ে
    // এনক্রিপ্ট করে রাখা হয় (services/telegramConfig.js) — plaintext কখনো লেখা হয় না।
    // সারি না থাকলে services/telegramConfig.js .env-ভিত্তিক আগের আচরণেই চলে,
    // তাই বিদ্যমান ডিপ্লয়মেন্টে কোনো নোটিফিকেশন বন্ধ হয় না।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS telegram_settings (
        id SMALLINT PRIMARY KEY DEFAULT 1,
        enabled BOOLEAN NOT NULL DEFAULT true,
        chat_id TEXT,
        bot_token_enc TEXT,
        categories JSONB NOT NULL DEFAULT '{"deposit":true,"withdraw":true,"support":true,"security":true,"system":true}'::jsonb,
        last_test_at TIMESTAMPTZ,
        last_test_status TEXT,
        last_test_error TEXT,
        last_test_bot TEXT,
        updated_at TIMESTAMPTZ DEFAULT NOW(),
        updated_by INTEGER,
        updated_by_username TEXT,
        CONSTRAINT telegram_settings_single_row CHECK (id = 1)
      );
    `);
    console.log("✅ Telegram Settings table ready");

    // ==================== Referral Contest Payout Tracking ====================
    // মাসিক রেফারেল কনটেস্টের (services/contest.js) টপ ৫ বিজয়ীর প্রাইজ ম্যানুয়ালি
    // (নগদ/মোবাইল ব্যাংকিং ইত্যাদি) দেওয়া হয় — এই টেবিল শুধু কে/কবে/কোন অ্যাডমিন
    // পেমেন্ট মার্ক করেছে তার হিসাব রাখে (routes/adminLeaderboard.js)। username স্ন্যাপশট
    // হিসেবে রাখা হয়, যাতে ইউজার নাম বদলালে/ডিলিট হলেও হিস্ট্রি পড়া যায়।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS referral_contest_payouts (
        id SERIAL PRIMARY KEY,
        contest_month TEXT NOT NULL,
        rank SMALLINT NOT NULL,
        user_id INTEGER REFERENCES users(id) ON DELETE SET NULL,
        username TEXT,
        referrals_count INTEGER NOT NULL DEFAULT 0,
        prize_label TEXT,
        status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'paid')),
        paid_at TIMESTAMPTZ,
        paid_by INTEGER,
        paid_by_username TEXT,
        notes TEXT,
        created_at TIMESTAMPTZ DEFAULT NOW(),
        CONSTRAINT referral_contest_payouts_month_rank UNIQUE (contest_month, rank)
      );
    `);
    console.log("✅ Referral Contest Payout Tracking table ready");

    // ==================== রেফারেল ক্লিক ফানেল (additive) ====================
    // visitor_hash = HMAC-SHA256(সার্ভার সিক্রেট, IP+UA); কাঁচা IP নেই। click_day = Asia/Dhaka দিন।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS referral_clicks (
        id BIGSERIAL PRIMARY KEY,
        referrer_user_id INTEGER NOT NULL REFERENCES users(id),
        visitor_hash CHAR(64) NOT NULL,
        click_day DATE NOT NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        CONSTRAINT referral_clicks_uniq UNIQUE (referrer_user_id, visitor_hash, click_day)
      );
    `);

    // ==================== Referral V2: referral_rewards ====================
    // docs/REFERRAL_V2_DESIGN.md। শুধু additive (IF NOT EXISTS) — পুরোনো referrals /
    // referral_commissions / bonuses অপরিবর্তিত। রোলব্যাক: ওই ডকের "Rollback" অংশ।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS referral_rewards (
        id BIGSERIAL PRIMARY KEY,
        referred_user_id INTEGER NOT NULL REFERENCES users(id),
        referrer_id INTEGER NOT NULL REFERENCES users(id),
        status VARCHAR(20) NOT NULL,
        tier SMALLINT,
        amount NUMERIC(12,2) NOT NULL DEFAULT 0,
        qualifying_deposit_id INTEGER REFERENCES payment_requests(id),
        review_reason TEXT,
        evidence JSONB,
        reviewed_by INTEGER REFERENCES users(id),
        reviewed_at TIMESTAMPTZ,
        paid_at TIMESTAMPTZ,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        CONSTRAINT referral_rewards_referred_uniq UNIQUE (referred_user_id),
        CONSTRAINT referral_rewards_status_chk CHECK (status IN
          ('pending_review','paid','rejected','reversed','legacy_paid','retry_pending'))
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_referral_rewards_referrer_status ON referral_rewards(referrer_id, status);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_referral_rewards_status ON referral_rewards(status);`);
    // অ্যাডমিন রিভিউয়ের মন্তব্য/কারণ (reject-এ বাধ্যতামূলক) — আলাদা nullable কলাম, review_reason (হোল্ডের কারণ) অক্ষত।
    await pool.query(`ALTER TABLE referral_rewards ADD COLUMN IF NOT EXISTS review_note TEXT;`);
    await pool.query(`
      CREATE TABLE IF NOT EXISTS referral_reward_adjustments (
        id BIGSERIAL PRIMARY KEY,
        reward_id BIGINT NOT NULL REFERENCES referral_rewards(id),
        kind VARCHAR(20) NOT NULL,
        amount NUMERIC(12,2) NOT NULL DEFAULT 0,
        note TEXT,
        created_by INTEGER REFERENCES users(id),
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_referral_reward_adj_reward ON referral_reward_adjustments(reward_id);`);

    // ==================== ডিপোজিট রিভার্সাল (অ্যাডমিন-হাতে, deposit_reverse) ====================
    // শুধু নতুন টেবিল — বিদ্যমান ডেটা/কলাম অপরিবর্তিত। deposit_id UNIQUE = একটি ডিপোজিট জীবনে একবারই রিভার্স।
    // due_amount > 0 মানে ব্যালেন্স কম থাকায় যা কাটা যায়নি (বকেয়া) — ব্যালেন্স কখনো ঋণাত্মক হয় না।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS deposit_reversals (
        id BIGSERIAL PRIMARY KEY,
        deposit_id INTEGER NOT NULL REFERENCES payment_requests(id),
        user_id INTEGER NOT NULL REFERENCES users(id),
        admin_id INTEGER REFERENCES users(id),
        reason TEXT NOT NULL,
        deposit_amount NUMERIC(14,2) NOT NULL,
        deducted_deposit NUMERIC(14,2) NOT NULL DEFAULT 0,
        deducted_bonus NUMERIC(14,2) NOT NULL DEFAULT 0,
        due_amount NUMERIC(14,2) NOT NULL DEFAULT 0,
        due_status VARCHAR(20) NOT NULL DEFAULT 'none',
        balance_before NUMERIC(14,2),
        balance_after NUMERIC(14,2),
        old_status VARCHAR(20) NOT NULL,
        new_status VARCHAR(20) NOT NULL DEFAULT 'reversed',
        cancelled_bonus_ids JSONB,
        cancelled_free_bet_ids JSONB,
        referral_payouts JSONB,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        CONSTRAINT deposit_reversals_deposit_uniq UNIQUE (deposit_id),
        CONSTRAINT deposit_reversals_due_status_chk CHECK (due_status IN ('none','open','settled'))
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_deposit_reversals_user ON deposit_reversals(user_id);`);
    // বোনাস ↔ ডিপোজিট সরাসরি যোগ (নতুন nullable কলাম; পুরোনো সারি NULL — রিভার্সালে বর্ণনা/সময় মিলে ফলব্যাক)।
    await pool.query(`ALTER TABLE bonuses ADD COLUMN IF NOT EXISTS deposit_id INTEGER REFERENCES payment_requests(id) ON DELETE SET NULL;`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bonuses_deposit_id ON bonuses(deposit_id) WHERE deposit_id IS NOT NULL;`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_deposit_reversals_due ON deposit_reversals(due_status) WHERE due_status = 'open';`);

    // কনফিগ (বিদ্যমান site_settings কাঠামো); বিদ্যমান মান অ্যাডমিনের — ON CONFLICT DO NOTHING।
    // referral_tiers: আগের paid রেফারেল সংখ্যা অনুযায়ী (max = ওই টিয়ারের সর্বোচ্চ ক্রমিক, null = অসীম)।
    await pool.query(`
      INSERT INTO site_settings (key, value) VALUES
      ('referral_min_deposit', '500'),
      ('referral_tiers', '[{"max":1,"amount":100},{"max":5,"amount":200},{"max":15,"amount":400},{"max":50,"amount":800},{"max":null,"amount":1500}]')
      ON CONFLICT (key) DO NOTHING;
    `);
    // ধাপ-ভিত্তিক (slab) বোনাস কনফিগ — services/referralRewards.js; অ্যাডমিন /admin/settings থেকে সম্পাদনাযোগ্য।
    // বিদ্যমান মান অ্যাডমিনের — ON CONFLICT DO NOTHING। referral_min_deposit ওপরেই ('500') বসানো।
    await pool.query(`
      INSERT INTO site_settings (key, value) VALUES
      ('referral_slabs', '[{"min":500,"amount":75},{"min":1000,"amount":100},{"min":2000,"amount":200},{"min":5000,"amount":300},{"min":10000,"amount":500},{"min":30000,"amount":1000}]'),
      ('referral_bonus_cap', '1000'),
      ('referral_turnover_sports', '5'),
      ('referral_turnover_casino', '5')
      ON CONFLICT (key) DO NOTHING;
    `);


    // ==================== রেফারেল নতুন নিয়ম: ডিপোজিট-অঙ্ক বোনাস + ০.৮% ডিপোজিট-হার কমিশন ====================
    await pool.query(`
      CREATE TABLE IF NOT EXISTS referral_deposit_cycles (
        id BIGSERIAL PRIMARY KEY,
        referred_user_id INTEGER NOT NULL REFERENCES users(id),
        referrer_id INTEGER NOT NULL REFERENCES users(id),
        deposited NUMERIC(14,2) NOT NULL DEFAULT 0,
        deposit_ids INTEGER[] NOT NULL DEFAULT '{}',
        status VARCHAR(20) NOT NULL DEFAULT 'open',
        commission NUMERIC(12,2) NOT NULL DEFAULT 0,
        opened_at TIMESTAMP NOT NULL DEFAULT NOW(),
        closed_at TIMESTAMP,
        CONSTRAINT referral_deposit_cycles_status_chk CHECK (status IN
          ('open','lost_paid','closed_withdrawn','closed_held','closed_zero'))
      );
    `);
    await pool.query(`CREATE UNIQUE INDEX IF NOT EXISTS uq_referral_cycle_open ON referral_deposit_cycles(referred_user_id) WHERE status = 'open';`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_referral_cycle_referrer ON referral_deposit_cycles(referrer_id, status);`);
    await pool.query(`
      INSERT INTO site_settings (key, value) VALUES
      ('referral_bonus_bands', '[{"min":100,"amount":20},{"min":200,"amount":50},{"min":500,"amount":75}]'),
      ('referral_loss_commission_percent', '0.8'),
      ('referral_bet_commission_enabled', 'false')
      ON CONFLICT (key) DO NOTHING;
    `);
    console.log('✅ Referral deposit-based bonus + loss-commission tables ready');


    // ==================== রেফারেল ডিপোজিট-হার (০.৮%) লস-কমিশন: শুধু নতুন nullable কলাম + UNIQUE (টেবিল ওপরের main-ব্লকেই তৈরি; কিছু মোছা হয় না)
    // একই সাইকেলের loss_commission দ্বিগুণ ঠেকানো: নতুন nullable cycle_id + আংশিক UNIQUE (বিদ্যমান সারি অক্ষত)
    await pool.query(`ALTER TABLE referral_commissions ADD COLUMN IF NOT EXISTS cycle_id BIGINT;`);
    const dupCycle = await pool.query(
      `SELECT cycle_id FROM referral_commissions WHERE reason = 'loss_commission' AND cycle_id IS NOT NULL
        GROUP BY cycle_id HAVING COUNT(*) > 1 LIMIT 1`);
    if (dupCycle.rows.length) {
      throw new Error('referral_commissions: একই cycle_id-তে loss_commission ডুপ্লিকেট আছে — UNIQUE বসানো বন্ধ; আগে ডুপ্লিকেট দেখুন');
    }
    await pool.query(`CREATE UNIQUE INDEX IF NOT EXISTS uq_refcom_loss_cycle ON referral_commissions(cycle_id) WHERE reason = 'loss_commission' AND cycle_id IS NOT NULL;`);
    await pool.query(`
      INSERT INTO site_settings (key, value) VALUES ('referral_loss_commission_percent', '0.8')
      ON CONFLICT (key) DO NOTHING;
    `);

    // legacy_paid ব্যাকফিল: পুরোনো সাইন-আপ-বোনাস পাওয়া (signup_bonus_paid=true) রেফারেল —
    // এর মধ্যে আগের pending_review বোনাসের রেফারেলও (ওগুলোতেও ওই ফ্ল্যাগ true হতো) —
    // শুধু রেকর্ড হয়। ব্যালেন্স/লেজার/bonuses কিছুই বদলায় না; নতুন পেআউট বা কাটছাঁট নেই।
    // idempotent: UNIQUE(referred_user_id) + DO NOTHING।
    const legacyBackfill = await pool.query(`
      INSERT INTO referral_rewards (referred_user_id, referrer_id, status, amount, review_reason, created_at)
      SELECT r.referred_id, r.referrer_id, 'legacy_paid',
             COALESCE((SELECT SUM(rc.amount) FROM referral_commissions rc
                        WHERE rc.earner_id = r.referrer_id AND rc.from_user_id = r.referred_id
                          AND rc.reason = 'signup'), 0),
             'legacy signup-bonus referral (V2 backfill)',
             COALESCE(r.created_at, NOW())
        FROM referrals r
       WHERE r.signup_bonus_paid = true
         AND COALESCE(r.bonus_held, false) = false
         AND r.referrer_id IS NOT NULL AND r.referred_id IS NOT NULL
      ON CONFLICT (referred_user_id) DO NOTHING
    `);
    // পুরোনো bonus_held হোল্ড-মডেল → V2 pending_review (শুধু রেকর্ড: ব্যালেন্স/লেজার/bonuses/কলাম অপরিবর্তিত, কিছু মোছা নয়)।
    // হোল্ডের সময় কয়েন দেওয়া হয়নি, তাই legacy_paid নয়। idempotent: UNIQUE(referred_user_id) + DO NOTHING।
    const heldBackfill = await pool.query(`
      INSERT INTO referral_rewards (referred_user_id, referrer_id, status, amount, review_reason, created_at)
      SELECT r.referred_id, r.referrer_id, 'pending_review', COALESCE(r.bonus_amount, 0),
             COALESCE(NULLIF(r.hold_reason, ''), 'legacy held bonus (V2 backfill)'),
             COALESCE(r.created_at, NOW())
        FROM referrals r
       WHERE r.bonus_held = true
         AND r.referrer_id IS NOT NULL AND r.referred_id IS NOT NULL
      ON CONFLICT (referred_user_id) DO NOTHING
    `);
    // আগের ব্যাকফিলে ভুলে legacy_paid হওয়া হোল্ড-রেকর্ড শুধু স্ট্যাটাসে সংশোধন (ব্যাকফিলের নিজস্ব মার্কার থাকলেই)।
    const heldFix = await pool.query(`
      UPDATE referral_rewards rr
         SET status = 'pending_review', amount = COALESCE(r.bonus_amount, rr.amount),
             review_reason = COALESCE(NULLIF(r.hold_reason, ''), 'legacy held bonus (V2 backfill)')
        FROM referrals r
       WHERE r.referred_id = rr.referred_user_id AND r.bonus_held = true
         AND rr.status = 'legacy_paid' AND rr.review_reason = 'legacy signup-bonus referral (V2 backfill)'
    `);
    const heldTotal = await pool.query(`SELECT COUNT(*)::int AS n FROM referrals WHERE bonus_held = true`);
    if (heldTotal.rows[0].n > 0 || heldBackfill.rowCount > 0 || heldFix.rowCount > 0) {
      console.log(`✅ Referral V2: bonus_held রেকর্ড ${heldTotal.rows[0].n}টি → pending_review (নতুন ${heldBackfill.rowCount}, সংশোধিত ${heldFix.rowCount})`);
    }
    const legacyPending = await pool.query(
      `SELECT COUNT(*)::int AS n FROM bonuses WHERE bonus_type = 'referral' AND status = 'pending_review'`
    );
    console.log(`✅ Referral V2 tables ready — legacy_paid backfill: ${legacyBackfill.rowCount} নতুন সারি (পুরোনো pending_review referral bonus: ${legacyPending.rows[0].n}টি, সবই legacy_paid-এর অন্তর্ভুক্ত)`);

    // ==================== হট-পাথ ইনডেক্স ====================
    // `bets` টেবিলে এতদিন একটাও ইনডেক্স ছিল না, অথচ এটাই সবচেয়ে ব্যস্ত ও টাকা-সংক্রান্ত
    // টেবিলগুলোর একটা। যেসব কোয়েরি প্রতিবার পুরো টেবিল স্ক্যান করত:
    //   • routes/profile.js — ইউজারের বেট হিস্ট্রি/স্ট্যাট (user_id + created_at ফিল্টার)
    //   • routes/api.js     — লিডারবোর্ডে প্রতি ইউজারের জন্য COUNT(*) সাবকোয়েরি (user_id, status)
    //   • routes/admin.js   — ড্যাশবোর্ড স্ট্যাট (status, created_at)
    //   • মার্কেট সেটলমেন্ট  — match_id/market_id দিয়ে বেট খোঁজা
    // রো সংখ্যা বাড়ার সাথে সাথে এগুলোর খরচ লিনিয়ারলি বাড়ত। ইনডেক্সগুলো কোনো আচরণ
    // বদলায় না, শুধু প্ল্যানারকে seq-scan-এর বদলে index-scan বেছে নিতে দেয়।
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bets_user_created ON bets(user_id, created_at DESC);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bets_user_status ON bets(user_id, status);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bets_match_id ON bets(match_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bets_market_id ON bets(market_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bets_status ON bets(status);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bets_created_at ON bets(created_at DESC);`);

    // error_logs-এও কোনো ইনডেক্স ছিল না। services/scheduler.js-এর log_cleanup জব
    // প্রতি ঘণ্টায় `DELETE ... WHERE created_at < NOW() - INTERVAL '90 days'` চালায়, আর
    // অ্যাডমিন লগ পেজ created_at DESC-এ সাজায় — দুটোই ফুল স্ক্যান করত।
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_error_logs_created_at ON error_logs(created_at DESC);`);

    // payment_requests-এ (status) ও (type, method, created_at) আছে, কিন্তু অ্যাডমিনের
    // ডিপোজিট/উইথড্র পেজ সবসময় type + status একসাথে ফিল্টার করে পেন্ডিং তালিকা দেখায়।
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_payment_requests_type_status ON payment_requests(type, status, created_at DESC);`);
    console.log("✅ Hot-path indexes ready");

    // ==================== রেফারেনশিয়াল ইন্টিগ্রিটি ====================
    // নিচের কলামগুলো কোডে অন্য টেবিলের প্রাইমারি কী হিসেবে ব্যবহৃত হয়, কিন্তু ডাটাবেজে
    // কোনো ফরেন কী ছিল না। ফলে ভুল/মুছে যাওয়া আইডি নীরবে বসে যেত এবং অরফান রেকর্ড
    // তৈরি হতো — বিশেষ করে accumulator_selections, যেখানে ম্যাচ/মার্কেট আইডি দিয়ে
    // সেটলমেন্ট হয় (services/accumulator.js:103, 195)।
    //
    // প্রোডাকশন-সেফটি: বিদ্যমান ডেটায় অরফান থাকলে কনস্ট্রেইন্ট যোগ করতে গিয়ে মাইগ্রেশন
    // ব্যর্থ হবে এবং অ্যাপ বুট আটকে যাবে। তাই প্রতিটা কনস্ট্রেইন্ট যোগ করার আগে অরফান
    // গোনা হয়। অরফান থাকলে সেগুলো মুছে ফেলা হয় না (ঐতিহাসিক ডেটা নষ্ট করা যাবে না);
    // বরং কনস্ট্রেইন্টটা NOT VALID হিসেবে যোগ করা হয় — নতুন কোনো অরফান আর ঢুকতে পারে
    // না, পুরনোগুলো লগে রিপোর্ট হয় এবং অ্যাডমিন হাতে সিদ্ধান্ত নিতে পারেন।
    //
    // ON DELETE নীতি:
    //   • accumulator_selections → matches/markets : NO ACTION (bets টেবিলের হুবহু একই
    //     নীতি) — ম্যাচ মুছে ফেলে বাজি/সিলেকশন অরফান করা যাবে না।
    //   • লগ/অডিট টেবিল (login_logs, error_logs, chat_messages, news, withdraw_pin_logs)
    //     : SET NULL — ইউজার মুছলেও অডিট ট্রেইল থেকে যায়, আবার ডিলিটও আটকায় না।
    const addFk = async (table, column, refTable, refColumn, onDelete, constraintName) => {
      // ইতিমধ্যে থাকলে কিছু করার নেই — মাইগ্রেশন বারবার চালানো নিরাপদ (idempotent)
      const exists = await pool.query(
        `SELECT 1 FROM pg_constraint WHERE conname = $1 AND conrelid = $2::regclass`,
        [constraintName, table]
      );
      if (exists.rows.length > 0) return;

      // টেবিল/কলাম না থাকলে চুপচাপ বাদ (পুরনো ডাটাবেজে কলামটা নাও থাকতে পারে)
      const col = await pool.query(
        `SELECT 1 FROM information_schema.columns WHERE table_name=$1 AND column_name=$2`,
        [table, column]
      );
      if (col.rows.length === 0) return;

      const orphans = await pool.query(
        `SELECT COUNT(*)::int AS c FROM ${table} t
         WHERE t.${column} IS NOT NULL
           AND NOT EXISTS (SELECT 1 FROM ${refTable} r WHERE r.${refColumn} = t.${column})`
      );
      const orphanCount = orphans.rows[0].c;

      if (orphanCount > 0) {
        console.warn(
          `⚠️ ${table}.${column} → ${refTable}.${refColumn}: ${orphanCount}টি অরফান রেকর্ড পাওয়া গেছে। ` +
          `ঐতিহাসিক ডেটা নষ্ট না করতে কনস্ট্রেইন্টটা NOT VALID হিসেবে যোগ করা হচ্ছে — ` +
          `নতুন অরফান আর ঢুকবে না। পুরনোগুলো পর্যালোচনার পর VALIDATE CONSTRAINT চালানো যাবে।`
        );
        await pool.query(
          `ALTER TABLE ${table} ADD CONSTRAINT ${constraintName}
           FOREIGN KEY (${column}) REFERENCES ${refTable}(${refColumn}) ON DELETE ${onDelete} NOT VALID`
        );
      } else {
        await pool.query(
          `ALTER TABLE ${table} ADD CONSTRAINT ${constraintName}
           FOREIGN KEY (${column}) REFERENCES ${refTable}(${refColumn}) ON DELETE ${onDelete}`
        );
      }
    };

    await addFk('accumulator_selections', 'match_id', 'matches', 'id', 'NO ACTION', 'fk_acca_sel_match');
    await addFk('accumulator_selections', 'market_id', 'markets', 'id', 'NO ACTION', 'fk_acca_sel_market');
    await addFk('login_logs', 'user_id', 'users', 'id', 'SET NULL', 'fk_login_logs_user');
    await addFk('error_logs', 'user_id', 'users', 'id', 'SET NULL', 'fk_error_logs_user');
    await addFk('chat_messages', 'sender_id', 'users', 'id', 'SET NULL', 'fk_chat_sender');
    await addFk('chat_messages', 'receiver_id', 'users', 'id', 'SET NULL', 'fk_chat_receiver');
    await addFk('news', 'author_id', 'users', 'id', 'SET NULL', 'fk_news_author');
    await addFk('withdraw_pin_logs', 'actor_id', 'users', 'id', 'SET NULL', 'fk_withdraw_pin_actor');
    console.log("✅ Referential integrity constraints ready");

    // ==================== অরফান login_logs মেরামত ও FK ভ্যালিডেশন ====================
    // login_logs.user_id-এ ফরেন কী যোগ হওয়ার আগে ইউজার হার্ড-ডিলিট হলে লগ সারিগুলো
    // অরফান হয়ে যেত — user_id এমন একটা আইডি দেখাত যার কোনো ইউজার আর নেই।
    //
    // ওই আইডি দিয়ে আর কিছুই resolve করা যায় না, কিন্তু ফরেনসিক দিক থেকে এটুকু জানা
    // মূল্যবান যে "এই কয়টা লগইন একই (মুছে যাওয়া) অ্যাকাউন্টের"। তাই সারি মুছে ফেলা বা
    // আইডি নিঃশব্দে হারিয়ে ফেলা — কোনোটাই করা হয় না। বদলে:
    //   ১. মূল আইডিটা deleted_user_id কলামে সরিয়ে রাখা হয় (কিছুই হারায় না);
    //   ২. user_id NULL করা হয় — ঠিক যা ON DELETE SET NULL করত যদি FK আগে থাকত;
    //   ৩. তারপর কনস্ট্রেইন্ট VALIDATE করা হয়।
    // ip, user_agent, device fingerprint, timestamp — অডিট রেকর্ডের সবকিছু অক্ষত থাকে।
    await pool.query(`ALTER TABLE login_logs ADD COLUMN IF NOT EXISTS deleted_user_id INTEGER;`);

    const loginFk = await pool.query(
      `SELECT convalidated FROM pg_constraint WHERE conname = 'fk_login_logs_user'`
    );
    if (loginFk.rows.length > 0 && loginFk.rows[0].convalidated === false) {
      const repaired = await pool.query(
        `UPDATE login_logs l
            SET deleted_user_id = COALESCE(l.deleted_user_id, l.user_id),
                user_id = NULL
          WHERE l.user_id IS NOT NULL
            AND NOT EXISTS (SELECT 1 FROM users u WHERE u.id = l.user_id)`
      );
      if (repaired.rowCount > 0) {
        console.log(
          `🔧 ${repaired.rowCount}টি অরফান login_logs সারি মেরামত করা হয়েছে ` +
          `(মূল user_id → deleted_user_id-এ সংরক্ষিত, কোনো সারি মোছা হয়নি)।`
        );
      }
      // এখন আর অরফান নেই, তাই কনস্ট্রেইন্টটা নিরাপদে ভ্যালিডেট করা যায়।
      // VALIDATE ব্যর্থ হলেও বুট আটকাবে না — কনস্ট্রেইন্ট NOT VALID অবস্থায় থেকে যাবে
      // এবং নতুন অরফান তখনও আটকাবে।
      try {
        await pool.query(`ALTER TABLE login_logs VALIDATE CONSTRAINT fk_login_logs_user;`);
        console.log("✅ fk_login_logs_user validated");
      } catch (e) {
        console.warn(`⚠️ fk_login_logs_user ভ্যালিডেট করা যায়নি: ${e.message}`);
      }
    }
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_login_logs_deleted_user ON login_logs(deleted_user_id) WHERE deleted_user_id IS NOT NULL;`);

    // ==================== সফট-ডিলিট / অ্যানোনিমাইজেশন ====================
    // অ্যাডমিন কোনো ইউজার ডিলিট করতে চাইলে ডাটাবেজ আর্থিক ইতিহাস রক্ষা করে (payment_requests,
    // bets, referral_commissions ইত্যাদির FK RESTRICT), ফলে হার্ড ডিলিট ব্যর্থ হয়। ওই ক্ষেত্রে
    // অ্যাকাউন্ট অ্যানোনিমাইজ করে নিষ্ক্রিয় করা হয় — deleted_at দিয়ে সেটা চিহ্নিত থাকে।
    // is_banned আলাদাভাবেও true করা হয়, যাতে Phase 01-এর isAuth এনফোর্সমেন্ট (middleware/auth.js)
    // পুনর্ব্যবহার হয় এবং দ্বিতীয় কোনো auth-চেক মেকানিজম তৈরি করতে না হয়।
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMP;`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_users_deleted_at ON users(deleted_at) WHERE deleted_at IS NOT NULL;`);

    // ==================== আর্থিক ডেটা CHECK কনস্ট্রেইন্ট ====================
    // payment_requests-এ এতদিন একটাও CHECK কনস্ট্রেইন্ট ছিল না — শুধু PK আর user_id FK।
    // অর্থাৎ অ্যাপ্লিকেশন-লেভেল ভ্যালিডেশন (parseAmount, VALID_METHODS, স্ট্যাটাস গার্ড)
    // ফাঁকি দিয়ে বা ভবিষ্যতের কোনো নতুন কোডপাথ দিয়ে amount = -5000 বা
    // status = 'anything' ডাটাবেজে বসানো সম্ভব ছিল। টাকার টেবিলে শেষ প্রতিরক্ষা
    // ডাটাবেজেই থাকা উচিত, কারণ অ্যাপের প্রতিটা পথ ভুল করতে পারে।
    //
    // যোগ করার আগে বাস্তব ডেটা যাচাই করা হয়; নিয়মভঙ্গকারী সারি থাকলে কনস্ট্রেইন্ট
    // NOT VALID হিসেবে যোগ হয় — নতুন খারাপ সারি আটকায়, কিন্তু কোনো আর্থিক ইতিহাস
    // মুছে ফেলা হয় না এবং মাইগ্রেশন ব্যর্থ হয়ে অ্যাপ বুট আটকে দেয় না।
    const addCheck = async (table, constraintName, definition, violationQuery) => {
      const exists = await pool.query(
        `SELECT 1 FROM pg_constraint WHERE conname = $1 AND conrelid = $2::regclass`,
        [constraintName, table]
      );
      if (exists.rows.length > 0) return;

      const bad = await pool.query(violationQuery);
      const badCount = bad.rows[0] ? Number(bad.rows[0].c) : 0;

      if (badCount > 0) {
        console.warn(
          `⚠️ ${table}: ${constraintName} — ${badCount}টি সারি নিয়ম মানছে না। ` +
          `আর্থিক ইতিহাস অক্ষত রাখতে কনস্ট্রেইন্টটা NOT VALID হিসেবে যোগ করা হচ্ছে; ` +
          `পর্যালোচনার পর VALIDATE CONSTRAINT চালানো যাবে।`
        );
        await pool.query(`ALTER TABLE ${table} ADD CONSTRAINT ${constraintName} CHECK (${definition}) NOT VALID`);
      } else {
        await pool.query(`ALTER TABLE ${table} ADD CONSTRAINT ${constraintName} CHECK (${definition})`);
      }
    };

    await addCheck(
      'payment_requests', 'payment_requests_amount_positive', 'amount > 0',
      `SELECT COUNT(*)::int AS c FROM payment_requests WHERE amount IS NULL OR amount <= 0`
    );
    await addCheck(
      'payment_requests', 'payment_requests_status_valid',
      `status IN ('pending','approved','rejected')`,
      `SELECT COUNT(*)::int AS c FROM payment_requests WHERE status NOT IN ('pending','approved','rejected')`
    );
    // ডিপোজিট রিভার্সাল (deposit_reverse) নতুন স্ট্যাটাস 'reversed' ব্যবহার করে — চেক-কনস্ট্রেইন্টে শুধু সেটি যোগ (কোনো ডেটা/কলাম মোছা নয়)।
    // বিদ্যমান VALID/NOT VALID অবস্থা বজায় থাকে; DROP+ADD একই মাল্টি-স্টেটমেন্ট (implicit transaction) — মাঝখানে খোলা জানালা নেই। idempotent।
    {
      const sv = (await pool.query(
        `SELECT pg_get_constraintdef(oid) AS def, convalidated FROM pg_constraint
          WHERE conname = 'payment_requests_status_valid' AND conrelid = 'payment_requests'::regclass`
      )).rows[0];
      if (sv && !sv.def.includes("'reversed'")) {
        await pool.query(
          `ALTER TABLE payment_requests DROP CONSTRAINT payment_requests_status_valid;
           ALTER TABLE payment_requests ADD CONSTRAINT payment_requests_status_valid
             CHECK (status IN ('pending','approved','rejected','reversed'))${sv.convalidated ? '' : ' NOT VALID'};`
        );
      }
    }
    // ইউজার নিজে pending ডিপোজিট বাতিল করলে 'cancelled' (টাকা নড়ে না; অ্যাডমিন approve আর করতে পারে না)।
    // উপরের 'reversed'-এর মতোই: শুধু মান যোগ, VALID/NOT VALID অবস্থা বজায়, idempotent।
    {
      const sv = (await pool.query(
        `SELECT pg_get_constraintdef(oid) AS def, convalidated FROM pg_constraint
          WHERE conname = 'payment_requests_status_valid' AND conrelid = 'payment_requests'::regclass`
      )).rows[0];
      if (sv && !sv.def.includes("'cancelled'")) {
        await pool.query(
          `ALTER TABLE payment_requests DROP CONSTRAINT payment_requests_status_valid;
           ALTER TABLE payment_requests ADD CONSTRAINT payment_requests_status_valid
             CHECK (status IN ('pending','approved','rejected','reversed','cancelled'))${sv.convalidated ? '' : ' NOT VALID'};`
        );
      }
    }
    await addCheck(
      'payment_requests', 'payment_requests_type_valid',
      `type IN ('deposit','withdraw')`,
      `SELECT COUNT(*)::int AS c FROM payment_requests WHERE type NOT IN ('deposit','withdraw')`
    );
    // ইউজারের ব্যালেন্স কখনো ঋণাত্মক হওয়ার কথা নয় — সব ডেবিট `AND coins >= $1` গার্ড
    // দিয়ে atomic ভাবে হয়। এটা সেই invariant-এর ডাটাবেজ-স্তরের নিশ্চয়তা।
    await addCheck(
      'users', 'users_coins_non_negative', 'coins IS NULL OR coins >= 0',
      `SELECT COUNT(*)::int AS c FROM users WHERE coins < 0`
    );
    console.log("✅ Financial CHECK constraints ready");


    // accumulator_selections.match_id-এ ফরেন কী যোগ হলো, কিন্তু PostgreSQL রেফারেন্সিং
    // কলামে স্বয়ংক্রিয় ইনডেক্স বানায় না। ম্যাচ ডিলিট/আপডেটের সময় FK যাচাই এবং
    // ম্যাচভিত্তিক সেটলমেন্ট কোয়েরি — দুটোতেই এই ইনডেক্স লাগে।
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_acca_sel_match ON accumulator_selections(match_id);`);

    // পাসওয়ার্ড রিসেটের প্রতিটা রিকোয়েস্টে users.reset_token দিয়ে খোঁজা হয়
    // (routes/auth.js — SELECT ... WHERE reset_token = $1, এবং টোকেন single-use করার
    // atomic UPDATE ... WHERE reset_token = $1)। কোনো ইনডেক্স ছিল না, তাই প্রতিবার
    // পুরো users টেবিল স্ক্যান হতো। partial — শুধু সক্রিয় টোকেনওয়ালা সারি ইনডেক্সে থাকে।
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_users_reset_token ON users(reset_token) WHERE reset_token IS NOT NULL;`);

    // হুবহু ডুপ্লিকেট ইনডেক্স সরানো: users.google_id ও users.referral_code — দুটোতেই
    // UNIQUE কনস্ট্রেইন্ট আছে, আর UNIQUE কনস্ট্রেইন্ট নিজেই একটা ইনডেক্স তৈরি করে
    // (users_google_id_key, users_referral_code_key)। অতিরিক্ত non-unique ইনডেক্সগুলো
    // একই কলামে দ্বিতীয় কপি — প্রতিটা INSERT/UPDATE-এ বাড়তি লেখার খরচ, কোনো লাভ নেই।
    await pool.query(`DROP INDEX IF EXISTS idx_users_google_id;`);
    await pool.query(`DROP INDEX IF EXISTS idx_users_referral;`);
    console.log("✅ Index integrity ready");

    // ==================== Phase 06: হট-পাথ সিকুয়েনশিয়াল স্ক্যান ====================
    // দুটোই EXPLAIN দিয়ে যাচাই করা — আন্দাজে যোগ করা হয়নি।
    //
    // users.last_ip: services/fraudDetection.js প্রতিটা লগইনে
    // `SELECT COUNT(*) FROM users WHERE last_ip = $1 AND created_at > NOW() - INTERVAL ...`
    // চালায় (rapid-registration যাচাই)। কোনো ইনডেক্স না থাকায় EXPLAIN দেখাত
    // `Seq Scan on users` — অর্থাৎ প্রতি লগইনে পুরো users টেবিল স্ক্যান, আর ইউজার
    // বাড়ার সাথে সাথে প্রতিটা লগইন ধীর হতে থাকত। একই কলাম
    // routes/admin.js-এর same-IP অ্যাকাউন্ট তালিকা ও ডুপ্লিকেট-স্ক্যানেও ব্যবহৃত।
    // partial — last_ip NULL হওয়া সারি (যারা কখনো লগইন করেনি) ইনডেক্সে রাখার দরকার নেই।
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_users_last_ip ON users(last_ip) WHERE last_ip IS NOT NULL;`);

    // bank_cards.user_id: টেবিলটায় প্রাইমারি কী ছাড়া কোনো ইনডেক্সই ছিল না, অথচ
    // প্রতিটা কোয়েরিই user_id দিয়ে ফিল্টার করে — ডিপোজিট পেজ (routes/payment.js),
    // উইথড্র পেজ, প্রোফাইলের কার্ড তালিকা। EXPLAIN দেখাত `Seq Scan on bank_cards`।
    // account_number-এ ডুপ্লিকেট-অ্যাকাউন্ট সনাক্তকরণ (services/duplicateDetection.js)
    // লুকআপ করে, সেটাও ইনডেক্সবিহীন ছিল।
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bank_cards_user ON bank_cards(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bank_cards_account ON bank_cards(account_number);`);
    console.log("✅ Phase 06 hot-path indexes ready");

    // ==================== Phase 07: পোস্ট-মাস্টার-অডিট কোয়েরি পারফরম্যান্স ====================
    // প্রতিটা EXPLAIN দিয়ে যাচাই করা (tests/integration/dbQueryPerformance.test.js), আন্দাজে যোগ করা হয়নি।
    //
    // users/bets — routes/admin.js-এর ড্যাশবোর্ড প্রতিটাতেই
    // `WHERE created_at::date = CURRENT_DATE` (বা `= d::date`) প্যাটার্নে চলে, অন্য কোনো
    // ফিল্টার ছাড়াই। কলামের ওপর ::date cast করায় সাধারণ btree(created_at) ইনডেক্স (যেটা
    // bets-এ আগে থেকেই আছে) ব্যবহার করা যায় না — planner পুরো টেবিল স্ক্যান করে প্রতিটা
    // সারির created_at cast করে তুলনা করত। এই expression ইনডেক্স ঠিক একই cast প্যাটার্ন
    // ধরে রাখে বলে planner সরাসরি ব্যবহার করতে পারে। users-এ এখন পর্যন্ত created_at-এ
    // কোনো ইনডেক্সই ছিল না (এমনকি সাধারণ btree-ও না)।
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_users_created_date ON users((created_at::date));`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_bets_created_date ON bets((created_at::date));`);
    // অ্যাডমিন রিপোর্টের "এই তারিখ থেকে এই তারিখ" নতুন ইউজার (bets-এ একই কাজের index আগে থেকেই আছে)
    await pool.query('CREATE INDEX IF NOT EXISTS idx_users_created_at ON users(created_at)');

    // payment_requests.account_number: bank_cards.account_number ইনডেক্স করা হলেও (Phase 06),
    // services/duplicateDetection.js ও services/fraudDetection.js-এর "একই পেমেন্ট অ্যাকাউন্ট
    // অন্য কোনো ইউজার ব্যবহার করেছে কিনা" চেক payment_requests.account_number-ও লুকআপ করে
    // (প্রতিটা ডিপোজিট/উইথড্র রিকোয়েস্টে) — এটা ইনডেক্সবিহীন ছিল।
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_pr_account_number ON payment_requests(account_number);`);

    // payment_requests.created_at: routes/admin.js-এর /transactions পেজ কোনো type/status
    // ফিল্টার ছাড়াই `ORDER BY created_at DESC LIMIT/OFFSET` চালায় — বিদ্যমান কম্পোজিট
    // ইনডেক্সগুলো (type, status, created_at) leading কলাম হিসেবে type/status চায়, তাই
    // ফিল্টারবিহীন এই সর্টে ব্যবহার হয় না।
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_pr_created_at ON payment_requests(created_at DESC);`);

    // device_sessions.device_signature / (browser, os): services/duplicateDetection.js-এর
    // evaluateDuplicateAccount() প্রতিটা রেজিস্ট্রেশন/ডিপোজিটে এই দুটো প্যাটার্নে ডুপ্লিকেট-
    // অ্যাকাউন্ট স্ক্যান চালায় — device_sessions টেবিলে user_id ছাড়া অন্য কোনো ইনডেক্স ছিল না।
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_device_sessions_signature ON device_sessions(device_signature);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_device_sessions_browser_os ON device_sessions(browser, os);`);
    console.log("✅ Phase 07 কোয়েরি পারফরম্যান্স ইনডেক্স ready");

    // ==================== Phase 08: Aviator/Crash রাউন্ড অখণ্ডতা ====================
    // এই টেবিল রাউন্ডের crash_point/bet_amount/started_at DB-তে রাখে এবং settled_at
    // atomic `UPDATE ... WHERE settled_at IS NULL RETURNING` দিয়ে একবারই claim করা যায় —
    // Postgres-এর row-level lock স্বাভাবিকভাবেই সমান্তরাল claim সিরিয়ালাইজ করে।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS game_rounds (
        id BIGSERIAL PRIMARY KEY,
        round_token UUID NOT NULL UNIQUE,
        user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        game_slug VARCHAR(50) NOT NULL,
        bet_amount NUMERIC(14,2) NOT NULL,
        crash_point NUMERIC(6,2) NOT NULL,
        is_demo BOOLEAN NOT NULL DEFAULT false,
        started_at TIMESTAMP NOT NULL DEFAULT NOW(),
        settled_at TIMESTAMP
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_game_rounds_user ON game_rounds(user_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_game_rounds_token ON game_rounds(round_token);`);
    console.log("✅ Phase 08 game_rounds টেবিল ready");

    // ==================== Phase 08: casino_bet লেজার সাইন ====================
    // casino_bet একটা debit এন্ট্রি, তাই লেজারে নেগেটিভ:
    //  balance == starting_balance + SUM(coin_transactions.amount)।
    // routes/games.js দেখুন); এই ব্যাকফিল পুরনো সারিগুলোকেও সঙ্গতিপূর্ণ করে — শুধু ledger-এর
    // amount কলাম বদলায়, users.coins বা কোনো বাস্তব ব্যালেন্সে হাত দেয় না, তাই idempotent ও নিরাপদ।
    const casinoBetBackfill = await pool.query(
      `UPDATE coin_transactions SET amount = -amount WHERE type = 'casino_bet' AND amount > 0`
    );
    console.log(`✅ Phase 08 casino_bet ledger sign backfill: ${casinoBetBackfill.rowCount} সারি ঠিক করা হলো`);

    // ==================== টুর্নামেন্ট সেটেলমেন্ট ====================
    // এতদিন tournaments টেবিলে শুধু join পর্যন্ত অবস্থা রাখা হতো — কে জিতল, কত
    // পুরস্কার পেল, আদৌ settle হয়েছে কি না, কিছুই রেকর্ড হতো না। ফলে একই
    // টুর্নামেন্টে অ্যাডমিন বারবার 'completed' দিলে পুরস্কার বারবার বিলি হওয়া
    // ঠেকানোর কোনো উপায় ছিল না (idempotency-র জন্য settled_at দরকার), আর
    // 'cancelled' করলে entry fee ফেরত দেওয়ার কোনো হিসাবই ছিল না।
    await pool.query(`ALTER TABLE tournaments ADD COLUMN IF NOT EXISTS settled_at TIMESTAMP`);
    await pool.query(`ALTER TABLE tournaments ADD COLUMN IF NOT EXISTS refunded_at TIMESTAMP`);
    await pool.query(`ALTER TABLE tournament_participants ADD COLUMN IF NOT EXISTS final_rank INTEGER`);
    await pool.query(`ALTER TABLE tournament_participants ADD COLUMN IF NOT EXISTS prize_awarded NUMERIC(14,2) DEFAULT 0`);
    await pool.query(`ALTER TABLE tournament_participants ADD COLUMN IF NOT EXISTS refunded_amount NUMERIC(14,2) DEFAULT 0`);

    // entry_fee_paid — জয়েন করার সময় *আসলে* যত কাটা হয়েছিল। tournaments.entry_fee
    // অ্যাডমিন পরে বদলাতে পারে; বাতিল হলে ফেরত অবশ্যই পুরনো, প্রকৃত অঙ্কেই দিতে হবে,
    // নাহলে ফি বাড়িয়ে দিয়ে বাতিল করলেই ইউজাররা যা দেয়নি তা ফেরত পেয়ে যেত।
    await pool.query(`ALTER TABLE tournament_participants ADD COLUMN IF NOT EXISTS entry_fee_paid NUMERIC(14,2)`);
    const feeBackfill = await pool.query(`
      UPDATE tournament_participants tp
      SET entry_fee_paid = COALESCE(t.entry_fee, 0)
      FROM tournaments t
      WHERE t.id = tp.tournament_id AND tp.entry_fee_paid IS NULL
    `);
    console.log(`✅ tournament settlement কলাম ready (entry_fee_paid backfill: ${feeBackfill.rowCount} সারি)`);

    // settle/refund দুটোই participant সারি ধরে চলে — tournament_id-তে ইনডেক্স না
    // থাকলে বড় টুর্নামেন্টে লক নেওয়ার সময় পুরো টেবিল স্ক্যান হতো।
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_tournament_participants_tid ON tournament_participants(tournament_id)`);

    // ==================== গেটওয়ে ডিপোজিট রিকনসিলিয়েশন ====================
    // last_reconciled_at — services/gatewayReconcile.js প্রতিটা পরীক্ষিত রোতে এটা
    // বসায়, যাতে কখনো-নিষ্পত্তি-না-হওয়া রো (যেমন amount mismatch) প্রতি রানে
    // ব্যাচের শুরুটা দখল করে নতুন আটকে থাকা ডিপোজিটকে starve না করে।
    await pool.query(`ALTER TABLE payment_requests ADD COLUMN IF NOT EXISTS last_reconciled_at TIMESTAMP`);
    await pool.query(`
      CREATE INDEX IF NOT EXISTS idx_payment_requests_gateway_pending
      ON payment_requests (last_reconciled_at NULLS FIRST, created_at)
      WHERE type = 'deposit' AND status = 'pending' AND gateway = 'sslcommerz'
    `);
    console.log('✅ gateway deposit reconcile কলাম ও ইনডেক্স ready');

    // ==================== অ্যাডমিন-নিয়ন্ত্রিত ডিপোজিট অ্যাকাউন্ট ====================
    // আগে ডিপোজিট পেজের নম্বরগুলো routes/payment.js-এ হার্ডকোড ছিল
    // (DEPOSIT_NUMBERS) — নম্বর বদলাতে কোড ডিপ্লয় লাগত। এখন সেগুলো ডেটাবেসে,
    // অ্যাডমিন প্যানেল থেকে পরিচালনাযোগ্য।
    //
    // এই টেবিল শুধু *প্রদর্শনের* উৎস। payment_requests এখনো নিজের সারিতেই
    // method ও account_number ধরে রাখে, তাই এখানে কিছু বদলালে বা মুছলে কোনো
    // ঐতিহাসিক ডিপোজিট/ওয়ালেট/লেজার রেকর্ড প্রভাবিত হয় না (ইচ্ছাকৃতভাবে
    // কোনো FK যোগ করা হয়নি)।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS payment_methods (
        id SERIAL PRIMARY KEY,
        method VARCHAR(20) NOT NULL,
        account_number VARCHAR(64) NOT NULL,
        account_name VARCHAR(60),
        status VARCHAR(10) NOT NULL DEFAULT 'active',
        created_by INTEGER REFERENCES users(id),
        updated_by INTEGER REFERENCES users(id),
        deleted_at TIMESTAMP,
        created_at TIMESTAMP DEFAULT NOW(),
        updated_at TIMESTAMP DEFAULT NOW()
      );
    `);
    // পুরনো ইনস্টলেশনে টেবিল থাকলেও কলামগুলো না-ও থাকতে পারে — idempotent যোগ
    await pool.query(`ALTER TABLE payment_methods ADD COLUMN IF NOT EXISTS account_name VARCHAR(60)`);
    await pool.query(`ALTER TABLE payment_methods ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMP`);
    await pool.query(`ALTER TABLE payment_methods ADD COLUMN IF NOT EXISTS created_by INTEGER`);
    await pool.query(`ALTER TABLE payment_methods ADD COLUMN IF NOT EXISTS updated_by INTEGER`);
    // এজেন্ট বনাম পার্সোনাল অ্যাকাউন্ট — ইউজার ডিপোজিট পেজের "আমানতের মোড"
    // সেকশনে এই দুই ক্যাটাগরিতে ভাগ করে দেখানোর জন্য।
    await pool.query(`ALTER TABLE payment_methods ADD COLUMN IF NOT EXISTS account_type VARCHAR(10) NOT NULL DEFAULT 'personal'`);

    await pool.query(`
      ALTER TABLE payment_methods DROP CONSTRAINT IF EXISTS payment_methods_status_check
    `);
    await pool.query(`
      ALTER TABLE payment_methods
      ADD CONSTRAINT payment_methods_status_check CHECK (status IN ('active','inactive'))
    `);
    await pool.query(`
      ALTER TABLE payment_methods DROP CONSTRAINT IF EXISTS payment_methods_account_type_check
    `);
    await pool.query(`
      ALTER TABLE payment_methods
      ADD CONSTRAINT payment_methods_account_type_check CHECK (account_type IN ('agent','personal','merchant'))
    `);

    // একই মেথডে একই নম্বর দুইবার থাকা যাবে না। soft-deleted সারি বাদ, নাহলে
    // মুছে ফেলা নম্বর আর কখনো ফিরিয়ে আনা যেত না — তাই partial unique index।
    await pool.query(`
      CREATE UNIQUE INDEX IF NOT EXISTS uniq_payment_methods_method_account
      ON payment_methods (method, account_number) WHERE deleted_at IS NULL
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_payment_methods_method ON payment_methods(method)`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_payment_methods_status ON payment_methods(status)`);
    // ইউজার ডিপোজিট পেজের একমাত্র query — covering partial index, প্রতি
    // রিকোয়েস্টে full scan এড়ায়।
    await pool.query(`
      CREATE INDEX IF NOT EXISTS idx_payment_methods_active_lookup
      ON payment_methods (method, id) WHERE status = 'active' AND deleted_at IS NULL
    `);

    // ---- এককালীন সিড ----
    // টেবিল সম্পূর্ণ খালি থাকলেই (অর্থাৎ প্রথমবার) আগের হার্ডকোড করা নম্বরগুলো
    // ঢোকানো হয়, যাতে ডিপ্লয়ের মুহূর্তে ডিপোজিট পেজ হঠাৎ খালি হয়ে গিয়ে
    // চলমান ডিপোজিট বন্ধ না হয়। অ্যাডমিন এরপর যা খুশি বদলাতে পারবেন — এই
    // ব্লক আর কখনো চলবে না (idempotent)।
    const seedCheck = await pool.query('SELECT 1 FROM payment_methods LIMIT 1');
    if (seedCheck.rows.length === 0) {
      const LEGACY_NUMBERS = ['01781732144', '01714275156', '01840199199', '01620992072'];
      for (const num of LEGACY_NUMBERS) {
        await pool.query(
          `INSERT INTO payment_methods (method, account_number, status)
           VALUES ('bkash', $1, 'active') ON CONFLICT DO NOTHING`,
          [num]
        );
      }
      console.log(`✅ payment_methods সিড হলো (${LEGACY_NUMBERS.length}টি লিগ্যাসি bKash নম্বর)`);
    }
    console.log('✅ payment_methods টেবিল, constraint ও ইনডেক্স ready');

    // ---- ভাষা পছন্দ (bn/en) persist করা ----
    // আগে নির্বাচিত ভাষা শুধু express-session-এ থাকত। সেশন মেয়াদ শেষ হলে বা
    // অন্য ডিভাইস থেকে লগইন করলে ভাষা ডিফল্টে ফিরে যেত — অ্যাডমিনকে প্রতিবার
    // আবার English বেছে নিতে হতো। কলামটা nullable এবং ডিফল্ট NULL, তাই বিদ্যমান
    // কোনো row বদলায় না; NULL মানে "কোনো পছন্দ সেভ করা নেই", তখন আগের মতোই
    // সাইটের ডিফল্ট ভাষা ব্যবহার হয়। CHECK constraint দুটো বৈধ মানেই সীমাবদ্ধ
    // রাখে যাতে সেশন/ক্লায়েন্ট থেকে আসা অন্য কিছু কখনো লেখা না যায়।
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS preferred_language VARCHAR(2);`);
    await pool.query(`
      DO $$
      BEGIN
        IF NOT EXISTS (
          SELECT 1 FROM pg_constraint WHERE conname = 'users_preferred_language_check'
        ) THEN
          ALTER TABLE users ADD CONSTRAINT users_preferred_language_check
            CHECK (preferred_language IS NULL OR preferred_language IN ('bn','en'));
        END IF;
      END $$;
    `);
    console.log('✅ users.preferred_language কলাম ready');

    // ---- payment_channels: ডিপোজিট পেজে মেথড-প্রতি একাধিক চ্যানেল/নম্বর ----
    // routes/payment.js-এর /deposit রুট (channelsByMethod) আর deposit.ejs-এর
    // চ্যানেল-সিলেক্টর UI অনেক আগে থেকেই এই টেবিল ধরে কোড করা, কিন্তু টেবিলটা
    // আসলে কখনো তৈরিই হয়নি — ফলে payment_requests-এ channel_id কলাম না থাকায়
    // **প্রতিটা ডিপোজিট সাবমিশনই ব্যর্থ হচ্ছিল** (INSERT-এ অনস্তিত্ব কলাম রেফারেন্স),
    // channel_id null পাঠানো হলেও। টেবিল খালি থাকলে চ্যানেল-সিলেক্টর UI নিজে থেকেই
    // লুকিয়ে থাকে (channelsByMethod খালি) — শুধু কোর ডিপোজিট ফ্লো আবার কাজ করার
    // জন্য টেবিল+কলাম থাকাটাই যথেষ্ট, সিড করার দরকার নেই (payment_methods-ই
    // মূল নম্বরের উৎস)।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS payment_channels (
        id SERIAL PRIMARY KEY,
        method VARCHAR(20) NOT NULL,
        channel_label VARCHAR(100) NOT NULL,
        receive_number TEXT NOT NULL,
        active BOOLEAN DEFAULT true,
        sort_order INTEGER DEFAULT 0,
        created_at TIMESTAMP DEFAULT NOW(),
        updated_at TIMESTAMP DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_payment_channels_method_active ON payment_channels(method, active, sort_order);`);
    await pool.query(`ALTER TABLE payment_requests ADD COLUMN IF NOT EXISTS channel_id INTEGER REFERENCES payment_channels(id);`);
    console.log('✅ payment_channels টেবিল ও payment_requests.channel_id কলাম ready');

    // ==================== মার্চেন্ট ম্যানেজমেন্ট (মার্চেন্ট → সাব-মার্চেন্ট হায়ারার্কি) ====================
    // parent_id নিজের টেবিলকেই রেফার করে: NULL = টপ-লেভেল মার্চেন্ট, মান থাকলে সেটা ওই মার্চেন্টের সাব-মার্চেন্ট।
    // ON DELETE RESTRICT ইচ্ছাকৃত — প্যারেন্ট মুছলে সাব-মার্চেন্টরা চুপচাপ টপ-লেভেল হয়ে যাওয়া (বা হারিয়ে
    // যাওয়া) ঠেকাতে; আগে সাব-মার্চেন্টদের সরাতে/সরিয়ে নিতে হবে।
    // user_id ঐচ্ছিক — মার্চেন্ট চাইলে একটা বিদ্যমান প্ল্যাটফর্ম ইউজারের সাথে যুক্ত থাকতে পারে (একজন ইউজার
    // সর্বোচ্চ একটা মার্চেন্ট)। চক্র (A→B→A) ও গভীরতার সীমা routes/adminMerchants.js-এ ট্রানজেকশনের ভেতরে
    // যাচাই হয়; এখানে শুধু "নিজেই নিজের প্যারেন্ট" ঠেকানো হয়েছে।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS merchants (
        id SERIAL PRIMARY KEY,
        parent_id INTEGER REFERENCES merchants(id) ON DELETE RESTRICT,
        user_id INTEGER UNIQUE REFERENCES users(id) ON DELETE SET NULL,
        code VARCHAR(30) NOT NULL UNIQUE,
        name VARCHAR(100) NOT NULL,
        contact_name VARCHAR(100),
        phone VARCHAR(30),
        email VARCHAR(150),
        commission_rate NUMERIC(5,2) NOT NULL DEFAULT 0 CHECK (commission_rate >= 0 AND commission_rate <= 100),
        status VARCHAR(20) NOT NULL DEFAULT 'active' CHECK (status IN ('active','suspended')),
        notes TEXT,
        created_by INTEGER REFERENCES users(id) ON DELETE SET NULL,
        created_at TIMESTAMP DEFAULT NOW(),
        updated_at TIMESTAMP DEFAULT NOW(),
        CONSTRAINT merchants_not_own_parent CHECK (parent_id IS NULL OR parent_id <> id)
      );
    `);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_merchants_parent ON merchants(parent_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_merchants_status ON merchants(status);`);
    console.log('✅ merchants টেবিল ready');

    // ---- মার্চেন্ট ক্রেডেনশিয়াল: Merchant ID + API Key ----
    // merchant_uid  — অটো-জেনারেট করা ইউনিক আইডি (MID-XXXXXXXXXX)
    // api_key_hash  — SHA-256 (API যাচাইয়ের জন্য); api_key_enc — AES-GCM (পোর্টালে দেখানোর জন্য)
    // api_key_prefix — তালিকায় চেনার জন্য সামনের কয়েক অক্ষর (গোপন নয়)
    await pool.query(`ALTER TABLE merchants ADD COLUMN IF NOT EXISTS merchant_uid VARCHAR(20);`);
    await pool.query(`ALTER TABLE merchants ADD COLUMN IF NOT EXISTS api_key_hash TEXT;`);
    await pool.query(`ALTER TABLE merchants ADD COLUMN IF NOT EXISTS api_key_enc TEXT;`);
    await pool.query(`ALTER TABLE merchants ADD COLUMN IF NOT EXISTS api_key_prefix VARCHAR(12);`);
    await pool.query(`ALTER TABLE merchants ADD COLUMN IF NOT EXISTS api_key_created_at TIMESTAMP;`);
    // ---- কারেন্সি ও API whitelist IP (DB গেমস ইন্টিগ্রেশনের জন্য) ----
    await pool.query(`ALTER TABLE merchants ADD COLUMN IF NOT EXISTS currency VARCHAR(5) NOT NULL DEFAULT 'BDT';`);
    await pool.query(`ALTER TABLE merchants ADD COLUMN IF NOT EXISTS whitelist_ips TEXT;`);
    await pool.query(`CREATE UNIQUE INDEX IF NOT EXISTS uq_merchants_merchant_uid ON merchants(merchant_uid);`);
    await pool.query(`CREATE UNIQUE INDEX IF NOT EXISTS uq_merchants_api_key_hash ON merchants(api_key_hash);`);

    console.log('✅ merchants ক্রেডেনশিয়াল কলাম ready');

    // Step 3: ইন্টিগ্রেশন স্ট্যাটাস (web ও worker আলাদা প্রসেস, তাই DB-তে) — গোপন মান কখনো নয়, শুধু ফ্ল্যাগ/সময়/ছাঁটা error
    await pool.query(`
      CREATE TABLE IF NOT EXISTS integration_status (
        name TEXT PRIMARY KEY,
        last_success_at TIMESTAMPTZ,
        last_error_at TIMESTAMPTZ,
        last_error_message VARCHAR(255),
        success_count BIGINT NOT NULL DEFAULT 0,
        error_count BIGINT NOT NULL DEFAULT 0,
        updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
      );
    `);
    // K10: 401/403 ("অথ ত্রুটি" — API key মেয়াদ শেষ/ভুল) আলাদা ট্র্যাক। সাসপেন্ডে এটা গোনা হয় না; শুধু অ্যাডমিনকে দেখানোর জন্য।
    // শুধু স্ট্যাটাস কোড ও সময় — রেসপন্স বডি/হেডার/কী কখনো নয়।
    await pool.query(`ALTER TABLE integration_status ADD COLUMN IF NOT EXISTS last_auth_error_at TIMESTAMPTZ`);
    await pool.query(`ALTER TABLE integration_status ADD COLUMN IF NOT EXISTS last_auth_error_status SMALLINT`);
    await pool.query(`ALTER TABLE integration_status ADD COLUMN IF NOT EXISTS auth_error_count BIGINT NOT NULL DEFAULT 0`);
    await pool.query(`
      CREATE TABLE IF NOT EXISTS process_heartbeat (
        instance_id TEXT PRIMARY KEY,
        role TEXT NOT NULL,
        booted_at TIMESTAMPTZ NOT NULL,
        last_seen TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        env_flags JSONB NOT NULL DEFAULT '{}'::jsonb,
        breakers JSONB NOT NULL DEFAULT '[]'::jsonb
      );
    `);
    console.log('✅ integration_status ও process_heartbeat ready');

    // K10: অটো-সাসপেন্ড অবস্থা (web ও worker একই দেখে)। শুধু sports:*/casino:*/sms/email; payment:*/wallet:* কখনো নয়।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS integration_suspend (
        name TEXT PRIMARY KEY,
        suspended BOOLEAN NOT NULL DEFAULT false,
        source TEXT,
        reason TEXT,
        detail VARCHAR(255),
        suspended_at TIMESTAMPTZ,
        resumed_at TIMESTAMPTZ,
        success_streak INTEGER NOT NULL DEFAULT 0,
        suspend_count INTEGER NOT NULL DEFAULT 0,
        updated_by TEXT,
        updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
      );
    `);
    // K10: probe-এর ২ মিনিটের সীমা সব প্রসেসের মধ্যে শেয়ার্ড (আগে প্রসেস-লোকাল ছিল, তাই একাধিক web/worker প্রসেস মিলে বেশি probe যেত)।
    await pool.query(`ALTER TABLE integration_suspend ADD COLUMN IF NOT EXISTS last_probe_at TIMESTAMPTZ`);
    console.log('✅ integration_suspend ready');

    // ==================== Turnover System V2 ====================
    // পুরোনো `bonuses` টেবিল অপরিবর্তিত (আর্কাইভ) — কিছু DELETE/UPDATE করা হয় না।
    // নতুন সিস্টেম নিচের দুটো টেবিলে চলে; পুরোনো লজিক আর কোথাও চালু নেই।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS deposit_turnovers (
        id SERIAL PRIMARY KEY,
        user_id INTEGER NOT NULL REFERENCES users(id),
        deposit_id INTEGER,
        source VARCHAR(20) NOT NULL DEFAULT 'deposit',
        deposit_amount NUMERIC(14,2) NOT NULL DEFAULT 0,
        bonus_amount NUMERIC(14,2) NOT NULL DEFAULT 0,
        multiplier NUMERIC(8,2) NOT NULL,
        required NUMERIC(16,2) NOT NULL,
        sports_done NUMERIC(16,2) NOT NULL DEFAULT 0,
        casino_done NUMERIC(16,2) NOT NULL DEFAULT 0,
        status VARCHAR(20) NOT NULL DEFAULT 'active',
        expires_at TIMESTAMPTZ,
        completed_at TIMESTAMPTZ,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
      );
    `);
    await pool.query(`CREATE UNIQUE INDEX IF NOT EXISTS uq_deposit_turnovers_deposit ON deposit_turnovers(deposit_id) WHERE deposit_id IS NOT NULL`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_deposit_turnovers_user_status ON deposit_turnovers(user_id, status)`);
    // expireDue মেয়াদে এই সারির ভাগে আসলে যা কাটা হয়েছে (NULL = পুরোনো সারি, রেকর্ড নেই → পুরো কাটা ধরা হয়)
    await pool.query(`ALTER TABLE deposit_turnovers ADD COLUMN IF NOT EXISTS expired_deducted NUMERIC(14,2)`);
    // ব্যালেন্স শেষ হয়ে টার্নওভার বাতিল হলে 'low_balance' (services/turnoverLowBalanceReset.js) — বোনাস কাটা হয়নি,
    // তাই ডিপোজিট রিভার্সে বোনাস স্বাভাবিক নিয়মে ফেরত নেওয়া হয় (services/depositReversal.js)
    await pool.query(`ALTER TABLE deposit_turnovers ADD COLUMN IF NOT EXISTS reset_reason VARCHAR(30)`);
    await pool.query(`
      CREATE TABLE IF NOT EXISTS turnover_events (
        id BIGSERIAL PRIMARY KEY,
        user_id INTEGER NOT NULL,
        ref TEXT NOT NULL,
        category VARCHAR(10) NOT NULL,
        amount NUMERIC(16,2) NOT NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        UNIQUE (user_id, ref)
      );
    `);
    await pool.query(`
      INSERT INTO site_settings (key, value) VALUES
        ('turnover_no_bonus_multiplier', '2'),
        ('turnover_min_odds', '1.5'),
        ('turnover_expiry_hours', '0'),
        ('turnover_cashout_counts', '0'),
        ('turnover_reset_balance', '10'),
        ('turnover_reset_quiet_minutes', '5')
      ON CONFLICT (key) DO NOTHING
    `);
    // নতুন নিয়ম (একবারই): ডিপোজিট ২x, বোনাস ৫x, ফ্রি বেট ৫x। মার্কার থাকলে আর ছোঁয়া হয় না — পরে অ্যাডমিন বদলালে রিস্টার্টে ফিরে যাবে না।
    const turnoverRulesMark = await pool.query(
      `INSERT INTO site_settings (key, value) VALUES ('turnover_rules_2x_5x_applied', '1') ON CONFLICT (key) DO NOTHING RETURNING key`
    );
    if (turnoverRulesMark.rowCount > 0) {
      await pool.query(
        `INSERT INTO site_settings (key, value) VALUES
           ('turnover_no_bonus_multiplier', '2'), ('turnover_multiplier', '5'), ('free_bet_turnover_multiplier', '5')
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value`
      );
    }
    // পুরস্কার-অঙ্ক কমানো (একবারই, মার্কার-কী)। শুধু সেই সারি বদলায় যার মান এখনো পুরোনো ডিফল্টের সমান —
    // অ্যাডমিনের বদলানো মান কখনো ছোঁয়া হয় না, আর মার্কার থাকলে রিস্টার্টে আর চলে না।
    const rewardAmountsMark = await pool.query(
      `INSERT INTO site_settings (key, value) VALUES ('reward_amounts_v2_applied', '1') ON CONFLICT (key) DO NOTHING RETURNING key`
    );
    if (rewardAmountsMark.rowCount > 0) {
      for (const [minTurnover, oldAmt, newAmt] of [[5000, 150, 25], [10000, 300, 50], [20000, 600, 100], [50000, 1500, 250]]) {
        await pool.query(
          `UPDATE daily_reward_tiers SET bonus_amount = $3 WHERE min_turnover = $1 AND bonus_amount = $2`,
          [minTurnover, oldAmt, newAmt]
        );
      }
      for (const [period, type, target, oldAmt, newAmt] of [
        ['weekly', 'bet_count', 20, 400, 40],
        ['weekly', 'turnover', 50000, 800, 150],
        ['special', 'bet_count', 100, 2000, 200]
      ]) {
        await pool.query(
          `UPDATE mission_defs SET reward = $5
           WHERE period = $1 AND target_type = $2 AND target_value = $3 AND reward = $4`,
          [period, type, target, oldAmt, newAmt]
        );
      }
    }
    console.log('✅ turnover v2 ready');

    // ==================== স্থায়ী সেশন: রিফ্রেশ টোকেন ====================
    // শুধু SHA-256 হ্যাশ রাখা হয় (আসল টোকেন কেবল ব্রাউজারের HttpOnly কুকিতে)। family_id একই লগইন-চেইনের
    // সব রোটেটেড টোকেন বাঁধে — reuse ধরা পড়লে পুরো family বাতিল হয়। services/refreshTokens.js দ্রষ্টব্য।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS refresh_tokens (
        id BIGSERIAL PRIMARY KEY,
        user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        token_hash CHAR(64) NOT NULL UNIQUE,
        family_id UUID NOT NULL,
        family_started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        sid VARCHAR(255),
        ip VARCHAR(64),
        user_agent VARCHAR(255),
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        last_used_at TIMESTAMPTZ,
        expires_at TIMESTAMPTZ NOT NULL,
        rotated_at TIMESTAMPTZ,
        revoked_at TIMESTAMPTZ
      );
    `);
    // kind: 'user' (সাধারণ স্থায়ী সেশন) | 'admin' (পাসওয়ার্ড ধাপ বাদ, 2FA সবসময় বাধ্যতামূলক)
    await pool.query(`ALTER TABLE refresh_tokens ADD COLUMN IF NOT EXISTS kind VARCHAR(10) NOT NULL DEFAULT 'user';`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_refresh_tokens_user ON refresh_tokens(user_id) WHERE revoked_at IS NULL;`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_refresh_tokens_family ON refresh_tokens(family_id);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_refresh_tokens_sid ON refresh_tokens(user_id, sid);`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_refresh_tokens_expiry ON refresh_tokens(expires_at);`);
    console.log('✅ refresh_tokens ready');

    // ==================== Live Casino (Live Client Dock API, transfer wallet) ====================
    await require('./migrations/liveCasino').applyLiveCasinoMigrations(pool);

    // ==================== DB Gaming: Panda Sports / DB eSports / DB Slots (transfer wallet) ====================
    await require('./migrations/dbGaming').applyDbGamingMigrations(pool);

    // ==================== অ্যাডমিন-মাধ্যমে পাসওয়ার্ড রিসেট কোড (services/passwordResetCodes.js) ====================
    // code_hash: HMAC (যাচাই) · code_encrypted: AES-GCM (শুধু অ্যাডমিনকে দেখানোর জন্য)
    await pool.query(`
      CREATE TABLE IF NOT EXISTS password_reset_requests (
        id             SERIAL PRIMARY KEY,
        user_id        INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        code_hash      TEXT NOT NULL,
        code_encrypted TEXT NOT NULL,
        status         VARCHAR(12) NOT NULL DEFAULT 'pending'
                       CHECK (status IN ('pending','used','expired','locked','cancelled')),
        attempts       SMALLINT NOT NULL DEFAULT 0,
        requested_ip   VARCHAR(64),
        requested_ua   VARCHAR(255),
        expires_at     TIMESTAMPTZ NOT NULL,
        created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        revealed_by    INTEGER REFERENCES users(id) ON DELETE SET NULL,
        revealed_at    TIMESTAMPTZ,
        used_at        TIMESTAMPTZ,
        cancelled_by   INTEGER REFERENCES users(id) ON DELETE SET NULL,
        cancelled_at   TIMESTAMPTZ
      );`);
    // একজন ইউজারের একসাথে একটাই সক্রিয় কোড
    await pool.query(`CREATE UNIQUE INDEX IF NOT EXISTS uq_pwreset_user_pending ON password_reset_requests(user_id) WHERE status = 'pending';`);
    await pool.query(`CREATE INDEX IF NOT EXISTS idx_pwreset_status_created ON password_reset_requests(status, created_at DESC);`);
    // রিসেট পাতা থেকে ইউজারের পাঠানো বার্তা (লগআউট অবস্থায় সাপোর্ট চ্যাট খোলে না)
    await pool.query(`ALTER TABLE password_reset_requests
      ADD COLUMN IF NOT EXISTS user_note TEXT,
      ADD COLUMN IF NOT EXISTS note_at TIMESTAMPTZ;`);
    console.log('✅ password_reset_requests ready');

    // ==================== Game provider credentials set from the admin panel (encrypted) ====================
    await pool.query(`
      CREATE TABLE IF NOT EXISTS provider_settings (
        env_key    TEXT PRIMARY KEY,
        value      TEXT NOT NULL,
        is_secret  BOOLEAN NOT NULL DEFAULT FALSE,
        updated_by INTEGER,
        updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
      );`);
    console.log('✅ provider_settings ready');

    // ==================== Does a game open? (services/gameLaunchStatus.js) ====================
    // Last launch result per game: real player launches + the admin "check popular games" run.
    // The home page's popular row shows only games whose last launch worked.
    await pool.query(`
      CREATE TABLE IF NOT EXISTS game_launch_status (
        provider         TEXT NOT NULL,
        provider_game_id TEXT NOT NULL,
        ok               BOOLEAN NOT NULL,
        error            TEXT,
        source           TEXT NOT NULL,
        checked_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        PRIMARY KEY (provider, provider_game_id)
      );`);
    console.log('✅ game_launch_status ready');

    // ==================== VIP আপগ্রেড বোনাসের স্ক্র্যাচ কার্ড (services/vip.js) ====================
    // লেভেল পূরণে টাকা সাথে সাথে নয় — কার্ড তৈরি হয়; ইউজার ঘষলে (claimed_at) টাকা জমা হয়।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS vip_scratch_cards (
        id          SERIAL PRIMARY KEY,
        user_id     INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        to_level    INTEGER NOT NULL,
        level_name  TEXT,
        amount      NUMERIC(14,2) NOT NULL,
        created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        claimed_at  TIMESTAMPTZ,
        UNIQUE (user_id, to_level)
      );`);
    console.log('✅ vip_scratch_cards ready');

    // ==================== এজেন্ট সিস্টেম (services/agents.js) ====================
    // এজেন্ট আলাদা টেবিলে — users-এ নয়, তাই এজেন্টের লগইন মূল সাইটে কাজ করে না।
    // link_code: এজেন্টের নিজের লিংক (/ag/<code>); শুধু সেই লিংকেই তার লগইন চলে।
    // session_version: ব্লক/পাসওয়ার্ড বদলালে বাড়ে — পুরনো সব সেশন সাথে সাথে বাতিল।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS agents (
        id               SERIAL PRIMARY KEY,
        username         TEXT NOT NULL,
        password_hash    TEXT NOT NULL,
        link_code        TEXT NOT NULL UNIQUE,
        balance          NUMERIC(14,2) NOT NULL DEFAULT 0 CHECK (balance >= 0),
        is_blocked       BOOLEAN NOT NULL DEFAULT false,
        session_version  INTEGER NOT NULL DEFAULT 1,
        created_by       INTEGER REFERENCES users(id) ON DELETE SET NULL,
        created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        last_login_at    TIMESTAMPTZ
      );`);
    await pool.query('CREATE UNIQUE INDEX IF NOT EXISTS agents_username_lower_uq ON agents (LOWER(username))');
    // এজেন্ট ডিলিট = সফট ডিলিট (লেজার/ইতিহাস থাকে; লগইন, লিংক, তালিকা থেকে বাদ)
    await pool.query('ALTER TABLE agents ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMPTZ');
    // এজেন্টের ব্যালেন্সের প্রতিটা নড়াচড়া — অ্যাডমিন দিল/নিল, এজেন্ট ইউজারকে দিল/নিল।
    // amount সবসময় ধনাত্মক; দিক বোঝায় kind। balance_after = লেনদেনের পর এজেন্টের ব্যালেন্স।
    await pool.query(`
      CREATE TABLE IF NOT EXISTS agent_ledger (
        id             BIGSERIAL PRIMARY KEY,
        agent_id       INTEGER NOT NULL REFERENCES agents(id) ON DELETE CASCADE,
        kind           TEXT NOT NULL CHECK (kind IN ('admin_credit','admin_debit','user_credit','user_debit')),
        amount         NUMERIC(14,2) NOT NULL CHECK (amount > 0),
        balance_after  NUMERIC(14,2) NOT NULL,
        user_id        INTEGER REFERENCES users(id) ON DELETE SET NULL,
        admin_id       INTEGER REFERENCES users(id) ON DELETE SET NULL,
        note           TEXT,
        created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
      );`);
    await pool.query('CREATE INDEX IF NOT EXISTS agent_ledger_agent_idx ON agent_ledger (agent_id, created_at DESC)');
    console.log('✅ agents ready');

    // এজেন্ট-ইউজার: users.agent_id (NULL = সাধারণ ইউজার)। এজেন্টের সব ইউজারের লগইন লিংক
    // /p/<user_link_code> — এজেন্টের নিজের লিংক (/ag/...) থেকে আলাদা, যাতে ইউজার এজেন্টের লগইন পেজ না পায়।
    await pool.query('ALTER TABLE users ADD COLUMN IF NOT EXISTS agent_id INTEGER REFERENCES agents(id) ON DELETE RESTRICT');
    await pool.query('CREATE INDEX IF NOT EXISTS idx_users_agent_id ON users (agent_id) WHERE agent_id IS NOT NULL');
    // কে ব্যান করেছে: এজেন্ট নিজের ব্লক তুলতে পারে, অ্যাডমিনের ব্যান নয়। কলাম প্রথমবার যোগ হলে পুরনো ব্যানের মালিক অ্যাডমিন লগ থেকে।
    if (!(await pool.query("SELECT 1 FROM information_schema.columns WHERE table_schema = 'public' AND table_name = 'users' AND column_name = 'banned_by_agent'")).rowCount) {
      await pool.query('ALTER TABLE users ADD COLUMN IF NOT EXISTS banned_by_agent BOOLEAN NOT NULL DEFAULT false');
      await pool.query(`UPDATE users u SET banned_by_agent = true
        WHERE u.agent_id IS NOT NULL AND u.is_banned AND u.deleted_at IS NULL
          AND NOT EXISTS (SELECT 1 FROM admin_logs l WHERE l.action_type = 'USER_BAN' AND l.details LIKE '%(#' || u.id || ')%')`);
    }
    await pool.query('ALTER TABLE agents ADD COLUMN IF NOT EXISTS user_link_code TEXT');
    for (const a of (await pool.query('SELECT id FROM agents WHERE user_link_code IS NULL')).rows) {
      await pool.query('UPDATE agents SET user_link_code = $1 WHERE id = $2 AND user_link_code IS NULL', [require('./services/agents').newLinkCode(), a.id]);
    }
    await pool.query('CREATE UNIQUE INDEX IF NOT EXISTS agents_user_link_code_uq ON agents (user_link_code)');
    await pool.query('ALTER TABLE agents ALTER COLUMN user_link_code SET NOT NULL');
    console.log('✅ agent users ready');

    // পেমেন্ট কমিশন ও অ্যাডমিনের Telegram সংযোগ (শুধু নতুন কলাম; পুরোনো সারি অপরিবর্তিত)
    await pool.query(`ALTER TABLE payment_requests ADD COLUMN IF NOT EXISTS fee_amount NUMERIC(14,2) NOT NULL DEFAULT 0`);
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS telegram_user_id BIGINT`);
    await pool.query(`CREATE UNIQUE INDEX IF NOT EXISTS uq_users_telegram_user_id ON users(telegram_user_id) WHERE telegram_user_id IS NOT NULL`);

    // পাসওয়ার্ড রিসেট ও উইথড্র-সুরক্ষা (শুধু নতুন কলাম/সেটিং; পুরোনো ডেটা অপরিবর্তিত)
    const prCol = await pool.query(
      `SELECT 1 FROM information_schema.columns
        WHERE table_schema = current_schema() AND table_name = 'users' AND column_name = 'password_direct_reset_at'`);
    await pool.query(`ALTER TABLE users
      ADD COLUMN IF NOT EXISTS password_reset_at TIMESTAMPTZ,
      ADD COLUMN IF NOT EXISTS password_direct_reset_at TIMESTAMPTZ,
      ADD COLUMN IF NOT EXISTS withdraw_pin_admin_reset_at TIMESTAMPTZ`);
    if (prCol.rowCount === 0) {
      // একবারই (কলাম প্রথম তৈরি হওয়ার সময়): আগের সরাসরি-রিসেটের সময় অডিট লগ থেকে নতুন কলামে তোলা
      await pool.query(`UPDATE users u SET password_direct_reset_at = a.at
        FROM (SELECT actor_id, MAX(created_at) AS at FROM audit_logs
               WHERE action = 'PASSWORD_RESET_COMPLETED' AND details::text LIKE '%"direct"%' AND actor_id IS NOT NULL
               GROUP BY actor_id) a
        WHERE a.actor_id::text = u.id::text`);
    }
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS post_reset_hold_cleared_at TIMESTAMPTZ`);
    await pool.query(`INSERT INTO site_settings (key, value) VALUES ('post_reset_hold_hours', '0'), ('commission_enforcement_enabled', 'false')
      ON CONFLICT (key) DO NOTHING`);
    // একবারই: আগের ডিফল্ট ২৪ → ০। মার্কার থাকলে আর ছোঁয়া হয় না, তাই পরে অ্যাডমিন বদলালে সেটাই থাকে।
    const holdOff = await pool.query(
      `INSERT INTO site_settings (key, value) VALUES ('post_reset_hold_off_applied', '1') ON CONFLICT (key) DO NOTHING RETURNING key`);
    if (holdOff.rowCount) await pool.query(`UPDATE site_settings SET value = '0' WHERE key = 'post_reset_hold_hours'`);
    // একবারই: উইথড্রর আগে KYC বন্ধ (মালিকের সিদ্ধান্ত)। পরে অ্যাডমিন চালু করলে সেটাই থাকে।
    const kycOff = await pool.query(
      `INSERT INTO site_settings (key, value) VALUES ('kyc_withdraw_off_applied', '1') ON CONFLICT (key) DO NOTHING RETURNING key`);
    if (kycOff.rowCount) {
      await pool.query(`INSERT INTO site_settings (key, value) VALUES ('kyc_required_for_withdrawal', '0') ON CONFLICT (key) DO UPDATE SET value = '0', updated_at = NOW()`);
    }
    console.log('✅ password reset policy columns ready');

    // ট্রান্সফার-ওয়ালেট গেম: প্রতি ইউজারে এক লক, আর গেম থেকে টাকা ফেরানোর অবস্থা (শুধু নতুন টেবিল)
    await pool.query(`
      CREATE TABLE IF NOT EXISTS wallet_move_locks (
        user_id    INTEGER PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
        token      TEXT NOT NULL,
        expires_at TIMESTAMPTZ NOT NULL
      );
      CREATE TABLE IF NOT EXISTS game_balance_returns (
        user_id          INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        provider         VARCHAR(30) NOT NULL,
        launched_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
        arrived_at       TIMESTAMPTZ,
        observed_balance NUMERIC(14,2),
        observed_at      TIMESTAMPTZ,
        last_attempt_at  TIMESTAMPTZ,
        next_check_at    TIMESTAMPTZ,
        last_result      VARCHAR(30),
        PRIMARY KEY (user_id, provider)
      );
      CREATE INDEX IF NOT EXISTS idx_game_balance_returns_due ON game_balance_returns (next_check_at) WHERE arrived_at IS NOT NULL;`);
    console.log('✅ game balance return tables ready');

    // রোল ছাড়া পুরনো অ্যাডমিনরা এতদিন পূর্ণ ক্ষমতা পেত; একবারই তাদের সেই ক্ষমতা স্পষ্ট super_admin রোল হিসেবে বসে।
    // এরপর রোল ছাড়া অ্যাডমিনের কোনো permission নেই (services/rbac.js), তাই মার্কার থাকলে আর চলে না।
    await pool.query(`
      WITH once AS (
        INSERT INTO site_settings (key, value) VALUES ('legacy_admin_roles_assigned', '1') ON CONFLICT (key) DO NOTHING RETURNING key
      )
      UPDATE users SET role_key = 'super_admin'
       WHERE role = 'admin' AND role_key IS NULL AND EXISTS (SELECT 1 FROM once)
    `);

    // এজেন্ট লগইনের 2FA (services/agents.js)
    await pool.query(`ALTER TABLE agents ADD COLUMN IF NOT EXISTS totp_secret TEXT`);
    await pool.query(`ALTER TABLE agents ADD COLUMN IF NOT EXISTS totp_enabled BOOLEAN NOT NULL DEFAULT false`);
    await pool.query(`ALTER TABLE agents ADD COLUMN IF NOT EXISTS totp_last_used_step BIGINT`);

    // টাকার অ্যাডমিন কাজের আগে সাম্প্রতিক 2FA (middleware/requireRecentAdmin2FA.js)
    await pool.query(`ALTER TABLE users ADD COLUMN IF NOT EXISTS admin_2fa_verified_at TIMESTAMPTZ`);

    // দৈনিক ব্যালেন্স বনাম লেজার মিলানো (services/moneyWatch.js)
    await pool.query(`CREATE TABLE IF NOT EXISTS balance_checks (
      user_id INTEGER PRIMARY KEY,
      diff NUMERIC(16,2) NOT NULL,
      checked_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
    )`);

    // রিসেট কোড দেখা ও PIN রিসেট/হোল্ড তোলা কে করেছে (services/securityResetGuard.js)
    await pool.query(`CREATE TABLE IF NOT EXISTS security_reset_actions (
      id BIGSERIAL PRIMARY KEY,
      user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
      admin_id INTEGER,
      action TEXT NOT NULL CHECK (action IN ('code_viewed', 'pin_reset', 'hold_cleared')),
      created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
    )`);
    await pool.query('CREATE INDEX IF NOT EXISTS idx_security_reset_actions_user ON security_reset_actions (user_id, admin_id)');

    // ফোনের এক ফরম্যাট ও পরিচয়ের unique index (services/identityAudit.js)
    await require('./services/identityAudit').applyIdentityRules(pool);

    // Redis ছাড়া রেট-লিমিটের হিসাব (services/rateLimitStore.js)
    await pool.query('CREATE TABLE IF NOT EXISTS rate_limits (key TEXT PRIMARY KEY, hits INTEGER NOT NULL, reset_at TIMESTAMPTZ NOT NULL)');
    await pool.query('CREATE INDEX IF NOT EXISTS idx_rate_limits_reset_at ON rate_limits (reset_at)');

    // সেশন (app.js, connect-pg-simple): সীমিত ইউজার নিজে টেবিল বানাতে পারে না, তাই এখানে। গঠন ওই প্যাকেজের table.sql-এর মতোই
    await pool.query('CREATE TABLE IF NOT EXISTS user_sessions (sid VARCHAR PRIMARY KEY, sess JSON NOT NULL, expire TIMESTAMP(6) NOT NULL)');
    await pool.query('CREATE INDEX IF NOT EXISTS "IDX_session_expire" ON user_sessions (expire)');

    // অ্যাপের সীমিত ডাটাবেস ইউজার নিজে টেবিল বানাতে পারে না (services/securityShield.js)
    await pool.query(`CREATE TABLE IF NOT EXISTS firewall_bans (
      ip TEXT PRIMARY KEY,
      until TIMESTAMPTZ NOT NULL,
      reason TEXT,
      offenses INT NOT NULL DEFAULT 1,
      updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
    )`);

    // SMS মিলিয়ে ডিপোজিট অটো-অ্যাপ্রুভ (docs/SMS_DEPOSIT.md)
    await require('./services/smsDeposit/schema').applySmsSchema(pool);

    // অ্যাপের সীমিত ইউজার লগ ও টাকার খাতা শুধু লিখতে ও পড়তে পারে
    await require('./services/logPrivileges').protectLogTables(pool);
    // RLS_TABLES-এর টেবিলে সারি-ভিত্তিক সুরক্ষা চালু, বাকিগুলোয় বন্ধ
    await require('./services/rowSecurity').applyRowSecurity(pool);

  } catch (err) {
    // PHASE 2 fix: আগে error গিলে ফেলা হত, ফলে caller (server.js) migration
    // ব্যর্থ হওয়ার পরেও "migration done" ছাপত এবং broken schema নিয়ে listen করত।
    // এখন state রেকর্ড করে error rethrow করা হয় — fail-closed।
    console.error("❌ Migration error:", err.message);
    try { require('./services/startupState').markMigrationsFailed(err); } catch (e) { /* non-blocking */ }
    throw err;
  }

  try { require('./services/startupState').markMigrationsCompleted(); } catch (e) { /* non-blocking */ }
}

/** MIGRATION_DATABASE_URL থাকলে migration সেই ইউজারে চলে, অ্যাপ চলে DATABASE_URL-এর সীমিত ইউজারে (scripts/sql/app_role.sql) */
function ownerPool() {
  const url = (process.env.MIGRATION_DATABASE_URL || '').trim();
  if (!url || url === process.env.DATABASE_URL) return null;
  return new Pool({ connectionString: url, ssl: resolveSslConfig(), max: 1, connectionTimeoutMillis: 10000 });
}

async function runMigrations() {
  const owner = ownerPool();
  try { await runLocked(owner || appPool); } finally { if (owner) await owner.end().catch(() => {}); }
}

async function runLocked(source) {
  const timeoutMs = parseInt(process.env.MIGRATION_LOCK_TIMEOUT_MS || '120000', 10);
  let client = null;
  let locked = false;
  try {
    client = await source.connect();
    await acquireMigrationLock(client, timeoutMs);
    locked = true;
    await applyMigrations(singleConnectionPool(client));
  } catch (err) {
    if (!locked) {
      // applyMigrations নিজের ব্যর্থতা নিজেই রেকর্ড করে; এখানে শুধু লক/কানেকশন ব্যর্থতা
      console.error('❌ Migration error:', err.message);
      try { require('./services/startupState').markMigrationsFailed(err); } catch (e) { /* non-blocking */ }
    }
    throw err;
  } finally {
    if (client) {
      let discard = false;
      if (locked) {
        try {
          const r = await client.query('SELECT pg_advisory_unlock($1::bigint) AS unlocked', [MIGRATION_LOCK_KEY]);
          if (!r.rows[0] || r.rows[0].unlocked !== true) discard = true;
        } catch (e) {
          discard = true; // কানেকশন নষ্ট — destroy করলে সার্ভার সেশন লক নিজেই ছেড়ে দেয়
        }
      }
      client.release(discard ? new Error('migration lock release failed') : undefined);
    }
  }
}

module.exports = runMigrations;
module.exports.MIGRATION_LOCK_KEY = MIGRATION_LOCK_KEY;
