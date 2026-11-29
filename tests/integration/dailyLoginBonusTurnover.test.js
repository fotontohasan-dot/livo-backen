// tests/integration/dailyLoginBonusTurnover.test.js
// দৈনিক লগইন বোনাস (/coins/daily-bonus): ১০০ টাকা + একই transaction-এ ৫x টার্নওভার (৫০০)।
// আসল Postgres + আসল HTTP। ডবল-ক্লেইমে দ্বিতীয় টার্নওভার সারি তৈরি হয় না।
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken } = require('../helpers/app');

async function makeUser() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123',
    confirmPassword: 'SecurePass123', _csrf: token
  });
  const res = await pool.query('UPDATE users SET coins = 0, last_bonus_date = NULL WHERE username = $1 RETURNING id', [username]);
  if (!res.rows[0]) throw new Error('টেস্ট ইউজার তৈরি হয়নি');
  // ডিপোজিট-গেট ফিক্সচার: ইউজারের একটি approved ডিপোজিট
  await pool.query(
    `INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, status) VALUES ($1, 'deposit', 'bkash', 1000, $2, 'approved')`,
    [res.rows[0].id, 'FX' + Date.now() + Math.random().toString(36).slice(2, 8)]
  );
  const page = await agent.get('/profile');
  return { agent, id: res.rows[0].id, csrf: extractCsrfToken(page.text) };
}
const rows = async (id) => (await pool.query(
  `SELECT source, deposit_amount, bonus_amount, multiplier, required, status FROM deposit_turnovers WHERE user_id=$1 ORDER BY id`, [id])).rows;

afterAll(async () => { await pool.end().catch(() => {}); });

describe('দৈনিক লগইন বোনাস — টার্নওভার', () => {
  test('ক্লেইমে ১০০ টাকা + বোনাস-অনলি সারি: required = ১০০ × ৫ = ৫০০', async () => {
    const u = await makeUser();
    await u.agent.post('/coins/daily-bonus').type('form').send({ _csrf: u.csrf });
    expect(Number((await pool.query('SELECT coins FROM users WHERE id=$1', [u.id])).rows[0].coins)).toBe(100);
    const r = await rows(u.id);
    expect(r).toHaveLength(1);
    expect(r[0].source).toBe('daily');
    expect(Number(r[0].deposit_amount)).toBe(0);
    expect(Number(r[0].bonus_amount)).toBe(100);
    expect(Number(r[0].required)).toBe(500);
    expect(r[0].status).toBe('active');
  });

  test('একই দিনে দ্বিতীয় ক্লেইম: টাকা বাড়ে না, নতুন টার্নওভার সারিও হয় না', async () => {
    const u = await makeUser();
    await u.agent.post('/coins/daily-bonus').type('form').send({ _csrf: u.csrf });
    await u.agent.post('/coins/daily-bonus').type('form').send({ _csrf: u.csrf });
    expect(Number((await pool.query('SELECT coins FROM users WHERE id=$1', [u.id])).rows[0].coins)).toBe(100);
    expect(await rows(u.id)).toHaveLength(1);
  });

  test('সমান্তরাল ৫ ক্লেইমে ঠিক একটি টার্নওভার সারি', async () => {
    const u = await makeUser();
    await Promise.all(Array.from({ length: 5 }, () =>
      u.agent.post('/coins/daily-bonus').type('form').send({ _csrf: u.csrf }).catch(() => null)));
    expect(Number((await pool.query('SELECT coins FROM users WHERE id=$1', [u.id])).rows[0].coins)).toBe(100);
    expect(await rows(u.id)).toHaveLength(1);
  });
});
