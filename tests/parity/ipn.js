// tests/parity/ipn.js
// SSLCommerz-এর IPN: একই পেমেন্টের দুই ইউজার, একজনেরটা Rust-এ (server-rs/src/gateway.rs) আর একজনেরটা Node-এ। গেটওয়ে নকল, SSLCZ_FAKE_PORT-এ।
const http = require('http'); const { RUST, NODE, TAG, q, ok, send, newUser, snapshot, shape, finish } = require('./twins');
const J = JSON.stringify; const wait = (ms) => new Promise((r) => setTimeout(r, ms)); let k = 0; const answers = new Map(); const asked = [];
const fake = http.createServer((req, res) => { const u = new URL(req.url, 'http://x'); asked.push(u); const a = answers.get(u.searchParams.get('val_id')); if (!a || a.status >= 400) { res.statusCode = a ? a.status : 500; return res.end('x'); } res.setHeader('content-type', 'application/json'); return res.end(typeof a === 'string' ? a : J(a)); });
const ipn = (base, f, headers = {}) => send(base, 'POST', '/payment/sslcommerz/ipn', { body: new URLSearchParams(f).toString(), type: 'application/x-www-form-urlencoded', headers });
async function request(u, { amount = '500', status = 'pending', bonus = false } = {}) { const tran = `${TAG}T${k++}`; const id = (await q("INSERT INTO payment_requests (user_id, type, method, amount, status, want_bonus, gateway, gateway_tran_id, created_at, updated_at) VALUES ($1,'deposit','sslcommerz',$2,$3,$4,'sslcommerz',$5,NOW() - INTERVAL '1 hour',NOW() - INTERVAL '1 hour') RETURNING id", [u.id, amount, status, bonus, tran])).rows[0].id; return { id, tran }; }
const plain = (s) => s.replace(/#\d+/g, '#').replace(new RegExp(`${TAG}[TV]\\w+`, 'g'), 'X');
async function state(u) { const s = await snapshot(u); delete s.session; for (const r of s.deposit_turnovers) r.deposit_id = 1; s.req = (await q("SELECT amount, status, gateway_val_id, gateway_response, fee_amount, updated_at > NOW() - INTERVAL '5 minutes' AS touched FROM payment_requests WHERE user_id = $1 ORDER BY id", [u.id])).rows; return plain(J(s)); }

(async () => {
  await new Promise((r) => { fake.listen(Number(process.env.SSLCZ_FAKE_PORT), '127.0.0.1', r); });
  const good = (t, amount) => ({ status: 'VALID', tran_id: t, amount, currency_type: 'BDT', store_amount: '487.50', val: 'ক&"' });
  const cases = {
    'সফল': good, 'সফল আগে যাচাই': (t, a) => ({ ...good(t, a), status: 'VALIDATED' }), 'কাছাকাছি টাকা': (t, a) => ({ ...good(t, a), amount: Number(a) + 0.4 }), 'কম টাকা': (t, a) => ({ ...good(t, a), amount: '10.00' }), 'টাকা নেই': (t, a) => ({ ...good(t, a), amount: undefined, currency_amount: a }), 'টাকা খালি': (t, a) => ({ ...good(t, a), amount: '' }),
    'অন্য লেনদেন': (t, a) => good('other', a), 'লেনদেন নেই': (t, a) => ({ ...good(t, a), tran_id: undefined }), 'অন্য মুদ্রা': (t, a) => ({ ...good(t, a), currency_type: 'USD' }), 'মুদ্রা নেই': (t, a) => ({ ...good(t, a), currency_type: undefined }), 'ছোট হাতের valid': (t, a) => ({ ...good(t, a), status: 'valid' }),
    'ব্যর্থ': (t) => ({ status: 'FAILED', tran_id: t }), 'বাতিল': (t) => ({ status: 'cancelled', tran_id: t }), 'মেয়াদ শেষ': (t) => ({ status: 'EXPIRED', tran_id: t }), 'ব্যর্থ, অন্যটার': () => ({ status: 'FAILED', tran_id: 'other' }), 'অবৈধ': () => ({ status: 'INVALID_TRANSACTION' })
  };
  for (const [label, make] of Object.entries(cases)) for (const [amount, bonus] of [['500', true], ['1500', false], ['99.50', true]]) {
    const sides = []; for (const base of [RUST, NODE]) { const u = await newUser(); const r = await request(u, { amount, bonus }); const val = `${TAG}V${k++}`; answers.set(val, make(r.tran, amount)); sides.push({ base, u, f: { tran_id: r.tran, val_id: val, amount: '9999', status: 'VALID' } }); }
    const [a, b] = await Promise.all(sides.map((s) => ipn(s.base, s.f))); const name = `${label} ${amount} ${bonus}`;
    ok(a.rust, `${name}: উত্তর দিয়েছে Node`); ok(a.status === b.status && a.body === b.body && shape(a) === shape(b), `${name}: ${a.status} ${a.body} ≠ ${b.status} ${b.body}\n  ${shape(a)}\n  ${shape(b)}`);
    const [x, y] = [await state(sides[0].u), await state(sides[1].u)]; ok(x === y, `${name}:\n  Rust ${x}\n  Node ${y}`);
    const before = asked.length; const again = await ipn(RUST, sides[0].f); const s = await state(sides[0].u); ok(again.status === 200 && s === x, `${name}: দ্বিতীয়বার`); if (x.includes('"status":"approved"') || x.includes('"status":"rejected"')) ok(asked.length === before, `${name}: মেটানো পেমেন্ট আবার যাচাই`);
  }
  ok(asked.every((u) => u.pathname === '/validator/api/validationserverAPI.php' && u.searchParams.get('store_id') === process.env.SSLCZ_STORE_ID && u.searchParams.get('store_passwd') === process.env.SSLCZ_STORE_PASSWD), 'গেটওয়ের কাছে ভুল প্রশ্ন');
  const [a, b] = [await ipn(RUST, { tran_id: 'nope', val_id: 'x' }), await ipn(NODE, { tran_id: 'nope', val_id: 'x' })]; ok(a.rust && a.status === b.status && a.body === b.body, `অচেনা: ${a.status} ${b.status}`);
  // ---- গেটওয়ে অচল: ৫০০, টাকা নড়ে না, পরে ঠিক হলে জমা হয় ----
  const u = await newUser(); const r = await request(u); const val = `${TAG}V${k++}`; answers.set(val, { status: 503 }); const f = { tran_id: r.tran, val_id: val }; const down = await ipn(RUST, f); ok(down.status === 500 && (await state(u)).includes('"coins":"100.10"'), `গেটওয়ে অচল: ${down.status}`);
  // ---- একসাথে ১২ বার, দুই দরজাতেই: একবারই জমা ----
  answers.set(val, good(r.tran, '500')); await Promise.all(Array.from({ length: 12 }, (_, i) => ipn(i % 2 ? RUST : NODE, f))); const s = await snapshot(u); ok(s.users.coins === '600.10' && s.coin_transactions.length === 1, `একসাথে: ${s.users.coins} ${J(s.coin_transactions)}`);
  // ---- রেফারেল: Node খবর পায় ----
  for (const base of [RUST, NODE]) { const [boss, kid] = [await newUser(), await newUser()]; await q('UPDATE users SET referred_by_id = $1 WHERE id = $2', [boss.id, kid.id]); await q("INSERT INTO referrals (referrer_id, referred_id) VALUES ($1,$2)", [boss.id, kid.id]).catch((e) => ok(false, e.message)); const d = await request(kid, { amount: '5000' }); const v = `${TAG}V${k++}`; answers.set(v, good(d.tran, '5000')); await ipn(base, { tran_id: d.tran, val_id: v }); await wait(1500); base.seen = plain(J([(await q('SELECT to_jsonb(r) - \'id\' - \'referrer_id\' - \'referred_id\' AS r FROM referrals r WHERE referred_id = $1', [kid.id])).rows, (await snapshot(boss)).coin_transactions])).replace(/\d{4}-\d\d-\d\dT[\d:.]+/g, 'সময়'); }
  ok(RUST.seen === NODE.seen, `রেফারেল:\n  ${RUST.seen}\n  ${NODE.seen}`);
})().then(() => undefined, (e) => e).then(async (e) => { await q('DELETE FROM referral_rewards WHERE qualifying_deposit_id IN (SELECT id FROM payment_requests WHERE gateway_tran_id LIKE $1)', [`${TAG}%`]); return e; }).then(finish('IPN', async () => { fake.close(); }));
