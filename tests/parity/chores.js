// tests/parity/chores.js
// সদস্যের ছোট কাজ, সাপোর্ট চ্যাট ও টিকেট (server-rs/src/chores.rs): একই অবস্থার দুই ইউজার, একজন Rust-এ আর একজন Node-এ।
const crypto = require('crypto');
const { RUST, NODE, SITE, TAG, CSRF, q, ok, send, claim, newUser, snapshot, shape, finish } = require('./twins');
const J = JSON.stringify; const HOSTS = [RUST, NODE]; const wait = (ms) => new Promise((r) => setTimeout(r, ms)); const sha = (s) => crypto.createHash('sha256').update(s).digest('hex');
const rows = async (sql, p) => (await q(sql, p)).rows;

async function device(u, name = 'Phone') {
  const sid = crypto.randomBytes(12).toString('hex');
  await q("INSERT INTO user_sessions (sid, sess, expire) VALUES ($1,$2,NOW() + INTERVAL '1 day')", [sid, J({ user: { id: u.id } })]);
  await q("INSERT INTO refresh_tokens (user_id, token_hash, family_id, sid, expires_at) VALUES ($1,$2,gen_random_uuid(),$3,NOW() + INTERVAL '1 day')", [u.id, sha(sid), sid]);
  return (await rows('INSERT INTO device_sessions (user_id, sid, device_name) VALUES ($1,$2,$3) RETURNING id, sid', [u.id, sid, name]))[0];
}
async function state(u) {
  const p = [u.id]; const s = (await rows('SELECT sess FROM user_sessions WHERE sid = $1', [u.sid]))[0];
  return {
    user: (await rows("SELECT support_status, support_status_updated_at > NOW() - INTERVAL '1 minute' AS su, ROUND(EXTRACT(EPOCH FROM self_exclude_until - NOW()) / 60)::int AS ex, coins::text, email_verified, verification_token IS NOT NULL AS vt, ROUND(EXTRACT(EPOCH FROM verification_token_expiry - NOW()) / 60)::int AS ve, last_verification_sent_at > NOW() - INTERVAL '1 minute' AS vs FROM users WHERE id = $1", p))[0],
    session: s && { flash: s.sess.flash || null, coins: Number(s.sess.user.coins), verified: s.sess.user.email_verified },
    devices: await rows('SELECT d.device_name, d.revoked_at IS NOT NULL AS gone, s.sid IS NOT NULL AS alive FROM device_sessions d LEFT JOIN user_sessions s ON s.sid = d.sid WHERE d.user_id = $1 ORDER BY d.id', p),
    tokens: await rows('SELECT revoked_at IS NOT NULL AS gone FROM refresh_tokens WHERE user_id = $1 ORDER BY id', p),
    chat: await rows("SELECT message, is_admin, is_read, receiver_id, created_at > NOW() - INTERVAL '1 minute' AS fresh FROM chat_messages WHERE sender_id = $1 OR receiver_id = $1 ORDER BY id", p),
    reports: await rows('SELECT category, sender_number, receiver_number, transaction_id, occurred_at::text, chat_message_id IS NOT NULL AS linked FROM support_reports WHERE user_id = $1 ORDER BY id', p),
    orders: await rows("SELECT qty, unit_price::text, total::text, status, ROUND(EXTRACT(EPOCH FROM reserved_until - NOW()) / 300)::int AS hold, order_ref ~ '^ORD-[A-HJ-NP-Z2-9]{10}$' AS good FROM ticket_orders WHERE user_id = $1 ORDER BY id", p),
    ledger: await rows("SELECT amount::text, type, regexp_replace(description, 'ORD-\\w+', 'ORD') AS d FROM coin_transactions WHERE user_id = $1 ORDER BY id", p),
    logs: await rows("SELECT action_type, details, admin_id IS NULL AS system, ip_address FROM admin_logs WHERE admin_id = $1 OR details LIKE '%#' || $1 || ' %' ORDER BY id", p),
    mails: await rows("SELECT type, COUNT(*)::int AS n FROM jobs WHERE payload::text LIKE '%' || (SELECT email FROM users WHERE id = $1) || '%' GROUP BY 1", p).catch(() => [])
  };
}
const hide = (s, u) => s.split(`#${u.id} `).join('#ID ').replace(/ORD-\w{10}/g, 'ORD').replace(/#R\d+/g, '#R').replace(/"reportId":\d+/g, '"reportId":N').replace(/"createdAt":"\d{4}-\d\d-\d\dT[\d:]+\.\d{3}Z"/g, '"createdAt":T').replace(new RegExp(`${TAG}[a-z0-9]+@`, 'g'), 'M@');
/** setup(u) যা ফেরায় তা path ও body-তে যায়; times বার পরপর */
async function both(label, path, body, { rust = true, setup = async () => ({}), user = {}, sess = {}, times = 1, json = true, last = async () => {} } = {}) {
  const us = [await newUser(user, sess), await newUser(user, sess)]; const made = [await setup(us[0]), await setup(us[1])]; let out;
  for (let t = 0; t < times; t++) {
    out = []; for (const i of [0, 1]) { const b = typeof body === 'function' ? body(made[i]) : body; const p = typeof path === 'function' ? path(made[i]) : path; out.push(json ? await send(HOSTS[i], 'POST', p, { cookie: us[i].cookie, type: 'application/json', body: J(b), headers: { origin: SITE.origin, accept: 'application/json', 'x-csrf-token': CSRF } }) : await claim(HOSTS[i], us[i], p, b)); }
    const [a, b] = out; ok(a.rust === rust || (!rust && a.status === b.status), `${label} ${t}: উত্তর দিয়েছে ${a.rust ? 'Rust' : 'Node'} ${a.status} ${a.body.slice(0, 120)}`);
    ok(a.status === b.status && hide(a.body, us[0]) === hide(b.body, us[1]) && shape(a) === shape(b), `${label} ${t}: ${a.status} ${a.body.slice(0, 300)} ≠ ${b.status} ${b.body.slice(0, 300)}\n  ${shape(a)}\n  ${shape(b)}`);
  }
  let x, y; for (let t = 0; t < 25; t++) { [x, y] = [hide(J(await state(us[0])), us[0]), hide(J(await state(us[1])), us[1])]; if (x === y) break; await wait(100); }
  ok(x === y, `${label}:\n  Rust ${x}\n  Node ${y}`); await last(us, out, made, JSON.parse(x)); return us;
}
const event = async ({ price = '150.50', total = 10, sold = 0, each = 4, status = 'on_sale', when = '1 day' } = {}) => {
  const e = (await rows(`INSERT INTO ticket_events (title, venue, event_date, status) VALUES ($1,'V',NOW() + $2::interval,$3) RETURNING id`, [TAG, when, status]))[0].id;
  return (await rows("INSERT INTO ticket_categories (event_id, name, price, total_qty, sold_qty, max_per_user) VALUES ($1,'A',$2,$3,$4,$5) RETURNING id", [e, price, total, sold, each]))[0].id;
};
const order = async (u, { status = 'reserved', hold = '10 minutes', cat } = {}) => { const c = cat || await event(); const r = `ORD-${Array.from({ length: 10 }, () => 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789'[crypto.randomInt(32)]).join('')}`; await q('INSERT INTO ticket_orders (order_ref, user_id, event_id, category_id, qty, unit_price, total, status, reserved_until) SELECT $1,$2,event_id,id,2,150.50,301.00,$3,NOW() + $4::interval FROM ticket_categories WHERE id = $5', [r, u.id, status, hold, c]); return r; };

(async () => {
  const flags = await rows("SELECT key, enabled FROM feature_flags WHERE key IN ('live_chat','tickets')"); await q("UPDATE feature_flags SET enabled = true WHERE key IN ('live_chat','tickets')"); await wait(1000);
  // ---- ডিভাইস ----
  const devs = async (u) => { const a = await device(u); await device(u, 'Laptop'); return a; };
  await both('ডিভাইস লগআউট', (d) => `/profile/devices/${d.id}/logout`, {}, { json: false, setup: devs, last: async (_, __, ___, s) => ok(s.devices[0].gone && !s.devices[0].alive && s.devices[1].alive && s.logs.length === 1, `ডিভাইস: ${J(s)}`) });
  const other = await device(await newUser()); await both('অন্যের ডিভাইস', `/profile/devices/${other.id}/logout`, {}, { json: false }); ok((await rows('SELECT revoked_at FROM device_sessions WHERE id = $1', [other.id]))[0].revoked_at === null, 'অন্যের ডিভাইস লগআউট হয়েছে');
  await both('নেই এমন ডিভাইস', '/profile/devices/999999999/logout', {}, { json: false });
  await both('সব অন্য ডিভাইস', '/profile/devices/logout-all-others', {}, { json: false, setup: devs, last: async (_, __, ___, s) => ok(s.devices.every((d) => d.gone && !d.alive) && s.session, `সব ডিভাইস: ${J(s)}`) });
  await both('অন্য ডিভাইস নেই', '/profile/devices/logout-all-others', {}, { json: false });
  await both('ইংরেজি', '/profile/devices/logout-all-others', {}, { json: false, setup: devs, sess: { lang: 'en' } });
  // ---- নিজেকে বিরত রাখা ----
  for (const [days, rust] of [['7', true], ['3650', true], ['0', false], ['x', false], ['3651', false], ['1.5', false]]) await both(`বিরতি ${days}`, '/profile/responsible/self-exclude', { days }, { json: false, rust, last: async (us, _, __, s) => { ok(!s.session === rust, `বিরতি ${days}: সেশন ${J(s.session)}`); if (rust) for (const i of [0, 1]) { const r = await send(HOSTS[i], 'GET', '/profile', { cookie: us[i].cookie, headers: { accept: 'text/html' } }); ok(r.status === 302 && r.headers.location === '/login', `বিরতির পর ${i}: ${r.status} ${r.headers.location}`); } } });
  // ---- ইমেইল ----
  let m = 0; const mail = () => ({ email: `${TAG}${m++}@x.test`, email_verified: false });
  for (const [l, over, rust] of [['আবার পাঠাও', {}, true], ['মাত্র পাঠানো', { last_verification_sent_at: new Date(Date.now() - 20000) }, false], ['আগে পাঠানো', { last_verification_sent_at: new Date(Date.now() - 90000) }, true], ['যাচাই হয়েছে', { email_verified: true }, false], ['ইমেইল নেই', { email: null }, false]]) await both(l, '/resend-verification', {}, { json: false, rust, setup: async (u) => { const v = { ...mail(), ...over }; await q('UPDATE users SET email = $2, email_verified = $3, last_verification_sent_at = $4 WHERE id = $1', [u.id, v.email, v.email_verified, v.last_verification_sent_at || null]); } });
  for (const who of ['নিজে', 'অতিথি']) for (const late of [false, true]) {
    const us = [await newUser(mail()), await newUser(mail())]; const out = []; for (const i of [0, 1]) { const t = crypto.randomBytes(32).toString('hex'); await q("UPDATE users SET verification_token = $1, verification_token_expiry = NOW() + $2::interval WHERE id = $3", [sha(t), late ? '-1 minute' : '1 hour', us[i].id]); out.push(await send(HOSTS[i], 'GET', `/verify-email/${t}`, { cookie: who === 'নিজে' ? us[i].cookie : undefined, headers: { accept: 'text/html' } })); if (!late) { const again = await send(HOSTS[i], 'GET', `/verify-email/${t}`, { cookie: us[i].cookie, headers: { accept: 'text/html' } }); ok(!again.rust, 'একই লিংক দুবার'); } }
    const [a, b] = out; ok(a.rust === !late && a.status === b.status && a.body === b.body && shape(a) === shape(b), `লিংক ${who} ${late}: ${a.rust}\n  ${shape(a)}\n  ${shape(b)}`); const [x, y] = [hide(J(await state(us[0])), us[0]), hide(J(await state(us[1])), us[1])]; ok(x === y && x.includes(`"email_verified":${!late}`), `লিংক ${who}:\n  ${x}\n  ${y}`);
    if (who === 'অতিথি') { const f = []; for (const r of out) { const c = (r.headers['set-cookie'] || []).find((v) => v.startsWith('connect.sid')); const sid = c && decodeURIComponent(c.split(';')[0].slice(12)).slice(2).split('.')[0]; f.push(J((await rows('SELECT sess->\'flash\' AS f, sess->\'user\' AS u FROM user_sessions WHERE sid = $1', [sid]))[0])); } ok(f[0] === f[1] && f[0], `অতিথির বার্তা: ${f}`); }
  }
  // ---- সাপোর্ট ----
  const full = { category: 'deposit', senderNumber: '01711-000 000', receiverNumber: '০১৮১২০০০০০০', transactionId: ' AB12CD34 ', occurredAt: '2026-01-15T14:30' }; const old = async (u) => { await q("INSERT INTO chat_messages (sender_id, message, is_admin) VALUES ($1,'পুরনো',false), ($2,'উত্তর',true)", [u.id, null]).catch(() => q("INSERT INTO chat_messages (sender_id, message, is_admin) VALUES ($1,'পুরনো',false)", [u.id])); };
  for (const [l, f, rust = true, extra = {}] of [['জমার ফর্ম', full, true, { setup: old, times: 2 }], ['উইথড্র ফর্ম', { category: 'withdraw', receiverNumber: '+8801812000000', occurredAt: '2026-01-15T14:30', senderNumber: '', transactionId: '' }], ['যুক্ত অবস্থায়', full, true, { user: { support_status: 'connected' } }], ['ইংরেজি', full, true, { sess: { lang: 'en' } }], ['ঘর বাদ', { ...full, transactionId: '' }, false], ['ভুল নম্বর', { ...full, senderNumber: '12ab' }, false], ['ভবিষ্যৎ', { ...full, occurredAt: '2030-01-15T14:30' }, false], ['অসম্ভব তারিখ', { ...full, occurredAt: '2026-02-30T14:30' }, false], ['ফর্মহীন বিষয়', { ...full, category: 'bonus' }, false], ['অচেনা বিষয়', { ...full, category: 'kyc' }, false], ['ভুল লেনদেন', { ...full, transactionId: '<b>x</b>' }, false]]) await both(l, '/chat/report', f, { rust, ...extra });
  const soon = (min) => new Date(Date.now() + 6 * 3600e3 + min * 60e3).toISOString().slice(0, 16); await both('৫০ মিনিট পরের সময়', '/chat/report', { ...full, occurredAt: soon(50) }); await both('৭০ মিনিট পরের সময়', '/chat/report', { ...full, occurredAt: soon(70) }, { rust: false });
  for (const c of ['bonus', 'login', 'ticket', 'football', 'other', 'deposit']) await both(`লাইভ ${c}`, '/chat/live-agent', { category: c }, { setup: old, times: 2 });
  await both('লাইভ, বিষয় ছাড়া', '/chat/live-agent', {}, { times: 2, setup: old }); await both('লাইভ, যুক্ত', '/chat/live-agent', { category: 'other' }, { user: { support_status: 'connected' } }); await both('লাইভ, অচেনা', '/chat/live-agent', { category: 'x' }, { rust: false });
  { const u = await newUser(); let r; for (let i = 0; i < 11; i++) r = await send(HOSTS[i % 2], 'POST', '/chat/live-agent', { cookie: u.cookie, type: 'application/json', body: '{}', headers: { origin: SITE.origin, 'x-csrf-token': CSRF, accept: 'application/json' } }); ok(r.status === 429, `সাপোর্টের সীমা: ${r.status}`); }
  { const u = await newUser(); await Promise.all(Array.from({ length: 8 }, (_, i) => send(HOSTS[i % 2], 'POST', '/chat/report', { cookie: u.cookie, type: 'application/json', body: J(full), headers: { origin: SITE.origin, 'x-csrf-token': CSRF, accept: 'application/json' } }))); const s = await state(u); ok(s.reports.length === 1 && s.chat.length === 1, `একসাথে ৮ রিপোর্ট: ${s.reports.length} ${s.chat.length}`); }
  // ---- টিকেট ----
  const cat = (o) => async () => event(o);
  for (const [l, o, qty, rust = true] of [['রিজার্ভ', {}, 2], ['শেষটা', { total: 10, sold: 9 }, 1], ['লেখা সংখ্যা', {}, '3'], ['যথেষ্ট নেই', { total: 10, sold: 9 }, 2, false], ['সীমার বেশি', { each: 2 }, 3, false], ['বন্ধ', { status: 'draft' }, 1, false], ['পেরিয়ে গেছে', { when: '-1 hour' }, 1, false], ['শূন্য', {}, 0, false], ['৫১', { total: 100, each: 100 }, 51, false], ['ফ্রি', { price: '0' }, 1]]) await both(`টিকেট ${l}`, '/tickets/reserve', (c) => ({ category_id: Number(c), qty }), { rust, setup: cat(o), last: async (_, __, made) => { const s = await rows('SELECT sold_qty AS n FROM ticket_categories WHERE id = ANY($1) ORDER BY id', [made]); ok(s[0].n === s[1].n, `টিকেট ${l}: ${J(s)}`); } });
  await both('টিকেট দুবার, দ্বিতীয়টা সীমায়', '/tickets/reserve', (c) => ({ category_id: Number(c), qty: 2 }), { setup: cat({ each: 2 }) });
  const pay = (r) => `/tickets/checkout/${r}/pay`; for (const [l, o, coins, rust = true, times = 1] of [['টাকা দেওয়া', {}, '500.75', true, 2], ['ঠিক সমান', {}, '301.00'], ['এক পয়সা কম', {}, '300.99', false], ['মেয়াদ শেষ', { hold: '-1 minute' }, '500', false], ['বাতিল', { status: 'cancelled' }, '500', false]]) await both(`টিকেট ${l}`, pay, {}, { rust, times, user: { coins }, setup: (u) => order(u, o), last: async (_, __, ___, s) => ok(s.ledger.length === (rust ? 1 : 0) && Number(s.user.coins) === (rust ? Number(coins) - 301 : Number(coins)), `${l}: ${J(s)}`) });
  { const thief = await newUser({ coins: '900' }); const owner = await newUser({ coins: '900' }); const r = await order(owner); const a = await send(RUST, 'POST', pay(r), { cookie: thief.cookie, type: 'application/json', body: '{}', headers: { origin: SITE.origin, 'x-csrf-token': CSRF, accept: 'application/json' } }); ok(!a.rust && a.status === 404 && (await state(owner)).orders[0].status === 'reserved', `অন্যের অর্ডার: ${a.status}`); }
  const go = (i, u, p, b) => send(HOSTS[i % 2], 'POST', p, { cookie: u.cookie, type: 'application/json', body: J(b), headers: { origin: SITE.origin, 'x-csrf-token': CSRF, accept: 'application/json' } });
  { const c = await event({ total: 5, each: 5 }); const us = await Promise.all(Array.from({ length: 12 }, () => newUser())); const rs = await Promise.all(us.map((u, i) => go(i, u, '/tickets/reserve', { category_id: Number(c), qty: 1 }))); const s = (await rows('SELECT sold_qty AS n FROM ticket_categories WHERE id = $1', [c]))[0].n; ok(rs.filter((r) => r.status === 200).length === 5 && s === 5, `৫টা টিকেট, ১২ জন: ${rs.map((r) => r.status)} ${s}`); }
  { const u = await newUser({ coins: '1000' }); const r = await order(u); await Promise.all(Array.from({ length: 10 }, (_, i) => go(i, u, pay(r), {}))); const s = await state(u); ok(s.user.coins === '699.00' && s.ledger.length === 1, `একই অর্ডারে ১০ বার: ${s.user.coins} ${s.ledger.length}`); }
  { const u = await newUser({ coins: '1000' }); const f = await send(RUST, 'POST', '/tickets/reserve', { cookie: u.cookie, type: 'application/json', body: J({ category_id: Number(await event()), qty: 1 }), headers: { origin: SITE.origin, 'x-csrf-token': 'ee'.repeat(24), accept: 'application/json' } }); ok(!f.rust && f.status === 403, `CSRF: ${f.status}`); }
  await q("UPDATE feature_flags SET enabled = false WHERE key = 'tickets'"); await wait(6000); { const u = await newUser(); const r = await go(0, u, '/tickets/reserve', { category_id: Number(await event()), qty: 1 }); ok(!r.rust, `বন্ধ ফিচারে Rust: ${r.status}`); }
  for (const f of flags) await q('UPDATE feature_flags SET enabled = $2 WHERE key = $1', [f.key, f.enabled]);
})().then(() => undefined, (e) => e).then(finish('ছোট কাজ', async () => {
  const mine = 'SELECT id FROM users WHERE username LIKE $1'; for (const t of ['issued_tickets WHERE order_id IN (SELECT id FROM ticket_orders WHERE user_id IN (S))', 'ticket_orders WHERE user_id IN (S)', 'support_reports WHERE user_id IN (S)', 'chat_messages WHERE sender_id IN (S)', 'admin_logs WHERE admin_id IN (S)', 'refresh_tokens WHERE user_id IN (S)', 'device_sessions WHERE user_id IN (S)']) await q(`DELETE FROM ${t.replace('S)', `${mine})`)}`, [`${TAG}%`]);
  await q('DELETE FROM ticket_categories WHERE event_id IN (SELECT id FROM ticket_events WHERE title = $1)', [TAG]); await q('DELETE FROM ticket_events WHERE title = $1', [TAG]); await q("DELETE FROM rate_limits WHERE key LIKE 'rl:support_report:%' OR key LIKE 'rl:verifyresend:%'");
}));
