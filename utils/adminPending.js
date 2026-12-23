// utils/adminPending.js
// অ্যাডমিন লগইনের মাঝের ধাপ (পাসওয়ার্ড ঠিক, 2FA কোড বা 2FA সেটআপ বাকি)।
// ১০ মিনিট চলে, আর এর মধ্যে পাসওয়ার্ড বদলালে বাতিল: তখন আবার প্রথম ধাপ থেকে শুরু।
const crypto = require('crypto');

const PENDING_MS = 10 * 60 * 1000;
const KEYS = ['pending2FA', 'pendingEnrollment'];
const mark = (user) => crypto.createHash('sha256').update(String(user.password || '')).digest('hex').slice(0, 32);

/** @param key 'pending2FA' | 'pendingEnrollment'; user = users সারি (password-সহ) */
function startPending(session, key, user) {
  session[key] = { id: user.id, username: user.username, role: user.role, at: Date.now(), pw: mark(user) };
}

function clearPending(session) {
  for (const key of [...KEYS, 'pendingEnrollmentSecret']) if (session[key]) session[key] = null;
}

function dropExpiredPending(session, now = Date.now()) {
  if (KEYS.some((key) => session[key] && !(now - session[key].at < PENDING_MS))) clearPending(session);
}

const passwordUnchanged = (pending, user) => pending.pw === mark(user);

module.exports = { PENDING_MS, startPending, clearPending, dropExpiredPending, passwordUnchanged };
