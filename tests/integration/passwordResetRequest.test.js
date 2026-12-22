// tests/integration/passwordResetRequest.test.js
// /forgot-password শুধু অনুরোধ নেয়; পাসওয়ার্ড বদলায় না।
const bcrypt = require('bcryptjs');
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const PASSWORD = 'SecurePass123';
async function registerUser(withEmail) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('dr');
  const phone = uniquePhone();
  const body = { username, phone, password: PASSWORD, confirmPassword: PASSWORD, _csrf: token };
  if (withEmail) body.email = `${username}@example.com`;
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send(body);
  const r = await pool.query('SELECT id, phone, email FROM users WHERE username = $1', [username]);
  return { username, id: r.rows[0].id, phone: r.rows[0].phone, email: r.rows[0].email };
}
async function submit(identifier, extra = {}) {
  const a = await getCsrfAgent('/forgot-password');
  return a.agent.post('/forgot-password').set('User-Agent', REALISTIC_UA).type('form')
    .send({ identifier, _csrf: a.token, ...extra });
}
async function passwordIs(userId, plain) {
  const r = await pool.query('SELECT password FROM users WHERE id = $1', [userId]);
  return bcrypt.compare(plain, r.rows[0].password);
}
describe('পাসওয়ার্ড রিসেট অনুরোধ (/forgot-password)', () => {
  test('পাতায় পাসওয়ার্ডের ঘর নেই, শুধু পরিচয়ের ঘর', async () => {
    const { agent } = await getCsrfAgent('/forgot-password');
    const page = await agent.get('/forgot-password');
    expect(page.status).toBe(200);
    expect(page.text).toContain('name="identifier"');
    expect(page.text).not.toContain('name="password"');
    expect(page.text).not.toContain('name="confirmPassword"');
  });
  test.each(['username', 'phone', 'email'])('শুধু %s জানলেই পাসওয়ার্ড বদলায় না', async (kind) => {
    const u = await registerUser(true);
    const identifier = kind === 'username' ? u.username : kind === 'phone' ? u.phone : u.email.toUpperCase();
    const res = await submit(identifier, { password: 'AttackerPass999', confirmPassword: 'AttackerPass999' });
    expect(res.status).toBe(302);
    expect(res.headers.location).toBe('/forgot-password');
    expect(await passwordIs(u.id, PASSWORD)).toBe(true);
    expect(await passwordIs(u.id, 'AttackerPass999')).toBe(false);
  });
  test('verified email থাকলে hashed token বসে, মেয়াদ ৩০ মিনিটের মধ্যে', async () => {
    const u = await registerUser(true);
    await pool.query('UPDATE users SET email_verified = true WHERE id = $1', [u.id]);
    await submit(u.username);
    const r = await pool.query('SELECT reset_token, reset_token_expiry FROM users WHERE id = $1', [u.id]);
    expect(r.rows[0].reset_token).toMatch(/^[a-f0-9]{64}$/);
    const ms = new Date(r.rows[0].reset_token_expiry).getTime() - Date.now();
    expect(ms).toBeGreaterThan(0);
    expect(ms).toBeLessThanOrEqual(30 * 60 * 1000 + 5000);
    expect(await passwordIs(u.id, PASSWORD)).toBe(true);
  });
  test('verified email না থাকলে admin code অনুরোধ তৈরি হয়, token বসে না', async () => {
    const u = await registerUser(false);
    await submit(u.username);
    const req = await pool.query("SELECT id FROM password_reset_requests WHERE user_id = $1 AND status = 'pending'", [u.id]);
    expect(req.rows.length).toBe(1);
    const r = await pool.query('SELECT reset_token FROM users WHERE id = $1', [u.id]);
    expect(r.rows[0].reset_token).toBeNull();
    expect(await passwordIs(u.id, PASSWORD)).toBe(true);
  });
  test('অস্তিত্বহীন পরিচয়েও একই redirect', async () => {
    const res = await submit('no_such_user_zz9');
    expect(res.status).toBe(302);
    expect(res.headers.location).toBe('/forgot-password');
  });
});
