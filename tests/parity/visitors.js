// tests/parity/visitors.js
// লগইন ছাড়া দর্শক ও লগইনের পরে যা যা থেকে যায় তা পড়া (accounts.js, google.js)
const crypto = require('crypto');
const { SITE, TAG, CSRF, FORM, q, send } = require('./twins');
const UA = 'Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Mobile Safari/537.36';
let ipN = 0; const run = 1 + (Date.now() % 90); const newIp = (net = `10.${run}`) => { ipN++; return `${net}.${ipN >> 8}.${ipN & 255}`; };
const sign = (sid) => `connect.sid=${encodeURIComponent(`s:${sid}.${crypto.createHmac('sha256', process.env.SESSION_SECRET).update(sid).digest('base64').replace(/=+$/, '')}`)}`;
async function guest(over = {}) {
  const sid = crypto.randomBytes(18).toString('base64url'); const ms = 7200000;
  await q("INSERT INTO user_sessions (sid, sess, expire) VALUES ($1, $2, NOW() + INTERVAL '1 hour')", [sid, JSON.stringify({ cookie: { originalMaxAge: ms, expires: new Date(Date.now() + ms).toISOString(), httpOnly: true, secure: process.env.NODE_ENV === 'production', sameSite: 'lax', path: '/' }, csrfSecret: CSRF, ...over })]);
  return { sid, cookie: sign(sid) };
}
const visit = (base, path, g, fields, { ip = newIp(), headers = {}, cookie = '' } = {}) => send(base, 'POST', path, { cookie: g.cookie + cookie, type: FORM, body: new URLSearchParams({ _csrf: CSRF, form_rendered_at: String(Date.now() - 5000), website: '', ...fields }).toString(), headers: { origin: SITE.origin, accept: 'text/html', 'user-agent': UA, 'x-forwarded-for': ip, ...headers } });
const sidOf = (r) => { const c = (r.headers['set-cookie'] || []).find((x) => x.startsWith('connect.sid=')); return c ? decodeURIComponent(c.split(';')[0].slice(12)).slice(2).split('.')[0] : null; };
const VOL = new Set(['date', 'connection', 'keep-alive', 'content-length', 'x-request-id', 'ratelimit-reset', 'content-security-policy', 'content-security-policy-report-only']);
const shape = (r) => JSON.stringify(Object.entries(r.headers).filter(([k]) => !VOL.has(k)).map(([k, v]) => [k, k === 'set-cookie' ? v.map((c) => c.replace(/(connect\.sid|livo_rt)=[^;]+/, '$1=X').replace(/Expires=(?!Thu, 01 Jan 1970)[^;]+/, 'Expires')) : v]).sort());
const clean = (o, drop) => Object.fromEntries(Object.entries(o).filter(([k]) => !drop.includes(k)).map(([k, v]) => [k, /(_at|_login|_activity|_expiry)$/.test(k) && v ? 'সময়' : v]));
async function session(sid) {
  const r = (await q("SELECT sess, EXTRACT(EPOCH FROM expire - NOW())::int AS left FROM user_sessions WHERE sid = $1", [sid])).rows[0]; if (!r) return null;
  const s = r.sess; if (s.user) { delete s.user.id; for (const k of ['username', 'email', 'phone', 'referral_code', 'created_at']) if (s.user[k]) s.user[k] = 'আছে'; }
  // express-session মেয়াদ বসানোর মাঝে ১ মিলিসেকেন্ড পেরোলে originalMaxAge ১ কম লেখে
  s.cookie = { ...s.cookie, expires: !!s.cookie.expires, originalMaxAge: Math.round(s.cookie.originalMaxAge / 1000) }; if (s.rtRotatedAt) s.rtRotatedAt = Math.abs(Date.now() - s.rtRotatedAt) < 60000;
  for (const k of ['pending2FA', 'pendingEnrollment']) if (s[k]) s[k] = { role: s[k].role };
  const sorted = (v) => (v && typeof v === 'object' && !Array.isArray(v) ? Object.fromEntries(Object.entries(v).sort().map(([k, x]) => [k, sorted(x)])) : v);
  return JSON.stringify(sorted({ ...s, days: Math.round(r.left / 86400 * 10) / 10 })).replace(new RegExp(`${TAG}\\.\\d+@`, 'g'), 'X@');
}
async function traces(uid, ip) {
  const rows = async (sql) => (await q(sql, [uid])).rows.map((x) => x.r);
  const drop = ['id', 'user_id', 'sid', 'token_hash', 'family_id', 'username', 'email', 'phone', 'password', 'referral_code', 'verification_token', 'last_ip', 'ip', 'referred_by_id'];
  return {
    user: clean((await q('SELECT to_jsonb(u) AS r FROM users u WHERE id = $1', [uid])).rows[0].r, drop),
    logs: (await rows('SELECT to_jsonb(t) AS r FROM login_logs t WHERE user_id = $1 ORDER BY id')).map((r) => ({ ...clean(r, drop), ip: r.ip === ip })),
    devices: (await rows('SELECT to_jsonb(t) AS r FROM device_sessions t WHERE user_id = $1 ORDER BY id')).map((r) => ({ ...clean(r, drop), ip: r.ip === ip })),
    tokens: (await q('SELECT (sid IS NOT NULL) AS sid, ip, user_agent, kind, rotated_at, revoked_at IS NOT NULL AS revoked, ROUND(EXTRACT(EPOCH FROM expires_at - NOW()) / 86400) AS days FROM refresh_tokens WHERE user_id = $1 ORDER BY id', [uid])).rows.map((r) => ({ ...r, ip: r.ip === ip })),
    // জালিয়াতি-খোঁজা ও ইমেইল কিউতে যায়; মোট কতটা কী ধরনের কাজ জমেছে
    jobs: (await q("SELECT type, payload->>'kind' AS kind, (COALESCE(payload->'args', '{}')::jsonb - '{ip,email,phone}'::text[])::text AS args FROM job_queue WHERE payload->>'userId' = $1::text ORDER BY type, kind", [String(uid)])).rows
  };
}
const settle = () => new Promise((r) => setTimeout(r, 400));
module.exports = { newIp, run, count: () => ipN, sign, guest, visit, sidOf, shape, session, traces, settle, UA };
