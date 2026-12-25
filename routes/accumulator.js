const express = require('express');
const router = express.Router();
const { requireFeature } = require('../middleware/featureGate');

// পুরো রাউটারে ফিচার গেট — নির্দিষ্ট রুট নয়, রাউটার-লেভেলে বসানো হয়েছে
// যাতে ভবিষ্যতে যোগ হওয়া সাব-রুটও আপনাআপনি সুরক্ষিত থাকে, আর সরাসরি
// URL দিয়ে কোনো পথ বাদ পড়ে না যায়।
router.use(requireFeature('accumulator'));

const { isAuth } = require('../middleware/auth');
const { placeAccumulator, getUserAccumulators, getOpenMarkets } = require('../services/accumulator');

const { createLimiter } = require('../middleware/rateLimitFactory');
const { userOrIpKey } = require('../middleware/rateLimitPolicy');

// একক বাজির মতোই (routes/matches.js): মিনিটে ৬০টা
const accaLimiter = createLimiter('acca-bet', { windowMs: 60 * 1000, max: 60, keyGenerator: userOrIpKey, message: (req) => req.t('common_rate_limited') });

// অ্যাকুমুলেটর পেজ — ওপেন মার্কেট + আমার বাজি
router.get('/', isAuth, async (req, res) => {
  try {
    const matches = await getOpenMarkets();
    const myAccas = await getUserAccumulators(req.session.user.id);
    res.render('accumulator', { user: req.session.user, matches, myAccas });
  } catch (err) {
    console.error('accumulator page error:', err.message);
    res.render('accumulator', { user: req.session.user, matches: [], myAccas: [] });
  }
});

// বাজি স্থাপন (JSON)
router.post('/place', isAuth, accaLimiter, async (req, res) => {
  try {
    const { stake, selections } = req.body;
    let sel = selections;
    if (typeof sel === 'string') {
      try { sel = JSON.parse(sel); } catch (e) { sel = []; }
    }
    const rawRef = req.get('Idempotency-Key') || req.body.client_ref;
    const clientRef = rawRef ? String(rawRef) : null;
    if (clientRef && !/^[A-Za-z0-9_-]{8,64}$/.test(clientRef)) return res.status(400).json({ success: false, message: 'Invalid idempotency key' });
    const result = await placeAccumulator(req.session.user.id, stake, sel, req.lang, clientRef);
    res.json(result);
  } catch (err) {
    console.error('accumulator place error:', err.message);
    res.json({ success: false, message: req.t('common_server_error') });
  }
});

module.exports = router;
