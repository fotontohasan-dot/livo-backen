// DB Gaming transfer wallet against a real Postgres and a fake provider that verifies
// every request signature (md5-sorted-key). Covers: launch (register + deposit + URL),
// sweep, uncertain deposit/withdraw → transfer query → success / refund, idempotency,
// insufficient funds, bet sync → effects claimed once.
const { createMockProvider } = require('../helpers/dbGamingMockProvider');

const P = 'db-esports';
const SECRET = 'test-secret';
const MERCHANT = 'MTEST01';
let mock; let pool; let dbGaming; let wallet; let worker; let cfgFields;
const created = [];

async function makeUser(coins = 1000) {
  const r = await pool.query(
    `INSERT INTO users (username, phone, password, coins) VALUES ($1, $2, 'x', $3) RETURNING id`,
    ['dg_' + Date.now() + '_' + Math.random().toString(36).slice(2, 7), '6' + String(Date.now()).slice(-9) + Math.floor(Math.random() * 9), coins]
  );
  created.push(r.rows[0].id);
  return r.rows[0].id;
}
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins);
const ledger = async (id) => Number((await pool.query(`SELECT COALESCE(SUM(amount),0) s FROM coin_transactions WHERE user_id = $1 AND type LIKE 'dbg_%'`, [id])).rows[0].s);
const acctOf = (login) => mock.state.accounts.get(login);

beforeAll(async () => {
  const defs = require('../../services/dbGaming/definitions');
  // generic transfer flow: separate deposit / withdraw paths (the real eSports API uses one path + type)
  const paths = { ...defs.get(P).paths, deposit: '/api/fund/deposit', withdraw: '/api/fund/withdraw', betRecords: '/api/order/pull' };
  cfgFields = defs.get(P).fields;
  mock = createMockProvider({ secret: SECRET, merchantCode: MERCHANT, paths, fields: cfgFields });
  const root = await mock.listen();
  Object.assign(process.env, {
    DB_ESPORTS_API_URL: root,
    DB_ESPORTS_MERCHANT_CODE: MERCHANT,
    DB_ESPORTS_SECRET_KEY: SECRET,
    // these tests use db-esports as a generic provider with the generic defaults;
    // its real (doc-verified) defaults are tested in tests/integration/esportsSingleWallet.test.js
    DB_ESPORTS_SIGN_MODE: 'md5-sorted-key', DB_ESPORTS_SIGN_CASE: 'upper', DB_ESPORTS_TIMESTAMP_UNIT: 'ms',
    DB_ESPORTS_CURRENCY_CODE: 'BDT', DB_ESPORTS_WALLET_MODE: 'transfer',
    DB_ESPORTS_PATH_DEPOSIT: '/api/fund/deposit', DB_ESPORTS_PATH_WITHDRAW: '/api/fund/withdraw', DB_ESPORTS_PATH_BET_RECORDS: '/api/order/pull',
    DB_ESPORTS_REQUEST_FORMAT: 'json', DB_ESPORTS_CODE_FIELD: 'code', DB_ESPORTS_SUCCESS_CODES: '0,200', DB_ESPORTS_STRICT_FIELDS: 'false',
    DB_ESPORTS_TRANSFER_SUCCESS_STATUSES: 'success', DB_ESPORTS_TRANSFER_FAILED_STATUSES: 'failed,fail', DB_ESPORTS_LANG: 'en',
    DB_ESPORTS_PREFIX: 'tdg',
    DB_ESPORTS_EXISTS_CODES: '2001',
    DB_ESPORTS_NOT_FOUND_CODES: '4004',
    DB_ESPORTS_TRANSFER_QUERY_DELAY_MS: '0',
    DB_ESPORTS_NOT_FOUND_GRACE_MS: '0',
    DB_ESPORTS_READ_RETRIES: '0',
    DB_ESPORTS_TIMEOUT_MS: '800',
    DB_ESPORTS_SYNC_INITIAL_LOOKBACK_MS: '600000',
    DB_ESPORTS_SYNC_LAG_MS: '0'
  });
  ({ pool } = require('../../db'));
  dbGaming = require('../../services/dbGaming');
  wallet = require('../../services/dbGaming/wallet');
  worker = require('../../workers/dbGamingSync');
});

afterEach(() => mock.reset());

afterAll(async () => {
  for (const id of created) {
    await pool.query('DELETE FROM dbg_bet_records WHERE user_id = $1', [id]).catch(() => {});
    await pool.query('DELETE FROM dbg_transfers WHERE user_id = $1', [id]).catch(() => {});
    await pool.query('DELETE FROM dbg_accounts WHERE user_id = $1', [id]).catch(() => {});
    await pool.query('DELETE FROM coin_transactions WHERE user_id = $1', [id]).catch(() => {});
    await pool.query('DELETE FROM users WHERE id = $1', [id]).catch(() => {});
  }
  await pool.query('DELETE FROM dbg_sync_state WHERE provider = $1', [P]).catch(() => {});
  await mock.close();
});

test('launch: registers once, moves the main wallet in, returns the game URL', async () => {
  const uid = await makeUser(250.5);
  const out = await dbGaming.launchGame(P, { id: uid }, { gameId: 'lobby' });
  expect(out.url).toMatch(/^https:\/\/game\.example\/play\?u=tdg/);
  expect(out.transfer).toMatchObject({ direction: 'in', amount: 250.5, status: 'success' });
  expect(await coins(uid)).toBe(0);
  expect(await ledger(uid)).toBe(-250.5);
  const acc = await wallet.getAccount(P, uid);
  expect(acc.login_name).toBe(`tdg${String(uid).padStart(5, '0')}`);
  expect(acctOf(acc.login_name).balance).toBe(250.5);

  // second launch: no second register call, nothing left to move
  mock.reset();
  await dbGaming.launchGame(P, { id: uid }, {});
  expect(mock.state.calls.filter((c) => c.op === 'register')).toHaveLength(0);
  expect(mock.state.calls.filter((c) => c.op === 'deposit')).toHaveLength(0);
});

test('"player already exists" on register is accepted', async () => {
  const uid = await makeUser(0);
  const login = `tdg${String(uid).padStart(5, '0')}`;
  mock.state.accounts.set(login, { balance: 0 });
  const { account } = await wallet.ensureAccount(P, uid);
  expect(account.provider_created).toBe(true);
});

test('sweep brings the whole balance back and credits only after success', async () => {
  const uid = await makeUser(100);
  await dbGaming.launchGame(P, { id: uid }, {});
  const login = (await wallet.getAccount(P, uid)).login_name;
  acctOf(login).balance = 180.25;                 // player won
  const out = await dbGaming.sweep(P, { id: uid });
  expect(out.swept).toBe(180.25);
  expect(await coins(uid)).toBe(180.25);
  expect(await ledger(uid)).toBe(80.25);
  expect(acctOf(login).balance).toBe(0);
  expect((await dbGaming.sweep(P, { id: uid })).swept).toBe(0);  // nothing left
});

test('deposit with insufficient funds never reaches the provider', async () => {
  const uid = await makeUser(5);
  await expect(wallet.deposit(P, { userId: uid, amount: 10 })).rejects.toMatchObject({ code: 'INSUFFICIENT_FUNDS' });
  expect(mock.state.calls.filter((c) => c.op === 'deposit')).toHaveLength(0);
  expect(await coins(uid)).toBe(5);
});

test('idempotency key: same deposit twice moves money once', async () => {
  const uid = await makeUser(50);
  const a = await wallet.deposit(P, { userId: uid, amount: 20, idempotencyKey: 'idem-key-0001' });
  const b = await wallet.deposit(P, { userId: uid, amount: 20, idempotencyKey: 'idem-key-0001' });
  expect(b.duplicate).toBe(true);
  expect(b.transfer.transfer_no).toBe(a.transfer.transfer_no);
  expect(await coins(uid)).toBe(30);
});

test('uncertain deposit that DID execute → unknown, then transfer query → success (no refund)', async () => {
  const uid = await makeUser(100);
  await wallet.ensureAccount(P, uid);
  const login = (await wallet.getAccount(P, uid)).login_name;
  // provider executes the order but answers with an unknown error code
  mock.failNext('deposit', { code: 7777, apply: (body) => mock.executeOrder(body[cfgFields.orderNo], login, Number(body[cfgFields.amount])) });
  const { transfer } = await wallet.deposit(P, { userId: uid, amount: 40 });
  expect(transfer.status).toBe('unknown');
  expect(await coins(uid)).toBe(60);              // debited, NOT refunded

  const out = await worker.resolvePendingTransfers();
  expect(out.checked).toBeGreaterThanOrEqual(1);
  const t = await wallet.getTransferById(transfer.id);
  expect(t.status).toBe('success');
  expect(await coins(uid)).toBe(60);
  expect(acctOf(login).balance).toBe(40);
});

test('uncertain deposit that did NOT execute → query says not found → refunded exactly once', async () => {
  const uid = await makeUser(100);
  await wallet.ensureAccount(P, uid);
  mock.failNext('deposit', { type: 'http500' });
  const { transfer } = await wallet.deposit(P, { userId: uid, amount: 30 });
  expect(transfer.status).toBe('unknown');
  expect(await coins(uid)).toBe(70);

  const t1 = await wallet.resolveTransfer(transfer.id);
  expect(t1.status).toBe('refunded');
  const t2 = await wallet.resolveTransfer(transfer.id);   // second run is a no-op
  expect(t2.status).toBe('refunded');
  expect(await coins(uid)).toBe(100);
  expect(await ledger(uid)).toBe(0);
});

test('deposit timeout is uncertain too', async () => {
  const uid = await makeUser(10);
  await wallet.ensureAccount(P, uid);
  mock.failNext('deposit', { type: 'hang' });
  const { transfer } = await wallet.deposit(P, { userId: uid, amount: 10 });
  expect(transfer.status).toBe('unknown');
  expect(await coins(uid)).toBe(0);
});

test('uncertain withdraw: no credit until the query confirms', async () => {
  const uid = await makeUser(0);
  await wallet.ensureAccount(P, uid);
  const login = (await wallet.getAccount(P, uid)).login_name;
  acctOf(login).balance = 55;
  mock.failNext('withdraw', { type: 'http500', apply: (body) => mock.executeOrder(body[cfgFields.orderNo], login, -Number(body[cfgFields.amount])) });
  const { transfer } = await wallet.withdraw(P, { userId: uid, amount: 'all' });
  expect(transfer.status).toBe('unknown');
  expect(await coins(uid)).toBe(0);
  const t = await wallet.resolveTransfer(transfer.id);
  expect(t.status).toBe('success');
  expect(await coins(uid)).toBe(55);
});

test('admin can settle a stuck transfer once', async () => {
  const uid = await makeUser(20);
  await wallet.ensureAccount(P, uid);
  mock.failNext('deposit', { type: 'http500' });
  const { transfer } = await wallet.deposit(P, { userId: uid, amount: 20 });
  const t = await wallet.adminResolve(transfer.id, 'failed', 1);
  expect(t.status).toBe('refunded');
  expect(await wallet.adminResolve(transfer.id, 'success', 1)).toBe(null);   // already resolved
  expect(await coins(uid)).toBe(20);
});

test('bet sync stores records once and applies effects once', async () => {
  const uid = await makeUser(0);
  await wallet.ensureAccount(P, uid);
  const login = (await wallet.getAccount(P, uid)).login_name;
  const now = new Date(Date.now() - 60 * 1000).toISOString();
  mock.state.bets = [
    { orderId: `B${uid}a`, username: login, betAmount: 10, winAmount: 25, betStatus: 1, betTime: now, gameId: 'lol' },
    { orderId: `B${uid}b`, username: login, betAmount: 5, winAmount: 0, betStatus: 0, betTime: now }
  ];
  const r1 = await worker.syncProvider(P, { pageDelayMs: 0 });
  expect(r1).toMatchObject({ fetched: 2, inserted: 2 });
  const rows = (await pool.query('SELECT * FROM dbg_bet_records WHERE user_id = $1 ORDER BY bet_id', [uid])).rows;
  expect(rows.map((r) => [r.is_settled, Number(r.net_amount)])).toEqual([[true, 15], [false, -5]]);

  const queue = require('../../services/queue');
  const spy = jest.spyOn(queue, 'enqueue').mockResolvedValue({ id: 1 });
  await worker.applyBetEffects();
  await worker.applyBetEffects();
  const mine = spy.mock.calls.filter((c) => c[1].userId === uid);
  expect(mine.map((c) => [c[1].kind, c[1].amount])).toEqual([['bet', 10], ['win', 25]]);
  spy.mockRestore();
});

test('health report shows config and a signed call', async () => {
  const h = await dbGaming.health(P);
  expect(h.config.problems).toEqual([]);
  expect(h.signature.ok).toBe(true);
  expect(h.signedCall.ok).toBe(true);
  expect(h.sampleRequest.body.sign).toMatch(/…$/);
  expect(JSON.stringify(h)).not.toContain(SECRET);
});
