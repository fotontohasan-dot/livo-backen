// routes/scorpioCallback.js
// ---------------------------------------------------------------------------
// Scorpio Play Seamless Wallet callbacks. Mounted in app.js at /wallet-callback/plexaris
// (the URL already given to Scorpio) BEFORE the generic /wallet-callback router and the
// global body parser; no session / CSRF on this path.
//
//   POST /wallet-callback/plexaris     body { command: balance | bet | win | cancel, … }
//
// Raw body is kept for the HMAC check (services/scorpio/signature.js). Scorpio treats any
// HTTP status other than 200 as failure, so every answer is 200 with { statusCode[, balance] } —
// except a request from an IP outside SCORPIO_CALLBACK_IPS (when that list is set): 403.
// ---------------------------------------------------------------------------

const express = require('express');
const { parseIpList, isIpAllowed } = require('../utils/ipList');
const { readConfig, isConfigured } = require('../services/scorpio/config');
const { providerConfigured } = require('../middleware/providerConfigured');
const signature = require('../services/scorpio/signature');
const wallet = require('../services/scorpio/wallet');

const router = express.Router();
router.use(providerConfigured(() => isConfigured()));
router.use(express.raw({ type: () => true, limit: '64kb' }));

const mask = (s) => (s && s.length > 4 ? `${s.slice(0, 3)}***${s.slice(-2)}` : s);

router.post('/', async (req, res) => {
  const t0 = Date.now();
  const c = readConfig();
  if (c.callbackIps.length) {
    const { rules } = parseIpList(c.callbackIps.join(','));
    if (rules.length && !isIpAllowed(req.ip, rules)) {
      console.warn(JSON.stringify({ svc: 'scorpio-wallet', warn: 'ip_not_allowed', ip: req.ip }));
      return res.status(403).json({ statusCode: wallet.E.auth });
    }
  }

  const text = Buffer.isBuffer(req.body) ? req.body.toString('utf8') : '';
  let body = null;
  try { body = JSON.parse(text); } catch (_) { body = null; }
  if (!body || typeof body !== 'object' || Array.isArray(body)) {
    return res.status(200).json({ statusCode: wallet.E.unknown });
  }

  const signatureOk = signature.verify(body, text, req.get('x-request-signature'), c.apiToken);
  const { response, command, message } = await wallet.handle(body, { signatureOk });

  if (process.env.NODE_ENV !== 'test') {
    const ok = response.statusCode === 'OK';
    const line = JSON.stringify({
      svc: 'scorpio-wallet', command, code: response.statusCode, ms: Date.now() - t0, ip: req.ip,
      user: body.playerId ? mask(String(body.playerId)) : undefined, tx: body.transactionId, ref: body.referenceId,
      amount: body.amount, game: body.gameCode, msg: ok ? undefined : message
    });
    if (ok) console.log(line); else console.warn(line);
  }
  return res.status(200).json(response);
});

// eslint-disable-next-line no-unused-vars
router.use((err, req, res, next) => { res.status(200).json({ statusCode: wallet.E.unknown }); });

module.exports = router;
