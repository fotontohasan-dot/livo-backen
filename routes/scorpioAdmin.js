// routes/scorpioAdmin.js — mounted at /api/admin/scorpio behind isAdminOrNotFound (app.js)
//
//   GET  /health     config problems, operator info (balance, GGR rate, payment method,
//                    callback URL and allowed IPs as Scorpio sees them), studio list,
//                    our callback URL, last callbacks
//   POST /sync       pull the game list now (same as the scheduled catalogue sync)
//   GET  /images     read-only: which games come without a usable picture, and why
const express = require('express');
const { providerErrorText } = require('../utils/safeError');
const { pool } = require('../db');
const config = require('../services/scorpio/config');
const api = require('../services/scorpio/api');

const router = express.Router();
const wrap = (fn) => (req, res) => Promise.resolve(fn(req, res)).catch((err) =>
  res.status(200).json({ success: false, error: providerErrorText(err, 'scorpio admin') }));

function callbackUrl() {
  let base = '';
  try { base = String(require('../utils/publicUrl').getBaseUrl()).replace(/\/+$/, ''); } catch (_) { /* default below */ }
  return `${base || 'https://bet420.net'}/wallet-callback/plexaris`;
}

router.get('/health', wrap(async (req, res) => {
  const c = config.readConfig();
  const problems = config.configProblems(c);
  const out = {
    success: problems.length === 0,
    configured: problems.length === 0,
    problems,
    apiUrl: c.apiUrl || null,
    currency: c.currency,
    ourCallbackUrl: callbackUrl()
  };
  if (problems.length) return res.json(out);

  const settle = (p) => p.then((v) => ({ ok: true, value: v }), (e) => ({ ok: false, error: providerErrorText(e, 'scorpio') }));
  const [info, providers] = await Promise.all([settle(api.operatorInfo({ c })), settle(api.providerList({ c }))]);
  if (info.ok && info.value) {
    const v = info.value;
    out.operator = {
      id: v.id, name: v.name, level: v.level, rtp: v.rtp, ggrRate: v.ggrRate, paymentMethod: v.paymentMethod,
      balance: v.balance, callbackURL: v.callbackURL, allowedIPs: v.allowedIPs,
      callbackMatches: String(v.callbackURL || '').replace(/\/+$/, '') === out.ourCallbackUrl
    };
  } else out.operatorError = info.error;
  if (providers.ok) {
    out.providers = providers.value.map((p) => ({ id: p.providerId, name: p.providerName, active: Number(p.status) === 1 }));
  } else out.providersError = providers.error;
  out.success = info.ok && providers.ok;

  const last = await pool.query(
    `SELECT type, status, amount, created_at FROM provider_transactions WHERE provider = 'scorpio' ORDER BY id DESC LIMIT 10`
  ).catch(() => ({ rows: [] }));
  out.lastTransactions = last.rows;
  res.json(out);
}));

router.post('/sync', wrap(async (req, res) => {
  const { syncProvider } = require('../services/casinoGameSync');
  const adapter = require('../services/casinoProviders').get('scorpio');
  if (!adapter) return res.json({ success: false, error: 'Scorpio is not enabled' });
  const result = await syncProvider(adapter);
  res.json({ success: true, result });
}));

// GET /popular — the popular list as matched in our catalogue, with each game's last launch result
router.get('/popular', wrap(async (req, res) => {
  const list = await require('../services/gameLaunchStatus').popularGames();
  res.json({
    success: true,
    total: list.length,
    open: list.filter((g) => g.ok === true).length,
    failed: list.filter((g) => g.ok === false).length,
    unchecked: list.filter((g) => g.ok === null || g.ok === undefined).length,
    games: list.map((g) => ({ name: g.name, studio: g.studio, ok: g.ok, error: g.error || undefined, checkedAt: g.checked_at }))
  });
}));

// GET /images — কোন গেমের ছবি আসছে না আর কেন (শুধু পড়া; কিছু লেখা/জমা হয় না)।
// প্রতিটা স্টুডিওর গেম-তালিকা প্রোভাইডার থেকে এনে প্রতিটা gameImage-কে আমাদের নিয়মে (safeImageUrl) যাচাই করে।
//   noImage  : প্রোভাইডার ছবির লিংকই দেয়নি
//   rejected : লিংক আছে কিন্তু আমাদের নিয়মে বাদ (ফাঁকা স্থান/অদ্ভুত চিহ্ন/খুব লম্বা/লোকাল হোস্ট …)
//   httpOnly : প্রোভাইডার http:// দিয়েছে — আমরা https:// করে দেখাই; ওই হোস্টে https না থাকলে ছবি ভাঙে
//   total.fromOtherStudio : ছবি-ছাড়া গেমের কতগুলোতে অন্য স্টুডিও-নামের (EGT ← Amusnet) ছবি বসবে
//   ?raw=<স্টুডিও>       : সেই স্টুডিওর প্রোভাইডার-উত্তরের প্রথম ৩টা গেম হুবহু
// সাথে ডাটাবেসে ছবি-ছাড়া Scorpio গেমের সংখ্যা।
router.get('/images', wrap(async (req, res) => {
  const { safeImageUrl } = require('../services/casinoGameSync');
  const c = config.readConfig();
  const problems = config.configProblems(c);
  if (problems.length) return res.json({ success: false, problems });
  const studios = (await api.providerList({ c }))
    .filter((p) => p && Number(p.status) === 1)
    .filter((p) => !c.providerIds.length || c.providerIds.includes(Number(p.providerId)));
  const SAMPLE = 5;
  const out = [];
  const { pickImage, fillMissingImages } = require('../services/casinoProviders/scorpio');
  const rawStudio = typeof req.query.raw === 'string' ? req.query.raw.trim().toLowerCase().slice(0, 80) : '';
  const allItems = [];
  const total = { games: 0, ok: 0, noImage: 0, rejected: 0, httpOnly: 0 };
  for (const p of studios) {
    const row = { studio: p.providerName, games: 0, ok: 0, noImage: 0, rejected: 0, httpOnly: 0, hosts: {}, samples: { noImage: [], rejected: [], httpOnly: [] } };
    let games = [];
    try { games = await api.gameList(p.providerId, { c }); } catch (e) { row.error = providerErrorText(e, 'scorpio games'); out.push(row); continue; }
    // ?raw=<স্টুডিওর নাম> → প্রোভাইডারের আসল উত্তরের প্রথম ৩টা গেম হুবহু (প্রোভাইডারকে দেখানোর জন্য)
    if (rawStudio && String(p.providerName || '').toLowerCase() === rawStudio) row.raw = games.slice(0, 3);
    for (const g of games) {
      if (!g || !g.gameName) continue;
      row.games++;
      allItems.push({ name: String(g.gameName), subCategory: p.providerName ? String(p.providerName) : null, thumbnailUrl: pickImage(g) });
      const raw = pickImage(g) || '';
      let kind = 'ok';
      if (!raw) kind = 'noImage';
      else if (!safeImageUrl(raw)) kind = 'rejected';
      else if (/^http:\/\//i.test(raw)) kind = 'httpOnly';
      row[kind]++;
      if (raw) { try { const h = new URL(raw.replace(/^\/\//, 'https://')).hostname; row.hosts[h] = (row.hosts[h] || 0) + 1; } catch (_) { /* অবৈধ লিংক */ } }
      if (kind !== 'ok' && row.samples[kind].length < SAMPLE) row.samples[kind].push({ name: String(g.gameName), image: raw.slice(0, 300) || null });
    }
    for (const k of Object.keys(total)) total[k] += row[k];
    out.push(row);
  }
  // প্রোভাইডার ছবি না দিলে অন্য স্টুডিও-নামের একই গেমের ছবি (EGT Digital ← Amusnet) কতগুলোতে বসবে
  total.fromOtherStudio = fillMissingImages(allItems);
  const db = await pool.query(
    `SELECT COUNT(*)::int AS n, COUNT(*) FILTER (WHERE thumbnail_url IS NULL OR thumbnail_url = '')::int AS no_thumb
       FROM games WHERE provider = 'scorpio'`
  ).catch(() => ({ rows: [{}] }));
  res.json({ success: true, total, db: { games: db.rows[0].n, withoutImage: db.rows[0].no_thumb }, studios: out });
}));

module.exports = router;
