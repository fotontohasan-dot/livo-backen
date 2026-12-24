const { Pool } = require('pg');
const { isStaging } = require('./utils/stagingGuard');

// ==================== SSL কনফিগারেশন (এনভায়রনমেন্ট-সচেতন) ====================
// আগে এখানে `ssl: { rejectUnauthorized: false }` হার্ডকোড করা ছিল, অর্থাৎ pg সবসময় SSL
// হ্যান্ডশেক করার চেষ্টা করত। ম্যানেজড প্রোডাকশন ডাটাবেসে (Render/Heroku/RDS) এটাই দরকার,
// কিন্তু GitHub Actions-এর `postgres:16` সার্ভিস কন্টেইনারে SSL ডিফল্টভাবে বন্ধ থাকে —
// ফলে CI-তে টেস্ট শুরু হওয়ার আগেই মাইগ্রেশন ধাপে ব্যর্থ হতো:
//     Migration error: The server does not support SSL connections
// (লোকাল Ubuntu-র postgres প্যাকেজে `ssl = on` ডিফল্ট, তাই লোকালি সমস্যাটা ধরা পড়ত না।)
//
// এখন:
//   • DATABASE_SSL স্পষ্টভাবে সেট করা থাকলে সেটাই চূড়ান্ত (true/false) — যেকোনো এনভায়রনমেন্টে
//     ম্যানুয়ালি ওভাররাইড করার সুযোগ থাকে।
//   • NODE_ENV=test (লোকাল টেস্ট ও CI) হলে SSL বন্ধ — লোকাল/সার্ভিস-কন্টেইনার ডাটাবেস
//     প্লেইন TCP-তেই চলে।
//   • বাকি সব ক্ষেত্রে (production সহ) আগের আচরণ অপরিবর্তিত।
// TLS সার্টিফিকেট যাচাই।
//
// আগে সব ক্ষেত্রেই `{ rejectUnauthorized: false }` ছিল — অর্থাৎ কানেকশন
// এনক্রিপ্টেড হতো, কিন্তু সার্ভার আসলেই আমাদের ডাটাবেস কি না তা কখনো যাচাই
// হতো না। ফলে MITM বা rogue এন্ডপয়েন্ট পুরো ট্রাফিক (ক্রেডেনশিয়াল সহ) পড়তে
// পারত এবং TLS থাকা সত্ত্বেও কেউ টের পেত না।
//
// এখন প্রোডাকশনে যাচাই চালু। কিছু ম্যানেজড হোস্ট (যেমন Render-এর ইন্টারনাল
// PostgreSQL) self-signed সার্টিফিকেট দেয় — সেক্ষেত্রে DATABASE_CA_CERT-এ CA
// সার্টিফিকেট দিলে যাচাই ওই CA-র বিপরীতে হবে।
//
// DATABASE_SSL_INSECURE=true: শুধু staging-এ চলে (সতর্কবার্তাসহ)। প্রোডাকশনে
// (NODE_ENV=production ও staging নয়) চালু থাকলে বুট ব্যর্থ হয়।
function resolveSslConfig() {
  const explicit = (process.env.DATABASE_SSL || '').trim().toLowerCase();
  if (explicit === 'false' || explicit === '0' || explicit === 'off') return false;

  if (process.env.NODE_ENV === 'test') return false;

  const isProduction = process.env.NODE_ENV === 'production';
  const ca = (process.env.DATABASE_CA_CERT || '').trim();
  const insecure = (process.env.DATABASE_SSL_INSECURE || '').trim().toLowerCase();
  const allowInsecure = insecure === 'true' || insecure === '1' || insecure === 'on';

  if (isProduction && allowInsecure) {
    // প্রোডাকশন (staging নয়): অনিরাপদ TLS অনুমোদিত নয় — বুট ব্যর্থ হবে।
    if (!isStaging()) {
      throw new Error('DATABASE_SSL_INSECURE প্রোডাকশনে অনুমোদিত নয় — ভ্যারিয়েবলটি মুছুন এবং DATABASE_CA_CERT বা সঠিক sslmode ব্যবহার করুন।');
    }
    // staging: শুধু সতর্কতা।
    console.warn('⚠️ DATABASE_SSL_INSECURE চালু — ডাটাবেস TLS সার্টিফিকেট যাচাই করা হচ্ছে না (MITM ঝুঁকি)। শুধু staging-এ অনুমোদিত।');
    return { rejectUnauthorized: false };
  }

  if (ca) return { rejectUnauthorized: true, ca };

  // staging (APP_ENV/NODE_ENV=staging): Render-এর DB self-signed সার্টিফিকেট দেয়, তাই
  // "self-signed certificate" এরর এড়াতে যাচাই বন্ধ। প্রোডাকশন এতে প্রভাবিত নয় (নিচে strict)।
  // চাইলে DATABASE_CA_CERT দিলে staging-ও যাচাইসহ চলবে (উপরের লাইন)।
  if (isStaging()) {
    console.warn('⚠️ staging: ডাটাবেস TLS সার্টিফিকেট যাচাই বন্ধ (rejectUnauthorized: false) — শুধু staging-এর জন্য।');
    return { rejectUnauthorized: false };
  }

  if (isProduction) return { rejectUnauthorized: true };

  // ডেভেলপমেন্ট: লোকাল/স্টেজিং সার্টিফিকেট প্রায়ই self-signed, তাই যাচাই শিথিল।
  return { rejectUnauthorized: false };
}

// ==================== কানেকশন পুল অপ্টিমাইজেশন (Render-সচেতন) ====================
// একাধিক ওয়েব ইনস্ট্যান্স (Instance A ও B) ও ব্যাকগ্রাউন্ড ওয়ার্কার চলার সময়
// মোট কানেকশন সংখ্যা যাতে Render PostgreSQL-এর সীমা (Starter tier-এ ১০০) অতিক্রম না করে:
//   - Web Instance A: সর্বোচ্চ ১০ (DB_POOL_MAX=10)
//   - Web Instance B: সর্বোচ্চ ১০ (DB_POOL_MAX=10)
//   - Background Worker: সর্বোচ্চ ৫ (DB_POOL_MAX=5)
//   মোট সর্বোচ্চ = ২৫ কানেকশন (নিরাপদ সীমার অনেক ভেতরে)।
const poolMax = parseInt(process.env.DB_POOL_MAX || '10', 10);
const idleTimeoutMillis = parseInt(process.env.DB_IDLE_TIMEOUT_MS || '30000', 10);
const connectionTimeoutMillis = parseInt(process.env.DB_CONNECTION_TIMEOUT_MS || '5000', 10);

const pool = new Pool({
  connectionString: process.env.DATABASE_URL,
  ssl: resolveSslConfig(),
  max: poolMax,
  idleTimeoutMillis: idleTimeoutMillis,
  connectionTimeoutMillis: connectionTimeoutMillis,
  // ম্যানেজড হোস্টে (Render ইত্যাদি) নিষ্ক্রিয় TCP কানেকশন মাঝপথে কেটে দেওয়া হয়। keepAlive
  // থাকলে কানেকশন সজীব থাকে এবং কাটা কানেকশন দ্রুত ধরা পড়ে।
  keepAlive: true,
  keepAliveInitialDelayMillis: 10000
});

// নিষ্ক্রিয় (idle) ক্লায়েন্টে এরর এলে pg পুল 'error' ইভেন্ট ছোঁড়ে। কোনো লিসনার না থাকলে সেটা
// uncaughtException হয়ে যেত, আর server.js তখন প্রসেস রিস্টার্ট করে দেয় — ফলে ডাটাবেস
// কানেকশন কেটে গেলেই সাইট কিছুক্ষণের জন্য ডাউন হতো (সেশন স্টোরও এই পুল ব্যবহার করে,
// তাই ইউজাররা হঠাৎ লগইন পেজে ফেরত যেতে পারত)। এখন এরর লগ হয়, পুল পরের রিকোয়েস্টে নতুন
// কানেকশন নেয়, প্রসেস চালু থাকে।
pool.on('error', (err) => {
  console.error('[pg-pool] idle client error (প্রসেস চালু আছে):', err.message);
});

// সারি-ভিত্তিক সুরক্ষা চালু থাকলে (RLS_TABLES) প্রতিটা কোয়েরির আগে কার সারি তা বসে
const { guardPool } = require('./services/rowSecurity');
guardPool(pool);

/** বুটে DATABASE_URL বদলালে (services/appRole.js) পুলকে নতুন ঠিকানায় নেয়; পুরনো ঠিকানার কোনো সংযোগ থাকে না */
async function useDatabaseUrl() {
  if (pool.options.connectionString === process.env.DATABASE_URL) return;
  pool.options.connectionString = process.env.DATABASE_URL;
  for (let i = 0; pool.totalCount > 0 && i < 100; i++) {
    while (pool.idleCount > 0) (await pool.connect()).release(true);
    if (pool.totalCount > 0) await new Promise((r) => setTimeout(r, 50));
  }
  guardPool(pool);
}

const connectDB = async () => {
  // PHASE 2 fix: DATABASE_URL না থাকলে বা DB unreachable হলে আগে function টি
  // স্বাভাবিকভাবে return করত, ফলে server.js "PostgreSQL connected successfully"
  // ছাপত এবং DB ছাড়াই route চালু করে দিত (fake success)। এখন fail-closed।
  if (!process.env.DATABASE_URL) {
    throw new Error('DATABASE_URL is not set — refusing to start without a database');
  }
  // APP_DB_PASSWORD থাকলে সীমিত ইউজার তৈরি হয় ও পুল তাতে যায়; ব্যর্থ হলে মালিক-সংযোগেই থাকে (services/appRole.js)
  await require('./services/appRole').ensureAppRole();
  await useDatabaseUrl();
  let retries = 5;
  while (retries > 0) {
    try {
      await pool.query('SELECT 1');
      console.log('✅ PostgreSQL connected successfully');
      try { require('./services/startupState').markDbConnected(); } catch (e) { /* non-blocking */ }
      return;
    } catch (error) {
      retries--;
      console.error(`❌ PostgreSQL connection error (${5 - retries}/5):`, error.message);
      if (retries === 0) {
        throw new Error('PostgreSQL connection failed after 5 attempts: ' + error.message);
      }
      console.log(`⏳ Retrying in 5 seconds...`);
      await new Promise(res => setTimeout(res, 5000));
    }
  }
};

module.exports = { pool, connectDB, resolveSslConfig };
