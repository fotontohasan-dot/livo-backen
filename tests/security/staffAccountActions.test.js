// স্টাফের সংবেদনশীল কাজ: সাম্প্রতিক 2FA, স্টাফ-লক্ষ্যে roles_manage, আর কোড দেখা ও PIN/হোল্ড আলাদা হাতে।
const bcrypt = require('bcryptjs');
const { pool } = require('../../db');
const cache = require('../../services/cache');
const { getCsrfAgent, uniqueUsername, uniquePhone, extractCsrfToken } = require('../helpers/app');
const { enableAdmin2FA, confirmAdmin2FA } = require('../helpers/admin2fa');
const codes = require('../../services/passwordResetCodes');

const PERMS = { dashboard_view: true, users_view: true, users_edit: true, users_ban: true, users_delete: true, security_reset: true };
const user = async (over = {}) => {
  const id = (await pool.query('INSERT INTO users (username, phone, password) VALUES ($1, $2, $3) RETURNING id',
    [uniqueUsername('sa'), uniquePhone(), await bcrypt.hash('OldPass123', 4)])).rows[0].id;
  for (const [k, v] of Object.entries(over)) await pool.query(`UPDATE users SET ${k} = $2 WHERE id = $1`, [id, v]);
  return id;
};
const get = async (id) => (await pool.query('SELECT * FROM users WHERE id = $1', [id])).rows[0];
async function staff(roleKey) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('st');
  await agent.post('/register').type('form').send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const id = (await pool.query("UPDATE users SET role = 'admin', role_key = $2 WHERE username = $1 RETURNING id", [username, roleKey])).rows[0].id;
  await enableAdmin2FA(id);
  return { agent, id, token: extractCsrfToken((await agent.get('/admin')).text) };
}
const post = (a, url, body = {}) => a.agent.post(url).set({ 'X-CSRF-Token': a.token, Accept: 'application/json' }).type('form').send(body);
const pendingCode = async (id) => (await codes.createRequest(id)).id;

let a; let b; let noSecurity; let boss;
beforeAll(async () => {
  for (const [key, p] of [['sa_full', PERMS], ['sa_edit', { ...PERMS, security_reset: false }]]) {
    await pool.query('INSERT INTO roles (key, name, permissions) VALUES ($1, $1, $2) ON CONFLICT (key) DO UPDATE SET permissions = $2', [key, JSON.stringify(p)]);
    await cache.del(`role:${key}`);
  }
  [a, b, noSecurity, boss] = [await staff('sa_full'), await staff('sa_full'), await staff('sa_edit'), await staff('super_admin')];
});

const ROUTES = ['/admin/password-resets/1/reveal', '/admin/users/1/clear-reset-hold', '/admin/users/1/withdraw-pin/reset', '/admin/users/1/edit-profile',
  '/admin/kyc/1/approve', '/admin/kyc/bulk-approve', '/admin/roles', '/admin/roles/1', '/admin/roles/1/clone', '/admin/roles/1/delete',
  '/admin/roles/bulk-permission-update', '/admin/roles/import', '/admin/user-roles/1/assign',
  '/admin/api-keys/create', '/admin/api-keys/1/toggle', '/admin/api-keys/1/revoke', '/admin/settings/update'];
test.each(ROUTES)('সাম্প্রতিক 2FA ছাড়া %s আটকায়', async (url) => {
  const res = await post(boss, url);
  expect([res.status, res.body.code]).toEqual([403, 'STEP_UP_REQUIRED']);
});

describe('2FA দেওয়ার পর', () => {
  beforeAll(async () => { for (const s of [a, b, noSecurity, boss]) await confirmAdmin2FA(s.agent, s.id); });

  test('একই স্টাফ কোড দেখে PIN রিসেট বা হোল্ড তুলতে পারে না; অন্যজন পারে', async () => {
    const id = await user({ withdraw_pin_hash: 'x', password_reset_at: new Date() });
    const setHold = (v) => pool.query("INSERT INTO site_settings (key, value) VALUES ('post_reset_hold_hours', $1) ON CONFLICT (key) DO UPDATE SET value = $1", [v]);
    const holdBefore = (await pool.query("SELECT value FROM site_settings WHERE key = 'post_reset_hold_hours'")).rows[0];
    await setHold('24');
    try {
      const page = await post(a, `/admin/password-resets/${await pendingCode(id)}/reveal`);
      expect(page.text).toMatch(/[A-Z0-9]{4}-[A-Z0-9]{4}/);
      await post(a, `/admin/users/${id}/withdraw-pin/reset`);
      await post(a, `/admin/users/${id}/clear-reset-hold`);
      expect(await get(id)).toMatchObject({ withdraw_pin_hash: 'x', post_reset_hold_cleared_at: null });
      await post(b, `/admin/users/${id}/withdraw-pin/reset`);
      await post(b, `/admin/users/${id}/clear-reset-hold`);
      const u = await get(id);
      expect(u.withdraw_pin_hash).toBeNull();
      expect(u.post_reset_hold_cleared_at).not.toBeNull();
    } finally { await setHold(holdBefore ? holdBefore.value : ''); }
  });

  test('উল্টো ক্রমে বা দ্বিতীয় দর্শক হয়েও হয় না', async () => {
    const id = await user({ withdraw_pin_hash: 'x' });
    const req = await pendingCode(id);
    await post(a, `/admin/users/${id}/withdraw-pin/reset`);
    expect((await get(id)).withdraw_pin_hash).toBeNull();
    expect(await codes.revealCode(req, a.id)).toEqual({ ok: false, reason: 'same_staff' });
    expect((await codes.revealCode(req, boss.id)).ok).toBe(true);
    expect((await codes.revealCode(req, b.id)).ok).toBe(true); // দ্বিতীয় দর্শক
    await pool.query("UPDATE users SET withdraw_pin_hash = 'y' WHERE id = $1", [id]);
    for (const s of [b, boss]) await post(s, `/admin/users/${id}/withdraw-pin/reset`);
    expect((await get(id)).withdraw_pin_hash).toBe('y');
  });

  test('একসাথে পাঠালেও দুটোর একটাই হয়', async () => {
    const id = await user({ withdraw_pin_hash: 'x' });
    const req = await pendingCode(id);
    const [seen] = await Promise.all([codes.revealCode(req, a.id), post(a, `/admin/users/${id}/withdraw-pin/reset`)]);
    expect(seen.ok).toBe((await get(id)).withdraw_pin_hash === 'x');
  });

  test('users_edit একা যথেষ্ট নয়, security_reset লাগে', async () => {
    const id = await user({ withdraw_pin_hash: 'x' });
    for (const url of [`/admin/password-resets/${await pendingCode(id)}/reveal`, `/admin/users/${id}/withdraw-pin/reset`, `/admin/users/${id}/clear-reset-hold`]) {
      const res = await post(noSecurity, url);
      expect([res.status, res.headers.location]).toEqual([302, '/admin']);
    }
    expect((await get(id)).withdraw_pin_hash).toBe('x');
  });

  test.each([['admin', { role: 'admin', role_key: 'support' }], ['role_key থাকা', { role_key: 'support' }]])('%s লক্ষ্যে PIN, ban, bulk-ban ও delete-এ roles_manage লাগে', async (_n, over) => {
    const id = await user({ ...over, withdraw_pin_hash: 'x' });
    await post(a, `/admin/users/${id}/withdraw-pin/reset`);
    await post(a, `/admin/users/${id}/ban`);
    await post(a, '/admin/users/bulk-ban', { ids: [id] });
    await post(a, `/admin/leaderboard/${id}/toggle-ban`);
    await post(a, `/admin/users/${id}/delete`);
    expect(await get(id)).toMatchObject({ withdraw_pin_hash: 'x', is_banned: false, deleted_at: null });
    await post(boss, `/admin/users/${id}/ban`);
    expect((await get(id)).is_banned).toBe(true);
  });
});

describe('রিসেট কোড শুধু সাধারণ সক্রিয় ইউজারের', () => {
  const CASES = [['admin', { role: 'admin' }], ['role_key', { role_key: 'super_admin' }], ['ব্যান', { is_banned: true }], ['ডিলিট', { deleted_at: new Date() }]];
  test.each(CASES)('%s: তৈরি, দেখা বা ব্যবহার হয় না', async (_n, over) => {
    expect(await codes.createRequest(await user(over))).toBeNull();
    // আগে তৈরি কোড, পরে অ্যাকাউন্টের অবস্থা বদলেছে
    const id = await user();
    const req = await pendingCode(id);
    const { code } = await codes.revealCode(req, b.id);
    const before = (await get(id)).password;
    for (const [k, v] of Object.entries(over)) await pool.query(`UPDATE users SET ${k} = $2 WHERE id = $1`, [id, v]);
    expect(await codes.revealCode(req, b.id)).toEqual({ ok: false, reason: 'not_pending' });
    const r = await codes.redeem({ identifier: (await get(id)).username, code, password: 'k4Lmw-29xQvT-longer', hashPassword: async () => 'new' });
    expect(r).toEqual({ ok: false, reason: 'invalid' });
    expect((await get(id)).password).toBe(before);
  });
});
