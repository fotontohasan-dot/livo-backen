// users.password_unusable: শুধু Google দিয়ে নতুন অ্যাকাউন্টে true; লিংক হওয়া লোকাল অ্যাকাউন্টে নয়;
// পাসওয়ার্ড বদল/রিসেট সফল হলে false।
jest.mock('../../services/googleAuth');

const supertest = require('supertest');
const googleAuth = require('../../services/googleAuth');
const { pool } = require('../../db');
const { hashToken } = require('../../utils/tokens');
const { app, getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken } = require('../helpers/app');

const PW = 'SecurePass123';
const ua = (r) => r.set('User-Agent', REALISTIC_UA);
const flag = async (id) => (await pool.query('SELECT password_unusable FROM users WHERE id=$1', [id])).rows[0].password_unusable;

function fakeIp() {
  const o = () => Math.floor(Math.random() * 254) + 1;
  return `10.${o()}.${o()}.${o()}`;
}

async function googleLogin(profile) {
  googleAuth.isConfigured.mockReturnValue(true);
  googleAuth.generateAuthUrl.mockImplementation((u, state, nonce) => `https://accounts.google.com/mock?state=${state}&nonce=${nonce}`);
  googleAuth.exchangeCodeForProfile.mockImplementation(async () => profile);
  const ip = fakeIp();
  const agent = supertest.agent(app);
  const get = (p) => agent.get(p).set('X-Forwarded-For', ip).set('User-Agent', REALISTIC_UA);
  const start = await get('/auth/google');
  const state = new URL(start.headers.location).searchParams.get('state');
  return get(`/auth/google/callback?code=c&state=${state}`);
}

async function registerUser(email) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await ua(agent.post('/register')).type('form').send({
    username, email, phone: uniquePhone(), password: PW, confirmPassword: PW, _csrf: token
  });
  const r = await pool.query('SELECT id FROM users WHERE username=$1', [username]);
  return { agent, userId: r.rows[0].id };
}

test('Google দিয়ে নতুন অ্যাকাউন্ট → password_unusable = true', async () => {
  const email = `pu_new_${Date.now()}@example.com`;
  await googleLogin({ googleId: `g_pu_${Date.now()}`, email, emailVerified: true, name: 'PU', picture: null });
  const r = await pool.query('SELECT password_unusable FROM users WHERE email=$1', [email]);
  expect(r.rows[0].password_unusable).toBe(true);
});

test('বিদ্যমান লোকাল অ্যাকাউন্ট Google-এ লিংক হলে password_unusable = false থাকে', async () => {
  const email = `pu_link_${Date.now()}@example.com`;
  const u = await registerUser(email);
  await googleLogin({ googleId: `g_pul_${Date.now()}`, email, emailVerified: true, name: 'PL', picture: null });
  expect(await flag(u.userId)).toBe(false);
});

test('নতুন ইউজারের ডিফল্ট false', async () => {
  const u = await registerUser(`pu_def_${Date.now()}@example.com`);
  expect(await flag(u.userId)).toBe(false);
});

test('change-password সফল হলে password_unusable = false', async () => {
  const u = await registerUser(`pu_chg_${Date.now()}@example.com`);
  await pool.query('UPDATE users SET password_unusable = true WHERE id=$1', [u.userId]);
  const page = await ua(u.agent.get('/profile/security/login-password'));
  const r = await ua(u.agent.post('/profile/change-password')).type('form').send({
    current_password: PW, new_password: 'BrandNew#9876', confirmPassword: 'BrandNew#9876', _csrf: extractCsrfToken(page.text)
  });
  expect(r.status).toBe(302);
  expect(await flag(u.userId)).toBe(false);
});

test('টোকেন দিয়ে পাসওয়ার্ড রিসেট সফল হলে password_unusable = false', async () => {
  const u = await registerUser(`pu_tok_${Date.now()}@example.com`);
  const tok = `tok_${Date.now()}_${Math.random().toString(36).slice(2)}`;
  await pool.query(
    `UPDATE users SET password_unusable = true, reset_token = $2, reset_token_expiry = NOW() + INTERVAL '1 hour' WHERE id=$1`,
    [u.userId, hashToken(tok)]
  );
  const { agent, token } = await getCsrfAgent('/forgot-password');
  const r = await ua(agent.post(`/reset-password/${tok}`)).type('form').send({ password: 'ResetNew#4567', confirmPassword: 'ResetNew#4567', _csrf: token });
  expect(r.status).toBe(302);
  expect(await flag(u.userId)).toBe(false);
});
