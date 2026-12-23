// middleware/requireAdmin2FA.js
// ---------------------------------------------------------------------------
// সংবেদনশীল অ্যাডমিন mutation-এর (যেমন বিকাশ/নগদ/রকেটসহ সব ডিপোজিট নাম্বার
// যোগ, পরিবর্তন, চালু/বন্ধ, ডিলিট) আগে অ্যাডমিনের অথেন্টিকেটর অ্যাপের 2FA কোড
// বাধ্যতামূলক করে। কোড আসে ফর্মের `twofa_code` ফিল্ডে।
//
// ব্যবহার:
//   router.post('/x', rbac.requirePermission('...'), ...requireAdmin2FA({
//     action: 'PAYMENT_METHOD_CREATE', redirectTo: '/payment/admin/payment-methods'
//   }), handler);
//
// ব্যর্থ হলে: audit log (কোড ছাড়া), flash error, redirect — handler চলেই না।
// ভুল কোডের সংখ্যা admin2FAStepUpLimiter দিয়ে সীমিত (শুধু ব্যর্থ চেষ্টা গোনা হয়),
// যাতে ৬-সংখ্যার কোড ব্রুট-ফোর্স করা না যায়।
// ---------------------------------------------------------------------------

const rateLimit = require('express-rate-limit');
const RedisRateLimitStore = require('../services/redisRateLimitStore');
const { userOrIpKey } = require('./rateLimitPolicy');
const { verifyAdminSecondFactor } = require('../services/adminSecondFactor');
const { logEvent: logAuditEvent } = require('../services/auditLog');
const { markRecent2FA } = require('./requireRecentAdmin2FA');

const REASON_MESSAGE_KEY = {
  missing_code: 'admin_2fa_stepup_required',
  not_enrolled: 'admin_2fa_stepup_not_enrolled',
  totp_replay: 'admin_2fa_stepup_replay',
  invalid_code: 'admin_2fa_stepup_invalid',
  invalid_backup_code: 'admin_2fa_stepup_invalid',
  error: 'admin_2fa_stepup_invalid'
};

function translate(req, key) {
  return typeof req.t === 'function' ? req.t(key) : key;
}

function flashError(req, key) {
  if (typeof req.flash === 'function') req.flash('error', translate(req, key));
}

// সীমা ছাড়ালে কাঁচা 429-এর বদলে অ্যাডমিন UI-তে বোধগম্য বার্তা (flash + redirect)
function onStepUpLimited(req, res) {
  flashError(req, 'admin_2fa_stepup_rate_limited');
  return res.redirect(req.stepUp2faRedirect || '/admin');
}

const admin2FAStepUpLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  max: 8,
  keyGenerator: userOrIpKey,
  skipSuccessfulRequests: true,
  requestWasSuccessful: (req, res) => !(res.locals && res.locals.stepUp2faFailed),
  handler: onStepUpLimited,
  standardHeaders: true,
  legacyHeaders: false,
  store: new RedisRateLimitStore('rl:admin2fastepup:')
});

// redirectTo: স্থির পাথ, অথবা (req) => পাথ (যেমন নির্দিষ্ট ইউজারের পেজে ফেরা)।
// শুধু সাইটের ভেতরের '/...' পাথ গ্রহণযোগ্য — open redirect নয়।
function resolveRedirect(redirectTo, req) {
  let target = typeof redirectTo === 'function' ? redirectTo(req) : redirectTo;
  target = String(target || '/admin');
  if (!target.startsWith('/') || target.startsWith('//') || target.startsWith('/\\')) return '/admin';
  return target;
}

function requireAdmin2FA({ action, redirectTo }) {
  const setRedirect = (req, res, next) => {
    req.stepUp2faRedirect = resolveRedirect(redirectTo, req);
    next();
  };

  const verify = async (req, res, next) => {
    const user = req.session && req.session.user;
    const code = req.body ? req.body.twofa_code : undefined;
    // কোড আর কোথাও যেন না যায় (handler/audit/log) — যাচাইয়ের আগেই body থেকে সরানো
    if (req.body && Object.prototype.hasOwnProperty.call(req.body, 'twofa_code')) {
      delete req.body.twofa_code;
    }

    let result;
    try {
      result = await verifyAdminSecondFactor(user && user.id, code);
    } catch (e) {
      console.error('admin step-up 2FA error:', e.message);
      result = { ok: false, reason: 'error' };
    }

    if (result.ok) {
      req.adminSecondFactor = { method: result.method, action };
      try { await markRecent2FA(req, user.id); } catch (e) { console.error('mark recent 2FA error:', e.message); }
      return next();
    }

    // limiter শুধু এই ফ্ল্যাগওয়ালা (ব্যর্থ) রিকোয়েস্ট গোনে
    res.locals.stepUp2faFailed = true;
    try {
      await logAuditEvent({
        req,
        actorType: 'admin',
        actorId: user ? user.id : null,
        actorUsername: user ? user.username : 'UNKNOWN',
        action: 'ADMIN_2FA_STEPUP_FAILED',
        category: 'security',
        status: 'failure',
        riskLevel: result.reason === 'totp_replay' ? 'critical' : 'high',
        details: { reason: result.reason, targetAction: action }
      });
    } catch (e) { /* অডিট ব্যর্থ হলেও fail-closed থাকবে */ }
    flashError(req, REASON_MESSAGE_KEY[result.reason] || 'admin_2fa_stepup_invalid');
    return res.redirect(req.stepUp2faRedirect || resolveRedirect(redirectTo, req));
  };

  return [setRedirect, admin2FAStepUpLimiter, verify];
}

module.exports = { requireAdmin2FA, admin2FAStepUpLimiter, resolveRedirect };
