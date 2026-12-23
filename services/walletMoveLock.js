// services/walletMoveLock.js
// ট্রান্সফার-ওয়ালেট প্রোভাইডারে (DB Live, DB Gaming) একজন ইউজারের একসময়ে একটাই টাকা-সরানোর কাজ:
// গেমে ঢোকা, জমা, ফেরত আনা ও স্বয়ংক্রিয় ফেরত — সব এই এক লক নেয়।
// লকটা ডাটাবেসের সারি, তাই সব সার্ভার-ইনস্ট্যান্সে কাজ করে এবং প্রোভাইডারের উত্তরের অপেক্ষায় কোনো কানেকশন ধরে রাখে না।
// প্রসেস মরে গেলে TTL শেষে নিজে খুলে যায়; তারপরও *_one_inflight ইউনিক ইনডেক্স ও অমীমাংসিত-ট্রান্সফার যাচাই থাকে।
const crypto = require('crypto');
const { pool } = require('../db');

const TTL_SECONDS = 180;
const WAIT_MS = 3000;
const POLL_MS = 120;
const BACKGROUND = 'bg:';

async function tryAcquire(userId, token) {
  const r = await pool.query(
    `INSERT INTO wallet_move_locks (user_id, token, expires_at) VALUES ($1, $2, NOW() + make_interval(secs => $3))
     ON CONFLICT (user_id) DO UPDATE SET token = EXCLUDED.token, expires_at = EXCLUDED.expires_at
       WHERE wallet_move_locks.expires_at <= NOW()
     RETURNING token`, [userId, token, TTL_SECONDS]);
  return r.rowCount === 1;
}

const heldByBackground = async (userId) => {
  const r = await pool.query('SELECT token FROM wallet_move_locks WHERE user_id = $1', [userId]);
  return !r.rowCount || r.rows[0].token.startsWith(BACKGROUND);
};

/**
 * লক নিয়ে fn চালায়; না পেলে busy()-র ফল (বা তার ছোড়া এরর) ফেরত।
 * ইউজারের কাজ পেছনের যাচাইয়ের জন্য WAIT_MS পর্যন্ত অপেক্ষা করে, কিন্তু ইউজারেরই আরেকটা কাজ চললে
 * সঙ্গে সঙ্গে ফেরে (দুইবার চাপ = একবার)। পেছনের যাচাই (background) কখনো অপেক্ষা করে না।
 */
async function withMoveLock(userId, fn, { background = false, busy }) {
  const token = (background ? BACKGROUND : '') + crypto.randomBytes(16).toString('hex');
  const deadline = Date.now() + (background ? 0 : WAIT_MS);
  while (!(await tryAcquire(userId, token))) {
    if (Date.now() >= deadline || !(await heldByBackground(userId))) return busy();
    await new Promise((resolve) => setTimeout(resolve, POLL_MS));
  }
  try {
    return await fn();
  } finally {
    await pool.query('DELETE FROM wallet_move_locks WHERE user_id = $1 AND token = $2', [userId, token])
      .catch((e) => console.error('wallet move lock release error:', e.message)); // TTL শেষে নিজে খোলে
  }
}

module.exports = { withMoveLock, TTL_SECONDS };
