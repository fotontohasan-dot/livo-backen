'use strict';
// middleware/agentUserGuard.js — এজেন্ট-ইউজারের জন্য সীমিত সাইট
// ---------------------------------------------------------------------------
// এজেন্ট-ইউজার (users.agent_id সেট) শুধু খেলতে পারে আর নিজের বাজির ইতিহাস,
// লাভ-লস ও এজেন্টের দেওয়া-নেওয়ার রেকর্ড দেখতে পারে। বাকি সব — ডিপোজিট, উইথড্র,
// বোনাস, VIP, ক্যাশব্যাক, রিওয়ার্ড, মিশন, রেফার, লিডারবোর্ড, টুর্নামেন্ট, টিকেট,
// চ্যাট/সাপোর্ট — বন্ধ। শুধু বাটন লুকানো নয়, সার্ভারেই আটকানো:
//   ১. AGENT_USER_BLOCKED_FEATURES — requireFeature() এগুলো এজেন্ট-ইউজারের জন্য বন্ধ ধরে,
//      আর res.locals.features-এ false (নেভিগেশন লুকায়)।
//   ২. পাথ-ভিত্তিক বাধা (নিচে) — যেসব রুট ফিচার-ফ্ল্যাগে বাঁধা নয় সেগুলোর জন্য।
//   ৩. /profile — এজেন্ট-ইউজারের নিজের সাদামাটা অ্যাকাউন্ট পেজ (renderAccount, routes/profile.js থেকে)।
// এজেন্ট ব্লক হলে ইউজার সাথে সাথে লগআউট হয়ে নিজের লিংকে ফেরে।
// ---------------------------------------------------------------------------

const agents = require('../services/agents');
const { wantsJson } = require('./featureGate');

const { AGENT_USER_BLOCKED_FEATURES } = agents;

// /profile-এর ভেতরে শুধু এগুলো খোলা
const PROFILE_ALLOWED = new Set([
  '/profile', '/profile/history', '/profile/stats', '/profile/transactions', '/profile/account-record', '/profile/api/balance'
]);

const BLOCKED_PREFIXES = [
  '/payment', '/extra', '/chat', '/help-center', '/tickets', '/tournaments', '/leaderboard', '/promotions', '/bonus'
];

function normalizePath(p) {
  const path = String(p || '/').toLowerCase().replace(/\/+$/, '');
  return path || '/';
}

function isBlockedPath(rawPath) {
  const path = normalizePath(rawPath);
  const under = (prefix) => path === prefix || path.startsWith(prefix + '/');
  if (under('/profile')) return !PROFILE_ALLOWED.has(path);
  if (under('/coins')) return path !== '/coins/balance';
  return BLOCKED_PREFIXES.some(under);
}

async function renderAccount(req, res) {
  const { pool } = require('../db');
  const uid = req.session.user.id;
  const [u, tx] = await Promise.all([
    pool.query('SELECT username, coins FROM users WHERE id = $1', [uid]),
    pool.query(
      "SELECT amount, type, created_at FROM coin_transactions WHERE user_id = $1 AND type IN ('agent_credit','agent_debit') ORDER BY created_at DESC, id DESC LIMIT 50",
      [uid]
    )
  ]);
  const totals = tx.rows.reduce((acc, r) => {
    if (r.type === 'agent_credit') acc.given += Number(r.amount); else acc.taken += Math.abs(Number(r.amount));
    return acc;
  }, { given: 0, taken: 0 });
  return res.render('agent/account', { me: u.rows[0] || { username: req.session.user.username, coins: 0 }, tx: tx.rows, totals, currentPage: 'profile' });
}

async function agentUserGuard(req, res, next) {
  const u = req.session && req.session.user;
  if (!u || !u.id) return next();
  let status;
  try {
    status = await agents.getAgentUserStatus(u.id);
  } catch (err) {
    console.error('agentUserGuard status error:', err.message);
    // যাচাই করা না গেলে এজেন্ট-ইউজার ধরে নিয়ে বন্ধ জায়গাগুলো আটকানো (fail-closed)
    status = { agentId: -1, agentBlocked: false, userCode: null };
  }
  if (!status.agentId) return next();

  req.agentUser = status;
  res.locals.isAgentUser = true;

  if (status.agentBlocked) {
    delete req.session.user;
    return res.redirect(status.userCode ? `/p/${status.userCode}` : '/');
  }

  if (isBlockedPath(req.path)) {
    const message = req.t ? req.t('agent_user_not_allowed') : 'Not available';
    if (wantsJson(req)) return res.status(403).json({ ok: false, success: false, error: message, message });
    if (req.method !== 'GET' && req.flash) req.flash('error', message);
    return res.redirect(req.method === 'GET' && normalizePath(req.path).startsWith('/profile') ? '/profile' : '/');
  }

  return next();
}

module.exports = { agentUserGuard, isBlockedPath, renderAccount, AGENT_USER_BLOCKED_FEATURES };
