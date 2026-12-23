// services/dbGaming/esportsSeamless.js
// ---------------------------------------------------------------------------
// DB eSports — Single Wallet (免转), provider → bet420.
// Source: provider API doc (doc.p4x6n.com, screenshots Dec 2026) + provider Q&A.
//
// The provider POSTs to two URLs we register in the eSports merchant back office
// (Merchant Management → domain + API, then ask support to whitelist):
//
//   /wallet-callback/db-esports/balance
//       in:  username, time, sign (+ whatever else they send — all of it is signed)
//       out: { status:"true", data:123.20, message:"success" }
//
//   /wallet-callback/db-esports/transfer
//       in:  username, type, amount (≥ 0.001, ≤ 3 dp), merOrderId (12-32 digits), time (ms), sign [, currency_code]
//       out: { status:"true", code:0, message:"", retry:0, account_balance:200.1 }
//            { status:"false", code:600, message:"insufficient balance", retry:1, account_balance:0 }
//       error codes (doc appendix): 101 missing sign, 600 insufficient balance, 601 user does not exist
//
// Signature (doc §2.3): every parameter except sign, plus key=<DB_ESPORTS_SECRET_KEY>, sorted
// by name, joined "k=v&…", MD5, lowercase. Verified over the exact strings received.
//
// type (doc "单一钱包 → 资金转入转出", v2.2.1): 1 投注扣款 bet deduct, 2 注单结算加款 settlement add,
// 3 注单回滚扣款 settlement rollback deduct, 8 其他扣款 other deduct, 9 其他加款 other add.
// Overridable without code: DB_ESPORTS_SW_DEBIT_TYPES=1,3,8 / DB_ESPORTS_SW_CREDIT_TYPES=2,9.
// time is in MILLISECONDS here and stays the same on a retry of the same request.
//
// Money safety: same as pandaSeamless.js — one Postgres transaction holding the user row
// lock; idempotency row es:<merOrderId> in provider_transactions UNIQUE(provider, provider_tx_id);
// a retried merOrderId returns the stored answer and never moves money twice.
// ---------------------------------------------------------------------------

const crypto = require('crypto');
const { pool } = require('../../db');
const { readConfig, isConfigured } = require('./config');
const idempotency = require('../wallet/idempotency');
const { isFreshTimestamp } = require('../../utils/callbackFreshness');

const PROVIDER_ID = 'db-esports';
const PROVIDER = 'db_esports'; // provider_transactions.provider
const BDT_CODE = '44';

const CODES = { OK: 0, SIGN: 101, LACK_FUND: 600, NO_USER: 601, PARAM: 400, MERCHANT: 403, DUPLICATE: 409, SYSTEM: 500 };

class CallbackError extends Error {
  constructor(code, message, { retry = 0 } = {}) { super(message); this.code = code; this.retry = retry; }
}

const md5 = (s) => crypto.createHash('md5').update(String(s), 'utf8').digest('hex');
const r2 = (n) => Math.round(Number(n) * 100) / 100;
const ceil2 = (n) => Math.ceil(Number(n) * 100 - 1e-9) / 100;
const floor2 = (n) => Math.floor(Number(n) * 100 + 1e-9) / 100;
const str = (v) => (v === undefined || v === null ? '' : String(v));

function cfg() { return readConfig(PROVIDER_ID); }

/** doc §2.3: sort(params − sign + key=secret) → "k=v&…" → md5 lowercase */
function signParams(params, secret) {
  const all = { ...params, key: secret };
  delete all.sign;
  const base = Object.keys(all).filter((k) => str(all[k]) !== '').sort().map((k) => `${k}=${str(all[k])}`).join('&');
  return md5(base);
}

function sameSig(expected, got) {
  const a = Buffer.from(String(expected).toLowerCase());
  const b = Buffer.from(String(got || '').toLowerCase());
  return a.length === b.length && crypto.timingSafeEqual(a, b);
}

/** Query string + body (form or JSON); every value kept as the exact string sent. */
function readParams(query, body) {
  const out = {};
  for (const [k, v] of Object.entries(query || {})) out[k] = Array.isArray(v) ? str(v[0]) : str(v);
  let text = typeof body === 'string' ? body.trim() : '';
  if (body && typeof body === 'object' && !Buffer.isBuffer(body)) {
    for (const [k, v] of Object.entries(body)) out[k] = str(v);
    return out;
  }
  if (!text) return out;
  if (text.startsWith('{')) {
    // quote long integers (merOrderId is 20-32 digits) before JSON.parse so they stay exact
    const safe = text.replace(/([:\[,]\s*)(-?\d{16,})(?=\s*[,}\]])/g, '$1"$2"');
    let obj;
    try { obj = JSON.parse(safe); } catch (_) { throw new CallbackError(CODES.PARAM, 'body is not JSON'); }
    for (const [k, v] of Object.entries(obj || {})) out[k] = typeof v === 'object' && v !== null ? JSON.stringify(v) : str(v);
    return out;
  }
  for (const [k, v] of new URLSearchParams(text)) out[k] = v;
  return out;
}

function verify(p, c) {
  if (!p.sign) throw new CallbackError(CODES.SIGN, 'missing sign');
  if (!sameSig(signParams(p, c.secretKey), p.sign)) throw new CallbackError(CODES.SIGN, 'wrong signature');
  if (p.time !== undefined && !isFreshTimestamp(p.time)) throw new CallbackError(CODES.SIGN, 'stale timestamp');
  if (p.merchant !== undefined && p.merchant !== '' && String(p.merchant) !== String(c.merchantCode)) {
    throw new CallbackError(CODES.MERCHANT, 'illegal merchant');
  }
  if (!p.username) throw new CallbackError(CODES.PARAM, 'illegal username');
}

async function findPlayer(username, db = pool) {
  const r = await db.query(
    `SELECT a.user_id, a.login_name, a.status, u.coins, u.is_banned, u.self_exclude_until
       FROM dbg_accounts a JOIN users u ON u.id = a.user_id
      WHERE a.provider = $1 AND a.login_name = $2`,
    [PROVIDER_ID, String(username)]
  );
  if (!r.rows.length) throw new CallbackError(CODES.NO_USER, 'username not exist');
  return r.rows[0];
}

const blocked = (p) => p.status === 'suspended' || !!p.is_banned || (p.self_exclude_until && new Date(p.self_exclude_until) > new Date());

// ==================== balance ====================

async function balance(p, c) {
  verify(p, c);
  const player = await findPlayer(p.username);
  // doc: amounts are rounded DOWN to 2 dp
  return { status: 'true', data: floor2(player.coins), message: 'success' };
}

// ==================== transfer ====================

const csvSet = (v, d) => new Set(String(v || d).split(',').map((x) => x.trim()).filter(Boolean));
const TYPE_LABEL = { 1: ['casino_bet', 'বাজি'], 2: ['game_play', 'জয়'], 3: ['casino_adjust', 'সেটেলমেন্ট রোলব্যাক'], 8: ['casino_adjust', 'অন্যান্য কাটা'], 9: ['casino_reward', 'অন্যান্য জমা'] };

function direction(type, env = process.env) {
  const t = str(type);
  if (csvSet(env.DB_ESPORTS_SW_DEBIT_TYPES, '1,3,8').has(t)) return 'debit';
  if (csvSet(env.DB_ESPORTS_SW_CREDIT_TYPES, '2,9').has(t)) return 'credit';
  return null;
}

async function transfer(p, c) {
  verify(p, c);
  const orderId = str(p.merOrderId).trim();
  if (!/^\d{12,32}$/.test(orderId)) throw new CallbackError(CODES.PARAM, 'illegal merOrderId');
  const dir = direction(p.type);
  if (!dir) throw new CallbackError(CODES.PARAM, 'illegal type');
  if (p.currency_code && str(p.currency_code) !== BDT_CODE) throw new CallbackError(CODES.PARAM, 'unsupported currency');
  const amt = str(p.amount).trim();
  if (!/^\d+(\.\d{1,3})?$/.test(amt) || !(Number(amt) >= 0.001)) throw new CallbackError(CODES.PARAM, 'illegal amount');
  const bdt = dir === 'debit' ? ceil2(amt) : floor2(amt); // never under-charge / over-pay
  const player = await findPlayer(p.username);
  const txId = `es:${orderId}`;

  const run = async () => {
    const db = await pool.connect();
    try {
      await db.query('BEGIN');
      const u = await db.query('SELECT coins FROM users WHERE id = $1 FOR UPDATE', [player.user_id]);
      let bal = Number(u.rows[0].coins);
      const seen = await db.query('SELECT raw_payload FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2', [PROVIDER, txId]);
      if (seen.rows.length) {
        await db.query('ROLLBACK');
        const raw = seen.rows[0].raw_payload || {};
        if (raw.response) return raw.response;
        throw new CallbackError(CODES.DUPLICATE, 'merOrderId duplicate');
      }
      if (dir === 'debit') {
        if (str(p.type) === '1' && blocked(player)) throw new CallbackError(CODES.MERCHANT, 'login prohibited');
        if (bdt > bal) throw new CallbackError(CODES.LACK_FUND, 'insufficient balance');
      }
      const before = bal;
      const delta = dir === 'debit' ? -bdt : bdt;
      bal = r2(bal + delta);
      await db.query('UPDATE users SET coins = $1 WHERE id = $2', [bal, player.user_id]);
      await db.query('INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,$2,$3,$4)',
        [player.user_id, delta, (TYPE_LABEL[str(p.type)] || [dir === 'debit' ? 'casino_adjust' : 'casino_reward'])[0],
          `DB eSports ${(TYPE_LABEL[str(p.type)] || [null, dir === 'debit' ? 'কাটা' : 'জমা'])[1]}`]);
      const response = { status: 'true', code: CODES.OK, message: '', retry: 0, account_balance: r2(bal) };
      await db.query(
        `INSERT INTO provider_transactions
           (provider, provider_tx_id, user_id, game_id, type, amount, currency, balance_before, balance_after, status, raw_payload)
         VALUES ($1,$2,$3,'esports',$4,$5,'BDT',$6,$7,'completed',$8)`,
        [PROVIDER, txId, player.user_id, dir, bdt, before, bal,
          JSON.stringify({ merOrderId: orderId, type: p.type, amount: amt, dir, bdt, response })]
      );
      await db.query('COMMIT');
      return response;
    } catch (err) {
      try { await db.query('ROLLBACK'); } catch (_) { /* ignore */ }
      throw err;
    } finally {
      db.release();
    }
  };

  try {
    return await run();
  } catch (err) {
    if (idempotency.isDuplicateError(err)) {
      const r = await pool.query('SELECT raw_payload FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2', [PROVIDER, txId]);
      const raw = r.rows[0] && r.rows[0].raw_payload;
      if (raw && raw.response) return raw.response;
    }
    throw err;
  }
}

// ==================== dispatch ====================

const HANDLERS = { balance, transfer };

/** @returns {Promise<{ response: object, params: object }>} */
async function handle(action, query, body) {
  let p = {};
  try {
    p = readParams(query, body);
    const c = cfg();
    // The provider calls the transfer URL with balance parameters only (username, time, sign —
    // no merOrderId/type/amount): answer it as a balance query. Read-only, no money moves.
    if (action === 'transfer' && !p.merOrderId && !p.type && !p.amount) action = 'balance';
    const fn = HANDLERS[action];
    if (!fn) throw new CallbackError(CODES.PARAM, 'method not allowed');
    if (!isConfigured(c) || c.walletMode !== 'single') throw new CallbackError(CODES.MERCHANT, 'merchant inactivated');
    return { response: await fn(p, c), params: p };
  } catch (err) {
    const known = err instanceof CallbackError;
    if (!known) console.error(JSON.stringify({ svc: 'esports-wallet', action, error: err.message }));
    const code = known ? err.code : CODES.SYSTEM;
    const message = known ? err.message : 'failed';
    const response = action === 'balance'
      ? { status: 'false', data: 0, message }
      : { status: 'false', code, message, retry: known ? err.retry : 1, account_balance: 0 };
    return { response, params: p };
  }
}

module.exports = { handle, signParams, readParams, CODES, PROVIDER, PROVIDER_ID };
