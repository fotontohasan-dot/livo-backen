// ==================== ব্যালেন্স শেষ → টার্নওভার শেষ — আসল Postgres ====================
// services/turnoverLowBalanceReset.js: ব্যালেন্স < turnover_reset_balance (১০), কোথাও খোলা বাজি নেই,
// turnover_reset_quiet_minutes (৫) ধরে কোনো খেলা নেই → সব active টার্নওভার forfeited (low_balance)।
const { pool } = require('../../db');
const settings = require('../../services/settings');
const { createDepositTurnover, canWithdraw } = require('../../services/turnover');
const { resetLowBalanceTurnovers, resetUser, loadResetConfig } = require('../../services/turnoverLowBalanceReset');
const { makeUser, cleanup, uniq } = require('../helpers/referralDeposit');

jest.setTimeout(120000);

const KEYS = ['turnover_reset_balance', 'turnover_reset_quiet_minutes'];
let saved = [];
const created = [];
async function setSetting(key, value) {
  await pool.query(
    `INSERT INTO site_settings (key, value, updated_at) VALUES ($1, $2, NOW())
     ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()`, [key, value]);
}
beforeAll(async () => {
  saved = (await pool.query('SELECT key, value FROM site_settings WHERE key = ANY($1)', [KEYS])).rows;
  await setSetting('turnover_reset_balance', '10');
  await setSetting('turnover_reset_quiet_minutes', '5');
  await settings.invalidateSettingsCache();
});
afterAll(async () => {
  await pool.query('DELETE FROM site_settings WHERE key = ANY($1)', [KEYS]);
  for (const r of saved) await setSetting(r.key, r.value);
  await settings.invalidateSettingsCache();
  await cleanup(created);
});

const noWallet = { liveCasinoHold: async () => ({ held: false }) };

/** ৫০,০০০ ডিপোজিট + ৫,০০০ বোনাস টার্নওভার, তারপর ব্যালেন্স `coins`, শেষ খেলা `agoMin` মিনিট আগে */
async function playerWithTurnover({ coins = 3, agoMin = 10 } = {}) {
  const id = await makeUser('tlr', { coins });
  created.push(id);
  const c = await pool.connect();
  try {
    await c.query('BEGIN');
    await createDepositTurnover(c, { userId: id, depositAmount: 50000, bonusAmount: 5000 });
    await c.query('COMMIT');
  } finally { c.release(); }
  await pool.query(
    `INSERT INTO coin_transactions (user_id, amount, type, description, created_at)
     VALUES ($1, -100, 'casino_bet', 'test', NOW() - make_interval(mins => $2))`, [id, agoMin]);
  await pool.query(`UPDATE deposit_turnovers SET created_at = NOW() - make_interval(mins => $2) WHERE user_id = $1`, [id, agoMin]);
  return id;
}
const active = async (id) => Number((await pool.query(
  `SELECT COUNT(*) FROM deposit_turnovers WHERE user_id = $1 AND status = 'active'`, [id])).rows[0].count);
const reasonOf = async (id) => (await pool.query(
  `SELECT status, reset_reason FROM deposit_turnovers WHERE user_id = $1 ORDER BY id`, [id])).rows;

describe('ব্যালেন্স ১০ টাকার নিচে → টার্নওভার বাতিল', () => {
  test('সেটিংসের ডিফল্ট: ১০ টাকা, ৫ মিনিট', async () => {
    expect(await loadResetConfig()).toEqual({ balance: 10, quietMinutes: 5 });
  });

  test('ব্যালেন্স ৩ টাকা, খোলা বাজি নেই, ১০ মিনিট নিষ্ক্রিয় → টার্নওভার ০, ব্যালেন্স অপরিবর্তিত, উইথড্র লক খোলা', async () => {
    const id = await playerWithTurnover({ coins: 3, agoMin: 10 });
    expect((await canWithdraw(id)).allowed).toBe(false);
    const out = await resetUser(id, await loadResetConfig(), noWallet);
    expect(out).toEqual({ outcome: 'reset', entries: 1 });
    expect(await active(id)).toBe(0);
    expect(await reasonOf(id)).toEqual([{ status: 'forfeited', reset_reason: 'low_balance' }]);
    expect(Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins)).toBe(3);
    expect((await canWithdraw(id)).allowed).toBe(true);
    const log = (await pool.query(
      `SELECT details FROM activity_logs WHERE user_id = $1 AND action_type = 'turnover_low_balance_reset'`, [id])).rows;
    expect(log).toHaveLength(1);
    expect(JSON.parse(log[0].details)).toMatchObject({ threshold: 10, balance: 3, remaining: 125000 });
  });

  test('ব্যালেন্স ১০ বা বেশি → থাকে', async () => {
    const id = await playerWithTurnover({ coins: 10 });
    await resetLowBalanceTurnovers({ deps: noWallet });
    expect(await active(id)).toBe(1);
  });

  test('শেষ খেলা ২ মিনিট আগে → এখনো থাকে (৫ মিনিট অপেক্ষা)', async () => {
    const id = await playerWithTurnover({ agoMin: 2 });
    expect((await resetUser(id, await loadResetConfig(), noWallet)).outcome).toBe('recent_activity');
    expect(await active(id)).toBe(1);
  });

  test('স্পোর্টসে খোলা (pending) বাজি → থাকে; বাজি শেষ হলে বাতিল', async () => {
    const id = await playerWithTurnover();
    const bet = (await pool.query(
      `INSERT INTO bets (user_id, stake, status, created_at) VALUES ($1, 500, 'pending', NOW() - INTERVAL '1 hour') RETURNING id`, [id])).rows[0].id;
    expect((await resetUser(id, await loadResetConfig(), noWallet)).outcome).toBe('pending_bets');
    expect(await active(id)).toBe(1);
    await pool.query(`UPDATE bets SET status = 'lost' WHERE id = $1`, [bet]);
    expect((await resetUser(id, await loadResetConfig(), noWallet)).outcome).toBe('reset');
    expect(await active(id)).toBe(0);
  });

  test('খোলা অ্যাকুমুলেটর → থাকে', async () => {
    const id = await playerWithTurnover();
    await pool.query(
      `INSERT INTO accumulators (user_id, stake, total_odd, potential_win, status, created_at)
       VALUES ($1, 100, 3, 300, 'pending', NOW() - INTERVAL '1 hour')`, [id]);
    expect((await resetUser(id, await loadResetConfig(), noWallet)).outcome).toBe('pending_accas');
  });

  test('Panda স্পোর্টস টিকিট কাটা হয়েছে, ফল আসেনি → থাকে; জমা এলে টিকিট বন্ধ', async () => {
    const id = await playerWithTurnover();
    const ticket = `T${uniq()}`;
    await pool.query(
      `INSERT INTO provider_transactions (provider, provider_tx_id, round_id, user_id, type, amount, balance_before, balance_after, status, created_at)
       VALUES ('panda_sports', $1, $2, $3, 'debit', 200, 203, 3, 'completed', NOW() - INTERVAL '1 hour')`, [`d${uniq()}`, ticket, id]);
    expect((await resetUser(id, await loadResetConfig(), noWallet)).outcome).toBe('open_sports_tickets');
    await pool.query(
      `INSERT INTO provider_transactions (provider, provider_tx_id, round_id, user_id, type, amount, balance_before, balance_after, status, created_at)
       VALUES ('panda_sports', $1, $2, $3, 'credit', 0, 3, 3, 'completed', NOW() - INTERVAL '30 minutes')`, [`c${uniq()}`, ticket, id]);
    expect((await resetUser(id, await loadResetConfig(), noWallet)).outcome).toBe('reset');
  });

  test('লাইভ ক্যাসিনো ওয়ালেটে টাকা → থাকে (fail-closed)', async () => {
    const id = await playerWithTurnover();
    const out = await resetUser(id, await loadResetConfig(), { liveCasinoHold: async () => ({ held: true }) });
    expect(out.outcome).toBe('live_casino_wallet');
    expect(await active(id)).toBe(1);
  });

  test('ক্যাসিনো ওয়ালেট ট্রান্সফার চলছে → থাকে', async () => {
    const id = await playerWithTurnover();
    await pool.query(
      `INSERT INTO dbg_transfers (provider, transfer_no, user_id, login_name, direction, amount, status)
       VALUES ('db-slots', $1, $2, 'x', 'in', 100, 'unknown')`, [`TN${uniq()}`.slice(0, 50), id]);
    expect((await resetUser(id, await loadResetConfig(), noWallet)).outcome).toBe('dbg_in_flight');
  });

  test('turnover_reset_balance = 0 → ফিচার বন্ধ', async () => {
    const id = await playerWithTurnover();
    await setSetting('turnover_reset_balance', '0');
    await settings.invalidateSettingsCache();
    try {
      expect((await resetLowBalanceTurnovers({ deps: noWallet })).disabled).toBe(true);
      expect(await active(id)).toBe(1);
    } finally {
      await setSetting('turnover_reset_balance', '10');
      await settings.invalidateSettingsCache();
    }
  });

  test('শিডিউলার রান: শর্ত মেলা ইউজারকেই শুধু রিসেট করে', async () => {
    const broke = await playerWithTurnover({ coins: 0 });
    const rich = await playerWithTurnover({ coins: 5000 });
    const r = await resetLowBalanceTurnovers({ deps: noWallet });
    expect(r.reset).toBeGreaterThanOrEqual(1);
    expect(await active(broke)).toBe(0);
    expect(await active(rich)).toBe(1);
  });
});
