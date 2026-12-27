// tests/parity/launch.js
// গেম খোলা ও গেমের ওয়ালেট: একই অবস্থার দুই ইউজার, একজন Rust-এ একজন Node-এ, প্রোভাইডার নকল (fakeHouses.js)। মেলানো হয় উত্তর, প্রোভাইডারকে
// পাঠানো প্রতিটা কল (সই সহ), টাকা, খাতা, ট্রান্সফারের সারি আর সেশন। *_WALLET_MODE=transfer দিয়ে চালালে টাকা গেমের ওয়ালেটে যাওয়ার পথও।
const { RUST, NODE, SITE, CSRF, TAG, send, newUser, q, ok, shape, finish } = require('./twins');
const fake = require('./fakeHouses');
const secretBox = require('../../utils/secretBox');

const HOSTS = [RUST, NODE]; const J = JSON.stringify; const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const MOVES = { live: process.env.DB_LIVE_WALLET_MODE === 'transfer', esports: process.env.DB_ESPORTS_WALLET_MODE === 'transfer', panda: process.env.PANDA_SPORTS_WALLET_MODE === 'transfer' };
const HTML = 'text/html,application/xhtml+xml';
const login = { live: (id) => `${process.env.DB_LIVE_PREFIX || ''}${String(id).padStart(8 - (process.env.DB_LIVE_PREFIX || '').length, '0')}`, esports: (id) => `livo${String(id).padStart(4, '0')}`, panda: (id) => `livo${String(id).padStart(4, '0')}`, slots: (id) => `livo${String(id).padStart(4, '0')}`, scorpio: (id) => `b420u${id}` };
const hide = (s, u) => String(s).split(u.sid).join('SID').replace(new RegExp(`(?<![0-9])0*${u.id}(?![0-9])`, 'g'), 'ID').replace(new RegExp(`(livo|b420u)0*${u.id}(?![0-9])`, 'g'), '$1ID').replace(/(LV|PS|ES)([IO])\d{13}[0-9a-f]{16}/g, '$1$2NO').replace(/(auto-[a-z-]+-)\d{13}/g, '$1T').replace(/\d{4}-\d\d-\d\dT[\d:.]+Z/g, 'সময়').replace(/nonce-[A-Za-z0-9+/=]+|nonce="[^"]+"/g, 'NONCE').replace(new RegExp(`${TAG}[0-9a-z]+`, 'g'), 'NAME').replace(/Remaining|remaining/g, 'বাকি');

async function state(u) {
  const rows = async (sql) => (await q(sql, [u.id])).rows.map(({ r }) => r); const out = {};
  for (const [t, order] of [['coin_transactions', 'id'], ['live_wallet_transfers', 'id'], ['dbg_transfers', 'id'], ['live_casino_accounts', 'id'], ['dbg_accounts', 'provider'], ['game_sessions', 'id'], ['game_balance_returns', 'provider']]) {
    out[t] = (await rows(`SELECT to_jsonb(t) AS r FROM ${t} t WHERE user_id = $1 ORDER BY ${order}`)).map((r) => {
      delete r.id; delete r.user_id; if (r.session_token) r.session_token = r.session_token.length; for (const k of Object.keys(r)) if (/_at$/.test(k)) r[k] = r[k] ? 'সময়' : null;
      if (r.login_password_enc) { const p = secretBox.decrypt(r.login_password_enc); u.passwords = u.passwords || {}; u.passwords[r.provider || 'live'] = p; r.login_password_enc = `${secretBox.isEncrypted(r.login_password_enc)} ${p && p.length}`; } return r;
    });
  }
  out.coins = (await q('SELECT coins::text FROM users WHERE id = $1', [u.id])).rows[0].coins; const s = (await q('SELECT sess FROM user_sessions WHERE sid = $1', [u.sid])).rows[0].sess;
  out.session = { flash: s.flash && Object.keys(s.flash).length ? s.flash : null, back: s.lobbyReturn, launched: MOVES.live && !!s.liveLaunchAt, coins: s.user.coins }; out.locks = (await q('SELECT COUNT(*)::int AS n FROM wallet_move_locks WHERE user_id = $1', [u.id])).rows[0].n; return out;
}
const calls = (u, from) => fake.log.slice(from).filter((c) => Object.values(login).some((f) => c.who === f(u.id)) || c.order).map(({ who, params, ...c }) => {
  const p = { ...params }; for (const k of ['timestamp', 'time']) if (p[k]) p[k] = String(p[k]).length; for (const k of ['loginPassword', 'password', 'newPassword', 'memberPwd']) if (p[k]) p[k] = `P${String(p[k]).length}`; return J({ ...c, order: c.order ? 'আছে' : undefined, params: p });
});
let n = 0;
/** steps: [{ get|post, body, headers, before, after }]; প্রতি ধাপের পর সব মেলানো */
async function both(label, steps, { coins = '500.50', setup = async () => {}, sess, user, rust = true } = {}) {
  const us = [await newUser({ coins, ...user }, sess), await newUser({ coins, ...user }, sess)]; for (const u of us) await setup(u); const all = [];
  for (const [k, s] of steps.entries()) {
    const name = `${label} #${k + 1}`; const got = [];
    for (const i of [0, 1]) {
      const u = us[i]; if (s.before) await s.before(u); const from = fake.log.length; const path = s.get || s.post; const json = s.body !== undefined && !s.form;
      const r = await send(HOSTS[i], s.get ? 'GET' : 'POST', path, { cookie: u.cookie, body: s.get ? undefined : json ? J(s.body) : new URLSearchParams({ _csrf: s.csrf || CSRF, ...(s.body || {}) }).toString(), type: s.get ? undefined : json ? 'application/json' : 'application/x-www-form-urlencoded', headers: { accept: json || /^\/api/.test(path) ? 'application/json' : HTML, 'user-agent': 'Mozilla/5.0 (X11; Linux x86_64)', ...(s.get ? {} : { origin: SITE.origin }), ...(json ? { 'x-csrf-token': CSRF } : {}), ...s.headers } });
      await wait(s.pause || 30); got.push({ r, calls: calls(u, from).map((c) => hide(c, u)), state: hide(J(await state(u)), u), raw: fake.log.slice(from) }); if (s.after) await s.after(u, r);
    }
    const [a, b] = got; const [ba, bb] = [hide(a.r.body, us[0]), hide(b.r.body, us[1])]; ok((a.r.rust || (!process.env.STRICT && !(s.rust === undefined ? rust : s.rust))), `${name}: উত্তর দিয়েছে ${a.r.rust ? 'Rust' : 'Node'} ${a.r.status}`);
    let d = 0; while (ba[d] && ba[d] === bb[d]) d++; ok(a.r.status === b.r.status && ba === bb, `${name}: ${a.r.status}/${b.r.status} ${a.r.headers.location}\n  Rust …${ba.slice(Math.max(0, d - 80), d + 160)}\n  Node …${bb.slice(Math.max(0, d - 80), d + 160)}`);
    ok(shape(a.r) === shape(b.r), `${name} হেডার:\n  Rust ${J(JSON.parse(shape(a.r)).filter((h) => !shape(b.r).includes(J(h))))}\n  Node ${J(JSON.parse(shape(b.r)).filter((h) => !shape(a.r).includes(J(h))))}`);
    const csp = (r) => String(r.headers['content-security-policy']).replace(/nonce-[^']+/g, 'N').replace(/ https:\/\/img\.example\.com/g, ''); ok(a.r.status !== 200 || /^.api/.test(s.get || s.post) || csp(a.r) === csp(b.r), `${name} CSP: ${csp(a.r)}\n ${csp(b.r)}`);
    ok(J(a.calls) === J(b.calls), `${name} প্রোভাইডারকে কল:\n  Rust ${a.calls.join('\n       ')}\n  Node ${b.calls.join('\n       ')}`); for (const g of got) ok(g.raw.every((c) => c.sign), `${name}: সই মেলেনি ${J(g.raw.filter((c) => !c.sign)[0])}`);
    let e = 0; while (a.state[e] && a.state[e] === b.state[e]) e++; ok(a.state === b.state, `${name} অবস্থা:\n  Rust …${a.state.slice(Math.max(0, e - 200), e + 200)}\n  Node …${b.state.slice(Math.max(0, e - 200), e + 200)}`); all.push(got);
    if (!s.keep) for (const u of us) await q("UPDATE user_sessions SET sess = (sess::jsonb || '{\"flash\":{}}')::json WHERE sid = $1", [u.sid]);
    for (const u of us) await q("UPDATE user_sessions SET sess = (sess::jsonb - 'liveLaunchAt')::json WHERE sid = $1", [u.sid]);
  }
  return { us, all };
}
/** খাতার যোগফল আর ব্যালেন্সে মিল, টাকা হারায় বা বাড়ে না */
async function balanced(label, us, start, house) {
  for (const u of us) { const r = (await q("SELECT (SELECT coins FROM users WHERE id = $1)::float8 AS coins, (SELECT COALESCE(SUM(amount), 0) FROM coin_transactions WHERE user_id = $1)::float8 AS sum", [u.id])).rows[0]; const there = house ? fake.player(house, login[house](u.id)).money : 0; ok(Math.abs(start + r.sum - r.coins) < 0.005 && Math.abs(r.coins + there - start) < 0.005, `${label}: শুরু ${start}, এখন ${r.coins} + গেমে ${there}, খাতা ${r.sum}`); }
}
const game = (provider, id, over = {}) => q(`INSERT INTO games (name, slug, category, provider, provider_game_id, is_active, admin_disabled, sort_order) VALUES ($1,$2,'slots',$3,$4,$5,$6,1) ON CONFLICT (provider, provider_game_id) DO UPDATE SET is_active = EXCLUDED.is_active, admin_disabled = EXCLUDED.admin_disabled, name = EXCLUDED.name`, [over.name || 'Test <Game>', `${provider}-${id}-${TAG}`.replace(/[^a-z0-9]+/gi, '-').toLowerCase(), provider, id, over.active !== false, !!over.off]);

(async () => {
  await require('./deskTools').raise(['users']); /* ছোট id অন্য সংখ্যার সাথে গুলিয়ে যায় */ const server = await fake.start(); const S = (x) => `/games/launch/scorpio/${x}`;
  for (const [p, id, o] of [['scorpio', '7:tw-ok'], ['scorpio', '7:tw-han', { name: '麻将胡了' }], ['scorpio', '7:tw-off', { off: true }], ['scorpio', '7:tw-idle', { active: false }], ['scorpio', 'tw-bad'], ['db-slots', 'lobby'], ['db-slots', '1234'], ['db-esports', 'lobby'], ['panda-sports', 'lobby'], ['db-live', 'lobby'], ['db-live', 'type-2001'], ['db-live', 'table-B01'], ['mock-casino', 'tw-mock']]) await game(p, id, o);
  const status = async (p, id) => (await q('SELECT ok, error, source FROM game_launch_status WHERE provider = $1 AND provider_game_id = $2', [p, id])).rows[0];
  const lobby = { referer: `${SITE.origin}/games?category=slots` };

  // ---- Scorpio ----
  await both('Scorpio', [{ get: S('7:tw-ok'), headers: lobby }, { get: S('7%3Atw-ok') }, { post: S('7:tw-ok'), headers: { referer: `${SITE.origin}/` } }, { get: '/games?from=scorpio' }]);
  await both('Scorpio, ইংরেজি', [{ get: S('7:tw-han') }], { sess: { lang: 'en' } }); await both('Scorpio, বাংলা', [{ post: S('7:tw-han') }], { sess: { lang: 'bn' } });
  await both('বাইরের রেফারার', [{ get: S('7:tw-ok'), headers: { referer: 'https://evil.example/games' } }, { get: S('7:tw-ok'), headers: { referer: `${SITE.origin}/games/launch/x/y` } }]);
  await both('ডেমো', [{ get: `${S('7:tw-ok')}?mode=demo`, headers: lobby }]);
  for (const [l, id] of [['বন্ধ গেম', '7:tw-off'], ['নিষ্ক্রিয় গেম', '7:tw-idle'], ['গেম নেই', '7:tw-none']]) await both(l, [{ get: S(id), headers: lobby }, { post: S(id) }]);
  await both('অচেনা প্রোভাইডার', [{ get: '/games/launch/nobody/x' }]); await both('নকল ক্যাসিনো', [{ get: '/games/launch/mock-casino/tw-mock', rust: undefined }], { rust: false });
  await both('ভাঙা গেম আইডি', [{ get: S('tw-bad'), headers: lobby }]); ok((await status('scorpio', 'tw-bad')).error === 'scorpio: bad game id tw-bad', `ভাঙা আইডির অবস্থা ${J(await status('scorpio', 'tw-bad'))}`);
  const refuse = (m) => (o) => ({ body: o.refuse(m) });
  await both('Scorpio মানা করেছে', [{ get: S('7:tw-ok'), before: async (u) => { fake.plan('scorpio', login.scorpio(u.id), 'game/launch', [refuse('Game closed')]); }, after: async (u) => { u.seen = J(await status('scorpio', '7:tw-ok')); } }, { get: S('7:tw-ok') }]).then(({ us }) => ok(us[0].seen === us[1].seen && us[0].seen.includes('SCORPIO_API Game closed'), `মানার অবস্থা ${us[0].seen} ${us[1].seen}`));
  await both('Scorpio 500', [{ get: S('7:tw-ok'), before: async (u) => { fake.plan('scorpio', login.scorpio(u.id), 'game/launch', [() => ({ status: 500, body: 'x' })]); }, after: async (u) => { u.seen = J(await status('scorpio', '7:tw-ok')); } }, { post: S('7:tw-ok') }]).then(({ us }) => ok(us[0].seen === us[1].seen, `500-র অবস্থা ${us[0].seen} ${us[1].seen}`));
  await both('সংযোগ কেটে গেল', [{ post: S('7:tw-ok'), before: async (u) => { fake.plan('scorpio', login.scorpio(u.id), 'game/launch', [() => ({ status: 0 })]); }, after: async (u) => { u.seen = J(await status('scorpio', '7:tw-ok')); } }, { get: S('7:tw-ok') }]).then(({ us }) => ok(us[0].seen === us[1].seen, `কাটার অবস্থা ${us[0].seen} ${us[1].seen}`));
  await both('খেলোয়াড় তৈরি হয়নি, গেম খোলে', [{ get: S('7:tw-ok'), before: async (u) => { fake.plan('scorpio', login.scorpio(u.id), 'player/create', [refuse('exists')]); } }]);
  await both('ঠিকানা নেই', [{ get: S('7:tw-ok'), before: async (u) => { fake.plan('scorpio', login.scorpio(u.id), 'game/launch', [{ success: true, data: {} }]); } }, { get: S('7:tw-ok') }]);
  await both('এজেন্টের ইউজার', [{ get: S('7:tw-ok') }], { user: { agent_id: (await q("INSERT INTO agents (username, password_hash, link_code, user_link_code) VALUES ($1, 'x', $2, $3) RETURNING id", [`${TAG}ag`, `${TAG}l`.padEnd(24, 'x'), `${TAG}u`.padEnd(24, 'x')])).rows[0].id } });
  await q("INSERT INTO integration_suspend (name, suspended, source) VALUES ('casino:scorpio', true, 'manual') ON CONFLICT (name) DO UPDATE SET suspended = true, source = 'manual'"); await wait(5200); await both('সাসপেন্ড', [{ get: S('7:tw-ok') }]); await q("DELETE FROM integration_suspend WHERE name = 'casino:scorpio'"); await wait(5200);
  await q("INSERT INTO ip_rules (ip, type) VALUES ('198.51.100.77', 'block') ON CONFLICT (ip) DO UPDATE SET type = 'block'"); await both('ব্লক করা IP', [{ get: S('7:tw-ok'), headers: { 'x-forwarded-for': '198.51.100.77' } }]); await q("DELETE FROM ip_rules WHERE ip = '198.51.100.77'");
  await both('ভুল টোকেন', [{ post: S('7:tw-ok'), csrf: 'x', rust: false }]);

  // ---- DB Slots ----
  const D = '/games/launch/db-slots/'; await both('Slots', [{ get: `${D}lobby` }, { get: `${D}1234`, headers: { 'user-agent': 'Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X)' } }, { post: `${D}1234`, headers: { 'user-agent': 'Mozilla/5.0 (Linux; Android 14) Mobile' } }, { get: `${D}1234`, headers: { 'user-agent': 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15)' } }]);
  await both('Slots মানা', [{ get: `${D}1234`, before: async (u) => { fake.plan('slots', login.slots(u.id), 'launchGameById', [refuse('no such game')]); }, after: async (u) => { u.seen = J(await status('db-slots', '1234')); } }, { get: `${D}1234` }]).then(({ us }) => ok(us[0].seen === us[1].seen && us[0].seen.includes('2001 no such game'), `Slots মানা ${us[0].seen} ${us[1].seen}`));

  // ---- Panda, eSports, DB Live: গেম খোলা ----
  const PC = {}; const phone = { 'user-agent': 'Mozilla/5.0 (Linux; Android 14) Mobile' }; const same = { 'sec-fetch-site': 'same-origin' };
  for (const [house, id, path] of [['panda', 'panda-sports', 'lobby'], ['esports', 'db-esports', 'lobby'], ['live', 'db-live', 'lobby'], ['live', 'db-live', 'type-2001'], ['live', 'db-live', 'table-B01']]) {
    const P = `/games/launch/${id}/${path}`; const r = await both(`${id} ${path}`, [{ get: P, headers: { ...PC, ...lobby } }, { get: P, headers: same }, { post: P, headers: { ...phone, ...lobby } }, { post: P }]); await balanced(`${id} ${path}`, r.us, 500.5, house);
    for (const u of r.us) if (u.passwords && u.passwords.live && house === 'live') ok(fake.player('live', login.live(u.id)).password === u.passwords.live, `${id}: রাখা পাসওয়ার্ড প্রোভাইডারেরটার সাথে মেলে না`);
  }
  const P = (h) => `/games/launch/${h === 'live' ? 'db-live' : h === 'panda' ? 'panda-sports' : 'db-esports'}/lobby`;
  await both('eSports: আগে থেকে নিবন্ধিত', [{ post: P('esports') }], { setup: async (u) => { fake.player('esports', login.esports(u.id)).known = true; } });
  await both('eSports: অন্য মার্চেন্টে ছিল', [{ post: P('esports') }, { post: P('esports'), before: async (u) => { fake.player('esports', login.esports(u.id)).known = false; } }]);
  await both('eSports বন্ধ অ্যাকাউন্ট', [{ post: P('esports') }], { setup: (u) => q("INSERT INTO dbg_accounts (provider, user_id, login_name, status) VALUES ('db-esports', $1, $2, 'suspended')", [u.id, login.esports(u.id)]) });
  await both('Live: আগের পাসওয়ার্ড', [{ post: P('live') }], { setup: async (u) => { Object.assign(fake.player('live', login.live(u.id)), { known: true, password: 'old' }); } });
  await both('Live: ওখানে মুছে গেছে', [{ post: P('live') }, { post: '/games/launch/db-live/type-2001', before: async (u) => { fake.player('live', login.live(u.id)).known = false; } }]);
  await both('Live: পাসওয়ার্ড মেলে না', [{ post: P('live') }, { post: '/games/launch/db-live/type-2001', before: async (u) => { fake.player('live', login.live(u.id)).password = 'zzz'; } }]);
  await both('Live: বন্ধ অ্যাকাউন্ট', [{ post: P('live') }], { setup: (u) => q("INSERT INTO live_casino_accounts (user_id, login_name, login_password_enc, odd_type, status) VALUES ($1, $2, 'x', '', 'suspended')", [u.id, login.live(u.id)]) });
  await both('Live: রেট-লিমিট, তারপর খোলে', [{ post: P('live'), before: async (u) => { fake.plan('live', login.live(u.id), 'forwardGame', [{ code: '40445', message: 'slow' }, { code: 40445, message: 'slow' }]); }, pause: 100 }]);
  await both('Live: মানা', [{ post: P('live'), before: async (u) => { fake.plan('live', login.live(u.id), 'forwardGame', [{ code: '90001', message: 'missing' }]); } }]);

  // ---- JSON রুট ----
  const L = '/api/live-casino'; const G = '/api/db-gaming'; const key = () => ({ 'idempotency-key': `key-${TAG}-${++n}` });
  await both('Live তথ্য', [{ get: `${L}/status` }, { get: `${L}/balance` }, { get: `${L}/transfers` }, { get: `${L}/transfers/NOPE1` }, { get: `${L}/bets` }, { get: `${L}/bets?page=2&limit=5` }], { setup: (u) => q("INSERT INTO live_bet_records (bet_id, user_id, login_name, game_type_name, bet_amount, bet_time, is_settled, raw) VALUES ($1, $2, 'x', 'Baccarat', 10.5, '2026-01-02 03:04:05+00', true, '{}')", [`${TAG}${u.id}`, u.id]).catch((e) => console.error(e.message)) });
  await both('DB Gaming তথ্য', [{ get: `${G}/providers` }, { get: `${G}/balance` }, { get: `${G}/transfers?limit=3` }]);
  await both('চেষ্টা করে দেখা', [{ post: `${L}/try-play`, body: {} }]);
  await both('Live JSON খোলা', [{ post: `${L}/launch`, body: {} }, { post: `${L}/launch`, body: { gameTypeId: 2001, device: 'mobile' } }, { post: `${L}/launch`, body: { gameTypeId: 2001, tableId: 'B01' } }, { post: `${L}/launch`, body: { tableId: 'B01' }, headers: { 'idempotency-key': 'x' } }, { get: `${L}/balance` }, { get: `${L}/transfers` }]).then((r) => balanced('Live JSON খোলা', r.us, 500.5, 'live'));
  await both('দ্রুত খোলা', [{ post: `${L}/fast-launch`, body: {} }, { post: `${L}/fast-launch`, body: { amount: 20, gameTypeId: '2006' } }, { get: `${L}/balance` }]).then((r) => balanced('দ্রুত খোলা', r.us, 500.5, 'live'));
  await both('Live টাকা', [{ post: `${L}/deposit`, body: {} }, ...[null, 'abc', -5, 0, 0.5, 5, '20.555', 20.5, 1e9, '  30.25 '].map((amount) => ({ post: `${L}/deposit`, body: { amount } })), { get: `${L}/transfers?limit=2` }]).then((r) => balanced('Live টাকা', r.us, 500.5, 'live'));
  await both('Live ফেরত', [{ post: `${L}/withdraw`, body: {} }, { post: `${L}/deposit`, body: { amount: 100 } }, { post: `${L}/withdraw`, body: { amount: '1000' } }, { post: `${L}/withdraw`, body: { amount: 30.25 } }, { post: `${L}/withdraw`, body: { amount: 'all' } }, { post: `${L}/withdraw`, body: { amount: '' } }, { post: `${L}/exit`, body: {} }, { post: `${L}/sweep`, body: {} }]).then((r) => balanced('Live ফেরত', r.us, 500.5, 'live'));
  { const k = key(); await both('একই চাবি দুবার', [{ post: `${L}/deposit`, body: { amount: 50 }, headers: k }, { post: `${L}/deposit`, body: { amount: 70 }, headers: k }, { post: `${L}/withdraw`, body: { amount: 10, idempotencyKey: `body-${TAG}-1` } }, { post: `${L}/withdraw`, body: { amount: 10, idempotencyKey: `body-${TAG}-1` } }]).then((r) => balanced('একই চাবি দুবার', r.us, 500.5, 'live')); }
  await both('ফর্মে জমা', [{ post: `${L}/deposit`, form: true, body: { amount: '25' }, headers: { accept: 'application/json' } }]);
  await both('eSports JSON', [{ post: `${G}/db-esports/launch`, body: { depositAmount: 25 } }, { post: `${G}/db-esports/launch`, body: { depositAmount: null } }, { post: `${G}/db-esports/launch`, body: { depositAmount: 'x' } }, { get: `${G}/balance` }, { get: `${G}/transfers` }, { post: `${G}/db-esports/sweep`, body: {} }, { post: `${G}/sweep`, body: {} }, { post: `${G}/nobody/launch`, body: {} }, { post: `${G}/nobody/sweep`, body: {} }]).then((r) => balanced('eSports JSON', r.us, 500.5, 'esports'));
  await both('Panda JSON', [{ post: `${G}/panda-sports/launch`, body: { depositAmount: 40.4 } }, { post: `${G}/sweep`, body: {} }]).then((r) => balanced('Panda JSON', r.us, 500.5, 'panda'));
  await both('Slots JSON', [{ post: `${G}/db-slots/launch`, body: { gameId: 1234 } }, { post: `${G}/db-slots/sweep`, body: {} }]);
  await both('খোলা বাজি', [{ post: `${G}/db-esports/sweep`, body: {} }, { post: `${L}/sweep`, body: {} }], { setup: async (u) => { await q("INSERT INTO dbg_bet_records (provider, bet_id, user_id, login_name, bet_amount, is_settled) VALUES ('db-esports', $1, $2, 'x', 5, false)", [`o${u.id}`, u.id]); await q("INSERT INTO live_bet_records (bet_id, user_id, login_name, bet_amount, is_settled, raw) VALUES ($1, $2, 'x', 5, false, '{}')", [String(9e12 + u.id), u.id]); await q("INSERT INTO live_casino_accounts (user_id, login_name, login_password_enc, odd_type, provider_created) VALUES ($1, $2, 'x', '', true)", [u.id, login.live(u.id)]); } });
  await both('ফিরে আসা', [{ post: `${L}/arrived`, body: {} }, { post: `${G}/arrived`, body: {} }, { post: `${G}/arrived`, body: { provider: 'nobody' } }, { post: `${G}/arrived`, body: { provider: 'db-esports' } }]);

  if (MOVES.live) {
    // ---- অনিশ্চিত উত্তর: টাকা কখনো দুবার নড়ে না ----
    for (const [house, dep, wd] of [['live', `${L}/deposit`, `${L}/withdraw`], ['esports', `${G}/db-esports/launch`, `${G}/db-esports/sweep`], ['panda', `${G}/panda-sports/launch`, `${G}/panda-sports/sweep`]]) {
      const amount = (x) => (house === 'live' ? { amount: x } : { depositAmount: x }); const who = (u) => login[house](u.id); const done = (f) => (o) => { o.answer(); return f(o); }; const query = house === 'panda' ? 'transferQuery' : house === 'esports' ? 'query' : 'transfer';
      for (const [l, reply] of [['৫০০, টাকা গেছে', done(() => ({ status: 500, body: 'x' }))], ['৫০০, টাকা যায়নি', () => ({ status: 500, body: 'x' })], ['সংযোগ কাটা, টাকা গেছে', done(() => ({ status: 0 }))], ['ভাঙা উত্তর', () => ({ body: '<html>' })], ['মানা', refuse('no money')]]) {
        await both(`${house} জমা ${l}`, [{ post: dep, body: amount(50), before: async (u) => { fake.plan(house, who(u), 'deposit', [reply]); } }, { post: dep, body: amount(20) }, { post: wd, body: {} }]);
      }
      await both(`${house} ফেরত ৫০০, টাকা গেছে`, [{ post: dep, body: amount(60) }, { post: wd, body: {}, before: async (u) => { fake.plan(house, who(u), 'withdraw', [done(() => ({ status: 502, body: 'x' }))]); } }, { post: wd, body: {} }]);
      await both(`${house} ব্যালেন্স জানা যায় না`, [{ post: dep, body: amount(60) }, { post: wd, body: {}, before: async (u) => { fake.plan(house, who(u), 'balance', [{ x: 1 }]); } }, { get: house === 'live' ? `${L}/balance` : `${G}/balance`, before: async (u) => { fake.plan(house, who(u), 'balance', [refuse('no'), refuse('no'), refuse('no')]); } }]); void query;
    }
    await both('Live রক্ষণাবেক্ষণে জমা', [{ post: `${L}/deposit`, body: { amount: 50 }, before: async (u) => { fake.plan('live', login.live(u.id), 'deposit', [{ code: '97779', message: 'maint' }]); } }]).then((r) => balanced('রক্ষণাবেক্ষণ', r.us, 500.5, 'live'));
    await both('Live বোনাস শেষ হয়নি', [{ post: `${L}/deposit`, body: { amount: 50 } }, { post: `${L}/withdraw`, body: {}, before: async (u) => { fake.plan('live', login.live(u.id), 'withdraw', [{ code: '97788', message: 'bonus' }]); } }, { get: `${L}/transfers` }]);
    await both('Live fastGame জমা ছাড়া', [{ post: `${L}/fast-launch`, body: { amount: 30 }, before: async (u) => { fake.plan('live', login.live(u.id), 'fastGame', [{ code: '200', message: 'ok', data: { create: 'success', url: 'https://fast.live.test/x' } }]); } }]).then((r) => balanced('fastGame', r.us, 500.5, 'live'));
    await both('আরেকটা চলছে', [{ post: `${L}/deposit`, body: { amount: 50 } }, { post: P('live') }], { setup: (u) => q("INSERT INTO wallet_move_locks (user_id, token, expires_at) VALUES ($1, 'x', NOW() + INTERVAL '1 minute')", [u.id]) });
    await both('পুরনো লক', [{ post: `${L}/deposit`, body: { amount: 50 } }], { setup: (u) => q("INSERT INTO wallet_move_locks (user_id, token, expires_at) VALUES ($1, 'x', NOW() - INTERVAL '1 minute')", [u.id]) });
    await both('কম টাকা', [{ post: P('live') }, { post: P('esports') }, { post: `${L}/deposit`, body: { amount: 20 } }], { coins: '0.40' }); await both('১৬-র কম', [{ post: P('live') }, { post: P('esports') }], { coins: '7.77' });
    // ফিরে আসার পর নিজে ফেরা: প্রথমে দেখা, স্থির থাকলে ফেরত
    for (const [house, dep, came] of [['live', { post: `${L}/deposit`, body: { amount: 80 } }, { post: `${L}/arrived`, body: {} }], ['esports', { post: `${G}/db-esports/launch`, body: { depositAmount: 80 } }, { post: `${G}/arrived`, body: { provider: 'db-esports' } }]]) {
      const later = { ...came, before: () => wait(1300) }; await both(`${house} নিজে ফেরা`, [dep, came, later, later, later]).then((r) => balanced(`${house} নিজে ফেরা`, r.us, 500.5, house));
      await both(`${house} ব্যালেন্স বদলাচ্ছে`, [dep, came, { ...later, before: async (u) => { await wait(1300); fake.player(house, login[house](u.id)).money -= 5; } }, later]);
    }
    // গেম থেকে ফিরে যেকোনো পাতা খুললে টাকা ফেরানো শুরু (middleware/liveCasinoAutoSweep.js)
    for (const host of HOSTS) {
      const u = await newUser({ coins: '100.00' }); await send(host, 'POST', P('live'), { cookie: u.cookie, body: new URLSearchParams({ _csrf: CSRF }).toString(), type: 'application/x-www-form-urlencoded', headers: { origin: SITE.origin, accept: HTML } }); const who = host === RUST ? 'Rust' : 'Node'; const row = async () => (await q('SELECT arrived_at IS NOT NULL AS came, last_result FROM game_balance_returns WHERE user_id = $1', [u.id])).rows[0];
      const mark = async () => (await q("SELECT sess->>'liveLaunchAt' AS at FROM user_sessions WHERE sid = $1", [u.sid])).rows[0].at; ok(await mark() && !(await row()).came, `${who}: গেম খোলার চিহ্ন নেই`); const page = await send(host, 'GET', '/sports', { cookie: u.cookie, headers: { accept: HTML } }); await wait(400);
      ok(page.status === 200 && page.rust === (host === RUST) && J(await row()) === J({ came: true, last_result: 'watching' }), `${who}: ফিরে আসা ${page.status} ${J(await row())}`); await balanced(`${who} ফিরে আসা`, [u], 100, 'live');
    }
    // একসাথে দুই চাপ: একবারই
    for (const [i, host] of HOSTS.entries()) { const u = await newUser({ coins: '100.00' }); const hit = () => send(host, 'POST', `${L}/deposit`, { cookie: u.cookie, body: J({ amount: 60 }), type: 'application/json', headers: { origin: SITE.origin, 'x-csrf-token': CSRF, accept: 'application/json' } }); const r = await Promise.all([hit(), hit(), hit()]); ok(r.filter((x) => x.status === 200).length === 1, `একসাথে তিন চাপ (${i ? 'Node' : 'Rust'}): ${r.map((x) => `${x.status} ${x.body.slice(0, 80)}`)}`); await balanced('একসাথে তিন চাপ', [u], 100, 'live'); }
    { const u = await newUser({ coins: '100.00' }); const hit = (host) => send(host, 'POST', P('live'), { cookie: u.cookie, body: new URLSearchParams({ _csrf: CSRF }).toString(), type: 'application/x-www-form-urlencoded', headers: { origin: SITE.origin, accept: HTML } }); await Promise.all([hit(RUST), hit(NODE), hit(RUST)]); await balanced('দুই সার্ভারে একসাথে', [u], 100, 'live'); }
  }
  // মিনিটে ১২ বারের বেশি নয়
  { const u = await newUser(); const v = await newUser(); const r = []; for (const [i, x] of [u, v].entries()) { let last; for (let k = 0; k < 13; k++) last = await send(HOSTS[i], 'POST', `${G}/sweep`, { cookie: x.cookie, body: '{}', type: 'application/json', headers: { origin: SITE.origin, 'x-csrf-token': CSRF, accept: 'application/json' } }); r.push(last); } ok(r[0].status === 429 && r[0].rust && r[0].body === r[1].body && shape(r[0]) === shape(r[1]), `সীমা: ${r[0].status} ${r[0].body} ${r[1].status} ${r[1].body}\n ${shape(r[0])}\n ${shape(r[1])}`); await wait(300); const c = (await q("SELECT user_id::text, details FROM audit_logs WHERE action = 'RATE_LIMIT_EXCEEDED' AND created_at > NOW() - INTERVAL '1 minute' ORDER BY id DESC LIMIT 2").catch(() => ({ rows: [] }))).rows; if (c.length) ok(c.length === 2, `সীমার খাতা ${J(c)}`); }
  server.close();
})().then(() => null, (e) => e).then(async (e) => {
  const mine = 'user_id IN (SELECT id FROM users WHERE username LIKE $1)'; for (const t of ['live_wallet_transfers', 'dbg_transfers', 'live_casino_accounts', 'dbg_accounts', 'live_bet_records', 'dbg_bet_records', 'game_sessions']) await q(`DELETE FROM ${t} WHERE ${mine}`, [`${TAG}%`]);
  await q("DELETE FROM game_launch_status WHERE provider_game_id LIKE '%tw-%'"); await q("DELETE FROM games WHERE slug LIKE $1 OR provider_game_id LIKE '%tw-%'", [`%${TAG.toLowerCase()}`]);
  await finish('গেম খোলা', () => q('DELETE FROM agents WHERE username = $1', [`${TAG}ag`]))(e);
});
