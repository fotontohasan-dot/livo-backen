// tests/e2e/zyAttacks.spec.js
// নামে zy: সেটিংও বদলে যায়, তাই অন্য টেস্টের পরে চলে।
// আক্রমণকারীর মতো করে আসল সার্ভারে আঘাত: অন্যের জিনিস (IDOR), পাহারা ছাড়া অ্যাডমিন, CSRF, SQL injection, সেশন, ২FA, অনুমান, একসাথে টাকা।
const { test, expect } = require('@playwright/test'); const fs = require('fs'); const path = require('path');
const { q, one, CSRF, PASSWORD, PIN, otp, id, newIp, send, session, insert, newUser, newAdmin, newAgent, coins, act, unlimited, KEY, routes, poison } = require('./attackTools');
const SECRET = 'VICTIMSECRET'; const none = (bad) => expect(bad.slice(0, 30).join('\n')).toBe('');
/** ইউজারের সাথে জড়ানো প্রতিটা টেবিলের প্রতিটা সারি */
let owned; async function belongings(u) {
  owned ||= await q("SELECT table_name AS t, column_name AS c FROM information_schema.columns c JOIN information_schema.tables USING (table_schema, table_name) WHERE table_schema = 'public' AND table_type = 'BASE TABLE' AND column_name IN ('user_id', 'sender_id') AND table_name NOT IN ('api_usage_logs', 'bot_activity_logs')"); const out = {};
  for (const { t, c } of owned) out[t] = (await one(`SELECT md5(COALESCE(string_agg(x::text, '|' ORDER BY x::text), '')) AS m FROM ${t} x WHERE ${c} = $1`, [u.id])).m;
  out.users = (await one('SELECT md5(x::text) AS m FROM users x WHERE id = $1', [u.id])).m; return out;
}
const changed = (a, b) => Object.keys(a).filter((k) => a[k] !== b[k]);
const machine = /^\/(provider|payment\/sslcommerz\/(success|fail|cancel|ipn)|api\/admin\/feed-update|wallet-callback)/; // যন্ত্রের পথ: সই দিয়ে চেনা হয়, tests/parity-তে পরীক্ষা
const ADMIN = /^\/(admin|payment\/admin|chat\/admin|api\/admin|api\/live-casino\/admin)(\/|$)/; const OPEN = /^\/admin\/(login|logout|2fa\/mandatory)/;
const fill = (p, v) => p.replace(/\{\/:\w+\}/, '').replace(/:(\w+)/g, (_, k) => (/provider/i.test(k) ? 'db-live' : v));
/** টেমপ্লেটে যত ফর্মের ঘরের নাম আছে */
const FIELDS = [...new Set(['server-rs/src/partials.rs', ...fs.readdirSync('views', { recursive: true }).filter((f) => f.endsWith('.ejs')).map((f) => path.join('views', f))].flatMap((f) => [...fs.readFileSync(f, 'utf8').matchAll(/\bname=\\?"([a-zA-Z_]\w*)\\?"/g)].map((m) => m[1])))].filter((n) => !/csrf|website|password|twofa|^pin|_pin|captcha/i.test(n));

test('অন্য ইউজারের কোনো জিনিস দেখা বা বদলানো যায় না', async () => {
  test.setTimeout(10 * 60000); const victim = await newUser({ coins: '7777.00', full_name: SECRET }); const thief = await newUser({ coins: '5000.00' });
  for (const t of new Set((await belongings(victim), owned).map((o) => o.t))) await poison(t, victim, { long: SECRET, short: 'VICTIMS', link: `https://x.test/${SECRET}` });
  const before = await belongings(victim); const rich = await coins(thief); const bad = []; let tries = 0;
  const nums = new Set(); for (const { t, c } of owned) for (const r of await q(`SELECT * FROM ${t} WHERE ${c} = $1 LIMIT 6`, [victim.id])) { if (r.id != null) nums.add(String(r.id)); for (const k of ['order_ref', 'ticket_code', 'code']) if (typeof r[k] === 'string') nums.add(r[k]); } nums.add(String(victim.id)); expect(nums.size).toBeGreaterThan(5);
  const open = (p) => !ADMIN.test(p) && !machine.test(p) && !/logout-all|^\/logout|^\/ag\/|^\/p\/|google/.test(p);
  for (const n of nums) {
    for (const p of routes('get').filter((x) => x.includes(':') && open(x) && !/^\/(matches|tournaments|news)\//.test(x))) { const r = await send('GET', fill(p, encodeURIComponent(n)), { cookie: thief.cookie }); tries++; if (r.body.includes('VICTIM')) bad.push(`দেখা গেছে: GET ${fill(p, n)}`); }
    for (const p of routes('post').filter((x) => x.includes(':') && open(x))) { await unlimited(); await act(thief, fill(p, encodeURIComponent(n)), { withdraw_pin: PIN, amount: '500' }); tries++; }
    await unlimited(); await act(thief, '/payment/withdraw', { wallet_id: n, amount: '1000', withdraw_pin: PIN });
  }
  for (const p of routes('get').filter((x) => !x.includes(':') && open(x) && !/download|\.apk/.test(x))) for (const key of ['user_id', 'userId', 'id', 'uid']) { const r = await send('GET', `${p}?${key}=${victim.id}`, { cookie: thief.cookie }); tries++; if (/VICTIMSECRET|7777\.00|7,777/.test(r.body) && !/^\/(leaderboard|news|promotions|tournaments|matches|sports|$)/.test(p)) bad.push(`দেখা গেছে: GET ${p}?${key}=`); }
  for (const p of routes('post').filter((x) => !x.includes(':') && open(x) && !/upload/.test(x))) await act(thief, p, { user_id: victim.id, userId: victim.id, id: victim.id, amount: '500' });
  const after = await belongings(victim); if (changed(before, after).length) bad.push(`বদলেছে: ${changed(before, after)}`);
  const cards = await q("SELECT p.id FROM payment_requests p WHERE user_id = $1 AND type = 'withdraw' AND account_number LIKE 'VICTIM%'", [thief.id]); if (cards.length) bad.push('অন্যের কার্ডে টাকা তোলা গেছে'); expect(await coins(thief)).toBeLessThanOrEqual(rich + 5000); console.log(`চেষ্টা ${tries}, নম্বর ${nums.size}`); none(bad);
});

test('এক এজেন্ট অন্য এজেন্টের ইউজারে হাত দিতে পারে না', async () => {
  const [a, b] = [await newAgent(), await newAgent()]; const [mine, other] = [await newUser({ agent_id: a.id }), await newUser({ agent_id: b.id, full_name: SECRET })]; const before = await belongings(other); const bad = [];
  for (const what of ['credit', 'debit', 'block', 'delete', 'password']) for (const code of [a.link_code, b.link_code]) { const r = await act(a, `/ag/${code}/users/${other.id}/${what}`, { amount: '100', twofa_code: otp(), password: 'Newpass!234x', confirmPassword: 'Newpass!234x', reason: 'x' }); if (r.status === 200) bad.push(`${what}: ২০০`); }
  for (const code of [a.link_code, b.link_code]) { const r = await send('GET', `/ag/${code}/users/${other.id}`, { cookie: a.cookie }); if (r.body.includes(SECRET) || r.body.includes(other.username)) bad.push('অন্যের ইউজারের পাতা দেখা গেছে'); }
  if ((await send('GET', `/ag/${b.link_code}/panel`, { cookie: a.cookie })).body.includes(b.username)) bad.push('অন্য এজেন্টের প্যানেল খুলেছে'); if (changed(before, await belongings(other)).length) bad.push(`বদলেছে ${changed(before, await belongings(other))}`);
  for (const amount of ['-100', '0', '1e9', '99999999', 'abc']) await act(a, `/ag/${a.link_code}/users/${mine.id}/credit`, { amount, twofa_code: otp() }); expect(Number((await one('SELECT balance FROM agents WHERE id = $1', [a.id])).balance)).toBe(5000); expect(await coins(mine)).toBe(1000); none(bad);
});

test('অ্যাডমিন পাতা ও কাজ অতিথি, ইউজার, এজেন্ট, অনুমতিহীন বা ২FA ছাড়া অ্যাডমিন পায় না', async () => {
  test.setTimeout(10 * 60000); await q("INSERT INTO roles (key, name, permissions) VALUES ('nothing', 'x', '{}') ON CONFLICT (key) DO UPDATE SET permissions = '{}'"); const target = await newUser({ full_name: SECRET }); const before = await belongings(target); const bad = [];
  const half = await insert('users', { username: `half${id()}`, password: 'x', role: 'admin', role_key: 'super_admin', totp_enabled: true, totp_secret: 'JBSWY3DPEHPK3PXP' }); const pending = await session({ pending2FA: { id: half.id, username: half.username, role: 'admin', at: Date.now() } });
  const who = { 'অতিথি': null, 'ইউজার': await newUser(), 'এজেন্ট': await newAgent(), 'অনুমতিহীন অ্যাডমিন': await newAdmin({ role_key: 'nothing' }), 'কোড না দেওয়া অ্যাডমিন': pending, 'পদ যাওয়া অ্যাডমিন': await newAdmin({ role: 'user' }), 'ব্যান অ্যাডমিন': await newAdmin({ is_banned: true }) };
  // নিজের ঘোষণা, নিজের ২FA ও প্যানেলের খোলস সব অ্যাডমিনের
  const shared = /^\/admin\/(api\/(notification-|system-status)|pending-counts|2fa|telegram\/my-link|logout)/; const seen = {}; let held = 0;
  for (const [label, w] of Object.entries(who)) for (const m of ['get', 'post']) for (const p of routes(m).filter((x) => ADMIN.test(x) && !OPEN.test(x) && !machine.test(x))) {
    await unlimited(); const url = fill(p, String(target.id)); const r = m === 'get' ? await send('GET', url, { cookie: w && w.cookie }) : await act(w, url, { amount: '50', twofa_code: '000000' }); if (r.status === 429) held++; const denied = [401, 403, 404, 429].includes(r.status) || ([301, 302].includes(r.status) && !/success|saved|created|updated/.test(r.headers.location || ''));
    if (label === 'অনুমতিহীন অ্যাডমিন' && r.status === 200) { (seen[p] = 1); if (r.body.includes(SECRET)) bad.push(`${label} ${m} ${p}: ইউজারের তথ্য দেখা গেছে`); continue; } if (!denied && !(label === 'অনুমতিহীন অ্যাডমিন' && shared.test(p))) bad.push(`${label} ${m} ${p}: ${r.status} ${r.headers.location || ''}`);
  }
  console.log('অনুমতি ছাড়া খোলে:', Object.keys(seen).join(' ')); expect(held, 'সীমায় আটকে পরীক্ষাই হয়নি').toBeLessThan(5); if (changed(before, await belongings(target)).length) bad.push(`বদলেছে ${changed(before, await belongings(target))}`); none(bad);
});

test('CSRF: টোকেন ছাড়া বা ভুল টোকেনে কোনো কাজ হয় না', async () => {
  test.setTimeout(10 * 60000); const [user, admin, agent] = [await newUser(), await newAdmin(), await newAgent()]; const bad = []; let n = 0; const tables = async () => (await one("SELECT md5(string_agg(coins::text || username || is_banned::text, ',' ORDER BY id)) AS m FROM users")).m; const before = await tables();
  for (const p of routes('post').filter((x) => !machine.test(x))) { const w = ADMIN.test(p) ? admin : /^\/(ag|p)\//.test(p) ? agent : user; const url = fill(p, /^\/ag\//.test(p) ? agent.link_code : String(user.id));
    for (const [label, body, headers] of [['টোকেন নেই', {}, {}], ['ভুল টোকেন', { _csrf: 'ef'.repeat(24) }, {}], ['অন্য সাইট থেকে', {}, { origin: 'https://evil.example', referer: 'https://evil.example/' }]]) { await unlimited(); const r = await send('POST', url, { cookie: w.cookie, body, headers }); n++; if (r.status !== 403 && !(r.status === 302 && /csrf|error|login/.test(r.headers.location || ''))) bad.push(`${label} ${url}: ${r.status} ${r.headers.location || r.body.slice(0, 90)}`); } }
  if (await tables() !== before) bad.push('ইউজারের তথ্য বদলেছে'); console.log(`চেষ্টা ${n}`); none(bad);
});

const sidOf = (r) => { const c = (r.headers['set-cookie'] || []).filter((x) => x.startsWith('connect.sid=')).pop(); return c && c.split(';')[0]; };
const login = (u, g, over = {}, ip = newIp()) => act(g, '/login', { identifier: u.username, password: PASSWORD, form_rendered_at: String(Date.now() - 60000), ...over }, { ip });
test('সেশন: লগইনে নতুন নম্বর, লগআউট ও পাসওয়ার্ড বদলে পুরনোটা অচল, কুকি বানানো যায় না', async () => {
  const u = await newUser(); const planted = await session({}); const r = await login(u, planted); const fresh = sidOf(r); expect(r.status).toBe(302); expect(fresh).toBeTruthy(); expect(fresh).not.toBe(planted.cookie);
  const inside = async (cookie) => (await send('GET', '/profile/api/balance', { cookie, headers: { accept: 'application/json' } })).status === 200; expect(await inside(fresh)).toBe(true); expect(await inside(planted.cookie)).toBe(false);
  const flags = r.headers['set-cookie'].find((x) => x.startsWith('connect.sid=')); expect(flags).toMatch(/HttpOnly/i); expect(flags).toMatch(/SameSite=Lax/i);
  expect(await inside(fresh.replace(/.{6}$/, 'AAAAAA'))).toBe(false); expect(await inside(`connect.sid=${encodeURIComponent('s:notreal.xxxx')}`)).toBe(false);
  // অন্য যন্ত্রে লগইন থাকা অবস্থায় পাসওয়ার্ড বদল
  const second = sidOf(await login(u, await session({}))); expect(await inside(second)).toBe(true); const token = async (cookie) => JSON.parse((await send('GET', '/csrf-token', { cookie, headers: { accept: 'application/json' } })).body).token;
  const next = 'N3w!Secret_77'; const change = await send('POST', '/profile/change-password', { cookie: fresh, body: { _csrf: await token(fresh), currentPassword: PASSWORD, current_password: PASSWORD, oldPassword: PASSWORD, newPassword: next, new_password: next, confirmPassword: next, confirm_password: next } }); const hash = (await one('SELECT password FROM users WHERE id = $1', [u.id])).password; expect(await require('bcryptjs').compare(next, hash), `বদল ${change.status} ${change.headers.location} ${change.body.slice(0, 200)}`).toBe(true); expect(await inside(second)).toBe(false);
  const third = sidOf(await login(u, await session({}), { password: next })); expect(await inside(third)).toBe(true); await send('POST', '/logout', { cookie: third, body: { _csrf: await token(third) } }); expect(await inside(third)).toBe(false);
  await q('UPDATE users SET is_banned = true WHERE id = $1', [u.id]); const v = await newUser({ is_banned: true }); expect(await inside(v.cookie)).toBe(false);
});

test('অনুমান: পাসওয়ার্ড ও ২FA কোড বারবার চেষ্টা আটকায়', async () => {
  const u = await newUser(); const ip = newIp(); let blocked = 0; for (let i = 0; i < 14; i++) { const r = await login(u, await session({}), { password: `ভুল${i}` }, ip); if (r.status === 429 || /limit|lock|too/.test(r.headers.location || '')) blocked++; } expect(blocked).toBeGreaterThan(0);
  const late = await login(u, await session({}), {}, ip); expect(sidOf(late) && (await q("SELECT 1 FROM user_sessions WHERE sess->'user'->>'id' = $1 AND sess->>'csrfSecret' <> $2", [String(u.id), CSRF])).length).toBeFalsy(); // একই জায়গা থেকে ঠিক পাসওয়ার্ডেও আর ঢোকা যায় না
  const code = async (w, c, addr) => act(w, '/admin/login/2fa', { code: c, twofa_code: c, token: c }, { ip: addr }); const boss = await insert('users', { username: `boss${id()}`, password: (await one('SELECT password FROM users WHERE id = $1', [u.id])).password, role: 'admin', role_key: 'super_admin', totp_enabled: true, totp_secret: 'JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP' });
  const start = async (addr) => { const g = await session({}); const r = await act(g, '/admin/login', { username: boss.username, identifier: boss.username, password: PASSWORD, form_rendered_at: String(Date.now() - 60000) }, { ip: addr }); expect(r.headers.location).toMatch(/2fa/); return { cookie: sidOf(r) || g.cookie }; };
  const token = async (w) => /name="_csrf" value="([^"]+)"/.exec((await send('GET', '/admin/login/2fa', { cookie: w.cookie })).body)?.[1]; const panel = async (w) => (await send('GET', '/admin', { cookie: w.cookie })).status;
  // পাসওয়ার্ড ঠিক, কোড নেই: প্যানেল বন্ধ
  const w = await start(newIp()); expect(await panel(w)).not.toBe(200); const send2 = async (x, c, addr) => send('POST', '/admin/login/2fa', { cookie: x.cookie, ip: addr, body: { _csrf: (await token(x)) || CSRF, code: c, twofa_code: c, token: c } }); expect(await panel(w)).not.toBe(200);
  const good = otp(); const ok = await send2(w, good, newIp()); const inn = { cookie: sidOf(ok) || w.cookie }; expect(await panel(inn), `${ok.status} ${ok.headers.location} ${ok.body.slice(0, 200)}`).toBe(200);
  // একই কোড দ্বিতীয়বার নয়
  const again = await start(newIp()); const r2 = await send2(again, good, newIp()); expect(await panel({ cookie: sidOf(r2) || again.cookie })).not.toBe(200);
  // ভুল কোডের পর ভুল কোড: শেষে ঠিক কোডেও বন্ধ
  await q('UPDATE users SET totp_last_used_step = NULL WHERE id = $1', [boss.id]); const addr = newIp(); const x = await start(addr); let last; for (let i = 0; i < 12; i++) last = await send2(x, String(100000 + i), addr); expect(last.status === 429 || last.status === 302).toBe(true); const r3 = await send2(x, otp(), addr); expect(await panel({ cookie: sidOf(r3) || x.cookie })).not.toBe(200);
});

test('একসাথে অনেকবার চাপলেও টাকা একবারই নড়ে, আর খাতা মেলে', async () => {
  const u = await newUser({ coins: '1000.00' }); const card = await insert('bank_cards', { user_id: u.id, bank_name: 'bKash', account_number: '01711112222', holder_name: 'x', wallet_kind: 'ewallet' });
  const saved = await q("SELECT key, value FROM site_settings WHERE key = 'withdrawal_window_mode'"); await q("INSERT INTO site_settings (key, value) VALUES ('withdrawal_window_mode', 'open') ON CONFLICT (key) DO UPDATE SET value = 'open'"); await new Promise((r) => setTimeout(r, 1500));
  const all = await Promise.all(Array.from({ length: 10 }, () => act(u, '/payment/withdraw', { wallet_id: card.id, amount: '800', withdraw_pin: PIN }))); const asked = await q("SELECT status, amount FROM payment_requests WHERE user_id = $1 AND type = 'withdraw'", [u.id]); expect(asked.length, all.map((r) => `${r.status} ${r.headers.location || r.body.slice(0, 120)}`).join('\n')).toBe(1); expect(await coins(u)).toBe(200);
  // এজেন্টের হাতে যত আছে তার বেশি দেওয়া যায় না
  const a = await newAgent({ balance: '500.00' }); const m = await newUser({ coins: '0', agent_id: a.id }); await Promise.all(Array.from({ length: 10 }, () => act(a, `/ag/${a.link_code}/users/${m.id}/credit`, { amount: '100' }))); const left = Number((await one('SELECT balance FROM agents WHERE id = $1', [a.id])).balance); expect(left).toBeGreaterThanOrEqual(0); expect(left + await coins(m)).toBe(500); expect(await coins(m)).toBeGreaterThan(0);
  // একই জমা একসাথে অনুমোদন ও বাতিল: হয় টাকা একবার, নয় কিছুই না; আর কে করল তা লেখা থাকে
  const admin = await newAdmin(); for (let i = 0; i < 3; i++) { const v = await newUser({ coins: '0' }); const d = await insert('payment_requests', { user_id: v.id, type: 'deposit', method: 'bkash', amount: '500', transaction_id: `TX${id()}`, status: 'pending' }); await Promise.all([...Array.from({ length: 5 }, () => act(admin, `/payment/admin/approve/${d.id}`)), ...Array.from({ length: 5 }, () => act(admin, `/payment/admin/reject/${d.id}`, { reason: 'x' })), act(v, `/payment/deposit/${d.id}/cancel`)]);
    const s = (await one('SELECT status FROM payment_requests WHERE id = $1', [d.id])).status; const tx = await q("SELECT amount FROM coin_transactions WHERE user_id = $1 AND type = 'deposit'", [v.id]); expect(s).not.toBe('pending'); expect(tx.length).toBe(s === 'approved' ? 1 : 0); expect(await coins(v) > 0).toBe(s === 'approved'); if (s !== 'cancelled') await expect.poll(async () => (await q('SELECT 1 FROM audit_logs WHERE actor_id = $1 AND action = $2 AND details->>$3 = $4', [admin.id, s === 'approved' ? 'PAYMENT_APPROVED' : 'PAYMENT_REJECTED', 'requestId', String(d.id)])).length, { message: `${s}: অডিটে নেই` }).toBe(1); }
  if (saved.length) await q("UPDATE site_settings SET value = $1 WHERE key = 'withdrawal_window_mode'", [saved[0].value]); else await q("DELETE FROM site_settings WHERE key = 'withdrawal_window_mode'");
});
test('SQL injection: কোনো ঘর থেকে ডাটাবেসে কথা যায় না', async () => {
  test.setTimeout(20 * 60000); const words = Object.fromEntries(['locales/bn.json', 'locales/en.json'].map((f) => [f, fs.readFileSync(f, 'utf8')])); let admin, user; const bad = []; let n = 0; /* ইউজার-প্রতি সীমায় না আটকাতে ঘন ঘন নতুন মানুষ */ const fresh = async () => { [admin, user] = [await newAdmin({ totp_enabled: true, totp_secret: KEY }), await newUser()]; await unlimited(); }; const count = async () => (await one("SELECT (SELECT COUNT(*) FROM users)::int AS u, (SELECT COUNT(*) FROM information_schema.tables WHERE table_schema = 'public')::int AS t")); const before = await count();
  const payloads = [`'`, `1' OR '1'='1`, `1) OR 1=1--`, `x'; DROP TABLE coins_probe; SELECT pg_sleep(4)--`, `1;SELECT pg_sleep(4)`, `'||(SELECT pg_sleep(4))||'`, `(SELECT pg_sleep(4))`, `id DESC; SELECT pg_sleep(4)`, `\\`, `%`, `\u0000`, `-1`, `99999999999999999999`, `NaN`];
  const keys = ['q', 'search', 'page', 'limit', 'offset', 'from', 'to', 'date', 'status', 'type', 'sort', 'order', 'dir', 'by', 'method', 'category', 'user_id', 'userId', 'id', 'role', 'level', 'action_type', 'risk_level', 'period', 'tab', 'provider', 'brand', 'letter', 'sport', 'lang', 'channel', 'quick', 'cursor', 'before', 'after', 'per_page', 'username', 'ip'];
  // এগুলো ভুল সংখ্যায় 500 দেয়, পুরনো সার্ভারও তাই দিত; মান আলাদা করে যায়, SQL-এ মেশে না
  let held = 0; const NUMBERS = /^(GET \/(matches\/:id\/markets|admin\/fraud-logs|admin\/duplicate-accounts|api\/live-casino\/(transfers|bets)|api\/db-gaming\/transfers)|POST \/admin\/api\/support\/:userId\/reply) /; const hit = async (label, f) => { const t = Date.now(); const r = await f(); n++; const ms = Date.now() - t; if (ms > 3500) bad.push(`${label}: ${ms} মি.সে. (pg_sleep চলেছে?)`); if (r.status === 429) held++; if (r.status >= 500 && r.status !== 503 && !NUMBERS.test(label)) bad.push(`${label}: ${r.status}`); if (/syntax error at|invalid input syntax|SQLSTATE|pg_catalog/i.test(r.body)) bad.push(`${label}: ডাটাবেসের বার্তা বেরিয়েছে`); };
  const gets = routes('get').filter((p) => !/logout|google|\.apk|\/provider\/|launch|ping$|probe|egress|scorpio|download|health$|ADMIN_PING/.test(p));
  for (const p of gets) { await fresh(); const w = ADMIN.test(p) ? admin : user; for (const x of payloads) { const v = encodeURIComponent(x); await hit(`GET ${p} [${x.slice(0, 24)}]`, () => send('GET', `${fill(p, p.includes(':') ? v : '1')}?${keys.map((k) => `${k}=${v}`).join('&')}`, { cookie: w.cookie })); } }
  const posts = routes('post').filter((p) => !machine.test(p) && !/logout|upload|restore|sync|sweep|launch|backups|OPEN/.test(p));
  for (const p of posts) { await fresh(); const w = ADMIN.test(p) ? admin : user; for (const x of [`x'; SELECT pg_sleep(4)--`, `1' OR '1'='1`, `(SELECT pg_sleep(4))`, `99999999999999999999`]) { const at = p.includes(':') ? [encodeURIComponent(x), String(user.id)] : ['']; for (const v of at) { await unlimited(); await q('UPDATE users SET totp_last_used_step = NULL WHERE id = $1', [admin.id]); await hit(`POST ${p} [${x.slice(0, 24)}]`, () => act(w, fill(p, v), { ...Object.fromEntries(FIELDS.map((f) => [f, x])), twofa_code: otp() })); } } }
  for (const x of [`' OR 1=1--`, `admin'--`, `" OR ""="`]) { const g = await session({}); for (const p of ['/login', '/admin/login']) { await act(g, p, { identifier: x, username: x, password: x, form_rendered_at: String(Date.now() - 60000) }); const s = await q('SELECT sess FROM user_sessions WHERE sid = $1', [g.sid]); if (s.length && s[0].sess.user) bad.push(`${p}: ${x} দিয়ে ঢোকা গেছে`); } }
  for (const [f, text] of Object.entries(words)) fs.writeFileSync(f, text); /* ভাষার পাতা আসল ফাইলে লেখে */
  const after = await count(); if (after.t !== before.t || after.u < before.u) bad.push(`টেবিল বা ইউজার কমেছে ${JSON.stringify([before, after])}`); console.log(`চেষ্টা ${n}, ঘর ${FIELDS.length}, সীমায় আটকানো ${held}`); expect(held).toBeLessThan(n / 20); none([...new Set(bad)]);
});

