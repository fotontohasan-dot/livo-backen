// services/depositRules.js
// সব ডিপোজিট পথের (হাতে-দেওয়া ও গেটওয়ে) একই নিয়ম: সর্বনিম্ন, সর্বোচ্চ, ইউজারের নিজের দৈনিক সীমা, অপেক্ষমাণ সংখ্যা।
const { getSetting } = require('./settings');
const businessTime = require('../utils/businessTime');
const { parseNumber, SETTING_RULES, SETTING_DEFAULTS } = require('../utils/numberRules');

const MIN_DEPOSIT = 100;
const MAX_PENDING_DEPOSITS = Math.max(1, parseInt(process.env.DEPOSIT_MAX_PENDING, 10) || 3);

async function getMaxDeposit() {
  const n = parseNumber(await getSetting('max_deposit'), SETTING_RULES.max_deposit);
  return n === null ? Number(SETTING_DEFAULTS.max_deposit) : n;
}

/** পরিমাণ সীমার বাইরে হলে { key, values }, নইলে null। */
async function amountProblem(amount) {
  if (amount === null || amount < MIN_DEPOSIT) return { key: 'payment_min_deposit_100', values: {} };
  const max = await getMaxDeposit();
  return amount > max ? { key: 'payment_max_deposit', values: { value: max } } : null;
}

/**
 * ট্রানজেকশনের ভেতরে ডাকতে হয় (BEGIN-এর পরে): users রো লক করে দৈনিক সীমা ও অপেক্ষমাণ সংখ্যা গোনে,
 * তাই একসাথে আসা একাধিক রিকোয়েস্ট সীমা পেরোতে পারে না। সমস্যা থাকলে { key, values }, নইলে null।
 */
async function lockAndCheckUser(client, userId, amount) {
  const u = await client.query('SELECT daily_deposit_limit FROM users WHERE id = $1 FOR UPDATE', [userId]);
  if (!u.rows[0]) return { key: 'payment_generic_error', values: {} };
  const limit = Number(u.rows[0].daily_deposit_limit) || null;
  if (limit) {
    const today = await client.query(
      `SELECT COALESCE(SUM(amount),0) AS total FROM payment_requests
       WHERE user_id = $1 AND type = 'deposit' AND status IN ('pending', 'approved') AND created_at >= $2`,
      [userId, businessTime.startOfDay()]
    );
    const already = Number(today.rows[0].total);
    if (already + amount > limit) return { key: 'payment_deposit_limit_hit', values: { value: limit, value2: Math.max(0, limit - already) } };
  }
  const pend = await client.query(
    `SELECT COUNT(*)::int AS n FROM payment_requests WHERE user_id = $1 AND type = 'deposit' AND status = 'pending'`, [userId]
  );
  if (pend.rows[0].n >= MAX_PENDING_DEPOSITS) return { key: 'payment_too_many_pending', values: { value: pend.rows[0].n } };
  return null;
}

/** { key, values } → ইউজারের ভাষায় লেখা */
function problemText(req, p) {
  return Object.entries(p.values).reduce((s, [k, v]) => s.replace(`{${k}}`, v), req.t(p.key));
}

module.exports = { MIN_DEPOSIT, MAX_PENDING_DEPOSITS, getMaxDeposit, amountProblem, lockAndCheckUser, problemText };
