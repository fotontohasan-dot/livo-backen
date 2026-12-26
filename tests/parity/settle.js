// tests/parity/settle.js
// মার্কেটের ফল মেটানো: একই বাজির দুই মার্কেট, একটা Rust-এ (server-rs/src/settle.rs) আর একটা Node-এ। টাকা, খাতা, টার্নওভার ও বার্তা মিলতে হবে।
const crypto = require('crypto');
const { RUST, NODE, SITE, TAG, CSRF, q, ok, claim, newUser, snapshot, shape, finish } = require('./twins');

let seed = 20261227; const rnd = (n) => { seed = (Math.imul(seed, 1103515245) + 12345) >>> 0; return Math.floor((seed / 2 ** 32) * n); };
const pick = (a) => a[rnd(a.length)]; const J = JSON.stringify; const wait = (ms) => new Promise((r) => setTimeout(r, ms));

/** দ্বিতীয় ধাপের কোড এইমাত্র দেওয়া অ্যাডমিন */
async function newAdmin(over = {}, sess = {}) {
  const now = Date.now(); const ms = 30 * 86400000; const name = `${TAG}ad${crypto.randomBytes(3).toString('hex')}`;
  const u = { username: name, role: 'admin', role_key: 'super_admin', coins: '0', ...over }; const keys = Object.keys(u);
  const id = (await q(`INSERT INTO users (password, phone, ${keys.join(', ')}) VALUES ('x', $1, ${keys.map((_, i) => `$${i + 2}`).join(', ')}) RETURNING id`, [`017${String(crypto.randomInt(1e8)).padStart(8, '0')}`, ...Object.values(u)])).rows[0].id;
  const sid = crypto.randomBytes(18).toString('base64url'); const sig = crypto.createHmac('sha256', process.env.SESSION_SECRET).update(sid).digest('base64').replace(/=+$/, '');
  const s = { cookie: { originalMaxAge: ms, expires: new Date(now + ms).toISOString(), httpOnly: true, secure: process.env.NODE_ENV === 'production', sameSite: 'lax', path: '/' }, csrfSecret: CSRF, langRestored: true, lang: 'bn', adminLoginAt: now - 5000, adminSeenAt: now - 5000, adminStepUp: { id, at: now }, user: { id, role: 'admin', username: name, coins: '0' }, ...sess };
  await q("INSERT INTO user_sessions (sid, sess, expire) VALUES ($1, $2, NOW() + INTERVAL '29 days')", [sid, J(s)]);
  return { id, sid, cookie: `connect.sid=${encodeURIComponent(`s:${sid}.${sig}`)}` };
}
const session = async (a) => { const s = (await q('SELECT sess, expire > NOW() + INTERVAL \'29 days\' AS long FROM user_sessions WHERE sid = $1', [a.sid])).rows[0]; const { user, adminStepUp, adminLoginAt, adminSeenAt, cookie, ...rest } = s.sess; return J(Object.entries({ ...rest, long: s.long, seen: Date.now() - adminSeenAt < 120000, age: Math.round(cookie.originalMaxAge / 10000), role: user.role }).sort()); };
const settle = (base, admin, market, winner, referer) => claim(base, admin, `/admin/markets/${market}/settle`, winner === undefined ? {} : { winning_runner: winner }, referer ? { headers: { origin: SITE.origin, accept: 'text/html', referer } } : {});

const mids = [];
async function newMatch() { const id = (await q("INSERT INTO matches (title, sport, team_a, team_b, status) VALUES ($1,'cricket','A','B','live') RETURNING id", [TAG])).rows[0].id; mids.push(id); return id; }
const market = async (m, odds, depth = null, status = 'open') => (await q('INSERT INTO markets (match_id, type, name, odds, depth, status) VALUES ($1,$2,$3,$4,$5,$6) RETURNING id', [m, 'bookmaker', 'M', J(odds), J(depth), status])).rows[0].id;
async function state(u, mk) {
  const s = await snapshot(u); const at = (r) => Object.fromEntries(Object.entries(r).map(([k, v]) => [k, /_at$/.test(k) ? !!v : v]));
  s.events = (await q('SELECT ref, category, amount FROM turnover_events WHERE user_id = $1 ORDER BY id', [u.id])).rows.map((r) => ({ ...r, ref: r.ref.replace(/\d+/, '#') }));
  s.legs = (await q('SELECT s.market_id, s.runner, s.status FROM accumulator_selections s JOIN accumulators a ON a.id = s.acca_id WHERE a.user_id = $1 ORDER BY s.id', [u.id])).rows.map((r) => ({ ...r, market_id: r.market_id === mk ? 'এটা' : r.market_id && 'অন্য' }));
  for (const k of ['bets', 'accumulators']) s[k] = s[k].map((r) => at({ ...r, market_id: r.market_id ? 1 : null })); s.notifications = s.notifications.map((r) => ({ title: r.title, message: r.message, type: r.type })); delete s.session;
  return s;
}

(async () => {
  const [ra, na] = [await newAdmin(), await newAdmin()];
  for (let round = 0; round < 14; round++) {
    const m = await newMatch(); const odds = pick([{ 0: 1.85, 1: 2.1 }, { over: 1.9, under: 1.9 }, { '1x': 1.2, 12: 1.3, x2: 1.4 }, {}]); const keys = Object.keys(odds).length ? Object.keys(odds) : ['0', '1'];
    const [a, b, other] = [await market(m, odds), await market(m, odds), await market(m, { 0: 2 })]; const winner = pick(keys); const pairs = [];
    for (let i = 0; i < 6; i++) {
      const over = pick([{}, {}, { agent_id: undefined }]); delete over.agent_id; const pair = [await newUser(over), await newUser(over)]; pairs.push(pair);
      const bets = Array.from({ length: rnd(4) }, () => ({ runner: pick([...keys, null]), odd: pick(['1.10', '1.85', '3.33', '1.99']), stake: 1 + rnd(5000), lay: rnd(3) === 0, status: pick(['pending', 'pending', 'pending', 'won', 'void']), day: rnd(5), pay: rnd(9000) }));
      const turn = Array.from({ length: rnd(4) }, () => ({ required: (rnd(400000) / 100).toFixed(2), sports: (rnd(100000) / 100).toFixed(2), casino: (rnd(100000) / 100).toFixed(2), day: rnd(5), exp: pick([null, null, 9]) }));
      const accas = Array.from({ length: rnd(3) }, () => ({ stake: pick(['100', '55.50']), odd: '5.2500', win: '525.00', mine: pick(keys), rest: pick(['won', 'pending', 'lost', 'void']), third: pick(['void', 'won', null]) }));
      for (const [k, u] of pair.entries()) {
        const mk = k ? b : a;
        for (const t of turn) await q(`INSERT INTO deposit_turnovers (user_id, deposit_amount, bonus_amount, multiplier, required, sports_done, casino_done, status, created_at, expires_at) VALUES ($1,100,50,5,$2,$3,$4,'active',NOW() - $5 * INTERVAL '1 day', NOW() + $6 * INTERVAL '1 day')`, [u.id, t.required, t.sports, t.casino, t.day, t.exp]);
        for (const x of bets) await q("INSERT INTO bets (user_id, match_id, market_id, market_type, runner, odd, stake, status, bet_type, side, liability, potential_payout, created_at) VALUES ($1,$2,$3,'bookmaker',$4,$5,$6,$7,$8,$8,$9,$10,NOW() - $11 * INTERVAL '1 day')", [u.id, m, mk, x.runner, x.odd, x.stake, x.status, x.lay ? 'lay' : 'back', x.lay ? Math.ceil(x.stake * (x.odd - 1)) : 0, x.pay, x.day]);
        for (const c of accas) {
          const id = (await q("INSERT INTO accumulators (user_id, stake, total_odd, potential_win, selection_count, status) VALUES ($1,$2,$3,$4,$5,'pending') RETURNING id", [u.id, c.stake, c.odd, c.win, c.third ? 3 : 2])).rows[0].id;
          for (const [mkt, runner, status, odd] of [[mk, c.mine, 'pending', '1.8500'], [other, '0', c.rest, '2.0000'], ...(c.third ? [[null, '1', c.third, '1.5000']] : [])]) await q('INSERT INTO accumulator_selections (acca_id, match_id, market_id, market_name, runner, odd, status) VALUES ($1,$2,$3,$4,$5,$6,$7)', [id, m, mkt, 'M', runner, odd, status]);
        }
      }
    }
    const ref = pick([undefined, `${SITE.origin}/admin/markets/${m}?a=1`, 'https://evil.example/x']);
    const used = async () => { const r = (await q("SELECT hits FROM rate_limits WHERE key = 'rl:adminaction:198.51.100.9'")).rows[0]; return r ? r.hits : 0; };
    await q("DELETE FROM rate_limits WHERE key LIKE 'rl:adminaction:%'");
    const x = await settle(RUST, ra, a, winner, ref); ok(await used() === 1, `${round}: সীমার গোনা ${await used()}`); const y = await settle(NODE, na, b, winner, ref); ok(await used() === 2, `${round}: গোনা এক খাতায় নয়`);
    ok(x.rust, `${round}: উত্তর দিয়েছে Node`); ok(x.status === y.status && x.body === y.body && x.headers.location === y.headers.location, `${round}: ${x.status} ${x.headers.location} ${x.body} ≠ ${y.status} ${y.headers.location} ${y.body}`); ok(shape(x) === shape(y), `${round}: হেডার\n  Rust ${shape(x)}\n  Node ${shape(y)}`);
    ok(await session(ra) === await session(na), `${round} সেশন:\n  ${await session(ra)}\n  ${await session(na)}`);
    for (const [i, [u, v]] of pairs.entries()) { const [s, t] = [await state(u, a), await state(v, b)]; for (const k of Object.keys(s)) ok(J(s[k]) === J(t[k]), `${round}/${i} ${k}:\n  Rust ${J(s[k])}\n  Node ${J(t[k])}`); }
    const st = (await q('SELECT status FROM markets WHERE id = ANY($1) ORDER BY id', [[a, b]])).rows; ok(st.every((r) => r.status === 'settled'), `${round}: মার্কেট ${J(st)}`);
    // আবার চাপলে টাকা নড়ে না
    for (const z of [ra, na]) await q("UPDATE user_sessions SET sess = jsonb_set(sess::jsonb, '{flash}', '{}')::json WHERE sid = $1", [z.sid]);
    const before = J(await state(pairs[0][0], a)); const again = await settle(RUST, ra, a, winner); ok(!again.rust && J(await state(pairs[0][0], a)) === before, `${round}: দ্বিতীয়বার মিটেছে`);
    await q("UPDATE user_sessions SET sess = jsonb_set(sess::jsonb, '{flash}', '{}')::json WHERE sid = $1", [ra.sid]);
  }
  await wait(3000);
  const logs = async (id) => J([(await q("SELECT action_type, regexp_replace(details, '#\\d+', '#') AS d, ip_address FROM admin_logs WHERE admin_id = $1 AND action_type = 'MARKET_SETTLED' ORDER BY id", [id])).rows, (await q("SELECT action, category, status, risk_level, details - 'marketId' AS d, ip_address, browser, os FROM audit_logs WHERE actor_id = $1 AND action = 'MARKET_SETTLED' ORDER BY id", [id])).rows]);
  ok(await logs(ra.id) === await logs(na.id), `খাতা:\n  ${(await logs(ra.id)).slice(0, 500)}\n  ${(await logs(na.id)).slice(0, 500)}`);

  // ---- Rust সরে দাঁড়ায়, আর টাকা নড়ে না ----
  await q("DELETE FROM rate_limits WHERE key LIKE 'rl:adminaction:%'");
  const m = await newMatch(); const mk = await market(m, { 0: 1.85, 1: 2.1 }); const u = await newUser(); await q("INSERT INTO bets (user_id, match_id, market_id, runner, odd, stake, status, bet_type) VALUES ($1,$2,$3,'0',2,100,'pending','back')", [u.id, m, mk]);
  const none = async (label, admin, winner, id = mk) => { const r = await settle(RUST, admin, id, winner); ok(!r.rust, `${label}: Rust করেছে (${r.status})`); const s = (await q("SELECT b.status, u.coins::text FROM bets b JOIN users u ON u.id = b.user_id WHERE b.market_id = $1", [mk])).rows[0]; ok(s.status === 'pending' && s.coins === '100.10', `${label}: ${J(s)}`); return r; };
  await none('ভুল বিজয়ী', await newAdmin(), 'zz'); await none('বিজয়ী নেই', await newAdmin(), undefined); await none('মার্কেট নেই', await newAdmin(), '0', 2147483000);
  await none('২য় ধাপ পুরনো', await newAdmin({}, { adminStepUp: { id: 1, at: Date.now() } }), '0'); await none('২য় ধাপ নেই', await newAdmin({}, { adminStepUp: null }), '0'); await none('অনুমতি নেই', await newAdmin({ role_key: null }), '0');
  await none('ব্যান', await newAdmin({ is_banned: true }), '0'); await none('পাসওয়ার্ড বদল বাকি', await newAdmin({ must_reset_password: true }), '0'); await none('পুরনো ভূমিকা', await newAdmin({ role: 'user' }), '0');
  await none('মেয়াদ শেষ', await newAdmin({}, { adminSeenAt: Date.now() - 31 * 86400000 }), '0'); await none('টোকেন ভুল', await newAdmin({}, { csrfSecret: 'cd'.repeat(24) }), '0'); await none('ইউজার', await newUser(), '0'); await none('লগইন ছাড়া', { cookie: '' }, '0');
  await q("INSERT INTO rate_limits (key, hits, reset_at) VALUES ('rl:adminaction:198.51.100.9', 150, NOW() + INTERVAL '9 minutes') ON CONFLICT (key) DO UPDATE SET hits = 150, reset_at = NOW() + INTERVAL '9 minutes'"); ok((await none('সীমা শেষ', await newAdmin(), '0')).status === 429, 'সীমা শেষে ৪২৯'); await q("DELETE FROM rate_limits WHERE key LIKE 'rl:adminaction:%'");
  const good = await settle(RUST, await newAdmin(), mk, '0'); ok(good.rust, 'শেষে ঠিক অনুরোধ'); ok((await q('SELECT coins::text FROM users WHERE id = $1', [u.id])).rows[0].coins === '300.10', 'টাকা');
})().then(() => undefined, (e) => e).then(finish('বাজির ফল', async () => { await q('DELETE FROM markets WHERE match_id = ANY($1)', [mids]); await q('DELETE FROM matches WHERE id = ANY($1)', [mids]); }));
