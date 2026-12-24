// routes/siteApp.js
// খেলোয়াড়দের Android অ্যাপ (site-app/) নামানো। ফাইলটা আসে services/smsDeposit/appRelease.js থেকে।
//
//   GET /app/download    উপরের APP বোতাম: Android-এ সরাসরি ফাইল, iPhone-এ বা অ্যাপ না থাকলে নিয়মের পাতা
//   GET /app/bet420.apk  ফাইল
//   GET /app/update      নিয়মের পাতা
const express = require('express');
const appRelease = require('../services/smsDeposit/appRelease');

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

module.exports = router;
module.exports.safeCurrent = safeCurrent;
module.exports._reset = () => { cached = null; };
