#!/usr/bin/env node
// scripts/createAppRole.js
// scripts/sql/app_role.sql চালায়, psql ছাড়াই, সার্ভারের Shell থেকে:
//   APP_DB_PASSWORD-এ নতুন পাসওয়ার্ড (৩২+ অক্ষর, শুধু ইংরেজি অক্ষর ও সংখ্যা) বসান, তারপর: npm run db:app-role -- --yes
// মালিক ডাটাবেস ইউজার লাগে (MIGRATION_DATABASE_URL, না থাকলে DATABASE_URL)। কোনো ঠিকানা বা পাসওয়ার্ড ছাপে না।
const fs = require('node:fs');
const path = require('node:path');

/** app_role.sql, psql-এর নিজস্ব অংশ (\set, :app_password) বদলে */
function roleSql(password, role = 'livo_app') {
  return fs.readFileSync(path.join(__dirname, 'sql', 'app_role.sql'), 'utf8')
    .split('\n').filter((l) => !l.startsWith('\\')).join('\n')
    .replaceAll('livo_app', role).replace(':app_password', () => `'${password}'`);
}

async function run({ env = process.env, args = process.argv.slice(2), log = console, role } = {}) {
  const password = String(env.APP_DB_PASSWORD || '').trim();
  if (!args.includes('--yes')) { log.error('❌ নিশ্চিত করতে শেষে --yes লিখুন'); return 1; }
  // অক্ষর ও সংখ্যা ছাড়া কিছু নয়: ঠিকানায় (URL) বসালে ভাঙে না, SQL-এও নিরাপদ
  if (!/^[A-Za-z0-9]{32,128}$/.test(password)) { log.error('❌ APP_DB_PASSWORD: ৩২ বা বেশি অক্ষর দিন, শুধু ইংরেজি অক্ষর ও সংখ্যা'); return 1; }
  const owner = String(env.MIGRATION_DATABASE_URL || '').trim();
  if (owner) process.env.DATABASE_URL = owner; // db.js লোডের আগে
  const { pool } = require('../db');
  try {
    await pool.query(roleSql(password, role));
    log.log('✅ সীমিত ইউজার livo_app তৈরি। এবার DATABASE_URL ও MIGRATION_DATABASE_URL বসান (docs/STAGING_SETUP.md), তারপর APP_DB_PASSWORD মুছুন।');
    return 0;
  } catch (err) {
    log.error('❌ ব্যর্থ, কিছু বদলায়নি। কোড:', err.code || 'অজানা');
    return 1;
  }
}

if (require.main === module) {
  require('dotenv').config({ quiet: true });
  run().catch(() => { console.error('❌ ব্যর্থ'); return 1; }).then((code) => process.exit(code));
}

module.exports = { run, roleSql };
