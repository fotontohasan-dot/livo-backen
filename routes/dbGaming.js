// routes/dbGaming.js — mounted at /api/db-gaming (app.js)
// ---------------------------------------------------------------------------
// Player endpoints for Panda Sports, DB eSports and DB Slots (transfer wallet):
//
//   GET  /providers                 which DB Gaming providers are switched on
//   GET  /balance                   per-provider balance + pending transfers
//   POST /:provider/launch          { gameId?, depositAmount? } → { url }
//   POST /sweep                     bring every provider balance back to the main wallet
//   POST /:provider/sweep           same, one provider
//   GET  /transfers                 last transfers of the player
//
// Lobby cards launch through the normal /games/launch/<provider>/<gameId> route
// (services/casinoProviders/dbGamingAdapter.js); /launch here is for custom buttons.
// ---------------------------------------------------------------------------

const express = require('express');
const { pool } = require('../db');
const { isAuth } = require('../middleware/auth');
const { createLimiter, ipKeyGenerator } = require('../middleware/rateLimitFactory');
const { getClientIp } = require('../services/ipRules');
const dbGaming = require('../services/dbGaming');
const defs = require('../services/dbGaming/definitions');
const wallet = require('../services/dbGaming/wallet');

const router = express.Router();

const moneyLimiter = createLimiter('db_gaming_money', {
  windowMs: 60 * 1000,
  max: Number(process.env.DB_GAMING_MONEY_RATE_PER_MIN) || 12,
  keyGenerator: (req) => (req.session && req.session.user ? `u_${req.session.user.id}` : ipKeyGenerator(req.ip)),
  handler: (req, res) => res.status(429).json({ success: false, code: 'RATE_LIMITED', error: 'Too many requests. Please slow down.' })
});

const wrap = (fn) => (req, res) => Promise.resolve(fn(req, res)).catch((err) => sendError(res, err));

function sendError(res, err) {
  if (err instanceof dbGaming.DbgUserError) return res.status(err.status).json({ success: false, code: err.code, error: err.message });
  if (err instanceof dbGaming.DbgApiError) {
    console.error(`[db-gaming] ${err.message}`);
    require('../services/gameAlerts').alert(['login', 'register', 'launch'].includes(err.op) ? 'launch_failed' : 'api_error',
      err.provider, { op: err.op, error: `${err.code} ${err.providerMessage || ''}`.trim() });
    return res.status(502).json({ success: false, code: 'PROVIDER_ERROR', error: 'The game provider is not answering right now. Please try again shortly.' });
  }
  console.error('[db-gaming] route error:', err && err.message);
  return res.status(500).json({ success: false, code: 'SERVER_ERROR', error: 'Something went wrong. Please try again.' });
}

function idemKey(req) {
  const k = req.get('Idempotency-Key') || (req.body && req.body.idempotencyKey);
  if (!k) return null;
  const s = String(k).trim();
  if (!/^[A-Za-z0-9_\-:.]{8,100}$/.test(s)) throw new dbGaming.DbgUserError('Invalid Idempotency-Key.', 400, 'BAD_IDEMPOTENCY_KEY');
  return s;
}

function providerParam(req) {
  const p = String(req.params.provider || '');
  if (!defs.get(p)) throw new dbGaming.DbgUserError('Unknown game provider.', 404, 'UNKNOWN_PROVIDER');
  return p;
}

const transferStatus = (t) => (!t ? 200 : (['unknown', 'pending', 'manual_review'].includes(t.status) ? 202 : 200));

router.get('/providers', (req, res) => {
  const on = new Set(dbGaming.configuredProviders());
  res.json({
    success: true,
    providers: defs.IDS.map((id) => ({ id, label: defs.get(id).label, category: defs.get(id).category, enabled: on.has(id) }))
  });
});

const { arrivalLimiter, answerArrival } = require('../middleware/gameArrival');

router.use(isAuth);

router.get('/balance', wrap(async (req, res) => {
  res.json({ success: true, ...(await dbGaming.balances(req.session.user)) });
}));

router.post('/sweep', moneyLimiter, wrap(async (req, res) => {
  res.json({ success: true, ...(await dbGaming.sweepAll(req.session.user)) });
}));

router.get('/transfers', wrap(async (req, res) => {
  const limit = Math.min(Number(req.query.limit) || 20, 100);
  const r = await pool.query('SELECT provider, id, transfer_no, direction, amount, status, provider_code, created_at, resolved_at FROM dbg_transfers WHERE user_id = $1 ORDER BY created_at DESC LIMIT $2', [req.session.user.id, limit]);
  res.json({ success: true, transfers: r.rows.map(wallet.publicTransfer) });
}));

router.post('/:provider/launch', moneyLimiter, wrap(async (req, res) => {
  const provider = providerParam(req);
  const b = req.body || {};
  const out = await dbGaming.launchGame(provider, req.session.user, {
    gameId: b.gameId ? String(b.gameId).slice(0, 100) : undefined,
    depositAmount: b.depositAmount,
    idempotencyKey: idemKey(req),
    isMobile: /Mobi|Android|iPhone|iPad/i.test(req.get('User-Agent') || ''),
    userAgent: String(req.get('User-Agent') || '').slice(0, 300),
    ip: getClientIp(req),
    lang: req.session.lang || undefined
  });
  res.json({ success: true, url: out.url, transfer: out.transfer, launchMode: out.launchMode });
}));

// The player is back on our site (public/js/db-gaming-return.js); see services/gameBalanceReturn.js
router.post('/arrived', arrivalLimiter, wrap(async (req, res) => {
  const wanted = req.body && req.body.provider;
  const providers = wanted ? [providerParam({ params: { provider: wanted } })] : dbGaming.configuredProviders();
  const results = await Promise.all(providers.map(async (provider) => ({ provider, ...(await answerArrival(req.session.user.id, provider)) })));
  res.json({ success: true, results });
}));

router.post('/:provider/sweep', moneyLimiter, wrap(async (req, res) => {
  const out = await dbGaming.sweep(providerParam(req), req.session.user);
  res.status(transferStatus(out.transfer)).json({ success: true, ...out });
}));

module.exports = router;
module.exports.sendError = sendError;
