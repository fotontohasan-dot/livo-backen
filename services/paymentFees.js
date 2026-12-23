// services/paymentFees.js
// ডিপোজিট/উইথড্র কমিশন: অ্যাডমিন সেটিংয়ের শতাংশ মোট টাকা থেকে কাটা যায়। ডিফল্ট ০ = কিছুই কাটে না।
const { parseNumber, SETTING_RULES } = require('../utils/numberRules');

const KEY = { deposit: 'deposit_commission_percent', withdraw: 'withdraw_commission_percent' };

/**
 * সেটিংয়ের শতাংশ (০–১০০); নষ্ট মান থাকলে ০ এবং লগ।
 * @param db ট্রানজেকশনের ভেতরে সেই client-ই দিতে হয়: লক ধরে রেখে পুল থেকে দ্বিতীয় কানেকশন চাইলে চাপের সময় সবাই আটকে যায়।
 */
async function feePercent(type, db) {
  const r = await db.query('SELECT value FROM site_settings WHERE key = $1', [KEY[type]]);
  const raw = r.rows[0] && r.rows[0].value;
  if (raw === undefined || raw === null || String(raw).trim() === '') return 0;
  const n = parseNumber(raw, SETTING_RULES[KEY[type]]);
  if (n === null) { console.error(`invalid setting ${KEY[type]}`); return 0; }
  return n;
}

/** amount-এর ওপর কমিশন, পয়সা পর্যন্ত (পূর্ণসংখ্যায় হিসাব, নিচের দিকে) */
function feeOf(amount, percent) {
  return Math.floor(Math.round(Number(amount) * 100) * Math.round(percent * 100) / 10000) / 100;
}

module.exports = { feePercent, feeOf };
