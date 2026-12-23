// সাধারণ ইউজারের পুরো পথ, আসল HTTP অনুরোধে: রেজিস্ট্রেশন → ডিপোজিট → অনুমোদন → খেলা → পাসওয়ার্ড রিসেট → সাথে সাথে PIN দিয়ে উইথড্র।
// টাকার প্রতিটা ধাপ খাতার (coin_transactions) সাথে মেলে।
const request = require('supertest');
const { pool } = require('../../db');
const { app, getCsrfAgent, extractCsrfToken, uniqueUsername, uniquePhone, wrapAgentWithIp, fakeIp } = require('../helpers/app');
const { openWithdrawWindow } = require('../helpers/withdrawUser');
const { confirmAdmin2FA } = require('../helpers/admin2fa');
const settlement = require('../../services/settlement');

jest.setTimeout(60000);
const [P1, P2, PIN] = ['FirstPass12345', 'SecondPass67890', '582913'];
const username = uniqueUsername('fp'); const phone = uniquePhone();
let me; let id; let sum0;

const post = async (agent, page, url, body, json) => {
  const _csrf = extractCsrfToken((await agent.get(page)).text);
  const r = agent.post(url).type('form');
  if (json) r.set('Accept', 'application/json').set('X-Requested-With', 'XMLHttpRequest');
  return r.send({ ...body, _csrf });
};
const coins = async () => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins);
const ledger = async () => Number((await pool.query('SELECT COALESCE(SUM(amount), 0) AS s FROM coin_transactions WHERE user_id = $1', [id])).rows[0].s);
const settled = async () => { // বাজির পরের পুরস্কারগুলো আলাদা করে লেখা হয়; থিতু হওয়া পর্যন্ত অপেক্ষা
  for (let i = 0, last = null; i < 50; i++) { const c = await coins(); if (c === last) return c; last = c; await new Promise((r) => setTimeout(r, 100)); }
  return coins();
};
const balanced = async () => expect(await settled() - await ledger()).toBe(sum0);

beforeAll(openWithdrawWindow);
afterAll(() => pool.query("DELETE FROM site_settings WHERE key = 'withdrawal_window_mode'"));

test('রেজিস্ট্রেশন, PIN ও অ্যাকাউন্ট যোগ', async () => {
  const g = await getCsrfAgent('/register'); me = g.agent;
  expect((await me.post('/register').type('form').send({ username, phone, password: P1, confirmPassword: P1, _csrf: g.token })).status).toBe(302);
  id = (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id;
  await pool.query(`INSERT INTO kyc_requests (user_id, full_name, document_type, document_number, status) VALUES ($1, 'Test User', 'nid', '1234567890', 'approved')`, [id]);
  await post(me, '/profile/security/security', '/profile/withdraw-pin/create', { pin: PIN, confirmPin: PIN });
  await post(me, '/profile/cards', '/profile/cards/add', { wallet_kind: 'ewallet', bank_name: 'bKash', account_number: '01711112222' });
  expect((await pool.query('SELECT account_number FROM bank_cards WHERE user_id = $1', [id])).rows).toEqual([{ account_number: '01711112222' }]);
  expect((await pool.query('SELECT withdraw_pin_hash IS NOT NULL AS pin FROM users WHERE id = $1', [id])).rows[0].pin).toBe(true);
  sum0 = await settled() - await ledger();
});

test('ডিপোজিট জমা দেয়; অ্যাডমিন অনুমোদন করলেই টাকা ঢোকে', async () => {
  const before = await settled();
  await post(me, '/payment/deposit', '/payment/deposit', { method: 'bkash', amount: '500', transaction_id: `FPX${Date.now()}`, account_number: '01711112222' });
  const pr = (await pool.query("SELECT id, status FROM payment_requests WHERE user_id = $1 AND type = 'deposit'", [id])).rows;
  expect(pr.map((r) => r.status)).toEqual(['pending']);
  expect(await settled()).toBe(before);

  const g = await getCsrfAgent('/register'); const name = uniqueUsername('fpadm');
  await g.agent.post('/register').type('form').send({ username: name, phone: uniquePhone(), password: P1, confirmPassword: P1, _csrf: g.token });
  const adminId = (await pool.query("UPDATE users SET role = 'admin', role_key = 'super_admin' WHERE username = $1 RETURNING id", [name])).rows[0].id;
  await confirmAdmin2FA(g.agent, adminId);
  await post(g.agent, '/admin/2fa/confirm', `/payment/admin/approve/${pr[0].id}`, {});
  expect((await pool.query('SELECT status FROM payment_requests WHERE id = $1', [pr[0].id])).rows[0].status).toBe('approved');
  expect(await settled()).toBeGreaterThanOrEqual(before + 500);
  await balanced();
});

test('খেলে জেতে; টার্নওভার আসল নিয়মেই পূরণ হয়', async () => {
  const left = async () => Number((await pool.query("SELECT COALESCE(SUM(required - sports_done - casino_done), 0) AS n FROM deposit_turnovers WHERE user_id = $1 AND status = 'active'", [id])).rows[0].n);
  const need = await left();
  expect(need).toBeGreaterThan(0);
  const blocked = await post(me, '/payment/withdraw', '/payment/withdraw', { wallet_id: await wallet(), amount: '300', password: P1, withdraw_pin: PIN });
  expect(blocked.status).toBe(302);
  expect(await withdrawals()).toEqual([]);
  for (let i = 0; i < 12 && await left() > 0; i++) {
    const match = (await pool.query("INSERT INTO matches (title, team_a, team_b, sport, status) VALUES ('Path Match', 'X', 'Y', 'cricket', 'live') RETURNING id")).rows[0].id;
    const market = (await pool.query(`INSERT INTO markets (match_id, type, name, odds, status) VALUES ($1, 'match_winner', 'Match Winner', '{"X":1.80,"Y":2.10}', 'open') RETURNING id`, [match])).rows[0].id;
    const before = await settled();
    const bet = await post(me, `/matches/${match}`, `/matches/${match}/bet`, { market_id: market, runner: 'X', odd: '1.80', stake: '200' });
    expect(bet.body.success).toBe(true);
    const c = await pool.connect();
    try { await c.query('BEGIN'); await settlement.settleMarketBets(c, market, 'X'); await c.query('COMMIT'); } finally { c.release(); }
    expect((await pool.query('SELECT status FROM bets WHERE user_id = $1 AND match_id = $2', [id, match])).rows).toEqual([{ status: 'won' }]);
    expect(await settled()).toBeGreaterThanOrEqual(before + 160);
  }
  expect(await left()).toBeLessThanOrEqual(0);
  await balanced();
});

test('পাসওয়ার্ড রিসেট করে নতুন পাসওয়ার্ডে ঢুকে সাথে সাথে PIN দিয়ে টাকা তোলে', async () => {
  const visitor = wrapAgentWithIp(request.agent(app), fakeIp());
  await post(visitor, '/forgot-password', '/forgot-password', { identifier: phone, password: P2, confirmPassword: P2 });
  expect((await me.get('/profile')).status).toBe(302); // পুরোনো সেশন শেষ
  const g = await getCsrfAgent('/login'); me = g.agent;
  expect((await me.post('/login').type('form').send({ identifier: username, password: P2, _csrf: g.token })).headers.location).not.toMatch(/login/);

  const before = await settled();
  await post(me, '/payment/withdraw', '/payment/withdraw', { wallet_id: await wallet(), amount: '300', password: P2, withdraw_pin: '111222' }); // ভুল PIN
  expect(await withdrawals()).toEqual([]);
  await post(me, '/payment/withdraw', '/payment/withdraw', { wallet_id: await wallet(), amount: '300', password: P2, withdraw_pin: PIN });
  expect(await withdrawals()).toEqual([{ amount: 300, status: 'pending', account_number: '01711112222' }]);
  expect(await settled()).toBe(before - 300);
  await balanced();
});

async function wallet() { return String((await pool.query('SELECT id FROM bank_cards WHERE user_id = $1', [id])).rows[0].id); }
async function withdrawals() { return (await pool.query("SELECT amount::int, status, account_number FROM payment_requests WHERE user_id = $1 AND type = 'withdraw'", [id])).rows; }
