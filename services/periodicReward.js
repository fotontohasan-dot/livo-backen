// services/periodicReward.js
// সাপ্তাহিক ক্যাশব্যাক + মাসিক রিওয়ার্ড।
// সাপ্তাহিক: গত ৭ দিনের নিট লস (bet - win) এর ১০%, সর্বোচ্চ ৫০০০০, সপ্তাহে একবার।
// মাসিক: গত ক্যালেন্ডার মাসের sports turnover টয়ার বোনাস, মাসে একবার।

const { pool } = require('../db');
const { createBonus } = require('./turnover');
const { t } = require('../utils/i18n');
const businessTime = require('../utils/businessTime');
const { hasApprovedDeposit } = require('./depositGate');

const WEEKLY_RATE = 0.10;
const WEEKLY_MAX = 500; // সাপ্তাহিক সর্বোচ্চ ৫০০ (এবং যোগ্য টার্নওভারের ০.৫%)
const MONTHLY_MAX = 1000; // মাসিক সর্বোচ্চ ১০০০ (এবং যোগ্য টার্নওভারের ০.৫%)
const TURNOVER_CAP_RATE = 0.005;
const WEEKLY_MIN = 50; // সর্বনিম ক্লেইম

// মাসিক টিয়ার (গত মাসের মোট বাজি → বোনাস)
const MONTHLY_TIERS = [
  { min: 50000, bonus: 500 },
  { min: 200000, bonus: 2500 },
  { min: 500000, bonus: 7000 },
  { min: 1000000, bonus: 15000 }
];

// সপ্তাহের শনাক্তকার (যেমন 2026-W08) — ক্লেইম ডুপ্লিকেট আটকাতে
function weekKey(d = new Date()) {
  // সার্ভার-লোকাল (UTC) তারিখ নয় — Asia/Dhaka ব্যবসায়িক তারিখ
  const [by, bm, bd] = businessTime.businessDay(d).split('-').map(Number);
  const date = new Date(Date.UTC(by, bm - 1, bd));
  const dayNum = (date.getUTCDay() + 6) % 7;
  date.setUTCDate(date.getUTCDate() - dayNum + 3);
  const firstThursday = new Date(Date.UTC(date.getUTCFullYear(), 0, 4));
  const week = 1 + Math.round(((date - firstThursday) / 86400000 - 3 + ((firstThursday.getUTCDay() + 6) % 7)) / 7);
  return `${date.getUTCFullYear()}-W${String(week).padStart(2, '0')}`;
}

// গত মাসের কী (যেমন 2026-05)
function lastMonthKey(d = new Date()) {
  const [by, bm] = businessTime.businessDay(d).split('-').map(Number);
  const x = new Date(Date.UTC(by, bm - 2, 1)); // গত মাস (জানুয়ারিতে আগের বছরের ডিসেম্বর)
  return `${x.getUTCFullYear()}-${String(x.getUTCMonth() + 1).padStart(2, '0')}`;
}

// ==================== সাপ্তাহিক ক্যাশব্যাক ====================
async function getWeeklyStatus(userId) {
  // গত ৭ দিনের নিট লস: ক্যাসিনো/লাইভ daily_losses থেকে; স্পোর্টস সেটেল হওয়া বেট থেকে
  // (services/cashback.js sportsTotals — দৈনিক ক্যাশব্যাকের একই সূত্র)। হার ও সীমা অপরিবর্তিত।
  const today = businessTime.today();
  const r = await pool.query(
    `SELECT COALESCE(SUM(total_bet),0) AS bet, COALESCE(SUM(total_win),0) AS win
     FROM daily_losses
     WHERE user_id = $1 AND loss_date >= $2::date - INTERVAL '7 days' AND category <> 'sports'`,
    [userId, today]
  );
  const sports = await require('./cashback').sportsTotals(
    pool, userId, businessTime.startOfDay(businessTime.addDays(today, -7)), businessTime.endOfDay(today)
  );
  const totalBet = Number(r.rows[0].bet) + sports.bet;
  const netLoss = totalBet - (Number(r.rows[0].win) + sports.win);
  let amount = netLoss > 0 ? Math.floor(netLoss * WEEKLY_RATE) : 0;
  // যোগ্য টার্নওভার = একই ৭ দিনের মোট বাজি; রিওয়ার্ড তার ০.৫%-এর বেশি হবে না
  const turnoverCap = Math.floor(totalBet * TURNOVER_CAP_RATE);
  if (amount > turnoverCap) amount = turnoverCap;
  if (amount > WEEKLY_MAX) amount = WEEKLY_MAX;

  const wk = weekKey();
  const claimed = await pool.query(
    `SELECT id FROM periodic_claims WHERE user_id = $1 AND claim_type = 'weekly' AND period_key = $2`,
    [userId, wk]
  );

  return {
    netLoss: netLoss > 0 ? netLoss : 0,
    amount,
    available: amount >= WEEKLY_MIN && claimed.rows.length === 0,
    claimed: claimed.rows.length > 0,
    weekKey: wk
  };
}

async function claimWeekly(userId, lang = 'bn') {
  // ডিপোজিট-গেট: কোনো approved ডিপোজিট না থাকলে বাতিল
  if (!(await hasApprovedDeposit(userId))) return { success: false, message: t(lang, 'reward_deposit_required') };
  const status = await getWeeklyStatus(userId);
  if (status.claimed) return { success: false, message: t(lang, 'weekly_cashback_already_claimed') };
  if (!status.available) return { success: false, message: t(lang, 'weekly_cashback_below_min').replace('{value}', WEEKLY_MIN) };

  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    // রি-চেক ও লক
    const dup = await client.query(
      `SELECT id FROM periodic_claims WHERE user_id = $1 AND claim_type = 'weekly' AND period_key = $2 FOR UPDATE`,
      [userId, status.weekKey]
    );
    if (dup.rows.length > 0) {
      await client.query('ROLLBACK');
      return { success: false, message: t(lang, 'weekly_cashback_already_claimed') };
    }

    await client.query(`UPDATE users SET coins = coins + $1 WHERE id = $2`, [status.amount, userId]);
    await createBonus(client, userId, 'daily', status.amount); // টার্নওভার ৫x
    await client.query(
      `INSERT INTO periodic_claims (user_id, claim_type, period_key, amount) VALUES ($1, 'weekly', $2, $3)`,
      [userId, status.weekKey, status.amount]
    );
    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'weekly_cashback', 'সাপ্তাহিক ক্যাশবক')`,
      [userId, status.amount]
    );
    await client.query(
      `INSERT INTO notifications (user_id, title, message, type) VALUES ($1, 'সপ্তাহিক ক্যাশব্যাক!', $2, 'success')`,
      [userId, `আপনি ${status.amount} টাকা সপ্তাহিক ক্যাশব্যাক পেয়েছেন!`]
    );
    await client.query('COMMIT');
    return { success: true, amount: status.amount, message: t(lang, 'reward_coins_received_status_amount').replace('{value}', status.amount) };
  } catch (e) {
    await client.query('ROLLBACK');
    console.error('claimWeekly error:', e.message);
    return { success: false, message: t(lang, 'common_server_error') };
  } finally {
    client.release();
  }
}

// ==================== মাসিক রিওয়ার্ড ====================
async function getMonthlyStatus(userId) {
  // গত মাসের মোট বাজি (sports + casino — daily_losses.total_bet)
  const mk = lastMonthKey();
  const r = await pool.query(
    `SELECT COALESCE(SUM(total_bet),0) AS turnover
     FROM daily_losses
     WHERE user_id = $1
       AND to_char(loss_date, 'YYYY-MM') = $2`,
    [userId, mk]
  );
  const turnover = Number(r.rows[0].turnover);

  // সর্বোচ্ প্রাপ্য টিয়ার
  let bonus = 0;
  for (const t of MONTHLY_TIERS) {
    if (turnover >= t.min) bonus = t.bonus;
  }
  // গত মাসের যোগ্য টার্নওভারের ০.৫%-এর বেশি নয়, সর্বোচ্চ ১০০০
  const monthlyTurnoverCap = Math.floor(turnover * TURNOVER_CAP_RATE);
  if (bonus > monthlyTurnoverCap) bonus = monthlyTurnoverCap;
  if (bonus > MONTHLY_MAX) bonus = MONTHLY_MAX;

  const claimed = await pool.query(
    `SELECT id FROM periodic_claims WHERE user_id = $1 AND claim_type = 'monthly' AND period_key = $2`,
    [userId, mk]
  );

  return {
    turnover,
    bonus,
    available: bonus > 0 && claimed.rows.length === 0,
    claimed: claimed.rows.length > 0,
    monthKey: mk,
    tiers: MONTHLY_TIERS
  };
}

async function claimMonthly(userId, lang = 'bn') {
  // ডিপোজিট-গেট: কোনো approved ডিপোজিট না থাকলে বাতিল
  if (!(await hasApprovedDeposit(userId))) return { success: false, message: t(lang, 'reward_deposit_required') };
  const status = await getMonthlyStatus(userId);
  if (status.claimed) return { success: false, message: t(lang, 'monthly_reward_already_claimed_alt') };
  if (!status.available) return { success: false, message: t(lang, 'monthly_reward_turnover_insufficient') };

  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const dup = await client.query(
      `SELECT id FROM periodic_claims WHERE user_id = $1 AND claim_type = 'monthly' AND period_key = $2 FOR UPDATE`,
      [userId, status.monthKey]
    );
    if (dup.rows.length > 0) {
      await client.query('ROLLBACK');
      return { success: false, message: t(lang, 'monthly_reward_already_claimed') };
    }

    await client.query(`UPDATE users SET coins = coins + $1 WHERE id = $2`, [status.bonus, userId]);
    await createBonus(client, userId, 'daily', status.bonus); // টার্নওভার ৫x
    await client.query(
      `INSERT INTO periodic_claims (user_id, claim_type, period_key, amount) VALUES ($1, 'monthly', $2, $3)`,
      [userId, status.monthKey, status.bonus]
    );
    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'monthly_reward', 'মাসিক রিওয়ার্ড')`,
      [userId, status.bonus]
    );
    await client.query(
      `INSERT INTO notifications (user_id, title, message, type) VALUES ($1, 'মাসিক রিওয়ার্!', $2, 'success')`,
      [userId, `আপনি ${status.bonus} টাকা মাসিক রিওয়ার্ড পেয়েছেন!`]
    );
    await client.query('COMMIT');
    return { success: true, amount: status.bonus, message: t(lang, 'reward_coins_received_status_bonus').replace('{value}', status.bonus) };
  } catch (e) {
    await client.query('ROLLBACK');
    console.error('claimMonthly error:', e.message);
    return { success: false, message: t(lang, 'common_server_error') };
  } finally {
    client.release();
  }
}

module.exports = { getWeeklyStatus, claimWeekly, getMonthlyStatus, claimMonthly };
