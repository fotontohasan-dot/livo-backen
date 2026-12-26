// tests/parity/accounts.js
// লগইন, রেজিস্ট্রেশন ও লগআউট (server-rs/src/accounts.rs): একই অবস্থায় Rust ও Node একই উত্তর, একই সেশন ও একই খাতা রাখে কি না,
// আর কোনোভাবে Rust দিয়ে সীমা, CAPTCHA, ব্যান বা অ্যাডমিনের 2FA পাশ কাটানো যায় কি না। Node চলতে হবে tests/parity/stubVpn.js সহ।
const crypto = require('crypto');
const bcrypt = require('bcryptjs');
const { RUST, NODE, SITE, TAG, CSRF, FORM, q, ok, send, newUser, finish } = require('./twins');

const PASS = 'Kothin#Pass&9 +%'; const HASH = bcrypt.hashSync(PASS, 12);
const UA = 'Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Mobile Safari/537.36';
let ipN = 0; const run = 1 + (Date.now() % 90); const newIp = (net = `10.${run}`) => { ipN++; return `${net}.${ipN >> 8}.${ipN & 255}`; };
const sign = (sid) => `connect.sid=${encodeURIComponent(`s:${sid}.${crypto.createHmac('sha256', process.env.SESSION_SECRET).update(sid).digest('base64').replace(/=+$/, '')}`)}`;
async function guest(over = {}) {
  const sid = crypto.randomBytes(18).toString('base64url'); const ms = 7200000;
  await q("INSERT INTO user_sessions (sid, sess, expire) VALUES ($1, $2, NOW() + INTERVAL '1 hour')", [sid, JSON.stringify({ cookie: { originalMaxAge: ms, expires: new Date(Date.now() + ms).toISOString(), httpOnly: true, secure: process.env.NODE_ENV === 'production', sameSite: 'lax', path: '/' }, csrfSecret: CSRF, ...over })]);
  return { sid, cookie: sign(sid) };
}
const post = (base, path, g, fields, { ip = newIp(), headers = {}, cookie = '' } = {}) => send(base, 'POST', path, { cookie: g.cookie + cookie, type: FORM, body: new URLSearchParams({ _csrf: CSRF, form_rendered_at: String(Date.now() - 5000), website: '', ...fields }).toString(), headers: { origin: SITE.origin, accept: 'text/html', 'user-agent': UA, 'x-forwarded-for': ip, ...headers } });
const sidOf = (r) => { const c = (r.headers['set-cookie'] || []).find((x) => x.startsWith('connect.sid=')); return c ? decodeURIComponent(c.split(';')[0].slice(12)).slice(2).split('.')[0] : null; };
const VOL = new Set(['date', 'connection', 'keep-alive', 'content-length', 'x-request-id', 'ratelimit-reset', 'content-security-policy', 'content-security-policy-report-only']);
const shape = (r) => JSON.stringify(Object.entries(r.headers).filter(([k]) => !VOL.has(k)).map(([k, v]) => [k, k === 'set-cookie' ? v.map((c) => c.replace(/(connect\.sid|livo_rt)=[^;]+/, '$1=X').replace(/Expires=(?!Thu, 01 Jan 1970)[^;]+/, 'Expires')) : v]).sort());
const clean = (o, drop) => Object.fromEntries(Object.entries(o).filter(([k]) => !drop.includes(k)).map(([k, v]) => [k, /(_at|_login|_activity|_expiry)$/.test(k) && v ? 'সময়' : v]));
async function session(sid) {
  const r = (await q("SELECT sess, EXTRACT(EPOCH FROM expire - NOW())::int AS left FROM user_sessions WHERE sid = $1", [sid])).rows[0]; if (!r) return null;
  const s = r.sess; if (s.user) { delete s.user.id; for (const k of ['username', 'email', 'phone', 'referral_code', 'created_at']) if (s.user[k]) s.user[k] = 'আছে'; }
  // express-session মেয়াদ বসানোর মাঝে ১ মিলিসেকেন্ড পেরোলে originalMaxAge ১ কম লেখে
  s.cookie = { ...s.cookie, expires: !!s.cookie.expires, originalMaxAge: Math.round(s.cookie.originalMaxAge / 1000) }; if (s.rtRotatedAt) s.rtRotatedAt = Math.abs(Date.now() - s.rtRotatedAt) < 60000;
  if (s.pendingLoginUserId) s.pendingLoginUserId = 'আছে'; if (s.pendingLoginVpnInfo) s.pendingLoginVpnInfo.ip = 'আছে'; for (const k of ['pending2FA', 'pendingEnrollment']) if (s[k]) s[k] = { role: s[k].role };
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
    jobs: (await q("SELECT type, payload->>'kind' AS kind, (COALESCE(payload->'args', '{}')::jsonb - '{ip,email,phone}'::text[] #- '{vpnInfo,ip}')::text AS args FROM job_queue WHERE payload->>'userId' = $1::text ORDER BY type, kind", [String(uid)])).rows
  };
}
const settle = () => new Promise((r) => setTimeout(r, 400));
const hits = async (ip) => (await q('SELECT split_part(key, $2, 2) AS k, hits FROM rate_limits WHERE key LIKE $1 ORDER BY key', [`rl:login:%ip:${ip}`, 'rl:login:'])).rows.map((r) => `${r.k.split(':')[0]}=${r.hits}`).join();

/** একই ধরনের দুই অ্যাকাউন্টে একই লগইন */
async function login(label, { user = {}, id = (u) => u.name, pass = PASS, byRust = true, sess = {}, opt = {}, cookie } = {}) {
  const out = [];
  for (const base of [RUST, NODE]) {
    const extra = typeof user === 'function' ? user() : user; const name = `${TAG}L${ipN}${base === RUST ? 'r' : 'n'}`;
    const { password: ownHash, ...cols } = extra; const u = await newUser({ username: name, ...cols }); const phone = (await q('UPDATE users SET password = $2 WHERE id = $1 RETURNING phone', [u.id, ownHash || HASH])).rows[0].phone;
    await q('DELETE FROM user_sessions WHERE sid = $1', [u.sid]); const ip = newIp(opt.net); const g = await guest(sess);
    const r = await post(base, '/login', g, { identifier: id({ name, phone, email: extra.email }), password: pass, ...(opt.fields || {}) }, { ip, headers: opt.headers, cookie }); await settle();
    const sid = sidOf(r); out.push({ r, u, ip, sid, old: await session(g.sid), session: sid && await session(sid), traces: await traces(u.id, ip), hits: await hits(ip) });
  }
  const [a, b] = out;
  ok(a.r.rust === byRust, `${label}: উত্তর দিয়েছে ${a.r.rust ? 'Rust' : 'Node'} ${a.r.status}`);
  ok(a.r.status === b.r.status && a.r.body === b.r.body && a.r.headers.location === b.r.headers.location, `${label}: ${a.r.status} ${a.r.headers.location} ≠ ${b.r.status} ${b.r.headers.location}`);
  if (byRust) ok(shape(a.r) === shape(b.r), `${label}: হেডার\n  Rust ${shape(a.r)}\n  Node ${shape(b.r)}`);
  for (const k of ['old', 'session', 'hits']) ok(a[k] === b[k], `${label} ${k}:\n  Rust ${a[k]}\n  Node ${b[k]}`);
  for (const k of Object.keys(a.traces)) ok(JSON.stringify(a.traces[k]) === JSON.stringify(b.traces[k]), `${label} ${k}:\n  Rust ${JSON.stringify(a.traces[k])}\n  Node ${JSON.stringify(b.traces[k])}`);
  return a;
}
let mail = 0; const email = () => ({ email: `${TAG}.${mail++}@Example.com`.toLowerCase(), email_verified: true });

(async () => {
  // ---- সঠিক লগইন ----
  const first = await login('ইউজারনেম'); ok(first.r.headers.location === '/' && first.old === null && first.session && first.hits === 'acctip=0,ip=0', `লগইন: ${first.r.headers.location} ${first.old} ${first.hits}`);
  const me = await send(RUST, 'GET', '/coins/balance', { cookie: sign(first.sid) }); ok(me.body.includes('100.10'), `লগইনের পর ব্যালেন্স: ${me.status} ${me.body.slice(0, 80)}`);
  await login('বড় হাতের নাম', { id: (u) => u.name.toUpperCase() }); await login('ফাঁকা জায়গাসহ', { id: (u) => `  ${u.name} ` });
  await login('ফোন', { id: (u) => u.phone }); await login('+88 ফোন', { id: (u) => `+88 ${u.phone.slice(0, 5)}-${u.phone.slice(5)}` }); await login('ইমেইল', { user: email, id: (u) => u.email.toUpperCase() });
  await login('ইংরেজি', { sess: { lang: 'en' } }); await login('খালি flash', { sess: { flash: {}, botCaptcha: null, loginCaptchaRequired: false } }); await login('স্টাফ', { user: { role: 'staff' } });
  await login('আঙুলের ছাপ', { opt: { headers: { 'x-device-fingerprint': 'fp-123' } } }); await login('VPN, কোড লাগে না', { opt: { net: '10.98' } }); await login('Tor, ইমেইল নেই', { opt: { net: '10.99' } });
  await login('৭২ বাইটের বেশি', { user: { password: bcrypt.hashSync('ক'.repeat(30), 12) }, pass: 'ক'.repeat(30) });

  // ---- ভুল পাসওয়ার্ড ----
  const bad = await login('ভুল পাসওয়ার্ড', { pass: 'vul' }); ok(bad.r.headers.location === '/login' && bad.traces.jobs.some((j) => j.kind === 'failed_login') && bad.hits === 'acctip=1,ip=1', `ভুল: ${JSON.stringify(bad.traces.jobs)} ${bad.hits}`);
  await login('ভুল en', { pass: 'vul', sess: { lang: 'en' } }); await login('অ্যাকাউন্ট নেই', { id: () => `${TAG}nobody` }); await login('খালি পাসওয়ার্ড', { pass: '' }); await login('ভাঙা hash', { user: { password: 'x' } });
  const agent = (await q("INSERT INTO agents (username, password_hash, link_code, user_link_code) VALUES ($1, 'x', $2, $3) RETURNING id", [`${TAG}ag`, `${TAG}a`, `${TAG}b`]).catch(async (e) => { ok(false, `এজেন্ট: ${e.message}`); return { rows: [] }; })).rows[0];
  if (agent) await login('এজেন্টের ইউজার', { user: { agent_id: agent.id } });

  // ---- যা Node-এর কাজ ----
  await login('ব্যান', { user: { is_banned: true }, byRust: false }); await login('সেলফ-এক্সক্লুশন', { user: { self_exclude_until: new Date(Date.now() + 864e5) }, byRust: false }); await login('পাসওয়ার্ড বদল বাকি', { user: { must_reset_password: true }, byRust: false });
  await login('Tor, ইমেইল আছে', { user: email, id: (u) => u.email, opt: { net: '10.99' }, byRust: false });
  const adm = await login('অ্যাডমিন', { user: { role: 'admin' }, byRust: false }); ok(/^\/admin\//.test(adm.r.headers.location), `অ্যাডমিন সরাসরি ঢুকেছে: ${adm.r.headers.location}`);
  for (const [label, fields, headers] of [['ফাঁদের ঘর', { website: 'x' }], ['খুব দ্রুত', { form_rendered_at: String(Date.now() + 3000) }], ['বট', {}, { 'user-agent': 'curl/8' }], ['UA নেই', {}, { 'user-agent': '' }]]) {
    const ff = label === 'খুব দ্রুত' ? {} : fields; const g = await guest(); const u = await newUser({ username: `${TAG}b${ipN}` }); await q('UPDATE users SET password = $2 WHERE id = $1', [u.id, HASH]);
    const r = await post(RUST, '/login', g, { identifier: `${TAG}b${ipN - 0}`, password: PASS, ...ff, ...(label === 'খুব দ্রুত' ? { form_rendered_at: String(Date.now()) } : {}) }, { headers }); ok(!r.rust && r.headers.location === '/login', `${label}: ${r.rust} ${r.headers.location}`);
  }
  await login('CAPTCHA বাকি', { sess: { loginCaptchaRequired: true, botCaptcha: { question: '1 + 1 = ?', answer: '2' } }, byRust: false, opt: { fields: {} } }).catch(() => {});
  const ruled = newIp(); await q("INSERT INTO ip_rules (ip, type) VALUES ($1, 'block')", [ruled]); const rb = await post(RUST, '/login', await guest(), { identifier: 'x', password: 'y' }, { ip: ruled }); ok(!rb.rust && rb.headers.location === '/login', `ব্লক করা IP: ${rb.rust} ${rb.status}`);
  const nocsrf = await post(RUST, '/login', await guest(), { identifier: 'x', password: 'y', _csrf: 'cd'.repeat(24) }); ok(!nocsrf.rust && nocsrf.status === 403, `ভুল টোকেন: ${nocsrf.status}`);

  // ---- সীমা পাশ কাটানো যায় না ----
  const target = async () => { const name = `${TAG}t${ipN++}`; const u = await newUser({ username: name }); await q('UPDATE users SET password = $2 WHERE id = $1', [u.id, HASH]); return name; };
  const one = await target(); const ip1 = newIp(); const seq = []; for (let i = 0; i < 9; i++) seq.push((await post(RUST, '/login', await guest(), { identifier: one, password: `x${i}` }, { ip: ip1 })).rust);
  const after8 = await post(RUST, '/login', await guest(), { identifier: one, password: PASS }, { ip: newIp() }); ok(seq.slice(0, 8).every(Boolean) && !seq[8] && !after8.rust && after8.headers.location === '/login' , `৮ ভুলের পর ঠিক পাসওয়ার্ডেও CAPTCHA: ${seq} ${after8.rust} ${after8.headers.location}`);
  const two = await target(); const ip2 = newIp(); const salvo = await Promise.all(Array.from({ length: 40 }, async (_, i) => post(RUST, '/login', await guest(), { identifier: two, password: i === 39 ? PASS : `x${i}` }, { ip: ip2 })));
  const inside = salvo.filter((r) => r.headers.location === '/').length; const n2 = (await q('SELECT hits FROM rate_limits WHERE key LIKE $1', [`rl:login:acctip:%ip:${ip2}`])).rows[0].hits; ok(inside <= 1 && n2 >= 10, `একসাথে ৪০ অনুমান: ঢুকেছে ${inside}, গোনা ${n2}`);
  const late = await post(RUST, '/login', await guest(), { identifier: two, password: PASS }, { ip: ip2 }); ok(late.status === 429 || late.headers.location === '/login', `সীমার পর ঠিক পাসওয়ার্ড: ${late.status} ${late.headers.location}`);
  const ip3 = newIp(); const burst = []; const nm = await target(); for (let i = 0; i < 21; i++) burst.push((await post(RUST, '/login', await guest(), { identifier: nm, password: PASS }, { ip: ip3, headers: { 'x-livo-seen': '0', 'x-livo-gateway': 'x' } }))); const last = burst[20]; ok(burst[0].rust && !last.rust && last.headers.location === '/login', `১০ সেকেন্ডে ২০-এর বেশি: ${last.rust} ${last.headers.location}`);

  // ---- লগআউট ----
  for (const method of ['POST', 'GET']) {
    const res = []; for (const base of [RUST, NODE]) {
      const name = await target(); const uid = (await q('SELECT id FROM users WHERE username = $1', [name])).rows[0].id; const ip = newIp(); const r = await post(NODE, '/login', await guest(), { identifier: name, password: PASS }, { ip }); const sid = sidOf(r); const rt = r.headers['set-cookie'].find((c) => c.startsWith('livo_rt=')).split(';')[0];
      await q("UPDATE user_sessions SET sess = (sess::jsonb || $2::jsonb)::json WHERE sid = $1", [sid, JSON.stringify({ csrfSecret: CSRF, langRestored: true })]);
      const o = await send(base, method, '/logout', { cookie: `${sign(sid)}; ${rt}`, ...(method === 'POST' ? { type: FORM, body: `_csrf=${CSRF}` } : {}), headers: { accept: 'text/html', 'x-forwarded-for': ip, 'user-agent': UA, ...(method === 'POST' ? { origin: SITE.origin } : { 'sec-fetch-site': 'same-origin' }) } });
      const back = await send(base, 'GET', '/coins/balance', { cookie: `${sign(sid)}; ${rt}` }); res.push({ o, gone: await session(sid), t: await traces(uid, ip), back: back.status });
    }
    const [a, b] = res; ok(a.o.rust && a.o.status === b.o.status && a.o.body === b.o.body && shape(a.o) === shape(b.o), `লগআউট ${method}: ${a.o.rust} ${a.o.status}\n  Rust ${shape(a.o)}\n  Node ${shape(b.o)}`);
    ok(a.gone === null && b.gone === null && a.back === 302 && JSON.stringify(a.t) === JSON.stringify(b.t) && a.t.tokens.every((t) => t.revoked), `লগআউট ${method} চিহ্ন: ${JSON.stringify(a.t)}\n  Node ${JSON.stringify(b.t)}`);
  }
  const vic = await newUser(); const cross = await send(RUST, 'GET', '/logout', { cookie: vic.cookie, headers: { 'sec-fetch-site': 'cross-site' } }); ok(!cross.rust && cross.status === 200 && (await q('SELECT 1 FROM user_sessions WHERE sid = $1', [vic.sid])).rowCount === 1, `অন্য সাইট থেকে লগআউট: ${cross.status}`);
  const forged = await send(RUST, 'POST', '/logout', { cookie: vic.cookie, type: FORM, body: '_csrf=x', headers: { origin: SITE.origin } }); ok(forged.status === 403 && (await q('SELECT 1 FROM user_sessions WHERE sid = $1', [vic.sid])).rowCount === 1, `টোকেন ছাড়া লগআউট: ${forged.status}`);

  // ---- রেজিস্ট্রেশন ----
  let m = crypto.randomInt(1e7); const mobile = () => `019${String(m++).padStart(8, '0')}`; const refUser = await newUser({ referral_code: `${TAG.slice(-6)}RF`.toUpperCase() }); const refCode = `${TAG.slice(-6)}RF`.toUpperCase();
  async function register(label, make, { byRust = true, sess = {}, opt = {} } = {}) {
    const out = []; for (const base of [RUST, NODE]) {
      const username = `${TAG}g${ipN}`; const ip = newIp(); const g = await guest(sess); const f = { username, password: PASS, confirmPassword: PASS, ...make(base) }; const r = await post(base, '/register', g, f, { ip, ...opt }); await settle();
      const uid = ((await q('SELECT id FROM users WHERE username = $1', [f.username.trim()])).rows[0] || {}).id; const sid = sidOf(r);
      out.push({ r, uid, made: !!uid, session: sid && await session(sid), old: await session(g.sid), t: uid ? await traces(uid, ip) : null, hash: uid && bcrypt.compareSync(PASS, (await q('SELECT password FROM users WHERE id = $1', [uid])).rows[0].password), ref: uid && (await q('SELECT referrer_id FROM referrals WHERE referred_id = $1', [uid])).rows.map((x) => x.referrer_id).join(), mails: uid && (await q("SELECT COUNT(*)::int AS n FROM admin_logs WHERE admin_id = $1 AND action_type = 'EMAIL_VERIFICATION_SENT'", [uid])).rows[0].n, code: uid && (await q('SELECT referral_code ~ $2 AS k FROM users WHERE id = $1', [uid, '^[A-Z0-9]{4}[A-HJ-NP-Z2-9]{6}$'])).rows[0].k });
    }
    const [a, b] = out; ok(a.r.rust === byRust, `${label}: উত্তর দিয়েছে ${a.r.rust ? 'Rust' : 'Node'}`); ok(a.r.status === b.r.status && a.r.body === b.r.body, `${label}: ${a.r.status} ${a.r.body.slice(0, 120)} ≠ ${b.r.status} ${b.r.body.slice(0, 120)}`);
    if (byRust) ok(shape(a.r) === shape(b.r), `${label}: হেডার\n  Rust ${shape(a.r)}\n  Node ${shape(b.r)}`);
    for (const k of ['made', 'session', 'old', 'hash', 'ref', 'mails', 'code']) ok(a[k] === b[k], `${label} ${k}:\n  Rust ${a[k]}\n  Node ${b[k]}`); ok(JSON.stringify(a.t) === JSON.stringify(b.t), `${label} খাতা:\n  Rust ${JSON.stringify(a.t)}\n  Node ${JSON.stringify(b.t)}`);
    ok(a.made === (a.r.headers.location === '/'), `${label}: অ্যাকাউন্ট ${a.made}, গন্তব্য ${a.r.headers.location}`); return a;
  }
  const reg = await register('ফোনে', () => ({ phone: mobile() })); ok(reg.made && reg.hash && reg.code, `রেজিস্ট্রেশন: ${reg.made} ${reg.hash} ${reg.code}`);
  await register('+88 ফোন, en', () => ({ phone: `+88${mobile()}` }), { sess: { lang: 'en' } }); await register('ফোন ছাড়া', () => ({}));
  const em = await register('ইমেইলে', () => ({ email: `${TAG}.${mail++}@Mail.com` })); ok(em.mails === 1 && em.t.user.verification_token_expiry, `যাচাইয়ের ইমেইল: ${em.mails}`);
  const rf = await register('রেফারেল কোডে', () => ({ phone: mobile(), referralCode: refCode })); ok(rf.ref === String(refUser.id), `রেফারেল: ${rf.ref}`); const rc = await register('রেফারেল কুকিতে', () => ({ phone: mobile() }), { opt: { cookie: `; ref_code=${refCode}` } }); ok(rc.ref === String(refUser.id), `কুকির রেফারেল: ${rc.ref}`); await register('ভুল রেফারেল', () => ({ phone: mobile(), referralCode: 'NOPE123' }));
  await newUser({ username: `${TAG}taken` }); const used = mobile(); await register('প্রথমবার', () => ({ phone: used === '' ? '' : mobile() })); await q('UPDATE users SET phone = $2 WHERE id = $1', [refUser.id, used]);
  for (const [label, make] of [['ফোন আগে থেকেই আছে', () => ({ phone: used })], ['নাম আগে থেকেই আছে', () => ({ username: `${TAG}taken`.toUpperCase() })], ['দুর্বল পাসওয়ার্ড', () => ({ password: '12345678', confirmPassword: '12345678' })], ['ছোট পাসওয়ার্ড', () => ({ password: 'Ab1#', confirmPassword: 'Ab1#' })], ['পাসওয়ার্ড মেলে না', () => ({ confirmPassword: 'onno' })], ['ভুল নাম', () => ({ username: 'a b' })], ['ফোনের মতো নাম', () => ({ username: 'o1712345678' })], ['ভুল ইমেইল', () => ({ email: 'abc' })], ['ভুল ফোন', () => ({ phone: '12345' })], ['নিজের ফোনই পাসওয়ার্ড', () => { const p = mobile(); return { phone: p, password: p, confirmPassword: p }; }]]) { const r = await register(label, make, { byRust: false }); if (!/নাম আগে/.test(label)) ok(!r.made, `${label}: অ্যাকাউন্ট খুলেছে`); }
  const rip = newIp(); const rs = []; for (let i = 0; i < 12; i++) rs.push(await post(RUST, '/register', await guest(), { username: `${TAG}q${i}`, password: PASS, phone: mobile() }, { ip: rip })); ok(rs.filter((r) => r.headers.location === '/').length === 10 && rs[10].status === 429 && !rs[10].rust, `এক IP থেকে রেজিস্ট্রেশন: ${rs.map((r) => r.status + (r.headers.location || ''))}`);
  const same = await Promise.all(Array.from({ length: 6 }, async (_, i) => post(i % 2 ? NODE : RUST, '/register', await guest(), { username: `${TAG}same`, password: PASS }))); ok(same.filter((r) => r.headers.location === '/').length === 1 && (await q('SELECT 1 FROM users WHERE username = $1', [`${TAG}same`])).rowCount === 1, `একসাথে একই নাম: ${same.map((r) => r.headers.location)}`);
})().then(() => null, (e) => e).then(finish('লগইন ও রেজিস্ট্রেশন', async () => {
  await q('DELETE FROM ip_rules WHERE ip LIKE $1', [`10.${run}.%`]); await q('DELETE FROM job_queue WHERE payload::text LIKE $1', [`%${TAG}%`]); await q("DELETE FROM rate_limits WHERE key LIKE 'rl:login:%' OR key LIKE 'rl:register:%'"); await q('DELETE FROM agents WHERE username = $1', [`${TAG}ag`]).catch(() => {});
}));
