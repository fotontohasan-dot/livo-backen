// services/dbGaming/config.js
// ---------------------------------------------------------------------------
// Reads one provider's configuration from the environment. Nothing is cached:
// every call reads process.env, so tests and the admin health check always see
// the current values. No value is ever hard-coded here — see .env.example.
// ---------------------------------------------------------------------------

const defs = require('./definitions');

const SIGN_MODES = ['slots-aes', 'md5-sorted-inline', 'md5-double', 'md5-sorted-key', 'md5-sorted-concat', 'md5-values', 'md5-json', 'hmac-sha256-sorted', 'aes-md5-envelope'];

function csv(s) { return String(s || '').split(',').map((x) => x.trim()).filter(Boolean); }
function num(v, def) {
  if (v === undefined || v === null || String(v).trim() === '') return def;
  const n = Number(v);
  return Number.isFinite(n) && n >= 0 ? n : def;
}
const stripSlash = (u) => String(u || '').trim().replace(/\/+$/, '');

function publicBase() {
  try { return String(require('../../utils/publicUrl').getBaseUrl()).replace(/\/+$/, ''); } catch (_) { return ''; }
}

/**
 * @param {string} id  'panda-sports' | 'db-esports' | 'db-slots'
 * @param {object} env defaults to process.env
 */
function readConfig(id, env = process.env) {
  const def = defs.get(id);
  if (!def) throw new Error(`unknown DB Gaming provider "${id}"`);
  const P = def.envPrefix;
  // provider-specific defaults (definitions.js `defaults`) win over the generic ones
  const pd = def.defaults || {};
  const e = (k, d = '') => {
    const v = env[`${P}_${k}`];
    if (v === undefined || v === null || String(v).trim() === '') return pd[k] !== undefined ? pd[k] : d;
    return String(v).trim();
  };
  const signFieldsByOp = {};
  for (const op of defs.OPS) {
    const key = op.replace(/[A-Z]/g, (c) => `_${c}`).toUpperCase();
    const list = csv(env[`${P}_SIGN_FIELDS_${key}`] || pd[`SIGN_FIELDS_${key}`]);
    if (list.length) signFieldsByOp[op] = list;
  }

  const paths = {};
  for (const op of defs.OPS) {
    const key = op.replace(/[A-Z]/g, (c) => `_${c}`).toUpperCase();       // transferQuery → TRANSFER_QUERY
    const v = env[`${P}_PATH_${key}`];
    paths[op] = v === undefined ? def.paths[op] : String(v).trim();
  }
  const fields = {};
  for (const [name, dflt] of Object.entries(def.fields)) {
    const key = name.replace(/[A-Z]/g, (c) => `_${c}`).toUpperCase();     // orderNo → ORDER_NO
    fields[name] = e(`FIELD_${key}`, dflt);
  }

  const currency = e('CURRENCY', 'BDT').toUpperCase();
  const rateRaw = e('RATE');
  const rate = currency === 'BDT' && !rateRaw ? 1 : Number(rateRaw);
  const signMode = e('SIGN_MODE', 'md5-sorted-key').toLowerCase();

  return {
    id,
    label: def.label,
    category: def.category,
    envPrefix: P,
    apiUrl: stripSlash(e('API_URL')),
    dataUrl: stripSlash(e('DATA_URL')) || stripSlash(e('API_URL')),
    backendUrl: stripSlash(e('BACKEND_URL')),
    merchantCode: e('MERCHANT_CODE'),
    secretKey: e('SECRET_KEY') || e('MD5_KEY'), // providers that call it "md5Key" only need <P>_MD5_KEY
    md5Key: e('MD5_KEY'),                     // aes-md5-envelope / md5-double (falls back to SECRET_KEY)
    aesMode: e('AES_MODE', 'ecb').toLowerCase() === 'cbc' ? 'cbc' : 'ecb',
    aesIv: e('AES_IV'),
    signMode,
    signCase: e('SIGN_CASE', 'upper').toLowerCase() === 'lower' ? 'lower' : 'upper',
    signField: e('SIGN_FIELD', 'sign'),
    signFields: csv(e('SIGN_FIELDS')),        // md5-double: provider field names, in signing order
    signFieldsByOp,                           // md5-double: <P>_SIGN_FIELDS_<OP> overrides
    signVerified: e('SIGN_VERIFIED', 'false') === 'true',
    // json | form (POST body) | query (GET, everything in the query string — DB eSports)
    requestFormat: (() => { const v = e('REQUEST_FORMAT', 'json').toLowerCase(); return v === 'form' || v === 'query' ? v : 'json'; })(),
    timestampUnit: e('TIMESTAMP_UNIT', 'ms') === 's' ? 's' : 'ms',
    codeField: e('CODE_FIELD'),
    // definitions.js opFields / opExtras / transform (the documented request shape) — on by default
    strictFields: e('STRICT_FIELDS', 'true') !== 'false',
    successCodes: csv(e('SUCCESS_CODES', '0,200')),
    existsCodes: csv(e('EXISTS_CODES')),               // register: "account already exists"
    rejectedCodes: csv(e('REJECTED_CODES')),           // money call definitely NOT executed
    notFoundCodes: csv(e('NOT_FOUND_CODES')),          // transferQuery: order does not exist
    memberMissingCodes: csv(e('MEMBER_MISSING_CODES')), // login: player not registered (e.g. new merchant) → register again
    transferSuccessStatuses: csv(e('TRANSFER_SUCCESS_STATUSES', 'success')),
    transferFailedStatuses: csv(e('TRANSFER_FAILED_STATUSES', 'failed,fail')),
    currency,
    currencyParam: e('CURRENCY_CODE') || currency, // value actually sent as "currency" (e.g. Panda: 1)
    rate,
    prefix: e('PREFIX', 'livo'),
    accountMinLength: num(e('ACCOUNT_MIN_LENGTH'), 8),
    sendPassword: e('SEND_PASSWORD', 'true') !== 'false',
    lang: e('LANG', 'en'),
    devicePc: e('DEVICE_PC', '1'),
    deviceMobile: e('DEVICE_MOBILE', '2'),
    launchMode: e('LAUNCH_MODE', 'redirect') === 'iframe' ? 'iframe' : 'redirect',
    returnUrl: e('RETURN_URL') || `${publicBase()}/games?from=${id}`,
    // single = Single Wallet (provider calls our /wallet-callback/<id>; no money is moved by transfer)
    walletMode: e('WALLET_MODE', 'transfer') === 'single' ? 'single' : 'transfer',
    autoTransfer: e('AUTO_TRANSFER', 'all') === 'none' ? 'none' : 'all',
    // DB Slots only: how our wallet-callback answers go back. The platform wants them AES-encrypted
    // like its requests (default); DB_SLOTS_CALLBACK_RESPONSE=plain sends plain JSON instead.
    callbackResponse: e('CALLBACK_RESPONSE', 'encrypted') === 'plain' ? 'plain' : 'encrypted',
    minTransfer: num(e('MIN_TRANSFER'), 1),
    maxTransfer: num(e('MAX_TRANSFER'), 0),
    timeoutMs: num(e('TIMEOUT_MS'), 30000),
    readRetries: num(e('READ_RETRIES'), 1),
    transferQueryDelayMs: num(e('TRANSFER_QUERY_DELAY_MS'), 30000),
    notFoundGraceMs: num(e('NOT_FOUND_GRACE_MS'), 120000),
    maxChecks: num(e('MAX_CHECKS'), 30),
    lobbyEnabled: e('LOBBY_ENABLED', 'true') !== 'false',
    lobbyName: e('LOBBY_NAME', def.lobbyName),
    lobbyThumbnail: e('LOBBY_THUMBNAIL') || null,
    games: e('GAMES'),
    betSyncEnabled: e('BET_SYNC_ENABLED', 'true') !== 'false',
    syncTimeFormat: e('SYNC_TIME_FORMAT', 'datetime').toLowerCase(),  // datetime | ms | s (bet-record window)
    syncMaxWindowMs: num(e('SYNC_MAX_WINDOW_MS'), 30 * 60 * 1000),
    syncLagMs: num(e('SYNC_LAG_MS'), 60 * 1000),
    syncOverlapMs: num(e('SYNC_OVERLAP_MS'), 60 * 1000),
    syncInitialLookbackMs: num(e('SYNC_INITIAL_LOOKBACK_MS'), 60 * 60 * 1000),
    syncPageSize: num(e('SYNC_PAGE_SIZE'), 200),
    syncMaxPages: num(e('SYNC_MAX_PAGES'), 30),
    betSettledStatuses: csv(e('BET_SETTLED_STATUSES', '1,settled')),
    betVoidStatuses: csv(e('BET_VOID_STATUSES', '2,cancel,cancelled,void')),
    providerTz: e('TZ', '+08:00'),
    logCalls: e('LOG_CALLS', 'true') !== 'false',
    paths,
    fields
  };
}

/** Human-readable problems that keep the provider switched off. Empty = usable. */
function configProblems(cfg) {
  const p = [];
  const P = cfg.envPrefix;
  if (!/^https?:\/\//.test(cfg.apiUrl)) p.push(`${P}_API_URL missing or not a URL`);
  if (!cfg.merchantCode) p.push(`${P}_MERCHANT_CODE missing`);
  if (!cfg.secretKey) p.push(`${P}_MD5_KEY (or ${P}_SECRET_KEY) missing`);
  if ((defs.PARENT_CODES[cfg.id] || []).includes(cfg.merchantCode)) {
    p.push(`${P}_MERCHANT_CODE ${cfg.merchantCode} is the parent/channel code — use the sub-merchant code`);
  }
  if (!SIGN_MODES.includes(cfg.signMode)) p.push(`${P}_SIGN_MODE must be one of ${SIGN_MODES.join(', ')}`);
  if (cfg.signMode === 'md5-double' && !cfg.signFields.length) p.push(`${P}_SIGN_FIELDS required for md5-double`);
  if (cfg.signMode === 'slots-aes') {
    if (Buffer.byteLength(cfg.secretKey || '', 'utf8') !== 16) p.push(`${P}_SECRET_KEY must be the 16-character key from the back office`);
    if (Buffer.byteLength(cfg.aesIv || '', 'utf8') !== 16) p.push(`${P}_AES_IV (16 characters, given by the platform) missing`);
  }
  if (cfg.signMode === 'aes-md5-envelope') {
    if (![16, 24, 32].includes(Buffer.byteLength(cfg.secretKey || '', 'utf8'))) p.push(`${P}_SECRET_KEY must be 16, 24 or 32 characters for aes-md5-envelope`);
    if (cfg.aesMode === 'cbc' && Buffer.byteLength(cfg.aesIv || '', 'utf8') !== 16) p.push(`${P}_AES_IV must be 16 characters when ${P}_AES_MODE=cbc`);
  }
  if (!(Number.isFinite(cfg.rate) && cfg.rate > 0)) p.push(`${P}_RATE required when ${P}_CURRENCY is not BDT (provider units per 1 BDT)`);
  if (!/^[A-Za-z0-9]{0,10}$/.test(cfg.prefix)) p.push(`${P}_PREFIX must be 0–10 letters/digits`);
  for (const op of ['register', 'login', 'balance', 'deposit', 'withdraw']) {
    if (!cfg.paths[op]) p.push(`${P}_PATH_${op.toUpperCase()} missing`);
  }
  return p;
}

/** Non-blocking notes shown by the admin health check. */
function configWarnings(cfg) {
  const w = [];
  if (!cfg.signVerified) w.push(`Request format (paths, field names, ${cfg.envPrefix}_SIGN_MODE=${cfg.signMode}) not yet confirmed against the provider API document — set ${cfg.envPrefix}_SIGN_VERIFIED=true once a signed call succeeds.`);
  if (!cfg.paths.transferQuery) w.push('No transfer-query path: uncertain transfers can only be resolved by an admin.');
  if (!cfg.existsCodes.length) w.push(`${cfg.envPrefix}_EXISTS_CODES empty: a "player already exists" answer on register will be treated as an error.`);
  return w;
}

function isConfigured(cfg) { return configProblems(cfg).length === 0; }

module.exports = { readConfig, configProblems, configWarnings, isConfigured, SIGN_MODES };
