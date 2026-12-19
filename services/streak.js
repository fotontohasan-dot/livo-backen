// services/streak.js
// উইন স্ট্রিক বোনাস — পরপর ক্যাসিনো গেম জিতলে স্ট্রিক বাড়ে, হারলে ০।
// নির্দিষ্ট স্ট্রিকে পৌঁছালে অতিরিক্ত বোনাস টাকা।

const { pool } = require('../db');
const { createBonus } = require('./turnover');

// পুরনো নিয়ম (ফিক্সড): 3win=50, 5win=150, 7win=400, 10win=1000 — বাতিল
// এরপর ২০% (১০০ বাজিতে ২০ বোনাস) → ৫% (১০০ বাজিতে ৫ বোনাস) → এখন ০.০৫%
// (১০০ টাকা বাজিতে ০.০৫ টাকা বোনাস)। coins কলাম NUMERIC(14,2), তাই ফ্র্যাকশনাল
// মান নিরাপদে সাপোর্ট করে — তাই আর Math.round দিয়ে পূর্ণসংখ্যায় বৃত্তাকার করা
// হয় না, শুধু ২ দশমিক ঘরে রাউন্ড করা হয়।
// Bonus = Min(Max(বাজি × 0.05%, ০.০৫), ৫)
const STREAK_INTERVAL = 3;
const STREAK_MIN_BONUS = 0.05;
const STREAK_MAX_BONUS = 5;
const STREAK_PERCENT = 0.0005;

function calcStreakBonus(betAmount) {
  const raw = Number(betAmount || 0) * STREAK_PERCENT;
  const bounded = Math.min(STREAK_MAX_BONUS, Math.max(STREAK_MIN_BONUS, raw));
  return Math.round(bounded * 100) / 100; // ২ দশমিক ঘর পর্যন্ত (coins NUMERIC(14,2))
}

// গেমের ফলাফল রেকর্ড করা।
// won = true (জিতেছে) হলে স্ট্রিক +১, false হলে ০।
// প্রতি ৩ জয়ে (multiples of 3) বাজির উপর ভিত্তি করে বোনাস দেয়।
// betAmount = এই জয়ের বাজির পরিমাণ (বোনাস ক্যালকুলেশনে ব্যবহৃত হয়)
// ফেরত: { streak, bonus, milestone } — bonus > 0 হলে মাইলস্টোন হিট
async function recordGameResult(userId, won, betAmount) {
  try {
    if (!won) {
      // হারলে স্ট্রিক রিসেট
      await pool.query(`UPDATE users SET win_streak = 0 WHERE id = $1`, [userId]);
      return { streak: 0, bonus: 0, milestone: 0 };
    }

    // স্ট্রিক বৃদ্ধি ও মাইলস্টোন বোনাস — একই ট্রানজেকশনে।
    //
    // আগে স্ট্রিক আলাদা কোয়েরিতে কমিট হয়ে যেত, তারপর বোনাস আলাদা ট্রানজেকশনে।
    // বোনাস ব্যর্থ হলে স্ট্রিক বেড়েই থাকত কিন্তু বোনাস হারিয়ে যেত, আর পরের
    // জয়ে স্ট্রিক ৪ হয়ে যাওয়ায় মাইলস্টোনটা আর কখনো ফিরত না।
    //
    // FOR UPDATE লক: একই ইউজারের দুটো জয় একসাথে সেটেল হলে আগে দুটোই একই
    // স্ট্রিক নম্বর দেখতে পারত এবং একই মাইলস্টোনের বোনাস দুবার দিত। লকের
    // ফলে দুটো জয় ক্রমানুসারে প্রক্রিয়া হয়।
    const client = await pool.connect();
    try {
      await client.query('BEGIN');
      await client.query('SELECT id FROM users WHERE id = $1 FOR UPDATE', [userId]);

      const upd = await client.query(
        `UPDATE users
           SET win_streak = COALESCE(win_streak,0) + 1,
               best_streak = GREATEST(COALESCE(best_streak,0), COALESCE(win_streak,0) + 1)
         WHERE id = $1
         RETURNING win_streak`,
        [userId]
      );
      const streak = upd.rows[0] ? upd.rows[0].win_streak : 0;

      // প্রতি ৩ জয়ে বোনাস (৩, ৬, ৯, ১২...)
      if (streak > 0 && streak % STREAK_INTERVAL === 0) {
        const bonus = calcStreakBonus(betAmount);
        // টাকা নিজে থেকে যোগ হয় না — জমা থাকে, ইউজার স্ট্রিক পাতায় ক্লেম করে (claimStreakBonus)
        await client.query(
          `INSERT INTO streak_bonuses (user_id, streak, amount) VALUES ($1, $2, $3)`,
          [userId, streak, bonus]
        );
        await client.query(
          `INSERT INTO notifications (user_id, title, message, type)
           VALUES ($1, 'উইন স্ট্রিক!', $2, 'success')`,
          [userId, `🔥 ${streak} টানা জয়! স্ট্রিক পাতা থেকে ${bonus} টাকা বোনাস ক্লেম করুন।`]
        );
        await client.query('COMMIT');
        return { streak, bonus, milestone: streak };
      }

      await client.query('COMMIT');
      return { streak, bonus: 0, milestone: 0 };
    } catch (e) {
      await client.query('ROLLBACK').catch(() => {});
      throw e;
    } finally {
      client.release();
    }
  } catch (e) {
    console.error('recordGameResult error:', e.message);
    return { streak: 0, bonus: 0, milestone: 0 };
  }
}

// স্ট্রিক অবস্থা দেখা
async function getStreak(userId) {
  const u = await pool.query(`SELECT win_streak, best_streak FROM users WHERE id = $1`, [userId]);
  const current = u.rows[0] ? (u.rows[0].win_streak || 0) : 0;
  const best = u.rows[0] ? (u.rows[0].best_streak || 0) : 0;

  // পরের মাইলস্টোন (পরের ৩-এর গুণিতক)
  const next = (Math.floor(current / STREAK_INTERVAL) + 1) * STREAK_INTERVAL;

  const history = (await pool.query(
    `SELECT amount, description, created_at FROM coin_transactions
     WHERE user_id = $1 AND type = 'win_streak' ORDER BY created_at DESC LIMIT 20`,
    [userId]
  )).rows;

  // views/profile/streak.ejs মাইলস্টোনের তালিকা আর পরের মাইলস্টোনের গুণক
  // দুটোই রেন্ডার করে। ফিক্সড-বোনাস নিয়ম থেকে ডায়নামিক নিয়মে যাওয়ার সময়
  // এই দুটো ফিল্ড বাদ পড়ে গিয়েছিল, ফলে `streak.milestones.forEach` undefined-এ
  // throw করত এবং /profile/streak সবসময় ৫০০ দিত। এখন বর্তমান নিয়ম থেকেই
  // ডেরাইভ করা হচ্ছে — প্রতি STREAK_INTERVAL জয়ে বাজির STREAK_PERCENT অংশ।
  const milestones = [1, 2, 3, 4, 5].map((i) => ({
    streak: i * STREAK_INTERVAL,
    multiplier: STREAK_PERCENT
  }));

  const pending = (await pool.query(
    `SELECT id, streak, amount, created_at FROM streak_bonuses
      WHERE user_id = $1 AND claimed_at IS NULL ORDER BY id`,
    [userId]
  )).rows.map((r) => ({ id: r.id, streak: r.streak, amount: Number(r.amount), createdAt: r.created_at }));

  return {
    current,
    best,
    pending,
    nextMilestone: next,
    nextMultiplier: STREAK_PERCENT,
    milestones,
    nextBonusNote: `বাজির ০.০৫% (সর্বনিম্ন ${STREAK_MIN_BONUS}, সর্বোচ্চ ${STREAK_MAX_BONUS} টাকা)`,
    interval: STREAK_INTERVAL,
    minBonus: STREAK_MIN_BONUS,
    maxBonus: STREAK_MAX_BONUS,
    history
  };
}

/**
 * জমা থাকা টানা-জয় বোনাস ক্লেম — ইউজার নিজে চাপলে, একবারই।
 * টাকা যোগ + টার্নওভার (৫x) + লেনদেন-ইতিহাস, একই ট্রানজেকশনে।
 */
async function claimStreakBonus(userId, bonusId) {
  const id = Number(bonusId);
  if (!Number.isSafeInteger(id) || id <= 0) return { success: false, reason: 'not_found' };
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const r = await client.query(
      `SELECT id, streak, amount, claimed_at FROM streak_bonuses WHERE id = $1 AND user_id = $2 FOR UPDATE`,
      [id, userId]
    );
    const row = r.rows[0];
    if (!row || row.claimed_at) {
      await client.query('ROLLBACK');
      return { success: false, reason: row ? 'already_claimed' : 'not_found' };
    }
    const amount = Number(row.amount);
    await client.query('UPDATE streak_bonuses SET claimed_at = NOW() WHERE id = $1', [id]);
    await client.query('UPDATE users SET coins = coins + $1 WHERE id = $2', [amount, userId]);
    await createBonus(client, userId, 'daily', amount); // টার্নওভার ৫x
    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'win_streak', $3)`,
      [userId, amount, `${row.streak} টানা জয় বোনাস`]
    );
    await client.query('COMMIT');
    return { success: true, amount };
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    console.error('claimStreakBonus error:', e.message);
    return { success: false, reason: 'error' };
  } finally {
    client.release();
  }
}

module.exports = { recordGameResult, getStreak, calcStreakBonus, claimStreakBonus };
