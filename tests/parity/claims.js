// tests/parity/claims.js
// পুরস্কার নেওয়া (server-rs/src/claims.rs): একই অবস্থার দুই ইউজার, একজন Rust-এ আর একজন Node-এ একই দাবি করে।
// উত্তর, পরের পাতার বার্তা, সেশনের ব্যালেন্স, আর ডাটাবেসের প্রতিটা বদলানো সারি হুবহু মিলতে হবে।
//   DATABASE_URL, SESSION_SECRET সার্ভারের সাথে এক; GATEWAY_URL ও NODE_URL চলমান সার্ভার। শুধু পরীক্ষার ডাটাবেসে চালান।
const http = require('http');
const crypto = require('crypto');
const { Pool } = require('pg');

const RUST = new URL(process.env.GATEWAY_URL || 'http://127.0.0.1:4200');
const NODE = new URL(process.env.NODE_URL || 'http://127.0.0.1:4201');
const SITE = new URL(process.env.PUBLIC_APP_URL || 'http://localhost:4200');
const pool = new Pool({ connectionString: process.env.DATABASE_URL, ssl: false, max: 6 });
const q = (sql, p) => pool.query(sql, p);
const TAG = `cl${Date.now().toString(36)}`;
const CSRF = 'ab'.repeat(24);
const TODAY = "(NOW() AT TIME ZONE 'Asia/Dhaka')::date";
let checks = 0; const failures = [];
const ok = (cond, label) => { checks++; if (!cond) failures.push(label); };

function send(base, method, path, { cookie, body, type, headers = {} } = {}) {
  return new Promise((resolve, reject) => {
    const h = { host: SITE.host, 'x-forwarded-proto': SITE.protocol.slice(0, -1) === 'https' ? 'https' : 'http', 'x-forwarded-for': '198.51.100.9', ...(cookie ? { cookie } : {}), ...(method === 'POST' ? { 'content-length': Buffer.byteLength(body || '') } : {}), ...(type ? { 'content-type': type } : {}), ...headers };
    const req = http.request({ host: base.hostname, port: base.port, method, path, agent: false, headers: h }, (res) => {
      const c = []; res.on('data', (d) => c.push(d)); res.on('end', () => resolve({ status: res.statusCode, headers: res.headers, body: Buffer.concat(c).toString(), rust: res.headers['content-security-policy'] === "default-src 'none'; frame-ancestors 'self'" }));
    });
    req.on('error', reject); req.end(body || undefined);
  });
}
const FORM = 'application/x-www-form-urlencoded';
const claim = (base, u, path, fields = {}, opt = {}) => send(base, 'POST', path, { cookie: u.cookie, body: new URLSearchParams({ _csrf: CSRF, ...fields }).toString(), type: FORM, ...opt, headers: { origin: SITE.origin, accept: 'text/html,application/xhtml+xml', ...(opt.headers || {}) } });

let n = 0;
async function newUser(over = {}, sess = {}) {
  const u = { username: `${TAG}${(n++).toString(36)}`, coins: '100.10', ...over }; const keys = Object.keys(u);
  const row = (await q(`INSERT INTO users (password, phone, ${keys.join(', ')}) VALUES ('x', $1, ${keys.map((_, i) => `$${i + 2}`).join(', ')}) RETURNING id, role, coins::text`, [`018${String(crypto.randomInt(1e8)).padStart(8, '0')}`, ...Object.values(u)])).rows[0];
  const sid = crypto.randomBytes(18).toString('base64url'); const ms = 30 * 86400000;
  await q("INSERT INTO user_sessions (sid, sess, expire) VALUES ($1, $2, NOW() + INTERVAL '1 hour')", [sid, JSON.stringify({ cookie: { originalMaxAge: ms, expires: new Date(Date.now() + ms).toISOString(), httpOnly: true, secure: process.env.NODE_ENV === 'production', sameSite: 'lax', path: '/' }, csrfSecret: CSRF, user: { id: row.id, role: row.role, coins: row.coins, username: 'x' }, langRestored: true, lang: 'bn', ...sess })]);
  const sig = crypto.createHmac('sha256', process.env.SESSION_SECRET).update(sid).digest('base64').replace(/=+$/, '');
  return { id: row.id, sid, cookie: `connect.sid=${encodeURIComponent(`s:${sid}.${sig}`)}` };
}

// ইউজারের সাথে জড়ানো সব টেবিল; id আলাদা হবেই, সময় শুধু আছে কি নেই
const TABLES = ['coin_transactions', 'notifications', 'deposit_turnovers', 'wheel_spins', 'daily_rewards', 'user_missions', 'mission_claims', 'user_daily_rewards', 'daily_losses', 'periodic_claims', 'loyalty_ledger', 'user_badges', 'streak_bonuses', 'free_bets', 'social_shares', 'vip_scratch_cards', 'vip_reward_history'];
async function snapshot(u) {
  const out = {};
  for (const t of TABLES) {
    out[t] = (await q(`SELECT to_jsonb(t) AS r FROM ${t} t WHERE user_id = $1 ORDER BY id`, [u.id])).rows.map(({ r }) => Object.fromEntries(Object.entries(r).filter(([k]) => !['id', 'user_id'].includes(k)).map(([k, v]) => [k, /_at$/.test(k) && v ? 'সময়' : v])));
  }
  out.users = (await q('SELECT coins::text, loyalty_points::text, last_bonus_date IS NOT NULL AS bonus FROM users WHERE id = $1', [u.id])).rows[0];
  const s = (await q("SELECT sess, expire - NOW() > INTERVAL '29 days' AS long FROM user_sessions WHERE sid = $1", [u.sid])).rows[0];
  out.session = { flash: s.sess.flash && Object.keys(s.sess.flash).length ? s.sess.flash : null, coins: s.sess.user.coins, csrf: s.sess.csrfSecret, lang: s.sess.lang, long: s.long };
  return out;
}
const VOLATILE = new Set(['date', 'connection', 'keep-alive', 'content-length', 'x-request-id', 'ratelimit-remaining', 'ratelimit-reset', 'etag', 'retry-after', 'content-security-policy', 'content-security-policy-report-only']);
const shape = (r) => JSON.stringify(Object.entries(r.headers).filter(([k]) => !VOLATILE.has(k)).map(([k, v]) => [k, k === 'set-cookie' ? v.map((c) => c.replace(/connect\.sid=[^;]+/, 'sid').replace(/Expires=[^;]+/, 'Expires')) : v]).sort());

/** setup(u) দিয়ে দুজনকে একই অবস্থায় এনে একই দাবি; times বার পরপর */
async function twins(label, path, { setup = async () => {}, fields, user, sess, times = 2, mask = (x) => x, opt } = {}) {
  const [a, b] = [await newUser(user, sess), await newUser(user, sess)];
  const [ia, ib] = [await setup(a), await setup(b)]; const p = (i) => (typeof path === 'function' ? path(i) : path);
  let last;
  for (let i = 0; i < times; i++) {
    const [ra, rb] = [await claim(RUST, a, p(ia), fields, opt), await claim(NODE, b, p(ib), fields, opt)];
    ok(ra.rust, `${label} #${i}: উত্তর দিয়েছে Node`);
    ok(ra.status === rb.status && mask(ra.body) === mask(rb.body), `${label} #${i}: ${ra.status} ${ra.body.slice(0, 250)} ≠ ${rb.status} ${rb.body.slice(0, 250)}`);
    ok(shape(ra) === shape(rb), `${label} #${i}: হেডার\n  Rust ${shape(ra)}\n  Node ${shape(rb)}`);
    const [sa, sb] = [await snapshot(a), await snapshot(b)];
    for (const k of Object.keys(sa)) ok(mask(JSON.stringify(sa[k])) === mask(JSON.stringify(sb[k])), `${label} #${i} ${k}:\n  Rust ${JSON.stringify(sa[k])}\n  Node ${JSON.stringify(sb[k])}`);
    last = { a: sa, b: sb, ra, rb };
    // পাতা খুললে বার্তা মুছে যায়; পরের দাবির আগে একই অবস্থা
    for (const u of [a, b]) await q("UPDATE user_sessions SET sess = jsonb_set(sess::jsonb, '{flash}', '{}')::json WHERE sid = $1", [u.sid]);
  }
  return { ...last, users: [a, b] };
}
const deposit = (u, amount = 100, at = 'NOW()', status = 'approved') => q(`INSERT INTO payment_requests (user_id, type, method, amount, status, updated_at) VALUES ($1,'deposit','bkash',$2,$3,${at})`, [u.id, amount, status]);
const paidOnce = (label, r, amount) => {
  for (const [who, s] of [['Rust', r.a], ['Node', r.b]]) {
    const sum = s.coin_transactions.reduce((t, x) => t + Number(x.amount), 0);
    ok(s.coin_transactions.length === 1 && Math.abs(Number(s.users.coins) - 100.1 - sum) < 1e-6 && (amount === undefined || sum === amount), `${label} ${who}: একবার ${amount ?? ''} টাকা হওয়ার কথা, হয়েছে ${JSON.stringify(s.coin_transactions)} ব্যালেন্স ${s.users.coins}`);
  }
};
const unpaid = (label, r) => { for (const s of [r.a, r.b]) ok(s.coin_transactions.length === 0 && s.users.coins === '100.10', `${label}: টাকা যোগ হয়েছে`); };

(async () => {
  // ---- লাল খাম ও সোনার ডিম: ডিপোজিট ১০০ হলে সীমা ৫, তাই অঙ্ক নিশ্চিত ----
  const egg = (s) => s.replace(/"reveal":\[[^\]]*\]/, '"reveal":[]');
  for (const [path, opt] of [['/profile/daily-rewards/red-packet/claim', {}], ['/profile/daily-rewards/golden-egg/claim', { fields: { pickedIndex: '3' }, mask: egg }]]) {
    unpaid(path, await twins(`${path} ডিপোজিট নেই`, path, { ...opt, times: 1 }));
    unpaid(path, await twins(`${path} গতকালের ডিপোজিট`, path, { ...opt, times: 1, setup: (u) => deposit(u, 100, "(date_trunc('day', NOW() AT TIME ZONE 'Asia/Dhaka') AT TIME ZONE 'Asia/Dhaka') - INTERVAL '1 second'") }));
    paidOnce(path, await twins(path, path, { ...opt, setup: deposit }), 5);
    paidOnce(path, await twins(`${path} ছোট ডিপোজিট`, path, { ...opt, setup: (u) => deposit(u, 20) }), 3);
    paidOnce(path, await twins(`${path} আগে চাকায় ৫`, path, { ...opt, times: 1, setup: async (u) => { await deposit(u, 160); await q(`INSERT INTO wheel_spins (user_id, spin_date, prize) VALUES ($1, ${TODAY}, 5)`, [u.id]); } }), 3);
    await twins(`${path} en`, path, { ...opt, sess: { lang: 'en' }, setup: deposit });
  }
  const e = await twins('ডিম JSON', '/profile/daily-rewards/golden-egg/claim', { times: 1, setup: deposit, mask: egg, opt: { body: '{"pickedIndex":7}', type: 'application/json', headers: { 'x-csrf-token': CSRF, accept: '*/*' } } });
  const reveal = JSON.parse(e.ra.body).reveal; ok(reveal.length === 8 && reveal[7] === 5 && reveal.slice(0, 7).every((x) => Number.isInteger(x) && x >= 80 && x <= 999), `ডিমের অন্য ঘর: ${reveal}`);
  for (const pickedIndex of ['8', '99', '0']) await twins(`ডিম ঘর ${pickedIndex}`, '/profile/daily-rewards/golden-egg/claim', { times: 1, setup: deposit, mask: egg, fields: { pickedIndex } });

  // ---- চাকা: ফল দৈব, তাই প্রতিটা ফল নিজের সাথে মেলে কি না ----
  const WHEEL = [0, 5, 0, 7, 10, 0, 13, 50, 15, 0, 20, 90];
  await twins('চাকা বন্ধ', '/profile/wheel/spin', { times: 1 });
  for (let i = 0; i < 12; i++) {
    const u = await newUser(); await deposit(u, 220); const r = await claim(RUST, u, '/profile/wheel/spin'); const j = JSON.parse(r.body); const s = await snapshot(u); const prize = WHEEL[j.index];
    ok(r.rust && j.success && Object.keys(j).length === 2 && s.wheel_spins.length === 1 && s.wheel_spins[0].prize === prize && ([50, 90].includes(prize) || prize <= 11), `চাকা: ${r.body} ${JSON.stringify(s.wheel_spins)}`);
    ok(Number(s.users.coins) === 100.1 + prize && s.coin_transactions.length === (prize ? 1 : 0) && s.deposit_turnovers.length === (prize ? 1 : 0) && (!prize || Number(s.deposit_turnovers[0].required) === prize * 5) && s.notifications.length === 1, `চাকার টাকা: ${prize} ${JSON.stringify(s)}`);
    const [ra, rb] = [await send(RUST, 'GET', '/profile/wheel/result', { cookie: u.cookie }), await send(NODE, 'GET', '/profile/wheel/result', { cookie: u.cookie })];
    ok(ra.rust && ra.body === rb.body && JSON.parse(ra.body).prize === prize, `চাকার ফল: ${ra.body} ≠ ${rb.body}`);
    const again = [await claim(RUST, u, '/profile/wheel/spin'), await claim(NODE, u, '/profile/wheel/spin')]; ok(again[0].body === again[1].body && !JSON.parse(again[0].body).success, `দ্বিতীয় স্পিন: ${again[0].body} ≠ ${again[1].body}`);
  }

  // ---- খোলা পাতায় (Socket.IO) সাথে সাথে নোটিফিকেশন আসে ----
  const live = await newUser(); await deposit(live, 220);
  const sock = require('socket.io-client').io(RUST.origin, { transports: ['websocket'], extraHeaders: { cookie: live.cookie, origin: SITE.origin, 'x-forwarded-proto': SITE.protocol.slice(0, -1) }, reconnection: false });
  const got = new Promise((res) => { const out = {}; const done = (k) => (v) => { out[k] = v; if (out.note && out.badges) res(out); }; sock.on('notification', done('note')); sock.on('badges:update', done('badges')); setTimeout(() => res(out), 8000); });
  await new Promise((res, rej) => { sock.on('connect', res); sock.on('connect_error', rej); }); await new Promise((r) => setTimeout(r, 500));
  await claim(RUST, live, '/profile/wheel/spin'); const push = await got; sock.close();
  ok(push.note && /লাকি হুইল/.test(push.note.title) && push.badges && push.badges.reward === 1, `সকেটে নোটিফিকেশন আসেনি: ${JSON.stringify(push)}`);

  // ---- মিশন ----
  const mission = async (period, over = {}) => (await q(`INSERT INTO mission_defs (title, target_type, target_value, reward, period, start_date, end_date, active) VALUES ($1,$2,$3,$4,$5,${TODAY} - 3,${TODAY} + 3,true) RETURNING id`, [`${TAG} "মিশন"`, over.type || 'bet_count', over.target || 5, over.reward || 40, period])).rows[0].id;
  const progress = (u, day, count, turnover = 0, claimed = null) => q(`INSERT INTO user_missions (user_id, mission_date, bet_count, turnover, claimed_ids) VALUES ($1, ${day}, $2, $3, $4)`, [u.id, count, turnover, claimed]);
  const big = await mission('daily', { reward: 90 });
  for (const [period, day] of [['daily', TODAY], ['weekly', `date_trunc('week', ${TODAY})::date`], ['special', `${TODAY} - 2`]]) {
    const id = await mission(period); const byMoney = await mission(period, { type: 'turnover', target: 500.5 }); const path = `/profile/missions/claim/${id}`;
    unpaid(period, await twins(`${period} অগ্রগতি নেই`, path, { times: 1, setup: deposit }));
    unpaid(period, await twins(`${period} অসম্পূর্ণ`, path, { times: 1, setup: async (u) => { await deposit(u); await progress(u, day, 4); } }));
    unpaid(period, await twins(`${period} ডিপোজিট নেই`, path, { times: 1, setup: (u) => progress(u, day, 9) }));
    paidOnce(period, await twins(period, path, { setup: async (u) => { await deposit(u); await progress(u, day, 5); } }), 40);
    paidOnce(period, await twins(`${period} টাকায়`, `/profile/missions/claim/${byMoney}`, { sess: { lang: 'en' }, setup: async (u) => { await deposit(u); await progress(u, day, 0, '500.50'); } }), 40);
  }
  paidOnce('দৈনিক মিশনের সীমা', await twins('দৈনিক মিশনের সীমা', `/profile/missions/claim/${await mission('daily')}`, { setup: async (u) => { await deposit(u); await progress(u, TODAY, 50, 0, [big]); } }), 10);
  await twins('মিশন নেই', '/profile/missions/claim/2147483647', { times: 1, setup: deposit });

  // ---- দৈনিক ধাপ, শেয়ার, লগইন বোনাস ----
  const tier = (u, turnover, claimed = false) => q(`INSERT INTO user_daily_rewards (user_id, reward_date, sports_turnover, claimed) VALUES ($1, ${TODAY}, $2, $3)`, [u.id, turnover, claimed]);
  const tiers = (await q('SELECT min_turnover::text AS min, bonus_amount AS bonus FROM daily_reward_tiers ORDER BY min_turnover')).rows;
  await twins('ধাপ: ডিপোজিট নেই', '/profile/rewards/claim', { times: 1 }); await twins('ধাপ: বাজি নেই', '/profile/rewards/claim', { times: 1, setup: deposit });
  await twins('ধাপ: কম', '/profile/rewards/claim', { times: 1, setup: async (u) => { await deposit(u); await tier(u, '0.01'); } });
  for (const t of tiers) paidOnce('ধাপ', await twins(`ধাপ ${t.min}`, '/profile/rewards/claim', { setup: async (u) => { await deposit(u); await tier(u, t.min, null); } }), t.bonus);
  await twins('শেয়ার: ডিপোজিট নেই', '/profile/share/claim', { times: 1 }); paidOnce('শেয়ার', await twins('শেয়ার', '/profile/share/claim', { setup: deposit }), 20);
  await twins('লগইন বোনাস: ডিপোজিট নেই', '/coins/daily-bonus', { times: 1 }); paidOnce('লগইন বোনাস', await twins('লগইন বোনাস', '/coins/daily-bonus', { setup: deposit }), 100);
  paidOnce('লগইন বোনাস, গতকালও নিয়েছে', await twins('লগইন বোনাস গতকাল', '/coins/daily-bonus', { setup: async (u) => { await deposit(u); await q(`UPDATE users SET last_bonus_date = (date_trunc('day', NOW() AT TIME ZONE 'Asia/Dhaka') AT TIME ZONE 'Asia/Dhaka') - INTERVAL '1 second' WHERE id = $1`, [u.id]); } }), 100);

  // ---- ক্যাশব্যাক, সাপ্তাহিক, মাসিক ----
  const loss = (u, day, cat, bet, win, claimed = false) => q(`INSERT INTO daily_losses (user_id, loss_date, category, total_bet, total_win, cashback_claimed) VALUES ($1, ${day}, $2, $3, $4, $5)`, [u.id, cat, bet, win, claimed]);
  const bet = (u, stake, status, extra = {}) => q(`INSERT INTO bets (user_id, stake, odd, status, bet_type, side, liability, potential_payout, settled_at) VALUES ($1,$2,$3,$4,$5::varchar,$5::varchar,$6,$7,((${TODAY} - 1)::timestamp AT TIME ZONE 'Asia/Dhaka') + INTERVAL '6 hours')`, [u.id, stake, extra.odd || 2.35, status, extra.type || 'back', extra.liability || 0, extra.payout || 0]);
  const CB = '/profile/cashback/claim';
  for (const category of ['casino', 'live']) {
    await twins(`${category}: খেলেনি`, CB, { times: 1, fields: { category } });
    await twins(`${category}: লোকসান নেই`, CB, { times: 1, fields: { category }, setup: (u) => loss(u, `${TODAY} - 1`, category, 100, 100) });
    await twins(`${category}: কম`, CB, { times: 1, fields: { category }, setup: (u) => loss(u, `${TODAY} - 1`, category, '199.99', 0) });
    paidOnce(category, await twins(category, CB, { fields: { category }, setup: (u) => loss(u, `${TODAY} - 1`, category, '1234.56', '200.10', null) }), 51);
  }
  paidOnce('স্পোর্টস', await twins('স্পোর্টস', CB, { setup: async (u) => { await bet(u, 3000, 'lost'); await bet(u, 101, 'won'); await bet(u, 100, 'won', { payout: 260 }); await bet(u, 50, 'lost', { type: 'lay', liability: 700 }); } }), 170); // (3901 − 497.35) × ৫%
  await twins('স্পোর্টস খেলেনি', CB, { times: 1, fields: { category: 'sports' } }); await twins('অচেনা ভাগ', CB, { times: 1, fields: { category: 'x' } });
  await twins('সাপ্তাহিক: ডিপোজিট নেই', '/profile/periodic/weekly', { times: 1 }); await twins('সাপ্তাহিক: কম', '/profile/periodic/weekly', { times: 1, setup: deposit });
  for (const [bets, pay] of [[12000, 60], [500000, 500]]) paidOnce('সাপ্তাহিক', await twins(`সাপ্তাহিক ${bets}`, '/profile/periodic/weekly', { setup: async (u) => { await deposit(u); await loss(u, `${TODAY} - 7`, 'casino', bets, 100); } }), pay);
  await twins('মাসিক: ডিপোজিট নেই', '/profile/periodic/monthly', { times: 1 }); await twins('মাসিক: কম', '/profile/periodic/monthly', { times: 1, setup: deposit });
  const LAST = "(date_trunc('month', NOW() AT TIME ZONE 'Asia/Dhaka') - INTERVAL '1 day')::date";
  for (const [bets, pay] of [[50000, 250], [200000, 1000], [5000000, 1000]]) paidOnce('মাসিক', await twins(`মাসিক ${bets}`, '/profile/periodic/monthly', { setup: async (u) => { await deposit(u); await loss(u, LAST, 'casino', bets, 0); } }), pay);

  // ---- পয়েন্ট, ব্যাজ, টানা জয়, ফ্রি বেট, VIP কার্ড ----
  for (const [points, have, pay] of [['99', 500, 0], ['100', '99.99', 0], ['100', 100, 10], ['155', '200.5', 15]]) {
    const r = await twins(`পয়েন্ট ${points}/${have}`, '/profile/loyalty/redeem', { fields: { points }, user: { loyalty_points: have } }); if (pay) paidOnce('পয়েন্ট', r, pay); else unpaid('পয়েন্ট', r);
  }
  const badge = (code, reward) => async (u) => { await deposit(u); await q('INSERT INTO user_badges (user_id, badge_code, reward) VALUES ($1,$2,$3)', [u.id, code, reward]); };
  for (const [code] of [['first_bet'], ['bet_50'], ['bet_500'], ['first_deposit'], ['deposit_10k'], ['turnover_100k'], ['streak_5'], ['vip_silver'], ['vip_gold'], ['referrer'], ['referrer_10']]) paidOnce(code, await twins(`ব্যাজ ${code}`, `/profile/badges/${code}/claim`, { setup: badge(code, '20.50'), sess: { lang: 'en' } }), 20.5);
  await twins('ব্যাজ নেই', '/profile/badges/bet_50/claim', { times: 1, setup: deposit }); await twins('অচেনা ব্যাজ', '/profile/badges/nope/claim', { times: 1 }); await twins('ব্যাজে টাকা নেই', '/profile/badges/bet_50/claim', { times: 1, setup: badge('bet_50', 0) });
  await twins('ব্যাজ: ডিপোজিট নেই', '/profile/badges/bet_50/claim', { times: 1, setup: (u) => q("INSERT INTO user_badges (user_id, badge_code, reward) VALUES ($1,'bet_50',100)", [u.id]) });
  const row = (sql) => async (u) => (await q(`${sql} RETURNING id`, [u.id])).rows[0].id;
  for (const amount of [0.05, 2.5, 5]) paidOnce('টানা জয়', await twins(`টানা জয় ${amount}`, (id) => `/profile/streak/claim/${id}`, { setup: row(`INSERT INTO streak_bonuses (user_id, streak, amount) VALUES ($1, 6, ${amount})`) }), amount);
  paidOnce('ফ্রি বেট', await twins('ফ্রি বেট', (id) => `/profile/freebet/claim/${id}`, { setup: row("INSERT INTO free_bets (user_id, amount, reason) VALUES ($1, 30, 'first_deposit')") }), 30);
  paidOnce('ফ্রি বেট ২', await twins('ফ্রি বেট অন্য', (id) => `/profile/freebet/claim/${id}`, { setup: row("INSERT INTO free_bets (user_id, amount, reason) VALUES ($1, 45, 'gift')") }), 45);
  for (const name of ["'গোল্ড'", 'NULL']) paidOnce('VIP কার্ড', await twins(`VIP কার্ড ${name}`, (id) => `/profile/vip/scratch/${id}`, { setup: row(`INSERT INTO vip_scratch_cards (user_id, to_level, level_name, amount) VALUES ($1, 2, ${name}, 150.75)`) }), 150.75);
  const theirs = await row('INSERT INTO streak_bonuses (user_id, streak, amount) VALUES ($1, 3, 5)')(await newUser());
  unpaid('অন্যের বোনাস', await twins('অন্যের বোনাস', `/profile/streak/claim/${theirs}`, { times: 1 })); await twins('কার্ড নেই', '/profile/vip/scratch/2147483647', { times: 1 });

  // ---- অ্যাডমিনের বসানো টার্নওভার ----
  const KEYS = ['turnover_multiplier', 'turnover_expiry_hours', 'free_bet_turnover_multiplier']; const before = (await q('SELECT key, value FROM site_settings WHERE key = ANY($1)', [KEYS])).rows;
  const set = async (values) => { await q('DELETE FROM site_settings WHERE key = ANY($1)', [KEYS]); for (const [k, v] of Object.entries(values)) await q('INSERT INTO site_settings (key, value) VALUES ($1,$2)', [k, v]); };
  for (const values of [{ turnover_multiplier: '7.5', turnover_expiry_hours: '24' }, { turnover_multiplier: '0', turnover_expiry_hours: 'x' }, { turnover_multiplier: '-3' }, { turnover_multiplier: '' }]) { await set(values); await twins(`সেটিং ${JSON.stringify(values)}`, '/profile/share/claim', { times: 1, setup: deposit }); }
  await set(Object.fromEntries(before.map((b) => [b.key, b.value])));

  // ---- একসাথে অনেক অনুরোধ, দুই সার্ভার মিলিয়ে: একবারই টাকা ----
  for (const [path, prepare] of [['/profile/share/claim', deposit], ['/profile/daily-rewards/red-packet/claim', deposit], ['/coins/daily-bonus', deposit], ['/profile/periodic/weekly', async (u) => { await deposit(u); await loss(u, TODAY, 'live', 50000, 0); }], [CB, (u) => bet(u, 9000, 'lost')], ['/profile/badges/bet_50/claim', badge('bet_50', 100)]]) {
    const u = await newUser(); await prepare(u);
    await Promise.all(Array.from({ length: 10 }, (_, i) => claim(i % 2 ? NODE : RUST, u, path))); const s = await snapshot(u);
    ok(s.coin_transactions.length === 1 && s.deposit_turnovers.length === 1 && Math.abs(Number(s.users.coins) - 100.1 - Number(s.coin_transactions[0].amount)) < 1e-6, `একসাথে ${path}: ${s.coin_transactions.length} বার, ব্যালেন্স ${s.users.coins}`);
  }

  // ---- যা Rust নেয় না: সব Node-এ যায়, টাকা নড়ে না ----
  const v = await newUser(); await deposit(v); const P = '/profile/share/claim'; const good = `_csrf=${CSRF}`;
  const cases = [
    ['টোকেন নেই', { body: '' }, 403], ['ভুল টোকেন', { body: `_csrf=${'cd'.repeat(24)}` }, 403], ['ছোট টোকেন', { body: '_csrf=ab' }, 403],
    ['অন্য সাইট', { body: good, headers: { origin: 'https://evil.example' } }, 403], ['Origin: null', { body: good, headers: { origin: 'null' } }, 403],
  ];
  for (const [label, opt, status] of cases) { const r = await claim(RUST, v, P, {}, opt); ok(!r.rust && r.status === status, `${label}: ${r.rust ? 'Rust' : 'Node'} ${r.status}`); }
  const anon = await send(RUST, 'POST', P, { body: good, type: FORM }); ok(!anon.rust && anon.status === 403, `লগইন ছাড়া: ${anon.status}`);
  unpaid('বাতিল অনুরোধ', { a: await snapshot(v), b: await snapshot(v) });
  const banned = await newUser({ is_banned: true }); await deposit(banned); const br = await claim(RUST, banned, P); ok(!br.rust && (await q('SELECT 1 FROM coin_transactions WHERE user_id = $1', [banned.id])).rowCount === 0, 'ব্যান ইউজার টাকা পেয়েছে');
  const odd = await claim(RUST, v, P, { x: '1' }); ok(!odd.rust, 'অচেনা ঘর Rust নিয়েছে'); ok((await snapshot(v)).coin_transactions.length === 1, 'বডিসহ অনুরোধ Node-এ পৌঁছায়নি');

  // ---- সীমা: মিনিটে ১০ ----
  const many = await newUser(); const seen = []; for (let i = 0; i < 12; i++) { const r = await claim(RUST, many, P); seen.push(r.status); await q("UPDATE user_sessions SET sess = (sess::jsonb - 'flash')::json WHERE sid = $1", [many.sid]); if (i === 11) ok(r.rust && r.headers['retry-after'] && JSON.parse(r.body).ok === false, `সীমার উত্তর: ${r.body}`); }
  ok(seen.join() === [...Array(10).fill(302), 429, 429].join(), `সীমা: ${seen}`);
  const nm = await newUser(); let nr; for (let i = 0; i < 11; i++) nr = await claim(NODE, nm, P); const rr = await claim(RUST, many, P); ok(nr.status === 429 && nr.body === rr.body && shape(nr) === shape(rr), `৪২৯ আলাদা:\n  Rust ${rr.body} ${shape(rr)}\n  Node ${nr.body} ${shape(nr)}`);
})().catch((e) => failures.push(e.stack)).finally(async () => {
  const ids = (await q('SELECT id FROM users WHERE username LIKE $1', [`${TAG}%`])).rows.map((r) => r.id);
  for (const t of [...TABLES, 'bets', 'payment_requests']) await q(`DELETE FROM ${t} WHERE user_id = ANY($1)`, [ids]).catch((e) => failures.push(`মোছা ${t}: ${e.message}`));
  await q("DELETE FROM user_sessions WHERE (sess->'user'->>'id')::int = ANY($1)", [ids]); await q('DELETE FROM users WHERE id = ANY($1)', [ids]).catch((e) => failures.push(`মোছা: ${e.message}`));
  await q('DELETE FROM mission_defs WHERE title LIKE $1', [`${TAG}%`]); await pool.end();
  console.log(`পুরস্কার নেওয়া: ${checks}টা যাচাই, অমিল ${failures.length}`); failures.slice(0, 20).forEach((f) => console.error(`✗ ${f}`));
  process.exit(failures.length ? 1 : 0);
});
