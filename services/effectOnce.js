// services/effectOnce.js
// একই পার্শ্ব-প্রতিক্রিয়া (টার্নওভার, ক্যাশব্যাক, VIP, কমিশন, মিশন, পয়েন্ট, ব্যাজ) একটা ref-এর
// জন্য ঠিক একবার। effect_log (ref, step) PK: প্রথম কল সারি বসায় ও fn চালায়; পরের কল কিছু করে না।
// fn ব্যর্থ হলে সারি মুছে ত্রুটি ছোড়া হয়, যাতে কিউ রিট্রাইয়ে ধাপটা আবার চলে।
// সীমা: সারি বসার পর fn চলাকালীন প্রসেস মরে গেলে ধাপটা আর চলবে না (দুবার গোনার চেয়ে নিরাপদ)।
const { pool } = require('../db');

async function once(ref, step, fn) {
  const ins = await pool.query(
    'INSERT INTO effect_log (ref, step) VALUES ($1, $2) ON CONFLICT DO NOTHING RETURNING ref',
    [String(ref), String(step)]
  );
  if (ins.rowCount === 0) return { skipped: true };
  try {
    await fn();
    return { ran: true };
  } catch (err) {
    await pool.query('DELETE FROM effect_log WHERE ref = $1 AND step = $2', [String(ref), String(step)]).catch(() => {});
    throw err;
  }
}

module.exports = { once };
