// উইথড্র রিকোয়েস্টে লেজার ডেবিট (type='withdraw_request') একই transaction-এ; বাতিলে refund মেলে;
// ব্যাকফিল স্ক্রিপ্ট idempotent।
const { pool } = require('../../db');
const { rejectPaymentRequestById } = require('../../routes/payment');
const backfill = require('../../scripts/backfillWithdrawLedger');
const { openWithdrawWindow, makeWithdrawUser, withdraw } = require('../helpers/withdrawUser');

const ledgerSum = async (id) => Number((await pool.query('SELECT COALESCE(SUM(amount),0) AS s FROM coin_transactions WHERE user_id=$1', [id])).rows[0].s);
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id=$1', [id])).rows[0].coins);
const lastWithdraw = async (id) => (await pool.query(`SELECT * FROM payment_requests WHERE user_id=$1 AND type='withdraw' ORDER BY id DESC LIMIT 1`, [id])).rows[0];

beforeAll(openWithdrawWindow);
beforeEach(() => jest.spyOn(console, 'log').mockImplementation(() => {}));
afterEach(() => console.log.mockRestore());

test('উইথড্র রিকোয়েস্টে withdraw_request ডেবিট সারি লেখা হয়', async () => {
  const u = await makeWithdrawUser(1000);
  await withdraw(u, 500);
  const req = await lastWithdraw(u.id);
  expect(req).toBeTruthy();
  const rows = (await pool.query(`SELECT * FROM coin_transactions WHERE user_id=$1 AND type='withdraw_request'`, [u.id])).rows;
  expect(rows).toHaveLength(1);
  expect(Number(rows[0].amount)).toBe(-500);
  expect(rows[0].description).toBe(`উইথড্র রিকোয়েস্ট (#${req.id})`);
  expect(await coins(u.id)).toBe(500);
});

test('বাতিল হলে ডেবিট + refund = ০, ব্যালেন্স ফেরে, দ্বিতীয় বাতিলে আর ফেরত নয়', async () => {
  const u = await makeWithdrawUser(1000);
  const before = await ledgerSum(u.id);
  await withdraw(u, 300);
  const req = await lastWithdraw(u.id);
  expect((await rejectPaymentRequestById(req.id)).success).toBe(true);
  expect((await rejectPaymentRequestById(req.id)).success).toBe(false);
  expect(await ledgerSum(u.id)).toBe(before);
  expect(await coins(u.id)).toBe(1000);
  const refunds = (await pool.query(`SELECT 1 FROM coin_transactions WHERE user_id=$1 AND type='withdraw_refund'`, [u.id])).rowCount;
  expect(refunds).toBe(1);
});

test('ব্যাকফিল: পুরনো রিকোয়েস্টে সারি বসায়, created_at মেলে, দুবার চালালে দ্বিগুণ হয় না; dry-run কিছু বদলায় না', async () => {
  const u = await makeWithdrawUser(0);
  const old = (await pool.query(
    `INSERT INTO payment_requests (user_id, type, method, amount, account_number, status, created_at)
     VALUES ($1,'withdraw','bkash',250,'01700000000','approved', NOW() - INTERVAL '3 days') RETURNING id, created_at`,
    [u.id]
  )).rows[0];
  const count = async () => (await pool.query(`SELECT COUNT(*)::int c FROM coin_transactions WHERE description=$1`, [`উইথড্র রিকোয়েস্ট (#${old.id})`])).rows[0].c;

  expect(await backfill.run({ apply: false, pool })).toBe(0);
  expect(await count()).toBe(0);

  expect(await backfill.run({ apply: true, pool })).toBe(0);
  expect(await count()).toBe(1);
  const row = (await pool.query(`SELECT * FROM coin_transactions WHERE description=$1`, [`উইথড্র রিকোয়েস্ট (#${old.id})`])).rows[0];
  expect(Number(row.amount)).toBe(-250);
  expect(new Date(row.created_at).getTime()).toBe(new Date(old.created_at).getTime());

  expect(await backfill.run({ apply: true, pool })).toBe(0);
  expect(await count()).toBe(1);
});

test('ব্যাকফিল: পুরনো ধরনের মেলানো ডেবিট থাকলে নতুন সারি বসে না', async () => {
  const u = await makeWithdrawUser(0);
  const old = (await pool.query(
    `INSERT INTO payment_requests (user_id, type, method, amount, account_number, status)
     VALUES ($1,'withdraw','bkash',120,'01700000000','pending') RETURNING id`, [u.id]
  )).rows[0];
  await pool.query(`INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, -120, 'withdraw', 'old')`, [u.id]);
  await backfill.run({ apply: true, pool });
  const c = (await pool.query(`SELECT COUNT(*)::int c FROM coin_transactions WHERE description=$1`, [`উইথড্র রিকোয়েস্ট (#${old.id})`])).rows[0].c;
  expect(c).toBe(0);
});
