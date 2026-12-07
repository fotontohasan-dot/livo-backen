// routes/dbLiveCallback.js
// ---------------------------------------------------------------------------
// DB Live Casino single-wallet callbacks (真人单一钱包API文档). Mounted in app.js at
// /wallet-callback/db-live BEFORE the global body parsers, sessions and CSRF
// (server-to-server). The body is read as raw text so 19-digit ids stay exact.
//
// Register one URL per interface in the DB Live merchant back office:
//   POST /wallet-callback/db-live/getBalance        §4.1
//   POST /wallet-callback/db-live/getBatchBalance   §4.2
//   POST /wallet-callback/db-live/betConfirm        §4.3
//   POST /wallet-callback/db-live/betCancel         §4.4
//   POST /wallet-callback/db-live/gamePayout        §4.5
//   POST /wallet-callback/db-live/activityPayout    §4.6
//   POST /wallet-callback/db-live/playerbetting     §4.7
//   POST /wallet-callback/db-live/activityRebate    §4.8
// POST /wallet-callback/db-live (no suffix) works too: the interface is recognised
// from the fields it carries.
//
// Optional IP allow-list: DB_LIVE_CALLBACK_IPS=1.2.3.4,5.6.7.8
// Always HTTP 200 with { code, message[, data, signature] }.
// ---------------------------------------------------------------------------

const express = require('express');
const seamless = require('../services/dbLiveSeamless');
const gameAlerts = require('../services/gameAlerts');
const api = require('../services/liveCasinoService');
const { getClientIp } = require('../services/ipRules');

const router = express.Router();
router.use(express.text({ type: () => true, limit: '1mb' }));

function allowedIps() {
  return String(process.env.DB_LIVE_CALLBACK_IPS || '').split(',').map((s) => s.trim()).filter(Boolean);
}

async function handle(req, res) {
  const t0 = Date.now();
  const ips = allowedIps();
  const ip = getClientIp(req);
  let out;
  let action = req.params.action || null;
  let params = null;
  if (!api.isConfigured()) out = { code: seamless.CODES.NOT_CONFIGURED, message: 'merchant not configured' };
  else if (ips.length && !ips.includes(ip)) out = { code: seamless.CODES.IP, message: 'access denied' };
  else {
    const body = typeof req.body === 'string' ? req.body : JSON.stringify(req.body || {});
    const r = await seamless.handle(body, req.params.action);
    out = r.response;
    action = r.action || action;
    params = r.params;
  }

  if (process.env.NODE_ENV !== 'test') {
    const p = params && !Array.isArray(params) ? params : {};
    const line = JSON.stringify({
      svc: 'db-live-callback', action, code: out.code, ms: Date.now() - t0, ip,
      loginName: p.loginName ? api.mask(String(p.loginName)) : undefined,
      transferNo: p.transferNo !== undefined ? String(p.transferNo) : undefined,
      message: out.code === 200 ? undefined : out.message
    });
    if (out.code === 200) console.log(line); else console.warn(line);
  }
  if (out.code !== 200) {
    const C = seamless.CODES;
    gameAlerts.callbackResult('db-live', action, out.code, {
      signCodes: [C.SIGNATURE], errorCodes: [C.SYSTEM, C.MERCHANT, C.NOT_CONFIGURED, C.IP], ip, message: out.message
    });
  }
  res.status(200).json(out);
}

router.post('/', handle);
router.post('/:action', handle);

// body too large / unreadable → provider-style parameter error
// eslint-disable-next-line no-unused-vars
router.use((err, req, res, next) => {
  res.status(200).json({ code: seamless.CODES.PARAM, message: 'request body could not be read' });
});

module.exports = router;
