// services/depositGate.js
// ডিপোজিট-গেট ও দৈনিক পুরস্কার-সীমা। এখানকার সব কোয়েরি শুধু SELECT — কিছুই লেখা হয় না।
// `db` প্যারামিটার: transaction-এর ভেতরে চালাতে client পাঠানো যায়, নইলে pool।

const { pool } = require('../db');
const businessTime = require('../utils/businessTime');

// সাধারণ দৈনিক পুরস্কারের অঙ্ক (হুইল, সোনার ডিম, লাল খাম) — ছোট অঙ্কের সম্ভাবনা বেশি
const NORMAL_AMOUNTS = [5, 7, 10, 13, 15, 20];
const NORMAL_WEIGHTS = [30, 25, 20, 13, 8, 4];
// বড় অঙ্ক — শুধু হুইলে, প্রতি ইউজার ৩০ দিনে একবার
const BIG_AMOUNTS = [50, 90];
const BIG_COOLDOWN_DAYS = 30;
// একই দিনে তিন পুরস্কারের সাধারণ অঙ্কের মোট ≤ আজকের approved ডিপোজিট মোটের ৫%
const DAILY_CAP_RATE = 0.05;
const MIN_REWARD = 3;

// ইউজারের অন্তত একটি approved ডিপোজিট আছে কিনা
async function hasApprovedDeposit(userId, db = pool) {
  const r = await db.query(
    `SELECT 1 FROM payment_requests WHERE user_id = $1 AND type = 'deposit' AND status = 'approved' LIMIT 1`,
    [userId]
  );
  return r.rows.length > 0;
}

// আজকের (Asia/Dhaka) approved ডিপোজিটের মোট
async function todayApprovedDepositTotal(userId, db = pool) {
  const d = businessTime.today();
  const r = await db.query(
    `SELECT COALESCE(SUM(amount), 0) AS total FROM payment_requests
     WHERE user_id = $1 AND type = 'deposit' AND status = 'approved'
       AND updated_at >= $2 AND updated_at < $3`,
    [userId, businessTime.startOfDay(d), businessTime.endOfDay(d)]
  );
  return Number(r.rows[0].total) || 0;
}

// আজ তিন দৈনিক পুরস্কারে সাধারণ অঙ্কে মোট কত দেওয়া হয়েছে (বড় অঙ্ক বাদে)
async function todayNormalRewardTotal(userId, db = pool) {
  const d = businessTime.today();
  const w = await db.query(
    `SELECT COALESCE(SUM(prize), 0) AS total FROM wheel_spins
     WHERE user_id = $1 AND spin_date = $2 AND prize <> ALL($3::int[])`,
    [userId, d, BIG_AMOUNTS]
  );
  const p = await db.query(
    `SELECT COALESCE(SUM(amount), 0) AS total FROM daily_rewards
     WHERE user_id = $1 AND claim_date = $2 AND reward_type IN ('red_packet', 'golden_egg')`,
    [userId, d]
  );
  return Number(w.rows[0].total) + Number(p.rows[0].total);
}

// গত ৩০ দিনে ৫০/৯০ হুইল-পুরস্কার পেয়েছে কিনা
async function hasRecentBigPrize(userId, db = pool) {
  const since = businessTime.addDays(businessTime.today(), -BIG_COOLDOWN_DAYS);
  const r = await db.query(
    `SELECT 1 FROM wheel_spins WHERE user_id = $1 AND prize = ANY($2::int[]) AND spin_date > $3 LIMIT 1`,
    [userId, BIG_AMOUNTS, since]
  );
  return r.rows.length > 0;
}

// সীমা ছুঁলে পুরস্কার অবশিষ্ট সীমা পর্যন্ত কমে, তবে অন্তত MIN_REWARD (৩ টাকা)
function capReward(prize, depositTotal, usedToday) {
  const remaining = Math.floor(Number(depositTotal) * DAILY_CAP_RATE) - Number(usedToday);
  return Math.max(MIN_REWARD, Math.min(prize, remaining));
}

module.exports = {
  hasApprovedDeposit, todayApprovedDepositTotal, todayNormalRewardTotal, hasRecentBigPrize, capReward,
  NORMAL_AMOUNTS, NORMAL_WEIGHTS, BIG_AMOUNTS, BIG_COOLDOWN_DAYS, DAILY_CAP_RATE, MIN_REWARD
};
