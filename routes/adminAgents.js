'use strict';
// routes/adminAgents.js — মেইন অ্যাডমিন প্যানেল: এজেন্ট ম্যানেজমেন্ট (/admin/agents)
// ---------------------------------------------------------------------------
// • এজেন্ট তৈরি (ইউজারনেম + পাসওয়ার্ড) → সাথে সাথে এজেন্টের লিংক তৈরি হয়।
// • এজেন্টকে ব্যালেন্স দেওয়া / কেটে নেওয়া — শুধু পরিমাণ (মালিকের সিদ্ধান্ত), অডিট লগ + Telegram
// • এজেন্ট ব্লক / ডিলিট (সফট; ব্যালেন্স আর তার ইউজারদের ব্যালেন্স ০ হলে তবেই)
//   (ইউজারকে ম্যানুয়ালি টাকা দেওয়ার একই নিয়ম, routes/admin.js coins/add)।
// • ব্লক/আনব্লক, পাসওয়ার্ড বদল — এজেন্টের সব খোলা সেশন সাথে সাথে বাতিল হয়।
// শুধু super_admin (agents_manage permission, services/rbac.js SUPER_ADMIN_ONLY)।
// ---------------------------------------------------------------------------

const express = require('express');
const { requireRecentAdmin2FA } = require('../middleware/requireRecentAdmin2FA');
const rateLimit = require('express-rate-limit');
const { isAdmin } = require('../middleware/auth');
const rbac = require('../services/rbac');
const { requireIntParam, requireAmount } = require('../middleware/validate');
const { buildUrl } = require('../utils/publicUrl');
const { alertSecurityEvent } = require('../services/telegramNotifications');
const RedisRateLimitStore = require('../services/redisRateLimitStore');
const { pool } = require('../db');
const agents = require('../services/agents');

const router = express.Router();
router.use(isAdmin, require('../middleware/adminNavLocals').adminNavLocals);

// টাকা নড়াচড়ার রুটে routes/admin.js-এর adminFinancialLimiter-এর একই সীমা ও একই কাউন্টার
// (একই Redis prefix) — তাই ইউজার আর এজেন্টে ভাগ করে সীমা এড়ানো যায় না।
const adminFinancialLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  max: 40,
  standardHeaders: true,
  legacyHeaders: false,
  message: (req) => req.t('admin_rate_limited_financial'),
  store: new RedisRateLimitStore('rl:adminfinancial:')
});

const detailPath = (req) => `/admin/agents/${req.params.id}`;
// কাজের পরে একই ক্যাটাগরিতে ফেরা
// তালিকার ভেতরের ফর্ম (back=list) কাজের পরে তালিকাতেই ফেরে
const listBack = (req) => (req.body && req.body.back === 'list' ? '/admin/agents' : null);
const balancePath = (req) => listBack(req) || `${detailPath(req)}?view=balance`;
const settingsPath = (req) => listBack(req) || `${detailPath(req)}?view=settings`;

async function logAdminAction(req, actionType, details) {
  try {
    await pool.query(
      'INSERT INTO admin_logs (admin_id, admin_username, action_type, details, ip_address) VALUES ($1, $2, $3, $4, $5)',
      [req.session.user.id, req.session.user.username, actionType, details, req.ip]
    );
  } catch (err) {
    console.error('Admin Log Error:', err.message);
  }
}

function flashAgentError(req, err, fallbackKey) {
  if (err instanceof agents.AgentError) {
    req.flash('error', req.t(err.code));
  } else {
    console.error('admin agents error:', err.message);
    req.flash('error', req.t(fallbackKey || 'admin_something_went_wrong_x'));
  }
}

const agentLink = (req, code) => buildUrl(req, `/ag/${code}`);

const DAY_RE = /^\d{4}-\d{2}-\d{2}$/;

router.get('/', rbac.requirePermission('agents_manage'), async (req, res) => {
  const bt = require('../utils/businessTime');
  const today = bt.today();
  let from = DAY_RE.test(String(req.query.from || '')) ? req.query.from : today;
  let to = DAY_RE.test(String(req.query.to || '')) ? req.query.to : from;
  if (to < from) [from, to] = [to, from];
  try {
    // ওপরের ক্যাটাগরি মেনু: এজেন্ট (ডিফল্ট) · নতুন এজেন্ট · সারাংশ। সার্চ (q): এজেন্ট আর তাদের ইউজার দুটোই।
    const view = ['agents', 'create', 'history', 'summary'].includes(req.query.view) ? req.query.view : 'agents';
    const q = String(req.query.q || '').trim().slice(0, 30);
    const [list, overview, foundUsers, history] = await Promise.all([
      agents.listAgents(),
      require('../services/agentReports').getOverview(from, to),
      q ? agents.searchAgentUsers(q) : Promise.resolve([]),
      view === 'history' ? agents.getAdminLedger({ limit: 300 }) : Promise.resolve([])
    ]);
    const links = Object.fromEntries(list.map((a) => [a.id, agentLink(req, a.link_code)]));
    const ql = q.toLowerCase();
    const rows = overview.rows.map((r) => ({ ...r, link: links[r.id] }))
      .filter((r) => !ql || String(r.username).toLowerCase().includes(ql));
    res.render('admin/agents', {
      title: req.t('agent_admin_title'),
      overview: { ...overview, rows },
      range: { from, to, today }, view, q, foundUsers, history
    });
  } catch (err) {
    console.error('admin agents list error:', err.message);
    res.render('admin/agents', {
      title: req.t('agent_admin_title'), loadError: true, range: { from, to, today },
      overview: { rows: [], totals: {}, split: null }, view: 'agents', q: '', foundUsers: [], history: []
    });
  }
});

router.post('/create', rbac.requirePermission('agents_manage'), requireRecentAdmin2FA, async (req, res) => {
  const { username, password, confirmPassword } = req.body || {};
  if (String(password || '') !== String(confirmPassword || '')) {
    req.flash('error', req.t('agent_err_password_mismatch'));
    return res.redirect('/admin/agents');
  }
  try {
    const agent = await agents.createAgent({ username, password, adminId: req.session.user.id });
    await logAdminAction(req, 'AGENT_CREATE', `এজেন্ট তৈরি: ${agent.username} (#${agent.id})`);
    req.flash('success', req.t('agent_created'));
    return res.redirect(`/admin/agents/${agent.id}`);
  } catch (err) {
    flashAgentError(req, err);
    return res.redirect('/admin/agents');
  }
});

router.get('/:id', rbac.requirePermission('agents_manage'), requireIntParam('id', '/admin/agents'), async (req, res) => {
  try {
    const agent = await agents.getAgent(req.params.id);
    if (!agent) {
      req.flash('error', req.t('agent_err_not_found'));
      return res.redirect('/admin/agents');
    }
    const [ledger, totals, users] = await Promise.all([
      agents.getLedger(agent.id, { limit: 100 }),
      agents.getTotals(agent.id),
      agents.listAgentUsers(agent.id)
    ]);
    // ক্যাটাগরি মেনু: ইউজার (ডিফল্ট) · ব্যালেন্স · স্টেটমেন্ট · সেটিংস (লিংক, পাসওয়ার্ড, ব্লক)
    const view = ['users', 'balance', 'statement', 'settings'].includes(req.query.view) ? req.query.view : 'users';
    return res.render('admin/agent-detail', {
      title: req.t('agent_admin_title'), view,
      agent: { ...agent, link: agentLink(req, agent.link_code), userLink: buildUrl(req, `/p/${agent.user_link_code}`) },
      ledger,
      totals,
      users
    });
  } catch (err) {
    console.error('admin agent detail error:', err.message);
    req.flash('error', req.t('admin_something_went_wrong_x'));
    return res.redirect('/admin/agents');
  }
});

router.post('/:id/credit', rbac.requirePermission('agents_manage'), requireRecentAdmin2FA, adminFinancialLimiter, requireIntParam('id', '/admin/agents'),
  requireAmount('amount', { max: 10_000_000 }), async (req, res) => {
    // ফর্মে শুধু পরিমাণ লাগে; সাম্প্রতিক 2FA যাচাই (৫ মিনিট) middleware-এ। অডিট লগ, Telegram অ্যালার্ট আর রেট-লিমিট থাকছে।
    const amount = req.body.amount;
    const note = String(req.body.note || '').trim().slice(0, 200);
    try {
      const after = await agents.creditAgent(req.params.id, amount, { adminId: req.session.user.id, note });
      await logAdminAction(req, 'AGENT_CREDIT', `এজেন্ট #${req.params.id}-কে ${amount} টাকা দেওয়া হয়েছে (নতুন ব্যালেন্স ${after})${note ? ' — ' + note : ''}`);
      alertSecurityEvent(req, { icon: '💰', title: 'অ্যাডমিন এজেন্টকে ব্যালেন্স দিয়েছেন', fields: [['এজেন্ট', `#${req.params.id}`], ['পরিমাণ', `৳${amount}`], ['নোট', note]] });
      req.flash('success', req.t('agent_credit_done'));
    } catch (err) {
      flashAgentError(req, err);
    }
    res.redirect(balancePath(req));
  });

router.post('/:id/debit', rbac.requirePermission('agents_manage'), requireRecentAdmin2FA, adminFinancialLimiter, requireIntParam('id', '/admin/agents'),
  requireAmount('amount', { max: 10_000_000 }), async (req, res) => {
    // দেওয়ার মতোই: শুধু পরিমাণ, সাম্প্রতিক 2FA যাচাই middleware-এ; অডিট লগ, Telegram, রেট-লিমিট থাকছে।
    const amount = req.body.amount;
    const note = String(req.body.note || '').trim().slice(0, 200);
    try {
      const after = await agents.debitAgent(req.params.id, amount, { adminId: req.session.user.id, note });
      await logAdminAction(req, 'AGENT_DEBIT', `এজেন্ট #${req.params.id} থেকে ${amount} টাকা কেটে নেওয়া হয়েছে (নতুন ব্যালেন্স ${after})${note ? ' — ' + note : ''}`);
      alertSecurityEvent(req, { icon: '💸', title: 'অ্যাডমিন এজেন্টের ব্যালেন্স কেটে নিয়েছেন', fields: [['এজেন্ট', `#${req.params.id}`], ['পরিমাণ', `৳${amount}`], ['নোট', note]] });
      req.flash('success', req.t('agent_debit_done'));
    } catch (err) {
      flashAgentError(req, err);
    }
    res.redirect(balancePath(req));
  });

router.post('/:id/block', rbac.requirePermission('agents_manage'), requireIntParam('id', '/admin/agents'), async (req, res) => {
  const blocked = req.body && req.body.blocked === '1';
  try {
    await agents.setBlocked(req.params.id, blocked);
    await logAdminAction(req, blocked ? 'AGENT_BLOCK' : 'AGENT_UNBLOCK', `এজেন্ট #${req.params.id} ${blocked ? 'ব্লক' : 'আনব্লক'}`);
    req.flash('success', req.t(blocked ? 'agent_blocked_done' : 'agent_unblocked_done'));
  } catch (err) {
    flashAgentError(req, err);
  }
  res.redirect(settingsPath(req));
});

router.post('/:id/delete', rbac.requirePermission('agents_manage'), requireRecentAdmin2FA, requireIntParam('id', '/admin/agents'), async (req, res) => {
  try {
    await agents.deleteAgent(req.params.id);
    await logAdminAction(req, 'AGENT_DELETE', `এজেন্ট #${req.params.id} ডিলিট করা হয়েছে`);
    alertSecurityEvent(req, { icon: '🗑️', title: 'অ্যাডমিন এজেন্ট ডিলিট করেছেন', fields: [['এজেন্ট', `#${req.params.id}`]] });
    req.flash('success', req.t('agent_deleted_done'));
  } catch (err) {
    flashAgentError(req, err);
  }
  res.redirect('/admin/agents');
});

router.post('/:id/password', rbac.requirePermission('agents_manage'), requireRecentAdmin2FA, requireIntParam('id', '/admin/agents'), async (req, res) => {
  const { password, confirmPassword } = req.body || {};
  if (String(password || '') !== String(confirmPassword || '')) {
    req.flash('error', req.t('agent_err_password_mismatch'));
    return res.redirect(settingsPath(req));
  }
  try {
    await agents.setPassword(req.params.id, password);
    await logAdminAction(req, 'AGENT_PASSWORD', `এজেন্ট #${req.params.id}-এর পাসওয়ার্ড বদলানো হয়েছে`);
    req.flash('success', req.t('agent_password_done'));
  } catch (err) {
    flashAgentError(req, err);
  }
  return res.redirect(settingsPath(req));
});

router.post('/:id/2fa/reset', rbac.requirePermission('agents_manage'), requireRecentAdmin2FA, requireIntParam('id', '/admin/agents'), async (req, res) => {
  try {
    await agents.reset2FA(req.params.id);
    await logAdminAction(req, 'AGENT_2FA_RESET', `এজেন্ট #${req.params.id}-এর 2FA রিসেট করা হয়েছে`);
    alertSecurityEvent(req, { icon: '🔐', title: 'এজেন্টের 2FA রিসেট হয়েছে', fields: [['এজেন্ট', `#${req.params.id}`]] });
    req.flash('success', req.t('agent_2fa_reset_done'));
  } catch (err) {
    flashAgentError(req, err);
  }
  return res.redirect(settingsPath(req));
});

module.exports = router;
