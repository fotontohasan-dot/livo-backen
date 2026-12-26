// services/scorpio/wallet.js
// ---------------------------------------------------------------------------
// Scorpio Play Seamless Wallet callbacks (Scorpio → bet420), POST JSON to
// /wallet-callback/plexaris. One URL, the body's `command` says what to do:
//
//   balance  playerId, currency, timestamp                      → { balance, statusCode }
//   bet      transactionId, playerId, roundId, amount, …        → debit  (answer within 3 s)
//   win      transactionId, playerId, roundId, amount, …        → credit (answer within 4 s)
//   cancel   transactionId, referenceId (= the bet's transactionId), amount, … → refund the bet
//
// Always HTTP 200 (routes/scorpioCallback.js); errors are statusCode ERR_… with the balance.
// Money is in whole currency units (BDT), not cents.
//
// Money safety (same pattern as services/dbGaming/slotsSeamless.js): one Postgres transaction
// holding the user row lock; idempotency rows in provider_transactions (provider 'scorpio'):
//   sc:<transactionId>          a bet that was applied (cancel finds it here by referenceId)
//   sc-win:<transactionId>      a win that was applied
//   sc-cancel:<transactionId>   a cancel that was applied (any later cancel of that bet,
//                               the same one repeated too → ERR_TRANSACTION_ROLLED_BACK)
//   sc-void:<referenceId>       cancel for a bet we never saw → that bet is refused if it arrives late
// Keys are per command, so a win and a cancel may share a transactionId (as in Scorpio's
// "Seamless Test" samples). A repeat answers OK with the balance_after of the first request.
// ---------------------------------------------------------------------------

const { pool } = require('../../db');
const { readConfig, isConfigured, userIdOf } = require('./config');
const idempotency = require('../wallet/idempotency');

const PROVIDER = 'scorpio';
const OK = 'OK';
const E = {
  account: 'ERR_INVALID_ACCOUNT',
  auth: 'ERR_NOT_AUTHENTICATED',
  player: 'ERR_INVALID_PLAYER_ID',
  funds: 'ERR_NOT_ENOUGH_MONEY',
  sign: 'ERR_INTEGRITY_CHECK_FAILED',
  notExist: 'ERR_TRANSACTION_DOES_NOT_EXIST',
  rolledBack: 'ERR_TRANSACTION_ROLLED_BACK',
  unknown: 'ERR_UNKNOWN'
};

class CbError extends Error {
  constructor(statusCode, msg, balance) { super(msg); this.statusCode = statusCode; this.balance = balance; }
}

const { round2: r2 } = require('../../utils/money'); // পয়সা পর্যন্ত গোল
const str = (v) => (v === undefined || v === null ? '' : String(v));

async function findPlayer(playerId, c, errCode) {
  const userId = userIdOf(playerId, c);
  if (!userId) throw new CbError(errCode, 'unknown playerId');
  const r = await pool.query('SELECT id, coins, is_banned, self_exclude_until FROM users WHERE id = $1', [userId]);
  if (!r.rows.length) throw new CbError(errCode, 'player does not exist');
  return r.rows[0];
}
const blocked = (u) => !!u.is_banned || (u.self_exclude_until && new Date(u.self_exclude_until) > new Date());

function checkCurrency(b, c, errCode, balance) {
  if (b.currency && String(b.currency).toUpperCase() !== c.currency) throw new CbError(errCode, 'currency mismatch', balance);
}

// ==================== balance ====================

async function balance(b, c) {
  // order as in the Seamless Test: playerId → authenticated → currency
  const u = await findPlayer(b.playerId, c, E.player);
  if (blocked(u)) throw new CbError(E.auth, 'player blocked');
  checkCurrency(b, c, E.account);
  return { balance: r2(u.coins), statusCode: OK };
}

// ==================== bet / win / cancel ====================

const KEY = { bet: 'sc:', win: 'sc-win:', cancel: 'sc-cancel:' };
/** balance to answer a repeat with: the one we sent the first time */
const firstBalance = (row, fallback) => {
  const v = row && row.balance_after !== null && row.balance_after !== undefined ? Number(row.balance_after) : NaN;
  return r2(Number.isFinite(v) ? v : fallback);
};

const LEDGER = {
  bet: ['casino_bet', 'বাজি'],
  win: ['game_play', 'জয়'],
  cancel: ['casino_rollback', 'বাজি বাতিল ফেরত']
};

async function move(command, b, c) {
  // bet/win/cancel have no ERR_INVALID_PLAYER_ID in the doc → unknown player = not authenticated
  const u = await findPlayer(b.playerId, c, E.auth);
  const txId = str(b.transactionId).trim();
  if (!txId || txId.length > 180) throw new CbError(E.unknown, 'transactionId required', r2(u.coins));
  const amount = Number(b.amount);
  if (!Number.isFinite(amount) || amount < 0) throw new CbError(E.unknown, 'amount must be a number ≥ 0', r2(u.coins));
  checkCurrency(b, c, E.unknown, r2(u.coins));
  const ref = str(b.referenceId).trim();
  if (command === 'cancel' && !ref) throw new CbError(E.notExist, 'referenceId required', r2(u.coins));

  // সফল নতুন বাজি/জয়ের পরের হিসাব (টার্নওভার, VIP, ক্যাশব্যাক, মিশন, কমিশন, পয়েন্ট…) — COMMIT-এর পরে কিউতে।
  // বাজির হিসাব EFFECT_DELAY_S পরে: এর মধ্যে বাজি বাতিল হলে কিছুই গোনা হয় না (services/queueHandlers.js)।
  let effect = null;
  const run = async () => {
    const db = await pool.connect();
    try {
      await db.query('BEGIN');
      const row = await db.query('SELECT coins FROM users WHERE id = $1 FOR UPDATE', [u.id]);
      let bal = Number(row.rows[0].coins);
      const before = bal;
      const find = async (id) => (await db.query(
        'SELECT id, type, amount, status, balance_after, raw_payload FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2', [PROVIDER, id]
      )).rows[0] || null;
      const done = async (code = OK) => { await db.query('COMMIT'); return code === OK ? { balance: r2(bal), statusCode: OK } : { balance: r2(bal), statusCode: code }; };
      const fail = async (code, msg) => { await db.query('ROLLBACK'); throw new CbError(code, msg, r2(bal)); };
      const ledger = async (delta, [type, label]) => {
        const d = r2(delta);
        if (d === 0) return;
        bal = r2(bal + d);
        await db.query('UPDATE users SET coins = $1 WHERE id = $2', [bal, u.id]);
        await db.query('INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,$2,$3,$4)',
          [u.id, d, type, `Scorpio ${label}${b.gameName ? ` — ${String(b.gameName).slice(0, 80)}` : ''}`]);
      };
      const insert = (id, type, amt, raw) => db.query(
        `INSERT INTO provider_transactions (provider, provider_tx_id, round_id, user_id, game_id, type, amount, currency, balance_before, balance_after, status, raw_payload)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,'completed',$11)`,
        [PROVIDER, id, b.roundId ? String(b.roundId).slice(0, 200) : null, u.id,
          b.gameCode ? `${b.providerId || ''}:${String(b.gameCode).slice(0, 100)}` : null,
          type, r2(amt), c.currency, before, bal, JSON.stringify(raw)]
      );
      const raw = {
        command, transactionId: txId, referenceId: ref || undefined, roundId: b.roundId, providerId: b.providerId,
        providerName: b.providerName, gameCode: b.gameCode, amount, isRoundFinished: b.isRoundFinished, isCall: b.isCall
      };

      // repeat of a transaction we already applied → same answer, current balance, no new move
      const key = `${KEY[command]}${txId}`;
      // Seamless Test: a cancel for a bet that is already rolled back — the same cancel repeated
      // or another one — answers ERR_TRANSACTION_ROLLED_BACK (with the balance), nothing moves.
      if (command === 'cancel') {
        const orig = await find(`sc:${ref}`);
        if (orig && orig.type === 'debit' && orig.status === 'cancelled') return fail(E.rolledBack, 'bet already cancelled');
      }
      const prev = await find(key);
      if (prev) { await db.query('ROLLBACK'); return { balance: firstBalance(prev, bal), statusCode: OK }; }

      if (command === 'cancel') {
        const orig = await find(`sc:${ref}`);
        if (!orig || orig.type !== 'debit') {
          // bet never reached us: remember it, so a late copy of that bet is refused
          if (!orig && !(await find(`sc-void:${ref}`))) await insert(`sc-void:${ref}`, 'void_marker', 0, { ...raw, marker: true });
          return done(E.notExist);
        }
        if (orig.status === 'cancelled') return fail(E.rolledBack, 'bet already cancelled');
        await ledger(Number(orig.amount), LEDGER.cancel);
        await db.query('UPDATE provider_transactions SET status = $3 WHERE provider = $1 AND provider_tx_id = $2', [PROVIDER, `sc:${ref}`, 'cancelled']);
        await insert(key, 'cancel', Number(orig.amount), raw);
        // হিসাব (২ মিনিট পরে) ইতিমধ্যে গোনা হয়ে থাকলে ফেরত — services/queueHandlers.js casino_bet_reversal
        effect = { kind: 'cancel', providerTxId: `sc:${ref}`, amount: Number(orig.amount) };
        return done();
      }

      if (command === 'bet') {
        if (await find(`sc-void:${txId}`)) return fail(E.unknown, 'bet was already cancelled');
        if (blocked(u)) return fail(E.auth, 'player blocked');
        if (amount > bal) return fail(E.funds, 'not enough money');
        await ledger(-amount, LEDGER.bet);
        await insert(key, 'debit', amount, raw);
        effect = { kind: 'bet', providerTxId: key };
        return done();
      }

      // win
      await ledger(amount, LEDGER.win);
      await insert(key, 'credit', amount, raw);
      effect = { kind: 'win', providerTxId: key };
      return done();
    } catch (err) {
      try { await db.query('ROLLBACK'); } catch (_) { /* already closed */ }
      throw err;
    } finally {
      db.release();
    }
  };

  try {
    const out = await run();
    if (effect && out.statusCode === OK && (effect.amount || amount) > 0) await queueEffect(effect, u.id, b, effect.amount || amount);
    return out;
  } catch (err) {
    if (idempotency.isDuplicateError(err)) {
      // a parallel copy of the same transaction won → answer like a repeat
      const prev = (await pool.query(
        'SELECT balance_after FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2', [PROVIDER, `${KEY[command]}${txId}`]
      )).rows[0];
      const r = await pool.query('SELECT coins FROM users WHERE id = $1', [u.id]);
      if (command === 'cancel') return { balance: r2(r.rows[0].coins), statusCode: E.rolledBack };
      return { balance: firstBalance(prev, r.rows[0].coins), statusCode: OK };
    }
    throw err;
  }
}

const EFFECT_DELAY_S = Math.max(parseInt(process.env.SCORPIO_BET_EFFECT_DELAY_SECONDS, 10) || 120, 0);
async function queueEffect(effect, userId, b, amount) {
  const queue = require('../queue');
  const gameId = b.gameCode ? `${b.providerId || ''}:${String(b.gameCode).slice(0, 100)}` : null;
  const payload = { kind: effect.kind, userId, provider: PROVIDER, gameId, amount: r2(amount), providerTxId: effect.providerTxId };
  // বাতিলের ফেরত ৩০ সেকেন্ড পরে: ঠিক তখন চলতে থাকা হিসাবের জব শেষ হওয়ার সময় পায়
  const id = effect.kind === 'bet'
    ? await queue.enqueue('casino_bet_effects', payload, { delaySeconds: EFFECT_DELAY_S })
    : effect.kind === 'cancel'
      ? await queue.enqueue('casino_bet_reversal', payload, { delaySeconds: 30 })
      : await queue.enqueue('provider_wallet_effects', payload);
  if (!id) console.error(JSON.stringify({ svc: 'scorpio-wallet', warn: 'effects_enqueue_failed', kind: effect.kind, tx: effect.providerTxId }));
}

const HANDLERS = {
  balance,
  bet: (b, c) => move('bet', b, c),
  win: (b, c) => move('win', b, c),
  cancel: (b, c) => move('cancel', b, c)
};

/**
 * @param {object} body       parsed JSON
 * @param {object} opts       { signatureOk: boolean }
 * @returns {Promise<{ response: object, command: string }>}
 */
async function handle(body, { signatureOk } = {}) {
  const b = body && typeof body === 'object' && !Array.isArray(body) ? body : {};
  const command = str(b.command).toLowerCase();
  try {
    const c = readConfig();
    if (!isConfigured(c)) throw new CbError(E.unknown, 'scorpio not configured');
    if (!signatureOk) throw new CbError(E.sign, 'signature mismatch');
    const h = HANDLERS[command];
    if (!h) throw new CbError(E.unknown, 'unknown command');
    return { response: await h(b, c), command };
  } catch (err) {
    const known = err instanceof CbError;
    if (!known) console.error(JSON.stringify({ svc: 'scorpio-wallet', command, error: err.message }));
    const response = { statusCode: known ? err.statusCode : E.unknown };
    if (known && err.balance !== undefined) response.balance = err.balance;
    return { response, command, message: err.message };
  }
}

module.exports = { handle, PROVIDER, E };
