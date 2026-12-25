// services/dbGaming/pandaSeamless.js
// ---------------------------------------------------------------------------
// Panda Sports — Single Wallet (transfer-free mode), provider → bet420.
// Source: provider API doc "Dock PC&H5" (screenshots, Dec 2026) + provider Q&A.
//
// The provider POSTs application/x-www-form-urlencoded to three URLs we register:
//
//   /wallet-callback/panda-sports/balance   "Callback Player Bal" (display only)
//       in:  merchantCode, userName, timestamp, signature
//       sig: md5( md5(merchantCode&userName&timestamp) & key )
//       out: { code:"0000", msg:"success", data:"<balance>", serverTime:"<ms>", status:true }
//
//   /wallet-callback/panda-sports/transfer  "Add/Deduct"
//       in:  userName, bizType, merchantCode, transferId, amount, transferType, orderStr,
//            timestamp, signature [, stoken, secondSettleFlag, ticketId, version]
//       sig: md5( md5(userName&bizType&merchantCode&transferId&amount&transferType&timestamp) & key )
//       transferType 1 = add (credit), 2 = deduct (debit)
//       bizType (doc samples): 1 bet, 2 settlement payout, 3 cancel refund, 5 settlement rollback
//       out: { code:"0000", msg:"success", data:{ balance: 1000.01 } }
//
//   /wallet-callback/panda-sports/status    "Callback Trade" (3-way handshake)
//       in:  merchantCode, transferId, timestamp, status (1 success / 0 fail), msg, orderList
//       no signature in the doc → guarded by the IP allow-list (middleware/walletIpWhitelist.js)
//       and the merchant code. status 0 = the provider failed that add/deduct → we undo ours.
//       out: { msg:"success", code:"0000", serverTime:"<ms>" }
//
// Money direction comes from transferType only, so every bizType (incl. 2nd settlement:
// payout +100, rollback -100, payout +50) works without a per-bizType table.
//
// Money safety (same pattern as services/dbLiveSeamless.js): one Postgres transaction holding
// the user row lock; idempotency rows in provider_transactions UNIQUE(provider, provider_tx_id):
//   pt:<transferId>          the add/deduct (response stored → a retry gets the same answer)
//   pt-status:<transferId>   the Callback Trade result (and any reversal)
//   panda_wallet_closed      status 0 for a transferId we never saw → a late add/deduct is refused
// transferId is ≤ 19 digits: kept as the exact string from the form body, never a JS number.
// Error codes are the doc's "Status Code" table.
// ---------------------------------------------------------------------------

const crypto = require('crypto');
const { pool } = require('../../db');
const { readConfig, isConfigured } = require('./config');
const idempotency = require('../wallet/idempotency');
const { isFreshTimestamp } = require('../../utils/callbackFreshness');

const PROVIDER_ID = 'panda-sports';
const PROVIDER = 'panda_sports'; // provider_transactions.provider

const CODES = {
  OK: '0000',
  PARAM: '1001',
  SIGN: '1003',
  NO_MERCHANT: '2001',
  NO_PLAYER: '2002',
  RESTRICTED: '2004',
  LACK_FUND: '3001',
  BAD_AMOUNT: '6001',
  TRANSFER_INCORRECT: '6002',
  NO_TRANSACTION: '6004',
  SYSTEM: '9001',
  ID_NULL: '9003'
};

class CallbackError extends Error {
  constructor(code, message) { super(message || code); this.code = code; }
}

const md5 = (s) => crypto.createHash('md5').update(String(s), 'utf8').digest('hex');
const r2 = (n) => Math.round(Number(n) * 100) / 100;
const ceil2 = (n) => Math.ceil(Number(n) * 100 - 1e-9) / 100;
const floor2 = (n) => Math.floor(Number(n) * 100 + 1e-9) / 100;
const str = (v) => (v === undefined || v === null ? '' : String(v));

function cfg() { return readConfig(PROVIDER_ID); }
function key(c = cfg()) { return c.md5Key || c.secretKey; }

/** md5( md5(f1&f2&…) & key ), lowercase — the doc's rule for every callback */
function signFields(values, k = key()) {
  return md5(`${md5(values.map(str).join('&'))}&${k}`);
}

function sameSig(expected, got) {
  const a = Buffer.from(String(expected).toLowerCase());
  const b = Buffer.from(String(got || '').toLowerCase());
  return a.length === b.length && crypto.timingSafeEqual(a, b);
}

/** Parse the raw form body; every value stays a string (19-digit ids exact). */
function parseForm(body) {
  if (body && typeof body === 'object') {
    const o = {};
    for (const [k, v] of Object.entries(body)) o[k] = Array.isArray(v) ? str(v[0]) : str(v);
    return o;
  }
  return Object.fromEntries(new URLSearchParams(String(body || '')));
}

function checkMerchant(p, c) {
  if (!p.merchantCode) throw new CallbackError(CODES.PARAM, 'merchantCode is required');
  if (String(p.merchantCode) !== String(c.merchantCode)) throw new CallbackError(CODES.NO_MERCHANT, 'no merchant');
}

function parseAmount(v) {
  const s = str(v).trim();
  if (!/^\d+(\.\d+)?$/.test(s)) throw new CallbackError(CODES.BAD_AMOUNT, 'invalid amount');
  const n = Number(s);
  if (!Number.isFinite(n) || n <= 0) throw new CallbackError(CODES.BAD_AMOUNT, 'invalid amount');
  return n;
}

async function findPlayer(userName, db = pool) {
  if (!userName) throw new CallbackError(CODES.PARAM, 'userName is required');
  const r = await db.query(
    `SELECT a.user_id, a.login_name, a.status, u.coins, u.is_banned, u.self_exclude_until
       FROM dbg_accounts a JOIN users u ON u.id = a.user_id
      WHERE a.provider = $1 AND a.login_name = $2`,
    [PROVIDER_ID, String(userName)]
  );
  if (!r.rows.length) throw new CallbackError(CODES.NO_PLAYER, 'no player');
  return r.rows[0];
}

const blocked = (p) => p.status === 'suspended' || !!p.is_banned || (p.self_exclude_until && new Date(p.self_exclude_until) > new Date());

/** One DB transaction holding the user row lock. */
async function withUser(userId, fn) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const u = await client.query('SELECT coins FROM users WHERE id = $1 FOR UPDATE', [userId]);
    if (!u.rows.length) throw new CallbackError(CODES.NO_PLAYER, 'no player');
    const ctx = {
      db: client,
      balance: Number(u.rows[0].coins),
      async find(txId) {
        const r = await client.query(
          'SELECT id, type, amount, status, raw_payload FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2',
          [PROVIDER, txId]
        );
        return r.rows[0] || null;
      },
      async move(delta, ledgerType, description) {
        const d = r2(delta);
        if (d === 0) return;
        ctx.balance = r2(ctx.balance + d);
        await client.query('UPDATE users SET coins = $1 WHERE id = $2', [ctx.balance, userId]);
        await client.query('INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,$2,$3,$4)',
          [userId, d, ledgerType, description]);
      },
      async insert({ txId, type, amount, before, roundId, status = 'completed', raw }) {
        await client.query(
          `INSERT INTO provider_transactions
             (provider, provider_tx_id, round_id, user_id, game_id, type, amount, currency,
              balance_before, balance_after, status, raw_payload)
           VALUES ($1,$2,$3,$4,'sports',$5,$6,'BDT',$7,$8,$9,$10)`,
          [PROVIDER, txId, roundId || null, userId, type, r2(amount), before, ctx.balance, status, raw ? JSON.stringify(raw) : null]
        );
      }
    };
    const out = await fn(ctx);
    await client.query('COMMIT');
    return out;
  } catch (err) {
    try { await client.query('ROLLBACK'); } catch (_) { /* ignore */ }
    throw err;
  } finally {
    client.release();
  }
}

/** A parallel duplicate lost the UNIQUE race → answer with the stored response. */
async function idempotent(userId, txId, fn) {
  try {
    return await withUser(userId, fn);
  } catch (err) {
    if (idempotency.isDuplicateError(err)) {
      const r = await pool.query('SELECT raw_payload FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2', [PROVIDER, txId]);
      const raw = r.rows[0] && r.rows[0].raw_payload;
      if (raw && raw.response) return raw.response;
    }
    throw err;
  }
}

/** ticketId না এলে orderStr-এর একমাত্র বাজির নম্বর, যাতে বাজি আর জয় ইতিহাসে এক সারিতে থাকে। বাজি একাধিক হলে null। */
function soleOrderNo(orderStr) {
  try {
    const list = JSON.parse(orderStr);
    const ids = new Set((Array.isArray(list) ? list : [list]).map((o) => o && o.orderNo).filter(Boolean).map(String));
    return ids.size === 1 ? [...ids][0].slice(0, 100) : null;
  } catch (_) { return null; }
}

const serverTime = () => String(Date.now());

/** Transaction-scoped lock per transferId (shared by /transfer and /status). */
async function lockTransfer(db, transferId) {
  await db.query("SELECT pg_advisory_xact_lock(hashtext('panda-transfer:' || $1))", [transferId]);
}

// ==================== Callback Player Bal ====================

async function balance(p, c) {
  checkMerchant(p, c);
  if (!p.userName || !p.timestamp || !p.signature) throw new CallbackError(CODES.PARAM, 'parm illegal');
  if (!sameSig(signFields([p.merchantCode, p.userName, p.timestamp], key(c)), p.signature)) throw new CallbackError(CODES.SIGN, 'sign fail');
  if (!isFreshTimestamp(p.timestamp)) throw new CallbackError(CODES.SIGN, 'stale timestamp');
  const player = await findPlayer(p.userName);
  return { code: CODES.OK, msg: 'success', data: r2(player.coins).toFixed(2), serverTime: serverTime(), status: true };
}

// ==================== Add/Deduct ====================

const LEDGER = {
  debit: { '1': ['casino_bet', 'বাজি'], '5': ['casino_adjust', 'সেটেলমেন্ট রোলব্যাক'] },
  credit: { '2': ['game_play', 'জয়'], '3': ['casino_rollback', 'বাজি বাতিল ফেরত'] }
};
function ledgerFor(dir, bizType) {
  const hit = LEDGER[dir][String(bizType)];
  if (hit) return hit;
  return dir === 'debit' ? ['casino_adjust', `সমন্বয় (bizType ${bizType})`] : ['casino_reward', `জমা (bizType ${bizType})`];
}

async function transfer(p, c) {
  checkMerchant(p, c);
  const transferId = str(p.transferId).trim();
  if (!transferId) throw new CallbackError(CODES.ID_NULL, "ID can't null");
  if (!/^\d{1,19}$/.test(transferId)) throw new CallbackError(CODES.PARAM, 'transferId must be ≤ 19 digits');
  const signature = p.signature || p.siganature; // the doc's table spells it "siganature"
  if (!p.userName || !p.bizType || !p.transferType || !p.timestamp || !signature) throw new CallbackError(CODES.PARAM, 'parm illegal');
  const expected = signFields([p.userName, p.bizType, p.merchantCode, transferId, p.amount, p.transferType, p.timestamp], key(c));
  if (!sameSig(expected, signature)) throw new CallbackError(CODES.SIGN, 'sign fail');
  if (!isFreshTimestamp(p.timestamp)) throw new CallbackError(CODES.SIGN, 'stale timestamp');

  const dir = p.transferType === '1' ? 'credit' : p.transferType === '2' ? 'debit' : null;
  if (!dir) throw new CallbackError(CODES.TRANSFER_INCORRECT, 'transferType must be 1 or 2');
  const prov = parseAmount(p.amount);
  const bdt = dir === 'debit' ? ceil2(prov) : floor2(prov); // 1:1 BDT; never under-charge / over-pay
  const player = await findPlayer(p.userName);
  const txId = `pt:${transferId}`;
  const [ledgerType, label] = ledgerFor(dir, p.bizType);

  return idempotent(player.user_id, txId, async (ctx) => {
    await lockTransfer(ctx.db, transferId);
    const seen = await ctx.find(txId);
    if (seen) {
      if (seen.raw_payload && seen.raw_payload.response) return seen.raw_payload.response;
      throw new CallbackError(CODES.TRANSFER_INCORRECT, 'duplicate transferId');
    }
    // the provider already reported this transferId as failed (Callback Trade status 0)
    const closed = await ctx.db.query('SELECT 1 FROM panda_wallet_closed WHERE transfer_id = $1', [transferId]);
    if (closed.rows.length) throw new CallbackError(CODES.TRANSFER_INCORRECT, 'transfer already closed');

    if (dir === 'debit') {
      if (p.bizType === '1' && blocked(player)) throw new CallbackError(CODES.RESTRICTED, 'player restricted');
      if (bdt > ctx.balance) throw new CallbackError(CODES.LACK_FUND, 'player lack fund');
    }
    const before = ctx.balance;
    await ctx.move(dir === 'debit' ? -bdt : bdt, ledgerType, `Panda Sports ${label}`);
    const response = { code: CODES.OK, msg: dir === 'debit' ? 'deduct success' : 'add success', data: { balance: r2(ctx.balance) } };
    await ctx.insert({
      txId,
      type: dir === 'debit' ? 'debit' : 'credit',
      amount: bdt,
      before,
      roundId: p.ticketId || soleOrderNo(p.orderStr),
      raw: {
        transferId, bizType: p.bizType, transferType: p.transferType, amount: p.amount, dir, bdt,
        secondSettleFlag: p.secondSettleFlag || null, ticketId: p.ticketId || null,
        orderStr: p.orderStr ? String(p.orderStr).slice(0, 4000) : null, response
      }
    });
    return response;
  });
}

// ==================== Callback Trade ====================

async function status(p, c, meta = {}) {
  checkMerchant(p, c);
  const transferId = str(p.transferId).trim();
  if (!transferId) throw new CallbackError(CODES.ID_NULL, "ID can't null");
  if (!/^\d{1,19}$/.test(transferId)) throw new CallbackError(CODES.PARAM, 'transferId must be digits');
  if (p.status !== '0' && p.status !== '1') throw new CallbackError(CODES.PARAM, 'status must be 0 or 1');
  const ok = { msg: 'success', code: CODES.OK, serverTime: serverTime() };

  // under the same per-transfer lock as /transfer, so the two can never interleave
  const orig = await (async () => {
    const db = await pool.connect();
    try {
      await db.query('BEGIN');
      await lockTransfer(db, transferId);
      const r = await db.query(
        'SELECT user_id, raw_payload, status, created_at FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2',
        [PROVIDER, `pt:${transferId}`]
      );
      const row = r.rows[0] || null;
      if (!row && p.status === '0') {
        // failed before it reached us: remember it so a late add/deduct is refused
        await db.query(
          'INSERT INTO panda_wallet_closed (transfer_id, status) VALUES ($1, $2) ON CONFLICT (transfer_id) DO NOTHING',
          [transferId, p.status]
        );
      }
      await db.query('COMMIT');
      return row;
    } catch (err) {
      try { await db.query('ROLLBACK'); } catch (_) { /* ignore */ }
      throw err;
    } finally {
      db.release();
    }
  })();

  if (!orig) {
    if (p.status === '1') {
      // provider thinks it succeeded but we never applied it → needs a human
      console.error(JSON.stringify({ svc: 'panda-wallet', alert: 'status-1-unknown-transfer', transferId }));
      require('../gameAlerts').alert('money_mismatch', 'panda-sports', { reason: 'status=1 for a transfer we never saw', transferId }, { key: `mm:panda:${transferId}` });
      throw new CallbackError(CODES.NO_TRANSACTION, 'transact no. unexist');
    }
    return ok;
  }

  const userId = orig.user_id;
  const o = orig.raw_payload || {};
  if (p.status === '0' && orig.status === 'reversed') return ok; // idempotent
  if (p.status === '0' && orig.status !== 'completed') {
    require('../gameAlerts').alert('money_mismatch', 'panda-sports',
      { reason: `status=0 for transfer in non-reversible state ${orig.status}`, transferId, userId },
      { key: `mm:panda-state:${transferId}` });
    throw new CallbackError(CODES.NO_TRANSACTION, 'transfer not in a reversible state');
  }
  const ageHours = orig.created_at ? (Date.now() - new Date(orig.created_at).getTime()) / 3600000 : 0;
  if (p.status === '0' && ageHours > 72) {
    require('../gameAlerts').alert('money_mismatch', 'panda-sports',
      { reason: 'late status=0 reversal (>72h)', transferId, userId, ageHours: Math.round(ageHours) },
      { key: `mm:panda-late:${transferId}` });
  }
  let reversalInfo = null;
  try {
    return await withUser(userId, async (ctx) => {
      if (await ctx.find(`pt-status:${transferId}`)) return ok; // already handled
      const before = ctx.balance;
      let reversed = 0;
      let shortfall = 0;
      if (p.status === '0') {
        if (o.dir === 'debit') {
          reversed = Number(o.bdt);
          await ctx.move(reversed, 'casino_rollback', 'Panda Sports ব্যর্থ লেনদেন ফেরত');
        } else if (o.dir === 'credit') {
          reversed = Math.min(Number(o.bdt), ctx.balance);
          shortfall = r2(Number(o.bdt) - reversed);
          await ctx.move(-reversed, 'casino_adjust', 'Panda Sports ব্যর্থ লেনদেন বাতিল');
          if (shortfall > 0) {
            console.error(JSON.stringify({ svc: 'panda-wallet', alert: 'credit-reversal-shortfall', transferId, userId, shortfall }));
            require('../gameAlerts').alert('money_mismatch', 'panda-sports', { reason: 'credit reversal shortfall', transferId, userId, shortfall }, { key: `mm:panda:${transferId}` });
          }
        }
        await ctx.db.query('UPDATE provider_transactions SET status = $3 WHERE provider = $1 AND provider_tx_id = $2',
          [PROVIDER, `pt:${transferId}`, 'reversed']);
      }
      await ctx.insert({
        txId: `pt-status:${transferId}`,
        type: p.status === '1' ? 'status_ok' : 'status_fail',
        amount: reversed,
        before,
        status: p.status === '1' ? 'completed' : 'reversed',
        raw: { transferId, status: p.status, msg: p.msg || null, reversed, shortfall, ip: meta.ip || null }
      });
      if (p.status === '0') reversalInfo = { reversed, shortfall, dir: o.dir };
      return ok;
    });
  } catch (err) {
    if (idempotency.isDuplicateError(err)) return ok;
    throw err;
  } finally {
    if (reversalInfo) {
      const info = reversalInfo; reversalInfo = null;
      require('../gameAlerts').alert('money_mismatch', 'panda-sports',
        { reason: 'status=0 reversal applied', transferId, userId, reversed: info.reversed, shortfall: info.shortfall, ip: meta.ip || null },
        { key: `mm:panda-rev:${transferId}` });
      require('../auditLog').logAdminAction(null, 'SYSTEM', 'PANDA_STATUS_REVERSAL',
        `transferId=${transferId} userId=${userId} dir=${info.dir} reversed=${info.reversed} shortfall=${info.shortfall}`,
        meta.ip || null).catch(() => {});
    }
  }
}

// ==================== dispatch ====================

const HANDLERS = { balance, transfer, status };

/**
 * @param {string} action balance | transfer | status
 * @param {string|object} body raw form body
 * @returns {Promise<{ response: object, params: object }>}
 */
async function handle(action, body, meta = {}) {
  const p = parseForm(body);
  const c = cfg();
  const fn = HANDLERS[action];
  try {
    if (!fn) throw new CallbackError(CODES.PARAM, 'unknown callback');
    if (!isConfigured(c) || c.walletMode !== 'single') throw new CallbackError(CODES.NO_MERCHANT, 'merchant not configured');
    return { response: await fn(p, c, meta), params: p };
  } catch (err) {
    const known = err instanceof CallbackError;
    if (!known) console.error(JSON.stringify({ svc: 'panda-wallet', action, error: err.message }));
    const code = known ? err.code : CODES.SYSTEM;
    const msg = known ? err.message : 'system error';
    const response = action === 'balance'
      ? { code, msg, data: null, serverTime: serverTime(), status: false }
      : action === 'status' ? { code, msg, serverTime: serverTime() } : { code, msg, data: null };
    return { response, params: p };
  }
}

module.exports = { handle, signFields, parseForm, soleOrderNo, CODES, PROVIDER, PROVIDER_ID };
