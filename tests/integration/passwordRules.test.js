// দুর্বল পাসওয়ার্ড কোনো পথেই বসে না; PIN রিসেট হলে নোটিশ যায় ও উইথড্র চলে।
const bcrypt = require('bcryptjs');
const crypto = require('crypto');
const { pool } = require('../../db');
const passwordHash = require('../../services/passwordHash');
const { getCsrfAgent, extractCsrfToken, uniqueUsername, uniquePhone } = require('../helpers/app');
const { PASSWORD, openWithdrawWindow, makeWithdrawUser, walletIdOf } = require('../helpers/withdrawUser');
const resetCodes = require('../../services/passwordResetCodes');

const row = async (id) => (await pool.query('SELECT * FROM users WHERE id = $1', [id])).rows[0];
const is = async (id, plain) => passwordHash.verify(plain, (await row(id)).password);
const weak = (u) => ['12345678', 'Password123', u.username.toUpperCase(), `x${u.phone}`];
async function register(password, username = uniqueUsername('pr'), phone = uniquePhone()) {
  const { agent, token } = await getCsrfAgent('/register');
  await agent.post('/register').type('form').send({ username, phone, password, confirmPassword: password, _csrf: token });
  const user = (await pool.query('SELECT id, username, phone FROM users WHERE username = $1', [username])).rows[0];
  return user && { agent, ...user };
}
async function submit(page, body) {
  const { agent, token } = await getCsrfAgent(page);
  return agent.post(page).type('form').send({ ...body, confirmPassword: body.password, _csrf: token });
}

test('রেজিস্ট্রেশন', async () => {
  for (const pick of [0, 1, 2, 3]) {
    const who = { username: uniqueUsername('pr'), phone: uniquePhone() };
    expect(await register(weak(who)[pick], who.username, who.phone)).toBeUndefined();
  }
  expect(await register('k4Lmw-29')).toBeTruthy();
});

test('প্রোফাইল থেকে বদল, কোড দিয়ে রিসেট ও রিসেট লিংক', async () => {
  const u = await register(PASSWORD);
  const change = async (p) => u.agent.post('/profile/change-password').type('form').send({ currentPassword: PASSWORD, newPassword: p, confirmPassword: p,
    _csrf: extractCsrfToken((await u.agent.get('/profile/security/login-password')).text) });
  const { code } = await resetCodes.revealCode((await resetCodes.createRequest(u.id)).id, null);
  const byCode = (p) => submit('/reset-password/code', { identifier: u.username, code, password: p });
  const token = crypto.randomBytes(32).toString('hex');
  await pool.query(`UPDATE users SET reset_token = $2, reset_token_expiry = NOW() + INTERVAL '10 minutes' WHERE id = $1`,
    [u.id, crypto.createHash('sha256').update(token).digest('hex')]);
  const byLink = (p) => submit(`/reset-password/${token}`, { password: p });
  for (const go of [change, byCode, byLink]) for (const p of weak(u)) { await go(p); expect(await is(u.id, PASSWORD)).toBe(true); }
  await byCode('k4Lmw-29'); // দুর্বল পাসওয়ার্ডে কোড খরচ হয়নি
  expect(await is(u.id, 'k4Lmw-29')).toBe(true);
});

test('ভুলে গেছি পাতা: সহজ বা দেওয়া পরিচয় বাতিল, আর উত্তরে অ্যাকাউন্ট আছে কি না বোঝা যায় না', async () => {
  const u = await register(PASSWORD);
  const flash = async (identifier, password) => (await submit('/forgot-password', { identifier, password })).headers.location;
  const ghost = uniqueUsername('gh');
  for (const id of [u.username, ghost]) {
    expect(await flash(id, 'Password123')).toBe('/forgot-password');
    expect(await flash(id, `${id}1`)).toBe('/forgot-password');
    expect(await flash(id, 'k4Lmw-29')).toBe('/login');
  }
  expect(await is(u.id, 'k4Lmw-29')).toBe(true);
});

test('আগের দুর্বল পাসওয়ার্ডে লগইন চলে', async () => {
  const u = await register(PASSWORD);
  await pool.query('UPDATE users SET password = $1 WHERE id = $2', [await bcrypt.hash('12345678', 4), u.id]);
  expect((await submit('/login', { identifier: u.username, password: '12345678' })).headers.location).not.toMatch(/login/);
});

test('PIN রিসেট হলে ইউজার নোটিশ পায় এবং সাথে সাথে উইথড্র চলে; ভুল পাসওয়ার্ডে নোটিশ নেই', async () => {
  await openWithdrawWindow();
  const u = await makeWithdrawUser(5000);
  const csrf = async () => extractCsrfToken((await u.agent.get('/profile/security/security')).text);
  const reset = async (accountPassword) => u.agent.post('/profile/withdraw-pin/reset').type('form')
    .send({ accountPassword, newPin: '907341', confirmNewPin: '907341', _csrf: await csrf() });
  const notes = async () => (await pool.query('SELECT title FROM notifications WHERE user_id = $1 AND title = $2', [u.id, require('../../locales/bn.json').pin_reset_title])).rowCount;
  await reset('WrongPassword999');
  expect(await notes()).toBe(0);
  await reset(PASSWORD);
  expect(await notes()).toBe(1);
  await u.agent.post('/payment/withdraw').type('form')
    .send({ wallet_id: await walletIdOf(u.id), amount: '500', password: PASSWORD, withdraw_pin: '907341', _csrf: await csrf() });
  expect((await pool.query(`SELECT 1 FROM payment_requests WHERE user_id = $1 AND type = 'withdraw'`, [u.id])).rowCount).toBe(1);
});
