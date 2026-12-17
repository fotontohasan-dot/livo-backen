// services/betStats.js
// প্রোফাইলের বাজি-পরিসংখ্যান ও লাভ-লস (সেটেল-ভিত্তিক)।
//   ঝুঁকি (বাজি) = Lay হলে liability, নইলে stake;  জেতা ফেরত = সংরক্ষিত potential_payout
//   (ফাঁকা হলে settlementCredit-এর সূত্র: Lay stake+liability, Back stake×odd)
//   ডেমো বাদ; void লাভ-লসে নেই; অ্যাকুমুলেটর যোগ (stake, জিতলে potential_win)।
//   তারিখ: সেটেল হওয়া বাজি settled_at-এর ব্যবসায়িক দিনে (পুরনো সারিতে settled_at না থাকলে created_at),
//   pending বাজি created_at-এ।
//   net_profit = জেতা ফেরত − সেটেল (won/lost) বাজির ঝুঁকি।
const { pool } = require('../db');
const businessTime = require('../utils/businessTime');

const RISK = `CASE WHEN bet_type = 'lay' THEN liability ELSE stake END`;
const PAYOUT = `CASE WHEN potential_payout > 0 THEN potential_payout
                     WHEN bet_type = 'lay' THEN stake + liability ELSE stake * odd END`;

// col: TIMESTAMP (naive) কলাম → businessTime.sqlBusinessDate; tz: true হলে TIMESTAMPTZ এক্সপ্রেশন।
function dateWhere(col, range, params, tz = false) {
  const bizDate = (p) => (tz ? `((${col}) AT TIME ZONE ${p}::text)::date` : businessTime.sqlBusinessDate(col, p));
  const out = [];
  if (range.dateFrom) {
    params.push(range.dateFrom, businessTime.sqlTimezone());
    out.push(`${bizDate(`$${params.length}`)} >= $${params.length - 1}`);
  }
  if (range.dateTo) {
    params.push(range.dateTo, businessTime.sqlTimezone());
    out.push(`${bizDate(`$${params.length}`)} <= $${params.length - 1}`);
  }
  return out.length ? ' AND ' + out.join(' AND ') : '';
}

async function getBetStats(userId, range = {}) {
  const p1 = [userId];
  // bets.settled_at TIMESTAMPTZ; created_at TIMESTAMP (সেশন-টাইমজোনে লেখা) → timestamptz-এ এনে মেলানো
  const settledDate = dateWhere(`COALESCE(settled_at, created_at::timestamptz)`, range, p1, true);
  const p2 = [userId];
  const createdDate = dateWhere('created_at', range, p2);

  const settled = (await pool.query(
    `SELECT COUNT(*) FILTER (WHERE status = 'won')  AS won,
            COUNT(*) FILTER (WHERE status = 'lost') AS lost,
            COALESCE(SUM(${RISK}) FILTER (WHERE status IN ('won','lost')), 0) AS risk,
            COALESCE(SUM(${PAYOUT}) FILTER (WHERE status = 'won'), 0) AS won_amount
       FROM bets
      WHERE user_id = $1 AND COALESCE(is_demo, false) = false AND status IN ('won','lost')${settledDate}`,
    p1
  )).rows[0];
  const pending = (await pool.query(
    `SELECT COUNT(*) AS n, COALESCE(SUM(${RISK}), 0) AS risk
       FROM bets WHERE user_id = $1 AND COALESCE(is_demo, false) = false AND status = 'pending'${createdDate}`,
    p2
  )).rows[0];

  const p3 = [userId];
  const accSettled = (await pool.query(
    `SELECT COUNT(*) FILTER (WHERE status = 'won')  AS won,
            COUNT(*) FILTER (WHERE status = 'lost') AS lost,
            COALESCE(SUM(stake), 0) AS risk,
            COALESCE(SUM(potential_win) FILTER (WHERE status = 'won'), 0) AS won_amount
       FROM accumulators
      WHERE user_id = $1 AND status IN ('won','lost')${dateWhere('COALESCE(settled_at, created_at)', range, p3)}`,
    p3
  )).rows[0];
  const p4 = [userId];
  const accPending = (await pool.query(
    `SELECT COUNT(*) AS n, COALESCE(SUM(stake), 0) AS risk
       FROM accumulators WHERE user_id = $1 AND status = 'pending'${dateWhere('created_at', range, p4)}`,
    p4
  )).rows[0];

  const won = Number(settled.won) + Number(accSettled.won);
  const lost = Number(settled.lost) + Number(accSettled.lost);
  const pend = Number(pending.n) + Number(accPending.n);
  const settledRisk = Number(settled.risk) + Number(accSettled.risk);
  const wonAmount = Number(settled.won_amount) + Number(accSettled.won_amount);
  return {
    total: won + lost + pend,
    won,
    lost,
    pending: pend,
    total_staked: settledRisk + Number(pending.risk) + Number(accPending.risk),
    total_won_amount: wonAmount,
    net_profit: wonAmount - settledRisk
  };
}

/**
 * হাউসের (সাইটের) স্পোর্টস লাভ-লস, ব্যবসায়িক তারিখ from..to (দুটোই সহ, 'YYYY-MM-DD') — অ্যাডমিন প্যানেল।
 * ইউজারের প্রোফাইলের একই সূত্র উল্টো দিক থেকে: staked = সেটেল (won/lost) বাজির ঝুঁকি (Lay হলে liability),
 * paidout = জেতা ফেরত; profit = staked − paidout। ডেমো ও void বাদ; অ্যাকুমুলেটর যোগ;
 * তারিখ settled_at-এর দিন (পুরনো সারিতে settled_at না থাকলে created_at)।
 */
/**
 * ইউজার-গোষ্ঠী ফিল্টার (এজেন্ট রিপোর্ট): scope না দিলে সবাই (আগের মতো)।
 *   { agentUsers: true }  → শুধু এজেন্ট-ইউজার;  { agentUsers: false } → শুধু সাধারণ ইউজার;
 *   { agentId: n }        → নির্দিষ্ট এজেন্টের ইউজার।
 */
function scopeWhere(scope, params) {
  if (!scope) return '';
  if (scope.agentId) {
    params.push(scope.agentId);
    return ` AND user_id IN (SELECT id FROM users WHERE agent_id = $${params.length})`;
  }
  if (scope.agentUsers === true) return ' AND user_id IN (SELECT id FROM users WHERE agent_id IS NOT NULL)';
  if (scope.agentUsers === false) return ' AND user_id NOT IN (SELECT id FROM users WHERE agent_id IS NOT NULL)';
  return '';
}

async function getHouseSportsPL(from, to, scope) {
  const range = { dateFrom: from, dateTo: to || from };
  const p1 = [];
  const settledDate = dateWhere(`COALESCE(settled_at, created_at::timestamptz)`, range, p1, true);
  const s1 = scopeWhere(scope, p1);
  const b = (await pool.query(
    `SELECT COUNT(*) AS n, COALESCE(SUM(${RISK}), 0) AS risk, COALESCE(SUM(${PAYOUT}) FILTER (WHERE status = 'won'), 0) AS paid
       FROM bets WHERE COALESCE(is_demo, false) = false AND status IN ('won','lost')${settledDate}${s1}`,
    p1
  )).rows[0];
  const p2 = [];
  const accDate = dateWhere('COALESCE(settled_at, created_at)', range, p2);
  const s2 = scopeWhere(scope, p2);
  const a = (await pool.query(
    `SELECT COUNT(*) AS n, COALESCE(SUM(stake), 0) AS risk, COALESCE(SUM(potential_win) FILTER (WHERE status = 'won'), 0) AS paid
       FROM accumulators WHERE status IN ('won','lost')${accDate}${s2}`,
    p2
  )).rows[0];
  const staked = Number(b.risk) + Number(a.risk);
  const paidout = Number(b.paid) + Number(a.paid);
  return { count: Number(b.n) + Number(a.n), staked, paidout, profit: staked - paidout };
}

/**
 * হাউসের ক্যাসিনো লাভ-লস (সব প্রোভাইডার, provider_transactions), ব্যবসায়িক তারিখ from..to।
 * staked = বাতিল-না-হওয়া debit/bet, paidout = credit/win; profit = staked − paidout।
 */
async function getHouseCasinoPL(from, to, scope) {
  const businessTime = require('../utils/businessTime');
  const params = [businessTime.startOfDay(from), businessTime.endOfDay(to || from)];
  const sc = scopeWhere(scope, params);
  const r = (await pool.query(
    `SELECT COALESCE(SUM(amount) FILTER (WHERE type IN ('debit','bet') AND status NOT IN ('cancelled','rolled_back')), 0) AS staked,
            COALESCE(SUM(amount) FILTER (WHERE type IN ('credit','win')), 0) AS paid,
            COUNT(*) FILTER (WHERE type IN ('debit','bet') AND status NOT IN ('cancelled','rolled_back'))::int AS n
       FROM provider_transactions
      WHERE created_at >= $1::timestamptz AND created_at < $2::timestamptz${sc}`,
    params
  )).rows[0];
  const staked = Number(r.staked); const paidout = Number(r.paid);
  return { count: r.n, staked, paidout, profit: staked - paidout };
}

/** হাউসের মোট লাভ-লস = স্পোর্টস + ক্যাসিনো (অ্যাডমিন ড্যাশবোর্ড/রিপোর্ট) */
async function getHouseTotalPL(from, to, scope) {
  const [s, c] = await Promise.all([getHouseSportsPL(from, to, scope), getHouseCasinoPL(from, to, scope)]);
  return {
    count: s.count + c.count, staked: s.staked + c.staked, paidout: s.paidout + c.paidout, profit: s.profit + c.profit,
    sports: s, casino: c
  };
}

module.exports = { getBetStats, getHouseSportsPL, getHouseCasinoPL, getHouseTotalPL };
