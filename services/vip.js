// services/vip.js
// VIP লেভেল সিস্টেম — মোট লাইফটাইম টার্নওভার (বাজি) অনুযায়ী লেভেল।
// বাজি ধরলে total_turnover বাড়ে; নতুন লেভেলে পৌঁছালে আপগ্রেড বোনাস।

const { parseNumber } = require('../utils/numberRules');
const { pool } = require('../db');
const { createBonus } = require('./turnover');

// ==================== বাজিতে টার্নওভার যোগ + লেভেল চেক ====================
// গেম/স্পোর্টস বাজির পর ডাকা হবে।
// বাতিল হওয়া বাজির VIP টার্নওভার ফেরত (Scorpio: হিসাবের পরে বাতিল)। লেভেল নামে না, শূন্যের নিচেও না।
async function reverseVipTurnover(userId, amount) {
  if (!amount || amount <= 0) return;
  await pool.query(
    'UPDATE users SET total_turnover = GREATEST(COALESCE(total_turnover,0) - $1, 0) WHERE id = $2',
    [amount, userId]
  );
}

async function addVipTurnover(userId, amount) {
  if (!amount || amount <= 0) return;
  try {
    // মোট টার্নওভার বাড়াও
    const upd = await pool.query(
      `UPDATE users SET total_turnover = COALESCE(total_turnover,0) + $1 WHERE id = $2 RETURNING total_turnover, vip_level`,
      [amount, userId]
    );
    if (upd.rowCount === 0) return;

    const totalTurnover = Number(upd.rows[0].total_turnover);
    const currentLevel = upd.rows[0].vip_level || 0;

    // এই টার্নওভারে সর্বোচ্চ কোন লেভেল প্রাপ্য?
    const lvlRes = await pool.query(
      `SELECT * FROM vip_levels WHERE min_turnover <= $1 ORDER BY level DESC LIMIT 1`,
      [totalTurnover]
    );
    if (lvlRes.rows.length === 0) return;

    const newLevel = lvlRes.rows[0].level;

    // লেভেল বেড়েছে? — আপগ্রেড বোনাস
    if (newLevel > currentLevel) {
      const bonus = lvlRes.rows[0].upgrade_bonus || 0;
      const name = lvlRes.rows[0].name;

      // লেভেল আপগ্রেডটা atomic ভাবে করা হয় (`vip_level < $1` গার্ড সহ)। আগে শর্তহীন UPDATE ছিল,
      // আর উপরের currentLevel পড়া হয়েছিল আলাদা কোয়েরিতে — একই ইউজারের দুইটা বাজি একসাথে এলে
      // দুটোই একই পুরনো currentLevel দেখত, দুটোই newLevel > currentLevel পেত এবং দুটোই
      // upgrade_bonus ক্রেডিট করত (একই আপগ্রেডের বোনাস দুইবার)। এখন কেবল যে কোয়েরিটা আসলে
      // লেভেল বাড়িয়েছে (rowCount === 1) সেটাই বোনাস দেয়; হেরে যাওয়া কলটা কিছুই করে না।
      // লেভেল আপগ্রেড ও আপগ্রেড বোনাস — একই ট্রানজেকশনে।
      //
      // আগে লেভেল আলাদা কোয়েরিতে কমিট হয়ে যেত, তারপর বোনাস আলাদা ট্রানজেকশনে।
      // বোনাস ব্যর্থ হলে ইউজার লেভেল পেয়ে যেত কিন্তু বোনাস হারাত — আর
      // `vip_level < $1` গার্ডের কারণে পরের বাজিতেও আর কখনো বোনাসটা পেত না,
      // কারণ লেভেল ইতিমধ্যে বেড়ে গেছে। টাকাটা নিঃশব্দে হারিয়ে যেত।
      //
      // গার্ডটা রাখা হয়েছে — সমান্তরাল দুটো বাজি একই আপগ্রেডের বোনাস দুবার
      // দিতে পারবে না; শুধু যে ট্রানজেকশন আসলে লেভেল বাড়িয়েছে সেটাই বোনাস দেয়।
      const client = await pool.connect();
      try {
        await client.query('BEGIN');
        const levelUp = await client.query(
          `UPDATE users SET vip_level = $1 WHERE id = $2 AND COALESCE(vip_level, 0) < $1 RETURNING id`,
          [newLevel, userId]
        );
        if (levelUp.rowCount === 0) {
          await client.query('ROLLBACK');
          return;
        }

        // বোনাস সাথে সাথে জমা নয় — স্ক্র্যাচ কার্ড (মালিকের সিদ্ধান্ত, ডিসেম্বর ২০২৬)। ইউজার কার্ড ঘষলে
        // claimScratchCard() টাকা জমা দেয় (আগের মতোই coins + টার্নওভার + লেজার + reward history)।
        if (bonus > 0) {
          await client.query(
            `INSERT INTO vip_scratch_cards (user_id, to_level, level_name, amount) VALUES ($1, $2, $3, $4)
             ON CONFLICT (user_id, to_level) DO NOTHING`,
            [userId, newLevel, name, bonus]
          );
        }
        // আপগ্রেড ও পুরস্কার ইতিহাস — একই ট্রানজেকশনে (অ্যাডমিন VIP হিস্ট্রি/অ্যানালিটিক্স এই টেবিল পড়ে)
        await client.query(
          `INSERT INTO vip_upgrade_history (user_id, from_level, to_level, bonus, total_turnover_at_upgrade)
           VALUES ($1, $2, $3, $4, $5)`,
          [userId, currentLevel, newLevel, bonus, totalTurnover]
        );
        await client.query('COMMIT');
      } catch (e) {
        await client.query('ROLLBACK').catch(() => {});
        throw e;
      } finally {
        client.release();
      }
      await pool.query(
        `INSERT INTO notifications (user_id, title, message, type)
         VALUES ($1, 'VIP আপগ্রেড!', $2, 'success')`,
        [userId, `অভিনন্দন! আপনি VIP ${name} (লেভেল ${newLevel}) হয়েছেন।${bonus > 0 ? ' আপনার উপহার কার্ড অপেক্ষা করছে — VIP পেজে ঘষে দেখুন!' : ''}`]
      );
    }
  } catch (e) {
    console.error('addVipTurnover error:', e.message);
  }
}

// ==================== VIP উপহার কার্ড (স্ক্র্যাচ) ====================
/** ইউজারের কার্ড, নতুন আগে। না-ঘষা কার্ডের পরিমাণ ফেরত দেওয়া হয় না (পেজের সোর্সেও দেখা যাবে না)। */
async function listScratchCards(userId) {
  const r = await pool.query(
    `SELECT id, to_level, level_name, amount, claimed_at FROM vip_scratch_cards WHERE user_id = $1 ORDER BY claimed_at NULLS FIRST, id DESC`,
    [userId]
  );
  return r.rows.map((c) => ({
    id: c.id, to_level: c.to_level, level_name: c.level_name, claimed: !!c.claimed_at,
    ...(c.claimed_at ? { amount: Number(c.amount) } : {})
  }));
}

/**
 * কার্ড ঘষা: নিজের না-ঘষা কার্ড হলে টাকা জমা (একই transaction-এ, row lock সহ) — ঠিক একবার।
 * আগে ঘষা কার্ডে আবার চাপলে একই পরিমাণ দেখায়, টাকা আর জমা হয় না।
 * @returns {Promise<{success:boolean, amount?:number, alreadyClaimed?:boolean}>}
 */
async function claimScratchCard(userId, cardId) {
  const id = Number(cardId);
  if (!Number.isSafeInteger(id) || id <= 0) return { success: false };
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const r = await client.query(
      `SELECT id, to_level, level_name, amount, claimed_at FROM vip_scratch_cards WHERE id = $1 AND user_id = $2 FOR UPDATE`,
      [id, userId]
    );
    const card = r.rows[0];
    if (!card) { await client.query('ROLLBACK'); return { success: false }; }
    const amount = Number(card.amount);
    if (card.claimed_at) { await client.query('ROLLBACK'); return { success: true, amount, alreadyClaimed: true }; }
    const label = `VIP ${card.level_name || card.to_level} আপগ্রেড বোনাস`;
    await client.query('UPDATE vip_scratch_cards SET claimed_at = NOW() WHERE id = $1', [id]);
    await client.query('UPDATE users SET coins = coins + $1 WHERE id = $2', [amount, userId]);
    await createBonus(client, userId, 'daily', amount); // টার্নওভার — আগের মতোই
    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'vip_upgrade', $3)`,
      [userId, amount, label]
    );
    await client.query(
      `INSERT INTO vip_reward_history (user_id, vip_level, reward_type, amount, description)
       VALUES ($1, $2, 'upgrade_bonus', $3, $4)`,
      [userId, card.to_level, amount, label]
    );
    await client.query('COMMIT');
    return { success: true, amount, alreadyClaimed: false };
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    throw e;
  } finally {
    client.release();
  }
}

// ==================== VIP স্ট্যাটাস দেখা ====================
async function getVipStatus(userId) {
  const u = await pool.query(
    `SELECT total_turnover, vip_level FROM users WHERE id = $1`,
    [userId]
  );
  const totalTurnover = u.rows[0] ? Number(u.rows[0].total_turnover) : 0;
  const level = u.rows[0] ? (u.rows[0].vip_level || 0) : 0;

  const levels = (await pool.query(`SELECT id, level, name, icon, min_turnover, upgrade_bonus, weekly_bonus, monthly_bonus, birthday_bonus, daily_bonus, deposit_bonus_percent, cashback_percent, withdrawal_limit, priority_support, exclusive_events, is_active FROM vip_levels ORDER BY level ASC`)).rows;

  const current = levels.find(l => l.level === level) || levels[0];
  const next = levels.find(l => l.level === level + 1) || null;

  let progress = 1000;
  let toNext = 0;
  if (next) {
    const span = Number(next.min_turnover) - Number(current.min_turnover);
    const done = totalTurnover - Number(current.min_turnover);
    // Scale progress to 1000 instead of 100 as requested
    progress = span > 0 ? Math.min(1000, Math.floor((done / span) * 1000)) : 0;
    toNext = Math.max(0, Number(next.min_turnover) - totalTurnover);
  }

  return { totalTurnover, level, current, next, progress, toNext, levels };
}

// ==================== Admin: VIP Level Management ====================
async function listVipLevelsAdmin() {
  return (await pool.query(`SELECT * FROM vip_levels ORDER BY level ASC`)).rows;
}

async function upsertVipLevel(data) {
  const level = parseNumber(data.level, { max: 10000 });
  if (level === null) throw new Error('অবৈধ VIP লেভেল নম্বর');

  const name = String(data.name || '').trim().slice(0, 40) || `Level ${level}`;
  // খালি ঘর = ০; অবৈধ, ঋণাত্মক বা সীমার বাইরের মান নীরবে ০ না হয়ে পুরো সেভ আটকায়
  const num = (v, rule) => {
    if (v === undefined || v === null || v === '') return 0;
    const n = parseNumber(v, rule);
    if (n === null) throw new Error('অবৈধ VIP সংখ্যা');
    return n;
  };
  const MONEY = { max: 10000000, decimals: 2 }, WHOLE = { max: 10000000 }, PERCENT = { max: 100, decimals: 2 };

  const existing = await pool.query(`SELECT id FROM vip_levels WHERE level = $1`, [level]);
  const fields = {
    name,
    min_turnover: num(data.min_turnover, { max: 1000000000000, decimals: 2 }),
    upgrade_bonus: num(data.upgrade_bonus, WHOLE),
    daily_bonus: num(data.daily_bonus, MONEY),
    weekly_bonus: num(data.weekly_bonus, WHOLE),
    monthly_bonus: num(data.monthly_bonus, MONEY),
    cashback_percent: num(data.cashback_percent, PERCENT),
    withdrawal_limit: num(data.withdrawal_limit, { max: 100000000000, decimals: 2 }),
    deposit_bonus_percent: num(data.deposit_bonus_percent, PERCENT),
    birthday_bonus: num(data.birthday_bonus, MONEY),
    priority_support: !!data.priority_support,
    exclusive_events: String(data.exclusive_events || '').slice(0, 500),
    icon: String(data.icon || '👑').slice(0, 10),
    is_active: data.is_active === undefined ? true : !!data.is_active
  };

  if (existing.rows.length > 0) {
    await pool.query(
      `UPDATE vip_levels SET name=$1, min_turnover=$2, upgrade_bonus=$3, daily_bonus=$4, weekly_bonus=$5,
        monthly_bonus=$6, cashback_percent=$7, withdrawal_limit=$8, deposit_bonus_percent=$9, birthday_bonus=$10,
        priority_support=$11, exclusive_events=$12, icon=$13, is_active=$14, updated_at=NOW()
       WHERE level = $15`,
      [fields.name, fields.min_turnover, fields.upgrade_bonus, fields.daily_bonus, fields.weekly_bonus,
       fields.monthly_bonus, fields.cashback_percent, fields.withdrawal_limit, fields.deposit_bonus_percent,
       fields.birthday_bonus, fields.priority_support, fields.exclusive_events, fields.icon, fields.is_active, level]
    );
    return { created: false, level };
  } else {
    await pool.query(
      `INSERT INTO vip_levels (level, name, min_turnover, upgrade_bonus, daily_bonus, weekly_bonus, monthly_bonus,
        cashback_percent, withdrawal_limit, deposit_bonus_percent, birthday_bonus, priority_support, exclusive_events, icon, is_active)
       VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15)`,
      [level, fields.name, fields.min_turnover, fields.upgrade_bonus, fields.daily_bonus, fields.weekly_bonus,
       fields.monthly_bonus, fields.cashback_percent, fields.withdrawal_limit, fields.deposit_bonus_percent,
       fields.birthday_bonus, fields.priority_support, fields.exclusive_events, fields.icon, fields.is_active]
    );
    return { created: true, level };
  }
}

async function toggleVipLevelActive(level, isActive) {
  await pool.query(`UPDATE vip_levels SET is_active = $1, updated_at = NOW() WHERE level = $2`, [!!isActive, level]);
}

// ==================== Admin: VIP Analytics Dashboard ====================
async function getVipAnalytics() {
  const perLevel = await pool.query(`
    SELECT vl.level, vl.name, vl.icon, vl.is_active,
      COUNT(u.id) AS user_count,
      COALESCE(SUM(u.total_turnover), 0) AS total_turnover
    FROM vip_levels vl
    LEFT JOIN users u ON u.vip_level = vl.level
    GROUP BY vl.level, vl.name, vl.icon, vl.is_active
    ORDER BY vl.level ASC
  `);

  const bonusByLevel = await pool.query(`
    SELECT vip_level AS level,
      COALESCE(SUM(amount) FILTER (WHERE reward_type = 'upgrade_bonus'), 0) AS total_upgrade_bonus,
      COALESCE(SUM(amount) FILTER (WHERE reward_type = 'daily_bonus'), 0) AS total_daily_bonus,
      COALESCE(SUM(amount) FILTER (WHERE reward_type = 'weekly_bonus'), 0) AS total_weekly_bonus,
      COALESCE(SUM(amount) FILTER (WHERE reward_type = 'monthly_bonus'), 0) AS total_monthly_bonus,
      COALESCE(SUM(amount) FILTER (WHERE reward_type = 'cashback'), 0) AS total_cashback,
      COALESCE(SUM(amount), 0) AS total_all
    FROM vip_reward_history
    GROUP BY vip_level
  `);
  const bonusMap = {};
  bonusByLevel.rows.forEach(r => { bonusMap[r.level] = r; });

  const upgradeStats = await pool.query(`
    SELECT to_level, COUNT(*) AS upgrade_count, COALESCE(SUM(bonus),0) AS total_bonus_paid
    FROM vip_upgrade_history GROUP BY to_level ORDER BY to_level ASC
  `);

  const totals = await pool.query(`
    SELECT COALESCE(SUM(amount),0) AS grand_total_bonus FROM vip_reward_history
  `);

  return {
    perLevel: perLevel.rows.map(r => ({
      level: r.level, name: r.name, icon: r.icon, isActive: r.is_active,
      userCount: parseInt(r.user_count, 10),
      totalTurnover: Number(r.total_turnover),
      totalUpgradeBonus: Number(bonusMap[r.level]?.total_upgrade_bonus || 0),
      totalDailyBonus: Number(bonusMap[r.level]?.total_daily_bonus || 0),
      totalWeeklyBonus: Number(bonusMap[r.level]?.total_weekly_bonus || 0),
      totalMonthlyBonus: Number(bonusMap[r.level]?.total_monthly_bonus || 0),
      totalCashback: Number(bonusMap[r.level]?.total_cashback || 0),
      totalAll: Number(bonusMap[r.level]?.total_all || 0)
    })),
    upgradeStats: upgradeStats.rows.map(r => ({
      toLevel: r.to_level, upgradeCount: parseInt(r.upgrade_count, 10), totalBonusPaid: Number(r.total_bonus_paid)
    })),
    grandTotalBonus: Number(totals.rows[0].grand_total_bonus)
  };
}

// ==================== Admin: সব ইউজারের VIP রিওয়ার্ড/আপগ্রেড হিস্ট্রি (audit view) ====================
async function listAllRewardHistory({ page = 1, limit = 50, rewardType = null } = {}) {
  const params = [];
  let where = '';
  if (rewardType) { params.push(rewardType); where = `WHERE h.reward_type = $${params.length}`; }
  const offset = (page - 1) * limit;
  const countRes = await pool.query(`SELECT COUNT(*) FROM vip_reward_history h ${where}`, params);
  const total = parseInt(countRes.rows[0].count, 10);
  const listParams = [...params, limit, offset];
  const rowsRes = await pool.query(
    `SELECT h.*, u.username FROM vip_reward_history h LEFT JOIN users u ON u.id = h.user_id ${where}
     ORDER BY h.created_at DESC LIMIT $${listParams.length - 1} OFFSET $${listParams.length}`,
    listParams
  );
  return { rows: rowsRes.rows, total, page, totalPages: Math.max(1, Math.ceil(total / limit)) };
}

async function listAllUpgradeHistory({ page = 1, limit = 50 } = {}) {
  const offset = (page - 1) * limit;
  const countRes = await pool.query(`SELECT COUNT(*) FROM vip_upgrade_history`);
  const total = parseInt(countRes.rows[0].count, 10);
  const rowsRes = await pool.query(
    `SELECT h.*, u.username FROM vip_upgrade_history h LEFT JOIN users u ON u.id = h.user_id
     ORDER BY h.created_at DESC LIMIT $1 OFFSET $2`,
    [limit, offset]
  );
  return { rows: rowsRes.rows, total, page, totalPages: Math.max(1, Math.ceil(total / limit)) };
}

module.exports = {
  reverseVipTurnover,
  addVipTurnover, getVipStatus, listScratchCards, claimScratchCard,
  // অ্যাডমিন (7dd4627 থেকে পুনরুদ্ধার)
  listVipLevelsAdmin, upsertVipLevel, toggleVipLevelActive,
  getVipAnalytics, listAllRewardHistory, listAllUpgradeHistory
};
