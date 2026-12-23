// services/liveCasinoWallet.js
// ---------------------------------------------------------------------------
// Live Casino — Transfer Wallet orchestration (Scenarios 1–4).
//
// Golden rules (do not relax):
//
//  1. DEPOSIT (main → live): debit users.coins + ledger + PENDING transfer row in
//     ONE transaction BEFORE calling the provider. Money never exists twice.
//  2. WITHDRAW (live → main): credit users.coins ONLY after the provider
//     confirms (200, or /transfer/v1 says success).
//  3. An "uncertain" answer (timeout, network drop, 98888, 95555, 96666, 30006,
//     5xx …) NEVER triggers a refund or a credit. The row goes to `unknown`
//     and is verified with /api/merchant/transfer/v1 (immediately once, then
//     by workers/dbLiveBetSync.js with backoff, then manual_review).
//  4. Every status change is a guarded transition
//        UPDATE … WHERE id = $1 AND status IN ('pending','unknown')
//     inside a transaction that already holds the user row lock — so the HTTP
//     path, the worker and an admin can race safely: exactly one wins.
//  5. Lock order is always users row → live_wallet_transfers row.
//  6. At most one in-flight (`pending`) transfer per user — enforced by the
//     partial unique index uq_live_transfers_one_inflight.
// ---------------------------------------------------------------------------

const crypto = require('crypto');
const { randomString } = require('../utils/secureRandom');
const { pool } = require('../db');
const secretBox = require('../utils/secretBox');
const api = require('./liveCasinoService');
const { LiveApiError, userError, describe: describeError } = require('../utils/liveErrorHandler');
const { withMoveLock } = require('./walletMoveLock');

/** user-safe text for a stored provider code (e.g. 97788 on withdraw) */
function describeCode(code) {
  const info = describeError(code);
  return info.userMessage || undefined;
}

const PROVIDER = 'live-casino';

const SETTINGS = () => ({
  minTransfer: envNum('LIVE_MIN_TRANSFER', 1),
  maxTransfer: envNum('LIVE_MAX_TRANSFER', 0), // 0 = no cap
  // a deposit whose order the provider says does not exist is only treated as
  // "not executed" after this grace period (avoid racing an in-flight request)
  notFoundGraceMs: envNum('LIVE_TRANSFER_NOTFOUND_GRACE_MS', 2 * 60 * 1000),
  stalePendingMs: envNum('LIVE_TRANSFER_STALE_PENDING_MS', 2 * 60 * 1000),
  maxCheckAttempts: envNum('LIVE_TRANSFER_MAX_CHECKS', 30),
  manualAfterMs: envNum('LIVE_TRANSFER_MANUAL_AFTER_MS', 24 * 60 * 60 * 1000),
  // §4.6 transferStatus: 0 = success, 1 = failed, 2 = still processing (query again)
  successStatuses: csv(process.env.LIVE_TRANSFER_STATUS_SUCCESS || '0'),
  failedStatuses: csv(process.env.LIVE_TRANSFER_STATUS_FAILED || '1'),
  // §4.6: "至少等待转账请求（上分/下分）30S之后才能调用此接口" — never query earlier
  queryDelayMs: envNum('LIVE_TRANSFER_QUERY_DELAY_MS', 30 * 1000),
  notFoundCodes: csv(process.env.LIVE_TRANSFER_NOTFOUND_CODES || '30007'),
  // order found but without any status field: does "exists" mean executed?
  noStatusMeans: (process.env.LIVE_TRANSFER_NO_STATUS_MEANS || 'unknown').toLowerCase()
});

function envNum(name, def) {
  const v = process.env[name];
  if (v === undefined || String(v).trim() === '') return def;
  const n = Number(v);
  return Number.isFinite(n) && n >= 0 ? n : def;
}
function csv(s) { return String(s).split(',').map((x) => x.trim()).filter(Boolean); }

const round2 = (n) => Math.round(Number(n) * 100) / 100;
const floor2 = (n) => Math.floor(Number(n) * 100 + 1e-9) / 100;

// ==================== alerts ====================

const lastAlert = new Map();
function alertAdmins(key, text) {
  const now = Date.now();
  if (now - (lastAlert.get(key) || 0) < 10 * 60 * 1000) return; // 1 per key / 10 min
  lastAlert.set(key, now);
  console.error(`🚨 [live-casino] ${text}`);
  try {
    const { notifyTelegram } = require('./telegramNotify');
    Promise.resolve(notifyTelegram(`🚨 Live Casino: ${text}`)).catch(() => {});
  } catch (_) { /* optional */ }
}

function handleApiAlert(err) {
  if (err instanceof LiveApiError && err.action === 'admin_alert') {
    alertAdmins(`code_${err.code}`, `${err.code} ${err.info.message} (${err.method})`);
  }
}

// ==================== ids & credentials ====================

function newTransferNo(direction) {
  // ≤ 50 chars, [A-Za-z0-9] only: LV + I/O + 13-digit ms + 16 hex = 32 chars
  return `LV${direction === 'in' ? 'I' : 'O'}${Date.now()}${crypto.randomBytes(8).toString('hex')}`;
}

function loginNameFor(userId, prefix = api.getConfig().prefix) {
  const id = String(userId);
  const padTo = Math.max(8 - prefix.length, id.length);
  return `${prefix}${id.padStart(padTo, '0')}`;
}

function newPassword() {
  return randomString('ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnpqrstuvwxyz23456789', 16);
}

function sealPassword(pw) {
  return secretBox.isAvailable() ? secretBox.encrypt(pw) : pw;
}

// ==================== accounts ====================

async function getAccount(userId, db = pool) {
  const r = await db.query('SELECT * FROM live_casino_accounts WHERE user_id = $1', [userId]);
  return r.rows[0] || null;
}

/**
 * DB_LIVE_PREFIX changed (new sub-merchant: "游戏账号必须是代理号开头", code 10000) → a stored
 * login name without the prefix can never be created there. Re-key it when that is safe:
 * the account was never created at the provider, or Single Wallet (no money is held there).
 * A transfer-mode account that may hold provider money is left alone (an admin decides).
 */
async function alignLoginName(account, cfg = api.getConfig()) {
  if (!account || !cfg.prefix || String(account.login_name).startsWith(cfg.prefix)) return account;
  if (account.provider_created && cfg.walletMode !== 'single') return account;
  const r = await pool.query(
    `UPDATE live_casino_accounts SET login_name = $2, provider_created = false, updated_at = NOW()
      WHERE id = $1 RETURNING *`,
    [account.id, loginNameFor(account.user_id, cfg.prefix)]
  );
  return r.rows[0] || account;
}

async function storeNewPassword(account) {
  const pw = newPassword();
  await api.resetLoginPassword({ loginName: account.login_name, newPassword: pw });
  await pool.query('UPDATE live_casino_accounts SET login_password_enc = $2, updated_at = NOW() WHERE id = $1', [account.id, sealPassword(pw)]);
  return pw;
}

/** Scenario 1, step 1 — make sure the provider sub-account exists. Returns { account, password }. */
async function ensureAccount(userId) {
  const cfg = api.getConfig();
  let account = await getAccount(userId);

  if (!account) {
    // Persist the credentials FIRST so concurrent first launches use one password.
    await pool.query(
      `INSERT INTO live_casino_accounts (user_id, login_name, login_password_enc, odd_type)
       VALUES ($1, $2, $3, $4) ON CONFLICT (user_id) DO NOTHING`,
      [userId, loginNameFor(userId, cfg.prefix), sealPassword(newPassword()), cfg.oddType]
    );
    account = await getAccount(userId);
  }
  account = await alignLoginName(account, cfg);
  if (account.status === 'suspended') throw new LiveApiError('20008', { method: 'local' });

  let password = secretBox.decrypt(account.login_password_enc);

  if (!account.provider_created) {
    if (!password) password = newPassword();
    try {
      await api.createAccount({ loginName: account.login_name, loginPassword: password, oddType: account.odd_type });
    } catch (err) {
      if (!(err instanceof LiveApiError && err.code === '20000')) { handleApiAlert(err); throw err; }
      // 20000: already exists on the provider (earlier half-finished attempt / restored DB):
      // force the password to the one we hold so later launches cannot hit 20009.
      await api.resetLoginPassword({ loginName: account.login_name, newPassword: password });
    }
    await pool.query(
      `UPDATE live_casino_accounts SET provider_created = true, login_password_enc = $2, updated_at = NOW() WHERE id = $1`,
      [account.id, sealPassword(password)]
    );
    account.provider_created = true;
  } else if (!password) {
    // Encryption key rotated → we can no longer read the stored password. Reset it.
    password = await storeNewPassword(account);
  }
  return { account, password };
}

// ==================== transfer row helpers ====================

async function findByIdempotencyKey(userId, key) {
  if (!key) return null;
  const r = await pool.query('SELECT * FROM live_wallet_transfers WHERE user_id = $1 AND idempotency_key = $2', [userId, key]);
  return r.rows[0] || null;
}

function publicTransfer(t) {
  if (!t) return null;
  return {
    transferNo: t.transfer_no,
    direction: t.direction,
    amount: Number(t.amount),
    status: t.status,
    createdAt: t.created_at,
    resolvedAt: t.resolved_at,
    providerCode: t.status === 'success' ? undefined : (t.provider_code || undefined),
    note: t.status === 'success' || !t.provider_code ? undefined : describeCode(t.provider_code)
  };
}

// অ্যাডমিন প্যানেলের জন্য নির্দিষ্ট ঘর — idempotency_key ও প্রোভাইডারের কাঁচা উত্তর বাদ
const ADMIN_TRANSFER_FIELDS = ['id', 'transfer_no', 'user_id', 'username', 'login_name', 'direction', 'amount', 'provider_amount', 'status', 'source',
  'local_debited', 'local_credited', 'provider_code', 'provider_message', 'check_attempts', 'last_checked_at', 'resolved_at', 'resolved_by', 'created_at', 'updated_at'];
function adminTransfer(t) {
  return t ? Object.fromEntries(ADMIN_TRANSFER_FIELDS.filter((k) => t[k] !== undefined).map((k) => [k, t[k]])) : null;
}

function isUniqueViolation(err, constraint) {
  return err && err.code === '23505' && (!constraint || err.constraint === constraint);
}

/**
 * Run `fn(client, transfer, user)` with users row + transfer row locked, but only if
 * the transfer is still unresolved. Returns the updated transfer or null when
 * somebody else already resolved it.
 */
async function withUnresolvedTransfer(transferId, fn) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const pre = await client.query('SELECT user_id FROM live_wallet_transfers WHERE id = $1', [transferId]);
    if (!pre.rows.length) { await client.query('ROLLBACK'); return null; }
    const userRes = await client.query('SELECT id, coins FROM users WHERE id = $1 FOR UPDATE', [pre.rows[0].user_id]);
    const tRes = await client.query(
      `SELECT * FROM live_wallet_transfers WHERE id = $1 AND status IN ('pending','unknown','manual_review') FOR UPDATE`,
      [transferId]
    );
    if (!tRes.rows.length) { await client.query('ROLLBACK'); return null; }
    const updated = await fn(client, tRes.rows[0], userRes.rows[0]);
    await client.query('COMMIT');
    return updated;
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    throw err;
  } finally {
    client.release();
  }
}

/** Final state: provider executed the transfer. Withdraw → credit main wallet. */
async function markSuccess(transferId, { by = 'api', response = null } = {}) {
  return withUnresolvedTransfer(transferId, async (client, t) => {
    if (t.direction === 'out' && !t.local_credited) {
      await client.query('UPDATE users SET coins = coins + $1 WHERE id = $2', [t.amount, t.user_id]);
      await client.query(
        `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'live_casino_transfer_out', $3)`,
        [t.user_id, t.amount, `Live casino → main wallet (${t.transfer_no})`]
      );
    }
    const r = await client.query(
      `UPDATE live_wallet_transfers
          SET status = 'success', local_credited = (direction = 'out') OR local_credited,
              resolved_at = NOW(), resolved_by = $2, response_payload = COALESCE($3, response_payload), updated_at = NOW()
        WHERE id = $1 RETURNING *`,
      [transferId, by, response ? JSON.stringify(response) : null]
    );
    return r.rows[0];
  });
}

/** Final state: provider did NOT execute. Deposit → refund the local debit. */
async function markFailed(transferId, { by = 'api', code = null, message = null, response = null } = {}) {
  return withUnresolvedTransfer(transferId, async (client, t) => {
    let status = 'failed';
    if (t.direction === 'in' && t.local_debited && !t.local_credited) {
      await client.query('UPDATE users SET coins = coins + $1 WHERE id = $2', [t.amount, t.user_id]);
      await client.query(
        `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'live_casino_refund', $3)`,
        [t.user_id, t.amount, `Live casino deposit not executed — refunded (${t.transfer_no})`]
      );
      status = 'refunded';
    }
    const r = await client.query(
      `UPDATE live_wallet_transfers
          SET status = $2::varchar, local_credited = local_credited OR ($2::varchar = 'refunded'),
              provider_code = COALESCE($4, provider_code), provider_message = COALESCE($5, provider_message),
              resolved_at = NOW(), resolved_by = $3, response_payload = COALESCE($6, response_payload), updated_at = NOW()
        WHERE id = $1 RETURNING *`,
      [transferId, status, by, code, message, response ? JSON.stringify(response) : null]
    );
    return r.rows[0];
  });
}

/** Ambiguous answer → park as `unknown` for verification. */
async function markUnknown(transferId, err) {
  // first §4.6 query no earlier than 30 s after the transfer request (+5 s margin)
  const delaySec = Math.ceil(SETTINGS().queryDelayMs / 1000) + (SETTINGS().queryDelayMs > 0 ? 5 : 0);
  const r = await pool.query(
    `UPDATE live_wallet_transfers
        SET status = 'unknown', provider_code = $2, provider_message = $3,
            next_check_at = GREATEST(NOW(), created_at + make_interval(secs => $4)), updated_at = NOW()
      WHERE id = $1 AND status IN ('pending','unknown') RETURNING *`,
    [transferId, err ? String(err.code) : null, err ? String(err.providerMessage || err.message).slice(0, 500) : null, delaySec]
  );
  return r.rows[0] || null;
}

async function getTransferByNo(no) {
  const r = await pool.query('SELECT * FROM live_wallet_transfers WHERE transfer_no = $1', [no]);
  return r.rows[0] || null;
}

async function getTransferById(id) {
  const r = await pool.query('SELECT * FROM live_wallet_transfers WHERE id = $1', [id]);
  return r.rows[0] || null;
}

// ==================== /transfer/v1 interpretation ====================

/**
 * @returns {'success'|'failed'|'unknown'}
 */
function interpretTransferQuery(result, transfer, now = Date.now()) {
  const s = SETTINGS();
  if (result instanceof LiveApiError) {
    const ageMs = now - new Date(transfer.created_at).getTime();
    if (s.notFoundCodes.includes(result.code) && ageMs >= s.notFoundGraceMs) return 'failed';
    return 'unknown';
  }
  const data = result && result.data;
  if (!data || typeof data !== 'object') return 'unknown';
  const rec = Array.isArray(data) ? data[0] : (data.record || data);
  if (!rec || typeof rec !== 'object') return 'unknown';
  const no = rec.tradeNo || rec.transferNo;
  if (no && String(no) !== transfer.transfer_no) return 'unknown';

  const rawStatus = ['status', 'transferStatus', 'state', 'result', 'orderStatus']
    .map((k) => rec[k]).find((v) => v !== undefined && v !== null);
  if (rawStatus !== undefined) {
    const v = String(rawStatus);
    if (s.successStatuses.includes(v)) return 'success';
    if (s.failedStatuses.includes(v)) return 'failed';
    return 'unknown';
  }
  // No status field: order exists on the provider ledger.
  if (no || rec.amount !== undefined) return s.noStatusMeans === 'success' ? 'success' : 'unknown';
  return 'unknown';
}

/**
 * Verify one unresolved transfer with the provider and settle it.
 * Safe to call from anywhere, any number of times.
 */
async function resolveTransfer(transferOrId, { by = 'transfer_query' } = {}) {
  const t = typeof transferOrId === 'object' ? transferOrId : await getTransferById(transferOrId);
  if (!t || !['pending', 'unknown', 'manual_review'].includes(t.status)) return t;

  // §4.6: querying before 30 s have passed is not allowed — just reschedule
  const age = Date.now() - new Date(t.created_at).getTime();
  if (age < SETTINGS().queryDelayMs) {
    const r = await pool.query(
      `UPDATE live_wallet_transfers SET next_check_at = created_at + make_interval(secs => $2), updated_at = NOW()
        WHERE id = $1 AND status IN ('pending','unknown') RETURNING *`,
      [t.id, Math.ceil(SETTINGS().queryDelayMs / 1000) + 5]
    );
    return r.rows[0] || t;
  }

  let result;
  try {
    result = await api.queryTransfer({ loginName: t.login_name, transferNo: t.transfer_no });
  } catch (err) {
    handleApiAlert(err);
    result = err instanceof LiveApiError ? err : new LiveApiError('NETWORK', { method: 'transfer', cause: err });
  }

  const verdict = interpretTransferQuery(result, t);
  if (verdict === 'success') return (await markSuccess(t.id, { by, response: result.raw || null })) || getTransferById(t.id);
  if (verdict === 'failed') {
    return (await markFailed(t.id, { by, code: result.code, message: result.providerMessage || null, response: result.raw || result.response || null })) || getTransferById(t.id);
  }

  // still unknown → backoff (30s, 60s, 2m … capped 30m) or escalate
  const s = SETTINGS();
  const attempts = (t.check_attempts || 0) + 1;
  const ageMs = Date.now() - new Date(t.created_at).getTime();
  const escalate = attempts >= s.maxCheckAttempts || ageMs >= s.manualAfterMs;
  const delaySec = Math.min(30 * Math.pow(2, Math.min(attempts - 1, 6)), 1800);
  const r = await pool.query(
    `UPDATE live_wallet_transfers
        SET status = CASE WHEN $3 THEN 'manual_review' ELSE 'unknown' END,
            check_attempts = $2, last_checked_at = NOW(),
            next_check_at = NOW() + make_interval(secs => $4),
            provider_code = COALESCE($5, provider_code), updated_at = NOW()
      WHERE id = $1 AND status IN ('pending','unknown') RETURNING *`,
    [t.id, attempts, escalate, delaySec, result instanceof LiveApiError ? result.code : (result && result.code) || null]
  );
  if (escalate && r.rows[0]) {
    alertAdmins(`manual_${t.id}`, `Transfer ${t.transfer_no} (${t.direction}, ${t.amount}, user ${t.user_id}) needs MANUAL review — provider status still unknown after ${attempts} checks.`);
  }
  return r.rows[0] || getTransferById(t.id);
}

// ==================== amounts ====================

function validateAmount(amount, { deposit = false } = {}) {
  const ok = (typeof amount === 'number' && Number.isFinite(amount)) ||
             (typeof amount === 'string' && /^\s*\d+(\.\d{1,2})?\s*$/.test(amount));
  if (!ok) throw userError('Invalid amount.', 400, 'INVALID_AMOUNT');
  const n = round2(amount);
  const s = SETTINGS();
  if (n <= 0) throw userError('Amount must be greater than 0.', 400, 'INVALID_AMOUNT');
  if (n < s.minTransfer) throw userError(`Minimum transfer is ${s.minTransfer}.`, 400, 'AMOUNT_TOO_SMALL');
  if (s.maxTransfer > 0 && n > s.maxTransfer) throw userError(`Maximum transfer is ${s.maxTransfer}.`, 400, 'AMOUNT_TOO_LARGE');
  if (deposit && api.toProvider(n) < api.minDeposit()) {
    // §4.4 minimum deposit per merchant currency (BDT 16 …) — would be refused with 97780
    const minBdt = Math.ceil(api.fromProvider(api.minDeposit()) * 100) / 100 || api.minDeposit();
    throw userError(`Minimum live casino transfer is ${minBdt}.`, 400, 'AMOUNT_TOO_SMALL');
  }
  return n;
}

const moveBusy = () => { throw userError('Another live casino transfer is in progress. Please wait a moment.', 409, 'TRANSFER_IN_PROGRESS'); };

/** Same idempotency key → the first transfer; otherwise run under the player's move lock (services/walletMoveLock.js). */
async function locked(o, run) {
  const existing = await findByIdempotencyKey(o.userId, o.idempotencyKey);
  if (existing) return { transfer: existing, duplicate: true };
  if (o.locked) return run(o);
  return withMoveLock(o.userId, () => run(o), {
    busy: async () => {
      const same = await findByIdempotencyKey(o.userId, o.idempotencyKey);
      return same ? { transfer: same, duplicate: true } : moveBusy();
    }
  });
}

// ==================== Scenario 1 — deposit (main → live) ====================

/**
 * Debit main wallet first, then call provider. Never refunds on an uncertain answer.
 * @returns {{ transfer, mainBalance }}  transfer.status ∈ success | refunded | unknown | manual_review
 */
async function depositToLive(o) {
  if (api.getConfig().walletMode === 'single') throw userError('Transfers are not used in single wallet mode.', 400, 'SINGLE_WALLET_MODE');
  validateAmount(o.amount, { deposit: true });
  return locked(o, depositLocked);
}

async function depositLocked({ userId, amount, idempotencyKey = null, source = 'manual', transferNo: wantedNo = null, _apiCall = null, _credentials = null }) {
  const amt = validateAmount(amount, { deposit: true });
  const existing = await findByIdempotencyKey(userId, idempotencyKey);
  if (existing) return { transfer: existing, duplicate: true };

  // fastGame creates the provider account itself, so it passes its own credentials
  const { account, password } = _credentials || await ensureAccount(userId);
  const transferNo = wantedNo ? api.assertTransferNo(wantedNo) : newTransferNo('in');
  const providerAmount = api.toProvider(amt);

  // ---- step 1: local debit + pending row, atomically ----
  const client = await pool.connect();
  let transfer;
  try {
    await client.query('BEGIN');
    const u = await client.query('SELECT coins FROM users WHERE id = $1 FOR UPDATE', [userId]);
    if (!u.rows.length) throw userError('User not found.', 404, 'USER_NOT_FOUND');
    if (Number(u.rows[0].coins) < amt) throw userError('Insufficient main wallet balance.', 400, 'INSUFFICIENT_FUNDS');

    const ins = await client.query(
      `INSERT INTO live_wallet_transfers (transfer_no, idempotency_key, user_id, login_name, direction, amount, provider_amount, status, source, local_debited, next_check_at)
       VALUES ($1, $2, $3, $4, 'in', $5, $7, 'pending', $6, true, NOW() + INTERVAL '2 minutes') RETURNING *`,
      [transferNo, idempotencyKey, userId, account.login_name, amt, source, providerAmount]
    );
    transfer = ins.rows[0];
    await client.query('UPDATE users SET coins = coins - $1 WHERE id = $2', [amt, userId]);
    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'live_casino_transfer_in', $3)`,
      [userId, -amt, `Main wallet → live casino (${transferNo})`]
    );
    await client.query('COMMIT');
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    if (isUniqueViolation(err, 'uq_live_transfers_idem')) {
      return { transfer: await findByIdempotencyKey(userId, idempotencyKey), duplicate: true };
    }
    if (isUniqueViolation(err, 'uq_live_transfers_one_inflight')) {
      throw userError('Another live casino transfer is in progress. Please wait a moment.', 409, 'TRANSFER_IN_PROGRESS');
    }
    if (isUniqueViolation(err, 'live_wallet_transfers_transfer_no_key')) throw userError('Order id already used.', 409, 'DUPLICATE_ORDER');
    throw err;
  } finally {
    client.release();
  }

  // ---- step 2: provider call ----
  let result = null;
  try {
    result = _apiCall
      ? await _apiCall({ account, password, transferNo, amount: providerAmount })
      : await api.deposit({ loginName: account.login_name, transferNo, amount: providerAmount });
    transfer = (await markSuccess(transfer.id, { by: 'api', response: result.raw })) || await getTransferById(transfer.id);
  } catch (err) {
    transfer = await handleTransferError(transfer, err);
  }
  return { transfer, result };
}

/**
 * Provider answered anything but 200 (or did not answer) on deposit / withdraw / fastGame-with-amount.
 * docs §4.4/§4.5 FAQ: "接口返回业务code非200的情况下，都需要去调用转账交易结果查询接口以保障业务一致性"
 *   → park as `unknown`, verify with §4.6 no earlier than 30 s later (worker), then refund / credit.
 * Exceptions decided without a query:
 *   • never sent (local validation / missing config)
 *   • deposit refused with 97779: deposit is closed during maintenance (§8 maintenance table)
 *     and the order query is closed too, so waiting would only lock the player's money.
 * Throws the original LiveApiError (with .transfer) when the outcome is already a definite failure.
 */
async function handleTransferError(transfer, err) {
  handleApiAlert(err);
  const neverSent = !(err instanceof LiveApiError) ? false : (err.method === 'local-validate' || err.code === 'CONFIG');
  const maintenanceDeposit = err instanceof LiveApiError && err.code === '97779' && transfer.direction === 'in';
  let t;
  if (neverSent || maintenanceDeposit) {
    t = (await markFailed(transfer.id, { by: 'api', code: err.code, message: err.providerMessage, response: err.response })) || await getTransferById(transfer.id);
  } else {
    await markUnknown(transfer.id, err);
    t = SETTINGS().queryDelayMs <= 0
      ? (await resolveTransfer(transfer.id).catch(() => null)) || await getTransferById(transfer.id)
      : await getTransferById(transfer.id);
  }
  if (t && ['failed', 'refunded'].includes(t.status) && err instanceof LiveApiError) {
    err.transfer = publicTransfer(t);
    throw err;
  }
  return t;
}

// ==================== Scenario 3 — withdraw (live → main) ====================

/**
 * @param {number|'all'} amount  'all' = query /balance/v1 and withdraw everything
 * @param {number} [expectedBalance]  move only if the live balance is still exactly this (BDT)
 */
async function withdrawFromLive(o) {
  if (api.getConfig().walletMode === 'single') throw userError('Transfers are not used in single wallet mode.', 400, 'SINGLE_WALLET_MODE');
  return locked(o, withdrawLocked);
}

async function withdrawLocked({ userId, amount = 'all', idempotencyKey = null, source = 'manual', transferNo: wantedNo = null, expectedBalance = null }) {
  const existing = await findByIdempotencyKey(userId, idempotencyKey);
  if (existing) return { transfer: existing, duplicate: true };

  const account = await getAccount(userId);
  if (!account || !account.provider_created) throw userError('No live casino account yet.', 404, 'NO_ACCOUNT');

  // an earlier transfer whose outcome is not known yet may still execute: never stack a withdraw on top of it
  const open = await pool.query("SELECT 1 FROM live_wallet_transfers WHERE user_id = $1 AND status IN ('pending','unknown') LIMIT 1", [userId]);
  if (open.rowCount) moveBusy();

  // exact withdrawable amount from the provider
  const bal = await api.getBalance({ loginName: account.login_name });
  const providerBalance = api.extractBalance(bal.data);
  if (providerBalance === null) throw new LiveApiError('BAD_RESPONSE', { method: 'balance' });
  const liveBalance = api.fromProvider(providerBalance);
  await pool.query('UPDATE live_casino_accounts SET last_known_balance = $2, balance_synced_at = NOW() WHERE id = $1', [account.id, liveBalance]);
  if (expectedBalance !== null && liveBalance !== expectedBalance) return { transfer: null, balanceChanged: true, liveBalance };

  let amt;            // BDT credited to the main wallet
  let providerAmount; // amount sent to the provider
  if (amount === 'all' || amount === undefined || amount === null) {
    providerAmount = floor2(providerBalance);
    amt = api.fromProvider(providerAmount);
    if (amt <= 0) return { transfer: null, nothingToWithdraw: true, liveBalance };
  } else {
    amt = validateAmount(amount);
    providerAmount = api.toProvider(amt);
    if (providerAmount > providerBalance) throw userError('Insufficient live casino balance.', 400, 'INSUFFICIENT_LIVE_BALANCE');
  }

  const transferNo = wantedNo ? api.assertTransferNo(wantedNo) : newTransferNo('out');
  let transfer;
  try {
    const ins = await pool.query(
      `INSERT INTO live_wallet_transfers (transfer_no, idempotency_key, user_id, login_name, direction, amount, provider_amount, status, source, next_check_at)
       VALUES ($1, $2, $3, $4, 'out', $5, $7, 'pending', $6, NOW() + INTERVAL '2 minutes') RETURNING *`,
      [transferNo, idempotencyKey, userId, account.login_name, amt, source, providerAmount]
    );
    transfer = ins.rows[0];
  } catch (err) {
    if (isUniqueViolation(err, 'uq_live_transfers_idem')) return { transfer: await findByIdempotencyKey(userId, idempotencyKey), duplicate: true };
    if (isUniqueViolation(err, 'uq_live_transfers_one_inflight')) {
      throw userError('Another live casino transfer is in progress. Please wait a moment.', 409, 'TRANSFER_IN_PROGRESS');
    }
    if (isUniqueViolation(err, 'live_wallet_transfers_transfer_no_key')) throw userError('Order id already used.', 409, 'DUPLICATE_ORDER');
    throw err;
  }

  let result = null;
  try {
    result = await api.withdraw({ loginName: account.login_name, transferNo, amount: providerAmount });
    transfer = (await markSuccess(transfer.id, { by: 'api', response: result.raw })) || await getTransferById(transfer.id);
  } catch (err) {
    transfer = await handleTransferError(transfer, err);
  }
  return { transfer, result, liveBalanceBefore: liveBalance };
}

// ==================== Scenario 4 — balances ====================

async function getBalances(userId) {
  const u = await pool.query('SELECT coins FROM users WHERE id = $1', [userId]);
  const main = u.rows.length ? Number(u.rows[0].coins) : 0;
  const account = await getAccount(userId);
  const pending = await pool.query(
    `SELECT COALESCE(SUM(amount) FILTER (WHERE direction = 'in'), 0)  AS pending_in,
            COALESCE(SUM(amount) FILTER (WHERE direction = 'out'), 0) AS pending_out
       FROM live_wallet_transfers WHERE user_id = $1 AND status IN ('pending','unknown','manual_review')`,
    [userId]
  );
  const base = {
    main,
    live: null,
    liveAccount: !!(account && account.provider_created),
    pendingIn: Number(pending.rows[0].pending_in),
    pendingOut: Number(pending.rows[0].pending_out)
  };
  if (api.getConfig().walletMode === 'single') return { ...base, walletMode: 'single', live: null };
  if (!base.liveAccount) return { ...base, live: 0 };

  try {
    const bal = await api.getBalance({ loginName: account.login_name });
    const rawLive = api.extractBalance(bal.data);
    const live = rawLive === null ? null : api.fromProvider(rawLive);
    if (live !== null) {
      await pool.query('UPDATE live_casino_accounts SET last_known_balance = $2, balance_synced_at = NOW() WHERE id = $1', [account.id, live]);
    }
    return { ...base, live, stale: false };
  } catch (err) {
    handleApiAlert(err);
    // fall back to the last known value so the UI still renders
    return {
      ...base,
      live: account.last_known_balance === null ? null : Number(account.last_known_balance),
      stale: true,
      syncedAt: account.balance_synced_at,
      errorCode: err.code || null
    };
  }
}

// ==================== referral loss-cycle guard ====================

/**
 * Is money still parked in the player's DB Live wallet (or in flight)?
 * Used by services/referralRewards.js before paying the 0.8% "deposit fully lost"
 * commission: a 0 main balance after a transfer-in is NOT a loss.
 * Refreshes live_casino_accounts.last_known_balance. Fail-closed: if the provider
 * cannot be asked, report held so nothing is paid on a guess.
 * @returns {{ held: boolean, reason?: string, liveBalance?: number }}
 */
async function liveCasinoHold(userId, threshold = 1) {
  const account = await getAccount(userId).catch(() => null);
  if (!account || !account.provider_created) return { held: false };
  const inFlight = await pool.query(
    `SELECT 1 FROM live_wallet_transfers WHERE user_id = $1 AND status IN ('pending','unknown','manual_review') LIMIT 1`, [userId]);
  if (inFlight.rows.length) return { held: true, reason: 'transfer_in_flight' };
  if (!api.isConfigured()) {
    const last = Number(account.last_known_balance || 0);
    return last >= threshold ? { held: true, reason: 'last_known_balance', liveBalance: last } : { held: false, liveBalance: last };
  }
  try {
    const r = await api.getBalance({ loginName: account.login_name });
    const raw = api.extractBalance(r.data);
    if (raw === null) return { held: true, reason: 'live_balance_unknown' };
    const live = api.fromProvider(raw);
    await pool.query('UPDATE live_casino_accounts SET last_known_balance = $2, balance_synced_at = NOW() WHERE id = $1', [account.id, live]);
    return live >= threshold ? { held: true, reason: 'live_balance', liveBalance: live } : { held: false, liveBalance: live };
  } catch (err) {
    if (err instanceof LiveApiError && err.code === '20001') return { held: false, liveBalance: 0 }; // never created at provider
    return { held: true, reason: 'live_balance_unknown' };
  }
}

// ==================== maintenance (cached) ====================

let maintenanceCache = { at: 0, value: null };
async function getMaintenanceStatus() {
  if (Date.now() - maintenanceCache.at < 60 * 1000 && maintenanceCache.value) return maintenanceCache.value;
  let value;
  try {
    const r = await api.checkMaintenance();
    const d = r.data;
    const flag = d && typeof d === 'object'
      ? (d.maintaince ?? d.maintenance ?? d.status ?? d.isMaintenance)
      : d;
    value = { maintenance: ['1', 'true', 'yes'].includes(String(flag).toLowerCase()), raw: d ?? null };
  } catch (err) {
    value = { maintenance: err instanceof LiveApiError && err.code === '97779', error: err.code || 'ERROR' };
  }
  maintenanceCache = { at: Date.now(), value };
  return value;
}

// ==================== Scenario 1 — launch / Scenario 2 — fast start ====================

/** forwardGame with self-healing for 20001 (create) and 20009 (password drift). */
// §4.9 forwardGame is limited to 2 calls / 30 s per player. A player double-tapping a
// table card gets the URL from the last 25 s instead of a 40445 rate-limit error.
const launchCache = new Map();
const LAUNCH_CACHE_MS = 25 * 1000;
function launchCacheKey(userId, p) {
  return [userId, p.gameTypeId || '', p.tableId || '', p.deviceType || '', p.isCompetition || ''].join('|');
}

async function forwardWithRecovery(userId, launchParams) {
  const key = launchCacheKey(userId, launchParams);
  const hit = launchCache.get(key);
  if (hit && Date.now() - hit.at < LAUNCH_CACHE_MS) return hit.result;
  const result = await forwardWithRecoveryUncached(userId, launchParams);
  launchCache.set(key, { at: Date.now(), result });
  if (launchCache.size > 5000) launchCache.delete(launchCache.keys().next().value);
  return result;
}

async function forwardWithRecoveryUncached(userId, launchParams) {
  let { account, password } = await ensureAccount(userId);
  const attempt = () => api.forwardGame({ loginName: account.login_name, loginPassword: password, oddType: account.odd_type, ...launchParams });
  try {
    return await attempt();
  } catch (err) {
    if (err instanceof LiveApiError && err.code === '20001') {
      await pool.query('UPDATE live_casino_accounts SET provider_created = false WHERE id = $1', [account.id]);
      ({ account, password } = await ensureAccount(userId));
      return attempt();
    }
    if (err instanceof LiveApiError && err.code === '20009') {
      password = await storeNewPassword(account);
      return attempt();
    }
    handleApiAlert(err);
    throw err;
  }
}

/**
 * Scenario 1 — account check → optional deposit → forwardGame.
 * @param {object} o { userId, depositAmount?, deviceType?, lang?, tableId?, gameTypeId?, backurl?, idempotencyKey? }
 */
async function launchGame({ userId, depositAmount, idempotencyKey, deviceType, lang, tableId, gameTypeId, backurl, ip }) {
  let transfer = null;
  const cfg = api.getConfig();
  if (cfg.walletMode === 'transfer') await require('./gameBalanceReturn').markLaunched(userId, 'db-live');
  if (cfg.walletMode === 'transfer' && (depositAmount === undefined || depositAmount === null || depositAmount === '')) {
    // Transfer mode: move the whole main wallet in on launch (DB_LIVE_AUTO_TRANSFER=none disables)
    if ((process.env.DB_LIVE_AUTO_TRANSFER || 'all').toLowerCase() === 'all') {
      // the amount is read under the same lock, so a return that is just finishing is counted once
      transfer = await withMoveLock(userId, async () => {
        const u = await pool.query('SELECT coins FROM users WHERE id = $1', [userId]);
        const main = u.rows.length ? floor2(u.rows[0].coins) : 0;
        if (!(main >= envNum('LIVE_MIN_TRANSFER', 1))) return null;
        return (await depositToLive({ userId, amount: main, idempotencyKey, source: 'game_entry', locked: true })).transfer;
      }, { busy: moveBusy });
    }
  }
  if (cfg.walletMode === 'single') depositAmount = undefined; // single wallet: money never leaves our DB
  if (depositAmount !== undefined && depositAmount !== null && Number(depositAmount) > 0) {
    const dep = await depositToLive({ userId, amount: depositAmount, idempotencyKey, source: 'game_entry' });
    transfer = dep.transfer;
  } else if (!transfer) {
    await ensureAccount(userId);
  }
  const r = await forwardWithRecovery(userId, { deviceType, tableId, gameTypeId, backurl, ip });
  return { ...api.extractLaunch(r.data), transfer: publicTransfer(transfer) };
}

/**
 * Scenario 2 — /fastGame/v1 (auto-create + optional transfer + launch).
 * With an amount it is a money call: same debit-first / verify-on-uncertain rules,
 * the transferNo we send is the one /transfer/v1 is queried with.
 */
async function fastLaunch({ userId, amount, idempotencyKey, deviceType, lang, backurl, ip, gameTypeId }) {
  const cfg = api.getConfig();
  // credentials must exist locally (fastGame creates the provider account itself)
  let account = await getAccount(userId);
  if (!account) {
    await pool.query(
      `INSERT INTO live_casino_accounts (user_id, login_name, login_password_enc, odd_type) VALUES ($1,$2,$3,$4) ON CONFLICT (user_id) DO NOTHING`,
      [userId, loginNameFor(userId, cfg.prefix), sealPassword(newPassword()), cfg.oddType]
    );
    account = await getAccount(userId);
  }
  account = await alignLoginName(account, cfg);
  if (account.status === 'suspended') throw new LiveApiError('20008', { method: 'local' });
  let password = secretBox.decrypt(account.login_password_enc);
  if (!password) {
    if (account.provider_created) password = await storeNewPassword(account);
    else {
      password = newPassword();
      await pool.query('UPDATE live_casino_accounts SET login_password_enc = $2 WHERE id = $1', [account.id, sealPassword(password)]);
    }
  }

  if (cfg.walletMode === 'single') amount = undefined; // seamless: no transfer
  else await require('./gameBalanceReturn').markLaunched(userId, 'db-live');
  const markCreated = () => pool.query('UPDATE live_casino_accounts SET provider_created = true, updated_at = NOW() WHERE id = $1', [account.id]);
  const params = { loginName: account.login_name, loginPassword: password, oddType: account.odd_type, deviceType, backurl, ip, gameTypeId };

  if (!(Number(amount) > 0)) {
    let r;
    try {
      r = await api.fastGame(params);
    } catch (e) {
      // §4.2: 91111 "账号或密码错误" — account exists with another password → reset and retry once
      if (!(e instanceof LiveApiError && e.code === '91111' && account.provider_created)) { handleApiAlert(e); throw e; }
      params.loginPassword = await storeNewPassword(account);
      r = await api.fastGame(params);
    }
    await markCreated();
    return { ...api.extractLaunch(r.data), transfer: null };
  }

  let launch = null;
  let transfer;
  const depositArgs = {
    userId, amount, idempotencyKey, source: 'fast_game',
    _credentials: { account, password },
    _apiCall: async ({ transferNo, amount: amt }) => {
      const r = await api.fastGame({ ...params, amount: amt, transferNo });
      launch = api.extractLaunch(r.data);
      // §4.2: data.deposit === "success" is the only proof the transfer happened
      if (!r.data || r.data.deposit !== 'success') {
        throw new LiveApiError('BAD_RESPONSE', { method: 'fastGame', providerMessage: 'fastGame without deposit:"success"' });
      }
      return r;
    }
  };
  try {
    ({ transfer } = await depositToLive(depositArgs));
  } catch (err) {
    // deposit definitely failed (already refunded) — the player can still enter with the URL we got
    if (!err.transfer || !launch) throw err;
    transfer = await getTransferByNo(err.transfer.transferNo);
  }
  await markCreated();
  if (!launch) {
    // transfer outcome was uncertain/failed — still give the player a game URL without moving money
    const r = await forwardWithRecovery(userId, { deviceType, backurl, ip, gameTypeId });
    launch = api.extractLaunch(r.data);
  }
  return { ...launch, transfer: publicTransfer(transfer) };
}

/** Scenario 3 — on game exit: pull everything back to main wallet. */
async function exitAndWithdrawAll(userId, { idempotencyKey } = {}) {
  if (api.getConfig().walletMode === 'single') return { transfer: null, nothingToWithdraw: true, walletMode: 'single' };
  return withdrawFromLive({ userId, amount: 'all', idempotencyKey, source: 'exit' });
}

// ==================== admin ====================

async function adminResolve(transferId, outcome, adminId) {
  const t = await getTransferById(transferId);
  if (!t) throw userError('Transfer not found.', 404, 'NOT_FOUND');
  if (!['pending', 'unknown', 'manual_review'].includes(t.status)) throw userError(`Transfer already ${t.status}.`, 409, 'ALREADY_RESOLVED');
  const by = `admin:${adminId}`;
  if (outcome === 'success') return markSuccess(t.id, { by });
  if (outcome === 'failed') return markFailed(t.id, { by, message: 'resolved manually by admin' });
  throw userError('outcome must be success or failed', 400, 'BAD_OUTCOME');
}

module.exports = {
  PROVIDER,
  ensureAccount, getAccount, loginNameFor, newTransferNo, alignLoginName,
  depositToLive, withdrawFromLive, exitAndWithdrawAll, getBalances,
  launchGame, fastLaunch, getMaintenanceStatus, liveCasinoHold,
  resolveTransfer, interpretTransferQuery, markSuccess, markFailed, markUnknown,
  adminResolve, publicTransfer, adminTransfer, validateAmount, alertAdmins,
  _resetMaintenanceCache: () => { maintenanceCache = { at: 0, value: null }; },
  _clearLaunchCache: () => launchCache.clear()
};
