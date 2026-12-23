// routes/dbLiveAdmin.js — mounted at /api/admin/db-live behind isAdminOrNotFound (app.js)
//
//   GET /health   config sanity (sub-merchant vs 9JENAA parent code, key lengths),
//                 signature self-test, API + data-API reachability, sub-merchant
//                 status / maintenance, server egress IP (for whitelisting),
//                 callback URL to register, unresolved transfers, sync cursors.
const express = require('express');
const { providerErrorText } = require('../utils/safeError');
const dbLive = require('../services/dbLiveService');

const router = express.Router();

router.get('/health', async (req, res) => {
  try {
    const report = await dbLive.health();
    res.status(report.ok ? 200 : 503).json({ success: report.ok, ...report });
  } catch (err) {
    res.status(500).json({ success: false, error: providerErrorText(err, 'db-live health') });
  }
});

module.exports = router;
