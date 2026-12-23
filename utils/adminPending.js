// utils/adminPending.js
// অ্যাডমিন লগইনের মাঝের ধাপ (পাসওয়ার্ড ঠিক, 2FA কোড বা 2FA সেটআপ বাকি)।
// ১০ মিনিট চলে, আর এর মধ্যে পাসওয়ার্ড বদলালে বাতিল: তখন আবার প্রথম ধাপ থেকে শুরু।
const crypto = require('crypto');

const PENDING_MS = 10 * 60 * 1000;
const KEYS = ['pending2FA', 'pendingEnrollment'];
// জমা hash বদলেছে কি না তার চিহ্ন; প্রতিবার আলাদা salt, তাই সেশন থেকে কিছু মেলানো যায় না
const mark = (user, salt) => crypto.scryptSync(String(user.password || ''), salt, 32).toString('hex');

/** @param key 'pending2FA' | 'pendingEnrollment'; user = users সারি (password-সহ) */
function startPending(session, key, user) {
  const salt = crypto.randomBytes(16).toString('hex');
  session[key] = { id: user.id, username: user.username, role: user.role, at: Date.now(), salt, pw: mark(user, salt) };
}

function clearPending(session) {
  for (const key of [...KEYS, 'pendingEnrollmentSecret']) if (session[key]) session[key] = null;
}

function dropExpiredPending(session, now = Date.now()) {
  if (KEYS.some((key) => session[key] && !(now - session[key].at < PENDING_MS))) clearPending(session);
}

const passwordUnchanged = (pending, user) => !!pending.salt && pending.pw === mark(user, pending.salt);

module.exports = { PENDING_MS, startPending, clearPending, dropExpiredPending, passwordUnchanged };
