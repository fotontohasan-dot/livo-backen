// services/dbGaming/index.js
// ---------------------------------------------------------------------------
// DB Gaming facade — Panda Sports, DB eSports, DB Slots (Duobao Electronics).
//
//   launchGame(provider, user, opts)  register (once) → move main wallet in → game URL
//   sweep(provider, user)              bring the whole provider balance back (lobby return)
//   sweepAll(user)                     same for every configured provider
//   balances(user)                     per-provider balances
//   health(provider)                   admin: config, signature self-test, reachability, egress IP
//   resolvePendingTransfers()          worker: verify uncertain transfers
//   syncBetRecords() / applyBetEffects()  worker: settled bets → turnover/VIP/cashback
// ---------------------------------------------------------------------------

const { pool } = require('../../db');
const defs = require('./definitions');
const { readConfig, configProblems, configWarnings, isConfigured } = require('./config');
const client = require('./client');
const signer = require('./signer');
const wallet = require('./wallet');
const { withMoveLock } = require('../walletMoveLock');

const { DbgApiError, DbgUserError } = client;

function assertProvider(provider) {
  if (!defs.get(provider)) throw new DbgUserError('Unknown game provider.', 404, 'UNKNOWN_PROVIDER');
  const cfg = readConfig(provider);
  if (!isConfigured(cfg)) throw new DbgUserError('This game is not available right now.', 503, 'NOT_CONFIGURED');
  return cfg;
}

const uid = (user) => {
  const id = Number(user && (user.id ?? user));
  if (!Number.isInteger(id) || id <= 0) throw new DbgUserError('Invalid user.', 400, 'BAD_USER');
  return id;
};

function configuredProviders() {
  return defs.IDS.filter((id) => isConfigured(readConfig(id)));
}

/**
 * @param {object} o { gameId, isMobile, ip, lang, depositAmount, idempotencyKey, callImpl }
 */
async function launchGame(provider, user, o = {}) {
  const cfg = assertProvider(provider);
  const userId = uid(user);
  const callImpl = o.callImpl || client.call;
  if (cfg.signMode === 'slots-aes') {
    // DB Slots: its own envelope; launching also creates the player (no register call)
    const noRegister = async () => ({ code: 'OK', data: {}, raw: {} });
    const { account, password } = await wallet.ensureAccount(provider, userId, { cfg, callImpl: noRegister });
    const slotsApi = require('./slotsApi');
    try {
      const url = await slotsApi.launch(cfg, {
        memberId: account.login_name, password, ip: o.ip, gameId: o.gameId, isMobile: o.isMobile, userAgent: o.userAgent
      }, { fetchImpl: o.fetchImpl });
      return { url, transfer: null, launchMode: cfg.launchMode };
    } catch (err) {
      throw new DbgApiError(err.code || 'BAD_RESPONSE', { provider, op: 'login', providerMessage: err.providerMessage || err.message });
    }
  }
  const { account, password } = await wallet.ensureAccount(provider, userId, { cfg, callImpl });

  // transfer wallet: move money in before opening the game
  // (Single Wallet: the provider debits/credits us by callback — never transfer)
  let transfer = null;
  const amount = cfg.walletMode === 'single' ? undefined : o.depositAmount;
  if (cfg.walletMode !== 'single') await require('../gameBalanceReturn').markLaunched(userId, provider);
  if (amount === undefined && cfg.autoTransfer === 'all' && cfg.walletMode !== 'single') {
    // the amount is read under the same lock, so a return that is just finishing is counted once
    transfer = await withMoveLock(userId, async () => {
      const u = await pool.query('SELECT coins FROM users WHERE id = $1', [userId]);
      const main = Math.floor(Number(u.rows[0] ? u.rows[0].coins : 0) * 100) / 100;
      if (!(main >= cfg.minTransfer)) return null;          // nothing worth moving
      const out = await wallet.deposit(provider, { userId, amount: main, idempotencyKey: o.idempotencyKey || null, source: 'game_entry', callImpl, locked: true });
      return wallet.publicTransfer(out.transfer);
    }, { busy: wallet.moveBusy });
  }
  if (amount !== undefined && amount !== null && Number(amount) > 0) {
    const out = await wallet.deposit(provider, { userId, amount, idempotencyKey: o.idempotencyKey || null, source: 'game_entry', callImpl });
    transfer = wallet.publicTransfer(out.transfer);
  }

  const login = (acc, pwd) => callImpl(cfg, 'login', {
    account: acc.login_name,
    ...(cfg.sendPassword && pwd ? { password: pwd } : {}),
    currency: cfg.currencyParam,
    gameId: o.gameId && o.gameId !== 'lobby' ? o.gameId : undefined,
    lang: launchLang(provider, o.lang || cfg.lang),
    device: o.isMobile ? cfg.deviceMobile : cfg.devicePc,
    ip: o.ip || undefined,
    returnUrl: cfg.returnUrl
  });
  let r;
  try {
    r = await login(account, password);
  } catch (err) {
    // registered on another merchant (test → production): the provider no longer knows the
    // player. Register again and retry the login once.
    if (!(err instanceof DbgApiError) || !cfg.memberMissingCodes.includes(err.code)) throw err;
    await pool.query('UPDATE dbg_accounts SET provider_created = false, updated_at = NOW() WHERE id = $1', [account.id]);
    const again = await wallet.ensureAccount(provider, userId, { cfg, callImpl });
    r = await login(again.account, again.password);
  }
  const url = client.extractLaunchUrl(r.data, { mobile: !!o.isMobile }) || client.extractLaunchUrl(r.raw, { mobile: !!o.isMobile });
  if (!url) throw new DbgApiError('BAD_RESPONSE', { provider, op: 'login', providerMessage: 'no game URL in response' });
  return { url, transfer, launchMode: cfg.launchMode };
}

// Languages a provider's game page knows. Anything else (our 'bn') falls back to English —
// Panda shows Chinese for a language it does not know.
const PROVIDER_LANGS = {
  'panda-sports': ['zh', 'en', 'vi', 'tw', 'th', 'ms', 'ad', 'mya', 'pt', 'es']
};
function launchLang(provider, lang) {
  const list = PROVIDER_LANGS[provider];
  const l = String(lang || '').toLowerCase();
  if (!list) return lang;
  return list.includes(l) ? l : 'en';
}

async function sweep(provider, user, { callImpl } = {}) {
  const cfg = assertProvider(provider);
  if (cfg.walletMode === 'single') return { provider, swept: 0, transfer: null }; // money never left the site
  if (await require('../gameBalanceReturn').hasOpenBet(provider, uid(user))) throw new DbgUserError('You have an open bet in this game. The balance can be returned after it settles.', 409, 'OPEN_BETS');
  const out = await wallet.withdraw(provider, { userId: uid(user), amount: 'all', source: 'exit', ...(callImpl ? { callImpl } : {}) });
  if (out.nothingToWithdraw || !out.transfer) return { provider, swept: 0, transfer: null };
  return { provider, swept: out.transfer.status === 'success' ? Number(out.transfer.amount) : 0, transfer: wallet.publicTransfer(out.transfer) };
}

/** Sweep every configured provider the player has an account on. Errors are reported, never thrown. */
async function sweepAll(user) {
  const userId = uid(user);
  const accounts = await pool.query('SELECT provider FROM dbg_accounts WHERE user_id = $1 AND provider_created = true', [userId]);
  const configured = new Set(configuredProviders());
  const results = [];
  for (const { provider } of accounts.rows) {
    if (!configured.has(provider) || readConfig(provider).walletMode === 'single') continue;
    try { results.push(await sweep(provider, userId)); } catch (err) {
      results.push({ provider, swept: 0, error: err.code || 'ERROR' });
    }
  }
  return { swept: results.reduce((s, r) => s + (r.swept || 0), 0), results };
}

async function balances(user) {
  const userId = uid(user);
  const rows = (await pool.query('SELECT * FROM dbg_accounts WHERE user_id = $1', [userId])).rows;
  const out = [];
  for (const a of rows) {
    const cfg = readConfig(a.provider);
    if (!isConfigured(cfg) || !a.provider_created || cfg.walletMode === 'single') continue;
    try {
      const bal = await wallet.providerBalance(a.provider, a, { cfg });
      out.push({ provider: a.provider, balance: wallet.fromProvider(bal, cfg) });
    } catch (err) {
      out.push({ provider: a.provider, balance: a.last_known_balance === null ? null : Number(a.last_known_balance), stale: true });
    }
  }
  const pending = await pool.query(
    `SELECT provider, direction, COALESCE(SUM(amount),0)::float AS amount FROM dbg_transfers
      WHERE user_id = $1 AND status IN ('pending','unknown','manual_review') GROUP BY provider, direction`, [userId]);
  return { providers: out, pending: pending.rows };
}

// ==================== admin health ====================

async function timed(fn) {
  const t0 = Date.now();
  try { const v = await fn(); return { ok: true, ms: Date.now() - t0, ...(v || {}) }; } catch (err) {
    return { ok: false, ms: Date.now() - t0, code: err.code || 'ERROR', error: err.providerMessage || err.message };
  }
}

async function egressIp() {
  try {
    const { fetchWithTimeout } = require('../../utils/httpClient');
    const r = await fetchWithTimeout('https://api.ipify.org?format=json', {}, 3000);
    return (await r.json()).ip || null;
  } catch (_) { return null; }
}

async function health(provider) {
  if (!defs.get(provider)) throw new DbgUserError('Unknown game provider.', 404, 'UNKNOWN_PROVIDER');
  const cfg = readConfig(provider);
  const problems = configProblems(cfg);
  const ready = problems.length === 0;

  // what a register call would look like (secrets masked) — compare with the API document
  let sampleRequest = null;
  let signature = { ok: false };
  if (cfg.secretKey && cfg.paths.register) {
    try {
      const req = client.buildRequest(cfg, 'register', { account: wallet.loginNameFor(1, cfg), currency: cfg.currencyParam, timestamp: 1700000000000 });
      // GET providers (eSports) carry the parameters in the query string, not in a body
      const raw = req.body !== undefined ? String(req.body) : (req.url.split('?')[1] || '');
      const body = raw.startsWith('{') ? JSON.parse(raw) : Object.fromEntries(new URLSearchParams(raw));
      for (const k of Object.keys(body)) if (/sign|signature|params/i.test(k)) body[k] = `${String(body[k]).slice(0, 6)}…`;
      sampleRequest = { url: req.url.split('?')[0], method: req.method, contentType: req.headers['Content-Type'], body };
      signature = cfg.signMode === 'aes-md5-envelope'
        ? { ok: signer.aesDecrypt(JSON.parse(req.body).params, cfg) === req.sourceJson, mode: cfg.signMode }
        : { ok: true, mode: cfg.signMode, field: cfg.signField, case: cfg.signCase };
    } catch (err) { signature = { ok: false, error: err.message }; }
  }

  // cheapest signed call: the provider's probe (if defined) else balance, for a player that may
  // not exist — any answer from the provider's business layer (even "player not found") proves
  // URL, IP whitelist and signature
  const probeOp = cfg.paths.probe ? 'probe' : 'balance';
  const signedCall = ready
    ? await timed(async () => {
      try {
        await client.call(cfg, probeOp, { account: wallet.loginNameFor(1, cfg), currency: cfg.currencyParam });
        return { answer: 'success' };
      } catch (err) {
        if (err instanceof DbgApiError && !['TIMEOUT', 'NETWORK', 'HTTP_5XX', 'BAD_RESPONSE'].includes(err.code) && !/^HTTP_/.test(err.code)) {
          return { answer: `business code ${err.code}`, message: err.providerMessage };
        }
        throw err;
      }
    })
    : { ok: false, skipped: true };

  const [ip, unresolved, sync] = await Promise.all([
    egressIp(),
    pool.query(`SELECT status, COUNT(*)::int n FROM dbg_transfers WHERE provider = $1 AND status IN ('pending','unknown','manual_review') GROUP BY status`, [provider]).then((r) => r.rows).catch(() => []),
    pool.query('SELECT cursor_time, last_run_at, last_status, last_message FROM dbg_sync_state WHERE provider = $1', [provider]).then((r) => r.rows[0] || null).catch(() => null)
  ]);

  return {
    ok: ready && signature.ok && signedCall.ok,
    provider,
    label: cfg.label,
    config: {
      apiUrl: cfg.apiUrl || null,
      dataUrl: cfg.dataUrl || null,
      backendUrl: cfg.backendUrl || null,
      merchantCode: cfg.merchantCode ? client.mask(cfg.merchantCode) : null,
      currency: cfg.currency, currencyParam: cfg.currencyParam,
      rate: cfg.rate,
      prefix: cfg.prefix,
      signMode: cfg.signMode,
      signVerified: cfg.signVerified,
      paths: cfg.paths,
      fields: cfg.fields,
      problems,
      warnings: configWarnings(cfg)
    },
    signature,
    sampleRequest,
    signedCall,
    egressIp: ip,
    returnUrl: cfg.returnUrl,
    transfers: unresolved,
    sync
  };
}

// ==================== workers ====================

async function resolvePendingTransfers({ limit = 50 } = {}) {
  const configured = configuredProviders();
  if (!configured.length) return { skipped: true, reason: 'not_configured' };
  const rows = (await pool.query(
    `SELECT * FROM dbg_transfers
      WHERE provider = ANY($1)
        AND (status = 'unknown' OR (status = 'pending' AND created_at < NOW() - INTERVAL '2 minutes'))
        AND (next_check_at IS NULL OR next_check_at <= NOW())
      ORDER BY next_check_at NULLS FIRST LIMIT $2`,
    [configured, limit]
  )).rows;
  const out = { checked: 0, success: 0, failed: 0, refunded: 0, unknown: 0, manual_review: 0 };
  for (const t of rows) {
    out.checked++;
    try {
      const r = await wallet.resolveTransfer(t, { by: 'worker' });
      const s = r ? r.status : 'unknown';
      out[s] = (out[s] || 0) + 1;
    } catch (err) {
      out.unknown++;
      console.error(`[db-gaming] resolve ${t.transfer_no} failed:`, err.message);
    }
  }
  return out;
}

module.exports = {
  launchLang,
  launchGame, sweep, sweepAll, balances, health, resolvePendingTransfers,
  configuredProviders, readConfig, isConfigured, DbgApiError, DbgUserError
};
