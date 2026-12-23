// services/liveCasinoService.js
// ---------------------------------------------------------------------------
// Live Client Dock API — low level client (Transfer Wallet model).
//
//   • AES-ECB/PKCS5 + Base64 `params`, uppercase MD5(sourceJson + md5Key) `signature`
//   • outer body is ALWAYS exactly { merchantCode, params, signature }
//   • all 16 basic (/api/merchant/…) + 6 data (/data/merchant/…) interfaces
//   • exponential backoff retry ONLY for rate-limit codes (40443–40447, 94444,
//     HTTP 429) — those requests were rejected before execution, so a retry
//     with the same transferNo can never double-move money
//   • concurrency throttle (LIVE_API_MAX_CONCURRENCY) to stay under 94444
//   • every non-200 code is raised as LiveApiError (utils/liveErrorHandler.js)
//
// This module never touches our database. Money orchestration (debit main
// wallet → deposit → verify) lives in services/liveCasinoWallet.js.
//
// Parameter names per interface are kept in ONE place (ENDPOINTS below). If the
// provider's PDF for your merchant uses a different field name, change it there.
// ---------------------------------------------------------------------------

const crypto = require('crypto');
const { integrationFetch } = require('../utils/integrationHttp');
const { CircuitOpenError } = require('./circuitBreaker');
const { LiveApiError, isSuccess, isRateLimited } = require('../utils/liveErrorHandler');

// ==================== config ====================

function stripRoot(url) {
  // Accept "https://host", "https://host/", "https://host/api/merchant/" (legacy doc value)
  return String(url || '').trim().replace(/\/+$/, '').replace(/\/api(\/data)?(\/merchant)?$/i, '');
}

// DB_LIVE_* is the primary naming; the older LIVE_* names still work as fallbacks.
const first = (env, ...keys) => {
  for (const k of keys) {
    const v = env[k];
    if (v !== undefined && String(v).trim() !== '') return String(v).trim();
  }
  return '';
};

// 9JENAA-style codes are the Line Provider PARENT account. The API only accepts the
// activated Standard Sub-Merchant code; list known parent codes so we fail loudly.
const PARENT_CODES = ['9JENAA'];

function readConfig(env = process.env) {
  const apiRoot = stripRoot(first(env, 'DB_LIVE_API_URL', 'LIVE_API_ROOT') || 'https://api.obothapi.com');
  const currency = first(env, 'DB_LIVE_CURRENCY', 'LIVE_CURRENCY').toUpperCase() || undefined;
  const rateRaw = first(env, 'DB_LIVE_RATE');
  const mode = first(env, 'DB_LIVE_WALLET_MODE').toLowerCase();
  return {
    apiRoot,
    dataApiRoot: stripRoot(first(env, 'DB_LIVE_DATA_URL', 'LIVE_DATA_API_ROOT') || 'https://api-data.obothapi.com'),
    merchantCode: first(env, 'DB_LIVE_MERCHANT_CODE', 'LIVE_MERCHANT_CODE'),
    parentCodes: PARENT_CODES.concat(first(env, 'DB_LIVE_PARENT_CODE') ? [first(env, 'DB_LIVE_PARENT_CODE')] : []),
    aesKey: first(env, 'DB_LIVE_SECRET_KEY', 'LIVE_AES_KEY'),
    aesMode: (first(env, 'DB_LIVE_AES_MODE') || 'ecb').toLowerCase() === 'cbc' ? 'cbc' : 'ecb',
    aesIv: first(env, 'DB_LIVE_AES_IV'),
    md5Key: first(env, 'DB_LIVE_MD5_KEY', 'LIVE_MD5_KEY'),
    // Single Wallet callback-এর আলাদা MD5 key (ব্যাকঅফিস → Merchant Information → Edit Information)।
    // না দিলে API-র DB_LIVE_MD5_KEY-ই (আগের আচরণ)।
    swMd5Key: first(env, 'DB_LIVE_SW_MD5_KEY') || first(env, 'DB_LIVE_MD5_KEY', 'LIVE_MD5_KEY'),
    prefix: first(env, 'DB_LIVE_PREFIX', 'LIVE_MERCHANT_PREFIX'),
    oddType: first(env, 'DB_LIVE_ODD_TYPE', 'LIVE_DEFAULT_ODD_TYPE'),
    lang: Number(first(env, 'DB_LIVE_LANG', 'LIVE_DEFAULT_LANG') || 1),
    currency,
    // provider currency units per 1 BDT (e.g. LGC). 1 when the sub-merchant runs in BDT.
    rate: rateRaw ? Number(rateRaw) : (!currency || currency === 'BDT' ? 1 : NaN),
    walletMode: mode === 'single' ? 'single' : 'transfer',
    backUrl: first(env, 'DB_LIVE_RETURN_URL', 'LIVE_BACK_URL') || undefined,
    timeoutMs: Number(first(env, 'DB_LIVE_TIMEOUT_MS', 'LIVE_API_TIMEOUT_MS')) || 30000,   // provider doc: 30 s
    dataTimeoutMs: Number(first(env, 'DB_LIVE_DATA_TIMEOUT_MS', 'LIVE_DATA_TIMEOUT_MS')) || 30000,
    maxRetries: Number.isFinite(Number(env.LIVE_RATE_LIMIT_MAX_RETRIES)) && env.LIVE_RATE_LIMIT_MAX_RETRIES !== '' && env.LIVE_RATE_LIMIT_MAX_RETRIES !== undefined ? Number(env.LIVE_RATE_LIMIT_MAX_RETRIES) : 4,
    // network/timeout retries for READ-ONLY calls (never for deposit/withdraw/fastGame)
    readRetries: Number.isFinite(Number(env.DB_LIVE_READ_RETRIES)) && env.DB_LIVE_READ_RETRIES ? Number(env.DB_LIVE_READ_RETRIES) : 2,
    retryBaseMs: Number(env.LIVE_RATE_LIMIT_BASE_MS) || 500,
    maxConcurrency: Number(env.LIVE_API_MAX_CONCURRENCY) || 8,
    // Data interfaces validate header values against the encrypted params (90002 / 90007)
    sendDataHeaders: String(env.LIVE_DATA_SEND_HEADERS || 'true') !== 'false',
    // Provider-side timezone for "yyyy-MM-dd HH:mm:ss" strings (usually GMT+8)
    providerTz: (env.LIVE_API_TZ || '+08:00').trim(),
    logCalls: String(env.DB_LIVE_LOG_CALLS || 'true') !== 'false',
    // §4.1/4.2/4.9: v2 = no oddType (default limit set in the merchant back office) — recommended by DB Live
    apiVersion: (first(env, 'DB_LIVE_API_VERSION', 'LIVE_API_VERSION') || 'v2').toLowerCase() === 'v1' ? 'v1' : 'v2',
    // §4.9 playerLanguageV2: zh | tw | en | vi | th … (`lang` itself is fixed to 1 by the spec)
    playerLanguage: first(env, 'DB_LIVE_PLAYER_LANGUAGE') || 'en',
    // docs.1roho.com §1 lists the data interfaces as /data/merchant/… on the data host.
    // Override only if DB Live tells you otherwise (e.g. /api/data/merchant).
    dataPathPrefix: (first(env, 'DB_LIVE_DATA_PATH_PREFIX') || '/data/merchant').replace(/\/+$/, '')
  };
}

let CONFIG = readConfig();
function reloadConfig(env) { CONFIG = readConfig(env); return CONFIG; }
function getConfig() { return CONFIG; }

/** Problems that make every call fail. Empty array = ready. */
function configProblems(cfg = CONFIG) {
  const p = [];
  if (!cfg.apiRoot) p.push('DB_LIVE_API_URL missing');
  if (!cfg.merchantCode) p.push('DB_LIVE_MERCHANT_CODE missing');
  else if (cfg.parentCodes.map((c) => c.toUpperCase()).includes(cfg.merchantCode.toUpperCase())) {
    p.push(`DB_LIVE_MERCHANT_CODE is the Line Provider parent code (${cfg.merchantCode}); use the activated Standard Sub-Merchant code`);
  }
  if (![16, 24, 32].includes(Buffer.byteLength(cfg.aesKey || '', 'utf8'))) p.push('DB_LIVE_SECRET_KEY must be 16, 24 or 32 characters');
  if (cfg.aesMode === 'cbc' && Buffer.byteLength(cfg.aesIv || '', 'utf8') !== 16) p.push('DB_LIVE_AES_IV must be 16 characters when DB_LIVE_AES_MODE=cbc');
  if (!cfg.md5Key) p.push('DB_LIVE_MD5_KEY missing');
  if (!(cfg.rate > 0)) p.push(`DB_LIVE_RATE required when DB_LIVE_CURRENCY=${cfg.currency} (provider units per 1 BDT)`);
  return p;
}

function isConfigured(cfg = CONFIG) {
  return configProblems(cfg).length === 0;
}

// ==================== currency (BDT ↔ provider units) ====================

const r2 = (n) => Math.round(Number(n) * 100) / 100;
/** our BDT amount → provider amount */
function toProvider(bdt, cfg = CONFIG) { return cfg.rate === 1 ? r2(bdt) : r2(Number(bdt) * cfg.rate); }
/** provider amount → BDT (floored so we never credit more than the provider moved) */
function fromProvider(amount, cfg = CONFIG) {
  if (cfg.rate === 1) return r2(amount);
  return Math.floor((Number(amount) / cfg.rate) * 100 + 1e-9) / 100;
}

// ==================== crypto ====================

function cipherName(k, mode) { return `aes-${k.length * 8}-${mode === 'cbc' ? 'cbc' : 'ecb'}`; }
function cipherIv(cfg) { return cfg && cfg.aesMode === 'cbc' ? Buffer.from(cfg.aesIv, 'utf8') : null; }

/** AES-{128|192|256}-{ECB|CBC}, PKCS5/PKCS7 padding, Base64 output. Key length picks the variant. */
function aesEncrypt(plain, key = CONFIG.aesKey, cfg = CONFIG) {
  const k = Buffer.from(key, 'utf8');
  if (![16, 24, 32].includes(k.length)) throw new LiveApiError('CONFIG', { providerMessage: 'DB_LIVE_SECRET_KEY must be 16, 24 or 32 bytes' });
  const cipher = crypto.createCipheriv(cipherName(k, cfg.aesMode), k, cipherIv(cfg));
  cipher.setAutoPadding(true); // PKCS7 == PKCS5 for 16-byte blocks
  return Buffer.concat([cipher.update(String(plain), 'utf8'), cipher.final()]).toString('base64');
}

function aesDecrypt(b64, key = CONFIG.aesKey, cfg = CONFIG) {
  const k = Buffer.from(key, 'utf8');
  const decipher = crypto.createDecipheriv(cipherName(k, cfg.aesMode), k, cipherIv(cfg));
  decipher.setAutoPadding(true);
  return Buffer.concat([decipher.update(Buffer.from(String(b64), 'base64')), decipher.final()]).toString('utf8');
}

/** 32-char UPPERCASE MD5 of (raw JSON string + md5Key) */
function md5Sign(sourceJson, md5Key = CONFIG.md5Key) {
  return crypto.createHash('md5').update(String(sourceJson) + md5Key, 'utf8').digest('hex').toUpperCase();
}

/** constant-time compare of two signatures (case-insensitive hex) */
function signatureMatches(expected, given) {
  const a = Buffer.from(String(expected || '').toUpperCase());
  const b = Buffer.from(String(given || '').toUpperCase());
  return a.length === b.length && a.length > 0 && crypto.timingSafeEqual(a, b);
}

/**
 * Build the mandatory outer payload. The SAME string is encrypted and signed —
 * never re-serialise between the two steps (key order would change the MD5).
 */
function buildRequestBody(params, cfg = CONFIG) {
  const sourceJson = JSON.stringify(params);
  return {
    sourceJson,
    body: {
      merchantCode: cfg.merchantCode,
      params: aesEncrypt(sourceJson, cfg.aesKey, cfg),
      signature: md5Sign(sourceJson, cfg.md5Key)
    }
  };
}

const timestamp = () => Date.now(); // 13-digit ms

// ==================== time helpers for data interfaces ====================

const pad = (n, w = 2) => String(n).padStart(w, '0');

function tzOffsetMinutes(tz) {
  const m = /^([+-])(\d{2}):?(\d{2})$/.exec(tz || '+08:00');
  if (!m) return 480;
  return (m[1] === '-' ? -1 : 1) * (Number(m[2]) * 60 + Number(m[3]));
}

/** Date → "yyyy-MM-dd HH:mm:ss" in provider timezone */
function formatProviderDateTime(date, tz = CONFIG.providerTz) {
  const d = new Date(new Date(date).getTime() + tzOffsetMinutes(tz) * 60000);
  return `${d.getUTCFullYear()}-${pad(d.getUTCMonth() + 1)}-${pad(d.getUTCDate())} ${pad(d.getUTCHours())}:${pad(d.getUTCMinutes())}:${pad(d.getUTCSeconds())}`;
}

/** Date → "yyyyMMdd" in provider timezone */
function formatProviderDate(date, tz = CONFIG.providerTz) {
  const d = new Date(new Date(date).getTime() + tzOffsetMinutes(tz) * 60000);
  return `${d.getUTCFullYear()}${pad(d.getUTCMonth() + 1)}${pad(d.getUTCDate())}`;
}

/** Provider "yyyy-MM-dd HH:mm:ss" (or ms number / ISO) → Date */
function parseProviderDateTime(v, tz = CONFIG.providerTz) {
  if (v === null || v === undefined || v === '') return null;
  if (typeof v === 'number' || /^\d{1,13}$/.test(String(v))) {
    const n = Number(v);
    if (!n) return null; // §6.1 netAt/recalcuAt are 0 when not set
    return new Date(n < 1e12 ? n * 1000 : n);
  }
  const m = /^(\d{4})-(\d{2})-(\d{2})[ T](\d{2}):(\d{2}):(\d{2})/.exec(String(v));
  if (m && !/[zZ]|[+-]\d{2}:?\d{2}$/.test(String(v))) {
    const utc = Date.UTC(+m[1], +m[2] - 1, +m[3], +m[4], +m[5], +m[6]);
    return new Date(utc - tzOffsetMinutes(tz) * 60000);
  }
  const d = new Date(v);
  return Number.isNaN(d.getTime()) ? null : d;
}

// ==================== throttle ====================

let active = 0;
const waiters = [];
async function acquireSlot() {
  if (active < CONFIG.maxConcurrency) { active += 1; return; }
  await new Promise((resolve) => waiters.push(resolve));
  active += 1;
}
function releaseSlot() {
  active -= 1;
  const next = waiters.shift();
  if (next) next();
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// ==================== endpoint directory ====================
// money: true → wallet-grade call: no circuit breaker (a fast-fail could hide
//               an executed transfer), and timeouts are reported as uncertain.
// data:  true → /data/merchant/… on DB_LIVE_DATA_URL (prefix: DB_LIVE_DATA_PATH_PREFIX)
// Verified against docs.1roho.com "真人API文档" (§1.1 list, §4, §5).
// versioned: v1 needs oddType; v2 drops it (merchant default limit from back office).
// deprecated: struck through in §1.1 — kept callable, not used by our flows.
const ENDPOINTS = Object.freeze({
  // A. basic wallet & launch (§4)
  create:             { path: '/api/merchant/create/v1', versioned: true },        // §4.1  10/s merchant
  fastGame:           { path: '/api/merchant/fastGame/v1', versioned: true, money: true }, // §4.2  2/30s user
  balance:            { path: '/api/merchant/balance/v1' },                        // §4.3  5/s user, works in maintenance
  deposit:            { path: '/api/merchant/deposit/v1', money: true },           // §4.4  1/s user
  withdraw:           { path: '/api/merchant/withdraw/v1', money: true },          // §4.5  1/s user, works in maintenance
  transfer:           { path: '/api/merchant/transfer/v1', money: true },          // §4.6  1/s user, >= 30 s after the transfer
  forwardGame:        { path: '/api/merchant/forwardGame/v1', versioned: true },   // §4.9  2/30s user
  tryPlay:            { path: '/api/merchant/tryPlay/v1', deprecated: true },
  enableUserBetd:     { path: '/api/merchant/enableUserBetd/v1' },                 // §4.7  1/s merchant
  resetLoginPwd:      { path: '/api/merchant/resetLoginPwd/v1' },                  // §4.8  1/s user
  checkMaintaince:    { path: '/api/merchant/checkMaintaince/v1' },                // §4.11 2/30s
  ok:                 { path: '/api/merchant/ok', get: true },                     // §4.12 GET, no encryption, no params
  betLimit:           { path: '/api/merchant/betLimit', deprecated: true },
  foreLeaveTable:     { path: '/api/merchant/foreLeaveTable/v1' },                 // §4.14 5/s merchant
  agentTableNumber:   { path: '/api/merchant/agentTableNumber/v1' },               // §4.15 2/30s
  token:              { path: '/api/merchant/token' },
  tokenTry:           { path: '/api/merchant/tokenTry' },
  // B. data interfaces (§5) — headers merchantCode + pageIndex, 500 rows/page, GMT+8
  betHistoryRecord:   { path: '/data/merchant/betHistoryRecord/v1', data: true },          // §5.2 4 req / 10 s
  betRecord:          { path: '/data/merchant/betRecord/v1', data: true, deprecated: true },
  reportAgent:        { path: '/data/merchant/reportAgent/v1', data: true },               // §5.3 1 / 60 s
  reportPlayer:       { path: '/data/merchant/reportPlayer/v1', data: true },              // §5.4 1 / 60 s
  activityRecord:     { path: '/data/merchant/activityRecord/v1', data: true },            // §5.6 1 / 10 s
  rewardRecordList:   { path: '/data/merchant/rewardRecordList/v1', data: true },          // §5.7 tips, 1 / 10 s
  matchAccountChange: { path: '/data/merchant/matchAccountChange/v1', data: true },        // §5.8 4 / 10 s
  lives:              { path: '/data/merchant/lives/v2', data: true },                     // §5.9 8 / 1 s
  queryAbnormalBettingData: { path: '/data/merchant/queryAbnormalBettingData/v1', data: true }, // §5.10 1 / 1 s
  goodRoadTables:     { path: '/data/merchant/goodRoadTables/v1', data: true },            // §5.11 1 / 1 s
  playerIsOnline:     { path: '/data/merchant/playerIsOnline/v1', data: true, noPageHeader: true }, // §5.12 1 / 30 s
  getAnchorSchedulingOfDate: { path: '/data/merchant/getAnchorSchedulingOfDate/v1', data: true }, // §5.13 1 / 1 s
  onlineUsers:        { path: '/data/merchant/onlineUsers/v1', data: true }
});

// §4.4 minimum deposit per merchant currency (in merchant currency units)
const MIN_DEPOSIT = Object.freeze({
  CNY: 1, KRW: 200, MYR: 1, USD: 1, JPY: 20, THB: 5, BTC: 1, VND: 5000, EUR: 1, HKD: 1, AUD: 1, TWD: 5, DBZ: 1,
  MOP: 1, GBP: 1, OBGC: 1, USDT: 1, BND: 1, IDR: 2500, INR: 13, CBO: 1, VNDONETH: 1000, IDRONETH: 1000, MMK: 400,
  BDT: 16, BRL: 1, ZMW: 3, KES: 20, TSTWD: 720, ETB: 8, PKR: 40, LKR: 40
});
function minDeposit(cfg = CONFIG) {
  // DB_LIVE_MIN_DEPOSIT: only if DB Live configured a different minimum for your sub-merchant
  const o = Number(process.env.DB_LIVE_MIN_DEPOSIT);
  if (process.env.DB_LIVE_MIN_DEPOSIT !== undefined && process.env.DB_LIVE_MIN_DEPOSIT !== '' && Number.isFinite(o) && o >= 0) return o;
  return MIN_DEPOSIT[String(cfg.currency || 'BDT').toUpperCase()] || 1;
}

// ==================== core request ====================

// বাজির আইডি ১৯ অঙ্কের পূর্ণসংখ্যা — JS number-এ শেষ অঙ্কগুলো বদলে যায় (…775104 → …775200), তাই
// একই মুহূর্তের দুটো বাজির আইডি এক হয়ে একটা হারিয়ে যেতে পারত। বড় পূর্ণসংখ্যা হুবহু string হিসেবে থাকে।
function parseProviderJson(text) {
  return JSON.parse(text, (k, v, ctx) => (typeof v === 'number' && !Number.isSafeInteger(v) && ctx && /^-?\d+$/.test(ctx.source || '') ? ctx.source : v));
}

function maybeDecryptData(data, cfg) {
  if (typeof data !== 'string' || !data) return data;
  if (/^\s*[[{]/.test(data)) {           // JSON delivered as a string
    try { return parseProviderJson(data); } catch (_) { return data; }
  }
  // Some interfaces return the data block AES-encrypted (Base64). Plain URLs etc. are left alone.
  if (data.length % 4 !== 0 || !/^[A-Za-z0-9+/=\r\n]+$/.test(data)) return data;
  try {
    const plain = aesDecrypt(data, cfg.aesKey, cfg);
    try { return parseProviderJson(plain); } catch (_) { return plain; }
  } catch (_) {
    return data;
  }
}

/**
 * Low level call. Returns the parsed provider envelope `{ code, message, data }`
 * on code 200; throws LiveApiError otherwise.
 *
 * @param {string} method   key of ENDPOINTS
 * @param {object} params   inner business params (timestamp added if missing)
 * @param {object} [opts]   { headers, timeoutMs, retries }
 */
// ==================== structured, masked logging ====================

const mask = (v) => {
  const s = String(v || '');
  return s.length <= 4 ? '****' : `${s.slice(0, 3)}***${s.slice(-2)}`;
};

/** Log line for one provider call. Never contains keys, params ciphertext or passwords. */
function logCall(entry) {
  if (!CONFIG.logCalls || process.env.NODE_ENV === 'test') return;
  const line = JSON.stringify({ svc: 'db-live', ...entry });
  if (entry.code === '200') console.log(line); else console.warn(line);
}

async function call(method, params = {}, opts = {}) {
  const t0 = Date.now();
  try {
    const r = await callInner(method, params, opts);
    logCall({ method, code: r.code, ms: Date.now() - t0, loginName: params.loginName ? mask(params.loginName) : undefined, transferNo: params.transferNo });
    return r;
  } catch (err) {
    logCall({ method, code: err.code || 'ERROR', ms: Date.now() - t0, loginName: params.loginName ? mask(params.loginName) : undefined, transferNo: params.transferNo, outcome: err.outcome, msg: err.providerMessage ? String(err.providerMessage).slice(0, 120) : undefined });
    throw err;
  }
}

async function callInner(method, params = {}, opts = {}) {
  const ep = ENDPOINTS[method];
  if (!ep) throw new Error(`unknown live casino method: ${method}`);
  const cfg = CONFIG;
  if (!isConfigured(cfg)) throw new LiveApiError('CONFIG', { method });

  const inner = { ...params };
  if (inner.timestamp === undefined) inner.timestamp = timestamp();
  // drop undefined so the JSON string (and the signature) stay deterministic
  for (const k of Object.keys(inner)) if (inner[k] === undefined) delete inner[k];

  const { body } = buildRequestBody(inner, cfg);
  const path = ep.versioned ? ep.path.replace(/\/v1$/, `/${cfg.apiVersion}`) : ep.path;
  const url = ep.data
    ? cfg.dataApiRoot + path.replace(/^\/data\/merchant/, cfg.dataPathPrefix)
    : cfg.apiRoot + path;
  const headers = { 'Content-Type': 'application/json', Accept: 'application/json', ...(opts.headers || {}) };
  if (ep.data && cfg.sendDataHeaders) {
    headers.merchantCode = cfg.merchantCode;
    if (inner.pageIndex !== undefined && !ep.noPageHeader) headers.pageIndex = String(inner.pageIndex);
  }

  const maxRetries = opts.retries !== undefined ? opts.retries : cfg.maxRetries;
  const timeoutMs = opts.timeoutMs || (ep.data ? cfg.dataTimeoutMs : cfg.timeoutMs);

  let netAttempt = 0;
  for (let attempt = 0; ; attempt += 1) {
    let res;
    let text;
    await acquireSlot();
    try {
      res = await integrationFetch(
        ep.money ? 'wallet:live-casino' : 'live-casino',
        url,
        { method: 'POST', headers, body: JSON.stringify(body) },
        { breaker: !ep.money, timeoutMs }
      );
      text = await res.text();
    } catch (err) {
      releaseSlot();
      if (err instanceof CircuitOpenError) throw new LiveApiError('CIRCUIT_OPEN', { method, cause: err });
      const timedOut = err && (err.name === 'AbortError' || err.name === 'TimeoutError' || /timeout|timed out/i.test(err.message || ''));
      // read-only calls are safe to repeat; money calls go to /transfer/v1 verification instead
      if (!ep.money && netAttempt < cfg.readRetries) { netAttempt += 1; await sleep(backoffMs(netAttempt - 1, cfg)); continue; }
      throw new LiveApiError(timedOut ? 'TIMEOUT' : 'NETWORK', { method, providerMessage: err && err.message, cause: err });
    }
    releaseSlot();

    if (res.status === 429 && attempt < maxRetries) { await sleep(backoffMs(attempt, cfg)); continue; }
    if (!res.ok) throw new LiveApiError(`HTTP_${res.status}`, { method, providerMessage: text && text.slice(0, 200) });

    let json;
    try { json = parseProviderJson(text); } catch (_) {
      throw new LiveApiError('BAD_RESPONSE', { method, providerMessage: String(text).slice(0, 200) });
    }
    const code = json && json.code !== undefined ? String(json.code) : 'BAD_RESPONSE';

    if (isSuccess(code)) {
      return { code, message: json.message || json.msg || 'Success', data: maybeDecryptData(json.data, cfg), raw: json };
    }
    if (isRateLimited(code) && attempt < maxRetries) { await sleep(backoffMs(attempt, cfg)); continue; }
    throw new LiveApiError(code, { method, providerMessage: json.message || json.msg, response: json });
  }
}

function backoffMs(attempt, cfg = CONFIG) {
  const base = cfg.retryBaseMs * Math.pow(2, attempt);   // 0.5s, 1s, 2s, 4s …
  return Math.min(base + Math.floor(Math.random() * cfg.retryBaseMs), 15000);
}

// ==================== validation helpers ====================

function assertLoginName(loginName, cfg = CONFIG) {
  const s = String(loginName || '');
  if (cfg.prefix && !s.startsWith(cfg.prefix)) throw new LiveApiError('10000', { method: 'local-validate' });
  if (s.length < 8 || s.length > 50) throw new LiveApiError('20002', { method: 'local-validate' });
  if (!/^[A-Za-z0-9_]+$/.test(s)) throw new LiveApiError('20006', { method: 'local-validate' });
  return s;
}

function assertPassword(pw) {
  const s = String(pw || '');
  if (s.length < 6 || s.length > 32) throw new LiveApiError('20003', { method: 'local-validate' });
  if (!/^[A-Za-z0-9]+$/.test(s)) throw new LiveApiError('20007', { method: 'local-validate' });
  return s;
}

function assertTransferNo(no) {
  const s = String(no || '');
  if (!s || s.length > 50) throw new LiveApiError('30005', { method: 'local-validate' });
  return s;
}

function assertAmount(amount) {
  const n = Number(amount);
  if (!Number.isFinite(n) || n <= 0) throw new LiveApiError('30000', { method: 'local-validate' });
  return Math.round(n * 100) / 100;
}

// ==================== A. basic interfaces ====================
// `lang` is "固定设为1" for create / fastGame / forwardGame (§4.1, §4.2, §4.9).

/** v1 requires oddType, v2 must not send it. */
const oddTypeParam = (oddType) => (CONFIG.apiVersion === 'v1' ? { oddType: oddType || CONFIG.oddType || undefined } : {});

/** §4.1 create/v1|v2 → data { create: "success" }; 20000 = exists */
const createAccount = ({ loginName, loginPassword, oddType, ...extra }) =>
  call('create', { loginName: assertLoginName(loginName), loginPassword: assertPassword(loginPassword), ...oddTypeParam(oddType), lang: 1, ...extra });

/** Launch params shared by fastGame (§4.2) and forwardGame (§4.9). */
function launchParams({ deviceType, backurl = CONFIG.backUrl, gameTypeId, tableId, ip, playerLanguageV2 = CONFIG.playerLanguage, showExit, domain, isCompetition, anchorId, noTableType }) {
  if (tableId !== undefined && gameTypeId !== undefined) throw new LiveApiError('30017', { method: 'local-validate' });
  const dev = Number(deviceType || 1);
  return {
    deviceType: dev, backurl,
    gameTypeId: gameTypeId !== undefined ? Number(gameTypeId) : undefined,
    tableId, ip, playerLanguageV2, showExit, domain, isCompetition, anchorId, noTableType
  };
}

/** §4.2 fastGame: create (if missing) + optional deposit + launch → data { create, deposit, url } */
const fastGame = ({ loginName, loginPassword, oddType, amount, transferNo, ...launch }) =>
  call('fastGame', {
    loginName: assertLoginName(loginName), loginPassword: assertPassword(loginPassword), ...oddTypeParam(oddType), lang: 1,
    ...launchParams(launch),
    ...(amount !== undefined ? { amount: assertAmount(amount), transferNo: assertTransferNo(transferNo) } : {})
  });

/** §4.3 → data { balance: "0.000000" } (6 decimals, merchant currency) */
const getBalance = ({ loginName }) => call('balance', { loginName: assertLoginName(loginName) });

/** §4.4 → data { deposit: "deposit done", balance }. ANY non-200 must be verified with §4.6. */
const deposit = ({ loginName, transferNo, amount, showBalance = 1 }) =>
  call('deposit', { loginName: assertLoginName(loginName), transferNo: assertTransferNo(transferNo), amount: assertAmount(amount), showBalance }, { retries: CONFIG.maxRetries });

/** §4.5 → data { withdraw: "withdraw done", balance }. 97788 = bonus turnover not complete. */
const withdraw = ({ loginName, transferNo, amount, showBalance = 1 }) =>
  call('withdraw', { loginName: assertLoginName(loginName), transferNo: assertTransferNo(transferNo), amount: assertAmount(amount), showBalance }, { retries: CONFIG.maxRetries });

/** §4.6 → data { tradeNo, amount, balance, transferStatus: 0 ok | 1 failed | 2 processing }; 30007 = no such order */
const queryTransfer = ({ loginName, transferNo }) =>
  call('transfer', { transferNo: assertTransferNo(transferNo), loginName: assertLoginName(loginName) });

/** §4.9 forwardGame → data { url } */
const forwardGame = ({ loginName, loginPassword, oddType, ...launch }) =>
  call('forwardGame', { loginName: assertLoginName(loginName), loginPassword: assertPassword(loginPassword), ...oddTypeParam(oddType), lang: 1, ...launchParams(launch) });

/** deprecated in §1.1 */
const tryPlay = ({ deviceType, backurl = CONFIG.backUrl, ...extra } = {}) =>
  call('tryPlay', { lang: 1, deviceType, backurl, ...extra });

/**
 * §4.7 enableUserBetd: `enabled` 0 = betting allowed (开启), 1 = betting banned (禁用).
 * @param {boolean} allow
 */
const setBetStatus = ({ loginName, allow }) =>
  call('enableUserBetd', { loginName: assertLoginName(loginName), enabled: allow ? 0 : 1 });

/** §4.8 → data { resetLoginPwd: "success" } */
const resetLoginPassword = ({ loginName, newPassword }) =>
  call('resetLoginPwd', { loginName: assertLoginName(loginName), newPassword: assertPassword(newPassword) });

/** §4.11 200 = no maintenance, 97779 = maintenance */
const checkMaintenance = () => call('checkMaintaince', {});

/**
 * §4.12 GET /api/merchant/ok — no encryption, no params, always 200 when reachable.
 * message: "fine. your ip is 218.188.96.115" → the egress IP DB Live sees (for whitelisting).
 */
async function ping({ timeoutMs = 10000 } = {}) {
  const cfg = CONFIG;
  // same route as every other DB Live call: through PROVIDER_PROXY_URL (the whitelisted IP).
  // Without it the ping left from Render's own IP and always came back 403.
  const doFetch = require('../utils/providerProxy').fetchFor('live-casino');
  let res;
  try {
    res = await doFetch(`${cfg.apiRoot}${ENDPOINTS.ok.path}`, { method: 'GET', headers: { Accept: 'application/json' }, signal: AbortSignal.timeout(timeoutMs) });
  } catch (err) {
    const timedOut = err && (err.name === 'AbortError' || /timeout/i.test(err.message || ''));
    throw new LiveApiError(timedOut ? 'TIMEOUT' : 'NETWORK', { method: 'ok', providerMessage: err && err.message });
  }
  const text = await res.text();
  if (!res.ok) throw new LiveApiError(`HTTP_${res.status}`, { method: 'ok', providerMessage: text.slice(0, 200) });
  let json;
  try { json = JSON.parse(text); } catch (_) { throw new LiveApiError('BAD_RESPONSE', { method: 'ok' }); }
  if (String(json.code) !== '200') throw new LiveApiError(String(json.code), { method: 'ok', providerMessage: json.message });
  const m = /ip is\s+([0-9a-fA-F:.]+)/i.exec(json.message || '');
  return { code: '200', message: json.message, ip: m ? m[1] : null };
}

/** deprecated in §1.1 (use the back-office default limit + v2) */
const setBetLimit = ({ loginName, oddType }) => call('betLimit', { loginName: assertLoginName(loginName), oddType });
/** §4.14 tableId optional */
const forceLeaveTable = ({ loginName, tableId }) => call('foreLeaveTable', { tableId, loginName: assertLoginName(loginName) });
/** §4.15 → data "PM桌台:116" */
const getAgentTableNumber = () => call('agentTableNumber', {});
const getGameToken = ({ loginName, loginPassword, oddType, ...extra }) =>
  call('token', { loginName: assertLoginName(loginName), loginPassword: assertPassword(loginPassword), ...oddTypeParam(oddType), lang: 1, ...extra });
const getTrialToken = (extra = {}) => call('tokenTry', { lang: 1, ...extra });

// ==================== B. data interfaces (§5) ====================
// startTime / endTime: Date or "yyyy-MM-dd HH:mm:ss" (GMT+8); reports use yyyyMMdd integers.

const dt = (v) => (v instanceof Date || typeof v === 'number' ? formatProviderDateTime(v) : v);
const d8 = (v) => Number(v instanceof Date || (typeof v === 'number' && v > 1e10) ? formatProviderDate(v) : String(v).replace(/-/g, ''));

/** §5.2 bet records by (update) time window, <= 30 min, end <= now - 30 s */
const getBetHistoryRecords = ({ startTime, endTime, pageIndex = 1 }) =>
  call('betHistoryRecord', { startTime: dt(startTime), endTime: dt(endTime), pageIndex });
/** deprecated in §1.1 — use getBetHistoryRecords */
const getBetRecordsIncrement = ({ startTime, endTime, pageIndex = 1, ...extra }) =>
  call('betRecord', { startTime: dt(startTime), endTime: dt(endTime), pageIndex, ...extra });
/** §5.3 daily agent report */
const getAgentReport = ({ startDate, endDate = startDate, pageIndex = 1, exchange }) =>
  call('reportAgent', { startDate: d8(startDate), endDate: d8(endDate), pageIndex, exchange });
/** §5.4 daily per-player report */
const getPlayerReport = ({ startDate, endDate = startDate, pageIndex = 1, exchange }) =>
  call('reportPlayer', { startDate: d8(startDate), endDate: d8(endDate), pageIndex, exchange });
/** §5.6 activity bonuses (1 red packet, 2 rebate, 10 task, 11 lottery, 12 redeem) */
const getActivityRecords = ({ startTime, endTime, pageIndex = 1, activityType }) =>
  call('activityRecord', { pageIndex, startTime: dt(startTime), endTime: dt(endTime), activityType });
/** §5.7 dealer / anchor tips (rewardType 1 dealer, 2 anchor, 3 gift) */
const getTipRecords = ({ startTime, endTime, pageIndex = 1 }) =>
  call('rewardRecordList', { pageIndex, startTime: dt(startTime), endTime: dt(endTime) });
/** §5.8 competition account changes */
const getMatchAccountChanges = ({ startTime, endTime, pageIndex = 1 }) =>
  call('matchAccountChange', { startTime: dt(startTime), endTime: dt(endTime), pageIndex });
/** §5.9 anchors (clientType 1 WEB …) */
const getLives = ({ clientType = 1, ip, pageIndex = 1, pageSize = 10 } = {}) =>
  call('lives', { clientType, ip, pageIndex, pageSize });
/** §5.10 abnormal bet status (id or roundNo or roundNoList ≤ 50) */
const getAbnormalBets = ({ id, roundNo, roundNoList, dataStatus, pageIndex = 1 }) =>
  call('queryAbnormalBettingData', { id, roundNo, roundNoList, dataStatus, pageIndex });
/** §5.11 good-road tables, goodRoadTypes "1,2,4,10" */
const getGoodRoadTables = ({ goodRoadTypes } = {}) => call('goodRoadTables', { goodRoadTypes });
/** §5.12 → data { loginName, isOnline, lastLoginTime } */
const getPlayerOnline = ({ loginName }) => call('playerIsOnline', { loginName: assertLoginName(loginName) });
/** §5.13 anchor schedule, dayStr "yyyy-MM-dd" */
const getAnchorSchedule = ({ dayStr }) => call('getAnchorSchedulingOfDate', { dayStr });
const getOnlineUsers = ({ pageIndex = 1 } = {}) => call('onlineUsers', { pageIndex });

/** Normalise the many shapes a paged data response can take. */
function extractPage(data) {
  if (Array.isArray(data)) return { records: data, totalPages: null, total: null };
  if (!data || typeof data !== 'object') return { records: [], totalPages: null, total: null };
  const records = data.record || data.records || data.list || data.rows || data.data || data.betList || [];
  const totalPages = Number(data.totalPage || data.totalPages || data.pages || data.pageCount) || null;
  const total = Number(data.totalRecord || data.totalCount || data.total || data.count) || null;
  return { records: Array.isArray(records) ? records : [], totalPages, total };
}

/** Extract a numeric balance from a balance/v1 response data block. */
function extractBalance(data) {
  if (data === null || data === undefined) return null;
  if (typeof data === 'number' || (typeof data === 'string' && /^-?\d+(\.\d+)?$/.test(data))) return Number(data);
  for (const k of ['balance', 'money', 'amount', 'credit', 'availableBalance']) {
    if (data[k] !== undefined && data[k] !== null && Number.isFinite(Number(data[k]))) return Number(data[k]);
  }
  return null;
}

/** Launch response → { url, token } (field casing differs between versions). */
function extractLaunch(data) {
  if (!data) return { url: null, token: null };
  if (typeof data === 'string') return { url: data, token: null };
  return {
    url: data.URL || data.url || data.gameUrl || data.forwardUrl || null,
    token: data.token || data.Token || null
  };
}

module.exports = {
  // config
  readConfig, reloadConfig, getConfig, isConfigured, configProblems, PARENT_CODES,
  toProvider, fromProvider, signatureMatches, mask,
  // crypto
  aesEncrypt, aesDecrypt, md5Sign, buildRequestBody, timestamp,
  // time
  formatProviderDateTime, formatProviderDate, parseProviderDateTime,
  // core
  ENDPOINTS, call, backoffMs,
  MIN_DEPOSIT, minDeposit,
  // basic (§4)
  createAccount, fastGame, getBalance, deposit, withdraw, queryTransfer, forwardGame, tryPlay,
  setBetStatus, resetLoginPassword, checkMaintenance, ping, setBetLimit, forceLeaveTable, getAgentTableNumber,
  getGameToken, getTrialToken,
  // data (§5)
  getBetHistoryRecords, getBetRecordsIncrement, getAgentReport, getPlayerReport, getActivityRecords, getTipRecords,
  getMatchAccountChanges, getLives, getAbnormalBets, getGoodRoadTables, getPlayerOnline, getAnchorSchedule, getOnlineUsers,
  // helpers
  extractPage, extractBalance, extractLaunch, parseProviderJson,
  assertLoginName, assertPassword, assertTransferNo, assertAmount
};
