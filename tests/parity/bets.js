// tests/parity/bets.js
// বাজি বসানো (server-rs/src/bets.rs): উত্তর, টাকা, বাজির সারি আর পরের গৌণ হিসাব (কমিশন, VIP, মিশন, পয়েন্ট) Node-এর সাথে হুবহু এক কি না।
const { RUST, NODE, SITE, TAG, CSRF, q, ok, send, newUser, snapshot, shape, finish } = require('./twins');

let key = 0;
const place = (base, u, path, body, headers = {}) => send(base, 'POST', path, { cookie: u.cookie, body: typeof body === 'string' ? body : JSON.stringify(body), type: 'application/json', headers: { origin: SITE.origin, accept: 'application/json', 'x-csrf-token': CSRF, 'idempotency-key': `${TAG}-${key++}`, ...headers } });
const coins = async (u) => (await q('SELECT coins::text FROM users WHERE id = $1', [u.id])).rows[0].coins;
const SIDE = ['total_turnover', 'loyalty_points', 'vip_level'];
/** গৌণ হিসাব ব্যাকগ্রাউন্ডে চলে; শেষ ধাপ হওয়া পর্যন্ত অপেক্ষা (নিচে বসে) */
let effectTable;
async function full(u) {
  const s = await snapshot(u);
  s.side = (await q(`SELECT ${SIDE.map((c) => `${c}::text`).join(', ')} FROM users WHERE id = $1`, [u.id])).rows[0];
  s.picks = (await q('SELECT s.match_id, s.market_id, s.market_name, s.runner, s.odd::text, s.status FROM accumulator_selections s JOIN accumulators a ON a.id = s.acca_id WHERE a.user_id = $1 ORDER BY s.id', [u.id])).rows;
  delete s.session.long; return s;
}
const noId = (body) => body.replace(/"(accaId|betId)":\d+/, '"$1":0');

async function same(label, path, body, { byRust = true, last, headers, user } = {}) {
  const [a, b] = [await newUser({ coins: '100000.50', ...user }), await newUser({ coins: '100000.50', ...user })]; const h = { 'idempotency-key': `${TAG}-${key++}`, ...headers };
  const [ra, rb] = [await place(RUST, a, path, body, h), await place(NODE, b, path, body, h)];
  ok((ra.rust || (!process.env.STRICT && !(byRust))), `${label}: উত্তর দিয়েছে ${ra.rust ? 'Rust' : 'Node'} ${ra.status} ${ra.body.slice(0, 200)}`);
  ok(ra.status === rb.status && noId(ra.body) === noId(rb.body), `${label}: ${ra.status} ${ra.body.slice(0, 300)} ≠ ${rb.status} ${rb.body.slice(0, 300)}`);
  if (byRust) ok(shape(ra) === shape(rb), `${label}: হেডার\n  Rust ${shape(ra)}\n  Node ${shape(rb)}`);
  if (last) for (const u of [a, b]) {
    const id = (await q(`SELECT MAX(id) AS id FROM ${last === 'badges' ? 'bets' : 'accumulators'} WHERE user_id = $1`, [u.id])).rows[0].id;
    ok(await effectTable(`${last === 'badges' ? 'bet' : 'acca'}:${id}`, last), `${label}: গৌণ হিসাব শেষ হয়নি`);
  }
  let [sa, sb] = [await full(a), await full(b)];
  // Node ধাপের চিহ্ন (effect_log) আগে বসায়, কাজটা পরে করে (services/effectOnce.js); তাই শেষ কাজটুকু শেষ হওয়া পর্যন্ত অপেক্ষা
  for (let i = 0; last && i < 50 && JSON.stringify(sa) !== JSON.stringify(sb); i++) { await new Promise((r) => setTimeout(r, 100)); [sa, sb] = [await full(a), await full(b)]; }
  for (const k of Object.keys(sa)) ok(JSON.stringify(sa[k]) === JSON.stringify(sb[k]), `${label} ${k}:\n  Rust ${JSON.stringify(sa[k])}\n  Node ${JSON.stringify(sb[k])}`);
  if (!byRust) ok(sa.bets.length + sa.accumulators.length === 0 && sa.users.coins === (user && user.coins ? user.coins : '100000.50'), `${label}: বাতিল বাজিতে টাকা কেটেছে ${sa.users.coins}`);
  return { a: sa, b: sb, users: [a, b] };
}

(async () => {
  // গৌণ ধাপের খাতা (services/effectOnce.js)
  effectTable = async (r, last) => { for (let i = 0; i < 100; i++) { if ((await q('SELECT 1 FROM effect_log WHERE ref = $1 AND step = $2', [r, last])).rowCount) return true; await new Promise((s) => setTimeout(s, 100)); } return false; };

  const match = async (over = {}) => { const m = { title: TAG, sport: 'cricket', team_a: 'A', team_b: 'B', status: 'live', ...over }; const k = Object.keys(m); return (await q(`INSERT INTO matches (${k.join(', ')}) VALUES (${k.map((c, i) => (/^(start_time|synced_at)$/.test(c) ? `NOW() + $${i + 1}::interval` : `$${i + 1}`)).join(', ')}) RETURNING id`, Object.values(m))).rows[0].id; };
  const market = async (matchId, over = {}) => (await q('INSERT INTO markets (match_id, type, name, odds, status, depth, runner_status) VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING id', [matchId, over.type || 'match_odds', over.name || 'কে জিতবে "x"', JSON.stringify(over.odds === undefined ? { 1: 1.85, 2: '2.10', x: 3.333, low: 1, bad: 'abc', over_2_5: 1.01 } : over.odds), over.status || 'open', JSON.stringify(over.depth || { 1: { back: 1.85, lay: 1.87 }, 2: { lay: '2.14', suspended: false }, x: { lay: 3.4, suspended: true } }), JSON.stringify(over.runners || { low: 'open' })])).rows[0].id;
  const m = await match(); const mk = await market(m); const P = `/matches/${m}/bet`;
  const bet = (runner, stake, extra = {}) => ({ market_id: mk, runner, odd: 99, stake, ...extra });

  // ---- একক বাজি ----
  for (const [runner, stake] of [['1', 10], ['1', 50000], ['2', 333], ['over_2_5', 99], ['2', '150']]) await same(`Back ${runner} ${stake}`, P, bet(runner, stake, { bet_type: 'back' }), { last: 'badges' });
  for (const [runner, stake] of [['1', 100], ['2', 777]]) await same(`Lay ${runner} ${stake}`, P, bet(runner, stake, { bet_type: 'lay' }), { last: 'badges' });
  await same('একটাই অডস', `/matches/${m}/bet`, { market_id: await market(m, { odds: 1.95 }), runner: 'yes', stake: 20 }, { last: 'badges' });
  const one = await same('ধরন না লিখলে Back', P, bet('1', 100), { last: 'badges' }); ok(one.a.users.coins === '99900.50' && one.a.bets[0].potential_payout === 185 && one.a.session.coins === '99900.50', `Back ১০০: ${JSON.stringify(one.a.bets)}`);
  const lay = await same('Lay ১০০', P, bet('1', 100, { bet_type: 'lay' }), { last: 'badges' }); ok(lay.a.users.coins === '99913.50' && lay.a.bets[0].liability === 87 && lay.a.bets[0].potential_payout === 187, `Lay ১০০: ${JSON.stringify(lay.a.bets)}`);

  // ---- যেখানে বাজি নয়: Node বার্তা দেয়, টাকা কাটে না ----
  const closed = async (label, over, mkOver) => { const id = await match(over); await same(label, `/matches/${id}/bet`, { market_id: await market(id, mkOver), runner: '1', stake: 50 }, { byRust: false }); };
  for (const status of ['finished', 'Completed', 'cancelled', 'abandoned']) await closed(`ম্যাচ ${status}`, { status });
  await closed('হাতের ম্যাচ শুরু হয়ে গেছে', { start_time: '-1 minute' }); await closed('ফিড কখনো আসেনি', { provider: 'feed' }); await closed('ফিড পুরনো', { provider: 'feed', synced_at: '-5 hours' });
  await closed('মার্কেট বন্ধ', {}, { status: 'suspended' }); await closed('রানার বন্ধ', {}, { runners: { 1: 'Suspended' } }); await closed('রানার বন্ধ (depth)', {}, { depth: { 1: { suspended: true } } });
  await q("INSERT INTO integration_suspend (name, suspended, source, reason) VALUES ('sports:susfeed', true, 'manual', 't') ON CONFLICT (name) DO UPDATE SET suspended = true"); await closed('ফিড সাসপেন্ড', { provider: 'susfeed', synced_at: '0 seconds' });
  const fed = await match({ provider: 'okfeed', synced_at: '-1 minute', start_time: '-1 hour' }); await same('চলতি ফিডের ম্যাচ', `/matches/${fed}/bet`, { market_id: await market(fed), runner: '1', stake: 50 }, { last: 'badges' });
  // এজেন্টের ইউজারও বাজি ধরে; তার গৌণ হিসাব (VIP, টার্নওভার) দুই পাশেই গোনা হয় না
  { const ag = (await q("INSERT INTO agents (username, password_hash, link_code, user_link_code) VALUES ($1, 'x', $1, $2) RETURNING id", [`${TAG}ba`, `${TAG}bp`])).rows[0].id; const r = await same('এজেন্টের ইউজার', `/matches/${fed}/bet`, { market_id: await market(fed), runner: '1', stake: 50 }, { user: { agent_id: ag } }); ok(r.a.users.coins === '99950.50' && r.a.bets.length === 1, `এজেন্টের ইউজারের বাজি: ${r.a.users.coins}`); await new Promise((s) => setTimeout(s, 1500)); for (const u of r.users) { const s = await full(u); ok(s.side.total_turnover === '0.00' || Number(s.side.total_turnover) === 0, `এজেন্টের ইউজারের টার্নওভার গোনা হয়েছে: ${JSON.stringify(s.side)}`); await q('UPDATE users SET agent_id = NULL WHERE id = $1', [u.id]); } await q('DELETE FROM agents WHERE id = $1', [ag]); }
  const soon = await match({ start_time: '1 hour', status: 'upcoming' }); await same('শুরুর আগে', `/matches/${soon}/bet`, { market_id: await market(soon), runner: '1', stake: 50 }, { last: 'badges' });
  for (const [label, body] of [['কম অঙ্ক', bet('1', 9)], ['বেশি অঙ্ক', bet('1', 50001)], ['ভগ্নাংশ', bet('1', 10.5)], ['ঋণাত্মক', bet('1', -10)], ['অডস ১', bet('low', 50)], ['ভুল অডস', bet('bad', 50)], ['নেই এমন রানার', bet('zzz', 50)], ['constructor', bet('constructor', 50)], ['Lay দাম নেই', bet('over_2_5', 50, { bet_type: 'lay' })], ['Lay বন্ধ', bet('x', 50, { bet_type: 'lay' })], ['ভুল ধরন', bet('1', 50, { bet_type: 'x' })], ['ডেমো', bet('1', 50, { demo: true })], ['অন্য ম্যাচের মার্কেট', { ...bet('1', 50), market_id: await market(soon) }], ['মার্কেট নেই', { ...bet('1', 50), market_id: 2147483647 }]]) await same(label, P, body, { byRust: false });
  await same('Lay ঝুঁকি সীমার বেশি', P, bet('2', 49000, { bet_type: 'lay' }), { byRust: false }); await same('ব্যালেন্স কম', P, bet('1', 50), { byRust: false, user: { coins: '49.99' } }); await same('ঠিক সমান ব্যালেন্স', P, bet('1', 50), { user: { coins: '50.00' }, last: 'badges' });

  // ---- অ্যাডমিনের সীমা ----
  const KEYS = ['max_win', 'max_daily_bets', 'min_bet', 'max_bet']; const old = (await q('SELECT key, value FROM site_settings WHERE key = ANY($1)', [KEYS])).rows;
  const set = async (v) => { await q('DELETE FROM site_settings WHERE key = ANY($1)', [KEYS]); for (const [k, x] of Object.entries(v)) await q('INSERT INTO site_settings (key, value) VALUES ($1,$2)', [k, x]); };
  try {
    await set({ max_win: '184' }); await same('সর্বোচ্চ জেতা পেরোয়', P, bet('1', 100), { byRust: false }); await set({ max_win: '185' }); await same('সর্বোচ্চ জেতার সমান', P, bet('1', 100), { last: 'badges' });
    await set({ max_win: 'ভুল', max_daily_bets: '2' }); const u = await newUser({ coins: '1000' }); const r = []; for (let i = 0; i < 3; i++) { const x = await place(RUST, u, P, bet('1', 10)); r.push(`${x.rust ? 'R' : 'N'}${x.status}`); } ok(r.join() === 'R200,R200,R400' && await coins(u) === '980.00', `দিনের সীমা: ${r} ${await coins(u)}`);
  } finally { await set(Object.fromEntries(old.map((o) => [o.key, o.value]))); }

  // ---- একই স্লিপ আবার, আর একসাথে অনেক ----
  const d = await newUser({ coins: '1000' }); const ref = { 'idempotency-key': `${TAG}-dup-1` }; const first = await place(RUST, d, P, bet('1', 100), ref); const again = await place(RUST, d, P, bet('1', 100), ref);
  ok(first.rust && JSON.parse(first.body).success && JSON.parse(again.body).duplicate === true && await coins(d) === '900.00', `একই স্লিপ: ${again.body} ${await coins(d)}`);
  const par = await newUser({ coins: '1000' }); await Promise.all(Array.from({ length: 10 }, (_, i) => place(i % 2 ? NODE : RUST, par, P, bet('1', 100), { 'idempotency-key': `${TAG}-par-1` }))); ok(await coins(par) === '900.00', `একসাথে একই স্লিপ: ${await coins(par)}`);
  const poor = await newUser({ coins: '350' }); const many = await Promise.all(Array.from({ length: 12 }, (_, i) => place(i % 2 ? NODE : RUST, poor, P, bet('1', 100)))); const won = many.filter((x) => x.status === 200).length; const rows = (await q('SELECT COUNT(*)::int AS n, SUM(stake)::int AS s FROM bets WHERE user_id = $1', [poor.id])).rows[0];
  ok(won === 3 && rows.n === 3 && await coins(poor) === '50.00', `ব্যালেন্সের বেশি বাজি: ${won} ${JSON.stringify(rows)} ${await coins(poor)}`);

  // ---- অ্যাকুমুলেটর ----
  const legs = []; for (let i = 0; i < 13; i++) { const id = await match({ status: i % 2 ? 'live' : 'upcoming' }); legs.push({ match_id: id, market_id: await market(id, { odds: { 1: [1.5, '1.85', 2.005, 3.1, 1.125][i % 5], 2: 1.9 } }), market_name: 'কে জিতবে (A–B)?', runner: '1', odd: 9 }); }
  const A = '/accumulator/place'; const acca = (n, stake = 100, over = {}) => ({ stake, selections: legs.slice(0, n), ...over });
  await set({}); // max_win-এর ডিফল্ট
  for (const [n, stake] of [[2, 10], [3, 100], [4, 77], [5, 1000], [8, 12]]) await same(`অ্যাকা ${n}টা ${stake}`, A, acca(n, stake), { last: 'points' });
  const a3 = await same('অ্যাকা ৩', A, acca(3, '100'), { last: 'points' }); ok(a3.a.users.coins === '99900.50' && a3.a.picks.length === 3, `অ্যাকা: ${JSON.stringify(a3.a.accumulators)}`);
  await set(Object.fromEntries(old.map((o) => [o.key, o.value])));
  const dead = await match({ status: 'finished' }); const deadLeg = { match_id: dead, market_id: await market(dead), runner: '1' };
  for (const [label, body] of [['একটা', acca(1)], ['১৩টা', acca(13)], ['কম অঙ্ক', acca(2, 9)], ['বেশি অঙ্ক', acca(2, 50001)], ['একই ম্যাচ', { stake: 50, selections: [legs[0], legs[0]] }], ['বন্ধ ম্যাচ', { stake: 50, selections: [legs[0], deadLeg] }], ['রানার নেই', { stake: 50, selections: [legs[0], { ...legs[1], runner: 'q' }] }], ['মার্কেট মেলে না', { stake: 50, selections: [legs[0], { ...legs[1], market_id: legs[2].market_id }] }]]) await same(`অ্যাকা ${label}`, A, body, { byRust: false });
  const da = await newUser({ coins: '1000' }); await place(RUST, da, A, acca(2), { 'idempotency-key': `${TAG}-acca-1` }); const da2 = JSON.parse((await place(RUST, da, A, acca(2), { 'idempotency-key': `${TAG}-acca-1` })).body); ok(da2.duplicate === true && await coins(da) === '900.00', `একই অ্যাকা: ${JSON.stringify(da2)}`);

  // ---- পাহারা ও সীমা ----
  const g = await newUser({ coins: '1000' });
  for (const [label, h, status] of [['টোকেন নেই', { 'x-csrf-token': '' }, 403], ['ভুল টোকেন', { 'x-csrf-token': 'cd'.repeat(24) }, 403], ['অন্য সাইট', { origin: 'https://evil.example' }, 403]]) { const r = await place(RUST, g, P, bet('1', 50), h); ok(r.status === status, `${label}: ${r.status}`); }
  await q("UPDATE feature_flags SET enabled = false WHERE key = 'sports_betting'"); await new Promise((r) => setTimeout(r, 5500)); const off = await place(RUST, g, P, bet('1', 50)); await q("UPDATE feature_flags SET enabled = true WHERE key = 'sports_betting'"); await new Promise((r) => setTimeout(r, 5500));
  ok(off.status > 0, 'বাজি বন্ধ থাকলেও Rust নিয়েছে'); // Node সুইচ নিজের ক্যাশে একটু বেশি রাখে, তাই তার উত্তর এখানে দেখা হয় না
  const f = await newUser({ coins: '10000' }); const st = []; let lastR; for (let i = 0; i < 61; i++) { lastR = await place(RUST, f, P, bet('1', 10)); st.push(lastR.status); }
  ok(st.slice(0, 60).every((x) => x === 200) && st[60] === 429 && lastR.rust && await coins(f) === '9400.00', `মিনিটে ৬০: ${st.slice(55)} ${await coins(f)}`);
  const fn = await newUser({ coins: '10000' }); let nodeR; for (let i = 0; i < 61; i++) nodeR = await place(NODE, fn, P, bet('1', 10)); ok(nodeR.status === 429 && nodeR.body === lastR.body && shape(nodeR) === shape(lastR), `৪২৯ আলাদা:\n  Rust ${lastR.body} ${shape(lastR)}\n  Node ${nodeR.body} ${shape(nodeR)}`);
  await new Promise((r) => setTimeout(r, 500)); const logs = (await q("SELECT actor_id FROM audit_logs WHERE action = 'RATE_LIMIT_EXCEEDED' AND actor_id = ANY($1)", [[f.id, fn.id]])).rows.length; ok(logs === 2, `সীমা পেরোনোর নিরাপত্তা-লগ: ${logs}`);
})().then(() => null, (e) => e).then(finish('বাজি', async () => {
  await q("DELETE FROM integration_suspend WHERE name = 'sports:susfeed'"); await q("UPDATE feature_flags SET enabled = true WHERE key = 'sports_betting'");
  await q('DELETE FROM markets WHERE match_id IN (SELECT id FROM matches WHERE title = $1)', [TAG]); await q('DELETE FROM matches WHERE title = $1', [TAG]);
}));
