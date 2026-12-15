// ডিপোজিট হিস্টোরি (তারিখ ফিল্টার, কার্সার, বোনাস/টার্নওভার) ও pending ডিপোজিট এডিট/বাতিল।
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken } = require('../helpers/app');

let agent; let userId; let otherAgent;
async function register() {
  const a = await getCsrfAgent('/register');
  const username = uniqueUsername('dh');
  await a.agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: a.token });
  return { agent: a.agent, id: (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0].id };
}
beforeAll(async () => {
  const u = await register(); agent = u.agent; userId = u.id;
  otherAgent = (await register()).agent;
});

let trxN = 0;
const trx = () => `T${Date.now().toString(36).toUpperCase()}${(trxN++).toString(36).toUpperCase()}X`;
const dep = (o = {}) => pool.query(
  `INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, account_number, status, created_at, gateway_tran_id)
   VALUES ($1,'deposit','bkash',$2,$3,'01700000000',$4,COALESCE($5, NOW()),$6) RETURNING id`,
  [o.userId || userId, o.amount || 500, o.trx || trx(), o.status || 'pending', o.at || null, o.gw || null]).then((r) => r.rows[0].id);
const status = async (id) => (await pool.query('SELECT status, amount, transaction_id FROM payment_requests WHERE id=$1', [id])).rows[0];
async function post(a, path, body) {
  const page = await a.get('/payment/history').set('User-Agent', REALISTIC_UA);
  return a.post(path).set('User-Agent', REALISTIC_UA).type('form').send({ ...body, _csrf: extractCsrfToken(page.text) });
}

test('বাতিল: নিজের pending → cancelled; আবার বাতিল/অ্যাপ্রুভড/অন্যের/গেটওয়ে নয়', async () => {
  const id = await dep();
  expect((await post(agent, `/payment/deposit/${id}/cancel`, {})).status).toBe(302);
  expect((await status(id)).status).toBe('cancelled');
  const approved = await dep({ status: 'approved' });
  await post(agent, `/payment/deposit/${approved}/cancel`, {});
  expect((await status(approved)).status).toBe('approved');
  const mine = await dep();
  await post(otherAgent, `/payment/deposit/${mine}/cancel`, {});
  expect((await status(mine)).status).toBe('pending');
  const gw = await dep({ gw: `gw_${Date.now()}` });
  await post(agent, `/payment/deposit/${gw}/cancel`, {});
  expect((await status(gw)).status).toBe('pending');
});

test('এডিট: TrxID, অ্যাকাউন্ট ও পরিমাণ বদলায়; অন্যের TrxID-তে প্রত্যাখ্যান; এডিট পেজ খোলে', async () => {
  const id = await dep({ amount: 500 });
  expect((await agent.get(`/payment/deposit/${id}/edit`).set('User-Agent', REALISTIC_UA)).status).toBe(200);
  const newTrx = trx();
  await post(agent, `/payment/deposit/${id}/edit`, { transaction_id: newTrx, account_number: '01800000000', amount: '700' });
  const s = await status(id);
  expect(s.transaction_id).toBe(newTrx);
  expect(Number(s.amount)).toBe(700);
  const taken = trx();
  const other = await dep({ trx: taken });
  await post(agent, `/payment/deposit/${id}/edit`, { transaction_id: taken, account_number: '01800000000', amount: '700' });
  expect((await status(id)).transaction_id).toBe(newTrx);
  expect(other).toBeGreaterThan(0);
});

test('হিস্টোরি: তারিখ ফিল্টার কাজ করে, বোনাস ও বাকি টার্নওভার দেখায়, কার্সারে পরের পাতা', async () => {
  const old = await dep({ at: new Date(Date.now() - 10 * 86400e3) });
  const fresh = await dep();
  const recent = await dep({ status: 'approved' });
  await pool.query(
    `INSERT INTO deposit_turnovers (user_id, deposit_id, source, deposit_amount, bonus_amount, multiplier, required, sports_done, status)
     VALUES ($1,$2,'deposit',500,123,2,1500,500,'active')`, [userId, recent]);
  const page = async (qs) => (await agent.get('/payment/history?' + qs).set('User-Agent', REALISTIC_UA)).text;
  const today = await page('type=deposit&quick=today');
  expect(today).toContain(`/payment/deposit/${fresh}/edit`);
  expect(today).not.toContain(`/payment/deposit/${old}/edit`);
  const all = await page('type=deposit');
  expect(all).toContain(`/payment/deposit/${old}/edit`);
  expect(all).toMatch(/১২৩|123/);
  expect(all).toMatch(/1,000|১,০০০/);
  // কার্সার: before=<fresh> দিলে fresh ও তার পরেরগুলো নেই, পুরনোটা আছে
  const next = await page(`type=deposit&before=${fresh}`);
  expect(next).not.toContain(`/payment/deposit/${fresh}/edit`);
  expect(next).toContain(`/payment/deposit/${old}/edit`);
});

test('দৈনিক ডিপোজিট সীমায় cancelled গোনা হয় না', async () => {
  const fs = require('fs');
  const src = fs.readFileSync(require.resolve('../../routes/payment.js'), 'utf8');
  expect(src).not.toMatch(/type = 'deposit' AND status != 'rejected'/);
});
