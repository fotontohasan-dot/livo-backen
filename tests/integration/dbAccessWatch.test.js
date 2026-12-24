// ডাটাবেসের role, অনুমতি, policy ও সরাসরি সংযোগের নজরদারি
const { Client } = require('pg');
const { pool } = require('../../db');
jest.mock('../../services/telegramNotifications', () => ({ ...jest.requireActual('../../services/telegramNotifications'), notifySecurityEvent: jest.fn(async () => ({ sent: true })) }));
const { notifySecurityEvent } = require('../../services/telegramNotifications');
const watch = require('../../services/dbAccessWatch');

const ROLE = `watch_${process.pid}_${Date.now().toString(36)}`;
const reset = () => pool.query("DELETE FROM site_settings WHERE key = 'db_access_state'");
beforeEach(async () => { await reset(); notifySecurityEvent.mockClear(); });
afterAll(async () => {
  await reset();
  await pool.query('DROP TABLE IF EXISTS watch_t');
  await pool.query(`DROP OWNED BY ${ROLE}`).catch(() => {});
  await pool.query(`DROP ROLE IF EXISTS ${ROLE}`);
});

test('প্রথমবার শুধু ভিত্তি; কিছু না বদলালে চুপ; বদলালে একবার জানায়', async () => {
  await pool.query('CREATE TABLE IF NOT EXISTS watch_t (id INT)');
  expect(await watch.check()).toMatchObject({ baseline: true, changes: [], direct: [] });
  expect((await watch.check()).changes).toEqual([]);
  expect(notifySecurityEvent).not.toHaveBeenCalled();

  await pool.query(`CREATE ROLE ${ROLE} LOGIN PASSWORD 'watch-test-only'`);
  await pool.query(`GRANT SELECT ON watch_t TO ${ROLE}`);
  // সীমিত ইউজার বসানো ডাটাবেসে (scripts/sql/app_role.sql) সবার CONNECT তোলা থাকে
  await pool.query(`DO $$ BEGIN EXECUTE format('GRANT CONNECT ON DATABASE %I TO ${ROLE}', current_database()); END $$`);
  await pool.query('ALTER TABLE watch_t ENABLE ROW LEVEL SECURITY');
  const r = await watch.check();
  expect(r.changes.join('\n')).toMatch(new RegExp(`ইউজার: .*${ROLE}`));
  expect(r.changes.join('\n')).toMatch(/অনুমতি: .*watch_t/);
  expect(r.changes.join('\n')).toMatch(/সুরক্ষা: .*watch_t/);
  expect(notifySecurityEvent).toHaveBeenCalledTimes(1);
  expect(JSON.stringify(notifySecurityEvent.mock.calls)).not.toMatch(/watch-test-only/);
  const a = await pool.query("SELECT 1 FROM audit_logs WHERE action = 'DB_ACCESS_CHANGED' ORDER BY id DESC LIMIT 1");
  expect(a.rowCount).toBe(1);
  expect((await watch.check()).changes).toEqual([]);
  expect(notifySecurityEvent).toHaveBeenCalledTimes(1);

  const u = new URL(process.env.DATABASE_URL); u.username = ROLE; u.password = 'watch-test-only';
  const c = new Client({ connectionString: u.toString() });
  await c.connect();
  try { expect((await watch.check()).direct).toEqual([ROLE]); } finally { await c.end(); }
  expect((await watch.check()).direct).toEqual([]);
});
