// middleware/sessionLifetime.js
// সেশনের মেয়াদ: লগইন করা ইউজার ও এজেন্ট ৩০ দিন (শেষ ব্যবহারের পর), লগইন ছাড়া ২ ঘণ্টা।
// নতুন সেশন ২ ঘণ্টা দিয়ে শুরু হয়; লগইনের পর saveSession() (utils/sessionRegenerate.js) আসল মেয়াদ বসায়।
const HOUR_MS = 60 * 60 * 1000;
const GUEST_MS = 2 * HOUR_MS;
const USER_MS = 30 * 24 * HOUR_MS;

const lifetimeFor = (session) => (session.user || session.agent ? USER_MS : GUEST_MS);

function applyLifetime(session) {
  if (!session || !session.cookie) return;
  const ms = lifetimeFor(session);
  if (session.cookie.originalMaxAge !== ms) session.cookie.maxAge = ms;
}

function sessionLifetime(req, res, next) {
  applyLifetime(req.session);
  next();
}

module.exports = { GUEST_MS, USER_MS, applyLifetime, sessionLifetime };
