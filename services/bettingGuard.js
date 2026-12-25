// services/bettingGuard.js
// একক বাজি (routes/matches.js) ও অ্যাকুমুলেটরের (services/accumulator.js) একই নিয়ম: কোন ম্যাচে বাজি খোলা,
// আর একটা বাজিতে সর্বোচ্চ কত টাকা জেতা যায়।
const { assessMatchFreshness } = require('./dataFreshness');
const autoSuspend = require('./autoSuspend');
const { parseNumber, SETTING_RULES, SETTING_DEFAULTS } = require('../utils/numberRules');

const BETTING_CLOSED_MATCH_STATUSES = new Set(['finished', 'completed', 'cancelled', 'canceled', 'abandoned']);

// হাতে তৈরি ম্যাচে লাইভ ফিড নেই, তাই শুরুর সময় হলেই বাজি বন্ধ (start_time UTC-তে জমা)
const startedSql = (m = '') => `(${m}provider IS NULL AND ${m}start_time IS NOT NULL AND ${m}start_time <= (NOW() AT TIME ZONE 'UTC'))`;
const MATCH_COLUMNS = `id, status, provider, synced_at, ${startedSql()} AS started`;

/** শেষ/বাতিল, অথবা হাতে তৈরি ম্যাচের শুরুর সময় পেরিয়েছে */
function isMatchClosed(row) {
  return BETTING_CLOSED_MATCH_STATUSES.has(String(row.status || '').toLowerCase()) || row.started === true;
}

/** ম্যাচে এখন বাজি নেওয়া যাবে না হলে কারণ, নইলে null। row = MATCH_COLUMNS দিয়ে তোলা সারি */
async function matchBlock(row) {
  if (isMatchClosed(row)) return { status: 409, code: 'MATCH_CLOSED', key: 'matches_market_closed' };
  const fresh = assessMatchFreshness(row);
  if (fresh.stale) {
    console.error(`[STALE_DATA] বাজি প্রত্যাখ্যাত: match=${row.id} reason=${fresh.reason} ageMs=${fresh.ageMs}`);
    return { status: 503, code: 'STALE_ODDS', key: 'matches_data_stale' };
  }
  // K10: প্রোভাইডার সাসপেন্ড থাকলে শুধু নতুন বাজি বন্ধ; চলমান বাজি ও সেটেলমেন্ট এই পথে আসে না। ফেইল-ওপেন।
  if (await autoSuspend.getMatchProviderSuspension(row.provider)) {
    console.warn(`[AUTO_SUSPEND] বাজি প্রত্যাখ্যাত (প্রোভাইডার সাসপেন্ড): match=${row.id}`);
    return { status: 503, code: 'STALE_ODDS', suspended: true, key: 'auto_suspend_sports_msg' };
  }
  return null;
}

/** এক বাজিতে সর্বোচ্চ ফেরত (max_win)। payout এর বেশি হলে সীমাটা, নইলে null। কলারের একই client-এ পড়া। */
async function maxWinExceeded(db, payout) {
  const r = await db.query("SELECT value FROM site_settings WHERE key = 'max_win'");
  const limit = parseNumber(r.rows[0] && r.rows[0].value, SETTING_RULES.max_win) || Number(SETTING_DEFAULTS.max_win);
  return Number(payout) > limit ? limit : null;
}

module.exports = { matchBlock, isMatchClosed, maxWinExceeded, startedSql, MATCH_COLUMNS, BETTING_CLOSED_MATCH_STATUSES };
