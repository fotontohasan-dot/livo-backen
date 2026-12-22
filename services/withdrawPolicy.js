// services/withdrawPolicy.js
// উইথড্র-নীতির অ্যাডমিন সেটিং (site_settings)। বদলানোর একমাত্র পথ
// POST /admin/settings/withdraw-policy (settings_edit + 2FA + অডিট লগ)।
const { pool } = require('../db');

const COOLDOWN_KEY = 'withdraw_cooldown_hours_after_password_reset';
const MAX_COOLDOWN_HOURS = 720;
const KYC_KEY = 'kyc_required_for_withdrawal';

/** পূর্ণসংখ্যা ঘণ্টা ০–৭২০, নইলে null */
function parseCooldownHours(raw) {
  const v = raw === null || raw === undefined ? '' : String(raw).trim();
  if (!/^\d{1,3}$/.test(v)) return null;
  const n = Number(v);
  return n <= MAX_COOLDOWN_HOURS ? n : null;
}

/**
 * পাসওয়ার্ড রিসেটের পর উইথড্র-অপেক্ষা। সেটিং না থাকলে ০ = বন্ধ; নষ্ট মান হলে সর্বোচ্চ ধরা হয় (fail-closed)।
 * @returns {Promise<{blocked:boolean, hoursLeft:number}>}
 */
async function resetCooldown(userId, db = pool) {
  const s = await db.query('SELECT value FROM site_settings WHERE key = $1', [COOLDOWN_KEY]);
  const raw = s.rows[0] ? s.rows[0].value : '0';
  const parsed = raw === null || String(raw).trim() === '' ? 0 : parseCooldownHours(raw);
  const hours = parsed === null ? MAX_COOLDOWN_HOURS : parsed;
  if (hours === 0) return { blocked: false, hoursLeft: 0 };
  const r = await db.query(
    `SELECT EXTRACT(EPOCH FROM (GREATEST(password_reset_at, password_direct_reset_at) + make_interval(hours => $2::int) - NOW())) AS left_s
       FROM users WHERE id = $1`, [userId, hours]);
  if (!r.rows[0]) return { blocked: true, hoursLeft: hours };
  const left = r.rows[0].left_s === null ? 0 : Number(r.rows[0].left_s);
  return { blocked: left > 0, hoursLeft: Math.max(0, Math.ceil(left / 3600)) };
}

/** উইথড্রর আগে অনুমোদিত KYC লাগবে কি না। ডিফল্ট হ্যাঁ; শুধু হুবহু '0' বসানো থাকলে না। */
async function isKycRequired(db = pool) {
  const r = await db.query('SELECT value FROM site_settings WHERE key = $1', [KYC_KEY]);
  return !(r.rows[0] && r.rows[0].value === '0');
}

module.exports = { KYC_KEY, isKycRequired, COOLDOWN_KEY, MAX_COOLDOWN_HOURS, parseCooldownHours, resetCooldown };
