// tests/parity/admins.js
// অ্যাডমিনের কাজ মেলানোর সরঞ্জাম (settle.js, approve.js)
const crypto = require('crypto');
const { TAG, CSRF, q } = require('./twins');
const J = JSON.stringify;

/** দ্বিতীয় ধাপের কোড এইমাত্র দেওয়া অ্যাডমিন */
async function newAdmin(over = {}, sess = {}) {
  const now = Date.now(); const ms = 30 * 86400000; const name = `${TAG}ad${crypto.randomBytes(6).toString('hex')}`;
  const u = { username: name, role: 'admin', role_key: 'super_admin', coins: '0', ...over }; const keys = Object.keys(u);
  const id = (await q(`INSERT INTO users (password, phone, ${keys.join(', ')}) VALUES ('x', $1, ${keys.map((_, i) => `$${i + 2}`).join(', ')}) RETURNING id`, [`017${String(crypto.randomInt(1e8)).padStart(8, '0')}`, ...Object.values(u)])).rows[0].id;
  const sid = crypto.randomBytes(18).toString('base64url'); const sig = crypto.createHmac('sha256', process.env.SESSION_SECRET).update(sid).digest('base64').replace(/=+$/, '');
  const s = { cookie: { originalMaxAge: ms, expires: new Date(now + ms).toISOString(), httpOnly: true, secure: process.env.NODE_ENV === 'production', sameSite: 'lax', path: '/' }, csrfSecret: CSRF, langRestored: true, lang: 'bn', adminLoginAt: now - 5000, adminSeenAt: now - 5000, adminStepUp: { id, at: now }, user: { id, role: 'admin', username: name, coins: '0' }, ...sess };
  await q("INSERT INTO user_sessions (sid, sess, expire) VALUES ($1, $2, NOW() + INTERVAL '29 days')", [sid, J(s)]);
  return { id, sid, cookie: `connect.sid=${encodeURIComponent(`s:${sid}.${sig}`)}` };
}
const session = async (a) => { const s = (await q('SELECT sess, expire > NOW() + INTERVAL \'29 days\' AS long FROM user_sessions WHERE sid = $1', [a.sid])).rows[0]; const { user, adminStepUp, adminLoginAt, adminSeenAt, cookie, ...rest } = s.sess; return J(Object.entries({ ...rest, long: s.long, seen: Date.now() - adminSeenAt < 120000, age: Math.round(cookie.originalMaxAge / 600000), role: user.role }).sort()); };
module.exports = { newAdmin, session };
