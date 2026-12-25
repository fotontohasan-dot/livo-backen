// utils/numberRules.js
// ফর্ম থেকে আসা সংখ্যার কড়া যাচাই: শুধু সাধারণ দশমিক রূপ ("12", "12.50")। খালি, ঋণাত্মক, NaN, Infinity,
// "1e9", "0x10", অ্যারে/অবজেক্ট — সবই null। সীমার বাইরে হলেও null; মান কখনো নিজে থেকে কাটছাঁট হয় না।

function parseNumber(raw, { min = 0, max, decimals = 0 }) {
  if (typeof raw !== 'string' && typeof raw !== 'number') return null;
  const s = String(raw).trim();
  if (!/^\d{1,15}(\.\d+)?$/.test(s)) return null;
  const frac = (s.split('.')[1] || '').replace(/0+$/, '');
  if (frac.length > decimals) return null;
  const n = Number(s);
  return Number.isFinite(n) && n >= min && n <= max ? n : null;
}

// অ্যাডমিন সেটিংসের সংখ্যা-key: সীমা ও দশমিক ঘর
const MONEY_MAX = 10000000;
const SETTING_RULES = Object.freeze({
  min_bet: { min: 1, max: MONEY_MAX, decimals: 2 },
  max_bet: { min: 1, max: MONEY_MAX, decimals: 2 },
  max_win: { min: 1, max: 1000000000, decimals: 0 }, // এক বাজিতে সর্বোচ্চ ফেরত
  app_bonus_amount: { min: 0, max: 1000000, decimals: 0 }, // অ্যাপ নামানোর বোনাস; 0 = বন্ধ
  app_bonus_screen: { min: 0, max: 1000000, decimals: 0 }, // পপ-আপে লেখা অঙ্ক (services/appInstall.js screenAmount)
  min_deposit: { min: 1, max: MONEY_MAX, decimals: 2 },
  max_deposit: { min: 100, max: MONEY_MAX, decimals: 0 },
  min_withdraw: { min: 1, max: MONEY_MAX, decimals: 2 },
  max_daily_bets: { min: 0, max: 100000, decimals: 0 },
  deposit_commission_percent: { min: 0, max: 100, decimals: 2 },
  withdraw_commission_percent: { min: 0, max: 100, decimals: 2 },
  max_login_attempts: { min: 1, max: 100, decimals: 0 }
});
const SETTING_DEFAULTS = Object.freeze({ min_bet: '10', max_bet: '50000', max_win: '1000000', app_bonus_amount: '30', app_bonus_screen: '999', min_deposit: '100', max_deposit: '500000', min_withdraw: '200' });
const ORDERED_PAIRS = Object.freeze([['min_bet', 'max_bet'], ['max_bet', 'max_win'], ['min_deposit', 'max_deposit']]);

/**
 * body-র সংখ্যা-সেটিং যাচাই। ফেরত: { values: {key: 'স্বাভাবিক রূপ'}, bad: [key...] }।
 * ফর্মের ফাঁকা ঘর, যার কোনো সংরক্ষিত মান নেই, "পাঠানো হয়নি" ধরা হয় (skip) — ফাঁকা মান কখনো জমা হয় না।
 */
function checkNumericSettings(body, stored = {}) {
  const values = {}; const bad = []; const skip = [];
  const last = (v) => (Array.isArray(v) ? v[v.length - 1] : v);
  for (const [key, rule] of Object.entries(SETTING_RULES)) {
    if (!(key in body)) continue;
    const raw = last(body[key]);
    if ((raw === undefined || raw === null || String(raw).trim() === '') && !stored[key]) { skip.push(key); continue; }
    const n = parseNumber(raw, rule);
    if (n === null) bad.push(key); else values[key] = String(n);
  }
  for (const [lo, hi] of ORDERED_PAIRS) {
    if (!(lo in values) && !(hi in values)) continue;
    const pick = (k) => Number(k in values ? values[k] : (stored[k] || SETTING_DEFAULTS[k]));
    if (pick(lo) > pick(hi)) bad.push(lo, hi);
  }
  return { values, bad: [...new Set(bad)], skip };
}

module.exports = { parseNumber, checkNumericSettings, SETTING_RULES, SETTING_DEFAULTS };
