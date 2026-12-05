// tests/helpers/admin2fa.js
// সংবেদনশীল অ্যাডমিন কাজ (middleware/requireAdmin2FA.js) প্রতিবার অথেন্টিকেটর কোড চায়।
// টেস্ট-অ্যাডমিনের 2FA চালু করা ও তাজা কোড বানানোর ছোট হেল্পার।
const speakeasy = require('speakeasy');
const { pool } = require('../../db');
const secretBox = require('../../utils/secretBox');

const secrets = new Map(); // userId -> base32

/** ইউজারের TOTP চালু করে (একবারই সিক্রেট বানায়), সিক্রেট ফেরত দেয়। */
async function enableAdmin2FA(userId) {
  let secret = secrets.get(Number(userId));
  if (!secret) {
    secret = speakeasy.generateSecret({ length: 20 }).base32;
    secrets.set(Number(userId), secret);
  }
  await pool.query(
    'UPDATE users SET totp_secret = $1, totp_enabled = true, totp_last_used_step = NULL WHERE id = $2',
    [secretBox.encrypt(secret), userId]
  );
  return secret;
}

/**
 * পরের রিকোয়েস্টে দেওয়ার মতো বৈধ কোড। প্রতিটা TOTP step একবারই চলে (replay
 * protection), আর টেস্টে একই ৩০ সেকেন্ডে অনেক কাজ হয় — তাই আগের step-claim মুছে।
 */
async function admin2faCode(userId) {
  const secret = secrets.get(Number(userId)) || await enableAdmin2FA(userId);
  await pool.query('UPDATE users SET totp_last_used_step = NULL WHERE id = $1', [userId]);
  return speakeasy.totp({ secret, encoding: 'base32' });
}

module.exports = { enableAdmin2FA, admin2faCode };
