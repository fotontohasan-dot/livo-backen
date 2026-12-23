const express = require('express');
const router = express.Router();
const { requireFeature } = require('../middleware/featureGate');

// পুরো রাউটারে ফিচার গেট — নির্দিষ্ট রুট নয়, রাউটার-লেভেলে বসানো হয়েছে
// যাতে ভবিষ্যতে যোগ হওয়া সাব-রুটও আপনাআপনি সুরক্ষিত থাকে, আর সরাসরি
// URL দিয়ে কোনো পথ বাদ পড়ে না যায়।
router.use(requireFeature('leaderboard'));

const { pool } = require('../db');
const { runAs } = require('../services/dbContext');
const cache = require('../services/cache');
const { withPublicNames } = require('../utils/publicName');

router.get('/', async (req, res) => {
  try {
    const users = await cache.getOrSet('leaderboard:top50', 60, () => runAs('public', async () => {
      const result = await pool.query(`
        SELECT
          u.id, u.username, u.avatar, u.total_points,
          COUNT(b.id) FILTER (WHERE b.status='won') AS wins,
          COUNT(b.id) FILTER (WHERE b.status <> 'void') AS total_bets
        FROM users u
        LEFT JOIN bets b ON b.user_id = u.id
        WHERE u.role='user' AND (u.is_banned IS NULL OR u.is_banned=false) AND u.agent_id IS NULL
        GROUP BY u.id, u.username, u.avatar, u.total_points
        ORDER BY u.total_points DESC
        LIMIT 50
      `);
      return result.rows;
    }));
    const me = req.session && req.session.user;
    res.render('leaderboard', { users: withPublicNames(users, { ownId: me ? me.id : null }) });
  } catch (err) {
    console.error('Leaderboard error:', err);
    req.flash('error', req.t('leaderboard_load_failed'));
    res.render('leaderboard', { users: [] });
  }
});

module.exports = router;
