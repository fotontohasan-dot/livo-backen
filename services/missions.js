// services/missions.js
// মিশন — ডেইলি (প্রতিদিন), উইকলি (এই সপ্তাহ), স্পেশাল (নির্দিষ্ট ইভেন্ট সময়কাল)।

const { pool } = require('../db');
const { createBonus } = require('./turnover');
const { t } = require('../utils/i18n');
const businessTime = require('../utils/businessTime');
const { hasApprovedDeposit } = require('./depositGate');
const { getSetting } = require('./settings');

function today() {
  return businessTime.today();
}

// সপ্তাহের শুরু (সোমবার, ব্যবসায়িক দিন অনুযায়ী) — YYYY-MM-DD
function weekStart() {
  const day = businessTime.businessWeekday(); // 0=Sun..6=Sat
  const diff = (day === 0 ? -6 : 1) - day;
  return businessTime.addDays(businessTime.today(), diff);
}
function weekEnd() {
  return businessTime.addDays(weekStart(), 6);
}

// প্রতিটা বাজিতে ডেইলি প্রোগ্রেস আপডেট (উইকলি/স্পেশাল এখান থেকেই অ্যাগ্রিগেট হয়)
async function updateMissionProgress(userId, stake) {
  if (!stake || stake <= 0) return;
  try {
    // বাজি-গোনা মিশনে শুধু ন্যূনতম mission_min_bet_stake (ডিফল্ট ১০০) টাকার বাজি গোনা হয়; টার্নওভার আগের মতোই
    let minStake = Number(await getSetting('mission_min_bet_stake'));
    if (!Number.isFinite(minStake) || minStake < 0) minStake = 100;
    const counts = Number(stake) >= minStake ? 1 : 0;
    await pool.query(
      `INSERT INTO user_missions (user_id, mission_date, bet_count, turnover)
       VALUES ($1, $2, $4, $3)
       ON CONFLICT (user_id, mission_date)
       DO UPDATE SET bet_count = user_missions.bet_count + $4,
                     turnover = user_missions.turnover + $3`,
      [userId, today(), stake, counts]
    );
  } catch (e) {
    console.error('updateMissionProgress error:', e.message);
  }
}

// বাতিল হওয়া বাজি সেই দিনের অগ্রগতি থেকে বাদ
async function reverseMissionProgress(userId, stake, day) {
  if (!(Number(stake) > 0) || !day) return;
  const min = Number(await getSetting('mission_min_bet_stake'));
  const counts = Number(stake) >= (Number.isFinite(min) && min >= 0 ? min : 100) ? 1 : 0;
  await pool.query(
    `UPDATE user_missions SET bet_count = GREATEST(bet_count - $3, 0), turnover = GREATEST(turnover - $4, 0)
      WHERE user_id = $1 AND mission_date = $2`, [userId, day, counts, stake]);
}

function buildMission(d, progress, claimed) {
  const target = Number(d.target_value);
  const done = progress >= target;
  const pct = Math.min(100, Math.floor((progress / target) * 100));
  return {
    id: d.id,
    title: d.title,
    targetType: d.target_type,
    reward: d.reward,
    period: d.period,
    target,
    progress: progress > target ? target : progress,
    pct,
    done,
    claimed
  };
}

// ডেইলি মিশনের প্রোগ্রেস (আজকের row থেকে)
async function getDailyMissions(userId) {
  const defs = (await pool.query(`SELECT id, title, target_type, target_value, reward, period, start_date, end_date FROM mission_defs WHERE active = true AND period = 'daily' ORDER BY reward ASC`)).rows;
  const um = await pool.query(`SELECT bet_count, turnover, claimed_ids FROM user_missions WHERE user_id = $1 AND mission_date = $2`, [userId, today()]);
  const row = um.rows[0] || { bet_count: 0, turnover: 0, claimed_ids: [] };
  const claimedIds = row.claimed_ids || [];
  return defs.map(d => {
    const progress = d.target_type === 'bet_count' ? Number(row.bet_count) : Number(row.turnover);
    return buildMission(d, progress, claimedIds.includes(d.id));
  });
}

// উইকলি মিশনের প্রোগ্রেস (এই সপ্তাহের সব দিনের যোগফল)
async function getWeeklyMissions(userId) {
  const defs = (await pool.query(`SELECT id, title, target_type, target_value, reward, period, start_date, end_date FROM mission_defs WHERE active = true AND period = 'weekly' ORDER BY reward ASC`)).rows;
  const agg = await pool.query(
    `SELECT COALESCE(SUM(bet_count),0) AS bet_count, COALESCE(SUM(turnover),0) AS turnover
     FROM user_missions WHERE user_id = $1 AND mission_date BETWEEN $2 AND $3`,
    [userId, weekStart(), weekEnd()]
  );
  const row = agg.rows[0];
  const claims = (await pool.query(
    `SELECT mission_id FROM mission_claims WHERE user_id = $1 AND period_key = $2`,
    [userId, weekStart()]
  )).rows.map(r => r.mission_id);

  return defs.map(d => {
    const progress = d.target_type === 'bet_count' ? Number(row.bet_count) : Number(row.turnover);
    return buildMission(d, progress, claims.includes(d.id));
  });
}

// স্পেশাল মিশনের প্রোগ্রেস (মিশনের নিজের start_date - end_date সময়কালের যোগফল)
async function getSpecialMissions(userId) {
  const defs = (await pool.query(
    `SELECT id, title, target_type, target_value, reward, period, start_date, end_date, start_date::text AS start_key FROM mission_defs WHERE active = true AND period = 'special'
     AND $1::date BETWEEN start_date AND end_date ORDER BY reward ASC`,
    [today()]
  )).rows;

  const missions = [];
  for (const d of defs) {
    const agg = await pool.query(
      `SELECT COALESCE(SUM(bet_count),0) AS bet_count, COALESCE(SUM(turnover),0) AS turnover
       FROM user_missions WHERE user_id = $1 AND mission_date BETWEEN $2 AND $3`,
      [userId, d.start_date, d.end_date]
    );
    const row = agg.rows[0];
    const claimed = (await pool.query(
      `SELECT 1 FROM mission_claims WHERE user_id = $1 AND mission_id = $2 AND period_key = $3`,
      [userId, d.id, d.start_key]
    )).rows.length > 0;
    const progress = d.target_type === 'bet_count' ? Number(row.bet_count) : Number(row.turnover);
    missions.push(buildMission(d, progress, claimed));
  }
  return missions;
}

// সব মিশন একসাথে (ট্যাব অনুযায়ী)
async function getMissions(userId) {
  const [daily, weekly, special] = await Promise.all([
    getDailyMissions(userId),
    getWeeklyMissions(userId),
    getSpecialMissions(userId)
  ]);
  return { daily, weekly, special };
}

async function claimMission(userId, missionId, lang = 'bn') {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');

    const d = (await client.query(`SELECT id, title, target_type, target_value, reward, active, period, start_date, end_date, start_date::text AS start_key FROM mission_defs WHERE id = $1 AND active = true`, [missionId])).rows[0];
    if (!d) {
      await client.query('ROLLBACK');
      return { success: false, message: t(lang, 'missions_not_found') };
    }

    // ডিপোজিট-গেট: কোনো approved ডিপোজিট না থাকলে মিশন ক্লেইম বাতিল
    if (!(await hasApprovedDeposit(userId, client))) {
      await client.query('ROLLBACK');
      return { success: false, message: t(lang, 'reward_deposit_required') };
    }

    let finalReward = d.reward;

    if (d.period === 'daily') {
      const um = await client.query(
        `SELECT * FROM user_missions WHERE user_id = $1 AND mission_date = $2 FOR UPDATE`,
        [userId, today()]
      );
      const row = um.rows[0];
      if (!row) { await client.query('ROLLBACK'); return { success: false, message: t(lang, 'missions_no_progress_today') }; }

      const claimedIds = row.claimed_ids || [];
      if (claimedIds.includes(missionId)) { await client.query('ROLLBACK'); return { success: false, message: t(lang, 'missions_already_claimed') }; }

      const progress = d.target_type === 'bet_count' ? Number(row.bet_count) : Number(row.turnover);
      if (progress < Number(d.target_value)) { await client.query('ROLLBACK'); return { success: false, message: t(lang, 'missions_not_complete') }; }

      // দৈনিক মিশন রিওয়ার্ড ক্যাপ — একই দিনে সর্বোচ্চ ১০০ টাকা
      const DAILY_MISSION_CAP = require('../utils/money').RULES.dailyMissionCap;
      const claimedToday = await client.query(
        `SELECT COALESCE(SUM(md.reward),0) AS total
         FROM mission_defs md WHERE md.period = 'daily' AND md.id = ANY($1::int[])`,
        [claimedIds]
      );
      const alreadyEarned = Number(claimedToday.rows[0].total);
      const remainingCap = DAILY_MISSION_CAP - alreadyEarned;
      if (remainingCap <= 0) {
        await client.query('ROLLBACK');
        return { success: false, message: t(lang, 'missions_daily_cap_reached') };
      }
      finalReward = Math.min(d.reward, remainingCap);

      await client.query(`UPDATE users SET coins = coins + $1 WHERE id = $2`, [finalReward, userId]);
      await client.query(`UPDATE user_missions SET claimed_ids = array_append(claimed_ids, $1)
         WHERE id = $2 AND NOT ($1 = ANY(COALESCE(claimed_ids, ARRAY[]::int[])))`, [missionId, row.id]);
    } else {
      // উইকলি / স্পেশাল — mission_claims দিয়ে ট্র্যাক
      const periodKey = d.period === 'weekly' ? weekStart() : d.start_key;
      const dateFrom = d.period === 'weekly' ? weekStart() : d.start_date;
      const dateTo = d.period === 'weekly' ? weekEnd() : d.end_date;

      const already = await client.query(
        `SELECT 1 FROM mission_claims WHERE user_id = $1 AND mission_id = $2 AND period_key = $3`,
        [userId, missionId, periodKey]
      );
      if (already.rows.length > 0) { await client.query('ROLLBACK'); return { success: false, message: t(lang, 'missions_already_claimed') }; }

      const agg = await client.query(
        `SELECT COALESCE(SUM(bet_count),0) AS bet_count, COALESCE(SUM(turnover),0) AS turnover
         FROM user_missions WHERE user_id = $1 AND mission_date BETWEEN $2 AND $3`,
        [userId, dateFrom, dateTo]
      );
      const row = agg.rows[0];
      const progress = d.target_type === 'bet_count' ? Number(row.bet_count) : Number(row.turnover);
      if (progress < Number(d.target_value)) { await client.query('ROLLBACK'); return { success: false, message: t(lang, 'missions_not_complete') }; }

      await client.query(`UPDATE users SET coins = coins + $1 WHERE id = $2`, [d.reward, userId]);
      await client.query(
        `INSERT INTO mission_claims (user_id, mission_id, period_key) VALUES ($1, $2, $3)`,
        [userId, missionId, periodKey]
      );
    }

    await createBonus(client, userId, 'daily', finalReward); // টার্নওভার ৫x
    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'mission', $3)`,
      [userId, finalReward, `মিশন: ${d.title}`]
    );
    // category='mission' — 'মিশন' আইকনের ব্যাজে গণনা হবে (services/notify.js দেখুন)
    const notifResult = await client.query(
      `INSERT INTO notifications (user_id, title, message, type, category)
       VALUES ($1, 'মিশন সম্পন্ন!', $2, 'success', 'mission') RETURNING *`,
      [userId, `আপনি "${d.title}" মিশন শেষ করে ${finalReward} টাকা পেয়েছেন!`]
    );
    const notifRow = notifResult.rows[0];

    await client.query('COMMIT');

    // COMMIT-এর পরে রিয়েল-টাইম push
    try {
      const { emitToUser, emitBadgeUpdate } = require('./notify');
      emitToUser(userId, notifRow);
      emitBadgeUpdate(userId);
    } catch (e) { console.error('mission notify emit error:', e.message); }

    return { success: true, reward: finalReward, message: t(lang, 'reward_coins_received').replace('{value}', finalReward) };
  } catch (e) {
    await client.query('ROLLBACK');
    console.error('claimMission error:', e.message);
    return { success: false, message: t(lang, 'common_server_error') };
  } finally {
    client.release();
  }
}

module.exports = { updateMissionProgress, reverseMissionProgress, getMissions, claimMission };
