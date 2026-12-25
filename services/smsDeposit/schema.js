// services/smsDeposit/schema.js
// SMS মিলিয়ে ডিপোজিট অটো-অ্যাপ্রুভের টেবিল (migrations.js থেকে চলে)। বারবার চালানো নিরাপদ।
// টাকা NUMERIC, সময় TIMESTAMPTZ। টেবিলগুলোয় ইউজারের ব্রাউজার-পথ বন্ধ (services/rowSecurity.js)।

const TABLES = [
  `CREATE TABLE IF NOT EXISTS sms_devices (
    id SERIAL PRIMARY KEY,
    device_uid UUID NOT NULL UNIQUE,
    name VARCHAR(60) NOT NULL,
    key_enc TEXT,
    status VARCHAR(10) NOT NULL DEFAULT 'active' CHECK (status IN ('active','revoked')),
    last_seen_at TIMESTAMPTZ,
    battery SMALLINT,
    charging BOOLEAN,
    app_version VARCHAR(20),
    queue_count INTEGER,
    permissions_ok BOOLEAN,
    sims JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_by INTEGER REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    revoked_by INTEGER REFERENCES users(id) ON DELETE SET NULL,
    revoked_at TIMESTAMPTZ
  )`,
  `CREATE TABLE IF NOT EXISTS sms_pair_codes (
    id SERIAL PRIMARY KEY,
    selector VARCHAR(8) NOT NULL UNIQUE,
    code_hash CHAR(64) NOT NULL,
    device_name VARCHAR(60) NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0,
    created_by INTEGER REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ NOT NULL,
    used_at TIMESTAMPTZ,
    device_id INTEGER REFERENCES sms_devices(id) ON DELETE SET NULL
  )`,
  `CREATE TABLE IF NOT EXISTS sms_nonces (
    device_id INTEGER NOT NULL REFERENCES sms_devices(id) ON DELETE CASCADE,
    nonce VARCHAR(64) NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (device_id, nonce)
  )`,
  // balance: শিকলের এখনকার ব্যালেন্স; NULL = মালিক এখনো বসাননি। baseline_at: মালিক কখন বসিয়েছেন।
  // links: বসানোর পর কতগুলো SMS মিলেছে (প্রথমটায় অটো নয়)।
  `CREATE TABLE IF NOT EXISTS sms_accounts (
    id SERIAL PRIMARY KEY,
    device_id INTEGER NOT NULL REFERENCES sms_devices(id),
    sim_id VARCHAR(64) NOT NULL,
    sim_slot SMALLINT,
    provider VARCHAR(10) NOT NULL CHECK (provider IN ('bkash','nagad','rocket','upay')),
    payment_method_id INTEGER NOT NULL REFERENCES payment_methods(id),
    account_number VARCHAR(64) NOT NULL,
    account_type VARCHAR(10) NOT NULL CHECK (account_type IN ('agent','personal','merchant')),
    mode VARCHAR(5) NOT NULL DEFAULT 'off' CHECK (mode IN ('off','watch','on')),
    balance NUMERIC(14,2),
    baseline_at TIMESTAMPTZ,
    links INTEGER NOT NULL DEFAULT 0,
    hold BOOLEAN NOT NULL DEFAULT false,
    hold_reason VARCHAR(20),
    hold_at TIMESTAMPTZ,
    sim_ok BOOLEAN NOT NULL DEFAULT true,
    last_sms_at TIMESTAMPTZ,
    created_by INTEGER REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    removed_at TIMESTAMPTZ
  )`,
  // sms_time: SMS-এর ভেতরে লেখা সময়; phone_time: ফোন কখন পেয়েছে; received_at: সার্ভার কখন পেয়েছে
  `CREATE TABLE IF NOT EXISTS sms_records (
    id SERIAL PRIMARY KEY,
    device_id INTEGER NOT NULL REFERENCES sms_devices(id),
    account_id INTEGER REFERENCES sms_accounts(id),
    event_id VARCHAR(64) NOT NULL,
    provider VARCHAR(10) NOT NULL,
    sender VARCHAR(40) NOT NULL,
    format_key VARCHAR(60),
    kind VARCHAR(3) CHECK (kind IN ('in','out')),
    trx_key TEXT,
    customer_number VARCHAR(14),
    amount NUMERIC(14,2),
    fee NUMERIC(14,2),
    commission NUMERIC(14,2),
    balance NUMERIC(14,2),
    delta NUMERIC(14,2),
    sms_time TIMESTAMPTZ,
    phone_time TIMESTAMPTZ NOT NULL,
    received_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    raw_text TEXT,
    source VARCHAR(7) NOT NULL CHECK (source IN ('live','catchup')),
    balance_ok BOOLEAN NOT NULL DEFAULT false,
    chain_state VARCHAR(8) NOT NULL DEFAULT 'excluded' CHECK (chain_state IN ('waiting','linked','orphan','excluded')),
    chain_first BOOLEAN NOT NULL DEFAULT false,
    status VARCHAR(8) NOT NULL DEFAULT 'unused' CHECK (status IN ('unused','used','expired','unknown','conflict')),
    matched_request_id INTEGER REFERENCES payment_requests(id) ON DELETE SET NULL,
    matched_user_id INTEGER,
    auto_approved_at TIMESTAMPTZ,
    would_request_id INTEGER,
    would_approve_at TIMESTAMPTZ
  )`,
  // অফিসিয়াল নমুনা না পাওয়া পর্যন্ত প্রতিটা ফরম্যাট অনিশ্চিত। template_hash: কোডে ফরম্যাট বদলালে আগের নিশ্চিতকরণ বাতিল।
  `CREATE TABLE IF NOT EXISTS sms_formats (
    format_key VARCHAR(60) PRIMARY KEY,
    template_hash CHAR(16) NOT NULL,
    confirmed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    confirmed_by INTEGER REFERENCES users(id) ON DELETE SET NULL,
    record_id INTEGER REFERENCES sms_records(id) ON DELETE SET NULL
  )`,
  `CREATE TABLE IF NOT EXISTS sms_settings (
    id SMALLINT PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    max_per_deposit NUMERIC(14,2) NOT NULL DEFAULT 5000,
    max_user_day NUMERIC(14,2) NOT NULL DEFAULT 20000,
    max_total_day NUMERIC(14,2) NOT NULL DEFAULT 100000,
    senders JSONB NOT NULL DEFAULT '{"bkash":["bKash"],"nagad":["NAGAD"],"rocket":["16216"],"upay":["upay"]}'::jsonb,
    updated_by INTEGER REFERENCES users(id) ON DELETE SET NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  )`,
  // একই সমস্যায় একবারই Telegram: active থাকতে আবার পাঠায় না
  `CREATE TABLE IF NOT EXISTS sms_alerts (
    key TEXT PRIMARY KEY,
    active BOOLEAN NOT NULL DEFAULT true,
    at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  )`,
  // ফোনের অ্যাপের সবশেষ ভার্সন, একটাই সারি (appRelease.js)। ব্যাকআপে যায় না: GitHub Actions আবার দিতে পারে
  `CREATE TABLE IF NOT EXISTS sms_app_release (
    id SMALLINT PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    version INTEGER NOT NULL,
    sha256 CHAR(64) NOT NULL,
    size INTEGER NOT NULL,
    apk BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  )`,
  // খেলোয়াড়দের অ্যাপ (site-app/); সবার জন্য খোলা
  `CREATE TABLE IF NOT EXISTS site_app_release (
    id SMALLINT PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    version INTEGER NOT NULL,
    sha256 CHAR(64) NOT NULL,
    size INTEGER NOT NULL,
    apk BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  )`
];

const INDEXES = [
  'CREATE INDEX IF NOT EXISTS idx_sms_records_void ON sms_records USING GIN (void_trx) WHERE void_trx IS NOT NULL',
  'CREATE UNIQUE INDEX IF NOT EXISTS uniq_sms_accounts_sim ON sms_accounts (device_id, sim_id, provider) WHERE removed_at IS NULL',
  'CREATE UNIQUE INDEX IF NOT EXISTS uniq_sms_accounts_method ON sms_accounts (payment_method_id) WHERE removed_at IS NULL',
  'CREATE UNIQUE INDEX IF NOT EXISTS uniq_sms_records_trx ON sms_records (provider, trx_key)',
  'CREATE UNIQUE INDEX IF NOT EXISTS uniq_sms_records_request ON sms_records (matched_request_id)',
  'CREATE UNIQUE INDEX IF NOT EXISTS uniq_sms_records_event ON sms_records (device_id, event_id)',
  'CREATE INDEX IF NOT EXISTS idx_sms_records_trx ON sms_records (trx_key) WHERE trx_key IS NOT NULL',
  "CREATE INDEX IF NOT EXISTS idx_sms_records_waiting ON sms_records (account_id) WHERE chain_state = 'waiting'",
  "CREATE INDEX IF NOT EXISTS idx_sms_records_unused ON sms_records (phone_time) WHERE status = 'unused'",
  'CREATE INDEX IF NOT EXISTS idx_sms_records_auto ON sms_records (auto_approved_at) WHERE auto_approved_at IS NOT NULL',
  'CREATE INDEX IF NOT EXISTS idx_sms_records_format ON sms_records (format_key, id DESC)',
  'CREATE INDEX IF NOT EXISTS idx_sms_records_received ON sms_records (received_at)',
  'CREATE INDEX IF NOT EXISTS idx_sms_nonces_expires ON sms_nonces (expires_at)',
  // "এই নাম্বার অন্য ইউজারের ডিপোজিটে আছে কি না"
  "CREATE INDEX IF NOT EXISTS idx_payment_requests_deposit_number ON payment_requests (account_number) WHERE type = 'deposit'"
];

// পরে যোগ হওয়া কলাম
const COLUMNS = [
  // শিকলে জোড়া লাগা SMS-গুলোর মধ্যে সবচেয়ে নতুনটা ফোনে কখন এসেছে
  'ALTER TABLE sms_accounts ADD COLUMN IF NOT EXISTS last_linked_at TIMESTAMPTZ',
  // ফেরত, ব্যর্থ বা বাতিল লেখা SMS-এ যে TrxID-গুলো ছিল (ledger.js)
  'ALTER TABLE sms_records ADD COLUMN IF NOT EXISTS void_trx TEXT[]',
  // কোন SIM-এ এসেছে; নাম্বার পরে জুড়লে আগের SMS দিয়ে হিসাব শুরু হয় (ledger.js importHistory)
  'ALTER TABLE sms_records ADD COLUMN IF NOT EXISTS sim_id VARCHAR(64)',
  // ব্যালেন্স ফোনের আগের SMS থেকে নেওয়া, এখনো সরাসরি আসা কোনো SMS-এ মেলেনি
  'ALTER TABLE sms_accounts ADD COLUMN IF NOT EXISTS baseline_auto BOOLEAN NOT NULL DEFAULT false',
  // ফোনে কোন অনুমতি ও সেটিং চালু (health.js); আগের ভার্সনের অ্যাপ পাঠায় না, তখন NULL
  'ALTER TABLE sms_devices ADD COLUMN IF NOT EXISTS checks JSONB',
  // জোড়ার কোডে শেষ চেষ্টার ফল: wrong | expired | locked
  'ALTER TABLE sms_pair_codes ADD COLUMN IF NOT EXISTS last_try VARCHAR(10)',
  'ALTER TABLE sms_pair_codes ADD COLUMN IF NOT EXISTS last_try_at TIMESTAMPTZ',
  // কোনো কোডের সাথেই মেলে না এমন কোড শেষ কখন দেওয়া হয়েছে
  'ALTER TABLE sms_settings ADD COLUMN IF NOT EXISTS unknown_code_at TIMESTAMPTZ',
  // ছদ্মবেশী অনুবাদ অ্যাপের গেট পিনের হ্যাশ (অ্যাডমিন সেট করেন; প্লেইন পিন কখনো যায় না)। null = অ্যাপের ডিফল্ট।
  'ALTER TABLE sms_settings ADD COLUMN IF NOT EXISTS gate_pin_hash CHAR(64)',
  // এই লেনদেনের ঠিক আগের ব্যালেন্স; শিকলে জোড়া লাগলে বসে
  'ALTER TABLE sms_records ADD COLUMN IF NOT EXISTS prev_balance NUMERIC(14,2)',
  // payload: Telegram-এ এখনো না যাওয়া লেখা; গেলে NULL (alerts.js)
  'ALTER TABLE sms_alerts ADD COLUMN IF NOT EXISTS payload JSONB',
  'ALTER TABLE sms_alerts ADD COLUMN IF NOT EXISTS next_try_at TIMESTAMPTZ NOT NULL DEFAULT NOW()'
];

async function applySmsSchema(pool) {
  for (const sql of [...TABLES, ...COLUMNS, ...INDEXES]) await pool.query(sql);
  await pool.query('INSERT INTO sms_settings (id) VALUES (1) ON CONFLICT DO NOTHING');
}

module.exports = { applySmsSchema };
