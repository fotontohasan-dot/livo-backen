// middleware/edgeGuard.js
// ---------------------------------------------------------------------------
// ১) HTTPS: প্রোডাকশনে প্রক্সি (X-Forwarded-Proto) বললে অনুরোধ http-তে এসেছে, পেজ https-এ পাঠানো হয়।
//    গন্তব্য হোস্ট শুধু কনফিগ থেকে (CANONICAL_HOST / PUBLIC_APP_URL), অনুরোধের Host থেকে নয়।
// ২) CDN: ORIGIN_VERIFY_SECRET (৩২+ অক্ষর) বসানো থাকলে শুধু CDN-এর যোগ করা x-origin-verify হেডারসহ
//    অনুরোধ চলে। খালি থাকলে কিছুই করে না। ধাপ: docs/CLOUDFLARE.md
// ---------------------------------------------------------------------------
const crypto = require('crypto');

const PROBE = /^\/(health|ready|metrics)$/;

function ownHost(env = process.env) {
  const canonical = String(env.CANONICAL_HOST || '').trim().toLowerCase();
  if (canonical) return canonical;
  try {
    const u = new URL(env.PUBLIC_APP_URL || '');
    return u.protocol === 'https:' ? u.host : '';
  } catch (_) { return ''; }
}

function httpsRedirect(req, res, next) {
  if (process.env.NODE_ENV !== 'production' || !req.headers['x-forwarded-proto'] || req.protocol === 'https') return next();
  if ((req.method !== 'GET' && req.method !== 'HEAD') || PROBE.test(req.path)) return next();
  const host = ownHost();
  if (!host || !req.originalUrl.startsWith('/')) return next();
  return res.redirect(301, `https://${host}${req.originalUrl}`);
}

/** হেডার মেলে কি না; কী বসানো না থাকলে সবসময় true। */
function originVerified(headers) {
  const secret = String(process.env.ORIGIN_VERIFY_SECRET || '').trim();
  if (secret.length < 32) return true;
  const digest = (v) => crypto.createHash('sha256').update(String(v || '')).digest();
  return crypto.timingSafeEqual(digest(headers['x-origin-verify']), digest(secret));
}

function originGuard(req, res, next) {
  if (PROBE.test(req.path) || originVerified(req.headers)) return next();
  return res.status(403).type('text/plain').send('Forbidden');
}

module.exports = { httpsRedirect, originGuard, originVerified, ownHost };
