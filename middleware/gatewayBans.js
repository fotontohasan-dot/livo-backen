// middleware/gatewayBans.js
// সামনে Rust সার্ভার থাকলে (server-rs) সে এখান থেকে ব্লক করা IP-র তালিকা নেয় এবং নিজেই আটকায়।
// টোকেনটা Rust প্রতি চালুতে নতুন বানিয়ে Node-কে দেয়। Rust সামনে না থাকলে রুটটা নেই, আর Rust বাইরের কাউকে এই পথে ঢুকতে দেয় না।
const crypto = require('crypto');

const PATH = '/__livo/bans';
const NOTIFY = '/__livo/notify';
const digest = (v) => crypto.createHash('sha256').update(String(v || '')).digest();

/** Rust পুরস্কার দিয়ে নোটিফিকেশনের সারি লিখেছে; খোলা পাতায় সাথে সাথে দেখানো Socket.IO-র কাজ, সেটা Node-এ */
async function notify(req, res) {
  const user = Number(req.query.user), id = Number(req.query.id);
  if (!Number.isSafeInteger(user) || !Number.isSafeInteger(id)) return res.status(400).end();
  const row = (await require('../db').pool.query('SELECT id, title, message, type, is_read, created_at FROM notifications WHERE id = $1 AND user_id = $2', [id, user])).rows[0];
  if (!row) return res.status(404).end();
  const { emitToUser, emitBadgeUpdate } = require('../services/notify');
  emitToUser(user, row);
  await emitBadgeUpdate(user);
  return res.status(204).end();
}

function gatewayBans(token = process.env.LIVO_GATEWAY_TOKEN) {
  if (!token) return (req, res, next) => next();
  const expected = digest(token);
  return async (req, res, next) => {
    if ((req.path !== PATH && req.path !== NOTIFY) || !crypto.timingSafeEqual(digest(req.headers['x-livo-gateway']), expected)) return next();
    try {
      if (req.path === NOTIFY) return await notify(req, res);
      const ips = await require('../services/securityShield').blockedIps();
      return res.type('text/plain').send(ips.join('\n'));
    } catch (e) {
      console.error('gateway bans error:', e.message);
      return res.status(503).end();
    }
  };
}

module.exports = { gatewayBans };
