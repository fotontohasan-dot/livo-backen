// middleware/gatewayBans.js
// সামনে Rust সার্ভার থাকলে (server-rs) সে এখান থেকে ব্লক করা IP-র তালিকা নেয় এবং নিজেই আটকায়।
// টোকেনটা Rust প্রতি চালুতে নতুন বানিয়ে Node-কে দেয়। Rust সামনে না থাকলে রুটটা নেই, আর Rust বাইরের কাউকে এই পথে ঢুকতে দেয় না।
const crypto = require('crypto');

const PATH = '/__livo/bans';
const AFTER = '/__livo/after';
const digest = (v) => crypto.createHash('sha256').update(String(v || '')).digest();

/** Rust টাকার কাজ COMMIT করার পর Node-এর ভাগ। অঙ্ক সবসময় ডাটাবেসের সারি থেকে, অনুরোধ থেকে নয়। */
async function after(req, res) {
  const { kind } = req.query; const user = Number(req.query.user), id = Number(req.query.id);
  if (!Number.isSafeInteger(user) || !Number.isSafeInteger(id)) return res.status(400).end();
  const { pool } = require('../db');
  const one = async (sql) => (await pool.query(sql, [id, user])).rows[0];
  if (kind === 'notice') { // খোলা পাতায় সাথে সাথে দেখানো
    const row = await one('SELECT id, title, message, type, is_read, created_at FROM notifications WHERE id = $1 AND user_id = $2');
    if (!row) return res.status(404).end();
    const { emitToUser, emitBadgeUpdate } = require('../services/notify');
    emitToUser(user, row);
    await emitBadgeUpdate(user);
  } else if (kind === 'bet') {
    const b = await one('SELECT bet_type, stake, liability FROM bets WHERE id = $1 AND user_id = $2');
    if (!b) return res.status(404).end();
    require('../services/betEffects').sportsBetPlaced({ betId: id, userId: user, risk: b.bet_type === 'lay' ? b.liability : b.stake });
  } else if (kind === 'acca') {
    const a = await one('SELECT stake FROM accumulators WHERE id = $1 AND user_id = $2');
    if (!a) return res.status(404).end();
    require('../services/accumulator').runEffects({ accaId: id, userId: user, stake: Number(a.stake) });
  } else if (kind === 'limited') {
    require('../services/auditLog').logRateLimitExceeded({ ip: null, userId: user, path: id ? `/matches/${id}/bet` : '/accumulator/place', method: 'POST', limiterName: id ? 'match-bet' : 'acca-bet', userAgent: null });
  } else return res.status(400).end();
  return res.status(204).end();
}

function gatewayBans(token = process.env.LIVO_GATEWAY_TOKEN) {
  if (!token) return (req, res, next) => next();
  const expected = digest(token);
  return async (req, res, next) => {
    if ((req.path !== PATH && req.path !== AFTER) || !crypto.timingSafeEqual(digest(req.headers['x-livo-gateway']), expected)) return next();
    try {
      if (req.path === AFTER) return await after(req, res);
      const ips = await require('../services/securityShield').blockedIps();
      return res.type('text/plain').send(ips.join('\n'));
    } catch (e) {
      console.error('gateway bans error:', e.message);
      return res.status(503).end();
    }
  };
}

module.exports = { gatewayBans };
