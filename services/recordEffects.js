// services/recordEffects.js
// প্রোভাইডার থেকে টানা বাজির রেকর্ড (dbg_bet_records, live_bet_records) → টার্নওভার, VIP, ক্যাশব্যাক ইত্যাদির জব, ঠিক একবার।
// গোনার পরে প্রোভাইডার বাজিটা বাতিল করলে গোনাটাও ফেরত যায়।
const { pool } = require('../db');
const queue = require('./queue');
const money = require('../utils/money');

/** ক্যাশব্যাকের জন্য ইউজার কত ফেরত পেয়েছে: বৈধ বাজি + লাভ/ক্ষতি। আংশিক ফেরত (১০০ বাজিতে ৬০) বাদ দিলে ক্ষতি বেশি ধরা হতো। */
function returnedOf(b) {
  if (b.net_amount === null || b.net_amount === undefined) return 0;
  return Math.max(0, money.round2(Number(b.valid_bet_amount) + Number(b.net_amount)));
}

async function applySettled(table, rows, baseOf) {
  let applied = 0;
  for (const b of rows) {
    const claim = await pool.query(`UPDATE ${table} SET effects_applied_at = NOW() WHERE id = $1 AND effects_applied_at IS NULL RETURNING id`, [b.id]);
    if (!claim.rowCount || b.is_void || !(Number(b.valid_bet_amount) > 0)) continue;
    const base = baseOf(b); const amount = Number(b.valid_bet_amount); const returned = returnedOf(b);
    if (!(await queue.enqueue('provider_wallet_effects', { ...base, kind: 'bet', amount }))) {
      await pool.query(`UPDATE ${table} SET effects_applied_at = NULL WHERE id = $1`, [b.id]); // পরের বার আবার
      continue;
    }
    await queue.enqueue('provider_wallet_effects', { ...base, kind: 'win', amount: returned, won: Number(b.net_amount) > 0 });
    await pool.query(`UPDATE ${table} SET effects_amount = $2, effects_returned = $3 WHERE id = $1`, [b.id, amount, returned]);
    applied++;
  }
  return applied;
}

async function reverseVoided(table, baseOf, limit) {
  const rows = (await pool.query(
    `SELECT * FROM ${table} WHERE is_void AND effects_amount IS NOT NULL AND effects_reversed_at IS NULL ORDER BY id LIMIT $1`, [limit])).rows;
  let reversed = 0;
  for (const b of rows) {
    const claim = await pool.query(`UPDATE ${table} SET effects_reversed_at = NOW() WHERE id = $1 AND effects_reversed_at IS NULL RETURNING id`, [b.id]);
    if (!claim.rowCount) continue;
    const job = await queue.enqueue('casino_bet_reversal', { ...baseOf(b), amount: Number(b.effects_amount), returned: Number(b.effects_returned) }, { delaySeconds: 30 });
    if (job) reversed++;
    else await pool.query(`UPDATE ${table} SET effects_reversed_at = NULL WHERE id = $1`, [b.id]);
  }
  return reversed;
}

/**
 * এক সময়-জানালার সব পাতা টানা। পাতার সীমা পেরোলে (fetchAll → false) বাকিগুলো হারিয়ে না গিয়ে জানালা অর্ধেক হয়।
 * @returns {Promise<Date>} যে পর্যন্ত সত্যিই সব টানা হয়েছে (cursor)
 */
async function pullWindow(start, end, overlapMs, fetchAll) {
  let until = end;
  while (!(await fetchAll(until))) {
    const half = Math.floor((until.getTime() - start.getTime()) / 2);
    if (half <= overlapMs * 1.5) throw Object.assign(new Error('too many records in one window'), { code: 'SYNC_OVERFLOW' });
    until = new Date(start.getTime() + half);
  }
  return until;
}

module.exports = { applySettled, reverseVoided, returnedOf, pullWindow };
