// routes/dbEsportsCallback.js
// ---------------------------------------------------------------------------
// DB eSports Single Wallet callbacks (provider → bet420). Mounted in app.js at
// /wallet-callback/db-esports BEFORE the generic /wallet-callback router; no
// session / CSRF (server-to-server). Register in the eSports merchant back office:
//
//   POST /wallet-callback/db-esports/transfer   Credit/Debit API URL
//   POST /wallet-callback/db-esports/balance    Balance Callback URL
//
// IP allow-list: middleware/walletIpWhitelist.js (DB eSports outbound IPs) runs first.
// Parameters may come in the query string and/or the body; the body is read as raw
// text so long merOrderIds stay exact. Always HTTP 200.
// ---------------------------------------------------------------------------

const express = require('express');
const esports = require('../services/dbGaming/esportsSeamless');
const gameAlerts = require('../services/gameAlerts');
const { providerConfigured } = require('../middleware/providerConfigured');
const { readConfig, isConfigured } = require('../services/dbGaming/config');


const router = express.Router();
router.use(providerConfigured(() => { const c = readConfig('db-esports'); return isConfigured(c) && c.walletMode === 'single'; }));
router.use(express.text({ type: () => true, limit: '1mb' }));

const mask = (s) => (s && s.length > 4 ? `${s.slice(0, 2)}***${s.slice(-2)}` : s);

async function handle(action, req, res) {
  const t0 = Date.now();
  const { response, params } = await esports.handle(action, req.query, req.body);
  if (process.env.NODE_ENV !== 'test') {
    const ok = response.status === 'true';
    const line = JSON.stringify({
      svc: 'esports-wallet', action, ok, code: response.code, ms: Date.now() - t0, ip: req.ip,
      user: params.username ? mask(String(params.username)) : undefined,
      merOrderId: params.merOrderId || undefined, type: params.type || undefined, amount: params.amount || undefined,
      message: ok ? undefined : response.message,
      // on failure: the parameter NAMES the provider sent (no values), to spot renamed fields
      keys: ok ? undefined : Object.keys(params || {}).sort().join(',')
    });
    if (ok) console.log(line); else console.warn(line);
  }
  if (response.status !== 'true') {
    gameAlerts.callbackResult('db-esports', action, response.code, {
      signCodes: [esports.CODES.SIGN], errorCodes: [esports.CODES.SYSTEM, esports.CODES.MERCHANT], ip: req.ip, message: response.message
    });
  }
  res.status(200).json(response);
}

for (const action of ['transfer', 'balance']) {
  router.post(`/${action}`, (req, res) => handle(action, req, res));
}

// eslint-disable-next-line no-unused-vars
router.use((err, req, res, next) => {
  res.status(200).json({ status: 'false', code: esports.CODES.PARAM, message: 'data error', retry: 0, account_balance: 0 });
});

module.exports = router;
