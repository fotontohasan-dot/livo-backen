// সাইট হারিয়ে গেলে: ডাউনলোড করা ব্যাকআপ ফাইল একদম খালি নতুন ডাটাবেসে তুললে প্রতিটা টেবিলের প্রতিটা সারি হুবহু ফেরে।
// scratch ডাটাবেস (CREATE DATABASE), শেষে মুছে যায়।
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const { Client } = require('pg');
const { pool } = require('../../db');
const bm = require('../../services/backupManager');
const dropDatabase = require('../helpers/dropDatabase');
const { uniqueUsername, uniquePhone } = require('../helpers/app');

jest.setTimeout(300000);
const ROOT = path.join(__dirname, '..', '..');
const NAME = `restore_${process.pid}_${Date.now()}`;
const scratchUrl = () => { const u = new URL(process.env.DATABASE_URL); u.pathname = `/${NAME}`; return u.toString(); };
// রিস্টোরে ইচ্ছা করে বাদ, আর যেগুলো নতুন সাইট নিজে লেখে
const SKIP = ['session', 'sms_app_release', 'site_app_release', 'process_heartbeat', 'rate_limits', 'wallet_move_locks', 'step_up_verifications', 'refresh_tokens', 'backup_history'];

const RESTORE = `
  (async () => {
    await require('./migrations')();
    const { pool } = require('./db');
    // নতুন সাইটের প্রথম অ্যাডমিন: ব্যাকআপের একটা ইউজারের id-ই নিয়ে বসে আছে
    await pool.query("INSERT INTO users (id, username, phone, password, role, role_key) VALUES ($1, 'first_admin', '01000000000', 'x', 'admin', 'super_admin')", [process.env.TAKEN_ID]);
    await pool.query("UPDATE site_settings SET value = 'x'");
    const bm = require('./services/backupManager');
    const rec = await bm.importBackupFile(require('fs').readFileSync(process.env.BACKUP_FILE), {});
    const out = await bm.restoreBackup(rec);
    console.log('RESULT ' + JSON.stringify({ skipped: out._skipped || null }));
    process.exit(0);
  })().catch((e) => { console.error(e); process.exit(1); });`;

let userId; let agentId; let record;
beforeAll(async () => {
  agentId = (await pool.query("INSERT INTO agents (username, password_hash, link_code, user_link_code) VALUES ($1, 'x', $2, $2) RETURNING id", [uniqueUsername('ag'), `rst${Date.now()}`])).rows[0].id;
  userId = (await pool.query("INSERT INTO users (username, phone, password, coins, role, agent_id) VALUES ($1,$2,'x',777.77,'user',$3) RETURNING id", [uniqueUsername('rst'), uniquePhone(), agentId])).rows[0].id;
  const acca = (await pool.query("INSERT INTO accumulators (user_id, stake, total_odd, potential_win, selection_count) VALUES ($1, 100, 4, 400, 2) RETURNING id", [userId])).rows[0].id;
  await pool.query("INSERT INTO accumulator_selections (acca_id, market_name, runner, odd) VALUES ($1, 'm', 'A', 2), ($1, 'n', 'B', 2)", [acca]);
  await pool.query("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, -100, 'accumulator', 'x')", [userId]);
  await pool.query(`CREATE DATABASE ${NAME}`);
  record = await bm.createDatabaseBackup({ source: 'manual' });
  expect(record.status).toBe('completed');
});
afterAll(async () => {
  await dropDatabase(pool, NAME);
  if (record) await bm.deleteBackup(record.id).catch(() => {});
  if (userId) await pool.query('DELETE FROM users WHERE id = $1', [userId]).catch(() => {});
});

test('সব টেবিল হুবহু ফেরে, সেটিংস ব্যাকআপেরটা বসে, আর নতুন সারির id ধাক্কা খায় না', async () => {
  const dir = fs.mkdtempSync(path.join(require('node:os').tmpdir(), 'restore-'));
  const run = spawnSync(process.execPath, ['-e', RESTORE], {
    cwd: ROOT, encoding: 'utf8', timeout: 280000, maxBuffer: 1 << 28,
    env: { ...process.env, DATABASE_URL: scratchUrl(), MIGRATION_DATABASE_URL: '', BACKUP_DIR: dir, TAKEN_ID: String(userId), BACKUP_FILE: bm.getBackupFilePath(record) }
  });
  fs.rmSync(dir, { recursive: true, force: true });
  expect({ code: run.status, err: run.status ? run.stderr.slice(-1500) : '' }).toEqual({ code: 0, err: '' });
  expect(JSON.parse(run.stdout.match(/RESULT (.*)/)[1])).toEqual({ skipped: null });

  const other = new Client({ connectionString: scratchUrl() });
  await other.connect();
  try {
    const tables = (await pool.query("SELECT table_name FROM information_schema.tables WHERE table_schema = 'public' AND table_type = 'BASE TABLE' ORDER BY 1")).rows
      .map((r) => r.table_name).filter((t) => !SKIP.includes(t));
    expect(tables.length).toBeGreaterThan(100);
    // JSON ঘরে 2.10 আর 2.1 একই মান, তাই শেষের শূন্য বাদ দিয়ে মেলানো
    const print = async (db, t) => {
      const r = (await db.query(`SELECT COUNT(*)::int AS n, md5(string_agg(x, '|' ORDER BY x)) AS sum FROM (SELECT regexp_replace(to_jsonb(t)::text, '(\\.[0-9]*[1-9])0+(?=[^0-9])|\\.0+(?=[^0-9.])', '\\1', 'g') AS x FROM "${t}" t) q`)).rows[0];
      return `${t} ${r.n} ${r.sum}`;
    };
    const want = []; const got = [];
    for (const t of tables) { want.push(await print(pool, t)); got.push(await print(other, t)); }
    expect(got).toEqual(want);
    const fresh = await other.query("INSERT INTO users (username, phone, password) VALUES ('after_restore', '01999999999', 'x') RETURNING id");
    expect(fresh.rows[0].id).toBeGreaterThan(userId);
  } finally { await other.end(); }
});

test('চালু সাইটে একই id-তে অন্য মানুষ থাকলে রিস্টোর থামে; অচেনা ফাইল নেওয়া হয় না', async () => {
  const fake = bm.packBuffer(Buffer.from(JSON.stringify({ type: 'database', tables: { users: [{ id: userId, username: 'x', created_at: '2020-01-01T00:00:00Z' }] } })));
  const rec = await bm.importBackupFile(fake, {});
  await expect(bm.restoreBackup(rec)).rejects.toThrow(/অন্য অ্যাকাউন্ট/);
  await bm.deleteBackup(rec.id);
  await expect(bm.importBackupFile(Buffer.from('hello'), {})).rejects.toThrow();
  await expect(bm.importBackupFile(Buffer.concat([Buffer.from([1]), Buffer.alloc(60)]), {})).rejects.toThrow();
});
