// services/dbAccessWatch.js
// ডাটাবেসে কে কী পারে তার নজরদারি (services/scheduler.js; শুধু পড়ে ও জানায়):
//   ১) role, টেবিলের অনুমতি, সারি-ভিত্তিক সুরক্ষা বা policy বদলালে
//   ২) নতুন কোনো ডাটাবেস ইউজার (অ্যাপ ও migration-এর বাইরে) সরাসরি যুক্ত থাকলে
// কে কোন কমান্ড দিয়েছে তা PostgreSQL-এর নিজের লগে থাকে; সেটা হোস্টিং-এর সেটিং।
const crypto = require('crypto');
const { pool } = require('../db');

const KEY = 'db_access_state';
const notify = (opts) => require('./telegramNotifications').notifySecurityEvent(opts);

const PARTS = {
  'ডাটাবেসের ইউজার': `SELECT r.rolname AS a, concat_ws(',', r.rolsuper, r.rolcreaterole, r.rolcreatedb, r.rolbypassrls, r.rolcanlogin) AS b,
      COALESCE((SELECT string_agg(g.rolname, ',' ORDER BY g.rolname) FROM pg_auth_members m JOIN pg_roles g ON g.oid = m.roleid WHERE m.member = r.oid), '') AS c
    FROM pg_roles r WHERE r.rolname NOT LIKE 'pg\\_%' ORDER BY 1`,
  'টেবিলের অনুমতি': `SELECT c.relname AS a, COALESCE((SELECT string_agg(x::text, ',' ORDER BY x::text) FROM unnest(c.relacl) x), '') AS b, pg_get_userbyid(c.relowner) AS c
    FROM pg_class c WHERE c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r', 'p', 'v', 'S') ORDER BY 1`,
  'সারি-ভিত্তিক সুরক্ষা': `SELECT c.relname AS a, concat_ws(',', c.relrowsecurity, c.relforcerowsecurity) AS b,
      COALESCE((SELECT string_agg(concat_ws('|', p.policyname, p.cmd, p.roles::text, p.qual, p.with_check), ';' ORDER BY p.policyname) FROM pg_policies p WHERE p.schemaname = 'public' AND p.tablename = c.relname), '') AS c
    FROM pg_class c WHERE c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r', 'p') AND (c.relrowsecurity OR EXISTS (SELECT 1 FROM pg_policies p WHERE p.schemaname = 'public' AND p.tablename = c.relname)) ORDER BY 1`
};
const digest = (v) => crypto.createHash('sha256').update(String(v)).digest('hex').slice(0, 16);

/** প্রতিটা অংশের { নাম: ছাপ }; কোনো অনুমতির লেখা জমা হয় না */
async function snapshot() {
  const out = {};
  for (const [part, sql] of Object.entries(PARTS)) out[part] = Object.fromEntries((await pool.query(sql)).rows.map((r) => [r.a, digest(`${r.b}#${r.c}`)]));
  return out;
}
function diff(before, after) {
  const changes = [];
  for (const part of Object.keys(PARTS)) {
    const [x, y] = [before[part] || {}, after[part] || {}];
    const names = [...new Set([...Object.keys(x), ...Object.keys(y)])].filter((n) => x[n] !== y[n]);
    if (names.length) changes.push(`${part}: ${names.slice(0, 8).join(', ')}${names.length > 8 ? ` ও আরও ${names.length - 8}টা` : ''}`);
  }
  return changes;
}

const user = (url) => { try { return decodeURIComponent(new URL(url).username); } catch (_) { return ''; } };
/** অ্যাপ ও migration-এর ইউজার ছাড়া যারা এখন যুক্ত */
async function strangers(env = process.env) {
  const known = [user(env.DATABASE_URL), user(env.MIGRATION_DATABASE_URL)].filter(Boolean);
  const r = await pool.query(`SELECT DISTINCT usename AS u FROM pg_stat_activity
    WHERE datname = current_database() AND usename IS NOT NULL AND usename <> ALL ($1::text[]) ORDER BY 1`, [known]);
  return r.rows.map((x) => x.u);
}

async function check() {
  const after = await snapshot();
  const prev = (await pool.query('SELECT value FROM site_settings WHERE key = $1', [KEY])).rows[0];
  let before = null;
  try { before = prev && JSON.parse(prev.value); } catch (_) { /* ভাঙা হলে নতুন ভিত্তি */ }
  const known = (before && before.users) || [];
  const now = await strangers();
  const direct = before ? now.filter((u) => !known.includes(u)) : []; // হোস্টিং-এর নিজের ইউজার প্রথমবারেই ভিত্তিতে ঢোকে
  after.users = [...new Set([...known, ...now])];
  const changes = before ? diff(before, after) : [];
  if (changes.length || direct.length) {
    const detail = [...changes.map((c) => `বদলেছে: ${c}`), ...(direct.length ? [`নতুন ইউজার সরাসরি যুক্ত: ${direct.join(', ')}`] : [])].join('\n');
    await require('./auditLog').logEvent({ actorType: 'system', actorUsername: 'db-watch', action: 'DB_ACCESS_CHANGED', category: 'security', riskLevel: 'high', details: { changes, direct } });
    await notify({ action: 'ডাটাবেসের অনুমতি বা সংযোগে বদল', detail: `${detail}\nডিপ্লয় বা নিজের কাজ না হলে docs/INCIDENT_PLAN.md দেখুন।` });
  }
  if (!before || changes.length || direct.length) await pool.query('INSERT INTO site_settings (key, value) VALUES ($1, $2) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value', [KEY, JSON.stringify(after)]);
  return { baseline: !before, changes, direct };
}

module.exports = { check, snapshot, diff, strangers };
