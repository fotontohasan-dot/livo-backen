// services/gameBalanceReturn.js
// ট্রান্সফার-ওয়ালেট গেম থেকে মূল ওয়ালেটে টাকা স্বয়ংক্রিয়ভাবে ফেরানো (DB Live, Panda, eSports)।
//
// পেজ খোলা মানে শুধু "ইউজার সাইটে ফিরেছে" চিহ্ন; টাকা সরে তখনই যখন সব শর্ত মেলে:
//   ১. ইউজারের কোনো ট্রান্সফার অমীমাংসিত নয় (দুই টেবিলেই),
//   ২. কোনো খোলা বাজি জানা নেই; স্পোর্টস/ইস্পোর্টসে হিসাবও মেলে (জমা − ফেরত + নিষ্পন্ন বাজির ফল = এখনকার ব্যালেন্স),
//   ৩. গেমের ব্যালেন্স AUTO_RETURN_QUIET_SECONDS (ডিফল্ট ১২০) ধরে একটুও বদলায়নি, অর্থাৎ রাউন্ড চলছে না।
// না মিললে টাকা গেমেই থাকে, ইউজার পরিমাণ ও "এখনই আনুন" বোতাম দেখে, আর scheduler-এর
// game_balance_return জব পরে আবার দেখে। কোনো পেজ এর জন্য অপেক্ষা করে না।
const { pool } = require('../db');
const { withMoveLock } = require('./walletMoveLock');

const LIVE = 'db-live';
const UNRESOLVED = ['pending', 'unknown', 'manual_review'];
const RATE_LIMIT_SECONDS = 15;          // প্রতি ইউজার-প্রোভাইডারে স্বয়ংক্রিয় চেষ্টার ন্যূনতম ব্যবধান
const GIVE_UP_DAYS = 7;
const MAX_PARALLEL = 4;                 // ধীর প্রোভাইডার যেন সার্ভার ভরে না ফেলে
const RECONCILE_TOLERANCE = 0.5;        // BDT, পয়সার গোলকরণের জন্য

const quietSeconds = () => {
  const n = Number(process.env.AUTO_RETURN_QUIET_SECONDS);
  return process.env.AUTO_RETURN_QUIET_SECONDS && Number.isFinite(n) && n >= 0 ? n : 120;
};

// ==================== প্রোভাইডার-ভেদে ছোট অ্যাডাপ্টার ====================

function driver(provider) {
  if (provider === LIVE) {
    const api = require('./liveCasinoService');
    const wallet = require('./liveCasinoWallet');
    return {
      active: () => api.isConfigured() && api.getConfig().walletMode === 'transfer',
      account: (userId) => wallet.getAccount(userId),
      balance: async (account) => {
        const raw = api.extractBalance((await api.getBalance({ loginName: account.login_name })).data);
        if (raw === null) throw Object.assign(new Error('no balance in response'), { code: 'BAD_RESPONSE' });
        return api.fromProvider(raw);
      },
      withdraw: (userId, o) => wallet.withdrawFromLive({ userId, amount: 'all', source: 'auto_return', ...o }),
      publicTransfer: wallet.publicTransfer,
      openBets: (userId) => pool.query('SELECT 1 FROM live_bet_records WHERE user_id = $1 AND is_settled = false AND is_void = false LIMIT 1', [userId]),
      reconcile: null // লাইভ টেবিলে টিপস/বোনাস আছে, হিসাব মেলে না; রাউন্ড ছোট, তাই স্থির-ব্যালেন্সই যথেষ্ট প্রমাণ
    };
  }
  const dbg = require('./dbGaming');
  const wallet = require('./dbGaming/wallet');
  return {
    active: () => { const c = dbg.readConfig(provider); return dbg.isConfigured(c) && c.walletMode !== 'single' && c.signMode !== 'slots-aes'; },
    account: (userId) => wallet.getAccount(provider, userId),
    balance: async (account) => { const c = dbg.readConfig(provider); return wallet.fromProvider(await wallet.providerBalance(provider, account, { cfg: c }), c); },
    withdraw: (userId, o) => wallet.withdraw(provider, { userId, amount: 'all', source: 'auto_return', ...o }),
    publicTransfer: wallet.publicTransfer,
    openBets: (userId) => pool.query('SELECT 1 FROM dbg_bet_records WHERE provider = $1 AND user_id = $2 AND is_settled = false AND is_void = false LIMIT 1', [provider, userId]),
    reconcile: async (userId) => Number((await pool.query(
      `SELECT (SELECT COALESCE(SUM(CASE WHEN direction = 'in' THEN amount ELSE -amount END), 0) FROM dbg_transfers
                WHERE provider = $1 AND user_id = $2 AND status = 'success')
            + (SELECT COALESCE(SUM(net_amount), 0) FROM dbg_bet_records
                WHERE provider = $1 AND user_id = $2 AND is_settled = true AND is_void = false) AS expected`,
      [provider, userId])).rows[0].expected)
  };
}

/** এই ইউজারের যেকোনো প্রোভাইডারে অমীমাংসিত ট্রান্সফার আছে? */
async function hasUnresolvedTransfer(userId) {
  const r = await pool.query(
    `SELECT EXISTS (SELECT 1 FROM live_wallet_transfers WHERE user_id = $1 AND status = ANY($2))
         OR EXISTS (SELECT 1 FROM dbg_transfers WHERE user_id = $1 AND status = ANY($2)) AS yes`, [userId, UNRESOLVED]);
  return r.rows[0].yes === true;
}

async function hasOpenBet(provider, userId) {
  return (await driver(provider).openBets(userId)).rowCount > 0;
}

// ==================== অবস্থা (game_balance_returns) ====================

/** গেম খোলা হলো: আগের পর্যবেক্ষণ বাতিল, ইউজার আবার না ফেরা পর্যন্ত কিছু সরবে না। */
async function markLaunched(userId, provider) {
  await pool.query(
    `INSERT INTO game_balance_returns (user_id, provider, launched_at) VALUES ($1, $2, NOW())
     ON CONFLICT (user_id, provider) DO UPDATE
       SET launched_at = NOW(), arrived_at = NULL, observed_balance = NULL, observed_at = NULL, next_check_at = NULL, last_result = NULL`,
    [userId, provider]);
}

const setState = (userId, provider, result, delaySeconds) => pool.query(
  `UPDATE game_balance_returns SET last_result = $3, next_check_at = NOW() + make_interval(secs => $4) WHERE user_id = $1 AND provider = $2`,
  [userId, provider, result, delaySeconds]);
const observe = (userId, provider, balance) => pool.query(
  'UPDATE game_balance_returns SET observed_balance = $3, observed_at = NOW() WHERE user_id = $1 AND provider = $2', [userId, provider, balance]);
const forgetObservation = (userId, provider) => pool.query(
  'UPDATE game_balance_returns SET observed_balance = NULL, observed_at = NULL WHERE user_id = $1 AND provider = $2', [userId, provider]);

let running = 0;

/**
 * একবার চেষ্টা। কখনো এরর ছোড়ে না।
 * @returns {Promise<{state:string, swept?:number, balance?:number, transfer?:object}>}
 *   state: idle | done | watching | open_bets | transfer_pending | busy | rate_limited | returned | verifying | failed
 */
async function attempt(userId, provider) {
  if (running >= MAX_PARALLEL) return { state: 'busy' };
  running++;
  try {
    const d = driver(provider);
    if (!d.active()) return { state: 'idle' };
    // রেট-লিমিট ও দাবি এক UPDATE-এ: একসাথে ২০টা অনুরোধ এলেও একটাই এগোয়
    const claim = await pool.query(
      `UPDATE game_balance_returns SET last_attempt_at = NOW()
        WHERE user_id = $1 AND provider = $2 AND arrived_at IS NOT NULL
          AND (last_attempt_at IS NULL OR last_attempt_at <= NOW() - make_interval(secs => $3))
        RETURNING 1`, [userId, provider, Math.min(RATE_LIMIT_SECONDS, quietSeconds())]);
    if (!claim.rowCount) return { state: 'rate_limited' };
    return await withMoveLock(userId, () => attemptLocked(d, userId, provider), { background: true, busy: () => ({ state: 'busy' }) });
  } catch (err) {
    console.warn(JSON.stringify({ svc: 'game-balance-return', event: 'failed', user: userId, provider, error: err && (err.code || err.message) }));
    await setState(userId, provider, 'failed', 60).catch(() => {});
    return { state: 'failed' };
  } finally {
    running--;
  }
}

async function attemptLocked(d, userId, provider) {
  if (await hasUnresolvedTransfer(userId)) {
    await forgetObservation(userId, provider);
    await setState(userId, provider, 'transfer_pending', 45);
    return { state: 'transfer_pending' };
  }
  const account = await d.account(userId);
  const balance = account && account.provider_created ? await d.balance(account) : 0;

  const openKnown = (await d.openBets(userId)).rowCount > 0;
  const expected = d.reconcile && balance > 0 ? await d.reconcile(userId) : null;
  if (balance > 0 && (openKnown || (expected !== null && Math.abs(expected - balance) > RECONCILE_TOLERANCE))) {
    await observe(userId, provider, balance);
    await setState(userId, provider, 'open_bets', 300);
    return { state: 'open_bets', balance };
  }

  const row = (await pool.query(
    `SELECT observed_balance, observed_at, observed_at <= NOW() - make_interval(secs => $3) AS quiet
       FROM game_balance_returns WHERE user_id = $1 AND provider = $2`, [userId, provider, quietSeconds()])).rows[0];
  if (!row) return { state: 'done' };
  const same = row.observed_at && Number(row.observed_balance) === balance;
  if (!same) await observe(userId, provider, balance);
  if (!same || !row.quiet) {
    await setState(userId, provider, 'watching', quietSeconds());
    return { state: balance > 0 ? 'watching' : 'done', balance };
  }
  if (!(balance > 0)) { // স্থিরভাবে শূন্য: আর দেখার কিছু নেই
    await pool.query('DELETE FROM game_balance_returns WHERE user_id = $1 AND provider = $2', [userId, provider]);
    return { state: 'done', balance: 0 };
  }

  const out = await d.withdraw(userId, {
    expectedBalance: balance, locked: true,
    idempotencyKey: `auto-${provider}-${new Date(row.observed_at).getTime()}`
  });
  if (out.balanceChanged) {
    await forgetObservation(userId, provider);
    await setState(userId, provider, 'watching', quietSeconds());
    return { state: 'watching', balance };
  }
  const t = out.transfer;
  await forgetObservation(userId, provider);
  if (t && t.status === 'success') {
    // দেরিতে নিষ্পন্ন জয় এলে সেটাও যেন ফেরে: একবার শূন্য নিশ্চিত করে তবেই সারিটা মোছে
    await setState(userId, provider, 'verifying', quietSeconds());
    console.log(JSON.stringify({ svc: 'game-balance-return', event: 'returned', user: userId, provider, amount: Number(t.amount) }));
    return { state: 'returned', swept: Number(t.amount), transfer: d.publicTransfer(t) };
  }
  const waiting = !!t && UNRESOLVED.includes(t.status);
  await setState(userId, provider, waiting ? 'transfer_pending' : 'failed', waiting ? 45 : 600);
  return { state: waiting ? 'transfer_pending' : 'failed', balance, transfer: d.publicTransfer(t) };
}

/** ইউজার সাইটে ফিরেছে: চিহ্ন রাখে ও একবার চেষ্টা করে। কোনো পেজ এর জন্য await করে না। */
async function onArrival(userId, provider) {
  const d = driver(provider);
  if (!d.active()) return { state: 'idle' };
  const account = await d.account(userId);
  if (!account || !account.provider_created) return { state: 'done' };
  // আগের সংস্করণে খোলা গেমের সারি নেই, তাই না থাকলে বানানো হয়
  await pool.query(
    `INSERT INTO game_balance_returns (user_id, provider, launched_at, arrived_at, next_check_at) VALUES ($1, $2, NOW(), NOW(), NOW())
     ON CONFLICT (user_id, provider) DO UPDATE SET arrived_at = NOW(), next_check_at = COALESCE(game_balance_returns.next_check_at, NOW())`,
    [userId, provider]);
  const out = await attempt(userId, provider);
  if (out.state !== 'rate_limited' && out.state !== 'busy') return out;
  const row = (await pool.query('SELECT last_result, observed_balance FROM game_balance_returns WHERE user_id = $1 AND provider = $2', [userId, provider])).rows[0];
  return { ...out, last: row ? row.last_result : null, balance: row && row.observed_balance !== null ? Number(row.observed_balance) : undefined };
}

/** scheduler: যাদের পরের যাচাইয়ের সময় হয়েছে। এক রানে সীমিত সংখ্যা ও সময়। */
async function runDue({ limit = 20, budgetMs = 60000 } = {}) {
  const rows = (await pool.query(
    `SELECT user_id, provider FROM game_balance_returns
      WHERE arrived_at > NOW() - make_interval(days => $2) AND next_check_at <= NOW()
      ORDER BY next_check_at LIMIT $1`, [limit, GIVE_UP_DAYS])).rows;
  const out = {};
  const until = Date.now() + budgetMs;
  for (const r of rows) {
    if (Date.now() > until) break;
    const { state } = await attempt(r.user_id, r.provider);
    out[state] = (out[state] || 0) + 1;
  }
  return out;
}

module.exports = { LIVE, markLaunched, onArrival, attempt, runDue, hasUnresolvedTransfer, hasOpenBet, quietSeconds };
