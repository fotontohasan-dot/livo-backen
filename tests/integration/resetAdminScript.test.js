// scripts/resetAdmin.js: হাতে চালানো অ্যাডমিন রিকভারি।
const { pool } = require('../../db');
const passwordHash = require('../../services/passwordHash');
const { uniqueUsername, uniquePhone, getCsrfAgent } = require('../helpers/app');
const { run } = require('../../scripts/resetAdmin');

const PASSWORD = 'k4Lmw-29xQvT-new';
const logs = [];
const log = { log: (...a) => logs.push(a.join(' ')), error: (...a) => logs.push(a.join(' ')) };
const go = (email, password = PASSWORD, args = ['--yes']) => run({ env: { NEW_ADMIN_EMAIL: email, NEW_ADMIN_PASSWORD: password }, args, log });
const byEmail = async (email) => (await pool.query('SELECT * FROM users WHERE email = $1', [email])).rows;
const newEmail = () => `${uniqueUsername('ra')}@example.test`;
beforeEach(() => { logs.length = 0; });

test('--yes, ইমেইল বা শক্ত পাসওয়ার্ড ছাড়া কিছু হয় না', async () => {
  const email = newEmail();
  expect(await go(email, PASSWORD, [])).toBe(1);
  expect(await go('')).toBe(1);
  expect(await go(email, '')).toBe(1);
  expect(await go(email, 'k4Lmw-29xQvT1')).toBe(1); // ১৩ অক্ষর
  expect(await go(email, 'Password1234567')).toBe(1);
  expect(await byEmail(email)).toEqual([]);
});

test('নতুন অ্যাকাউন্ট তৈরি হয়; পাসওয়ার্ড লগে বা অডিটে যায় না', async () => {
  const email = newEmail();
  expect(await go(email)).toBe(0);
  const [u] = await byEmail(email);
  expect(u).toMatchObject({ role: 'admin', role_key: 'super_admin', email_verified: true });
  expect(await passwordHash.verify(PASSWORD, u.password)).toBe(true);
  const audit = (await pool.query(`SELECT details::text AS d FROM audit_logs WHERE action = 'ADMIN_RECOVERY_EXECUTED' ORDER BY id DESC LIMIT 1`)).rows[0];
  expect(audit.d).toContain(String(u.id));
  expect(logs.join('\n') + audit.d).not.toContain(PASSWORD);
});

test('বিদ্যমান অ্যাকাউন্ট ফেরে, তার পুরনো সেশন বন্ধ হয়; অন্য অ্যাডমিন ও 2FA একই থাকে', async () => {
  const email = newEmail();
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('ra');
  await agent.post('/register').type('form').send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  await pool.query('UPDATE users SET email = $2, is_banned = true, deleted_at = NOW(), totp_enabled = true WHERE username = $1', [username, email]);
  const admins = async () => (await pool.query(`SELECT id, role_key, password FROM users WHERE role = 'admin' AND email IS DISTINCT FROM $1 ORDER BY id`, [email])).rows;
  const before = await admins();
  expect(await go(email.toUpperCase())).toBe(0);
  const [u] = await byEmail(email);
  expect(u).toMatchObject({ username, role: 'admin', role_key: 'super_admin', is_banned: false, deleted_at: null, totp_enabled: true });
  expect(await passwordHash.verify(PASSWORD, u.password)).toBe(true);
  expect((await agent.get('/profile')).headers.location || '').toMatch(/login/);
  expect(await admins()).toEqual(before);
});
