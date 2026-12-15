// উইথড্র সীমা (site_settings: max_withdraw_per_request, max_withdraw_per_day) ও race।
// সীমার মান টেস্ট বসায় না — বিদ্যমান site_settings থেকে পড়ে।
const { pool } = require('../../db');
const { openWithdrawWindow, makeWithdrawUser, withdraw } = require('../helpers/withdrawUser');

let perRequest;
let perDay;
const requests = async (id) => (await pool.query(`SELECT amount, status FROM payment_requests WHERE user_id=$1 AND type='withdraw'`, [id])).rows;
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id=$1', [id])).rows[0].coins);

beforeAll(async () => {
  await openWithdrawWindow();
  const r = await pool.query(`SELECT key, value FROM site_settings WHERE key IN ('max_withdraw_per_request','max_withdraw_per_day')`);
  const m = Object.fromEntries(r.rows.map((x) => [x.key, Number(x.value)]));
  perRequest = m.max_withdraw_per_request;
  perDay = m.max_withdraw_per_day;
  expect(perRequest).toBeGreaterThan(0);
  expect(perDay).toBeGreaterThan(perRequest);
});

test('প্রতি-রিকোয়েস্ট সীমার বেশি → প্রত্যাখ্যান, টাকা কাটে না', async () => {
  const u = await makeWithdrawUser(perRequest * 3);
  await withdraw(u, perRequest + 1);
  expect(await requests(u.id)).toHaveLength(0);
  expect(await coins(u.id)).toBe(perRequest * 3);
});

test('প্রতি-রিকোয়েস্ট সীমার সমান → গৃহীত', async () => {
  const u = await makeWithdrawUser(perRequest);
  await withdraw(u, perRequest);
  expect(await requests(u.id)).toHaveLength(1);
});

test('দৈনিক সীমা: আজকের pending/approved যোগ হয়ে সীমা পেরোলে প্রত্যাখ্যান; rejected গোনা হয় না', async () => {
  const u = await makeWithdrawUser(perDay * 2);
  const used = perDay - 300;
  await pool.query(
    `INSERT INTO payment_requests (user_id, type, method, amount, account_number, status) VALUES
       ($1,'withdraw','bkash',$2,'01700000000','approved'),
       ($1,'withdraw','bkash',5000,'01700000000','rejected')`,
    [u.id, used]
  );
  await withdraw(u, 500);
  expect((await requests(u.id)).filter((r) => r.status === 'pending')).toHaveLength(0);
  await withdraw(u, 300);
  expect((await requests(u.id)).filter((r) => r.status === 'pending')).toHaveLength(1);
});

test('টার্নওভার বাকি থাকলে উইথড্র লক (একই transaction-এ)', async () => {
  const u = await makeWithdrawUser(1000);
  await pool.query(
    `INSERT INTO deposit_turnovers (user_id, source, deposit_amount, bonus_amount, multiplier, required, status)
     VALUES ($1, 'deposit', 500, 0, 2, 1000, 'active')`,
    [u.id]
  );
  await withdraw(u, 500);
  expect(await requests(u.id)).toHaveLength(0);
  expect(await coins(u.id)).toBe(1000);
});

test('race: একই ইউজারের দুটো সমান্তরাল উইথড্র মিলে দৈনিক সীমা পেরোলে অন্তত একটি প্রত্যাখ্যাত', async () => {
  const u = await makeWithdrawUser(perDay * 2);
  const each = 2000;
  await pool.query(
    `INSERT INTO payment_requests (user_id, type, method, amount, account_number, status)
     VALUES ($1,'withdraw','bkash',$2,'01700000000','approved')`,
    [u.id, perDay - each - 1000]
  );
  // প্রতিটি একা সীমার ভেতরে, দুটো একসাথে সীমার বাইরে
  await Promise.all([withdraw(u, each), withdraw(u, each)]);
  const pending = (await requests(u.id)).filter((r) => r.status === 'pending');
  expect(pending.length).toBe(1);
  const total = (await requests(u.id)).filter((r) => ['pending', 'approved'].includes(r.status)).reduce((s, r) => s + Number(r.amount), 0);
  expect(total).toBeLessThanOrEqual(perDay);
});
