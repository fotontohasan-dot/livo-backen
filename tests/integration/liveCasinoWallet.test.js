// Live Casino transfer-wallet flows against a real Postgres and a fake provider
// that genuinely decrypts/verifies the request envelope.
const { createMockProvider } = require('../helpers/liveCasinoMockProvider');

const AES_KEY = 'abcdefghijklmnop';      // 16 bytes → AES-128-ECB
const MD5_KEY = 'md5secret-test';
const MERCHANT = 'MTEST';

const mock = createMockProvider({ aesKey: AES_KEY, md5Key: MD5_KEY, merchantCode: MERCHANT });
let api; let wallet; let worker; let pool;
const created = [];

async function makeUser(coins = 1000) {
  const r = await pool.query(
    `INSERT INTO users (username, phone, password, coins) VALUES ($1, $2, 'x', $3) RETURNING id`,
    ['lc_' + Date.now() + '_' + Math.random().toString(36).slice(2, 7), '7' + String(Date.now()).slice(-9) + Math.floor(Math.random() * 9), coins]
  );
  created.push(r.rows[0].id);
  return r.rows[0].id;
}
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins);
const ledgerSum = async (id) => Number((await pool.query(
  `SELECT COALESCE(SUM(amount),0) s FROM coin_transactions WHERE user_id = $1 AND type LIKE 'live_casino_%'`, [id])).rows[0].s);
const transfer = async (no) => (await pool.query('SELECT * FROM live_wallet_transfers WHERE transfer_no = $1', [no])).rows[0];

beforeAll(async () => {
  const root = await mock.listen();
  Object.assign(process.env, {
    LIVE_API_ROOT: root + '/api/merchant/',   // legacy style value must also work
    DB_LIVE_DATA_URL: root,
    LIVE_MERCHANT_CODE: MERCHANT, LIVE_AES_KEY: AES_KEY, LIVE_MD5_KEY: MD5_KEY,
    LIVE_MERCHANT_PREFIX: 'tst', LIVE_DEFAULT_ODD_TYPE: '4331',
    LIVE_RATE_LIMIT_BASE_MS: '5', LIVE_TRANSFER_NOTFOUND_GRACE_MS: '0',
    // production waits 30 s before the §4.6 order query; tests verify immediately
    LIVE_TRANSFER_QUERY_DELAY_MS: '0', LIVE_SYNC_PAGE_DELAY_MS: '0', DB_LIVE_MIN_DEPOSIT: '1'
  });
  api = require('../../services/liveCasinoService');
  api.reloadConfig();
  wallet = require('../../services/liveCasinoWallet');
  worker = require('../../workers/dbLiveBetSync');
  ({ pool } = require('../../db'));
});

afterEach(() => mock.reset());

afterAll(async () => {
  for (const id of created) {
    await pool.query('DELETE FROM live_bet_records WHERE user_id = $1', [id]).catch(() => {});
    await pool.query('DELETE FROM live_wallet_transfers WHERE user_id = $1', [id]).catch(() => {});
    await pool.query('DELETE FROM live_casino_accounts WHERE user_id = $1', [id]).catch(() => {});
    await pool.query('DELETE FROM coin_transactions WHERE user_id = $1', [id]).catch(() => {});
    await pool.query('DELETE FROM users WHERE id = $1', [id]).catch(() => {});
  }
  await mock.close();
});

describe('Scenario 1 — account + deposit + launch', () => {
  test('creates account once, debits main wallet, credits live wallet, returns game URL', async () => {
    const u = await makeUser(1000);
    const out = await wallet.launchGame({ userId: u, depositAmount: 250, deviceType: 1 });
    expect(out.url).toMatch(/^https:\/\/game\.example\/play\?u=tst/);
    expect(out.transfer.status).toBe('success');
    expect(await coins(u)).toBe(750);
    expect(await ledgerSum(u)).toBe(-250);
    const acc = await wallet.getAccount(u);
    expect(acc.login_name).toMatch(/^tst\d{5,}$/);
    expect(acc.login_password_enc).not.toMatch(/^[A-Za-z0-9]{16}$/); // stored encrypted
    expect(mock.state.accounts.get(acc.login_name).balance).toBe(250);
    // second launch: no second create
    await wallet.launchGame({ userId: u, deviceType: 1 });
    expect(mock.calls('create')).toHaveLength(1);
  });

  test('provider rejects (30001) → local debit refunded, transfer = refunded', async () => {
    const u = await makeUser(500);
    await wallet.ensureAccount(u);
    mock.plan('deposit', [{ code: '30002' }]);
    await expect(wallet.depositToLive({ userId: u, amount: 100 })).rejects.toMatchObject({ code: '30002' });
    expect(await coins(u)).toBe(500);
    expect(await ledgerSum(u)).toBe(0);
    const t = (await pool.query('SELECT * FROM live_wallet_transfers WHERE user_id = $1', [u])).rows[0];
    expect(t.status).toBe('refunded');
  });

  test('98888 after the provider EXECUTED → no refund; /transfer/v1 confirms success', async () => {
    const u = await makeUser(500);
    await wallet.ensureAccount(u);
    mock.plan('deposit', [{ executeThenCode: '98888' }]);
    const { transfer: t } = await wallet.depositToLive({ userId: u, amount: 120 });
    expect(t.status).toBe('success');
    expect(t.resolved_by).toBe('transfer_query');
    expect(await coins(u)).toBe(380);
    expect(mock.calls('transfer')).toHaveLength(1);
  });

  test('98888 when the provider did NOT execute → refunded only after order query says not found', async () => {
    const u = await makeUser(500);
    await wallet.ensureAccount(u);
    mock.plan('deposit', [{ code: '98888' }]);
    const err = await wallet.depositToLive({ userId: u, amount: 70 }).catch((e) => e);
    expect(err.code).toBe('98888');
    expect(err.transfer.status).toBe('refunded');
    expect(mock.calls('transfer')).toHaveLength(1);   // refund only after the §4.6 order query
    expect(await coins(u)).toBe(500);
    expect(await ledgerSum(u)).toBe(0);
  });

  test('timeout + order query also failing → stays unknown (money held), worker resolves later exactly once', async () => {
    const u = await makeUser(500);
    await wallet.ensureAccount(u);
    process.env.LIVE_API_TIMEOUT_MS = '150'; api.reloadConfig();
    mock.plan('deposit', [{ hangMs: 400 }]);          // executes, answers too late
    mock.plan('transfer', [{ code: '96666' }]);       // immediate verification is inconclusive
    const { transfer: t } = await wallet.depositToLive({ userId: u, amount: 90 });
    process.env.LIVE_API_TIMEOUT_MS = '30000'; api.reloadConfig();
    expect(t.status).toBe('unknown');
    expect(await coins(u)).toBe(410);               // NOT refunded

    await pool.query(`UPDATE live_wallet_transfers SET next_check_at = NOW() - INTERVAL '1 second' WHERE id = $1`, [t.id]);
    await new Promise((r) => setTimeout(r, 300));    // let the late provider execution land
    // two resolvers racing (worker + admin recheck) must settle it once
    await Promise.all([worker.resolvePendingTransfers(), wallet.resolveTransfer(t.id, { by: 'admin:1' })]);
    const after = await transfer(t.transfer_no);
    expect(after.status).toBe('success');
    expect(await coins(u)).toBe(410);
    expect(await ledgerSum(u)).toBe(-90);
  });

  test('§4.6: no order query before 30 s — unknown transfers wait for the worker', async () => {
    const u = await makeUser(500);
    await wallet.ensureAccount(u);
    process.env.LIVE_TRANSFER_QUERY_DELAY_MS = '30000';
    try {
      mock.plan('deposit', [{ executeThenCode: '98888' }]);
      const { transfer: t } = await wallet.depositToLive({ userId: u, amount: 40 });
      expect(t.status).toBe('unknown');
      expect(mock.calls('transfer')).toHaveLength(0);
      expect(new Date(t.next_check_at).getTime() - new Date(t.created_at).getTime()).toBeGreaterThanOrEqual(30000);
      await worker.resolvePendingTransfers();                  // too early: still nothing queried
      expect(mock.calls('transfer')).toHaveLength(0);
      await pool.query(`UPDATE live_wallet_transfers SET created_at = NOW() - INTERVAL '40 seconds', next_check_at = NOW() WHERE id = $1`, [t.id]);
      await worker.resolvePendingTransfers();
      expect((await transfer(t.transfer_no)).status).toBe('success');
      expect(await coins(u)).toBe(460);
    } finally { process.env.LIVE_TRANSFER_QUERY_DELAY_MS = '0'; }
  });

  test('§4.6 transferStatus 2 (processing) keeps the transfer unknown; 1 (failed) refunds', async () => {
    const u = await makeUser(300);
    await wallet.ensureAccount(u);
    mock.plan('deposit', [{ executeThenCode: '96666' }]);
    mock.plan('transfer', [{ data: { tradeNo: 'x', transferStatus: 2 } }]);
    const { transfer: t } = await wallet.depositToLive({ userId: u, amount: 30 });
    expect(t.status).toBe('unknown');
    mock.state.transfers.get(t.transfer_no).transferStatus = 1;
    await pool.query(`UPDATE live_wallet_transfers SET next_check_at = NOW() WHERE id = $1`, [t.id]);
    await worker.resolvePendingTransfers();
    expect((await transfer(t.transfer_no)).status).toBe('refunded');
    expect(await coins(u)).toBe(300);
  });

  test('deposit refused with 97779 (maintenance) is refunded at once — the order query is closed too', async () => {
    const u = await makeUser(100);
    await wallet.ensureAccount(u);
    mock.plan('deposit', [{ code: '97779' }]);
    const err = await wallet.depositToLive({ userId: u, amount: 50 }).catch((e) => e);
    expect(err.code).toBe('97779');
    expect(err.transfer.status).toBe('refunded');
    expect(mock.calls('transfer')).toHaveLength(0);
    expect(await coins(u)).toBe(100);
  });

  test('§4.4 minimum deposit per currency (BDT 16)', async () => {
    const u = await makeUser(100);
    delete process.env.DB_LIVE_MIN_DEPOSIT;
    try {
      await expect(wallet.depositToLive({ userId: u, amount: 10 })).rejects.toMatchObject({ code: 'AMOUNT_TOO_SMALL' });
    } finally { process.env.DB_LIVE_MIN_DEPOSIT = '1'; }
  });

  test('insufficient main balance is refused before any provider call', async () => {
    const u = await makeUser(10);
    await wallet.ensureAccount(u);
    await expect(wallet.depositToLive({ userId: u, amount: 50 })).rejects.toMatchObject({ code: 'INSUFFICIENT_FUNDS' });
    expect(mock.calls('deposit')).toHaveLength(0);
  });

  test('Idempotency-Key replay returns the same transfer and moves money once', async () => {
    const u = await makeUser(300);
    const a = await wallet.depositToLive({ userId: u, amount: 50, idempotencyKey: 'click-12345678' });
    const b = await wallet.depositToLive({ userId: u, amount: 50, idempotencyKey: 'click-12345678' });
    expect(b.duplicate).toBe(true);
    expect(b.transfer.transfer_no).toBe(a.transfer.transfer_no);
    expect(await coins(u)).toBe(250);
  });

  test('concurrent deposits: one in-flight transfer per user (DB enforced)', async () => {
    const u = await makeUser(1000);
    await wallet.ensureAccount(u);
    mock.plan('deposit', [{ hangMs: 200 }]);
    const results = await Promise.allSettled([
      wallet.depositToLive({ userId: u, amount: 10 }),
      new Promise((r) => setTimeout(r, 50)).then(() => wallet.depositToLive({ userId: u, amount: 10 }))
    ]);
    expect(results.filter((r) => r.status === 'fulfilled')).toHaveLength(1);
    expect(results.find((r) => r.status === 'rejected').reason.code).toBe('TRANSFER_IN_PROGRESS');
    expect(await coins(u)).toBe(990);
  });

  test('rate-limit codes are retried with backoff and then succeed', async () => {
    const u = await makeUser(200);
    await wallet.ensureAccount(u);
    mock.plan('deposit', [{ code: '40445' }, { code: '94444' }]);
    const { transfer: t } = await wallet.depositToLive({ userId: u, amount: 20 });
    expect(t.status).toBe('success');
    expect(mock.calls('deposit')).toHaveLength(3);
    // all three attempts used the SAME transferNo
    expect(new Set(mock.calls('deposit').map((c) => c.params.transferNo)).size).toBe(1);
  });

  test('20009 wrong password on launch → password reset and retried', async () => {
    const u = await makeUser(0);
    const { account } = await wallet.ensureAccount(u);
    mock.state.accounts.get(account.login_name).password = 'driftedPassword1';
    const out = await wallet.launchGame({ userId: u, deviceType: 2 });
    expect(out.url).toBeTruthy();
    expect(mock.calls('resetLoginPwd')).toHaveLength(1);
  });
});

describe('Scenario 3 — withdraw', () => {
  test('withdraw all: queries balance, credits main wallet after provider confirms', async () => {
    const u = await makeUser(400);
    await wallet.depositToLive({ userId: u, amount: 300 });
    const acc = await wallet.getAccount(u);
    mock.state.accounts.get(acc.login_name).balance = 345.67; // player won
    const out = await wallet.exitAndWithdrawAll(u);
    expect(out.transfer.status).toBe('success');
    expect(Number(out.transfer.amount)).toBe(345.67);
    expect(await coins(u)).toBe(445.67);
    expect(await ledgerSum(u)).toBeCloseTo(45.67, 2);
  });

  test('withdraw 98888 → NOT credited until /transfer/v1 confirms; credited once', async () => {
    const u = await makeUser(100);
    await wallet.depositToLive({ userId: u, amount: 100 });
    mock.plan('withdraw', [{ executeThenCode: '98888' }]);
    mock.plan('transfer', [{ code: '95555' }]);
    const out = await wallet.withdrawFromLive({ userId: u, amount: 60 });
    expect(out.transfer.status).toBe('unknown');
    expect(await coins(u)).toBe(0);
    await pool.query(`UPDATE live_wallet_transfers SET next_check_at = NOW() WHERE id = $1`, [out.transfer.id]);
    await worker.resolvePendingTransfers();
    await worker.resolvePendingTransfers();
    expect((await transfer(out.transfer.transfer_no)).status).toBe('success');
    expect(await coins(u)).toBe(60);
  });

  test('withdraw rejected (30001) → failed, nothing credited', async () => {
    const u = await makeUser(100);
    await wallet.depositToLive({ userId: u, amount: 50 });
    mock.plan('withdraw', [{ code: '30001' }]);
    await expect(wallet.withdrawFromLive({ userId: u, amount: 50 })).rejects.toMatchObject({ code: '30001' });
    expect(await coins(u)).toBe(50);
  });

  test('stale pending (process crashed mid-call) is verified, never assumed', async () => {
    const u = await makeUser(100);
    const { account } = await wallet.ensureAccount(u);
    const no = wallet.newTransferNo('out');
    await pool.query(
      `INSERT INTO live_wallet_transfers (transfer_no, user_id, login_name, direction, amount, status, updated_at, created_at)
       VALUES ($1, $2, $3, 'out', 25, 'pending', NOW() - INTERVAL '10 minutes', NOW() - INTERVAL '10 minutes')`,
      [no, u, account.login_name]
    );
    mock.state.transfers.set(no, { loginName: account.login_name, amount: 25, direction: 'withdraw', transferStatus: 0 });
    await worker.resolvePendingTransfers();
    expect((await transfer(no)).status).toBe('success');
    expect(await coins(u)).toBe(125);
  });
});

describe('Scenario 2 — fast start', () => {
  test('fastGame with amount: debit-first, same transferNo verifiable', async () => {
    const u = await makeUser(300);
    const out = await wallet.fastLaunch({ userId: u, amount: 100, deviceType: 1 });
    expect(out.url).toMatch(/fast/);
    expect(out.transfer.status).toBe('success');
    expect(await coins(u)).toBe(200);
    const call = mock.calls('fastGame')[0];
    expect(call.params.transferNo).toBe(out.transfer.transferNo);
  });
});

describe('Scenario 2 — fast start edge cases', () => {
  test('fastGame 200 without data.deposit:"success" is NOT trusted — transfer verified via §4.6', async () => {
    const u = await makeUser(200);
    const { account } = await wallet.ensureAccount(u);
    mock.plan('fastGame', [{ data: { url: 'https://game.example/fast-nodeposit' } }]);
    const out = await wallet.fastLaunch({ userId: u, amount: 50, deviceType: 1 });
    expect(out.url).toBe('https://game.example/fast-nodeposit');
    expect(['refunded', 'unknown']).toContain(out.transfer.status); // order not found → refunded
    expect(mock.state.accounts.get(account.login_name).balance).toBe(0);
    expect(await coins(u)).toBe(200);
  });
});

describe('Scenario 4 — balances', () => {
  test('main + live + pending', async () => {
    const u = await makeUser(500);
    await wallet.depositToLive({ userId: u, amount: 123.45 });
    const b = await wallet.getBalances(u);
    expect(b).toMatchObject({ main: 376.55, live: 123.45, liveAccount: true, pendingIn: 0 });
  });
});

describe('Scenario 5 — bet sync', () => {
  test('pages through records, decodes cards, applies effects once', async () => {
    const u = await makeUser(100);
    const { account } = await wallet.ensureAccount(u);
    const base = { loginName: account.login_name, betStatus: 1, createdAt: '2026-12-04 10:00:00', netAt: '2026-12-04 10:01:00' };
    mock.state.betRecords = [
      { ...base, id: `B${u}1`, gameTypeName: '龙虎', cardInfo: '10;12', betAmount: 100, validBetAmount: 100, netAmount: 95, payAmount: 195 },
      { ...base, id: `B${u}2`, gameTypeName: 'Roulette', cardInfo: '11', betAmount: 50, validBetAmount: 50, netAmount: -50, payAmount: 0 },
      { ...base, id: `B${u}3`, gameTypeName: '骰宝', cardInfo: '1:1:1', betAmount: 10, validBetAmount: 10, netAmount: -10, payAmount: 0 }
    ];
    const stats = await worker.syncBetRecords();
    expect(stats.pages).toBe(2);
    expect(stats.inserted).toBe(3);
    // headers required by the data interfaces
    expect(mock.calls('betHistoryRecord')[0].headers.merchantcode).toBe(MERCHANT);
    expect(mock.calls('betHistoryRecord')[0].headers.pageindex).toBe('1');
    expect(mock.calls('betHistoryRecord')[0].url).toBe('/data/merchant/betHistoryRecord/v1'); // docs §5.2
    // window ends >= 40 s before now (data has a 30 s delay, §5.2)
    const endTime = mock.calls('betHistoryRecord')[0].params.endTime;
    expect(Date.now() - api.parseProviderDateTime(endTime).getTime()).toBeGreaterThanOrEqual(39000);

    const rows = (await pool.query('SELECT * FROM live_bet_records WHERE user_id = $1 ORDER BY bet_id', [u])).rows;
    expect(rows[0].game_kind).toBe('dragon_tiger');
    expect(rows[0].parsed_result.winner).toBe('tiger');
    expect(rows[1].parsed_result.color).toBe('black');
    expect(rows[2].parsed_result.triple).toBe(true);

    const fx1 = await worker.applyBetEffects();
    const fx2 = await worker.applyBetEffects();
    expect(fx1.applied).toBeGreaterThanOrEqual(3);
    expect(fx2.applied).toBe(0);
    const jobs = await pool.query(
      `SELECT payload FROM job_queue WHERE type = 'provider_wallet_effects' AND payload->>'userId' = $1`, [String(u)]
    );
    expect(jobs.rows.filter((j) => j.payload.kind === 'bet')).toHaveLength(3);

    // re-sync of the same window does not duplicate
    await pool.query(`UPDATE live_sync_state SET cursor_time = NOW() - INTERVAL '5 minutes' WHERE key = 'bet_record'`);
    const again = await worker.syncBetRecords();
    expect(again.inserted).toBe(0);
  });
});

describe('prefix change (new sub-merchant, code 10000)', () => {
  test('a login name without the prefix that was never created is re-keyed and created', async () => {
    const u = await makeUser(0);
    await pool.query(
      `INSERT INTO live_casino_accounts (user_id, login_name, login_password_enc, odd_type) VALUES ($1, $2, 'Abcdef123456', '4331')`,
      [u, String(u).padStart(8, '0')]
    );
    const { account } = await wallet.ensureAccount(u);
    expect(account.login_name).toBe(wallet.loginNameFor(u, 'tst'));
    expect(account.provider_created).toBe(true);
  });

  test('transfer mode: an account created at the provider is left alone (money may be there)', async () => {
    const u = await makeUser(0);
    const old = String(u).padStart(8, '0');
    const r = await pool.query(
      `INSERT INTO live_casino_accounts (user_id, login_name, login_password_enc, odd_type, provider_created)
       VALUES ($1, $2, 'x', '4331', true) RETURNING *`, [u, old]
    );
    const out = await wallet.alignLoginName(r.rows[0]);
    expect(out.login_name).toBe(old);
  });
});
