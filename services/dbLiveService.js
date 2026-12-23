// services/dbLiveService.js
// ---------------------------------------------------------------------------
// DB Live Casino (api.obothapi.com / api-data.obothapi.com) — public facade.
//
// Thin, intention-revealing API over:
//   services/liveCasinoService.js  wire protocol (AES + MD5 envelope, 22 interfaces,
//                                  retries, masked logging, currency conversion)
//   services/liveCasinoWallet.js   money orchestration for transfer mode
//   routes/dbLiveCallback.js       single-wallet callbacks (provider → us)
//
// Everything here takes our `user` row/session object ({ id, … }).
// ---------------------------------------------------------------------------

const api = require('./liveCasinoService');
const wallet = require('./liveCasinoWallet');
const { pool } = require('../db');
const { LiveApiError, userError } = require('../utils/liveErrorHandler');

const userId = (user) => {
  const id = Number(user && (user.id ?? user.userId ?? user));
  if (!Number.isInteger(id) || id <= 0) throw userError('Invalid user.', 400, 'BAD_USER');
  return id;
};

function walletMode() { return api.getConfig().walletMode; }

function publicBase() {
  try { return String(require('../utils/publicUrl').getBaseUrl()).replace(/\/+$/, ''); } catch (_) { return 'https://bet420.net'; }
}

function defaultReturnUrl() {
  const cfg = api.getConfig();
  if (cfg.backUrl) return cfg.backUrl;
  return `${publicBase()}/games?from=db-live`;
}

/** 1. Auto-register (idempotent). Username = DB_LIVE_PREFIX + zero-padded user id. */
async function createMember(user) {
  const { account } = await wallet.ensureAccount(userId(user));
  return { loginName: account.login_name, currency: api.getConfig().currency || null, created: true };
}

/**
 * 2. Launch. Creates the member on first launch. In transfer mode the main wallet is
 *    moved in first (DB_LIVE_AUTO_TRANSFER=all, or an explicit depositAmount).
 * @param {object} o { gameTypeId, tableId, isMobile, returnUrl, ip, depositAmount, idempotencyKey }
 *   gameTypeId: docs §6.4 (2001 classic baccarat, 2006 dragon tiger, 2007 roulette …); none = lobby
 */
async function launchGame(user, o = {}) {
  if (o.gameTypeId && o.tableId) throw userError('Send either tableId or gameTypeId, not both.', 400, 'TABLE_AND_GAME_TYPE');
  const deviceType = Number(o.isMobile ? (process.env.LIVE_DEVICE_TYPE_MOBILE || 2) : (process.env.LIVE_DEVICE_TYPE_PC || 1));
  const out = await wallet.launchGame({
    userId: userId(user),
    depositAmount: o.depositAmount,
    idempotencyKey: o.idempotencyKey,
    deviceType,
    lang: o.lang !== undefined ? Number(o.lang) || undefined : undefined,
    tableId: o.tableId || undefined,
    gameTypeId: o.gameTypeId || undefined,
    backurl: o.returnUrl || defaultReturnUrl(),
    ip: o.ip || undefined                     // §4.9 "透传玩家真实ip"
  });
  if (!out.url) throw new LiveApiError('BAD_RESPONSE', { method: 'forwardGame', providerMessage: 'no launch URL in response' });
  return { url: out.url, token: out.token, transfer: out.transfer, walletMode: walletMode() };
}

/** 3. Balance on DB Live, in BDT (null in single-wallet mode: our DB is the balance). */
async function getMemberBalance(user) {
  const account = await wallet.getAccount(userId(user));
  if (!account || !account.provider_created) return { balance: 0, providerBalance: 0, exists: false };
  const r = await api.getBalance({ loginName: account.login_name });
  const providerBalance = api.extractBalance(r.data);
  return { balance: providerBalance === null ? null : api.fromProvider(providerBalance), providerBalance, exists: true };
}

/**
 * 4a. Transfer wallet move. direction 'IN' (main → DB Live) | 'OUT' (DB Live → main).
 *     amount is BDT ('all' allowed for OUT). orderId becomes the provider transferNo.
 */
async function transferBalance(user, amount, direction, orderId) {
  const dir = String(direction || '').toUpperCase();
  const id = userId(user);
  if (dir === 'IN') {
    const r = await wallet.depositToLive({ userId: id, amount, transferNo: orderId || null, idempotencyKey: orderId ? `order:${orderId}` : null, source: 'manual' });
    return wallet.publicTransfer(r.transfer);
  }
  if (dir === 'OUT') {
    const r = await wallet.withdrawFromLive({ userId: id, amount: amount ?? 'all', transferNo: orderId || null, idempotencyKey: orderId ? `order:${orderId}` : null, source: 'manual' });
    return r.nothingToWithdraw ? { status: 'nothing_to_withdraw', amount: 0 } : wallet.publicTransfer(r.transfer);
  }
  throw userError("direction must be 'IN' or 'OUT'.", 400, 'BAD_DIRECTION');
}

/** 4b. Order verification — re-checks unresolved orders with /transfer/v1 and settles them. */
async function checkTransferOrder(orderId) {
  const r = await pool.query('SELECT * FROM live_wallet_transfers WHERE transfer_no = $1', [String(orderId)]);
  if (!r.rows.length) throw userError('Order not found.', 404, 'NOT_FOUND');
  let t = r.rows[0];
  if (['pending', 'unknown', 'manual_review'].includes(t.status)) t = await wallet.resolveTransfer(t, { by: 'transfer_query' });
  return wallet.publicTransfer(t);
}

/** Sweep everything back (transfer mode) — on game exit / lobby / wallet page. */
async function sweep(user) {
  if (walletMode() === 'single') return { walletMode: 'single', swept: 0 };
  const account = await wallet.getAccount(userId(user));
  if (!account || !account.provider_created) return { swept: 0 };
  if (await require('./gameBalanceReturn').hasOpenBet('db-live', userId(user))) throw userError('You have an open bet at the table. The balance can be returned after it settles.', 409, 'OPEN_BETS');
  const out = await wallet.exitAndWithdrawAll(userId(user));
  if (out.nothingToWithdraw) return { swept: 0 };
  return { swept: out.transfer.status === 'success' ? Number(out.transfer.amount) : 0, transfer: wallet.publicTransfer(out.transfer) };
}

// ==================== admin health ====================

async function timed(fn) {
  const t0 = Date.now();
  try { const v = await fn(); return { ok: true, ms: Date.now() - t0, ...(v || {}) }; } catch (err) {
    return { ok: false, ms: Date.now() - t0, code: err.code || 'ERROR', error: err instanceof LiveApiError ? err.info.message : err.message, hint: hintFor(err.code) };
  }
}

function hintFor(code) {
  return {
    92222: 'Server IP is not whitelisted — send the egress IP below to DB Live.',
    93333: 'Sub-merchant is not active — check DB_LIVE_MERCHANT_CODE (must be the Standard Sub-Merchant, not 9JENAA).',
    93334: 'Sub-merchant has no secret key — generate it in Key Management.',
    93335: 'Domain does not exist — check DB_LIVE_API_URL.',
    97777: 'Decryption failed — DB_LIVE_SECRET_KEY / DB_LIVE_AES_MODE is wrong.',
    97778: 'Signature failed — DB_LIVE_MD5_KEY is wrong.',
    97779: 'Provider maintenance.',
    TIMEOUT: 'No answer — usually the IP is not whitelisted (connection dropped) or the URL is wrong.',
    NETWORK: 'Network error reaching the provider.'
  }[String(code)] || null;
}

// fallback when the ping fails: the IP the provider sees (via PROVIDER_PROXY_URL when set)
async function egressIp() {
  try { return await require('../utils/providerProxy').egressIp({ timeoutMs: 3000 }); } catch (_) { return null; }
}

async function health() {
  const cfg = api.getConfig();
  const problems = api.configProblems(cfg);

  // signature self-test with the configured keys (no network)
  let signature = { ok: false };
  try {
    const sample = { loginName: `${cfg.prefix}selftest`, timestamp: 1700000000000 };
    const { sourceJson, body } = api.buildRequestBody(sample, cfg);
    signature = {
      ok: api.aesDecrypt(body.params, cfg.aesKey, cfg) === sourceJson && /^[0-9A-F]{32}$/.test(body.signature),
      aes: `aes-${Buffer.byteLength(cfg.aesKey, 'utf8') * 8}-${cfg.aesMode}`,
      envelopeFields: Object.keys(body)
    };
  } catch (err) { signature = { ok: false, error: err.message }; }

  const ready = problems.length === 0;
  const [reachability, merchant, signedCall, dataApi] = await Promise.all([
    // §4.12 GET /api/merchant/ok answers "fine. your ip is x.x.x.x" — the IP DB Live must whitelist
    cfg.apiRoot ? timed(async () => { const p = await api.ping(); return { egressIp: p.ip, message: p.message }; }) : { ok: false, skipped: true },
    ready ? timed(async () => {
      const m = await api.checkMaintenance().catch((e) => {
        if (e.code === '97779') return { data: { maintenance: 1 } }; // §4.11 97779 = in maintenance, merchant itself is fine
        throw e;
      });
      const d = m.data;
      const flag = d && typeof d === 'object' ? (d.maintaince ?? d.maintenance ?? d.status) : d;
      return { active: true, maintenance: ['1', 'true'].includes(String(flag).toLowerCase()) };
    }) : { ok: false, skipped: true },
    // §4.15 cheap signed call: proves keys, merchant status and whitelist in one go
    ready ? timed(async () => { const r = await api.getAgentTableNumber(); return { tables: r.data }; }) : { ok: false, skipped: true },
    // §5.2 data host: a tiny window ending 60 s ago (the API refuses windows ending in the last 30 s)
    ready ? timed(async () => {
      const end = new Date(Date.now() - 60 * 1000);
      const r = await api.getBetHistoryRecords({ startTime: new Date(end.getTime() - 60 * 1000), endTime: end, pageIndex: 1 });
      return { records: api.extractPage(r.data).records.length };
    }) : { ok: false, skipped: true }
  ]);
  const ip = reachability.egressIp || await egressIp();

  const [unresolved, sync] = await Promise.all([
    pool.query(`SELECT status, COUNT(*)::int n FROM live_wallet_transfers WHERE status IN ('pending','unknown','manual_review') GROUP BY status`).then((r) => r.rows).catch(() => []),
    pool.query('SELECT key, cursor_time, last_run_at, last_status, last_message FROM live_sync_state').then((r) => r.rows).catch(() => [])
  ]);

  return {
    ok: ready && signature.ok && reachability.ok && merchant.ok && signedCall.ok && dataApi.ok,
    config: {
      apiUrl: cfg.apiRoot,
      dataUrl: cfg.dataApiRoot,
      merchantCode: cfg.merchantCode ? api.mask(cfg.merchantCode) : null,
      walletMode: cfg.walletMode,
      currency: cfg.currency || null,
      rate: Number.isFinite(cfg.rate) ? cfg.rate : null,
      prefix: cfg.prefix || null,
      apiVersion: cfg.apiVersion,
      problems,
      warnings: []
    },
    signature,
    reachability,
    merchant,
    signedCall,
    dataApi,
    egressIp: ip,
    callbackUrl: `${publicBase()}/wallet-callback/db-live`,
    // single wallet: register each of these in the DB Live back office (§4.1–§4.8)
    callbackUrls: cfg.walletMode === 'single'
      ? Object.fromEntries(require('./dbLiveSeamless').INTERFACES.map((n) => [n, `${publicBase()}/wallet-callback/db-live/${n}`]))
      : null,
    transfers: unresolved,
    sync
  };
}

module.exports = {
  createMember, launchGame, getMemberBalance, transferBalance, checkTransferOrder, sweep, health, walletMode
};
