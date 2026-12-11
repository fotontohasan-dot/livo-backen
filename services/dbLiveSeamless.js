// services/dbLiveSeamless.js
// ---------------------------------------------------------------------------
// DB Live Casino — Single Wallet (真人单一钱包API文档), provider → bet420.
//
// Wire format (docs "通用API请求方式"):
//   request   POST JSON { merchantCode, transferNo?, params: "<JSON string>",
//                         signature: UPPER(MD5(params + md5Key)), timestamp }
//             params is the plain JSON text (not encrypted). Encrypted params are
//             still accepted for compatibility (AES with DB_LIVE_SECRET_KEY).
//   response  { code: 200, message, data: "<JSON string>", signature: UPPER(MD5(data + md5Key)) }
//             code ≠ 200 → { code, message } only (no data, no signature).
//   The provider times out after 3 s.
//
// Interfaces (each has its own URL in the merchant back office):
//   §4.1 getBalance       §4.2 getBatchBalance   §4.3 betConfirm   §4.4 betCancel
//   §4.5 gamePayout       §4.6 activityPayout    §4.7 playerbetting §4.8 activityRebate
//
// IDs (transferNo, betId, record id) are 19-digit integers. They exceed JS number
// precision, so the body is parsed with parseJsonSafe(): big integers become RawNum
// objects and are written back as the same bare digits (realBetInfo must be echoed
// "原样" — exactly as sent).
//
// Money safety: every mutation runs in ONE Postgres transaction holding the user row
// lock (SELECT … FOR UPDATE). Idempotency rows live in provider_transactions
// (UNIQUE(provider, provider_tx_id)); a replay returns the response stored with the
// original row, so a retried callback never moves money twice.
//
//   confirm:<transferNo>     betConfirm header (response stored)
//   bet:<betId>              one accepted bet (amount in BDT)
//   cancel:<transferNo>      tombstone: betCancel arrived for an unknown transferNo
//   cancel-bet:<betId>       one bet rolled back (or a 0 tombstone)
//   payout:<transferNo>      gamePayout (response stored)
//   act:<transferNo>         activityPayout DEDUCTION / PAYOUT
//   act-rb:<transferNo>      activityPayout ROLLBACK (shares the deduction's transferNo)
// ---------------------------------------------------------------------------

const { pool } = require('../db');
const api = require('./liveCasinoService');
const idempotency = require('./wallet/idempotency');

const PROVIDER = 'db_live';

// ==================== big-integer-safe JSON ====================

const BIG_MARK = '~#BIGINT#~';

class RawNum {
  constructor(digits) { this.digits = String(digits); }
  toString() { return this.digits; }
  valueOf() { return Number(this.digits); }
  toJSON() { return BIG_MARK + this.digits; }
}

/** Quote integer literals of 16+ digits that sit outside strings. */
function protectBigInts(text) {
  let out = '';
  let i = 0;
  let inStr = false;
  while (i < text.length) {
    const ch = text[i];
    if (inStr) {
      out += ch;
      if (ch === '\\') { out += text[i + 1] || ''; i += 2; continue; }
      if (ch === '"') inStr = false;
      i += 1;
      continue;
    }
    if (ch === '"') { inStr = true; out += ch; i += 1; continue; }
    if (ch === '-' || (ch >= '0' && ch <= '9')) {
      let j = i + 1;
      while (j < text.length && /[0-9.eE+-]/.test(text[j])) j += 1;
      const tok = text.slice(i, j);
      out += /^-?\d{16,}$/.test(tok) ? `"${BIG_MARK}${tok}"` : tok;
      i = j;
      continue;
    }
    out += ch;
    i += 1;
  }
  return out;
}

function parseJsonSafe(text) {
  return JSON.parse(protectBigInts(String(text)), (k, v) =>
    (typeof v === 'string' && v.startsWith(BIG_MARK) ? new RawNum(v.slice(BIG_MARK.length)) : v));
}

/** JSON.stringify that writes RawNum (and revived stored ids) back as bare digits. */
function stringifySafe(value) {
  return JSON.stringify(value).replace(new RegExp(`"${BIG_MARK}(-?\\d+)"`, 'g'), '$1');
}

/** Stored JSONB keeps RawNum as marker strings; turn them back into RawNum. */
function reviveStored(v) {
  if (typeof v === 'string' && v.startsWith(BIG_MARK)) return new RawNum(v.slice(BIG_MARK.length));
  if (Array.isArray(v)) return v.map(reviveStored);
  if (v && typeof v === 'object') { const o = {}; for (const [k, x] of Object.entries(v)) o[k] = reviveStored(x); return o; }
  return v;
}

const idStr = (v) => (v === null || v === undefined || v === '' ? null : String(v));

// ==================== codes & responses ====================

// The single-wallet docs only name 1000 (会员不存在) and 1002 (余额不足); every other
// non-200 code means "failed" to the provider (bet refused / callback retried).
const CODES = {
  OK: 200,
  MEMBER_NOT_FOUND: 1000,
  INSUFFICIENT: 1002,
  PARAM: 90000,
  SIGNATURE: 90001,
  MERCHANT: 90002,
  BLOCKED: 90003,
  CANCELLED: 90004,
  CURRENCY: 90005,
  NOT_CONFIGURED: 90006,
  IP: 90007,
  SYSTEM: 99999
};

class CallbackError extends Error {
  constructor(code, message) { super(message || String(code)); this.code = code; }
}

/** A response already serialised (a replay): sent back byte-for-byte. */
class Serialized { constructor(text) { this.text = text; } }
const replay = (raw) => new Serialized(raw.responseText !== undefined ? raw.responseText : stringifySafe(raw.response));
const store = (response) => ({ response, responseText: stringifySafe(response) });

function okResponse(data, key = api.getConfig().swMd5Key) {
  const text = data instanceof Serialized ? data.text : stringifySafe(data);
  return { code: 200, message: 'Success', data: text, signature: api.md5Sign(text, key) };
}
const failResponse = (code, message) => ({ code, message: message || 'error' });

// ==================== money ====================

const r4 = (n) => Math.round(Number(n) * 10000) / 10000;
const r2 = (n) => Math.round(Number(n) * 100) / 100;
const ceil2 = (n) => Math.ceil(Number(n) * 100 - 1e-9) / 100;
const floor2 = (n) => Math.floor(Number(n) * 100 + 1e-9) / 100;
const rate = () => api.getConfig().rate || 1;
/** provider amount → BDT for a debit (never under-charge) */
const debitBdt = (x) => ceil2(Number(x) / rate());
/** provider amount → BDT for a credit (never over-pay) */
const creditBdt = (x) => floor2(Number(x) / rate());
/** BDT → provider amount (4 dp, the precision the docs allow) */
const toProv = (bdt) => r4(Number(bdt) * rate());

function amount(v, name, { allowNegative = false } = {}) {
  if (v === null || v === undefined || v === '') throw new CallbackError(CODES.PARAM, `${name} is required`);
  const s = String(v).trim();
  if (!/^-?\d+(\.\d+)?$/.test(s)) throw new CallbackError(CODES.PARAM, `${name} is not a number`);
  const n = Number(s);
  if (!Number.isFinite(n) || (!allowNegative && n < 0)) throw new CallbackError(CODES.PARAM, `${name} is invalid`);
  return n;
}

// ==================== envelope ====================

function allowedMerchants() {
  const cfg = api.getConfig();
  const extra = String(process.env.DB_LIVE_CALLBACK_MERCHANT_CODES || '').split(',').map((s) => s.trim()).filter(Boolean);
  return new Set([cfg.merchantCode, ...extra].filter(Boolean).map(String));
}

/**
 * Verify + parse. Accepts the raw request text (preferred: keeps 19-digit ids exact)
 * or an already-parsed object.
 * @returns {{ outer: object, params: any }}
 */
function openEnvelope(bodyTextOrObject) {
  const cfg = api.getConfig();
  let outer;
  if (typeof bodyTextOrObject === 'string') {
    try { outer = parseJsonSafe(bodyTextOrObject); } catch (_) { throw new CallbackError(CODES.PARAM, 'body is not JSON'); }
  } else outer = bodyTextOrObject;
  if (!outer || typeof outer !== 'object' || Array.isArray(outer)) throw new CallbackError(CODES.PARAM, 'body must be a JSON object');
  if (outer.params === undefined || outer.params === null || !outer.signature) throw new CallbackError(CODES.PARAM, 'params and signature are required');
  if (outer.merchantCode !== undefined && !allowedMerchants().has(String(outer.merchantCode))) throw new CallbackError(CODES.MERCHANT, 'merchant mismatch');

  let text;
  let kind = 'object';
  if (typeof outer.params === 'string') {
    text = outer.params;
    kind = 'json';
    const t = text.trim();
    if (!(t.startsWith('{') || t.startsWith('['))) {
      // compatibility: an AES-encrypted params string
      kind = 'encrypted';
      try { text = api.aesDecrypt(text, cfg.aesKey, cfg); } catch (_) { throw new CallbackError(CODES.PARAM, 'params is not JSON'); }
    }
  } else {
    text = stringifySafe(outer.params);
  }
  // The docs disagree on the key (API MD5 key vs the back office's "Single Wallet MD5 key"), and an
  // encrypted params string may be signed as sent. Accept any of these — every candidate still
  // needs one of OUR secret keys — and answer with the key that matched.
  const keys = [...new Set([cfg.swMd5Key, cfg.md5Key].filter(Boolean))];
  const signedTexts = [...new Set([text, typeof outer.params === 'string' ? outer.params : null].filter((v) => v !== null))];
  let key = null;
  for (const k of keys) {
    for (const st of signedTexts) {
      if (api.signatureMatches(api.md5Sign(st, k), String(outer.signature))) { key = k; break; }
    }
    if (key) break;
  }
  if (!key) {
    if (process.env.NODE_ENV !== 'test') {
      console.warn(JSON.stringify({
        svc: 'db-live-callback', warn: 'signature_mismatch', paramsKind: kind, paramsLength: text.length,
        signatureLength: String(outer.signature).length, keysConfigured: keys.length,
        merchantCode: outer.merchantCode !== undefined ? String(outer.merchantCode) : null,
        // what DB Live actually sent (no secret in it: the signature is a one-way hash), so the
        // signing rule can be worked out offline. Truncated; only logged on a mismatch.
        signature: String(outer.signature).slice(0, 64),
        timestamp: outer.timestamp !== undefined ? String(outer.timestamp) : null,
        transferNo: outer.transferNo !== undefined ? String(outer.transferNo) : null,
        params: text.slice(0, 300),
        outerKeys: Object.keys(outer)
      }));
    }
    throw new CallbackError(CODES.SIGNATURE, 'signature verification failed');
  }
  let params;
  try { params = parseJsonSafe(text); } catch (_) { throw new CallbackError(CODES.PARAM, 'params is not JSON'); }
  if (!params || typeof params !== 'object') throw new CallbackError(CODES.PARAM, 'params must be JSON');
  return { outer, params, key };
}

/** Build a provider-style request (used by tests / simulators). */
function sealEnvelope(params, { transferNo, merchantCode } = {}) {
  const cfg = api.getConfig();
  const text = stringifySafe(params);
  const body = { merchantCode: merchantCode || cfg.merchantCode, params: text, signature: api.md5Sign(text, cfg.swMd5Key), timestamp: Date.now() };
  if (transferNo !== undefined) body.transferNo = transferNo;
  return body;
}

/** Verify a response the way the provider does (tests). */
function verifyResponse(resp) {
  if (!resp || resp.code !== 200) return true;
  return api.signatureMatches(api.md5Sign(resp.data, api.getConfig().swMd5Key), resp.signature);
}

// ==================== players ====================

async function findPlayer(loginName, db = pool) {
  if (!loginName) throw new CallbackError(CODES.PARAM, 'loginName is required');
  const r = await db.query(
    `SELECT a.user_id, a.login_name, a.status, u.coins, u.is_banned, u.self_exclude_until
       FROM live_casino_accounts a JOIN users u ON u.id = a.user_id WHERE LOWER(a.login_name) = LOWER($1)`,
    [String(loginName)]
  );
  if (!r.rows.length) throw new CallbackError(CODES.MEMBER_NOT_FOUND, '会员不存在');
  // DB Live sends the account name lower-cased (gl6h8a03 for GL6H8A03): match either case and
  // answer with the name exactly as it was sent.
  return { ...r.rows[0], reply_name: String(loginName) };
}

const playerBlocked = (p) => p.status === 'suspended' || p.is_banned || (p.self_exclude_until && new Date(p.self_exclude_until) > new Date());

function checkCurrency(params) {
  const c = params.currency;
  if (c === undefined || c === null || c === '' || c === '--') return;
  if (String(c).toUpperCase() !== String(api.getConfig().currency || 'BDT').toUpperCase()) {
    throw new CallbackError(CODES.CURRENCY, `currency ${c} does not match merchant currency`);
  }
}

// ==================== locked transaction ====================

/**
 * Run fn inside one DB transaction holding the user row lock.
 * fn(ctx) gets { db, balance, find, insert, move } and returns the response data.
 */
async function withPlayer(userId, fn) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const u = await client.query('SELECT coins FROM users WHERE id = $1 FOR UPDATE', [userId]);
    if (!u.rows.length) throw new CallbackError(CODES.MEMBER_NOT_FOUND, '会员不存在');
    const ctx = {
      db: client,
      balance: Number(u.rows[0].coins),
      find: (txId) => idempotency.findExisting(client, PROVIDER, txId).then(async (row) => {
        if (!row) return null;
        const full = await client.query('SELECT raw_payload FROM provider_transactions WHERE id = $1', [row.id]);
        return { ...row, raw: reviveStored(full.rows[0].raw_payload || {}) };
      }),
      /** record an idempotency row at the current balance (after any move) */
      insert: async ({ txId, type, amountBdt, roundId, gameId, raw, before }) => {
        await client.query(
          `INSERT INTO provider_transactions
             (provider, provider_tx_id, round_id, user_id, game_id, type, amount, currency,
              balance_before, balance_after, status, raw_payload)
           VALUES ($1,$2,$3,$4,$5,$6,$7,'BDT',$8,$9,'completed',$10)`,
          [PROVIDER, txId, roundId || null, userId, gameId || null, type, r2(amountBdt),
            before === undefined ? ctx.balance : before, ctx.balance, raw ? JSON.stringify(raw) : null]
        );
      },
      /** change the balance + ledger (delta in BDT) */
      move: async (delta, ledgerType, description) => {
        const d = r2(delta);
        if (d === 0) return;
        ctx.balance = r2(ctx.balance + d);
        await client.query('UPDATE users SET coins = $1 WHERE id = $2', [ctx.balance, userId]);
        await client.query('INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,$2,$3,$4)',
          [userId, d, ledgerType, description]);
      }
    };
    const data = await fn(ctx);
    await client.query('COMMIT');
    return data;
  } catch (err) {
    try { await client.query('ROLLBACK'); } catch (_) { /* already rolled back */ }
    throw err;
  } finally {
    client.release();
  }
}

/** Run withPlayer; a unique violation means a parallel copy won → replay its stored response. */
async function idempotent(userId, txId, fn) {
  try {
    return await withPlayer(userId, fn);
  } catch (err) {
    if (idempotency.isDuplicateError(err)) {
      const r = await pool.query('SELECT raw_payload FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2', [PROVIDER, txId]);
      const raw = r.rows[0] && reviveStored(r.rows[0].raw_payload || {});
      if (raw && (raw.responseText !== undefined || raw.response)) return replay(raw);
    }
    throw err;
  }
}

const balanceOut = (bdt) => toProv(bdt);

// ==================== §4.1 getBalance ====================

async function getBalance(params) {
  const p = await findPlayer(params.loginName);
  return { loginName: p.reply_name, balance: balanceOut(p.coins) };
}

// ==================== §4.2 getBatchBalance ====================

async function getBatchBalance(params) {
  const names = Array.isArray(params.loginNames) ? params.loginNames.map(String) : null;
  if (!names) throw new CallbackError(CODES.PARAM, 'loginNames must be an array');
  if (names.length > 7) throw new CallbackError(CODES.PARAM, 'at most 7 loginNames');
  const r = await pool.query(
    `SELECT a.login_name, a.status, u.coins, u.is_banned, u.self_exclude_until
       FROM live_casino_accounts a JOIN users u ON u.id = a.user_id WHERE LOWER(a.login_name) = ANY($1::text[])`,
    [names]
  );
  const byName = new Map(r.rows.map((row) => [String(row.login_name).toLowerCase(), row]));
  // unknown account or wrong state → balance 0 (docs §4.2)
  return names.map((n) => {
    const row = byName.get(n.toLowerCase());
    return { loginName: n, balance: row && !playerBlocked(row) ? balanceOut(row.coins) : 0 };
  });
}

// ==================== §4.3 betConfirm ====================

async function betConfirm(params, outer) {
  const transferNo = idStr(params.transferNo !== undefined ? params.transferNo : outer.transferNo);
  if (!transferNo) throw new CallbackError(CODES.PARAM, 'transferNo is required');
  const bets = Array.isArray(params.betInfo) ? params.betInfo : null;
  if (!bets || !bets.length) throw new CallbackError(CODES.PARAM, 'betInfo is required');
  checkCurrency(params);

  const items = bets.map((b) => {
    const betId = idStr(b.betId);
    if (!betId) throw new CallbackError(CODES.PARAM, 'betId is required');
    const prov = amount(b.betAmount, 'betAmount');
    if (prov <= 0) throw new CallbackError(CODES.PARAM, 'betAmount must be positive');
    return { original: b, betId, prov, bdt: debitBdt(prov) };
  });
  if (params.betTotalAmount !== undefined && params.betTotalAmount !== null && params.betTotalAmount !== '') {
    const total = amount(params.betTotalAmount, 'betTotalAmount');
    const sum = r4(items.reduce((s, it) => s + it.prov, 0));
    if (Math.abs(sum - total) > 0.00005) throw new CallbackError(CODES.PARAM, 'betTotalAmount does not match betInfo');
  }

  const player = await findPlayer(params.loginName);
  const roundNo = idStr(params.roundNo);
  const gameTypeId = idStr(params.gameTypeId);
  const txId = `confirm:${transferNo}`;

  return idempotent(player.user_id, txId, async (ctx) => {
    const seen = await ctx.find(txId);
    if (seen) return replay(seen.raw); // retry → the original answer, byte-for-byte
    if (await ctx.find(`cancel:${transferNo}`)) throw new CallbackError(CODES.CANCELLED, 'bet already cancelled');
    if (playerBlocked(player)) throw new CallbackError(CODES.BLOCKED, 'account is suspended');

    // all fit → take all; one bet that does not fit → 余额不足; several → take them in order while they fit
    const totalBdt = r2(items.reduce((s, it) => s + it.bdt, 0));
    let accepted;
    if (totalBdt <= ctx.balance) accepted = items;
    else if (items.length === 1) accepted = [];
    else {
      let left = ctx.balance;
      accepted = items.filter((it) => { if (it.bdt <= left) { left = r2(left - it.bdt); return true; } return false; });
    }
    if (!accepted.length) throw new CallbackError(CODES.INSUFFICIENT, '余额不足');

    const before = ctx.balance;
    for (const it of accepted) {
      // a bet that was cancelled by betId before its confirm arrived
      if (await ctx.find(`cancel-bet:${it.betId}`)) throw new CallbackError(CODES.CANCELLED, `bet ${it.betId} already cancelled`);
      const b0 = ctx.balance;
      await ctx.move(-it.bdt, 'casino_bet', `db_live ${gameTypeId || ''} বাজি`.trim());
      await ctx.insert({
        txId: `bet:${it.betId}`, type: 'bet', amountBdt: it.bdt, roundId: roundNo, gameId: gameTypeId, before: b0,
        raw: { transferNo, betId: it.betId, betPointId: it.original.betPointId, betAmount: it.prov }
      });
    }
    const realBetAmount = r4(accepted.reduce((s, it) => s + it.prov, 0));
    const response = {
      balance: balanceOut(ctx.balance),
      loginName: player.reply_name,
      realBetAmount,
      realBetInfo: accepted.map((it) => it.original)
    };
    await ctx.insert({
      txId, type: 'bet_confirm', amountBdt: r2(accepted.reduce((s, it) => s + it.bdt, 0)), roundId: roundNo, gameId: gameTypeId, before,
      raw: { transferNo, bets: accepted.map((it) => ({ betId: it.betId, prov: it.prov, bdt: it.bdt })), ...store(response) }
    });
    return response;
  });
}

// ==================== §4.4 betCancel ====================

function readPayoutMap(v) {
  if (v === undefined || v === null || v === '') return null;
  let m = v;
  if (typeof m === 'string') { try { m = parseJsonSafe(m); } catch (_) { throw new CallbackError(CODES.PARAM, 'betPayoutMap is not JSON'); } }
  if (typeof m !== 'object' || Array.isArray(m)) throw new CallbackError(CODES.PARAM, 'betPayoutMap must be an object');
  const entries = Object.entries(m).map(([betId, amt]) => ({ betId: String(betId), prov: amount(amt, 'betPayoutMap amount') }));
  return entries.length ? entries : null;
}

async function betCancel(params, outer) {
  const transferNo = idStr(params.transferNo !== undefined ? params.transferNo : outer.transferNo);
  if (!transferNo) throw new CallbackError(CODES.PARAM, 'transferNo is required');
  const map = readPayoutMap(params.betPayoutMap);
  const player = await findPlayer(params.loginName);
  const roundNo = idStr(params.roundNo);
  const gameTypeId = idStr(params.gameTypeId);

  const result = await withPlayer(player.user_id, async (ctx) => {
    const header = await ctx.find(`confirm:${transferNo}`);
    if (!header) {
      // nothing was ever debited for this transferNo → success with 0, and a tombstone
      // so a late betConfirm for it is refused
      if (!(await ctx.find(`cancel:${transferNo}`))) {
        await ctx.insert({ txId: `cancel:${transferNo}`, type: 'cancel_marker', amountBdt: 0, roundId: roundNo, gameId: gameTypeId,
          raw: { transferNo, tombstone: true, betPayoutMap: map } });
      }
      return { rolledBack: 0, betIds: [] };
    }

    const confirmed = new Map((header.raw.bets || []).map((b) => [String(b.betId), b]));
    // no betPayoutMap → every bet of this transferNo; otherwise only the listed bets/amounts
    const targets = map || [...confirmed.values()].map((b) => ({ betId: String(b.betId), prov: null }));
    let rolledBack = 0;
    const betIds = [];
    for (const t of targets) {
      const prior = await ctx.find(`cancel-bet:${t.betId}`);
      if (prior) { rolledBack = r4(rolledBack + Number(prior.raw.prov || 0)); continue; } // already processed → report it
      const bet = confirmed.get(t.betId);
      const betRow = bet ? await ctx.find(`bet:${t.betId}`) : null;
      if (!bet || !betRow || betRow.status !== 'completed') {
        await ctx.insert({ txId: `cancel-bet:${t.betId}`, type: 'cancel_marker', amountBdt: 0, roundId: roundNo, gameId: gameTypeId,
          raw: { transferNo, betId: t.betId, prov: 0, tombstone: true } });
        continue;
      }
      const prov = t.prov === null ? Number(bet.prov) : Math.min(t.prov, Number(bet.prov));
      const bdt = prov >= Number(bet.prov) ? Number(betRow.amount) : Math.min(creditBdt(prov), Number(betRow.amount));
      const b0 = ctx.balance;
      await ctx.move(bdt, 'casino_rollback', `db_live ${gameTypeId || ''} বাজি ফেরত`.trim());
      await ctx.insert({ txId: `cancel-bet:${t.betId}`, type: 'rollback', amountBdt: bdt, roundId: roundNo, gameId: gameTypeId, before: b0,
        raw: { transferNo, betId: t.betId, prov } });
      await ctx.db.query(`UPDATE provider_transactions SET status = 'rolled_back' WHERE provider = $1 AND provider_tx_id = $2`, [PROVIDER, `bet:${t.betId}`]);
      rolledBack = r4(rolledBack + prov);
      betIds.push(t.betId);
    }
    return { rolledBack, betIds, balance: ctx.balance };
  });

  if (result.betIds.length) {
    await pool.query(
      `UPDATE live_bet_records SET is_void = true, is_settled = false, updated_at = NOW()
        WHERE bet_id = ANY($1::text[]) AND effects_applied_at IS NULL`, [result.betIds]
    ).catch(() => {});
  }
  const balance = result.balance !== undefined ? result.balance : Number((await pool.query('SELECT coins FROM users WHERE id = $1', [player.user_id])).rows[0].coins);
  return { balance: balanceOut(balance), rollbackAmount: result.rolledBack, loginName: player.reply_name };
}

// ==================== §4.5 gamePayout ====================

const PAYOUT_TYPES = ['PAYOUT', 'DISCARD', 'CANCEL', 'REPAYOUT', 'CLEAR', 'SURRENDER_PAYOUT'];

async function gamePayout(params, outer) {
  const transferNo = idStr(outer.transferNo !== undefined ? outer.transferNo : params.transferNo);
  if (!transferNo) throw new CallbackError(CODES.PARAM, 'transferNo is required');
  const payoutAmount = amount(params.payoutAmount, 'payoutAmount', { allowNegative: true });
  const transferType = String(params.transferType || 'PAYOUT').toUpperCase();
  checkCurrency(params);
  const player = await findPlayer(params.loginName);
  const roundNo = idStr(params.roundNo);
  const gameTypeId = idStr(params.gameTypeId);
  const txId = `payout:${transferNo}`;

  return idempotent(player.user_id, txId, async (ctx) => {
    const seen = await ctx.find(txId);
    if (seen) return replay(seen.raw);
    const before = ctx.balance;
    let realAmount;
    let badAmount = 0;
    let bdt;
    if (payoutAmount >= 0) {
      bdt = creditBdt(payoutAmount);
      await ctx.move(bdt, 'game_play', `db_live ${gameTypeId || ''} জয় (${transferType})`.trim());
      realAmount = r4(payoutAmount);
    } else {
      // CANCEL / REPAYOUT can take money back; take what is there, the rest is bad debt
      const need = Math.abs(payoutAmount);
      const needBdt = debitBdt(need);
      bdt = Math.min(needBdt, Math.max(0, ctx.balance));
      await ctx.move(-bdt, 'casino_adjust', `db_live ${gameTypeId || ''} ${transferType} সমন্বয়`.trim());
      const takenProv = bdt >= needBdt ? need : Math.min(need, toProv(bdt));
      realAmount = -r4(takenProv);
      badAmount = r4(need - takenProv);
      if (badAmount > 0) {
        await ctx.db.query(
          `INSERT INTO live_bad_debts (user_id, login_name, transfer_no, transfer_type, round_no, payout_amount, deducted, bad_amount, bad_amount_bdt)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) ON CONFLICT (transfer_no) DO NOTHING`,
          [player.user_id, player.login_name, transferNo, transferType, roundNo, payoutAmount, takenProv, badAmount, r2(needBdt - bdt)]
        );
      }
    }
    const response = { realAmount, balance: balanceOut(ctx.balance), loginName: player.reply_name, badAmount };
    await ctx.insert({
      txId, type: payoutAmount >= 0 ? 'win' : 'adjust', amountBdt: bdt, roundId: roundNo, gameId: gameTypeId, before,
      raw: { transferNo, transferType, payoutAmount, betPayoutMap: params.betPayoutMap === undefined ? null : params.betPayoutMap,
        knownType: PAYOUT_TYPES.includes(transferType), ...store(response) }
    });
    if (badAmount > 0) alertBadDebt(player, transferNo, transferType, badAmount);
    return response;
  });
}

function alertBadDebt(player, transferNo, transferType, badAmount) {
  console.warn(JSON.stringify({ svc: 'db-live-callback', event: 'bad_debt', loginName: api.mask(player.login_name), transferNo, transferType, badAmount }));
  require('./gameAlerts').alert('money_mismatch', 'db-live', { reason: 'bad debt (payout reversal larger than balance)', user: api.mask(player.login_name), transferNo, badAmount }, { key: `mm:live:${transferNo}` });
  try {
    const { notifyTelegram } = require('./telegramNotify');
    if (typeof notifyTelegram === 'function') {
      Promise.resolve(notifyTelegram(`⚠️ DB Live bad debt: ${player.login_name} ${transferType} #${transferNo} owes ${badAmount}`)).catch(() => {});
    }
  } catch (_) { /* alerts are best effort */ }
}

// ==================== §4.6 activityPayout ====================

async function activityPayout(params, outer) {
  const transferNo = idStr(outer.transferNo !== undefined ? outer.transferNo : params.transferNo);
  if (!transferNo) throw new CallbackError(CODES.PARAM, 'transferNo is required');
  const amt = amount(params.payoutAmount, 'payoutAmount', { allowNegative: true });
  const payoutType = String(params.payoutType || (amt < 0 ? 'DEDUCTION' : 'PAYOUT')).toUpperCase();
  if (!['DEDUCTION', 'PAYOUT', 'ROLLBACK'].includes(payoutType)) throw new CallbackError(CODES.PARAM, 'unknown payoutType');
  const transferType = idStr(params.transferType);
  checkCurrency(params);
  const player = await findPlayer(params.loginName);
  const txId = payoutType === 'ROLLBACK' ? `act-rb:${transferNo}` : `act:${transferNo}`;

  return idempotent(player.user_id, txId, async (ctx) => {
    const seen = await ctx.find(txId);
    if (seen) return replay(seen.raw);
    const before = ctx.balance;
    let realAmount = 0;
    let bdt = 0;
    let type;

    if (payoutType === 'DEDUCTION') {
      // rollback already came (we answered too late) → this deduction must not happen
      if (await ctx.find(`act-rb:${transferNo}`)) throw new CallbackError(CODES.CANCELLED, 'deduction already rolled back');
      if (playerBlocked(player)) throw new CallbackError(CODES.BLOCKED, 'account is suspended');
      const need = Math.abs(amt);
      bdt = debitBdt(need);
      // no partial success and no bad debt for activity deductions
      if (bdt > ctx.balance) throw new CallbackError(CODES.INSUFFICIENT, '余额不足');
      await ctx.move(-bdt, 'casino_tip', `db_live ${transferType || 'DEDUCTION'}`);
      realAmount = -r4(need);
      type = 'tip';
    } else if (payoutType === 'PAYOUT') {
      bdt = creditBdt(Math.abs(amt));
      await ctx.move(bdt, 'casino_reward', `db_live ${transferType || 'PAYOUT'}`);
      realAmount = r4(Math.abs(amt));
      type = 'activity';
    } else {
      const orig = await ctx.find(`act:${transferNo}`);
      if (orig && orig.type === 'tip' && orig.status === 'completed') {
        bdt = Number(orig.amount);
        await ctx.move(bdt, 'casino_rollback', `db_live ${transferType || 'ROLLBACK'}`);
        await ctx.db.query(`UPDATE provider_transactions SET status = 'rolled_back' WHERE id = $1`, [orig.id]);
        realAmount = r4(Math.abs(Number(orig.raw.payoutAmount || 0)));
      }
      type = orig ? 'rollback' : 'cancel_marker';
    }
    const response = { balance: balanceOut(ctx.balance), realAmount, badAmount: 0, loginName: player.reply_name };
    await ctx.insert({ txId, type, amountBdt: bdt, before, raw: { transferNo, payoutType, transferType, payoutAmount: amt, ...store(response) } });
    return response;
  });
}

// ==================== §4.7 playerbetting ====================

async function playerBetting(params) {
  const head = (params && (params.gamePayout || params.payout)) || params || {};
  const list = Array.isArray(params.bettingRecordList) ? params.bettingRecordList
    : Array.isArray(head.bettingRecordList) ? head.bettingRecordList : [];
  const sync = require('../workers/dbLiveBetSync');
  const betIds = [];
  for (const rec of list) {
    const n = sync.normalizeBetRecord({ loginName: head.loginName, ...rec, id: idStr(rec.id) || idStr(rec.betId) });
    if (!n) continue;
    await sync.upsertBetRecord(n);
    betIds.push(n.betId);
  }
  if (betIds.length) {
    try { await sync.applyBetEffects({ betIds }); } catch (err) {
      // records are stored; the bet-sync job applies effects later
      console.error('[db-live callback] applyBetEffects failed:', err.message);
    }
  }
  return { merchantCode: api.getConfig().merchantCode };
}

// ==================== §4.8 activityRebate ====================

async function activityRebate(params) {
  const list = Array.isArray(params) ? params : Array.isArray(params.list) ? params.list : [params];
  for (const r of list) {
    const detailId = idStr(r.detailId);
    if (!detailId) continue;
    await pool.query(
      `INSERT INTO live_activity_rebates (detail_id, user_id, login_name, activity_type, activity_id, activity_name, reward_amount, created_time, raw)
       VALUES ($1, (SELECT user_id FROM live_casino_accounts WHERE LOWER(login_name) = LOWER($2)), $2, $3, $4, $5, $6, $7, $8)
       ON CONFLICT (detail_id) DO NOTHING`,
      [detailId, idStr(r.loginName), r.activityType === undefined ? null : Number(r.activityType), idStr(r.activityId),
        r.activityName ? String(r.activityName).slice(0, 100) : null, r.rewardAmount === undefined ? null : Number(r.rewardAmount),
        idStr(r.createdTime), stringifySafe(r)]
    );
  }
  return { merchantCode: api.getConfig().merchantCode };
}

// ==================== dispatch ====================

const HANDLERS = { getBalance, getBatchBalance, betConfirm, betCancel, gamePayout, activityPayout, playerbetting: playerBetting, activityRebate };

const ALIASES = {
  getbalance: 'getBalance', balance: 'getBalance',
  getbatchbalance: 'getBatchBalance', batchbalance: 'getBatchBalance',
  betconfirm: 'betConfirm', bet: 'betConfirm',
  betcancel: 'betCancel', cancel: 'betCancel',
  gamepayout: 'gamePayout', payout: 'gamePayout', settle: 'gamePayout',
  activitypayout: 'activityPayout', tip: 'activityPayout',
  playerbetting: 'playerbetting', betting: 'playerbetting',
  activityrebate: 'activityRebate', rebate: 'activityRebate'
};

function resolveAction(name) {
  const n = String(name || '').toLowerCase().replace(/[^a-z]/g, '');
  return ALIASES[n] || null;
}

/** When one URL is registered for every interface: tell them apart by their fields. */
function inferAction(params) {
  if (Array.isArray(params)) return 'activityRebate';
  if (!params || typeof params !== 'object') return null;
  if (Array.isArray(params.loginNames)) return 'getBatchBalance';
  if (Array.isArray(params.betInfo)) return 'betConfirm';
  if (params.bettingRecordList || params.gamePayout) return 'playerbetting';
  if (params.cancelTime !== undefined) return 'betCancel';
  if (params.payoutType !== undefined) return 'activityPayout';
  if (params.payoutAmount !== undefined) return 'gamePayout';
  if (params.detailId !== undefined) return 'activityRebate';
  if (params.loginName !== undefined) return 'getBalance';
  return null;
}

function toCallbackError(err) {
  if (err instanceof CallbackError) return err;
  console.error('[db-live callback] unexpected error:', err && err.stack ? err.stack : err);
  return new CallbackError(CODES.SYSTEM, 'system error');
}

/**
 * One callback. Never throws.
 * @param {string|object} body   raw request text (preferred) or parsed object
 * @param {string} [pathAction]  interface name from the URL
 * @returns {Promise<{response: object, action: string|null, params: any}>}
 */
async function handle(body, pathAction) {
  let env;
  try { env = openEnvelope(body); } catch (err) {
    const e = toCallbackError(err);
    return { response: failResponse(e.code, e.message), action: null, params: null };
  }
  const action = resolveAction(pathAction) || inferAction(env.params);
  if (!action) return { response: failResponse(CODES.PARAM, 'unknown interface'), action: null, params: env.params };
  try {
    const data = await HANDLERS[action](env.params, env.outer);
    return { response: okResponse(data, env.key), action, params: env.params };
  } catch (err) {
    const e = toCallbackError(err);
    return { response: failResponse(e.code, e.message), action, params: env.params };
  }
}

async function handleCallback(body, pathAction) {
  return (await handle(body, pathAction)).response;
}

module.exports = {
  handle, handleCallback, openEnvelope, sealEnvelope, verifyResponse, resolveAction, inferAction,
  parseJsonSafe, stringifySafe, RawNum, CODES, PROVIDER, INTERFACES: Object.keys(HANDLERS)
};
