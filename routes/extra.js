const express = require('express');
const router = express.Router();
const { isAuth } = require('../middleware/auth');
const { requireFeature } = require('../middleware/featureGate');
const { pool } = require('../db');
const { uploadsDisabled } = require('../middleware/uploadsDisabled');
const { createLimiter, ipKeyGenerator } = require('../middleware/rateLimitFactory');
const { buildUrl } = require('../utils/publicUrl');

// KYC জমাদানে সীমা — পরিচয়পত্র/ডকুমেন্ট বারবার জমা দেওয়া স্প্যাম/রিসোর্স অপব্যবহার
// (অ্যাডমিন রিভিউ কিউ ভরিয়ে ফেলা) ঠেকাতে ঘণ্টায় সর্বোচ্চ ৫ বার।
const kycLimiter = createLimiter('kyc_submit', {
  windowMs: 60 * 60 * 1000,
  max: 5,
  message: (req) => req.t('kyc_rate_limited'),
  keyGenerator: (req) => (req.session && req.session.user) ? `u_${req.session.user.id}` : ipKeyGenerator(req.ip)
});

// ==== KYC ইনপুট ভ্যালিডেশন ====
const KYC_NAME_RE = /^[\p{L}\p{M}\s.'-]{2,60}$/u;
const kycCrypto = require('../utils/kycCrypto');
const { maskStored } = require('../utils/maskId');
const KYC_DOCNUM_RE = /^[A-Za-z0-9\-\s]{3,30}$/;
const KYC_DOCTYPE_RE = /^[A-Za-z_\-\s]{2,40}$/;

// জন্মতারিখ 'YYYY-MM-DD' — আসল তারিখ, বয়স ১৮–১২০; নইলে null
function parseBirthDate(raw, now = new Date()) {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(typeof raw === 'string' ? raw.trim() : '');
  if (!m) return null;
  const [y, mo, d] = m.slice(1).map(Number);
  const dt = new Date(Date.UTC(y, mo - 1, d));
  if (dt.getUTCFullYear() !== y || dt.getUTCMonth() !== mo - 1 || dt.getUTCDate() !== d) return null;
  const age = now.getUTCFullYear() - y - (now.getUTCMonth() + 1 < mo || (now.getUTCMonth() + 1 === mo && now.getUTCDate() < d) ? 1 : 0);
  return age >= 18 && age <= 120 ? m[0] : null;
}

router.post('/kyc/upload', isAuth, uploadsDisabled);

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

// KYC বন্ধ থাকলে (ডিফল্ট) পাতা ও জমা দুটোই বন্ধ; কেউ পুরনো লিংকে এলে প্রোফাইলে যায়
async function kycOpen(req, res, next) {
    try {
        if (await require('../services/withdrawPolicy').isKycRequired()) return next();
    } catch (err) {
        console.error('kyc setting error:', err.message);
    }
    return res.redirect('/profile');
}

// KYC পেজ (বর্তমান স্টাস সহ)
router.get('/kyc', isAuth, kycOpen, async (req, res) => {
    try {
        const r = await pool.query(
            `SELECT k.id, k.full_name, k.document_type, ${kycCrypto.columns('k')}, k.status, k.reject_reason, k.created_at
               FROM kyc_requests k WHERE user_id = $1 ORDER BY created_at DESC LIMIT 1`,
            [req.session.user.id]
        );
        const kyc = kycCrypto.readRow(r.rows[0]) || null;
        // নম্বর খোলা না গেলে (সার্ভারের কী বদলেছে) শেষ ৪ অক্ষরই দেখানো হয়
        if (kyc && kyc.document_number === null) kyc.document_number = maskStored(kyc);
        res.render('kyc', { kyc, loadError: false });
    } catch (err) {
        console.error('kyc page error:', err.message);
        // আগে এখানে `{ kyc: null }` রেন্ডার হত — অর্থাৎ ডেটাবেস ব্যর্থ হলে
        // পেজটা হুবহু "আপনি এখনো KYC জমা দেননি" অবস্থার মতো দেখাত। ইউজার
        // তখন আবার জমা দিতে যেত, অথচ তার আগের অনুরোধ হয়তো approved। তাই
        // দুটো অবস্থা এখন আলাদা: loadError=true মানে "জানা যায়নি"।
        res.render('kyc', { kyc: null, loadError: true });
    }
});

// KYC সাবমিট
router.post('/kyc', isAuth, kycOpen, kycLimiter, async (req, res) => {
    const userId = req.session.user.id;
    // শুধু লেখা তথ্য — ফাইল বা ছবির ঠিকানা নেওয়া হয় না (পাঠালেও উপেক্ষিত)
    const text = (k) => (typeof req.body[k] === 'string' ? req.body[k].trim() : '');
    const full_name = text('full_name');
    const document_type = text('document_type');
    const document_number = text('document_number');
    const birthDate = parseBirthDate(req.body.date_of_birth);
    const reject = (key) => { req.flash('error', req.t(key)); return res.redirect('/extra/kyc'); };

    if (!full_name || !document_number) return reject('kyc_name_and_number_required');
    if (!KYC_NAME_RE.test(full_name)) return reject('common_name_invalid_characters');
    if (!KYC_DOCNUM_RE.test(document_number)) return reject('kyc_document_number_format');
    if (document_type && !KYC_DOCTYPE_RE.test(document_type)) return reject('kyc_document_type_invalid');
    if (!birthDate) return reject('kyc_birth_date_invalid');

    try {
        // আগের পেন্ডিং রকোয়েস্ট থাকলে নতুন করে নয়
        const existing = await pool.query(
            "SELECT status FROM kyc_requests WHERE user_id = $1 AND status IN ('pending', 'approved') ORDER BY created_at DESC LIMIT 1",
            [userId]
        );
        if (existing.rows[0]) {
            // অনুমোদিত হলে আবার জমা নয় — নইলে নতুন pending অনুরোধ উইথড্র আটকে দিত
            return reject(existing.rows[0].status === 'approved' ? 'kyc_approved_title' : 'kyc_request_already_pending');
        }

        // উপরের SELECT-টা দ্রুত ও বন্ধুত্বপূর্ণ বার্তা দেয়, কিন্তু সেটাই একমাত্র
        // ভরসা নয় — সমান্তরাল দুটো সাবমিশন দুটোই ওই চেক পাস করতে পারে।
        // আসল নিশ্চয়তা DB-র partial unique index (uniq_kyc_pending_per_user)।
        // দুই টেবিল একই ট্রানজেকশনে, যাতে রিকোয়েস্ট ঢুকে গিয়ে users.kyc_status
        // পিছিয়ে না থাকে।
        const c = kycCrypto.toColumns({ userId, documentNumber: document_number, birthDate });
        const client = await pool.connect();
        try {
            await client.query('BEGIN');
            await client.query(
                `INSERT INTO kyc_requests (user_id, full_name, document_type, document_number, date_of_birth, status,
                                           document_number_enc, date_of_birth_enc, document_number_last4, enc_key_version)
                 VALUES ($1, $2, $3, $4, $5, 'pending', $6, $7, $8, $9)`,
                [userId, full_name, document_type || null, c.document_number, c.date_of_birth,
                    c.document_number_enc, c.date_of_birth_enc, c.document_number_last4, c.enc_key_version]
            );
            await client.query("UPDATE users SET kyc_status = 'pending' WHERE id = $1", [userId]);
            await client.query('COMMIT');
        } catch (e) {
            await client.query('ROLLBACK').catch(() => {});
            if (e.code === '23505') { // unique_violation — অন্য রিকোয়েস্ট আগে ঢুকে গেছে
                req.flash('error', req.t('kyc_request_already_pending'));
                return res.redirect('/extra/kyc');
            }
            throw e;
        } finally {
            client.release();
        }

        req.flash('success', req.t('kyc_submitted'));
        res.redirect('/extra/kyc');
    } catch (err) {
        console.error('kyc submit error:', err.message);
        req.flash('error', req.t('common_submit_failed'));
        res.redirect('/extra/kyc');
    }
});

module.exports = router;
