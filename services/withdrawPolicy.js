// services/withdrawPolicy.js
// উইথড্র-নীতির অ্যাডমিন সেটিং (site_settings)। বদলানোর একমাত্র পথ
// POST /admin/settings/withdraw-policy (settings_edit + 2FA + অডিট লগ)।
const { pool } = require('../db');
const { withTransaction } = require('../utils/withTransaction');
const securityResetGuard = require('./securityResetGuard');

const HOLD_KEY = 'post_reset_hold_hours';
const DEFAULT_HOLD_HOURS = 0; // বন্ধ (মালিকের সিদ্ধান্ত); দরকার হলে অ্যাডমিন সেটিংয়ে চালু করা যায়
const MAX_HOLD_HOURS = 720;
const KYC_KEY = 'kyc_required_for_withdrawal';

/** পূর্ণসংখ্যা ঘণ্টা ০–৭২০, নইলে null */
function parseHoldHours(raw) {
  const v = raw === null || raw === undefined ? '' : String(raw).trim();
  if (!/^\d{1,3}$/.test(v)) return null;
  const n = Number(v);
  return n <= MAX_HOLD_HOURS ? n : null;
}

/** কার্যকর ঘণ্টা: সেটিং না থাকলে ডিফল্ট ০; নষ্ট মান হলে সর্বোচ্চ (fail-closed); ০ = বন্ধ। */
async function getHoldHours(db = pool) {
  const s = await db.query('SELECT value FROM site_settings WHERE key = $1', [HOLD_KEY]);
  if (!s.rows[0] || s.rows[0].value === null || String(s.rows[0].value).trim() === '') return DEFAULT_HOLD_HOURS;
  const parsed = parseHoldHours(s.rows[0].value);
  return parsed === null ? MAX_HOLD_HOURS : parsed;
}

const LAST_RESET_SQL = 'GREATEST(password_reset_at, password_direct_reset_at)';
/** users সারির ওপর শর্ত: হোল্ড এখন সক্রিয় কি না। hoursParam = ঘণ্টার প্লেসহোল্ডার, যেমন '$3' */
const holdActiveSql = (hoursParam) => `COALESCE(
  ${LAST_RESET_SQL} + make_interval(hours => ${hoursParam}::int) > NOW()
  AND (post_reset_hold_cleared_at IS NULL OR post_reset_hold_cleared_at < ${LAST_RESET_SQL}), false)`;

/**
 * যেকোনো পাসওয়ার্ড রিসেটের পরের হোল্ড: এই সময়ে টাকা তোলা, PIN, ব্যাংক কার্ড ও ফোন/ইমেইল বদল বন্ধ।
 * লগইন, খেলা ও ডিপোজিটে কোনো প্রভাব নেই। ইউজার না পেলে blocked (fail-closed)।
 * @returns {Promise<{blocked:boolean, minutesLeft:number}>}
 */
async function resetHold(userId, db = pool) {
  const hours = await getHoldHours(db);
  const r = await db.query(
    `SELECT ${holdActiveSql('$2')} AS active,
            EXTRACT(EPOCH FROM (${LAST_RESET_SQL} + make_interval(hours => $2::int) - NOW())) AS left_s
       FROM users WHERE id = $1`, [userId, hours]);
  if (!r.rows[0]) return { blocked: true, minutesLeft: hours * 60 };
  const blocked = r.rows[0].active !== false;
  return { blocked, minutesLeft: blocked ? Math.max(1, Math.ceil(Number(r.rows[0].left_s) / 60)) : 0 };
}

/** ইউজারকে দেখানোর বার্তা, বাকি সময়সহ */
function holdMessage(t, hold) {
  return t('post_reset_hold_active')
    .replace('{hours}', Math.floor(hold.minutesLeft / 60)).replace('{minutes}', hold.minutesLeft % 60);
}

/** রুট-গার্ড: হোল্ড চললে বার্তা দিয়ে redirectTo-তে ফেরত; যাচাই না করা গেলেও এগোয় না। */
function blockDuringHold(redirectTo) {
  return async (req, res, next) => {
    try {
      const hold = await resetHold(req.session.user.id);
      if (!hold.blocked) return next();
      req.flash('error', holdMessage(req.t, hold));
    } catch (err) {
      console.error('post-reset hold check error:', err.message);
      req.flash('error', req.t('common_something_went_wrong'));
    }
    return res.redirect(redirectTo);
  };
}

/**
 * অ্যাডমিন হোল্ড তুলে দেয় (শুধু এই ইউজারের, শুধু এবারের রিসেটের)।
 * @returns {Promise<'cleared'|'none'|'same_staff'>} same_staff = এই স্টাফই রিসেট কোড দেখেছে (services/securityResetGuard.js)
 */
async function clearHold(userId, adminId) {
  const hours = await getHoldHours();
  return withTransaction(async (client) => {
    const r = await client.query(`SELECT 1 FROM users WHERE id = $1 AND ${holdActiveSql('$2')} FOR UPDATE`, [userId, hours]);
    if (!r.rowCount) return 'none';
    if (!(await securityResetGuard.claim(client, { userId, adminId, action: securityResetGuard.HOLD_CLEARED }))) return 'same_staff';
    await client.query('UPDATE users SET post_reset_hold_cleared_at = clock_timestamp() WHERE id = $1', [userId]);
    return 'cleared';
  });
}

/** উইথড্রর আগে অনুমোদিত KYC লাগবে কি না। ডিফল্ট না (মালিকের সিদ্ধান্ত); অ্যাডমিন সেটিংয়ে '1' থাকলে তবেই। */
async function isKycRequired(db = pool) {
  const r = await db.query('SELECT value FROM site_settings WHERE key = $1', [KYC_KEY]);
  return !!(r.rows[0] && r.rows[0].value === '1');
}

module.exports = {
  KYC_KEY, isKycRequired, HOLD_KEY, DEFAULT_HOLD_HOURS, MAX_HOLD_HOURS, parseHoldHours,
  getHoldHours, holdActiveSql, resetHold, holdMessage, blockDuringHold, clearHold
};
