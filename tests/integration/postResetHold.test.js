// tests/integration/postResetHold.test.js
// যেকোনো পাসওয়ার্ড রিসেটের পর post_reset_hold_hours: টাকা ও পরিচয়-বদলের কাজ বন্ধ, বাকি সব চলে।
const bcrypt = require('bcryptjs');
const request = require('supertest');
const { pool } = require('../../db');
const passwordHash = require('../../services/passwordHash');
const { getCsrfAgent, uniqueUsername, uniquePhone, extractCsrfToken, wrapAgentWithIp, app, fakeIp } = require('../helpers/app');
const { openWithdrawWindow, WITHDRAW_PIN } = require('../helpers/withdrawUser');
const { confirmAdmin2FA, enableAdmin2FA, admin2faCode } = require('../helpers/admin2fa');
const pin = require('../../services/withdrawPin');
const policy = require('../../services/withdrawPolicy');
const resetCodes = require('../../services/passwordResetCodes');
const agentsSvc = require('../../services/agents');

const PASSWORD = 'SecurePass123';
const NEW_PASSWORD = 'BrandNewPass456';
const NEW_PIN = '907341';
const HOLD_TEXT = 'data-reset-hold';

async function registerUser({ withPin = true, coins = 5000, card = true } = {}) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('ph');
  const phone = uniquePhone();
  await agent.post('/register').type('form')
    .send({ username, phone, email: `${username}@example.test`, password: PASSWORD, confirmPassword: PASSWORD, _csrf: token });
  const id = (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id;
  await pool.query('UPDATE users SET email_verified = true, coins = $2, withdraw_pin_hash = $3 WHERE id = $1',
    [id, coins, withPin ? await bcrypt.hash(WITHDRAW_PIN, 4) : null]);
  await pool.query(`INSERT INTO kyc_requests (user_id, full_name, document_type, document_number, status)
     VALUES ($1, 'Test User', 'nid', '1234567890', 'approved')`, [id]);
  if (card) await pool.query(`INSERT INTO bank_cards (user_id, bank_name, account_number, wallet_kind) VALUES ($1, 'bKash', '01711111111', 'ewallet')`, [id]);
  return { agent, id, username, phone };
}
async function directReset(identifier, password = NEW_PASSWORD) {
  const agent = wrapAgentWithIp(request.agent(app), fakeIp());
  const page = await agent.get('/forgot-password');
  await agent.post('/forgot-password').type('form')
    .send({ identifier, password, confirmPassword: password, _csrf: extractCsrfToken(page.text) });
}
async function login(username, password) {
  const { agent, token } = await getCsrfAgent('/login');
  const res = await agent.post('/login').type('form').send({ identifier: username, password, _csrf: token });
  expect(res.status).toBe(302);
  expect(res.headers.location).not.toMatch(/\/login/);
  return agent;
}
const csrf = async (agent, path = '/profile/security/security') => extractCsrfToken((await agent.get(path)).text);
const post = async (agent, url, body, page) => agent.post(url).type('form').send({ ...body, _csrf: await csrf(agent, page) });
const row = async (id, cols) => (await pool.query(`SELECT ${cols} FROM users WHERE id = $1`, [id])).rows[0];
const setHold = (v) => pool.query(
  `INSERT INTO site_settings (key, value) VALUES ($1, $2) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value`, [policy.HOLD_KEY, v]);
// নিজের সেভ করা অ্যাকাউন্ট, উইথড্র পাতার তালিকা থেকে
const withdrawBody = async (a, password, withdraw_pin) => ({ wallet_id: (/<option value="(\d+)"/.exec((await a.get('/payment/withdraw')).text) || [])[1], amount: '300', password, withdraw_pin });
const withdrawCount = async (id) => (await pool.query(
  `SELECT COUNT(*)::int AS n FROM payment_requests WHERE user_id = $1 AND type = 'withdraw'`, [id])).rows[0].n;
const cards = async (id) => (await pool.query('SELECT id FROM bank_cards WHERE user_id = $1 ORDER BY id', [id])).rows.map((r) => r.id);
const age = (id, hours) => pool.query(`UPDATE users SET password_reset_at = password_reset_at - make_interval(hours => $2),
  password_direct_reset_at = password_direct_reset_at - make_interval(hours => $2) WHERE id = $1`, [id, hours]);

// হোল্ডে বন্ধ থাকার কথা এমন প্রতিটা কাজ; done(id) = কাজটা সত্যিই হয়েছে কি না
const snapshot = async (id) => JSON.stringify([
  await row(id, 'withdraw_pin_hash, transaction_password, phone, coins'), await cards(id), await withdrawCount(id)]);
const ACTIONS = {
  withdraw: async (a) => post(a, '/payment/withdraw', await withdrawBody(a, NEW_PASSWORD, WITHDRAW_PIN)),
  'PIN change (current PIN known)': (a) => post(a, '/profile/withdraw-pin/change', { currentPin: WITHDRAW_PIN, newPin: NEW_PIN, confirmNewPin: NEW_PIN }),
  'PIN reset with login password': (a) => post(a, '/profile/withdraw-pin/reset', { accountPassword: NEW_PASSWORD, newPin: NEW_PIN, confirmNewPin: NEW_PIN }),
  'funds password': (a) => post(a, '/profile/set-transaction-password', { loginPassword: NEW_PASSWORD, newPassword: 'TxnPass12345', confirmPassword: 'TxnPass12345' }),
  'bank card add': (a) => post(a, '/profile/add-bank-card', { bank_name: 'Nagad', account_number: '01799999999', wallet_kind: 'ewallet' }),
  'bank card add (cards page)': (a) => post(a, '/profile/cards/add', { bank_name: 'Nagad', account_number: '01799999999', wallet_kind: 'ewallet' }),
  'bank card delete': async (a, u) => post(a, `/profile/delete-bank-card/${(await cards(u.id))[0]}`, {}),
  'bank card delete (cards page)': async (a, u) => post(a, `/profile/cards/delete/${(await cards(u.id))[0]}`, {}),
  'phone change': (a) => post(a, '/profile/update-personal', { full_name: 'X', phone: uniquePhone(), current_password: NEW_PASSWORD })
};

beforeAll(openWithdrawWindow);
beforeEach(() => setHold('24'));
afterAll(() => setHold('0'));

describe('হোল্ড চলাকালে', () => {
  let u, agent;
  beforeAll(async () => {
    await setHold('24');
    u = await registerUser({ card: true });
    await directReset(u.username);
    agent = await login(u.username, NEW_PASSWORD);
  });

  test.each(Object.keys(ACTIONS))('%s বন্ধ এবং বাকি সময় দেখানো হয়', async (name) => {
    const before = await snapshot(u.id);
    const res = await ACTIONS[name](agent, u);
    expect(res.status).toBe(302);
    expect(await snapshot(u.id)).toBe(before);
    const shown = (await agent.get(res.headers.location)).text;
    expect(shown).toMatch(/২৩|23/);
    expect(shown).toMatch(/আপনার পাসওয়ার্ড রিসেট হয়েছে|password was reset recently/);
  });

  test('উইথড্র ও নিরাপত্তা পাতায় ব্যানার থাকে', async () => {
    expect((await agent.get('/payment/withdraw')).text).toContain(HOLD_TEXT);
    expect((await agent.get('/profile/security/security')).text).toContain(HOLD_TEXT);
  });

  test('লগইন, ডিপোজিট পাতা, গেম পাতা ও নাম বদল চলে', async () => {
    expect((await agent.get('/payment/deposit')).status).toBe(200);
    expect((await agent.get('/games')).status).toBe(200);
    await post(agent, '/profile/update-personal', { full_name: 'New Name', phone: u.phone });
    expect((await row(u.id, 'full_name')).full_name).toBe('New Name');
  });

  test('সার্ভিস-স্তরেও PIN লেখা যায় না', async () => {
    const before = await snapshot(u.id);
    const hash = (await row(u.id, 'password')).password;
    expect(await pin.updatePin(u.id, NEW_PIN, '10.0.0.1')).toBe(false);
    expect(await pin.resetPinWithPassword(u.id, NEW_PIN, hash, '10.0.0.1')).toBe(false);
    expect(await snapshot(u.id)).toBe(before);
  });

  test('ডিপোজিটের অনুরোধ জমা হয়', async () => {
    const d = await registerUser();
    await directReset(d.username);
    const a = await login(d.username, NEW_PASSWORD);
    const n = async () => (await pool.query(`SELECT COUNT(*)::int AS n FROM payment_requests WHERE user_id = $1 AND type = 'deposit'`, [d.id])).rows[0].n;
    await post(a, '/payment/deposit', { method: 'bkash', amount: '1000', transaction_id: `TX${Date.now()}`, account_number: d.phone, sender_number: d.phone }, '/payment/deposit');
    expect(await n()).toBe(1);
  });
});

describe('PIN নেই এমন অ্যাকাউন্ট', () => {
  test('রিসেটের পর PIN বানিয়ে টাকা তোলা যায় না — হোল্ডের ভেতরে, পরে, এমনকি হোল্ড ০ হলেও', async () => {
    const u = await registerUser({ withPin: false });
    await directReset(u.username);
    const agent = await login(u.username, NEW_PASSWORD);
    const attack = async () => {
      await post(agent, '/profile/withdraw-pin/create', { pin: NEW_PIN, confirmPin: NEW_PIN });
      await post(agent, '/payment/withdraw', await withdrawBody(agent, NEW_PASSWORD, NEW_PIN));
      expect((await row(u.id, 'withdraw_pin_hash')).withdraw_pin_hash).toBeNull();
      expect(Number((await row(u.id, 'coins')).coins)).toBe(5000);
      expect(await withdrawCount(u.id)).toBe(0);
    };
    await attack();
    await age(u.id, 25);
    expect((await policy.resetHold(u.id)).blocked).toBe(false);
    await attack();
    await setHold('0');
    await attack();
  });

  test('অ্যাডমিন PIN রিসেট করে দিলেও হোল্ড শেষ না হওয়া পর্যন্ত PIN তৈরি হয় না', async () => {
    const u = await registerUser({ withPin: false });
    await directReset(u.username);
    await pin.adminResetPin(u.id, null, 'tester', '10.0.0.1');
    expect(await pin.createPin(u.id, NEW_PIN, '10.0.0.1')).toBe(false);
    await age(u.id, 25);
    expect(await pin.createPin(u.id, NEW_PIN, '10.0.0.1')).toBe(true);
  });
});

test('হোল্ড শেষ হলে (বা ০ হলে) পুরোনো PIN দিয়ে সব আবার চলে', async () => {
  const u = await registerUser({ card: true });
  await directReset(u.username);
  await age(u.id, 23);
  expect(await policy.resetHold(u.id)).toMatchObject({ blocked: true });
  await age(u.id, 2);
  expect(await policy.resetHold(u.id)).toEqual({ blocked: false, minutesLeft: 0 });
  const agent = await login(u.username, NEW_PASSWORD);
  expect((await agent.get('/payment/withdraw')).text).not.toContain(HOLD_TEXT);
  await ACTIONS.withdraw(agent, u);
  expect(await withdrawCount(u.id)).toBe(1);
  await ACTIONS['bank card add'](agent, u);
  expect(await cards(u.id)).toHaveLength(2);
  await ACTIONS['bank card delete'](agent, u);
  expect(await cards(u.id)).toHaveLength(1);
  const oldPhone = (await row(u.id, 'phone')).phone;
  await ACTIONS['phone change'](agent, u);
  expect((await row(u.id, 'phone')).phone).not.toBe(oldPhone);
  await ACTIONS['PIN change (current PIN known)'](agent, u);
  expect(await passwordHash.verify(NEW_PIN, (await row(u.id, 'withdraw_pin_hash')).withdraw_pin_hash)).toBe(true);

  const v = await registerUser({ card: true });
  await directReset(v.username);
  await setHold('0');
  await ACTIONS.withdraw(await login(v.username, NEW_PASSWORD), v);
  expect(await withdrawCount(v.id)).toBe(1);
});

test('সব ধরনের রিসেটে হোল্ড শুরু হয়, সাধারণ পাসওয়ার্ড বদলে নয়', async () => {
  // অ্যাডমিনের কোড
  const byCode = await registerUser();
  const reqRow = await resetCodes.createRequest(byCode.id);
  const { code } = await resetCodes.revealCode(reqRow.id, null);
  const a = await getCsrfAgent('/reset-password/code');
  await a.agent.post('/reset-password/code').type('form')
    .send({ identifier: byCode.username, code, password: NEW_PASSWORD, confirmPassword: NEW_PASSWORD, _csrf: a.token });
  expect((await policy.resetHold(byCode.id)).blocked).toBe(true);
  // রিসেট লিংক
  const byLink = await registerUser();
  const token = require('crypto').randomBytes(32).toString('hex');
  await pool.query(`UPDATE users SET reset_token = $2, reset_token_expiry = NOW() + INTERVAL '10 minutes' WHERE id = $1`,
    [byLink.id, require('crypto').createHash('sha256').update(token).digest('hex')]);
  const b = await getCsrfAgent(`/reset-password/${token}`);
  await b.agent.post(`/reset-password/${token}`).type('form').send({ password: NEW_PASSWORD, confirmPassword: NEW_PASSWORD, _csrf: b.token });
  expect((await policy.resetHold(byLink.id)).blocked).toBe(true);
  // এজেন্ট তার ইউজারের পাসওয়ার্ড বদলালে
  const ag = await agentsSvc.createAgent({ username: uniqueUsername('ag'), password: 'AgentPass#2026x' });
  const au = await agentsSvc.createAgentUser(ag.id, { username: uniqueUsername('au'), password: PASSWORD });
  expect((await policy.resetHold(au.id)).blocked).toBe(false);
  await agentsSvc.setUserPassword(ag.id, au.id, NEW_PASSWORD);
  expect((await policy.resetHold(au.id)).blocked).toBe(true);
  // সাধারণ বদল
  const c = await registerUser();
  await post(c.agent, '/profile/change-password', { currentPassword: PASSWORD, newPassword: NEW_PASSWORD, confirmPassword: NEW_PASSWORD });
  expect(await passwordHash.verify(NEW_PASSWORD, (await row(c.id, 'password')).password)).toBe(true);
  expect((await policy.resetHold(c.id)).blocked).toBe(false);
});

test('রিসেট এখনো সব সেশন বাতিল করে, জানায় ও অডিট লগ করে', async () => {
  const u = await registerUser();
  const old = await login(u.username, PASSWORD);
  await directReset(u.username);
  for (const a of [old, u.agent]) expect((await a.get('/profile')).headers.location).toBe('/login');
  const n = await pool.query(`SELECT 1 FROM notifications WHERE user_id = $1 AND type = 'security'`, [u.id]);
  expect(n.rowCount).toBe(1);
  const audit = await pool.query(`SELECT 1 FROM audit_logs WHERE actor_id = $1 AND action = 'PASSWORD_RESET_COMPLETED'`, [u.id]);
  expect(audit.rowCount).toBe(1);
});

test('ডিফল্ট সেটিংয়ে রিসেটের পরপরই পুরোনো PIN দিয়ে টাকা তোলা ও অ্যাকাউন্ট যোগ চলে; PIN আগের মতোই লাগে', async () => {
  await pool.query('DELETE FROM site_settings WHERE key = $1', [policy.HOLD_KEY]);
  const u = await registerUser();
  await directReset(u.username);
  const agent = await login(u.username, NEW_PASSWORD);
  expect((await agent.get('/payment/withdraw')).text).not.toContain(HOLD_TEXT);
  await post(agent, '/payment/withdraw', await withdrawBody(agent, NEW_PASSWORD, NEW_PIN)); // ভুল PIN
  expect(await withdrawCount(u.id)).toBe(0);
  await ACTIONS.withdraw(agent, u);
  expect(await withdrawCount(u.id)).toBe(1);
  await ACTIONS['bank card add'](agent, u);
  expect(await cards(u.id)).toHaveLength(2);
});

test('মাইগ্রেশন আগের ২৪ একবারই ০ করে; পরে অ্যাডমিন যা বসায় তা থাকে', async () => {
  const applyMigrations = require('../../migrations');
  const run = async () => { await applyMigrations(); return policy.getHoldHours(); };
  await pool.query(`DELETE FROM site_settings WHERE key = 'post_reset_hold_off_applied'`);
  await setHold('24');
  expect(await run()).toBe(0);
  await setHold('24');
  expect(await run()).toBe(24);
}, 120000);

describe('সেটিং-এর মান', () => {
  test('না থাকলে/ফাঁকা হলে ০ (ডিফল্ট বন্ধ), নষ্ট হলে সর্বোচ্চ, ০ মানে বন্ধ', async () => {
    await pool.query('DELETE FROM site_settings WHERE key = $1', [policy.HOLD_KEY]);
    expect(await policy.getHoldHours()).toBe(0);
    for (const [v, want] of [['', 0], ['abc', 720], ['-5', 720], ['0', 0], ['48', 48]]) {
      await setHold(v);
      expect(await policy.getHoldHours()).toBe(want);
    }
  });
  test('অজানা ইউজার = বন্ধ', async () => { expect((await policy.resetHold(2147483000)).blocked).toBe(true); });
});

describe('অ্যাডমিন', () => {
  async function makeAdmin(roleKey = 'super_admin') {
    const u = await registerUser();
    await pool.query(`UPDATE users SET role = 'admin', role_key = $2 WHERE id = $1`, [u.id, roleKey]);
    await confirmAdmin2FA(u.agent, u.id);
    await enableAdmin2FA(u.id);
    return u;
  }
  const value = async () => (await pool.query('SELECT value FROM site_settings WHERE key = $1', [policy.HOLD_KEY])).rows[0].value;

  test('সেটিং বদলাতে 2FA লাগে, অবৈধ মান সেভ হয় না, অডিট লগ হয়; /settings/update দিয়ে বদলায় না', async () => {
    const adm = await makeAdmin();
    const save = async (v, extra = {}) => post(adm.agent, '/admin/settings/withdraw-policy',
      { [policy.HOLD_KEY]: v, kyc_required_for_withdrawal: '1', ...extra }, '/admin/settings');
    await save('0');
    expect(await value()).toBe('24');
    for (const bad of ['-1', '721', 'abc', '1.5', '', '1e2']) await save(bad, { twofa_code: await admin2faCode(adm.id) });
    await post(adm.agent, '/admin/settings/update', { [policy.HOLD_KEY]: '9' }, '/admin/settings');
    expect(await value()).toBe('24');
    await save('0', { twofa_code: await admin2faCode(adm.id) });
    expect(await value()).toBe('0');
    const a = await pool.query(`SELECT details FROM audit_logs WHERE action = 'WITHDRAW_POLICY_CHANGED' AND actor_id = $1`, [adm.id]);
    expect(a.rows[0].details).toMatchObject({ key: policy.HOLD_KEY, old: '24', new: '0' });
  });

  test('হোল্ড তোলা: security_reset লাগে, অডিট লগ হয়, শুধু ওই ইউজার ও ওই রিসেটের জন্য', async () => {
    const viewKey = `t_hold_view_${Date.now()}`;
    await pool.query(`INSERT INTO roles (key, name, is_system, permissions) VALUES ($1, $1, false, $2)`, [viewKey, JSON.stringify({ users_view: true })]);
    const viewer = await makeAdmin(viewKey);
    const adm = await makeAdmin();
    const u = await registerUser();
    const other = await registerUser();
    await directReset(u.username);
    await directReset(other.username);
    const url = `/admin/users/${u.id}/clear-reset-hold`;
    expect((await viewer.agent.get(`/admin/users/${u.id}`)).text).not.toContain('clear-reset-hold');
    await post(viewer.agent, url, {}, `/admin/users/${u.id}`);
    expect((await policy.resetHold(u.id)).blocked).toBe(true);

    expect((await adm.agent.get(`/admin/users/${u.id}`)).text).toContain('clear-reset-hold');
    await post(adm.agent, url, {}, `/admin/users/${u.id}`);
    expect((await policy.resetHold(u.id)).blocked).toBe(false);
    expect((await policy.resetHold(other.id)).blocked).toBe(true);
    expect((await adm.agent.get(`/admin/users/${u.id}`)).text).not.toContain('clear-reset-hold');
    const audit = await pool.query(`SELECT details FROM audit_logs WHERE action = 'POST_RESET_HOLD_CLEARED' AND actor_id = $1`, [adm.id]);
    expect(audit.rows).toHaveLength(1);
    expect(audit.rows[0].details.targetUserId).toBe(u.id);
    await ACTIONS.withdraw(await login(u.username, NEW_PASSWORD), u);
    expect(await withdrawCount(u.id)).toBe(1);

    await directReset(u.username, 'ThirdPass7890');
    expect((await policy.resetHold(u.id)).blocked).toBe(true);
  });
});
