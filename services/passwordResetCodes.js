// services/passwordResetCodes.js
// ---------------------------------------------------------------------------
// অ্যাডমিন-মাধ্যমে পাসওয়ার্ড রিসেট কোড।
//
// কেন: বেশিরভাগ অ্যাকাউন্ট শুধু username দিয়ে খোলা — ইমেইল নেই, তাই ইমেইলে
// রিসেট লিংক পাঠানো যায় না। এখন ফ্লো:
//   ১. ইউজার /forgot-password-এ username/ইমেইল/ফোন দেয় → createRequest()
//      একটা র‍্যান্ডম, মেয়াদি কোড বানিয়ে password_reset_requests-এ রাখে।
//   ২. অ্যাডমিন প্যানেলের "Password Resets" পাতায় revealCode() দিয়ে কোডটা দেখে
//      সাপোর্ট চ্যাট/ফোনে ইউজারকে দেন (প্রতিবার দেখা audit-লগ হয়)।
//   ৩. ইউজার /reset-password/code-এ username + কোড + নতুন পাসওয়ার্ড দেয় →
//      redeem() কোড যাচাই করে পাসওয়ার্ড বদলায়, কোড একবারেই শেষ।
//
// নিরাপত্তা:
// - কোড crypto.randomInt দিয়ে, ৩১-অক্ষরের বর্ণমালা (0/O, 1/I/L বাদ) × ৮ ঘর ≈ ৪০ বিট।
// - DB-তে দুটো রূপ: code_hash = HMAC-SHA256(সার্ভার-কী, userId:code) — যাচাইয়ের জন্য;
//   code_encrypted = AES-256-GCM (utils/secretBox) — শুধু অ্যাডমিনকে দেখানোর জন্য।
// - প্রতি রিকোয়েস্টে সর্বোচ্চ MAX_ATTEMPTS ভুল চেষ্টা, তারপর কোড 'locked'।
// - মেয়াদ ADMIN_RESET_CODE_TTL_MINUTES (ডিফল্ট ৩০, ১০–১২০-এ আটকানো) — অ্যাডমিনের
//   হাতে কোড পৌঁছে দেওয়ার সময় লাগে, তাই ইমেইল-লিংকের ১৫ মিনিটের চেয়ে বেশি।
// - একজন ইউজারের একটাই 'pending' কোড (partial unique index)। মেয়াদ থাকতে আবার
//   অনুরোধ করলে নতুন কোড বানানো হয় না।
// - যাচাই + পাসওয়ার্ড আপডেট + কোড 'used' — একটাই ট্রানজ্যাকশন, রো লক (FOR UPDATE),
//   তাই একই কোড দুবার কাজে লাগে না।
// ---------------------------------------------------------------------------

const crypto = require('crypto');
const { pool } = require('../db');
const { minLengthFor } = require('../utils/passwordPolicy');
const secretBox = require('../utils/secretBox');
const securityResetGuard = require('./securityResetGuard');

const CODE_ALPHABET = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789';
const CODE_LENGTH = 8;
const MAX_ATTEMPTS = 5;
const DEFAULT_TTL_MINUTES = 30;
const MIN_TTL_MINUTES = 10;
const MAX_TTL_MINUTES = 120;

const STATUSES = ['pending', 'used', 'expired', 'locked', 'cancelled'];

function ttlMinutes() {
  const n = Math.floor(Number(process.env.ADMIN_RESET_CODE_TTL_MINUTES));
  if (!Number.isFinite(n) || n <= 0) return DEFAULT_TTL_MINUTES;
  return Math.min(MAX_TTL_MINUTES, Math.max(MIN_TTL_MINUTES, n));
}

function generateCode() {
  let out = '';
  for (let i = 0; i < CODE_LENGTH; i++) out += CODE_ALPHABET[crypto.randomInt(CODE_ALPHABET.length)];
  return out;
}

/** ইউজার যেভাবেই লিখুক ("abcd-efgh", " ABCD EFGH ") — একই রূপে আনা। */
function normalizeCode(value) {
  return String(value == null ? '' : value).toUpperCase().replace(/[^A-Z0-9]/g, '');
}

/** অ্যাডমিন/ইউজারকে দেখানোর রূপ: ABCD-EFGH */
function formatCode(code) {
  const c = normalizeCode(code);
  return c.length === CODE_LENGTH ? `${c.slice(0, 4)}-${c.slice(4)}` : c;
}

function hmacKey() {
  const raw =
    process.env.SETTINGS_ENCRYPTION_KEY ||
    process.env.TELEGRAM_SETTINGS_KEY ||
    process.env.BACKUP_ENCRYPTION_KEY ||
    process.env.SESSION_SECRET ||
    '';
  if (!raw) throw new Error('পাসওয়ার্ড রিসেট কোডের জন্য সার্ভার-কী নেই — SETTINGS_ENCRYPTION_KEY (বা SESSION_SECRET) সেট করুন।');
  // secretBox-এর এনক্রিপশন কী থেকে আলাদা করতে ডোমেইন-লেবেল দিয়ে আলাদা কী বের করা হয়
  return crypto.createHmac('sha256', String(raw)).update('password-reset-code/v1').digest();
}

function hashCode(userId, code) {
  return crypto.createHmac('sha256', hmacKey()).update(`${userId}:${normalizeCode(code)}`).digest('hex');
}

function safeEqualHex(a, b) {
  const ba = Buffer.from(String(a), 'hex');
  const bb = Buffer.from(String(b), 'hex');
  return ba.length === bb.length && ba.length > 0 && crypto.timingSafeEqual(ba, bb);
}

/** username / ইমেইল / ফোন — লগইনের মতো একই নিয়মে ইউজার খোঁজা। */
async function findUserByIdentifier(identifier, db = pool) {
  const v = typeof identifier === 'string' ? identifier.trim() : '';
  if (!v || v.length > 254) return null;
  const lowered = v.includes('@') ? v.toLowerCase() : v;
  const r = await db.query(
    `SELECT id, username, phone, email, email_verified, role, role_key FROM users
      WHERE (LOWER(email) = $1 OR phone = $1 OR username = $1)
        AND agent_id IS NULL -- এজেন্ট-ইউজারের পাসওয়ার্ড শুধু তার এজেন্ট বদলায়
      ORDER BY (username = $1) DESC, id ASC
      LIMIT 1`,
    [lowered]
  );
  return r.rows[0] || null;
}

/** কোড দিয়ে রিসেট চলে কি না — সরাসরি রিসেটের একই শর্ত; সারি লক করে পড়ে। */
async function isCodeResettable(userId, client) {
  const u = (await client.query(
    'SELECT role, role_key, agent_id, deleted_at, is_banned FROM users WHERE id = $1 FOR UPDATE', [userId])).rows[0];
  return !!u && directResetRefusal(u) === null;
}

/** মেয়াদ পেরোনো pending কোডগুলোকে 'expired' করা (তালিকা ও নতুন অনুরোধের আগে)। */
async function expireStale(db = pool) {
  await db.query(
    `UPDATE password_reset_requests SET status = 'expired'
      WHERE status = 'pending' AND expires_at <= NOW()`
  );
}

/**
 * ইউজারের জন্য রিসেট কোড তৈরি (বা মেয়াদ থাকা আগের কোডটাই রাখা)।
 * শুধু সাধারণ সক্রিয় ইউজার (directResetRefusal); অন্যদের জন্য null।
 * @returns {Promise<null|{ id:number, created:boolean, expiresAt:Date }>}
 */
async function createRequest(userId, { ip = null, userAgent = null } = {}) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    // একই ইউজারের দুটো সমান্তরাল অনুরোধ যেন দুটো কোড না বানায়
    await client.query('SELECT pg_advisory_xact_lock(hashtext($1))', [`pwreset:${userId}`]);
    if (!(await isCodeResettable(userId, client))) {
      await client.query('ROLLBACK');
      return null;
    }
    await client.query(
      `UPDATE password_reset_requests SET status = 'expired'
        WHERE user_id = $1 AND status = 'pending' AND expires_at <= NOW()`,
      [userId]
    );
    const existing = await client.query(
      `SELECT id, expires_at FROM password_reset_requests
        WHERE user_id = $1 AND status = 'pending' LIMIT 1`,
      [userId]
    );
    if (existing.rows[0]) {
      await client.query('COMMIT');
      return { id: existing.rows[0].id, created: false, expiresAt: existing.rows[0].expires_at };
    }
    const code = generateCode();
    const minutes = ttlMinutes();
    const ins = await client.query(
      `INSERT INTO password_reset_requests
         (user_id, code_hash, code_encrypted, requested_ip, requested_ua, expires_at)
       VALUES ($1, $2, $3, $4, $5, NOW() + ($6 || ' minutes')::interval)
       RETURNING id, expires_at`,
      [userId, hashCode(userId, code), secretBox.encrypt(code), ip ? String(ip).slice(0, 64) : null,
        userAgent ? String(userAgent).slice(0, 255) : null, String(minutes)]
    );
    await client.query('COMMIT');
    return { id: ins.rows[0].id, created: true, expiresAt: ins.rows[0].expires_at };
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    throw err;
  } finally {
    client.release();
  }
}

/** অ্যাডমিন তালিকা। */
async function listRequests({ status = 'pending', q = '', page = 1, limit = 30 } = {}) {
  await expireStale();
  const params = [];
  const cond = [];
  if (status && status !== 'all' && STATUSES.includes(status)) {
    params.push(status);
    cond.push(`r.status = $${params.length}`);
  }
  if (q) {
    params.push(`%${String(q).slice(0, 100)}%`);
    cond.push(`(u.username ILIKE $${params.length} OR u.email ILIKE $${params.length} OR u.phone ILIKE $${params.length})`);
  }
  const where = cond.length ? `WHERE ${cond.join(' AND ')}` : '';
  const total = parseInt((await pool.query(
    `SELECT COUNT(*) FROM password_reset_requests r JOIN users u ON u.id = r.user_id ${where}`, params
  )).rows[0].count, 10);
  const offset = (Math.max(1, page) - 1) * limit;
  const rows = (await pool.query(
    `SELECT r.id, r.user_id, r.status, r.attempts, r.requested_ip, r.created_at, r.expires_at,
            r.revealed_at, r.used_at, r.cancelled_at, r.user_note, r.note_at,
            u.username, u.phone, u.email,
            ra.username AS revealed_by_name, ca.username AS cancelled_by_name
       FROM password_reset_requests r
       JOIN users u ON u.id = r.user_id
       LEFT JOIN users ra ON ra.id = r.revealed_by
       LEFT JOIN users ca ON ca.id = r.cancelled_by
       ${where}
      ORDER BY (r.status = 'pending') DESC, r.created_at DESC
      LIMIT $${params.length + 1} OFFSET $${params.length + 2}`,
    [...params, limit, offset]
  )).rows;
  return { rows, total, page: Math.max(1, page), limit, totalPages: Math.max(1, Math.ceil(total / limit)) };
}

async function countPending() {
  const r = await pool.query(
    `SELECT COUNT(*) FROM password_reset_requests WHERE status = 'pending' AND expires_at > NOW()`
  );
  return parseInt(r.rows[0].count, 10);
}

/**
 * অ্যাডমিনকে কোড দেখানো — শুধু মেয়াদ থাকা pending কোড।
 * @returns {{ ok:true, code:string, username:string, expiresAt:Date } | { ok:false, reason:string }}
 */
async function revealCode(requestId, adminId) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const refuse = async (reason) => { await client.query('ROLLBACK'); return { ok: false, reason }; };
    const target = (await client.query('SELECT user_id FROM password_reset_requests WHERE id = $1', [requestId])).rows[0];
    if (!target || !(await isCodeResettable(target.user_id, client))) return await refuse('not_pending');
    if (!(await securityResetGuard.claim(client, { userId: target.user_id, adminId, action: securityResetGuard.CODE_VIEWED }))) {
      return await refuse('same_staff');
    }
    const row = (await client.query(
      `UPDATE password_reset_requests r
          SET revealed_by = COALESCE(r.revealed_by, $2), revealed_at = COALESCE(r.revealed_at, NOW())
         FROM users u
        WHERE r.id = $1 AND u.id = r.user_id AND r.status = 'pending' AND r.expires_at > NOW()
        RETURNING r.code_encrypted, r.expires_at, u.username, u.phone, r.user_id`,
      [requestId, adminId]
    )).rows[0];
    if (!row) return await refuse('not_pending');
    const code = formatCode(secretBox.decrypt(row.code_encrypted));
    await client.query('COMMIT');
    return { ok: true, code, username: row.username, phone: row.phone || null, userId: row.user_id, expiresAt: row.expires_at };
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    throw err;
  } finally {
    client.release();
  }
}

async function cancelRequest(requestId, adminId) {
  const r = await pool.query(
    `UPDATE password_reset_requests SET status = 'cancelled', cancelled_by = $2, cancelled_at = NOW()
      WHERE id = $1 AND status = 'pending' RETURNING user_id`,
    [requestId, adminId]
  );
  return r.rows[0] || null;
}

/**
 * কোড যাচাই করে পাসওয়ার্ড বদলানো (একটাই ট্রানজ্যাকশন)।
 * hashPassword — কোড মিললে তবেই চালানো হয় (ভুল কোডে bcrypt-এর খরচ হয় না)।
 * @returns {{ ok:true, user:{id,username}, requestId } | { ok:false, reason:'invalid'|'expired'|'locked' , attemptsLeft?:number }}
 */
async function redeem({ identifier, code, passwordLength = 0, hashPassword }) {
  const normalized = normalizeCode(code);
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const user = await findUserByIdentifier(identifier, client);
    if (!user || normalized.length !== CODE_LENGTH) {
      await client.query('ROLLBACK');
      return { ok: false, reason: 'invalid' };
    }
    const req = (await client.query(
      `SELECT id, code_hash, attempts, expires_at <= NOW() AS is_expired
         FROM password_reset_requests
        WHERE user_id = $1 AND status = 'pending'
        FOR UPDATE`,
      [user.id]
    )).rows[0];
    if (!req) {
      await client.query('ROLLBACK');
      return { ok: false, reason: 'invalid' };
    }
    if (req.is_expired) {
      await client.query(`UPDATE password_reset_requests SET status = 'expired' WHERE id = $1`, [req.id]);
      await client.query('COMMIT');
      return { ok: false, reason: 'expired' };
    }
    if (!safeEqualHex(hashCode(user.id, normalized), req.code_hash)) {
      const attempts = req.attempts + 1;
      const locked = attempts >= MAX_ATTEMPTS;
      await client.query(
        `UPDATE password_reset_requests SET attempts = $2, status = CASE WHEN $3 THEN 'locked' ELSE status END
          WHERE id = $1`,
        [req.id, attempts, locked]
      );
      await client.query('COMMIT');
      return locked ? { ok: false, reason: 'locked' } : { ok: false, reason: 'invalid', attemptsLeft: MAX_ATTEMPTS - attempts };
    }
    // কোড মেলার পরেই অ্যাকাউন্ট-ভেদে ন্যূনতম দৈর্ঘ্য; ছোট হলে কোড খরচ হয় না
    if (passwordLength < minLengthFor(user)) {
      await client.query('ROLLBACK');
      return { ok: false, reason: 'too_short' };
    }
    if (!(await isCodeResettable(user.id, client))) {
      await client.query('ROLLBACK');
      return { ok: false, reason: 'invalid' };
    }
    const hashed = await hashPassword();
    await client.query(
      `UPDATE users SET password = $1, password_changed_at = NOW(), password_reset_at = NOW(),
              reset_token = NULL, reset_token_expiry = NULL, must_reset_password = false, password_unusable = false
        WHERE id = $2`,
      [hashed, user.id]
    );
    await client.query(
      `UPDATE password_reset_requests SET status = 'used', used_at = NOW() WHERE id = $1`,
      [req.id]
    );
    await client.query('COMMIT');
    return { ok: true, user, requestId: req.id };
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    throw err;
  } finally {
    client.release();
  }
}

// ==================== সরাসরি রিসেট (কোড ছাড়া) ====================
// /forgot-password: ইউজারনেম / ফোন / ইমেইল + নতুন পাসওয়ার্ড — মালিকের নির্ধারিত নীতি।
// শুধু সাধারণ ইউজার; admin / role_key / এজেন্টের ইউজার / ব্যান / ডিলিট করা অ্যাকাউন্ট কখনো নয়।
// PIN, transaction password, ব্যাংক কার্ড, KYC ও email_verified এখানে ছোঁয়া হয় না।

/** @returns {null|string} না-যোগ্য হওয়ার কারণ (শুধু অডিট লগের জন্য; ব্যবহারকারীকে জানানো হয় না) */
function directResetRefusal(u) {
  if (String(u.role || 'user').toLowerCase() !== 'user') return 'privileged_role';
  if (u.role_key) return 'privileged_role_key';
  if (u.agent_id !== null && u.agent_id !== undefined) return 'agent_user';
  if (u.deleted_at) return 'deleted';
  if (u.is_banned) return 'banned';
  return null;
}

/** ইনপুট কোন অ্যাকাউন্টের — যোগ্যতা দেখে না (রেট-লিমিট কী ও রিসেট একই অ্যাকাউন্ট ধরে) */
const RESOLVE_ANY_SQL = `SELECT id, username, role, role_key, agent_id, deleted_at, is_banned FROM users
  WHERE (LOWER(email) = $1 OR phone = $1 OR username = $1)
  ORDER BY (username = $1) DESC, id ASC LIMIT 1`;
function resetLookupValue(identifier) {
  const v = typeof identifier === 'string' ? identifier.trim() : '';
  if (!v || v.length > 254) return null;
  return v.includes('@') ? v.toLowerCase() : v;
}
async function resolveAccountId(identifier) {
  const v = resetLookupValue(identifier);
  if (!v) return null;
  const r = await pool.query(RESOLVE_ANY_SQL, [v]);
  return r.rows[0] ? r.rows[0].id : null;
}

/**
 * @returns {Promise<{ok:true,user:{id:number,username:string}}|{ok:false,reason:string,userId?:number}>}
 */
async function directReset({ identifier, passwordHash }) {
  const v = resetLookupValue(identifier);
  if (!v) return { ok: false, reason: 'not_found' };
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const user = (await client.query(`${RESOLVE_ANY_SQL} FOR UPDATE`, [v])).rows[0];
    const refusal = user ? directResetRefusal(user) : 'not_found';
    if (refusal) {
      await client.query('ROLLBACK');
      return { ok: false, reason: refusal, userId: user ? user.id : undefined };
    }
    await client.query(
      `UPDATE users SET password = $1, password_changed_at = NOW(),
              password_reset_at = clock_timestamp(), password_direct_reset_at = clock_timestamp(),
              reset_token = NULL, reset_token_expiry = NULL, must_reset_password = false, password_unusable = false
        WHERE id = $2`,
      [passwordHash, user.id]
    );
    await client.query(
      `UPDATE password_reset_requests SET status = 'cancelled' WHERE user_id = $1 AND status = 'pending'`,
      [user.id]
    );
    await client.query('COMMIT');
    return { ok: true, user: { id: user.id, username: user.username } };
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    throw err;
  } finally {
    client.release();
  }
}

// ==================== ইউজারের কাছে কোড পৌঁছানোর পথ ====================
// লগআউট অবস্থায় সাইটের সাপোর্ট চ্যাট খোলে না, তাই:
//  (ক) অ্যাডমিন-সেট করা সাপোর্ট টেলিগ্রাম/হোয়াটসঅ্যাপ — রিসেট পাতায় বাটন হিসেবে দেখায়
//      (site_settings: support_telegram_url, support_whatsapp)
//  (খ) নতুন অনুরোধে অ্যাডমিনের টেলিগ্রামে নোটিফিকেশন (কোড ছাড়া)
//  (গ) অ্যাডমিন প্যানেল থেকে ইউজারের রেজিস্টার করা নম্বরে হোয়াটসঅ্যাপ/এসএমএস — waLink()/smsLink()

const SUPPORT_TELEGRAM_KEY = 'support_telegram_url';
const SUPPORT_WHATSAPP_KEY = 'support_whatsapp';
const SUPPORT_MESSENGER_KEY = 'support_messenger';
const SUPPORT_PHONE_KEY = 'support_phone';

/** m.me/<page>, facebook.com/<page> বা শুধু পেজ-নাম → https://m.me/<page>; অন্য কিছু হলে null */
function normalizeMessenger(raw) {
  const v = String(raw == null ? '' : raw).trim();
  if (!v) return null;
  const m = v.match(/^(?:https?:\/\/)?(?:www\.)?(?:m\.me|messenger\.com\/t|(?:m\.|web\.)?facebook\.com)\/([A-Za-z0-9.\-_]{3,80})\/?$/i)
    || v.match(/^([A-Za-z0-9.\-_]{3,80})$/);
  return m ? `https://m.me/${m[1]}` : null;
}

/** https://t.me/<name> বা @name → https://t.me/<name>; অন্য কিছু হলে null */
function normalizeTelegramUrl(raw) {
  const v = String(raw == null ? '' : raw).trim();
  if (!v) return null;
  const m = v.match(/^(?:https?:\/\/)?(?:t\.me|telegram\.me)\/([A-Za-z0-9_+]{3,64})\/?$/i) || v.match(/^@([A-Za-z0-9_]{3,64})$/);
  return m ? `https://t.me/${m[1]}` : null;
}

/**
 * ফোন নম্বর → wa.me-র আন্তর্জাতিক রূপ (শুধু অঙ্ক)। বাংলাদেশি 01XXXXXXXXX → 8801XXXXXXXXX।
 * বৈধ না হলে null।
 */
function toIntlPhone(raw) {
  let d = String(raw == null ? '' : raw).replace(/[^0-9]/g, '');
  if (/^01[3-9]\d{8}$/.test(d)) d = `88${d}`;
  else if (/^1[3-9]\d{8}$/.test(d)) d = `880${d}`;
  else if (d.startsWith('00')) d = d.slice(2);
  return /^\d{8,15}$/.test(d) ? d : null;
}

async function getSupportContact() {
  let all = {};
  try { all = await require('./settings').getSettings(); } catch (_) { /* সেটিং না পেলে বাটন দেখাবে না */ }
  return {
    telegramUrl: normalizeTelegramUrl(all[SUPPORT_TELEGRAM_KEY]),
    whatsapp: toIntlPhone(all[SUPPORT_WHATSAPP_KEY]),
    messengerUrl: normalizeMessenger(all[SUPPORT_MESSENGER_KEY]),
    phone: toIntlPhone(all[SUPPORT_PHONE_KEY])
  };
}

function waLink(intlPhone, text) {
  return intlPhone ? `https://wa.me/${intlPhone}?text=${encodeURIComponent(text)}` : null;
}
function smsLink(rawPhone, text) {
  const d = String(rawPhone == null ? '' : rawPhone).replace(/[^0-9+]/g, '');
  return d.length >= 8 ? `sms:${d}?body=${encodeURIComponent(text)}` : null;
}

/** অ্যাডমিনের টেলিগ্রামে নতুন রিসেট অনুরোধের খবর — কোড কখনো টেলিগ্রামে যায় না। */
async function notifyAdminsOfRequest(req, user, requestId) {
  try {
    const { notifyTelegram } = require('./telegramNotify');
    const { escapeHtml } = require('./telegramApi');
    let adminUrl = '/admin/password-resets';
    try { adminUrl = require('../utils/publicUrl').buildUrl(req, '/admin/password-resets'); } catch (_) { /* আপেক্ষিক লিংক */ }
    const phone = user.phone ? ` · 📱 ${escapeHtml(String(user.phone).slice(0, 20))}` : '';
    const text = [
      '🔑 <b>পাসওয়ার্ড রিসেট অনুরোধ</b>',
      `ইউজার: ${escapeHtml(String(user.username).slice(0, 100))} (user_id: ${user.id})${phone}`,
      `অনুরোধ #${requestId} · কোড ${ttlMinutes()} মিনিট কার্যকর`,
      '',
      `অ্যাডমিন প্যানেল → পাসওয়ার্ড রিসেট থেকে কোড দেখে ইউজারকে পাঠান: ${escapeHtml(adminUrl)}`
    ].join('\n');
    await notifyTelegram(text, { category: 'security', disablePreview: true });
  } catch (err) {
    console.error('password reset telegram notify error:', err.message);
  }
}

// ==================== রিসেট পাতা থেকে সাপোর্টে বার্তা ====================
// কোনো সেটিং ছাড়াই সবসময় চালু পথ: ইউজার বার্তা লেখে → ইউজারের pending অনুরোধে জমা হয়
// (না থাকলে তৈরি হয়) → অ্যাডমিন প্যানেলে ওই সারিতে দেখায় + অ্যাডমিনের টেলিগ্রামে যায়।
// স্প্যাম ঠেকাতে: প্রতি অনুরোধে বার্তা সর্বোচ্চ ১০০০ অক্ষর জমে, আর ৬০ সেকেন্ডে একবারের বেশি নয়।
const NOTE_MAX = 300;
const NOTE_TOTAL_MAX = 1000;
const NOTE_COOLDOWN_SECONDS = 60;

function cleanNote(raw) {
  return String(raw == null ? '' : raw).replace(/[\u0000-\u0008\u000B-\u001F\u007F]/g, '').trim().slice(0, NOTE_MAX);
}

/** @returns {{ stored:boolean, requestId?:number }} */
async function addUserNote(requestId, note) {
  const r = await pool.query(
    `UPDATE password_reset_requests
        SET user_note = RIGHT(COALESCE(user_note || E'\n', '') || to_char(NOW() AT TIME ZONE 'Asia/Dhaka', 'DD Mon HH24:MI') || ' — ' || $2, $3),
            note_at = NOW()
      WHERE id = $1 AND status = 'pending'
        AND (note_at IS NULL OR note_at < NOW() - ($4 || ' seconds')::interval)
      RETURNING id`,
    [requestId, note, NOTE_TOTAL_MAX, String(NOTE_COOLDOWN_SECONDS)]
  );
  return { stored: !!r.rows[0], requestId };
}

async function notifyAdminsOfMessage(req, user, requestId, note) {
  try {
    const { notifyTelegram } = require('./telegramNotify');
    const { escapeHtml } = require('./telegramApi');
    let adminUrl = '/admin/password-resets';
    try { adminUrl = require('../utils/publicUrl').buildUrl(req, '/admin/password-resets'); } catch (_) { /* আপেক্ষিক লিংক */ }
    const phone = user.phone ? ` · 📱 ${escapeHtml(String(user.phone).slice(0, 20))}` : '';
    const text = [
      '💬 <b>পাসওয়ার্ড রিসেট — ইউজারের বার্তা</b>',
      `ইউজার: ${escapeHtml(String(user.username).slice(0, 100))} (user_id: ${user.id})${phone}`,
      `অনুরোধ #${requestId}`,
      '',
      escapeHtml(note),
      '',
      `পরিচয় যাচাই করে রেজিস্টার করা নম্বরে কোড পাঠান: ${escapeHtml(adminUrl)}`
    ].join('\n');
    await notifyTelegram(text, { category: 'support', disablePreview: true });
  } catch (err) {
    console.error('password reset message notify error:', err.message);
  }
}

module.exports = {
  NOTE_MAX, cleanNote, addUserNote, notifyAdminsOfMessage,
  SUPPORT_TELEGRAM_KEY, SUPPORT_WHATSAPP_KEY, SUPPORT_MESSENGER_KEY, SUPPORT_PHONE_KEY, normalizeMessenger,
  normalizeTelegramUrl, toIntlPhone, getSupportContact, waLink, smsLink, notifyAdminsOfRequest,
  CODE_LENGTH, MAX_ATTEMPTS, STATUSES,
  ttlMinutes, generateCode, normalizeCode, formatCode, hashCode,
  findUserByIdentifier, createRequest, listRequests, countPending, revealCode, cancelRequest, redeem, expireStale,
  directReset, resolveAccountId
};
