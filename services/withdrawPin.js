/**
 * services/withdrawPin.js
 * ---------------------------------------------------------------------------
 * Enterprise Withdraw PIN নিরাপত্তা স্তর — services/twofactor.js এর প্যাটার্ন
 * অনুসরণ করে বানানো (হ্যাশিং services/passwordHash.js, বিদ্যমান dependency, db.js এর pool)।
 *
 * - PIN কখনো plain text এ রাখা হয় না, শুধু হ্যাশ (users.withdraw_pin_hash)
 * - দুর্বল/অনুমানযোগ্য PIN (একই ডিজিট, ক্রমিক প্যাটার্ন) প্রত্যাখ্যান করা হয়
 * - ৫ বার ভুল ভেরিফিকেশনে ১৫ মিনিটের জন্য লক হয়ে যায়
 * - প্রতিটি ইভেন্ট withdraw_pin_logs টেবিলে অডিট লগ হিসেবে রেকর্ড হয়
 * ---------------------------------------------------------------------------
 */

const passwordHash = require('./passwordHash');
const { pool } = require('../db');
const auditLog = require('./auditLog');
const { getHoldHours, holdActiveSql } = require('./withdrawPolicy');
const { withTransaction } = require('../utils/withTransaction');
const securityResetGuard = require('./securityResetGuard');

const PIN_LENGTH = 6;
const MAX_FAILED_ATTEMPTS = 5;
const LOCK_DURATION_MS = 15 * 60 * 1000; // ১৫ মিনিট

const PIN_REGEX = /^\d{6}$/;

// ==================== দুর্বল PIN শনাক্তকরণ ====================
// প্রত্যাখ্যান করা হয়: একই ডিজিট ৬ বার (000000...999999) এবং
// ক্রমিক আরোহী/অবরোহী প্যাটার্ন (123456, 654321, 234567, 987654 ইত্যাদি — সব সম্ভাব্য শিফট)
function isWeakPin(pin) {
  if (typeof pin !== 'string' || !PIN_REGEX.test(pin)) return true;

  // সব ডিজিট একই
  if (/^(\d)\1{5}$/.test(pin)) return true;

  // ক্রমিক আরোহী/অবরোহী প্যাটার্ন
  const digits = pin.split('').map(Number);
  let ascending = true;
  let descending = true;
  for (let i = 1; i < digits.length; i++) {
    if (digits[i] !== digits[i - 1] + 1) ascending = false;
    if (digits[i] !== digits[i - 1] - 1) descending = false;
  }
  if (ascending || descending) return true;

  return false;
}

async function hashPin(pin) {
  return passwordHash.hash(pin);
}

async function comparePin(pin, hash) {
  if (!hash || typeof pin !== 'string' || !PIN_REGEX.test(pin)) return false;
  return passwordHash.verify(pin, hash);
}

// ==================== লগইন পাসওয়ার্ড ≠ Withdraw PIN ====================
// মালিকের নিয়ম: লগইন পাসওয়ার্ড আর উইথড্র PIN আলাদা হতে হবে (পাসওয়ার্ড এখন ৬ অক্ষরের সংখ্যাও হতে পারে)।

/** নতুন লগইন পাসওয়ার্ডটা কি ইউজারের বর্তমান Withdraw PIN-এর সমান? */
async function passwordMatchesPin(userId, plainPassword, db = pool) {
  if (typeof plainPassword !== 'string' || !PIN_REGEX.test(plainPassword)) return false;
  const r = await db.query('SELECT withdraw_pin_hash FROM users WHERE id = $1', [userId]);
  return comparePin(plainPassword, r.rows[0] && r.rows[0].withdraw_pin_hash);
}

/** নতুন PIN-টা কি ইউজারের বর্তমান লগইন পাসওয়ার্ডের সমান? */
async function pinMatchesPassword(userId, pin, db = pool) {
  if (typeof pin !== 'string' || !PIN_REGEX.test(pin)) return false;
  const r = await db.query('SELECT password, password_unusable FROM users WHERE id = $1', [userId]);
  const row = r.rows[0];
  if (!row || !row.password || row.password_unusable === true) return false;
  return passwordHash.verify(pin, row.password);
}

function isLocked(user) {
  return !!(user && user.withdraw_pin_locked_until && new Date(user.withdraw_pin_locked_until) > new Date());
}

function lockRemainingMs(user) {
  if (!isLocked(user)) return 0;
  return new Date(user.withdraw_pin_locked_until).getTime() - Date.now();
}

// ==================== অডিট লগ হেল্পার ====================
// Created / Changed / Reset / Failed Verification / Successful Verification / Admin Reset
async function logPinEvent(userId, actionType, opts = {}) {
  const { actorType = 'user', actorId = null, actorUsername = null, ip = null } = opts;
  try {
    const inserted = await pool.query(
      `INSERT INTO withdraw_pin_logs (user_id, action_type, actor_type, actor_id, actor_username, ip_address)
       VALUES ($1,$2,$3,$4,$5,$6) RETURNING id`,
      [userId, actionType, actorType, actorId, actorUsername, ip]
    );
    // পুরনো/legacy withdraw_pin_logs টেবিলে (উপরে) ইতিমধ্যে সঠিকভাবে রেকর্ড হয়েছে — এটা এখন
    // কেন্দ্রীয় audit_logs টেবিলেও (Admin প্যানেলের একীভূত Audit Log সার্চ/এক্সপোর্ট যা ব্যবহার করে)
    // মিরর করা হচ্ছে। আগে এখানে auditLog.logWithdrawPin() কল হতো যেটা কখনো এক্সপোর্টই করা ছিল না
    // (শুধু logEvent() আছে) — ফলে এই ইভেন্টগুলো কেন্দ্রীয় audit log-এ কখনো দেখা যেত না।
    await auditLog.logEvent({
      actorType, actorId, actorUsername,
      action: `withdraw_pin_${actionType}`.toLowerCase(),
      category: 'security',
      riskLevel: actionType === 'RESET' || actionType === 'ADMIN_RESET' ? 'medium' : 'low',
      details: { userId, actionType, legacyId: inserted.rows[0]?.id }
    });
  } catch (e) {
    console.error('withdraw pin audit log error:', e.message);
  }
}

// ==================== সরাসরি পাসওয়ার্ড রিসেটের পর PIN-সুরক্ষা ====================
// পাসওয়ার্ড সরাসরি রিসেট হলে লগইন পাসওয়ার্ড আর মালিকানার প্রমাণ নয়। তাই PIN তৈরি/রিসেটে
// হয় পুরোনো PIN, নয় রিসেটের *পরে* দেওয়া অ্যাডমিনের PIN-রিসেট লাগে।
const PIN_NEEDS_ADMIN_SQL = `(password_direct_reset_at IS NOT NULL
  AND (withdraw_pin_admin_reset_at IS NULL OR withdraw_pin_admin_reset_at <= password_direct_reset_at))`;

/** true = লগইন পাসওয়ার্ড/সেশন দিয়ে PIN বসানো যাবে না; অ্যাডমিনের PIN-রিসেট লাগবে। ইউজার না পেলে true (fail-closed)। */
async function pinNeedsAdminReset(userId, db = pool) {
  const r = await db.query(`SELECT ${PIN_NEEDS_ADMIN_SQL} AS needs FROM users WHERE id = $1`, [userId]);
  return !(r.rows[0] && r.rows[0].needs === false);
}

// ==================== PIN তৈরি (প্রথমবার) ====================
/** শর্তগুলো UPDATE-এর ভেতরেই, তাই একসাথে আসা রিকোয়েস্টে পাশ কাটানো যায় না। @returns {Promise<boolean>} */
async function createPin(userId, pin, ip) {
  const hash = await hashPin(pin);
  const r = await pool.query(
    `UPDATE users SET withdraw_pin_hash=$1, withdraw_pin_created_at=NOW(), withdraw_pin_updated_at=NOW(),
      withdraw_pin_failed_attempts=0, withdraw_pin_locked_until=NULL
      WHERE id=$2 AND withdraw_pin_hash IS NULL AND NOT ${PIN_NEEDS_ADMIN_SQL} AND NOT ${holdActiveSql('$3')}`,
    [hash, userId, await getHoldHours()]
  );
  if (r.rowCount === 0) return false;
  await logPinEvent(userId, 'created', { ip });
  return true;
}

/** PIN ভুলে গেলে লগইন পাসওয়ার্ড দিয়ে রিসেট — যাচাই করা পাসওয়ার্ড-হ্যাশ এখনো একই থাকলে তবেই। @returns {Promise<boolean>} */
async function resetPinWithPassword(userId, pin, verifiedPasswordHash, ip) {
  const hash = await hashPin(pin);
  const r = await pool.query(
    `UPDATE users SET withdraw_pin_hash=$1, withdraw_pin_updated_at=NOW(),
      withdraw_pin_failed_attempts=0, withdraw_pin_locked_until=NULL
      WHERE id=$2 AND password=$3 AND NOT ${PIN_NEEDS_ADMIN_SQL} AND NOT ${holdActiveSql('$4')}`,
    [hash, userId, verifiedPasswordHash, await getHoldHours()]
  );
  if (r.rowCount === 0) return false;
  await logPinEvent(userId, 'reset', { ip });
  return true;
}

// ==================== PIN আপডেট (change/reset — actionType দিয়ে আলাদা করা হয়) ====================
/** পাসওয়ার্ড-রিসেটের হোল্ড চললে false */
async function updatePin(userId, pin, ip, actionType = 'changed') {
  const hash = await hashPin(pin);
  const r = await pool.query(
    `UPDATE users SET withdraw_pin_hash=$1, withdraw_pin_updated_at=NOW(),
      withdraw_pin_failed_attempts=0, withdraw_pin_locked_until=NULL
      WHERE id=$2 AND NOT ${holdActiveSql('$3')}`,
    [hash, userId, await getHoldHours()]
  );
  if (r.rowCount === 0) return false;
  await logPinEvent(userId, actionType, { ip });
  return true;
}

// ==================== PIN ভেরিফিকেশন (লক-আউট লজিকসহ) ====================
// রিটার্ন: { success, notConfigured?, locked?, remainingMs?, attemptsLeft? }
async function verifyPin(userId, pin, ip) {
  const result = await pool.query(
    `SELECT withdraw_pin_hash, withdraw_pin_failed_attempts, withdraw_pin_locked_until
     FROM users WHERE id=$1`,
    [userId]
  );
  const user = result.rows[0];

  if (!user || !user.withdraw_pin_hash) {
    return { success: false, notConfigured: true };
  }

  if (isLocked(user)) {
    return { success: false, locked: true, remainingMs: lockRemainingMs(user) };
  }

  const match = await comparePin(pin, user.withdraw_pin_hash);

  if (match) {
    await passwordHash.upgrade('pin', userId, pin, user.withdraw_pin_hash);
    await pool.query(
      `UPDATE users SET withdraw_pin_failed_attempts=0, withdraw_pin_locked_until=NULL WHERE id=$1`,
      [userId]
    );
    await logPinEvent(userId, 'verify_success', { ip });
    return { success: true };
  }

  // আগে এখানে failed_attempts আলাদাভাবে SELECT করে, JS-এ +1 করে, তারপর UPDATE দিয়ে লেখা হতো —
  // দুই ধাপের মাঝে কোনো লক না থাকায় একগুচ্ছ concurrent ভুল PIN গেস (paymentLimiter-এর সীমার
  // মধ্যেই, কিন্তু ৫-এর বেশি) সবাই একই stale count থেকে attempts=1 হিসাব করত, ফলে ১৫-মিনিট
  // লক কখনোই ট্রিগার হতো না। এখন একটাই atomic UPDATE ... SET col = col + 1 ব্যবহার করা হয়েছে
  // যা Postgres-এ row-level lock নিয়ে সিরিয়ালাইজড হয় — concurrent রিকোয়েস্টগুলো একে একে
  // (queued) প্রসেস হয়, প্রতিটা আসল আগের মান দেখে বাড়ায়, তাই কাউন্ট মিস হয় না।
  const lockedUntil = new Date(Date.now() + LOCK_DURATION_MS);
  const upd = await pool.query(
    `UPDATE users
     SET withdraw_pin_failed_attempts = withdraw_pin_failed_attempts + 1,
         withdraw_pin_locked_until = CASE
           WHEN withdraw_pin_failed_attempts + 1 >= $2 THEN $3
           ELSE withdraw_pin_locked_until
         END
     WHERE id = $1
     RETURNING withdraw_pin_failed_attempts, withdraw_pin_locked_until`,
    [userId, MAX_FAILED_ATTEMPTS, lockedUntil]
  );
  const attempts = upd.rows[0].withdraw_pin_failed_attempts;

  if (attempts >= MAX_FAILED_ATTEMPTS) {
    await logPinEvent(userId, 'verify_failed', { ip });
    await logPinEvent(userId, 'locked', { ip });
    return { success: false, locked: true, remainingMs: LOCK_DURATION_MS };
  }

  await logPinEvent(userId, 'verify_failed', { ip });
  return { success: false, attemptsLeft: MAX_FAILED_ATTEMPTS - attempts };
}

// ==================== অ্যাডমিন PIN রিসেট ====================
// অ্যাডমিন কখনোই আসল PIN দেখতে/সেট করতে পারে না — শুধু হ্যাশ ক্লিয়ার করে দেয়,
// এরপর ইউজারকে নতুন করে PIN তৈরি করতে হয়
/** একই স্টাফ এই ইউজারের রিসেট কোড দেখে থাকলে false, কিছুই বদলায় না (services/securityResetGuard.js)। */
async function adminResetPin(userId, adminId, adminUsername, ip) {
  const done = await withTransaction(async (client) => {
    if (!(await securityResetGuard.claim(client, { userId, adminId, action: securityResetGuard.PIN_RESET }))) return false;
    await client.query(
    `UPDATE users SET withdraw_pin_hash=NULL, withdraw_pin_updated_at=NOW(), withdraw_pin_admin_reset_at=clock_timestamp(),
      withdraw_pin_failed_attempts=0, withdraw_pin_locked_until=NULL WHERE id=$1`,
    [userId]
    );
    return true;
  });
  if (done) await logPinEvent(userId, 'admin_reset', { actorType: 'admin', actorId: adminId, actorUsername: adminUsername, ip });
  return done;
}

// ==================== বর্তমান PIN স্ট্যাটাস (Security পেজ ও Admin প্যানেলে ব্যবহৃত) ====================
async function getPinStatus(userId) {
  const result = await pool.query(
    `SELECT withdraw_pin_hash, withdraw_pin_created_at, withdraw_pin_updated_at,
            withdraw_pin_failed_attempts, withdraw_pin_locked_until
     FROM users WHERE id=$1`,
    [userId]
  );
  const user = result.rows[0] || {};
  return {
    configured: !!user.withdraw_pin_hash,
    createdAt: user.withdraw_pin_created_at || null,
    updatedAt: user.withdraw_pin_updated_at || null,
    locked: isLocked(user),
    remainingMs: lockRemainingMs(user)
  };
}

module.exports = {
  PIN_LENGTH,
  MAX_FAILED_ATTEMPTS,
  LOCK_DURATION_MS,
  isWeakPin,
  pinNeedsAdminReset,
  createPin,
  resetPinWithPassword,
  updatePin,
  verifyPin,
  adminResetPin,
  getPinStatus,
  logPinEvent,
  isLocked,
  passwordMatchesPin,
  pinMatchesPassword
};
