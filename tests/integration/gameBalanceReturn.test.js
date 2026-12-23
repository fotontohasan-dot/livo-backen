// tests/integration/gameBalanceReturn.test.js
// গেম-ওয়ালেট থেকে স্বয়ংক্রিয় ফেরত (services/gameBalanceReturn.js) ও প্রতি-ইউজার লক — আসল Postgres, নকল প্রোভাইডার।
// প্রতিটা টেস্টের শেষে মোট টাকা (মূল + গেম + পথে থাকা) অপরিবর্তিত কি না দেখা হয়।
const { createMockProvider: liveMock } = require('../helpers/liveCasinoMockProvider');
const { createMockProvider: dbgMock } = require('../helpers/dbGamingMockProvider');
const helpers = require('../helpers/app');

const LIVE = 'db-live';
const DBG = 'db-esports';
const AES = 'return-key-16byt'.slice(0, 16);
const live = liveMock({ aesKey: AES, md5Key: 'ret-md5', merchantCode: '272AVA' });
let dbg; let pool; let ret; let liveWallet; let dbgWallet; let dbLive; let dbGaming;
let seq = 0;

const one = async (sql, a) => (await pool.query(sql, a)).rows[0];
const main = async (id) => Number((await one('SELECT coins FROM users WHERE id = $1', [id])).coins);
const stateRow = (id, p) => one('SELECT * FROM game_balance_returns WHERE user_id = $1 AND provider = $2', [id, p]);
const setQuiet = (s) => { process.env.AUTO_RETURN_QUIET_SECONDS = String(s); };
const times = (n, fn) => Promise.all(Array.from({ length: n }, (_, i) => fn(i)));
const settled = (n, fn) => Promise.allSettled(Array.from({ length: n }, (_, i) => fn(i)));

// দুই প্রোভাইডারের একই মুখ, যাতে একই টেস্ট দুটোতেই চলে
const P = {
  [LIVE]: {
    launch: (id, o) => dbLive.launchGame({ id }, o),
    deposit: (id, amount, idempotencyKey) => liveWallet.depositToLive({ userId: id, amount, idempotencyKey }),
    sweep: (id) => dbLive.sweep({ id }),
    login: async (id) => (await one('SELECT login_name FROM live_casino_accounts WHERE user_id = $1', [id])).login_name,
    acct: (login) => live.state.accounts.get(login),
    outs: () => live.calls('withdraw').length,
    failWithdraw: (kind) => live.plan('withdraw', [kind === 'done' ? { executeThenCode: '98888' } : { code: '98888' }]),
    hangBalance: () => live.plan('balance', Array(6).fill({ hangMs: 1500 })),
    transfers: 'live_wallet_transfers', where: 'user_id = $1',
    resolve: (t) => liveWallet.resolveTransfer(t),
    openBet: (id, login, tag) => pool.query(`INSERT INTO live_bet_records (bet_id, user_id, login_name, bet_amount, is_settled, raw) VALUES ($1,$2,$3,10,false,'{}')`, [tag, id, login])
  },
  [DBG]: {
    launch: (id, o) => dbGaming.launchGame(DBG, { id }, o),
    deposit: (id, amount, idempotencyKey) => dbgWallet.deposit(DBG, { userId: id, amount, idempotencyKey }),
    sweep: (id) => dbGaming.sweep(DBG, { id }),
    login: async (id) => (await one('SELECT login_name FROM dbg_accounts WHERE user_id = $1', [id])).login_name,
    acct: (login) => dbg.state.accounts.get(login),
    outs: () => dbg.state.calls.filter((c) => c.op === 'withdraw').length,
    failWithdraw: (kind) => dbg.failNext('withdraw', { type: 'http500', apply: kind === 'done' ? (b) => dbg.executeOrder(b.merOrderId, b.username, -Number(b.amount)) : undefined }),
    hangBalance: () => dbg.failNext('balance', { type: 'hang' }),
    transfers: 'dbg_transfers', where: `provider = '${DBG}' AND user_id = $1`,
    resolve: (t) => dbgWallet.resolveTransfer(t),
    openBet: (id, login, tag) => pool.query(`INSERT INTO dbg_bet_records (provider, bet_id, user_id, login_name, bet_amount, is_settled) VALUES ($4,$1,$2,$3,10,false)`, [tag, id, login, DBG])
  }
};
const transfers = async (p, id) => (await pool.query(`SELECT * FROM ${P[p].transfers} WHERE ${P[p].where} ORDER BY id`, [id])).rows;
const total = async (p, id) => {
  const pending = (await transfers(p, id)).filter((t) => ['pending', 'unknown', 'manual_review'].includes(t.status));
  const game = P[p].acct(await P[p].login(id)).balance;
  expect(game).toBeGreaterThanOrEqual(0);
  expect(await main(id)).toBeGreaterThanOrEqual(0);
  return { all: await main(id) + game, unresolved: pending.length };
};
const ledgerMatches = async (id) => {
  const r = await one(`SELECT COALESCE(SUM(amount),0)::float AS s FROM coin_transactions WHERE user_id = $1`, [id]);
  expect(await main(id)).toBeCloseTo(200 + r.s, 2);
};
async function player() {
  const r = await one(`INSERT INTO users (username, phone, password, coins) VALUES ($1,$2,'x',200) RETURNING id`,
    [`gbr_${Date.now()}_${++seq}`, `7${String(Date.now()).slice(-8)}${seq}`]);
  return r.id;
}

beforeAll(async () => {
  const defs = require('../../services/dbGaming/definitions');
  const paths = { ...defs.get(DBG).paths, deposit: '/api/fund/deposit', withdraw: '/api/fund/withdraw', betRecords: '/api/order/pull' };
  dbg = dbgMock({ secret: 'ret-secret', merchantCode: 'MRET', paths, fields: defs.get(DBG).fields });
  const [liveRoot, dbgRoot] = await Promise.all([live.listen(), dbg.listen()]);
  Object.assign(process.env, {
    LIVE_TRANSFER_QUERY_DELAY_MS: '0', LIVE_TRANSFER_NOTFOUND_GRACE_MS: '0', DB_LIVE_MIN_DEPOSIT: '1', DB_LIVE_TIMEOUT_MS: '800',
    DB_LIVE_API_URL: liveRoot, DB_LIVE_DATA_URL: liveRoot, DB_LIVE_MERCHANT_CODE: '272AVA',
    DB_LIVE_SECRET_KEY: AES, DB_LIVE_MD5_KEY: 'ret-md5', DB_LIVE_PREFIX: 'gbr', DB_LIVE_WALLET_MODE: 'transfer',
    DB_ESPORTS_API_URL: dbgRoot, DB_ESPORTS_MERCHANT_CODE: 'MRET', DB_ESPORTS_SECRET_KEY: 'ret-secret',
    DB_ESPORTS_SIGN_MODE: 'md5-sorted-key', DB_ESPORTS_SIGN_CASE: 'upper', DB_ESPORTS_TIMESTAMP_UNIT: 'ms',
    DB_ESPORTS_CURRENCY_CODE: 'BDT', DB_ESPORTS_WALLET_MODE: 'transfer',
    DB_ESPORTS_PATH_DEPOSIT: '/api/fund/deposit', DB_ESPORTS_PATH_WITHDRAW: '/api/fund/withdraw', DB_ESPORTS_PATH_BET_RECORDS: '/api/order/pull',
    DB_ESPORTS_REQUEST_FORMAT: 'json', DB_ESPORTS_CODE_FIELD: 'code', DB_ESPORTS_SUCCESS_CODES: '0,200', DB_ESPORTS_STRICT_FIELDS: 'false',
    DB_ESPORTS_TRANSFER_SUCCESS_STATUSES: 'success', DB_ESPORTS_TRANSFER_FAILED_STATUSES: 'failed,fail', DB_ESPORTS_LANG: 'en',
    DB_ESPORTS_PREFIX: 'gbr', DB_ESPORTS_EXISTS_CODES: '2001', DB_ESPORTS_NOT_FOUND_CODES: '4004',
    DB_ESPORTS_TRANSFER_QUERY_DELAY_MS: '0', DB_ESPORTS_NOT_FOUND_GRACE_MS: '0', DB_ESPORTS_READ_RETRIES: '0', DB_ESPORTS_TIMEOUT_MS: '800'
  });
  require('../../services/liveCasinoService').reloadConfig();
  ({ pool } = require('../../db'));
  ret = require('../../services/gameBalanceReturn');
  liveWallet = require('../../services/liveCasinoWallet');
  dbgWallet = require('../../services/dbGaming/wallet');
  dbLive = require('../../services/dbLiveService');
  dbGaming = require('../../services/dbGaming');
});
beforeEach(() => { setQuiet(0); live.reset(); dbg.reset(); liveWallet._clearLaunchCache(); });
afterAll(async () => { await live.close(); await dbg.close(); });

describe.each([LIVE, DBG])('%s', (p) => {
  const g = P[p];

  test('ব্যালেন্স স্থির না থাকা পর্যন্ত ফেরে না, তারপর একবারই ফেরে', async () => {
    const id = await player();
    await g.launch(id);
    expect(await main(id)).toBe(0);
    setQuiet(3600);
    expect(await ret.onArrival(id, p)).toMatchObject({ state: 'watching', balance: 200 });
    await pool.query('UPDATE game_balance_returns SET last_attempt_at = NULL WHERE user_id = $1', [id]);
    expect(await ret.onArrival(id, p)).toMatchObject({ state: 'watching' });
    expect(g.outs()).toBe(0);
    expect(await main(id)).toBe(0);
    setQuiet(0);
    expect(await ret.onArrival(id, p)).toMatchObject({ state: 'returned', swept: 200 });
    expect(await main(id)).toBe(200);
    expect(g.outs()).toBe(1);
    await ret.onArrival(id, p);
    expect(await ret.onArrival(id, p)).toMatchObject({ state: 'done' });
    expect(await stateRow(id, p)).toBeUndefined();
    await ledgerMatches(id);
  });

  test('রাউন্ড চলছে (ব্যালেন্স বদলাচ্ছে): ঘড়ি আবার শুরু হয়', async () => {
    const id = await player();
    await g.launch(id);
    await ret.onArrival(id, p);
    const a = g.acct(await g.login(id));
    a.balance = 150;
    const r = await ret.onArrival(id, p);
    expect(['watching', 'open_bets']).toContain(r.state);
    expect(g.outs()).toBe(0);
    expect(Number((await stateRow(id, p)).observed_balance)).toBe(150);
  });

  test('জানা খোলা বাজি থাকলে স্বয়ংক্রিয় বা বোতাম — কোনোটাতেই সরে না', async () => {
    const id = await player();
    await g.launch(id);
    await g.openBet(id, await g.login(id), `gbr-${p}-${id}`);
    for (let i = 0; i < 3; i++) expect(await ret.onArrival(id, p)).toMatchObject({ state: 'open_bets', balance: 200 });
    await expect(g.sweep(id)).rejects.toMatchObject({ code: 'OPEN_BETS' });
    expect(g.outs()).toBe(0);
  });

  test('একই ইউজারের অন্য প্রোভাইডারেও ট্রান্সফার ঝুলে থাকলে সরে না', async () => {
    const id = await player();
    await g.launch(id);
    const other = p === LIVE
      ? `INSERT INTO dbg_transfers (provider, transfer_no, user_id, login_name, direction, amount, status) VALUES ('db-esports', $2, $1, 'x', 'out', 5, 'manual_review')`
      : `INSERT INTO live_wallet_transfers (transfer_no, user_id, login_name, direction, amount, status) VALUES ($2, $1, 'x', 'out', 5, 'unknown')`;
    await pool.query(other, [id, `OTH${p.slice(-3)}${id}`.replace(/\W/g, '')]);
    for (let i = 0; i < 3; i++) expect(await ret.onArrival(id, p)).toMatchObject({ state: 'transfer_pending' });
    expect(g.outs()).toBe(0);
  });

  test('২০টা একসাথে পেজ-লোড: একটাই ট্রান্সফার, টাকা ঠিক থাকে', async () => {
    const id = await player();
    await g.launch(id);
    await ret.onArrival(id, p);
    await times(20, () => ret.onArrival(id, p));
    await ret.onArrival(id, p);
    expect((await transfers(p, id)).filter((t) => t.direction === 'out')).toHaveLength(1);
    expect(await total(p, id)).toEqual({ all: 200, unresolved: 0 });
    expect(await main(id)).toBe(200);
    await ledgerMatches(id);
  });

  test('২০টা একসাথে মেশানো (ফেরত, বোতাম, জমা, গেম খোলা): মোট টাকা একই, ঋণাত্মক কিছু নেই', async () => {
    const id = await player();
    await g.launch(id);
    await ret.onArrival(id, p);
    const out = await settled(20, (i) => [
      () => ret.onArrival(id, p), () => g.sweep(id), () => g.deposit(id, 50), () => g.launch(id)][i % 4]());
    for (const r of out.filter((x) => x.status === 'rejected')) {
      expect(['TRANSFER_IN_PROGRESS', 'INSUFFICIENT_FUNDS', 'RATE_LIMITED']).toContain(r.reason.code);
    }
    expect(await total(p, id)).toEqual({ all: 200, unresolved: 0 });
    await ledgerMatches(id);
    expect(await one('SELECT COUNT(*)::int AS n FROM wallet_move_locks WHERE user_id = $1', [id])).toEqual({ n: 0 });
  });

  test('২০টা একসাথে গেম খোলা: মূল ওয়ালেট একবারই যায়', async () => {
    const id = await player();
    const out = await settled(20, () => g.launch(id));
    expect(out.some((r) => r.status === 'fulfilled')).toBe(true);
    expect((await transfers(p, id)).filter((t) => t.direction === 'in' && t.status === 'success')).toHaveLength(1);
    expect(await total(p, id)).toEqual({ all: 200, unresolved: 0 });
  });

  test('একই Idempotency-Key-এ ২০টা জমা: একটাই', async () => {
    const id = await player();
    const out = await settled(20, () => g.deposit(id, 60, `idem-${p}-${id}`));
    expect(out.every((r) => r.status === 'fulfilled' || r.reason.code === 'TRANSFER_IN_PROGRESS')).toBe(true);
    expect((await g.deposit(id, 60, `idem-${p}-${id}`)).duplicate).toBe(true);
    expect(await transfers(p, id)).toHaveLength(1);
    expect(await main(id)).toBe(140);
  });

  test.each([['প্রোভাইডার আসলে পাঠিয়েছে', 'done', 200], ['প্রোভাইডার পাঠায়নি', 'not', 0]])('অনিশ্চিত উত্তর (%s): টাকা দেখা যায়, দ্বিতীয় ফেরত হয় না, পরে মীমাংসা হয়', async (_n, kind, credited) => {
    const id = await player();
    await g.launch(id);
    await ret.onArrival(id, p);
    // অনিশ্চিত উত্তরের পর সঙ্গে সঙ্গে যাচাই যেন না হয়, তাই অপেক্ষার সময় দেওয়া
    process.env.LIVE_TRANSFER_QUERY_DELAY_MS = '60000';
    g.failWithdraw(kind);
    expect(await ret.onArrival(id, p)).toMatchObject({ state: 'transfer_pending' });
    const t = (await transfers(p, id)).pop();
    expect(t).toMatchObject({ direction: 'out', status: 'unknown', local_credited: false });
    expect(await main(id)).toBe(0);
    expect(await ret.onArrival(id, p)).toMatchObject({ state: 'transfer_pending' });
    await expect(g.sweep(id)).rejects.toMatchObject({ code: 'TRANSFER_IN_PROGRESS' });
    expect(g.outs()).toBe(1);
    process.env.LIVE_TRANSFER_QUERY_DELAY_MS = '0';
    await g.resolve(t);
    expect(await main(id)).toBe(credited);
    expect(await total(p, id)).toEqual({ all: 200, unresolved: 0 });
    // না-পাঠানো হলে পরের বার আবার নিজে ফেরে
    await ret.onArrival(id, p); await ret.onArrival(id, p);
    expect(await main(id)).toBe(200);
    await ledgerMatches(id);
  });

  test('প্রোভাইডার চুপ: এরর ছোড়ে না, টাকা গেমেই থাকে, লক খুলে যায়', async () => {
    const id = await player();
    await g.launch(id);
    g.hangBalance();
    expect(await ret.onArrival(id, p)).toMatchObject({ state: 'failed' });
    expect(await total(p, id)).toEqual({ all: 200, unresolved: 0 });
    live.reset();
    await ret.onArrival(id, p);
    expect(await ret.onArrival(id, p)).toMatchObject({ state: 'returned', swept: 200 });
  });

  test('আবার গেম খুললে পুরোনো "ফিরেছে" চিহ্ন মুছে যায়; জব তখন কিছু সরায় না', async () => {
    const id = await player();
    await g.launch(id);
    await ret.onArrival(id, p);
    await g.launch(id);
    expect(await stateRow(id, p)).toMatchObject({ arrived_at: null, observed_at: null });
    expect(await ret.attempt(id, p)).toEqual({ state: 'rate_limited' });
    expect(g.outs()).toBe(0);
  });

  test('পেছনের জব সময় হলে নিজে শেষ করে', async () => {
    const id = await player();
    await g.launch(id);
    await ret.onArrival(id, p);
    for (let i = 0; i < 5 && (await main(id)) === 0; i++) await ret.runDue({ limit: 200 });
    expect(await main(id)).toBe(200);
  });
});

test('স্পোর্টস/ইস্পোর্টস: হিসাব না মিললে (খোলা বাজি) সরে না; বাজি নিষ্পন্ন হলে সরে', async () => {
  const id = await player();
  await P[DBG].launch(id);
  P[DBG].acct(await P[DBG].login(id)).balance = 120; // ৮০ টাকার বাজি ধরা, এখনো নিষ্পন্ন নয়
  for (let i = 0; i < 3; i++) expect(await ret.onArrival(id, DBG)).toMatchObject({ state: 'open_bets', balance: 120 });
  expect(P[DBG].outs()).toBe(0);
  await pool.query(`INSERT INTO dbg_bet_records (provider, bet_id, user_id, bet_amount, net_amount, is_settled) VALUES ($1, $2, $3, 80, -80, true)`, [DBG, `gbr-s-${id}`, id]);
  expect(await ret.onArrival(id, DBG)).toMatchObject({ state: 'returned', swept: 120 });
});

test('রেট-লিমিট: ব্যবধানের ভেতরে দ্বিতীয় চেষ্টা প্রোভাইডারকে ডাকে না', async () => {
  const id = await player();
  await P[LIVE].launch(id);
  setQuiet(120);
  await ret.onArrival(id, LIVE);
  const n = live.calls('balance').length;
  expect((await times(20, () => ret.onArrival(id, LIVE))).every((r) => ['rate_limited', 'busy'].includes(r.state))).toBe(true);
  expect(live.calls('balance').length).toBe(n);
});

test('আটকে থাকা লক মেয়াদ শেষে নেওয়া যায়, তার আগে নয়', async () => {
  const { withMoveLock } = require('../../services/walletMoveLock');
  const id = await player();
  await pool.query(`INSERT INTO wallet_move_locks VALUES ($1, 'dead', NOW() + INTERVAL '1 minute')`, [id]);
  expect(await withMoveLock(id, () => 'ran', { background: true, busy: () => 'busy' })).toBe('busy');
  await pool.query(`UPDATE wallet_move_locks SET expires_at = NOW() - INTERVAL '1 second' WHERE user_id = $1`, [id]);
  expect(await withMoveLock(id, () => 'ran', { background: true, busy: () => 'busy' })).toBe('ran');
});

test('ইউজারের কাজ পেছনের যাচাইয়ের জন্য অপেক্ষা করে, নিজের আরেকটা কাজের জন্য নয়', async () => {
  const { withMoveLock } = require('../../services/walletMoveLock');
  const id = await player();
  const hold = (background) => withMoveLock(id, () => new Promise((r) => setTimeout(r, 400)), { background, busy: () => 'busy' });
  for (const [background, expected] of [[true, 'ran'], [false, 'busy']]) {
    const first = hold(background);
    await new Promise((r) => setTimeout(r, 100));
    expect(await withMoveLock(id, () => 'ran', { busy: () => 'busy' })).toBe(expected);
    await first;
  }
});

test('পেজ প্রোভাইডারের জন্য অপেক্ষা করে না; /arrived সর্বোচ্চ ~২ সেকেন্ডে উত্তর দেয়', async () => {
  const { agent, token } = await helpers.getCsrfAgent('/register');
  const username = helpers.uniqueUsername('gbr');
  await agent.post('/register').set('User-Agent', helpers.REALISTIC_UA).type('form').send({
    username, phone: helpers.uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const id = (await one('UPDATE users SET coins = 200 WHERE username = $1 RETURNING id', [username])).id;
  const csrf = helpers.extractCsrfToken((await agent.get('/profile')).text);
  const post = (url) => agent.post(url).set('x-csrf-token', csrf).set('Accept', 'application/json').send({});
  expect((await post('/api/live-casino/launch')).body.success).toBe(true);
  process.env.DB_LIVE_TIMEOUT_MS = '6000';
  require('../../services/liveCasinoService').reloadConfig();
  live.plan('balance', [{ hangMs: 5000 }]);
  let t0 = Date.now();
  expect((await agent.get('/profile')).status).toBe(200);
  expect(Date.now() - t0).toBeLessThan(2000);
  await new Promise((r) => setTimeout(r, 300));
  live.plan('balance', [{ hangMs: 5000 }]);
  t0 = Date.now();
  const r = await post('/api/live-casino/arrived');
  expect(Date.now() - t0).toBeLessThan(3000);
  expect(r.status).toBe(200);
  expect(['checking', 'busy']).toContain(r.body.state);
  await new Promise((resolve) => setTimeout(resolve, 5500));
  await post('/api/live-casino/sweep');
  expect(await main(id)).toBe(200);
}, 30000);
