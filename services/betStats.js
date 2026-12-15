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

module.exports = { getBetStats };
