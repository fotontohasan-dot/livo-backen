// tests/security/adminNoBonusMultiplier.test.js
// turnover_no_bonus_multiplier (ডিপোজিট গুণক) এখন বাকি দুই গুণকের মতোই সার্ভার-সাইডে যাচাই হয়: ১–৫০, এক দশমিক।
// ০, ঋণাত্মক, NaN/অক্ষর, খালি — সেভ হয় না। আসল Postgres + আসল Express app।
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { confirmAdmin2FA } = require('../helpers/admin2fa');
const { pool } = require('../../db');
const rbac = require('../../services/rbac');

async function makeUser({ admin = false, roleKey = null } = {}) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  if (admin) await pool.query("UPDATE users SET role='admin', role_key = 'super_admin' WHERE username=$1", [username]);
  if (admin) await confirmAdmin2FA(agent, (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id);
  if (roleKey) await pool.query('UPDATE users SET role_key=$1 WHERE username=$2', [roleKey, username]);
  return { agent, token, username };
}
async function makeRoleAdmin(permissions) {
  const role = await rbac.createRole({ name: `NB ${uniqueUsername()}`, permissions });
  return makeUser({ admin: true, roleKey: role.key });
}
const setSetting = (k, v) => pool.query(
  `INSERT INTO site_settings (key, value, updated_at) VALUES ($1,$2,NOW())
   ON CONFLICT (key) DO UPDATE SET value=EXCLUDED.value, updated_at=NOW()`, [k, v]);
const getSetting = async (k) => {
  const r = await pool.query('SELECT value FROM site_settings WHERE key=$1', [k]);
  return r.rows[0] ? r.rows[0].value : null;
};
const post = (a, body) => a.agent.post('/admin/settings/update').type('form').send({ _csrf: a.token, ...body });

describe('অ্যাডমিন সেটিংস — turnover_no_bonus_multiplier যাচাই', () => {
  let saved;
  beforeAll(async () => { saved = await getSetting('turnover_no_bonus_multiplier'); });
  afterAll(async () => {
    if (saved === null) await pool.query('DELETE FROM site_settings WHERE key=$1', ['turnover_no_bonus_multiplier']);
    else await setSetting('turnover_no_bonus_multiplier', saved);
  });
  beforeEach(async () => { await setSetting('turnover_no_bonus_multiplier', '2'); });

  test('বৈধ মান (৩) সেভ হয়', async () => {
    const a = await makeRoleAdmin({ bonus_manage: true, settings_view: true });
    const res = await post(a, { turnover_no_bonus_multiplier: '3' });
    expect(res.status).toBe(302);
    expect(res.headers.location).toContain('saved=1');
    expect(await getSetting('turnover_no_bonus_multiplier')).toBe('3');
  });

  test.each([['0'], ['0.9'], ['51'], ['-1'], [''], ['abc'], ['NaN'], ['2.55']])(
    'অবৈধ মান %p প্রত্যাখ্যাত — কিছুই সেভ হয় না', async (bad) => {
      const a = await makeRoleAdmin({ bonus_manage: true, settings_view: true });
      const res = await post(a, { turnover_no_bonus_multiplier: bad, site_name: 'ShouldNotSave' });
      expect(res.status).toBe(302);
      expect(res.headers.location).toContain('error=1');
      expect(await getSetting('turnover_no_bonus_multiplier')).toBe('2');
      expect(await getSetting('site_name')).not.toBe('ShouldNotSave');
    });

  test('সীমা: ১ ও ৫০ গ্রহণযোগ্য', async () => {
    const a = await makeRoleAdmin({ bonus_manage: true, settings_view: true });
    expect((await post(a, { turnover_no_bonus_multiplier: '1' })).headers.location).toContain('saved=1');
    expect(await getSetting('turnover_no_bonus_multiplier')).toBe('1');
    expect((await post(a, { turnover_no_bonus_multiplier: '50' })).headers.location).toContain('saved=1');
    expect(await getSetting('turnover_no_bonus_multiplier')).toBe('50');
  });
});
