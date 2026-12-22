// tests/integration/directPasswordReset.test.js
// /forgot-password: ইউজারনেম / ফোন / ইমেইল + নতুন পাসওয়ার্ড → সরাসরি বদল (মালিকের নীতি) ও তার সুরক্ষা।
const bcrypt = require('bcryptjs');
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, extractCsrfToken, wrapAgentWithIp, app, fakeIp, REALISTIC_UA } = require('../helpers/app');
const request = require('supertest');
const { openWithdrawWindow, WITHDRAW_PIN } = require('../helpers/withdrawUser');
const { enableAdmin2FA, admin2faCode } = require('../helpers/admin2fa');
const { adminResetPin } = require('../../services/withdrawPin');
const withdrawPolicy = require('../../services/withdrawPolicy');

const PASSWORD = 'SecurePass123';
const NEW_PASSWORD = 'BrandNewPass456';
const NEW_PIN = '907341';

async function registerUser({ pin = true, coins = 0 } = {}) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('dr');
  const phone = uniquePhone();
  const email = `${username}@example.test`;
  await agent.post('/register').type('form')
    .send({ username, phone, email, password: PASSWORD, confirmPassword: PASSWORD, _csrf: token });
  const id = (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id;
  await pool.query('UPDATE users SET email_verified = true, coins = $2, withdraw_pin_hash = $3 WHERE id = $1',
    [id, coins, pin ? await bcrypt.hash(WITHDRAW_PIN, 4) : null]);
  await pool.query(`INSERT INTO kyc_requests (user_id, full_name, document_type, document_number, status)
     VALUES ($1, 'Test User', 'nid', '1234567890', 'approved')`, [id]);
  return { agent, id, username, phone, email };
}
async function submit(identifier, { password = NEW_PASSWORD, confirmPassword = password, ip } = {}) {
  const useIp = ip || fakeIp();
  const agent = wrapAgentWithIp(request.agent(app), useIp);
  const page = await agent.get('/forgot-password');
  const started = Date.now();
  const res = await agent.post('/forgot-password').type('form')
    .send({ identifier, password, confirmPassword, _csrf: extractCsrfToken(page.text) });
  res.ms = Date.now() - started;
  if (res.status === 302) res.flash = flashOf((await agent.get(res.headers.location)).text);
  return res;
}
function flashOf(html) {
  // সেশন-ভিত্তিক টোকেন/সময় বাদ দিয়ে শুধু বার্তা
  return ['তথ্য মিললে পাসওয়ার্ড বদলে গেছে', 'details match an account'].some((m) => html.includes(m)) ? 'generic' : 'other';
}
async function login(username, password) {
  const { agent, token } = await getCsrfAgent('/login');
  const res = await agent.post('/login').type('form').send({ identifier: username, password, _csrf: token });
  return { agent, ok: res.status === 302 && !/\/login/.test(res.headers.location) };
}
async function csrf(agent, path = '/profile/security/security') { return extractCsrfToken((await agent.get(path)).text); }
const row = async (id, cols) => (await pool.query(`SELECT ${cols} FROM users WHERE id = $1`, [id])).rows[0];
const passwordIs = async (id, plain) => bcrypt.compare(plain, (await row(id, 'password')).password);
const post = async (agent, url, body) => agent.post(url).type('form').send({ ...body, _csrf: await csrf(agent) });
const withdrawAttempt = (agent, { password = NEW_PASSWORD, pin }) => post(agent, '/payment/withdraw', {
  method: 'bkash', account_number: '01700000000', amount: '300', password, withdraw_pin: pin });
const withdrawCount = async (id) => (await pool.query(
  `SELECT COUNT(*)::int AS n FROM payment_requests WHERE user_id = $1 AND type = 'withdraw'`, [id])).rows[0].n;

beforeAll(openWithdrawWindow);
afterEach(() => pool.query(`UPDATE site_settings SET value = '0' WHERE key = $1`, [withdrawPolicy.COOLDOWN_KEY]));

describe('সরাসরি রিসেট — সাধারণ ইউজার', () => {
  test('পাতায় পরিচয় ও দুটো পাসওয়ার্ডের ঘর', async () => {
    const { agent } = await getCsrfAgent('/forgot-password');
    const page = await agent.get('/forgot-password');
    for (const n of ['identifier', 'password', 'confirmPassword']) expect(page.text).toContain(`name="${n}"`);
  });

  test.each(['username', 'phone', 'email'])('%s দিয়ে পাসওয়ার্ড বদলায়', async (kind) => {
    const u = await registerUser();
    const res = await submit(kind === 'email' ? u.email.toUpperCase() : u[kind]);
    expect(res.status).toBe(302);
    expect(res.headers.location).toBe('/login');
    expect(await passwordIs(u.id, NEW_PASSWORD)).toBe(true);
  });

  test('নীতিমালার চেয়ে ছোট বা না-মেলা পাসওয়ার্ডে বদলায় না', async () => {
    const u = await registerUser();
    expect((await submit(u.username, { password: 'abc1234' })).headers.location).toBe('/forgot-password');
    expect((await submit(u.username, { confirmPassword: 'Different999' })).headers.location).toBe('/forgot-password');
    expect(await passwordIs(u.id, PASSWORD)).toBe(true);
  });

  test('PIN, transaction password, ব্যাংক কার্ড, KYC ও email_verified অপরিবর্তিত', async () => {
    const u = await registerUser();
    await pool.query(`UPDATE users SET transaction_password = 'tp-hash' WHERE id = $1`, [u.id]);
    await pool.query(`INSERT INTO bank_cards (user_id, bank_name, account_number, wallet_kind) VALUES ($1,'bKash','01711111111','ewallet')`, [u.id]);
    const snap = async () => JSON.stringify([
      await row(u.id, 'withdraw_pin_hash, transaction_password, email_verified, email, phone, coins'),
      (await pool.query('SELECT * FROM bank_cards WHERE user_id = $1', [u.id])).rows,
      (await pool.query('SELECT id, status FROM kyc_requests WHERE user_id = $1', [u.id])).rows]);
    const before = await snap();
    const res = await submit(u.username);
    expect(await passwordIs(u.id, NEW_PASSWORD)).toBe(true);
    expect(await snap()).toBe(before);
    expect(res.text).not.toContain(WITHDRAW_PIN);
  });

  test('সব সেশন ও refresh token বাতিল; অডিট, নোটিফিকেশন ও ইমেইল তৈরি হয়', async () => {
    const u = await registerUser();
    const { agent: old } = await login(u.username, PASSWORD);
    expect((await old.get('/profile')).status).toBe(200);
    await submit(u.username);
    for (const a of [old, u.agent]) {
      const r = await a.get('/profile');
      expect(r.status).toBe(302);
      expect(r.headers.location).toBe('/login');
    }
    const live = await pool.query('SELECT COUNT(*)::int AS n FROM refresh_tokens WHERE user_id = $1 AND revoked_at IS NULL', [u.id]);
    expect(live.rows[0].n).toBe(0);
    const audit = await pool.query(`SELECT details FROM audit_logs WHERE actor_id = $1 AND action = 'PASSWORD_RESET_COMPLETED'`, [u.id]);
    expect(audit.rows.length).toBe(1);
    expect(audit.rows[0].details.via).toBe('direct');
    const n = await pool.query(`SELECT message FROM notifications WHERE user_id = $1 AND type = 'security'`, [u.id]);
    expect(n.rows.length).toBe(1);
    expect(JSON.stringify([audit.rows, n.rows])).not.toContain(NEW_PASSWORD);
    const mail = await pool.query(`SELECT 1 FROM job_queue WHERE payload::text LIKE $1 AND payload::text LIKE '%password_changed%'`, [`%${u.email}%`]);
    expect(mail.rowCount).toBe(1);
  });

  test('ইমেইল যাচাই করা না থাকলে ইমেইল যায় না', async () => {
    const u = await registerUser();
    await pool.query('UPDATE users SET email_verified = false WHERE id = $1', [u.id]);
    await submit(u.username);
    const mail = await pool.query(`SELECT 1 FROM job_queue WHERE payload::text LIKE $1 AND payload::text LIKE '%password_changed%'`, [`%${u.email}%`]);
    expect(mail.rowCount).toBe(0);
  });
});

describe('সরাসরি রিসেট — নিষিদ্ধ অ্যাকাউন্ট ও একই উত্তর', () => {
  const CASES = {
    admin: `UPDATE users SET role = 'admin' WHERE id = $1`,
    role_key: `UPDATE users SET role_key = (SELECT key FROM roles ORDER BY key LIMIT 1) WHERE id = $1`,
    'agent user': null,
    banned: `UPDATE users SET is_banned = true WHERE id = $1`,
    deleted: `UPDATE users SET deleted_at = NOW() WHERE id = $1`
  };
  test.each(Object.keys(CASES))('%s: বদলায় না, একই উত্তর, অডিট লগ হয়', async (kind) => {
    const u = await registerUser();
    if (kind === 'agent user') {
      const cols = (await pool.query(`SELECT column_name FROM information_schema.columns WHERE table_name = 'agents' AND is_nullable = 'NO' AND column_default IS NULL`)).rows.map((r) => r.column_name);
      const vals = cols.map((c) => (/percent|balance|rate/.test(c) ? '0' : `${c.slice(0, 3)}${u.id}`));
      const a = await pool.query(`INSERT INTO agents (${cols.join(',')}) VALUES (${cols.map((_, i) => `$${i + 1}`).join(',')}) RETURNING id`, vals);
      await pool.query('UPDATE users SET agent_id = $2 WHERE id = $1', [u.id, a.rows[0].id]);
    } else await pool.query(CASES[kind], [u.id]);
    const res = await submit(u.username);
    expect(res.status).toBe(302);
    expect(res.headers.location).toBe('/login');
    expect(res.flash).toBe('generic');
    expect(await passwordIs(u.id, PASSWORD)).toBe(true);
    const a = await pool.query(`SELECT category, status FROM audit_logs WHERE action = 'PASSWORD_RESET_REFUSED' AND details->>'targetUserId' = $1`, [String(u.id)]);
    expect(a.rows).toEqual([{ category: 'security', status: 'failure' }]);
  });

  test('আছে / নেই / admin — status, location, বার্তা এক এবং সময় কাছাকাছি', async () => {
    const times = { real: [], none: [], admin: [] };
    const seen = new Set();
    for (let i = 0; i < 4; i++) {
      const real = await registerUser();
      const adm = await registerUser();
      await pool.query(`UPDATE users SET role = 'admin' WHERE id = $1`, [adm.id]);
      for (const [k, id] of [['real', real.username], ['none', uniqueUsername('nobody')], ['admin', adm.username]]) {
        const r = await submit(id);
        times[k].push(r.ms);
        seen.add([r.status, r.headers.location, r.flash, r.text].join('|'));
      }
    }
    expect([...seen].length).toBe(1);
    const med = (a) => [...a].sort((x, y) => x - y)[Math.floor(a.length / 2)];
    const m = Object.values(times).map(med);
    expect(Math.min(...m)).toBeGreaterThanOrEqual(400);
    expect(Math.max(...m) - Math.min(...m)).toBeLessThan(250);
  });
});

describe('সরাসরি রিসেট — রেট লিমিট', () => {
  test('একই অ্যাকাউন্টে ৫/ঘণ্টা — IP ও পরিচয়ের ধরন বদলালেও', async () => {
    const u = await registerUser();
    const ids = [u.username, u.phone, u.email, u.username, u.phone];
    for (const id of ids) expect((await submit(id)).status).toBe(302);
    expect((await submit(u.email, { password: 'SixthAttempt999' })).status).toBe(429);
    expect(await passwordIs(u.id, 'SixthAttempt999')).toBe(false);
  });
  test('অস্তিত্বহীন পরিচয়েও একই ৫/ঘণ্টা সীমা', async () => {
    const id = uniqueUsername('ghost');
    for (let i = 0; i < 5; i++) expect((await submit(id)).status).toBe(302);
    expect((await submit(id)).status).toBe(429);
  });
  test('এক IP থেকে ২০/ঘণ্টা', async () => {
    const ip = fakeIp();
    const agent = wrapAgentWithIp(request.agent(app), ip);
    const token = extractCsrfToken((await agent.get('/forgot-password')).text);
    const codes = [];
    // ভুল confirm — শুধু সীমা গোনা হয়, bcrypt চলে না
    for (let i = 0; i < 21; i++) {
      codes.push((await agent.post('/forgot-password').type('form')
        .send({ identifier: `ip_test_${i}_${Date.now()}`, password: NEW_PASSWORD, confirmPassword: 'x', _csrf: token })).status);
    }
    expect(codes.slice(0, 20)).toEqual(Array(20).fill(302));
    expect(codes[20]).toBe(429);
  });
});

describe('রিসেটের পর নতুন সেশনে টাকা তোলা বা PIN বদলানো যায় না', () => {
  test('PIN আছে এমন ইউজার: withdraw, PIN reset/change/create — সব ব্যর্থ', async () => {
    const u = await registerUser({ coins: 5000 });
    await submit(u.phone);
    const { agent, ok } = await login(u.username, NEW_PASSWORD);
    expect(ok).toBe(true); // নীতি অনুযায়ী লগইন হয়
    const before = (await row(u.id, 'withdraw_pin_hash')).withdraw_pin_hash;

    await withdrawAttempt(agent, {});
    await withdrawAttempt(agent, { pin: NEW_PIN });
    await post(agent, '/profile/withdraw-pin/reset', { accountPassword: NEW_PASSWORD, newPin: NEW_PIN, confirmNewPin: NEW_PIN });
    await post(agent, '/profile/withdraw-pin/change', { newPin: NEW_PIN, confirmNewPin: NEW_PIN });
    await post(agent, '/profile/withdraw-pin/change', { currentPin: '135790', newPin: NEW_PIN, confirmNewPin: NEW_PIN });
    await post(agent, '/profile/withdraw-pin/create', { pin: NEW_PIN, confirmPin: NEW_PIN });
    await withdrawAttempt(agent, { pin: NEW_PIN });

    const after = await row(u.id, 'withdraw_pin_hash, coins');
    expect(after.withdraw_pin_hash).toBe(before);
    expect(Number(after.coins)).toBe(5000);
    expect(await withdrawCount(u.id)).toBe(0);
  });

  test('PIN নেই এমন ইউজার: PIN বা transaction password তৈরি করা যায় না, withdraw হয় না', async () => {
    const u = await registerUser({ pin: false, coins: 5000 });
    await submit(u.username);
    const { agent } = await login(u.username, NEW_PASSWORD);
    await post(agent, '/profile/withdraw-pin/create', { pin: NEW_PIN, confirmPin: NEW_PIN });
    await post(agent, '/profile/withdraw-pin/reset', { accountPassword: NEW_PASSWORD, newPin: NEW_PIN, confirmNewPin: NEW_PIN });
    await post(agent, '/profile/set-transaction-password', { loginPassword: NEW_PASSWORD, newPassword: 'TxnPass12345', confirmPassword: 'TxnPass12345' });
    await withdrawAttempt(agent, { pin: NEW_PIN });
    const r = await row(u.id, 'withdraw_pin_hash, transaction_password, coins');
    expect(r.withdraw_pin_hash).toBeNull();
    expect(r.transaction_password).toBeNull();
    expect(Number(r.coins)).toBe(5000);
    expect(await withdrawCount(u.id)).toBe(0);
  });

  test('সাধারণ পাসওয়ার্ড বদল করলেও বাধা থাকে', async () => {
    const u = await registerUser({ coins: 5000 });
    await submit(u.username);
    const { agent } = await login(u.username, NEW_PASSWORD);
    await post(agent, '/profile/change-password', { currentPassword: NEW_PASSWORD, newPassword: 'ThirdPass7890', confirmPassword: 'ThirdPass7890' });
    expect(await passwordIs(u.id, 'ThirdPass7890')).toBe(true);
    const before = (await row(u.id, 'withdraw_pin_hash')).withdraw_pin_hash;
    await post(agent, '/profile/withdraw-pin/reset', { accountPassword: 'ThirdPass7890', newPin: NEW_PIN, confirmNewPin: NEW_PIN });
    expect((await row(u.id, 'withdraw_pin_hash')).withdraw_pin_hash).toBe(before);
  });

  test('আসল মালিক পুরোনো PIN দিয়ে withdraw করতে ও PIN বদলাতে পারে', async () => {
    const u = await registerUser({ coins: 5000 });
    await submit(u.username);
    const { agent } = await login(u.username, NEW_PASSWORD);
    await post(agent, '/profile/withdraw-pin/change', { currentPin: WITHDRAW_PIN, newPin: NEW_PIN, confirmNewPin: NEW_PIN });
    expect(await bcrypt.compare(NEW_PIN, (await row(u.id, 'withdraw_pin_hash')).withdraw_pin_hash)).toBe(true);
    await withdrawAttempt(agent, { pin: NEW_PIN });
    expect(await withdrawCount(u.id)).toBe(1);
    expect(Number((await row(u.id, 'coins')).coins)).toBe(4700);
  });

  test('অ্যাডমিনের PIN-রিসেটের পর PIN তৈরি করা যায়; আবার রিসেট হলে আবার বন্ধ', async () => {
    const u = await registerUser();
    await submit(u.username);
    await adminResetPin(u.id, null, 'tester', '10.0.0.1');
    let { agent } = await login(u.username, NEW_PASSWORD);
    await post(agent, '/profile/withdraw-pin/create', { pin: NEW_PIN, confirmPin: NEW_PIN });
    expect((await row(u.id, 'withdraw_pin_hash')).withdraw_pin_hash).not.toBeNull();
    await adminResetPin(u.id, null, 'tester', '10.0.0.1');
    await submit(u.username, { password: 'ThirdPass7890' });
    ({ agent } = await login(u.username, 'ThirdPass7890'));
    await post(agent, '/profile/withdraw-pin/create', { pin: NEW_PIN, confirmPin: NEW_PIN });
    expect((await row(u.id, 'withdraw_pin_hash')).withdraw_pin_hash).toBeNull();
  });

  test('কখনো সরাসরি রিসেট হয়নি এমন ইউজার আগের মতো পাসওয়ার্ড দিয়ে PIN রিসেট করতে পারে', async () => {
    const u = await registerUser();
    const { agent } = await login(u.username, PASSWORD);
    await post(agent, '/profile/withdraw-pin/reset', { accountPassword: 'WrongPass999', newPin: NEW_PIN, confirmNewPin: NEW_PIN });
    expect(await bcrypt.compare(WITHDRAW_PIN, (await row(u.id, 'withdraw_pin_hash')).withdraw_pin_hash)).toBe(true);
    await post(agent, '/profile/withdraw-pin/reset', { accountPassword: PASSWORD, newPin: NEW_PIN, confirmNewPin: NEW_PIN });
    expect(await bcrypt.compare(NEW_PIN, (await row(u.id, 'withdraw_pin_hash')).withdraw_pin_hash)).toBe(true);
  });
});

describe('withdraw_cooldown_hours_after_password_reset', () => {
  async function makeAdmin() {
    const u = await registerUser();
    await pool.query(`UPDATE users SET role = 'admin' WHERE id = $1`, [u.id]);
    await enableAdmin2FA(u.id);
    return u; // রেজিস্ট্রেশনের সেশন; isAdmin প্রতি রিকোয়েস্টে DB থেকে role দেখে
  }
  const value = async () => (await pool.query('SELECT value FROM site_settings WHERE key = $1', [withdrawPolicy.COOLDOWN_KEY])).rows[0].value;

  test('ডিফল্ট ০; চালু করলে রিসেট করা ইউজার আটকায়, অন্যরা নয়', async () => {
    expect(await value()).toBe('0');
    const reset = await registerUser({ coins: 5000 });
    const normal = await registerUser({ coins: 5000 });
    await submit(reset.username);
    await pool.query('UPDATE site_settings SET value = $2 WHERE key = $1', [withdrawPolicy.COOLDOWN_KEY, '24']);
    const { agent } = await login(reset.username, NEW_PASSWORD);
    await withdrawAttempt(agent, { pin: WITHDRAW_PIN });
    expect(await withdrawCount(reset.id)).toBe(0);
    await withdrawAttempt(normal.agent, { password: PASSWORD, pin: WITHDRAW_PIN });
    expect(await withdrawCount(normal.id)).toBe(1);
    await pool.query(`UPDATE users SET password_reset_at = NOW() - INTERVAL '25 hours', password_direct_reset_at = NOW() - INTERVAL '25 hours' WHERE id = $1`, [reset.id]);
    await withdrawAttempt(agent, { pin: WITHDRAW_PIN });
    expect(await withdrawCount(reset.id)).toBe(1);
  });

  test('সেটিং বদলাতে 2FA লাগে, অবৈধ মান সেভ হয় না, অডিট লগ হয়; /settings/update দিয়ে বদলায় না', async () => {
    const adm = await makeAdmin();
    const save = async (v, extra = {}) => adm.agent.post('/admin/settings/withdraw-policy').type('form')
      .send({ [withdrawPolicy.COOLDOWN_KEY]: v, kyc_required_for_withdrawal: 'true', _csrf: await csrf(adm.agent, '/admin/settings'), ...extra });
    await save('24');
    expect(await value()).toBe('0');
    for (const bad of ['-1', '721', 'abc', '1.5', '', '1e2']) await save(bad, { twofa_code: await admin2faCode(adm.id) });
    expect(await value()).toBe('0');
    await adm.agent.post('/admin/settings/update').type('form')
      .send({ [withdrawPolicy.COOLDOWN_KEY]: '9', _csrf: await csrf(adm.agent, '/admin/settings') });
    expect(await value()).toBe('0');
    await save('24', { twofa_code: await admin2faCode(adm.id) });
    expect(await value()).toBe('24');
    const a = await pool.query(`SELECT details FROM audit_logs WHERE action = 'WITHDRAW_POLICY_CHANGED' AND actor_id = $1`, [adm.id]);
    expect(a.rows[0].details).toMatchObject({ key: withdrawPolicy.COOLDOWN_KEY, old: '0', new: '24' });
  });
});
