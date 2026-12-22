// services/wheel.js
// লাকি হুইল — দিনে একবার ঘুরিয়ে পুরস্কার (টাকা)।
// পুরস্কারগুলো নির্দিষ্ট, সার্ভারেই র‍্যান্ডম নির্বাচন (ক্লায়েন্ট ঠকাতে পারবে না)।

const { pool } = require('../db');
const { createBonus } = require('./turnover');
const { t } = require('../utils/i18n');
const secureRandom = require('../utils/secureRandom');
const depositGate = require('./depositGate');
const businessTime = require('../utils/businessTime');

// হুইলের ঘর (পুরস্কার) — weight যত বেশি, আসার সম্ভাবনা তত বেশি (মোট ১০০০: ৫০ = ১%, ৯০ = ০.৩%)
const SEGMENTS = [
  { prize: 0,    weight: 100 }, // আবার চেষ্টা করুন
  { prize: 5,    weight: 200 },
  { prize: 0,    weight: 100 }, // আবার চেষ্টা করুন
  { prize: 7,    weight: 150 },
  { prize: 10,   weight: 120 },
  { prize: 0,    weight: 80 },  // আবার চেষ্টা করুন
  { prize: 13,   weight: 80 },
  { prize: 50,   weight: 10 },  // বিরল: ১%
  { prize: 15,   weight: 50 },
  { prize: 0,    weight: 80 },  // আবার চেষ্টা করুন
  { prize: 20,   weight: 27 },
  { prize: 90,   weight: 3 }    // বিরল: ০.৩%
];

// র‍্যান্ডম উৎস ইনজেক্টযোগ্য (টেস্টে নির্ধারিত মান দিতে); ডিফল্ট CSPRNG
let rng = secureRandom;
function setRandom(r) { rng = r || secureRandom; }

function today() {
  return businessTime.today();
}

// সব সম্ভাব্য পুরস্কার (ফ্রন্টএন্ডে হুইল আঁকতে)
function getSegments() {
  return SEGMENTS.map(s => s.prize);
}

// আজ ডিপোজিট করেছে কিনা — শুধু ডিপোজিট করলেই হুইল আনলক হবে
async function hasQualifyingActivityToday(userId, db = pool) {
  // ব্যবসায়িক (BD) দিনের রেঞ্জ — updated_at::date DB-টাইমজোনে (UTC) কাটত, spin_date-এর সঙ্গে মিলত না
  const d = today();

  const dep = await db.query(
    `SELECT 1 FROM payment_requests
     WHERE user_id=$1 AND type='deposit' AND status='approved'
       AND updated_at >= $2 AND updated_at < $3
     LIMIT 1`,
    [userId, businessTime.startOfDay(d), businessTime.endOfDay(d)]
  );
  return !!dep.rows[0];
}

// আজ স্পিন করা হয়েছে কিনা
async function canSpin(userId) {
  const r = await pool.query(
    `SELECT * FROM wheel_spins WHERE user_id = $1 AND spin_date = $2`,
    [userId, today()]
  );
  if (r.rows[0]) {
    return { canSpin: false, prize: r.rows[0].prize, locked: false };
  }

  const qualifies = await hasQualifyingActivityToday(userId);
  if (!qualifies) {
    return { canSpin: false, prize: null, locked: true };
  }

  return { canSpin: true, prize: null, locked: false };
}

// weighted random — ঘরের index নির্বাচন (বড় ঘর ৩০ দিনের সীমায় আটকালে বড় ঘর বাদে আবার নির্বাচন)
function pickIndex(excludeBig) {
  const weights = SEGMENTS.map((seg) => (excludeBig && depositGate.BIG_AMOUNTS.includes(seg.prize) ? 0 : seg.weight));
  return rng.weightedIndex(weights);
}

// দৈনিক সীমায় কমানো অঙ্ককে ঘরের অঙ্কে নামানো: কমানো অঙ্কের সমান ঘর থাকলে সেটাই, নইলে সবচেয়ে কাছের ছোট
// সাধারণ ঘর (০ সহ; যেমন ৩/৪ → ০ ঘর)। ফলে হুইল যে ঘরে থামে, ইউজার ঠিক সেই ঘরের অঙ্কই পায়,
// আর কখনো কমানো অঙ্কের বেশি নয়। বড় ঘর (৫০/৯০) এখানে আসে না। ঘরের অঙ্ক বা ওজন বদলায় না।
function snapToSegment(index, capped) {
  if (SEGMENTS[index].prize === capped) return index;
  let best = -1;
  SEGMENTS.forEach((s, i) => {
    if (depositGate.BIG_AMOUNTS.includes(s.prize) || s.prize > capped) return;
    if (best === -1 || s.prize > SEGMENTS[best].prize) best = i;
  });
  return best;
}

// স্পিন করা (দিনে একবার, transaction সহ)
async function spin(userId, lang = 'bn') {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');

    // আজ স্পিন করেছে কিনা (লক)
    const existing = await client.query(
      `SELECT id FROM wheel_spins WHERE user_id = $1 AND spin_date = $2 FOR UPDATE`,
      [userId, today()]
    );
    if (existing.rows.length > 0) {
      await client.query('ROLLBACK');
      return { success: false, message: t(lang, 'wheel_already_spun_today') };
    }

    // লক চেক: আজ ডিপোজিট বা গেম/বেট খেলা না থাকলে স্পিন করা যাবে না
    // একই client: ট্রানজেকশন খোলা রেখে দ্বিতীয় কানেকশন চাইলে একসাথে অনেক স্পিনে পুল আটকে যেত
    const qualifies = await hasQualifyingActivityToday(userId, client);
    if (!qualifies) {
      await client.query('ROLLBACK');
      return { success: false, message: t(lang, 'wheel_locked_deposit_required') };
    }

    // সাধারণ অঙ্কের দৈনিক ৫% সীমা একসাথে মাপতে ইউজার-রো লক (তিন পুরস্কারের ক্লেইম সিরিয়াল হয়)
    await client.query(`SELECT id FROM users WHERE id = $1 FOR UPDATE`, [userId]);

    // পুরস্কার নির্বাচন: ৫০/৯০ ৩০ দিনে একবার
    let index = pickIndex(false);
    if (depositGate.BIG_AMOUNTS.includes(SEGMENTS[index].prize) && await depositGate.hasRecentBigPrize(userId, client)) {
      index = pickIndex(true);
    }
    let prize = SEGMENTS[index].prize;
    if (prize > 0 && !depositGate.BIG_AMOUNTS.includes(prize)) {
      const depTotal = await depositGate.todayApprovedDepositTotal(userId, client);
      const used = await depositGate.todayNormalRewardTotal(userId, client);
      const capped = depositGate.capReward(prize, depTotal, used);
      if (capped !== prize) index = snapToSegment(index, capped);
      prize = SEGMENTS[index].prize; // পেআউট সবসময় থামা ঘরের অঙ্ক
    }

    // রেকর্ড (প্রতিদিন একবার, prize=0 হলেও গণনা হবে)
    await client.query(
      `INSERT INTO wheel_spins (user_id, spin_date, prize) VALUES ($1, $2, $3)`,
      [userId, today(), prize]
    );

    let notifRow;
    if (prize > 0) {
      await client.query(`UPDATE users SET coins = coins + $1 WHERE id = $2`, [prize, userId]);
      await createBonus(client, userId, 'daily', prize); // টার্নওভার ৫x
      await client.query(
        `INSERT INTO coin_transactions (user_id, amount, type, description)
         VALUES ($1, $2, 'lucky_wheel', 'লাকি হুইল পুরস্কার')`,
        [userId, prize]
      );
      // category='reward' — 'রিওয়ার্ড সেন্টার' আইকনের ব্যাজে গণনা হবে (services/notify.js দেখুন)
      const r = await client.query(
        `INSERT INTO notifications (user_id, title, message, type, category)
         VALUES ($1, 'লাকি হুইল!', $2, 'success', 'reward') RETURNING *`,
        [userId, `আপনি লাকি হুইলে ${prize} টাকা জিতেছেন!`]
      );
      notifRow = r.rows[0];
    } else {
      const r = await client.query(
        `INSERT INTO notifications (user_id, title, message, type, category)
         VALUES ($1, 'লাকি হুইল', $2, 'info', 'reward') RETURNING *`,
        [userId, 'এবার কিছু পাননি। আগামীকাল আবার চেষ্টা করুন!']
      );
      notifRow = r.rows[0];
    }

    await client.query('COMMIT');

    // COMMIT-এর পরে রিয়েল-টাইম push — ট্রানজেকশন রোলব্যাক হলে যেন মিথ্যা নোটিফিকেশন না যায়
    try {
      const { emitToUser, emitBadgeUpdate } = require('./notify');
      emitToUser(userId, notifRow);
      emitBadgeUpdate(userId);
    } catch (e) { console.error('wheel notify emit error:', e.message); }

    // ফ্রন্টএন্ডে কোন ঘরে থামবে তার ইনডেক্স
    const message = prize > 0 ? t(lang, 'reward_coins_won').replace('{value}', prize) : t(lang, 'wheel_no_prize');
    return { success: true, prize, index, message };
  } catch (e) {
    await client.query('ROLLBACK');
    console.error('wheel spin error:', e.message);
    return { success: false, message: t(lang, 'common_server_error') };
  } finally {
    client.release();
  }
}

/** ইউজারের সাম্প্রতিক স্পিন ইতিহাস — routes/profile.js-এর GET /wheel পেজ এটা দেখায়। */
async function getHistory(userId, limit = 10) {
  const res = await pool.query(
    `SELECT id, spin_date, prize, created_at FROM wheel_spins WHERE user_id = $1 ORDER BY spin_date DESC LIMIT $2`,
    [userId, limit]
  );
  return res.rows;
}

/**
 * আজকের স্পিনের সার্ভার-রেকর্ডেড ফলাফল পড়ে (রিড-অনলি)।
 *
 * কেন দরকার: POST /wheel/spin আগে রেসপন্সেই prize ও জয়ের বার্তা পাঠিয়ে দিত, অথচ
 * হুইলের অ্যানিমেশন চলত আরও ৪ সেকেন্ড। ফলে ইউজার হুইল থামার আগেই নেটওয়ার্ক রেসপন্সে
 * পুরস্কারটা দেখে ফেলতে পারত। এখন স্পিন রেসপন্সে শুধু কোন ঘরে থামবে সেই index যায়,
 * আর অ্যানিমেশন শেষ হওয়ার পর ফ্রন্টএন্ড এই ফাংশনের মাধ্যমে সার্ভার-নিশ্চিত ফলাফল আনে।
 *
 * এটা কোনো পুরস্কার হিসাব করে না — spin() যা ইতিমধ্যে wheel_spins-এ লিখে ফেলেছে
 * শুধু সেটাই ফেরত দেয়। পুরস্কার নির্বাচন, ওয়ালেট ক্রেডিট ও নোটিফিকেশন অপরিবর্তিত।
 */
async function getTodayResult(userId, lang = 'bn') {
  const r = await pool.query(
    `SELECT prize FROM wheel_spins WHERE user_id = $1 AND spin_date = $2`,
    [userId, today()]
  );
  if (!r.rows[0]) return null;
  const prize = Number(r.rows[0].prize);
  return {
    prize,
    message: prize > 0 ? t(lang, 'reward_coins_won').replace('{value}', prize) : t(lang, 'wheel_no_prize')
  };
}

module.exports = { getSegments, canSpin, spin, getHistory, getTodayResult, setRandom, snapToSegment };
