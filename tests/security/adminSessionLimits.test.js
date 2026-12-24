// অ্যাডমিন সেশন: ৩০ দিন নিষ্ক্রিয়তা, সর্বোচ্চ ৯০ দিন; লগইনের মাঝের ধাপ ১০ মিনিট ও পাসওয়ার্ড বদলে বাতিল;
// 2FA চালু থাকলে পুরোনো সেটআপ সেশন দিয়ে তা বদলানো যায় না।
process.env.REDIS_ENABLED = 'false';
process.env.SESSION_STORE_TYPE = 'postgres';
const bcrypt = require('bcryptjs');
const speakeasy = require('speakeasy');
const { pool } = require('../../db');
const { getCsrfAgent, extractCsrfToken, uniqueUsername, REALISTIC_UA } = require('../helpers/app');
const { enableAdmin2FA, admin2faCode } = require('../helpers/admin2fa');

const PASSWORD = 'SecurePass123456';
const MIN = 60000;
const DAY = 24 * 60 * MIN;
async function makeAdmin(with2fa = true) {
  const username = uniqueUsername('asl');
  const { id } = (await pool.query(
    `INSERT INTO users (username, email, password, role, role_key, email_verified, coins)
     VALUES ($1, $3, $2, 'admin', 'super_admin', true, 0) RETURNING id`, [username, await bcrypt.hash(PASSWORD, 4), `${username}@example.test`])).rows[0];
  if (with2fa) await enableAdmin2FA(id);
  return { id, username };
}
async function passwordStep(a, path = '/admin/login') {
  const { agent, token } = await getCsrfAgent(path);
  const res = await agent.post(path).set('User-Agent', REALISTIC_UA).type('form')
    .send({ username: a.username, identifier: a.username, password: PASSWORD, _csrf: token });
  return { agent, to: res.headers.location };
}
async function codeStep(agent, a, code) {
  const page = await agent.get('/admin/login/2fa');
  return agent.post('/admin/login/2fa').type('form').send({ token: code || await admin2faCode(a.id), _csrf: extractCsrfToken(page.text) });
}
async function login(a) {
  const { agent } = await passwordStep(a);
  const res = await codeStep(agent, a);
  expect(res.headers.location).toBe('/admin');
  return { agent, res };
}
const sess = async (a, key = 'user') => (await pool.query(`SELECT sid, sess, expire FROM user_sessions WHERE sess->'${key}'->>'username' = $1`, [a.username])).rows[0];
/** সেশনের ভেতরের সময় পিছিয়ে দেওয়া; কুকি ও সারির মেয়াদ ইচ্ছা করে লম্বা রাখা হয়, যাতে সার্ভারের নিজের যাচাই ধরা পড়ে */
async function rewind(a, changes) {
  const s = await sess(a);
  for (const [k, ms] of Object.entries(changes)) s.sess[k] -= ms;
  await pool.query(`UPDATE user_sessions SET sess = $1, expire = NOW() + INTERVAL '1 day' WHERE sid = $2`, [s.sess, s.sid]);
}
const open = async (agent, headers = {}) => (await agent.get('/admin').set(headers)).status;

test('লগইনের পর কুকি ও সারি ৩০ দিনের; "মনে রাখা" কুকি বসে না', async () => {
  const a = await makeAdmin();
  const { agent, res } = await login(a);
  const left = (new Date((await sess(a)).expire) - Date.now()) / DAY;
  expect(left).toBeGreaterThan(29.9); expect(left).toBeLessThan(30.1);
  const cookies = [].concat(res.headers['set-cookie']);
  const sid = cookies.find((c) => c.startsWith('connect.sid='));
  const cookieDays = (new Date(/Expires=([^;]+)/.exec(sid)[1]) - Date.now()) / DAY;
  expect(cookieDays).toBeGreaterThan(29.9); expect(cookieDays).toBeLessThan(30.1);
  expect(cookies.filter((c) => /^livo_a?rt=[^;]/.test(c))).toEqual([]);
  expect((await pool.query('SELECT 1 FROM refresh_tokens WHERE user_id = $1', [a.id])).rowCount).toBe(0);
  expect(await open(agent)).toBe(200);
});

test('৩০ দিন কাজ না করলে শেষ; কাজ করলে বাড়ে', async () => {
  const a = await makeAdmin();
  const { agent } = await login(a);
  await rewind(a, { adminSeenAt: 29 * DAY });
  expect(await open(agent)).toBe(200);
  expect(Date.now() - (await sess(a)).sess.adminSeenAt).toBeLessThan(MIN);
  await rewind(a, { adminSeenAt: 31 * DAY });
  const r = await agent.get('/admin');
  expect([r.status, r.headers.location]).toEqual([302, '/admin/login']);
  expect(await sess(a)).toBeUndefined();
});

test('খোলা পাতার নিজে নিজে পাঠানো অনুরোধে মেয়াদ বাড়ে না', async () => {
  const a = await makeAdmin();
  const { agent } = await login(a);
  await rewind(a, { adminSeenAt: 20 * DAY });
  const { adminSeenAt } = (await sess(a)).sess;
  const csrf = extractCsrfToken((await agent.get('/admin').set('Sec-Fetch-Mode', 'cors')).text);
  await agent.get('/admin/api/notification-counts').set('Accept', 'application/json');
  expect((await agent.post('/auth/refresh').set('X-CSRF-Token', csrf)).status).toBe(200);
  const s = await sess(a);
  expect(s.sess.adminSeenAt).toBe(adminSeenAt);
  expect((new Date(s.expire) - Date.now()) / DAY).toBeLessThan(10.1);
  await agent.get('/admin').set('Sec-Fetch-Mode', 'navigate');
  expect((await sess(a)).sess.adminSeenAt).toBeGreaterThan(adminSeenAt);
});

test('৯০ দিন পর কাজ চলতে থাকলেও শেষ; শেষ দিকে মেয়াদ বাকি সময়ের বেশি নয়', async () => {
  const a = await makeAdmin();
  const { agent } = await login(a);
  await rewind(a, { adminLoginAt: 90 * DAY - 5 * MIN });
  expect(await open(agent)).toBe(200);
  expect((new Date((await sess(a)).expire) - Date.now()) / MIN).toBeLessThan(5.1);
  await rewind(a, { adminLoginAt: 6 * MIN });
  expect(await open(agent)).toBe(302);
});

describe.each(['/admin/login', '/login'])('লগইনের মাঝের ধাপ (%s)', (path) => {
  const age = (a, key, ms) => pool.query(
    `UPDATE user_sessions SET sess = jsonb_set(sess::jsonb, '{${key},at}', to_jsonb($1::bigint)) WHERE sess->'${key}'->>'username' = $2`, [Date.now() - ms, a.username]);
  const newPassword = async (a) => pool.query('UPDATE users SET password = $1 WHERE id = $2', [await bcrypt.hash('AnotherPass12345', 4), a.id]);

  test('2FA কোডের ধাপ ১০ মিনিট পর বাতিল', async () => {
    const a = await makeAdmin();
    const { agent, to } = await passwordStep(a, path);
    expect(to).toBe('/admin/login/2fa');
    await age(a, 'pending2FA', 9 * MIN);
    expect((await agent.get('/admin/login/2fa')).status).toBe(200);
    await age(a, 'pending2FA', 11 * MIN);
    expect((await agent.get('/admin/login/2fa')).headers.location).toBe('/admin/login');
  });

  test('পাসওয়ার্ড বদলালে সঠিক কোড দিয়েও ঢোকা যায় না', async () => {
    const a = await makeAdmin();
    const { agent } = await passwordStep(a, path);
    await newPassword(a);
    expect((await codeStep(agent, a)).headers.location).toBe('/admin/login');
    expect(await open(agent)).toBe(302);
  });

  test('2FA সেটআপের ধাপ: পাসওয়ার্ড বদলালে বাতিল', async () => {
    const a = await makeAdmin(false);
    const { agent, to } = await passwordStep(a, path);
    expect(to).toBe('/admin/2fa/mandatory-setup');
    expect((await agent.get(to)).status).toBe(200);
    await newPassword(a);
    expect((await agent.get(to)).headers.location).toBe('/admin/login');
  });

  test('অন্য কোথাও 2FA চালু হয়ে গেলে পুরোনো সেটআপ সেশন তা বদলাতে পারে না', async () => {
    const a = await makeAdmin(false);
    const { agent, to } = await passwordStep(a, path);
    const page = await agent.get(to);
    const { pendingEnrollmentSecret } = (await sess(a, 'pendingEnrollment')).sess;
    await enableAdmin2FA(a.id);
    const row = async () => (await pool.query('SELECT totp_secret, totp_backup_codes FROM users WHERE id = $1', [a.id])).rows[0];
    const before = await row();
    const res = await agent.post('/admin/2fa/mandatory-setup/verify').type('form')
      .send({ token: speakeasy.totp({ secret: pendingEnrollmentSecret, encoding: 'base32' }), _csrf: extractCsrfToken(page.text) });
    expect(res.headers.location).toBe('/admin/login');
    expect(await row()).toEqual(before);
    expect(await open(agent)).toBe(302);
  });
});

test('স্বাভাবিক 2FA সেটআপ এক সেশনেই শেষ হয় ও প্যানেল খোলে', async () => {
  const a = await makeAdmin(false);
  const { agent, to } = await passwordStep(a);
  const page = await agent.get(to);
  const { pendingEnrollmentSecret: secret } = (await sess(a, 'pendingEnrollment')).sess;
  const res = await agent.post('/admin/2fa/mandatory-setup/verify').type('form')
    .send({ token: speakeasy.totp({ secret, encoding: 'base32' }), _csrf: extractCsrfToken(page.text) });
  expect(res.status).toBe(200);
  expect(await open(agent)).toBe(200);
});
