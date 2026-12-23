'use strict';
// routes/agentPortal.js — এজেন্টের নিজের লিংক: /ag/<link_code>
// ---------------------------------------------------------------------------
// • GET  /ag/:code          লগইন পেজ (লগইন করা থাকলে প্যানেলে পাঠায়)
// • POST /ag/:code/login    শুধু এই লিংকের এজেন্টের ইউজারনেম/পাসওয়ার্ড চলে
// • GET  /ag/:code/panel    এজেন্ট প্যানেল
// • POST /ag/:code/logout
//
// সেশনে এজেন্ট থাকে req.session.agent-এ — req.session.user-এ কখনো নয়। তাই এজেন্ট
// লগইন করে মূল সাইটের কোনো ইউজার-পেজ বা অ্যাডমিন প্যানেলে ঢুকতে পারে না।
// প্রতিটা রিকোয়েস্টে DB থেকে ব্লক আর session_version যাচাই হয়।
// অচেনা লিংকে 404 — কোন কোড আছে আর কোনটা নেই, বাইরে থেকে বোঝা যায় না।
// ---------------------------------------------------------------------------

const express = require('express');
const rateLimit = require('express-rate-limit');
const { ipKeyGenerator } = require('../middleware/rateLimitFactory');
const RedisRateLimitStore = require('../services/redisRateLimitStore');
const { regenerateSession, saveSession } = require('../utils/sessionRegenerate');
const agents = require('../services/agents');
const twofactor = require('../services/twofactor');

const router = express.Router();

// লগইন ব্রুট-ফোর্স সীমা: IP + লিংক প্রতি ১৫ মিনিটে ১০টা ভুল চেষ্টা (সফল চেষ্টা গোনা হয় না)
const agentLoginLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  max: 10,
  skipSuccessfulRequests: true,
  standardHeaders: true,
  legacyHeaders: false,
  keyGenerator: (req) => `${ipKeyGenerator(req.ip)}:${req.params.code}`,
  handler: (req, res) => res.status(429).render('agent/login', {
    code: req.params.code, error: req.t('agent_err_rate_limited'), username: ''
  }),
  store: new RedisRateLimitStore('rl:agentlogin:')
});

// লিংক কোড যাচাই — অচেনা হলে সাইটের সাধারণ 404 (app.js-এর শেষ হ্যান্ডলার)
async function loadLinkAgent(req, res, next) {
  try {
    const agent = await agents.getAgentByCode(req.params.code);
    if (!agent) return next('router');
    req.linkAgent = agent;
    return next();
  } catch (err) {
    console.error('agent link load error:', err.message);
    return res.status(503).render('error', { user: null, message: req.t('auth_status_unavailable') });
  }
}

function clearAgentSession(req) {
  if (req.session) { delete req.session.agent; delete req.session.agentPending; }
}

// এই লিংকের এজেন্ট হিসেবে লগইন করা আছে কিনা (ব্লক/পাসওয়ার্ড বদলের পর পুরনো সেশন অচল)
async function currentAgent(req) {
  const s = req.session && req.session.agent;
  if (!s || s.code !== req.params.code) return null;
  const agent = await agents.getSessionAgent(s.id);
  if (!agent || agent.is_blocked || agent.session_version !== s.sv || agent.link_code !== s.code) {
    clearAgentSession(req);
    return null;
  }
  return agent;
}

async function requireAgent(req, res, next) {
  try {
    const agent = await currentAgent(req);
    if (!agent) return res.redirect(`/ag/${req.params.code}`);
    req.agent = agent;
    res.set('Cache-Control', 'no-store, private');
    return next();
  } catch (err) {
    console.error('agent session check error:', err.message);
    return res.status(503).render('error', { user: null, message: req.t('auth_status_unavailable') });
  }
}

router.get('/:code', loadLinkAgent, async (req, res) => {
  try {
    if (await currentAgent(req)) return res.redirect(`/ag/${req.params.code}/panel`);
  } catch (err) {
    console.error('agent session check error:', err.message);
  }
  return res.render('agent/login', { code: req.params.code, error: null, username: '' });
});

router.post('/:code/login', agentLoginLimiter, loadLinkAgent, async (req, res) => {
  const { username, password } = req.body || {};
  let agent;
  try {
    agent = await agents.authenticate(req.params.code, username, password);
  } catch (err) {
    const key = err instanceof agents.AgentError ? err.code : 'admin_something_went_wrong_x';
    if (!(err instanceof agents.AgentError)) console.error('agent login error:', err.message);
    return res.status(401).render('agent/login', {
      code: req.params.code, error: req.t(key), username: String(username || '').slice(0, 20)
    });
  }
  try {
    // সেশন ফিক্সেশন রোধ: নতুন সেশন আইডি। একই ব্রাউজারে মূল সাইটের লগইন থাকলে সেটা শেষ হয়।
    await regenerateSession(req);
    // পাসওয়ার্ড ঠিক, কিন্তু 2FA কোড না দেওয়া পর্যন্ত req.session.agent বসে না।
    req.session.agentPending = { id: agent.id, code: agent.link_code, sv: agent.session_version, username: agent.username, at: Date.now() };
    await saveSession(req);
  } catch (err) {
    console.error('agent session save error:', err.message);
    return res.status(503).render('error', { user: null, message: req.t('auth_status_unavailable') });
  }
  return res.redirect(`/ag/${req.params.code}/2fa`);
});

// ==================== লগইনের দ্বিতীয় ধাপ: 2FA ====================
const PENDING_MS = 10 * 60 * 1000;

function pendingAgent(req) {
  const p = req.session && req.session.agentPending;
  return p && p.code === req.params.code && Date.now() - p.at < PENDING_MS ? p : null;
}

// এজেন্ট প্রতি ১৫ মিনিটে ১০টা ভুল কোড (IP বা নতুন সেশনে গোনা শূন্য হয় না)
const agentCodeLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  max: 10,
  skipSuccessfulRequests: true,
  standardHeaders: true,
  legacyHeaders: false,
  keyGenerator: (req) => `agent:${pendingAgent(req).id}`,
  handler: (req, res) => res.status(429).render('agent/2fa', { code: req.params.code, setup: null, error: req.t('agent_err_rate_limited') }),
  store: new RedisRateLimitStore('rl:agent2fa:')
});

function requirePending(req, res, next) {
  res.set('Cache-Control', 'no-store, private');
  return pendingAgent(req) ? next() : res.redirect(`/ag/${encodeURIComponent(req.params.code)}`);
}

/** চালু না থাকলে QR-এর তথ্য; এই লগইনের সিক্রেট একবারই তৈরি হয় (ভুল কোডে বা রিফ্রেশে বদলায় না) */
async function setupData(req, p) {
  const state = await agents.get2FAState(p.id);
  if (!state) return { gone: true };
  if (state.totp_enabled) return { setup: null };
  if (p.secret) return { setup: { base32: p.secret, qrDataUrl: await twofactor.qrFromSecret(p.secret, p.username) } };
  const setup = await twofactor.generateTotpSetup(p.username);
  p.secret = setup.base32;
  await saveSession(req);
  return { setup };
}

router.get('/:code/2fa', loadLinkAgent, requirePending, async (req, res) => {
  try {
    const { gone, setup } = await setupData(req, pendingAgent(req));
    if (gone) return res.redirect(`/ag/${req.params.code}`);
    return res.render('agent/2fa', { code: req.params.code, setup, error: null });
  } catch (err) {
    console.error('agent 2fa page error:', err.message);
    return res.status(503).render('error', { user: null, message: req.t('auth_status_unavailable') });
  }
});

router.post('/:code/2fa', loadLinkAgent, requirePending, agentCodeLimiter, async (req, res) => {
  const p = pendingAgent(req);
  try {
    const { gone, setup } = await setupData(req, p);
    if (gone) return res.redirect(`/ag/${req.params.code}`);
    const code = req.body && req.body.token;
    const ok = setup ? await agents.enable2FA(p.id, p.secret, code) : await agents.verify2FA(p.id, code);
    if (!ok) return res.status(401).render('agent/2fa', { code: req.params.code, setup, error: req.t('admin_2fa_code_invalid') });
    await regenerateSession(req);
    req.session.agent = { id: p.id, code: p.code, sv: p.sv };
    await saveSession(req);
    await agents.markLogin(p.id);
  } catch (err) {
    console.error('agent 2fa error:', err.message);
    return res.status(503).render('error', { user: null, message: req.t('auth_status_unavailable') });
  }
  return res.redirect(`/ag/${req.params.code}/panel`);
});

router.post('/:code/logout', async (req, res) => {
  clearAgentSession(req);
  try { await saveSession(req); } catch (e) { /* লগআউটে ব্যর্থতা তুচ্ছ */ }
  const code = agents.isLinkCode(req.params.code) ? req.params.code : '';
  return res.redirect(code ? `/ag/${code}` : '/');
});

const { buildUrl } = require('../utils/publicUrl');
const { parsePositiveInt, parseAmount } = require('../middleware/validate');

const userLink = (req, agent) => buildUrl(req, `/p/${agent.user_link_code}`);

// হোমে শুধু ইউজারের তালিকা; বাকি অংশ ⋮ মেনু থেকে ?view= দিয়ে
const PANEL_VIEWS = ['users', 'create', 'link', 'history', 'ledger', 'summary'];
const panelView = (req) => (PANEL_VIEWS.includes(req.query.view) ? req.query.view : 'users');

router.get('/:code/panel', loadLinkAgent, requireAgent, async (req, res) => {
  const view = panelView(req);
  try {
    const [ledger, totals, users] = await Promise.all([
      // লেনদেন হিস্ট্রি = শুধু ইউজারদের দেওয়া/নেওয়া; স্টেটমেন্ট = সব
      agents.getLedger(req.agent.id, { limit: 300, kinds: view === 'history' ? ['user_credit', 'user_debit'] : null }),
      agents.getTotals(req.agent.id),
      agents.listAgentUsers(req.agent.id)
    ]);
    return res.render('agent/panel', { code: req.params.code, agent: req.agent, view, ledger, totals, users, userLink: userLink(req, req.agent) });
  } catch (err) {
    console.error('agent panel error:', err.message);
    return res.render('agent/panel', {
      code: req.params.code, agent: req.agent, view, ledger: [], totals: { fromAdmin: 0, toAdmin: 0 }, users: [],
      userLink: userLink(req, req.agent), loadError: true
    });
  }
});

// ==================== এজেন্টের ইউজার (ধাপ ২) ====================
// সব কাজ শুধু এই এজেন্টের নিজের ইউজারে (services/agents.js-এ agent_id মিলিয়ে)।

const panelPath = (req) => `/ag/${req.params.code}/panel`;
const userPath = (req) => `/ag/${req.params.code}/users/${req.params.uid}`;

function flashErr(req, err) {
  if (err instanceof agents.AgentError) req.flash('error', req.t(err.code));
  else {
    console.error('agent action error:', err.message);
    req.flash('error', req.t('agent_err_generic'));
  }
}

function requireUid(req, res, next) {
  const uid = parsePositiveInt(req.params.uid);
  if (uid === null) return res.redirect(panelPath(req));
  req.params.uid = uid;
  return next();
}

function requireAmountField(req, res, next) {
  const amt = parseAmount(req.body && req.body.amount, { max: 10_000_000 });
  if (amt === null) {
    req.flash('error', req.t('validate_invalid_amount'));
    return res.redirect(panelPath(req));
  }
  req.body.amount = amt;
  return next();
}

router.post('/:code/users', loadLinkAgent, requireAgent, async (req, res) => {
  const { username, password, confirmPassword } = req.body || {};
  if (String(password || '') !== String(confirmPassword || '')) {
    req.flash('error', req.t('agent_err_password_mismatch'));
    return res.redirect(`${panelPath(req)}?view=create`);
  }
  try {
    const u = await agents.createAgentUser(req.agent.id, { username, password });
    req.flash('success', req.t('agent_user_created'));
    return res.redirect(`/ag/${req.params.code}/users/${u.id}`);
  } catch (err) {
    flashErr(req, err);
    return res.redirect(`${panelPath(req)}?view=create`);
  }
});

router.get('/:code/users/:uid', loadLinkAgent, requireAgent, requireUid, async (req, res) => {
  try {
    const u = await agents.getAgentUser(req.agent.id, req.params.uid);
    if (!u) {
      req.flash('error', req.t('agent_err_user_not_found'));
      return res.redirect(panelPath(req));
    }
    const [h, tx] = await Promise.all([
      require('../services/betHistory').getBetHistory(u.id, req.query, { limit: 100 }),
      require('../db').pool.query(
        "SELECT amount, type, created_at FROM coin_transactions WHERE user_id = $1 AND type IN ('agent_credit','agent_debit') ORDER BY created_at DESC, id DESC LIMIT 100",
        [u.id]
      )
    ]);
    return res.render('agent/user', { code: req.params.code, agent: req.agent, u, h, tx: tx.rows, userLink: userLink(req, req.agent) });
  } catch (err) {
    console.error('agent user page error:', err.message);
    req.flash('error', req.t('agent_err_generic'));
    return res.redirect(panelPath(req));
  }
});

router.post('/:code/users/:uid/credit', loadLinkAgent, requireAgent, requireUid, requireAmountField, async (req, res) => {
  try {
    await agents.creditUser(req.agent.id, req.params.uid, req.body.amount);
    req.flash('success', req.t('agent_user_credit_done'));
  } catch (err) { flashErr(req, err); }
  res.redirect(panelPath(req));
});

router.post('/:code/users/:uid/debit', loadLinkAgent, requireAgent, requireUid, requireAmountField, async (req, res) => {
  try {
    await agents.debitUser(req.agent.id, req.params.uid, req.body.amount);
    req.flash('success', req.t('agent_user_debit_done'));
  } catch (err) { flashErr(req, err); }
  res.redirect(panelPath(req));
});

router.post('/:code/users/:uid/block', loadLinkAgent, requireAgent, requireUid, async (req, res) => {
  const blocked = req.body && req.body.blocked === '1';
  try {
    await agents.setUserBlocked(req.agent.id, req.params.uid, blocked);
    req.flash('success', req.t(blocked ? 'agent_user_blocked_done' : 'agent_user_unblocked_done'));
  } catch (err) { flashErr(req, err); }
  res.redirect(panelPath(req));
});

// ইউজার ডিলিট (সফট) — ব্যালেন্স ০ হলে তবেই; সাথে সাথে লগআউট
router.post('/:code/users/:uid/delete', loadLinkAgent, requireAgent, requireUid, async (req, res) => {
  try {
    await agents.deleteAgentUser(req.agent.id, req.params.uid);
    req.flash('success', req.t('agent_user_deleted_done'));
  } catch (err) { flashErr(req, err); }
  res.redirect(panelPath(req));
});

router.post('/:code/users/:uid/password', loadLinkAgent, requireAgent, requireUid, async (req, res) => {
  const { password, confirmPassword } = req.body || {};
  if (String(password || '') !== String(confirmPassword || '')) {
    req.flash('error', req.t('agent_err_password_mismatch'));
    return res.redirect(userPath(req));
  }
  try {
    await agents.setUserPassword(req.agent.id, req.params.uid, password);
    req.flash('success', req.t('agent_password_done'));
  } catch (err) { flashErr(req, err); }
  return res.redirect(userPath(req));
});

module.exports = router;
