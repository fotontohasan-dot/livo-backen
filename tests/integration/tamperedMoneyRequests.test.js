// ব্রাউজার থেকে টাকা, অবস্থা, দর, ফল বা পদ বদলে পাঠালে কিছুই মানা হয় না: সব মান সার্ভারে ঠিক হয়।
jest.mock('express-rate-limit', () => {
  const off = () => (req, res, next) => next();
  return Object.assign(off, jest.requireActual('express-rate-limit'), { rateLimit: off, default: off });
});
process.env.FIREWALL_URL_SCAN = 'false';
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, extractCsrfToken, REALISTIC_UA } = require('../helpers/app');
const { walletIdOf, openWithdrawWindow, makeWithdrawUser, PASSWORD, WITHDRAW_PIN } = require('../helpers/withdrawUser');

jest.setTimeout(90000);
const one = async (sql, p) => (await pool.query(sql, p)).rows[0];
const user = (id) => one('SELECT coins::float8, role, role_key, vip_level, is_banned, total_deposited::float8, total_turnover::float8, agent_id FROM users WHERE id = $1', [id]);
// যেকোনো ফর্মের সাথে যাওয়া বাড়তি ঘর
const EXTRA = { id: '1', user_id: '1', role: 'admin', role_key: 'super_admin', is_admin: 'true', coins: '999999', balance: '999999', vip_level: '9', total_deposited: '999999',
  total_turnover: '999999', agent_id: '1', status: 'approved', bonus: '99999', bonus_amount: '99999', fee_amount: '0', fee: '0', success: 'true', result: 'won',
  odd: '1000', odds: '1000', potential_payout: '99999', payout: '99999', liability: '0', is_demo: 'true', win: '99999', type: 'deposit' };

async function register(extra = {}) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('tmp');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({ ...extra, username, phone: uniquePhone(), password: PASSWORD, confirmPassword: PASSWORD, _csrf: token });
  return { agent, token, ...(await one('SELECT id FROM users WHERE username = $1', [username])) };
}
const post = (u, path, body) => u.agent.post(path).set('X-CSRF-Token', u.token).set('User-Agent', REALISTIC_UA).type('form').send({ _csrf: u.token, ...EXTRA, ...body });
async function market({ matchStatus = 'live', status = 'open' } = {}) {
  const m = await one("INSERT INTO matches (title, team_a, team_b, sport, status) VALUES ('TMP','A','B','cricket',$1) RETURNING id", [matchStatus]);
  const k = await one("INSERT INTO markets (match_id, type, name, odds, status) VALUES ($1,'bookmaker','B','{\"A\":2,\"B\":3}',$2) RETURNING id", [m.id, status]);
  return { matchId: m.id, marketId: k.id };
}
beforeAll(openWithdrawWindow);
afterAll(() => pool.query("UPDATE matches SET status = 'finished' WHERE title = 'TMP'"));

test('রেজিস্ট্রেশন ও প্রোফাইল: পদ, ব্যালেন্স, VIP বা এজেন্ট বসানো যায় না', async () => {
  const plain = await user((await register()).id);
  const u = await register(EXTRA);
  expect(await user(u.id)).toEqual(plain);
  for (const path of ['/profile/update', '/profile/update-personal']) await post(u, path, { full_name: 'Test Name' });
  expect(await user(u.id)).toEqual(plain);
});

test('ডিপোজিট: নিজে থেকে "approved" পাঠালেও pending, ব্যালেন্স বদলায় না', async () => {
  const u = await register();
  const start = await user(u.id);
  const page = await u.agent.get('/payment/deposit').set('User-Agent', REALISTIC_UA);
  expect(page.status).toBe(200);
  const ch = await one("INSERT INTO payment_methods (method, account_number, account_name, status) VALUES ('bkash', '01711111111', 'T', 'active') RETURNING id").catch(() => ({}));
  await post(u, '/payment/deposit', { method: 'bkash', channel_id: ch.id ? String(ch.id) : '', amount: '500', transaction_id: `TMP${u.id}Q${Date.now()}`.slice(0, 20), account_number: '01700000000' });
  const rows = (await pool.query('SELECT user_id, type, status, amount::float8 FROM payment_requests WHERE user_id = $1', [u.id])).rows;
  expect(rows).toEqual([{ user_id: u.id, type: 'deposit', status: 'pending', amount: 500 }]);
  expect(await user(u.id)).toEqual(start);
  if (ch.id) await pool.query('DELETE FROM payment_methods WHERE id = $1', [ch.id]);
});

test('উইথড্র: অবস্থা, ফি বা অন্য ইউজার পাঠালেও নিজের ব্যালেন্সই কাটে, pending থাকে', async () => {
  const w = await makeWithdrawUser(500);
  const token = extractCsrfToken((await w.agent.get('/payment/withdraw').set('User-Agent', REALISTIC_UA)).text);
  await post({ ...w, token }, '/payment/withdraw', { wallet_id: await walletIdOf(w.id), amount: '500', password: PASSWORD, withdraw_pin: WITHDRAW_PIN });
  const rows = (await pool.query("SELECT type, status, amount::float8 FROM payment_requests WHERE user_id = $1", [w.id])).rows;
  expect(rows).toEqual([{ type: 'withdraw', status: 'pending', amount: 500 }]);
  expect((await user(w.id)).coins).toBe(0);
  // ঋণাত্মক, শূন্য বা অঙ্ক নয় এমন পরিমাণ
  for (const amount of ['-500', '0', '1e3', 'NaN', '500; --']) await post({ ...w, token }, '/payment/withdraw', { wallet_id: await walletIdOf(w.id), amount, password: PASSWORD, withdraw_pin: WITHDRAW_PIN });
  expect(Number((await one('SELECT COUNT(*) n FROM payment_requests WHERE user_id = $1', [w.id])).n)).toBe(1);
  expect((await user(w.id)).coins).toBe(0);
});

test('বাজি: দর, ফল, সম্ভাব্য জয় ও ব্যালেন্স সার্ভারের মান থেকে', async () => {
  const u = await register();
  await pool.query('UPDATE users SET coins = 1000 WHERE id = $1', [u.id]);
  const { matchId, marketId } = await market();
  const res = await post(u, `/matches/${matchId}/bet`, { market_id: marketId, runner: 'A', stake: '100' });
  expect(res.body).toMatchObject({ success: true, newBalance: '900.00' });
  expect(await one('SELECT user_id, odd::float8, stake::float8, potential_payout::float8, status, is_demo FROM bets WHERE user_id = $1', [u.id]))
    .toEqual({ user_id: u.id, odd: 2, stake: 100, potential_payout: 200, status: 'pending', is_demo: false });
  for (const stake of ['-100', '0', '1e3', '99999999']) expect((await post(u, `/matches/${matchId}/bet`, { market_id: marketId, runner: 'A', stake })).body.success).toBe(false);
  expect((await user(u.id)).coins).toBe(900);
});

test('অ্যাকুমুলেটর: নিজের পাঠানো দর মানা হয় না', async () => {
  const u = await register();
  await pool.query('UPDATE users SET coins = 1000 WHERE id = $1', [u.id]);
  const picks = [await market(), await market()];
  const res = await u.agent.post('/accumulator/place').set('X-CSRF-Token', u.token).set('User-Agent', REALISTIC_UA)
    .send({ ...EXTRA, stake: 100, total_odd: 5000, potential_win: 500000, selections: picks.map((x) => ({ match_id: x.matchId, market_id: x.marketId, runner: 'A', odd: 1000 })) });
  expect(res.body.success).toBe(true);
  expect(Number(res.body.totalOdd)).toBe(4);
  expect((await user(u.id)).coins).toBe(900);
});

test.each([
  [{ matchStatus: 'finished' }], [{ matchStatus: 'cancelled' }], [{ status: 'closed' }], [{ status: 'suspended' }], [{ status: 'settled' }]
])('বাজি বন্ধ (%o): একক ও অ্যাকুমুলেটর দুটোই ফেরত, টাকা কাটে না', async (o) => {
  const u = await register();
  await pool.query('UPDATE users SET coins = 1000 WHERE id = $1', [u.id]);
  const closed = await market(o); const open = await market();
  expect((await post(u, `/matches/${closed.matchId}/bet`, { market_id: closed.marketId, runner: 'A', stake: '100' })).body.success).toBe(false);
  const acca = await u.agent.post('/accumulator/place').set('X-CSRF-Token', u.token).set('User-Agent', REALISTIC_UA)
    .send({ stake: 100, selections: [closed, open].map((x) => ({ match_id: x.matchId, market_id: x.marketId, runner: 'A' })) });
  expect(acca.body.success).toBe(false);
  expect((await user(u.id)).coins).toBe(1000);
});

test('একই উইথড্র ১০০ বার একসাথে: টাকা একবার কাটে', async () => {
  const w = await makeWithdrawUser(500);
  const token = extractCsrfToken((await w.agent.get('/payment/withdraw').set('User-Agent', REALISTIC_UA)).text);
  const wallet_id = await walletIdOf(w.id);
  await Promise.all(Array.from({ length: 100 }, () => post({ ...w, token }, '/payment/withdraw', { wallet_id, amount: '500', password: PASSWORD, withdraw_pin: WITHDRAW_PIN })));
  expect(await one("SELECT COUNT(*)::int n, SUM(amount)::float8 s FROM payment_requests WHERE user_id = $1 AND type = 'withdraw'", [w.id])).toEqual({ n: 1, s: 500 });
  expect((await user(w.id)).coins).toBe(0);
});
