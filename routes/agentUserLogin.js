'use strict';
// routes/agentUserLogin.js — এজেন্ট-ইউজারের লগইন লিংক: /p/<user_link_code>
// ---------------------------------------------------------------------------
// একজন এজেন্টের সব ইউজারের একটাই লিংক। শুধু সেই এজেন্টের ইউজারের তথ্য এখানে চলে;
// সাধারণ ইউজার বা অন্য এজেন্টের ইউজার নয়। এজেন্ট ব্লক থাকলে কেউ ঢুকতে পারে না।
// লগইন হলে মূল সাইটের একই লগইন-সমাপ্তি (routes/auth.js completeLogin) চলে; এরপর সাইট
// সীমিত রূপে খোলে (middleware/agentUserGuard.js)।
// ---------------------------------------------------------------------------

const express = require('express');
const rateLimit = require('express-rate-limit');
const RedisRateLimitStore = require('../services/redisRateLimitStore');
const agents = require('../services/agents');

const { ipKeyGenerator } = require('../middleware/rateLimitFactory');
const router = express.Router();

// লগইন ব্রুট-ফোর্স সীমা: IP + লিংক প্রতি ১৫ মিনিটে ১০টা ভুল চেষ্টা
const userLoginLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  max: 10,
  skipSuccessfulRequests: true,
  standardHeaders: true,
  legacyHeaders: false,
  keyGenerator: (req) => `${ipKeyGenerator(req.ip)}:${req.params.code}`,
  handler: (req, res) => res.status(429).render('agent/user-login', {
    code: req.params.code, error: req.t('agent_err_rate_limited'), username: ''
  }),
  store: new RedisRateLimitStore('rl:agentuserlogin:')
});

async function loadLink(req, res, next) {
  try {
    const agent = await agents.getAgentByUserCode(req.params.code);
    if (!agent) return next('router'); // অচেনা লিংক → সাইটের সাধারণ 404
    req.linkAgent = agent;
    return next();
  } catch (err) {
    console.error('agent user link load error:', err.message);
    return res.status(503).render('error', { user: null, message: req.t('auth_status_unavailable') });
  }
}

router.get('/:code', loadLink, (req, res) => {
  // এই এজেন্টের ইউজার হিসেবে লগইন করা থাকলে সোজা সাইটে
  if (req.agentUser && req.agentUser.agentId === req.linkAgent.id) return res.redirect('/');
  return res.render('agent/user-login', { code: req.params.code, error: null, username: '' });
});

router.post('/:code/login', userLoginLimiter, loadLink, async (req, res) => {
  const { username, password } = req.body || {};
  let user;
  try {
    user = await agents.authenticateAgentUser(req.params.code, username, password);
  } catch (err) {
    const key = err instanceof agents.AgentError ? err.code : 'agent_err_generic';
    if (!(err instanceof agents.AgentError)) console.error('agent user login error:', err.message);
    return res.status(401).render('agent/user-login', {
      code: req.params.code, error: req.t(key), username: String(username || '').slice(0, 20)
    });
  }
  try {
    const { completeLogin } = require('./auth');
    const target = await completeLogin(req, user, null);
    return res.redirect(target);
  } catch (err) {
    console.error('agent user login complete error:', err.message);
    return res.status(503).render('error', { user: null, message: req.t('auth_status_unavailable') });
  }
});

module.exports = router;
