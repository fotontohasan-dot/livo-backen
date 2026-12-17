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

const crypto = require('crypto');
const bcrypt = require('bcryptjs');
const { pool } = require('../db');
const { validatePassword, BCRYPT_COST } = require('../utils/passwordPolicy');

// মূল সাইটের রেজিস্ট্রেশনের একই ইউজারনেম নিয়ম (routes/auth.js)
const USERNAME_RE = /^[A-Za-z0-9_.]{3,20}$/;
const LINK_CODE_RE = /^[a-z0-9]{10}$/;
const LINK_ALPHABET = 'abcdefghjkmnpqrstuvwxyz23456789'; // বিভ্রান্তিকর অক্ষর (0/o, 1/l/i) বাদ

// ইউজার না থাকলেও bcrypt চালানো হয়, যাতে সময় দেখে "এই ইউজারনেম আছে কিনা" বোঝা না যায়
const DUMMY_HASH = bcrypt.hashSync('dummy-agent-password-for-constant-time', BCRYPT_COST);

class AgentError extends Error {
  constructor(code) {
    super(code);
    this.code = code; // locale key
  }
}

function newLinkCode() {
  const bytes = crypto.randomBytes(10);
  let out = '';
  for (let i = 0; i < 10; i++) out += LINK_ALPHABET[bytes[i] % LINK_ALPHABET.length];
  return out;
}

function isLinkCode(code) {
  return typeof code === 'string' && LINK_CODE_RE.test(code);
}

function cleanUsername(raw) {
  return typeof raw === 'string' ? raw.trim() : '';
}

function checkPassword(password, username) {
  const policy = validatePassword(password, { username });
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

const PUBLIC_COLS = 'id, username, link_code, balance, is_blocked, created_at, last_login_at';

async function createAgent({ username: rawUsername, password, adminId }) {
  const username = cleanUsername(rawUsername);
  if (!USERNAME_RE.test(username)) throw new AgentError('agent_err_username_format');
  checkPassword(password, username);
  const hash = await bcrypt.hash(String(password), BCRYPT_COST);
  for (let attempt = 0; attempt < 5; attempt++) {
    try {
      const r = await pool.query(
        `INSERT INTO agents (username, password_hash, link_code, created_by)
         VALUES ($1, $2, $3, $4) RETURNING ${PUBLIC_COLS}`,
        [username, hash, newLinkCode(), adminId || null]
      );
      return r.rows[0];
    } catch (err) {
      if (err.code !== '23505') throw err;
      if (String(err.constraint || '').includes('username')) throw new AgentError('agent_err_username_taken');
      // link_code-এর সংঘর্ষ (খুবই বিরল) — নতুন কোড দিয়ে আবার
    }
  }
  throw new AgentError('agent_err_generic');
}

async function listAgents() {
  const r = await pool.query(`SELECT ${PUBLIC_COLS} FROM agents ORDER BY id DESC`);
  return r.rows;
}

async function getAgent(id) {
  const r = await pool.query(`SELECT ${PUBLIC_COLS} FROM agents WHERE id = $1`, [id]);
  return r.rows[0] || null;
}

async function getAgentByCode(code) {
  if (!isLinkCode(code)) return null;
  const r = await pool.query(`SELECT ${PUBLIC_COLS} FROM agents WHERE link_code = $1`, [code]);
  return r.rows[0] || null;
}

/** সেশন যাচাইয়ের জন্য — ব্লক বা session_version বদলালে সেশন অচল। */
async function getSessionAgent(id) {
  const r = await pool.query(`SELECT ${PUBLIC_COLS}, session_version FROM agents WHERE id = $1`, [id]);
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
      'SELECT id, username, password_hash, is_blocked, session_version, link_code FROM agents WHERE link_code = $1 AND LOWER(username) = LOWER($2)',
      [code, username]
    );
    row = r.rows[0] || null;
  }
  const ok = await bcrypt.compare(String(password || ''), row ? row.password_hash : DUMMY_HASH);
  if (!row || !ok) throw new AgentError('agent_err_bad_login');
  if (row.is_blocked) throw new AgentError('agent_err_blocked');
  await pool.query('UPDATE agents SET last_login_at = NOW() WHERE id = $1', [row.id]);
  return { id: row.id, username: row.username, link_code: row.link_code, session_version: row.session_version };
}

async function setBlocked(id, blocked) {
  const r = await pool.query(
    'UPDATE agents SET is_blocked = $2, session_version = session_version + 1 WHERE id = $1 RETURNING id',
    [id, !!blocked]
  );
  if (!r.rowCount) throw new AgentError('agent_err_not_found');
}

async function setPassword(id, password) {
  const agent = await getAgent(id);
  if (!agent) throw new AgentError('agent_err_not_found');
  checkPassword(password, agent.username);
  const hash = await bcrypt.hash(String(password), BCRYPT_COST);
  await pool.query(
    'UPDATE agents SET password_hash = $2, session_version = session_version + 1 WHERE id = $1',
    [id, hash]
  );
}

function toAmount(amount) {
  const n = Number(amount);
  if (!Number.isFinite(n) || n <= 0) throw new AgentError('validate_invalid_amount');
  return Math.round(n * 100) / 100;
}

/** অ্যাডমিন → এজেন্ট। ফেরত: নতুন ব্যালেন্স। */
async function creditAgent(id, amount, { adminId, note } = {}) {
  const amt = toAmount(amount);
  return withTx(async (client) => {
    const r = await client.query(
      'UPDATE agents SET balance = balance + $2 WHERE id = $1 RETURNING balance',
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
    const cur = await client.query('SELECT balance FROM agents WHERE id = $1 FOR UPDATE', [id]);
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

async function getLedger(agentId, { limit = 50, offset = 0 } = {}) {
  const r = await pool.query(
    `SELECT l.id, l.kind, l.amount, l.balance_after, l.note, l.created_at, l.user_id, u.username AS user_username
       FROM agent_ledger l LEFT JOIN users u ON u.id = l.user_id
      WHERE l.agent_id = $1
      ORDER BY l.created_at DESC, l.id DESC
      LIMIT $2 OFFSET $3`,
    [agentId, limit, offset]
  );
  return r.rows;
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

module.exports = {
  AgentError,
  USERNAME_RE,
  isLinkCode,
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
  getTotals
};
