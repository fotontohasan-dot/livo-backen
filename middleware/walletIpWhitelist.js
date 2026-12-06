// middleware/walletIpWhitelist.js
// ---------------------------------------------------------------------------
// ওয়ালেট ট্রানজ্যাকশন IP whitelist — ক্যাসিনো প্রোভাইডারের সার্ভার-টু-সার্ভার
// কলব্যাক (ব্যালেন্স আপডেট, বেট, পেআউট, রোলব্যাক) শুধু অনুমোদিত IP থেকে গ্রহণ করে।
//
// সুরক্ষিত পাথ (app.js-এ রাউটারের আগে মাউন্ট করা):
//   /wallet-callback/db-live/*   — getBalance, betConfirm, betCancel, gamePayout ...
//   /provider/*                  — balance, bet, win, rollback ...
//
// ডিফল্ট অনুমোদিত IP নিচে DEFAULT_ALLOWED_IPS-এ — তাই GitHub-এ পুশ করে Render-এ
// ডিপ্লয় হলেই কোনো env সেট না করেও এটা চালু হয়ে যায়।
//
// ঐচ্ছিক env (Render ড্যাশবোর্ডে, কোড না বদলে):
//   WALLET_ALLOWED_IPS=1.2.3.4,5.6.7.0/24   সেট থাকলে ডিফল্ট তালিকার জায়গায় এটা চলে
//                                           (IPv4/IPv6 হুবহু, বা IPv4 CIDR)
//   WALLET_IP_DENY_STATUS=404               প্রত্যাখ্যাত রিকোয়েস্টে 404 (ডিফল্ট 403)
//
// IP কীভাবে পড়া হয়: req.ip — অর্থাৎ app.set('trust proxy', TRUST_PROXY_HOPS)
// অনুযায়ী ডান দিক থেকে বিশ্বস্ত প্রক্সি বাদ দিয়ে আসল IP। X-Forwarded-For-এর
// বাঁদিকের মান ইচ্ছাকৃতভাবে ব্যবহার হয় না — ওটা ক্লায়েন্ট নিজেই বসাতে পারে,
// ফলে যে কেউ অনুমোদিত IP "সেজে" ঢুকে যেত। Cloudflare + Render হলে
// TRUST_PROXY_HOPS=2 থাকতে হবে, নইলে req.ip হবে Cloudflare-এর IP আর সব কলব্যাক আটকাবে।
//
// এটা অতিরিক্ত স্তর: রাউটের নিজস্ব স্বাক্ষর (HMAC/MD5) ও প্রোভাইডার-ভিত্তিক
// IP যাচাই আগের মতোই চলে।
// ---------------------------------------------------------------------------

const { parseRules, isAllowed } = require('./adminIpAllowlist');

// প্রোভাইডারের দেওয়া ওয়ালেট কলব্যাক সার্ভার IP
const DEFAULT_ALLOWED_IPS = [
  '16.163.151.167',
  '34.150.27.205'
];

// ট্রেইলিং স্ল্যাশ/সাব-পাথ সহ মেলে; /wallet-callback/bkash ইত্যাদি (ই-ওয়ালেট ডিপোজিট,
// আলাদা IP তালিকা) এর আওতায় পড়ে না।
const PROTECTED_PATH_RE = /^\/(wallet-callback\/db-live|provider)(\/|$)/i;

function resolveRawList(env = process.env) {
  const fromEnv = String(env.WALLET_ALLOWED_IPS || '').trim();
  return fromEnv || DEFAULT_ALLOWED_IPS.join(',');
}

function resolveDenyStatus(env = process.env) {
  return String(env.WALLET_IP_DENY_STATUS || '').trim() === '404' ? 404 : 403;
}

function createWalletIpWhitelist(options = {}) {
  const env = options.env || process.env;
  const rules = parseRules(options.allowedIps !== undefined ? options.allowedIps : resolveRawList(env));
  const denyStatus = options.denyStatus || resolveDenyStatus(env);

  return function walletIpWhitelist(req, res, next) {
    // শুধু ওয়ালেট কলব্যাক পাথ; বাকি সাইটে কোনো প্রভাব নেই
    if (!PROTECTED_PATH_RE.test(req.path || '')) return next();

    // তালিকা কখনো খালি হলে fail-closed — "সবাইকে অনুমতি" কখনো নয়
    if (rules.length && isAllowed(req.ip, rules)) return next();

    if (env.NODE_ENV !== 'test') {
      console.warn(JSON.stringify({
        svc: 'wallet-ip-whitelist', blocked: true, ip: req.ip,
        method: req.method, path: req.path, status: denyStatus
      }));
    }
    // কারণ জানানো হয় না — কোন স্তরে আটকেছে সেটা আক্রমণকারীর জন্য তথ্য
    if (denyStatus === 404) return res.status(404).end();
    return res.status(403).json({ success: false, error: 'FORBIDDEN' });
  };
}

module.exports = {
  createWalletIpWhitelist,
  DEFAULT_ALLOWED_IPS,
  PROTECTED_PATH_RE
};
