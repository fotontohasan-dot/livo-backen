// services/betLimits.js
// max_daily_bets: একজন ইউজার ব্যবসায়িক দিনে মোট কত বাজি (একক + অ্যাকুমুলেটর) ধরতে পারে। ০ বা ফাঁকা = সীমা নেই।
const businessTime = require('../utils/businessTime');
const { parseNumber, SETTING_RULES } = require('../utils/numberRules');

/**
 * ট্রানজেকশনের ভেতরে, ব্যালেন্স কাটার ঠিক আগে ডাকতে হয়: users রো লক করে গোনে, তাই একসাথে আসা বাজি সীমা পেরোয় না।
 * @returns {Promise<number|null>} সীমা পূর্ণ হলে সীমার মান, নইলে null
 */
async function dailyBetLimitHit(client, userId) {
  // একই client-এ পড়া: ট্রানজেকশনের ভেতর থেকে পুলের দ্বিতীয় কানেকশন চাওয়া হয় না
  const s = await client.query("SELECT value FROM site_settings WHERE key = 'max_daily_bets'");
  const max = parseNumber(s.rows[0] && s.rows[0].value, SETTING_RULES.max_daily_bets);
  if (!max) return null;
  await client.query('SELECT id FROM users WHERE id = $1 FOR UPDATE', [userId]);
  const r = await client.query(
    `SELECT (SELECT COUNT(*) FROM bets WHERE user_id = $1 AND created_at >= $2::timestamptz AND COALESCE(is_demo, false) = false)
          + (SELECT COUNT(*) FROM accumulators WHERE user_id = $1 AND created_at >= $2::timestamptz) AS n`,
    [userId, businessTime.startOfDay()]
  );
  return Number(r.rows[0].n) >= max ? max : null;
}

module.exports = { dailyBetLimitHit };
