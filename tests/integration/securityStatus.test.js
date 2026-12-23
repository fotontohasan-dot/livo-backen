// /admin/security-status: অনুমতি, সঠিক অবস্থা, আর কোনো গোপন মান কখনো পেজে না যাওয়া।
process.env.FIREWALL_URL_SCAN = 'false';
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { enableAdmin2FA } = require('../helpers/admin2fa');
const rbac = require('../../services/rbac');
const status = require('../../services/securityStatus');
const { JSDOM } = require('../helpers/jsdomTrack');

const saved = { ...process.env };
afterEach(() => {
  for (const k of Object.keys(process.env)) if (!(k in saved)) delete process.env[k];
  Object.assign(process.env, saved);
});

async function makeUser(role, permissions) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('sst');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const id = (await pool.query('UPDATE users SET role = $2 WHERE username = $1 RETURNING id', [username, role])).rows[0].id;
  if (permissions) await rbac.assignUserRole(id, (await rbac.createRole({ name: `R-${uniqueUsername()}`, permissions })).key);
  if (role === 'admin') await enableAdmin2FA(id);
  return { agent, id };
}
const cells = (html) => Object.fromEntries([...new JSDOM(html).window.document.querySelectorAll('[data-sec]')]
  .map((tr) => [tr.dataset.sec, tr.querySelector('td').textContent.trim()]));

test('শুধু system_diagnostics_view থাকা অ্যাডমিন দেখে', async () => {
  const url = '/admin/security-status';
  expect((await (await makeUser('user')).agent.get(url)).text).not.toContain('data-sec=');
  expect((await (await makeUser('admin', { users_view: true })).agent.get(url)).text).not.toContain('data-sec=');
  const res = await (await makeUser('admin', { system_diagnostics_view: true })).agent.get(url);
  expect(res.status).toBe(200);
  expect(res.headers['cache-control']).toMatch(/no-store/);
  const c = cells(res.text);
  expect(c).toMatchObject({ production: expect.any(String), 'proxy-hops': expect.stringMatching(/^\d$/), 'media-store': expect.any(String), kyc: expect.any(String), hold: expect.stringMatching(/^\d+$/) });
  for (const id of ['client-ip', 'proxy-chain', 'session-secret', 'env-DATABASE_URL', 'key-KYC_ENCRYPTION_KEY', 'cb-bkash', 'cb-nagad', 'cb-rocket', 'cb-upay',
    'cb-db-live', 'cb-panda-sports', 'cb-db-esports', 'cb-db-slots', 'cb-plexaris', 'freshness', 'commission', 'launch-proxy', 'admins-legacy', 'admins-no-2fa', 'backup-at', 'backup-encrypted']) {
    expect(c).toHaveProperty(id);
  }
});

test('কোনো গোপন env বা saved মান, বা তার অংশ, পেজে নেই', async () => {
  const a = await makeUser('admin');
  await rbac.assignUserRole(a.id, 'super_admin');
  // ব্যবহার হয় এমন প্রতিটা সংবেদনশীল নামে চেনা যায় এমন মান; DB-র ঠিকানা ও সেশন-কী চালু অ্যাপের আসলটাই থাকে
  const planted = {};
  ['SETTINGS_ENCRYPTION_KEY', 'KYC_ENCRYPTION_KEY', 'BACKUP_ENCRYPTION_KEY', 'TELEGRAM_SETTINGS_KEY', 'TELEGRAM_BOT_TOKEN', 'TELEGRAM_WEBHOOK_SECRET',
    'WALLET_CALLBACK_BKASH_SECRET', 'WALLET_CALLBACK_NAGAD_PUBLIC_KEY', 'WALLET_CALLBACK_NAGAD_SECRET', 'DB_LIVE_SECRET_KEY', 'DB_LIVE_MD5_KEY',
    'PANDA_SPORTS_SECRET_KEY', 'DB_ESPORTS_SECRET_KEY', 'DB_SLOTS_SECRET_KEY', 'SSLCZ_STORE_PASSWD', 'SMTP_PASS', 'WALLET_CALLBACK_BKASH_IPS']
    .forEach((k, i) => { planted[k] = `PLANTED${i}x`.padEnd(48, `q${i}`); });
  Object.assign(process.env, planted);
  const html = (await a.agent.get('/admin/security-status').set('X-Forwarded-For', '203.0.113.9, 198.51.100.7')).text;
  expect(html).toContain('data-sec="key-KYC_ENCRYPTION_KEY"');
  for (const v of Object.values(planted)) {
    expect(html).not.toContain(v);
    expect(html).not.toContain(v.slice(0, 9));
    expect(html).not.toContain(v.slice(-12));
  }
  for (const k of ['DATABASE_URL', 'SESSION_SECRET', 'REDIS_URL', 'PUBLIC_APP_URL']) if (process.env[k]) expect(html).not.toContain(`>${process.env[k]}`);
  if (process.env.DATABASE_URL) expect(html).not.toContain(process.env.DATABASE_URL);
  if (process.env.SESSION_SECRET) expect(html).not.toContain(process.env.SESSION_SECRET);
  // চেইনে কত ঠিকানা তা আসে, ঠিকানাগুলো নয় (নিজের IP ছাড়া)
  expect(html).not.toContain('203.0.113.9, 198.51.100.7');
});

test('env, কী ও সেশন-সিক্রেটের অবস্থা', () => {
  process.env.SESSION_SECRET = 'x'.repeat(63);
  delete process.env.PUBLIC_APP_URL; delete process.env.BASE_URL;
  process.env.KYC_ENCRYPTION_KEY = 'k'.repeat(31);
  const env = Object.fromEntries(status.envRows().map((e) => [e.name, e.ok]));
  expect(env).toMatchObject({ SESSION_SECRET: false, PUBLIC_APP_URL: false });
  expect(status.keyRows().find((k) => k.name === 'KYC_ENCRYPTION_KEY').set).toBe(false);
  process.env.SESSION_SECRET = 'x'.repeat(64);
  process.env.KYC_ENCRYPTION_KEY = 'k'.repeat(32);
  expect(status.envRows().find((e) => e.name === 'SESSION_SECRET').ok).toBe(true);
  expect(status.keyRows().find((k) => k.name === 'KYC_ENCRYPTION_KEY').set).toBe(true);
});

test('কলব্যাকের অবস্থা আসল রুটের উত্তরের সঙ্গে মেলে, কারণসহ', async () => {
  const request = require('supertest');
  const { server } = require('../helpers/app');
  const row = (id) => status.callbackRows().find((c) => c.path.endsWith(`/${id}`));
  const hit = async (id) => (await request(server).post(`/wallet-callback/${id}`).set('User-Agent', REALISTIC_UA).send('{}')).status;
  for (const k of Object.keys(process.env)) if (/^WALLET_CALLBACK_(BKASH|NAGAD)_/.test(k)) delete process.env[k];
  expect(row('bkash')).toMatchObject({ enabled: false, reason: 'not_configured' });
  expect(await hit('bkash')).toBe(404);

  process.env.WALLET_CALLBACK_BKASH_SECRET = 'b'.repeat(40);
  expect(row('bkash')).toMatchObject({ enabled: true, reason: null });
  expect(await hit('bkash')).not.toBe(404);

  process.env.NODE_ENV = 'production';
  expect(row('bkash')).toMatchObject({ enabled: false, reason: 'not_confirmed' });
  process.env.WALLET_CALLBACK_BKASH_DOC_CONFIRMED = 'true';
  expect(row('bkash')).toMatchObject({ enabled: true });
});

test('অ্যাডমিন সংখ্যা ও শেষ ব্যাকআপ', async () => {
  const req = { ip: '192.0.2.1', headers: { 'x-forwarded-for': '192.0.2.1, 10.0.0.1' } };
  const before = await status.build(req);
  expect(before.proxy.chain).toBe(2);
  const a = await makeUser('admin');
  let now = await status.build(req);
  expect(now.admins).toEqual({ total: before.admins.total + 1, legacy: before.admins.legacy + 1, without_2fa: before.admins.without_2fa });
  await pool.query('UPDATE users SET totp_enabled = false WHERE id = $1', [a.id]);
  const b = (await pool.query(`INSERT INTO backup_history (type, filename, encrypted, created_at) VALUES ('database', 'sst.bak', true, NOW() + INTERVAL '1 hour') RETURNING id`)).rows[0].id;
  now = await status.build(req);
  expect(now.admins.without_2fa).toBe(before.admins.without_2fa + 1);
  expect(now.backup).toMatchObject({ encrypted: true, at: expect.any(Date) });
  await pool.query('DELETE FROM backup_history WHERE id = $1', [b]);
});

test('লঞ্চ-পরীক্ষা: Cloudflare-এর যাচাই ও Turnstile ছাড়া কখনো "সম্পূর্ণ" নয়; শুধু নাম দেখায়', () => {
  const { spawnSync } = require('node:child_process');
  const full = { NODE_ENV: 'production', DATABASE_URL: 'postgres://livo_app:pw-planted@db.example.com:5432/app', MIGRATION_DATABASE_URL: 'postgres://owner:pw-planted@db.example.com:5432/app',
    SESSION_SECRET: require('node:crypto').randomBytes(48).toString('hex'), PUBLIC_APP_URL: 'https://play.example.com', TRUST_PROXY_HOPS: '2',
    BACKUP_ENCRYPTION_KEY: 'b'.repeat(64), KYC_ENCRYPTION_KEY: 'k'.repeat(64), SETTINGS_ENCRYPTION_KEY: 's'.repeat(64),
    ORIGIN_VERIFY_SECRET: 'o'.repeat(40), TURNSTILE_SITE_KEY: 'site', TURNSTILE_SECRET_KEY: 'planted-secret' };
  const run = (over = {}) => spawnSync(process.execPath, ['scripts/launchCheck.js'], { cwd: require('node:path').join(__dirname, '..', '..'), encoding: 'utf8', env: { PATH: process.env.PATH, ...full, ...over } });
  const ok = run();
  expect([ok.status, ok.stdout]).toEqual([0, expect.stringContaining('Production Security সম্পূর্ণ')]);
  for (const [k, v] of [['ORIGIN_VERIFY_SECRET', ''], ['ORIGIN_VERIFY_SECRET', 'short'], ['TURNSTILE_SITE_KEY', ''], ['TURNSTILE_SECRET_KEY', ''], ['MIGRATION_DATABASE_URL', ''], ['KYC_ENCRYPTION_KEY', '']]) {
    const r = run({ [k]: v });
    expect([k, r.status]).toEqual([k, 1]);
    expect(r.stdout).toContain(k);
    expect(r.stdout).not.toMatch(/সম্পূর্ণ: |planted|oooo|kkkk/);
  }
});

test('পাতার ওপরে লাল সতর্কতা ও বাকি সেটিংয়ের নাম', async () => {
  delete process.env.ORIGIN_VERIFY_SECRET; delete process.env.TURNSTILE_SITE_KEY;
  const res = await (await makeUser('admin', { system_diagnostics_view: true })).agent.get('/admin/security-status');
  const el = new JSDOM(res.text).window.document.querySelector('[data-launch]');
  expect(el.dataset.launch).toBe('no');
  expect(el.textContent).toMatch(/ORIGIN_VERIFY_SECRET[\s\S]*TURNSTILE_SITE_KEY/);
});
