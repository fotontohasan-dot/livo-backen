// routes/pandaSportsCallback.js
// ---------------------------------------------------------------------------
// Panda Sports Single Wallet callbacks (provider → bet420). Mounted in app.js at
// /wallet-callback/panda-sports BEFORE the generic /wallet-callback router; no
// session / CSRF (server-to-server). Register these three URLs with the provider:
//
//   POST /wallet-callback/panda-sports/transfer   Add/Deduct          (Credit/Debit API URL)
//   POST /wallet-callback/panda-sports/status     Callback Trade      (Credit/Debit Callback URL)
//   POST /wallet-callback/panda-sports/balance    Callback Player Bal (Balance Callback URL)
//
// IP allow-list: middleware/walletIpWhitelist.js (Panda's outbound IPs) runs before this.
// The body is read as raw text so 19-digit transferIds stay exact. Always HTTP 200.
// ---------------------------------------------------------------------------

const express = require('express');
const panda = require('../services/dbGaming/pandaSeamless');
const gameAlerts = require('../services/gameAlerts');
const { providerConfigured } = require('../middleware/providerConfigured');
const { readConfig, isConfigured } = require('../services/dbGaming/config');


const router = express.Router();
router.use(providerConfigured(() => { const c = readConfig('panda-sports'); return isConfigured(c) && c.walletMode === 'single'; }));
router.use(express.text({ type: () => true, limit: '1mb' }));

const mask = (s) => (s && s.length > 4 ? `${s.slice(0, 2)}***${s.slice(-2)}` : s);

async function handle(action, req, res) {
  const t0 = Date.now();
  const { response, params } = await panda.handle(action, req.body, { ip: req.ip });
  if (process.env.NODE_ENV !== 'test') {
    const line = JSON.stringify({
      svc: 'panda-wallet', action, code: response.code, ms: Date.now() - t0, ip: req.ip,
      user: params.userName ? mask(String(params.userName)) : undefined,
      transferId: params.transferId || undefined,
      transferType: params.transferType || undefined,
      bizType: params.bizType || undefined,
      amount: params.amount || undefined,
      status: action === 'status' ? params.status : undefined,
      msg: response.code === panda.CODES.OK ? undefined : response.msg
    });
    if (response.code === panda.CODES.OK) console.log(line); else console.warn(line);
  }
  if (response.code !== panda.CODES.OK) {
    gameAlerts.callbackResult('panda-sports', action, response.code, {
      signCodes: [panda.CODES.SIGN], errorCodes: [panda.CODES.SYSTEM, panda.CODES.NO_MERCHANT], ip: req.ip, message: response.msg
    });
  }
  res.status(200).json(response);
}

for (const action of ['transfer', 'status', 'balance']) {
  router.post(`/${action}`, (req, res) => handle(action, req, res));
}

// The provider may register only the base URL (/wallet-callback/panda-sports) or its own
// path names instead of our three. Then pick the action from the body's fields:
//   transferType → Add/Deduct, transferId + status → Callback Trade, userName → Player Bal.
function inferAction(body) {
  let p;
  try { p = panda.parseForm(body); } catch (_) { return null; }
  if (p.transferType !== undefined && p.transferType !== '') return 'transfer';
  if (p.transferId && p.status !== undefined && p.status !== '') return 'status';
  if (p.userName) return 'balance';
  return null;
}

router.use((req, res, next) => {
  if (req.method !== 'POST') return next();
  const action = inferAction(req.body);
  if (!action) return res.status(200).json({ code: panda.CODES.PARAM, msg: 'parm illegal', data: null });
  return handle(action, req, res);
});

// body too large / unreadable → "parm illegal"
// eslint-disable-next-line no-unused-vars
router.use((err, req, res, next) => {
  res.status(200).json({ code: panda.CODES.PARAM, msg: 'parm illegal', data: null });
});

module.exports = router;
