// services/accountLookup.js
// লগইন, পাসওয়ার্ড রিসেট ও রেট-লিমিট একই নিয়মে অ্যাকাউন্ট খোঁজে, তাই এক ইনপুট সবসময় একই অ্যাকাউন্ট।
// '@' থাকলে শুধু ইমেইল, ফোনের মতো হলে শুধু ফোন, নইলে শুধু ইউজারনেম।
const { pool } = require('../db');
const { normalizeEmail, normalizeUsername, normalizePhone, isPhoneLike } = require('../utils/identity');

/** @returns {null|{by:'email'|'phone'|'username', value:string}} */
function classify(identifier) {
  const raw = typeof identifier === 'string' ? identifier.trim() : '';
  if (!raw || raw.length > 254) return null;
  if (raw.includes('@')) return { by: 'email', value: normalizeEmail(raw) };
  if (isPhoneLike(raw)) return { by: 'phone', value: normalizePhone(raw) };
  return { by: 'username', value: normalizeUsername(raw) };
}

// LOWER()-এর unique index বসার আগে একাধিক মিল থাকলে: হুবহু মিল আগে, তারপর পুরোনো অ্যাকাউন্ট
const WHERE = {
  email: 'LOWER(email) = $1 ORDER BY (email = $1) DESC, id ASC',
  phone: 'phone = $1 ORDER BY id ASC',
  username: 'LOWER(username) = LOWER($1) ORDER BY (username = $1) DESC, id ASC'
};

/** columns ও lock কোডে লেখা স্থির মান, ইউজারের ইনপুট নয়। */
async function findAccount(identifier, { columns = 'id', db = pool, lock = false } = {}) {
  const c = classify(identifier);
  if (!c) return null;
  const r = await db.query(`SELECT ${columns} FROM users WHERE ${WHERE[c.by]} LIMIT 1${lock ? ' FOR UPDATE' : ''}`, [c.value]);
  return r.rows[0] || null;
}

/** রেট-লিমিট কী: একই অ্যাকাউন্টের সব লেখার ধরন একই মান দেয়। */
function identifierKey(identifier) {
  const c = classify(identifier);
  return c ? `${c.by}:${String(c.value).toLowerCase()}` : '';
}

module.exports = { classify, findAccount, identifierKey };
