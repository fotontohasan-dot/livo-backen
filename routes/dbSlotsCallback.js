// routes/dbSlotsCallback.js
// ---------------------------------------------------------------------------
// DB Slots (DB多寳电子) Single Wallet callbacks (platform → bet420). Mounted in app.js at
// /wallet-callback/db-slots BEFORE the generic /wallet-callback router; no session / CSRF.
// Give the platform these three URLs:
//
//   POST /wallet-callback/db-slots/balanceChange
//   POST /wallet-callback/db-slots/queryBalance
//   POST /wallet-callback/db-slots/queryOrderStatus
//
// agent / timestamp / randno / sign come in the query string, the AES-encrypted body as
// text/plain (services/dbGaming/slotsSeamless.js). IP allow-list: middleware/walletIpWhitelist.js.
// Always HTTP 200 with { code, msg[, data] }, AES-encrypted like the request (slots.seal;
// DB_SLOTS_CALLBACK_RESPONSE=plain for plain JSON).
// ---------------------------------------------------------------------------

const express = require('express');
const slots = require('../services/dbGaming/slotsSeamless');
const gameAlerts = require('../services/gameAlerts');
const { providerConfigured } = require('../middleware/providerConfigured');
const { readConfig, isConfigured } = require('../services/dbGaming/config');


const router = express.Router();
router.use(providerConfigured(() => { const c = readConfig('db-slots'); return isConfigured(c) && c.walletMode === 'single'; }));
router.use(express.text({ type: () => true, limit: '1mb' }));

const mask = (s) => (s && s.length > 4 ? `${s.slice(0, 2)}***${s.slice(-2)}` : s);

async function handle(action, req, res) {
  const t0 = Date.now();
  const out = await slots.handle(action, req.query, typeof req.body === 'string' ? req.body : '');
  const { response, params } = out;
  action = out.action || action;
  if (process.env.NODE_ENV !== 'test') {
    const ok = response.code === 1000;
    const line = JSON.stringify({
      svc: 'slots-wallet', action, code: response.code, ms: Date.now() - t0, ip: req.ip,
      user: params.memberId ? mask(String(params.memberId)) : undefined,
      tradeId: params.tradeId || undefined, tradeType: params.tradeType, amount: params.tradeAmount,
      msg: ok ? undefined : response.msg
    });
    if (ok) console.log(line); else console.warn(line);
  }
  if (response.code !== 1000) {
    gameAlerts.callbackResult('db-slots', action, response.code, {
      signCodes: [10003, 10102, 10202], errorCodes: [10004, 10103, 10203], ip: req.ip, message: response.msg
    });
  }
  send(res, response);
}

function send(res, response) {
  const { type, body } = slots.seal(response);
  res.status(200).type(type).send(body);
}

for (const action of ['balanceChange', 'queryBalance', 'queryOrderStatus']) {
  router.post(`/${action}`, (req, res) => handle(action, req, res));
}

// Anything else under /wallet-callback/db-slots (other path or method): log it so a
// mis-registered callback URL shows up in the logs instead of vanishing as a silent 404.
router.use((req, res) => {
  if (process.env.NODE_ENV !== 'test') {
    console.warn(JSON.stringify({
      svc: 'slots-wallet', unmatched: true, method: req.method, path: req.originalUrl.split('?')[0],
      ip: req.ip, contentType: req.get('content-type') || undefined
    }));
  }
  send(res, { code: 1002, msg: 'unknown callback path' });
});

// eslint-disable-next-line no-unused-vars
router.use((err, req, res, next) => { send(res, { code: 1002, msg: '参数解析异常' }); });

module.exports = router;
