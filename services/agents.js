'use strict';
// services/agents.js
// ---------------------------------------------------------------------------
// এজেন্ট সিস্টেম — মেইন অ্যাডমিন → এজেন্ট → এজেন্ট-ইউজার।
//
// এই ফাইলে (ধাপ ১): এজেন্ট তৈরি, লগইন যাচাই, ব্লক/আনব্লক, পাসওয়ার্ড বদল,
// আর অ্যাডমিন থেকে এজেন্টকে ব্যালেন্স দেওয়া/কেটে নেওয়া।
//
// নিয়ম:
//   • এজেন্ট users টেবিলে নেই — তাই এজেন্টের ইউজারনেম/পাসওয়ার্ড মূল সাইটে কাজ করে না।
//   • এজেন্টের লগইন শুধু তার নিজের লিংকে (/ag/<link_code>) চলে; অন্য এজেন্টের লিংকে নয়।
//   • ব্যালেন্সের প্রতিটা নড়াচড়া agent_ledger-এ, ব্যালেন্স বদলের একই ট্রানজেকশনে।
//   • কেটে নেওয়ার সময় ব্যালেন্সের বেশি চাইলে কিছুই কাটা হয় না (শূন্যে আটকে দেওয়া নয়)।
//   • ব্লক বা পাসওয়ার্ড বদলালে session_version বাড়ে → এজেন্টের সব খোলা সেশন বাতিল।
// ---------------------------------------------------------------------------

const { randomString } = require('../utils/secureRandom');
const passwordHash = require('./passwordHash');
const { pool } = require('../db');
const { isAllowedUsername } = require('../utils/identity');
const secretBox = require('../utils/secretBox');
const money = require('../utils/money');
const { verifyTotpTokenWithStep } = require('./twofactor');
const { validatePassword, ADMIN_MIN_LENGTH } = require('../utils/passwordPolicy');

// মূল সাইটের রেজিস্ট্রেশনের একই ইউজারনেম নিয়ম (routes/auth.js)
const LINK_CODE_RE = /^[a-z0-9]{10}$/;
const LINK_ALPHABET = 'abcdefghjkmnpqrstuvwxyz23456789'; // বিভ্রান্তিকর অক্ষর (0/o, 1/l/i) বাদ


class AgentError extends Error {
  constructor(code) {
    super(code);
    this.code = code; // locale key
  }
}

function newLinkCode() {
  return randomString(LINK_ALPHABET, 10);
}

function isLinkCode(code) {
  return typeof code === 'string' && LINK_CODE_RE.test(code);
}

function cleanUsername(raw) {
  return typeof raw === 'string' ? raw.trim() : '';
}

const AGENT_PASSWORD_MIN = 8;

// এজেন্ট নিজে টাকা নাড়ে, তাই অ্যাডমিনের মতোই ১৪; এজেন্টের ইউজার সাধারণ ইউজারের মতো ৮
function checkPassword(password, username, { staff = false } = {}) {
  const policy = validatePassword(password, { own: [username], minLength: staff ? ADMIN_MIN_LENGTH : AGENT_PASSWORD_MIN, minLengthReason: staff ? 'profile_password_min_length_admin' : 'agent_password_min_length' });
  if (!policy.valid) throw new AgentError(policy.reason);
}

async function withTx(fn) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const out = await fn(client);
    await client.query('COMMIT');
    return out;
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    throw err;
  } finally {
    client.release();
  }
}

const PUBLIC_COLS = 'id, username, link_code, user_link_code, balance, is_blocked, created_at, last_login_at';

async function createAgent({ username: rawUsername, password, adminId }) {
  const username = cleanUsername(rawUsername);
  if (!isAllowedUsername(username)) throw new AgentError('agent_err_username_format');
  checkPassword(password, username, { staff: true });
  const hash = await passwordHash.hash(password);
  for (let attempt = 0; attempt < 5; attempt++) {
    try {
      const r = await pool.query(
        `INSERT INTO agents (username, password_hash, link_code, user_link_code, created_by)
         VALUES ($1, $2, $3, $4, $5) RETURNING ${PUBLIC_COLS}`,
        [username, hash, newLinkCode(), newLinkCode(), adminId || null]
      );
      return r.rows[0];
    } catch (err) {
      if (err.code !== '23505') throw err;
      if (String(err.constraint || '').includes('username')) throw new AgentError('agent_err_username_taken');
      // link_code / user_link_code-এর সংঘর্ষ (খুবই বিরল) — নতুন কোড দিয়ে আবার
    }
  }
  throw new AgentError('agent_err_generic');
}

async function listAgents() {
  const r = await pool.query(`SELECT ${PUBLIC_COLS} FROM agents WHERE deleted_at IS NULL ORDER BY id DESC`);
  return r.rows;
}

async function getAgent(id) {
  const r = await pool.query(`SELECT ${PUBLIC_COLS} FROM agents WHERE id = $1`, [id]);
  return r.rows[0] || null;
}

async function getAgentByUserCode(code) {
  if (!isLinkCode(code)) return null;
  const r = await pool.query(`SELECT ${PUBLIC_COLS} FROM agents WHERE user_link_code = $1 AND deleted_at IS NULL`, [code]);
  return r.rows[0] || null;
}

async function getAgentByCode(code) {
  if (!isLinkCode(code)) return null;
  const r = await pool.query(`SELECT ${PUBLIC_COLS} FROM agents WHERE link_code = $1 AND deleted_at IS NULL`, [code]);
  return r.rows[0] || null;
}

/** সেশন যাচাইয়ের জন্য — ব্লক বা session_version বদলালে সেশন অচল। */
async function getSessionAgent(id) {
  const r = await pool.query(`SELECT ${PUBLIC_COLS}, session_version FROM agents WHERE id = $1 AND deleted_at IS NULL`, [id]);
  return r.rows[0] || null;
}

/**
 * লিংক + ইউজারনেম + পাসওয়ার্ড। ইউজারনেম অন্য এজেন্টের হলে, বা লিংক ভুল হলে — একই "ভুল তথ্য"।
 * পাসওয়ার্ড ঠিক হলেই কেবল "ব্লক করা" জানানো হয়।
 */
async function authenticate(code, rawUsername, password) {
  const username = cleanUsername(rawUsername);
  let row = null;
  if (isLinkCode(code) && username) {
    const r = await pool.query(
      'SELECT id, username, password_hash, is_blocked, session_version, link_code FROM agents WHERE link_code = $1 AND LOWER(username) = LOWER($2) AND deleted_at IS NULL',
      [code, username]
    );
    row = r.rows[0] || null;
  }
  const ok = await passwordHash.verifyLogin(password, row && row.password_hash);
  if (!row || !ok) throw new AgentError('agent_err_bad_login');
  if (row.is_blocked) throw new AgentError('agent_err_blocked');
  await passwordHash.upgrade('agent', row.id, password, row.password_hash);
  return { id: row.id, username: row.username, link_code: row.link_code, session_version: row.session_version };
}

// ==================== এজেন্টের 2FA ====================
// লগইনে পাসওয়ার্ডের পরে অথেন্টিকেটর কোড বাধ্যতামূলক। ফোন হারালে অ্যাডমিন রিসেট করে, পরের লগইনে নতুন করে সেট হয়।

async function get2FAState(id) {
  const r = await pool.query('SELECT totp_enabled FROM agents WHERE id = $1 AND deleted_at IS NULL AND is_blocked = false', [id]);
  return r.rows[0] || null;
}

/** প্রথমবার চালু — আগে থেকে চালু থাকলে বদলায় না। ভুল কোড = false */
async function enable2FA(id, secret, code) {
  const verdict = verifyTotpTokenWithStep(secret, String(code || '').trim());
  if (!verdict.valid) return false;
  const r = await pool.query(
    `UPDATE agents SET totp_secret = $2, totp_enabled = true, totp_last_used_step = $3
      WHERE id = $1 AND totp_enabled = false AND deleted_at IS NULL AND is_blocked = false`,
    [id, secretBox.encrypt(secret), verdict.step]);
  return r.rowCount === 1;
}

/** লগইনের কোড; প্রতিটি time-step একবারই চলে। */
async function verify2FA(id, code) {
  const r = await pool.query(
    'SELECT totp_secret FROM agents WHERE id = $1 AND totp_enabled = true AND deleted_at IS NULL AND is_blocked = false', [id]);
  const secret = r.rows[0] && secretBox.decrypt(r.rows[0].totp_secret);
  if (!secret) return false;
  const verdict = verifyTotpTokenWithStep(secret, String(code || '').trim());
  if (!verdict.valid) return false;
  const claim = await pool.query(
    'UPDATE agents SET totp_last_used_step = $2 WHERE id = $1 AND (totp_last_used_step IS NULL OR totp_last_used_step < $2)',
    [id, verdict.step]);
  return claim.rowCount === 1;
}

const markLogin = (id) => pool.query('UPDATE agents SET last_login_at = NOW() WHERE id = $1', [id]);

async function reset2FA(id) {
  const r = await pool.query(
    `UPDATE agents SET totp_secret = NULL, totp_enabled = false, totp_last_used_step = NULL, session_version = session_version + 1
      WHERE id = $1 AND deleted_at IS NULL`, [id]);
  if (!r.rowCount) throw new AgentError('agent_err_not_found');
}

async function setBlocked(id, blocked) {
  const r = await pool.query(
    'UPDATE agents SET is_blocked = $2, session_version = session_version + 1 WHERE id = $1 RETURNING id',
    [id, !!blocked]
  );
  if (!r.rowCount) throw new AgentError('agent_err_not_found');
  // এজেন্ট ব্লক = তার সব ইউজারও বন্ধ (middleware/auth.js isUserActive এজেন্টের ব্লকও দেখে)।
  // ৩০ সেকেন্ডের ক্যাশ সাথে সাথে মুছে ফেলা হয়, আর ব্লক হলে খোলা সেশনও বাতিল।
  const users = await pool.query('SELECT id FROM users WHERE agent_id = $1', [id]);
  for (const u of users.rows) {
    await forgetUserStatus(u.id);
    if (blocked) await revokeUserSessions(u.id);
  }
}

async function forgetUserStatus(userId) {
  const cache = require('./cache');
  const cacheKeys = require('./cacheKeys');
  await cache.del(cacheKeys.userActiveStatus(userId)).catch(() => {});
  await cache.del(agentUserCacheKey(userId)).catch(() => {});
}

async function revokeUserSessions(userId) {
  try {
    await require('./deviceTracking').revokeAllOtherSessions(userId, '', 'AGENT');
  } catch (err) {
    console.error('agent user session revoke error:', err.message);
  }
}

async function setPassword(id, password) {
  const agent = await getAgent(id);
  if (!agent) throw new AgentError('agent_err_not_found');
  checkPassword(password, agent.username, { staff: true });
  const hash = await passwordHash.hash(password);
  await pool.query(
    'UPDATE agents SET password_hash = $2, session_version = session_version + 1 WHERE id = $1',
    [id, hash]
  );
}

function toAmount(amount) {
  const n = Number(amount);
  if (!Number.isFinite(n) || n <= 0) throw new AgentError('validate_invalid_amount');
  return money.round2(n);
}

/** অ্যাডমিন → এজেন্ট। ফেরত: নতুন ব্যালেন্স। */
async function creditAgent(id, amount, { adminId, note } = {}) {
  const amt = toAmount(amount);
  return withTx(async (client) => {
    const r = await client.query(
      'UPDATE agents SET balance = balance + $2 WHERE id = $1 AND deleted_at IS NULL RETURNING balance',
      [id, amt]
    );
    if (!r.rowCount) throw new AgentError('agent_err_not_found');
    const after = r.rows[0].balance;
    await client.query(
      `INSERT INTO agent_ledger (agent_id, kind, amount, balance_after, admin_id, note)
       VALUES ($1, 'admin_credit', $2, $3, $4, $5)`,
      [id, amt, after, adminId || null, note || null]
    );
    return Number(after);
  });
}

/** এজেন্ট → অ্যাডমিন (কেটে নেওয়া)। ব্যালেন্সের বেশি হলে কিছুই কাটা হয় না। */
async function debitAgent(id, amount, { adminId, note } = {}) {
  const amt = toAmount(amount);
  return withTx(async (client) => {
    const cur = await client.query('SELECT balance FROM agents WHERE id = $1 AND deleted_at IS NULL FOR UPDATE', [id]);
    if (!cur.rowCount) throw new AgentError('agent_err_not_found');
    if (Number(cur.rows[0].balance) < amt) throw new AgentError('agent_err_insufficient');
    const r = await client.query(
      'UPDATE agents SET balance = balance - $2 WHERE id = $1 RETURNING balance',
      [id, amt]
    );
    const after = r.rows[0].balance;
    await client.query(
      `INSERT INTO agent_ledger (agent_id, kind, amount, balance_after, admin_id, note)
       VALUES ($1, 'admin_debit', $2, $3, $4, $5)`,
      [id, amt, after, adminId || null, note || null]
    );
    return Number(after);
  });
}

async function getLedger(agentId, { limit = 50, offset = 0, kinds = null } = {}) {
  const r = await pool.query(
    `SELECT l.id, l.kind, l.amount, l.balance_after, l.note, l.created_at, l.user_id, u.username AS user_username
       FROM agent_ledger l LEFT JOIN users u ON u.id = l.user_id
      WHERE l.agent_id = $1 AND ($4::text[] IS NULL OR l.kind = ANY($4::text[]))
      ORDER BY l.created_at DESC, l.id DESC
      LIMIT $2 OFFSET $3`,
    [agentId, limit, offset, kinds]
  );
  return r.rows;
}

/** অ্যাডমিনের লেনদেন হিস্ট্রি: সব এজেন্টকে দেওয়া/নেওয়া, নতুন আগে (ডিলিট করা এজেন্টেরও — ইতিহাস থাকে)। */
async function getAdminLedger({ limit = 200 } = {}) {
  const r = await pool.query(
    `SELECT l.id, l.kind, l.amount, l.balance_after, l.note, l.created_at, a.id AS agent_id, a.username AS agent_username
       FROM agent_ledger l JOIN agents a ON a.id = l.agent_id
      WHERE l.kind IN ('admin_credit', 'admin_debit')
      ORDER BY l.created_at DESC, l.id DESC LIMIT $1`,
    [limit]
  );
  return r.rows;
}

/**
 * এজেন্ট ডিলিট (অ্যাডমিন) — সফট: লেজার/ইতিহাস থাকে, লগইন/লিংক/তালিকা থেকে বাদ, তার সব ইউজার বন্ধ।
 * ব্যালেন্স থাকলেও ডিলিট হয় (মালিকের সিদ্ধান্ত): ব্যালেন্স যেমন আছে থেকে যায়, শুধু ব্যবহার বন্ধ।
 */
async function deleteAgent(id) {
  await withTx(async (client) => {
    const a = await client.query('SELECT balance FROM agents WHERE id = $1 AND deleted_at IS NULL FOR UPDATE', [id]);
    if (!a.rows[0]) throw new AgentError('agent_err_not_found');
    await client.query('UPDATE agents SET deleted_at = NOW(), is_blocked = true, session_version = session_version + 1 WHERE id = $1', [id]);
  });
  const users = await pool.query('SELECT id FROM users WHERE agent_id = $1', [id]);
  for (const u of users.rows) { await forgetUserStatus(u.id); await revokeUserSessions(u.id); }
}

/** এজেন্টের ইউজার ডিলিট — সফট (users.deleted_at), ব্যালেন্স থাকলেও (মালিকের সিদ্ধান্ত); সাথে সাথে লগআউট। */
async function deleteAgentUser(agentId, userId) {
  await withTx(async (client) => {
    const r = await client.query('SELECT coins FROM users WHERE id = $1 AND agent_id = $2 AND deleted_at IS NULL FOR UPDATE', [userId, agentId]);
    if (!r.rows[0]) throw new AgentError('agent_err_user_not_found');
    await client.query('UPDATE users SET deleted_at = NOW(), is_banned = true WHERE id = $1', [userId]);
  });
  await forgetUserStatus(userId);
  await revokeUserSessions(userId);
}

/** অ্যাডমিনের কাছ থেকে মোট পাওয়া / ফেরত দেওয়া */
async function getTotals(agentId) {
  const r = await pool.query(
    `SELECT COALESCE(SUM(amount) FILTER (WHERE kind = 'admin_credit'), 0) AS from_admin,
            COALESCE(SUM(amount) FILTER (WHERE kind = 'admin_debit'), 0)  AS to_admin
       FROM agent_ledger WHERE agent_id = $1`,
    [agentId]
  );
  return { fromAdmin: Number(r.rows[0].from_admin), toAdmin: Number(r.rows[0].to_admin) };
}

// ==================== এজেন্ট-ইউজার (ধাপ ২) ====================
// এজেন্ট-ইউজার users টেবিলেই থাকে (agent_id সেট), যাতে সব গেম/প্রোভাইডার ওয়ালেট আগের মতোই চলে
// (users.coins)। ইউজারনেম পুরো সাইটে অনন্য — সাধারণ ইউজারের সাথেও মিলতে পারবে না।
// ব্যালেন্স: এজেন্ট শুধু নিজের ব্যালেন্স থেকে দেয়; নিলে এজেন্টের ব্যালেন্সে ফেরে।
// লক-ক্রম সবসময় আগে এজেন্ট, পরে ইউজার — দুই দিকের লেনদেনে deadlock হয় না।

const AGENT_USER_TTL_SECONDS = 30;

// এজেন্ট-ইউজারের জন্য সবসময় বন্ধ ফিচার (middleware/featureGate.js + middleware/agentUserGuard.js)
const AGENT_USER_BLOCKED_FEATURES = Object.freeze([
  'deposit', 'withdrawal', 'vip', 'cashback', 'referral', 'missions', 'lucky_wheel', 'daily_rewards',
  'free_bet', 'leaderboard', 'promotions', 'live_chat', 'tournaments', 'tickets'
]);
function agentUserCacheKey(userId) { return `agentuser:${userId}`; }

/**
 * ইউজার এজেন্টের কিনা (৩০ সেকেন্ড ক্যাশ)। সাধারণ ইউজারের জন্য { agentId: null }।
 * ব্লক বদলালে forgetUserStatus() ক্যাশ মোছে।
 */
async function getAgentUserStatus(userId) {
  const load = async () => {
    const r = await pool.query(
      `SELECT u.agent_id, a.is_blocked, a.user_link_code
         FROM users u LEFT JOIN agents a ON a.id = u.agent_id
        WHERE u.id = $1`,
      [userId]
    );
    const row = r.rows[0];
    if (!row || !row.agent_id) return { agentId: null };
    return { agentId: row.agent_id, agentBlocked: !!row.is_blocked, userCode: row.user_link_code };
  };
  try {
    const cache = require('./cache');
    const v = await cache.getOrSet(agentUserCacheKey(userId), AGENT_USER_TTL_SECONDS, load);
    if (v && Object.prototype.hasOwnProperty.call(v, 'agentId')) return v;
  } catch (e) { /* ক্যাশ ব্যর্থ — সরাসরি DB */ }
  return load();
}

/** হিসাবের (টার্নওভার, VIP, ক্যাশব্যাক ...) গার্ড — এজেন্ট-ইউজারের খেলা এগুলোতে গোনা হয় না। */
async function isAgentUser(userId, db) {
  if (!userId) return false;
  const r = await (db || pool).query('SELECT agent_id FROM users WHERE id = $1', [userId]);
  return !!(r.rows[0] && r.rows[0].agent_id);
}

async function createAgentUser(agentId, { username: rawUsername, password }) {
  const username = cleanUsername(rawUsername);
  if (!isAllowedUsername(username)) throw new AgentError('agent_err_username_format');
  checkPassword(password, username);
  const taken = await pool.query('SELECT 1 FROM users WHERE LOWER(username) = LOWER($1)', [username]);
  if (taken.rowCount) throw new AgentError('agent_err_username_taken');
  const hash = await passwordHash.hash(password);
  try {
    const r = await pool.query(
      `INSERT INTO users (username, password, role, coins, agent_id, password_changed_at, created_at)
       VALUES ($1, $2, 'user', 0, $3, NOW(), NOW())
       RETURNING id, username, coins, is_banned, created_at`,
      [username, hash, agentId]
    );
    return r.rows[0];
  } catch (err) {
    if (err.code === '23505') throw new AgentError('agent_err_username_taken');
    throw err;
  }
}

/** অ্যাডমিনের সার্চ: নামের অংশ দিয়ে সব এজেন্টের ইউজার খোঁজা (সর্বোচ্চ ৫০), কোন এজেন্টের সেটাসহ। */
async function searchAgentUsers(q) {
  const term = String(q || '').trim().slice(0, 30);
  if (!term) return [];
  const like = '%' + term.replace(/[\\%_]/g, (c) => '\\' + c) + '%';
  const r = await pool.query(
    `SELECT u.id, u.username, u.coins, COALESCE(u.is_banned, false) AS is_banned, u.last_login,
            a.id AS agent_id, a.username AS agent_username
       FROM users u JOIN agents a ON a.id = u.agent_id
      WHERE u.deleted_at IS NULL AND u.username ILIKE $1
      ORDER BY u.username ASC LIMIT 50`,
    [like]
  );
  return r.rows;
}

async function listAgentUsers(agentId) {
  const r = await pool.query(
    `SELECT u.id, u.username, u.coins, COALESCE(u.is_banned, false) AS is_banned, u.created_at, u.last_login,
            COALESCE(SUM(l.amount) FILTER (WHERE l.kind = 'user_credit'), 0) AS given,
            COALESCE(SUM(l.amount) FILTER (WHERE l.kind = 'user_debit'), 0)  AS taken
       FROM users u
       LEFT JOIN agent_ledger l ON l.user_id = u.id AND l.agent_id = u.agent_id
      WHERE u.agent_id = $1 AND u.deleted_at IS NULL
      GROUP BY u.id
      ORDER BY u.id DESC`,
    [agentId]
  );
  return r.rows;
}

async function getAgentUser(agentId, userId) {
  const r = await pool.query(
    'SELECT id, username, coins, COALESCE(is_banned, false) AS is_banned, created_at, last_login FROM users WHERE id = $1 AND agent_id = $2',
    [userId, agentId]
  );
  return r.rows[0] || null;
}

/** এজেন্ট → ইউজার। ফেরত: { agentBalance, userBalance } */
async function creditUser(agentId, userId, amount) {
  const amt = toAmount(amount);
  return withTx(async (client) => {
    const a = await client.query('SELECT balance, is_blocked FROM agents WHERE id = $1 FOR UPDATE', [agentId]);
    if (!a.rowCount) throw new AgentError('agent_err_not_found');
    if (a.rows[0].is_blocked) throw new AgentError('agent_err_blocked');
    const u = await client.query('SELECT id FROM users WHERE id = $1 AND agent_id = $2 FOR UPDATE', [userId, agentId]);
    if (!u.rowCount) throw new AgentError('agent_err_user_not_found');
    if (Number(a.rows[0].balance) < amt) throw new AgentError('agent_err_insufficient_own');
    const ab = await client.query('UPDATE agents SET balance = balance - $2 WHERE id = $1 RETURNING balance', [agentId, amt]);
    const ub = await client.query('UPDATE users SET coins = coins + $2 WHERE id = $1 RETURNING coins', [userId, amt]);
    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'agent_credit', 'এজেন্ট ব্যালেন্স দিয়েছেন')`,
      [userId, amt]
    );
    await client.query(
      `INSERT INTO agent_ledger (agent_id, kind, amount, balance_after, user_id) VALUES ($1, 'user_credit', $2, $3, $4)`,
      [agentId, amt, ab.rows[0].balance, userId]
    );
    return { agentBalance: Number(ab.rows[0].balance), userBalance: Number(ub.rows[0].coins) };
  });
}

/** ইউজার → এজেন্ট (কেটে নেওয়া)। ইউজারের ব্যালেন্সের বেশি হলে কিছুই কাটে না। */
async function debitUser(agentId, userId, amount) {
  const amt = toAmount(amount);
  return withTx(async (client) => {
    const a = await client.query('SELECT balance, is_blocked FROM agents WHERE id = $1 FOR UPDATE', [agentId]);
    if (!a.rowCount) throw new AgentError('agent_err_not_found');
    if (a.rows[0].is_blocked) throw new AgentError('agent_err_blocked');
    const u = await client.query('SELECT coins FROM users WHERE id = $1 AND agent_id = $2 FOR UPDATE', [userId, agentId]);
    if (!u.rowCount) throw new AgentError('agent_err_user_not_found');
    if (Number(u.rows[0].coins) < amt) throw new AgentError('agent_err_user_insufficient');
    const ub = await client.query('UPDATE users SET coins = coins - $2 WHERE id = $1 RETURNING coins', [userId, amt]);
    const ab = await client.query('UPDATE agents SET balance = balance + $2 WHERE id = $1 RETURNING balance', [agentId, amt]);
    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'agent_debit', 'এজেন্ট ব্যালেন্স নিয়েছেন')`,
      [userId, -amt]
    );
    await client.query(
      `INSERT INTO agent_ledger (agent_id, kind, amount, balance_after, user_id) VALUES ($1, 'user_debit', $2, $3, $4)`,
      [agentId, amt, ab.rows[0].balance, userId]
    );
    return { agentBalance: Number(ab.rows[0].balance), userBalance: Number(ub.rows[0].coins) };
  });
}

async function setUserBlocked(agentId, userId, blocked) {
  // এজেন্ট শুধু নিজের দেওয়া ব্লক তুলতে পারে; অ্যাডমিনের ব্যান (banned_by_agent = false) নয়
  const r = await pool.query(blocked
    ? `UPDATE users SET banned_by_agent = (is_banned IS NOT TRUE OR banned_by_agent), is_banned = true WHERE id = $1 AND agent_id = $2 AND deleted_at IS NULL RETURNING id`
    : `UPDATE users SET is_banned = false, banned_by_agent = false WHERE id = $1 AND agent_id = $2 AND deleted_at IS NULL AND (is_banned IS NOT TRUE OR banned_by_agent) RETURNING id`,
  [userId, agentId]);
  if (!r.rowCount) throw new AgentError(await getAgentUser(agentId, userId) ? 'agent_err_banned_by_admin' : 'agent_err_user_not_found');
  await forgetUserStatus(userId);
  if (blocked) await revokeUserSessions(userId);
}

async function setUserPassword(agentId, userId, password) {
  const user = await getAgentUser(agentId, userId);
  if (!user) throw new AgentError('agent_err_user_not_found');
  checkPassword(password, user.username);
  if (await require('./withdrawPin').passwordMatchesPin(userId, String(password))) {
    throw new AgentError('password_same_as_pin');
  }
  const hash = await passwordHash.hash(password);
  await pool.query(
    'UPDATE users SET password = $3, password_changed_at = NOW(), password_reset_at = clock_timestamp(), must_reset_password = false, password_unusable = false WHERE id = $1 AND agent_id = $2',
    [userId, agentId, hash]
  );
  await revokeUserSessions(userId);
}

/** এজেন্টের ইউজার-লিংকে লগইন — শুধু এই এজেন্টের ইউজার, এজেন্ট ব্লক থাকলে নয়। */
async function authenticateAgentUser(userCode, rawUsername, password) {
  const username = cleanUsername(rawUsername);
  let row = null;
  if (isLinkCode(userCode) && username) {
    const r = await pool.query(
      `SELECT u.id, u.username, u.email, u.phone, u.password, u.role, u.coins, u.demo_balance, u.avatar,
              COALESCE(u.is_banned, false) AS is_banned,
              u.self_exclude_until, u.email_verified, u.deleted_at, a.is_blocked AS agent_blocked
         FROM users u JOIN agents a ON a.id = u.agent_id
        WHERE a.user_link_code = $1 AND LOWER(u.username) = LOWER($2)`,
      [userCode, username]
    );
    row = r.rows[0] || null;
  }
  const ok = await passwordHash.verifyLogin(password, row && row.password);
  if (!row || !ok || row.deleted_at) throw new AgentError('agent_err_bad_login');
  if (row.is_banned || row.agent_blocked) throw new AgentError('agent_err_blocked');
  row.password = await passwordHash.upgrade('user', row.id, password, row.password);
  delete row.agent_blocked;
  delete row.deleted_at;
  return row;
}

module.exports = {
  forgetUserStatus,
  get2FAState, enable2FA, verify2FA, reset2FA, markLogin,
  AgentError,
  getAdminLedger,
  deleteAgent,
  deleteAgentUser,
  searchAgentUsers,
  isLinkCode,
  newLinkCode,
  createAgent,
  listAgents,
  getAgent,
  getAgentByCode,
  getSessionAgent,
  authenticate,
  setBlocked,
  setPassword,
  creditAgent,
  debitAgent,
  getLedger,
  getTotals,
  getAgentByUserCode,
  getAgentUserStatus,
  agentUserCacheKey,
  isAgentUser,
  createAgentUser,
  listAgentUsers,
  getAgentUser,
  creditUser,
  debitUser,
  setUserBlocked,
  setUserPassword,
  authenticateAgentUser,
  AGENT_USER_BLOCKED_FEATURES
};
