// services/appInstall.js
// কার ফোনে Bet420 অ্যাপ আছে, আর অ্যাপ নামানোর একবারের বোনাস।
// "নামানো" ধরা হয় অ্যাপ থেকে প্রথমবার লগইন অবস্থায় ঢুকলে (Android: অ্যাপের user-agent; iPhone: Home Screen অ্যাপ)।
// শুধু ডাউনলোড বোতামে চাপ গোনা হয় না: ফাইল নামল কি না বা বসানো হলো কি না তাতে জানা যায় না।
const { pool } = require('../db');
const { createBonus } = require('./turnover');

const APP_BONUS = require('../utils/money').RULES.appBonus; // টাকা; পপ-আপেও এই অঙ্কই লেখা থাকে

async function isInstalled(userId) {
  return (await pool.query('SELECT 1 FROM app_installs WHERE user_id = $1', [userId])).rowCount > 0;
}

/**
 * প্রথমবার হলে লেখা হয় আর বোনাস যোগ হয়; পরের বার কিছু হয় না।
 * @param {{ platform: 'android'|'ios', deviceUsed: boolean, deviceHash?: string|null }} o deviceUsed: এই ফোনে (কুকিতে) আগে বোনাস; deviceHash: Android ডিভাইস-আইডির হ্যাশ (ডিলিট-ইনস্টলেও এক)
 * @returns {Promise<{ first: boolean, bonus: number, balance?: number }>}
 */
async function record(userId, { platform, deviceUsed, deviceHash = null }) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    // একই ফোন একবারই: কুকি মুছলেও Android ডিভাইস-আইডি একই থাকে, তাই নতুন অ্যাকাউন্টেও আর বোনাস নয়
    let deviceClaimed = false;
    if (deviceHash) {
      await client.query("SELECT pg_advisory_xact_lock(hashtext('app_install_dev:' || $1))", [deviceHash]);
      deviceClaimed = (await client.query('SELECT 1 FROM app_installs WHERE device_hash = $1 AND bonus > 0 LIMIT 1', [deviceHash])).rowCount > 0;
    }
    const bonus = (deviceUsed || deviceClaimed) ? 0 : APP_BONUS;
    const ins = await client.query(
      'INSERT INTO app_installs (user_id, platform, bonus, device_hash) VALUES ($1, $2, $3, $4) ON CONFLICT (user_id) DO NOTHING', [userId, platform, bonus, deviceHash]);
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

module.exports = { APP_BONUS, isInstalled, record };
