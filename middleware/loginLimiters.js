// middleware/loginLimiters.js
// ==================== লগইন লিমিটার (A2): শুধু ব্যর্থ চেষ্টা গোনে, অ্যাকাউন্ট+IP কী ====================
//
// নরম সীমা দুটো identifier-এর হ্যাশে গোনা — অ্যাকাউন্ট আছে কি না তার ওপর নির্ভর করে না (enumeration নেই)। সীমার
// সংখ্যা সোর্সে আক্ষরিক থাকে, যাতে tests/security/rateLimitAuditMatrix.test.js পাহারা দিতে পারে।

const rateLimit = require('express-rate-limit');
const RedisRateLimitStore = require('../services/redisRateLimitStore');
const { loginAccountKey, loginRequestWasSuccessful } = require('./rateLimitPolicy');

const notGet = (req) => req.method === 'GET' || req.method === 'HEAD';
// নরম প্রতিক্রিয়া: ব্লক না করে পতাকা বসায়; লগইন রুট CAPTCHA চায় ও দেরি করে (routes/auth.js)
const soft = (delayMs) => (req, res, next) => { req.loginSoftThrottle = true; req.loginSoftDelayMs = Math.max(req.loginSoftDelayMs || 0, delayMs); next(); };

const loginAccountSoftLimiter = rateLimit({
  windowMs: 15 * 60 * 1000, max: 8, keyGenerator: loginAccountKey, handler: soft(1000), skip: notGet,
  skipSuccessfulRequests: true, requestWasSuccessful: loginRequestWasSuccessful,
  standardHeaders: false, legacyHeaders: false, store: new RedisRateLimitStore('rl:login:acctsoft:')
});

const loginAccountCeilingLimiter = rateLimit({
  windowMs: 15 * 60 * 1000, max: 50, keyGenerator: loginAccountKey, handler: soft(5000), skip: notGet,
  skipSuccessfulRequests: true, requestWasSuccessful: loginRequestWasSuccessful,
  standardHeaders: false, legacyHeaders: false, store: new RedisRateLimitStore('rl:login:acctceil:')
});

/** নরম থ্রটলে দেরি (ms) — লগইন রুটগুলো এটা await করে। পতাকা না থাকলে ০। */
function softLoginDelayMs(req) { return req.loginSoftThrottle ? (req.loginSoftDelayMs || 1000) : 0; }

module.exports = {
  loginAccountSoftLimiter, loginAccountCeilingLimiter,
  // শুধু নরম (কখনো ব্লক করে না) — app.js হার্ড limiter-গুলোর আগে বসায়
  loginSoftChain: [loginAccountCeilingLimiter, loginAccountSoftLimiter],
  softLoginDelayMs
};
