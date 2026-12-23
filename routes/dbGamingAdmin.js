// routes/dbGamingAdmin.js — mounted at /api/admin/db-gaming behind isAdminOrNotFound (app.js)
//
//   GET  /status                         every provider: configured? problems, warnings
//   GET  /:provider/health               config, signature self-test, masked sample request,
//                                        signed test call, server egress IP (for whitelisting),
//                                        unresolved transfers, bet-sync cursor
//   GET  /transfers?status=unknown       transfers that need attention
//   POST /transfers/:id/check            re-run the transfer query now
//   POST /transfers/:id/resolve          { outcome: 'success' | 'failed' }  manual decision
//   GET  /db-slots/orders-probe?minutes= DB Slots বেট-রেকর্ড API-র আসল উত্তরের গঠন (কোন ঘরে কী আসে) —
//                                        sync "0 records" দিলে কারণ খোঁজার জন্য; শুধু পড়ে, কিছু লেখে না
const express = require('express');
const { providerErrorText } = require('../utils/safeError');
const { requireRecentAdmin2FA } = require('../middleware/requireRecentAdmin2FA');
const { pool } = require('../db');
const dbGaming = require('../services/dbGaming');
const defs = require('../services/dbGaming/definitions');
const { readConfig, configProblems, configWarnings } = require('../services/dbGaming/config');
const wallet = require('../services/dbGaming/wallet');
const { sendError } = require('./dbGaming');

const router = express.Router();
const wrap = (fn) => (req, res) => Promise.resolve(fn(req, res)).catch((err) => sendError(res, err));

router.get('/status', (req, res) => {
  res.json({
    success: true,
    providers: defs.IDS.map((id) => {
      const cfg = readConfig(id);
      const problems = configProblems(cfg);
      return { id, label: cfg.label, configured: problems.length === 0, problems, warnings: configWarnings(cfg) };
    })
  });
});

// ক্যাসিনো খেলার হিসাব (টার্নওভার, VIP, ক্যাশব্যাক, কমিশন…) আসলে গোনা হচ্ছে কিনা — গত ২৪ ঘণ্টা।
// DB Slots / eSports / Panda / Live-এর হিসাব প্রোভাইডারের বাজির তালিকা টেনে (sync) আসে; ওয়ালেটে বাজি
// আছে অথচ sync-এ কিছু নেই মানে হিসাব গোনা হচ্ছে না। Scorpio-র হিসাব ওয়ালেট থেকেই (কিউ)।
const PT_TO_SYNC = { db_slots: 'db-slots', db_esports: 'db-esports', panda_sports: 'panda-sports' };
router.get('/casino-effects-check', wrap(async (req, res) => {
  const q = (sql, p) => pool.query(sql, p).then((r) => r.rows).catch(() => []);
  const wallet = await q(
    `SELECT provider, COUNT(*)::int AS bets, COALESCE(SUM(amount), 0)::numeric AS amount
       FROM provider_transactions
      WHERE type IN ('debit','bet') AND status NOT IN ('cancelled','rolled_back') AND created_at > NOW() - INTERVAL '24 hours'
      GROUP BY provider`);
  const dbg = await q(
    `SELECT provider, COUNT(*)::int AS records, COUNT(*) FILTER (WHERE effects_applied_at IS NOT NULL)::int AS counted,
            COUNT(*) FILTER (WHERE is_settled)::int AS settled, COUNT(*) FILTER (WHERE NOT is_settled)::int AS pending,
            COUNT(*) FILTER (WHERE user_id IS NULL)::int AS "noUser"
       FROM dbg_bet_records WHERE COALESCE(bet_time, created_at) > NOW() - INTERVAL '24 hours' GROUP BY provider`);
  const live = await q(
    `SELECT COUNT(*)::int AS records, COUNT(*) FILTER (WHERE effects_applied_at IS NOT NULL)::int AS counted,
            COUNT(*) FILTER (WHERE is_settled)::int AS settled, COUNT(*) FILTER (WHERE NOT is_settled)::int AS pending,
            COUNT(*) FILTER (WHERE user_id IS NULL)::int AS "noUser"
       FROM live_bet_records WHERE COALESCE(bet_time, created_at) > NOW() - INTERVAL '24 hours'`);
  // Scorpio: প্রতিটা বাজি হিসাবে গোনা হয়েছে কিনা (effect_log), এজেন্ট-ইউজারের বাজি (নিয়মমতো গোনা হয় না)
  // আর ২ মিনিটের অপেক্ষায় থাকা বাজি আলাদা করে — "বাজি অনেক, জব কম" হলে কারণ এখানে দেখা যায়।
  const scorpioBets = (await q(
    `SELECT COUNT(*)::int AS total,
            COUNT(*) FILTER (WHERE EXISTS (SELECT 1 FROM effect_log e WHERE e.ref = 'pwe:bet:scorpio:' || pt.provider_tx_id))::int AS counted,
            COUNT(*) FILTER (WHERE u.agent_id IS NOT NULL)::int AS "agentUsers",
            COUNT(*) FILTER (WHERE pt.created_at > NOW() - INTERVAL '5 minutes')::int AS waiting,
            COUNT(*) FILTER (WHERE u.agent_id IS NULL AND pt.created_at <= NOW() - INTERVAL '5 minutes'
              AND NOT EXISTS (SELECT 1 FROM effect_log e WHERE e.ref = 'pwe:bet:scorpio:' || pt.provider_tx_id))::int AS missing
       FROM provider_transactions pt JOIN users u ON u.id = pt.user_id
      WHERE pt.provider = 'scorpio' AND pt.type = 'debit' AND pt.status NOT IN ('cancelled','rolled_back')
        AND pt.created_at > NOW() - INTERVAL '24 hours'`))[0] || null;
  const state = [
    ...(await q('SELECT provider AS name, last_run_at, last_status, last_message FROM dbg_sync_state')),
    ...(await q('SELECT key AS name, last_run_at, last_status, last_message FROM live_sync_state'))
  ];
  const scorpioJobs = await q(
    `SELECT status, COUNT(*)::int AS n FROM job_queue
      WHERE type IN ('casino_bet_effects','provider_wallet_effects') AND payload->>'provider' = 'scorpio'
        AND created_at > NOW() - INTERVAL '24 hours' GROUP BY status`);
  const out = wallet.map((w) => {
    let synced = null;
    if (w.provider === 'db_live') synced = live[0] || { records: 0, counted: 0 };
    else if (PT_TO_SYNC[w.provider]) synced = dbg.find((d) => d.provider === PT_TO_SYNC[w.provider]) || { records: 0, counted: 0 };
    if (w.provider === 'scorpio') synced = scorpioBets;
    const ok = w.provider === 'scorpio'
      ? !scorpioJobs.some((j) => j.status === 'failed') && !(scorpioBets && scorpioBets.missing > 0)
      : !!(synced && synced.counted > 0);
    // কারণ: no_records (sync-এ কিছু নেই) · no_user (রেকর্ডে ইউজার মেলেনি) · not_settled (বাজি এখনো শেষ হয়নি,
    // শেষ হলে গোনা হবে) · not_counted (শেষ হয়েছে অথচ গোনা হয়নি — আসল সমস্যা)
    let reason = 'ok';
    if (!ok) {
      if (w.provider === 'scorpio') reason = scorpioBets && scorpioBets.missing > 0 ? 'not_counted' : 'queue_failed';
      else if (!synced || !synced.records) reason = 'no_records';
      else if (synced.noUser) reason = 'no_user';
      else if (synced.settled === 0 && synced.pending > 0) reason = 'not_settled';
      else reason = 'not_counted';
    }
    return { provider: w.provider, walletBets24h: w.bets, walletAmount24h: Number(w.amount), synced, counted: ok, reason,
      note: ok ? 'ok' : 'বাজি আছে কিন্তু হিসাব (টার্নওভার/VIP/ক্যাশব্যাক) গোনা হয়নি — sync বা কিউ দেখুন' };
  });
  res.json({ success: true, providers: out, syncState: state, scorpioEffectJobs: scorpioJobs });
}));

// প্রোভাইডার কোন IP দেখে — সরাসরি (Render) আর প্রক্সি দিয়ে (PROVIDER_PROXY_URL)। whitelist যাচাইয়ের জন্য।
router.get('/egress-ip', wrap(async (req, res) => {
  const providerProxy = require('../utils/providerProxy');
  const settle = (p) => p.then((ip) => ({ ip }), (e) => ({ error: providerErrorText(e, 'egress-ip') }));
  const [direct, viaProxy] = await Promise.all([
    settle(providerProxy.egressIp({ viaProxy: false })),
    process.env.PROVIDER_PROXY_URL ? settle(providerProxy.egressIp({ viaProxy: true })) : Promise.resolve(null)
  ]);
  res.json({
    success: true,
    proxy: process.env.PROVIDER_PROXY_URL ? providerProxy.masked() : null,
    scope: process.env.PROVIDER_PROXY_URL ? (process.env.PROVIDER_PROXY_SCOPE || providerProxy.DEFAULT_SCOPE) : null,
    direct, viaProxy
  });
}));

router.get('/transfers', wrap(async (req, res) => {
  const status = String(req.query.status || 'unknown,manual_review,pending').split(',').map((s) => s.trim()).filter(Boolean);
  const r = await pool.query(
    'SELECT * FROM dbg_transfers WHERE status = ANY($1) ORDER BY created_at DESC LIMIT 200', [status]
  );
  res.json({ success: true, transfers: r.rows.map((t) => ({ id: t.id, userId: t.user_id, ...wallet.publicTransfer(t), providerCode: t.provider_code, providerMessage: t.provider_message, checks: t.check_attempts })) });
}));

router.post('/transfers/:id/check', requireRecentAdmin2FA, wrap(async (req, res) => {
  const t = await wallet.resolveTransfer(Number(req.params.id), { by: 'admin_check' });
  if (!t) return res.status(404).json({ success: false, error: 'Transfer not found' });
  res.json({ success: true, transfer: wallet.publicTransfer(t) });
}));

router.post('/transfers/:id/resolve', requireRecentAdmin2FA, wrap(async (req, res) => {
  const adminId = req.session && req.session.user ? req.session.user.id : 'unknown';
  const t = await wallet.adminResolve(Number(req.params.id), String((req.body || {}).outcome || ''), adminId);
  if (!t) return res.status(409).json({ success: false, error: 'Transfer is already resolved' });
  try {
    const { logAdminAction } = require('../services/auditLog');
    Promise.resolve(logAdminAction(adminId, req.session.user && req.session.user.username, 'dbg_transfer_resolve',
      { transferId: t.id, provider: t.provider, transferNo: t.transfer_no, status: t.status })).catch(() => {});
  } catch (_) { /* audit is best-effort */ }
  res.json({ success: true, transfer: wallet.publicTransfer(t) });
}));

/** উত্তরের গঠন: ধরন, ঘরের নাম, অ্যারের দৈর্ঘ্য, প্রথম রেকর্ডের ঘর — মান নয় (নমুনা একটা রেকর্ড ছাড়া) */
function describeShape(data) {
  const kind = (v) => (Array.isArray(v) ? `array(${v.length})` : v === null ? 'null' : typeof v);
  const out = { type: kind(data) };
  let firstArray = Array.isArray(data) ? data : null;
  if (data && typeof data === 'object' && !Array.isArray(data)) {
    out.keys = Object.fromEntries(Object.keys(data).map((k) => [k, kind(data[k])]));
    for (const k of Object.keys(data)) if (Array.isArray(data[k]) && data[k].length) { firstArray = data[k]; out.recordsIn = k; break; }
  }
  if (firstArray && firstArray.length) {
    const first = firstArray[0];
    out.recordFields = first && typeof first === 'object' ? Object.keys(first) : kind(first);
    out.sampleRecord = first;
  }
  return out;
}

router.get('/db-slots/orders-probe', wrap(async (req, res) => {
  const slotsApi = require('../services/dbGaming/slotsApi');
  const cfg = readConfig('db-slots');
  const minutes = Math.min(Math.max(parseInt(req.query.minutes, 10) || 30, 1), 30);
  const BJ = 8 * 3600 * 1000;
  const end = Date.now() - 60 * 1000;
  const bjDayStart = Math.floor((end + BJ) / 86400000) * 86400000 - BJ; // ডক: বেইজিং-দিন পেরোনো যায় না
  const start = Math.max(end - minutes * 60 * 1000, bjDayStart);
  const st = (await pool.query('SELECT cursor_time, last_run_at, last_status, last_message FROM dbg_sync_state WHERE provider = $1', ['db-slots'])).rows[0] || null;
  const window = { begin: new Date(start).toISOString(), end: new Date(end).toISOString() };
  try {
    const data = await slotsApi.call(cfg, '/queryGameOrders', {
      beginTime: Math.floor(start / 1000), endTime: Math.floor(end / 1000), pageNum: 1, pageSize: 1000, lang: 'EN'
    }, { base: cfg.dataUrl, records: true });
    const shape = describeShape(data);
    res.json({ success: true, window, dataUrlSet: !!cfg.dataUrl, syncState: st, shape,
      codeReadsFrom: 'data.list', codeWouldRead: Array.isArray(data && data.list) ? data.list.length : 0 });
  } catch (err) {
    res.json({ success: false, window, dataUrlSet: !!cfg.dataUrl, syncState: st, error: { code: err.code || null, message: providerErrorText(err, 'orders-probe') } });
  }
}));

router.get('/:provider/health', wrap(async (req, res) => {
  const report = await dbGaming.health(String(req.params.provider));
  res.status(report.ok ? 200 : 503).json({ success: report.ok, ...report });
}));

module.exports = router;
module.exports.describeShape = describeShape;
