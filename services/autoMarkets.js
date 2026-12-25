// services/autoMarkets.js
// ---------------------------------------------------------------------------
// হাতে তৈরি ম্যাচের জন্য মার্কেটের খসড়া তৈরি, আর শেষ ম্যাচের খোলা মার্কেট বন্ধ।
//
// খসড়া 'closed' অবস্থায় তৈরি হয়: ইউজার দেখে না, বাজিও ধরতে পারে না। অ্যাডমিন অডস দেখে/বদলে
// (/admin/markets/:id) খুললে তবেই খোলে। টেমপ্লেটের অডস শুধু শুরুর মান — কোনো ম্যাচের আসল দাম নয়।
// প্রোভাইডার/ফিডের ম্যাচে কিছু তৈরি হয় না: সেখানে মার্কেট ও অডস ফিড থেকেই আসে।
// নাম ধরে idempotent: আগে থেকে থাকা মার্কেট অপরিবর্তিত।
// ---------------------------------------------------------------------------
const { pool } = require('../db');
const { templatesFor } = require('./marketTemplates');
const { BETTING_CLOSED_MATCH_STATUSES } = require('./bettingGuard');
const cache = require('./cache');
const cacheKeys = require('./cacheKeys');

async function insertTemplates(client, match) {
  let created = 0;

  const mw = await client.query(
    `INSERT INTO markets (match_id, type, name, odds, status)
     SELECT $1, 'bookmaker', 'Match Winner', '{}'::jsonb, 'closed'
     WHERE NOT EXISTS (SELECT 1 FROM markets WHERE match_id = $1 AND name = 'Match Winner')`,
    [match.id]
  );
  created += mw.rowCount;

  for (const t of templatesFor(match)) {
    const r = await client.query(
      `INSERT INTO markets (match_id, type, name, odds, status)
       SELECT $1, $2, $3, $4::jsonb, 'closed'
       WHERE NOT EXISTS (SELECT 1 FROM markets WHERE match_id = $1 AND name = $3)`,
      [match.id, t.type, t.name, JSON.stringify(t.odds)]
    );
    created += r.rowCount;
  }
  return created;
}

async function ensureDefaultMarkets(matchId) {
  const m = await pool.query(
    `SELECT id, sport, team_a, team_b, league, title, status, provider FROM matches WHERE id = $1`,
    [matchId]
  );
  if (!m.rows[0] || m.rows[0].provider || BETTING_CLOSED_MATCH_STATUSES.has(String(m.rows[0].status || '').toLowerCase())) return false;
  const created = await insertTemplates(pool, m.rows[0]);
  return created > 0;
}

// শেষ হয়ে যাওয়া ম্যাচের খোলা মার্কেট বন্ধ করে। settled/অন্য স্ট্যাটাসে হাত দেয় না।
async function closeFinishedMatchMarkets() {
  const res = await pool.query(
    `UPDATE markets SET status = 'closed', updated_at = NOW()
     WHERE status = 'open'
       AND match_id IN (SELECT id FROM matches WHERE status = 'finished')
     RETURNING match_id`
  );
  for (const id of new Set(res.rows.map((x) => x.match_id))) {
    await cache.del(cacheKeys.matchDetail(id)).catch(() => {});
  }
  return res.rowCount;
}

module.exports = { ensureDefaultMarkets, closeFinishedMatchMarkets };
