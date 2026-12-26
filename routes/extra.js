const express = require('express');
const router = express.Router();
const { isAuth } = require('../middleware/auth');
const { requireFeature } = require('../middleware/featureGate');
const { pool } = require('../db');
const { buildUrl } = require('../utils/publicUrl');

router.get('/invitation', isAuth, requireFeature('referral'), async (req, res) => {
    try {
        const userResult = await pool.query('SELECT id, referral_code FROM users WHERE id = $1', [req.session.user.id]);
        const { id, referral_code } = userResult.rows[0] || {};
        const referralCode = referral_code || 'N/A';
        const referrals = await pool.query('SELECT COUNT(*) FROM users WHERE referred_by_id = $1', [id]);
        const referralLink = buildUrl(req, `/register?ref=${encodeURIComponent(referralCode)}`);
        const { totalEarnings } = await require('../services/referral').getReferralStats(id);
        res.render('extra/invitation', { referralCode, referralLink, referralCount: parseInt(referrals.rows[0].count), bonusEarned: totalEarnings });
    } catch (err) {
        // PHASE 5 cleanup: আগে এখানে extra/placeholder রেন্ডার হতো — অর্থাৎ
        // DB সমস্যা হলে ইউজার একটা খালি "শীঘ্রই আসছে" পেজ দেখত এবং ভাবত
        // ফিচারটাই তৈরি হয়নি, অথচ views/extra/invitation.ejs আগে থেকেই আছে।
        // এখন অন্য সব রুটের মতোই সৎ এরর পেজ, যাতে সমস্যাটা ধরা পড়ে।
        console.error('invitation page error:', err.message);
        res.status(500).render('error', { message: req.t('common_server_error_short') });
    }
});

router.get('/promotion', isAuth, requireFeature('promotions'), (req, res) => {
    res.render('extra/promotion');
});

router.get('/faq', (req, res) => {
    res.render('extra/faq');
});

module.exports = router;
