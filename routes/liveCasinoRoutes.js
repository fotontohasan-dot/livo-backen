// routes/liveCasinoRoutes.js
// ---------------------------------------------------------------------------
// Live Casino (Live Client Dock API, transfer wallet) — mounted at /api/live-casino
//
// All user routes: session auth (isAuth → ban / self-exclusion / deleted checks),
// global CSRF (send the X-CSRF-Token header from <meta name="csrf-token">),
// per-user rate limit on money routes, optional `Idempotency-Key` header on
// deposit / withdraw / launch so double-clicks and client retries never move
// money twice.
//
//   GET  /status                     configured + maintenance flag (public)
//   POST /try-play                   demo URL (public)
//   GET  /balance                    main + live wallet          (Scenario 4)
//   POST /launch                     account → [deposit] → forwardGame (Scenario 1)
//   POST /fast-launch                fastGame/v1 3-in-1         (Scenario 2)
//   POST /deposit   { amount }       main → live
//   POST /withdraw  { amount|'all' } live → main                (Scenario 3)
//   POST /exit                       withdraw everything on game exit
//   GET  /transfers                  my recent transfers
//   GET  /transfers/:transferNo      one transfer (poll while status = unknown)
//   GET  /bets                       my bet history with decoded cards
//   /admin/*                         admin only (404 otherwise) — reconciliation & controls
// ---------------------------------------------------------------------------

const express = require('express');
const { requireRecentAdmin2FA } = require('../middleware/requireRecentAdmin2FA');
const { pool } = require('../db');
const { isAuth, isAdminOrNotFound } = require('../middleware/auth');
const { createLimiter, ipKeyGenerator } = require('../middleware/rateLimitFactory');
const api = require('../services/liveCasinoService');
const wallet = require('../services/liveCasinoWallet');
const dbLive = require('../services/dbLiveService');
const { sendLiveError, userError } = require('../utils/liveErrorHandler');
const { getClientIp } = require('../services/ipRules');

const { BAD_DEBT_COLS } = require('../utils/listColumns');
const { pickFields } = require('../utils/pickFields');
const badDebtRow = pickFields([...BAD_DEBT_COLS, 'username']);
const rebateRow = pickFields(['detail_id', 'user_id', 'login_name', 'activity_type', 'activity_id', 'activity_name', 'reward_amount', 'created_time', 'received_at']);
const betRow = pickFields(['bet_id', 'game_type_name', 'game_kind', 'table_code', 'round_no', 'bet_point', 'bet_amount', 'valid_bet_amount',
  'net_amount', 'payout_amount', 'bet_status', 'is_settled', 'is_void', 'card_info', 'parsed_result', 'bet_time', 'settle_time']);
const router = express.Router();

const moneyLimiter = createLimiter('live_casino_money', {
  windowMs: 60 * 1000,
  max: Number(process.env.LIVE_MONEY_RATE_PER_MIN) || 12,
  keyGenerator: (req) => (req.session && req.session.user ? `u_${req.session.user.id}` : ipKeyGenerator(req.ip)),
  handler: (req, res) => res.status(429).json({ success: false, code: 'RATE_LIMITED', error: 'Too many requests. Please slow down.' })
});

// ---------- helpers ----------

const uid = (req) => req.session.user.id;

function idemKey(req) {
  const k = req.get('Idempotency-Key') || (req.body && req.body.idempotencyKey);
  if (!k) return null;
  const s = String(k).trim();
  if (!/^[A-Za-z0-9_\-:.]{8,100}$/.test(s)) throw userError('Invalid Idempotency-Key.', 400, 'BAD_IDEMPOTENCY_KEY');
  return s;
}

function deviceType(req) {
  const asked = String((req.body && req.body.device) || req.query.device || '').toLowerCase();
  const mobile = asked ? asked === 'mobile' || asked === 'h5' : /Mobi|Android|iPhone|iPad/i.test(req.get('User-Agent') || '');
  return Number(mobile ? (process.env.LIVE_DEVICE_TYPE_MOBILE || 2) : (process.env.LIVE_DEVICE_TYPE_PC || 1));
}

function launchOptions(req) {
  const b = req.body || {};
  const o = { deviceType: deviceType(req) };
  if (b.lang !== undefined) o.lang = Number(b.lang) || undefined;
  if (b.tableId !== undefined && b.tableId !== '') o.tableId = String(b.tableId).slice(0, 50);
  if (b.gameTypeId !== undefined && b.gameTypeId !== '') o.gameTypeId = String(b.gameTypeId).slice(0, 50);
  if (o.tableId && o.gameTypeId) throw userError('Send either tableId or gameTypeId, not both.', 400, 'TABLE_AND_GAME_TYPE');
  return o;
}

const wrap = (fn) => async (req, res) => {
  try { await fn(req, res); } catch (err) {
    if (err && err.transfer) {
      // money call rejected by provider — tell the client the transfer outcome too
      return res.status(err.httpStatus || 400).json({ success: false, code: err.code, error: err.userMessage || req.t('common_something_went_wrong'), transfer: err.transfer });
    }
    // প্রোভাইডার/নেটওয়ার্ক/কনফিগ/সার্ভার সমস্যা → Telegram (services/gameAlerts.js)।
    // ইউজারের নিজের ভুল (expose) আর অ্যাকাউন্ট/ব্যালেন্স/প্যারামিটার/রেট-লিমিট নয়।
    const cat = err && err.info && err.info.category;
    if (!(err && err.expose) && !['account', 'finance', 'param', 'rate_limit'].includes(cat)) {
      const text = String((err && (err.providerMessage || err.message)) || '').replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ').trim();
      require('../services/gameAlerts').alert(/launch/.test(req.path) ? 'launch_failed' : 'api_error', 'db-live', {
        path: req.path, method: err && err.method, error: `${(err && err.code) || ''} ${text}`.trim().slice(0, 200)
      });
    }
    sendLiveError(res, err);
  }
};

function requireConfigured(req, res, next) {
  if (!api.isConfigured()) return res.status(503).json({ success: false, code: 'NOT_CONFIGURED', error: 'Live casino is not available.' });
  next();
}

// Admin switched DB Live off (Show in casino lobby = false): no new games. Balance / withdraw /
// sweep stay open so players can still take their money back.
function requireLobbyEnabled(req, res, next) {
  if (String(process.env.DB_LIVE_LOBBY_ENABLED || 'true') === 'false') {
    return res.status(503).json({ success: false, code: 'DISABLED', error: 'Live casino is not available.' });
  }
  next();
}

async function requireNotMaintenance(req, res, next) {
  const m = await wallet.getMaintenanceStatus();
  if (m.maintenance) return res.status(503).json({ success: false, code: '97779', maintenance: true, error: 'Live casino is under maintenance. Please try again later.' });
  next();
}

function transferStatusCode(t) {
  // 202 tells the client "accepted, outcome still being verified — poll /transfers/:no"
  return t && ['unknown', 'pending', 'manual_review'].includes(t.status) ? 202 : 200;
}

// ==================== public ====================

router.get('/status', wrap(async (req, res) => {
  if (!api.isConfigured()) return res.json({ success: true, configured: false, maintenance: false });
  const m = await wallet.getMaintenanceStatus();
  res.json({ success: true, configured: true, maintenance: !!m.maintenance, walletMode: api.getConfig().walletMode });
}));

router.post('/try-play', isAuth, requireConfigured, requireLobbyEnabled, requireNotMaintenance, wrap(async (req, res) => {
  // tryPlay is struck through in docs §1.1 (deprecated); kept for merchants that still have it enabled
  const r = await api.tryPlay({ deviceType: deviceType(req) });
  res.json({ success: true, ...api.extractLaunch(r.data) });
}));

// ==================== player ====================

const { arrivalLimiter, answerArrival } = require('../middleware/gameArrival');

router.use(['/balance', '/launch', '/fast-launch', '/deposit', '/withdraw', '/exit', '/sweep', '/arrived', '/transfers', '/bets'], isAuth);

router.get('/balance', requireConfigured, wrap(async (req, res) => {
  const b = await wallet.getBalances(uid(req));
  res.json({ success: true, ...b });
}));

router.post('/launch', requireConfigured, requireLobbyEnabled, requireNotMaintenance, moneyLimiter, wrap(async (req, res) => {
  const b = req.body || {};
  const o = launchOptions(req);
  const out = await dbLive.launchGame(req.session.user, {
    depositAmount: b.depositAmount, idempotencyKey: idemKey(req),
    isMobile: o.deviceType === Number(process.env.LIVE_DEVICE_TYPE_MOBILE || 2),
    tableId: o.tableId, gameTypeId: o.gameTypeId, ip: getClientIp(req)
  });
  if (out.walletMode !== 'single') require('../middleware/liveCasinoAutoSweep').markLaunched(req);
  res.json({ success: true, url: out.url, token: out.token, transfer: out.transfer, walletMode: out.walletMode });
}));

router.post('/fast-launch', requireConfigured, requireLobbyEnabled, requireNotMaintenance, moneyLimiter, wrap(async (req, res) => {
  const amount = req.body && req.body.amount;
  const { deviceType: dt, gameTypeId } = launchOptions(req);
  const out = await wallet.fastLaunch({ userId: uid(req), amount, idempotencyKey: idemKey(req), deviceType: dt, gameTypeId, ip: getClientIp(req) });
  if (!out.url) return res.status(502).json({ success: false, code: 'NO_URL', error: 'Could not open the game. Please try again.' });
  require('../middleware/liveCasinoAutoSweep').markLaunched(req);
  res.json({ success: true, url: out.url, token: out.token, transfer: out.transfer });
}));

router.post('/deposit', requireConfigured, requireLobbyEnabled, requireNotMaintenance, moneyLimiter, wrap(async (req, res) => {
  const amount = req.body && req.body.amount;
  if (amount === undefined) throw userError('amount is required.', 400, 'INVALID_AMOUNT');
  const { transfer, duplicate } = await wallet.depositToLive({ userId: uid(req), amount, idempotencyKey: idemKey(req), source: 'manual' });
  res.status(transferStatusCode(transfer)).json({ success: true, duplicate: !!duplicate, transfer: wallet.publicTransfer(transfer) });
}));

router.post('/withdraw', requireConfigured, moneyLimiter, wrap(async (req, res) => {
  const raw = req.body ? req.body.amount : undefined;
  const amount = raw === undefined || raw === null || raw === '' || raw === 'all' ? 'all' : raw;
  const out = await wallet.withdrawFromLive({ userId: uid(req), amount, idempotencyKey: idemKey(req), source: 'manual' });
  if (out.nothingToWithdraw) return res.json({ success: true, nothingToWithdraw: true, liveBalance: out.liveBalance });
  res.status(transferStatusCode(out.transfer)).json({ success: true, duplicate: !!out.duplicate, transfer: wallet.publicTransfer(out.transfer) });
}));

router.post('/exit', requireConfigured, moneyLimiter, wrap(async (req, res) => {
  const account = await wallet.getAccount(uid(req));
  if (!account || !account.provider_created) return res.json({ success: true, nothingToWithdraw: true });
  const out = await wallet.exitAndWithdrawAll(uid(req), { idempotencyKey: idemKey(req) });
  if (out.nothingToWithdraw) return res.json({ success: true, nothingToWithdraw: true, liveBalance: out.liveBalance });
  res.status(transferStatusCode(out.transfer)).json({ success: true, transfer: wallet.publicTransfer(out.transfer) });
}));

// The player is back on our site (sent by public/js/db-live-launcher.js on page load). Money moves
// only when services/gameBalanceReturn.js finds it safe; the answer never waits more than 2 s.
router.post('/arrived', requireConfigured, arrivalLimiter, wrap(async (req, res) => {
  res.json({ success: true, provider: 'db-live', ...(await answerArrival(uid(req), 'db-live')) });
}));

// Transfer mode: the player asked to pull the whole DB Live balance back now.
// Cheap no-op in single-wallet mode or when the player never launched.
router.post('/sweep', requireConfigured, moneyLimiter, wrap(async (req, res) => {
  const out = await dbLive.sweep(req.session.user);
  res.status(out.transfer ? transferStatusCode(out.transfer) : 200).json({ success: true, ...out });
}));

router.get('/transfers', wrap(async (req, res) => {
  const limit = Math.min(Number(req.query.limit) || 20, 100);
  const r = await pool.query(
    'SELECT id, transfer_no, direction, amount, status, provider_code, created_at, resolved_at FROM live_wallet_transfers WHERE user_id = $1 ORDER BY created_at DESC LIMIT $2',
    [uid(req), limit]
  );
  res.json({ success: true, transfers: r.rows.map(wallet.publicTransfer) });
}));

router.get('/transfers/:transferNo', wrap(async (req, res) => {
  const r = await pool.query('SELECT id, transfer_no, direction, amount, status, provider_code, created_at, resolved_at FROM live_wallet_transfers WHERE user_id = $1 AND transfer_no = $2', [uid(req), String(req.params.transferNo)]);
  if (!r.rows.length) throw userError('Transfer not found.', 404, 'NOT_FOUND');
  res.json({ success: true, transfer: wallet.publicTransfer(r.rows[0]) });
}));

router.get('/bets', wrap(async (req, res) => {
  const limit = Math.min(Number(req.query.limit) || 20, 100);
  const page = Math.max(Number(req.query.page) || 1, 1);
  const r = await pool.query(
    `SELECT bet_id, game_type_name, game_kind, table_code, round_no, bet_point, bet_amount, valid_bet_amount,
            net_amount, payout_amount, bet_status, is_settled, is_void, card_info, parsed_result, bet_time, settle_time
       FROM live_bet_records WHERE user_id = $1 ORDER BY bet_time DESC NULLS LAST, id DESC LIMIT $2 OFFSET $3`,
    [uid(req), limit, (page - 1) * limit]
  );
  res.json({ success: true, page, bets: r.rows.map(betRow) });
}));

// ==================== admin ====================

const admin = express.Router();
// JSON 404 for non-admins (isAdmin would answer with an HTML redirect here because
// req.path inside this router no longer contains '/api/').
admin.use(isAdminOrNotFound);
admin.use(require('../services/rbac').requirePermission('games_manage'));
const adminId = (req) => req.session.user.id;

admin.get('/transfers', wrap(async (req, res) => {
  const status = req.query.status ? String(req.query.status) : null;
  const r = await pool.query(
    `SELECT t.id, t.transfer_no, t.user_id, t.login_name, t.direction, t.amount, t.provider_amount, t.status, t.source, t.local_debited,
            t.local_credited, t.provider_code, t.provider_message, t.check_attempts, t.last_checked_at, t.resolved_at, t.resolved_by, t.created_at, t.updated_at, u.username
       FROM live_wallet_transfers t JOIN users u ON u.id = t.user_id
      WHERE ($1::text IS NULL OR t.status = $1) ORDER BY t.created_at DESC LIMIT 200`,
    [status]
  );
  res.json({ success: true, transfers: r.rows.map(wallet.adminTransfer) });
}));

admin.post('/transfers/:id/recheck', requireRecentAdmin2FA, requireConfigured, wrap(async (req, res) => {
  const t = await wallet.resolveTransfer(Number(req.params.id), { by: `admin:${adminId(req)}` });
  if (!t) throw userError('Transfer not found.', 404, 'NOT_FOUND');
  res.json({ success: true, transfer: wallet.adminTransfer(t) });
}));

admin.post('/transfers/:id/resolve', requireRecentAdmin2FA, wrap(async (req, res) => {
  const outcome = String((req.body && req.body.outcome) || '');
  const t = await wallet.adminResolve(Number(req.params.id), outcome, adminId(req));
  try {
    await pool.query(
      `INSERT INTO admin_logs (admin_id, admin_username, action_type, details, ip_address) VALUES ($1, $2, 'live_casino_transfer_resolve', $3, $4)`,
      [adminId(req), req.session.user.username || null, JSON.stringify({ transferId: Number(req.params.id), outcome }), req.ip]
    );
  } catch (_) { /* audit table shape differs → non-blocking */ }
  res.json({ success: true, transfer: wallet.adminTransfer(t) });
}));

async function accountOf(userId) {
  const a = await wallet.getAccount(Number(userId));
  if (!a) throw userError('User has no live casino account.', 404, 'NO_ACCOUNT');
  return a;
}

admin.post('/users/:userId/bet-status', requireConfigured, wrap(async (req, res) => {
  const a = await accountOf(req.params.userId);
  const enabled = !!(req.body && (req.body.enabled === true || req.body.enabled === 'true' || req.body.enabled === 1));
  await api.setBetStatus({ loginName: a.login_name, allow: enabled }); // §4.7 enabled: 0 = allow, 1 = ban
  await pool.query('UPDATE live_casino_accounts SET bet_enabled = $2, updated_at = NOW() WHERE id = $1', [a.id, enabled]);
  res.json({ success: true, betEnabled: enabled });
}));

admin.post('/users/:userId/kick', requireConfigured, wrap(async (req, res) => {
  const a = await accountOf(req.params.userId);
  const tableId = req.body && req.body.tableId ? Number(req.body.tableId) : undefined;
  await api.forceLeaveTable({ loginName: a.login_name, tableId });
  res.json({ success: true });
}));

admin.post('/users/:userId/bet-limit', requireConfigured, wrap(async (req, res) => {
  const a = await accountOf(req.params.userId);
  const oddType = String((req.body && req.body.oddType) || '').trim();
  if (!/^\d{1,10}$/.test(oddType)) throw userError('oddType must be numeric.', 400, 'BAD_ODD_TYPE');
  // betLimit is struck through in docs §1.1 — prefer the back-office default limit (API v2)
  await api.setBetLimit({ loginName: a.login_name, oddType });
  await pool.query('UPDATE live_casino_accounts SET odd_type = $2, updated_at = NOW() WHERE id = $1', [a.id, oddType]);
  res.json({ success: true, oddType });
}));

admin.get('/ping', requireConfigured, wrap(async (req, res) => {
  const t0 = Date.now();
  await api.ping();
  res.json({ success: true, ms: Date.now() - t0 });
}));

admin.get('/reports/agent', requireConfigured, wrap(async (req, res) => {
  const day = req.query.date || new Date(Date.now() - 86400000);
  const r = await api.getAgentReport({ startDate: req.query.startDate || day, endDate: req.query.endDate || day, pageIndex: Number(req.query.page) || 1 });
  res.json({ success: true, data: r.data });
}));

admin.get('/reports/player', requireConfigured, wrap(async (req, res) => {
  const day = req.query.date || new Date(Date.now() - 86400000);
  const r = await api.getPlayerReport({ startDate: req.query.startDate || day, endDate: req.query.endDate || day, pageIndex: Number(req.query.page) || 1 });
  res.json({ success: true, data: r.data });
}));

admin.get('/online-users', requireConfigured, wrap(async (req, res) => {
  const r = await api.getOnlineUsers({ pageIndex: Number(req.query.page) || 1 });
  res.json({ success: true, data: r.data });
}));

admin.get('/account-changes', requireConfigured, wrap(async (req, res) => {
  const end = req.query.end ? String(req.query.end) : new Date();
  const start = req.query.start ? String(req.query.start) : new Date(Date.now() - 60 * 60 * 1000);
  const r = await api.getMatchAccountChanges({ startTime: start, endTime: end, pageIndex: Number(req.query.page) || 1 });
  res.json({ success: true, data: r.data });
}));

// ---- docs §4.15 / §5.6–5.13 ----
const timeWindow = (req, defMinutes = 30) => {
  const end = req.query.end ? String(req.query.end) : new Date(Date.now() - 60 * 1000);
  const start = req.query.start ? String(req.query.start) : new Date(Date.now() - (defMinutes + 1) * 60 * 1000);
  return { startTime: start, endTime: end, pageIndex: Number(req.query.page) || 1 };
};
admin.get('/table-count', requireConfigured, wrap(async (req, res) => {
  const r = await api.getAgentTableNumber();
  res.json({ success: true, data: r.data });
}));
admin.get('/activity-records', requireConfigured, wrap(async (req, res) => {
  const r = await api.getActivityRecords({ ...timeWindow(req), activityType: req.query.activityType ? Number(req.query.activityType) : undefined });
  res.json({ success: true, data: r.data });
}));
admin.get('/tips', requireConfigured, wrap(async (req, res) => {
  const r = await api.getTipRecords(timeWindow(req));
  res.json({ success: true, data: r.data });
}));
admin.get('/abnormal-bets', requireConfigured, wrap(async (req, res) => {
  const q = req.query;
  if (!q.id && !q.roundNo) throw userError('id or roundNo is required.', 400, 'BAD_REQUEST');
  const r = await api.getAbnormalBets({ id: q.id ? Number(q.id) : undefined, roundNo: q.roundNo, pageIndex: Number(q.page) || 1 });
  res.json({ success: true, data: r.data });
}));
admin.get('/users/:userId/online', requireConfigured, wrap(async (req, res) => {
  const a = await accountOf(req.params.userId);
  const r = await api.getPlayerOnline({ loginName: a.login_name });
  res.json({ success: true, data: r.data });
}));
admin.get('/good-road-tables', requireConfigured, wrap(async (req, res) => {
  const r = await api.getGoodRoadTables({ goodRoadTypes: req.query.types ? String(req.query.types) : undefined });
  res.json({ success: true, data: r.data });
}));
admin.get('/anchors', requireConfigured, wrap(async (req, res) => {
  const r = await api.getLives({ pageIndex: Number(req.query.page) || 1, pageSize: Math.min(Number(req.query.size) || 10, 50) });
  res.json({ success: true, data: r.data });
}));

admin.post('/sync-now', requireConfigured, wrap(async (req, res) => {
  const w = require('../workers/dbLiveBetSync');
  const transfers = await w.resolvePendingTransfers();
  const bets = await w.syncBetRecords();
  const effects = await w.applyBetEffects();
  res.json({ success: true, transfers, bets, effects });
}));

// ---- single wallet: bad debts (§4.5) and activity rebate records (§4.8) ----

admin.get('/bad-debts', wrap(async (req, res) => {
  const status = req.query.status ? String(req.query.status) : 'open';
  const r = await pool.query(
    `SELECT ${BAD_DEBT_COLS.map((c) => `d.${c}`).join(', ')}, u.username FROM live_bad_debts d LEFT JOIN users u ON u.id = d.user_id
      WHERE ($1 = 'all' OR d.status = $1) ORDER BY d.created_at DESC LIMIT 200`,
    [status]
  );
  res.json({ success: true, badDebts: r.rows.map(badDebtRow) });
}));

admin.post('/bad-debts/:id/resolve', requireRecentAdmin2FA, wrap(async (req, res) => {
  const status = String((req.body && req.body.status) || '');
  if (!['recovered', 'written_off'].includes(status)) throw userError('status must be recovered or written_off.', 400, 'BAD_STATUS');
  const note = req.body && req.body.note ? String(req.body.note).slice(0, 500) : null;
  const r = await pool.query(
    `UPDATE live_bad_debts SET status = $2, note = $3, resolved_at = NOW() WHERE id = $1 AND status = 'open' RETURNING ${BAD_DEBT_COLS.join(', ')}`,
    [Number(req.params.id), status, note]
  );
  if (!r.rows.length) throw userError('Open bad debt not found.', 404, 'NOT_FOUND');
  try {
    await pool.query(
      `INSERT INTO admin_logs (admin_id, admin_username, action_type, details, ip_address) VALUES ($1, $2, 'live_casino_bad_debt_resolve', $3, $4)`,
      [adminId(req), req.session.user.username || null, JSON.stringify({ badDebtId: Number(req.params.id), status, note }), req.ip]
    );
  } catch (_) { /* audit table shape differs → non-blocking */ }
  res.json({ success: true, badDebt: badDebtRow(r.rows[0]) });
}));

admin.get('/activity-rebates', wrap(async (req, res) => {
  const r = await pool.query(
    `SELECT detail_id, user_id, login_name, activity_type, activity_id, activity_name, reward_amount, created_time, received_at
       FROM live_activity_rebates ORDER BY received_at DESC LIMIT 200`
  );
  res.json({ success: true, rebates: r.rows.map(rebateRow) });
}));

router.use('/admin', admin);

module.exports = router;
