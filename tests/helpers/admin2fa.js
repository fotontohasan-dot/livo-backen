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

/**
 * টাকার অ্যাডমিন কাজের আগে সাম্প্রতিক 2FA (middleware/requireRecentAdmin2FA.js) — ব্রাউজারের মতোই
 * /admin/2fa/confirm দিয়ে। agent = লগইন করা অ্যাডমিন।
 */
async function confirmAdmin2FA(agent, userId, headers = {}) {
  await enableAdmin2FA(userId);
  const page = await agent.get('/admin/2fa/confirm').set(headers);
  const token = (/<meta name="csrf-token" content="([^"]*)"/.exec(page.text) || [])[1] || (/name="_csrf" value="([^"]*)"/.exec(page.text) || [])[1];
  const res = await agent.post('/admin/2fa/confirm').set({ Accept: 'application/json', ...headers })
    .send({ twofa_code: await admin2faCode(userId), _csrf: token });
  if (res.status !== 200) throw new Error(`2FA confirm failed: ${res.status} ${res.text.slice(0, 200)}`);
}

/** এজেন্ট লগইনের দ্বিতীয় ধাপ: প্রথমবার QR-এর সিক্রেট দিয়ে চালু, পরে অ্যাপের কোড। browser = পাসওয়ার্ড দেওয়া সেশন। */
const agentSecrets = new Map();
async function passAgent2FA(browser, code) {
  const page = await browser.get(`/ag/${code}/2fa`);
  const shown = /data-totp-secret>([A-Z2-7]+)</.exec(page.text);
  if (shown) agentSecrets.set(code, shown[1]);
  await pool.query('UPDATE agents SET totp_last_used_step = NULL WHERE link_code = $1', [code]);
  return browser.post(`/ag/${code}/2fa`).type('form').send({
    _csrf: (/<meta name="csrf-token" content="([^"]*)"/.exec(page.text) || /name="_csrf" value="([^"]*)"/.exec(page.text) || [])[1],
    token: speakeasy.totp({ secret: agentSecrets.get(code), encoding: 'base32' })
  });
}

module.exports = { passAgent2FA, enableAdmin2FA, admin2faCode, confirmAdmin2FA };
