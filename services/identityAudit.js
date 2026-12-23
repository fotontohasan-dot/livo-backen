// services/identityAudit.js
// ফোন এক ফরম্যাটে আনা, পরিচয়ের unique index, আর মালিককে দেখানোর তালিকা। কোনো অ্যাকাউন্ট কখনো মোছা বা মেলানো হয় না।
const { pool } = require('../db');

const DIGITS = "regexp_replace(regexp_replace(phone, '\\D', '', 'g'), '^00', '')";
/** utils/identity.js normalizePhone-এর SQL রূপ */
const PHONE_SQL = `CASE WHEN ${DIGITS} ~ '^8801[3-9][0-9]{8}$' THEN substr(${DIGITS}, 3)
  WHEN ${DIGITS} ~ '^1[3-9][0-9]{8}$' THEN '0' || ${DIGITS} ELSE ${DIGITS} END`;

const DUPLICATES = {
  phone: `SELECT array_agg(id ORDER BY id) AS ids FROM users WHERE phone ~ '[0-9]' GROUP BY ${PHONE_SQL} HAVING COUNT(*) > 1`,
  email: 'SELECT array_agg(id ORDER BY id) AS ids FROM users WHERE email IS NOT NULL GROUP BY LOWER(email) HAVING COUNT(*) > 1',
  username: 'SELECT array_agg(id ORDER BY id) AS ids FROM users GROUP BY LOWER(username) HAVING COUNT(*) > 1'
};
const INDEXES = {
  phone: 'CREATE UNIQUE INDEX IF NOT EXISTS uq_users_phone ON users (phone)',
  email: 'CREATE UNIQUE INDEX IF NOT EXISTS uq_users_email_lower ON users (LOWER(email))',
  username: 'CREATE UNIQUE INDEX IF NOT EXISTS uq_users_username_lower ON users (LOWER(username))'
};

/** মাইগ্রেশনে চলে। ডুপ্লিকেট থাকলে সেই index বসে না, পরের বুটে আবার চেষ্টা হয়। আগের ফোন identity_changes-এ থাকে। */
async function applyIdentityRules(db = pool) {
  await db.query(`CREATE TABLE IF NOT EXISTS identity_changes (
    id BIGSERIAL PRIMARY KEY, user_id INTEGER NOT NULL, field TEXT NOT NULL,
    old_value TEXT, new_value TEXT, changed_at TIMESTAMPTZ NOT NULL DEFAULT NOW())`);
  await db.query(`WITH c AS (
      SELECT id, phone AS old, ${PHONE_SQL} AS new, COUNT(*) OVER (PARTITION BY ${PHONE_SQL}) AS n FROM users WHERE phone ~ '[0-9]'
    ), moved AS (
      UPDATE users u SET phone = c.new FROM c WHERE u.id = c.id AND c.old <> c.new AND c.n = 1 RETURNING u.id, c.old, c.new
    ) INSERT INTO identity_changes (user_id, field, old_value, new_value) SELECT id, 'phone', old, new FROM moved`);
  const skipped = [];
  for (const field of Object.keys(INDEXES)) {
    if ((await db.query(DUPLICATES[field])).rowCount) skipped.push(field);
    else await db.query(INDEXES[field]);
  }
  if (skipped.length) console.warn(`⚠️ ${skipped.join(', ')}: একই পরিচয়ে একাধিক অ্যাকাউন্ট আছে, unique index বসেনি। তালিকা: /admin/security-status`);
  return { skipped };
}

/**
 * মালিকের তালিকা: একই পরিচয়ে একাধিক অ্যাকাউন্ট, আর শুধু সংখ্যার ইউজারনেম (ওই নামে আর লগইন হয় না)।
 * ফোন/ইমেইলের মান পাঠানো হয় না, শুধু অ্যাকাউন্ট।
 */
async function listConflicts(db = pool) {
  const groups = [];
  for (const field of Object.keys(DUPLICATES)) {
    for (const r of (await db.query(`${DUPLICATES[field]} LIMIT 50`)).rows) groups.push({ field, ids: r.ids });
  }
  const numeric = (await db.query(
    "SELECT id FROM users WHERE username !~ '[A-Za-z]' AND deleted_at IS NULL ORDER BY id LIMIT 50")).rows.map((r) => r.id);
  if (numeric.length) groups.push({ field: 'numeric', ids: numeric });
  const names = new Map((await db.query('SELECT id, username FROM users WHERE id = ANY($1)', [groups.flatMap((g) => g.ids)]))
    .rows.map((r) => [r.id, r.username]));
  return groups.map((g) => ({ field: g.field, users: g.ids.map((id) => ({ id, username: names.get(id) })) }));
}

module.exports = { applyIdentityRules, listConflicts, PHONE_SQL };
