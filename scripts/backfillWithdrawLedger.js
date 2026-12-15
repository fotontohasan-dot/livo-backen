#!/usr/bin/env node
// scripts/backfillWithdrawLedger.js
// ---------------------------------------------------------------------------
// পুরনো উইথড্র রিকোয়েস্টের লেজার ডেবিট সারি বসানো।
//
// কেন: আগে POST /payment/withdraw ব্যালেন্স কাটত কিন্তু coin_transactions-এ কিছু লিখত না,
// অথচ বাতিল হলে withdraw_refund (+amount) লেখা হতো। এখন রিকোয়েস্টের সময়
// type='withdraw_request', amount=-পরিমাণ, description='উইথড্র রিকোয়েস্ট (#<id>)' লেখা হয়।
// এই স্ক্রিপ্ট পুরনো রিকোয়েস্টের জন্য একই সারি বসায়, created_at = রিকোয়েস্টের created_at।
//
// idempotent: সারি বসে শুধু যদি ওই রিকোয়েস্টের ডেবিট নেই —
//   ক) একই description-এর সারি নেই, এবং
//   খ) পুরনো কোনো ধরনের ('withdraw%') ডেবিট নেই যার ইউজার ও পরিমাণ মেলে এবং সময় ±৫ মিনিটের মধ্যে।
// দুবার চালালেও দ্বিতীয়বার কিছু বসে না।
//
// ডিফল্ট = DRY-RUN (শুধু সংখ্যা ছাপে):   node scripts/backfillWithdrawLedger.js
// বসাতে:                                  node scripts/backfillWithdrawLedger.js --apply
// সব একটাই ট্রানজ্যাকশনে; ব্যর্থ হলে কিছুই বদলায় না। users.coins কখনো ছোঁয় না।
// exit 0 → সফল | exit 1 → ব্যর্থ
// ---------------------------------------------------------------------------

const MISSING_SQL = `
  SELECT pr.id, pr.user_id, pr.amount, pr.created_at
    FROM payment_requests pr
   WHERE pr.type = 'withdraw'
     AND NOT EXISTS (
       SELECT 1 FROM coin_transactions ct
        WHERE ct.user_id = pr.user_id
          AND (ct.description = 'উইথড্র রিকোয়েস্ট (#' || pr.id || ')'
               OR (ct.type LIKE 'withdraw%' AND ct.type <> 'withdraw_refund'
                   AND ct.amount = -pr.amount
                   AND ct.created_at BETWEEN pr.created_at - INTERVAL '5 minutes' AND pr.created_at + INTERVAL '5 minutes'))
     )
   ORDER BY pr.id`;

async function run({ apply = false, pool } = {}) {
  pool = pool || require('../db').pool;
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const rows = (await client.query(MISSING_SQL)).rows;
    console.log(`লেজার ডেবিট নেই এমন উইথড্র রিকোয়েস্ট: ${rows.length}`);
    if (!apply) {
      await client.query('ROLLBACK');
      console.log('DRY-RUN: কিছু বদলানো হয়নি। বসাতে --apply দিন।');
      return 0;
    }
    for (const r of rows) {
      await client.query(
        `INSERT INTO coin_transactions (user_id, amount, type, description, created_at)
         VALUES ($1, $2, 'withdraw_request', $3, $4)`,
        [r.user_id, -Number(r.amount), `উইথড্র রিকোয়েস্ট (#${r.id})`, r.created_at]
      );
    }
    await client.query('COMMIT');
    console.log(`বসানো হলো: ${rows.length}`);
    return 0;
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    console.log(`ব্যর্থ (${e.code || 'error'}) — কিছু বদলানো হয়নি।`);
    return 1;
  } finally {
    client.release();
  }
}

module.exports = { run, MISSING_SQL };

if (require.main === module) {
  run({ apply: process.argv.includes('--apply') })
    .then((code) => process.exit(code))
    .catch(() => process.exit(1));
}
