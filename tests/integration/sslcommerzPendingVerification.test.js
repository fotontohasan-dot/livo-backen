// /sslcommerz/success যাচাই ফেল করলে রো rejected নয়, pending থাকে — পরে IPN ক্রেডিট করতে পারে।
jest.mock('../../services/sslcommerz', () => ({
  initPayment: jest.fn(),
  validatePayment: jest.fn(),
  validateByTransactionId: jest.fn()
}));

const sslcommerz = require('../../services/sslcommerz');
const { freshRequest } = require('../helpers/app');
const { pool } = require('../../db');

let seq = 0;

async function makeDeposit() {
  const tag = `${Date.now()}${++seq}`;
  const user = await pool.query(
    `INSERT INTO users (username, phone, password, coins) VALUES ($1, $2, 'x', 0) RETURNING id`,
    [`sslp${tag}`, `017${tag.slice(-8)}`]
  );
  const userId = user.rows[0].id;
  const tranId = `SSLP${tag}`;
  const pr = await pool.query(
    `INSERT INTO payment_requests (user_id, type, method, amount, status, gateway, gateway_tran_id)
     VALUES ($1, 'deposit', 'sslcommerz', 500, 'pending', 'sslcommerz', $2) RETURNING id`,
    [userId, tranId]
  );
  return { userId, tranId, id: pr.rows[0].id };
}

// val_id → গেটওয়ের উত্তর
function gateway(answers) {
  sslcommerz.validatePayment.mockImplementation(async (valId) => answers[valId] || { status: 'INVALID_TRANSACTION' });
}
const valid = (d, extra) => ({ status: 'VALID', tran_id: d.tranId, amount: '500.00', currency: 'BDT', ...extra });

const post = (path, d, valId) => freshRequest().post(`/payment/sslcommerz/${path}`).type('form')
  .send({ tran_id: d.tranId, val_id: valId });

const row = async (d) => (await pool.query('SELECT * FROM payment_requests WHERE id=$1', [d.id])).rows[0];
const coins = async (d) => Number((await pool.query('SELECT coins FROM users WHERE id=$1', [d.userId])).rows[0].coins);
const credits = async (d) => Number((await pool.query(
  "SELECT COUNT(*) c FROM coin_transactions WHERE user_id=$1 AND type='deposit'", [d.userId])).rows[0].c);

afterAll(async () => { await pool.end().catch(() => {}); });

async function expectPendingNoCredit(d) {
  expect((await row(d)).status).toBe('pending');
  expect(await coins(d)).toBe(0);
  expect(await credits(d)).toBe(0);
}

describe('যাচাই ফেল করলে pending থাকে, কোনো ক্রেডিট নেই', () => {
  test.each([
    ['অঙ্কে ছোট অমিল', { amount: '499.00' }],
    ['currency অমিল', { currency: 'USD' }],
    ['tran_id অমিল', { tran_id: 'OTHER' }],
    ['অচেনা status', { status: 'INVALID_TRANSACTION' }]
  ])('success: %s', async (_name, extra) => {
    const d = await makeDeposit();
    gateway({ V: valid(d, extra) });
    const res = await post('success', d, 'V');
    expect(res.headers.location).toBe('/payment/history');
    await expectPendingNoCredit(d);
    const saved = await row(d);
    expect(saved.gateway_val_id).toBe('V');
    expect(saved.gateway_response).toBeTruthy();
  });

  test('IPN-এ অমিল হলেও pending', async () => {
    const d = await makeDeposit();
    gateway({ V: valid(d, { amount: '499.00' }) });
    await post('ipn', d, 'V');
    await expectPendingNoCredit(d);
  });

  test('অমিলের পরে বৈধ IPN এলে ঠিক একবার ক্রেডিট', async () => {
    const d = await makeDeposit();
    gateway({ BAD: valid(d, { amount: '499.00' }), GOOD: valid(d) });
    await post('success', d, 'BAD');
    await post('ipn', d, 'GOOD');
    await post('ipn', d, 'GOOD');
    expect((await row(d)).status).toBe('approved');
    expect(await coins(d)).toBe(500);
    expect(await credits(d)).toBe(1);
  });
});

describe('গেটওয়ে স্পষ্টভাবে ব্যর্থ বললে rejected', () => {
  test.each(['success', 'ipn'].flatMap((p) => ['FAILED', 'CANCELLED', 'EXPIRED'].map((s) => [p, s])))(
    '%s: %s', async (path, status) => {
      const d = await makeDeposit();
      gateway({ V: valid(d, { status }) });
      await post(path, d, 'V');
      expect((await row(d)).status).toBe('rejected');
      expect(await coins(d)).toBe(0);
    });

  test('অন্য ট্রানজেকশনের FAILED উত্তরে rejected হয় না', async () => {
    const d = await makeDeposit();
    gateway({ V: valid(d, { status: 'FAILED', tran_id: 'OTHER' }) });
    await post('success', d, 'V');
    await post('ipn', d, 'V');
    await expectPendingNoCredit(d);
  });
});

describe('success ও IPN — যেকোনো ক্রমে ক্রেডিট ঠিক একবার', () => {
  test.each([
    ['success তারপর IPN', ['success', 'ipn']],
    ['IPN তারপর success', ['ipn', 'success']]
  ])('%s', async (_name, order) => {
    const d = await makeDeposit();
    gateway({ V: valid(d) });
    for (const path of order) await post(path, d, 'V');
    expect(await coins(d)).toBe(500);
    expect(await credits(d)).toBe(1);
  });

  test('একসাথে', async () => {
    const d = await makeDeposit();
    gateway({ V: valid(d) });
    await Promise.all([post('success', d, 'V'), post('ipn', d, 'V'), post('success', d, 'V'), post('ipn', d, 'V')]);
    expect((await row(d)).status).toBe('approved');
    expect(await coins(d)).toBe(500);
    expect(await credits(d)).toBe(1);
  });
});
