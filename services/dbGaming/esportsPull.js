// services/dbGaming/esportsPull.js
// ---------------------------------------------------------------------------
// DB eSports bet records (doc "玩家注单拉取" v2 + "英雄召唤注单拉取"), read from the pull host
// (DB_ESPORTS_DATA_URL) by workers/dbGamingSync.js and stored in dbg_bet_records, so the
// existing turnover / VIP / cashback effects run once per settled bet.
//
//   GET $pull/v2/pull/order/queryScroll   esports bets        list key "bet"
//   GET $pull/pull/ticketOrder/query      Hero Summoning      list key "ticketOrder"
//
// Rules from the doc: Unix seconds; one window ≤ 30 min; end ≤ now − 5 min; ≤ 90 days back;
// page_size 1000-10000 with a last_order_id cursor (lastOrderID in the answer); gzip.
// sign = md5(sorted k=v& of all params + key) with 2 random characters inserted at the start,
// after the 9th and 17th characters and at the end (40 characters in all).
// IDs are 18-digit numbers → the JSON is parsed with long integers kept as strings.
// ---------------------------------------------------------------------------

const crypto = require('crypto');
const { integrationFetch } = require('../../utils/integrationHttp');

const md5 = (s) => crypto.createHash('md5').update(String(s), 'utf8').digest('hex');
const ALPHA = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789';
const noise = () => { const b = crypto.randomBytes(2); return ALPHA[b[0] % ALPHA.length] + ALPHA[b[1] % ALPHA.length]; };

/** md5 of the sorted query (key included), before the interference characters. */
function pullMd5(params, secret) {
  const all = { ...params, key: secret };
  return md5(Object.keys(all).filter((k) => all[k] !== undefined && all[k] !== '').sort().map((k) => `${k}=${all[k]}`).join('&'));
}

/** doc: "pm" + md5[0..9) + "pm" + md5[9..17) + "pm" + md5[17..) + "pm" with random 2-char fillers */
function withInterference(hex, fill = noise) {
  return `${fill()}${hex.slice(0, 9)}${fill()}${hex.slice(9, 17)}${fill()}${hex.slice(17)}${fill()}`;
}

function parseBigJson(text) {
  const safe = String(text).replace(/([:\[,]\s*)(-?\d{16,})(?=\s*[,}\]])/g, '$1"$2"');
  return JSON.parse(safe);
}

const FEEDS = {
  bets: { path: '/v2/pull/order/queryScroll', listKey: 'bet', idPrefix: '' },
  tickets: { path: '/pull/ticketOrder/query', listKey: 'ticketOrder', idPrefix: 't:' }
};

// esports bet_status: 3 pending, 4 cancelled, 5 win, 6 loss, 7 cancelled, 8 half win, 9 half loss, 10 draw
// Hero Summoning bet_status: 3 pending, 5 won, 6 not won, 7 cancelled
const SETTLED = new Set(['4', '5', '6', '7', '8', '9', '10']);
const VOID = new Set(['4', '7']);
const toDate = (v) => {
  if (v === undefined || v === null || v === '' || Number(v) <= 0) return null;
  const n = Number(v);
  return new Date(n < 1e12 ? n * 1000 : n);
};
const num = (v) => (v === undefined || v === null || v === '' || !Number.isFinite(Number(v)) ? null : Number(v));
const r2 = (n) => (n === null ? null : Math.round(n * 100) / 100);

/** provider record → dbg_bet_records row (amounts in BDT, rate 1). */
function normalize(rec, feed) {
  const id = feed === 'tickets' ? rec.order_id : rec.id;
  if (id === undefined || id === null) return null;
  const status = String(rec.bet_status === undefined ? '' : rec.bet_status);
  const bet = num(rec.bet_amount);
  const payout = num(rec.win_amount);
  const isVoid = VOID.has(status);
  const isDraw = status === '10';
  return {
    betId: `${FEEDS[feed].idPrefix}${id}`.slice(0, 100),
    loginName: rec.member_account ? String(rec.member_account).slice(0, 50) : null,
    gameId: rec.game_id !== undefined ? String(rec.game_id).slice(0, 100) : null,
    betAmount: r2(bet),
    validBetAmount: isVoid || isDraw ? 0 : r2(bet),        // a draw returns the stake: no turnover
    payoutAmount: r2(payout),
    netAmount: bet === null || payout === null ? null : r2(payout - bet),
    status: status || null,
    isSettled: SETTLED.has(status),
    isVoid,
    betTime: toDate(rec.bet_time),
    settleTime: toDate(rec.settle_time) || toDate(rec.update_time),
    raw: rec
  };
}

/**
 * Fetch one page.
 * @returns {{ list: object[], lastOrderId: string }}
 */
async function fetchPage(cfg, feed, { start, end, lastOrderId = '0', pageSize = 1000 }, { fetchImpl } = {}) {
  const params = {
    merchant: cfg.merchantCode,
    query_type: 1,
    start_time: Math.floor(start.getTime() / 1000),
    end_time: Math.floor(end.getTime() / 1000),
    last_order_id: lastOrderId,
    page_size: pageSize,
    agency: 'false',
    currency_code: 0
  };
  const sign = withInterference(pullMd5(params, cfg.secretKey));
  const qs = new URLSearchParams({ ...Object.fromEntries(Object.entries(params).map(([k, v]) => [k, String(v)])), sign }).toString();
  const url = `${cfg.dataUrl}${FEEDS[feed].path}?${qs}`;
  const opts = { method: 'GET', headers: { Accept: 'application/json', 'Accept-Encoding': 'gzip' } };
  const res = fetchImpl ? await fetchImpl(url, opts) : await integrationFetch(`casino:${cfg.id}:records`, url, opts, { timeoutMs: cfg.timeoutMs });
  const text = await res.text();
  if (!res.ok) throw Object.assign(new Error(`HTTP ${res.status}`), { code: `HTTP_${res.status}` });
  let json;
  try { json = parseBigJson(text); } catch (_) { throw Object.assign(new Error('not JSON'), { code: 'BAD_RESPONSE' }); }
  const ok = String(json.status !== undefined ? json.status : json.state) === 'true';
  if (!ok) throw Object.assign(new Error(String(json.data || 'failed')), { code: String(json.data || 'failed') });
  const list = Array.isArray(json[FEEDS[feed].listKey]) ? json[FEEDS[feed].listKey] : [];
  return { list, lastOrderId: json.lastOrderID === undefined || json.lastOrderID === null ? '0' : String(json.lastOrderID) };
}

module.exports = { FEEDS, pullMd5, withInterference, parseBigJson, normalize, fetchPage };
