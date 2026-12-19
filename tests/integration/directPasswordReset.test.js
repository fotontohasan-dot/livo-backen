// tests/integration/directPasswordReset.test.js
// /forgot-password: ইউজারনেম / ফোন / ইমেইল + নতুন পাসওয়ার্ড + কনফার্ম → সরাসরি পাসওয়ার্ড বদল।

const bcrypt = require('bcryptjs');
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');

const PASSWORD = 'SecurePass123';
const NEW_PASSWORD = 'BrandNewPass456';

async function registerUser() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('dr');
  const phone = uniquePhone();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone, password: PASSWORD, confirmPassword: PASSWORD, _csrf: token });
  const r = await pool.query('SELECT id, phone FROM users WHERE username = $1', [username]);
  return { username, id: r.rows[0].id, phone: r.rows[0].phone };
}

async function submit(identifier, password = NEW_PASSWORD, confirmPassword = password) {
  const a = await getCsrfAgent('/forgot-password');
  return a.agent.post('/forgot-password').set('User-Agent', REALISTIC_UA).type('form')
    .send({ identifier, password, confirmPassword, _csrf: a.token });
}

async function passwordIs(userId, plain) {
  const r = await pool.query('SELECT password FROM users WHERE id = $1', [userId]);
  return bcrypt.compare(plain, r.rows[0].password);
}

describe('সরাসরি পাসওয়ার্ড রিসেট (/forgot-password)', () => {
  test('পাতায় একটাই পরিচয়ের ঘর আর দুটো পাসওয়ার্ডের ঘর', async () => {
    const { agent } = await getCsrfAgent('/forgot-password');
    const page = await agent.get('/forgot-password');
    expect(page.status).toBe(200);
    expect(page.text).toContain('name="identifier"');
    expect(page.text).toContain('name="password"');
    expect(page.text).toContain('name="confirmPassword"');
  });

  test('ইউজারনেম দিয়ে পাসওয়ার্ড বদলায়, লগইন পাতায় যায়', async () => {
    const u = await registerUser();
    const res = await submit(u.username);
    expect(res.status).toBe(302);
    expect(res.headers.location).toBe('/login');
    expect(await passwordIs(u.id, NEW_PASSWORD)).toBe(true);
  });

  test('ফোন নম্বর দিয়েও কাজ করে', async () => {
    const u = await registerUser();
    const res = await submit(u.phone);
    expect(res.headers.location).toBe('/login');
    expect(await passwordIs(u.id, NEW_PASSWORD)).toBe(true);
  });

  test('ইমেইল দিয়েও কাজ করে (বড়-ছোট হাতের অক্ষর যা-ই হোক)', async () => {
    const u = await registerUser();
    const email = `${u.username}@example.com`;
    await pool.query('UPDATE users SET email = $1 WHERE id = $2', [email, u.id]);
    const res = await submit(email.toUpperCase());
    expect(res.headers.location).toBe('/login');
    expect(await passwordIs(u.id, NEW_PASSWORD)).toBe(true);
  });

  test('ভুল পরিচয়ে কিছু বদলায় না, আবার ফর্মে ফেরে', async () => {
    const res = await submit('no_such_user_zz9');
    expect(res.headers.location).toBe('/forgot-password');
  });

  test('দুই পাসওয়ার্ড না মিললে বদলায় না', async () => {
    const u = await registerUser();
    const res = await submit(u.username, NEW_PASSWORD, 'Different999');
    expect(res.headers.location).toBe('/forgot-password');
    expect(await passwordIs(u.id, PASSWORD)).toBe(true);
  });

  test('৬ অক্ষরের পাসওয়ার্ড চলে', async () => {
    const u = await registerUser();
    const res = await submit(u.username, 'abc123');
    expect(res.headers.location).toBe('/login');
    expect(await passwordIs(u.id, 'abc123')).toBe(true);
  });

  test('৬ অক্ষরের কম নেয় না', async () => {
    const u = await registerUser();
    const res = await submit(u.username, 'ab123');
    expect(res.headers.location).toBe('/forgot-password');
    expect(await passwordIs(u.id, PASSWORD)).toBe(true);
  });

  test('শুধু সংখ্যার ৬ অক্ষরের পাসওয়ার্ডও চলে', async () => {
    const u = await registerUser();
    const res = await submit(u.username, '482913');
    expect(res.headers.location).toBe('/login');
    expect(await passwordIs(u.id, '482913')).toBe(true);
  });

  test('অ্যাডমিন অ্যাকাউন্ট এই পথে বদলায় না', async () => {
    const u = await registerUser();
    await pool.query(`UPDATE users SET role = 'admin' WHERE id = $1`, [u.id]);
    const res = await submit(u.username);
    expect(res.headers.location).toBe('/forgot-password');
    expect(await passwordIs(u.id, PASSWORD)).toBe(true);
  });

  test('রিসেটের পর উইথড্রে কোনো হোল্ড নেই', () => {
    const fs = require('fs');
    const path = require('path');
    const pay = fs.readFileSync(path.join(__dirname, '..', '..', 'routes', 'payment.js'), 'utf8');
    expect(pay).not.toMatch(/selfResetHold|self_reset/);
  });
  test('নতুন পাসওয়ার্ড Withdraw PIN-এর সমান হলে নেয় না', async () => {
    const u = await registerUser();
    await pool.query('UPDATE users SET withdraw_pin_hash = $2 WHERE id = $1', [u.id, await bcrypt.hash('284719', 4)]);
    const res = await submit(u.username, '284719');
    expect(res.headers.location).toBe('/forgot-password');
    expect(await passwordIs(u.id, PASSWORD)).toBe(true);
    // অন্য পাসওয়ার্ড চলে
    const ok = await submit(u.username, '284720');
    expect(ok.headers.location).toBe('/login');
  });

  test('PIN লগইন পাসওয়ার্ডের সমান হলে PIN সেট হয় না', async () => {
    const u = await registerUser();
    await submit(u.username, '555123');
    const { agent, token } = await getCsrfAgent('/login');
    await agent.post('/login').set('User-Agent', REALISTIC_UA).type('form')
      .send({ identifier: u.username, password: '555123', _csrf: token });
    const page = await agent.get('/profile/security/security');
    const m = page.text.match(/name="_csrf" value="([^"]+)"/) || page.text.match(/name="csrf-token" content="([^"]+)"/);
    await agent.post('/profile/withdraw-pin/create').set('User-Agent', REALISTIC_UA).type('form')
      .send({ pin: '555123', confirmPin: '555123', _csrf: m ? m[1] : token });
    const r = await pool.query('SELECT withdraw_pin_hash FROM users WHERE id = $1', [u.id]);
    expect(r.rows[0].withdraw_pin_hash).toBeNull();
    // আলাদা PIN দিলে সেট হয়
    await agent.post('/profile/withdraw-pin/create').set('User-Agent', REALISTIC_UA).type('form')
      .send({ pin: '284711', confirmPin: '284711', _csrf: m ? m[1] : token });
    const r2 = await pool.query('SELECT withdraw_pin_hash FROM users WHERE id = $1', [u.id]);
    expect(r2.rows[0].withdraw_pin_hash).not.toBeNull();
  });
});
