'use strict';
// services/agentReports.js — অ্যাডমিনের এজেন্ট ড্যাশবোর্ড (ধাপ ৪)
// ---------------------------------------------------------------------------
// প্রতিটা এজেন্টের: ইউজার কয়জন, সময়সীমায় কয়জন খেলেছে, অ্যাডমিন থেকে পাওয়া/ফেরত,
// ইউজারকে দেওয়া/নেওয়া, এজেন্ট ও ইউজারদের হাতে এখন কত, মোট বাজি ও হাউসের লাভ-লস।
// লাভ-লস services/betStats.js-এর একই সংজ্ঞায় (স্পোর্টস + অ্যাকুমুলেটর + ক্যাসিনো),
// শুধু ইউজার-গোষ্ঠী দিয়ে ছাঁকা — তাই মূল রিপোর্টের সাথে হুবহু মেলে:
//   সব ইউজার = সাধারণ ইউজার + এজেন্ট-ইউজার।
// কোনো কমিশন বা ভাগের হিসাব নেই — শুধু সংখ্যা।
// ---------------------------------------------------------------------------

const { pool } = require('../db');
const businessTime = require('../utils/businessTime');
const { getHouseTotalPL } = require('./betStats');

const n = (v) => Number(v || 0);

async function getOverview(from, to) {
  const start = businessTime.startOfDay(from);
  const end = businessTime.endOfDay(to || from);

  const base = (await pool.query(
    `SELECT a.id, a.username, a.balance, a.is_blocked, a.created_at,
            (SELECT COUNT(*)::int FROM users u WHERE u.agent_id = a.id AND u.deleted_at IS NULL) AS users_count,
            (SELECT COALESCE(SUM(u.coins), 0) FROM users u WHERE u.agent_id = a.id AND u.deleted_at IS NULL) AS users_balance,
            COALESCE(SUM(l.amount) FILTER (WHERE l.kind = 'admin_credit'), 0) AS from_admin,
            COALESCE(SUM(l.amount) FILTER (WHERE l.kind = 'admin_debit'), 0)  AS to_admin,
            COALESCE(SUM(l.amount) FILTER (WHERE l.kind = 'user_credit'), 0)  AS given,
            COALESCE(SUM(l.amount) FILTER (WHERE l.kind = 'user_debit'), 0)   AS taken
       FROM agents a LEFT JOIN agent_ledger l ON l.agent_id = a.id
      WHERE a.deleted_at IS NULL
      GROUP BY a.id
      ORDER BY a.id DESC`
  )).rows;

  // সময়সীমায় খেলেছে এমন ইউজার (স্পোর্টস, অ্যাকুমুলেটর বা ক্যাসিনো বাজি)
  const active = (await pool.query(
    `SELECT u.agent_id, COUNT(DISTINCT x.user_id)::int AS n FROM (
        SELECT user_id FROM bets WHERE created_at >= $1::timestamptz AND created_at < $2::timestamptz AND COALESCE(is_demo, false) = false
        UNION ALL SELECT user_id FROM accumulators WHERE created_at >= $1::timestamptz AND created_at < $2::timestamptz
        UNION ALL SELECT user_id FROM provider_transactions WHERE created_at >= $1::timestamptz AND created_at < $2::timestamptz AND type IN ('debit','bet')
      ) x JOIN users u ON u.id = x.user_id
      WHERE u.agent_id IS NOT NULL
      GROUP BY u.agent_id`,
    [start, end]
  )).rows;
  const activeBy = Object.fromEntries(active.map((r) => [r.agent_id, r.n]));

  const rows = [];
  for (const a of base) {
    const pl = await getHouseTotalPL(from, to, { agentId: a.id });
    rows.push({
      id: a.id,
      username: a.username,
      isBlocked: !!a.is_blocked,
      balance: n(a.balance),
      usersCount: a.users_count,
      activeUsers: activeBy[a.id] || 0,
      usersBalance: n(a.users_balance),
      fromAdmin: n(a.from_admin),
      toAdmin: n(a.to_admin),
      given: n(a.given),
      taken: n(a.taken),
      staked: pl.staked,
      paidout: pl.paidout,
      profit: pl.profit
    });
  }

  const sum = (k) => rows.reduce((s, r) => s + r[k], 0);
  const totals = {
    agents: rows.length,
    usersCount: sum('usersCount'),
    activeUsers: sum('activeUsers'),
    agentsBalance: sum('balance'),
    usersBalance: sum('usersBalance'),
    fromAdmin: sum('fromAdmin'),
    toAdmin: sum('toAdmin'),
    given: sum('given'),
    taken: sum('taken'),
    staked: sum('staked'),
    profit: sum('profit')
  };

  const [all, agentUsers, normalUsers] = await Promise.all([
    getHouseTotalPL(from, to),
    getHouseTotalPL(from, to, { agentUsers: true }),
    getHouseTotalPL(from, to, { agentUsers: false })
  ]);

  return { rows, totals, split: { all, agentUsers, normalUsers } };
}

module.exports = { getOverview };
