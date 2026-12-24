// middleware/sessionLifetime.js
// সেশনের মেয়াদ: লগইন করা ইউজার ও এজেন্ট ৩০ দিন (শেষ ব্যবহারের পর), লগইন ছাড়া ২ ঘণ্টা।
// অ্যাডমিন: ৩০ দিন কাজ না করলে, আর লগইনের ৯০ দিন পর যেভাবেই হোক, শেষ (মালিকের সিদ্ধান্ত: বারবার লগআউট নয়)।
// টাকা ও সংবেদনশীল কাজে আলাদা করে নতুন 2FA কোড লাগে (requireRecentAdmin2FA, requireAdmin2FA), সেটা আগের মতোই।
// নতুন সেশন ২ ঘণ্টা দিয়ে শুরু হয়; লগইনের পর saveSession() (utils/sessionRegenerate.js) আসল মেয়াদ বসায়।
const { dropExpiredPending } = require('../utils/adminPending');

const MINUTE_MS = 60 * 1000;
const HOUR_MS = 60 * MINUTE_MS;
const GUEST_MS = 2 * HOUR_MS;
const USER_MS = 30 * 24 * HOUR_MS;
const ADMIN_IDLE_MS = 30 * 24 * HOUR_MS;
const ADMIN_MAX_MS = 90 * 24 * HOUR_MS;

const isAdminSession = (session) => !!(session.user && String(session.user.role).toLowerCase() === 'admin');

/** অ্যাডমিন সেশনের আর কত ms বাকি (০ বা কম = শেষ) */
const adminTimeLeft = (session, now = Date.now()) =>
  Math.min(session.adminSeenAt + ADMIN_IDLE_MS, session.adminLoginAt + ADMIN_MAX_MS) - now;

function applyLifetime(session) {
  if (!session || !session.cookie) return;
  if (isAdminSession(session)) {
    if (!session.adminLoginAt) session.adminLoginAt = session.adminSeenAt = Date.now();
    session.cookie.maxAge = Math.max(1, adminTimeLeft(session));
    return;
  }
  const ms = session.user || session.agent ? USER_MS : GUEST_MS;
  if (session.cookie.originalMaxAge !== ms) session.cookie.maxAge = ms;
}

// খোলা পাতা নিজে থেকে যা পাঠায় (ব্যাজ, লাইভ তালিকা, keep-alive) সেটা মানুষের কাজ নয়
function isBackground(req) {
  if (req.path === '/auth/refresh') return true;
  if (req.method !== 'GET' && req.method !== 'HEAD') return false;
  const mode = req.get('sec-fetch-mode');
  return mode ? mode !== 'navigate' : req.xhr || String(req.get('accept') || '').startsWith('application/json');
}

async function sessionLifetime(req, res, next) {
  try {
    if (!req.session) return next();
    dropExpiredPending(req.session);
    if (isAdminSession(req.session) && req.session.adminLoginAt) {
      const now = Date.now();
      if (adminTimeLeft(req.session, now) <= 0) {
        require('../services/socket').disconnectSession(req.sessionID);
        await require('../utils/sessionRegenerate').regenerateSession(req);
      } else if (now - req.session.adminSeenAt > MINUTE_MS && !isBackground(req)) req.session.adminSeenAt = now;
    }
    applyLifetime(req.session);
    next();
  } catch (err) {
    next(err);
  }
}

module.exports = { GUEST_MS, USER_MS, ADMIN_IDLE_MS, ADMIN_MAX_MS, isAdminSession, adminTimeLeft, applyLifetime, sessionLifetime };
