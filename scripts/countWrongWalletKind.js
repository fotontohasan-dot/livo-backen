#!/usr/bin/env node
// scripts/countWrongWalletKind.js
// ---------------------------------------------------------------------------
// শুধু-পড়া: bank_cards-এ wallet_kind='ewallet' অথচ bank_name ক্রিপ্টো-ধরনের (USDT/Bitcoin…) সারি গোনে,
// এবং উল্টোটাও (wallet_kind='crypto' অথচ bank_name ক্রিপ্টো নয়)।
// কোনো UPDATE/INSERT/DELETE নেই — শুধু SELECT COUNT। কোনো নাম/নাম্বার/ইউজার-আইডি/DB URL ছাপা হয় না, শুধু সংখ্যা।
//   node scripts/countWrongWalletKind.js
// exit 0 → গণনা সম্পন্ন | exit 1 → ব্যর্থ/DATABASE_URL নেই
// ---------------------------------------------------------------------------
const { CRYPTO_NAME_SQL_RE } = require('../utils/walletKind');

const SQL = `
  SELECT
    COUNT(*) FILTER (WHERE wallet_kind = 'ewallet' AND bank_name ~* $1)::int  AS ewallet_but_crypto_name,
    COUNT(*) FILTER (WHERE wallet_kind = 'crypto'  AND (bank_name IS NULL OR bank_name !~* $1))::int AS crypto_but_non_crypto_name,
    COUNT(*)::int AS total
  FROM bank_cards`;

async function main() {
  if (!process.env.DATABASE_URL) {
    console.log('DATABASE_URL সেট নেই — থামানো হলো।');
    return 1;
  }
  const { pool } = require('../db');
  try {
    const r = await pool.query(SQL, [CRYPTO_NAME_SQL_RE]);
    const row = r.rows[0];
    console.log(`মোট কার্ড: ${row.total}`);
    console.log(`wallet_kind='ewallet' কিন্তু ক্রিপ্টো-নাম: ${row.ewallet_but_crypto_name}`);
    console.log(`wallet_kind='crypto' কিন্তু ক্রিপ্টো-নাম নয়: ${row.crypto_but_non_crypto_name}`);
    console.log('(শুধু-পড়া; কিছু বদলানো হয়নি)');
    return 0;
  } catch (e) {
    console.log('ব্যর্থ (কোড: ' + (e && e.code ? e.code : 'unknown') + ')');
    return 1;
  } finally {
    await pool.end().catch(() => {});
  }
}

if (require.main === module) {
  main().then((c) => process.exit(c)).catch(() => { console.log('ব্যর্থ (অপ্রত্যাশিত ত্রুটি)।'); process.exit(1); });
}
module.exports = { SQL, main };
