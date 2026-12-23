// services/dbGaming/wallet.js
// ---------------------------------------------------------------------------
// Transfer wallet for the DB Gaming providers (Panda Sports, DB eSports, DB Slots).
// Same golden rules as services/liveCasinoWallet.js (do not relax):
//
//  1. DEPOSIT (main → provider): debit users.coins + ledger + PENDING transfer row in ONE
//     transaction BEFORE calling the provider. Money never exists twice.
//  2. WITHDRAW (provider → main): credit users.coins ONLY after the provider confirms
//     (success code, or the transfer query says success).
//  3. An uncertain answer (timeout, network, 5xx, unknown code) NEVER triggers a refund or
//     a credit: the row goes to `unknown` and is verified with the transfer query (worker
//     with backoff, then manual_review + Telegram alert).
//  4. Every status change is a guarded transition
//        UPDATE … WHERE id = $1 AND status IN ('pending','unknown','manual_review')
//     inside a transaction that holds the user row lock → HTTP path, worker and admin can race.
//  5. Lock order: users row → dbg_transfers row.
//  6. At most one in-flight (`pending`) transfer per user per provider (partial unique index).
// ---------------------------------------------------------------------------

const crypto = require('crypto');
const { randomString } = require('../../utils/secureRandom');
const { pool } = require('../../db');
const secretBox = require('../../utils/secretBox');
const { readConfig } = require('./config');
const client = require('./client');
const { withMoveLock } = require('../walletMoveLock');

const { DbgApiError, DbgUserError } = client;
const UNRESOLVED = ['pending', 'unknown', 'manual_review'];

const round2 = (n) => Math.round(Number(n) * 100) / 100;
const floor2 = (n) => Math.floor(Number(n) * 100 + 1e-9) / 100;

function toProvider(bdt, cfg) { return cfg.rate === 1 ? round2(bdt) : round2(Number(bdt) * cfg.rate); }
function fromProvider(amount, cfg) { return cfg.rate === 1 ? floor2(amount) : floor2(Number(amount) / cfg.rate); }

// ==================== alerts ====================

const lastAlert = new Map();
function alertAdmins(key, text) {
  const now = Date.now();
  if (now - (lastAlert.get(key) || 0) < 10 * 60 * 1000) return;
  lastAlert.set(key, now);
  console.error(`🚨 [db-gaming] ${text}`);
  try {
    const { notifyTelegram } = require('../telegramNotify');
    Promise.resolve(notifyTelegram(`🚨 DB Gaming: ${text}`)).catch(() => {});
  } catch (_) { /* optional */ }
}

// ==================== ids & credentials ====================

const SHORT = { 'panda-sports': 'PS', 'db-esports': 'ES', 'db-slots': 'SL' };

function newTransferNo(provider, direction) {
  // [A-Za-z0-9] only, 32 chars: 2 provider + I/O + 13 ms + 16 hex
  return `${SHORT[provider] || 'DG'}${direction === 'in' ? 'I' : 'O'}${Date.now()}${crypto.randomBytes(8).toString('hex')}`;
}

function loginNameFor(userId, cfg) {
  const id = String(userId);
  const padTo = Math.max(cfg.accountMinLength - cfg.prefix.length, id.length);
  return `${cfg.prefix}${id.padStart(padTo, '0')}`;
}

function newPassword() {
  return randomString('ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnpqrstuvwxyz23456789', 14);
}
const seal = (pw) => (secretBox.isAvailable() ? secretBox.encrypt(pw) : pw);
const unseal = (v) => {
  if (!v) return null;
  try { return secretBox.isEncrypted(v) ? secretBox.decrypt(v) : v; } catch (_) { return null; }
};

// ==================== accounts ====================

async function getAccount(provider, userId, db = pool) {
  const r = await db.query('SELECT * FROM dbg_accounts WHERE provider = $1 AND user_id = $2', [provider, userId]);
  return r.rows[0] || null;
}

/** Make sure the player exists on the provider. Returns { account, password }. */
async function ensureAccount(provider, userId, { cfg = readConfig(provider), callImpl = client.call } = {}) {
  let account = await getAccount(provider, userId);
  if (!account) {
    // write credentials FIRST so concurrent first launches agree on one password
    await pool.query(
      `INSERT INTO dbg_accounts (provider, user_id, login_name, login_password_enc)
       VALUES ($1, $2, $3, $4) ON CONFLICT (provider, user_id) DO NOTHING`,
      [provider, userId, loginNameFor(userId, cfg), seal(newPassword())]
    );
    account = await getAccount(provider, userId);
  }
  if (account.status === 'suspended') throw new DbgUserError('This game account is suspended.', 403, 'ACCOUNT_SUSPENDED');

  let password = unseal(account.login_password_enc);
  if (!account.provider_created) {
    if (!password) password = newPassword();
    try {
      await callImpl(cfg, 'register', {
        account: account.login_name,
        ...(cfg.sendPassword ? { password } : {}),
        currency: cfg.currencyParam
      });
    } catch (err) {
      const exists = err instanceof DbgApiError && cfg.existsCodes.includes(err.code);
      if (!exists) throw err;
    }
    await pool.query(
      'UPDATE dbg_accounts SET provider_created = true, login_password_enc = $2, updated_at = NOW() WHERE id = $1',
      [account.id, seal(password)]
    );
    account.provider_created = true;
  }
  return { account, password };
}

// ==================== transfer rows ====================

async function findByIdempotencyKey(provider, userId, key) {
  if (!key) return null;
  const r = await pool.query('SELECT * FROM dbg_transfers WHERE provider = $1 AND user_id = $2 AND idempotency_key = $3', [provider, userId, key]);
  return r.rows[0] || null;
}

async function getTransferById(id) {
  const r = await pool.query('SELECT * FROM dbg_transfers WHERE id = $1', [id]);
  return r.rows[0] || null;
}

function publicTransfer(t) {
  if (!t) return null;
  return {
    provider: t.provider,
    transferNo: t.transfer_no,
    direction: t.direction,
    amount: Number(t.amount),
    status: t.status,
    createdAt: t.created_at,
    resolvedAt: t.resolved_at
  };
}

const isUnique = (err, c) => err && err.code === '23505' && (!c || err.constraint === c);

async function withUnresolvedTransfer(transferId, fn) {
  const db = await pool.connect();
  try {
    await db.query('BEGIN');
    const pre = await db.query('SELECT user_id FROM dbg_transfers WHERE id = $1', [transferId]);
    if (!pre.rows.length) { await db.query('ROLLBACK'); return null; }
    await db.query('SELECT id FROM users WHERE id = $1 FOR UPDATE', [pre.rows[0].user_id]);
    const t = await db.query('SELECT * FROM dbg_transfers WHERE id = $1 AND status = ANY($2) FOR UPDATE', [transferId, UNRESOLVED]);
    if (!t.rows.length) { await db.query('ROLLBACK'); return null; }
    const updated = await fn(db, t.rows[0]);
    await db.query('COMMIT');
    return updated;
  } catch (err) {
    await db.query('ROLLBACK').catch(() => {});
    throw err;
  } finally {
    db.release();
  }
}

async function markSuccess(transferId, { by = 'api', response = null } = {}) {
  return withUnresolvedTransfer(transferId, async (db, t) => {
    if (t.direction === 'out' && !t.local_credited) {
      await db.query('UPDATE users SET coins = coins + $1 WHERE id = $2', [t.amount, t.user_id]);
      await db.query(
        `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'dbg_transfer_out', $3)`,
        [t.user_id, t.amount, `${t.provider} → main wallet (${t.transfer_no})`]
      );
    }
    const r = await db.query(
      `UPDATE dbg_transfers SET status = 'success', local_credited = (direction = 'out') OR local_credited,
              resolved_at = NOW(), resolved_by = $2, response_payload = COALESCE($3, response_payload), updated_at = NOW()
        WHERE id = $1 RETURNING *`,
      [transferId, by, response ? JSON.stringify(response) : null]
    );
    return r.rows[0];
  });
}

async function markFailed(transferId, { by = 'api', code = null, message = null, response = null } = {}) {
  return withUnresolvedTransfer(transferId, async (db, t) => {
    let status = 'failed';
    if (t.direction === 'in' && t.local_debited && !t.local_credited) {
      await db.query('UPDATE users SET coins = coins + $1 WHERE id = $2', [t.amount, t.user_id]);
      await db.query(
        `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'dbg_refund', $3)`,
        [t.user_id, t.amount, `${t.provider} deposit not executed — refunded (${t.transfer_no})`]
      );
      status = 'refunded';
    }
    const r = await db.query(
      `UPDATE dbg_transfers SET status = $2::varchar, local_credited = local_credited OR ($2::varchar = 'refunded'),
              provider_code = COALESCE($4, provider_code), provider_message = COALESCE($5, provider_message),
              resolved_at = NOW(), resolved_by = $3, response_payload = COALESCE($6, response_payload), updated_at = NOW()
        WHERE id = $1 RETURNING *`,
      [transferId, status, by, code, message, response ? JSON.stringify(response) : null]
    );
    return r.rows[0];
  });
}

async function markUnknown(transferId, err, cfg) {
  const delaySec = Math.ceil(cfg.transferQueryDelayMs / 1000) + (cfg.transferQueryDelayMs > 0 ? 5 : 0);
  const r = await pool.query(
    `UPDATE dbg_transfers SET status = 'unknown', provider_code = $2, provider_message = $3,
            next_check_at = GREATEST(NOW(), created_at + make_interval(secs => $4)), updated_at = NOW()
      WHERE id = $1 AND status IN ('pending','unknown') RETURNING *`,
    [transferId, err && err.code ? String(err.code).slice(0, 30) : null, err ? String(err.providerMessage || err.message).slice(0, 500) : null, delaySec]
  );
  return r.rows[0] || null;
}

// ==================== transfer query ====================

/** @returns {'success'|'failed'|'unknown'} */
function interpretTransferQuery(result, transfer, cfg, now = Date.now()) {
  if (result instanceof DbgApiError) {
    const age = now - new Date(transfer.created_at).getTime();
    if (cfg.notFoundCodes.includes(result.code) && age >= cfg.notFoundGraceMs) return 'failed';
    return 'unknown';
  }
  const data = result && result.data;
  const rec = Array.isArray(data) ? data[0] : data;
  if (!rec || typeof rec !== 'object') return 'unknown';
  const no = client.firstDeep(rec, ['transferNo', 'transferId', 'orderNo', 'orderId', 'tradeNo', 'billNo']);
  if (no !== undefined && String(no) !== transfer.transfer_no) return 'unknown';
  const status = client.firstDeep(rec, ['status', 'transferStatus', 'orderStatus', 'state', 'result']);
  if (status === undefined) return 'unknown';
  const v = String(status).toLowerCase();
  if (cfg.transferSuccessStatuses.map((s) => s.toLowerCase()).includes(v)) return 'success';
  if (cfg.transferFailedStatuses.map((s) => s.toLowerCase()).includes(v)) return 'failed';
  return 'unknown';
}

/** Verify one unresolved transfer with the provider and settle it. Safe to repeat. */
async function resolveTransfer(transferOrId, { by = 'transfer_query', callImpl = client.call } = {}) {
  const t = typeof transferOrId === 'object' ? transferOrId : await getTransferById(transferOrId);
  if (!t || !UNRESOLVED.includes(t.status)) return t;
  const cfg = readConfig(t.provider);

  const age = Date.now() - new Date(t.created_at).getTime();
  if (age < cfg.transferQueryDelayMs) return t;          // too early to ask
  if (!cfg.paths.transferQuery) return t;                 // only an admin can decide

  let result;
  try {
    result = await callImpl(cfg, 'transferQuery', { account: t.login_name, orderNo: t.transfer_no });
  } catch (err) {
    result = err instanceof DbgApiError ? err : new DbgApiError('NETWORK', { provider: t.provider, op: 'transferQuery', cause: err });
  }

  const verdict = interpretTransferQuery(result, t, cfg);
  if (verdict === 'success') return (await markSuccess(t.id, { by, response: result.raw || null })) || getTransferById(t.id);
  if (verdict === 'failed') {
    return (await markFailed(t.id, { by, code: result.code || null, message: result.providerMessage || null, response: result.raw || null })) || getTransferById(t.id);
  }

  const attempts = (t.check_attempts || 0) + 1;
  const escalate = attempts >= cfg.maxChecks || age >= 24 * 60 * 60 * 1000;
  const delaySec = Math.min(30 * Math.pow(2, Math.min(attempts - 1, 6)), 1800);
  const r = await pool.query(
    `UPDATE dbg_transfers SET status = CASE WHEN $3 THEN 'manual_review' ELSE 'unknown' END,
            check_attempts = $2, last_checked_at = NOW(), next_check_at = NOW() + make_interval(secs => $4), updated_at = NOW()
      WHERE id = $1 AND status IN ('pending','unknown') RETURNING *`,
    [t.id, attempts, escalate, delaySec]
  );
  if (escalate && r.rows[0]) {
    alertAdmins(`manual_${t.id}`, `${t.provider} transfer ${t.transfer_no} (${t.direction}, ${t.amount} BDT, user ${t.user_id}) needs MANUAL review.`);
  }
  return r.rows[0] || getTransferById(t.id);
}

// ==================== amounts ====================

function validateAmount(amount, cfg) {
  const ok = (typeof amount === 'number' && Number.isFinite(amount)) ||
             (typeof amount === 'string' && /^\s*\d+(\.\d{1,2})?\s*$/.test(amount));
  if (!ok) throw new DbgUserError('Invalid amount.', 400, 'INVALID_AMOUNT');
  const n = round2(amount);
  if (n <= 0) throw new DbgUserError('Amount must be greater than 0.', 400, 'INVALID_AMOUNT');
  if (n < cfg.minTransfer) throw new DbgUserError(`Minimum transfer is ${cfg.minTransfer}.`, 400, 'AMOUNT_TOO_SMALL');
  if (cfg.maxTransfer > 0 && n > cfg.maxTransfer) throw new DbgUserError(`Maximum transfer is ${cfg.maxTransfer}.`, 400, 'AMOUNT_TOO_LARGE');
  return n;
}

// ==================== deposit (main → provider) ====================

async function handleTransferError(transfer, err, cfg) {
  if (err instanceof DbgApiError && err.outcome === 'rejected') {
    const t = await markFailed(transfer.id, { by: 'api', code: err.code, message: err.providerMessage });
    return t || getTransferById(transfer.id);
  }
  await markUnknown(transfer.id, err, cfg);
  return getTransferById(transfer.id);
}

const moveBusy = () => { throw new DbgUserError('Another transfer is in progress. Please wait a moment.', 409, 'TRANSFER_IN_PROGRESS'); };

/** Same idempotency key → the first transfer; otherwise run under the player's move lock (services/walletMoveLock.js). */
async function locked(provider, o, run) {
  const existing = await findByIdempotencyKey(provider, o.userId, o.idempotencyKey);
  if (existing) return { transfer: existing, duplicate: true };
  if (o.locked) return run(provider, o);
  return withMoveLock(o.userId, () => run(provider, o), {
    busy: async () => {
      const same = await findByIdempotencyKey(provider, o.userId, o.idempotencyKey);
      return same ? { transfer: same, duplicate: true } : moveBusy();
    }
  });
}

const deposit = async (provider, o) => { validateAmount(o.amount, readConfig(provider)); return locked(provider, o, depositLocked); };
/** o.expectedBalance: move only if the provider balance is still exactly this (BDT) */
const withdraw = (provider, o) => locked(provider, o, withdrawLocked);

async function depositLocked(provider, { userId, amount, idempotencyKey = null, source = 'manual', callImpl = client.call }) {
  const cfg = readConfig(provider);
  const amt = validateAmount(amount, cfg);
  const existing = await findByIdempotencyKey(provider, userId, idempotencyKey);
  if (existing) return { transfer: existing, duplicate: true };

  const { account } = await ensureAccount(provider, userId, { cfg, callImpl });
  const transferNo = newTransferNo(provider, 'in');
  const providerAmount = toProvider(amt, cfg);

  const db = await pool.connect();
  let transfer;
  try {
    await db.query('BEGIN');
    const u = await db.query('SELECT coins FROM users WHERE id = $1 FOR UPDATE', [userId]);
    if (!u.rows.length) throw new DbgUserError('User not found.', 404, 'USER_NOT_FOUND');
    if (Number(u.rows[0].coins) < amt) throw new DbgUserError('Insufficient main wallet balance.', 400, 'INSUFFICIENT_FUNDS');
    const ins = await db.query(
      `INSERT INTO dbg_transfers (provider, transfer_no, idempotency_key, user_id, login_name, direction, amount, provider_amount, status, source, local_debited, next_check_at)
       VALUES ($1, $2, $3, $4, $5, 'in', $6, $7, 'pending', $8, true, NOW() + INTERVAL '2 minutes') RETURNING *`,
      [provider, transferNo, idempotencyKey, userId, account.login_name, amt, providerAmount, source]
    );
    transfer = ins.rows[0];
    await db.query('UPDATE users SET coins = coins - $1 WHERE id = $2', [amt, userId]);
    await db.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'dbg_transfer_in', $3)`,
      [userId, -amt, `Main wallet → ${provider} (${transferNo})`]
    );
    await db.query('COMMIT');
  } catch (err) {
    await db.query('ROLLBACK').catch(() => {});
    if (isUnique(err, 'uq_dbg_transfers_idem')) return { transfer: await findByIdempotencyKey(provider, userId, idempotencyKey), duplicate: true };
    if (isUnique(err, 'uq_dbg_transfers_one_inflight')) throw new DbgUserError('Another transfer is in progress. Please wait a moment.', 409, 'TRANSFER_IN_PROGRESS');
    throw err;
  } finally {
    db.release();
  }

  try {
    const result = await callImpl(cfg, 'deposit', { account: account.login_name, orderNo: transferNo, amount: providerAmount, currency: cfg.currencyParam });
    transfer = (await markSuccess(transfer.id, { by: 'api', response: result.raw })) || await getTransferById(transfer.id);
  } catch (err) {
    transfer = await handleTransferError(transfer, err, cfg);
  }
  return { transfer };
}

// ==================== withdraw (provider → main) ====================

async function providerBalance(provider, account, { cfg = readConfig(provider), callImpl = client.call } = {}) {
  const r = await callImpl(cfg, 'balance', { account: account.login_name, currency: cfg.currencyParam });
  const bal = client.extractBalance(r.data);
  if (bal === null) throw new DbgApiError('BAD_RESPONSE', { provider, op: 'balance', providerMessage: 'no balance in response' });
  await pool.query('UPDATE dbg_accounts SET last_known_balance = $2, balance_synced_at = NOW() WHERE id = $1', [account.id, fromProvider(bal, cfg)]);
  return bal;
}

async function withdrawLocked(provider, { userId, amount = 'all', idempotencyKey = null, source = 'manual', callImpl = client.call, expectedBalance = null }) {
  const cfg = readConfig(provider);
  const existing = await findByIdempotencyKey(provider, userId, idempotencyKey);
  if (existing) return { transfer: existing, duplicate: true };

  const account = await getAccount(provider, userId);
  if (!account || !account.provider_created) return { transfer: null, nothingToWithdraw: true };

  // an earlier transfer whose outcome is not known yet may still execute: never stack a withdraw on top of it
  const open = await pool.query("SELECT 1 FROM dbg_transfers WHERE provider = $1 AND user_id = $2 AND status IN ('pending','unknown') LIMIT 1", [provider, userId]);
  if (open.rowCount) moveBusy();

  const bal = await providerBalance(provider, account, { cfg, callImpl });
  if (expectedBalance !== null && fromProvider(bal, cfg) !== expectedBalance) return { transfer: null, balanceChanged: true };
  let amt; let providerAmount;
  if (amount === 'all' || amount === undefined || amount === null) {
    providerAmount = floor2(bal);
    amt = fromProvider(providerAmount, cfg);
    if (!(amt > 0)) return { transfer: null, nothingToWithdraw: true };
  } else {
    amt = validateAmount(amount, cfg);
    providerAmount = toProvider(amt, cfg);
    if (providerAmount > bal) throw new DbgUserError('Insufficient game balance.', 400, 'INSUFFICIENT_GAME_BALANCE');
  }

  const transferNo = newTransferNo(provider, 'out');
  let transfer;
  try {
    const ins = await pool.query(
      `INSERT INTO dbg_transfers (provider, transfer_no, idempotency_key, user_id, login_name, direction, amount, provider_amount, status, source, next_check_at)
       VALUES ($1, $2, $3, $4, $5, 'out', $6, $7, 'pending', $8, NOW() + INTERVAL '2 minutes') RETURNING *`,
      [provider, transferNo, idempotencyKey, userId, account.login_name, amt, providerAmount, source]
    );
    transfer = ins.rows[0];
  } catch (err) {
    if (isUnique(err, 'uq_dbg_transfers_idem')) return { transfer: await findByIdempotencyKey(provider, userId, idempotencyKey), duplicate: true };
    if (isUnique(err, 'uq_dbg_transfers_one_inflight')) throw new DbgUserError('Another transfer is in progress. Please wait a moment.', 409, 'TRANSFER_IN_PROGRESS');
    throw err;
  }

  try {
    const result = await callImpl(cfg, 'withdraw', { account: account.login_name, orderNo: transferNo, amount: providerAmount, currency: cfg.currencyParam });
    transfer = (await markSuccess(transfer.id, { by: 'api', response: result.raw })) || await getTransferById(transfer.id);
  } catch (err) {
    transfer = await handleTransferError(transfer, err, cfg);
  }
  return { transfer };
}

// ==================== admin ====================

/** Admin decision for a transfer stuck in unknown / manual_review. outcome: 'success' | 'failed' */
async function adminResolve(transferId, outcome, adminId) {
  const by = `admin:${adminId}`.slice(0, 30);
  if (outcome === 'success') return markSuccess(transferId, { by });
  if (outcome === 'failed') return markFailed(transferId, { by, message: 'resolved by admin' });
  throw new DbgUserError("outcome must be 'success' or 'failed'.", 400, 'BAD_OUTCOME');
}

module.exports = {
  ensureAccount, getAccount, deposit, withdraw, moveBusy, providerBalance, resolveTransfer, adminResolve,
  interpretTransferQuery, publicTransfer, validateAmount, loginNameFor, newTransferNo,
  toProvider, fromProvider, markSuccess, markFailed, getTransferById
};
