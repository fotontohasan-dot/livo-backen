// services/dbGaming/slotsSeamless.js
// ---------------------------------------------------------------------------
// DB Slots — Single Wallet callbacks (platform → bet420). Doc "DB多寳电子API接入文档-单一钱包"
// V1.1.9 §4.2.2–4.2.4. Same envelope as our calls (slotsApi.js): agent/timestamp/randno/sign in
// the URL, AES-CBC body. We answer { code, msg, data } in the same AES envelope (seal()). Money is in cents (分).
//
//   /wallet-callback/db-slots/balanceChange     memberId, betId, tradeId, refTradeId, tradeType,
//                                               currency, tradeAmount (cents, ≥ 0), gameId
//        tradeType 1 bet (−; not enough → 10002), 2 payout (+), 3 cancel (undo refTradeId; unknown
//        refTradeId → 1000), 4 activity (+). Idempotent: a repeated tradeId returns the first code
//        with the CURRENT balance. → data { tradeType, tradeAmount, balance }
//        errors 10001 player missing/abnormal, 10002 insufficient, 10003 sign, 10004 internal
//   /wallet-callback/db-slots/queryBalance      memberId → data { balance }   (10101 / 10102 / 10103)
//   /wallet-callback/db-slots/queryOrderStatus  tradeId, tradeType → data { status 1/0, memberId,
//        tradeAmount, tradeId, tradeType }      (10201 not found / 10202 sign / 10203 internal)
//
// Money safety: one Postgres transaction holding the user row lock; idempotency rows in
// provider_transactions (provider 'db_slots'):
//   sl:<tradeId>           the balance change (code + amount stored)
//   sl-void:<refTradeId>   a cancel for a trade we never saw → that trade is refused if it arrives late
// ---------------------------------------------------------------------------

const { pool } = require('../../db');
const { readConfig, isConfigured } = require('./config');
const api = require('./slotsApi');
const idempotency = require('../wallet/idempotency');
const { isFreshTimestamp } = require('../../utils/callbackFreshness');

const PROVIDER_ID = 'db-slots';
const PROVIDER = 'db_slots';

class CbError extends Error { constructor(code, msg) { super(msg); this.code = code; } }

const ERR = {
  balanceChange: { player: 10001, funds: 10002, sign: 10003, internal: 10004 },
  queryBalance: { player: 10101, sign: 10102, internal: 10103 },
  queryOrderStatus: { notFound: 10201, sign: 10202, internal: 10203 }
};

const cents = (bdt) => Math.floor(Math.round(Number(bdt) * 1000) / 10); // BDT → whole cents (down)
const { round2: r2 } = require('../../utils/money'); // পয়সা পর্যন্ত গোল
const str = (v) => (v === undefined || v === null ? '' : String(v));

function cfg() { return readConfig(PROVIDER_ID); }

/** Verify the URL signature and decrypt the body. */
function open(query, body, c, errs) {
  const q = query || {};
  if (String(q.agent || '') !== String(c.merchantCode)) throw new CbError(errs.sign, 'merchant mismatch');
  if (!api.verifySign(q.agent, q.timestamp, c.secretKey, q.sign)) throw new CbError(errs.sign, 'sign error');
  if (!isFreshTimestamp(q.timestamp)) throw new CbError(errs.sign, 'stale timestamp');
  let text;
  try { text = api.decrypt(typeof body === 'string' ? body : '', c.secretKey, c.aesIv); } catch (_) { throw new CbError(errs.sign, 'body could not be decrypted'); }
  try { return api.parseBigJson(text); } catch (_) { throw new CbError(errs.sign, 'body is not JSON'); }
}

async function findPlayer(memberId, errCode, db = pool) {
  if (!memberId) throw new CbError(errCode, 'memberId required');
  const r = await db.query(
    `SELECT a.user_id, a.login_name, a.status, u.coins, u.is_banned, u.self_exclude_until
       FROM dbg_accounts a JOIN users u ON u.id = a.user_id
      WHERE a.provider = $1 AND a.login_name = $2`,
    [PROVIDER_ID, String(memberId)]
  );
  if (!r.rows.length) throw new CbError(errCode, 'player does not exist');
  return r.rows[0];
}
const blocked = (p) => p.status === 'suspended' || !!p.is_banned || (p.self_exclude_until && new Date(p.self_exclude_until) > new Date());

// ==================== queryBalance ====================

async function queryBalance(p) {
  const e = ERR.queryBalance;
  const player = await findPlayer(p.memberId, e.player);
  return { code: api.OK, msg: '操作成功', data: { balance: cents(player.coins) } };
}

// ==================== balanceChange ====================

const LEDGER = { 1: ['casino_bet', 'বাজি'], 2: ['game_play', 'জয়'], 4: ['casino_reward', 'অ্যাক্টিভিটি'] };

async function balanceChange(p, c) {
  const e = ERR.balanceChange;
  const tradeId = str(p.tradeId).trim();
  const tradeType = Number(p.tradeType);
  if (!tradeId || ![1, 2, 3, 4].includes(tradeType)) throw new CbError(e.internal, 'parameter error');
  const amountCents = Number(p.tradeAmount);
  if (!Number.isInteger(amountCents) || amountCents < 0) throw new CbError(e.internal, 'tradeAmount must be a whole number ≥ 0');
  if (p.currency && String(p.currency).toUpperCase() !== String(c.currency || 'BDT').toUpperCase()) throw new CbError(e.internal, 'currency mismatch');
  const player = await findPlayer(p.memberId, e.player);
  const txId = `sl:${tradeId}`;

  const run = async () => {
    const db = await pool.connect();
    try {
      await db.query('BEGIN');
      const u = await db.query('SELECT coins FROM users WHERE id = $1 FOR UPDATE', [player.user_id]);
      let bal = Number(u.rows[0].coins);
      const find = async (id) => (await db.query('SELECT id, type, amount, status, raw_payload FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2', [PROVIDER, id])).rows[0] || null;
      const reply = (code, msg) => ({ code, msg, data: { tradeType, tradeAmount: amountCents, balance: cents(bal) } });

      const seen = await find(txId);
      if (seen) { await db.query('ROLLBACK'); return reply(seen.raw_payload && seen.raw_payload.code ? seen.raw_payload.code : api.OK, '操作成功'); }

      const before = bal;
      const move = async (delta, type, label) => {
        const d = r2(delta);
        if (d === 0) return;
        bal = r2(bal + d);
        await db.query('UPDATE users SET coins = $1 WHERE id = $2', [bal, player.user_id]);
        await db.query('INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,$2,$3,$4)', [player.user_id, d, type, `DB Slots ${label}`]);
      };
      const insert = async (id, type, amountBdt, status, raw) => db.query(
        `INSERT INTO provider_transactions (provider, provider_tx_id, round_id, user_id, game_id, type, amount, currency, balance_before, balance_after, status, raw_payload)
         VALUES ($1,$2,$3,$4,$5,$6,$7,'BDT',$8,$9,$10,$11)`,
        [PROVIDER, id, p.betId ? String(p.betId).slice(0, 200) : null, player.user_id, p.gameId ? String(p.gameId) : 'slots', type, r2(amountBdt), before, bal, status, JSON.stringify(raw)]
      );
      const bdt = amountCents / 100;

      if (tradeType === 3) {
        // cancel: undo refTradeId if it was applied; unknown → success (and remember it)
        const ref = str(p.refTradeId).trim();
        const orig = ref ? await find(`sl:${ref}`) : null;
        let reversed = 0;
        if (orig && orig.status !== 'cancelled' && Number(orig.amount) > 0) {
          const dir = orig.raw_payload && orig.raw_payload.dir;
          if (dir === 'debit') { reversed = Number(orig.amount); await move(reversed, 'casino_rollback', 'বাজি বাতিল ফেরত'); }
          else if (dir === 'credit') {
            reversed = Math.min(Number(orig.amount), bal);
            await move(-reversed, 'casino_adjust', 'জয় বাতিল');
            if (reversed < Number(orig.amount)) {
              console.error(JSON.stringify({ svc: 'slots-wallet', alert: 'cancel-shortfall', tradeId: ref, userId: player.user_id, shortfall: r2(Number(orig.amount) - reversed) }));
              require('../gameAlerts').alert('money_mismatch', 'db-slots', { reason: 'cancel shortfall', tradeId: ref, userId: player.user_id, shortfall: r2(Number(orig.amount) - reversed) }, { key: `mm:slots:${ref}` });
            }
          }
          await db.query('UPDATE provider_transactions SET status = $3 WHERE provider = $1 AND provider_tx_id = $2', [PROVIDER, `sl:${ref}`, 'cancelled']);
        } else if (ref && !orig) {
          await insert(`sl-void:${ref}`, 'void_marker', 0, 'completed', { refTradeId: ref, cancelTradeId: tradeId });
        }
        await insert(txId, 'cancel', reversed, 'completed', { tradeId, tradeType, refTradeId: ref || null, dir: 'cancel', code: api.OK });
        await db.query('COMMIT');
        return reply(api.OK, '操作成功');
      }

      if (await find(`sl-void:${tradeId}`)) throw new CbError(e.internal, 'trade already cancelled');
      const dir = tradeType === 1 ? 'debit' : 'credit';
      if (dir === 'debit') {
        if (blocked(player)) throw new CbError(e.player, 'player account abnormal');
        if (bdt > bal) throw new CbError(e.funds, '余额不足');
      }
      const [ledger, label] = LEDGER[tradeType];
      await move(dir === 'debit' ? -bdt : bdt, ledger, label);
      await insert(txId, dir, bdt, 'completed', { tradeId, tradeType, betId: p.betId || null, dir, amountCents, code: api.OK });
      await db.query('COMMIT');
      return reply(api.OK, '操作成功');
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
      // a parallel copy won → answer like a repeat (first code, current balance)
      const b = await pool.query('SELECT coins FROM users WHERE id = $1', [player.user_id]);
      return { code: api.OK, msg: '操作成功', data: { tradeType, tradeAmount: amountCents, balance: cents(b.rows[0].coins) } };
    }
    throw err;
  }
}

// ==================== queryOrderStatus ====================

async function queryOrderStatus(p) {
  const e = ERR.queryOrderStatus;
  const tradeId = str(p.tradeId).trim();
  const r = await pool.query(
    `SELECT t.raw_payload, a.login_name FROM provider_transactions t
       LEFT JOIN dbg_accounts a ON a.user_id = t.user_id AND a.provider = $3
      WHERE t.provider = $1 AND t.provider_tx_id = $2`,
    [PROVIDER, `sl:${tradeId}`, PROVIDER_ID]
  );
  if (!r.rows.length) throw new CbError(e.notFound, '交易订单不存在');
  const raw = r.rows[0].raw_payload || {};
  return {
    code: api.OK, msg: '操作成功',
    data: { status: 1, memberId: r.rows[0].login_name, tradeAmount: raw.amountCents !== undefined ? raw.amountCents : 0, tradeId, tradeType: Number(raw.tradeType || p.tradeType) }
  };
}

const HANDLERS = { balanceChange, queryBalance, queryOrderStatus };

/**
 * Which interface a decrypted body belongs to, from its fields (§4.2.2–4.2.4):
 * balanceChange carries tradeType + tradeAmount, queryOrderStatus carries tradeId (no amount),
 * queryBalance carries only memberId. null = cannot tell.
 */
function shapeOf(p) {
  if (!p || typeof p !== 'object') return null;
  const has = (k) => p[k] !== undefined && p[k] !== null && p[k] !== '';
  if (has('tradeAmount') && has('tradeType')) return 'balanceChange';
  if (has('tradeId')) return 'queryOrderStatus';
  if (has('memberId')) return 'queryBalance';
  return null;
}

/** @returns {Promise<{ response: object, params: object, action: string }>} */
async function handle(action, query, body) {
  let errs = ERR[action] || ERR.balanceChange;
  let p = {};
  let used = action;
  try {
    const c = cfg();
    if (!HANDLERS[action]) throw new CbError(1001, 'unknown interface');
    if (!isConfigured(c) || c.walletMode !== 'single') throw new CbError(errs.internal || errs.sign, 'merchant not configured');
    p = open(query, body, c, errs);
    // A URL registered under the wrong interface in the platform back office (seen: balance polls
    // posted to /queryOrderStatus) → answer the interface the body actually is.
    const shape = shapeOf(p);
    if (shape && shape !== action) {
      if (process.env.NODE_ENV !== 'test') console.warn(JSON.stringify({ svc: 'slots-wallet', warn: 'url_mismatch', path: action, body: shape }));
      used = shape;
      errs = ERR[used];
    }
    return { response: await HANDLERS[used](p, c), params: p, action: used };
  } catch (err) {
    const known = err instanceof CbError;
    if (!known) console.error(JSON.stringify({ svc: 'slots-wallet', action: used, error: err.message }));
    return { response: { code: known ? err.code : (errs.internal || 1003), msg: known ? err.message : 'internal error' }, params: p, action: used };
  }
}

/**
 * Our answer on the wire. The platform requires Electronic (Slots) callback answers encrypted:
 * Base64(AES-CBC/PKCS5(JSON)) with the same key + IV as its requests, as text/plain.
 * DB_SLOTS_CALLBACK_RESPONSE=plain, or a key/IV we cannot use, → plain JSON.
 * @returns {{ type: string, body: string }}
 */
function seal(response) {
  let c = null;
  try { c = cfg(); } catch (_) { /* unreadable config → plain */ }
  if (c && c.callbackResponse !== 'plain') {
    try { return { type: 'text/plain', body: api.encrypt(response, c.secretKey, c.aesIv) }; } catch (_) { /* key/IV not usable → plain */ }
  }
  return { type: 'application/json', body: JSON.stringify(response) };
}

module.exports = { handle, seal, shapeOf, PROVIDER, PROVIDER_ID };
