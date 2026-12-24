// অ্যাপের সীমিত ডাটাবেস ইউজার (scripts/sql/app_role.sql): তথ্য পড়া-লেখা পারে, টেবিলের গঠন বদলাতে পারে না; migration চলে মালিক ইউজারে।
const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');
const { Pool } = require('pg');
const { pool } = require('../../db');

const { APPEND_ONLY } = require('../../services/logPrivileges');

const ROOT = path.join(__dirname, '..', '..');
const tag = `${process.pid}_${Date.now().toString(36)}`;
const DB = `approle_${tag}`;
const ROLE = `livo_app_${tag}`;
const PASS = 'app-role-test-only';
const urlFor = (user, password) => {
  const u = new URL(process.env.DATABASE_URL);
  if (user) { u.username = user; u.password = password; }
  u.pathname = `/${DB}`;
  return u.toString();
};
// psql-এর নিজস্ব অংশ (\set, :app_password) বাদে ফাইলটাই হুবহু
const roleSql = () => fs.readFileSync(path.join(ROOT, 'scripts/sql/app_role.sql'), 'utf8')
  .split('\n').filter((l) => !l.startsWith('\\')).join('\n').replaceAll('livo_app', ROLE).replace(':app_password', `'${PASS}'`);
const node = (code, env) => execFileSync(process.execPath, ['-e', code], { cwd: ROOT, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], env: { ...process.env, DATABASE_SSL: 'false', ...env } });

let owner;
let app;
beforeAll(async () => {
  await pool.query(`CREATE DATABASE ${DB}`);
  owner = new Pool({ connectionString: urlFor(), max: 1 });
  await owner.query(roleSql());
  node(`require('./migrations')().then(() => require('./services/ensureCriticalTables').ensureCriticalTables()).then(() => process.exit(0), (e) => { console.error(e.message); process.exit(1); })`,
    { DATABASE_URL: urlFor(ROLE, PASS), MIGRATION_DATABASE_URL: urlFor() });
  app = new Pool({ connectionString: urlFor(ROLE, PASS), max: 1 });
}, 120000);

afterAll(async () => {
  if (app) await app.end();
  if (owner) { await owner.query(`DROP OWNED BY ${ROLE}`).catch(() => {}); await owner.end(); }
  await pool.query(`DROP DATABASE IF EXISTS ${DB} WITH (FORCE)`);
  await pool.query(`DROP ROLE IF EXISTS ${ROLE}`);
  await pool.query(`DROP ROLE IF EXISTS ${ROLE}_logs`);
}, 60000);

test('সব টেবিল মালিকের; সীমিত ইউজার প্রতিটা টেবিল ও sequence ব্যবহার করতে পারে', async () => {
  const tables = (await app.query(`SELECT c.relname, pg_get_userbyid(c.relowner) AS owner, has_table_privilege(c.oid, 'SELECT') AND has_table_privilege(c.oid, 'INSERT')
      AND has_table_privilege(c.oid, 'UPDATE') AND has_table_privilege(c.oid, 'DELETE') AS usable, has_table_privilege(c.oid, 'TRUNCATE') AS truncate
    FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p')`)).rows;
  expect(tables.length).toBeGreaterThan(100);
  expect(tables.filter((t) => (!t.usable && !APPEND_ONLY.includes(t.relname)) || t.truncate || t.owner === ROLE)).toEqual([]);
  const seqs = (await app.query(`SELECT c.relname FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE n.nspname = 'public' AND c.relkind = 'S'
    AND NOT (has_sequence_privilege(c.oid, 'USAGE') AND has_sequence_privilege(c.oid, 'UPDATE'))`)).rows;
  expect(seqs).toEqual([]);
});

test('সাধারণ লেখা চলে, গঠন বদলানো চলে না', async () => {
  const id = (await app.query(`INSERT INTO users (username, password, referral_code) VALUES ('approle_user', 'x', 'APPROLE1') RETURNING id`)).rows[0].id;
  expect((await app.query('UPDATE users SET coins = 5 WHERE id = $1', [id])).rowCount).toBe(1);
  expect((await app.query('DELETE FROM users WHERE id = $1', [id])).rowCount).toBe(1);
  for (const sql of ['CREATE TABLE approle_x (id INT)', 'ALTER TABLE users ADD COLUMN approle_x INT', 'DROP TABLE users', 'TRUNCATE users CASCADE',
    'CREATE ROLE approle_x', 'CREATE DATABASE approle_x', 'ALTER TABLE users DISABLE TRIGGER ALL', 'SELECT pg_read_file(\'/etc/passwd\')']) {
    await expect(app.query(sql)).rejects.toMatchObject({ code: '42501' });
  }
});

test('লগ ও টাকার খাতা অ্যাপ থেকে লেখা ও পড়া যায়, বদলানো বা মোছা যায় না', async () => {
  for (const t of APPEND_ONLY) {
    const p = (await app.query(`SELECT has_table_privilege($1, 'SELECT') s, has_table_privilege($1, 'INSERT') i, has_table_privilege($1, 'UPDATE') u, has_table_privilege($1, 'DELETE') d`, [t])).rows[0];
    expect([t, p]).toEqual([t, { s: true, i: true, u: false, d: false }]);
    await expect(app.query(`DELETE FROM ${t}`)).rejects.toMatchObject({ code: '42501' });
  }
  await expect(app.query("UPDATE admin_logs SET details = 'x'")).rejects.toMatchObject({ code: '42501' });
  await expect(app.query(`SET ROLE ${ROLE}_logs`)).rejects.toMatchObject({ code: '42501' });
});

test('পুরনো লগ মোছার কাজ সীমিত ইউজারে চলে: ৯০ দিনের বেশি পুরনোই যায়', async () => {
  for (const t of ['admin_logs', 'error_logs']) {
    const col = t === 'admin_logs' ? 'action_type' : 'message';
    await app.query(`INSERT INTO ${t} (${col}, created_at) VALUES ('keep-new', NOW() - INTERVAL '89 days'), ('drop-old', NOW() - INTERVAL '91 days')`);
    const out = node(`require('./services/logPrivileges').purgeOldRows('${t}').then((n) => { console.log('n=' + n); process.exit(0); }, (e) => { console.error(e.message); process.exit(1); })`,
      { DATABASE_URL: urlFor(ROLE, PASS), MIGRATION_DATABASE_URL: urlFor() });
    expect(out).toMatch(/n=1/);
    expect((await app.query(`SELECT ${col} AS v FROM ${t} WHERE ${col} IN ('keep-new', 'drop-old')`)).rows).toEqual([{ v: 'keep-new' }]);
  }
});

test('ইউজারের সারি মুছলে তার খাতার সারিও আগের মতোই যায়', async () => {
  const id = (await app.query(`INSERT INTO users (username, password, referral_code) VALUES ('approle_ledger', 'x', 'APPROLE2') RETURNING id`)).rows[0].id;
  await app.query(`INSERT INTO security_reset_actions (user_id, action) VALUES ($1, 'pin_reset')`, [id]);
  expect((await app.query('DELETE FROM users WHERE id = $1', [id])).rowCount).toBe(1);
  expect((await app.query('SELECT 1 FROM security_reset_actions WHERE user_id = $1', [id])).rowCount).toBe(0);
});

test('চলার সময় টেবিল নিশ্চিত করার কোড সীমিত ইউজারে থামে না', () => {
  const out = node(`(async () => {
    await require('./services/ipRules').getIpRule('203.0.113.9');
    await require('./services/securityShield').refresh(true);
    await require('./services/templates').listTemplates?.();
    process.exit(0);
  })().catch((e) => { console.error(e); process.exit(1); })`, { DATABASE_URL: urlFor(ROLE, PASS) });
  expect(out).not.toMatch(/permission denied/);
});

test('npm run db:app-role: একই ফাইল চালায়; ভুল পাসওয়ার্ড বা --yes ছাড়া থামে; পাসওয়ার্ড ছাপে না', () => {
  const pass = 'A1b2C3d4'.repeat(4);
  const go = (env, args) => node(`require('./scripts/createAppRole').run({ role: '${ROLE}', args: ${JSON.stringify(args)}, log: { log: console.log, error: console.log } }).then((c) => { console.log('exit', c); process.exit(0); })`,
    { DATABASE_URL: urlFor(ROLE, PASS), MIGRATION_DATABASE_URL: urlFor(), APP_DB_PASSWORD: pass, ...env });
  expect(go({}, [])).toMatch(/exit 1/);
  for (const bad of ['', 'short1', `${pass}'; DROP TABLE users; --`, `${pass}@x`]) expect(go({ APP_DB_PASSWORD: bad }, ['--yes'])).toMatch(/exit 1/);
  const out = go({}, ['--yes']);
  expect(out).toMatch(/exit 0/);
  expect(out).not.toContain(pass);
  const login = (password) => node(`const { Client } = require('pg'); const c = new Client({ connectionString: process.env.U }); c.connect().then(() => c.query('SELECT 1 FROM users LIMIT 1')).then(() => { console.log('in'); process.exit(0); }, () => { console.log('no'); process.exit(0); })`, { U: urlFor(ROLE, password) }).trim();
  expect([login(pass), login('ভুল')]).toEqual(['in', 'no']);
  go({ APP_DB_PASSWORD: pass }, ['--yes']); // আবার চালালেও ক্ষতি নেই
  expect(login(pass)).toBe('in');
});
