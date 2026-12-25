'use strict';
// services/betHistory.js
// ---------------------------------------------------------------------------
// ইউজারের পুরো বাজির ইতিহাস ও লাভ-লস — স্পোর্টস + সব ক্যাসিনো গেম এক জায়গায়, ধরন অনুযায়ী ট্যাবে।
// ইউজার প্রোভাইডারের নাম দেখে না; ধরন (স্লট/লাইভ/পোকার/খেলাধুলা/মাছ/লটারি) দেখে।
//
// উৎস:
//   • স্পোর্টস: bets (ডেমো বাদ; ঝুঁকি = Lay হলে liability, নইলে stake) + accumulators
//   • ক্যাসিনো: provider_transactions — এক রাউন্ড (round_id, না থাকলে লেনদেন নিজে) = এক সারি;
//     বাজি ও জয়ের নিয়ম services/casinoLedger.js-এ (বাতিল বাদ, প্রোভাইডার জয় ফেরত নিলে জয় থেকে বাদ)।
//     ধরন: Scorpio-তে games টেবিলের ক্যাটাগরি/নাম থেকে; DB Slots = স্লট, DB Live = লাইভ,
//     DB eSports / Panda = খেলাধুলা।
//   • DB eSports: provider_transactions নয়, dbg_bet_records (প্রোভাইডার থেকে টানা রেকর্ড) — কলব্যাকে
//     বাজির আইডি থাকে না (শুধু merOrderId), তাই সেখানে বাজি আর জয় আলাদা সারি হয়ে যেত।
//     এক বাজি = এক সারি; চলমান = pending, বাতিল (4, 7) আর ড্র (10, বাজি ফেরত) = void।
//     রেকর্ড sync হয় কয়েক মিনিট দেরিতে (প্রোভাইডারের নিয়ম: এখন − ৫ মিনিট পর্যন্ত)।
//   • DB Live: transfer wallet-এ বাজির কলব্যাক আসে না, তাই provider_transactions-এ কিছু থাকে না —
//     বাজি আসে live_bet_records থেকে (live_bet_sync, ~১–২ মিনিট দেরি)। single wallet-এর বাজি
//     (provider_tx_id 'bet:<betId>') আগের মতো provider_transactions থেকেই, তাই দুবার গোনা হয় না।
//     টাই/বাজি ফেরত (net 0) = void।
//   • Panda: ম্যাচ শেষ না হওয়া পর্যন্ত pending। ফল = জমার কলব্যাক, নইলে dbg_bet_records-এ settled রেকর্ড;
//     ৭ দিনেও কোনোটা না এলে হার ধরা হয়। ব্যর্থ লেনদেন (status 'reversed') বাজি বা জয়ে গোনা হয় না।
// হিসাব (সারাংশ): বেট পরিমাণ = সব বাজি; বৈধ বেট = ফল হওয়া (জয়/হার) বাজি; জয় = ফেরত;
//   লাভ-লস = জয় − বৈধ বেট। বাতিল/void বাজি লাভ-লসে নেই।
// ---------------------------------------------------------------------------

const { pool } = require('../db');
const businessTime = require('../utils/businessTime');
const ledger = require('./casinoLedger');

const TABS = ['all', 'slots', 'live', 'poker', 'sports', 'fishing', 'lottery'];
const STATUSES = ['won', 'lost', 'pending', 'void'];

// games টেবিলের ক্যাটাগরি/নাম → ধরন (হোম লবির একই নিয়ম, services/homeCasino.js TAB_SQL)
const GAME_TAB = `(CASE
  WHEN g.category ~* 'live' THEN 'live'
  WHEN g.category ~* 'fish' OR g.name ~* '(fishing|ocean king|fish hunter|dinosaur tycoon|boom legend)' THEN 'fishing'
  WHEN g.category ~* '(lotter|keno|bingo|lotto)' OR g.name ~* '(lottery|keno|bingo|lotto)' THEN 'lottery'
  WHEN g.category ~* '(poker|table|card|baccarat|blackjack|roulette)'
    OR g.name ~* '(poker|baccarat|blackjack|teen ?patti|andar|rummy|dragon ?(&|and)? ?tiger|sic ?bo|roulette|callbreak|ludo|domino|jhandi)' THEN 'poker'
  ELSE 'slots' END)`;

// প্রতিটা বাজি/রাউন্ড এক সারি: id, tab, title, detail, stake, win, status, at
// all: অ্যাডমিনের তালিকা — সব ইউজার; $1 তখন শুরুর সময়, তবে চলমান বাজি যত পুরোনোই হোক থাকে।
function unifiedSql({ all = false } = {}) {
  const own = (col, since) => (all ? since : `${col} = $1`);
  return `
  WITH casino AS (
    SELECT pt.user_id, pt.provider, COALESCE(pt.round_id, pt.provider_tx_id) AS rk, MIN(pt.id) AS first_id, MIN(pt.created_at) AS at,
           MAX(pt.game_id) AS game_id,
           SUM(${ledger.STAKE}) AS stake,
           SUM(${ledger.WIN}) AS win,
           BOOL_OR(${ledger.IS_BET}) AS has_bet,
           BOOL_OR(${ledger.IS_WIN} AND ${ledger.LIVE_ROW}) AS has_credit,
           MAX(pt.provider_tx_id) FILTER (WHERE pt.provider = 'db_live' AND pt.type = 'bet') AS live_bet,
           MAX(pt.raw_payload->>'orderStr') FILTER (WHERE pt.provider = 'panda_sports' AND pt.type = 'debit') AS order_str
      FROM provider_transactions pt
     WHERE ${own('pt.user_id', 'pt.created_at >= $1::timestamptz')} AND ${ledger.TYPES} AND pt.provider <> 'db_esports'
     GROUP BY pt.user_id, pt.provider, COALESCE(pt.round_id, pt.provider_tx_id)
  ), rows AS (
    SELECT 'b' || b.id AS id, b.user_id, NULL::text AS provider,
           'sports' AS tab,
           COALESCE(NULLIF(TRIM(COALESCE(m.team_a, '') || ' vs ' || COALESCE(m.team_b, '')), 'vs'), m.title) AS title,
           b.runner || ' · ' || b.odd || CASE WHEN b.bet_type = 'lay' THEN ' (Lay)' ELSE '' END AS detail,
           (CASE WHEN b.bet_type = 'lay' THEN COALESCE(b.liability, 0) ELSE b.stake END)::numeric AS stake,
           (CASE WHEN b.status = 'won' THEN (CASE WHEN b.potential_payout > 0 THEN b.potential_payout
                                                   WHEN b.bet_type = 'lay' THEN b.stake + COALESCE(b.liability, 0) ELSE b.stake * b.odd END)
                 ELSE 0 END)::numeric AS win,
           CASE WHEN b.status IN ('won','lost','pending') THEN b.status ELSE 'void' END AS status,
           COALESCE(b.settled_at, b.created_at::timestamptz) AS at
      FROM bets b LEFT JOIN matches m ON m.id = b.match_id
     WHERE ${own('b.user_id', "(b.created_at >= $1::timestamptz OR b.status = 'pending')")} AND COALESCE(b.is_demo, false) = false
    UNION ALL
    SELECT 'a' || a.id, a.user_id, NULL, 'sports', NULL, a.selection_count || 'x · ' || a.total_odd,
           a.stake::numeric,
           (CASE WHEN a.status = 'won' THEN a.potential_win ELSE 0 END)::numeric,
           CASE WHEN a.status IN ('won','lost','pending') THEN a.status ELSE 'void' END,
           COALESCE(a.settled_at, a.created_at)::timestamptz
      FROM accumulators a WHERE ${own('a.user_id', "(a.created_at >= $1::timestamptz OR a.status = 'pending')")}
    UNION ALL
    SELECT 'c' || c.first_id, c.user_id, c.provider,
           CASE c.provider WHEN 'db_slots' THEN 'slots' WHEN 'db_live' THEN 'live'
                           WHEN 'db_esports' THEN 'sports' WHEN 'panda_sports' THEN 'sports'
                           ELSE ${GAME_TAB} END,
           g.name, NULL,
           c.stake::numeric, c.win::numeric,
           CASE WHEN c.has_bet AND c.stake <= 0 AND c.win <= 0 THEN 'void'
                WHEN c.provider = 'panda_sports' AND c.has_bet AND NOT c.has_credit AND c.at > NOW() - INTERVAL '7 days'
                     AND NOT EXISTS (SELECT 1 FROM dbg_bet_records r
                                      WHERE r.provider = 'panda-sports' AND r.user_id = c.user_id AND r.is_settled
                                        AND POSITION(r.bet_id IN COALESCE(c.order_str, '')) > 0) THEN 'pending'
                WHEN c.provider = 'db_live' AND c.has_bet AND NOT c.has_credit AND c.at > NOW() - INTERVAL '1 hour'
                     AND NOT EXISTS (SELECT 1 FROM live_bet_records r
                                      WHERE r.user_id = c.user_id AND r.is_settled AND (r.round_no = c.rk OR 'bet:' || r.bet_id = c.live_bet)) THEN 'pending'
                WHEN c.win >= c.stake AND c.win > 0 THEN 'won' ELSE 'lost' END,
           c.at
      FROM casino c
      LEFT JOIN games g ON g.provider = REPLACE(c.provider, '_', '-') AND g.provider_game_id = c.game_id
    UNION ALL
    SELECT 'e' || r.id, r.user_id, 'db_esports', 'sports', NULL, NULL,
           COALESCE(r.bet_amount, 0)::numeric,
           (CASE WHEN r.is_settled AND NOT r.is_void THEN COALESCE(r.payout_amount, 0) ELSE 0 END)::numeric,
           CASE WHEN r.is_void OR r.status = '10' THEN 'void'
                WHEN NOT r.is_settled THEN 'pending'
                WHEN COALESCE(r.payout_amount, 0) > COALESCE(r.bet_amount, 0) THEN 'won'
                ELSE 'lost' END,
           COALESCE(r.bet_time, r.created_at)
      FROM dbg_bet_records r
     WHERE r.provider = 'db-esports' AND ${own('r.user_id', '(COALESCE(r.bet_time, r.created_at) >= $1::timestamptz OR NOT r.is_settled)')}
    UNION ALL
    SELECT 'l' || l.id, l.user_id, 'db_live', 'live',
           COALESCE(CASE WHEN l.game_type_name ~ '^[ -~]+$' THEN l.game_type_name END, INITCAP(REPLACE(l.game_kind, '_', ' '))), NULL,
           l.bet_amount::numeric,
           (CASE WHEN l.is_settled AND NOT l.is_void THEN GREATEST(l.bet_amount + l.net_amount, 0) ELSE 0 END)::numeric,
           CASE WHEN l.is_void THEN 'void'
                WHEN NOT l.is_settled THEN 'pending'
                WHEN l.net_amount > 0 THEN 'won'
                WHEN l.net_amount = 0 THEN 'void'
                ELSE 'lost' END,
           COALESCE(l.bet_time, l.created_at)
      FROM live_bet_records l
     WHERE ${own('l.user_id', 'COALESCE(l.bet_time, l.created_at) >= $1::timestamptz')}
       AND NOT EXISTS (SELECT 1 FROM provider_transactions p
                        WHERE p.provider = 'db_live' AND p.provider_tx_id = 'bet:' || l.bet_id)
  )`;
}

function parseFilters(q = {}) {
  const tab = TABS.includes(q.tab) ? q.tab : 'all';
  const status = STATUSES.includes(q.status) ? q.status : '';
  const day = (v) => (/^\d{4}-\d{2}-\d{2}$/.test(String(v || '')) ? String(v) : '');
  let from = day(q.from); let to = day(q.to);
  const quick = ['today', 'yesterday', '7days', '30days'].includes(q.quick) ? q.quick : '';
  if (quick === '30days') { to = businessTime.today(); from = businessTime.addDays(to, -29); }
  else if (quick) { const r = businessTime.quickRange(quick); if (r) { from = r.dateFrom; to = r.dateTo; } }
  if (!from && !to && !quick && !q.all) { to = businessTime.today(); from = businessTime.addDays(to, -6); } // ডিফল্ট: ৭ দিন
  return { tab, status, from, to, quick: quick || (q.all ? 'all' : (from || to ? '' : '7days')) };
}

function whereFor(f, params) {
  const w = [];
  if (f.tab !== 'all') { params.push(f.tab); w.push(`tab = $${params.length}`); }
  if (f.from) { params.push(businessTime.startOfDay(f.from)); w.push(`at >= $${params.length}::timestamptz`); }
  if (f.to) { params.push(businessTime.endOfDay(f.to)); w.push(`at < $${params.length}::timestamptz`); }
  return w;
}

/** তালিকা (নতুন আগে, সর্বোচ্চ limit) + সারাংশ (পুরো ফিল্টারের, তালিকার সীমা ছাড়া) + ট্যাব-প্রতি সারাংশ */
async function getBetHistory(userId, query = {}, { limit = 200 } = {}) {
  const f = parseFilters(query);
  const base = [userId];
  const w = whereFor(f, base);
  const listParams = [...base];
  const lw = [...w];
  if (f.status) { listParams.push(f.status); lw.push(`status = $${listParams.length}`); }
  listParams.push(limit);
  const list = await pool.query(
    `${unifiedSql()} SELECT id, tab, title, detail, stake, win, status, at FROM rows ${lw.length ? 'WHERE ' + lw.join(' AND ') : ''} ORDER BY at DESC, id DESC LIMIT $${listParams.length}`,
    listParams
  );
  // ট্যাব-প্রতি সারাংশ (তারিখ ফিল্টার সহ, ট্যাব ছাড়া) — সব ট্যাবের সংখ্যা একবারেই
  const sp = [userId];
  const sw = whereFor({ ...f, tab: 'all' }, sp);
  const sums = await pool.query(
    `${unifiedSql()} SELECT tab, COUNT(*)::int AS n,
            COALESCE(SUM(stake), 0) AS stake,
            COALESCE(SUM(stake) FILTER (WHERE status IN ('won','lost')), 0) AS valid,
            COALESCE(SUM(win) FILTER (WHERE status IN ('won','lost')), 0) AS win
       FROM rows ${sw.length ? 'WHERE ' + sw.join(' AND ') : ''} GROUP BY tab`,
    sp
  );
  const byTab = {};
  let all = { n: 0, stake: 0, valid: 0, win: 0 };
  for (const r of sums.rows) {
    const s = { n: r.n, stake: Number(r.stake), valid: Number(r.valid), win: Number(r.win) };
    s.pnl = s.win - s.valid;
    byTab[r.tab] = s;
    all = { n: all.n + s.n, stake: all.stake + s.stake, valid: all.valid + s.valid, win: all.win + s.win };
  }
  all.pnl = all.win - all.valid;
  byTab.all = all;
  const empty = { n: 0, stake: 0, valid: 0, win: 0, pnl: 0 };
  return {
    filter: f,
    tabs: TABS,
    items: list.rows.map((r) => ({ ...r, stake: Number(r.stake), win: Number(r.win) })),
    summary: byTab[f.tab] || empty,
    byTab: Object.fromEntries(TABS.map((t) => [t, byTab[t] || empty]))
  };
}

/** অ্যাডমিন: সব ইউজারের সব খেলার বাজি (গত ADMIN_DAYS দিন, আর চলমান সব) — কে কত ধরেছে। শুধু পড়া। */
const ADMIN_DAYS = 30;
async function getAllBets({ status = '', limit = 30, offset = 0 } = {}) {
  const since = businessTime.startOfDay(businessTime.addDays(businessTime.today(), -(ADMIN_DAYS - 1)));
  const st = STATUSES.includes(status) ? status : '';
  const r = await pool.query(
    `${unifiedSql({ all: true })}, hit AS (SELECT * FROM rows WHERE $2 = '' OR status = $2)
     SELECT (SELECT COUNT(*)::int FROM hit) AS total,
            (SELECT COUNT(*)::int FROM rows WHERE status = 'pending') AS pending,
            (SELECT COALESCE(SUM(stake), 0) FROM rows WHERE status = 'pending') AS pending_stake,
            (SELECT COALESCE(json_agg(x), '[]'::json) FROM (
               SELECT h.*, u.username FROM hit h LEFT JOIN users u ON u.id = h.user_id
                ORDER BY h.at DESC, h.id DESC LIMIT $3 OFFSET $4) x) AS items`,
    [since, st, limit, offset]
  );
  const { total, pending, pending_stake: ps, items } = r.rows[0];
  return { total, pending, pendingStake: Number(ps), items: items.map((i) => ({ ...i, stake: Number(i.stake), win: Number(i.win) })) };
}

module.exports = { getBetHistory, getAllBets, parseFilters, TABS };
