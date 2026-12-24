// ইউজার ডিপোজিট বা উইথড্র চাইলে প্রতিটা অ্যাডমিনের নোটিফিকেশন জমা হয়; ইউজারের নিজের তালিকায় সেটা যায় না।
// RLS চালু রেখেও চলে (jest.rls.config.js): তখন অনুরোধটা ইউজারের, সারিটা অ্যাডমিনের।
const { pool } = require('../../db');
const { uniqueUsername, extractCsrfToken } = require('../helpers/app');
const { openWithdrawWindow, makeWithdrawUser, withdraw } = require('../helpers/withdrawUser');
const { runForUser } = require('../../services/dbContext');
const { processNotificationJob } = require('../../queues/processors/notification');

let admin; let user; let username;
beforeAll(async () => {
  await openWithdrawWindow();
  const name = uniqueUsername('ad');
  admin = (await pool.query("INSERT INTO users (username, password, role, referral_code) VALUES ($1, 'x', 'admin', $1) RETURNING id", [name])).rows[0].id;
  user = await makeWithdrawUser(5000);
  username = (await pool.query('SELECT username FROM users WHERE id = $1', [user.id])).rows[0].username;
});
afterAll(() => pool.query("UPDATE users SET role = 'user' WHERE id = $1", [admin]));

const mentioning = async (id) => (await pool.query('SELECT title FROM notifications WHERE user_id = $1 AND message LIKE $2 ORDER BY id', [id, `${username} %`])).rows.map((r) => r.title);

test('উইথড্র ও ডিপোজিট: অ্যাডমিনের কাছে একটা করে নোটিফিকেশন', async () => {
  expect((await withdraw(user, 500)).status).toBe(302);
  expect(await mentioning(admin)).toEqual(['নতুন উইথড্র রিকোয়েস্ট']);

  const page = await user.agent.get('/payment/deposit');
  const method = /name="method"[^>]*value="([^"]+)"/.exec(page.text) || /<option value="([a-zA-Z]+)"/.exec(page.text);
  const res = await user.agent.post('/payment/deposit').type('form').send({
    method: method ? method[1] : 'bkash', amount: '500', transaction_id: `AN${Date.now().toString(36).toUpperCase()}X`, account_number: '01712345678', _csrf: extractCsrfToken(page.text)
  });
  expect(res.status).toBe(302);
  expect(await mentioning(admin)).toEqual(['নতুন উইথড্র রিকোয়েস্ট', 'নতুন ডিপোজিট রিকোয়েস্ট']);
  expect(await mentioning(user.id)).toEqual([]);
});

test('Redis ছাড়া কিউয়ের নোটিফিকেশন অন্য ইউজারের অনুরোধের ভেতরে চললেও প্রাপকের কাছে জমা হয়', async () => {
  await runForUser(user.id, () => processNotificationJob({ name: 'x', data: { userIds: [admin], title: 't-inline', message: 'm' } }));
  expect((await pool.query("SELECT 1 FROM notifications WHERE user_id = $1 AND title = 't-inline'", [admin])).rowCount).toBe(1);
});
