// services/appInstall.js
// কার ফোনে Bet420 অ্যাপ আছে, আর অ্যাপ নামানোর একবারের বোনাস।
// "নামানো" ধরা হয় অ্যাপ থেকে প্রথমবার লগইন অবস্থায় ঢুকলে (Android: অ্যাপের user-agent; iPhone: Home Screen অ্যাপ)।
// শুধু ডাউনলোড বোতামে চাপ গোনা হয় না: ফাইল নামল কি না বা বসানো হলো কি না তাতে জানা যায় না।
const { pool } = require('../db');
const { createBonus } = require('./turnover');
const { parseNumber, SETTING_RULES, SETTING_DEFAULTS } = require('../utils/numberRules');

async function setting(key, db) {
  const r = await db.query('SELECT value FROM site_settings WHERE key = $1', [key]);
  const n = parseNumber(r.rows[0] && r.rows[0].value, SETTING_RULES[key]);
  return n === null ? Number(SETTING_DEFAULTS[key]) : n;
}
/** ইউজার যা পায়; 0 = বোনাস বন্ধ */
const bonusAmount = (db = pool) => setting('app_bonus_amount', db);

/** পপ-আপে লেখা অঙ্ক: ইউজার অন্তত ততটা পেলে অ্যাডমিনের লেখা অঙ্ক, নইলে যা পাবে সেটাই */
async function screenAmount() {
  const [give, text] = [await bonusAmount(), await setting('app_bonus_screen', pool)];
  return text > 0 && give >= text ? text : give;
}

async function isInstalled(userId) {
  return (await pool.query('SELECT 1 FROM app_installs WHERE user_id = $1', [userId])).rowCount > 0;
}

/**
 * প্রথমবার হলে লেখা হয় আর বোনাস যোগ হয়; পরের বার কিছু হয় না।
 * @param {{ platform: 'android'|'ios', deviceUsed: boolean }} o deviceUsed: এই ফোনে আগে অন্য অ্যাকাউন্ট বোনাস নিয়েছে
 * @returns {Promise<{ first: boolean, bonus: number, balance?: number }>}
 */
async function record(userId, { platform, deviceUsed }) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const bonus = deviceUsed ? 0 : await bonusAmount(client);
    const ins = await client.query(
      'INSERT INTO app_installs (user_id, platform, bonus) VALUES ($1, $2, $3) ON CONFLICT (user_id) DO NOTHING', [userId, platform, bonus]);
    if (!ins.rowCount) { await client.query('ROLLBACK'); return { first: false, bonus: 0 }; }
    let balance;
    if (bonus > 0) {
      balance = Number((await client.query('UPDATE users SET coins = coins + $1 WHERE id = $2 RETURNING coins', [bonus, userId])).rows[0].coins);
      await createBonus(client, userId, 'app_install', bonus); // অন্য বোনাসের মতোই টার্নওভার ৫x
      await client.query(
        "INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'app_install', 'অ্যাপ নামানোর বোনাস')", [userId, bonus]);
    }
    await client.query('COMMIT');
    return { first: true, bonus, balance };
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    throw err;
  } finally {
    client.release();
  }
}

module.exports = { bonusAmount, screenAmount, isInstalled, record };
