// utils/liveErrorHandler.js
// ---------------------------------------------------------------------------
// Live Client Dock API — central status-code map (API doc section 8).
//
// Every code carries:
//   message   provider meaning (English)
//   category  account | finance | rate_limit | param | security | system
//   http      HTTP status we return to OUR client when surfacing it
//   retryable true  → safe to retry the SAME request (request was rejected
//                     before execution: rate limits, throttling)
//   outcome   'rejected'  → provider definitely did NOT execute the request.
//                           For a deposit this means the local debit may be refunded.
//             'uncertain' → we cannot know whether a money request executed.
//                           NEVER refund/credit on this; verify via /transfer/v1.
//   action    optional machine hint for callers:
//               create_account  → 20001: call /create/v1 then retry
//               account_exists  → 20000: treat create as success
//               verify_transfer → query /transfer/v1 before touching balances
//               admin_alert     → page the operators
//               maintenance     → show maintenance banner
//   userMessage  safe text for end users (never leak merchant/config details)
// ---------------------------------------------------------------------------

const R = 'rejected';
const U = 'uncertain';

const GENERIC_USER_MSG = 'Live casino is temporarily unavailable. Please try again shortly.';

const CODES = Object.freeze({
  // ---- Success & account (200 – 20009) ----
  200:   { message: 'Success', category: 'success', http: 200, outcome: 'success' },
  10000: { message: 'Login ID must start with Prefix', category: 'account', http: 500, outcome: R },
  20000: { message: 'Login ID already exists', category: 'account', http: 409, outcome: R, action: 'account_exists' },
  20001: { message: 'Login ID does not exist', category: 'account', http: 404, outcome: R, action: 'create_account' },
  20002: { message: 'Login ID must be between 8-50 characters', category: 'account', http: 500, outcome: R },
  20003: { message: 'Login Password must be between 6-32 characters', category: 'account', http: 500, outcome: R },
  20004: { message: 'Type of account must be between 0 and 1', category: 'account', http: 500, outcome: R },
  20005: { message: 'Account betting status must be between 0 and 1', category: 'account', http: 500, outcome: R },
  20006: { message: 'Special characters not allowed in Login ID', category: 'account', http: 500, outcome: R },
  20007: { message: 'Special characters not allowed in password', category: 'account', http: 500, outcome: R },
  20008: { message: 'Account is suspended', category: 'account', http: 403, outcome: R, userMessage: 'Your live casino account is suspended. Please contact support.' },
  20009: { message: 'Wrong password found', category: 'account', http: 500, outcome: R, action: 'reset_password' },

  // ---- Financial, bank & table (30000 – 30017) ----
  30000: { message: 'Input amount is abnormal and should be greater than 0', category: 'finance', http: 400, outcome: R, userMessage: 'Amount must be greater than 0.' },
  30001: { message: "Player's balance is insufficient", category: 'finance', http: 400, outcome: R, userMessage: 'Insufficient live casino balance.' },
  30002: { message: "Merchant's balance is insufficient", category: 'finance', http: 503, outcome: R, action: 'admin_alert' },
  30003: { message: "Player's bank account is unavailable", category: 'finance', http: 503, outcome: R },
  30004: { message: "Merchant's bank account is unavailable", category: 'finance', http: 503, outcome: R, action: 'admin_alert' },
  30005: { message: 'Serial number exceeds 50 characters', category: 'finance', http: 500, outcome: R },
  // Duplicate serial: a transfer with this transferNo ALREADY exists on the provider side,
  // so the money may well have moved — must be verified, never refunded blindly.
  30006: { message: 'Serial number is already used', category: 'finance', http: 409, outcome: U, action: 'verify_transfer' },
  30007: { message: 'Transaction number does not exist', category: 'finance', http: 500, outcome: R }, // §4.6 交易单号不存在
  30008: { message: 'API error', category: 'finance', http: 502, outcome: U, action: 'verify_transfer' },
  30009: { message: 'Language error', category: 'param', http: 500, outcome: R },
  30010: { message: 'Devices error', category: 'param', http: 500, outcome: R },
  30011: { message: "Player's account Error", category: 'finance', http: 500, outcome: R },
  30012: { message: "Player's bank account Error", category: 'finance', http: 500, outcome: R },
  30016: { message: "Current wallet type doesn't support the interface", category: 'finance', http: 500, outcome: R, action: 'admin_alert' },
  30017: { message: "tableId and gameTypeId can't exist at the same time", category: 'param', http: 400, outcome: R },

  // ---- Rate limiting (40443 – 40447): rejected before execution → retry with backoff ----
  40443: { message: 'Single-service instance overall rate limiting exceeded', category: 'rate_limit', http: 429, outcome: R, retryable: true },
  40444: { message: 'Default rate limiting for all interfaces failed', category: 'rate_limit', http: 429, outcome: R, retryable: true },
  40445: { message: 'Fixed interface rate limiting failed', category: 'rate_limit', http: 429, outcome: R, retryable: true },
  40446: { message: 'Dynamic interface rate limiting failed', category: 'rate_limit', http: 429, outcome: R, retryable: true },
  40447: { message: 'Fixed IP, fixed interface rate limiting failed', category: 'rate_limit', http: 429, outcome: R, retryable: true },

  // ---- Parameter, security & system (90000 – 99999) ----
  90000: { message: 'Parameter error', category: 'param', http: 500, outcome: R },
  90001: { message: 'Missing parameter', category: 'param', http: 500, outcome: R },
  90002: { message: 'Missing request header parameter', category: 'param', http: 500, outcome: R },
  90003: { message: 'Date Format Error (yyyy-MM-dd HH:mm:ss)', category: 'param', http: 500, outcome: R },
  90004: { message: 'Date Format Error (yyyyMMdd)', category: 'param', http: 500, outcome: R },
  90005: { message: 'Timestamp should be 13 digits', category: 'param', http: 500, outcome: R },
  90006: { message: 'Index Page error', category: 'param', http: 500, outcome: R },
  90007: { message: 'Request header parameter does not match encrypted parameter value', category: 'param', http: 500, outcome: R },
  90010: { message: 'Date and Time Error', category: 'param', http: 500, outcome: R },
  91110: { message: 'JSON format parsing error', category: 'param', http: 500, outcome: R },
  91111: { message: 'Business logic error', category: 'system', http: 502, outcome: U, action: 'verify_transfer' },
  92222: { message: 'Access denied (IP not whitelisted)', category: 'security', http: 503, outcome: R, action: 'admin_alert' },
  93333: { message: 'Merchant status is not available', category: 'security', http: 503, outcome: R, action: 'admin_alert' },
  93334: { message: 'Merchant has no secret key available', category: 'security', http: 503, outcome: R, action: 'admin_alert' },
  93335: { message: 'Domain does not exist', category: 'security', http: 503, outcome: R, action: 'admin_alert' },
  94444: { message: 'Too many simultaneous requests', category: 'rate_limit', http: 429, outcome: R, retryable: true },
  95555: { message: 'Access timeout', category: 'system', http: 504, outcome: U, action: 'verify_transfer' },
  96666: { message: 'System error', category: 'system', http: 502, outcome: U, action: 'verify_transfer' },
  97777: { message: 'Decryption failed (check aesKey / PKCS5Padding)', category: 'security', http: 500, outcome: R, action: 'admin_alert' },
  97778: { message: 'Verification signature failed (check md5Key / raw JSON)', category: 'security', http: 500, outcome: R, action: 'admin_alert' },
  97779: { message: 'System is under maintenance', category: 'system', http: 503, outcome: R, action: 'maintenance', userMessage: 'Live casino is under maintenance. Please try again later.' },
  97780: { message: 'Recharged amount is less than lowest configuration', category: 'finance', http: 400, outcome: R, userMessage: 'Amount is below the minimum transfer.' },
  97781: { message: 'Recharged amount is less than 1 game currency', category: 'finance', http: 400, outcome: R, userMessage: 'Amount is below the minimum transfer.' },
  97788: { message: 'Bonus turnover not completed', category: 'finance', http: 400, outcome: R, userMessage: 'Your live casino bonus turnover is not completed yet, so the balance cannot be withdrawn.' }, // §4.5
  98888: { message: 'Service unavailable / Request timed out', category: 'system', http: 504, outcome: U, action: 'verify_transfer' },
  99999: { message: 'Others / Unknown error', category: 'system', http: 502, outcome: U, action: 'verify_transfer' }
});

const RATE_LIMIT_CODES = Object.freeze(['40443', '40444', '40445', '40446', '40447', '94444']);

class LiveApiError extends Error {
  /**
   * @param {string} code      provider code as string, or one of our transport codes:
   *                           'TIMEOUT' | 'NETWORK' | 'HTTP_<status>' | 'BAD_RESPONSE' | 'CONFIG'
   */
  constructor(code, { method, providerMessage, response, cause } = {}) {
    const info = describe(code);
    super(`[live-casino] ${method || 'api'} → ${code}: ${providerMessage || info.message}`);
    this.name = 'LiveApiError';
    this.code = String(code);
    this.method = method || null;
    this.providerMessage = providerMessage || null;
    this.response = response || null;
    this.info = info;
    this.httpStatus = info.http;
    this.outcome = info.outcome;
    this.retryable = !!info.retryable;
    this.action = info.action || null;
    if (cause) this.cause = cause;
  }

  /** true → the provider may have executed it; verify before refund/credit */
  get isUncertain() { return this.outcome === U; }
  get isRejected() { return this.outcome === R; }
  get userMessage() { return this.info.userMessage || GENERIC_USER_MSG; }
}

// Transport level problems. A timeout or dropped connection on a money call is
// the textbook "uncertain" case: the request may have reached the provider.
const TRANSPORT = Object.freeze({
  TIMEOUT: { message: 'Request timed out (no response)', category: 'transport', http: 504, outcome: U, action: 'verify_transfer' },
  NETWORK: { message: 'Network error talking to provider', category: 'transport', http: 502, outcome: U, action: 'verify_transfer' },
  BAD_RESPONSE: { message: 'Unparseable provider response', category: 'transport', http: 502, outcome: U, action: 'verify_transfer' },
  CONFIG: { message: 'Live casino is not configured (missing env vars)', category: 'config', http: 503, outcome: R },
  // Circuit breaker open → the request was never sent (only used for non-money calls).
  CIRCUIT_OPEN: { message: 'Provider circuit breaker open (request not sent)', category: 'transport', http: 503, outcome: R }
});

function describe(code) {
  const key = String(code);
  if (CODES[key]) return { code: key, ...CODES[key] };
  if (TRANSPORT[key]) return { code: key, ...TRANSPORT[key] };
  if (/^HTTP_\d+$/.test(key)) {
    const status = Number(key.slice(5));
    // 4xx from a gateway in front of the provider = request refused.
    // 5xx = the request may or may not have been processed.
    return status >= 500
      ? { code: key, message: `Provider HTTP ${status}`, category: 'transport', http: 502, outcome: U, action: 'verify_transfer' }
      : { code: key, message: `Provider HTTP ${status}`, category: 'transport', http: 502, outcome: R };
  }
  // Unknown code → assume the worst for money.
  return { code: key, message: 'Unknown provider code', category: 'system', http: 502, outcome: U, action: 'verify_transfer' };
}

const isSuccess = (code) => String(code) === '200';
const isRateLimited = (code) => RATE_LIMIT_CODES.includes(String(code));

/** Express helper: turn any error from the live casino layer into a safe JSON reply. */
function sendLiveError(res, err) {
  if (err instanceof LiveApiError) {
    return res.status(err.httpStatus || 502).json({
      success: false,
      code: err.code,
      error: err.userMessage,
      maintenance: err.action === 'maintenance' || undefined
    });
  }
  if (err && err.expose && err.status) {
    return res.status(err.status).json({ success: false, code: err.code || 'ERROR', error: err.message });
  }
  console.error('[live-casino] unexpected error:', err && err.stack ? err.stack : err);
  return res.status(500).json({ success: false, code: 'INTERNAL', error: GENERIC_USER_MSG });
}

/** Errors raised by our own validation (amounts, account state …) */
function userError(message, status = 400, code = 'BAD_REQUEST') {
  const e = new Error(message);
  e.status = status;
  e.code = code;
  e.expose = true;
  return e;
}

module.exports = {
  CODES, TRANSPORT, RATE_LIMIT_CODES, LiveApiError,
  describe, isSuccess, isRateLimited, sendLiveError, userError,
  OUTCOME: { REJECTED: R, UNCERTAIN: U }
};
