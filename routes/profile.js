const express = require('express');
const { rateLimit } = require('express-rate-limit');
const { ipKeyGenerator } = require('express-rate-limit');
const { PROFILE_COLS } = require('../utils/listColumns');
const router = express.Router();
const { parseNumber } = require('../utils/numberRules');
const { normalizePhone, isValidPhone, isAllowedUsername } = require('../utils/identity');
const { pool } = require('../db');
const { requireFeature } = require('../middleware/featureGate');
const { getBaseUrl } = require('../utils/publicUrl');
const cache = require('../services/cache');
const cacheKeys = require('../services/cacheKeys');
const { listActiveSessions, revokeAllOtherSessions, revokeDeviceSession, listLoginHistory } = require('../services/deviceTracking');
const { isWeakPin, createPin, updatePin, resetPinWithPassword, pinNeedsAdminReset, verifyPin, getPinStatus, passwordMatchesPin, pinMatchesPassword } = require('../services/withdrawPin');
const { logAdminAction } = require('../services/fraudDetection');
const { redirectBack } = require('../utils/redirectBack');
const { createLimiter } = require('../middleware/rateLimitFactory');
const { isAuth } = require('../middleware/auth');
const { walletKindMatchesName } = require('../utils/walletKind');
const { notifySecurity } = require('../services/notify');
const passwordHash = require('../services/passwordHash');
const { getTodayReward, claimDailyReward } = require('../services/dailyReward');
const { hasApprovedDeposit } = require('../services/depositGate');
const { getReferralStats, buildShareLinks } = require('../services/referral');
const { getReferralFunnel } = require('../services/referralClicks');
const { getCashbackStatus, claimCashback } = require('../services/cashback');
const { getVipStatus, listScratchCards, claimScratchCard } = require('../services/vip');
const { getMissions, claimMission } = require('../services/missions');
const { getSegments, canSpin, spin, getHistory: getWheelHistory, getTodayResult } = require('../services/wheel');
const { getLoyalty, redeemPoints } = require('../services/loyalty');
const { getStreak, claimStreakBonus } = require('../services/streak');
const { getBadges, claimBadgeReward } = require('../services/badges');
const { getAllFreeBets, claimFreeBet } = require('../services/freebet');
const { getWeeklyStatus, claimWeekly, getMonthlyStatus, claimMonthly } = require('../services/periodicReward');
const { getShareStatus, claimShare } = require('../services/social');
const { getLeaderboard, getPastContests } = require('../services/contest');
const withdrawPolicy = require('../services/withdrawPolicy');
const businessTime = require('../utils/businessTime');
const { validateForAccount, ACCOUNT_COLUMNS } = require('../utils/passwordPolicy');
const { getRewardStatus, claimRedPacket, claimGoldenEgg } = require('../services/redpacket');
const { getRewardBadges, getRewardBadgesCached } = require('../services/rewardBadges');


// PIN তৈরি/পরিবর্তন/রিসেট — প্রতি ইউজারে ১৫ মিনিটে সর্বোচ্চ ৬ বার (ব্রুট-ফোর্স ঠেকাতে)।
const accountSecurityLimiter = createLimiter('account_security', {
  windowMs: 15 * 60 * 1000,
  max: 6,
  message: (req) => req.t('common_rate_limited_15m'),
  keyGenerator: (req) => (req.session && req.session.user) ? `u_${req.session.user.id}` : ipKeyGenerator(req.ip)
});

router.get('/', isAuth, async (req, res) => {
  // এজেন্ট-ইউজার: নিজের সাদামাটা অ্যাকাউন্ট পেজ (ব্যালেন্স, এজেন্টের দেওয়া-নেওয়া, ইতিহাস) — middleware/agentUserGuard.js
  if (req.agentUser) {
    try {
      return await require('../middleware/agentUserGuard').renderAccount(req, res);
    } catch (err) {
      console.error('agent user account page error:', err.message);
      return res.redirect('/');
    }
  }
  try {
    const user = await pool.query(`SELECT ${PROFILE_COLS} FROM users WHERE id=$1`, [req.session.user.id]);

    res.render('profile/index', {
      user: user.rows[0],
      profileUser: user.rows[0]
    });
  } catch (err) {
    console.error('Profile error:', err);
    req.flash('error', req.t('profile_msg_01'));
    res.redirect('/');
  }
});

router.get('/api/balance', isAuth, async (req, res) => {
  try {
    const result = await pool.query('SELECT coins FROM users WHERE id=$1', [req.session.user.id]);
    if (!result.rows[0]) return res.status(404).json({ success: false, error: req.t('profile_msg_02') });
    req.session.user.coins = result.rows[0].coins;
    res.json({ success: true, coins: result.rows[0].coins });
  } catch (err) {
    console.error('balance api error:', err.message);
    res.status(500).json({ success: false, error: req.t('profile_msg_03') });
  }
});

router.post('/update', isAuth, async (req, res) => {
  try {
    const username = typeof req.body.username === 'string' ? req.body.username.trim() : '';
    if (!isAllowedUsername(username)) throw new Error('invalid username');
    const dup = await pool.query('SELECT id FROM users WHERE LOWER(username) = LOWER($1) AND id <> $2', [username, req.session.user.id]);
    if (dup.rows.length) throw new Error('username taken');
    await pool.query(`UPDATE users SET username=$1 WHERE id=$2`, [username, req.session.user.id]);
    req.session.user.username = username;
    req.flash('success', req.t('profile_msg_04'));
  } catch (err) {
    req.flash('error', req.t('profile_msg_05'));
  }
  res.redirect('/profile');
});

router.post('/update-personal', isAuth, async (req, res) => {
  try {
    const fullName = typeof req.body.full_name === 'string' ? req.body.full_name.trim().slice(0, 100) : '';
    const phone = normalizePhone(req.body.phone) || '';
    if (phone && !isValidPhone(phone)) throw new Error('invalid phone');
    const cur = (await pool.query('SELECT phone, password FROM users WHERE id=$1', [req.session.user.id])).rows[0];
    if (!cur) throw new Error('no user');
    if (phone !== (cur.phone || '')) {
      const hold = await withdrawPolicy.resetHold(req.session.user.id);
      if (hold.blocked) {
        req.flash('error', withdrawPolicy.holdMessage(req.t, hold));
        return res.redirect('/profile/security/personal');
      }
      // Phone is a login/reset identifier: changing it needs the account password.
      const cp = req.body.current_password || req.body.currentPassword;
      if (!cp || !(await passwordHash.verify(cp, cur.password))) throw new Error('password required');
      if (phone) {
        const dup = await pool.query('SELECT id FROM users WHERE phone = $1 AND id <> $2', [phone, req.session.user.id]);
        if (dup.rows.length) throw new Error('phone taken');
      }
    }
    await pool.query(`UPDATE users SET full_name=$1, phone=$2 WHERE id=$3`, [fullName || null, phone || null, req.session.user.id]);
    req.session.user.full_name = fullName;
    req.session.user.phone = phone;
    req.flash('success', req.t('profile_msg_06'));
  } catch (err) {
    req.flash('error', req.t('profile_msg_07'));
  }
  res.redirect('/profile/security/personal');
});

// bank_cards.wallet_kind-এর অনুমোদিত মান — views/profile/cards.ejs-এর kind-toggle (ewallet / crypto)।
// আগে দুই রুটই wallet_kind বাদ দিয়ে INSERT করত, তাই ফর্মে crypto বেছে নিলেও কলামের ডিফল্ট
// 'ewallet' বসত। এখন ফর্মের মান সার্ভারে যাচাই হয়: অজানা/অনুপস্থিত/পুনরাবৃত্ত মান নীরবে
// ডিফল্টে না গিয়ে পরিষ্কার এরর দেয়। সঠিক হিসেবে ধরা হয় শুধু হুবহু মিল (কেস/স্পেস স্বাভাবিকীকরণ নেই)।
const ALLOWED_WALLET_KINDS = Object.freeze(['ewallet', 'crypto']);
function parseWalletKind(value) {
  return typeof value === 'string' && ALLOWED_WALLET_KINDS.includes(value) ? value : null;
}

// পেমেন্ট অ্যাকাউন্ট সংরক্ষণের যাচাই (দুই রুটেই এক): নাম ও নম্বরের ফরম্যাট, ডুপ্লিকেট নয়, সর্বোচ্চ সংখ্যা।
// users রো-র লকের ভেতরে, তাই একসাথে আসা রিকোয়েস্টও সীমা পেরোয় না। সফল হলে null, নইলে এরর-লেখা।
const MAX_BANK_CARDS = 20;
const BANK_NAME_RE = /^[\p{L}\p{M}\p{N}][\p{L}\p{M}\p{N} .,&()\/-]{1,59}$/u;
const BANK_NUMBER_RE = /^[A-Za-z0-9][A-Za-z0-9 _.:\/-]{3,99}$/;
async function saveBankCard(req, walletKind) {
  const bankName = typeof req.body.bank_name === 'string' ? req.body.bank_name.trim() : '';
  const number = typeof req.body.account_number === 'string' ? req.body.account_number.trim() : '';
  if (!BANK_NAME_RE.test(bankName) || !BANK_NUMBER_RE.test(number)) return req.t('profile_msg_card_invalid');
  const userId = req.session.user.id;
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    await client.query('SELECT id FROM users WHERE id = $1 FOR UPDATE', [userId]);
    const r = (await client.query(
      `SELECT COUNT(*)::int AS n, COALESCE(BOOL_OR(bank_name = $2 AND account_number = $3), false) AS dup FROM bank_cards WHERE user_id = $1`,
      [userId, bankName, number])).rows[0];
    let problem = null;
    if (r.dup) problem = req.t('profile_msg_card_duplicate');
    else if (r.n >= MAX_BANK_CARDS) problem = req.t('profile_msg_card_limit').replace('{value}', MAX_BANK_CARDS);
    else {
      await client.query(
        'INSERT INTO bank_cards (user_id, bank_name, account_number, wallet_kind) VALUES ($1, $2, $3, $4)',
        [userId, bankName, number, walletKind]);
    }
    await client.query(problem ? 'ROLLBACK' : 'COMMIT');
    if (!problem) await notifySecurity(userId, 'card_added', { name: bankName, last: number.slice(-4) });
    return problem;
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    throw e;
  } finally {
    client.release();
  }
}

router.post('/add-bank-card', isAuth, withdrawPolicy.blockDuringHold('/profile/security/bank'), async (req, res) => {
  try {
    const { bank_name } = req.body;
    const walletKind = parseWalletKind(req.body.wallet_kind);
    if (!walletKind) {
      req.flash('error', req.t('profile_msg_wallet_kind_invalid'));
      return res.redirect('/profile/security/bank');
    }
    // wallet_kind ও bank_name মিলতে হবে (crypto ↔ USDT/Bitcoin…, ewallet ↔ ক্রিপ্টো-নাম নয়); নইলে সংরক্ষণ নয়
    if (!walletKindMatchesName(walletKind, bank_name)) {
      req.flash('error', req.t('profile_msg_wallet_name_mismatch'));
      return res.redirect('/profile/security/bank');
    }
    // নাম আর নেওয়া হয় না — টাকা তোলার নিরাপত্তা উত্তোলন পাসওয়ার্ড দিয়ে
    const problem = await saveBankCard(req, walletKind);
    req.flash(problem ? 'error' : 'success', problem || req.t('profile_msg_08'));
  } catch (err) {
    req.flash('error', req.t('profile_msg_09'));
  }
  res.redirect('/profile/security/bank');
});

router.post('/delete-bank-card/:id', isAuth, withdrawPolicy.blockDuringHold('/profile/security/bank'), async (req, res) => {
  try {
    await pool.query(`DELETE FROM bank_cards WHERE id=$1 AND user_id=$2`, [req.params.id, req.session.user.id]);
    req.flash('success', req.t('profile_msg_10'));
  } catch (err) {
    req.flash('error', req.t('profile_msg_11'));
  }
  res.redirect('/profile/security/bank');
});

router.post('/change-password', isAuth, async (req, res) => {
  try {
    const { current_password, new_password, currentPassword, newPassword, confirmPassword } = req.body;
    const cp = current_password || currentPassword;
    const np = new_password || newPassword;

    if (confirmPassword && np !== confirmPassword) {
      req.flash('error', req.t('profile_msg_12'));
      return res.redirect('/profile/security/login-password');
    }

    const roleRow = await pool.query(`SELECT ${ACCOUNT_COLUMNS} FROM users WHERE id=$1`, [req.session.user.id]);
    const policy = validateForAccount(np, roleRow.rows[0]);
    if (!policy.valid) {
      req.flash('error', req.t(policy.reason));
      return res.redirect('/profile/security/login-password');
    }
    if (await passwordMatchesPin(req.session.user.id, np)) {
      req.flash('error', req.t('password_same_as_pin'));
      return res.redirect('/profile/security/login-password');
    }

    const user = await pool.query('SELECT password FROM users WHERE id=$1', [req.session.user.id]);
    if (!cp || !(await passwordHash.verify(cp, user.rows[0].password))) {
      req.flash('error', req.t('profile_msg_13'));
      return res.redirect('/profile/security/login-password');
    }
    const hashed = await passwordHash.hash(np);
    await pool.query(`UPDATE users SET password=$1, password_changed_at=NOW(), must_reset_password=false, password_unusable=false WHERE id=$2`, [hashed, req.session.user.id]);
    cache.del(`auth:active:${req.session.user.id}`).catch(() => {});
    // পাসওয়ার্ড বদলের পর অন্য সব ডিভাইসের পুরনো সেশন বাতিল (সেশন হাইজ্যাক ঝুঁকি কমায়);
    // বর্তমান সেশন চালু থাকে। routes/auth.js-এর password-reset-এও একই আচরণ।
    try {
      await revokeAllOtherSessions(req.session.user.id, req.sessionID, 'PASSWORD_CHANGE', { deep: roleRow.rows[0].role === 'admin' });
    } catch (e) {
      console.error('revokeAllOtherSessions error:', e.message);
    }
    req.flash('success', req.t('profile_msg_14'));
    res.redirect('/profile/security/login-password');
  } catch (err) {
    req.flash('error', req.t('profile_msg_15'));
    res.redirect('/profile/security/login-password');
  }
});

// ট্রানজেকশন (ফান্ডস) পাসওয়ার্ড — এটা লগইন পাসওয়ার্ড থেকে সম্পূর্ণ আলাদা,
// আলাদা কলামে (users.transaction_password) সংরক্ষিত হয়। প্রথমবার সেট করার
// সময় "বর্তমান পাসওয়ার্ড" চাওয়া হয় না (তখনও কিছু সেট করাই নেই); আগে থেকে
// একটা থাকলে সেটা যাচাই করে তবেই বদলানো যায়। ফর্মে কয়টা ফিল্ড দেখানো হবে
// সেটাও এই একই শর্তে (user.transaction_password আছে কিনা) security.ejs-এ ঠিক হয়।
router.post('/set-transaction-password', isAuth, withdrawPolicy.blockDuringHold('/profile/security/transaction-password'), async (req, res) => {
  try {
    const { currentPassword, newPassword, confirmPassword } = req.body;

    if (!newPassword || newPassword !== confirmPassword) {
      req.flash('error', req.t('profile_msg_16'));
      return res.redirect('/profile/security/transaction-password');
    }

    const userRes = await pool.query('SELECT password, transaction_password FROM users WHERE id=$1', [req.session.user.id]);
    const existing = userRes.rows[0];

    if (!newPassword || newPassword.length < 8) {
      req.flash('error', req.t('profile_msg_16'));
      return res.redirect('/profile/security/transaction-password');
    }
    if (existing.transaction_password) {
      if (!currentPassword || !(await passwordHash.verify(currentPassword, existing.transaction_password))) {
        req.flash('error', req.t('profile_msg_17'));
        return res.redirect('/profile/security/transaction-password');
      }
    } else {
      // সরাসরি পাসওয়ার্ড রিসেটের পর লগইন পাসওয়ার্ড প্রমাণ নয় — PIN-এর মতোই অ্যাডমিনের রিসেট লাগে
      if (await pinNeedsAdminReset(req.session.user.id)) {
        req.flash('error', req.t('pin_needs_support'));
        return res.redirect('/profile/security/transaction-password');
      }
      // First set: prove ownership with the login password.
      const loginPassword = req.body.loginPassword || req.body.current_password;
      if (!loginPassword || !(await passwordHash.verify(loginPassword, existing.password))) {
        req.flash('error', req.t('profile_msg_17'));
        return res.redirect('/profile/security/transaction-password');
      }
    }

    const hashed = await passwordHash.hash(newPassword, 10);
    await pool.query(`UPDATE users SET transaction_password=$1 WHERE id=$2`, [hashed, req.session.user.id]);
    req.flash('success', existing.transaction_password ? req.t('profile_msg_18') : req.t('profile_msg_19'));
    res.redirect('/profile/security/transaction-password');
  } catch (err) {
    console.error('set-transaction-password error:', err.message);
    req.flash('error', req.t('profile_msg_20'));
    res.redirect('/profile/security/transaction-password');
  }
});

// বাজির ইতিহাস ও লাভ-লস — স্পোর্টস + সব ক্যাসিনো গেম, ধরন অনুযায়ী ট্যাব (services/betHistory.js)।
// দুই পেজ একই ভিউ ও ফিল্টার: /history তালিকা, /stats ধরন-প্রতি হিসাবের টেবিল; নিচে সারাংশ।
function betHistoryPage(page) {
  return async (req, res) => {
    try {
      const h = await require('../services/betHistory').getBetHistory(req.session.user.id, req.query);
      res.render('profile/history', { user: req.session.user, h, page });
    } catch (err) {
      console.error(`bet ${page} error:`, err.message);
      req.flash('error', req.t(page === 'stats' ? 'profile_msg_22' : 'profile_msg_21'));
      res.redirect('/profile');
    }
  };
}
router.get('/history', isAuth, betHistoryPage('history'));
router.get('/stats', isAuth, betHistoryPage('stats'));

const SECURITY_TABS = ['personal', 'bank', 'security', 'devices'];
// পুরনো/ভিন্ন URL (লগইন-পাসওয়ার্ড, ট্রানজেকশন-পাসওয়ার্ড) 'security' ট্যাবেই খোলে।
const SECURITY_TAB_ALIASES = { 'login-password': 'security', 'transaction-password': 'security' };
router.get('/security{/:tab}', isAuth, async (req, res) => {
  const requestedTab = SECURITY_TAB_ALIASES[req.params.tab] || req.params.tab;
  const activeTab = SECURITY_TABS.includes(requestedTab) ? requestedTab : 'personal';
  try {
    const cards = await pool.query('SELECT id, user_id, bank_name, account_number, holder_name, wallet_kind, created_at FROM bank_cards WHERE user_id = $1 ORDER BY created_at DESC', [req.session.user.id]);
    const hasCryptoWallet = cards.rows.some(c => c.wallet_kind === 'crypto');
    const hasEwallet = cards.rows.some(c => c.wallet_kind !== 'crypto');
    let pinStatus = { configured: false, locked: false };
    try { pinStatus = await getPinStatus(req.session.user.id); } catch (e) {}

    let activeSessions = [];
    let recentLogins = [];
    try {
      activeSessions = await listActiveSessions(req.session.user.id, req.sessionID);
      recentLogins = await listLoginHistory(req.session.user.id, 5, 0);
    } catch (e) { console.error('security devices load error:', e.message); }

    // ==================== Security Center — ইমেইল ভেরিফিকেশন ও পাসওয়ার্ড স্ট্যাটাস (সবসময় DB থেকে ফ্রেশ, সেশন স্টেল হতে পারে) ====================
    let emailStatus = { verified: true, hasEmail: false, lastSentAt: null };
    let passwordChangedAt = null;
    try {
      const u = await pool.query(
        'SELECT email, email_verified, last_verification_sent_at, password_changed_at FROM users WHERE id = $1',
        [req.session.user.id]
      );
      if (u.rows[0]) {
        emailStatus = {
          verified: !!u.rows[0].email_verified,
          hasEmail: !!u.rows[0].email,
          lastSentAt: u.rows[0].last_verification_sent_at
        };
        passwordChangedAt = u.rows[0].password_changed_at;
      }
    } catch (e) { console.error('security email/password status load error:', e.message); }

    // সাম্প্রতিক অ্যাক্টিভিটি — লগইন + ডিপোজিট/উইথড্র + রিওয়ার্ড/VIP, একই cache key পুনঃব্যবহার করা হয়েছে যাতে ডুপ্লিকেট কোয়েরি না হয়
    let recentActivity = [];
    try {
      recentActivity = await cache.getOrSet(`profile:recent:${req.session.user.id}`, 20, async () => {
        const r = await pool.query(
          `(SELECT 'login' AS kind, created_at, NULL::numeric AS amount FROM login_logs WHERE user_id=$1 ORDER BY created_at DESC LIMIT 5)
           UNION ALL
           (SELECT type AS kind, created_at, amount FROM payment_requests WHERE user_id=$1 AND status='approved' ORDER BY created_at DESC LIMIT 5)
           UNION ALL
           (SELECT CASE WHEN type='vip_upgrade' THEN 'vip_upgrade' ELSE 'reward_claim' END AS kind, created_at, amount
              FROM coin_transactions WHERE user_id=$1 AND amount > 0
                AND type IN ('badge','mission','loyalty_redeem','weekly_cashback','monthly_reward','social_share','daily_bonus','cashback','free_bet','lucky_wheel','vip_upgrade','win_streak')
              ORDER BY created_at DESC LIMIT 5)
           ORDER BY created_at DESC LIMIT 10`,
          [req.session.user.id]
        );
        return r.rows;
      });
    } catch (e) { console.error('security recent activity error:', e.message); }

    let resetHoldMessage = null;
    try {
      const hold = await withdrawPolicy.resetHold(req.session.user.id);
      if (hold.blocked) resetHoldMessage = withdrawPolicy.holdMessage(req.t, hold);
    } catch (e) { console.error('security hold status error:', e.message); }

    const personalInfoComplete = !!(req.session.user.full_name && req.session.user.phone);
    const lastLogin = recentLogins[0] || null;

    // ==================== নিরাপত্তা শতাংশ — ৫টি আইটেম, প্রতিটি ২০% ====================
    const safetyChecks = [personalInfoComplete, hasCryptoWallet, hasEwallet, !!passwordChangedAt, !!(pinStatus && pinStatus.configured)];
    const safetyScore = safetyChecks.filter(Boolean).length * 20;
    const safetyLevel = safetyScore >= 80 ? 'high' : (safetyScore >= 40 ? 'medium' : 'low');

    res.render('profile/security', {
      user: req.session.user, bankCards: cards.rows, hasCryptoWallet, hasEwallet, pinStatus, activeSessions, recentLogins,
      emailStatus, passwordChangedAt, recentActivity, loadError: false,
      personalInfoComplete, lastLogin, safetyScore, safetyLevel, activeTab, resetHoldMessage, isDetail: !!req.params.tab
    });
  } catch (err) {
    // খালি bankCards দেখলে ইউজার ভাবতে পারে তার সংরক্ষিত ওয়ালেট মুছে
    // গেছে — এটাই withdraw-এর গন্তব্য, তাই "খালি" আর "জানা যায়নি" আলাদা।
    console.error('security page error:', err.message);
    res.render('profile/security', {
      user: req.session.user, bankCards: [], hasCryptoWallet: false, hasEwallet: false, pinStatus: { configured: false, locked: false }, activeSessions: [], recentLogins: [],
      emailStatus: { verified: true, hasEmail: false, lastSentAt: null }, passwordChangedAt: null, recentActivity: [], loadError: true,
      personalInfoComplete: false, lastLogin: null, safetyScore: 0, safetyLevel: 'low', activeTab, isDetail: !!req.params.tab
    });
  }
});


// ==================== দায়িত্বশীল গেমিং ====================
router.get('/responsible', isAuth, async (req, res) => {
  try {
    const u = await pool.query(
      `SELECT daily_deposit_limit, self_exclude_until FROM users WHERE id = $1`,
      [req.session.user.id]
    );
    res.render('profile/responsible', { user: req.session.user, rg: u.rows[0] || {} });
  } catch (err) {
    console.error('responsible page error:', err.message);
    res.render('profile/responsible', { user: req.session.user, rg: {} });
  }
});

router.post('/responsible/deposit-limit', isAuth, async (req, res) => {
  try {
    const raw = req.body.limit;
    const limit = raw === undefined || raw === '' || String(raw).trim() === '0' ? null : parseNumber(raw, { min: 1, max: 1000000000 });
    if (limit === null && !(raw === undefined || raw === '' || String(raw).trim() === '0')) {
      req.flash('error', req.t('profile_msg_27'));
      return res.redirect('/profile/responsible');
    }
    await pool.query(`UPDATE users SET daily_deposit_limit = $1 WHERE id = $2`, [limit, req.session.user.id]);
    req.flash('success', limit ? req.t('profile_msg_daily_limit_set').replace('{value}', limit) : req.t('profile_msg_daily_limit_removed'));
  } catch (err) {
    console.error('deposit-limit error:', err.message);
    req.flash('error', req.t('profile_msg_28'));
  }
  res.redirect('/profile/responsible');
});

router.post('/responsible/self-exclude', isAuth, async (req, res) => {
  try {
    const days = parseNumber(req.body.days, { min: 1, max: 3650 });
    if (days === null) {
      req.flash('error', req.t('profile_msg_29'));
      return res.redirect('/profile/responsible');
    }
    const until = new Date();
    until.setDate(until.getDate() + days);
    await pool.query(`UPDATE users SET self_exclude_until = $1 WHERE id = $2`, [until, req.session.user.id]);
    // isAuth-এর ৩০ সেকেন্ডের active-status ক্যাশ মুছে দেওয়া — নাহলে অন্য ডিভাইসের সেশন ৩০ সেকেন্ড পর্যন্ত চলত
    await cache.del(cacheKeys.userActiveStatus(req.session.user.id)).catch(() => {});
    req.flash('success', req.t('profile_msg_self_exclude_set').replace('{value}', days));
    return req.session.destroy(() => res.redirect('/login'));
  } catch (err) {
    console.error('self-exclude error:', err.message);
    req.flash('error', req.t('profile_msg_28'));
    res.redirect('/profile/responsible');
  }
});

// ==================== লাকি হুইল ====================
router.get('/wheel', isAuth, requireFeature('lucky_wheel'), async (req, res) => {
  try {
    const segments = getSegments();
    const status = await canSpin(req.session.user.id);
    const history = await getWheelHistory(req.session.user.id);
    res.render('profile/wheel', { user: req.session.user, segments, status, history, remainingToday: status.canSpin ? 1 : 0 });
  } catch (err) {
    console.error('wheel page error:', err.message);
    res.render('profile/wheel', { user: req.session.user, segments: [], status: { canSpin: false }, history: [], remainingToday: 0 });
  }
});

// প্রতি ইউজার/IP-তে মিনিটে সর্বোচ্চ ১০ বার claim/spin রিকোয়েস্ট — বট/স্প্যাম ঠেকাতে
const claimLimiter = rateLimit({
  windowMs: 60 * 1000,
  max: 10,
  standardHeaders: true,
  legacyHeaders: false,
  keyGenerator: (req) => (req.session && req.session.user ? String(req.session.user.id) : ipKeyGenerator(req.ip)),
  handler: (req, res) => res.status(429).json({ ok: false, success: false, message: req.t('profile_msg_30') })
});

router.post('/wheel/spin', isAuth, requireFeature('lucky_wheel'), claimLimiter, async (req, res) => {
  try {
    const result = await spin(req.session.user.id, req.lang);
    // পুরস্কার/জয়ের বার্তা এখানে পাঠানো হয় না — অ্যানিমেশন শেষের আগে ফাঁস হবে।
    // পুরস্কার শুধু GET /wheel/result দেয়।
    if (result && result.success) {
      return res.json({ success: true, index: result.index });
    }
    res.json({ success: false, message: (result && result.message) || req.t('profile_msg_31') });
  } catch (err) {
    console.error('wheel spin error:', err.message);
    res.json({ success: false, message: req.t('profile_msg_31') });
  }
});

// Claim center page (view only: renders a template; all numbers come from the existing status APIs in the browser)
router.get('/claim-center', isAuth, (req, res) => {
  res.render('profile/claim-center', { user: req.session.user });
});

// ==================== ডেইলি মিশন ====================
router.get('/missions', isAuth, requireFeature('missions'), async (req, res) => {
  try {
    const missions = await getMissions(req.session.user.id);
    res.render('profile/missions', { user: req.session.user, missions });
  } catch (err) {
    console.error('missions page error:', err.message);
    res.render('profile/missions', { user: req.session.user, missions: { daily: [], weekly: [], special: [] } });
  }
});

// VIP উপহার কার্ড ঘষা — টাকা তখনই জমা (services/vip.claimScratchCard, ঠিক একবার)
router.post('/vip/scratch/:id', isAuth, requireFeature('vip'), claimLimiter, async (req, res) => {
  try {
    const r = await claimScratchCard(req.session.user.id, req.params.id);
    if (!r.success) return res.status(404).json({ success: false, message: req.t('vip_card_not_found') });
    if (!r.alreadyClaimed && req.session.user) {
      const u = await pool.query('SELECT coins FROM users WHERE id = $1', [req.session.user.id]).catch(() => null);
      if (u && u.rows[0]) req.session.user.coins = u.rows[0].coins;
    }
    res.json({ success: true, amount: r.amount, alreadyClaimed: !!r.alreadyClaimed });
  } catch (err) {
    console.error('vip scratch error:', err.message);
    res.status(500).json({ success: false, message: req.t('common_server_error_short') });
  }
});

router.post('/missions/claim/:id', isAuth, requireFeature('missions'), claimLimiter, async (req, res) => {
  try {
    const result = await claimMission(req.session.user.id, parseInt(req.params.id), req.lang);
    req.flash(result.success ? 'success' : 'error', result.message);
  } catch (err) {
    console.error('mission claim error:', err.message);
    req.flash('error', req.t('profile_msg_31'));
  }
  res.redirect('/profile/missions');
});

// ==================== দৈনিক রিওয়ার্ড ====================
router.get('/rewards', isAuth, requireFeature('daily_rewards'), async (req, res) => {
  try {
    const reward = await getTodayReward(req.session.user.id);
    // ব্যাজ প্রিভিউ ঐচ্ছিক — ব্যর্থ হলেও রিওয়ার্ড পেজ যেন ভেঙে না যায়
    let badgesPreview;
    try {
      const all = await getBadges(req.session.user.id);
      const earned = all.filter(b => b.earned);
      badgesPreview = { totalCount: all.length, earnedCount: earned.length, earned: earned.slice(0, 6) };
    } catch (e) { console.error('rewards badges preview error:', e.message); }
    // ক্লেইম বাকি আইটেমের হাইলাইট — ঐচ্ছিক, ব্যর্থ হলে পেজ ভাঙে না
    let rewardBadges;
    try { rewardBadges = await getRewardBadges(req.session.user.id); } catch (e) { console.error('rewards badges error:', e.message); }
    // উপরের কার্ডের VIP অগ্রগতি — ঐচ্ছিক
    let vip = null;
    try { vip = await getVipStatus(req.session.user.id); } catch (e) { console.error('rewards vip error:', e.message); }
    res.render('profile/rewards', { user: req.session.user, reward, badgesPreview, rewardBadges, vip });
  } catch (err) {
    console.error('rewards page error:', err.message);
    res.render('profile/rewards', { user: req.session.user, reward: null });
  }
});

// ==================== ক্লেইম-যোগ্য পুরস্কারের ব্যাজ (সদস্য সেন্টার ও প্রমোশন আইকন) ====================
// শুধু-পড়া: বিদ্যমান status ফাংশন দিয়ে গণনা; ১০ সেকেন্ড ক্যাশ; ইউজার/IP-ভিত্তিক rate-limit।
const rewardBadgesLimiter = rateLimit({
  windowMs: 60 * 1000,
  max: 30,
  standardHeaders: true,
  legacyHeaders: false,
  keyGenerator: (req) => (req.session && req.session.user ? String(req.session.user.id) : ipKeyGenerator(req.ip)),
  handler: (req, res) => res.status(429).json({ ok: false, message: req.t('profile_msg_30') })
});

router.get('/reward-badges', isAuth, rewardBadgesLimiter, async (req, res) => {
  try {
    const userId = req.session.user.id;
    const data = await getRewardBadgesCached(userId); // ১০ সেকেন্ড ক্যাশ
    res.set('Cache-Control', 'no-store');
    res.json({ ok: true, items: data.items, total: data.total });
  } catch (err) {
    console.error('reward-badges error:', err.message);
    res.status(500).json({ ok: false, message: req.t('common_retry_error_plain') });
  }
});

router.post('/rewards/claim', isAuth, claimLimiter, async (req, res) => {
  try {
    const result = await claimDailyReward(req.session.user.id, req.lang);
    req.flash(result.success ? 'success' : 'error', result.message);
  } catch (err) {
    console.error('claim error:', err.message);
    req.flash('error', req.t('profile_msg_31'));
  }
  res.redirect('/profile/rewards');
});

// ==================== লাল প্যাকট + সোনার ডিম (JSON API) ====================
router.get('/daily-rewards/status', isAuth, requireFeature('daily_rewards'), async (req, res) => {
  try {
    const status = await getRewardStatus(req.session.user.id);
    res.json({ ok: true, status });
  } catch (err) {
    console.error('daily-rewards status error:', err.message);
    res.json({ ok: false });
  }
});

router.post('/daily-rewards/red-packet/claim', isAuth, requireFeature('daily_rewards'), claimLimiter, async (req, res) => {
  try {
    const result = await claimRedPacket(req.session.user.id, req.lang);
    if (result.ok) {
      const r = await pool.query('SELECT coins FROM users WHERE id=$1', [req.session.user.id]);
      if (r.rows[0]) req.session.user.coins = r.rows[0].coins;
    }
    res.json(result);
  } catch (err) {
    console.error('red-packet claim error:', err.message);
    res.json({ ok: false, message: req.t('profile_msg_31') });
  }
});

router.post('/daily-rewards/golden-egg/claim', isAuth, requireFeature('daily_rewards'), claimLimiter, async (req, res) => {
  try {
    let idx = parseInt(req.body.pickedIndex, 10);
    if (isNaN(idx) || idx < 0 || idx > 7) idx = 0;
    const result = await claimGoldenEgg(req.session.user.id, idx, req.lang);
    if (result.ok) {
      const r = await pool.query('SELECT coins FROM users WHERE id=$1', [req.session.user.id]);
      if (r.rows[0]) req.session.user.coins = r.rows[0].coins;
    }
    res.json(result);
  } catch (err) {
    console.error('golden-egg claim error:', err.message);
    res.json({ ok: false, message: req.t('profile_msg_31') });
  }
});


// রিসেটের বাকি সেকেন্ড (Asia/Dhaka রাত ১২টা) — সার্ভারের ঘড়ি থেকে, শুধু SELECT; কাউন্টডাউন মোডালের জন্য
let _resetCache = { at: 0, sec: 0 };
router.get('/api/reward-reset', isAuth, claimLimiter, async (req, res) => {
  try {
    res.set('Cache-Control', 'no-store');
    const now = Date.now();
    if (now - _resetCache.at < 10000) {
      const left = Math.max(0, _resetCache.sec - Math.floor((now - _resetCache.at) / 1000));
      return res.json({ ok: true, secondsLeft: left });
    }
    const r = await pool.query(
      "SELECT EXTRACT(EPOCH FROM ((date_trunc('day', now() AT TIME ZONE 'Asia/Dhaka') + interval '1 day') - (now() AT TIME ZONE 'Asia/Dhaka')))::int AS sec"
    );
    const sec = Math.max(0, parseInt(r.rows[0].sec, 10) || 0);
    _resetCache = { at: now, sec };
    res.json({ ok: true, secondsLeft: sec });
  } catch (err) {
    console.error('reward-reset error:', err.message);
    res.json({ ok: false });
  }
});

// মোডালের শুধু-পড়া স্ট্যাটাস: হুইল (ঘরের অঙ্ক + আজ স্পিন সম্ভব কিনা) — কোনো লেখা/ক্লেইম নেই
router.get('/api/wheel-status', isAuth, requireFeature('lucky_wheel'), claimLimiter, async (req, res) => {
  try {
    res.set('Cache-Control', 'no-store');
    const st = await canSpin(req.session.user.id);
    res.json({ ok: true, segments: getSegments(), canSpin: !!st.canSpin, locked: !!st.locked, spunToday: st.prize != null });
  } catch (err) {
    console.error('wheel-status error:', err.message);
    res.json({ ok: false });
  }
});

// মোডালের শুধু-পড়া স্ট্যাটাস: দৈনিক টার্নওভার টিয়ার (বিদ্যমান getTodayReward) — ১০ সেকেন্ড ইউজার-ভিত্তিক ক্যাশ
const _dailyCache = new Map();
router.get('/api/daily-turnover', isAuth, requireFeature('daily_rewards'), claimLimiter, async (req, res) => {
  try {
    res.set('Cache-Control', 'no-store');
    const uid = req.session.user.id;
    const hit = _dailyCache.get(uid);
    if (!req.query.fresh && hit && Date.now() - hit.at < 10000) return res.json(hit.body);
    const r = await getTodayReward(uid);
    const depositOk = await hasApprovedDeposit(uid); // ক্লেইমের একই ডিপোজিট-শর্ত (শুধু-পড়া)
    const body = {
      ok: true,
      depositOk: !!depositOk,
      turnover: r.turnover,
      claimed: !!r.claimed,
      claimedAmount: r.claimedAmount || 0,
      currentTier: r.currentTier ? { min: Number(r.currentTier.min_turnover), bonus: Number(r.currentTier.bonus_amount) } : null,
      nextTier: r.nextTier ? { min: Number(r.nextTier.min_turnover), bonus: Number(r.nextTier.bonus_amount) } : null
    };
    if (_dailyCache.size > 5000) _dailyCache.clear();
    _dailyCache.set(uid, { at: Date.now(), body });
    res.json(body);
  } catch (err) {
    console.error('daily-turnover error:', err.message);
    res.json({ ok: false });
  }
});

// ==================== মোডালের শুধু-পড়া স্ট্যাটাস (ক্যাশব্যাক, সাপ্তাহিক/মাসিক, মিশন, ফ্রি বেট, কনটেস্ট) ====================
// বিদ্যমান status ফাংশনই ডাকা হয়; কোনো লেখা/ক্লেইম নেই। প্রতি ইউজারে ১০ সেকেন্ড ক্যাশ; ইউজার/IP-ভিত্তিক rate-limit।
const _modalCache = new Map();
async function modalCached(kind, uid, build, fresh) {
  const key = kind + ':' + uid;
  const hit = _modalCache.get(key);
  if (!fresh && hit && Date.now() - hit.at < 10000) return hit.body;
  const body = await build();
  if (_modalCache.size > 5000) _modalCache.clear();
  _modalCache.set(key, { at: Date.now(), body });
  return body;
}
// দিন/সপ্তাহ/মাস রিসেটের বাকি সেকেন্ড — সার্ভারের ঘড়ি, ব্যবসায়িক টাইমজোন (সোমবার সপ্তাহের শুরু, periodicReward-এর ISO সপ্তাহের মতো)
async function modalResets() {
  const r = await pool.query(
    `WITH n AS (SELECT now() AT TIME ZONE $1::text AS t)
     SELECT EXTRACT(EPOCH FROM (date_trunc('day', t) + interval '1 day' - t))::int AS day_left,
            EXTRACT(EPOCH FROM (date_trunc('week', t) + interval '1 week' - t))::int AS week_left,
            EXTRACT(EPOCH FROM (date_trunc('month', t) + interval '1 month' - t))::int AS month_left
       FROM n`,
    [businessTime.sqlTimezone()]
  );
  const x = r.rows[0] || {};
  return { day: Math.max(0, x.day_left || 0), week: Math.max(0, x.week_left || 0), month: Math.max(0, x.month_left || 0) };
}
function modalRoute(path, feature, build) {
  const mw = [isAuth];
  if (feature) mw.push(requireFeature(feature));
  mw.push(rewardBadgesLimiter);
  router.get(path, ...mw, async (req, res) => {
    try {
      res.set('Cache-Control', 'no-store');
      const uid = req.session.user.id;
      const body = await modalCached(path, uid, () => build(uid), !!req.query.fresh); // ?fresh=1: ক্লেইমের পর নতুন অবস্থা
      res.json(body);
    } catch (err) {
      console.error('modal status error ' + path + ':', err.message);
      res.json({ ok: false });
    }
  });
}

modalRoute('/api/modal/cashback', 'cashback', async (uid) => {
  const [st, rs] = await Promise.all([getCashbackStatus(uid), modalResets()]);
  const categories = Object.keys(st.byCategory || {}).map((k) => {
    const c = st.byCategory[k];
    return { key: k, label: c.label, amount: Number(c.amount) || 0, available: !!c.available, claimed: !!c.claimed, netLoss: Number(c.netLoss) || 0 };
  });
  return { ok: true, secondsLeft: rs.day, categories };
});

modalRoute('/api/modal/periodic', null, async (uid) => {
  const [wk, mo, rs, dep] = await Promise.all([getWeeklyStatus(uid), getMonthlyStatus(uid), modalResets(), hasApprovedDeposit(uid)]);
  const tiers = (mo.tiers || []).map((t) => ({ min: Number(t.min), bonus: Number(t.bonus) }));
  const next = tiers.find((t) => t.min > Number(mo.turnover)) || null;
  return {
    ok: true,
    depositOk: !!dep,
    weekly: { amount: Number(wk.amount) || 0, netLoss: Number(wk.netLoss) || 0, available: !!wk.available, claimed: !!wk.claimed, secondsLeft: rs.week },
    monthly: { turnover: Number(mo.turnover) || 0, bonus: Number(mo.bonus) || 0, available: !!mo.available, claimed: !!mo.claimed, nextTier: next, secondsLeft: rs.month }
  };
});

modalRoute('/api/modal/missions', 'missions', async (uid) => {
  const [m, rs, dep] = await Promise.all([getMissions(uid), modalResets(), hasApprovedDeposit(uid)]);
  const pick = (a) => (a || []).map((x) => ({ id: x.id, title: x.title, reward: Number(x.reward) || 0, period: x.period, target: Number(x.target) || 0, progress: Number(x.progress) || 0, done: !!x.done, claimed: !!x.claimed }));
  return { ok: true, depositOk: !!dep, secondsLeft: rs.day, daily: pick(m.daily), weekly: pick(m.weekly), special: pick(m.special) };
});

modalRoute('/api/modal/freebet', 'free_bet', async (uid) => {
  const rows = await getAllFreeBets(uid);
  const active = rows.filter((f) => f.status === 'active').map((f) => ({ id: f.id, amount: Number(f.amount) || 0 }));
  return { ok: true, active, usedCount: rows.length - active.length };
});

modalRoute('/api/modal/contest', null, async (uid) => {
  const [c, rs] = await Promise.all([getLeaderboard(uid), modalResets()]);
  const top = c.leaders.slice(0, 5).map((l) => ({ rank: l.rank, username: l.username, referrals: l.referrals, isMe: !!l.isMe, prize: l.prize }));
  const mine = c.leaders.find((l) => l.isMe);
  return {
    ok: true, monthName: c.monthName, secondsLeft: rs.month, top,
    me: mine ? { rank: mine.rank, referrals: mine.referrals } : { rank: null, referrals: c.myRank ? c.myRank.referrals : 0 }
  };
});

// ==================== ক্যাশবক ====================
router.get('/cashback', isAuth, requireFeature('cashback'), async (req, res) => {
  try {
    const cashback = await getCashbackStatus(req.session.user.id);
    res.render('profile/cashback', { user: req.session.user, cashback });
  } catch (err) {
    console.error('cashback page error:', err.message);
    res.render('profile/cashback', { user: req.session.user, cashback: null });
  }
});

router.post('/cashback/claim', isAuth, requireFeature('cashback'), claimLimiter, async (req, res) => {
  try {
    const result = await claimCashback(req.session.user.id, req.body.category);
    req.flash(result.success ? 'success' : 'error', result.message);
  } catch (err) {
    console.error('cashback claim error:', err.message);
    req.flash('error', req.t('profile_msg_31'));
  }
  res.redirect('/profile/cashback');
});

// ==================== VIP ====================
router.get('/vip', isAuth, requireFeature('vip'), async (req, res) => {
  try {
    const vip = await getVipStatus(req.session.user.id);
    const cards = await listScratchCards(req.session.user.id).catch(() => []);
    res.render('profile/vip', { user: req.session.user, vip, cards });
  } catch (err) {
    console.error('vip page error:', err.message);
    res.render('profile/vip', { user: req.session.user, vip: null });
  }
});

// VIP প্রোগ্রেস — লাইভ AJAX আপডেটের জন্য (০ থেকে ১০০০ স্কেল)
router.get('/api/vip-progress', isAuth, requireFeature('vip'), async (req, res) => {
  try {
    const vip = await getVipStatus(req.session.user.id);
    res.json({
      success: true,
      progress: vip.progress,           // 0 - 1000
      totalTurnover: vip.totalTurnover,
      toNext: vip.toNext,
      level: vip.level,
      currentName: vip.current ? vip.current.name : null,
      nextName: vip.next ? vip.next.name : null,
      isMax: !vip.next
    });
  } catch (err) {
    console.error('vip progress api error:', err.message);
    res.status(500).json({ success: false, error: req.t('profile_msg_03') });
  }
});

// ==================== রেফারেল ====================
router.get('/referral', isAuth, requireFeature('referral'), async (req, res) => {
  try {
    const stats = await getReferralStats(req.session.user.id);
    const funnel = await getReferralFunnel(req.session.user.id);
    const baseUrl = getBaseUrl(req);
    // লগইন-সেশনে referral_code না-ও থাকতে পারে — নিজের কোড সবসময় DB থেকে (শুধু নিজের id দিয়ে)
    const codeRow = await pool.query('SELECT referral_code FROM users WHERE id = $1', [req.session.user.id]);
    const myCode = (codeRow.rows[0] && codeRow.rows[0].referral_code) || null;
    const share = buildShareLinks(baseUrl, myCode, req.t('ref_share_text'));
    res.render('profile/referral', {
      user: { ...req.session.user, referral_code: myCode },
      referralCount: stats.totalReferrals,
      stats,
      funnel,
      baseUrl,
      share
    });
  } catch (err) {
    console.error('referral page error:', err.message);
    const baseUrl = getBaseUrl(req);
    res.render('profile/referral', {
      user: req.session.user,
      referralCount: 0,
      stats: { totalReferrals: 0, successfulReferrals: 0, pendingReferrals: 0, totalEarnings: 0, nextBonus: null, nextStep: null, program: null, history: [], team: [] },
      funnel: { clicks: 0, signups: 0, deposits: 0 },
      baseUrl,
      share: null
    });
  }
});

router.get('/transactions', isAuth, async (req, res) => {
  try {
    const result = await pool.query(
      'SELECT id, amount, type, description, created_at FROM coin_transactions WHERE user_id = $1 ORDER BY created_at DESC LIMIT 50',
      [req.session.user.id]
    );
    res.render('profile/transactions', { user: req.session.user, transactions: result.rows });
  } catch (err) {
    console.error('transactions load error:', err.message);
    res.render('profile/transactions', { user: req.session.user, transactions: [], loadError: true });
  }
});

router.get('/account-record', isAuth, async (req, res) => {
  try {
    const result = await pool.query(
      'SELECT id, amount, type, description, created_at FROM coin_transactions WHERE user_id = $1 ORDER BY created_at DESC LIMIT 100',
      [req.session.user.id]
    );
    res.render('profile/transactions', { user: req.session.user, transactions: result.rows });
  } catch (err) {
    console.error('profile transactions load error:', err.message);
    res.render('profile/transactions', { user: req.session.user, transactions: [], loadError: true });
  }
});

// উইথড্র পাতা থেকে এলে কাজ শেষে সেখানেই ফেরে। ঠিকানা কখনো রিকোয়েস্ট থেকে নেওয়া হয় না, শুধু এই একটা মান চেনা হয়।
const fromWithdraw = (value) => value === 'withdraw';

router.get('/cards', isAuth, async (req, res) => {
  const returnToWithdraw = fromWithdraw(req.query.from);
  // cards.ejs টেমপ্লেট `cards` (ই-ওয়ালেট) আর `cryptoCards` দুটো আলাদা
  // ভ্যারিয়েবল আশা করে। আগে এখানে শুধু `cards` পাঠানো হতো —
  // `cryptoCards` কখনোই পাস হতো না, তাই টেমপ্লেটের
  // `cryptoCards.length` লাইনে EJS ReferenceError ছুঁড়ত এবং প্রতিবার
  // এই পেজে গেলেই (বা নতুন নাম্বার অ্যাড করতে গেলে) generic ৫০০ এরর
  // পেজ দেখাত। wallet_kind কলাম না থাকলেও (মাইগ্রেশন না চলে থাকলে)
  // crash না করতে ক্যাচ করা হয়েছে, payment.js-এর /withdraw-এর মতো।
  try {
    const result = await pool.query(
      'SELECT id, bank_name, account_number, wallet_kind FROM bank_cards WHERE user_id = $1 ORDER BY created_at DESC',
      [req.session.user.id]
    );
    let ewalletCards = result.rows;
    let cryptoCards = [];
    try {
      ewalletCards = result.rows.filter(c => c.wallet_kind !== 'crypto');
      cryptoCards = result.rows.filter(c => c.wallet_kind === 'crypto');
    } catch (e) { /* wallet_kind column may not exist yet if migration hasn't run */ }
    res.render('profile/cards', { user: req.session.user, cards: ewalletCards, cryptoCards, returnToWithdraw });
  } catch (err) {
    console.error('cards GET error:', err.message);
    res.render('profile/cards', { user: req.session.user, cards: [], cryptoCards: [], loadError: true, returnToWithdraw });
  }
});

router.post('/cards/add', isAuth, withdrawPolicy.blockDuringHold('/profile/cards'), async (req, res) => {
  const back = fromWithdraw(req.body.from) ? '/profile/cards?from=withdraw' : '/profile/cards';
  let done = false;
  try {
    const { bank_name } = req.body;
    const walletKind = parseWalletKind(req.body.wallet_kind);
    if (!walletKind) {
      req.flash('error', req.t('profile_msg_wallet_kind_invalid'));
      return res.redirect(back);
    }
    // wallet_kind ও bank_name মিলতে হবে (crypto ↔ USDT/Bitcoin…, ewallet ↔ ক্রিপ্টো-নাম নয়); নইলে সংরক্ষণ নয়
    if (!walletKindMatchesName(walletKind, bank_name)) {
      req.flash('error', req.t('profile_msg_wallet_name_mismatch'));
      return res.redirect(back);
    }
    // নাম আর নেওয়া হয় না — টাকা তোলার নিরাপত্তা উত্তোলন পাসওয়ার্ড দিয়ে
    const problem = await saveBankCard(req, walletKind);
    done = !problem;
    req.flash(problem ? 'error' : 'success', problem || req.t('profile_msg_32'));
  } catch (err) {
    req.flash('error', req.t('profile_msg_09'));
  }
  res.redirect(done && fromWithdraw(req.body.from) ? '/payment/withdraw' : back);
});

router.post('/cards/delete/:id', isAuth, withdrawPolicy.blockDuringHold('/profile/cards'), async (req, res) => {
  try {
    const { id } = req.params;
    await pool.query(
      'DELETE FROM bank_cards WHERE id = $1 AND user_id = $2',
      [id, req.session.user.id]
    );
    req.flash('success', req.t('profile_msg_10'));
  } catch (err) {
    req.flash('error', req.t('profile_msg_11'));
  }
  redirectBack(req, res, '/profile/cards');
});

router.get('/app-download', isAuth, async (req, res) => {
  res.render('profile/app-download', { user: req.session.user, release: await require('./siteApp').safeCurrent() });
});

router.get('/feedback', isAuth, (req, res) => {
  res.render('profile/feedback', { user: req.session.user });
});

router.post('/feedback', isAuth, async (req, res) => {
  try {
    const message = typeof req.body.message === 'string' ? req.body.message.trim().slice(0, 1000) : '';
    if (!message) throw new Error('empty feedback');
    await pool.query(
      'INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, 0, $2, $3)',
      [req.session.user.id, 'feedback', message]
    );
    req.flash('success', req.t('profile_msg_33'));
  } catch (err) {
    req.flash('error', req.t('profile_msg_34'));
  }
  res.redirect('/profile/feedback');
});

router.get('/chat', isAuth, (req, res) => {
  res.render('profile/chat', {
    user: req.session.user,
    supportCategories: require('../services/supportReports').MENU_CATEGORIES
  });
});

// ==================== লয়্যালটি পয়েন্ট ====================
router.get('/loyalty', isAuth, async (req, res) => {
  try {
    const loyalty = await getLoyalty(req.session.user.id);
    const vip = await getVipStatus(req.session.user.id);
    res.render('profile/loyalty', { user: req.session.user, loyalty, vip });
  } catch (err) {
    console.error('loyalty page error:', err.message);
    res.render('profile/loyalty', { user: req.session.user, loyalty: null, vip: null });
  }
});

router.post('/loyalty/redeem', isAuth, claimLimiter, async (req, res) => {
  try {
    const result = await redeemPoints(req.session.user.id, req.body.points);
    req.flash(result.success ? 'success' : 'error', result.message);
  } catch (err) {
    console.error('loyalty redeem error:', err.message);
    req.flash('error', req.t('profile_msg_31'));
  }
  res.redirect('/profile/loyalty');
});

// ==================== উইন স্ট্রিক ====================
router.get('/streak', isAuth, async (req, res) => {
  try {
    const streak = await getStreak(req.session.user.id);
    res.render('profile/streak', { user: req.session.user, streak });
  } catch (err) {
    console.error('streak page error:', err.message);
    res.render('profile/streak', { user: req.session.user, streak: null });
  }
});

// ==================== ব্যাজ ও অরন ====================
router.get('/badges', isAuth, async (req, res) => {
  try {
    const badges = await getBadges(req.session.user.id);
    res.render('profile/badges', { user: req.session.user, badges });
  } catch (err) {
    console.error('badges page error:', err.message);
    res.render('profile/badges', { user: req.session.user, badges: [] });
  }
});

// ব্যাজ ও টানা-জয় বোনাস: নিজে থেকে যোগ হয় না, ইউজার এখানে চাপলে
router.post('/badges/:code/claim', isAuth, claimLimiter, async (req, res) => {
  const r = await claimBadgeReward(req.session.user.id, String(req.params.code || '').slice(0, 40));
  req.flash(r.success ? 'success' : 'error',
    r.success ? req.t('rwd_claim_ok').replace('{amount}', r.amount) : req.t(r.reason === 'deposit_required' ? 'reward_deposit_required' : 'rwd_claim_fail'));
  res.redirect('/profile/badges');
});

router.post('/streak/claim/:id', isAuth, claimLimiter, async (req, res) => {
  const r = await claimStreakBonus(req.session.user.id, req.params.id);
  req.flash(r.success ? 'success' : 'error',
    r.success ? req.t('rwd_claim_ok').replace('{amount}', r.amount) : req.t('rwd_claim_fail'));
  res.redirect('/profile/streak');
});

// ==================== ফ্রি বেট ====================
router.get('/freebet', isAuth, requireFeature('free_bet'), async (req, res) => {
  try {
    const freebets = await getAllFreeBets(req.session.user.id);
    res.render('profile/freebet', { user: req.session.user, freebets });
  } catch (err) {
    console.error('freebet page error:', err.message);
    res.render('profile/freebet', { user: req.session.user, freebets: [] });
  }
});

router.post('/freebet/claim/:id', isAuth, requireFeature('free_bet'), claimLimiter, async (req, res) => {
  try {
    const result = await claimFreeBet(req.session.user.id, parseInt(req.params.id));
    req.flash(result.success ? 'success' : 'error', result.message);
  } catch (err) {
    console.error('freebet claim error:', err.message);
    req.flash('error', req.t('profile_msg_31'));
  }
  res.redirect('/profile/freebet');
});

// ==================== সাপ্তাহিক ও মাসিক রিওয়ার্ড ====================
router.get('/periodic', isAuth, async (req, res) => {
  try {
    const weekly = await getWeeklyStatus(req.session.user.id);
    const monthly = await getMonthlyStatus(req.session.user.id);
    res.render('profile/periodic', { user: req.session.user, weekly, monthly });
  } catch (err) {
    console.error('periodic page error:', err.message);
    res.render('profile/periodic', { user: req.session.user, weekly: null, monthly: null });
  }
});

router.post('/periodic/weekly', isAuth, async (req, res) => {
  try {
    const result = await claimWeekly(req.session.user.id);
    req.flash(result.success ? 'success' : 'error', result.message);
  } catch (err) {
    console.error('weekly claim error:', err.message);
    req.flash('error', req.t('profile_msg_31'));
  }
  res.redirect('/profile/periodic');
});

router.post('/periodic/monthly', isAuth, async (req, res) => {
  try {
    const result = await claimMonthly(req.session.user.id);
    req.flash(result.success ? 'success' : 'error', result.message);
  } catch (err) {
    console.error('monthly claim error:', err.message);
    req.flash('error', req.t('profile_msg_31'));
  }
  res.redirect('/profile/periodic');
});

// ==================== সোশ্যাল শেয়ার ====================
router.get('/share', isAuth, async (req, res) => {
  try {
    const share = await getShareStatus(req.session.user.id);
    const baseUrl = getBaseUrl(req);
    res.render('profile/share', { user: req.session.user, share, baseUrl });
  } catch (err) {
    console.error('share page error:', err.message);
    const baseUrl = getBaseUrl(req);
    res.render('profile/share', { user: req.session.user, share: null, baseUrl });
  }
});

router.post('/share/claim', isAuth, claimLimiter, async (req, res) => {
  try {
    const result = await claimShare(req.session.user.id, req.lang);
    req.flash(result.success ? 'success' : 'error', result.message);
  } catch (err) {
    console.error('share claim error:', err.message);
    req.flash('error', req.t('profile_msg_31'));
  }
  res.redirect('/profile/share');
});

// ==================== রেফারেল কনটেস্ট ====================
router.get('/contest', isAuth, async (req, res) => {
  try {
    const contest = await getLeaderboard(req.session.user.id);
    const pastContests = await getPastContests(req.session.user.id);
    res.render('profile/contest', { user: req.session.user, contest, pastContests });
  } catch (err) {
    console.error('contest page error:', err.message);
    res.render('profile/contest', { user: req.session.user, contest: null, pastContests: [] });
  }
});

// ==================== পুনরুদ্ধার: ফ্রন্টএন্ড যে রুটগুলো এখনো কল করে (আগে 404 দিত) ====================

const ALLOWED_AVATARS = [
  'https://i.pravatar.cc/300?img=12',
  'https://i.pravatar.cc/300?img=33',
  'https://i.pravatar.cc/300?img=5',
  'https://i.pravatar.cc/300?img=47',
  'https://i.pravatar.cc/300?img=8',
  'https://i.pravatar.cc/300?img=25',
  'https://i.pravatar.cc/300?img=15',
  'https://i.pravatar.cc/300?img=44',
  'https://i.pravatar.cc/300?img=68',
  'https://i.pravatar.cc/300?img=32',
  'https://i.pravatar.cc/300?img=60',
  'https://i.pravatar.cc/300?img=51',
  'https://i.pravatar.cc/300?img=20',
  'https://i.pravatar.cc/300?img=49',
  'https://i.pravatar.cc/300?img=65',
  'https://i.pravatar.cc/300?img=57'
];

router.post('/update-avatar', isAuth, async (req, res) => {
  try {
    const { avatar } = req.body || {};
    if (!avatar || !ALLOWED_AVATARS.includes(avatar)) {
      return res.status(400).json({ success: false, error: req.t('profile_avatar_invalid') });
    }
    await pool.query('UPDATE users SET avatar=$1 WHERE id=$2', [avatar, req.session.user.id]);
    req.session.user.avatar = avatar;
    res.json({ success: true, avatar });
  } catch (err) {
    console.error('profile/update-avatar error:', err.message);
    res.status(500).json({ success: false, error: req.t('profile_avatar_update_failed') });
  }
});

router.post('/devices/:id/logout', isAuth, async (req, res) => {
  try {
    await revokeDeviceSession(req.session.user.id, parseInt(req.params.id, 10), req.session.user.username);
    req.flash('success', req.t('profile_device_logged_out'));
  } catch (err) {
    console.error('device logout error:', err.message);
    req.flash('error', req.t('profile_device_logout_failed'));
  }
  res.redirect('/profile/security/devices');
});

router.post('/devices/logout-all-others', isAuth, async (req, res) => {
  try {
    const count = await revokeAllOtherSessions(req.session.user.id, req.sessionID, req.session.user.username);
    req.flash('success', count > 0 ? req.t('profile_devices_logged_out_count').replace('{value}', count) : req.t('profile_no_other_devices'));
  } catch (err) {
    console.error('logout-all-others error:', err.message);
    req.flash('error', req.t('common_retry_error'));
  }
  res.redirect('/profile/security/devices');
});

router.get('/login-history', isAuth, async (req, res) => {
  const page = Math.max(1, parseInt(req.query.page, 10) || 1);
  const limit = 20;
  try {
    const logins = await listLoginHistory(req.session.user.id, limit + 1, (page - 1) * limit);
    const hasMore = logins.length > limit;
    res.render('profile/login-history', {
      user: req.session.user,
      logins: logins.slice(0, limit),
      page,
      hasMore
    });
  } catch (err) {
    console.error('login-history load error:', err.message);
    res.render('profile/login-history', { user: req.session.user, logins: [], page, hasMore: false, loadError: true });
  }
});

router.get('/wheel/result', isAuth, async (req, res) => {
  try {
    const result = await getTodayResult(req.session.user.id, req.lang || 'bn');
    if (!result) return res.json({ success: false, message: req.t('profile_no_spin_today') });
    res.json({ success: true, prize: result.prize, message: result.message });
  } catch (err) {
    console.error('wheel result error:', err.message);
    res.json({ success: false, message: req.t('common_server_error') });
  }
});

router.get('/support', isAuth, (req, res) => {
  res.render('profile/support', { user: req.session.user });
});

router.post('/withdraw-pin/create', isAuth, accountSecurityLimiter, withdrawPolicy.blockDuringHold('/profile/security/security'), async (req, res) => {
  try {
    const userId = req.session.user.id;
    const status = await getPinStatus(userId);
    if (status.configured) {
      req.flash('error', req.t('pin_already_set'));
      return res.redirect('/profile/security/security');
    }

    const { pin, confirmPin } = req.body;
    if (!pin || !confirmPin || pin !== confirmPin) {
      req.flash('error', req.t('pin_mismatch'));
      return res.redirect('/profile/security/security');
    }
    if (isWeakPin(pin)) {
      req.flash('error', req.t('pin_too_weak_detail'));
      return res.redirect('/profile/security/security');
    }
    if (await pinMatchesPassword(userId, pin)) {
      req.flash('error', req.t('pin_same_as_password'));
      return res.redirect('/profile/security/security');
    }

    if (!(await createPin(userId, pin, req.ip))) {
      req.flash('error', req.t('pin_needs_support'));
      return res.redirect('/profile/security/security');
    }
    await logAdminAction(userId, req.session.user.username, 'WITHDRAW_PIN_CREATED', `User #${userId} created their Withdraw PIN`, req.ip);
    req.flash('success', req.t('pin_created'));
    res.redirect('/profile/security/security');
  } catch (err) {
    console.error('withdraw-pin create error:', err.message);
    req.flash('error', req.t('pin_create_failed'));
    res.redirect('/profile/security/security');
  }
});

// ==================== Withdraw PIN পরিবর্তন (বর্তমান PIN জানা থাকলে) ====================
router.post('/withdraw-pin/change', isAuth, accountSecurityLimiter, withdrawPolicy.blockDuringHold('/profile/security/security'), async (req, res) => {
  try {
    const userId = req.session.user.id;
    const { currentPin, newPin, confirmNewPin } = req.body;

    const status = await getPinStatus(userId);
    if (!status.configured) {
      req.flash('error', req.t('pin_not_created_yet'));
      return res.redirect('/profile/security/security');
    }
    if (status.locked) {
      req.flash('error', req.t('pin_locked_minutes').replace('{value}', Math.ceil(status.remainingMs / 60000)));
      return res.redirect('/profile/security/security');
    }
    if (!newPin || !confirmNewPin || newPin !== confirmNewPin) {
      req.flash('error', req.t('pin_new_mismatch'));
      return res.redirect('/profile/security/security');
    }
    if (isWeakPin(newPin)) {
      req.flash('error', req.t('pin_too_weak'));
      return res.redirect('/profile/security/security');
    }
    if (await pinMatchesPassword(userId, newPin)) {
      req.flash('error', req.t('pin_same_as_password'));
      return res.redirect('/profile/security/security');
    }

    const check = await verifyPin(userId, currentPin, req.ip);
    if (!check.success) {
      if (check.locked) {
        req.flash('error', req.t('pin_locked_15m'));
      } else {
        req.flash('error', req.t('pin_current_wrong'));
      }
      return res.redirect('/profile/security/security');
    }

    if (!(await updatePin(userId, newPin, req.ip, 'changed'))) {
      req.flash('error', req.t('pin_change_failed'));
      return res.redirect('/profile/security/security');
    }
    await logAdminAction(userId, req.session.user.username, 'WITHDRAW_PIN_CHANGED', `User #${userId} changed their Withdraw PIN`, req.ip);
    req.flash('success', req.t('pin_changed'));
    res.redirect('/profile/security/security');
  } catch (err) {
    console.error('withdraw-pin change error:', err.message);
    req.flash('error', req.t('pin_change_failed'));
    res.redirect('/profile/security/security');
  }
});

// ==================== Withdraw PIN রিসেট (PIN ভুলে গেলে — অ্যাকাউন্ট পাসওয়ার্ড দিয়ে যাচাই) ====================
router.post('/withdraw-pin/reset', isAuth, accountSecurityLimiter, withdrawPolicy.blockDuringHold('/profile/security/security'), async (req, res) => {
  try {
    const userId = req.session.user.id;
    const { accountPassword, newPin, confirmNewPin } = req.body;

    if (!newPin || !confirmNewPin || newPin !== confirmNewPin) {
      req.flash('error', req.t('pin_new_mismatch'));
      return res.redirect('/profile/security/security');
    }
    if (isWeakPin(newPin)) {
      req.flash('error', req.t('pin_too_weak'));
      return res.redirect('/profile/security/security');
    }
    if (await pinMatchesPassword(userId, newPin)) {
      req.flash('error', req.t('pin_same_as_password'));
      return res.redirect('/profile/security/security');
    }

    const u = await pool.query('SELECT password FROM users WHERE id=$1', [userId]);
    if (!u.rows[0] || !(await passwordHash.verify(accountPassword || '', u.rows[0].password))) {
      req.flash('error', req.t('profile_account_password_wrong'));
      return res.redirect('/profile/security/security');
    }

    if (!(await resetPinWithPassword(userId, newPin, u.rows[0].password, req.ip))) {
      req.flash('error', req.t('pin_needs_support'));
      return res.redirect('/profile/security/security');
    }
    await logAdminAction(userId, req.session.user.username, 'WITHDRAW_PIN_RESET', `User #${userId} reset their Withdraw PIN`, req.ip);
    await notifySecurity(userId, 'pin_reset');
    req.flash('success', req.t('pin_reset_done'));
    res.redirect('/profile/security/security');
  } catch (err) {
    console.error('withdraw-pin reset error:', err.message);
    req.flash('error', req.t('pin_reset_failed'));
    res.redirect('/profile/security/security');
  }
});

// ==================== প্রোফাইল পপআপের ফ্র্যাগমেন্ট (শুধু-পড়া) ====================
// আগের আলাদা-পেজ ফিচারগুলো এখন পপআপে (public/js/profile-modal.js) খোলে। ডেটা আসে হুবহু পুরনো
// পেজের সার্ভিস ফাংশন থেকে; কোনো লেখা/ক্লেইম/টাকার লজিক এখানে নেই। রেন্ডার EJS-এ (অটো-এস্কেপ)।
// পুরনো পেজ ও রুট অপরিবর্তিত — JS বন্ধ থাকলে/ফেল করলে href দিয়ে সেগুলোই খোলে।
const profileModalLimiter = rateLimit({
  windowMs: 60 * 1000,
  max: 120,
  standardHeaders: true,
  legacyHeaders: false,
  keyGenerator: (req) => (req.session && req.session.user ? String(req.session.user.id) : ipKeyGenerator(req.ip)),
  handler: (req, res) => res.status(429).json({ ok: false, message: req.t('profile_msg_30') })
});
const PM_FRAGMENTS = {
  streak: { load: async (req) => ({ streak: await getStreak(req.session.user.id) }) },
  badges: { load: async (req) => ({ badges: await getBadges(req.session.user.id) }) },
  vip: { feature: 'vip', load: async (req) => ({ vip: await getVipStatus(req.session.user.id), cards: await listScratchCards(req.session.user.id).catch(() => []) }) },
  'login-history': {
    load: async (req) => {
      const page = Math.max(1, parseInt(req.query.page, 10) || 1);
      const limit = 20;
      const logins = await listLoginHistory(req.session.user.id, limit + 1, (page - 1) * limit);
      return { logins: logins.slice(0, limit), page, hasMore: logins.length > limit };
    }
  },
  referral: {
    feature: 'referral',
    load: async (req) => {
      const uid = req.session.user.id;
      const stats = await getReferralStats(uid);
      const funnel = await getReferralFunnel(uid);
      const baseUrl = getBaseUrl(req);
      const codeRow = await pool.query('SELECT referral_code FROM users WHERE id = $1', [uid]);
      const myCode = (codeRow.rows[0] && codeRow.rows[0].referral_code) || null;
      const share = buildShareLinks(baseUrl, myCode, req.t('ref_share_text'));
      return { stats, funnel, share };
    }
  },
  feedback: { load: async () => ({}) },
  share: {
    load: async (req) => {
      let share = null;
      try { share = await getShareStatus(req.session.user.id); } catch (err) { console.error('share modal status error:', err.message); }
      return { share, baseUrl: getBaseUrl(req) };
    }
  },
  responsible: {
    load: async (req) => {
      try {
        const u = await pool.query('SELECT daily_deposit_limit, self_exclude_until FROM users WHERE id = $1', [req.session.user.id]);
        return { rg: u.rows[0] || {} };
      } catch (err) { console.error('responsible modal error:', err.message); return { rg: {}, loadError: true }; }
    }
  },
  loyalty: {
    load: async (req) => {
      try { return { loyalty: await getLoyalty(req.session.user.id), vip: await getVipStatus(req.session.user.id) }; }
      catch (err) { console.error('loyalty modal error:', err.message); return { loyalty: null, vip: null }; }
    }
  },
  cards: {
    load: async (req) => {
      // /profile/cards পেজের হুবহু একই কোয়েরি; wallet_kind কলাম না থাকলেও crash নয়
      try {
        const result = await pool.query('SELECT id, bank_name, account_number, wallet_kind FROM bank_cards WHERE user_id = $1 ORDER BY created_at DESC', [req.session.user.id]);
        return { cards: result.rows.filter((c) => c.wallet_kind !== 'crypto'), cryptoCards: result.rows.filter((c) => c.wallet_kind === 'crypto') };
      } catch (err) { console.error('cards modal error:', err.message); return { cards: [], cryptoCards: [], loadError: true }; }
    }
  },
  'app-download': { load: async () => ({ release: await require('./siteApp').safeCurrent() }) },
  support: { load: async () => ({}) },
  'claim-center': { load: async () => ({}) },
  'security-personal': { load: async () => ({}) },
  'security-card-add': { load: async () => ({}) },
  'security-password': { load: async () => ({}) },
  'security-devices': { load: async () => ({}) },
  'security-pin-create': { load: async () => ({}) },
  'security-pin-change': { load: async () => ({}) },
  'security-pin-reset': { load: async () => ({}) },
  // নিচের তিনটে শুধু-পড়া সারাংশ: হুবহু ওই পেজগুলোর কোয়েরি, তবে ফিল্টার ছাড়া
  // আর ছোট LIMIT-এ (মডালে কয়েকটা সাম্প্রতিক সারি)। কোনো লেখা/ক্লেইম/হিসাব নেই —
  // "সব দেখুন" লিংক আগের পেজেই নিয়ে যায়, যেখানে ফিল্টার ও পূর্ণ তালিকা আছে।
  transactions: {
    load: async (req) => {
      try {
        const r = await pool.query(
          'SELECT id, amount, type, description, created_at FROM coin_transactions WHERE user_id = $1 ORDER BY created_at DESC LIMIT 15',
          [req.session.user.id]
        );
        return { transactions: r.rows };
      } catch (err) { console.error('transactions modal error:', err.message); return { transactions: [], loadError: true }; }
    }
  },
  history: {
    load: async (req) => {
      try {
        const r = await pool.query(
          `SELECT b.id, b.match_id, b.market_type, b.runner, b.odd, b.stake, b.status, b.created_at, b.side, b.liability, b.bet_type, b.potential_payout, m.title, m.team_a, m.team_b
             FROM bets b LEFT JOIN matches m ON b.match_id = m.id
            WHERE b.user_id = $1
            ORDER BY b.created_at DESC LIMIT 15`,
          [req.session.user.id]
        );
        return { bets: r.rows };
      } catch (err) { console.error('history modal error:', err.message); return { bets: [], loadError: true }; }
    }
  },
  stats: {
    load: async (req) => {
      try {
        // /profile/stats-এর একই হিসাব (services/betStats.js), শুধু তারিখ-ফিল্টার ছাড়া (সর্বকালীন)
        return { stats: await require('../services/betStats').getBetStats(req.session.user.id) };
      } catch (err) { console.error('stats modal error:', err.message); return { stats: null, loadError: true }; }
    }
  }
};
router.get('/modal/:name', isAuth, profileModalLimiter, async (req, res, next) => {
  const def = Object.prototype.hasOwnProperty.call(PM_FRAGMENTS, req.params.name) ? PM_FRAGMENTS[req.params.name] : null;
  if (!def) return res.status(404).send('');
  const run = async () => {
    try {
      res.set('Cache-Control', 'no-store');
      const data = await def.load(req);
      res.render('profile/modals/' + req.params.name, { user: req.session.user, ...data });
    } catch (err) {
      console.error('profile modal error ' + req.params.name + ':', err.message);
      res.status(500).send('');
    }
  };
  if (def.feature) return requireFeature(def.feature)(req, res, (e) => (e ? next(e) : run()));
  return run();
});

module.exports = router;
