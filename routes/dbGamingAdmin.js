// routes/dbGamingAdmin.js — mounted at /api/admin/db-gaming behind isAdminOrNotFound (app.js)
//
//   GET  /status                         every provider: configured? problems, warnings
//   GET  /:provider/health               config, signature self-test, masked sample request,
//                                        signed test call, server egress IP (for whitelisting),
//                                        unresolved transfers, bet-sync cursor
//   GET  /transfers?status=unknown       transfers that need attention
//   POST /transfers/:id/check            re-run the transfer query now
//   POST /transfers/:id/resolve          { outcome: 'success' | 'failed' }  manual decision
const express = require('express');
const { pool } = require('../db');
const dbGaming = require('../services/dbGaming');
const defs = require('../services/dbGaming/definitions');
const { readConfig, configProblems, configWarnings } = require('../services/dbGaming/config');
const wallet = require('../services/dbGaming/wallet');
const { sendError } = require('./dbGaming');

const router = express.Router();
const wrap = (fn) => (req, res) => Promise.resolve(fn(req, res)).catch((err) => sendError(res, err));

router.get('/status', (req, res) => {
  res.json({
    success: true,
    providers: defs.IDS.map((id) => {
      const cfg = readConfig(id);
      const problems = configProblems(cfg);
      return { id, label: cfg.label, configured: problems.length === 0, problems, warnings: configWarnings(cfg) };
    })
  });
});

// প্রোভাইডার কোন IP দেখে — সরাসরি (Render) আর প্রক্সি দিয়ে (PROVIDER_PROXY_URL)। whitelist যাচাইয়ের জন্য।
router.get('/egress-ip', wrap(async (req, res) => {
  const providerProxy = require('../utils/providerProxy');
  const settle = (p) => p.then((ip) => ({ ip }), (e) => ({ error: String(e && e.message || e).slice(0, 200) }));
  const [direct, viaProxy] = await Promise.all([
    settle(providerProxy.egressIp({ viaProxy: false })),
    process.env.PROVIDER_PROXY_URL ? settle(providerProxy.egressIp({ viaProxy: true })) : Promise.resolve(null)
  ]);
  res.json({
    success: true,
    proxy: process.env.PROVIDER_PROXY_URL ? providerProxy.masked() : null,
    scope: process.env.PROVIDER_PROXY_URL ? (process.env.PROVIDER_PROXY_SCOPE || providerProxy.DEFAULT_SCOPE) : null,
    direct, viaProxy
  });
}));

router.get('/transfers', wrap(async (req, res) => {
  const status = String(req.query.status || 'unknown,manual_review,pending').split(',').map((s) => s.trim()).filter(Boolean);
  const r = await pool.query(
    'SELECT * FROM dbg_transfers WHERE status = ANY($1) ORDER BY created_at DESC LIMIT 200', [status]
  );
  res.json({ success: true, transfers: r.rows.map((t) => ({ id: t.id, userId: t.user_id, ...wallet.publicTransfer(t), providerCode: t.provider_code, providerMessage: t.provider_message, checks: t.check_attempts })) });
}));

router.post('/transfers/:id/check', wrap(async (req, res) => {
  const t = await wallet.resolveTransfer(Number(req.params.id), { by: 'admin_check' });
  if (!t) return res.status(404).json({ success: false, error: 'Transfer not found' });
  res.json({ success: true, transfer: wallet.publicTransfer(t) });
}));

router.post('/transfers/:id/resolve', wrap(async (req, res) => {
  const adminId = req.session && req.session.user ? req.session.user.id : 'unknown';
  const t = await wallet.adminResolve(Number(req.params.id), String((req.body || {}).outcome || ''), adminId);
  if (!t) return res.status(409).json({ success: false, error: 'Transfer is already resolved' });
  try {
    const { logAdminAction } = require('../services/auditLog');
    Promise.resolve(logAdminAction(adminId, req.session.user && req.session.user.username, 'dbg_transfer_resolve',
      { transferId: t.id, provider: t.provider, transferNo: t.transfer_no, status: t.status })).catch(() => {});
  } catch (_) { /* audit is best-effort */ }
  res.json({ success: true, transfer: wallet.publicTransfer(t) });
}));

router.get('/:provider/health', wrap(async (req, res) => {
  const report = await dbGaming.health(String(req.params.provider));
  res.status(report.ok ? 200 : 503).json({ success: report.ok, ...report });
}));

module.exports = router;
