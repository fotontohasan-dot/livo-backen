// workers/dbLiveBetSync.js  (DB Live Casino — data API: DB_LIVE_DATA_URL, default https://api-data.obothapi.com)
// ---------------------------------------------------------------------------
// Scenario 5 + 98888 resolver.
//
//   syncBetRecords()           pulls /betRecord/v1 (incremental, default) or
//                              /betHistoryRecord/v1 (LIVE_SYNC_MODE=history),
//                              upserts live_bet_records, decodes cardInfo.
//   applyBetEffects()          settled bets → turnover / VIP / rebate / commission
//                              exactly once (effects_applied_at guard) through the
//                              existing 'provider_wallet_effects' queue job.
//   resolvePendingTransfers()  every `unknown` (or stale `pending`) transfer is
//                              re-checked with /transfer/v1 until resolved or
//                              escalated to manual_review.
//
// Scheduled by services/scheduler.js (jobs live_bet_sync, live_transfer_resolver)
// so it inherits the scheduler's cross-instance advisory lock, retries and
// admin-panel enable/disable. Can also run standalone:
//     node workers/dbLiveBetSync.js           (loop every LIVE_SYNC_INTERVAL_MS)
//     node workers/dbLiveBetSync.js --once
// ---------------------------------------------------------------------------

const { pool } = require('../db');
const api = require('../services/liveCasinoService');
const wallet = require('../services/liveCasinoWallet');
const queue = require('../services/queue');
const { resolveGameKind, parseResult } = require('../utils/liveCardParser');

// docs §5.2 betHistoryRecord rules (all enforced below):
//   • 4 requests / 10 s  → >= 2.6 s between page calls
//   • data has a 30 s delay; endTime > now - 30 s is rejected → lag 40 s
//   • window <= 30 min, matched on the bet's UPDATE time; overlap the previous window by 40 s
//   • only settled, real-money bets are returned; duplicates happen → upsert by id
//   • betRecord/v1 (incremental) is struck through in §1.1 → 'history' is the default
const CFG = () => ({
  mode: (process.env.LIVE_SYNC_MODE || 'history').toLowerCase(),             // history | increment (deprecated)
  overlapMs: Number(process.env.LIVE_SYNC_OVERLAP_MS) || 40 * 1000,
  lagMs: Number(process.env.LIVE_SYNC_LAG_MS) || 40 * 1000,
  maxWindowMs: Math.min(Number(process.env.LIVE_SYNC_MAX_WINDOW_MS) || 30 * 60 * 1000, 30 * 60 * 1000),
  pageDelayMs: Number.isFinite(Number(process.env.LIVE_SYNC_PAGE_DELAY_MS)) && process.env.LIVE_SYNC_PAGE_DELAY_MS !== undefined && process.env.LIVE_SYNC_PAGE_DELAY_MS !== '' ? Number(process.env.LIVE_SYNC_PAGE_DELAY_MS) : 2600,
  initialLookbackMs: Number(process.env.LIVE_SYNC_INITIAL_LOOKBACK_MS) || 60 * 60 * 1000,
  maxPages: Number(process.env.LIVE_SYNC_MAX_PAGES) || 50,
  // §6.1 betStatus: 0 unsettled, 1 settled, 2 cancelled; betFlag: 1 skipped round, 2 cancelled round
  settledStatuses: csv(process.env.LIVE_BET_SETTLED_STATUSES || '1'),
  voidStatuses: csv(process.env.LIVE_BET_VOID_STATUSES || '2'),
  voidFlags: csv(process.env.LIVE_BET_VOID_FLAGS || '1,2')
});
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
function csv(s) { return String(s).split(',').map((x) => x.trim()).filter(Boolean); }

const pick = (o, keys) => { for (const k of keys) if (o[k] !== undefined && o[k] !== null && o[k] !== '') return o[k]; return null; };
const str = (v, max) => (v === null || v === undefined ? null : String(v).slice(0, max));
const num = (v) => (Number.isFinite(Number(v)) ? Math.round(Number(v) * 100) / 100 : 0);
// provider currency → BDT (DB_LIVE_RATE). Identity when the sub-merchant runs in BDT.
const money = (v) => { const n = num(v); return n < 0 ? -api.fromProvider(-n) : api.fromProvider(n); };

// ==================== normalisation ====================

function normalizeBetRecord(rec) {
  const cfg = CFG();
  const betId = pick(rec, ['id', 'betId', 'orderId', 'betOrderNo', 'orderNo']);
  const loginName = pick(rec, ['loginName', 'playerName', 'userName', 'account', 'memberName']);
  if (!betId || !loginName) return null;

  const status = pick(rec, ['betStatus', 'status', 'settleStatus']);
  const settleTime = api.parseProviderDateTime(pick(rec, ['netAt', 'settleTime', 'payoutTime', 'settledAt', 'payTime']));
  const betFlag = pick(rec, ['betFlag']);
  const isVoid = (status !== null && cfg.voidStatuses.includes(String(status))) ||
                 (betFlag !== null && cfg.voidFlags.includes(String(betFlag)));
  const isSettled = !isVoid && ((status !== null && cfg.settledStatuses.includes(String(status))) || !!settleTime);

  const gameTypeId = pick(rec, ['gameTypeId', 'gameType', 'gameId']);
  const gameTypeName = pick(rec, ['gameTypeName', 'gameName', 'gameTypeNameEn']);
  const cardInfo = pick(rec, ['cardInfo', 'judgeResult', 'gameResult', 'result']);
  const kind = resolveGameKind({ gameTypeId, gameTypeName });
  const parsed = cardInfo !== null && kind
    ? parseResult(kind, cardInfo, { blackjackResultMap: rec.blackjackResultMap, patterns: rec.patterns || rec.cardPattern, text: rec.addstr1, points: rec.addstr2 })
    : null;

  const betAmount = money(pick(rec, ['betAmount', 'bet', 'amount']));
  const netAmount = money(pick(rec, ['netAmount', 'winLoss', 'winOrLoss', 'profit']));
  return {
    betId: String(betId),
    loginName: String(loginName),
    gameTypeId: gameTypeId === null ? null : String(gameTypeId),
    gameTypeName: gameTypeName === null ? null : String(gameTypeName).slice(0, 100),
    gameKind: kind,
    tableCode: str(pick(rec, ['tableCode', 'tableId', 'tableName']), 50),
    roundNo: str(pick(rec, ['roundNo', 'round', 'gameRoundId', 'roundId']), 64),
    betPoint: str(pick(rec, ['betPointName', 'betPointId', 'playType', 'betType']), 100),
    betAmount,
    validBetAmount: pick(rec, ['validBetAmount', 'validAmount', 'validBet']) === null ? betAmount : money(pick(rec, ['validBetAmount', 'validAmount', 'validBet'])),
    netAmount,
    payoutAmount: pick(rec, ['payAmount', 'payoutAmount', 'winAmount', 'payout']) === null ? (isSettled ? num(betAmount + netAmount) : 0) : money(pick(rec, ['payAmount', 'payoutAmount', 'winAmount', 'payout'])),
    currency: pick(rec, ['currency']),
    betStatus: status === null ? null : String(status).slice(0, 20),
    isSettled,
    isVoid,
    cardInfo: cardInfo === null ? null : String(cardInfo),
    parsed,
    betTime: api.parseProviderDateTime(pick(rec, ['createdAt', 'betTime', 'createTime', 'betAt'])),
    settleTime,
    raw: rec
  };
}

// নাম বড়-ছোট হাত না মিলিয়ে: DB ছোট হাতে পাঠায় (gl6h8a11), অ্যাকাউন্ট বড় হাতে (GL6H8A11) —
// আগে হুবহু মেলানোয় user_id খালি থাকত, তাই বাজি কখনো হিসাবে গোনা হতো না (ওয়ালেট আগে থেকেই LOWER মেলায়)।
async function upsertBetRecord(n) {
  // আগে গোল হয়ে যাওয়া আইডিতে (String(Number(id))) জমা একই বাজি আসল আইডিতে আনা, যাতে দুবার না গোনা হয়
  const rounded = /^\d{16,}$/.test(n.betId) ? String(Number(n.betId)) : n.betId;
  if (rounded !== n.betId) {
    await pool.query(
      `UPDATE live_bet_records SET bet_id = $1, updated_at = NOW()
        WHERE bet_id = $2 AND LOWER(login_name) = LOWER($3) AND round_no IS NOT DISTINCT FROM $4
          AND bet_point IS NOT DISTINCT FROM $5 AND bet_time IS NOT DISTINCT FROM $6
          AND NOT EXISTS (SELECT 1 FROM live_bet_records x WHERE x.bet_id = $1)`,
      [n.betId, rounded, n.loginName, n.roundNo, n.betPoint, n.betTime]
    );
  }
  const r = await pool.query(
    `INSERT INTO live_bet_records
       (bet_id, user_id, login_name, game_type_id, game_type_name, game_kind, table_code, round_no, bet_point,
        bet_amount, valid_bet_amount, net_amount, payout_amount, currency, bet_status, is_settled, is_void,
        card_info, parsed_result, bet_time, settle_time, raw)
     VALUES ($1, (SELECT user_id FROM live_casino_accounts WHERE LOWER(login_name) = LOWER($2) LIMIT 1), $2, $3, $4, $5, $6, $7, $8,
             $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21)
     ON CONFLICT (bet_id) DO UPDATE SET
        user_id = COALESCE(live_bet_records.user_id, EXCLUDED.user_id),
        game_kind = EXCLUDED.game_kind, bet_amount = EXCLUDED.bet_amount, valid_bet_amount = EXCLUDED.valid_bet_amount,
        net_amount = EXCLUDED.net_amount, payout_amount = EXCLUDED.payout_amount, bet_status = EXCLUDED.bet_status,
        is_settled = EXCLUDED.is_settled, is_void = EXCLUDED.is_void, card_info = EXCLUDED.card_info,
        parsed_result = EXCLUDED.parsed_result, settle_time = EXCLUDED.settle_time, raw = EXCLUDED.raw, updated_at = NOW()
      WHERE live_bet_records.raw IS DISTINCT FROM EXCLUDED.raw
     RETURNING (xmax = 0) AS inserted`,
    [n.betId, n.loginName, n.gameTypeId, n.gameTypeName, n.gameKind, n.tableCode, n.roundNo, n.betPoint,
     n.betAmount, n.validBetAmount, n.netAmount, n.payoutAmount, n.currency, n.betStatus, n.isSettled, n.isVoid,
     n.cardInfo, n.parsed ? JSON.stringify(n.parsed) : null, n.betTime, n.settleTime, JSON.stringify(n.raw)]
  );
  if (!r.rows.length) return 'unchanged';
  return r.rows[0].inserted ? 'inserted' : 'updated';
}

// ==================== cursor ====================

async function readCursor(key) {
  const r = await pool.query('SELECT cursor_time FROM live_sync_state WHERE key = $1', [key]);
  return r.rows[0] && r.rows[0].cursor_time ? new Date(r.rows[0].cursor_time) : null;
}
async function writeCursor(key, cursorTime, status, message) {
  await pool.query(
    `INSERT INTO live_sync_state (key, cursor_time, last_run_at, last_status, last_message, updated_at)
     VALUES ($1, $2, NOW(), $3, $4, NOW())
     ON CONFLICT (key) DO UPDATE SET cursor_time = COALESCE($2, live_sync_state.cursor_time), last_run_at = NOW(),
       last_status = $3, last_message = $4, updated_at = NOW()`,
    [key, cursorTime, status, message ? String(message).slice(0, 500) : null]
  );
}

// ==================== Scenario 5 — bet sync ====================

async function syncBetRecords({ now = new Date() } = {}) {
  if (!api.isConfigured()) return { skipped: true, reason: 'not_configured' };
  const cfg = CFG();
  const key = cfg.mode === 'history' ? 'bet_history' : 'bet_record';
  const fetchPage = cfg.mode === 'history' ? api.getBetHistoryRecords : api.getBetRecordsIncrement;

  const cursor = (await readCursor(key)) || new Date(now.getTime() - cfg.initialLookbackMs);
  const start = new Date(cursor.getTime() - cfg.overlapMs);
  const end = new Date(Math.min(now.getTime() - cfg.lagMs, start.getTime() + cfg.maxWindowMs));
  if (end <= start) return { skipped: true, reason: 'window_not_ready' };

  const stats = { window: [start.toISOString(), end.toISOString()], pages: 0, fetched: 0, inserted: 0, updated: 0, unchanged: 0, skipped: 0 };
  try {
    for (let page = 1; page <= cfg.maxPages; page++) {
      if (page > 1 && cfg.pageDelayMs > 0) await sleep(cfg.pageDelayMs); // 4 req / 10 s
      const res = await fetchPage({ startTime: start, endTime: end, pageIndex: page });
      const { records, totalPages } = api.extractPage(res.data);
      stats.pages = page;
      for (const rec of records) {
        const n = normalizeBetRecord(rec);
        if (!n) { stats.skipped++; continue; }
        stats[await upsertBetRecord(n)]++;
        stats.fetched++;
      }
      if (!records.length || (totalPages && page >= totalPages)) break;
      if (page === cfg.maxPages) throw new Error(`more than ${cfg.maxPages} pages in one window — lower LIVE_SYNC_MAX_WINDOW_MS`);
    }
    await writeCursor(key, end, 'success', `${stats.fetched} records (${stats.inserted} new, ${stats.updated} updated)`);
  } catch (err) {
    // cursor NOT advanced → the same window is retried next run
    await writeCursor(key, null, 'error', `${err.code || ''} ${err.message}`).catch(() => {});
    throw err;
  }
  return stats;
}

// ==================== turnover / VIP / rebate (exactly once) ====================

async function applyBetEffects({ limit = 200, betIds = null } = {}) {
  const rows = (await pool.query(
    `SELECT id, bet_id, user_id, valid_bet_amount, net_amount, payout_amount, is_void
       FROM live_bet_records
      WHERE is_settled = true AND effects_applied_at IS NULL AND user_id IS NOT NULL
        AND ($2::text[] IS NULL OR bet_id = ANY($2::text[]))
      ORDER BY id ASC LIMIT $1`,
    [limit, betIds]
  )).rows;

  let applied = 0;
  for (const b of rows) {
    // claim first (guard against a parallel worker), then enqueue
    const claim = await pool.query(
      'UPDATE live_bet_records SET effects_applied_at = NOW() WHERE id = $1 AND effects_applied_at IS NULL RETURNING id',
      [b.id]
    );
    if (!claim.rowCount || b.is_void || !(Number(b.valid_bet_amount) > 0)) continue;

    const base = { userId: b.user_id, provider: 'live', providerTxId: `live:${b.bet_id}`, category: 'live' };
    const betJob = await queue.enqueue('provider_wallet_effects', { ...base, kind: 'bet', amount: Number(b.valid_bet_amount) });
    if (!betJob) {
      await pool.query('UPDATE live_bet_records SET effects_applied_at = NULL WHERE id = $1', [b.id]); // retry next run
      continue;
    }
    const win = Number(b.net_amount) > 0 ? Number(b.payout_amount) : 0;
    await queue.enqueue('provider_wallet_effects', { ...base, kind: 'win', amount: win });
    applied++;
  }
  return { candidates: rows.length, applied };
}

/**
 * Single-wallet settle callback → bet history row + turnover/VIP/rebate, exactly once.
 * Later bet-sync runs upsert the same bet_id and never re-apply effects.
 */
async function recordSettlement(item) {
  const n = normalizeBetRecord({ betStatus: 'settled', ...item });
  if (!n) return null;
  n.isSettled = !n.isVoid;
  if (!n.settleTime) n.settleTime = new Date();
  await upsertBetRecord(n);
  const fx = await applyBetEffects({ betIds: [n.betId], limit: 1 });
  return { betId: n.betId, applied: fx.applied };
}

// ==================== 98888 / timeout resolver ====================

async function resolvePendingTransfers({ limit = 50 } = {}) {
  if (!api.isConfigured()) return { skipped: true, reason: 'not_configured' };
  const staleMs = Number(process.env.LIVE_TRANSFER_STALE_PENDING_MS) || 2 * 60 * 1000;
  const rows = (await pool.query(
    `SELECT * FROM live_wallet_transfers
      WHERE (status = 'unknown' AND (next_check_at IS NULL OR next_check_at <= NOW()))
         OR (status = 'pending' AND updated_at < NOW() - make_interval(secs => $2))
      ORDER BY created_at ASC LIMIT $1`,
    [limit, Math.round(staleMs / 1000)]
  )).rows;

  const out = { checked: 0, success: 0, failed: 0, refunded: 0, unknown: 0, manual_review: 0 };
  for (const t of rows) {
    let row = t;
    if (t.status === 'pending') {
      // process died mid-request: nobody knows the answer → verify, never assume
      row = await wallet.markUnknown(t.id, { code: 'STALE_PENDING', message: 'in-flight request never completed' });
      if (!row) continue;
    }
    try {
      const res = await wallet.resolveTransfer(row, { by: 'worker' });
      out.checked++;
      if (res && out[res.status] !== undefined) out[res.status]++;
    } catch (err) {
      console.error(`[live-casino] resolve ${t.transfer_no} failed:`, err.message);
    }
  }
  return out;
}

// ==================== standalone runner ====================

async function runOnce() {
  const transfers = await resolvePendingTransfers();
  const bets = await syncBetRecords();
  const effects = await applyBetEffects();
  return { transfers, bets, effects };
}

if (require.main === module) {
  const once = process.argv.includes('--once');
  const interval = Number(process.env.LIVE_SYNC_INTERVAL_MS) || 45000;
  const loop = async () => {
    try { console.log('[live-casino worker]', JSON.stringify(await runOnce())); } catch (e) { console.error('[live-casino worker]', e.message); }
    if (once) { await pool.end().catch(() => {}); return; }
    setTimeout(loop, interval);
  };
  loop();
}

module.exports = { syncBetRecords, applyBetEffects, recordSettlement, resolvePendingTransfers, normalizeBetRecord, upsertBetRecord, runOnce };
