// routes/smsCallback.js
// পেমেন্ট ফোনের অ্যাপ থেকে আসা অনুরোধ (android-app/, docs/SMS_DEPOSIT.md)। app.js-এ সাধারণ /wallet-callback রুটের আগে,
// গ্লোবাল body parser, সেশন ও CSRF-এর আগে মাউন্ট।
//
//   POST /wallet-callback/sms/pair        একবারের কোড দিয়ে ফোনের নিজের কী নেওয়া (এটাতে সই নেই)
//   POST /wallet-callback/sms/event       একটা অফিসিয়াল SMS
//   POST /wallet-callback/sms/heartbeat   ফোনের অবস্থা; উত্তরে অ্যাপের সবশেষ ভার্সন
//   POST /wallet-callback/sms/balance     এই ফোনের একটা নাম্বারের এখনকার আসল ব্যালেন্স (সই করা ফোন)
//   POST /wallet-callback/sms/number      এই ফোনের SIM-এ সাইটে থাকা একটা নাম্বার জোড়া (সই করা ফোন)
//   POST /wallet-callback/sms/history     এই ফোনের নাম্বারগুলোর লেনদেন (সই করা ফোন)
//   POST /wallet-callback/sms/app         অ্যাপের নতুন APK নামানো (সই করা ফোন)
//   POST /wallet-callback/sms/app-release নতুন APK দেওয়া (GitHub Actions; অ্যাপের signing key-র সই, appRelease.js)
//
// সই: HMAC-SHA256(কী, "METHOD\nপথ\ntimestamp\nnonce\nsha256(body)")। সময় ±৫ মিনিট, nonce একবার। যেকোনো সন্দেহে 401;
// কারণ শুধু ভেতরের লগে। 200 = পৌঁছেছে, অ্যাপ আর পাঠাবে না।
const express = require('express');
const { createLimiter, ipKeyGenerator } = require('../middleware/rateLimitFactory');
const { logEvent } = require('../services/auditLog');
const devices = require('../services/smsDeposit/devices');
const ledger = require('../services/smsDeposit/ledger');
const match = require('../services/smsDeposit/match');
const config = require('../services/smsDeposit/config');
const alerts = require('../services/smsDeposit/alerts');
const phoneView = require('../services/smsDeposit/phoneView');
const appRelease = require('../services/smsDeposit/appRelease');

const router = express.Router();
const deny = (res, status, code) => res.status(status).json({ success: false, error: code, serverTime: Date.now() });
const byIp = (req) => ipKeyGenerator(req.ip);
const limited = (req, res) => deny(res, 429, 'RATE_LIMITED');
const pairLimiter = createLimiter('sms-pair', { windowMs: 15 * 60 * 1000, max: 10, keyGenerator: byIp, handler: limited });
const deviceLimiter = createLimiter('sms-device', { windowMs: 60 * 1000, max: 240, keyGenerator: byIp, handler: limited });
const changeLimiter = createLimiter('sms-change', { windowMs: 15 * 60 * 1000, max: 30, keyGenerator: byIp, handler: limited });
const releaseLimiter = createLimiter('sms-release', { windowMs: 15 * 60 * 1000, max: 10, keyGenerator: byIp, handler: limited });
const rawBody = express.raw({ type: '*/*', limit: '8kb' });

router.use((req, res, next) => { res.set('Cache-Control', 'no-store'); next(); });

function jsonBody(req) {
  if (!Buffer.isBuffer(req.body)) return null;
  try {
    const v = JSON.parse(req.body.toString('utf8'));
    return v && typeof v === 'object' && !Array.isArray(v) ? v : null;
  } catch (_) { return null; }
}

const fail = (res, where, e) => {
  console.error(`[sms] ${where} error:`, e.message);
  return deny(res, 500, 'INTERNAL_ERROR'); // অ্যাপ পরে আবার পাঠাবে
};

async function signed(req, res, next) {
  try {
    if (!Buffer.isBuffer(req.body) || !req.body.length) return deny(res, 401, 'UNAUTHORIZED');
    const auth = await devices.authenticate(req, req.body);
    if (!auth.device) {
      console.warn(`[sms] প্রত্যাখ্যাত (${auth.reason}) ip=${req.ip}`);
      return deny(res, 401, 'UNAUTHORIZED');
    }
    req.smsDevice = auth.device;
    req.smsBody = jsonBody(req);
    return req.smsBody ? next() : deny(res, 400, 'INVALID_JSON');
  } catch (e) { return fail(res, 'auth', e); }
}

router.post('/pair', pairLimiter, rawBody, async (req, res) => {
  try {
    const body = jsonBody(req);
    if (!body) return deny(res, 400, 'INVALID_JSON');
    const version = /^[\w.+-]{1,20}$/.test(String(body.app_version || '')) ? String(body.app_version) : null;
    const out = await devices.pair(body.code, version);
    if (!out) return deny(res, 401, 'INVALID_CODE');
    await logEvent({ req, actorType: 'system', actorUsername: 'sms-deposit', action: 'SMS_DEVICE_PAIRED', category: 'security', riskLevel: 'high', details: { deviceId: out.id, name: out.name } });
    await alerts.post(`paired:${out.id}`, { security: { icon: '📱', title: 'পেমেন্ট ফোন জোড়া লেগেছে', fields: [['ফোন', out.name]], ip: req.ip } });
    return res.json({ success: true, device_id: out.deviceId, key: out.key, senders: (await config.getConfig()).senders, gate_pin: await config.getGatePinHash(), serverTime: Date.now() });
  } catch (e) { return fail(res, 'pair', e); }
});

router.post('/event', deviceLimiter, rawBody, signed, async (req, res) => {
  try {
    const out = await ledger.ingest(req.smsDevice, req.smsBody);
    if (out.result === 'invalid') return deny(res, 400, 'INVALID_EVENT');
    await ledger.touch(req.smsDevice);
    // SMS জমা হয়ে গেছে; মিলানোয় ভুল হলেও 200, প্রতি মিনিটের কাজ আবার চেষ্টা করে (services/smsDeposit/jobs.js)
    if (out.result !== 'duplicate' && out.result !== 'ignored') {
      await match.afterSms(out.linked, out.recordId).catch((e) => console.error('[sms] match error:', e.message));
    }
    return res.json({ success: true, outcome: out.result === 'duplicate' ? 'duplicate' : 'accepted', serverTime: Date.now() });
  } catch (e) { return fail(res, 'event', e); }
});

router.post('/heartbeat', deviceLimiter, rawBody, signed, async (req, res) => {
  try {
    await ledger.heartbeat(req.smsDevice, req.smsBody);
    return res.json({ success: true, senders: (await config.getConfig()).senders, gate_pin: await config.getGatePinHash(), app: await appRelease.latest(), accounts: await phoneView.accounts(req.smsDevice), serverTime: Date.now() });
  } catch (e) { return fail(res, 'heartbeat', e); }
});

/** ভুল তথ্যে 400 ও ছোট কোড (অ্যাপ সেটার লেখা দেখায়), নইলে 500 */
const phonePage = (where, fn) => async (req, res) => {
  try {
    return res.json({ success: true, ...(await fn(req.smsDevice, req.smsBody)), serverTime: Date.now() });
  } catch (e) { return e instanceof phoneView.PhoneError ? deny(res, 400, e.code) : fail(res, where, e); }
};
router.post('/balance', changeLimiter, rawBody, signed, phonePage('balance', phoneView.setBalance));
router.post('/number', changeLimiter, rawBody, signed, phonePage('number', phoneView.addNumber));
router.post('/history', deviceLimiter, rawBody, signed, phonePage('history', phoneView.history));

router.post('/app', deviceLimiter, rawBody, signed, async (req, res) => {
  try {
    const out = await appRelease.file();
    if (!out) return deny(res, 404, 'NO_RELEASE');
    return res.type('application/vnd.android.package-archive').send(out.apk);
  } catch (e) { return fail(res, 'app', e); }
});

// সই আগে, ফাইল পরে: চাবি ছাড়া কেউ বড় ফাইল পড়াতে পারে না
const releaseSigned = (req, res, next) => {
  req.appRelease = appRelease.verifyHeaders((h) => req.get(h));
  return req.appRelease ? next() : deny(res, 401, 'UNAUTHORIZED');
};
router.post('/app-release', releaseLimiter, releaseSigned, express.raw({ type: '*/*', limit: appRelease.MAX_BYTES }), async (req, res) => {
  try {
    const { app, version } = req.appRelease;
    const result = await appRelease.save(req.appRelease, req.body);
    if (result === 'mismatch') return deny(res, 400, 'INVALID_FILE');
    if (result === 'saved') {
      await logEvent({ req, actorType: 'system', actorUsername: 'sms-deposit', action: 'SMS_APP_RELEASED', category: 'security', riskLevel: 'high', details: { app, version } });
      await alerts.post(`app:${app}:${version}`, { security: { icon: '📲', title: app === 'bet420' ? 'Bet420 অ্যাপের নতুন ভার্সন সাইটে এসেছে' : 'SMS ব্রিজ অ্যাপের নতুন ভার্সন, ফোনগুলো নিজে আপডেট হবে', fields: [['ভার্সন', version]], ip: req.ip } });
    }
    return res.json({ success: true, result, serverTime: Date.now() });
  } catch (e) { return fail(res, 'app-release', e); }
});

// ভুল JSON-এর আকার বা বেশি বড় body: Express-এর নিজের পাতা নয়
router.use((err, req, res, next) => (res.headersSent ? next(err) : deny(res, err.type === 'entity.too.large' ? 413 : 400, 'INVALID_BODY')));

module.exports = router;
