// মালিক শুধু APP_DB_PASSWORD বসান (services/appRole.js): অ্যাপ নিজে সীমিত ইউজার বানিয়ে তাতে যায়;
// ব্যর্থ হলে সাইট মালিক-সংযোগেই ওঠে, RLS বন্ধ থাকে ও লাল সতর্কতা আসে। আসল ডাটাবেস, আসল migration।
const path = require('path');
const { spawnSync } = require('child_process');
const { Pool } = require('pg');
const { pool } = require('../../db');
const { ensureAppRole, buildSql, currentWarning } = require('../../services/appRole');
const { ALWAYS } = require('../../services/rowSecurity');
const { APPEND_ONLY } = require('../../services/logPrivileges');

jest.setTimeout(120000);
const ROOT = path.join(__dirname, '..', '..');
const tag = `${process.pid}_${Date.now().toString(36)}`;
const DB = `aprole_${tag}`;
const ROLE = `livo_boot_${tag}`;
const OWNER = `owner_boot_${tag}`; // Render-এর মতো: superuser নয়, শুধু role বানাতে পারে
const OWNER_PASS = 'owner-boot-test-only';
const PASS = 'BootRoleTestOnly0123456789abcdefgh';

const urlFor = (user, password) => {
  const u = new URL(process.env.DATABASE_URL);
  if (user) { u.username = user; u.password = password; }
  u.pathname = `/${DB}`;
  return u.toString();
};
const ownerUrl = () => urlFor(OWNER, OWNER_PASS);
// Render-এ যা থাকে: DATABASE_URL-এ মালিক, আর নতুন বসানো APP_DB_PASSWORD
const envFor = (over = {}) => {
  const e = { ...process.env, DATABASE_SSL: 'false', DATABASE_URL: ownerUrl(), APP_DB_USER: ROLE, APP_DB_PASSWORD: PASS, ...over };
  if (!('MIGRATION_DATABASE_URL' in over)) delete e.MIGRATION_DATABASE_URL;
  return e;
};
const once = { retries: 1, delayMs: 0 };

/** server.js-এর ক্রমেই: connectDB, migration, জরুরি টেবিল, তারপর অ্যাপ; লগইন পাতা খুলে সেশন জমা হয় কি না */
const BOOT = `(async () => {
  const { connectDB, pool } = require('./db');
  await connectDB();
  await require('./migrations')();
  await require('./services/ensureCriticalTables').ensureCriticalTables();
  const res = await require('supertest')(require('./app')).get('/login');
  const one = async (sql) => Object.values((await pool.query(sql)).rows[0])[0];
  const out = {
    user: await one('SELECT current_user'), status: res.status, cookie: !!res.headers['set-cookie'],
    sessions: await one('SELECT COUNT(*)::int FROM user_sessions'), bets: await one('SELECT COUNT(*)::int FROM bets'),
    guarded: require('./services/rowSecurity').enabledTables(), warning: require('./services/appRole').currentWarning(),
    owners: (await pool.query('SELECT DISTINCT usename FROM pg_stat_activity WHERE datname = current_database()')).rows.map((r) => r.usename)
  };
  console.log('OUT=' + JSON.stringify(out));
  process.exit(0);
})().catch((e) => { console.error('FAILED', e); process.exit(1); })`;
function boot(over) {
  const r = spawnSync(process.execPath, ['-e', BOOT], { cwd: ROOT, encoding: 'utf8', env: envFor({ REDIS_ENABLED: 'false', REDIS_URL: '', ...over }) });
  const line = /OUT=(.*)/.exec(r.stdout);
  if (!line) throw new Error(`বুট ব্যর্থ: ${r.stderr.slice(-2000)}`);
  return { ...JSON.parse(line[1]), log: r.stdout + r.stderr };
}

let root;
beforeAll(async () => {
  await pool.query(`CREATE ROLE ${OWNER} LOGIN CREATEROLE PASSWORD '${OWNER_PASS}'`);
  await pool.query(`CREATE DATABASE ${DB} OWNER ${OWNER}`);
  root = new Pool({ connectionString: urlFor(), max: 1 });
  root.on('error', () => {}); // afterAll-এর DROP DATABASE … FORCE বন্ধ হতে থাকা সংযোগ কাটলে টেস্ট যেন ব্যর্থ না হয়
});
afterAll(async () => {
  await root.end();
  await require('../helpers/dropDatabase')(pool, DB);
  for (const r of [`${ROLE}_logs`, ROLE, OWNER]) await pool.query(`DROP ROLE IF EXISTS ${r}`);
});
const roleExists = async (name) => (await pool.query('SELECT 1 FROM pg_roles WHERE rolname = $1', [name])).rowCount === 1;
const quiet = async (fn) => {
  const lines = [];
  const spies = ['log', 'warn', 'error'].map((k) => jest.spyOn(console, k).mockImplementation((...a) => lines.push(a.join(' '))));
  try { return { out: await fn(), lines: lines.join('\n') }; } finally { spies.forEach((s) => s.mockRestore()); }
};

test('APP_DB_PASSWORD নেই: কিছুই বদলায় না, সতর্কতাও নেই', async () => {
  const e = envFor({ APP_DB_PASSWORD: '' });
  expect(await ensureAppRole(e, once)).toMatchObject({ ok: false, skipped: expect.any(String) });
  expect([e.DATABASE_URL, e.MIGRATION_DATABASE_URL, currentWarning()]).toEqual([ownerUrl(), undefined, null]);
});

test('পাসওয়ার্ড ৩২ অক্ষরের কম বা অন্য চিহ্ন থাকলে role হয় না; মালিক-সংযোগ থাকে ও লাল সতর্কতা আসে', async () => {
  for (const bad of ['short', 'a'.repeat(31), `${'a'.repeat(32)}'; DROP TABLE users; --`, `${'a'.repeat(32)}@x`]) {
    const e = envFor({ APP_DB_PASSWORD: bad });
    const { out, lines } = await quiet(() => ensureAppRole(e, once));
    expect(out.ok).toBe(false);
    expect(e.DATABASE_URL).toBe(ownerUrl());
    expect(lines).toContain('🔴');
    expect(lines).toContain('\x1b[31m');
    expect(lines).not.toContain(bad);
    expect(currentWarning()).toMatch(/৩২/);
    expect(() => buildSql(ROLE, bad)).toThrow();
  }
  expect(await roleExists(ROLE)).toBe(false);
});

test('নতুন ডাটাবেসে শুধু APP_DB_PASSWORD দিয়ে বুট: অ্যাপ সীমিত ইউজারে, RLS চালু, লগইনের সেশন জমা হয়', async () => {
  const r = boot({ RLS_TABLES: 'bets,notifications' });
  expect(r).toMatchObject({ user: ROLE, status: 200, cookie: true, sessions: 1, guarded: ['bets', 'notifications', ...ALWAYS], warning: null });
  expect(r.owners).toEqual([ROLE]); // মালিকের কোনো সংযোগ পুলে থাকে না
  expect(r.log).not.toContain(PASS);
  expect(r.log).not.toContain('🔴');
  const t = (await root.query("SELECT tableowner FROM pg_tables WHERE tablename = 'user_sessions'")).rows[0];
  expect(t.tableowner).toBe(OWNER);
});

test('RLS_TABLES খালি: সীমিত ইউজারে চলে, RLS শুধু সবসময়-বন্ধ SMS টেবিলে', async () => {
  const r = boot({ RLS_TABLES: '' });
  expect(r).toMatchObject({ user: ROLE, status: 200, guarded: ALWAYS, warning: null });
  expect((await root.query("SELECT relname FROM pg_class WHERE relrowsecurity AND relnamespace = 'public'::regnamespace")).rows.map((x) => x.relname).sort()).toEqual([...ALWAYS].sort());
});

test('web ও worker একসাথে উঠলে দুটোই সফল; লগ ও টাকার খাতা তখনও বদলানো যায় না', async () => {
  const envs = [envFor(), envFor(), envFor()];
  const { out, lines } = await quiet(() => Promise.all(envs.map((e) => ensureAppRole(e, once))));
  expect(out).toEqual(envs.map(() => ({ ok: true, role: ROLE })));
  expect(lines + JSON.stringify(out)).not.toContain(PASS);
  for (const e of envs) expect([e.DATABASE_URL, e.MIGRATION_DATABASE_URL]).toEqual([urlFor(ROLE, PASS), ownerUrl()]);
  const app = new Pool({ connectionString: urlFor(ROLE, PASS), max: 1 });
  try {
    for (const t of APPEND_ONLY) await expect(app.query(`DELETE FROM ${t}`)).rejects.toMatchObject({ code: '42501' });
    for (const sql of ['CREATE TABLE should_fail (id INT)', `CREATE ROLE sneaky_${tag}`]) await expect(app.query(sql)).rejects.toMatchObject({ code: '42501' });
  } finally { await app.end(); }
});

test('পুরনো নিয়মে দুটো ঠিকানা বসানো থাকলেও চলে; সীমিত ঠিকানা অকেজো হলে মালিকে ফেরে', async () => {
  const e = envFor({ MIGRATION_DATABASE_URL: ownerUrl(), DATABASE_URL: urlFor(ROLE, 'old-password') });
  expect((await quiet(() => ensureAppRole(e, once))).out.ok).toBe(true);
  expect([e.DATABASE_URL, e.MIGRATION_DATABASE_URL]).toEqual([urlFor(ROLE, PASS), ownerUrl()]);
  const broken = envFor({ MIGRATION_DATABASE_URL: ownerUrl(), DATABASE_URL: urlFor(ROLE, 'old-password'), APP_DB_USER: OWNER });
  expect((await quiet(() => ensureAppRole(broken, once))).out.ok).toBe(false);
  expect([broken.DATABASE_URL, broken.MIGRATION_DATABASE_URL]).toEqual([ownerUrl(), undefined]);
});

test('ইউজার বানানো ব্যর্থ হলেও সাইট ওঠে: মালিক-সংযোগ, RLS বন্ধ, সব সারি আছে, লাল সতর্কতা', async () => {
  boot({ RLS_TABLES: 'bets' }); // আগের সফল ডিপ্লয়ে RLS চালু ছিল
  const { rows: [u] } = await root.query("INSERT INTO users (username, password, referral_code) VALUES ('boot_u', 'x', 'BOOTU') RETURNING id");
  await root.query('INSERT INTO bets (user_id, stake) VALUES ($1, 1)', [u.id]);
  await pool.query(`ALTER ROLE ${OWNER} NOCREATEROLE`);
  try {
    const r = boot({ RLS_TABLES: 'bets', APP_DB_USER: `${ROLE}_x` });
    expect(r).toMatchObject({ user: OWNER, status: 200, cookie: true, guarded: [], bets: 1, warning: expect.stringContaining('42501') });
    expect(r.log).toContain('🔴');
    expect(r.log).not.toContain(PASS);
  } finally { await pool.query(`ALTER ROLE ${OWNER} CREATEROLE`); }
});
