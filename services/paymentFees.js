// services/paymentFees.js
// ডিপোজিট/উইথড্র কমিশন: অ্যাডমিন সেটিংয়ের শতাংশ মোট টাকা থেকে কাটা যায়। ডিফল্ট ০ = কিছুই কাটে না।
const { getSetting } = require('./settings');
const { parseNumber, SETTING_RULES } = require('../utils/numberRules');

const KEY = { deposit: 'deposit_commission_percent', withdraw: 'withdraw_commission_percent' };

/** সেটিংয়ের শতাংশ (০–১০০); নষ্ট মান থাকলে ০ এবং লগ */
async function feePercent(type) {
  const raw = await getSetting(KEY[type]);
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
