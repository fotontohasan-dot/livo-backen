// সারি-ভিত্তিক সুরক্ষা (services/rowSecurity.js): আলাদা ডাটাবেসে সীমিত ইউজার দিয়ে, আসল migration ও আসল policy।
const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');
const { Pool } = require('pg');
const { pool } = require('../../db');
const { runAs, runForUser, current } = require('../../services/dbContext');
const { TABLES, ALWAYS, guardPool, enabledTables } = require('../../services/rowSecurity');

jest.setTimeout(120000);
const ROOT = path.join(__dirname, '..', '..');
const tag = `${process.pid}_${Date.now().toString(36)}`;
const DB = `rls_${tag}`;
const ROLE = `livo_app_r${tag}`;
const PASS = 'row-security-test-only';
const ALL = Object.keys(TABLES);
// ইউজার-মালিকানার টেবিল (own = user_id/sender_id): জেনেরিক আইসোলেশন টেস্ট এগুলোর জন্য।
// এজেন্ট-মালিকানার টেবিল (ownAgent = agent_id) আলাদা টেস্টে যাচাই হয়।
const USER_TABLES = ALL.filter((t) => TABLES[t].own);
const AGENT_TABLES = ALL.filter((t) => TABLES[t].ownAgent);
const urlFor = (user, password) => {
  const u = new URL(process.env.DATABASE_URL);
  if (user) { u.username = user; u.password = password; }
  u.pathname = `/${DB}`;
  return u.toString();
};
const roleSql = () => fs.readFileSync(path.join(ROOT, 'scripts/sql/app_role.sql'), 'utf8')
  .split('\n').filter((l) => !l.startsWith('\\')).join('\n').replaceAll('livo_app', ROLE).replace(':app_password', `'${PASS}'`);
const env = (tables) => ({ ...process.env, DATABASE_SSL: 'false', DATABASE_URL: urlFor(ROLE, PASS), MIGRATION_DATABASE_URL: urlFor(), RLS_TABLES: tables.join(',') });
const migrate = (tables) => execFileSync(process.execPath, ['-e', `require('./migrations')().then(() => process.exit(0), (e) => { console.error(e.message); process.exit(1); })`],
  { cwd: ROOT, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], env: env(tables) });

const INSERT = {
  bank_cards: "INSERT INTO bank_cards (user_id, bank_name, account_number) VALUES ($1, 'b', 'n')",
  kyc_requests: "INSERT INTO kyc_requests (user_id, full_name, document_type, document_number, status) VALUES ($1, 'n', 'nid', 'x', 'rejected')",
  payment_requests: "INSERT INTO payment_requests (user_id, type, method, amount, status) VALUES ($1, 'deposit', 'm', 1, 'rejected')",
  coin_transactions: "INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, 1, 't', 'd')",
  chat_messages: "INSERT INTO chat_messages (sender_id, message) VALUES ($1, 'm')",
  bets: 'INSERT INTO bets (user_id, stake) VALUES ($1, 1)',
  device_sessions: "INSERT INTO device_sessions (user_id, sid) VALUES ($1, md5(random()::text))",
  deposit_turnovers: 'INSERT INTO deposit_turnovers (user_id, multiplier, required) VALUES ($1, 1, 1)',
  free_bets: 'INSERT INTO free_bets (user_id, amount) VALUES ($1, 1)',
  notifications: "INSERT INTO notifications (user_id, title, message, type) VALUES ($1, 't', 'm', 'info')",
  withdraw_pin_logs: "INSERT INTO withdraw_pin_logs (user_id, action_type) VALUES ($1, 'verify')",
  login_logs: 'INSERT INTO login_logs (user_id) VALUES ($1)',
  refresh_tokens: "INSERT INTO refresh_tokens (user_id, token_hash, family_id, expires_at) VALUES ($1, md5(random()::text) || md5(random()::text), gen_random_uuid(), NOW() + INTERVAL '1 day')",
  password_reset_requests: "INSERT INTO password_reset_requests (user_id, code_hash, code_encrypted, expires_at) VALUES ($1, 'h', 'e', NOW() + INTERVAL '1 hour')",
  // agent_ledger এজেন্ট-মালিকানার: $1 = agent_id (ইউজার নয়), আলাদা টেস্টে ব্যবহৃত
  agent_ledger: "INSERT INTO agent_ledger (agent_id, kind, amount, balance_after) VALUES ($1, 'admin_credit', 1, 1)"
};
const ownCol = (t) => TABLES[t].own[0];
const seen = async (db, t) => (await db.query(`SELECT DISTINCT ${ownCol(t)} AS id FROM ${t}`)).rows.map((r) => r.id).sort((a, b) => a - b);

let owner; let app; let A; let B;
beforeAll(async () => {
  await pool.query(`CREATE DATABASE ${DB}`);
  owner = new Pool({ connectionString: urlFor(), max: 1 });
  await owner.query(roleSql());
  migrate(ALL);
  app = guardPool(new Pool({ connectionString: urlFor(ROLE, PASS), max: 2 }), ALL);
  const mk = async (n) => (await owner.query('INSERT INTO users (username, password, referral_code) VALUES ($1, $2, $3) RETURNING id', [n, n, n])).rows[0].id;
  A = await mk('rls_a'); B = await mk('rls_b');
  for (const t of USER_TABLES) for (const u of [A, B]) await owner.query(INSERT[t], [u]);
});
afterAll(async () => {
  if (app) await app.end();
  if (owner) { await owner.query(`DROP OWNED BY ${ROLE}`).catch(() => {}); await owner.end(); }
  await pool.query(`DROP DATABASE IF EXISTS ${DB} WITH (FORCE)`);
  await pool.query(`DROP ROLE IF EXISTS ${ROLE}`);
  await pool.query(`DROP ROLE IF EXISTS ${ROLE}_logs`);
});

test.each(USER_TABLES)('%s: context না থাকলে ০ সারি; ইউজার শুধু নিজেরটা; অন্যের সারি লেখা, বদলানো বা মোছা যায় না', async (t) => {
  expect(await seen(app, t)).toEqual([]);
  expect(await runForUser(A, () => seen(app, t))).toEqual([A]);
  expect(await runForUser(B, () => seen(app, t))).toEqual([B]);
  expect(await runAs('staff', () => seen(app, t))).toEqual([A, B]);
  expect(await runAs('backup', () => seen(app, t))).toEqual([A, B]);
  await expect(runForUser(A, () => app.query(INSERT[t], [B]))).rejects.toMatchObject({ code: '42501' });
  await expect(app.query(INSERT[t], [A])).rejects.toMatchObject({ code: '42501' });
  // append-only খাতা/লগ (services/logPrivileges.js) কেউই বদলাতে বা মুছতে পারে না — তাই UPDATE/DELETE যাচাই বাদ
  const APPEND_ONLY = ['coin_transactions', 'withdraw_pin_logs'];
  if (!APPEND_ONLY.includes(t)) {
    expect((await runForUser(A, () => app.query(`DELETE FROM ${t} WHERE ${ownCol(t)} = $1`, [B]))).rowCount).toBe(0);
    await expect(runForUser(A, () => app.query(`UPDATE ${t} SET ${ownCol(t)} = $1`, [B]))).rejects.toMatchObject({ code: '42501' });
  }
});

test('scope সীমিত: callback কার্ড, KYC, চ্যাট বা ডিভাইস দেখে না; public শুধু মোট হিসাবের টেবিল পড়ে, লেখে না', async () => {
  const can = async (scope) => { const out = []; for (const t of USER_TABLES) if ((await runAs(scope, () => seen(app, t))).length) out.push(t); return out; };
  expect(await can('callback')).toEqual(['payment_requests', 'coin_transactions', 'bets', 'deposit_turnovers', 'free_bets', 'notifications']);
  expect(await can('public')).toEqual(['coin_transactions', 'bets']);
  await expect(runAs('public', () => app.query(INSERT.coin_transactions, [A]))).rejects.toMatchObject({ code: '42501' });
  expect(() => runAs('everything', () => {})).toThrow();
});

test('কোডে WHERE ভুল হলেও অন্যের তথ্য আসে না', async () => {
  const r = await runForUser(A, () => app.query("SELECT user_id FROM payment_requests WHERE user_id = $1 OR '1' = '1'", [B]));
  expect(r.rows.map((x) => x.user_id)).toEqual([A]);
});

test('একই সংযোগে শত শত মিশ্র অনুরোধ, মাঝে error, rollback ও savepoint: কারো context আরেকজনে যায় না', async () => {
  const jobs = Array.from({ length: 400 }, (_, i) => {
    const me = i % 2 ? A : B;
    return runForUser(me, async () => {
      if (i % 5 === 0) return app.query('SELECT 1/0 FROM bank_cards').catch(() => seen(app, 'bank_cards'));
      if (i % 5 === 1) return seen(app, 'chat_messages');
      const c = await app.connect();
      try {
        await c.query('BEGIN');
        const first = await seen(c, 'bank_cards');
        await c.query('SAVEPOINT s');
        await runAs('job', () => c.query('SELECT 1 FROM bank_cards')); // মাঝখানে বড় scope
        if (i % 5 === 2) await c.query('SELECT nope FROM bank_cards').catch(() => {});
        await c.query('ROLLBACK TO SAVEPOINT s');
        const second = await seen(c, 'payment_requests');
        await c.query(i % 5 === 3 ? 'ROLLBACK' : 'COMMIT');
        expect(first).toEqual(second);
        return second;
      } finally { c.release(); }
    }).then((ids) => expect([i, ids]).toEqual([i, [me]]));
  });
  await Promise.all(jobs);
  // শেষে সংযোগে কিছু থেকে যায়নি
  for (let i = 0; i < 4; i++) {
    expect((await app.query("SELECT COALESCE(current_setting('app.user_id', true), '') || COALESCE(current_setting('app.scope', true), '') AS v")).rows[0].v).toBe('');
    expect(await seen(app, 'bank_cards')).toEqual([]);
  }
});

test('একই transaction-এ বড় scope-এর পরে আবার নিজের context-এ ফেরে', async () => {
  await runForUser(A, async () => {
    const c = await app.connect();
    try {
      await c.query('BEGIN');
      expect(await runAs('job', () => seen(c, 'bank_cards'))).toEqual([A, B]);
      expect(await seen(c, 'bank_cards')).toEqual([A]);
      await c.query('COMMIT');
    } finally { c.release(); }
  });
});

test('await না করেও একই সংযোগের কোয়েরি ক্রমেই চলে, COMMIT আগে যায় না', async () => {
  const c = await app.connect();
  try {
    const out = await runForUser(A, () => Promise.all([
      c.query('BEGIN'), seen(c, 'bank_cards'), c.query('SELECT pg_current_xact_id()::text AS x'), seen(c, 'bets'), c.query('SELECT pg_current_xact_id()::text AS x'), c.query('COMMIT')]));
    expect([out[1], out[3]]).toEqual([[A], [A]]);
    expect(out[2].rows[0].x).toBe(out[4].rows[0].x);
  } finally { c.release(); }
});

test('এজেন্ট শুধু নিজের ইউজারদের খাতা দেখে', async () => {
  const mk = async (n) => (await owner.query('INSERT INTO agents (username, password_hash, link_code, user_link_code) VALUES ($1, $2, $3, $4) RETURNING id', [n, n, n, n])).rows[0].id;
  const [g1, g2] = [await mk('g1'), await mk('g2')];
  await owner.query('UPDATE users SET agent_id = $1 WHERE id = $2', [g1, A]);
  const { runForSession } = require('../../services/dbContext');
  expect(await runForSession(() => ({ agent: { id: g1 } }), () => seen(app, 'coin_transactions'))).toEqual([A]);
  expect(await runForSession(() => ({ agent: { id: g2 } }), () => seen(app, 'coin_transactions'))).toEqual([]);
});

test('এজেন্টের খাতা (agent_ledger): এজেন্ট শুধু নিজের সারি দেখে, অন্যেরটা লেখা/দেখা যায় না; staff সব দেখে', async () => {
  expect(AGENT_TABLES).toEqual(['agent_ledger']);
  const mk = async (n) => (await owner.query('INSERT INTO agents (username, password_hash, link_code, user_link_code) VALUES ($1, $2, $3, $4) RETURNING id', [n, n, n, n])).rows[0].id;
  const [g1, g2] = [await mk('al1'), await mk('al2')];
  for (const g of [g1, g2]) await owner.query(INSERT.agent_ledger, [g]);
  const { runForSession } = require('../../services/dbContext');
  const ledger = async (ctx) => (await ctx(() => app.query('SELECT DISTINCT agent_id FROM agent_ledger')))
    .rows.map((r) => r.agent_id).sort((a, b) => a - b);
  // context ছাড়া কিছু নয়
  expect((await app.query('SELECT agent_id FROM agent_ledger')).rows).toEqual([]);
  // এজেন্ট নিজেরটাই দেখে
  expect(await ledger((fn) => runForSession(() => ({ agent: { id: g1 } }), fn))).toEqual([g1]);
  expect(await ledger((fn) => runForSession(() => ({ agent: { id: g2 } }), fn))).toEqual([g2]);
  // staff সব দেখে; ইউজার-context (agent নয়) কিছু দেখে না
  expect(await ledger((fn) => runAs('staff', fn))).toEqual([g1, g2].sort((a, b) => a - b));
  expect(await ledger((fn) => runForUser(A, fn))).toEqual([]);
  // এজেন্ট অন্য এজেন্টের নামে সারি লিখতে পারে না
  await expect(runForSession(() => ({ agent: { id: g1 } }), () => app.query(INSERT.agent_ledger, [g2])))
    .rejects.toMatchObject({ code: '42501' });
  // context ছাড়া লেখা যায় না
  await expect(app.query(INSERT.agent_ledger, [g1])).rejects.toMatchObject({ code: '42501' });
});

test('ইউজার মুছলে তার সারি আগের মতোই যায় (foreign key)', async () => {
  const id = (await app.query("INSERT INTO users (username, password, referral_code) VALUES ('rls_x', 'x', 'rls_x') RETURNING id")).rows[0].id;
  await owner.query(INSERT.device_sessions, [id]);
  expect((await app.query('DELETE FROM users WHERE id = $1', [id])).rowCount).toBe(1);
});

test('session থেকে id: ভুল মান কখনো context হয় না', () => {
  const { runForSession } = require('../../services/dbContext');
  for (const v of ["1' OR '1'='1", '1,2', -1, 0, null, {}, [1, 2]]) expect(runForSession(() => ({ user: { id: v } }), () => current().userId)).toBe('');
  expect(runForSession(() => undefined, () => current())).toEqual({ userId: '', agentId: '', scope: '' });
});

test('ডিপোজিটের TrxID খোঁজা: সুরক্ষা চালু থাকলেও index দিয়ে চলে, ফল ঠিক, আর ইউজার নিজে শুধু নিজেরটা দেখে', async () => {
  const trx = require('../../services/transactionId');
  await owner.query(`INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, status)
    SELECT $1, 'deposit', 'bkash', 500, 'rlsx' || g, 'approved' FROM generate_series(1, 20000) g`, [B]);
  await owner.query("INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, status) VALUES ($1, 'deposit', 'nagad', 500, ' rlsX77 ', 'rejected')", [A]);
  await owner.query('ANALYZE payment_requests');
  const plans = [];
  const explain = { query: async (sql, params) => { plans.push((await app.query(`EXPLAIN ${sql}`, params)).rows.map((r) => r['QUERY PLAN']).join('\n')); return app.query(sql, params); } };
  expect(await trx.findDuplicate(explain, 'RLSX77', A)).toMatchObject({ user_id: B, status: 'approved' });
  expect(await trx.findDuplicate(explain, 'RLSX-NONE', A)).toBeNull();
  expect(await trx.countSubmissions(explain, 'RLSX77')).toBe(2);
  // ওয়ালেট callback-এর খোঁজা (services/walletCallback.js)
  const { FIND_DEPOSIT_SQL } = require('../../services/walletCallback');
  const found = await runAs('callback', () => explain.query(FIND_DEPOSIT_SQL, ['bkash', 'rlsx77']));
  expect(found.rows.map((r) => r.user_id)).toEqual([B]);
  expect((await runAs('callback', () => app.query(FIND_DEPOSIT_SQL, ['bkash', 'RLSX77']))).rows).toEqual([]); // আগের মতোই হুবহু মিল
  expect(plans).toHaveLength(4);
  for (const plan of plans) { expect(plan).toMatch(/idx_pr_trx_key/); expect(plan).not.toMatch(/Seq Scan/); }
  const mine = await runForUser(A, () => app.query("SELECT DISTINCT user_id FROM payment_requests WHERE trx_key = 'RLSX77'"));
  expect(mine.rows).toEqual([{ user_id: A }]);
  expect((await app.query("SELECT 1 FROM payment_requests WHERE trx_key = 'RLSX77'")).rows).toEqual([]);
  await owner.query("DELETE FROM payment_requests WHERE UPPER(BTRIM(transaction_id)) LIKE 'RLSX%'");
});

test('SMS ডিপোজিটের টেবিল: ইউজার, এজেন্ট, public বা context ছাড়া পড়া-লেখা বন্ধ; staff, callback, job ও backup পারে', async () => {
  expect(ALWAYS).toHaveLength(8);
  const read = async (t) => (await app.query(`SELECT 1 FROM ${t}`)).rowCount;
  await owner.query("INSERT INTO sms_devices (device_uid, name) VALUES (gen_random_uuid(), 'rls')");
  await owner.query("INSERT INTO sms_alerts (key) VALUES ('rls') ON CONFLICT DO NOTHING");
  for (const t of ['sms_devices', 'sms_alerts', 'sms_settings']) {
    expect(await read(t)).toBe(0);
    expect(await runForUser(A, () => read(t))).toBe(0);
    expect(await runAs('public', () => read(t))).toBe(0);
    for (const s of ['staff', 'callback', 'job', 'backup']) expect(await runAs(s, () => read(t))).toBeGreaterThan(0);
  }
  await expect(runForUser(A, () => app.query("INSERT INTO sms_alerts (key) VALUES ('x')"))).rejects.toMatchObject({ code: '42501' });
  expect((await runForUser(A, () => app.query('UPDATE sms_settings SET max_total_day = 9'))).rowCount).toBe(0);
  await owner.query("DELETE FROM sms_devices WHERE name = 'rls'");
  await owner.query("DELETE FROM sms_alerts WHERE key = 'rls'");
});

test('RLS_TABLES: অচেনা নামে থামে; সীমিত ইউজার ছাড়া চালু হয় না', () => {
  expect(() => enabledTables({ RLS_TABLES: 'users' })).toThrow();
  expect(enabledTables({ RLS_TABLES: 'bets', DATABASE_URL: 'postgres://o:p@h/d', MIGRATION_DATABASE_URL: 'postgres://o:p@h/d' })).toEqual([]);
  expect(enabledTables({ RLS_TABLES: 'bets, bets', DATABASE_URL: 'postgres://a:p@h/d', MIGRATION_DATABASE_URL: 'postgres://o:p@h/d' })).toEqual(['bets', ...ALWAYS]);
});

test('ফেরানো: তালিকা থেকে সরিয়ে আবার migration চালালে শুধু সেই টেবিলের সুরক্ষা বন্ধ হয়, তথ্য থাকে', async () => {
  const count = async () => (await owner.query('SELECT COUNT(*)::int AS n FROM bank_cards')).rows[0].n;
  const before = await count();
  migrate(ALL.filter((t) => t !== 'bank_cards'));
  const on = (await owner.query("SELECT relname FROM pg_class WHERE relrowsecurity AND relnamespace = 'public'::regnamespace ORDER BY 1")).rows.map((r) => r.relname);
  expect(on).toEqual(ALL.filter((t) => t !== 'bank_cards').sort());
  expect(await count()).toBe(before);
  expect((await owner.query("SELECT COUNT(*)::int AS n FROM pg_policies WHERE tablename = 'bank_cards'")).rows[0].n).toBe(0);
  migrate([]);
  // SMS ডিপোজিটের টেবিল তালিকায় না থাকলেও সুরক্ষিত থাকে
  expect((await owner.query("SELECT relname FROM pg_class WHERE relrowsecurity AND relnamespace = 'public'::regnamespace")).rows.map((r) => r.relname).sort()).toEqual([...ALWAYS].sort());
});
