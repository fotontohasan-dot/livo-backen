// ==================== শেয়ার্ড ট্রাস্টেড-অরিজিন পলিসি ====================
// দুই লেয়ারে একই পলিসি থাকা দরকার, তাই সেটা এখানে একবারই সংজ্ঞায়িত করা হচ্ছে।

const { configuredOrigin } = require('./publicUrl');

const LOCALHOST_ANY_PORT = /^http:\/\/localhost:\d+$/;

const originOf = (value) => { try { const u = new URL(value); return /^https?:$/.test(u.protocol) ? u.origin : null; } catch (e) { return null; } };

// সাইটের নিজের ঠিকানা (PUBLIC_APP_URL) আর কমা দিয়ে লেখা ALLOWED_ORIGINS; কোডে কোনো স্থায়ী ঠিকানা নেই
const ALLOWED_ORIGINS = [...new Set([configuredOrigin(), ...String(process.env.ALLOWED_ORIGINS || '').split(',').map((o) => originOf(o.trim()))].filter(Boolean))];

/**
 * @param {string|undefined|null} origin  Origin হেডারের মান
 * @param {{ allowMissing?: boolean }} [opts]
 *   allowMissing — Origin হেডার একদম না থাকা (server-to-server, cURL, নেটিভ HTTP ক্লায়েন্ট)
 *   অনুমোদিত কিনা; ডিফল্ট true।
 *   Origin: "null" (sandboxed iframe, data:/file: URL) কখনোই অনুমোদিত নয়।
 */
function isAllowedOrigin(origin, opts = {}) {
  const allowMissing = opts.allowMissing !== false;
  if (!origin) return allowMissing;
  if (origin === 'null') return false;
  return ALLOWED_ORIGINS.includes(origin) || (process.env.NODE_ENV !== 'production' && LOCALHOST_ANY_PORT.test(origin));
}

/** Origin আর রিকোয়েস্টের Host একই সাইট কি না ("null" বা ভাঙা মান কখনো নয়)। */
function isSameHost(origin, host) {
  if (!origin || !host) return false;
  try { return new URL(origin).host === String(host).toLowerCase(); } catch (e) { return false; }
}

module.exports = { ALLOWED_ORIGINS, LOCALHOST_ANY_PORT, isAllowedOrigin, isSameHost };
