// services/gameAlerts.js
// ---------------------------------------------------------------------------
// গেম/প্রোভাইডারের যেকোনো সমস্যা অ্যাডমিনের Telegram-এ (category 'games',
// /admin/telegram-এ টগল)। উদ্দেশ্য: গেম আটকে গেলে বা টাকা নড়তে না পারলে
// সাথে সাথে জানা — লগ খুঁজে বের করার আগেই।
//
// কখন পাঠায় (কোথা থেকে ডাকা হয়):
//   launch_failed        গেম চালু হয়নি              routes/games.js, routes/dbGaming.js
//   sync_failed          লবিতে গেম আনা যায়নি         services/casinoGameSync.js
//   callback_ip_blocked  প্রোভাইডারের কলব্যাক IP আটকানো middleware/walletIpWhitelist.js
//   callback_sign        কলব্যাক signature মিলছে না   routes/*Callback.js
//   callback_error       কলব্যাকে সার্ভার error       routes/*Callback.js
//   money_mismatch       টাকার হিসাবে গরমিল           *Seamless.js
//   bet_sync_failed      বেট রেকর্ড আনা যাচ্ছে না      services/scheduler.js
//   job_failed           গেম-সংক্রান্ত cron ব্যর্থ      services/scheduler.js
//
// নিয়ম:
//   • একই সমস্যা (kind + provider) প্রতি প্রসেসে THROTTLE_MS-এ একবার — স্প্যাম নয়।
//     মাঝখানে কতবার ঘটেছে সেটা পরের মেসেজে "আরও N বার" হিসেবে আসে।
//   • কখনো throw করে না, কখনো অপেক্ষা করায় না (fire-and-forget)।
//   • key/secret/পুরো ইউজারনেম কখনো মেসেজে যায় না।
// ---------------------------------------------------------------------------

const THROTTLE_MS = Math.max(60 * 1000, (Number(process.env.GAME_ALERT_THROTTLE_MINUTES) || 15) * 60 * 1000);

const KINDS = {
  launch_failed: {
    title: 'গেম চালু হয়নি',
    hint: 'প্রোভাইডারের API উত্তর দিচ্ছে না, key ভুল, বা আমাদের সার্ভারের IP প্রোভাইডারের API whitelist-এ নেই। Render লগে প্রোভাইডারের নাম লিখে খুঁজুন।'
  },
  sync_failed: {
    title: 'লবিতে গেম আনা যায়নি',
    hint: '/admin/games/providers পাতায় Sync history-র Error দেখুন। ১০ মিনিট পরপর আবার চেষ্টা হবে।'
  },
  callback_ip_blocked: {
    title: 'প্রোভাইডারের কলব্যাক আটকে গেছে (IP whitelist)',
    hint: 'এই IP প্রোভাইডারের হলে টাকা কাটা/যোগ হচ্ছে না — প্রোভাইডারের কাছে নিশ্চিত হয়ে Render-এ WALLET_ALLOWED_IPS_<PROVIDER>-এ যোগ করুন। অচেনা IP হলে উপেক্ষা করুন।'
  },
  callback_sign: {
    title: 'কলব্যাকের signature মিলছে না',
    hint: 'Render-এর key আর প্রোভাইডারের ব্যাকঅফিসের key একই কিনা মিলিয়ে দেখুন। key না মিললে কোনো বেট হবে না।'
  },
  callback_error: {
    title: 'কলব্যাকে সার্ভার error',
    hint: 'প্রোভাইডার টাকা কাটা/যোগ করতে পারছে না। Render লগে প্রোভাইডারের wallet লগ দেখুন।'
  },
  money_mismatch: {
    title: 'টাকার হিসাবে গরমিল',
    hint: 'অ্যাডমিন প্যানেলে এই ইউজারের লেনদেন হাতে মিলিয়ে দেখুন।'
  },
  bet_sync_failed: {
    title: 'বেট রেকর্ড আনা যাচ্ছে না',
    hint: 'প্রোভাইডারের pull/bet-info API সাড়া দিচ্ছে না বা whitelist নেই। টাকা নিরাপদ (Single Wallet), শুধু রিপোর্ট/turnover পিছিয়ে আছে।'
  },
  api_error: {
    title: 'প্রোভাইডারের API error',
    hint: 'প্রোভাইডারের API উত্তর দিচ্ছে না বা আমাদের অনুরোধ ফিরিয়ে দিচ্ছে। Render লগে প্রোভাইডারের নাম লিখে খুঁজুন।'
  },
  job_failed: {
    title: 'গেম-সংক্রান্ত cron ব্যর্থ',
    hint: '/admin-এর Cron Jobs পাতায় শেষ message দেখুন।'
  }
};

const state = new Map(); // key → { last, suppressed }

function esc(v) {
  return String(v === undefined || v === null ? '' : v)
    .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
}

/** ইউজারনেম/আইডি আংশিক লুকানো — শুধু শনাক্ত করার মতো যথেষ্ট */
function mask(s) {
  const v = String(s || '');
  return v.length > 4 ? `${v.slice(0, 2)}***${v.slice(-2)}` : v;
}

function format(kind, provider, details, suppressed, now) {
  const k = KINDS[kind] || { title: kind, hint: '' };
  const lines = [`🎮⚠️ <b>${esc(k.title)}</b>`];
  if (provider) lines.push(`প্রোভাইডার: <b>${esc(provider)}</b>`);
  for (const [label, value] of Object.entries(details || {})) {
    if (value === undefined || value === null || value === '') continue;
    lines.push(`${esc(label)}: <code>${esc(String(value).slice(0, 300))}</code>`);
  }
  if (suppressed > 0) lines.push(`(গত বার্তার পর একই সমস্যা আরও ${suppressed} বার)`);
  if (k.hint) lines.push(`👉 ${esc(k.hint)}`);
  lines.push(`🕒 ${new Date(now).toLocaleString('en-GB', { timeZone: process.env.ALERT_TZ || 'Asia/Dhaka' })}`);
  return lines.join('\n');
}

/**
 * @param {string} kind     KINDS-এর একটা
 * @param {string} provider যেমন 'db-esports'
 * @param {object} [details] লেবেল → মান (গোপন কিছু নয়)
 * @param {object} [o] { key: throttle কী (ডিফল্ট kind:provider), now, notify (টেস্ট) }
 * @returns {boolean} এবার পাঠানোর চেষ্টা হলো কিনা
 */
function alert(kind, provider, details = {}, o = {}) {
  try {
    if (process.env.NODE_ENV === 'test' && !o.notify) return false;
    if (process.env.GAME_ALERTS_ENABLED === 'false') return false;
    const now = o.now || Date.now();
    const key = o.key || `${kind}:${provider || '-'}`;
    const st = state.get(key) || { last: 0, suppressed: 0 };
    if (now - st.last < THROTTLE_MS) {
      st.suppressed++;
      state.set(key, st);
      return false;
    }
    const text = format(kind, provider, details, st.suppressed, now);
    state.set(key, { last: now, suppressed: 0 });
    const notify = o.notify || require('./telegramNotify').notifyTelegram;
    Promise.resolve()
      .then(() => notify(text, { category: 'games', disablePreview: true }))
      .catch((e) => console.error('gameAlerts send error:', e && e.message));
    return true;
  } catch (e) {
    console.error('gameAlerts error:', e && e.message);
    return false;
  }
}

/**
 * কলব্যাকের ফল দেখে দরকার হলে সতর্ক করে। ব্যবসায়িক "না" (ব্যালেন্স কম, ইউজার নেই)
 * স্বাভাবিক — শুধু signature আর সার্ভার/কনফিগ error-এ পাঠায়।
 */
function callbackResult(provider, action, code, { signCodes = [], errorCodes = [], ip, message } = {}, o = {}) {
  const c = String(code);
  if (signCodes.map(String).includes(c)) {
    return alert('callback_sign', provider, { action, code: c, ip, message }, o);
  }
  if (errorCodes.map(String).includes(c)) {
    return alert('callback_error', provider, { action, code: c, ip, message }, o);
  }
  return false;
}

function _reset() { state.clear(); }

module.exports = { alert, callbackResult, mask, format, KINDS, THROTTLE_MS, _reset };
