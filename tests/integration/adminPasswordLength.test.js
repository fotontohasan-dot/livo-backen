// tests/integration/adminPasswordLength.test.js
// অ্যাডমিন/স্টাফ/এজেন্ট অ্যাকাউন্টের পাসওয়ার্ড প্রতিটা পথে কমপক্ষে ১৪ অক্ষর; সাধারণ ইউজার ৮।
const crypto = require('crypto');
const { pool } = require('../../db');
const passwordHash = require('../../services/passwordHash');
const { getCsrfAgent, uniqueUsername, uniquePhone, extractCsrfToken } = require('../helpers/app');
const { enableAdmin2FA, admin2faCode } = require('../helpers/admin2fa');
const resetCodes = require('../../services/passwordResetCodes');

const PASSWORD = 'SecurePass123';
const THIRTEEN = 'Kdwmqzpx12749';
const FOURTEEN = 'Kdwmqzpx127490';

async function registerUser(fields = {}) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('pl');
  await agent.post('/register').type('form').send({ username, phone: uniquePhone(), password: PASSWORD, confirmPassword: PASSWORD, _csrf: token });
  const id = (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id;
  await pool.query('UPDATE users SET role = $2, role_key = $3 WHERE id = $1', [id, fields.role || 'user', fields.role_key || null]);
  return { agent, id, username };
}
const is = async (id, plain) => passwordHash.verify(plain, (await pool.query('SELECT password FROM users WHERE id = $1', [id])).rows[0].password);
const csrf = async (agent, path) => extractCsrfToken((await agent.get(path)).text);
const post = async (agent, url, body, page) => agent.post(url).type('form').send({ ...body, _csrf: await csrf(agent, page) });
const KINDS = [['admin', { role: 'admin' }], ['role_key', { role: 'user', role_key: 'support' }]];

test.each(KINDS)('প্রোফাইল থেকে বদল (%s): ১৩ নয়, ১৪ চলে', async (_n, fields) => {
  const u = await registerUser(fields);
  const change = (p) => post(u.agent, '/profile/change-password', { currentPassword: PASSWORD, newPassword: p, confirmPassword: p }, '/profile/security/security');
  await change(THIRTEEN);
  expect(await is(u.id, PASSWORD)).toBe(true);
  await change(FOURTEEN);
  expect(await is(u.id, FOURTEEN)).toBe(true);
});

test.each(KINDS)('অ্যাডমিনের দেওয়া কোড (%s): স্টাফের জন্য তৈরি হয় না, আগে তৈরি কোডও কোনো দৈর্ঘ্যেই চলে না', async (_n, fields) => {
  const u = await registerUser();
  const r = await resetCodes.createRequest(u.id);
  const { code } = await resetCodes.revealCode(r.id, null);
  await pool.query('UPDATE users SET role = $2, role_key = $3 WHERE id = $1', [u.id, fields.role, fields.role_key || null]);
  for (const password of [THIRTEEN, FOURTEEN, 'Abcdefg1234567']) {
    const { agent, token } = await getCsrfAgent('/reset-password/code');
    await agent.post('/reset-password/code').type('form').send({ identifier: u.username, code, password, confirmPassword: password, _csrf: token });
    expect(await is(u.id, PASSWORD)).toBe(true);
  }
  expect(await resetCodes.createRequest(u.id)).toBeNull();
});

test('রিসেট লিংক: অ্যাডমিনে ১৩ নয়, ১৪ চলে; সাধারণ ইউজারে ৮ চলে', async () => {
  const submit = async (u, password) => {
    const token = crypto.randomBytes(32).toString('hex');
    await pool.query(`UPDATE users SET reset_token = $2, reset_token_expiry = NOW() + INTERVAL '10 minutes' WHERE id = $1`,
      [u.id, crypto.createHash('sha256').update(token).digest('hex')]);
    const a = await getCsrfAgent(`/reset-password/${token}`);
    await a.agent.post(`/reset-password/${token}`).type('form').send({ password, confirmPassword: password, _csrf: a.token });
  };
  const adm = await registerUser({ role: 'admin' });
  await submit(adm, THIRTEEN);
  expect(await is(adm.id, PASSWORD)).toBe(true);
  await submit(adm, FOURTEEN);
  expect(await is(adm.id, FOURTEEN)).toBe(true);
  const u = await registerUser();
  await submit(u, 'kmp12945');
  expect(await is(u.id, 'kmp12945')).toBe(true);
});

test('ইউজারকে অ্যাডমিন বানালে ১৪ অক্ষরের নতুন পাসওয়ার্ড না দেওয়া পর্যন্ত প্যানেলে ঢোকা যায় না', async () => {
  const owner = await registerUser({ role: 'admin', role_key: 'super_admin' });
  await enableAdmin2FA(owner.id);
  const u = await registerUser();
  await post(owner.agent, '/admin/settings/admins/promote', { username: u.username, twofa_code: await admin2faCode(owner.id) }, '/admin/settings');
  expect((await pool.query('SELECT role FROM users WHERE id = $1', [u.id])).rows[0].role).toBe('admin');
  expect((await u.agent.get('/admin/users')).headers.location).toBe('/profile/security/login-password');
  const change = (p) => post(u.agent, '/profile/change-password', { currentPassword: PASSWORD, newPassword: p, confirmPassword: p }, '/profile/security/login-password');
  await change(THIRTEEN);
  expect((await u.agent.get('/admin/users')).headers.location).toBe('/profile/security/login-password');
  await change(FOURTEEN);
  expect((await u.agent.get('/admin/users')).status).toBe(200);
  // আগে থেকেই অ্যাডমিন হলে আবার promote করলেও কিছু চাপে না
  await post(owner.agent, '/admin/settings/admins/promote', { username: owner.username, twofa_code: await admin2faCode(owner.id) }, '/admin/settings');
  expect((await owner.agent.get('/admin/users')).status).toBe(200);
});
