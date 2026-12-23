// services/paymentFees.js
// ডিপোজিট/উইথড্র কমিশন: অ্যাডমিন সেটিংয়ের শতাংশ মোট টাকা থেকে কাটা যায়। ডিফল্ট ০ = কিছুই কাটে না।
// শতাংশ সেভ করা থাকলেও কাটা হয় শুধু ENFORCE_KEY হুবহু 'true' হলে (POST /admin/settings/commission: settings_edit + 2FA + অডিট)।
const { parseNumber, SETTING_RULES } = require('../utils/numberRules');

const ENFORCE_KEY = 'commission_enforcement_enabled';
const KEY = { deposit: 'deposit_commission_percent', withdraw: 'withdraw_commission_percent' };

/**
 * সেটিংয়ের শতাংশ (০–১০০); নষ্ট মান থাকলে ০ এবং লগ।
 * @param db ট্রানজেকশনের ভেতরে সেই client-ই দিতে হয়: লক ধরে রেখে পুল থেকে দ্বিতীয় কানেকশন চাইলে চাপের সময় সবাই আটকে যায়।
 */
async function feePercent(type, db) {
  const rows = (await db.query('SELECT key, value FROM site_settings WHERE key = ANY($1)', [[KEY[type], ENFORCE_KEY]])).rows;
  const valueOf = (key) => (rows.find((row) => row.key === key) || {}).value;
  if (valueOf(ENFORCE_KEY) !== 'true') return 0;
  const raw = valueOf(KEY[type]);
  if (raw === undefined || raw === null || String(raw).trim() === '') return 0;
  const n = parseNumber(raw, SETTING_RULES[KEY[type]]);
  if (n === null) { console.error(`invalid setting ${KEY[type]}`); return 0; }
  return n;
}

/** amount-এর ওপর কমিশন, পয়সা পর্যন্ত (পূর্ণসংখ্যায় হিসাব, নিচের দিকে) */
function feeOf(amount, percent) {
  return Math.floor(Math.round(Number(amount) * 100) * Math.round(percent * 100) / 10000) / 100;
}

module.exports = { ENFORCE_KEY, feePercent, feeOf };
