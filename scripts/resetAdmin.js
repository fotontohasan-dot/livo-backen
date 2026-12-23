#!/usr/bin/env node
// scripts/resetAdmin.js
// অ্যাডমিন ঢুকতে না পারলে সার্ভারের Shell থেকে হাতে চালানোর স্ক্রিপ্ট। ওয়েব থেকে এই কাজের কোনো রুট নেই।
//   NEW_ADMIN_EMAIL ও NEW_ADMIN_PASSWORD (১৪+ অক্ষর) environment-এ বসান, তারপর: npm run admin:reset -- --yes
//   কাজ শেষে দুটো ভেরিয়েবলই মুছুন।
// ওই ইমেইলের অ্যাকাউন্ট super_admin হয় (না থাকলে তৈরি হয়), তার সব সেশন বন্ধ হয়। অন্য অ্যাডমিন বা কারো 2FA বদলায় না।
const crypto = require('node:crypto');

async function run({ env = process.env, args = process.argv.slice(2), log = console } = {}) {
  const email = String(env.NEW_ADMIN_EMAIL || '').trim();
  const password = String(env.NEW_ADMIN_PASSWORD || '').trim();
  if (!args.includes('--yes')) { log.error('❌ নিশ্চিত করতে শেষে --yes লিখুন'); return 1; }
  if (!/^[^\s@]+@[^\s@]+$/.test(email) || !password) { log.error('❌ NEW_ADMIN_EMAIL ও NEW_ADMIN_PASSWORD ঠিকভাবে সেট করা নেই'); return 1; }

  const passwordHash = require('../services/passwordHash');
  const { pool } = require('../db');
  const { withTransaction } = require('../utils/withTransaction');
  const { validateForAccount, ACCOUNT_COLUMNS } = require('../utils/passwordPolicy');
  const { logEvent } = require('../services/auditLog');
  const audit = { actorType: 'system', actorUsername: 'ADMIN_RECOVERY', category: 'auth', riskLevel: 'critical' };

  const found = (await pool.query(
    `SELECT id, ${ACCOUNT_COLUMNS} FROM users WHERE LOWER(email) = LOWER($1) ORDER BY (role = 'admin') DESC, id ASC LIMIT 1`, [email])).rows[0];
  const policy = validateForAccount(password, { ...(found || { email }), role: 'admin' });
  if (!policy.valid) { log.error('❌ NEW_ADMIN_PASSWORD চলবে না:', require('../locales/bn.json')[policy.reason]); return 1; }

  const hash = await passwordHash.hash(password);
  try {
    const user = await withTransaction(async (client) => {
      if (found) {
        await client.query('UPDATE refresh_tokens SET revoked_at = NOW() WHERE user_id = $1 AND revoked_at IS NULL', [found.id]);
        return (await client.query(
          `UPDATE users SET password = $1, role = 'admin', role_key = 'super_admin', email_verified = true, is_banned = false, deleted_at = NULL
            WHERE id = $2 RETURNING id, username`, [hash, found.id])).rows[0];
      }
      const username = `admin_${crypto.randomBytes(4).toString('hex')}`;
      return (await client.query(
        `INSERT INTO users (username, email, password, role, role_key, coins, referral_code, email_verified)
         VALUES ($1, $2, $3, 'admin', 'super_admin', 0, $4, true) RETURNING id, username`,
        [username, email, hash, crypto.randomBytes(4).toString('hex').toUpperCase()])).rows[0];
    });
    if (found) await require('../services/deviceTracking').revokeAllSessionsForUser(user.id, 'ADMIN_RECOVERY');
    await logEvent({ ...audit, action: 'ADMIN_RECOVERY_EXECUTED', status: 'success', details: { targetUserId: user.id, created: !found } });
    await require('../services/telegramNotifications').notifySecurityEvent({
      icon: '🚨', title: 'অ্যাডমিন রিকভারি স্ক্রিপ্ট চালানো হয়েছে', fields: [['অ্যাকাউন্ট', `user_id: ${user.id}`]]
    }).catch(() => {});
    log.log(`✅ ${found ? 'বিদ্যমান' : 'নতুন'} অ্যাকাউন্ট #${user.id} (${user.username}) এখন super_admin। /admin/login-এ ঢুকে NEW_ADMIN_EMAIL ও NEW_ADMIN_PASSWORD মুছে ফেলুন।`);
    return 0;
  } catch (err) {
    log.error('❌ ব্যর্থ, কোনো অ্যাকাউন্ট বদলায়নি:', err.message);
    await logEvent({ ...audit, action: 'ADMIN_RECOVERY_FAILED', status: 'failure', details: { reason: err.code || 'error' } }).catch(() => {});
    return 1;
  }
}

if (require.main === module) {
  require('dotenv').config({ quiet: true });
  run().catch((err) => { console.error('❌ ব্যর্থ:', err.message); return 1; }).then((code) => process.exit(code));
}

module.exports = { run };
