// routes/scorpioAdmin.js — mounted at /api/admin/scorpio behind isAdminOrNotFound (app.js)
//
//   GET  /health     config problems, operator info (balance, GGR rate, payment method,
//                    callback URL and allowed IPs as Scorpio sees them), studio list,
//                    our callback URL, last callbacks
//   POST /sync       pull the game list now (same as the scheduled catalogue sync)
const express = require('express');
const { pool } = require('../db');
const config = require('../services/scorpio/config');
const api = require('../services/scorpio/api');

const router = express.Router();
const wrap = (fn) => (req, res) => Promise.resolve(fn(req, res)).catch((err) =>
  res.status(200).json({ success: false, error: err.providerMessage || err.message }));

function callbackUrl() {
  let base = '';
  try { base = String(require('../utils/publicUrl').getBaseUrl()).replace(/\/+$/, ''); } catch (_) { /* default below */ }
  return `${base || 'https://bet420.net'}/wallet-callback/plexaris`;
}

router.get('/health', wrap(async (req, res) => {
  const c = config.readConfig();
  const problems = config.configProblems(c);
  const out = {
    success: problems.length === 0,
    configured: problems.length === 0,
    problems,
    apiUrl: c.apiUrl || null,
    currency: c.currency,
    ourCallbackUrl: callbackUrl()
  };
  if (problems.length) return res.json(out);

  const settle = (p) => p.then((v) => ({ ok: true, value: v }), (e) => ({ ok: false, error: e.providerMessage || e.message }));
  const [info, providers] = await Promise.all([settle(api.operatorInfo({ c })), settle(api.providerList({ c }))]);
  if (info.ok && info.value) {
    const v = info.value;
    out.operator = {
      id: v.id, name: v.name, level: v.level, rtp: v.rtp, ggrRate: v.ggrRate, paymentMethod: v.paymentMethod,
      balance: v.balance, callbackURL: v.callbackURL, allowedIPs: v.allowedIPs,
      callbackMatches: String(v.callbackURL || '').replace(/\/+$/, '') === out.ourCallbackUrl
    };
  } else out.operatorError = info.error;
  if (providers.ok) {
    out.providers = providers.value.map((p) => ({ id: p.providerId, name: p.providerName, active: Number(p.status) === 1 }));
  } else out.providersError = providers.error;
  out.success = info.ok && providers.ok;

  const last = await pool.query(
    `SELECT type, status, amount, created_at FROM provider_transactions WHERE provider = 'scorpio' ORDER BY id DESC LIMIT 10`
  ).catch(() => ({ rows: [] }));
  out.lastTransactions = last.rows;
  res.json(out);
}));

router.post('/sync', wrap(async (req, res) => {
  const { syncProvider } = require('../services/casinoGameSync');
  const adapter = require('../services/casinoProviders').get('scorpio');
  if (!adapter) return res.json({ success: false, error: 'Scorpio is not enabled' });
  const result = await syncProvider(adapter);
  res.json({ success: true, result });
}));

// GET /popular — the popular list as matched in our catalogue, with each game's last launch result
router.get('/popular', wrap(async (req, res) => {
  const list = await require('../services/gameLaunchStatus').popularGames();
  res.json({
    success: true,
    total: list.length,
    open: list.filter((g) => g.ok === true).length,
    failed: list.filter((g) => g.ok === false).length,
    unchecked: list.filter((g) => g.ok === null || g.ok === undefined).length,
    games: list.map((g) => ({ name: g.name, studio: g.studio, ok: g.ok, error: g.error || undefined, checkedAt: g.checked_at }))
  });
}));

module.exports = router;
