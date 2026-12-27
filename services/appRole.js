// services/appRole.js
// মালিক শুধু APP_DB_PASSWORD বসান; DATABASE_URL-এ (মালিক ইউজারের ঠিকানা) হাত দিতে হয় না।
// বুটের শুরুতে (db.js → connectDB) মালিক-সংযোগ দিয়ে সীমিত ইউজার livo_app তৈরি বা হালনাগাদ হয়
// (scripts/sql/app_role.sql), তাতে ঢুকে দেখা হয়, তারপর অ্যাপের পুল সেই ইউজারে যায়। migration চলে মালিকে।
//
//   • APP_DB_PASSWORD না থাকলে কিছুই বদলায় না।
//   • কোনো ধাপ ব্যর্থ হলে সাইট মালিক-সংযোগেই চলে, সারি-ভিত্তিক সুরক্ষা (RLS) বন্ধ থাকে, আর লাল সতর্কতা আসে
//     (সার্ভার লগে ও অ্যাডমিনের সিকিউরিটি পাতায়)। কখনো throw করে না।
//   • পাসওয়ার্ড বা ঠিকানা কখনো লগে বা ফেরত মানে যায় না।
const fs = require('node:fs');
const path = require('node:path');

const DEFAULT_ROLE = 'livo_app';
// অক্ষর ও সংখ্যা ছাড়া কিছু নয়: ঠিকানায় (URL) বসালে ভাঙে না, SQL-এও নিরাপদ
const PASSWORD_OK = /^[A-Za-z0-9]{32,128}$/;
const ROLE_OK = /^[a-z_][a-z0-9_]{0,57}$/; // `<নাম>_logs`-ও ৬৩ অক্ষরে আঁটে

const userOf = (url) => { try { return decodeURIComponent(new URL(url).username); } catch { return ''; } };

/** app_role.sql, psql-এর নিজস্ব অংশ (\set, :app_password) বদলে */
function buildSql(role, password) {
  if (!ROLE_OK.test(role) || !PASSWORD_OK.test(password)) throw new Error('role বা পাসওয়ার্ডের ধরন ঠিক নয়');
  return fs.readFileSync(path.join(__dirname, '..', 'scripts', 'sql', 'app_role.sql'), 'utf8')
    .split('\n').filter((l) => !l.startsWith('\\')).join('\n')
    .replaceAll('livo_app', role).replace(':app_password', () => `'${password}'`);
}

let warning = null;
/** সীমিত ইউজার বসানো যায়নি এমন হলে কারণ, নইলে null (services/securityStatus.js) */
const currentWarning = () => warning;
function redAlert(reason) {
  warning = reason;
  console.error(`\x1b[31m🔴 সতর্কতা: সীমিত ডাটাবেস ইউজার চালু হয়নি (${reason})। সাইট মালিক-সংযোগে চলছে, সারি-ভিত্তিক সুরক্ষা (RLS) বন্ধ।\x1b[0m`);
}

const TRANSIENT = /^(08|57P|53)|^(ECONN|ETIMEDOUT|EHOSTUNREACH|ENETUNREACH|ENOTFOUND|EAI_AGAIN|EPIPE)/;
const isTransient = (e) => TRANSIENT.test(String((e && e.code) || '')) || /timeout|terminated/i.test(String((e && e.message) || ''));
const codeOf = (e) => (e && /^[A-Z0-9_]{3,40}$/.test(String(e.code)) ? String(e.code) : 'অজানা');

async function withPool(connectionString, fn) {
  const { Pool } = require('pg');
  const p = new Pool({ connectionString, ssl: require('../db').resolveSslConfig(), max: 1, connectionTimeoutMillis: 10000 });
  p.on('error', () => {});
  try { return await fn(p); } finally { await p.end().catch(() => {}); }
}

/** একটাই transaction-এ: role ও অনুমতি, সাথে লগ ও টাকার খাতার সুরক্ষা (GRANT ALL-এর ফাঁকে যেন খুলে না যায়) */
async function createRole(ownerUrl, role, password) {
  await withPool(ownerUrl, async (owner) => {
    const c = await owner.connect();
    try {
      await c.query('BEGIN');
      // web ও worker একসাথে উঠলে, বা অন্য প্রসেসে migration চললে, পালা করে
      await c.query("SELECT set_config('lock_timeout', '120s', true)");
      await c.query('SELECT pg_advisory_xact_lock($1::bigint)', [require('../migrations').MIGRATION_LOCK_KEY]);
      await c.query(buildSql(role, password));
      await require('./logPrivileges').lockAppendOnly(c, role);
      await c.query('COMMIT');
    } catch (e) {
      await c.query('ROLLBACK').catch(() => {});
      throw e;
    } finally { c.release(); }
  });
}

/** সীমিত ইউজারে সত্যিই ঢোকা যায়, আর তার বাড়তি কোনো ক্ষমতা নেই (RLS এড়ানো, role বা ডাটাবেস বানানো) */
async function verifyLogin(appUrl, role) {
  await withPool(appUrl, async (p) => {
    const r = (await p.query('SELECT current_user AS u, rolsuper OR rolbypassrls OR rolcreatedb OR rolcreaterole AS strong FROM pg_roles WHERE rolname = current_user')).rows[0];
    if (!r || r.u !== role || r.strong) throw Object.assign(new Error('role'), { code: 'ROLE_NOT_LIMITED' });
  });
}

/**
 * সীমিত ইউজার তৈরি করে env-এর ঠিকানা দুটো বসায়: DATABASE_URL = সীমিত, MIGRATION_DATABASE_URL = মালিক।
 * ব্যর্থ হলে DATABASE_URL = মালিক, MIGRATION_DATABASE_URL নেই। env শুধু এই প্রসেসের; হোস্টিং-এর সেটিং বদলায় না।
 * @returns {Promise<{ok:boolean, role?:string, skipped?:string, error?:string}>}
 */
async function ensureAppRole(env = process.env, { retries = 5, delayMs = 5000 } = {}) {
  warning = null;
  if (env.LIVO_SCHEMA === '1') { warning = env.LIVO_ROLE_WARNING || null; return { ok: !warning, skipped: 'Rust' }; } // server-rs/src/schema.rs
  const password = String(env.APP_DB_PASSWORD || '').trim();
  if (!password) return { ok: false, skipped: 'APP_DB_PASSWORD সেট নেই' };

  const ownerUrl = String(env.MIGRATION_DATABASE_URL || '').trim() || String(env.DATABASE_URL || '').trim();
  const fail = (reason) => {
    env.DATABASE_URL = ownerUrl;
    delete env.MIGRATION_DATABASE_URL;
    redAlert(reason);
    return { ok: false, error: reason };
  };
  if (!PASSWORD_OK.test(password)) return fail('APP_DB_PASSWORD: ৩২ বা বেশি অক্ষর দিন, শুধু ইংরেজি অক্ষর ও সংখ্যা');
  const role = String(env.APP_DB_USER || '').trim() || DEFAULT_ROLE;
  if (!ROLE_OK.test(role)) return fail('APP_DB_USER-এর নাম ঠিক নয়');
  if (!userOf(ownerUrl) || role === userOf(ownerUrl)) return fail('মালিক ইউজার ও সীমিত ইউজার আলাদা নয়');

  for (let left = retries; ; left--) {
    try {
      const u = new URL(ownerUrl);
      u.username = role;
      u.password = password;
      await createRole(ownerUrl, role, password);
      await verifyLogin(u.toString(), role);
      env.DATABASE_URL = u.toString();
      env.MIGRATION_DATABASE_URL = ownerUrl;
      console.log(`✅ সীমিত ডাটাবেস ইউজার "${role}" প্রস্তুত, অ্যাপ এতেই চলবে`);
      return { ok: true, role };
    } catch (e) {
      // ডাটাবেস তখনো না উঠলে অপেক্ষা; অনুমতির মতো স্থায়ী ভুলে নয়। ভুলের লেখা লগে যায় না, শুধু কোড
      if (left <= 1 || !isTransient(e)) return fail(`কোড ${codeOf(e)}`);
      await new Promise((r) => setTimeout(r, delayMs));
    }
  }
}

module.exports = { ensureAppRole, buildSql, currentWarning, PASSWORD_OK, DEFAULT_ROLE };
