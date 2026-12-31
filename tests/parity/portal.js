// tests/parity/portal.js
// এজেন্টের নিজের পাতা (/ag/<লিংক>) ও এজেন্টের ইউজারদের লগইন (/p/<লিংক>), server-rs/src/portal.rs: একই রকম দুই এজেন্টের একজন
// Rust-এ, একজন Node-এ একই কাজ করে; উত্তর, সেশন, টাকা ও খাতা মেলানো। কোনোভাবে অন্যের ইউজার বা টাকা ছোঁয়া যায় কি না সেটাও।
const crypto = require('crypto'); const bcrypt = require('bcryptjs'); const QRCode = require('qrcode'); const { PNG } = require('pngjs'); const speakeasy = require('speakeasy');
const { RUST, NODE, SITE, TAG, CSRF, FORM, q, ok, send, hideShape, finish } = require('./twins'); const secretBox = require('../../utils/secretBox');
const J = JSON.stringify; const rows = async (s, p) => (await q(s, p)).rows; const one = async (s, p) => (await rows(s, p))[0]; const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const PASS = 'Kothin#Pass&9 +%'; const HASH = bcrypt.hashSync(PASS, 12); const KEY = 'GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ'; const sides = [['a', RUST], ['b', NODE]]; const run = Date.now() % 200;
const code10 = () => Array.from({ length: 10 }, () => 'abcdefghjkmnpqrstuvwxyz23456789'[crypto.randomInt(31)]).join(''); const otp = (k = KEY, at = 0) => speakeasy.totp({ secret: k, encoding: 'base32', time: Date.now() / 1000 + at });
const sign = (sid) => `connect.sid=${encodeURIComponent(`s:${sid}.${crypto.createHmac('sha256', process.env.SESSION_SECRET).update(sid).digest('base64').replace(/=+$/, '')}`)}`;
const sidOf = (r) => { const c = (r.headers['set-cookie'] || []).find((x) => x.startsWith('connect.sid=')); return c ? decodeURIComponent(c.split(';')[0].slice(12)).slice(2).split('.')[0] : null; };
let n = 0; let ip = 0; const newIp = () => { ip++; return `10.${run}.${ip >> 8}.${ip & 255}`; };
async function agent(over = {}) {
  const u = { username: `${TAG}g${(n++).toString(36)}`, password_hash: HASH, link_code: code10(), user_link_code: code10(), balance: '5000.50', session_version: 3, totp_secret: secretBox.encrypt(KEY), totp_enabled: true, ...over }; const k = Object.keys(u);
  return { ...u, id: (await one(`INSERT INTO agents (${k}) VALUES (${k.map((_, i) => `$${i + 1}`)}) RETURNING id`, Object.values(u))).id };
}
async function member(a, over = {}) {
  const u = { username: `${TAG}m${(n++).toString(36)}`, password: HASH, coins: '300.25', agent_id: a.id, role: 'user', ...over }; const k = Object.keys(u);
  return { ...u, id: (await one(`INSERT INTO users (${k}) VALUES (${k.map((_, i) => `$${i + 1}`)}) RETURNING id`, Object.values(u))).id };
}
async function visit(over = {}) {
  const sid = crypto.randomBytes(18).toString('base64url'); const ms = over.agent ? 30 * 86400000 : 7200000;
  await q("INSERT INTO user_sessions (sid, sess, expire) VALUES ($1, $2, NOW() + INTERVAL '1 hour')", [sid, J({ cookie: { originalMaxAge: ms, expires: new Date(Date.now() + ms).toISOString(), httpOnly: true, secure: process.env.NODE_ENV === 'production', sameSite: 'lax', path: '/' }, csrfSecret: CSRF, ...over })]);
  return { sid, cookie: sign(sid) };
}
const inside = (a, over = {}) => visit({ agent: { id: a.id, code: a.link_code, sv: a.session_version }, ...over }); const waiting = (a, over = {}) => ({ agentPending: { id: a.id, code: a.link_code, sv: a.session_version, username: a.username, at: Date.now(), ...over } });
const UA = 'Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Mobile Safari/537.36';
const get = (base, s, path, headers = {}, addr = newIp()) => send(base, 'GET', path, { cookie: s && s.cookie, headers: { 'user-agent': UA, accept: 'text/html', 'x-forwarded-for': addr, ...headers } });
const post = (base, s, path, body, { headers = {}, addr = newIp() } = {}) => send(base, 'POST', path, { cookie: s && s.cookie, type: FORM, body: new URLSearchParams({ _csrf: CSRF, ...body }).toString(), headers: { 'user-agent': UA, accept: 'text/html', origin: SITE.origin, 'x-forwarded-for': addr, ...headers } });
const VOL = new Set(['date', 'connection', 'keep-alive', 'content-length', 'transfer-encoding', 'etag', 'x-request-id', 'ratelimit-reset', 'retry-after', 'content-security-policy', 'content-security-policy-report-only']);
const shape = (r) => J(Object.entries(r.headers).filter(([k]) => !VOL.has(k)).map(([k, v]) => [k, k === 'set-cookie' ? v.map((c) => c.replace(/(connect\.sid|livo_rt)=[^;]+/, '$1=X').replace(/Expires=[^;]+/, 'E')) : v]).sort());
/** দুই পাশের নিজস্ব নাম ও সংখ্যা একই চিহ্নে */
const hide = (s, t) => t.filter(([v]) => v !== undefined && v !== null).sort((x, y) => String(y[0]).length - String(x[0]).length).reduce((o, [v, m]) => o.replace(new RegExp(`(?<![0-9A-Za-z])${String(v).replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}(?![0-9A-Za-z])`, 'g'), m), String(s))
  .replace(/10\.\d+\.\d+\.\d+/g, 'IP').replace(/nonce="[^"]+"/g, 'nonce').replace(/[0-9a-f]{48}/g, 'TOKEN').replace(/data:image\/png;base64,[A-Za-z0-9+/=]+/g, 'QR').replace(/(data-totp-secret>)[A-Z2-7]+/g, '$1SECRET').replace(/<meta name="csrf-token"[^>]+>/g, 'CSRF');
const clock = (k, v) => (typeof v === 'string' && /^\d{4}-\d\d-\d\d[T ]\d\d:/.test(v) && Math.abs(Date.now() - new Date(/[zZ+]/.test(v.slice(10)) ? v : `${v}Z`)) < 120000 ? 'এখন' : v);
async function sess(sid) {
  const r = await one('SELECT sess, EXTRACT(EPOCH FROM expire - NOW())::int AS left FROM user_sessions WHERE sid = $1', [sid]); if (!r) return null; const s = r.sess;
  s.cookie = { ...s.cookie, expires: !!s.cookie.expires, originalMaxAge: Math.round(s.cookie.originalMaxAge / 1000) }; if (s.agentPending) { s.agentPending.at = Date.now() - s.agentPending.at < 60000 ? 'এখন' : s.agentPending.at; if (s.agentPending.secret) s.agentPending.secret = s.agentPending.secret.length; } if (s.rtRotatedAt) s.rtRotatedAt = 1; if (s.csrfSecret) s.csrfSecret = s.csrfSecret === CSRF ? 'পুরনো' : 'নতুন'; if (s.flash && !Object.keys(s.flash).length) delete s.flash; if (!s.agent && !s.agentPending && !s.user) { delete s.cookie.originalMaxAge; r.left = 0; } if (s.botCaptcha === null) delete s.botCaptcha;
  const sort = (v) => (v && typeof v === 'object' && !Array.isArray(v) ? Object.fromEntries(Object.entries(v).sort().map(([k, x]) => [k, sort(x)])) : v); return sort({ ...s, days: Math.round(r.left / 8640) / 10 });
}
const book = async (a) => ({
  agent: await one('SELECT balance, is_blocked, session_version, totp_enabled, totp_secret IS NOT NULL AS s, totp_last_used_step IS NOT NULL AS u, last_login_at IS NOT NULL AS l FROM agents WHERE id = $1', [a.id]),
  users: await rows("SELECT username, coins, role, is_banned, banned_by_agent, deleted_at IS NOT NULL AS gone, password <> $2 AS changed, password_changed_at, password_reset_at, must_reset_password, password_unusable, login_count, last_login, last_ip IS NOT NULL AS ip FROM users WHERE agent_id = $1 ORDER BY id", [a.id, HASH]),
  coins: await rows('SELECT t.amount, t.type, t.description FROM coin_transactions t JOIN users u ON u.id = t.user_id WHERE u.agent_id = $1 ORDER BY t.id', [a.id]), ledger: await rows('SELECT kind, amount, balance_after, user_id, admin_id, note FROM agent_ledger WHERE agent_id = $1 ORDER BY id', [a.id]),
  devices: await rows('SELECT d.revoked_at IS NOT NULL AS r, d.user_agent FROM device_sessions d JOIN users u ON u.id = d.user_id WHERE u.agent_id = $1 ORDER BY d.id', [a.id]), logins: await rows('SELECT l.user_agent, l.is_new_device FROM login_logs l JOIN users u ON u.id = l.user_id WHERE u.agent_id = $1 ORDER BY l.id', [a.id]),
  tokens: await rows('SELECT t.kind, t.revoked_at IS NOT NULL AS r FROM refresh_tokens t JOIN users u ON u.id = t.user_id WHERE u.agent_id = $1 ORDER BY t.id', [a.id]), live: (await one("SELECT COUNT(*)::int AS n FROM user_sessions s JOIN users u ON u.id::text = s.sess->'user'->>'id' WHERE u.agent_id = $1", [a.id])).n
});
const rate = (a) => rows("SELECT split_part(key, ':', 2) AS k, hits FROM rate_limits WHERE key LIKE $1 OR key = $2 ORDER BY 1", [`rl:agent%${a.link_code}`, `rl:agent2fa:agent:${a.id}`]);
/** make(side) → { a: এজেন্ট, s: সেশন, t: লেখা বদলের তালিকা, ... }; go(base, c) → উত্তর */
async function pair(label, make, go, { rust = true, limit = false } = {}) {
  const got = [];
  for (const [side, base] of sides) {
    const c = await make(side); const mark = (await one('SELECT COALESCE(MAX(id),0)::int AS n FROM admin_logs')).n; const r = await go(base, c); await wait(30);
    const a = c.a; const t = [[a.id, 'AG'], [a.username, 'ANAME'], [a.link_code, 'LINK'], [a.user_link_code, 'ULINK'], ...(c.t || []), ...(c.us || []).flatMap((u, i) => [[u.id, `U${i}`], [u.username, `UNAME${i}`]])]; const sid = sidOf(r) || (c.s && c.s.sid);
    if (/users\/\d+$/.test(r.headers.location || '')) t.push([r.headers.location.split('/').pop(), 'NEW']);
    got.push({ r, t, c, sid, state: { book: await book(a), sess: sid && await sess(sid), old: c.s && sid !== c.s.sid ? await sess(c.s.sid) : 0, moved: !!c.s && sid !== c.s.sid, logs: await rows('SELECT admin_username, action_type, details FROM admin_logs WHERE id > $1 ORDER BY id', [mark]), rate: await rate(a) } });
  }
  const [x, y] = got; for (let i = 0; !limit && i < 30 && J(x.state.rate) !== J(y.state.rate); i++) { await wait(100); y.state.rate = await rate(y.c.a); } // Node গোনাটা উত্তরের পরে কমায়
  const text = (g, v) => hide(J(v, clock), g.t);
  ok((x.r.rust || (!process.env.STRICT && !(rust))), `${label}: উত্তর দিয়েছে ${x.r.rust ? 'Rust' : 'Node'} ${x.r.status} ${x.r.headers.location || ''}`); const [bx, by] = [hide(x.r.body, x.t), hide(y.r.body, y.t)]; let at = 0; while (at < bx.length && bx[at] === by[at]) at++;
  ok(x.r.status === y.r.status && bx === by, `${label}: ${x.r.status} ≠ ${y.r.status} @${at}\n  Rust ${bx.slice(Math.max(0, at - 60), at + 120)}\n  Node ${by.slice(Math.max(0, at - 60), at + 120)}`);
  const [hx, hy] = got.map((g) => hideShape(shape(g.r), (s) => hide(s, g.t))); ok(hx === hy, `${label}: হেডার\n  Rust ${hx}\n  Node ${hy}`);
  for (const k of Object.keys(x.state)) if (k !== 'rate' || !limit) ok(text(x, x.state[k]) === text(y, y.state[k]), `${label} ${k}:\n  Rust ${text(x, x.state[k])}\n  Node ${text(y, y.state[k])}`);
  return got;
}
/** ছবির QR-এ সত্যিই এই সিক্রেট ও নাম আছে কি না */
function reads(html, name) {
  const png = PNG.sync.read(Buffer.from(html.match(/data:image\/png;base64,([A-Za-z0-9+/=]+)/)[1], 'base64')); const secret = html.match(/data-totp-secret>([A-Z2-7]+)/)[1]; const size = png.width / 4 - 8; const bits = [];
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) bits.push(png.data[((y * 4 + 18) * png.width + x * 4 + 18) * 4] < 128 ? 1 : 0);
  const label = `Bet420%20Admin%20(${name})?secret=${secret}`; const same = (data, errorCorrectionLevel, maskPattern) => { try { return J(Array.from(QRCode.create(data, { errorCorrectionLevel, maskPattern, version: (size - 17) / 4 }).modules.data)) === J(bits); } catch { return false; } };
  return [`otpauth://totp/${label}`, `otpauth://totp/${label}&issuer=Bet420%20Admin`].some((t) => [t, [{ data: Buffer.from(t), mode: 'byte' }]].some((d) => ['M', 'L', 'Q', 'H'].some((l) => [0, 1, 2, 3, 4, 5, 6, 7].some((m) => same(d, l, m)))));
}
const ag = (c, rest = '') => `/ag/${c.a.link_code}${rest}`; const pp = (c, rest = '') => `/p/${c.a.user_link_code}${rest}`;

const done = finish('এজেন্ট পোর্টাল', async () => {
  await q('DELETE FROM user_sessions WHERE sess->>\'csrfSecret\' = $1', [CSRF]); await q("DELETE FROM rate_limits WHERE key LIKE 'rl:agent%'"); await q("DELETE FROM admin_logs WHERE admin_username = 'AGENT'"); await q('DELETE FROM agents WHERE username LIKE $1', [`${TAG}%`]);
});
(async () => {
  for (const [i, t] of ['agents', 'users'].entries()) await q(`SELECT setval(pg_get_serial_sequence('${t}', 'id'), GREATEST(nextval(pg_get_serial_sequence('${t}', 'id')), (SELECT MAX(id) FROM ${t}), ${810000 + i * 20000}))`);
  // লগইন পাতা
  for (const lang of ['bn', 'en']) for (const [what, path] of [['এজেন্ট', ag], ['ইউজার', pp]]) {
    await pair(`${what} পাতা, নতুন অতিথি ${lang}`, async () => ({ a: await agent() }), (b, c) => send(b, 'GET', path(c), { cookie: `lang=${lang}`, headers: { 'user-agent': UA, accept: 'text/html', 'x-forwarded-for': newIp() } }));
    await pair(`${what} পাতা, পুরনো সেশন ${lang}`, async () => ({ a: await agent(), s: await visit({ lang }) }), (b, c) => get(b, c.s, path(c)));
  }
  await pair('টোকেন ছাড়া সেশন', async () => ({ a: await agent(), s: await visit({ csrfSecret: undefined, lang: 'en' }) }), (b, c) => get(b, c.s, ag(c)));
  await pair('আগেই লগইন করা', async () => { const a = await agent(); return { a, s: await inside(a) }; }, (b, c) => get(b, c.s, ag(c)));
  await pair('জমা বার্তা', async () => { const a = await agent(); return { a, s: await inside(a, { flash: { success: ['হয়েছে <b>'], error: ['x'] } }) }; }, (b, c) => get(b, c.s, ag(c, '/panel')));
  for (const [label, over] of [['ব্লক', { is_blocked: true }], ['পুরনো সংস্করণ', { session_version: 4 }]]) for (const rest of ['', '/panel']) await pair(`${label}, লগইন চিহ্নসহ ${rest}`, async () => { const a = await agent(over); return { a, s: await inside({ ...a, session_version: 3 }) }; }, (b, c) => get(b, c.s, ag(c, rest)));
  await pair('অন্য এজেন্টের সেশন', async () => { const a = await agent(); const o = await agent(); return { a, s: await inside(o), t: [[o.link_code, 'OL'], [o.id, 'OI']] }; }, async (b, c) => get(b, c.s, ag(c, '/panel')));
  for (const [l, f] of [['মোছা', async () => agent({ deleted_at: new Date() })], ['অচেনা', async () => ({ ...(await agent()), link_code: code10() })]]) await pair(`${l} এজেন্ট`, async () => ({ a: await f(), s: await visit() }), (b, c) => get(b, c.s, ag(c)), { rust: false });

  // পাসওয়ার্ড
  const login = (body, opt) => (b, c) => post(b, c.s, ag(c, '/login'), typeof body === 'function' ? body(c) : body, opt); const fresh = async () => ({ a: await agent(), s: await visit({ lang: 'en' }) });
  await pair('ঠিক পাসওয়ার্ড', fresh, login((c) => ({ username: ` ${c.a.username.toUpperCase()} `, password: PASS })));
  await pair('ঠিক, Origin লুকানো', fresh, login((c) => ({ username: c.a.username, password: PASS }), { headers: { origin: 'null', 'sec-fetch-site': 'same-origin' } }));
  await pair('ভুল পাসওয়ার্ড', fresh, login((c) => ({ username: c.a.username, password: 'x' })));
  await pair('নাম নেই', fresh, login({ username: '', password: PASS })); await pair('অচেনা নাম', fresh, login({ username: `<b>"nobody" is a long name`, password: PASS })); await pair('পাসওয়ার্ড নেই', fresh, login((c) => ({ username: c.a.username })));
  await pair('ব্লক করা এজেন্ট', async () => ({ a: await agent({ is_blocked: true }), s: await visit() }), login((c) => ({ username: c.a.username, password: PASS })));
  await pair('ব্লক, ভুল পাসওয়ার্ড', async () => ({ a: await agent({ is_blocked: true }), s: await visit() }), login((c) => ({ username: c.a.username, password: 'y' })));
  await pair('অন্য এজেন্টের নাম', async () => { const o = await agent(); return { a: await agent(), s: await visit(), o, t: [[o.username, 'ONAME']] }; }, login((c) => ({ username: c.o.username, password: PASS })), {});
  for (const [l, b, o] of [['ভুল টোকেন', { _csrf: 'zz' }, {}], ['অন্য সাইট', {}, { headers: { origin: 'https://evil.test' } }], ['লুকানো Origin, অন্য সাইট', {}, { headers: { origin: 'null', 'sec-fetch-site': 'cross-site' } }]]) await pair(l, fresh, login((c) => ({ username: c.a.username, password: PASS, ...b }), o), { rust: false });
  await pair('১১তম ভুল', fresh, async (b, c) => { const addr = newIp(); let r; for (let i = 0; i < 11; i++) r = await post(b, c.s, ag(c, '/login'), { username: c.a.username, password: 'x' }, { addr }); return r; }, { rust: false });
  await pair('১০টা ভুলের পর ঠিকটাও আটকায়', fresh, async (b, c) => { const addr = newIp(); for (let i = 0; i < 10; i++) await post(b, c.s, ag(c, '/login'), { username: c.a.username, password: 'x' }, { addr }); return post(b, c.s, ag(c, '/login'), { username: c.a.username, password: PASS }, { addr }); }, { rust: false });

  // দ্বিতীয় ধাপ
  const step = (over = {}, p = {}) => async () => { const a = await agent(over); return { a, s: await visit({ lang: 'en', ...waiting(a, p) }) }; }; const OFF = { totp_secret: null, totp_enabled: false };
  await pair('কোডের পাতা', step(), (b, c) => get(b, c.s, ag(c, '/2fa')));
  const first = await pair('প্রথমবার QR', step(OFF), (b, c) => get(b, c.s, ag(c, '/2fa'))); for (const g of first) ok(reads(g.r.body, g.c.a.username), `QR পড়া যায় না (${g === first[0] ? 'Rust' : 'Node'})`);
  await pair('QR আবার, একই সিক্রেট', step(OFF, { secret: KEY }), async (b, c) => { const r = await get(b, c.s, ag(c, '/2fa')); ok(r.body.includes(`data-totp-secret>${KEY}<`), 'সিক্রেট বদলে গেছে'); return r; });
  await pair('সময় শেষ', step({}, { at: Date.now() - 601000 }), (b, c) => get(b, c.s, ag(c, '/2fa'))); await pair('ধাপ ছাড়া', async () => ({ a: await agent(), s: await visit() }), (b, c) => get(b, c.s, ag(c, '/2fa'))); await pair('ধাপ ছাড়া, সেশনও নেই', async () => ({ a: await agent() }), (b, c) => get(b, null, ag(c, '/2fa')));
  await pair('মাঝে ব্লক', step({ is_blocked: true }), (b, c) => get(b, c.s, ag(c, '/2fa')));
  const code = (token) => (b, c) => post(b, c.s, ag(c, '/2fa'), { token: typeof token === 'function' ? token() : token });
  await pair('ঠিক কোড', step(), code(() => otp())); await pair('আগের ধাপের কোড, ফাঁকাসহ', step(), code(() => ` ${otp(KEY, -30).slice(0, 3)} ${otp(KEY, -30).slice(3)} `)); await pair('ভুল কোড', step(), code('000000')); await pair('ফাঁকা কোড', step(), code('')); await pair('পুরনো কোড', step(), code(() => otp(KEY, -300)));
  await pair('ব্যবহার করা কোড', step({ totp_last_used_step: Math.floor(Date.now() / 30000) + 5 }), code(() => otp())); await pair('প্রথমবার চালু', step(OFF, { secret: KEY }), code(() => otp())); await pair('প্রথমবার, ভুল কোড', step(OFF, { secret: KEY }), code('123456')); await pair('প্রথমবার, QR না দেখেই', step(OFF), code('123456'));
  await pair('কোড, ধাপ ছাড়া', async () => ({ a: await agent(), s: await visit() }), code(() => otp())); await pair('কোড, ব্লক', step({ is_blocked: true }), code(() => otp())); await pair('অন্য লিংকের ধাপ', async () => { const o = await agent(); return { a: await agent(), s: await visit(waiting(o)), t: [[o.username, 'ON'], [o.link_code, 'OL'], [o.id, 'OI']] }; }, code(() => otp()));
  await pair('একই কোড দুবার', async () => { const a = await agent(); return { a, s: await visit(waiting(a)), s2: await visit(waiting(a)) }; }, async (b, c) => { const t = otp(); const r = await post(b, c.s2, ag(c, '/2fa'), { token: t }); ok(r.status === 302, `প্রথমবার ${r.status}`); return post(b, c.s, ag(c, '/2fa'), { token: t }); });
  await pair('১১তম ভুল কোড', step(), async (b, c) => { let r; for (let i = 0; i < 11; i++) r = await post(b, c.s, ag(c, '/2fa'), { token: '000000' }); return r; }, { rust: false });
  await pair('লগআউট', async () => { const a = await agent(); return { a, s: await inside(a) }; }, (b, c) => post(b, c.s, ag(c, '/logout'), {})); await pair('লগআউট, লগইন ছাড়া', async () => ({ a: await agent(), s: await visit() }), (b, c) => post(b, c.s, ag(c, '/logout'), {}));

  // প্যানেল
  const full = (over = {}, us = [{}, { is_banned: true, coins: '0' }, { deleted_at: new Date() }], sx = {}) => async () => {
    const a = await agent(over); const list = []; for (const [i, o] of us.entries()) list.push(await member(a, { created_at: new Date(Date.UTC(2026, 9, 1 + i)), ...o }));
    for (const [i, [k, amt, u]] of [['admin_credit', '9000.75'], ['user_credit', '120', 0], ['user_debit', '20.5', 0], ['admin_debit', '100'], ['user_credit', '7', 1]].entries()) await q("INSERT INTO agent_ledger (agent_id, kind, amount, balance_after, user_id, note, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7)", [a.id, k, amt, 100 + i, u === undefined || !list[u] ? null : list[u].id, i ? null : 'নোট <i>', new Date(Date.UTC(2026, 10, 1 + i))]);
    if (list[0]) for (const [i, t] of ['agent_credit', 'agent_debit', 'bonus'].entries()) await q('INSERT INTO coin_transactions (user_id, amount, type, created_at) VALUES ($1, $2, $3, $4)', [list[0].id, i ? -5.5 : 120, t, new Date(Date.UTC(2026, 10, 2 + i))]);
    return { a, us: list, s: await inside(a, sx) };
  };
  for (const lang of ['bn', 'en']) for (const v of ['', '?view=users', '?view=create', '?view=link', '?view=history', '?view=ledger', '?view=summary', '?view=zzz']) await pair(`প্যানেল ${lang} ${v}`, full({}, undefined, { lang }), (b, c) => get(b, c.s, ag(c, `/panel${v}`)));
  await pair('খালি প্যানেল', async () => { const a = await agent({ balance: 0 }); return { a, s: await inside(a) }; }, (b, c) => get(b, c.s, ag(c, '/panel')));
  const START = new Date(); const bets = async (u) => { for (const [i, st] of ['won', 'lost', 'pending'].entries()) await q("INSERT INTO accumulators (user_id, stake, total_odd, potential_win, status, created_at) VALUES ($1, $2, 2, $3, $4, $6::timestamptz - make_interval(days => $5))", [u.id, 100 + i, 200 + i, st, i * 4, START]).catch((e) => { ok(false, `বাজি বসেনি: ${e.message}`); }); };
  for (const qs of ['', '?quick=today', '?quick=30days&status=won', '?all=1', '?tab=sports&from=2026-01-01', '?tab=zz']) await pair(`ইউজারের পাতা ${qs}`, async () => { const c = await full({}, undefined, { lang: 'en' })(); await bets(c.us[0]); return c; }, (b, c) => get(b, c.s, ag(c, `/users/${c.us[0].id}${qs}`)));
  const other = async () => { const c = await full()(); const z = await agent(); const u = await member(z); return { ...c, z, u, t: [[u.id, 'OTHER']] }; };
  await pair('অন্যের ইউজারের পাতা', other, (b, c) => get(b, c.s, ag(c, `/users/${c.u.id}`)));

  // টাকা ও ইউজারের কাজ
  const act = (deed, body = {}, i = 0) => (b, c) => post(b, c.s, ag(c, `/users/${c.us[i].id}/${deed}`), body);
  for (const [l, amount] of [['সাধারণ', '100'], ['এক', '1'], ['বেশি', '6000'], ['শূন্য', '0'], ['ঋণাত্মক', '-5'], ['ভগ্নাংশ', '10.5'], ['ফাঁকা', ''], ['সীমার বাইরে', '10000001'], ['ঠিক সীমা', '10000000']]) for (const d of ['credit', 'debit']) await pair(`${d} ${l}`, full(), act(d, { amount }));
  await pair('credit লেখা', full(), act('credit', { amount: 'abc' }), { rust: false }); await pair('credit সবটুকু', full({ balance: '500' }), act('credit', { amount: '500' })); await pair('debit সবটুকু', full({}, [{ coins: '300' }]), act('debit', { amount: '300' })); await pair('debit এক পয়সা কম', full({}, [{ coins: '299.99' }]), act('debit', { amount: '300' }));
  for (const [d, x] of [['credit', { amount: '10' }], ['debit', { amount: '10' }], ['block', { blocked: '1' }], ['delete', {}], ['password', { password: PASS, confirmPassword: PASS }]]) {
    const g = await pair(`অন্যের ইউজার ${d}`, other, (b, c) => post(b, c.s, ag(c, `/users/${c.u.id}/${d}`), x)); for (const e of g) { const u = await one('SELECT coins::text, is_banned, deleted_at, password FROM users WHERE id = $1', [e.c.u.id]); ok(u.coins === '300.25' && !u.is_banned && !u.deleted_at && u.password === HASH, `অন্যের ইউজার বদলেছে: ${d} ${J(u)}`); }
    await pair(`লগইন ছাড়া ${d}`, async () => ({ ...(await full()()), s: await visit() }), act(d, x)); await pair(`ব্লক এজেন্ট ${d}`, full({ is_blocked: true }), act(d, x)); await pair(`ভুল টোকেন ${d}`, full(), act(d, { ...x, _csrf: 'q' }), { rust: false });
  }
  const live = (o = {}) => async () => { const c = await full({}, [o])(); for (const w of [1, 2]) { const s = await visit({ user: { id: c.us[0].id, username: 'x', role: 'user' }, w }); await q('INSERT INTO device_sessions (user_id, sid, device_label, ip, user_agent) VALUES ($1, $2, $3, $4, $5)', [c.us[0].id, s.sid, 'd', '1.1.1.1', `d${w}`]); await q("INSERT INTO refresh_tokens (user_id, token_hash, family_id, family_started_at, sid, expires_at, kind) VALUES ($1, $2, gen_random_uuid(), NOW(), $3, NOW() + INTERVAL '9 days', 'user')", [c.us[0].id, crypto.randomBytes(32).toString('hex'), s.sid]); } return c; };
  await pair('ব্লক', live(), act('block', { blocked: '1' })); await pair('আবার ব্লক', live({ is_banned: true, banned_by_agent: true }), act('block', { blocked: '1' })); await pair('অ্যাডমিনের ব্যানে ব্লক', live({ is_banned: true }), act('block', { blocked: '1' })); await pair('খোলা', live({ is_banned: true, banned_by_agent: true }), act('block', { blocked: '0' })); await pair('অ্যাডমিনের ব্যান খোলা যায় না', live({ is_banned: true }), act('block', {}));
  await pair('মোছা', live(), act('delete')); await pair('আবার মোছা', live({ deleted_at: new Date(), is_banned: true }), act('delete')); await pair('মোছা ইউজার ব্লক', live({ deleted_at: new Date(), is_banned: true }), act('block', { blocked: '1' }));
  for (const [l, p, p2] of [['ঠিক', 'Notun@Pass77'], ['মেলে না', 'Notun@Pass77', 'z'], ['ছোট', 'abc'], ['সাধারণ', 'password123'], ['ফাঁকা', '']]) { await pair(`পাসওয়ার্ড ${l}`, live({ must_reset_password: true }), act('password', { password: p, confirmPassword: p2 ?? p })); await pair(`নতুন ইউজার, পাসওয়ার্ড ${l}`, async () => { const c = await full()(); const name = `${TAG}n${(n++).toString(36)}`; return { ...c, name, t: [[name, 'NUSER']] }; }, (b, c) => post(b, c.s, ag(c, '/users'), { username: c.name, password: p, confirmPassword: p2 ?? p })); }
  await pair('পাসওয়ার্ডে নিজের নাম', full(), (b, c) => post(b, c.s, ag(c, `/users/${c.us[0].id}/password`), { password: `${c.us[0].username}99`, confirmPassword: `${c.us[0].username}99` }));
  for (const [l, name] of [['ছোট', 'ab'], ['চিহ্ন', 'a b c d'], ['ফোনের মতো', '01711111111'], ['ফাঁকা', '']]) await pair(`নতুন ইউজার, নাম ${l}`, full(), (b, c) => post(b, c.s, ag(c, '/users'), { username: name, password: 'Notun@Pass77', confirmPassword: 'Notun@Pass77' }));
  await pair('নতুন ইউজার, নাম নেওয়া', full(), (b, c) => post(b, c.s, ag(c, '/users'), { username: c.us[0].username.toUpperCase(), password: 'Notun@Pass77', confirmPassword: 'Notun@Pass77' }));

  // এজেন্টের ইউজারের লগইন
  const enter = (o = {}, ao = {}, sx = {}) => async () => { const a = await agent(ao); return { a, us: [await member(a, { email: null, phone: null, ...o })], s: await visit({ lang: 'en', ...sx }) }; }; const door = (body = (c) => ({ username: c.us[0].username, password: PASS })) => (b, c) => post(b, c.s, pp(c, '/login'), body(c));
  await pair('ইউজার ঢোকে', enter(), door()); await pair('ইউজার, বড় হাতের নাম', enter(), door((c) => ({ username: c.us[0].username.toUpperCase(), password: PASS }))); await pair('ইউজার, ভুল পাসওয়ার্ড', enter(), door((c) => ({ username: c.us[0].username, password: 'no' }))); await pair('ইউজার ব্যান', enter({ is_banned: true }), door()); await pair('ইউজার মোছা', enter({ deleted_at: new Date() }), door()); await pair('ইউজারের এজেন্ট ব্লক', enter({}, { is_blocked: true }), door());
  await pair('পাসওয়ার্ড বদল বাকি', enter({ must_reset_password: true }), door(), { rust: false }); await pair('সাধারণ ইউজার এই দরজায়', async () => { const c = await enter()(); const u = await member({ id: null }); return { ...c, u, t: [[u.username, 'PLAIN']] }; }, door((c) => ({ username: c.u.username, password: PASS }))); await pair('অন্য এজেন্টের ইউজার', async () => { const c = await enter()(); const u = await member(await agent()); return { ...c, u, t: [[u.username, 'PLAIN']] }; }, door((c) => ({ username: c.u.username, password: PASS })));
  await pair('ইউজার, ১১তম ভুল', enter(), async (b, c) => { const addr = newIp(); let r; for (let i = 0; i < 11; i++) r = await post(b, c.s, pp(c, '/login'), { username: c.us[0].username, password: 'no' }, { addr }); return r; }, { rust: false, limit: true });
  await pair('এজেন্টের চিহ্নসহ ইউজার লগইন', async () => { const c = await enter()(); return { ...c, s: await inside(c.a) }; }, door());

  // একসাথে অনেকগুলো: এজেন্টের টাকার বেশি বেরোয় না
  const c = await full({ balance: '1000' }, [{ coins: '0' }])(); const rs = await Promise.all(Array.from({ length: 12 }, (_, i) => post(i % 2 ? RUST : NODE, c.s, ag(c, `/users/${c.us[0].id}/credit`), { amount: '150' }))); const b = await book(c.a);
  ok(rs.every((r) => r.status === 302) && b.agent.balance === '100.00' && b.users[0].coins === '900.00' && b.ledger.length === 5 + 6, `একসাথে: ${J([b.agent.balance, b.users[0].coins, b.ledger.length])}`);

  await wait(400); await q("DELETE FROM agent_ledger WHERE agent_id IN (SELECT id FROM agents WHERE username LIKE $1)", [`${TAG}%`]);
})().then(() => done(), (e) => done(e));
