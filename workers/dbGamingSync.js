// workers/dbGamingSync.js
// ---------------------------------------------------------------------------
// DB Gaming (Panda Sports, DB eSports, DB Slots) background work:
//
//   syncBetRecords()           pull settled bet records window by window (cursor per
//                              provider in dbg_sync_state), upsert by (provider, bet_id)
//   applyBetEffects()          settled, not-void bets → turnover / VIP / cashback / referral
//                              exactly once (effects_applied_at guard) via the existing
//                              'provider_wallet_effects' queue job
//   resolvePendingTransfers()  verify uncertain deposits/withdrawals (services/dbGaming)
//
// Scheduled by services/scheduler.js (jobs dbg_transfer_resolver, dbg_bet_sync).
// Record field names are UNVERIFIED — a tolerant extractor tries the usual names; anything
// that cannot be mapped is still stored in `raw` for audit.
// ---------------------------------------------------------------------------

const { pool } = require('../db');
const dbGaming = require('../services/dbGaming');
const client = require('../services/dbGaming/client');
const effects = require('../services/recordEffects');
const { readConfig } = require('../services/dbGaming/config');

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const pick = (rec, keys) => client.firstDeep(rec, keys);
const numOrNull = (v) => (v === undefined || v === null || v === '' || !Number.isFinite(Number(v)) ? null : Number(v));

function tzMinutes(tz) {
  const m = /^([+-])(\d{2}):?(\d{2})$/.exec(String(tz || '+08:00'));
  return m ? (m[1] === '-' ? -1 : 1) * (Number(m[2]) * 60 + Number(m[3])) : 480;
}

function formatTime(date, cfg) {
  const fmt = (process.env[`${cfg.envPrefix}_SYNC_TIME_FORMAT`] || cfg.syncTimeFormat || 'datetime').toLowerCase();
  if (fmt === 'ms') return date.getTime();
  if (fmt === 's') return Math.floor(date.getTime() / 1000);
  const d = new Date(date.getTime() + tzMinutes(cfg.providerTz) * 60000);
  return d.toISOString().slice(0, 19).replace('T', ' ');
}

function parseTime(v, cfg) {
  if (v === undefined || v === null || v === '') return null;
  if (typeof v === 'number' || /^\d{10,13}$/.test(String(v))) {
    const n = Number(v);
    return new Date(n < 1e12 ? n * 1000 : n);
  }
  const s = String(v).trim();
  if (/[zZ]|[+-]\d{2}:?\d{2}$/.test(s)) { const d = new Date(s); return isNaN(d) ? null : d; }
  const d = new Date(`${s.replace(' ', 'T')}${cfg.providerTz}`);
  return isNaN(d) ? null : d;
}

/** provider record → our row (amounts in BDT). Exported for tests. */
function normalizeRecord(rec, cfg) {
  const betId = pick(rec, ['orderId', 'betId', 'orderNo', 'betOrderNo', 'billNo', 'id']);
  if (betId === undefined) return null;
  const loginName = pick(rec, [cfg.fields.account, 'userName', 'username', 'loginName', 'playerName', 'account', 'memberName']);
  const bet = numOrNull(pick(rec, ['betAmount', 'betMoney', 'stake', 'amount', 'orderAmount']));
  const valid = numOrNull(pick(rec, ['validBetAmount', 'validAmount', 'validBet', 'effectiveBet', 'effectiveAmount', 'validOrderAmount']));
  let payout = numOrNull(pick(rec, ['payoutAmount', 'payout', 'winAmount', 'prize', 'returnAmount', 'settleAmount']));
  let net = numOrNull(pick(rec, ['netAmount', 'winLoss', 'winLose', 'netWin', 'profit', 'profitAmount']));
  if (net === null && payout !== null && bet !== null) net = payout - bet;
  if (payout === null && net !== null && bet !== null) payout = bet + net;
  const status = pick(rec, ['betStatus', 'settleStatus', 'orderStatus', 'status']);
  const st = status === undefined ? '' : String(status).toLowerCase();
  const isVoid = cfg.betVoidStatuses.map((s) => s.toLowerCase()).includes(st);
  const isSettled = isVoid || cfg.betSettledStatuses.map((s) => s.toLowerCase()).includes(st);
  const toBdt = (v) => (v === null ? null : Math.round((cfg.rate === 1 ? v : v / cfg.rate) * 100) / 100);
  return {
    betId: String(betId).slice(0, 100),
    loginName: loginName === undefined ? null : String(loginName).slice(0, 50),
    gameId: (() => { const g = pick(rec, ['gameId', 'gameCode', 'gameType', 'gameName']); return g === undefined ? null : String(g).slice(0, 100); })(),
    betAmount: toBdt(bet),
    validBetAmount: toBdt(valid !== null ? valid : bet),
    payoutAmount: toBdt(payout),
    netAmount: toBdt(net),
    status: st.slice(0, 30) || null,
    isSettled,
    isVoid,
    betTime: parseTime(pick(rec, ['betTime', 'createTime', 'createdAt', 'orderTime']), cfg),
    settleTime: parseTime(pick(rec, ['settleTime', 'updateTime', 'settledAt', 'payoutTime']), cfg),
    raw: rec
  };
}

async function upsertRecords(provider, records) {
  let inserted = 0; let updated = 0;
  for (const r of records) {
    const res = await pool.query(
      `INSERT INTO dbg_bet_records (provider, bet_id, user_id, login_name, game_id, bet_amount, valid_bet_amount, payout_amount, net_amount,
                                    status, is_settled, is_void, bet_time, settle_time, raw)
       VALUES ($1::varchar, $2, (SELECT user_id FROM dbg_accounts WHERE provider = $1::varchar AND login_name = $3::varchar), $3::varchar, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
       ON CONFLICT (provider, bet_id) DO UPDATE SET
         user_id = COALESCE(dbg_bet_records.user_id, EXCLUDED.user_id), -- রেকর্ড আগে এলে পরে অ্যাকাউন্ট মিললে
         valid_bet_amount = EXCLUDED.valid_bet_amount, payout_amount = EXCLUDED.payout_amount, net_amount = EXCLUDED.net_amount,
         status = EXCLUDED.status, is_settled = EXCLUDED.is_settled OR dbg_bet_records.is_settled,
         is_void = EXCLUDED.is_void, settle_time = EXCLUDED.settle_time, raw = EXCLUDED.raw, updated_at = NOW()
       WHERE dbg_bet_records.raw IS DISTINCT FROM EXCLUDED.raw OR dbg_bet_records.user_id IS NULL -- গোনার পরে ফল বদলালে বা বাতিল হলেও ইতিহাস ঠিক থাকে
       RETURNING (xmax = 0) AS inserted`,
      [provider, r.betId, r.loginName, r.gameId, r.betAmount, r.validBetAmount, r.payoutAmount, r.netAmount,
        r.status, r.isSettled, r.isVoid, r.betTime, r.settleTime, JSON.stringify(r.raw)]
    );
    if (res.rows[0]) (res.rows[0].inserted ? inserted++ : updated++);
  }
  return { inserted, updated };
}

async function setState(provider, fields) {
  await pool.query(
    `INSERT INTO dbg_sync_state (provider, cursor_time, last_run_at, last_status, last_message)
     VALUES ($1, $2, NOW(), $3, $4)
     ON CONFLICT (provider) DO UPDATE SET cursor_time = COALESCE($2, dbg_sync_state.cursor_time), last_run_at = NOW(),
       last_status = $3, last_message = $4`,
    [provider, fields.cursor || null, fields.status, fields.message ? String(fields.message).slice(0, 500) : null]
  );
}

/**
 * DB eSports: its own pull API (cursor by last_order_id, sign with interference characters) —
 * services/dbGaming/esportsPull.js. Two feeds, each with its own cursor in dbg_sync_state:
 * 'db-esports' (esports bets) and 'db-esports:ticket' (Hero Summoning).
 */
async function syncEsports(cfg, { fetchImpl, pageDelayMs = 1000 } = {}) {
  const pull = require('../services/dbGaming/esportsPull');
  const out = { provider: cfg.id, fetched: 0, inserted: 0, updated: 0, pages: 0 };
  // doc: end ≤ now − 5 min, window ≤ 30 min, ≤ 90 days back
  const lag = Math.max(cfg.syncLagMs, 5 * 60 * 1000 + 30 * 1000);
  const maxWindow = Math.min(cfg.syncMaxWindowMs, 30 * 60 * 1000);
  const pageSize = Math.min(Math.max(cfg.syncPageSize, 1000), 10000);
  for (const feed of ['bets', 'tickets']) {
    const key = feed === 'bets' ? cfg.id : `${cfg.id}:ticket`;
    const st = (await pool.query('SELECT cursor_time FROM dbg_sync_state WHERE provider = $1', [key])).rows[0];
    const now = Date.now();
    const oldest = now - 89 * 24 * 3600 * 1000;
    let start = st && st.cursor_time
      ? new Date(new Date(st.cursor_time).getTime() - cfg.syncOverlapMs)
      : new Date(now - cfg.syncInitialLookbackMs);
    if (start.getTime() < oldest) start = new Date(oldest);
    const end = new Date(Math.min(start.getTime() + maxWindow, now - lag));
    if (end <= start) continue;
    try {
      const pulledTo = await effects.pullWindow(start, end, cfg.syncOverlapMs, async (until) => {
        let last = '0';
        for (let page = 1; page <= cfg.syncMaxPages; page++) {
          const r = await pull.fetchPage(cfg, feed, { start, end: until, lastOrderId: last, pageSize }, { fetchImpl });
          const rows = r.list.map((x) => pull.normalize(x, feed)).filter(Boolean);
          out.fetched += r.list.length; out.pages += 1;
          const u = await upsertRecords(cfg.id, rows);
          out.inserted += u.inserted; out.updated += u.updated;
          if (r.list.length < pageSize || r.lastOrderId === '0' || r.lastOrderId === last) return true;
          last = r.lastOrderId;
          if (pageDelayMs) await sleep(pageDelayMs);
        }
        return false;
      });
      await setState(key, { cursor: pulledTo, status: 'ok', message: `${feed}: ok` });
    } catch (err) {
      await setState(key, { status: 'error', message: `${err.code || ''} ${err.message || ''}`.trim() });
      out.error = err.code || err.message;
    }
  }
  return out;
}

/** DB Slots record (doc §5.2, money in cents) → dbg_bet_records row. Exported for tests. */
function normalizeSlots(rec) {
  if (!rec || rec.bi === undefined || rec.bi === null) return null;
  const c = (v) => (v === undefined || v === null || v === '' || !Number.isFinite(Number(v)) ? null : Math.round(Number(v)) / 100);
  const bet = c(rec.tb);
  const net = c(rec.mw);
  const isVoid = String(rec.brt) === '4';                 // 4: 取消下注 (transfer-wallet doc)
  const t = (v) => (Number(v) > 0 ? new Date(Number(v) * 1000) : null);
  return {
    betId: String(rec.bi).slice(0, 100),
    loginName: rec.mmi ? String(rec.mmi).slice(0, 50) : null,
    gameId: rec.gi !== undefined ? String(rec.gi).slice(0, 100) : null,
    betAmount: bet,
    validBetAmount: isVoid ? 0 : c(rec.bc),
    payoutAmount: bet === null || net === null ? null : Math.round((bet + net) * 100) / 100,
    netAmount: net,
    status: rec.brt !== undefined ? String(rec.brt).slice(0, 30) : null,
    isSettled: true,                                      // the API returns finished rounds
    isVoid,
    betTime: t(rec.st) || t(rec.bt),
    settleTime: t(rec.et) || t(rec.bt),
    raw: rec
  };
}

/**
 * DB Slots: queryGameOrders on the Bet Info host (slotsApi.js). Window ≤ 30 min, never across a
 * day boundary (Beijing time, UTC+8), ≤ 1 month back; pageNum paging, 1000–10000 per page.
 */
async function syncSlots(cfg, { fetchImpl, pageDelayMs = 2000 } = {}) {
  const slotsApi = require('../services/dbGaming/slotsApi');
  const st = (await pool.query('SELECT cursor_time FROM dbg_sync_state WHERE provider = $1', [cfg.id])).rows[0];
  const now = Date.now();
  const oldest = now - 29 * 24 * 3600 * 1000;
  let start = st && st.cursor_time ? new Date(new Date(st.cursor_time).getTime() - cfg.syncOverlapMs) : new Date(now - cfg.syncInitialLookbackMs);
  if (start.getTime() < oldest) start = new Date(oldest);
  const BJ = 8 * 3600 * 1000;
  const windowEnd = (from) => {
    const nextBjMidnight = Math.floor((from.getTime() + BJ) / 86400000 + 1) * 86400000 - BJ;
    return new Date(Math.min(from.getTime() + Math.min(cfg.syncMaxWindowMs, 30 * 60 * 1000), now - cfg.syncLagMs, nextBjMidnight - 1000));
  };
  let end = windowEnd(start);
  // দিনের সীমায় আটকে যাওয়া রোধ: cursor বেইজিং মধ্যরাতের ঠিক আগে থাকলে overlap বাদ দেওয়া শুরু আবার আগের দিনে
  // পড়ে, আর শেষ আবার মধ্যরাত − ১s — একই জানালা বারবার (আসল সাইটে দুদিন "0 records")। তখন পরের দিনের শুরু থেকে।
  if (st && st.cursor_time && end.getTime() <= new Date(st.cursor_time).getTime()) {
    start = new Date(Math.floor((start.getTime() + BJ) / 86400000 + 1) * 86400000 - BJ);
    end = windowEnd(start);
  }
  if (end <= start) return { provider: cfg.id, skipped: true, reason: 'window_not_ready' };
  const pageSize = Math.min(Math.max(cfg.syncPageSize, 1000), 10000);
  let fetched = 0; let inserted = 0; let updated = 0; let page = 1;
  try {
    const pulledTo = await effects.pullWindow(start, end, cfg.syncOverlapMs, async (until) => {
      for (page = 1; page <= cfg.syncMaxPages; page++) {
        const r = await slotsApi.queryGameOrders(cfg, {
          beginTime: Math.floor(start.getTime() / 1000), endTime: Math.floor(until.getTime() / 1000), pageNum: page, pageSize
        }, { fetchImpl });
        const rows = r.list.map(normalizeSlots).filter(Boolean);
        fetched += r.list.length;
        const u = await upsertRecords(cfg.id, rows);
        inserted += u.inserted; updated += u.updated;
        if (r.list.length < pageSize) return true;
        if (pageDelayMs) await sleep(pageDelayMs);
      }
      return false;
    });
    await setState(cfg.id, { cursor: pulledTo, status: 'ok', message: `${fetched} records` });
    return { provider: cfg.id, fetched, inserted, updated, pages: page };
  } catch (err) {
    await setState(cfg.id, { status: 'error', message: `${err.code || ''} ${err.providerMessage || err.message || ''}`.trim() });
    return { provider: cfg.id, error: err.code || err.message };
  }
}

async function syncProvider(provider, { callImpl = client.call, pageDelayMs = 1000, fetchImpl } = {}) {
  const cfg = readConfig(provider);
  if (!cfg.betSyncEnabled || !cfg.paths.betRecords) return { provider, skipped: true, reason: 'disabled' };
  // the doc-verified DB eSports setup (its own pull API); a generic/legacy setup uses the path below
  if (provider === 'db-esports' && cfg.signMode === 'md5-sorted-inline') return syncEsports(cfg, { fetchImpl, pageDelayMs });
  if (cfg.signMode === 'slots-aes') return syncSlots(cfg, { fetchImpl, pageDelayMs: pageDelayMs ? 2000 : 0 });

  const st = (await pool.query('SELECT cursor_time FROM dbg_sync_state WHERE provider = $1', [provider])).rows[0];
  const now = Date.now();
  const latestEnd = now - cfg.syncLagMs;
  const start = st && st.cursor_time
    ? new Date(new Date(st.cursor_time).getTime() - cfg.syncOverlapMs)
    : new Date(now - cfg.syncInitialLookbackMs);
  const end = new Date(Math.min(start.getTime() + cfg.syncMaxWindowMs, latestEnd));
  if (end <= start) return { provider, skipped: true, reason: 'window_not_ready' };

  let page = 1; let fetched = 0; let inserted = 0; let updated = 0;
  try {
    const pulledTo = await effects.pullWindow(start, end, cfg.syncOverlapMs, async (until) => {
      for (page = 1; page <= cfg.syncMaxPages; page++) {
        const r = await callImpl(cfg, 'betRecords', {
          startTime: formatTime(start, cfg), endTime: formatTime(until, cfg), page, pageSize: cfg.syncPageSize
        });
        const list = client.extractList(r.data);
        const rows = list.map((x) => normalizeRecord(x, cfg)).filter(Boolean);
        fetched += list.length;
        const u = await upsertRecords(provider, rows);
        inserted += u.inserted; updated += u.updated;
        if (list.length < cfg.syncPageSize) return true;
        if (pageDelayMs) await sleep(pageDelayMs);
      }
      return false;
    });
    await setState(provider, { cursor: pulledTo, status: 'ok', message: `${fetched} records` });
    return { provider, fetched, inserted, updated, pages: page, window: [start.toISOString(), pulledTo.toISOString()] };
  } catch (err) {
    await setState(provider, { status: 'error', message: err.code ? `${err.code} ${err.providerMessage || ''}` : err.message });
    return { provider, error: err.code || err.message };
  }
}

async function syncBetRecords(o = {}) {
  const providers = dbGaming.configuredProviders();
  if (!providers.length) return { skipped: true, reason: 'not_configured', results: [] };
  const results = [];
  for (const p of providers) results.push(await syncProvider(p, o));
  return { results };
}

const effectBase = (b) => ({ userId: b.user_id, provider: b.provider, providerTxId: `${b.provider}:${b.bet_id}`, gameId: b.game_id, category: 'casino' });
async function applyBetEffects({ limit = 200 } = {}) {
  const rows = (await pool.query(
    `SELECT id, provider, bet_id, user_id, game_id, valid_bet_amount, net_amount, is_void
       FROM dbg_bet_records
      WHERE is_settled = true AND effects_applied_at IS NULL AND user_id IS NOT NULL
      ORDER BY id ASC LIMIT $1`, [limit]
  )).rows;
  const applied = await effects.applySettled('dbg_bet_records', rows, effectBase);
  return { applied, reversed: await effects.reverseVoided('dbg_bet_records', effectBase, limit) };
}

async function resolvePendingTransfers(o) { return dbGaming.resolvePendingTransfers(o); }

module.exports = { syncBetRecords, syncProvider, upsertRecords, syncEsports, syncSlots, normalizeSlots, applyBetEffects, resolvePendingTransfers, normalizeRecord, formatTime, parseTime };

if (require.main === module) {
  (async () => {
    const out = { transfers: await resolvePendingTransfers(), bets: await syncBetRecords(), effects: await applyBetEffects() };
    console.log(JSON.stringify(out, null, 2));
    process.exit(0);
  })().catch((e) => { console.error(e); process.exit(1); });
}
