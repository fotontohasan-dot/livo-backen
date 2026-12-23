// অ্যাডমিনকে "মনে রাখা" হয় না: সেশন শেষ হলে পাসওয়ার্ড ও ২FA দুটোই লাগে, পুরোনো `livo_art` কুকি থাকলেও।
const speakeasy = require('speakeasy');
const { pool } = require('../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken, freshRequest } = require('./helpers/app');
const { generateBackupCodes, hashBackupCodes } = require('../services/twofactor');
const secretBox = require('../utils/secretBox');
const { hashToken } = require('../utils/tokens');

function cookieValue(res, name) {
  const line = (res.headers['set-cookie'] || []).find((c) => c.startsWith(name + '='));
  return line ? decodeURIComponent(line.split(';')[0].slice(name.length + 1)) : null;
}
const cookieLine = (res, name) => (res.headers['set-cookie'] || []).find((c) => c.startsWith(name + '=')) || '';

async function makeAdmin(password = 'SecurePass123') {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password, confirmPassword: password, _csrf: token });
  const secret = speakeasy.generateSecret({ length: 20 }).base32;
  const hashed = await hashBackupCodes(generateBackupCodes(5));
  const r = await pool.query(
    `UPDATE users SET role='admin', role_key = 'super_admin', totp_secret=$1, totp_enabled=true, totp_backup_codes=$2, totp_last_used_step=NULL
     WHERE username=$3 RETURNING id`, [secretBox.encrypt(secret), hashed, username]);
  return { id: r.rows[0].id, username, password, secret };
}

// পূর্ণ লগইন: username+password → ২FA কোড। ফেরত: কুকিসহ শেষ রেসপন্স ও ip
async function fullAdminLogin(a) {
  const { agent, ip } = await getCsrfAgent('/admin/login');
  const page = await agent.get('/admin/login');
  await agent.post('/admin/login').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username: a.username, password: a.password, _csrf: extractCsrfToken(page.text) });
  const twofa = await agent.get('/admin/login/2fa');
  const code = speakeasy.totp({ secret: a.secret, encoding: 'base32' });
  const done = await agent.post('/admin/login/2fa').set('User-Agent', REALISTIC_UA).type('form')
    .send({ token: code, _csrf: extractCsrfToken(twofa.text) });
  return { done, ip, agent };
}

// সেশন কুকি নেই, শুধু পুরোনো অ্যাডমিন কুকি (আগের সংস্করণ যেমন দিত: DB-তে kind='admin' সারিসহ)
const onlyOldCookie = (ip, art, path = '/admin') =>
  freshRequest(ip).get(path).set('User-Agent', REALISTIC_UA).set('Cookie', `livo_art=${art}`);
async function oldAdminToken(userId) {
  const token = require('crypto').randomBytes(32).toString('hex');
  await pool.query(
    `INSERT INTO refresh_tokens (user_id, token_hash, family_id, family_started_at, expires_at, kind)
     VALUES ($1, $2, gen_random_uuid(), NOW(), NOW() + INTERVAL '30 days', 'admin')`, [userId, hashToken(token)]);
  return token;
}

describe('Admin is never remembered', () => {
  test('২FA-র পর কোনো স্থায়ী কুকি বা টোকেন তৈরি হয় না', async () => {
    const a = await makeAdmin();
    const tokens = async () => (await pool.query('SELECT id FROM refresh_tokens WHERE user_id=$1 ORDER BY id', [a.id])).rows;
    const before = await tokens(); // সাধারণ ইউজার থাকার সময়ের
    const { done } = await fullAdminLogin(a);
    expect(done.headers.location).toBe('/admin');
    expect(cookieValue(done, 'livo_art')).toBeFalsy();
    expect(cookieValue(done, 'livo_rt')).toBeFalsy();
    expect(await tokens()).toEqual(before);
  });

  test.each(['/admin', '/admin/users', '/admin/login/2fa'])('পুরোনো কুকিতে %s → লগইন পাতা (২FA ধাপে নয়), কুকি মোছে', async (path) => {
    const a = await makeAdmin();
    const r = await onlyOldCookie(undefined, await oldAdminToken(a.id), path);
    expect([r.status, r.headers.location]).toEqual([302, '/admin/login']);
    expect(cookieLine(r, 'livo_art')).toMatch(/^livo_art=;.*Path=\/admin/);
  });

  test('অ্যাডমিনের পুরোনো টোকেন ইউজার-কুকি (livo_rt) হিসেবেও চলে না', async () => {
    const a = await makeAdmin();
    const r = await freshRequest().get('/profile').set('User-Agent', REALISTIC_UA).set('Cookie', `livo_rt=${await oldAdminToken(a.id)}`);
    expect(r.headers.location).toBe('/login');
  });

  test('ইউজার-কুকি (livo_rt) অ্যাডমিন কুকি হিসেবে চলে না', async () => {
    const { agent, token, ip } = await getCsrfAgent('/register');
    const reg = await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
      .send({ username: uniqueUsername(), phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
    const r = await onlyOldCookie(ip, cookieValue(reg, 'livo_rt'), '/admin');
    expect(r.headers.location).toMatch(/^\/admin\/login$/);
  });

  test('লগআউটের পর একই সেশন কুকি আর চলে না', async () => {
    const a = await makeAdmin();
    const { agent } = await fullAdminLogin(a);
    const page = await agent.get('/admin');
    expect(page.status).toBe(200);
    const out = await agent.post('/admin/logout').set('User-Agent', REALISTIC_UA).type('form').send({ _csrf: extractCsrfToken(page.text) });
    expect(out.status).toBe(302);
    expect((await agent.get('/admin')).headers.location).toMatch(/^\/admin\/login$/);
  });
});
