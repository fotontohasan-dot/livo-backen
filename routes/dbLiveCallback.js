// routes/dbLiveCallback.js
// ---------------------------------------------------------------------------
// DB Live Casino single-wallet callbacks (真人单一钱包API文档). Mounted in app.js at
// /wallet-callback/db-live BEFORE the global body parsers, sessions and CSRF
// (server-to-server). The body is read as raw UTF-8 text (any Content-Encoding/charset header) so
// 19-digit ids stay exact.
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
const { providerConfigured } = require('../middleware/providerConfigured');

const zlib = require('zlib');

const router = express.Router();

// বডি নিজে পড়া হয় (express.text নয়): DB-র সার্ভার এমন হেডার পাঠাতে পারে যা body-parser নাকচ করে
// (যেমন জাভা ক্লায়েন্টের `Content-Encoding: UTF-8`, বা অচেনা charset) — তখন বডি না পড়েই 90000
// "request body could not be read" যেত, আর DB বাজি নিত না। এখন: gzip/deflate/br হলে খোলা হয়,
// অন্য যেকোনো Content-Encoding/charset উপেক্ষা করে বাইট সরাসরি UTF-8 হিসেবে পড়া হয় (DB-র JSON UTF-8)।
const BODY_LIMIT = 1024 * 1024;
function readBody(req) {
  return new Promise((resolve, reject) => {
    const chunks = []; let size = 0; let done = false;
    const fail = (err) => { if (!done) { done = true; reject(err); } };
    req.on('data', (c) => {
      size += c.length;
      if (size > BODY_LIMIT) { fail(Object.assign(new Error('body too large'), { type: 'entity.too.large' })); req.resume(); return; }
      chunks.push(c);
    });
    req.on('end', () => { if (!done) { done = true; resolve(Buffer.concat(chunks)); } });
    req.on('error', fail);
    req.on('aborted', () => fail(Object.assign(new Error('request aborted'), { type: 'request.aborted' })));
  });
}
function decode(buf, encoding) {
  const enc = String(encoding || '').trim().toLowerCase();
  try {
    if (enc === 'gzip' || enc === 'x-gzip') return zlib.gunzipSync(buf, { maxOutputLength: BODY_LIMIT });
    if (enc === 'deflate') { try { return zlib.inflateSync(buf, { maxOutputLength: BODY_LIMIT }); } catch (_) { return zlib.inflateRawSync(buf, { maxOutputLength: BODY_LIMIT }); } }
    if (enc === 'br') return zlib.brotliDecompressSync(buf, { maxOutputLength: BODY_LIMIT });
  } catch (_) { /* হেডার ভুল হলেও বডি হয়তো খোলা — নিচে যেমন আছে তেমন */ }
  return buf;
}
router.use(providerConfigured(() => api.isConfigured()));
router.use((req, res, next) => {
  if (req.method !== 'POST') return next();
  readBody(req).then((buf) => {
    req.body = decode(buf, req.headers['content-encoding']).toString('utf8').replace(/^\uFEFF/, '');
    next();
  }, (err) => {
    err.bodyMeta = { contentType: req.headers['content-type'], contentEncoding: req.headers['content-encoding'], length: req.headers['content-length'] };
    next(err);
  });
});

function allowedIps() {
  return String(process.env.DB_LIVE_CALLBACK_IPS || '').split(',').map((s) => s.trim()).filter(Boolean);
}

async function handle(req, res) {
  const t0 = Date.now();
  const ips = allowedIps();
  const ip = req.ip;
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
  // আগে এখানে কিছুই লগ হতো না — তাই Render লগে db-live-callback খুঁজে কিছু পাওয়া যেত না
  console.warn(JSON.stringify({
    svc: 'db-live-callback', action: req.params && req.params.action, code: seamless.CODES.PARAM, ip: req.ip,
    message: 'request body could not be read', error: err && (err.type || err.message), ...(err && err.bodyMeta)
  }));
  res.status(200).json({ code: seamless.CODES.PARAM, message: 'request body could not be read' });
});

module.exports = router;
