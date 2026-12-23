// middleware/gameArrival.js
// "ইউজার গেম থেকে সাইটে ফিরেছে" অনুরোধের সীমা ও উত্তর (routes/liveCasinoRoutes.js, routes/dbGaming.js)।
const rateLimit = require('express-rate-limit');
const { ipKeyGenerator } = require('express-rate-limit');
const gameReturn = require('../services/gameBalanceReturn');

const ANSWER_MS = 2000;

const arrivalLimiter = rateLimit({
  windowMs: 60 * 1000,
  max: 20,
  standardHeaders: true,
  legacyHeaders: false,
  keyGenerator: (req) => (req.session && req.session.user ? `u_${req.session.user.id}` : ipKeyGenerator(req.ip)),
  handler: (req, res) => res.status(429).json({ success: false, code: 'RATE_LIMITED', error: 'Too many requests. Please slow down.' })
});

/** সর্বোচ্চ ২ সেকেন্ডে উত্তর; কাজ তার চেয়ে লম্বা হলে পেছনে চলতে থাকে। */
async function answerArrival(userId, provider) {
  let timer;
  const late = new Promise((resolve) => { timer = setTimeout(() => resolve({ state: 'checking' }), ANSWER_MS); });
  const work = gameReturn.onArrival(userId, provider).catch((err) => {
    console.warn(JSON.stringify({ svc: 'game-balance-return', event: 'arrival-failed', provider, error: err && (err.code || err.message) }));
    return { state: 'failed' };
  });
  return Promise.race([work, late]).finally(() => clearTimeout(timer));
}

module.exports = { arrivalLimiter, answerArrival, ANSWER_MS };
