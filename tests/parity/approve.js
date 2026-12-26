// tests/parity/approve.js
// ডিপোজিট ও উইথড্র অনুমোদন/বাতিল: একই অনুরোধের দুই ইউজার, একজনেরটা Rust-এ (server-rs/src/approve.rs) আর একজনেরটা Node-এ।
const { RUST, NODE, SITE, TAG, CSRF, q, ok, send, newUser, snapshot, shape, finish } = require('./twins');
const { newAdmin, session } = require('./admins');

let seed = 20261228; const rnd = (n) => { seed = (Math.imul(seed, 1103515245) + 12345) >>> 0; return Math.floor((seed / 2 ** 32) * n); };
const pick = (a) => a[rnd(a.length)]; const J = JSON.stringify; const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const page = { type: 'application/x-www-form-urlencoded', headers: { origin: SITE.origin, accept: 'text/html,application/xhtml+xml' } }; const api = { type: 'application/json', headers: { origin: SITE.origin, accept: 'application/json', 'x-csrf-token': CSRF } };
const post = (base, admin, path, body = {}, opt = api) => send(base, 'POST', path, { cookie: admin.cookie, body: opt === page ? new URLSearchParams({ _csrf: CSRF, ...body }).toString() : J(body), ...opt });
const hash = (s) => s.replace(/#\d+/g, '#');
let k = 0;
async function request(u, r) {
  const trx = r.trx ? `${TAG}${k++}`.toUpperCase() : null;
  const id = (await q("INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, account_number, status, want_bonus, created_at, updated_at) VALUES ($1,$2,$3,$4,$5,'01712345678',$6,$7,NOW() - INTERVAL '1 hour', NOW() - INTERVAL '1 hour') RETURNING id", [u.id, r.type, r.method, r.amount, trx, r.status || 'pending', r.bonus])).rows[0].id;
  return { id, trx };
}
async function state(u) {
  const s = await snapshot(u); for (const t of ['coin_transactions', 'notifications', 'deposit_turnovers', 'free_bets']) s[t] = s[t].map((r) => ({ ...r, deposit_id: r.deposit_id ? 1 : null, ...(r.description ? { description: hash(r.description) } : {}) }));
  s.requests = (await q('SELECT type, method, amount, status, fee_amount, updated_at > NOW() - INTERVAL \'5 minutes\' AS touched FROM payment_requests WHERE user_id = $1 ORDER BY id', [u.id])).rows;
  s.total = (await q('SELECT total_deposited::text FROM users WHERE id = $1', [u.id])).rows[0]; delete s.session; return s;
}
const same = (label, a, b) => { for (const x of Object.keys(a)) ok(J(a[x]) === J(b[x]), `${label} ${x}:\n  Rust ${J(a[x])}\n  Node ${J(b[x])}`); };

(async () => {
  const [ra, na] = [await newAdmin(), await newAdmin()];
  const set = async (key, v) => (v === null ? q('DELETE FROM site_settings WHERE key = $1', [key]) : q('INSERT INTO site_settings (key, value) VALUES ($1,$2) ON CONFLICT (key) DO UPDATE SET value = $2', [key, v]));
  const old = Object.fromEntries((await q("SELECT key, value FROM site_settings WHERE key IN ('commission_enforcement_enabled','deposit_commission_percent')")).rows.map((r) => [r.key, r.value]));
  const reopen = async () => { for (const z of [ra, na]) await q("UPDATE user_sessions SET sess = jsonb_set(sess::jsonb, '{flash}', '{}')::json WHERE sid = $1", [z.sid]); };
  try {
    for (let i = 0; i < 60; i++) {
      if (i === 30) { await set('commission_enforcement_enabled', 'true'); await set('deposit_commission_percent', '2.5'); await wait(31000); }
      const pair = [await newUser(), await newUser()]; const before = Array.from({ length: rnd(3) }, () => ({ type: 'deposit', method: 'bkash', amount: '300', status: pick(['approved', 'reversed', 'rejected']), bonus: false }));
      const r = { type: pick(['deposit', 'deposit', 'deposit', 'withdraw']), method: pick(['bkash', 'nagad', 'bank', 'crypto']), amount: pick(['100', '500', '999.99', '1000', '1500', '20000', '49999.50']), bonus: rnd(2) === 1, trx: rnd(3) > 0 };
      const ids = []; const yes = rnd(4) > 0;
      for (const u of pair) {
        for (const b of before) { const p = await request(u, b); if (b.status === 'reversed' && i % 2) await q("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,50,'deposit_bonus',$2)", [u.id, `ডিপোজিট বোনাস (#${p.id})`]); }
        if (i % 7 === 0) await q("INSERT INTO free_bets (user_id, amount, reason, status) VALUES ($1,50,'first_deposit','used')", [u.id]);
        ids.push((await request(u, r)).id);
      }
      const opt = i % 2 ? page : api; const path = (id) => `/payment/admin/${yes ? 'approve' : 'reject'}/${id}`; const body = yes ? {} : { reason: pick(['', 'ভুল নাম্বার']) };
      const [x, y] = [await post(RUST, ra, path(ids[0]), body, opt), await post(NODE, na, path(ids[1]), body, opt)];
      ok(x.rust, `${i}: উত্তর দিয়েছে Node`); ok(x.status === y.status && x.body === y.body && x.headers.location === y.headers.location, `${i}: ${x.status} ${x.body} ≠ ${y.status} ${y.body}`); ok(shape(x) === shape(y), `${i}: হেডার\n  ${shape(x)}\n  ${shape(y)}`);
      ok(await session(ra) === await session(na), `${i} সেশন:\n  ${await session(ra)}\n  ${await session(na)}`); await reopen();
      const [s, t] = [await state(pair[0]), await state(pair[1])]; same(`${i} ${J(r)}`, s, t);
      const again = await post(RUST, ra, path(ids[0]), body, api); ok(!again.rust && J(await state(pair[0])) === J(s), `${i}: দ্বিতীয়বার হয়েছে`);
    }
    // ---- একসাথে অনেক ----
    for (const yes of [true, false]) {
      const sides = [[], []]; const users = [[], []];
      for (let i = 0; i < 7; i++) { const r = { type: pick(['deposit', 'withdraw']), method: 'bkash', amount: pick(['500', '1500']), bonus: rnd(2) === 1, trx: true, status: i === 2 ? 'approved' : 'pending' }; for (const s of [0, 1]) { const u = await newUser(); users[s].push(u); sides[s].push((await request(u, r)).id); } }
      const path = `/payment/admin/payments/bulk-${yes ? 'approve' : 'reject'}`; const [x, y] = [await post(RUST, ra, path, { ids: [...sides[0], 2147483000], reason: 'একসাথে' }), await post(NODE, na, path, { ids: [...sides[1], 2147483000], reason: 'একসাথে' })];
      const mask = (r, ids) => ids.reduce((b, id, n) => b.replace(`"id":${id},`, `"id":"${n}",`), r.body); ok(x.rust && x.status === y.status && mask(x, sides[0]) === mask(y, sides[1]), `একসাথে ${yes}: ${x.body} ≠ ${y.body}`); ok(shape(x) === shape(y), `একসাথে হেডার\n  ${shape(x)}\n  ${shape(y)}`);
      for (let i = 0; i < 7; i++) same(`একসাথে ${yes} ${i}`, await state(users[0][i]), await state(users[1][i]));
    }
  } finally { for (const key of ['commission_enforcement_enabled', 'deposit_commission_percent']) await set(key, old[key] === undefined ? null : old[key]); }
  await wait(4000);
  const logs = async (id) => J([(await q("SELECT action_type, regexp_replace(details, '\\(আইডি.*', '') AS d, ip_address FROM admin_logs WHERE admin_id = $1 AND action_type LIKE 'BULK%' ORDER BY id", [id])).rows, (await q("SELECT action, category, status, risk_level, details - 'requestId' - 'userId' AS d, ip_address, browser FROM audit_logs WHERE actor_id = $1 ORDER BY (details->>'requestId')::int", [id])).rows]);
  ok(await logs(ra.id) === await logs(na.id), `খাতা:\n  ${(await logs(ra.id)).slice(0, 700)}\n  ${(await logs(na.id)).slice(0, 700)}`); ok((await logs(ra.id)).includes('PAYMENT_APPROVED'), 'খাতা খালি');

  // ---- একসাথে দশবার চাপলেও একবারই ----
  const u = await newUser(); const { id } = await request(u, { type: 'deposit', method: 'bkash', amount: '500', bonus: false }); await Promise.all(Array.from({ length: 10 }, () => post(RUST, ra, `/payment/admin/approve/${id}`)));
  const s = await state(u); ok(s.coin_transactions.length === 1 && s.users.coins === '600.10' && s.deposit_turnovers.length === 1, `একসাথে দশবার: ${J(s.coin_transactions)} ${s.users.coins}`);

  // ---- মেলা SMS ব্যবহৃত হয়ে যায় (সীমিত ডাটাবেস ইউজারে এই টেবিল আলাদা করে খুলতে হয়) ----
  const phone = (await q("INSERT INTO sms_devices (device_uid, name) VALUES (gen_random_uuid(), $1) RETURNING id", [TAG])).rows[0].id;
  for (const [base, admin] of [[RUST, ra], [NODE, na]]) {
    const w = await newUser(); const { id: dep, trx } = await request(w, { type: 'deposit', method: 'bkash', amount: '500', bonus: false, trx: true });
    await q("INSERT INTO sms_records (device_id, event_id, provider, sender, kind, trx_key, amount, phone_time, source) VALUES ($1,$2,'bkash','bKash','in',$3,500,NOW(),'live')", [phone, trx, trx]); await post(base, admin, `/payment/admin/approve/${dep}`);
    const r = (await q('SELECT status, matched_request_id AS req, matched_user_id AS who FROM sms_records WHERE device_id = $1 AND trx_key = $2', [phone, trx])).rows[0]; ok(J(r) === J({ status: 'used', req: dep, who: w.id }), `SMS ${base.port}: ${J(r)}`);
  }
  await q('DELETE FROM sms_records WHERE device_id = $1', [phone]); await q('DELETE FROM sms_devices WHERE id = $1', [phone]);

  // ---- Rust সরে দাঁড়ায়, টাকা নড়ে না ----
  const v = await newUser(); const p = (await request(v, { type: 'deposit', method: 'bkash', amount: '500', bonus: false })).id;
  const none = async (label, admin, path = `/payment/admin/approve/${p}`, body = {}, opt = api) => { const r = await post(RUST, admin, path, body, opt); ok(!r.rust, `${label}: Rust করেছে (${r.status} ${r.body.slice(0, 80)})`); ok((await q('SELECT coins::text FROM users WHERE id = $1', [v.id])).rows[0].coins === '100.10', `${label}: টাকা নড়েছে`); };
  await q("INSERT INTO roles (key, name, permissions) VALUES ($1,$1,'{\"payments_view\":true}')", [`${TAG}r`]).catch((e) => ok(false, `roles: ${e.message}`));
  await none('অনুমতি নেই', await newAdmin({ role_key: `${TAG}r` })); await none('ভূমিকা নেই', await newAdmin({ role_key: null })); await none('২য় ধাপ নেই', await newAdmin({}, { adminStepUp: null })); await none('ব্যান', await newAdmin({ is_banned: true }));
  await none('ইউজার', await newUser()); await none('লগইন ছাড়া', { cookie: '' }); await none('টোকেন ভুল', await newAdmin({}, { csrfSecret: 'ee'.repeat(24) })); await none('খালি তালিকা', await newAdmin(), '/payment/admin/payments/bulk-approve', { ids: [] }); await none('ভুল id', await newAdmin(), '/payment/admin/payments/bulk-approve', { ids: ['x'] });
  await none('বাইরের সাইট', await newAdmin(), undefined, {}, { ...api, headers: { ...api.headers, origin: 'https://evil.example' } });
})().then(() => undefined, (e) => e).then(finish('অনুমোদন', async () => { await q('DELETE FROM roles WHERE key = $1', [`${TAG}r`]); }));
