// services/depositRules.js
// সব ডিপোজিট পথের (হাতে-দেওয়া ও গেটওয়ে) একই নিয়ম: সর্বনিম্ন, সর্বোচ্চ, ইউজারের নিজের দৈনিক সীমা, অপেক্ষমাণ সংখ্যা।
const { getSetting } = require('./settings');
const businessTime = require('../utils/businessTime');
const { parseNumber, SETTING_RULES, SETTING_DEFAULTS } = require('../utils/numberRules');

const MAX_PENDING_DEPOSITS = Math.max(1, parseInt(process.env.DEPOSIT_MAX_PENDING, 10) || 3);

// সেটিংয়ের মান, না থাকলে বা নষ্ট হলে ডিফল্ট
async function limitOf(key) {
  const n = parseNumber(await getSetting(key), SETTING_RULES[key]);
  return n === null ? Number(SETTING_DEFAULTS[key]) : n;
}
const getMinDeposit = () => limitOf('min_deposit');
const getMaxDeposit = () => limitOf('max_deposit');
const getMinWithdraw = () => limitOf('min_withdraw');

/** পরিমাণ সীমার বাইরে হলে { key, values }, নইলে null। */
async function amountProblem(amount) {
  const min = await getMinDeposit();
  if (amount === null || amount < min) return { key: 'payment_min_deposit', values: { value: min } };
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

module.exports = { MAX_PENDING_DEPOSITS, getMinDeposit, getMaxDeposit, getMinWithdraw, amountProblem, lockAndCheckUser, problemText };
