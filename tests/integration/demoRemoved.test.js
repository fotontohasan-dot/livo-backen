// ডেমো মোড সরানো (মালিকের সিদ্ধান্ত, ডিসেম্বর ২০২৬): ডেমো বাজি বা ডেমো গেম আর খোলা যায় না।
// ক্লায়েন্ট demo পাঠালে আসল টাকায় চুপচাপ বাজি নয় — স্পষ্ট প্রত্যাখ্যান।
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');

let agent; let userId;
beforeAll(async () => {
  const a = await getCsrfAgent('/register');
  const username = uniqueUsername('nodemo');
  await a.agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: a.token });
  agent = a.agent;
  userId = (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id;
});

test('স্পোর্টস: demo সহ বাজি প্রত্যাখ্যাত, কোনো বাজি তৈরি হয় না', async () => {
  const page = await agent.get('/').set('User-Agent', REALISTIC_UA);
  const token = (/<meta name="csrf-token" content="([^"]*)"/.exec(page.text || '') || [])[1] || '';
  const res = await agent.post('/matches/1/bet').set('User-Agent', REALISTIC_UA).set('Accept', 'application/json')
    .set('X-CSRF-Token', token).send({ market_id: 1, runner: '0', stake: 100, bet_type: 'back', demo: true, _csrf: token });
  expect(res.status).toBe(400);
  expect(res.body.code).toBe('DEMO_DISABLED');
  const n = await pool.query('SELECT COUNT(*)::int AS n FROM bets WHERE user_id = $1', [userId]);
  expect(n.rows[0].n).toBe(0);
});

test('ক্যাসিনো: ?mode=demo দিয়ে গেম খোলে না, game_sessions-এ কিছু লেখা হয় না', async () => {
  const res = await agent.get('/games/launch/mock-casino/any?mode=demo').set('User-Agent', REALISTIC_UA);
  expect(res.status).toBe(302);
  expect(res.headers.location).toBe('/games');
  const n = await pool.query(`SELECT COUNT(*)::int AS n FROM game_sessions WHERE user_id = $1`, [userId]);
  expect(n.rows[0].n).toBe(0);
  const games = await agent.get('/games').set('User-Agent', REALISTIC_UA);
  expect(games.text).toContain('ডেমো');
});
