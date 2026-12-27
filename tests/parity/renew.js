// tests/parity/renew.js
// সীমা (৪২৯) শেষ হলে একই মানুষের নতুন অ্যাকাউন্ট: পুরনোটার সব ঘর আর সব টেবিলের সারি নতুনটায় যায়, তাই পরীক্ষা সত্যিই পাতা পর্যন্ত পৌঁছায়।
const { Pool } = require('pg'); const { q, newUser } = require('./twins'); const { newAdmin } = require('./admins');
const owner = new Pool({ connectionString: process.env.DATABASE_URL, ssl: false, max: 2 }); let links; let cols; let times = 0;
async function renew(w) {
  if (!w.id || w.fixed) return false; times++;
  links ||= (await owner.query("SELECT DISTINCT table_name AS t, column_name AS c FROM information_schema.columns JOIN information_schema.tables USING (table_schema, table_name) WHERE table_schema = 'public' AND table_type = 'BASE TABLE' AND data_type IN ('integer', 'bigint') AND column_name IN ('user_id', 'earner_id', 'referrer_id', 'referred_id', 'from_user_id', 'sender_id', 'receiver_id', 'referred_user_id', 'referrer_user_id')")).rows;
  cols ||= (await owner.query("SELECT column_name AS c FROM information_schema.columns WHERE table_schema = 'public' AND table_name = 'users' AND is_generated = 'NEVER' AND column_name NOT IN ('id', 'username', 'email', 'phone', 'referral_code', 'google_id', 'password', 'created_at')")).rows.map((r) => r.c);
  const next = await (w.admin ? newAdmin() : newUser()); const c = await owner.connect();
  try {
    await c.query('SET session_replication_role = replica'); await c.query(`UPDATE users n SET ${cols.map((k) => `"${k}" = o."${k}"`).join(', ')}, is_banned = false, must_reset_password = false, deleted_at = NULL, self_exclude_until = NULL FROM users o WHERE n.id = $1 AND o.id = $2`, [next.id, w.id]).catch(() => {});
    for (const l of links) await c.query(`UPDATE "${l.t}" SET "${l.c}" = $1 WHERE "${l.c}" = $2`, [next.id, w.id]).catch(() => {});
  } finally { await c.query('SET session_replication_role = origin').catch(() => {}); c.release(); }
  await q("DELETE FROM rate_limits WHERE key LIKE 'rl:%'"); Object.assign(w, next); return true;
}
module.exports = { renew, count: () => times, close: () => owner.end() };
