// 0.8% referral "deposit fully lost" commission vs DB Live transfer wallet:
// money moved into the live casino is NOT a loss.
const { pool } = require('../../db');
const { createMockProvider } = require('../helpers/liveCasinoMockProvider');
const { makeUser, link, makeDeposit, coins, cleanup } = require('../helpers/referralDeposit');

jest.setTimeout(120000);

const AES_KEY = 'refloss-key-16by';
const MD5_KEY = 'refloss-md5';
const mock = createMockProvider({ aesKey: AES_KEY, md5Key: MD5_KEY, merchantCode: '272AVA' });
let api; let wallet; let engine; let payment; let settings;
const created = [];
const KEYS = ['referral_loss_commission_percent'];
let saved = [];

async function setSetting(key, value) {
  await pool.query(`INSERT INTO site_settings (key, value, updated_at) VALUES ($1, $2, NOW())
    ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()`, [key, value]);
}

beforeAll(async () => {
  const root = await mock.listen();
  Object.assign(process.env, {
    LIVE_TRANSFER_QUERY_DELAY_MS: '0', LIVE_TRANSFER_NOTFOUND_GRACE_MS: '0', LIVE_SYNC_PAGE_DELAY_MS: '0', DB_LIVE_MIN_DEPOSIT: '1',
    DB_LIVE_API_URL: root, DB_LIVE_DATA_URL: root, DB_LIVE_MERCHANT_CODE: '272AVA',
    DB_LIVE_SECRET_KEY: AES_KEY, DB_LIVE_MD5_KEY: MD5_KEY, DB_LIVE_PREFIX: 'rfl', DB_LIVE_WALLET_MODE: 'transfer'
  });
  api = require('../../services/liveCasinoService');
  api.reloadConfig();
  wallet = require('../../services/liveCasinoWallet');
  engine = require('../../services/referralRewards');
  payment = require('../../routes/payment');
  settings = require('../../services/settings');
  saved = (await pool.query('SELECT key, value FROM site_settings WHERE key = ANY($1)', [KEYS])).rows;
  await setSetting('referral_loss_commission_percent', '0.8');
  await settings.invalidateSettingsCache();
});

afterAll(async () => {
  await pool.query('DELETE FROM site_settings WHERE key = ANY($1)', [KEYS]);
  for (const r of saved) await setSetting(r.key, r.value);
  await settings.invalidateSettingsCache();
  for (const id of created) {
    await pool.query('DELETE FROM live_wallet_transfers WHERE user_id = $1', [id]).catch(() => {});
    await pool.query('DELETE FROM live_casino_accounts WHERE user_id = $1', [id]).catch(() => {});
  }
  await cleanup(created);
  await mock.close();
});

async function setup(amount) {
  const referrer = await makeUser('lr'); const referred = await makeUser('ld');
  created.push(referrer, referred);
  await link(referrer, referred);
  const dep = await makeDeposit(referred, amount);
  expect((await payment.approvePaymentRequestById(dep)).success).toBe(true);
  return { referrer, referred };
}
// make the 10-minute "quiet" window pass
const age = (uid) => pool.query(`UPDATE coin_transactions SET created_at = NOW() - INTERVAL '1 hour' WHERE user_id = $1`, [uid]);
const cycle = async (uid) => (await pool.query(`SELECT status, commission FROM referral_deposit_cycles WHERE referred_user_id = $1`, [uid])).rows[0];

test('B moves 500 into DB Live (main = 0): no commission while the money is in the live wallet', async () => {
  const { referrer, referred } = await setup(500);
  const before = await coins(referrer);
  const { transfer } = await wallet.depositToLive({ userId: referred, amount: 500 });
  expect(transfer.status).toBe('success');
  expect(await coins(referred)).toBe(0);
  await age(referred);

  const r = await engine.settleLossCycles();
  expect(r.tally.live_casino_balance).toBeGreaterThanOrEqual(1);
  expect(await coins(referrer)).toBe(before);
  expect((await cycle(referred)).status).toBe('open');

  // B loses everything at the live table → now the deposit is fully lost → A gets 0.8% of 500 = 4
  const acc = await wallet.getAccount(referred);
  mock.state.accounts.get(acc.login_name).balance = 0;
  await engine.settleLossCycles();
  expect(await coins(referrer)).toBe(before + 4);
  expect(await cycle(referred)).toMatchObject({ status: 'lost_paid' });
});

test('B wins at DB Live and sweeps back: no commission', async () => {
  const { referrer, referred } = await setup(500);
  const before = await coins(referrer);
  await wallet.depositToLive({ userId: referred, amount: 500 });
  const acc = await wallet.getAccount(referred);
  mock.state.accounts.get(acc.login_name).balance = 900;
  await wallet.exitAndWithdrawAll(referred);
  await age(referred);
  await engine.settleLossCycles();
  expect(await coins(referred)).toBe(900);
  expect(await coins(referrer)).toBe(before);
  expect((await cycle(referred)).status).toBe('open');
});

test('transfer still unresolved (98888) → not a loss, even with main balance 0', async () => {
  const { referrer, referred } = await setup(300);
  const before = await coins(referrer);
  await wallet.ensureAccount(referred);
  mock.plan('deposit', [{ code: '98888', }]);
  mock.plan('transfer', [{ code: '96666' }]);
  const { transfer } = await wallet.depositToLive({ userId: referred, amount: 300 });
  expect(transfer.status).toBe('unknown');
  await age(referred);
  const acc = await wallet.getAccount(referred);
  mock.state.accounts.get(acc.login_name).balance = 0;
  await engine.settleLossCycles();
  expect(await coins(referrer)).toBe(before);
});

test('provider unreachable → commission waits (fail-closed)', async () => {
  const { referrer, referred } = await setup(200);
  const before = await coins(referrer);
  await wallet.depositToLive({ userId: referred, amount: 200 });
  const acc = await wallet.getAccount(referred);
  mock.state.accounts.get(acc.login_name).balance = 0;
  await age(referred);
  mock.plan('balance', [{ code: '96666' }]);
  const r = await engine.settleLossCycles();
  expect(r.tally.live_casino_balance).toBeGreaterThanOrEqual(1);
  expect(await coins(referrer)).toBe(before);
});

test('DB Live bets never pay per-bet referral commission', async () => {
  const src = require('fs').readFileSync(require('path').join(__dirname, '../../services/queueHandlers.js'), 'utf8');
  // কমিশন কল এখন once()-এ মোড়ানো (প্রতিটি ধাপ ঠিক একবার) — 'live' গার্ডটা আগের মতোই থাকতে হবে।
  expect(src).toMatch(/if \(provider !== 'live'\) await (?:once\(ref, 'commission', \(\) => )?distributeCommission/);
});
