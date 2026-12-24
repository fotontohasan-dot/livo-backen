// services/appRole.js
// Render ফ্রি প্ল্যানে Shell নেই, তাই scripts/sql/app_role.sql হাতে চালানো যায় না। এই মডিউল
// বুটের সময় (db.js → connectDB-এর শুরুতে) মালিক ইউজারের সংযোগ (MIGRATION_DATABASE_URL) দিয়ে
// সীমিত অ্যাপ-ইউজার (DATABASE_URL-এর ইউজার) একবার তৈরি/হালনাগাদ করে — পাসওয়ার্ড APP_DB_PASSWORD থেকে।
//
// নিরাপত্তা ও fail-safe নীতি:
//   • APP_DB_PASSWORD সেট না থাকলে কিছুই করে না (ডিফল্ট — আচরণ আগের মতোই)।
//   • মালিক-সংযোগ (MIGRATION_DATABASE_URL) না থাকলে বা DATABASE_URL-এর ইউজার মালিকের সমান হলে কিছুই করে না।
//   • পাসওয়ার্ড কখনো লগ, এরর বা স্ট্যাক-ট্রেসে যায় না — শুধু সফল/ব্যর্থ অবস্থা লগ হয়।
//   • কোনো ব্যর্থতায় throw করে না; নিরাপদ সতর্কবার্তা দিয়ে ফিরে আসে, যাতে বুট না ভাঙে।
//     (role তৈরি না হলে DATABASE_URL=সীমিত-ইউজার হলে পরের ধাপে সংযোগ ব্যর্থ হবে — তখন অপারেটর
//      Render ড্যাশবোর্ডে DATABASE_URL আবার মালিকের ঠিকানায় ফিরিয়ে দিলেই সাইট আগের মতো চলে।)
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');

const userOf = (url) => { try { return decodeURIComponent(new URL(url).username); } catch { return ''; } };

// পাসওয়ার্ড শুধু ছাপাযোগ্য ASCII, ফাঁকা/উদ্ধৃতি ছাড়া, যথেষ্ট লম্বা — নইলে SQL-এ বসানো নিরাপদ নয়
const PASSWORD_OK = /^[\x21-\x7e]{12,200}$/;

/** app_role.sql-এর SQL অংশ (\ লাইন বাদ), role-নাম ও পাসওয়ার্ড বসানো */
function buildSql(roleName, password) {
  const raw = fs.readFileSync(path.join(__dirname, '..', 'scripts', 'sql', 'app_role.sql'), 'utf8');
  const body = raw.split('\n').filter((l) => !l.startsWith('\\')).join('\n');
  // dollar-quote ট্যাগ পাসওয়ার্ডে না থাকা নিশ্চিত (crypto দিয়ে, যাতে কখনো সংঘর্ষ না হয়)
  let tag;
  do { tag = `pw${crypto.randomBytes(8).toString('hex')}`; } while (password.includes(tag));
  return body
    .replaceAll('livo_app_logs', `${roleName}_logs`)
    .replaceAll('livo_app', roleName)
    .replace(':app_password', `$${tag}$${password}$${tag}$`);
}

/**
 * @returns {Promise<{ok:boolean, role?:string, skipped?:string, error?:string}>}
 * কখনো throw করে না। error-এ পাসওয়ার্ড থাকে না।
 */
async function ensureAppRole(env = process.env) {
  const password = env.APP_DB_PASSWORD;
  if (!password) return { ok: false, skipped: 'APP_DB_PASSWORD সেট নেই' };

  const ownerUrl = (env.MIGRATION_DATABASE_URL || '').trim();
  if (!ownerUrl) {
    console.warn('⚠️ APP_DB_PASSWORD আছে কিন্তু MIGRATION_DATABASE_URL (মালিক-সংযোগ) নেই — অ্যাপ-রোল তৈরি করা হলো না।');
    return { ok: false, skipped: 'MIGRATION_DATABASE_URL নেই' };
  }
  const appUrl = (env.DATABASE_URL || '').trim();
  const roleName = env.APP_DB_USER || userOf(appUrl);
  if (!roleName || roleName === userOf(ownerUrl)) {
    console.warn('⚠️ DATABASE_URL-এর ইউজার মালিকের সমান (বা অনুপস্থিত) — সীমিত অ্যাপ-রোল তৈরি করা হলো না।');
    return { ok: false, skipped: 'সীমিত ইউজার আলাদা নয়' };
  }
  if (!/^[a-zA-Z_][a-zA-Z0-9_]*$/.test(roleName)) {
    console.warn('⚠️ অ্যাপ-রোলের নাম অবৈধ অক্ষর ধারণ করে — তৈরি করা হলো না।');
    return { ok: false, skipped: 'role নাম অবৈধ' };
  }
  if (!PASSWORD_OK.test(password)) {
    console.warn('⚠️ APP_DB_PASSWORD যথেষ্ট শক্ত নয় (≥১২ ছাপাযোগ্য অক্ষর, ফাঁকা/উদ্ধৃতি ছাড়া) — অ্যাপ-রোল তৈরি করা হলো না।');
    return { ok: false, skipped: 'পাসওয়ার্ড দুর্বল' };
  }

  const { Pool } = require('pg');
  let ssl = false;
  try { ssl = require('../db').resolveSslConfig(); } catch { /* db এখনো লোড না হলে প্লেইন */ }
  const owner = new Pool({ connectionString: ownerUrl, ssl, max: 1, connectionTimeoutMillis: 10000 });
  try {
    await owner.query(buildSql(roleName, password));
    console.log(`✅ সীমিত ডাটাবেস-রোল "${roleName}" প্রস্তুত (boot, Shell ছাড়াই)।`);
    return { ok: true, role: roleName };
  } catch (e) {
    // পাসওয়ার্ড বা SQL-এর টেক্সট লগ করা হয় না — শুধু PostgreSQL error code/নাম
    const code = e && (e.code || e.name) ? ` (${e.code || e.name})` : '';
    console.warn(`⚠️ সীমিত অ্যাপ-রোল তৈরি করা গেল না${code} — সাইট বর্তমান DATABASE_URL দিয়েই চলবে।`);
    return { ok: false, error: code.trim() || 'unknown' };
  } finally {
    await owner.end().catch(() => {});
  }
}

module.exports = { ensureAppRole, buildSql, userOf, PASSWORD_OK };
