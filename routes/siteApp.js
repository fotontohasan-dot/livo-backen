// routes/siteApp.js
// খেলোয়াড়দের Android অ্যাপ (site-app/) নামানো। ফাইলটা আসে services/smsDeposit/appRelease.js থেকে।
//
//   GET /app/download    উপরের APP বোতাম: Android-এ সরাসরি ফাইল, iPhone-এ বা অ্যাপ না থাকলে নিয়মের পাতা
//   GET /app/bet420.apk  ফাইল
//   GET /app/update      নিয়মের পাতা
//   POST /app/installed  অ্যাপ থেকে প্রথমবার ঢোকা: লেখা হয়, বোনাস যোগ হয় (services/appInstall.js)
const express = require('express');
const appRelease = require('../services/smsDeposit/appRelease');
const appInstall = require('../services/appInstall');
const { isAuth } = require('../middleware/auth');
const { createLimiter } = require('../middleware/rateLimitFactory');
const { userOrIpKey } = require('../middleware/rateLimitPolicy');

const router = express.Router();
const CHECK_MS = 60 * 1000;
let cached = null; // { version, apk, at }: একই ফাইল প্রতিবার ডাটাবেস থেকে আনা হয় না

async function current() {
  if (cached && Date.now() - cached.at < CHECK_MS) return cached;
  const info = await appRelease.latest('bet420');
  if (!info) return null;
  if (!cached || cached.version !== info.version) {
    const row = await appRelease.file('bet420');
    if (!row) return null;
    cached = { version: row.version, apk: row.apk };
  }
  cached.at = Date.now();
  return cached;
}
/** ভুল হলে null: পাতা তবু খোলে, শুধু বোতামটা বন্ধ থাকে */
const safeCurrent = () => current().catch((e) => { console.error('site app error:', e.message); return null; });
const isApple = (req) => /iPhone|iPad|iPod/i.test(req.get('user-agent') || '');

router.get('/update', async (req, res) => res.render('app/update', { release: await safeCurrent() }));

router.get('/download', async (req, res) => {
  const ready = !isApple(req) && await safeCurrent();
  res.redirect(ready ? `/app/bet420.apk?v=${ready.version}` : '/app/update');
});

router.get('/bet420.apk', async (req, res) => {
  const app = await safeCurrent();
  if (!app) return res.redirect('/app/update');
  res.set({ 'Content-Type': 'application/vnd.android.package-archive', 'Content-Disposition': 'attachment; filename="Bet420.apk"', 'Cache-Control': 'public, max-age=300' });
  return res.send(app.apk);
});

const DEVICE_COOKIE = 'bet420_app';
const installLimiter = createLimiter('app-installed', { windowMs: 60 * 1000, max: 10, keyGenerator: userOrIpKey, message: (req) => req.t('common_rate_limited') });
router.post('/installed', isAuth, installLimiter, async (req, res) => {
  const platform = res.locals.inApp ? 'android' : isApple(req) && req.body.standalone === true ? 'ios' : null;
  // এজেন্টের ইউজার কোনো বোনাস পায় না
  if (!platform || res.locals.isAgentUser) return res.json({ success: false });
  try {
    const deviceUsed = new RegExp(`(^|;\\s*)${DEVICE_COOKIE}=1`).test(req.get('cookie') || '');
    // অ্যাপের UA-তে Dev/<hash> থাকে (site-app); একই ফোনে একবারই বোনাস
    const devMatch = / Dev\/([0-9a-f]{16,64})\b/.exec(req.get('user-agent') || '');
    const r = await appInstall.record(req.session.user.id, { platform, deviceUsed, deviceHash: devMatch ? devMatch[1] : null });
    if (r.bonus > 0) {
      req.session.user.coins = r.balance;
      res.cookie(DEVICE_COOKIE, '1', { maxAge: 5 * 365 * 24 * 3600 * 1000, httpOnly: true, sameSite: 'lax', secure: process.env.NODE_ENV === 'production' });
    }
    return res.json({ success: true, bonus: r.bonus, newBalance: r.balance });
  } catch (e) {
    console.error('app installed error:', e.message);
    return res.status(500).json({ success: false });
  }
});

module.exports = router;
module.exports.safeCurrent = safeCurrent;
module.exports._reset = () => { cached = null; };
