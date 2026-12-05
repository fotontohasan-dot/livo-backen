// services/adminSecondFactor.js
// ---------------------------------------------------------------------------
// সংবেদনশীল অ্যাডমিন কাজের আগে "step-up" 2FA যাচাই।
//
// অ্যাডমিন প্যানেলে লগইনের সময় যে অথেন্টিকেটর অ্যাপ (TOTP) ব্যবহার হয়, ঠিক
// সেই একই সিক্রেট দিয়েই এখানে কোড যাচাই হয় — আলাদা কোনো সেটআপ লাগে না।
// লগইন রুটের (routes/admin.js → /admin/login/2fa) মতোই নিয়ম:
//   • ৬-সংখ্যার TOTP কোড — প্রতিটি time-step একবারই ব্যবহারযোগ্য (replay
//     protection, atomic conditional UPDATE দিয়ে; তাই লগইনে বা আগের কাজে
//     ব্যবহৃত কোড আবার দিলে গ্রহণ হবে না, অ্যাপে নতুন কোড আসা পর্যন্ত অপেক্ষা)।
//   • অথবা একটি ব্যাকআপ কোড — সারি-লক নিয়ে consume করা হয়, single-use।
//   • অ্যাডমিনের 2FA চালু না থাকলে fail-closed: কাজটি হবে না।
//
// কোড বা সিক্রেট কখনো লগ/রিটার্ন করা হয় না।
// ---------------------------------------------------------------------------

const { pool } = require('../db');
const secretBox = require('../utils/secretBox');
const { verifyTotpTokenWithStep, verifyAndConsumeBackupCode } = require('./twofactor');

const TOTP_RE = /^\d{6}$/;
// generateBackupCodes() ফরম্যাট: XXXXX-XXXXX (hex, বড় হাতের)
const BACKUP_RE = /^[0-9A-F]{5}-?[0-9A-F]{5}$/i;

function normalizeBackupCode(raw) {
  const c = String(raw).trim().toUpperCase().replace(/\s+/g, '');
  if (/^[0-9A-F]{10}$/.test(c)) return `${c.slice(0, 5)}-${c.slice(5)}`;
  return c;
}

async function consumeTotp(userId, encryptedSecret, code) {
  let secret;
  try {
    secret = secretBox.decrypt(encryptedSecret);
  } catch (e) {
    return { ok: false, reason: 'error' };
  }
  const verdict = verifyTotpTokenWithStep(secret, code);
  if (!verdict.valid) return { ok: false, reason: 'invalid_code' };
  const claim = await pool.query(
    `UPDATE users SET totp_last_used_step = $1
       WHERE id = $2 AND (totp_last_used_step IS NULL OR totp_last_used_step < $1)`,
    [verdict.step, userId]
  );
  if (claim.rowCount === 1) return { ok: true, method: 'totp' };
  return { ok: false, reason: 'totp_replay' };
}

async function consumeBackupCode(userId, code) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const locked = await client.query(
      'SELECT totp_backup_codes FROM users WHERE id = $1 FOR UPDATE', [userId]
    );
    const check = await verifyAndConsumeBackupCode(
      locked.rows[0] ? locked.rows[0].totp_backup_codes : null, code
    );
    if (!check.valid) {
      await client.query('ROLLBACK');
      return { ok: false, reason: 'invalid_backup_code' };
    }
    await client.query('UPDATE users SET totp_backup_codes = $1 WHERE id = $2',
      [check.remainingJson, userId]);
    await client.query('COMMIT');
    return { ok: true, method: 'backup_code' };
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    console.error('step-up backup code error:', e.message);
    return { ok: false, reason: 'error' };
  } finally {
    client.release();
  }
}

/**
 * অ্যাডমিনের দেওয়া 2FA কোড যাচাই ও consume করে।
 * @returns {Promise<{ok: boolean, method?: 'totp'|'backup_code', reason?: string}>}
 *   reason: missing_code | not_enrolled | invalid_code | totp_replay |
 *           invalid_backup_code | error
 */
async function verifyAdminSecondFactor(userId, rawCode) {
  if (!userId) return { ok: false, reason: 'not_enrolled' };
  const raw = rawCode == null ? '' : String(rawCode).trim();
  if (!raw) return { ok: false, reason: 'missing_code' };
  if (raw.length > 32) return { ok: false, reason: 'invalid_code' };

  const r = await pool.query(
    'SELECT totp_enabled, totp_secret FROM users WHERE id = $1 AND deleted_at IS NULL LIMIT 1',
    [userId]
  );
  const row = r.rows[0];
  if (!row || !row.totp_enabled || !row.totp_secret) return { ok: false, reason: 'not_enrolled' };

  const digits = raw.replace(/\s+/g, '');
  if (TOTP_RE.test(digits)) return consumeTotp(userId, row.totp_secret, digits);

  const backup = normalizeBackupCode(raw);
  if (BACKUP_RE.test(backup)) return consumeBackupCode(userId, backup);

  return { ok: false, reason: 'invalid_code' };
}

module.exports = { verifyAdminSecondFactor };
