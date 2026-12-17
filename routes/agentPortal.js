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
  if (req.session) delete req.session.agent;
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
    req.session.agent = { id: agent.id, code: agent.link_code, sv: agent.session_version };
    await saveSession(req);
  } catch (err) {
    console.error('agent session save error:', err.message);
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

router.get('/:code/panel', loadLinkAgent, requireAgent, async (req, res) => {
  try {
    const [ledger, totals] = await Promise.all([
      agents.getLedger(req.agent.id, { limit: 100 }),
      agents.getTotals(req.agent.id)
    ]);
    return res.render('agent/panel', { code: req.params.code, agent: req.agent, ledger, totals });
  } catch (err) {
    console.error('agent panel error:', err.message);
    return res.render('agent/panel', { code: req.params.code, agent: req.agent, ledger: [], totals: { fromAdmin: 0, toAdmin: 0 }, loadError: true });
  }
});

module.exports = router;
