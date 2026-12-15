// middleware/csrf.js
// ==================== CSRF সুরক্ষা (Synchronizer Token Pattern) ====================
// প্রতিটা সেশনের জন্য একটা গোপন টোকেন সার্ভার-সাইড সেশনে (req.session.csrfSecret) জমা থাকে।
// GET রিকোয়েস্টে সেই টোকেন view-এ পাঠানো হয় (res.locals.csrfToken + <meta> ট্যাগ),
// আর POST/PUT/PATCH/DELETE রিকোয়েস্টে ফর্ম-ফিল্ড (_csrf) বা হেডার (X-CSRF-Token) থেকে
// পাঠানো টোকেনের সাথে মিলিয়ে যাচাই করা হয়। মিল না হলে অনুরোধ প্রত্যাখ্যাত হয়।
//
// csurf প্যাকেজ deprecated হওয়ায় এখানে একই প্যাটার্নের নিজস্ব হালকা ইমপ্লিমেন্টেশন —
// এই রিপোজিটরির বাকি নিরাপত্তা মিডলওয়্যারগুলোর (origin-check, maintenance, rate-limit)
// মতোই কোনো এক্সট্রা ডিপেন্ডেন্সি ছাড়া।

const crypto = require('crypto');

// এই পাথগুলোতে সেশন/কুকি-ভিত্তিক অথ ব্যবহার হয় না (API-key বা এক্সটার্নাল ওয়েবহুক) —
// তাই CSRF চেক এখানে প্রযোজ্য না।
//
// আগে এখানে '/api/' প্রিফিক্স ছিল, অর্থাৎ পুরো /api/* CSRF-এক্সেম্পট। আজকের
// routes/api.js-এ state-changing রুট নেই বলে সেটা নিরাপদ ছিল, কিন্তু কেউ
// `router.post('/bet', isAuth, ...)` যোগ করলেই সেটা **নীরবে** অরক্ষিত হয়ে যেত।
// এক্সেম্পশন এখন পাথ নয়, অথ মেকানিজম দেখে হয় — নিচের isApiKeyRequest() দ্রষ্টব্য।
const EXEMPT_PREFIXES = [
  // ক্যাসিনো প্রোভাইডারের seamless wallet কলব্যাক (routes/providerWallet.js)।
  // কলার একটা এক্সটার্নাল সার্ভার — কোনো ব্রাউজার সেশন বা ambient কুকি নেই,
  // তাই CSRF টোকেন এখানে অর্থহীন। উপরের যুক্তি অনুযায়ী এক্সেম্পশন সাধারণত
  // অথ-মেকানিজম দেখে হওয়া উচিত, কিন্তু প্রোভাইডাররা নিজেদের স্বাক্ষর-হেডারের
  // নাম নিজেরাই ঠিক করে (x-signature, x-sign, sign — একেকজন একেকটা), তাই
  // হেডার-ভিত্তিক শনাক্তি এখানে ভঙ্গুর হতো। বদলে পুরো প্রিফিক্সটা একটা
  // ডেডিকেটেড রাউটারে আবদ্ধ, যেখানে প্রতিটা রুটে providerAuth বাধ্যতামূলক:
  // HMAC স্বাক্ষর + IP allow-list + ৩০ সেকেন্ডের timestamp উইন্ডো।
  '/provider/',
  // Machine-to-machine sports feed; authenticated by the x-feed-key header, no cookie session.
  '/api/admin/feed-update'
];

// API-key হেডার বহনকারী রিকোয়েস্ট কখনো ব্রাউজারের ambient কুকি-অথ ব্যবহার করে না,
// তাই সেখানে CSRF ধারণাটাই প্রযোজ্য নয়।
//
// এখানে *যাচাই সফল হয়েছে* কিনা দেখা হয় না, শুধু হেডারটা আছে কিনা — কারণ
// csrfProtection গ্লোবালি মাউন্ট করা (app.js), অর্থাৎ রুট-লেভেল requireApiKey()
// চলার অনেক আগেই এটা চলে। হেডারের উপস্থিতি দেখাই যথেষ্ট নিরাপদ: `x-api-key`
// একটা কাস্টম হেডার, আর ক্রস-অরিজিন রিকোয়েস্টে কাস্টম হেডার বসাতে হলে CORS
// preflight লাগে যা সার্ভারকে অনুমোদন করতে হয়। অর্থাৎ একটা ক্ষতিকর সাইট
// শিকারের ব্রাউজার দিয়ে এই হেডার পাঠাতেই পারে না — এটা নিজেই একটা বৈধ
// CSRF প্রতিরোধ। ভুল key হলে requireApiKey() পরে 401 দেবে; CSRF-এর কাজ শেষ।
//
// `authorization` হেডার ইচ্ছাকৃতভাবে বাদ: সেটা কিছু ক্ষেত্রে ব্রাউজার নিজেই
// (Basic auth) পাঠাতে পারে, তাই ওটাকে অ-ব্রাউজার সংকেত ধরা যায় না।
function isApiKeyRequest(req) {
  return typeof req.headers['x-api-key'] === 'string' && req.headers['x-api-key'].length > 0;
}
const EXEMPT_EXACT = [
  '/health', '/ready', '/telegram-webhook', // টেলিগ্রাম-নিজস্ব secret-token যাচাই থাকে, CSRF প্রযোজ্য না
  // পেমেন্ট গেটওয়ের কলব্যাক/IPN — গেটওয়ে পোস্ট করে, ব্রাউজার সেশন/টোকেন থাকে না।
  // আগে পুরো '/payment/sslcommerz/' প্রিফিক্স এক্সেম্পট ছিল, ফলে '/payment/sslcommerz/init'-ও
  // এক্সেম্পট হয়ে যেত — অথচ ওটা লগইন করা ইউজারের নিজের ব্রাউজার থেকে আসা state-changing POST
  // (pending payment_request তৈরি করে)। এখন শুধু আসল গেটওয়ে কলব্যাকগুলোই এক্সেম্পট।
  '/payment/sslcommerz/success',
  '/payment/sslcommerz/fail',
  '/payment/sslcommerz/cancel',
  '/payment/sslcommerz/ipn'
];
// ই-ওয়ালেট কলব্যাক: ব্রাউজার নয়, ওয়ালেট সার্ভার পাঠায়; স্বাক্ষর দিয়ে সুরক্ষিত
const EXEMPT_WALLET_CALLBACK = /^\/wallet-callback\/(bkash|nagad|rocket|upay)$/;

const SAFE_METHODS = new Set(['GET', 'HEAD', 'OPTIONS']);

function isExempt(req) {
  if (SAFE_METHODS.has(req.method)) return true;
  if (isApiKeyRequest(req)) return true;
  if (EXEMPT_EXACT.includes(req.path)) return true;
  if (EXEMPT_WALLET_CALLBACK.test(req.path)) return true;
  return EXEMPT_PREFIXES.some(prefix => req.path.startsWith(prefix));
}

function getOrCreateSecret(req) {
  if (!req.session) return null; // সেশন মিডলওয়্যার আগে না চললে নিরাপদে skip
  if (!req.session.csrfSecret) {
    req.session.csrfSecret = crypto.randomBytes(24).toString('hex');
  }
  return req.session.csrfSecret;
}

function extractSubmittedToken(req) {
  // query string থেকে _csrf আগে গ্রহণযোগ্য ছিল — কিন্তু URL-এ থাকা টোকেন ব্রাউজার হিস্ট্রি,
  // সার্ভার অ্যাক্সেস লগ, এবং Referer হেডারের মাধ্যমে (থার্ড-পার্টি লিঙ্কে ক্লিক করলে) ফাঁস হতে
  // পারে। এই রিপোর প্রকৃত এক্সটার্নাল কলব্যাক/webhook (payment gateway ইত্যাদি) EXEMPT_EXACT/
  // EXEMPT_PREFIXES দিয়ে আলাদাভাবে বাদ দেওয়া আছে, তাই কোনো বৈধ ফ্লো query-string টোকেনের উপর
  // নির্ভর করে না — body/header-ভিত্তিক টোকেনই যথেষ্ট এবং নিরাপদ।
  return (
    (req.body && req.body._csrf) ||
    req.get('x-csrf-token') ||
    req.get('x-xsrf-token') ||
    null
  );
}

// টাইমিং-সেফ তুলনা: সরল === ব্যবহার করলে ক্যারেক্টার-বাই-ক্যারেক্টার মিসম্যাচে early-exit হয়,
// যা তাত্ত্বিকভাবে টাইমিং সাইড-চ্যানেল দিয়ে টোকেন অনুমান করার সুযোগ তৈরি করতে পারে। দৈর্ঘ্য
// আলাদা হলে timingSafeEqual নিজেই থ্রো করে, তাই আগে দৈর্ঘ্য মিলিয়ে নেওয়া হচ্ছে।
function safeCompare(a, b) {
  if (typeof a !== 'string' || typeof b !== 'string') return false;
  const bufA = Buffer.from(a);
  const bufB = Buffer.from(b);
  if (bufA.length !== bufB.length) return false;
  return crypto.timingSafeEqual(bufA, bufB);
}

function isAjaxOrJson(req) {
  const accept = req.get('accept') || '';
  const contentType = req.get('content-type') || '';
  return (
    req.xhr ||
    req.get('x-requested-with') === 'XMLHttpRequest' ||
    accept.includes('application/json') ||
    contentType.includes('application/json')
  );
}

function sendCsrfError(req, res) {
  const message = 'Invalid or Expired CSRF Token';
  // পুরোনো ট্যাবেও এটা হয়, তাই হালকা স্ট্রাইক (low); বারবার হলে (জাল ফর্ম/বট) ব্লক + Telegram
  require('../services/securityShield').report(req, { reason: 'বারবার ভুল CSRF টোকেন (জাল ফর্ম/বট)', severity: 'low', detail: req.path }).catch(() => {});
  if (isAjaxOrJson(req)) {
    return res.status(403).json({ success: false, error: message, code: 'CSRF_TOKEN_INVALID' });
  }
  res.status(403);
  try {
    return res.render('errors/csrf', { message });
  } catch (e) {
    // View না থাকলে (যেমন খুব শুরুর দিকে বুট এরর) সাদাসিধা ফলব্যাক
    return res.type('html').send(
      '<!DOCTYPE html><html lang="bn"><head><meta charset="UTF-8"><title>403 — Invalid CSRF Token</title></head>' +
      '<body style="font-family:sans-serif;text-align:center;padding:60px 20px;background:#0f172a;color:#fff;">' +
      '<h1 style="color:#f87171;">🚫 Invalid or Expired CSRF Token</h1>' +
      '<p style="color:#94a3b8;">আপনার সেশনের মেয়াদ শেষ হয়ে গেছে অথবা ফর্মটি অনেক পুরোনো। পেজটি রিফ্রেশ করে আবার চেষ্টা করুন।</p>' +
      '<a href="javascript:history.back()" style="color:#eab308;">← পেছনে যান</a>' +
      '</body></html>'
    );
  }
}

/**
 * সব রিকোয়েস্টে চলে: GET-এ টোকেন জেনারেট/এক্সপোজ করে (res.locals.csrfToken),
 * state-changing মেথডে টোকেন যাচাই করে।
 */
function csrfProtection(req, res, next) {
  if (isExempt(req)) {
    // এক্সেম্পট পাথেও যদি সেশন থাকে, ভিউ-এর জন্য টোকেন এক্সপোজ করে রাখা ক্ষতিকর না
    if (req.session) res.locals.csrfToken = getOrCreateSecret(req);
    return next();
  }

  const secret = getOrCreateSecret(req);

  if (SAFE_METHODS.has(req.method)) {
    res.locals.csrfToken = secret;
    return next();
  }

  // সেশন/সিক্রেট না থাকলে state-changing রিকোয়েস্ট আর পাস করতে দেওয়া হয় না।
  // আগে এখানে next() করা হতো, এই যুক্তিতে যে origin-check ইতিমধ্যেই cross-origin POST আটকায়।
  // কিন্তু app.js-এর ওই origin-check শুধু তখনই ব্লক করে যখন Origin হেডার আসলেই পাঠানো হয়েছে
  // এবং মিলছে না — Origin হেডার একেবারে না থাকলে সেটা রিকোয়েস্ট ছেড়ে দেয়। ফলে সেশন স্টোর ডাউন
  // থাকলে (বা কুকি না পাঠালে) CSRF সুরক্ষা কার্যত বাইপাস হয়ে যেত। এখন fail-closed।
  if (!secret) return sendCsrfError(req, res);

  const submitted = extractSubmittedToken(req);
  if (!submitted || !safeCompare(submitted, secret)) {
    return sendCsrfError(req, res);
  }

  res.locals.csrfToken = secret;
  next();
}

module.exports = { csrfProtection };
