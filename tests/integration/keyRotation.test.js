// সেভ করা গোপন মান SETTINGS_ENCRYPTION_KEY-তে সরানো, আর তারপর SESSION_SECRET বদলালেও সব খোলে।
process.env.FIREWALL_URL_SCAN = 'false';
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { confirmAdmin2FA } = require('../helpers/admin2fa');
const secretBox = require('../../utils/secretBox');
const rotation = require('../../services/keyRotation');
const rbac = require('../../services/rbac');

const NAMES = ['SETTINGS_ENCRYPTION_KEY', 'TELEGRAM_SETTINGS_KEY', 'BACKUP_ENCRYPTION_KEY', 'SESSION_SECRET'];
const saved = Object.fromEntries(NAMES.map((n) => [n, process.env[n]]));
const restore = () => NAMES.forEach((n) => { if (saved[n] === undefined) delete process.env[n]; else process.env[n] = saved[n]; });
const OLD = 'old-session-'.padEnd(70, 'o');
const NEW = 'settings-key-'.padEnd(48, 'n');
const only = (env) => { NAMES.forEach((n) => delete process.env[n]); Object.assign(process.env, env); };

afterEach(restore);

async function seed() {
  const s = uniqueUsername('kr');
  const user = (await pool.query(`INSERT INTO users (username, phone, password, totp_secret) VALUES ($1,$2,'x',$3) RETURNING id`,
    [s, uniquePhone(), secretBox.encrypt('USERTOTP')])).rows[0].id;
  await pool.query(`INSERT INTO provider_settings (env_key, value, is_secret) VALUES ('DB_LIVE_MD5_KEY', $1, true)
    ON CONFLICT (env_key) DO UPDATE SET value = EXCLUDED.value, is_secret = true`, [secretBox.encrypt('PROVIDER')]);
  await pool.query(`INSERT INTO telegram_settings (id, bot_token_enc) VALUES (1, $1) ON CONFLICT (id) DO UPDATE SET bot_token_enc = EXCLUDED.bot_token_enc`, [secretBox.encrypt('BOT')]);
  const value = async (sql, args) => secretBox.decrypt((await pool.query(sql, args)).rows[0].v);
  return async () => [
    await value('SELECT totp_secret v FROM users WHERE id = $1', [user]),
    await value(`SELECT value v FROM provider_settings WHERE env_key = 'DB_LIVE_MD5_KEY'`),
    await value('SELECT bot_token_enc v FROM telegram_settings WHERE id = 1')
  ];
}

beforeEach(async () => {
  for (const s of rotation.STORES) await pool.query(`UPDATE ${s.table} SET ${s.column} = NULL WHERE ${s.pk} IS NOT NULL`).catch(() => pool.query(`DELETE FROM ${s.table}`));
});
afterAll(async () => {
  await pool.query(`DELETE FROM provider_settings WHERE env_key = 'DB_LIVE_MD5_KEY'`);
  await pool.query('UPDATE telegram_settings SET bot_token_enc = NULL');
});

test('সরানোর পর SESSION_SECRET বদলালেও সব মান খোলে; না সরালে খোলে না', async () => {
  only({ SESSION_SECRET: OLD });
  const read = await seed();
  expect(await rotation.status()).toMatchObject({ ready: false, onSession: 3, unreadable: 0 });
  expect(await rotation.reencrypt()).toEqual({ ok: false, moved: 0 });

  only({ SESSION_SECRET: OLD, SETTINGS_ENCRYPTION_KEY: NEW });
  expect(await read()).toEqual(['USERTOTP', 'PROVIDER', 'BOT']);
  only({ SESSION_SECRET: 'z'.repeat(70), SETTINGS_ENCRYPTION_KEY: NEW });
  jest.spyOn(console, 'error').mockImplementation(() => {});
  expect((await rotation.status()).unreadable).toBe(3);
  expect(await rotation.reencrypt()).toEqual({ ok: true, moved: 0 }); // না খোলা মানে হাত পড়ে না
  console.error.mockRestore();

  only({ SESSION_SECRET: OLD, SETTINGS_ENCRYPTION_KEY: NEW });
  expect(await rotation.reencrypt()).toEqual({ ok: true, moved: 3 });
  expect(await rotation.reencrypt()).toEqual({ ok: true, moved: 0 });
  only({ SESSION_SECRET: 'z'.repeat(70), SETTINGS_ENCRYPTION_KEY: NEW });
  expect(await rotation.status()).toMatchObject({ total: 3, onTarget: 3, onSession: 0, other: 0, unreadable: 0 });
  expect(await read()).toEqual(['USERTOTP', 'PROVIDER', 'BOT']);
});

test('বোতাম: অনুমতি ও সাম্প্রতিক 2FA লাগে; পেজে সংখ্যা, মান নয়', async () => {
  const make = async (permissions) => {
    const { agent, token } = await getCsrfAgent('/register');
    const username = uniqueUsername('krb');
    await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
      .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
    const id = (await pool.query("UPDATE users SET role = 'admin' WHERE username = $1 RETURNING id", [username])).rows[0].id;
    await rbac.assignUserRole(id, permissions ? (await rbac.createRole({ name: `R-${uniqueUsername()}`, permissions })).key : 'super_admin');
    return { agent, token, id };
  };
  const press = (a) => a.agent.post('/admin/security-status/re-encrypt').set('Accept', 'text/html').type('form').send({ _csrf: a.token });
  only({ SESSION_SECRET: saved.SESSION_SECRET || OLD });
  const read = await seed();
  process.env.SETTINGS_ENCRYPTION_KEY = NEW;

  const viewer = await make({ system_diagnostics_view: true });
  await confirmAdmin2FA(viewer.agent, viewer.id);
  await press(viewer);
  const boss = await make();
  expect((await press(boss)).headers.location).toMatch(/^\/admin\/2fa\/confirm/);
  expect((await rotation.status()).onSession).toBe(3);

  await confirmAdmin2FA(boss.agent, boss.id);
  const html = (await boss.agent.get('/admin/security-status')).text;
  expect(html).toContain('/admin/security-status/re-encrypt');
  expect((await press(boss)).headers.location).toBe('/admin/security-status');
  expect(await rotation.status()).toMatchObject({ onSession: 0, other: 0 });
  expect(await read()).toEqual(['USERTOTP', 'PROVIDER', 'BOT']);
  const log = (await pool.query(`SELECT details::text d FROM audit_logs WHERE action = 'STORED_SECRETS_REENCRYPTED' ORDER BY id DESC LIMIT 1`)).rows[0].d;
  expect(log).toMatch(/moved/);
  expect(log).not.toMatch(/PROVIDER|USERTOTP/);
});
