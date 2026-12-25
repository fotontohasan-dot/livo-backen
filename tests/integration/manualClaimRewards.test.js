// ব্যাজ ও টানা-জয় বোনাস নিজে থেকে যোগ হয় না — ইউজার পাতায় "ক্লেম" চাপলে তবেই। আসল Postgres + আসল রুট।
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken } = require('../helpers/app');
const { checkBadges } = require('../../services/badges');
const { recordGameResult } = require('../../services/streak');

jest.setTimeout(60000);

async function makeUser() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  const u = await pool.query('UPDATE users SET coins = 0 WHERE username = $1 RETURNING id', [username]);
  return { agent, userId: u.rows[0].id };
}
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins);
const activeTurnover = async (id) => Number((await pool.query(
  `SELECT COALESCE(SUM(required),0) AS s FROM deposit_turnovers WHERE user_id = $1 AND status = 'active'`, [id])).rows[0].s);

test('প্রথম বাজির ব্যাজ: টাকা ও টার্নওভার আসে শুধু ব্যাজ পাতায় ক্লেম চাপলে', async () => {
  const u = await makeUser();
  await pool.query(`INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, -10, 'bet', 't')`, [u.userId]);
  await checkBadges(u.userId);
  expect(await coins(u.userId)).toBe(0);
  expect(await activeTurnover(u.userId)).toBe(0);

  const page = await u.agent.get('/profile/badges').set('User-Agent', REALISTIC_UA);
  expect(page.status).toBe(200);
  expect(page.text).toContain('action="/profile/badges/first_bet/claim"');

  await pool.query(`INSERT INTO payment_requests (user_id, type, method, amount, status) VALUES ($1,'deposit','bkash',500,'approved')`, [u.userId]); // ক্লেমে নিজের একটা ডিপোজিট লাগে
  const res = await u.agent.post('/profile/badges/first_bet/claim').set('User-Agent', REALISTIC_UA)
    .type('form').send({ _csrf: extractCsrfToken(page.text) });
  expect(res.status).toBe(302);
  expect(res.headers.location).toBe('/profile/badges');
  expect(await coins(u.userId)).toBe(20);
  expect(await activeTurnover(u.userId)).toBe(100); // ২০ × ৫

  const after = await u.agent.get('/profile/badges').set('User-Agent', REALISTIC_UA);
  expect(after.text).not.toContain('action="/profile/badges/first_bet/claim"');
});

test('টানা ৩ জয়ের বোনাস: জমা থাকে, স্ট্রিক পাতায় ক্লেম চাপলে টাকা আসে', async () => {
  const u = await makeUser();
  for (let i = 0; i < 3; i++) await recordGameResult(u.userId, true, 1000);
  expect(await coins(u.userId)).toBe(0);
  const pending = (await pool.query(
    'SELECT id, amount FROM streak_bonuses WHERE user_id = $1 AND claimed_at IS NULL', [u.userId])).rows;
  expect(pending).toHaveLength(1);

  const page = await u.agent.get('/profile/streak').set('User-Agent', REALISTIC_UA);
  expect(page.status).toBe(200);
  expect(page.text).toContain(`action="/profile/streak/claim/${pending[0].id}"`);

  const res = await u.agent.post(`/profile/streak/claim/${pending[0].id}`).set('User-Agent', REALISTIC_UA)
    .type('form').send({ _csrf: extractCsrfToken(page.text) });
  expect(res.status).toBe(302);
  expect(await coins(u.userId)).toBe(Number(pending[0].amount));
  expect((await pool.query('SELECT claimed_at FROM streak_bonuses WHERE id = $1', [pending[0].id])).rows[0].claimed_at).not.toBeNull();
});

test('অন্যের স্ট্রিক বোনাস ক্লেম করা যায় না', async () => {
  const owner = await makeUser();
  const other = await makeUser();
  for (let i = 0; i < 3; i++) await recordGameResult(owner.userId, true, 1000);
  const id = (await pool.query('SELECT id FROM streak_bonuses WHERE user_id = $1', [owner.userId])).rows[0].id;
  const page = await other.agent.get('/profile/streak').set('User-Agent', REALISTIC_UA);
  await other.agent.post(`/profile/streak/claim/${id}`).set('User-Agent', REALISTIC_UA)
    .type('form').send({ _csrf: extractCsrfToken(page.text) });
  expect(await coins(other.userId)).toBe(0);
  expect((await pool.query('SELECT claimed_at FROM streak_bonuses WHERE id = $1', [id])).rows[0].claimed_at).toBeNull();
});
