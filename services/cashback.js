// services/cashback.js
// দৈনিক ক্যাশব্যাক — ক্যাটাগরি ভিত্তিক (sports/casino/live)।
// নিট লোকসান = মোট বাজি - মোট জয়। লোকসান হলেই ক্যাশব্যাক, লাভ হলে কিছু না।

const { pool } = require('../db');
const { createBonus } = require('./turnover');
const { t } = require('../utils/i18n');
const businessTime = require('../utils/businessTime');
const money = require('../utils/money');

const { rate: CASHBACK_RATE, min: MIN_CASHBACK } = money.RULES.cashback; // নিট লোকসানের ৫%, সর্বনিম্ন ১০ টাকা
const CATEGORIES = ['sports', 'casino', 'live'];
const CATEGORY_LABEL = { sports: 'স্পোর্টস', casino: 'ক্যাসিনো', live: 'লাইভ ডিলার' };

// loss_date-এর একমাত্র লেখক এই ফাইল (addBet/addWin) এবং পাঠকও এই ফাইল ও
// services/periodicReward.js — সবাই এখন একই Asia/Dhaka ব্যবসায়িক দিন ব্যবহার করে
// (আগে লেখা UTC দিনে, পড়া UTC/DB CURRENT_DATE-এ — BD ০০:০০–০৬:০০-এ ভুল দিনে যেত)।
function today() {
  return businessTime.today();
}

// গতকাল — ব্যবসায়িক দিনের হিসাবে
function yesterdayBd() {
  return businessTime.addDays(businessTime.today(), -1);
}

// ==================== স্পোর্টস: সেটেল হওয়া বেট থেকে ====================
// স্পোর্টসে addWin কোথাও ডাকা হয় না, তাই daily_losses.total_win সবসময় ০ ছিল — জিতেও ক্যাশব্যাক মিলত।
// এখন স্পোর্টসের বাজি/জয় আসে সেটেল হওয়া বেট থেকে (bets ও accumulators, settled_at দিয়ে, ব্যবসায়িক দিনে):
//   বাজি = Lay হলে liability, নইলে stake;  জয় = won হলে ফেরত (potential_payout; ফাঁকা হলে settlementCredit-এর সূত্র)
//   ডেমো বাদ; শুধু won/lost (void দুই দিকেই বাদ)। হার (CASHBACK_RATE) ও শর্ত অপরিবর্তিত।
// ক্যাসিনো/লাইভ আগের মতোই daily_losses (addBet/addWin) থেকে।
async function sportsTotals(db, userId, fromTs, toTs) {
  const b = await db.query(
    `SELECT COALESCE(SUM(CASE WHEN bet_type = 'lay' THEN liability ELSE stake END), 0) AS staked,
            COALESCE(SUM(CASE WHEN status = 'won' THEN
                CASE WHEN potential_payout > 0 THEN potential_payout
                     WHEN bet_type = 'lay' THEN stake + liability
                     ELSE stake * odd END
              ELSE 0 END), 0) AS won
       FROM bets
      WHERE user_id = $1 AND COALESCE(is_demo, false) = false AND status IN ('won', 'lost')
        AND settled_at >= $2::timestamptz AND settled_at < $3::timestamptz`,
    [userId, fromTs, toTs]
  );
  const a = await db.query(
    `SELECT COALESCE(SUM(stake), 0) AS staked,
            COALESCE(SUM(CASE WHEN status = 'won' THEN potential_win ELSE 0 END), 0) AS won
       FROM accumulators
      WHERE user_id = $1 AND status IN ('won', 'lost') AND settled_at >= $2::timestamptz AND settled_at < $3::timestamptz`,
    [userId, fromTs, toTs]
  );
  return {
    bet: Number(b.rows[0].staked) + Number(a.rows[0].staked),
    win: Number(b.rows[0].won) + Number(a.rows[0].won)
  };
}

// একটা ব্যবসায়িক দিনের স্পোর্টস বাজি/জয়
const sportsDay = (db, userId, day) => sportsTotals(db, userId, businessTime.startOfDay(day), businessTime.endOfDay(day));

// বাজি ধরলে total_bet বাড়াও (category: sports/casino/live)
async function addBet(userId, amount, category = 'sports') {
  if (!amount || amount <= 0) return;
  if (!CATEGORIES.includes(category)) category = 'sports';
  try {
    await pool.query(
      `INSERT INTO daily_losses (user_id, loss_date, category, total_bet)
       VALUES ($1, $2, $3, $4)
       ON CONFLICT (user_id, loss_date, category)
       DO UPDATE SET total_bet = daily_losses.total_bet + $4`,
      [userId, today(), category, amount]
    );
  } catch (e) {
    console.error('cashback addBet error:', e.message);
  }
}

// জিতলে total_win বাড়াও
async function addWin(userId, amount, category = 'sports') {
  if (!amount || amount <= 0) return;
  if (!CATEGORIES.includes(category)) category = 'sports';
  try {
    await pool.query(
      `INSERT INTO daily_losses (user_id, loss_date, category, total_win)
       VALUES ($1, $2, $3, $4)
       ON CONFLICT (user_id, loss_date, category)
       DO UPDATE SET total_win = daily_losses.total_win + $4`,
      [userId, today(), category, amount]
    );
  } catch (e) {
    console.error('cashback addWin error:', e.message);
  }
}

// বাতিল হওয়া বাজি সেই দিনের মোট বাজি থেকে বাদ (যে দিনে addBet গুনেছিল)। ক্যাশব্যাক নেওয়া হয়ে গেলে ছোঁয়া হয় না।
async function reverseBet(userId, amount, category, day) {
  if (!amount || amount <= 0 || !day) return;
  if (!CATEGORIES.includes(category)) category = 'sports';
  await pool.query(
    `UPDATE daily_losses SET total_bet = GREATEST(total_bet - $4, 0)
      WHERE user_id = $1 AND loss_date = $2 AND category = $3 AND COALESCE(cashback_claimed, false) = false`,
    [userId, day, category, amount]
  );
}

// সেই দিনের জয় থেকেও বাদ (বাতিল বাজির ফেরত আগে জয় হিসেবে গোনা হয়ে থাকলে)
async function reverseWin(userId, amount, category, day) {
  if (!amount || amount <= 0 || !day) return;
  if (!CATEGORIES.includes(category)) category = 'sports';
  await pool.query(
    `UPDATE daily_losses SET total_win = GREATEST(total_win - $4, 0)
      WHERE user_id = $1 AND loss_date = $2 AND category = $3 AND COALESCE(cashback_claimed, false) = false`,
    [userId, day, category, amount]
  );
}

// গতকালের প্রতিটা ক্যাটাগরির ক্যাশব্যাক অবস্থা
async function getCashbackStatus(userId) {
  const yesterday = yesterdayBd();

  const r = await pool.query(
    `SELECT category, total_bet, total_win, cashback_claimed FROM daily_losses WHERE user_id = $1 AND loss_date = $2`,
    [userId, yesterday]
  );

  const sports = await sportsDay(pool, userId, yesterday);
  const byCategory = {};
  for (const cat of CATEGORIES) {
    let row = r.rows.find(x => x.category === cat);
    if (cat === 'sports') {
      row = (row || sports.bet > 0) ? { total_bet: sports.bet, total_win: sports.win, cashback_claimed: !!(row && row.cashback_claimed) } : null;
    }
    if (!row) {
      byCategory[cat] = { label: CATEGORY_LABEL[cat], available: false, amount: 0, claimed: false, netLoss: 0 };
      continue;
    }
    const netLoss = Number(row.total_bet) - Number(row.total_win);
    const amount = money.dailyCashback(netLoss);
    byCategory[cat] = {
      label: CATEGORY_LABEL[cat],
      available: amount >= MIN_CASHBACK && !row.cashback_claimed,
      amount,
      claimed: row.cashback_claimed,
      netLoss: netLoss > 0 ? netLoss : 0
    };
  }

  const weekly = await getPeriodSummary(userId, 7);
  const monthly = await getPeriodSummary(userId, 30);

  return { yesterday, byCategory, weekly, monthly };
}

// গত N দিনের ক্যাশব্যাক সামারি (মোট বাজি, মোট জয়, মোট ক্যাশব্যাক পাওয়া)।
// স্পোর্টস: সেটেল হওয়া বেট থেকে (ক্লেইমের একই সূত্র); ক্যাসিনো/লাইভ: daily_losses থেকে।
// "মোট ক্যাশব্যাক" = আসলে জমা হওয়া ক্যাশব্যাক (coin_transactions type 'cashback') — আগে
// daily_losses × হার দিয়ে আন্দাজ করা হতো, স্পোর্টসে যা ভুল দেখাত।
async function getPeriodSummary(userId, days) {
  const fromDay = businessTime.addDays(today(), -days);
  const fromTs = businessTime.startOfDay(fromDay);
  const toTs = businessTime.endOfDay(today());
  const r = await pool.query(
    `SELECT COALESCE(SUM(total_bet), 0) AS total_bet, COALESCE(SUM(total_win), 0) AS total_win
       FROM daily_losses
      WHERE user_id = $1 AND category <> 'sports' AND loss_date >= $2::date`,
    [userId, fromDay]
  );
  const sports = await sportsTotals(pool, userId, fromTs, toTs);
  const cb = await pool.query(
    `SELECT COALESCE(SUM(amount), 0) AS earned FROM coin_transactions
      WHERE user_id = $1 AND type = 'cashback' AND created_at >= $2::timestamptz`,
    [userId, fromTs]
  );
  const row = r.rows[0] || {};
  return {
    totalBet: Number(row.total_bet || 0) + sports.bet,
    totalWin: Number(row.total_win || 0) + sports.win,
    cashbackEarned: Math.floor(Number(cb.rows[0].earned || 0))
  };
}

// ক্যাশব্যাক ক্লেইম (নির্দিষ্ট ক্যাটাগরির গতকালের লোকসানের উপর)
async function claimCashback(userId, category = 'sports', lang = 'bn') {
  if (!CATEGORIES.includes(category)) category = 'sports';
  const yesterday = yesterdayBd();

  const client = await pool.connect();
  try {
    await client.query('BEGIN');

    if (category === 'sports') {
      // ক্লেইম-চিহ্ন রাখার সারি; বাজি/জয় নিচে সেটেল হওয়া বেট থেকে
      const s = await sportsDay(client, userId, yesterday);
      if (s.bet > 0) {
        await client.query(
          `INSERT INTO daily_losses (user_id, loss_date, category) VALUES ($1, $2, 'sports')
           ON CONFLICT (user_id, loss_date, category) DO NOTHING`,
          [userId, yesterday]
        );
      }
    }
    const r = await client.query(
      `SELECT * FROM daily_losses WHERE user_id = $1 AND loss_date = $2 AND category = $3 FOR UPDATE`,
      [userId, yesterday, category]
    );
    let row = r.rows[0];
    if (row && category === 'sports') {
      const s = await sportsDay(client, userId, yesterday);
      row = { ...row, total_bet: s.bet, total_win: s.win };
    }

    if (!row) {
      await client.query('ROLLBACK');
      return { success: false, message: t(lang, 'cashback_no_play_yesterday').replace('{value}', CATEGORY_LABEL[category]) };
    }
    if (row.cashback_claimed) {
      await client.query('ROLLBACK');
      return { success: false, message: t(lang, 'cashback_already_claimed') };
    }

    const netLoss = Number(row.total_bet) - Number(row.total_win);
    if (netLoss <= 0) {
      await client.query('ROLLBACK');
      return { success: false, message: t(lang, 'cashback_no_loss') };
    }

    const amount = money.dailyCashback(netLoss);
    if (amount < MIN_CASHBACK) {
      await client.query('ROLLBACK');
      return { success: false, message: t(lang, 'cashback_min_amount').replace('{value}', MIN_CASHBACK) };
    }

    await client.query(`UPDATE users SET coins = coins + $1 WHERE id = $2`, [amount, userId]);
    await createBonus(client, userId, 'daily', amount); // টার্নওভার ৫x
    await client.query(`UPDATE daily_losses SET cashback_claimed = true WHERE id = $1 AND COALESCE(cashback_claimed, false) = false`, [row.id]);
    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description)
       VALUES ($1, $2, 'cashback', $3)`,
      [userId, amount, `${CATEGORY_LABEL[category]} ক্যাশব্যাক`]
    );
    await client.query(
      `INSERT INTO notifications (user_id, title, message, type)
       VALUES ($1, 'ক্যাশব্যাক!', $2, 'success')`,
      [userId, `আপনি ${CATEGORY_LABEL[category]} থেকে ${amount} টাকা ক্যাশব্যাক পেয়েছেন!`]
    );

    await client.query('COMMIT');
    return { success: true, amount, message: t(lang, 'cashback_received').replace('{value}', amount) };
  } catch (e) {
    await client.query('ROLLBACK');
    console.error('claimCashback error:', e.message);
    return { success: false, message: t(lang, 'common_server_error') };
  } finally {
    client.release();
  }
}

module.exports = { addBet, addWin, reverseBet, reverseWin, getCashbackStatus, claimCashback, getPeriodSummary, sportsTotals, CASHBACK_RATE, MIN_CASHBACK, CATEGORIES };
