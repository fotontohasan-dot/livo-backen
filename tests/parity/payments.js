// tests/parity/payments.js
// ডিপোজিটের অনুরোধ, উইথড্র, ডিপোজিট বাতিল ও টুর্নামেন্টে ঢোকা (server-rs/src/payments.rs): Node-এর সাথে টাকা, সারি, বার্তা হুবহু এক কি না,
// আর সীমা, PIN, টার্নওভার বা একসাথে পাঠানো অনুরোধ দিয়ে পাশ কাটানো যায় কি না।
const bcrypt = require('bcryptjs');
const crypto = require('crypto');
const { RUST, NODE, SITE, TAG, CSRF, q, ok, claim, newUser, snapshot, shape, finish } = require('./twins');

const PIN = '482915'; const PIN_HASH = bcrypt.hashSync(PIN, 12);
let n = 0; const trx = () => `T${TAG}${(n++).toString(36)}`.toUpperCase();
const D = '/payment/deposit', W = '/payment/withdraw';
const dep = (over = {}) => ({ method: 'bkash', amount: '500', transaction_id: trx(), account_number: '01712345678', want_bonus: 'yes', want_bonus_choice: 'yes', ...over });
const card = async (u, bank = 'bKash', kind = 'ewallet', number = '01711112222') => (await q("INSERT INTO bank_cards (user_id, bank_name, account_number, holder_name, wallet_kind) VALUES ($1,$2,$3,'x',$4) RETURNING id", [u.id, bank, number, kind])).rows[0].id;
const rich = { coins: '100000.50', withdraw_pin_hash: PIN_HASH, email: null };
async function full(u) {
  const s = await snapshot(u); delete s.session.long;
  s.requests = (await q('SELECT to_jsonb(p) AS r FROM payment_requests p WHERE user_id = $1 ORDER BY id', [u.id])).rows.map(({ r }) => Object.fromEntries(Object.entries(r).filter(([k]) => !['id', 'user_id', 'transaction_id', 'trx_key'].includes(k)).map(([k, v]) => [k, /_at$/.test(k) && v ? 'সময়' : v])));
  s.coin_transactions.forEach((c) => { c.description = c.description.replace(/#\d+/, '#N'); });
  s.pin = (await q('SELECT withdraw_pin_failed_attempts AS f, withdraw_pin_locked_until IS NOT NULL AS l FROM users WHERE id = $1', [u.id])).rows[0];
  s.pinLog = (await q('SELECT action_type, actor_type FROM withdraw_pin_logs WHERE user_id = $1 ORDER BY id', [u.id])).rows;
  s.limits = (await q("SELECT split_part(key, ':', 2) AS k, hits FROM rate_limits WHERE key LIKE $1 AND hits > 0 ORDER BY key", [`rl:%:u:${u.id}`])).rows;
  s.seats = (await q('SELECT points::text, entry_fee_paid::text FROM tournament_participants WHERE user_id = $1', [u.id])).rows;
  return s;
}
async function same(label, path, make, { byRust = true, user = {}, setup = async () => {}, sess, times = 1 } = {}) {
  const [a, b] = [await newUser(user, sess), await newUser(user, sess)]; const [ia, ib] = [await setup(a), await setup(b)]; let last;
  for (let i = 0; i < times; i++) {
    const p = (x) => (typeof path === 'function' ? path(x) : path);
    const [ra, rb] = [await claim(RUST, a, p(ia), make(ia)), await claim(NODE, b, p(ib), make(ib))]; await new Promise((r) => setTimeout(r, 150)); const fast = byRust === true || byRust === i;
    ok(ra.rust === fast, `${label} #${i}: উত্তর দিয়েছে ${ra.rust ? 'Rust' : 'Node'} ${ra.status} ${ra.headers.location}`);
    ok(ra.status === rb.status && ra.headers.location === rb.headers.location && ra.body === rb.body, `${label} #${i}: ${ra.status} ${ra.headers.location} ≠ ${rb.status} ${rb.headers.location}`);
    if (fast) ok(shape(ra) === shape(rb), `${label} #${i}: হেডার\n  Rust ${shape(ra)}\n  Node ${shape(rb)}`);
    const [sa, sb] = [await full(a), await full(b)]; for (const k of Object.keys(sa)) ok(JSON.stringify(sa[k]) === JSON.stringify(sb[k]), `${label} #${i} ${k}:\n  Rust ${JSON.stringify(sa[k])}\n  Node ${JSON.stringify(sb[k])}`);
    last = { a: sa, b: sb, ra, users: [a, b] }; for (const u of [a, b]) await q("UPDATE user_sessions SET sess = (sess::jsonb - 'flash')::json WHERE sid = $1", [u.sid]);
  }
  return last;
}
const untouched = (label, r, coins) => ok(r.a.users.coins === coins && r.a.coin_transactions.length === 0 && r.a.requests.length === 0, `${label}: টাকা বা অনুরোধ বদলেছে ${r.a.users.coins} ${JSON.stringify(r.a.requests)}`);
const KEYS = ['min_deposit', 'max_deposit', 'min_withdraw', 'max_withdraw_per_request', 'max_withdraw_per_day', 'commission_enforcement_enabled', 'withdraw_commission_percent', 'withdrawal_window_mode', 'withdrawal_window_start', 'withdrawal_window_end', 'withdrawal_window_timezone', 'post_reset_hold_hours', 'kyc_required_for_withdrawal'];
let saved; const set = async (v) => { for (const [k, x] of Object.entries(v)) { await q('DELETE FROM site_settings WHERE key = $1', [k]); if (x !== null) await q('INSERT INTO site_settings (key, value) VALUES ($1,$2)', [k, x]); } };
const restore = async () => { await q('DELETE FROM site_settings WHERE key = ANY($1)', [KEYS]); for (const r of saved) await q('INSERT INTO site_settings (key, value) VALUES ($1,$2)', [r.key, r.value]); };

(async () => {
  saved = (await q('SELECT key, value FROM site_settings WHERE key = ANY($1)', [KEYS])).rows; await set({ withdrawal_window_mode: 'open' });

  // ---- ডিপোজিট ----
  const one = await same('ডিপোজিট', D, () => dep()); ok(one.a.requests.length === 1 && one.a.requests[0].status === 'pending' && one.a.requests[0].want_bonus === true && one.a.users.coins === '100.10', `ডিপোজিট: ${JSON.stringify(one.a.requests)}`);
  for (const [label, over] of [['নগদ +88', { method: 'nagad', account_number: '+880 1812-345678' }], ['রকেট ১২ অঙ্ক', { method: 'rocket', account_number: '017123456789' }], ['ব্যাংক', { method: 'bank', account_number: 'DBBL 123.45/6' }], ['ক্রিপ্টো', { method: 'crypto', account_number: 'TXabc123' }], ['বোনাস ছাড়া', { want_bonus: 'no' }], ['.00', { amount: '500.00' }], ['ফাঁকা জায়গা', { amount: ' 700 ' }], ['সর্বনিম্ন', { amount: '100' }], ['চ্যানেল নেই', { channel_id: '999999' }]]) await same(label, D, () => dep(over));
  await same('ইংরেজি', D, () => dep(), { sess: { lang: 'en' } }); await same('দিনের সীমার ভেতর', D, () => dep({ amount: '300' }), { user: { daily_deposit_limit: 700 }, times: 2 });
  const lim = await newUser({ daily_deposit_limit: 700 }); const seq = []; for (let i = 0; i < 3; i++) seq.push((await claim(RUST, lim, D, dep({ amount: '300' }))).headers.location); ok(seq.join() === '/payment/history,/payment/history,/payment/deposit', `দিনের সীমা: ${seq}`);
  for (const [label, over] of [['ভুল মেথড', { method: 'paypal' }], ['কম', { amount: '99' }], ['বেশি', { amount: '500001' }], ['ভগ্নাংশ', { amount: '500.50' }], ['ঋণাত্মক', { amount: '-500' }], ['1e3', { amount: '1e3' }], ['ছোট TrxID', { transaction_id: 'ab' }], ['TrxID-তে ফাঁকা', { transaction_id: 'AB CD EF' }], ['ভুল নাম্বার', { account_number: '12345' }], ['নাম্বার নেই', { account_number: '' }]]) untouched(label, await same(label, D, () => dep(over), { byRust: false }), '100.10');
  const many = await same('৩টার বেশি অপেক্ষমাণ', D, () => dep(), { times: 3 }); const four = await claim(RUST, many.users[0], D, dep()); ok(!four.rust && four.headers.location === D, `চতুর্থ অপেক্ষমাণ: ${four.headers.location}`);
  const t1 = trx(); const [x, y] = [await newUser(), await newUser()]; await claim(RUST, x, D, dep({ transaction_id: t1 })); const dup = await claim(RUST, y, D, dep({ transaction_id: t1.toLowerCase() })); ok(!dup.rust && dup.headers.location === D && (await full(y)).requests.length === 0, `অন্যের TrxID: ${dup.headers.location}`);
  const t2 = trx(); const crowd = await Promise.all(Array.from({ length: 10 }, async (_, i) => claim(i % 2 ? NODE : RUST, await newUser(), D, dep({ transaction_id: t2 })))); ok(crowd.filter((r) => r.headers.location === '/payment/history').length === 1 && (await q('SELECT COUNT(*)::int AS n FROM payment_requests WHERE trx_key = $1', [t2])).rows[0].n === 1, 'একসাথে একই TrxID একাধিকবার বসেছে');
  const me = await newUser(); await Promise.all(Array.from({ length: 10 }, (_, i) => claim(i % 2 ? NODE : RUST, me, D, dep()))); ok((await full(me)).requests.length === 3, `একসাথে ১০টা: ${(await full(me)).requests.length}টা অপেক্ষমাণ`);
  const t3 = trx(); const z = await newUser(); const tries = []; for (let i = 0; i < 4; i++) { tries.push((await claim(RUST, z, D, dep({ transaction_id: t3 }))).headers.location); await q("UPDATE payment_requests SET status = 'cancelled' WHERE user_id = $1", [z.id]); } ok(tries.join() === '/payment/history,/payment/history,/payment/history,/payment/deposit', `একই TrxID ৩ বার: ${tries}`);

  // ---- SMS আগেই এসে থাকলে Rust-এর উত্তরেও অনুমোদনের বার্তা (আসল মিলানো Node-এর টেস্টে) ----
  // ---- বাতিল ----
  const pend = (over = {}) => async (u) => (await q("INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, account_number, status, gateway) VALUES ($1,$2,'bkash',500,$3,'01712345678',$4,$5) RETURNING id", [u.id, over.type || 'deposit', trx(), over.status || 'pending', over.gateway || null])).rows[0].id;
  await same('বাতিল', (id) => `${D}/${id}/cancel`, () => ({}), { setup: pend() });
  for (const [label, over] of [['অনুমোদিতটা বাতিল', { status: 'approved' }], ['উইথড্র বাতিল', { type: 'withdraw' }], ['গেটওয়েরটা বাতিল', { gateway: 'sslcommerz' }]]) { const r = await same(label, (id) => `${D}/${id}/cancel`, () => ({}), { setup: pend(over), byRust: false }); ok(r.a.requests[0].status === (over.status || 'pending'), `${label}: ${r.a.requests[0].status}`); }
  const theirs = await pend()(await newUser()); const r1 = await claim(RUST, await newUser(), `${D}/${theirs}/cancel`); ok(!r1.rust && (await q('SELECT status FROM payment_requests WHERE id = $1', [theirs])).rows[0].status === 'pending', 'অন্যের ডিপোজিট বাতিল হয়েছে');

  // ---- উইথড্র ----
  const wd = (over = {}) => (id) => ({ wallet_id: String(id), amount: '1000', withdraw_pin: PIN, ...over }); const w = { user: rich, setup: card };
  const w1 = await same('উইথড্র', W, wd(), w); ok(w1.a.users.coins === '99000.50' && w1.a.requests[0].status === 'pending' && w1.a.requests[0].method === 'bkash' && w1.a.requests[0].account_number === '01711112222' && w1.a.session.coins === '99000.50' && w1.a.coin_transactions.length === 1, `উইথড্র: ${JSON.stringify([w1.a.users, w1.a.requests, w1.a.session])}`);
  for (const [label, bank, kind] of [['নগদে', 'My Nagad', 'ewallet'], ['ব্যাংকে', 'DBBL', 'ewallet'], ['ক্রিপ্টোতে', 'USDT TRC20', 'crypto']]) await same(label, W, wd(), { ...w, setup: (u) => card(u, bank, kind) });
  await same('যাচাই করা ইমেইল', W, wd(), { ...w, user: { ...rich, email: null } }); await same('পরপর দুটো', W, wd({ amount: '50000' }), { ...w, times: 2 });
  await set({ commission_enforcement_enabled: 'true', withdraw_commission_percent: '1.5' }); const fee = await same('কমিশনসহ', W, wd({ amount: '333' }), w); ok(Number(fee.a.requests[0].fee_amount) === 4.99, `কমিশন: ${fee.a.requests[0].fee_amount}`); await set({ commission_enforcement_enabled: null });
  const bad = async (label, over, opt = {}) => { const r = await same(label, W, wd(over), { ...w, byRust: false, ...opt }); ok(r.a.users.coins === ((opt.user && opt.user.coins) || rich.coins) && r.a.requests.length === 0, `${label}: টাকা কেটেছে ${r.a.users.coins}`); return r; };
  const wrong = await bad('ভুল PIN', { withdraw_pin: '111222' }); ok(wrong.a.pin.f === 1, `ভুল PIN গোনা: ${wrong.a.pin.f}`); await bad('PIN নেই', { withdraw_pin: '' }); await bad('PIN সেট নেই', {}, { user: { ...rich, withdraw_pin_hash: null } }); await bad('PIN লক', {}, { user: { ...rich, withdraw_pin_locked_until: new Date(Date.now() + 6e5) } });
  await bad('কম', { amount: '199' }); await bad('একবারের সীমা', { amount: '50001' }); await bad('ব্যালেন্সের বেশি', { amount: '600' }, { user: { ...rich, coins: '599.99' } }); await bad('অন্যের কার্ড', { wallet_id: String(await card(await newUser())) }); await bad('কার্ড নেই', { wallet_id: '999999999' }); await bad('ভুল কার্ড', { wallet_id: 'x' });
  await bad('ইমেইল যাচাই নেই', {}, { setup: async (u) => { await q('UPDATE users SET email = $2, email_verified = false WHERE id = $1', [u.id, `${TAG}${u.id}@x.com`]); return card(u); } });
  await bad('টার্নওভার বাকি', {}, { setup: async (u) => { await q("INSERT INTO deposit_turnovers (user_id, deposit_amount, multiplier, required) VALUES ($1, 500, 2, 1000)", [u.id]); return card(u); } });
  await same('টার্নওভার শেষ', W, wd(), { ...w, setup: async (u) => { await q("INSERT INTO deposit_turnovers (user_id, deposit_amount, multiplier, required, status) VALUES ($1, 500, 2, 1000, 'completed')", [u.id]); return card(u); } });
  const day = await same('দিনের সীমা', W, wd(), { ...w, byRust: false, setup: async (u) => { await q("INSERT INTO payment_requests (user_id, type, method, amount, status) VALUES ($1,'withdraw','bkash',99500,'approved')", [u.id]); return card(u); } }); ok(day.a.users.coins === rich.coins && day.a.requests.length === 1, `দিনের সীমা: ${day.a.users.coins}`);
  const now = (await q("SELECT EXTRACT(HOUR FROM NOW() AT TIME ZONE 'Asia/Dhaka')::int AS h")).rows[0].h; const hh = (x) => `${String((x + 24) % 24).padStart(2, '0')}:00`;
  await set({ withdrawal_window_mode: 'auto', withdrawal_window_start: hh(now - 1), withdrawal_window_end: hh(now + 2) }); await bad('বন্ধ সময়', {}); await set({ withdrawal_window_start: hh(now + 2), withdrawal_window_end: hh(now - 1) }); await same('খোলা সময়', W, wd(), w); await set({ withdrawal_window_mode: 'closed' }); await bad('পুরো বন্ধ', {}); await set({ withdrawal_window_mode: 'open' });
  await set({ kyc_required_for_withdrawal: '1' }); await bad('KYC নেই', {}); await set({ kyc_required_for_withdrawal: '0', post_reset_hold_hours: '24' }); await bad('রিসেটের পরের অপেক্ষা', {}, { user: { ...rich, password_reset_at: new Date() } }); await set({ post_reset_hold_hours: '0', max_withdraw_per_day: null }); await bad('সীমা বসানো নেই', {}); await restore(); await set({ withdrawal_window_mode: 'open' });
  const p = await newUser({ ...rich, coins: '2500' }); const pc = await card(p); const all = await Promise.all(Array.from({ length: 10 }, (_, i) => claim(i % 2 ? NODE : RUST, p, W, wd()(pc)))); const sp = await full(p); ok(all.filter((r) => r.headers.location === '/payment/history').length === 2 && sp.users.coins === '500.00' && sp.requests.length === 2, `একসাথে ১০ উইথড্র: ${sp.users.coins} ${sp.requests.length}`);
  const g = await newUser(rich); const gc = await card(g); await Promise.all(Array.from({ length: 15 }, (_, i) => claim(RUST, g, W, wd({ withdraw_pin: `30${1000 + i}` })(gc)))); const lock = await claim(RUST, g, W, wd()(gc)); ok(lock.headers.location !== '/payment/history' && (await full(g)).users.coins === rich.coins, `১৫ ভুল PIN-এর পর ঠিক PIN: ${lock.status} ${lock.headers.location}`);
  const c = await newUser(rich); const cc = await card(c); const forged = await claim(RUST, c, W, { ...wd()(cc), _csrf: 'cd'.repeat(24) }); ok(!forged.rust && forged.status === 403 && (await full(c)).users.coins === rich.coins, `ভুল টোকেনে উইথড্র: ${forged.status}`);
  const l = await newUser(rich); const lc = await card(l); const codes = []; for (let i = 0; i < 16; i++) codes.push((await claim(RUST, l, W, wd({ amount: '200' })(lc))).status); ok(codes.slice(0, 15).every((s) => s === 302) && codes[15] === 429, `১৫ মিনিটে ১৫: ${codes}`);

  // ---- টুর্নামেন্ট ----
  const tour = async (over = {}) => { const t = { name: `${TAG} কাপ`, entry_fee: 50, max_participants: 10, status: 'upcoming', ...over }; const k = Object.keys(t); return (await q(`INSERT INTO tournaments (${k.join(', ')}) VALUES (${k.map((cl, i) => (/_date$/.test(cl) ? `NOW() + $${i + 1}::interval` : `$${i + 1}`)).join(', ')}) RETURNING id`, Object.values(t))).rows[0].id; };
  const J = async (label, over, opt = {}) => { const id = await tour(over); return same(label, `/tournaments/${id}/join`, () => ({}), { user: { coins: '1000' }, ...opt }); };
  const j = await J('টুর্নামেন্ট', { start_date: '1 day', end_date: '2 days' }); ok(j.a.users.coins === '950.00' && j.a.seats[0].entry_fee_paid === '50.00' && j.a.session.coins === '950.00', `টুর্নামেন্ট: ${JSON.stringify([j.a.users, j.a.seats])}`); await J('ফ্রি টুর্নামেন্ট', { entry_fee: 0, max_participants: 0 }); await J('ফি NULL', { entry_fee: null, max_participants: null });
  for (const [label, over, opt] of [['শেষ', { status: 'completed' }], ['বাতিল হওয়া', { status: 'cancelled' }], ['শুরু হয়ে গেছে', { start_date: '-1 minute' }], ['সময় শেষ', { end_date: '-1 minute' }], ['টাকা কম', {}, { user: { coins: '49.99' } }]]) { const r = await J(label, over, { byRust: false, ...opt }); ok(r.a.seats.length === 0 && r.a.coin_transactions.length === 0, `${label}: ঢুকেছে`); }
  await J('দুবার', {}, { times: 2, byRust: 0 }); const small = await tour({ max_participants: 3 }); const us = await Promise.all(Array.from({ length: 10 }, () => newUser({ coins: '1000' }))); await Promise.all(us.map((u, i) => claim(i % 2 ? NODE : RUST, u, `/tournaments/${small}/join`))); const seats = (await q('SELECT COUNT(*)::int AS n FROM tournament_participants WHERE tournament_id = $1', [small])).rows[0].n; const paid = (await q("SELECT COUNT(*)::int AS n FROM coin_transactions WHERE user_id = ANY($1) AND type = 'tournament_entry'", [us.map((u) => u.id)])).rows[0].n; ok(seats === 3 && paid === 3, `৩ জনের টুর্নামেন্টে ${seats} জন, টাকা কেটেছে ${paid} জনের`);
})().then(() => null, (e) => e).then(finish('ডিপোজিট ও উইথড্র', async () => {
  if (saved) await restore(); await q('DELETE FROM tournaments WHERE name LIKE $1', [`${TAG}%`]); await q("DELETE FROM notifications WHERE message LIKE $1", [`${TAG}%`]); await q("DELETE FROM rate_limits WHERE key LIKE 'rl:financial:%' OR key LIKE 'rl:payment:%'");
}));
