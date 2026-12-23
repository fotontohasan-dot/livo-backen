// টাকার অ্যাডমিন কাজের আগে সাম্প্রতিক 2FA: কোড ছাড়া হয় না, একবার দিলে ৫ মিনিট চলে।
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, extractCsrfToken } = require('../helpers/app');
const { enableAdmin2FA, admin2faCode, confirmAdmin2FA } = require('../helpers/admin2fa');
const { hasRecent2FA, userHasRecent2FA, WINDOW_MS } = require('../../middleware/requireRecentAdmin2FA');

const HTML = { Accept: 'text/html' };
let admin;
let userId;

async function register(prefix) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername(prefix);
  await agent.post('/register').type('form').send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const id = (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id;
  return { agent, id, username };
}
async function makeAdmin() {
  const a = await register('ra');
  await pool.query("UPDATE users SET role = 'admin', role_key = 'super_admin' WHERE id = $1", [a.id]);
  await enableAdmin2FA(a.id);
  a.token = extractCsrfToken((await a.agent.get('/admin')).text);
  return a;
}
const pending = async (type = 'withdraw') => (await pool.query(
  `INSERT INTO payment_requests (user_id, type, amount, status, method) VALUES ($1, $2, 100, 'pending', 'bkash') RETURNING id`, [userId, type])).rows[0].id;
const status = async (id) => (await pool.query('SELECT status FROM payment_requests WHERE id = $1', [id])).rows[0].status;
const post = (a, url, body = {}, headers = {}) => a.agent.post(url).set({ 'X-CSRF-Token': a.token, ...headers }).type('form').send(body);

beforeAll(async () => {
  userId = (await register('rau')).id;
  admin = await makeAdmin();
});

const MONEY_ROUTES = [
  '/admin/api/deposits/1/approve', '/admin/api/deposits/1/reject', '/admin/api/deposits/1/reverse',
  '/admin/api/withdrawals/1/approve', '/admin/api/withdrawals/1/reject',
  '/admin/referrals/1/approve', '/admin/referrals/1/reject', '/admin/markets/1/settle', '/admin/markets/1/void',
  '/admin/matches/1/cancel', '/admin/bets/1/settle', '/admin/bonuses/add', '/admin/bonuses/1/cancel',
  '/admin/tournaments/1/status', '/admin/tickets/orders/1/refund',
  '/admin/agents/create', '/admin/agents/1/credit', '/admin/agents/1/debit', '/admin/agents/1/delete', '/admin/agents/1/password', '/admin/agents/1/2fa/reset',
  '/payment/admin/approve/1', '/payment/admin/reject/1', '/payment/admin/payments/bulk-approve', '/payment/admin/payments/bulk-reject',
  '/api/live-casino/admin/transfers/1/recheck', '/api/live-casino/admin/transfers/1/resolve', '/api/live-casino/admin/bad-debts/1/resolve',
  '/api/admin/db-gaming/transfers/1/check', '/api/admin/db-gaming/transfers/1/resolve'
];

test.each(MONEY_ROUTES)('কোড ছাড়া %s হয় না', async (url) => {
  const res = await post(admin, url, { amount: '1' });
  expect(res.status).toBe(403);
  expect(res.body.code).toBe('STEP_UP_REQUIRED');
});

test('পেজ থেকে এলে নিশ্চিতকরণ পাতায় যায়, আর টাকা নড়ে না', async () => {
  const id = await pending();
  const res = await post(admin, `/payment/admin/approve/${id}`, {}, { ...HTML, Referer: 'https://evil.example/x' });
  expect(res.status).toBe(302);
  expect(res.headers.location).toBe('/admin/2fa/confirm?next=%2Fadmin');
  expect(await status(id)).toBe('pending');
  const page = await admin.agent.get('/admin/2fa/confirm?next=//evil.example').set(HTML);
  expect(page.status).toBe(200);
  expect(page.text).not.toContain('evil.example');
});

test('ভুল কোডে খোলে না; সঠিক কোডে একবারেই পরপর কয়েকটা কাজ হয়', async () => {
  const wrong = await post(admin, '/admin/2fa/confirm', { twofa_code: '000000' }, { Accept: 'application/json' });
  expect(wrong.status).toBe(403);
  const ids = [await pending('deposit'), await pending()];
  expect((await post(admin, `/payment/admin/approve/${ids[0]}`)).status).toBe(403);

  const ok = await post(admin, '/admin/2fa/confirm', { twofa_code: await admin2faCode(admin.id), next: '/payment/admin/payments' }, HTML);
  expect(ok.headers.location).toBe('/payment/admin/payments');
  for (const id of ids) await post(admin, `/payment/admin/approve/${id}`);
  expect([await status(ids[0]), await status(ids[1])]).toEqual(['approved', 'approved']);
  expect(await userHasRecent2FA(admin.id)).toBe(true);
});

test('এক অ্যাডমিনের যাচাই অন্য অ্যাডমিনের বা সাধারণ ইউজারের কাজে লাগে না', async () => {
  const other = await makeAdmin();
  expect((await post(other, '/admin/agents/1/credit', { amount: '1' })).body.code).toBe('STEP_UP_REQUIRED');
  await confirmAdmin2FA(other.agent, other.id);
  await pool.query("UPDATE users SET role = 'user' WHERE id = $1", [other.id]);
  expect((await post(other, `/payment/admin/approve/${await pending()}`)).status).toBe(403);
});

test('৫ মিনিট পরে, ভবিষ্যৎ সময়ে বা অন্য ইউজারে যাচাই অচল', async () => {
  const req = (at, id = 5) => ({ session: { user: { id: 5 }, adminStepUp: { id, at } } });
  expect(hasRecent2FA(req(Date.now() - WINDOW_MS + 5000))).toBe(true);
  expect(hasRecent2FA(req(Date.now() - WINDOW_MS - 1))).toBe(false);
  expect(hasRecent2FA(req(Date.now() + 60000))).toBe(false);
  expect(hasRecent2FA(req(Date.now(), 6))).toBe(false);
  expect(hasRecent2FA({ session: { user: { id: 5 } } })).toBe(false);
  await pool.query("UPDATE users SET admin_2fa_verified_at = NOW() - INTERVAL '6 minutes' WHERE id = $1", [admin.id]);
  expect(await userHasRecent2FA(admin.id)).toBe(false);
});
