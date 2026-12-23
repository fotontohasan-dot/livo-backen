// middleware/requireRecentAdmin2FA.js
// টাকা বের হওয়া বা ব্যালেন্স বদলানো অ্যাডমিন কাজের আগে সাম্প্রতিক 2FA যাচাই। একবার কোড দিলে
// (লগইনে, /admin/2fa/confirm-এ, বা requireAdmin2FA-র কোনো কাজে) একই সেশনে ৫ মিনিট চলে।
// প্রতিবার নতুন কোড চাওয়া কাজগুলো (middleware/requireAdmin2FA.js) আগের মতোই আছে।
const { pool } = require('../db');
const { backUrl } = require('../utils/redirectBack');

const WINDOW_MS = 5 * 60 * 1000;
const CONFIRM_PATH = '/admin/2fa/confirm';

/** সফল 2FA যাচাইয়ের পর ডাকা হয়। সময়টা DB-তেও থাকে, কারণ Telegram বোতামে ব্রাউজার সেশন নেই। */
async function markRecent2FA(req, userId) {
  req.session.adminStepUp = { id: Number(userId), at: Date.now() };
  await pool.query('UPDATE users SET admin_2fa_verified_at = NOW() WHERE id = $1', [userId]);
}

function hasRecent2FA(req) {
  const s = req.session && req.session.adminStepUp;
  const u = req.session && req.session.user;
  if (!s || !u || Number(s.id) !== Number(u.id)) return false;
  const age = Date.now() - Number(s.at);
  return age >= 0 && age < WINDOW_MS;
}

async function userHasRecent2FA(userId) {
  const r = await pool.query(
    `SELECT 1 FROM users WHERE id = $1 AND totp_enabled = true AND admin_2fa_verified_at > NOW() - make_interval(secs => $2)`,
    [userId, WINDOW_MS / 1000]);
  return r.rowCount === 1;
}

function requireRecentAdmin2FA(req, res, next) {
  if (hasRecent2FA(req)) return next();
  const wantsPage = /text\/html/.test(req.get('accept') || '') && !(req.originalUrl || '').includes('/api/');
  if (!wantsPage) {
    return res.status(403).json({ success: false, code: 'STEP_UP_REQUIRED', error: req.t('admin_2fa_confirm_required'), confirmUrl: CONFIRM_PATH });
  }
  return res.redirect(`${CONFIRM_PATH}?next=${encodeURIComponent(backUrl(req, '/admin'))}`);
}

module.exports = { requireRecentAdmin2FA, markRecent2FA, hasRecent2FA, userHasRecent2FA, WINDOW_MS, CONFIRM_PATH };
