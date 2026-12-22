// হাতে-দেওয়া ও গেটওয়ে — দুই ডিপোজিট পথেই একই সীমা।
jest.mock('../../services/sslcommerz', () => ({ initPayment: jest.fn(async ({ tranId }) => `https://sandbox.sslcommerz.com/pay/${tranId}`), validatePayment: jest.fn(), validateByTransactionId: jest.fn() }));
process.env.FIREWALL_URL_SCAN = 'false';
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { invalidateSettingsCache } = require('../../services/settings');

let seq = 0;
async function makeUser() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('dr');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  return { agent, token, id: (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0].id };
}
const send = {
  manual: (u, amount) => u.agent.post('/payment/deposit').type('form').send({ method: 'bkash', amount, account_number: '01711111111', transaction_id: `DR${Date.now().toString(36).toUpperCase()}${seq++}`, _csrf: u.token }),
  gateway: (u, amount) => u.agent.post('/payment/sslcommerz/init').type('form').send({ amount, _csrf: u.token })
};
const rows = async (id) => (await pool.query(`SELECT amount, status, gateway_tran_id FROM payment_requests WHERE user_id=$1 AND type='deposit' ORDER BY id`, [id])).rows;
const setMax = async (v) => {
  if (v === null) await pool.query(`DELETE FROM site_settings WHERE key='max_deposit'`);
  else await pool.query(`INSERT INTO site_settings (key,value) VALUES ('max_deposit',$1) ON CONFLICT (key) DO UPDATE SET value=$1`, [v]);
  await invalidateSettingsCache();
};
afterEach(() => setMax(null));

describe.each(['manual', 'gateway'])('%s ডিপোজিট', (path) => {
  test('সর্বনিম্নের নিচে, সর্বোচ্চের ওপরে ও অবৈধ পরিমাণ জমা হয় না; সীমার মধ্যে হয়', async () => {
    const u = await makeUser();
    await setMax('2000');
    for (const bad of ['99', '2001', '-500', '1e3', 'NaN', '100.5']) await send[path](u, bad);
    expect(await rows(u.id)).toHaveLength(0);
    await send[path](u, '2000');
    expect((await rows(u.id)).map((r) => Number(r.amount))).toEqual([2000]);
  });
  test('সেটিং নষ্ট থাকলে ডিফল্ট ৫,০০,০০০ সীমাই চলে', async () => {
    const u = await makeUser();
    await setMax('abc');
    await send[path](u, '500001');
    expect(await rows(u.id)).toHaveLength(0);
    await send[path](u, '500000');
    expect(await rows(u.id)).toHaveLength(1);
  });
  test('ইউজারের নিজের দৈনিক সীমা মানে — একসাথে এলেও', async () => {
    const u = await makeUser();
    await pool.query('UPDATE users SET daily_deposit_limit = 1000 WHERE id=$1', [u.id]);
    await Promise.all(Array.from({ length: 6 }, () => send[path](u, '600')));
    expect(await rows(u.id)).toHaveLength(1);
  });
  test('অপেক্ষমাণ সর্বোচ্চ ৩টা — একসাথে এলেও', async () => {
    const u = await makeUser();
    await Promise.all(Array.from({ length: 8 }, () => send[path](u, '500')));
    expect((await rows(u.id)).filter((r) => r.status === 'pending')).toHaveLength(3);
  });
});

test.each(['manual', 'gateway'])('%s: সীমা যাচাই ব্যর্থ হলে ডিপোজিট জমা হয় না', async (path) => {
  const u = await makeUser();
  const { Client } = require('pg');
  const real = Client.prototype.query;
  const spy = jest.spyOn(Client.prototype, 'query').mockImplementation(function q(sql, ...rest) {
    if (/daily_deposit_limit FROM users/.test(String(sql && sql.text ? sql.text : sql))) return Promise.reject(new Error('db down'));
    return real.call(this, sql, ...rest);
  });
  try { await send[path](u, '500'); } finally { spy.mockRestore(); }
  expect(await rows(u.id)).toHaveLength(0);
  await send[path](u, '500');
  expect(await rows(u.id)).toHaveLength(1);
});

test('দুই পথ মিলিয়ে একই সীমা; tran_id-তে ইউজার id বা সময় নেই, প্রতিবার আলাদা', async () => {
  const u = await makeUser();
  await pool.query('UPDATE users SET daily_deposit_limit = 1000 WHERE id=$1', [u.id]);
  await send.manual(u, '400'); await send.gateway(u, '400'); await send.gateway(u, '400');
  const r = await rows(u.id);
  expect(r).toHaveLength(2);
  expect(r[1].gateway_tran_id).toMatch(/^BET420[0-9a-f]{24}$/);
  const v = await makeUser();
  await send.gateway(v, '500');
  expect((await rows(v.id))[0].gateway_tran_id).not.toBe(r[1].gateway_tran_id);
});
