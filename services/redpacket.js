// services/redpacket.js
// লাল প্যাকেট + সোনার ডিম দৈনিক রিওয়ার্ড
const { pool } = require('../db');
const { createBonus } = require('./turnover');
const { t } = require('../utils/i18n');
const secureRandom = require('../utils/secureRandom');
const depositGate = require('./depositGate');

// র‍্যান্ডম উৎস ইনজেক্টযোগ্য (টেস্টে নির্ধারিত মান দিতে); ডিফল্ট CSPRNG
let rng = secureRandom;
function setRandom(r) { rng = r || secureRandom; }

// হাতে করা `+6 ঘণ্টা` অফসেটের বদলে কেন্দ্রীয় ব্যবসায়িক-দিন সংজ্ঞা।
// আগে এই ফাইল একা UTC+6 ধরত, অথচ বাকি ফিচারগুলো UTC বা SQL CURRENT_DATE —
// ফলে একই ইউজারের কাছে "আজ" ফিচারভেদে আলাদা সময়ে পাল্টাত।
const { today: businessToday, sqlBusinessDate, sqlTimezone } = require('../utils/businessTime');

function todayStr() {
  return businessToday();
}

async function hasClaimedToday(userId, type) {
  const r = await pool.query(
    `SELECT 1 FROM daily_rewards WHERE user_id=$1 AND reward_type=$2 AND claim_date=$3 LIMIT 1`,
    [userId, type, todayStr()]
  );
  return r.rows.length > 0;
}

// আজ ডিপোজিট করেছে কিনা — শুধু ডিপোজিট করলেই সোনার ডিম আনলক হবে
async function hasQualifyingActivityToday(userId) {
  const d = todayStr();

  const dep = await pool.query(
    `SELECT 1 FROM payment_requests
     WHERE user_id=$1 AND type='deposit' AND status='approved'
       AND ${sqlBusinessDate('updated_at', '$3')} = $2
     LIMIT 1`,
    [userId, d, sqlTimezone()]
  );
  return !!dep.rows[0];
}

async function getRewardStatus(userId) {
  const redDone = await hasClaimedToday(userId, 'red_packet');
  const eggDone = await hasClaimedToday(userId, 'golden_egg');
  const qualifies = await hasQualifyingActivityToday(userId);
  return {
    redPacket: { claimed: redDone, locked: !redDone && !qualifies },
    goldenEgg: { claimed: eggDone, locked: !eggDone && !qualifies }
  };
}

function randInt(min, max) {
  // পুরস্কারের পরিমাণ — CSPRNG, কারণ এটা সরাসরি ব্যালেন্সে যোগ হয়।
  return rng.randomIntInclusive(min, max);
}

// সাধারণ অঙ্ক ৫–২০ (ছোট অঙ্কের সম্ভাবনা বেশি), তারপর আজকের ডিপোজিটের ৫% সীমা
async function normalAmount(client, userId) {
  const base = depositGate.NORMAL_AMOUNTS[rng.weightedIndex(depositGate.NORMAL_WEIGHTS)];
  const depTotal = await depositGate.todayApprovedDepositTotal(userId, client);
  const used = await depositGate.todayNormalRewardTotal(userId, client);
  return depositGate.capReward(base, depTotal, used);
}

async function claimRedPacket(userId, lang = 'bn') {
  if (await hasClaimedToday(userId, 'red_packet')) {
    return { ok: false, message: t(lang, 'redpacket_already_claimed') };
  }
  if (!(await hasQualifyingActivityToday(userId))) {
    return { ok: false, message: t(lang, 'redpacket_locked_deposit_required') };
  }
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    await client.query(`SELECT id FROM users WHERE id = $1 FOR UPDATE`, [userId]);
    const amount = await normalAmount(client, userId);
    await client.query(
      `INSERT INTO daily_rewards (user_id, reward_type, amount, claim_date)
       VALUES ($1, 'red_packet', $2, $3)`,
      [userId, amount, todayStr()]
    );
    await client.query(`UPDATE users SET coins = coins + $1 WHERE id = $2`, [amount, userId]);
    // ব্যালেন্স বাড়ানোর পাশাপাশি coin_transactions লেজারেও লিখতে হয়। আগে শুধু
    // daily_rewards ও bonuses টেবিলে লেখা হতো, coin_transactions-এ কিছুই যেত না —
    // ফলে ইউজারের ব্যালেন্স আর লেনদেন-ইতিহাসের যোগফল স্থায়ীভাবে আলাদা হয়ে যেত এবং
    // /profile/transactions-এ এই টাকাগুলো কোথা থেকে এল তা দেখাই যেত না।
    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description)
       VALUES ($1, $2, 'red_packet', 'লাল খামের দৈনিক পুরস্কার')`,
      [userId, amount]
    );
    await createBonus(client, userId, 'daily', amount);
    await client.query('COMMIT');
    return { ok: true, amount };
  } catch (e) {
    await client.query('ROLLBACK');
    return { ok: false, message: t(lang, 'common_retry_error_plain') };
  } finally {
    client.release();
  }
}

async function claimGoldenEgg(userId, pickedIndex, lang = 'bn') {
  if (await hasClaimedToday(userId, 'golden_egg')) {
    return { ok: false, message: t(lang, 'goldenegg_already_claimed') };
  }
  if (!(await hasQualifyingActivityToday(userId))) {
    return { ok: false, message: t(lang, 'goldenegg_locked_deposit_required') };
  }
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    await client.query(`SELECT id FROM users WHERE id = $1 FOR UPDATE`, [userId]);
    const wonAmount = await normalAmount(client, userId);
    const reveal = [];
    for (let i = 0; i < 8; i++) {
      if (i === pickedIndex) reveal.push(wonAmount);
      else reveal.push(randInt(80, 999));
    }
    await client.query(
      `INSERT INTO daily_rewards (user_id, reward_type, amount, claim_date)
       VALUES ($1, 'golden_egg', $2, $3)`,
      [userId, wonAmount, todayStr()]
    );
    await client.query(`UPDATE users SET coins = coins + $1 WHERE id = $2`, [wonAmount, userId]);
    // উপরের মতোই — লেজার এন্ট্রি ছাড়া ব্যালেন্স বাড়ানো হয় না
    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description)
       VALUES ($1, $2, 'golden_egg', 'গোল্ডেন এগের দৈনিক পুরস্কার')`,
      [userId, wonAmount]
    );
    await createBonus(client, userId, 'daily', wonAmount);
    await client.query('COMMIT');
    return { ok: true, amount: wonAmount, reveal, pickedIndex };
  } catch (e) {
    await client.query('ROLLBACK');
    return { ok: false, message: t(lang, 'common_retry_error_plain') };
  } finally {
    client.release();
  }
}

module.exports = { getRewardStatus, claimRedPacket, claimGoldenEgg, hasClaimedToday, setRandom };
