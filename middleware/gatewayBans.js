// middleware/gatewayBans.js
// সামনে Rust সার্ভার থাকলে (server-rs) সে এখান থেকে ব্লক করা IP-র তালিকা নেয় এবং নিজেই আটকায়।
// টোকেনটা Rust প্রতি চালুতে নতুন বানিয়ে Node-কে দেয়। Rust সামনে না থাকলে রুটটা নেই, আর Rust বাইরের কাউকে এই পথে ঢুকতে দেয় না।
const crypto = require('crypto');

const PATH = '/__livo/bans';
const digest = (v) => crypto.createHash('sha256').update(String(v || '')).digest();

function gatewayBans(token = process.env.LIVO_GATEWAY_TOKEN) {
  if (!token) return (req, res, next) => next();
  const expected = digest(token);
  return async (req, res, next) => {
    if (req.path !== PATH || !crypto.timingSafeEqual(digest(req.headers['x-livo-gateway']), expected)) return next();
    try {
      const ips = await require('../services/securityShield').blockedIps();
      return res.type('text/plain').send(ips.join('\n'));
    } catch (e) {
      console.error('gateway bans error:', e.message);
      return res.status(503).end();
    }
  };
}

module.exports = { gatewayBans };
