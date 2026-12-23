// block_proxy_on_game_launch: ডিফল্টে আটকায় না; অন/অফ শুধু settings_edit + 2FA দিয়ে, অডিট সহ।
jest.mock('../../services/vpnDetection', () => ({ checkIp: jest.fn() }));
process.env.FIREWALL_URL_SCAN = 'false';
const { checkIp } = require('../../services/vpnDetection');
const { pool } = require('../../db');
const casinoProviders = require('../../services/casinoProviders');
const { invalidateSettingsCache } = require('../../services/settings');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { admin2faCode, enableAdmin2FA } = require('../helpers/admin2fa');
const rbac = require('../../services/rbac');

const KEY = 'block_proxy_on_game_launch';
const GAME = `plaunch-${Date.now()}`;
const stored = async () => { const r = await pool.query('SELECT value FROM site_settings WHERE key = $1', [KEY]); return r.rows[0] ? r.rows[0].value : null; };
const setValue = async (v) => {
  await pool.query('DELETE FROM site_settings WHERE key = $1', [KEY]);
  if (v !== null) await pool.query('INSERT INTO site_settings (key, value) VALUES ($1, $2)', [KEY, v]);
  await invalidateSettingsCache();
};
async function makeUser(permissions) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('gl');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const id = (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id;
  if (permissions) {
    await pool.query("UPDATE users SET role = 'admin', role_key = 'super_admin' WHERE id = $1", [id]);
    await rbac.assignUserRole(id, (await rbac.createRole({ name: `R-${uniqueUsername()}`, permissions })).key);
    await enableAdmin2FA(id);
  }
  return { agent, id, token };
}
let player; let spy;
const opens = async () => {
  const r = await player.agent.get(`/games/launch/mock-casino/${GAME}`).set('User-Agent', REALISTIC_UA);
  return r.status === 302 && r.headers.location === 'https://game.example/play';
};
beforeAll(async () => {
  spy = jest.spyOn(casinoProviders, 'get').mockReturnValue({ launchMode: 'redirect', getLaunchUrl: async () => ({ url: 'https://game.example/play' }) });
  await pool.query(`INSERT INTO games (name, slug, provider, provider_game_id, category, is_active, admin_disabled) VALUES ('P', $1, 'mock-casino', $1, 'slots', true, false)`, [GAME]);
  player = await makeUser();
});
beforeEach(async () => { delete process.env.GAME_LAUNCH_BLOCK_VPN; checkIp.mockReset(); await setValue(null); });
afterAll(async () => { spy.mockRestore(); delete process.env.GAME_LAUNCH_BLOCK_VPN; await setValue(null); await pool.query('DELETE FROM games WHERE slug = $1', [GAME]); });

test.each([['Tor', { isTor: true, isProxy: false }], ['প্রক্সি', { isTor: false, isProxy: true }]])('%s: ডিফল্টে ও "0"-তে খোলে, "1"-এ আটকায়', async (_n, hit) => {
  checkIp.mockResolvedValue(hit);
  expect(await opens()).toBe(true);
  expect(checkIp).not.toHaveBeenCalled();
  await setValue('1');
  expect(await opens()).toBe(false);
  await setValue('0');
  expect(await opens()).toBe(true);
});
test('"1"-এ সাধারণ IP এবং যাচাই ব্যর্থ হলে খোলে', async () => {
  await setValue('1');
  checkIp.mockResolvedValue({ isTor: false, isProxy: false });
  expect(await opens()).toBe(true);
  checkIp.mockRejectedValue(new Error('down'));
  expect(await opens()).toBe(true);
});
test('সেটিং না থাকলে env চলে; সেটিং থাকলে সেটিং', async () => {
  checkIp.mockResolvedValue({ isTor: true });
  process.env.GAME_LAUNCH_BLOCK_VPN = 'true';
  expect(await opens()).toBe(false);
  await setValue('0');
  expect(await opens()).toBe(true);
});
test('বদলাতে settings_edit ও 2FA লাগে; অডিট হয়; /settings/update এই key নেয় না', async () => {
  const save = (a, value, code) => a.agent.post('/admin/settings/game-launch').type('form').send({ [KEY]: value, _csrf: a.token, ...(code ? { twofa_code: code } : {}) });
  const viewer = await makeUser({ settings_view: true });
  await save(viewer, '1', await admin2faCode(viewer.id));
  expect(await stored()).toBeNull();
  const admin = await makeUser({ settings_view: true, settings_edit: true });
  await save(admin, '1');
  expect(await stored()).toBeNull();
  await admin.agent.post('/admin/settings/update').type('form').send({ [KEY]: '1', _csrf: admin.token, twofa_code: await admin2faCode(admin.id) });
  expect(await stored()).toBeNull();
  await save(admin, 'yes', await admin2faCode(admin.id));
  expect(await stored()).toBeNull();
  await save(admin, '1', await admin2faCode(admin.id));
  expect(await stored()).toBe('1');
  const log = await pool.query(`SELECT details FROM audit_logs WHERE action = 'GAME_LAUNCH_POLICY_CHANGED' AND actor_id = $1`, [admin.id]);
  expect(log.rows.map((r) => [r.details.old, r.details.new])).toEqual([['0', '1']]);
  const page = await admin.agent.get('/admin/settings');
  expect(page.text).toMatch(/<option value="1" selected>/);
});
