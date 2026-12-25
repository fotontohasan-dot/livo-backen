// একক বাজি ও অ্যাকুমুলেটরের একই নিয়ম; মার্কেট/ম্যাচ বাতিলে অ্যাকুমুলেটর; হাতে ম্যাচ খোলা; সর্বোচ্চ জয়; মেয়াদ শেষে পয়সার হিসাব।
const { pool } = require('../../db');
const queue = require('../../services/queue');
const handlers = {};
const register = queue.registerHandler;
queue.registerHandler = (t, fn) => { handlers[t] = fn; return register(t, fn); };
require('../../services/queueHandlers');
queue.registerHandler = register;
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { confirmAdmin2FA } = require('../helpers/admin2fa');
const { placeAccumulator, getOpenMarkets } = require('../../services/accumulator');
const { ensureDefaultMarkets } = require('../../services/autoMarkets');
const settings = require('../../services/settings');
const bt = require('../../utils/businessTime');

const TITLE = 'BetRules';
async function makeUser(coins) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const u = await pool.query('UPDATE users SET coins = $1 WHERE username = $2 RETURNING id', [coins, username]);
  return { agent, token, id: u.rows[0].id };
}
const post = (u, path, body, headers = {}) => {
  let r = u.agent.post(path).set('X-CSRF-Token', u.token);
  Object.entries(headers).forEach(([k, v]) => { r = r.set(k, v); });
  return r.type('form').send(body);
};
async function makeLeg(odds = { A: 2, B: 2 }, { start = null, status = 'upcoming', provider = null, runnerStatus = null } = {}) {
  const m = (await pool.query(
    `INSERT INTO matches (title, team_a, team_b, sport, status, provider, external_id, synced_at, start_time)
     VALUES ($1,'Alpha','Beta','cricket',$2,$3,$4,NOW(), CASE WHEN $5::int IS NULL THEN NULL ELSE (NOW() AT TIME ZONE 'UTC') + $5::int * INTERVAL '1 minute' END) RETURNING id`,
    [TITLE, status, provider, provider ? `x${Date.now()}${Math.random()}` : null, start])).rows[0].id;
  const k = (await pool.query(
    `INSERT INTO markets (match_id, type, name, odds, status, runner_status) VALUES ($1,'bookmaker','Bookmaker',$2,'open',$3) RETURNING id`,
    [m, JSON.stringify(odds), runnerStatus && JSON.stringify(runnerStatus)])).rows[0].id;
  return { match_id: m, market_id: k, runner: 'A' };
}
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins);
const acca = async (id) => (await pool.query('SELECT * FROM accumulators WHERE id = $1', [id])).rows[0];
const market = async (id) => (await pool.query('SELECT * FROM markets WHERE id = $1', [id])).rows[0];
const setSetting = async (key, value) => {
  await pool.query("INSERT INTO site_settings (key, value) VALUES ($1,$2) ON CONFLICT (key) DO UPDATE SET value = $2", [key, value]);
};
const effects = async (ref) => (await pool.query('SELECT step FROM effect_log WHERE ref = $1', [ref])).rows.map((r) => r.step);
async function until(fn) { for (let i = 0; i < 100; i++) { if (await fn()) return; await new Promise((r) => setTimeout(r, 50)); } throw new Error('timeout'); }

let admin; let user;
beforeAll(async () => {
  user = await makeUser(100000);
  admin = await makeUser(0);
  await pool.query("UPDATE users SET role='admin', role_key='super_admin' WHERE id=$1", [admin.id]);
  await confirmAdmin2FA(admin.agent, admin.id);
}, 60000);
afterAll(async () => {
  await pool.query("DELETE FROM site_settings WHERE key = 'max_win'");
  await pool.query('UPDATE matches SET status = $2 WHERE title = $1', [TITLE, 'finished']);
});

describe('কখন বাজি নেওয়া হয়', () => {
  test('হাতে তৈরি ম্যাচ শুরুর সময় হলে একক ও অ্যাকুমুলেটর দুটোই বন্ধ; আগে খোলা; প্রোভাইডারের ম্যাচে এই নিয়ম নেই', async () => {
    const past = await makeLeg(undefined, { start: -1 });
    const soon = await makeLeg(undefined, { start: 60 });
    const feed = await makeLeg(undefined, { start: -30, status: 'live', provider: 'rules_test' });
    const single = (leg) => post(user, `/matches/${leg.match_id}/bet`, { market_id: leg.market_id, runner: 'A', stake: '100' });
    const closed = await single(past);
    expect([closed.status, closed.body.code]).toEqual([409, 'MATCH_CLOSED']);
    expect((await single(soon)).body.success).toBe(true);
    expect((await single(feed)).body.success).toBe(true);
    expect((await placeAccumulator(user.id, 100, [past, soon])).code).toBe('MATCH_CLOSED');
    const listed = (await getOpenMarkets()).map((m) => m.match_id);
    expect(listed).not.toContain(past.match_id);
    expect((await user.agent.get(`/matches/${past.match_id}`)).text).toContain('market-suspended"');
  });

  test('সাসপেন্ড করা রানার অ্যাকুমুলেটরেও নেওয়া যায় না', async () => {
    const before = await coins(user.id);
    const r = await placeAccumulator(user.id, 100, [await makeLeg(undefined, { runnerStatus: { A: 'suspended' } }), await makeLeg()]);
    expect(r).toMatchObject({ success: false, code: 'RUNNER_SUSPENDED' });
    expect(await coins(user.id)).toBe(before);
  });

  test('একই স্লিপ দুবার বা একসাথে পাঠালে একটাই অ্যাকুমুলেটর, একবারই টাকা কাটে', async () => {
    const legs = [await makeLeg(), await makeLeg()];
    const before = await coins(user.id);
    const send = () => post(user, '/accumulator/place', { stake: '100', selections: JSON.stringify(legs) }, { 'Idempotency-Key': `acca-${legs[0].market_id}-key` });
    const rs = await Promise.all([send(), send(), send()]);
    rs.push(await send());
    expect(rs.map((r) => r.body.success)).toEqual([true, true, true, true]);
    expect(rs.filter((r) => !/success":true/.test(r.text))).toEqual([]);
    expect((await pool.query('SELECT 1 FROM accumulator_selections WHERE market_id = $1', [legs[0].market_id])).rowCount).toBe(1);
    expect(before - await coins(user.id)).toBe(100);
  });

  test('সর্বোচ্চ জয়ের বেশি হলে একক ও অ্যাকুমুলেটর দুটোই ফেরত, টাকা কাটে না', async () => {
    const legs = [await makeLeg({ A: 20, B: 2 }), await makeLeg({ A: 20, B: 2 })];
    const before = await coins(user.id);
    await setSetting('max_win', '5000');
    const s = await post(user, `/matches/${legs[0].match_id}/bet`, { market_id: legs[0].market_id, runner: 'A', stake: '251' });
    expect([s.status, s.body.code]).toEqual([400, 'MAX_WIN']);
    expect(s.body.message).toContain('5000');
    expect((await placeAccumulator(user.id, 100, legs)).code).toBe('MAX_WIN');
    expect(await coins(user.id)).toBe(before);
    expect((await post(user, `/matches/${legs[0].match_id}/bet`, { market_id: legs[0].market_id, runner: 'A', stake: '250' })).body.success).toBe(true);
    await pool.query("DELETE FROM site_settings WHERE key = 'max_win'");
    expect(settings.DEFAULTS ? settings.DEFAULTS.max_win : '1000000').toBe('1000000');
  });
});

describe('মার্কেট/ম্যাচ বাতিল ও অ্যাকুমুলেটর', () => {
  const place = async (legs, stake = 100) => (await placeAccumulator(user.id, stake, legs)).accaId;

  test('এক লেগ বাতিল: বাকি অডসে আবার হিসাব; পরে জিতলে সেই টাকা', async () => {
    const legs = [await makeLeg({ A: 2, B: 2 }), await makeLeg({ A: 3, B: 2 }), await makeLeg({ A: 1.5, B: 2 })];
    const id = await place(legs);
    expect(Number((await acca(id)).potential_win)).toBe(990); // 9.00 × ১১০%
    const v = await post(admin, `/admin/markets/${legs[1].market_id}/void`, {});
    expect(v.status).toBeLessThan(400);
    expect((await market(legs[1].market_id)).status).toBe('void');
    expect(await acca(id)).toMatchObject({ status: 'pending' });
    expect(Number((await acca(id)).potential_win)).toBe(300); // 3.00, ২ লেগে বুস্ট নেই
    const before = await coins(user.id);
    for (const leg of [legs[0], legs[2]]) await post(admin, `/admin/markets/${leg.market_id}/settle`, { winning_runner: 'A' });
    expect((await acca(id)).status).toBe('won');
    expect(await coins(user.id) - before).toBe(300);
  });

  test('বাকি সব লেগ আগেই জেতা থাকলে শেষ লেগ বাতিলেই পেআউট; হারা অ্যাকুমুলেটর হারাই থাকে', async () => {
    const legs = [await makeLeg({ A: 2, B: 2 }), await makeLeg({ A: 3, B: 2 })];
    const won = await place(legs);
    const lost = (await placeAccumulator(user.id, 100, [{ ...legs[0], runner: 'B' }, legs[1]])).accaId;
    await post(admin, `/admin/markets/${legs[0].market_id}/settle`, { winning_runner: 'A' });
    const before = await coins(user.id);
    await post(admin, `/admin/markets/${legs[1].market_id}/void`, {});
    expect((await acca(won)).status).toBe('won');
    expect((await acca(lost)).status).toBe('lost');
    expect(await coins(user.id) - before).toBe(200);
  });

  test('ম্যাচ বাতিলে সব লেগ গেলে পুরো স্টেক ফেরত একবারই, আর গোনা VIP/পয়েন্টও ফেরত', async () => {
    const legs = [await makeLeg(), await makeLeg()];
    const start = await coins(user.id);
    const id = await place(legs);
    await until(async () => (await effects(`acca:${id}`)).includes('points'));
    const vip = async () => Number((await pool.query('SELECT total_turnover FROM users WHERE id = $1', [user.id])).rows[0].total_turnover);
    const counted = await vip();
    for (const leg of legs) expect((await post(admin, `/admin/matches/${leg.match_id}/cancel`, {})).status).toBeLessThan(400);
    await post(admin, `/admin/matches/${legs[0].match_id}/cancel`, {});
    expect((await acca(id)).status).toBe('void');
    expect(await coins(user.id)).toBe(start);
    const refunds = await pool.query("SELECT 1 FROM coin_transactions WHERE user_id = $1 AND type = 'accumulator_void' AND created_at > NOW() - INTERVAL '5 minutes'", [user.id]);
    expect(refunds.rowCount).toBe(1);
    const job = (await pool.query("SELECT payload FROM job_queue WHERE type = 'acca_bet_reversal' AND (payload->>'accaId')::int = $1", [id])).rows;
    expect(job.length).toBe(1);
    await handlers.acca_bet_reversal(job[0].payload);
    await handlers.acca_bet_reversal(job[0].payload); // দ্বিতীয়বার কিছু হয় না
    expect(counted - await vip()).toBe(100);
  });
});

describe('হাতে ম্যাচ ও মার্কেট খোলা', () => {
  test('নতুন ম্যাচে মার্কেট বন্ধ থাকে; অডস ছাড়া খোলে না; অডস সেভ করে খুললে বাজি হয়; ফর্মের সময় বাংলাদেশ সময়', async () => {
    const team = `T${Date.now()}`;
    await post(admin, '/admin/matches/add', { title: TITLE, sport: 'football', team_a: team, team_b: 'Beta', start_time: '2031-03-05T20:30' });
    const m = (await pool.query("SELECT id, to_char(start_time, 'YYYY-MM-DD HH24:MI') AS at FROM matches WHERE team_a = $1", [team])).rows[0];
    expect(m.at).toBe('2031-03-05 14:30');
    const mk = (await pool.query("SELECT * FROM markets WHERE match_id = $1 AND name = 'Match Winner'", [m.id])).rows[0];
    expect((await pool.query("SELECT 1 FROM markets WHERE match_id = $1 AND status <> 'closed'", [m.id])).rowCount).toBe(0);

    await post(admin, `/admin/markets/${mk.id}/toggle`, {});
    expect((await market(mk.id)).status).toBe('closed');
    await post(admin, `/admin/markets/${mk.id}/odds`, { odd_0: '1.6', odd_1: '1' });
    expect((await market(mk.id)).odds).toEqual({});
    await post(admin, `/admin/markets/${mk.id}/odds`, { odd_0: '1.6', odd_1: '2.35' });
    expect((await market(mk.id)).odds).toEqual({ 0: 1.6, 1: 2.35 });
    const page = (await admin.agent.get(`/admin/markets/${m.id}`)).text;
    expect(page).toContain('name="odd_1" value="2.35"');
    expect(page).toContain('name="odd_draw"'); // 1X2
    await post(admin, `/admin/markets/${mk.id}/toggle`, {});
    expect((await market(mk.id)).status).toBe('open');
    expect((await post(user, `/matches/${m.id}/bet`, { market_id: mk.id, runner: '1', stake: '100' })).body).toMatchObject({ success: true, potentialPayout: 235 });
  });

  test('প্রোভাইডারের ম্যাচে নিজে থেকে মার্কেট হয় না, অডসও হাতে বদলায় না; বাতিল বা শেষ ম্যাচের মার্কেট খোলে না', async () => {
    const feed = await makeLeg(undefined, { status: 'live', provider: 'rules_test' });
    expect(await ensureDefaultMarkets(feed.match_id)).toBe(false);
    await post(admin, `/admin/markets/${feed.market_id}/odds`, { odd_A: '9', odd_B: '9' });
    expect((await market(feed.market_id)).odds).toEqual({ A: 2, B: 2 });

    const leg = await makeLeg();
    await post(admin, `/admin/markets/${leg.market_id}/void`, {});
    await post(admin, `/admin/markets/${leg.market_id}/toggle`, {});
    expect((await market(leg.market_id)).status).toBe('void');
    const done = await makeLeg(undefined, { status: 'finished' });
    await pool.query("UPDATE markets SET status = 'suspended' WHERE id = $1", [done.market_id]);
    await post(admin, `/admin/markets/${done.market_id}/toggle`, {});
    expect((await market(done.market_id)).status).toBe('suspended');
  });

  test('parseLocalDateTime ভুল তারিখ নেয় না', () => {
    expect(bt.parseLocalDateTime('2026-12-25T06:00').toISOString()).toBe('2026-12-25T00:00:00.000Z');
    for (const bad of ['', '2026-02-30T10:00', '2026-01-01T25:00', 'x']) expect(bt.parseLocalDateTime(bad)).toBeNull();
  });
});

test('মেয়াদ শেষের বোনাস ব্যালেন্সের পয়সার বেশি কাটে না, তাই মার্কেট সেটেল আটকায় না', async () => {
  const u = await makeUser(110.6);
  const leg = await makeLeg();
  expect((await post(u, `/matches/${leg.match_id}/bet`, { market_id: leg.market_id, runner: 'A', stake: '100' })).body.success).toBe(true);
  await pool.query(
    `INSERT INTO deposit_turnovers (user_id, deposit_amount, bonus_amount, required, status, expires_at, source, multiplier)
     VALUES ($1, 0, 50, 500, 'active', NOW() - INTERVAL '1 minute', 'test', 10)`, [u.id]);
  await post(admin, `/admin/markets/${leg.market_id}/settle`, { winning_runner: 'B' });
  expect((await market(leg.market_id)).status).toBe('settled');
  expect(await coins(u.id)).toBe(0);
});
