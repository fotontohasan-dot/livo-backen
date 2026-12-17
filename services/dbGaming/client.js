// services/dbGaming/client.js
// ---------------------------------------------------------------------------
// Signed HTTP client for one DB Gaming provider.
//
//   call(cfg, op, params, { money })
//     params use GENERIC names (account, amount, orderNo …); they are renamed to the
//     provider's names through cfg.fields, merchantCode + timestamp are added, the
//     body is signed (signer.js) and POSTed to cfg.apiUrl + cfg.paths[op]
//     (betRecords goes to cfg.dataUrl).
//
// Outcome rules (the wallet depends on them):
//   • success code                       → resolves { code, message, data, raw }
//   • read call fails                    → DbgApiError outcome 'rejected'
//   • money call (deposit/withdraw) fails in ANY way (timeout, network, HTTP 5xx,
//     unparsable body, unknown business code) → outcome 'uncertain'
//     Only codes listed in <P>_REJECTED_CODES are 'rejected' for money calls.
//     An uncertain money call is never refunded/credited blindly — it is verified
//     with the transfer query first (services/dbGaming/wallet.js).
// ---------------------------------------------------------------------------

const { integrationFetch } = require('../../utils/integrationHttp');
const signer = require('./signer');
const defs = require('./definitions');

const MONEY_OPS = new Set(['deposit', 'withdraw']);

class DbgApiError extends Error {
  constructor(code, { provider, op, outcome = 'rejected', providerMessage = null, response = null, cause = null, httpStatus = null } = {}) {
    super(`${provider || 'db-gaming'} ${op || ''} failed: ${code}${providerMessage ? ` (${providerMessage})` : ''}`);
    this.name = 'DbgApiError';
    this.code = String(code);
    this.provider = provider;
    this.op = op;
    this.outcome = outcome;               // 'rejected' | 'uncertain'
    this.providerMessage = providerMessage;
    this.response = response;
    this.httpStatus = httpStatus;
    if (cause) this.cause = cause;
  }
}

/** User-facing error (validation, insufficient funds …) */
class DbgUserError extends Error {
  constructor(message, status = 400, code = 'BAD_REQUEST') {
    super(message);
    this.name = 'DbgUserError';
    this.status = status;
    this.code = code;
  }
}

function mask(v) {
  const s = String(v || '');
  if (s.length <= 4) return '****';
  return `${s.slice(0, 2)}****${s.slice(-2)}`;
}

/** generic params → provider params (unknown keys pass through unchanged) */
function mapParams(params, cfg) {
  const out = {};
  for (const [k, v] of Object.entries(params || {})) {
    if (v === undefined) continue;
    out[cfg.fields[k] || k] = v;
  }
  return out;
}

function timestamp(cfg, now = Date.now()) {
  return cfg.timestampUnit === 's' ? Math.floor(now / 1000) : now;
}

function buildRequest(cfg, op, params = {}) {
  const path = cfg.paths[op];
  if (!path) throw new DbgApiError('NO_PATH', { provider: cfg.id, op, providerMessage: `${cfg.envPrefix}_PATH_${op.toUpperCase()} not set` });
  const base = op === 'betRecords' ? cfg.dataUrl : cfg.apiUrl;
  const generic = { merchantCode: cfg.merchantCode, ...params, timestamp: params.timestamp !== undefined ? params.timestamp : timestamp(cfg) };
  // aes envelope carries merchantCode outside the encrypted params
  if (cfg.signMode === 'aes-md5-envelope') delete generic.merchantCode;
  let providerParams = mapParams(generic, cfg);
  // provider-specific request shape (definitions.js): only the documented fields, fixed extras,
  // value transforms — a provider that signs its own field list rejects anything extra
  const def = cfg.strictFields === false ? {} : (defs.get(cfg.id) || {});
  if (def.opFields && def.opFields[op]) {
    const allow = new Set(def.opFields[op]);
    providerParams = Object.fromEntries(Object.entries(providerParams).filter(([k]) => allow.has(k)));
  }
  if (def.opExtras && def.opExtras[op]) providerParams = { ...providerParams, ...def.opExtras[op] };
  if (typeof def.transform === 'function') providerParams = def.transform(op, providerParams, cfg);
  const { body, sourceJson } = signer.buildBody(providerParams, cfg, op);
  const url = /^https?:\/\//.test(path) ? path : `${base}${path.startsWith('/') ? '' : '/'}${path}`;
  const headers = { Accept: 'application/json' };
  let payload;
  if (cfg.requestFormat === 'query') {
    const qs = new URLSearchParams(Object.entries(body).map(([k, v]) => [k, typeof v === 'object' ? JSON.stringify(v) : String(v)])).toString();
    const sep = url.includes('?') ? '&' : '?';
    return { url: `${url}${sep}${qs}`, method: 'GET', headers, body: undefined, providerParams, sourceJson };
  }
  if (cfg.requestFormat === 'form') {
    headers['Content-Type'] = 'application/x-www-form-urlencoded';
    payload = new URLSearchParams(Object.entries(body).map(([k, v]) => [k, typeof v === 'object' ? JSON.stringify(v) : String(v)])).toString();
  } else {
    headers['Content-Type'] = 'application/json';
    payload = JSON.stringify(body);
  }
  return { url, method: 'POST', headers, body: payload, providerParams, sourceJson };
}

function pickCode(json, cfg) {
  if (!json || typeof json !== 'object') return undefined;
  const keys = cfg.codeField ? [cfg.codeField] : ['code', 'status', 'errorCode', 'resultCode', 'retCode', 'errCode'];
  for (const k of keys) if (json[k] !== undefined && json[k] !== null && typeof json[k] !== 'object') return String(json[k]);
  return undefined;
}

function pickMessage(json) {
  if (!json || typeof json !== 'object') return null;
  const m = json.msg ?? json.message ?? json.errorMsg ?? json.errMsg ?? json.desc ?? (json.status === 'false' && typeof json.data === 'string' ? json.data : undefined);
  return m === undefined || m === null ? null : String(m).slice(0, 300);
}

function maybeDecrypt(data, cfg) {
  if (cfg.signMode !== 'aes-md5-envelope' || typeof data !== 'string' || !data) return data;
  try {
    const plain = signer.aesDecrypt(data, cfg);
    try { return JSON.parse(plain); } catch (_) { return plain; }
  } catch (_) { return data; }
}

/** Interpret a parsed body. Exported for tests. */
function interpret(cfg, op, json) {
  let code = pickCode(json, cfg);
  const ok = code !== undefined ? cfg.successCodes.includes(code) : (json && json.success === true);
  // {status:"false", data:"<error text>"} (DB eSports): the text is the only error code there is
  if (!ok && cfg.codeField === 'status' && json && typeof json.data === 'string' && json.data) code = json.data;
  const data = json && typeof json === 'object' ? maybeDecrypt(json.data !== undefined ? json.data : (json.result !== undefined ? json.result : json), cfg) : json;
  return { ok: !!ok, code: code === undefined ? (ok ? 'OK' : 'BAD_RESPONSE') : code, message: pickMessage(json), data };
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function logCall(cfg, entry) {
  if (!cfg.logCalls || process.env.NODE_ENV === 'test') return;
  try { console.log(JSON.stringify({ tag: 'db-gaming', provider: cfg.id, merchant: mask(cfg.merchantCode), ...entry })); } catch (_) { /* ignore */ }
}

/**
 * @param {object} cfg   readConfig() result
 * @param {string} op    see definitions.OPS
 * @param {object} params generic names
 * @param {object} [o]   { fetchImpl } for tests
 */
async function call(cfg, op, params = {}, o = {}) {
  const money = MONEY_OPS.has(op);
  const attempts = money ? 1 : 1 + Math.max(0, Math.floor(cfg.readRetries));
  let lastErr;
  for (let i = 0; i < attempts; i++) {
    try {
      return await callOnce(cfg, op, params, money, o);
    } catch (err) {
      lastErr = err;
      // retry reads on transport problems only
      if (money || !(err instanceof DbgApiError) || !['TIMEOUT', 'NETWORK', 'HTTP_5XX'].includes(err.code)) throw err;
      await sleep(300 * (i + 1));
    }
  }
  throw lastErr;
}

async function callOnce(cfg, op, params, money, o) {
  const req = buildRequest(cfg, op, params);
  const t0 = Date.now();
  const fail = (code, extra = {}) => {
    const rejected = !money || cfg.rejectedCodes.includes(String(code));
    return new DbgApiError(code, { provider: cfg.id, op, outcome: rejected ? 'rejected' : 'uncertain', ...extra });
  };

  let res;
  try {
    const opts = { method: req.method, headers: req.headers, body: req.body };
    res = o.fetchImpl
      ? await o.fetchImpl(req.url, opts)
      : await integrationFetch(op === 'betRecords' ? `casino:${cfg.id}:records` : `casino:${cfg.id}`, req.url, opts, { breaker: !money, timeoutMs: cfg.timeoutMs });
  } catch (err) {
    const timeout = /timeout|abort/i.test(String(err && (err.name + err.message)));
    logCall(cfg, { op, path: cfg.paths[op], ms: Date.now() - t0, error: timeout ? 'TIMEOUT' : 'NETWORK' });
    throw fail(timeout ? 'TIMEOUT' : 'NETWORK', { cause: err, providerMessage: err && err.message });
  }

  const text = await res.text().catch(() => '');
  let json = null;
  try { json = text ? JSON.parse(text) : null; } catch (_) { json = null; }
  logCall(cfg, { op, path: cfg.paths[op], http: res.status, ms: Date.now() - t0, code: pickCode(json, cfg) });

  if (res.status >= 500) throw fail('HTTP_5XX', { httpStatus: res.status, response: text.slice(0, 500) });
  if (!res.ok) throw fail(`HTTP_${res.status}`, { httpStatus: res.status, response: text.slice(0, 500) });
  if (!json || typeof json !== 'object') throw fail('BAD_RESPONSE', { response: text.slice(0, 500) });

  const r = interpret(cfg, op, json);
  if (!r.ok) throw fail(r.code, { providerMessage: r.message, response: json });
  return { code: r.code, message: r.message, data: r.data, raw: json };
}

// ==================== response extraction (tolerant: field names UNVERIFIED) ====================

function firstDeep(obj, keys, depth = 0) {
  if (!obj || typeof obj !== 'object' || depth > 3) return undefined;
  for (const k of keys) if (obj[k] !== undefined && obj[k] !== null && obj[k] !== '') return obj[k];
  for (const v of Object.values(obj)) {
    if (v && typeof v === 'object' && !Array.isArray(v)) {
      const f = firstDeep(v, keys, depth + 1);
      if (f !== undefined) return f;
    }
  }
  return undefined;
}

function extractLaunchUrl(data, { mobile = false } = {}) {
  if (typeof data === 'string' && /^https?:\/\//.test(data)) return data;
  // DB eSports login returns both { pc, h5 }: pick the one for the player's device
  const device = mobile ? ['h5', 'h5Url', 'mobileUrl', 'pc', 'pcUrl'] : ['pc', 'pcUrl', 'h5', 'h5Url', 'mobileUrl'];
  const v = firstDeep(data, ['url', 'gameUrl', 'loginUrl', ...device, 'link', 'launchUrl', 'gameLink']);
  return typeof v === 'string' && /^https?:\/\//.test(v) ? v : null;
}

function extractBalance(data) {
  if (typeof data === 'number' || (typeof data === 'string' && /^-?\d+(\.\d+)?$/.test(data))) return Number(data);
  const v = firstDeep(data, ['balance', 'money', 'amount', 'credit', 'userBalance', 'availableBalance']);
  const n = Number(v);
  return v === undefined || !Number.isFinite(n) ? null : n;
}

function extractList(data, depth = 0) {
  if (Array.isArray(data)) return data;
  if (!data || typeof data !== 'object' || depth > 3) return [];
  const known = ['list', 'records', 'record', 'rows', 'data', 'items', 'games', 'gameList', 'result'];
  for (const k of known) if (Array.isArray(data[k])) return data[k];
  for (const k of [...known, ...Object.keys(data)]) {
    if (data[k] && typeof data[k] === 'object' && !Array.isArray(data[k])) {
      const inner = extractList(data[k], depth + 1);
      if (inner.length) return inner;
    }
  }
  return [];
}

module.exports = {
  call, buildRequest, interpret, mapParams, timestamp, mask,
  extractLaunchUrl, extractBalance, extractList, firstDeep,
  DbgApiError, DbgUserError, MONEY_OPS
};
