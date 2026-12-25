// services/loyalty.js
// লয়্যালটি পয়েন্ট — প্রতি বাজিতে পয়েন্ট জমে, পরে টাকায় রূপান্তর করা যায়।
// নিয়ম: প্রতি ১০০ বাজিতে ১ পয়েন্ট। ১০০ পয়েন্ট = ১০ টাকা (রূপান্তরে)।

const { pool } = require('../db');
const { createBonus } = require('./turnover');
const { t } = require('../utils/i18n');

const POINTS_PER_100_STAKE = 1;   // প্রতি ১০০ বাজিতে ১ পয়েন্ট
const POINT_TO_COIN = 0.1;        // ১ পয়েন্ট = ০.১ টাকা (১০০ পয়েন্ট = ১০ টাকা)
const MIN_REDEEM = 100;           // সর্বনিম্ন ১০০ পয়েন্ট রূপান্তর

// ==================== বাজিতে পয়েন্ট যোগ ====================
async function addPoints(userId, stake) {
  if (!stake || stake <= 0) return;
  const points = Math.floor(stake / 100) * POINTS_PER_100_STAKE;
  if (points <= 0) return;
  // পয়েন্ট আপডেট ও লেজার-ইনসার্ট আগে দুটো আলাদা কোয়েরি ছিল। প্রথমটা সফল হয়ে
  // দ্বিতীয়টা ব্যর্থ হলে (কানেকশন ড্রপ, ডেডলক) ইউজারের পয়েন্ট বেড়ে যেত কিন্তু
  // লেজারে কোনো রেকর্ড থাকত না — ব্যালেন্স ও ইতিহাস স্থায়ীভাবে অসামঞ্জস্যপূর্ণ।
  // এখন একই ট্রানজেকশনে, তাই দুটোই হয় নয়তো কোনোটাই হয় না।
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    await client.query(`UPDATE users SET loyalty_points = COALESCE(loyalty_points,0) + $1 WHERE id = $2`, [points, userId]);
    await client.query(
      `INSERT INTO loyalty_ledger (user_id, points, reason) VALUES ($1, $2, 'earn')`,
      [userId, points]
    );
    await client.query('COMMIT');
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    console.error('addPoints error:', e.message);
  } finally {
    client.release();
  }
}

// বাতিল হওয়া বাজির পয়েন্ট ফেরত (ভাঙিয়ে ফেললে শূন্যের নিচে নামে না)
async function reversePoints(userId, stake) {
  const points = Math.floor(Number(stake) / 100) * POINTS_PER_100_STAKE;
  if (!(points > 0)) return;
  await pool.query(
    `WITH u AS (SELECT id, LEAST(COALESCE(loyalty_points, 0), $1::int) AS cut FROM users WHERE id = $2 FOR UPDATE),
          done AS (UPDATE users SET loyalty_points = COALESCE(loyalty_points, 0) - u.cut FROM u WHERE users.id = u.id AND u.cut > 0 RETURNING u.cut)
     INSERT INTO loyalty_ledger (user_id, points, reason) SELECT $2, -cut, 'void' FROM done`, [points, userId]);
}

// ==================== পয়েন্ট অবস্থা ====================
async function getLoyalty(userId) {
  const u = await pool.query(`SELECT loyalty_points FROM users WHERE id = $1`, [userId]);
  const points = u.rows[0] ? (u.rows[0].loyalty_points || 0) : 0;

  const history = (await pool.query(
    `SELECT id, points, reason, created_at FROM loyalty_ledger WHERE user_id = $1 ORDER BY created_at DESC LIMIT 20`,
    [userId]
  )).rows;

  return {
    points,
    coinValue: Math.floor(points * POINT_TO_COIN),
    minRedeem: MIN_REDEEM,
    pointToCoin: POINT_TO_COIN,
    history
  };
}

// ==================== পয়েন্ট টাকায় রূপান্তর ====================
async function redeemPoints(userId, redeemPoints, lang = 'bn') {
  const pts = parseInt(redeemPoints);
  if (isNaN(pts) || pts < MIN_REDEEM) {
    return { success: false, message: t(lang, 'loyalty_min_redeem').replace('{value}', MIN_REDEEM) };
  }

  const client = await pool.connect();
  try {
    await client.query('BEGIN');

    const u = await client.query(`SELECT loyalty_points FROM users WHERE id = $1 FOR UPDATE`, [userId]);
    const have = u.rows[0] ? (u.rows[0].loyalty_points || 0) : 0;

    if (have < pts) {
      await client.query('ROLLBACK');
      return { success: false, message: t(lang, 'loyalty_insufficient_points') };
    }

    const coins = Math.floor(pts * POINT_TO_COIN);
    if (coins <= 0) {
      await client.query('ROLLBACK');
      return { success: false, message: t(lang, 'loyalty_amount_too_small') };
    }

    await client.query(`UPDATE users SET loyalty_points = loyalty_points - $1, coins = coins + $2 WHERE id = $3 AND loyalty_points >= $1`, [pts, coins, userId]);
    await createBonus(client, userId, 'daily', coins); // টার্নওভার ৫x
    await client.query(
      `INSERT INTO loyalty_ledger (user_id, points, reason) VALUES ($1, $2, 'redeem')`,
      [userId, -pts]
    );
    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'loyalty_redeem', $3)`,
      [userId, coins, `${pts} পয়েন্ট রূপান্তর`]
    );
    await client.query(
      `INSERT INTO notifications (user_id, title, message, type) VALUES ($1, 'পয়েন্ট রূপান্তর', $2, 'success')`,
      [userId, `${pts} পয়েন্ট = ${coins} টাকা যোগ হয়েছে!`]
    );

    await client.query('COMMIT');
    return { success: true, coins, message: t(lang, 'reward_coins_received_coins').replace('{value}', coins) };
  } catch (e) {
    await client.query('ROLLBACK');
    console.error('redeemPoints error:', e.message);
    return { success: false, message: t(lang, 'common_server_error') };
  } finally {
    client.release();
  }
}

module.exports = { addPoints, reversePoints, getLoyalty, redeemPoints };
