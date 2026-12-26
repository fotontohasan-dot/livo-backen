const express = require('express');
const { requireRecentAdmin2FA } = require('../middleware/requireRecentAdmin2FA');
const router = express.Router();
const { alertLargeWithdraw } = require('../services/moneyWatch');
const { pool } = require('../db');
const { as, runForUser } = require('../services/dbContext');
const { createBonus, createDepositTurnover, canWithdraw } = require('../services/turnover');
const { grantFirstDepositFreeBet } = require('../services/freebet');
const { afterDepositCommit: referralAfterDepositCommit } = require('../services/referralRewards');
const paymentMethods = require('../services/paymentMethods');
const trxIds = require('../services/transactionId');
const smsMatch = require('../services/smsDeposit/match');
const rbac = require('../services/rbac');
const { logEvent: logAuditEvent } = require('../services/auditLog');
const { publicMessage } = require('../utils/safeError');
const businessTime = require('../utils/businessTime');
const { requireFeature } = require('../middleware/featureGate');
const { requireIntParam } = require('../middleware/validate');
const { verifyPin, getPinStatus } = require('../services/withdrawPin');
const { notifyPaymentRequest, notifyPaymentMethodChange } = require('../services/telegramNotifications');
const withdrawalWindowSvc = require('../services/withdrawalWindow');
const withdrawPolicy = require('../services/withdrawPolicy');
const { payoutMethod } = require('../utils/walletKind');
const { requireWithdrawalWindow, attachWithdrawalWindow } = require('../middleware/withdrawalWindow');
const { requireAdmin2FA } = require('../middleware/requireAdmin2FA');

const { isAuth, isAdminForbidden, requireVerifiedEmail, requireApprovedKyc } = require('../middleware/auth');
const crypto = require('crypto');
const { rateLimit } = require('express-rate-limit');
const { getBaseUrl } = require('../utils/publicUrl');
const sslcommerz = require('../services/sslcommerz');
const paymentVerification = require('../services/paymentVerification');
const RateLimitStore = require('../services/rateLimitStore');
const { PAYMENT_ROW_COLS, PAYMENT_LIST_COLS } = require('../utils/listColumns');
const { pickFields } = require('../utils/pickFields');
const paymentRow = pickFields(['id', 'user_id', 'type', 'method', 'amount', 'transaction_id', 'account_number', 'status', 'created_at', 'fee_amount', 'username', 'avatar']);
const depositRules = require('../services/depositRules');
const { feePercent, feeOf } = require('../services/paymentFees');
const money = require('../utils/money');

// ডিপোজিট/উইথড্র/গেটওয়ে endpoint-গুলোর জন্য rate limit। bd8b1b2-এর rewrite-এ এটা
// হারিয়ে গিয়েছিল, ফলে পেমেন্ট রুটগুলো সম্পূর্ণ unthrottled ছিল।
const { userOrIpKey } = require('../middleware/rateLimitPolicy');
const paymentLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  max: 15, // অপরিবর্তিত (১৫/১৫মি); কী এখন ইউজার ID (লগইন থাকলে), নইলে IP
  keyGenerator: userOrIpKey,
  message: (req) => req.t('common_rate_limited'),
  standardHeaders: true,
  legacyHeaders: false,
  store: new RateLimitStore('rl:payment:')
});


const MAX_MONEY_AMOUNT = money.RULES.maxMoneyAmount;
function parseAmount(raw) {
  if (typeof raw !== 'number' && typeof raw !== 'string') return null;
  if (typeof raw === 'string' && !/^\d+(\.\d{1,2})?$/.test(raw.trim())) return null;
  const n = Number(raw);
  if (!Number.isFinite(n) || !Number.isInteger(n) || n <= 0 || n > MAX_MONEY_AMOUNT) return null;
  return n;
}

async function notifyAdmins(title, message) {
  try {
    const admins = await pool.query("SELECT id FROM users WHERE role = 'admin'");
    for (const a of admins.rows) {
      // সারিটা অ্যাডমিনের, অনুরোধটা ইউজারের; শুধু এই লেখাটা অ্যাডমিনের হয়ে চলে
      await runForUser(a.id, () => pool.query(
        `INSERT INTO notifications (user_id, title, message, type) VALUES ($1, $2, $3, 'info')`,
        [a.id, title, message]
      ));
    }
  } catch (e) {
    console.error('notifyAdmins error:', e.message);
  }
}

// ==================== ডিপোজিট বোনাসের হার ====================
// কততম ডিপোজিট ও কোন বার অনুযায়ী বোনাস শতাংশ ঠিক হয়।
//  ১ম ডিপোজিট: ১০০%
//  ২য় ডিপোজিট এবং তার পর সব সাধারণ দিনের ডিপোজিট: ৫০%
//  শুক্রবার (১ম ডিপোজিটের পর যেকোনো ডিপোজিট): ৮০% (রিলোড)
//  সর্বোচ্চ বোনাস ১৫০০০ টাকা
const bonusPercentFor = money.depositBonusPercent;

// এই ইউজারের approved ডিপোজিটের সংখ্যা — ডিপোজিট পেজের লেবেল ও আসল ক্রেডিট
// (creditApprovedDeposit) একই হিসাব ব্যবহার করে, যাতে দুটো কখনো আলাদা না হয়।
async function approvedDepositCount(db, userId, excludeRequestId = null) {
  const r = await db.query(
    // approved ছাড়াও: reversed ডিপোজিট, যেটায় ডিপোজিট বোনাস আগে দেওয়া হয়েছিল — "প্রথম" ১০০% বোনাস রিভার্সের পরেও দ্বিতীয়বার মেলে না।
    // (বোনাস ছাড়া reversed ডিপোজিট গোনা হয় না — ইউজার তখনও বোনাস পায়নি।)
    `SELECT COUNT(*) FROM payment_requests p WHERE p.user_id=$1 AND p.type='deposit' AND ($2::int IS NULL OR p.id <> $2)
        AND (p.status='approved'
          OR (p.status='reversed' AND EXISTS (
                SELECT 1 FROM coin_transactions c
                 WHERE c.user_id = p.user_id AND c.type = 'deposit_bonus' AND c.description = 'ডিপোজিট বোনাস (#' || p.id || ')')))`,
    [userId, excludeRequestId]
  );
  return parseInt(r.rows[0].count, 10) || 0;
}

const VALID_METHODS = ['bkash', 'nagad', 'rocket', 'upay', 'bank', 'crypto'];
// একসাথে যাচাই-অপেক্ষমাণ ডিপোজিটের সর্বোচ্চ সংখ্যা (স্প্যাম/ভুয়া রিকোয়েস্ট ঠেকাতে)

router.get('/deposit', isAuth, requireFeature('deposit'), async (req, res) => {
  // নম্বরের একমাত্র উৎস payment_methods (অ্যাডমিন-নিয়ন্ত্রিত, Agent/Personal টাইপসহ)।
  // আগে প্রতিটা মেথডের নম্বর আসত পুরনো payment_channels টেবিল থেকে, যেখানে অ্যাডমিন প্যানেলের
  // কোনো লেখা পৌঁছাত না — তাই নতুন নম্বর ইউজার পেজে আপডেট হতো না। ক্যোয়ারি ব্যর্থ হলে
  // পেজ ভাঙে না — শুধু একটা এরর ব্যানার দেখায় (নিচে loadError)।
  let accounts = [];
  let loadError = false;
  try {
    accounts = await paymentMethods.listActivePublic();
  } catch (e) {
    console.error('load payment_methods error:', e.message);
    loadError = true;
  }

  // এই ডিপোজিটে আসলে কত % বোনাস মিলবে — আগে লেবেলটা সবসময় "প্রথম জমায় ১০০%" স্ট্যাটিক লেখা ছিল
  let bonusPct = 100;
  try {
    const before = await approvedDepositCount(pool, req.session.user.id);
    bonusPct = bonusPercentFor(before, businessTime.businessWeekday() === 5);
  } catch (e) {
    console.error('deposit bonus pct error:', e.message);
  }

  res.set('Cache-Control', 'no-store');
  res.render('payment/deposit', {
    user: req.session.user,
    accounts,
    loadError,
    bonusPct,
    minDeposit: await depositRules.getMinDeposit(),
    feePct: await feePercent('deposit', pool)
  });
});

// ইউজার ডিপোজিট পেজ — active পেমেন্ট মেথড/নম্বরের JSON তালিকা (পাবলিক ফিল্ড মাত্র)।
// পেজটা এটা নিয়মিত পোল করে, তাই কখনো ক্যাশ করা যাবে না।
router.get('/deposit/methods', isAuth, async (req, res) => {
  try {
    const methods = await paymentMethods.listActivePublic();
    res.set('Cache-Control', 'no-store');
    res.json({ success: true, methods });
  } catch (err) {
    console.error('deposit/methods error:', err.message);
    res.status(500).json({ success: false, error: req.t('payment_methods_load_failed') });
  }
});

// সর্বনিম্ন ডিপোজিট (আগের মান অপরিবর্তিত) — নতুন রিকোয়েস্ট ও pending এডিট দুটোতেই

router.post('/deposit', isAuth, requireFeature('deposit'), paymentLimiter, async (req, res) => {
  const { method } = req.body;
  const wantBonus = req.body.want_bonus === 'yes';
  const amount = parseAmount(req.body.amount);
  const userId = req.session.user.id;
  let channelId = req.body.channel_id ? parseInt(req.body.channel_id, 10) : null;
  if (!Number.isInteger(channelId)) channelId = null;

  if (!VALID_METHODS.includes(method)) {
    req.flash('error', req.t('payment_invalid_method'));
    return res.redirect('/payment/deposit');
  }
  // TrxID: trim + ফরম্যাট যাচাই। `key` (বড়হাতের রূপ) দিয়ে ডুপ্লিকেট তুলনা হয়।
  const trx = trxIds.normalizeTransactionId(req.body.transaction_id);
  if (!method || amount === null || (!trx.ok && trx.reason === 'missing') || !String(req.body.account_number || '').trim()) {
    req.flash('error', req.t('payment_all_fields_required'));
    return res.redirect('/payment/deposit');
  }
  if (!trx.ok) {
    req.flash('error', req.t('payment_invalid_transaction_id'));
    return res.redirect('/payment/deposit');
  }
  const transaction_id = trx.value;
  const account_number = trxIds.normalizeAccountNumber(method, req.body.account_number);
  if (!account_number) {
    req.flash('error', req.t('payment_invalid_account_number'));
    return res.redirect('/payment/deposit');
  }

  if (channelId !== null) {
    try {
      const chk = await pool.query(
        `SELECT id FROM payment_channels WHERE id=$1 AND method=$2 AND active=true`,
        [channelId, method]
      );
      if (chk.rowCount === 0) channelId = null; // ignore mismatched/invalid channel silently
    } catch (e) {
      channelId = null;
    }
  }
  const amountIssue = await depositRules.amountProblem(amount);
  if (amountIssue) {
    req.flash('error', depositRules.problemText(req, amountIssue));
    return res.redirect('/payment/deposit');
  }

  // ==== Duplicate Transaction ID ব্লক (আগাম চেক) ====
  // একই TrxID যেকোনো মেথড/ডিপোজিটে একবারের বেশি ব্যবহার করা যাবে না — তুলনা case ও
  // whitespace-অসংবেদনশীল, আর মেথড-নিরপেক্ষ (services/transactionId.js)।
  //   ১. অন্য ইউজারের ব্যবহার করা TrxID — status যাই হোক, সবসময় ব্লক।
  //   ২. নিজের TrxID — rejected হলে আবার দেওয়া যাবে (টাইপো শোধরানোর বৈধ প্রয়োজন);
  //      pending/approved হলে ব্লক।
  // এই চেকটা শুধু দ্রুত ফিডব্যাকের জন্য; আসল গ্যারান্টি নিচের ট্রানজেকশনের ভেতরের
  // লক+চেক এবং ডাটাবেজের unique index। আগে এটা fail-open ছিল (কোয়েরি ব্যর্থ হলে লগ
  // করে এগিয়ে যেত) — এখন ব্যর্থ হলে সাবমিশন আটকায়।
  try {
    const dup = await trxIds.findDuplicate(pool, trx.key, userId);
    if (dup) {
      req.flash('error', req.t('payment_duplicate_transaction_id'));
      return res.redirect('/payment/deposit');
    }
  } catch (e) {
    console.error('duplicate trx_id check error:', e.message);
    req.flash('error', req.t('payment_generic_error'));
    return res.redirect('/payment/deposit');
  }

  // দৈনিক সীমা, অপেক্ষমাণ সংখ্যা ও INSERT একই ট্রানজেকশনে, users রো-র লকের ভেতরে (services/depositRules.js)।
  // fail-closed: ডেটাবেজে সমস্যা হলে ডিপোজিট জমা হয় না।
  const client = await pool.connect();
  let createdId = null; // COMMIT হলে; জানানো ও SMS মিলানো client.release()-এর পরে
  try {
    await client.query('BEGIN');
    const issue = await depositRules.lockAndCheckUser(client, userId, amount);
    if (issue) {
      await client.query('ROLLBACK');
      req.flash('error', depositRules.problemText(req, issue));
      return res.redirect('/payment/deposit');
    }

    // একই TrxID-র দুটো একসাথে আসা রিকোয়েস্ট (যেকোনো ইউজার/মেথড) এখানে সিরিয়াল হয়ে যায়;
    // দ্বিতীয়টা প্রথমটার COMMIT-এর পর চেক চালিয়ে ডুপ্লিকেট দেখতে পায়।
    await trxIds.lockKey(client, trx.key);
    const dupInTx = await trxIds.findDuplicate(client, trx.key, userId);
    if (dupInTx) {
      await client.query('ROLLBACK');
      req.flash('error', req.t('payment_duplicate_transaction_id'));
      return res.redirect('/payment/deposit');
    }
    // একই TrxID মোট MAX_SUBMISSIONS বার (বাতিল হলে আবার দেওয়া যায়, কিন্তু এর বেশি নয়)
    if (await trxIds.countSubmissions(client, trx.key) >= trxIds.MAX_SUBMISSIONS) {
      await client.query('ROLLBACK');
      req.flash('error', req.t('payment_trx_attempts_exhausted'));
      return res.redirect('/payment/deposit');
    }

    const created = await client.query(
      `INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, account_number, status, want_bonus, channel_id) VALUES ($1, 'deposit', $2, $3, $4, $5, 'pending', $6, $7) RETURNING id`,
      [userId, method, amount, transaction_id, account_number, wantBonus, channelId]
    );
    await client.query('COMMIT');
    createdId = created.rows[0].id;
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    if (trxIds.isUniqueViolation(err)) {
      // ডাটাবেজের unique index ধরেছে — মানে অন্য কেউ ঠিক এই মুহূর্তে একই TrxID বসিয়েছে।
      req.flash('error', req.t('payment_duplicate_transaction_id'));
      return res.redirect('/payment/deposit');
    }
    console.error('deposit error:', err.message);
    req.flash('error', req.t('payment_generic_error'));
    return res.redirect('/payment/deposit');
  } finally {
    client.release();
  }
  // SMS আগেই এসে থাকলে ও সব শর্ত মিললে অটো-অ্যাপ্রুভ (services/smsDeposit/match.js; কখনো throw করে না)।
  // না মিললে আগের মতোই pending; কারণ শুধু অ্যাডমিনের Telegram-এ যায়, ইউজারকে বলা হয় না।
  const sms = await depositRequested({ id: createdId, method, amount, username: req.session.user.username });
  req.flash('success', req.t(sms.approved ? 'payment_approved' : 'payment_deposit_request_sent'));
  res.redirect('/payment/history');
});

// COMMIT-এর পরের কাজ। সামনের Rust সার্ভার নিজে সারিটা লিখলেও এ দুটোই ডাকে (middleware/gatewayBans.js)।
async function depositRequested({ id, method, amount, username }) {
  const sms = await smsMatch.onDepositCreated(id, method);
  if (!sms.approved) {
    await notifyAdmins('নতুন ডিপোজিট রিকোয়েস্ট', `${username} ${amount} টাকা ডিপোজিট চেয়েছে (${method})।`);
    notifyPaymentRequest(id, { note: sms.note }); // fire-and-forget; কখনো throw করে না
  }
  return sms;
}
async function withdrawRequested({ id, method, amount, userId, username }) {
  await notifyAdmins('নতুন উইথড্র রিকোয়েস্ট', `${username} ${amount} টাকা উইথড্র চেয়েছে (${method})।`);
  notifyPaymentRequest(id);
  alertLargeWithdraw({ requestId: id, userId, amount });
}

// ==================== অ্যাডমিন: পেমেন্ট মেথড (ডিপোজিট অ্যাকাউন্ট) ম্যানেজমেন্ট ====================
// services/paymentMethods.js-এর উপর পাতলা রুট লেয়ার — সব ভ্যালিডেশন/normalization
// ওই সার্ভিসেই। এখানে শুধু: permission গেট, allowlisted ইনপুট (mass-assignment
// প্রতিরোধ), CSRF (গ্লোবাল middleware/csrf.js), আর প্রতিটা mutation-এ audit log।

function paymentMethodActor(req) {
  return {
    id: req.session && req.session.user ? req.session.user.id : null,
    username: req.session && req.session.user ? req.session.user.username : 'UNKNOWN'
  };
}

async function auditPaymentMethodEvent(req, action, record) {
  const actor = paymentMethodActor(req);
  await logAuditEvent({
    req,
    actorType: 'admin',
    actorId: actor.id,
    actorUsername: actor.username,
    action,
    category: 'settings',
    riskLevel: 'medium',
    details: {
      recordId: record.id,
      method: record.method,
      accountNumberMasked: paymentMethods.maskAccountNumber(record.account_number),
      // কোন দ্বিতীয় ফ্যাক্টরে অনুমোদিত (totp/backup_code) — কোড নিজে কখনো নয়
      secondFactor: req.adminSecondFactor ? req.adminSecondFactor.method : null
    }
  });
}

// বিকাশ, নগদ, রকেটসহ সব ধরনের ডিপোজিট নাম্বারের প্রতিটা পরিবর্তন (যোগ, এডিট,
// চালু/বন্ধ, ডিলিট) অ্যাডমিনের অথেন্টিকেটর অ্যাপের 2FA কোড ছাড়া হবে না —
// লগইনের সেই একই 2FA। সেশন চুরি হলেও কেউ নাম্বার বদলে টাকা নিজের দিকে
// ঘোরাতে পারবে না।
const PM_ADMIN_PATH = '/payment/admin/payment-methods';

// নাম্বার যোগ/পরিবর্তন/ডিলিট সফল হলে Telegram অ্যালার্ট — fire-and-forget,
// Telegram ধীর/বন্ধ থাকলেও অ্যাডমিনের রিকোয়েস্ট আটকায় না।
function alertPaymentMethodChange(req, action, before, after) {
  notifyPaymentMethodChange({
    action, before, after,
    actor: paymentMethodActor(req),
    ip: req.ip,
    secondFactor: req.adminSecondFactor ? req.adminSecondFactor.method : null
  }).catch(() => {});
}
const pm2FA = (action) => requireAdmin2FA({ action, redirectTo: PM_ADMIN_PATH });

router.get('/admin/payment-methods', isAdminForbidden, rbac.requirePermission('payment_methods_manage'), async (req, res) => {
  try {
    const { method, status } = req.query;
    const methods = await paymentMethods.listForAdmin({ method, status });
    res.render('payment/admin-payment-methods', {
      user: req.session.user,
      methods,
      methodKeys: paymentMethods.METHOD_KEYS,
      accountTypes: paymentMethods.ACCOUNT_TYPES,
      filter: { method: method || '', status: status || '' }
    });
  } catch (err) {
    console.error('admin payment-methods list error:', err.message);
    res.render('payment/admin-payment-methods', {
      user: req.session.user,
      methods: [],
      methodKeys: paymentMethods.METHOD_KEYS,
      accountTypes: paymentMethods.ACCOUNT_TYPES,
      filter: { method: '', status: '' }
    });
  }
});

router.post('/admin/payment-methods', isAdminForbidden, rbac.requirePermission('payment_methods_manage'), ...pm2FA('PAYMENT_METHOD_CREATE'), async (req, res) => {
  try {
    // allowlist — req.body সরাসরি পাস করা হয় না, তাই created_by/deleted_at/id
    // ইত্যাদি ক্লায়েন্ট mass-assign করতে পারে না।
    const created = await paymentMethods.create({
      method: req.body.method,
      accountNumber: req.body.account_number,
      accountName: req.body.account_name,
      status: req.body.status,
      accountType: req.body.account_type
    }, req.session.user.id);
    await auditPaymentMethodEvent(req, 'PAYMENT_METHOD_CREATED', created);
    alertPaymentMethodChange(req, 'created', null, created);
    req.flash('success', req.t('payment_method_created'));
  } catch (err) {
    req.flash('error', publicMessage(err, req.t('payment_method_create_failed')));
  }
  res.redirect('/payment/admin/payment-methods');
});

router.post('/admin/payment-methods/:id/update', isAdminForbidden, rbac.requirePermission('payment_methods_manage'), ...pm2FA('PAYMENT_METHOD_UPDATE'), async (req, res) => {
  try {
    const { before, after } = await paymentMethods.update(req.params.id, {
      method: req.body.method,
      accountNumber: req.body.account_number,
      accountName: req.body.account_name,
      status: req.body.status,
      accountType: req.body.account_type
    }, req.session.user.id);
    if (after) {
      await auditPaymentMethodEvent(req, 'PAYMENT_METHOD_UPDATED', after);
      alertPaymentMethodChange(req, 'updated', before, after);
    }
    req.flash('success', req.t('payment_method_updated'));
  } catch (err) {
    req.flash('error', publicMessage(err, req.t('payment_method_update_failed')));
  }
  res.redirect('/payment/admin/payment-methods');
});

router.post('/admin/payment-methods/:id/status', isAdminForbidden, rbac.requirePermission('payment_methods_manage'), ...pm2FA('PAYMENT_METHOD_STATUS'), async (req, res) => {
  try {
    const { before, after } = await paymentMethods.setStatus(req.params.id, req.body.status, req.session.user.id);
    if (after) {
      await auditPaymentMethodEvent(req, 'PAYMENT_METHOD_STATUS_CHANGED', after);
      alertPaymentMethodChange(req, 'status', before, after);
    }
  } catch (err) {
    req.flash('error', publicMessage(err, req.t('common_status_change_failed')));
  }
  res.redirect('/payment/admin/payment-methods');
});

router.post('/admin/payment-methods/:id/delete', isAdminForbidden, rbac.requirePermission('payment_methods_manage'), ...pm2FA('PAYMENT_METHOD_DELETE'), async (req, res) => {
  try {
    const removed = await paymentMethods.remove(req.params.id, req.session.user.id);
    await auditPaymentMethodEvent(req, 'PAYMENT_METHOD_DELETED', removed);
    alertPaymentMethodChange(req, 'deleted', removed, null);
    req.flash('success', req.t('payment_method_deleted'));
  } catch (err) {
    req.flash('error', publicMessage(err, req.t('common_delete_failed')));
  }
  res.redirect('/payment/admin/payment-methods');
});

// ইউজার ওয়ালেট হাব — views/payment/wallet.ejs আগে থেকেই ছিল, কিন্তু কোনো
// রুট সেটা রেন্ডার করত না (/payment/wallet 404 করত)।
router.get('/admin/withdrawal-window', isAdminForbidden, rbac.requirePermission('withdrawal_window_manage'), async (req, res) => {
  try {
    const config = await withdrawalWindowSvc.readConfig();
    const state = await withdrawalWindowSvc.getState();
    res.render('admin/withdrawal-window', { user: req.session.user, config, state });
  } catch (err) {
    console.error('withdrawal-window admin load error:', err.message);
    res.render('admin/withdrawal-window', { user: req.session.user, config: null, state: { open: true, timezone: 'Asia/Dhaka' }, loadError: true });
  }
});

router.post('/admin/withdrawal-window', isAdminForbidden, rbac.requirePermission('withdrawal_window_manage'), async (req, res) => {
  const result = await withdrawalWindowSvc.saveConfig(req.body);
  if (!result.ok) {
    req.flash('error', result.error || req.t('common_save_failed'));
  } else {
    req.flash('success', req.t('tg_saved'));
    logAuditEvent({
      req,
      actorType: 'admin',
      actorId: req.session.user.id,
      actorUsername: req.session.user.username,
      action: 'WITHDRAWAL_WINDOW_UPDATED',
      category: 'settings',
      riskLevel: 'medium',
      details: { mode: req.body.mode, start: req.body.start, end: req.body.end, timezone: req.body.timezone }
    }).catch((e) => console.error('audit log error:', e.message));
  }
  res.redirect('/payment/admin/withdrawal-window');
});

router.get('/wallet', isAuth, async (req, res) => {
  const userId = req.session.user.id;
  try {
    const u = await pool.query('SELECT coins FROM users WHERE id=$1', [userId]);
    const coins = Number(u.rows[0]?.coins) || 0;

    let cardCount = 0;
    try {
      const cardRes = await pool.query('SELECT COUNT(*) FROM bank_cards WHERE user_id=$1', [userId]);
      cardCount = parseInt(cardRes.rows[0].count, 10) || 0;
    } catch (e) { /* bank_cards টেবিল/কলাম না থাকলেও ওয়ালেট পেজ ভাঙবে না */ }

    const statsRes = await pool.query(
      `SELECT
         COALESCE(SUM(amount) FILTER (WHERE type='deposit' AND status='approved'), 0) AS total_deposit,
         COALESCE(SUM(amount) FILTER (WHERE type='withdraw' AND status='approved'), 0) AS total_withdraw,
         COALESCE(SUM(amount) FILTER (WHERE type='deposit' AND status='approved' AND created_at >= $2), 0) AS deposit_30d,
         COALESCE(SUM(amount) FILTER (WHERE type='withdraw' AND status='approved' AND created_at >= $2), 0) AS withdraw_30d,
         COUNT(*) FILTER (WHERE status='pending') AS pending_count
       FROM payment_requests WHERE user_id = $1`,
      [userId, businessTime.startOfDay(businessTime.addDays(businessTime.today(), -30))]
    );
    const s = statsRes.rows[0];
    const walletStats = {
      totalDeposit: Number(s.total_deposit) || 0,
      totalWithdraw: Number(s.total_withdraw) || 0,
      deposit30d: Number(s.deposit_30d) || 0,
      withdraw30d: Number(s.withdraw_30d) || 0,
      pendingCount: parseInt(s.pending_count, 10) || 0
    };

    const txRes = await pool.query(
      `SELECT type, method, amount, status, created_at FROM payment_requests WHERE user_id=$1 ORDER BY created_at DESC LIMIT 10`,
      [userId]
    );

    res.render('payment/wallet', {
      user: req.session.user,
      coins,
      cardCount,
      walletStats,
      recentTx: txRes.rows
    });
  } catch (err) {
    console.error('wallet load error:', err.message);
    req.flash('error', req.t('payment_wallet_load_failed'));
    return res.redirect('/profile');
  }
});

router.get('/withdraw', isAuth, requireFeature('withdrawal'), attachWithdrawalWindow(), async (req, res) => {
  try {
    // ব্যালেন্স আর PIN স্ট্যাটাস আলাদা করে আনা হয়। আগে দুটো একসাথে
    // `SELECT coins, withdraw_pin_hash` দিয়ে আনা হতো আর ব্যর্থ হলে একটা
    // fallback ০ টাকা বসিয়ে দিত — অর্থাৎ ব্যালেন্স আনা না গেলেও পেজটা
    // "৳ ০.০০" দেখিয়ে রেন্ডার হয়ে যেত। টাকার পেজে এটা সবচেয়ে খারাপ
    // ধরনের নীরব ব্যর্থতা, তাই এখন এরর উপরের catch-এ যায়।
    //
    // pg ড্রাইভার NUMERIC(14,2) কলাম স্ট্রিং হিসেবে ফেরত দেয় ("1499.00"),
    // Number() না করলে টেমপ্লেটের (coins || 0).toFixed(2) ক্র্যাশ করত।
    const result = await pool.query('SELECT coins FROM users WHERE id=$1', [req.session.user.id]);
    const coins = Number(result.rows[0]?.coins) || 0;

    // PIN স্ট্যাটাস আনতে না পারা মারাত্মক নয় — সেক্ষেত্রে fail-closed ধরে
    // নেওয়া হয় (PIN নেই), ফলে ফর্মটা gated থাকে।
    let hasWithdrawPin = false;
    try {
      const pinStatus = await getPinStatus(req.session.user.id);
      hasWithdrawPin = !!(pinStatus && pinStatus.configured);
    } catch (e) {
      console.error('withdraw pin status error:', e.message);
    }
    // টার্নওভার লক। যাচাই ব্যর্থ হলে fail-closed: ফর্ম আটকে থাকে (POST-এও একই
    // চেক আছে), তাই ভুল করে "আনলকড" দেখানোর সুযোগ নেই।
    let withdrawLock = { allowed: true, pending: [] };
    try {
      withdrawLock = await canWithdraw(req.session.user.id);
    } catch (e) {
      console.error('withdraw turnover lookup error:', e.message);
      withdrawLock = { allowed: false, pending: [], checkFailed: true };
    }
    let ewalletCards = [];
    let cryptoCards = [];
    try {
      const cardRes = await pool.query('SELECT id, bank_name, account_number, wallet_kind FROM bank_cards WHERE user_id=$1 ORDER BY created_at DESC', [req.session.user.id]);
      ewalletCards = cardRes.rows.filter(c => c.wallet_kind !== 'crypto');
      cryptoCards = cardRes.rows.filter(c => c.wallet_kind === 'crypto');
    } catch (e) { /* wallet_kind column may not exist yet if migration hasn't run */ }

    const resetHold = await withdrawPolicy.resetHold(req.session.user.id);

    res.render('payment/withdraw', {
      resetHoldMessage: resetHold.blocked ? withdrawPolicy.holdMessage(req.t, resetHold) : null,
      user: req.session.user,
      coins,
      cards: ewalletCards,
      cryptoCards,
      hasWithdrawPin,
      withdrawLock,
      minWithdraw: await depositRules.getMinWithdraw(),
      feePct: await feePercent('withdraw', pool)
    });
  } catch (err) {
    // আগে নীরবে '/'-এ ফেলে দেওয়া হতো, কোনো বার্তা ছাড়া — ইউজারের কাছে
    // মনে হতো লিংকটাই কাজ করছে না।
    console.error('withdraw GET error:', err.message);
    req.flash('error', req.t('payment_withdraw_load_error'));
    res.redirect('/profile');
  }
});


// উইথড্র পেজের টার্নওভার পপআপ এই এন্ডপয়েন্ট পোল করে — টার্নওভার পূরণ হলে
// পেজ রিলোড ছাড়াই বাটন আনব্লক হয়। এটা শুধু UI-র জন্য; আসল গেট POST /withdraw-এ।
router.get('/withdraw/turnover-status', isAuth, requireFeature('withdrawal'), async (req, res) => {
  res.set('Cache-Control', 'no-store');
  try {
    const check = await canWithdraw(req.session.user.id);
    res.json({ success: true, allowed: !!check.allowed, pending: check.pending || [], summary: check.summary || null });
  } catch (err) {
    console.error('turnover-status error:', err.message);
    // ব্যর্থ হলে আনলক বলা যাবে না
    res.status(500).json({ success: false, allowed: false, pending: [] });
  }
});

router.post('/withdraw', isAuth, requireFeature('withdrawal'), requireWithdrawalWindow(), withdrawPolicy.blockDuringHold('/payment/withdraw'), requireVerifiedEmail, requireApprovedKyc, paymentLimiter, async (req, res) => {
  // টাকা যায় শুধু সেভ করা অ্যাকাউন্টে: ফর্ম থেকে শুধু তার id আসে, নম্বর ও মেথড নিচে bank_cards থেকে
  const { wallet_id: walletId, withdraw_pin } = req.body;
  const amount = parseAmount(req.body.amount);
  const userId = req.session.user.id;

  if (amount === null || typeof walletId !== 'string' || !/^\d{1,9}$/.test(walletId)) {
    req.flash('error', req.t('payment_all_fields_required'));
    return res.redirect('/payment/withdraw');
  }
  const minWithdraw = await depositRules.getMinWithdraw();
  if (amount < minWithdraw) {
    req.flash('error', req.t('payment_min_withdraw').replace('{value}', minWithdraw));
    return res.redirect('/payment/withdraw');
  }

  // ---- Withdraw PIN (fail-closed) ----
  const failWithdraw = function (key) {
    req.flash('error', req.t(key));
    return res.redirect('/payment/withdraw');
  };
  try {
    const u = await pool.query('SELECT withdraw_pin_hash FROM users WHERE id=$1', [userId]);
    const row = u.rows[0];
    if (!row) return failWithdraw('payment_generic_error');
    // মালিকের সিদ্ধান্ত: উইথড্রতে শুধু Withdraw PIN লাগে, লগইন পাসওয়ার্ড আর চাওয়া হয় না।
    // PIN সেট না করলে কেউই উইথড্র করতে পারে না; ভুল PIN-এ লক services/withdrawPin.js-এ।
    if (!row.withdraw_pin_hash) return failWithdraw('payment_pin_setup_required');
    if (!withdraw_pin) return failWithdraw('payment_pin_required');
    const pinCheck = await verifyPin(userId, withdraw_pin, req.ip);
    if (!pinCheck.success) {
      if (pinCheck.locked) {
        const mins = Math.ceil((pinCheck.remainingMs || 0) / 60000);
        req.flash('error', req.t('payment_pin_locked').replace('{value}', mins));
        return res.redirect('/payment/withdraw');
      }
      return failWithdraw('payment_pin_incorrect');
    }
  } catch (e) {
    console.error('withdraw auth check error:', e.message);
    return failWithdraw('payment_generic_error');
  }

  // একটাই transaction: users FOR UPDATE → লিমিট → টার্নওভার → ডেবিট → লেজার ও রিকোয়েস্ট → COMMIT।
  // একই ইউজারের সমান্তরাল উইথড্র এই লকে সারিবদ্ধ হয়, তাই দৈনিক সীমা ও টার্নওভার পাশ কাটানো যায় না।
  const client = await pool.connect();
  const reject = async (msg) => {
    await client.query('ROLLBACK');
    req.flash('error', msg);
    return res.redirect('/payment/withdraw');
  };
  try {
    await client.query('BEGIN');
    await client.query('SELECT id FROM users WHERE id = $1 FOR UPDATE', [userId]);

    const card = (await client.query(
      'SELECT bank_name, account_number, wallet_kind FROM bank_cards WHERE id = $1 AND user_id = $2 FOR SHARE', [walletId, userId])).rows[0];
    if (!card) return await reject(req.t('payment_wallet_not_found'));
    const method = payoutMethod(card);

    // পাসওয়ার্ড রিসেটের পর অপেক্ষার সময় (অ্যাডমিন সেটিং; ০ = বন্ধ)
    const hold = await withdrawPolicy.resetHold(userId, client);
    if (hold.blocked) return await reject(withdrawPolicy.holdMessage(req.t, hold));

    // সীমা site_settings থেকে (মান এখানে বসানো হয় না)। না পেলে/অবৈধ হলে fail-closed।
    const lim = await client.query(
      `SELECT key, value FROM site_settings WHERE key IN ('max_withdraw_per_request', 'max_withdraw_per_day')`
    );
    const limits = Object.fromEntries(lim.rows.map((r) => [r.key, Number(r.value)]));
    const perRequest = limits.max_withdraw_per_request;
    const perDay = limits.max_withdraw_per_day;
    if (!Number.isFinite(perRequest) || perRequest <= 0 || !Number.isFinite(perDay) || perDay <= 0) {
      console.error('withdraw limits missing in site_settings');
      return await reject(req.t('payment_generic_error'));
    }
    if (amount > perRequest) {
      return await reject(req.t('payment_withdraw_over_request_limit').replace('{value}', perRequest));
    }
    const usedToday = Number((await client.query(
      `SELECT COALESCE(SUM(amount), 0) AS s FROM payment_requests
        WHERE user_id = $1 AND type = 'withdraw' AND status IN ('pending', 'approved') AND created_at >= $2::timestamptz`,
      [userId, businessTime.startOfDay()]
    )).rows[0].s);
    if (usedToday + amount > perDay) {
      return await reject(req.t('payment_withdraw_over_daily_limit').replace('{value}', Math.max(0, perDay - usedToday)));
    }

    let check;
    try {
      check = await canWithdraw(userId, client);
    } catch (e) {
      console.error('turnover check error:', e.message);
      await client.query('ROLLBACK');
      req.flash('error', req.t('payment_turnover_check_failed'));
      return res.redirect('/payment/withdraw');
    }
    if (!check.allowed) {
      let msg = req.t('payment_turnover_incomplete_prefix');
      const parts = [];
      check.pending.forEach(p => {
        if (p.sportsLeft > 0) parts.push(req.t('payment_turnover_sports_left').replace('{value}', p.sportsLeft.toFixed(0)));
        if (p.casinoLeft > 0) parts.push(req.t('payment_turnover_casino_left').replace('{value}', p.casinoLeft.toFixed(0)));
      });
      msg += parts.join(', ');
      return await reject(msg);
    }

    const upd = await client.query(
      `UPDATE users SET coins = coins - $1 WHERE id = $2 AND coins >= $1 RETURNING coins`,
      [amount, userId]
    );

    if (upd.rowCount === 0) {
      return await reject(req.t('payment_insufficient_coins'));
    }

    // কমিশন মোট টাকার ভেতর থেকে: ব্যালেন্স থেকে পুরো amount কাটে, ইউজারকে পাঠাতে হয় amount − fee_amount
    const fee = feeOf(amount, await feePercent('withdraw', client));
    const created = await client.query(
      `INSERT INTO payment_requests (user_id, type, method, amount, account_number, status, fee_amount) VALUES ($1, 'withdraw', $2, $3, $4, 'pending', $5) RETURNING id`,
      [userId, method, amount, card.account_number, fee]
    );
    // লেজার: ব্যালেন্স কাটার সাথে একই transaction-এ ডেবিট সারি। বাতিল হলে withdraw_refund এর বিপরীতে মেলে।
    // বর্ণনার "(#id)" ফরম্যাট scripts/backfillWithdrawLedger.js-এর সাথে মিল — বদলালে দুটোই বদলাতে হবে।
    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2, 'withdraw_request', $3)`,
      [userId, -amount, `উইথড্র রিকোয়েস্ট (#${created.rows[0].id})`]
    );

    await client.query('COMMIT');

    if (req.session.user) req.session.user.coins = upd.rows[0].coins;

    await withdrawRequested({ id: created.rows[0].id, method, amount, userId, username: req.session.user.username });

    req.flash('success', req.t('payment_withdraw_request_sent'));
    res.redirect('/payment/history');
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    console.error('withdraw error:', err.message);
    req.flash('error', req.t('payment_generic_error'));
    res.redirect('/payment/withdraw');
  } finally {
    client.release();
  }
});

// ইউজারের ডিপোজিট/উইথড্র ইতিহাস: ?type=deposit|withdraw, তারিখ (?quick=today|yesterday|7days অথবা ?from/?to,
// ব্যবসায়িক দিন), কার্সার (?before=<id>, limit+1 → nextBefore)। ডিপোজিটে টার্নওভার এন্ট্রি জুড়ে বোনাস ও বাকি টার্নওভার।
const HISTORY_PAGE = 50;
router.get('/history', isAuth, async (req, res) => {
  const type = ['deposit', 'withdraw'].includes(req.query.type) ? req.query.type : null;
  const quick = ['today', 'yesterday', '7days'].includes(req.query.quick) ? req.query.quick : '';
  const dayRe = /^\d{4}-\d{2}-\d{2}$/;
  const qr = businessTime.quickRange(quick || null);
  const from = qr ? qr.dateFrom : (dayRe.test(req.query.from || '') ? req.query.from : '');
  const to = qr ? qr.dateTo : (dayRe.test(req.query.to || '') ? req.query.to : '');
  const filter = { type: type || '', quick, from: req.query.from && !qr ? from : '', to: req.query.to && !qr ? to : '' };
  const before = parseInt(req.query.before, 10);
  try {
    const params = [req.session.user.id, HISTORY_PAGE + 1];
    const where = ['TRUE'];
    if (type) { params.push(type); where.push(`pr.type = $${params.length}`); }
    if (from) { params.push(businessTime.startOfDay(from)); where.push(`pr.created_at >= $${params.length}::timestamptz`); }
    if (to) { params.push(businessTime.endOfDay(to)); where.push(`pr.created_at < $${params.length}::timestamptz`); }
    if (Number.isSafeInteger(before) && before > 0) { params.push(before); where.push(`pr.id < $${params.length}`); }
    const result = await pool.query(
      `SELECT ${PAYMENT_ROW_COLS}, pr.gateway, (pr.gateway_tran_id IS NOT NULL) AS gateway_tran_id, dt.bonus_amount AS turnover_bonus, dt.required AS turnover_required,
              dt.sports_done + dt.casino_done AS turnover_done, dt.status AS turnover_status
         FROM payment_requests pr
         LEFT JOIN LATERAL (
           SELECT bonus_amount, required, sports_done, casino_done, status FROM deposit_turnovers
            WHERE deposit_id = pr.id AND pr.type = 'deposit' ORDER BY id DESC LIMIT 1
         ) dt ON true
        WHERE pr.user_id = $1 AND ${where.join(' AND ')}
        ORDER BY pr.id DESC
        LIMIT $2`,
      params
    );
    const hasMore = result.rows.length > HISTORY_PAGE;
    const requests = result.rows.slice(0, HISTORY_PAGE).map((r) => ({
      ...r,
      bonus: Number(r.turnover_bonus) || 0,
      turnoverLeft: r.turnover_status === 'active' ? Math.max(0, Number(r.turnover_required) - Number(r.turnover_done)) : 0
    }));
    const nextBefore = hasMore && requests.length ? requests[requests.length - 1].id : null;
    res.render('payment/history', { user: req.session.user, requests, filter, nextBefore });
  } catch (err) {
    console.error('history error:', err.message);
    // আগে এখানে loadError পাঠানো হতো না — ব্যর্থতাকে "খালি তালিকা" হিসেবে দেখানো হতো,
    // যেটা "সত্যিই কোনো রেকর্ড নেই"-র থেকে আলাদা করা যেত না।
    res.render('payment/history', { user: req.session.user, requests: [], filter, loadError: true, nextBefore: null });
  }
});

// ==================== ইউজার: pending ডিপোজিট এডিট / বাতিল ====================
// শুধু নিজের, type='deposit', status='pending', গেটওয়ে (SSLCommerz) নয়। এডিটে TrxID, অ্যাকাউন্ট নম্বর ও পরিমাণ
// বদলায় — নতুন রিকোয়েস্টের একই যাচাই (TrxID ফরম্যাট ও ডুপ্লিকেট, সর্বনিম্ন, দৈনিক সীমা; এই রিকোয়েস্ট বাদে)।
// বাতিলে status='cancelled'। pending ডিপোজিটে ব্যালেন্সে কিছু যোগ হয়নি, তাই কোনো টাকা নড়ে না।
async function lockOwnPendingDeposit(client, id, userId) {
  const r = await client.query(
    `SELECT * FROM payment_requests WHERE id = $1 AND user_id = $2 AND type = 'deposit' FOR UPDATE`, [id, userId]
  );
  const row = r.rows[0];
  if (!row || row.status !== 'pending' || row.gateway || row.gateway_tran_id) return null;
  return row;
}

// ডিপোজিট এডিট নেই (মালিকের সিদ্ধান্ত, ডিসেম্বর ২০২৬): জমা দেওয়ার পর TrxID/নাম্বার/পরিমাণ বদলানো যায়
// না। ভুল হলে অ্যাডমিন বাতিল করে বা ইউজার নিজে বাতিল করে নতুন করে জমা দেয় (একই TrxID মোট ৩ বার)।

router.post('/deposit/:id/cancel', isAuth, requireIntParam('id', '/payment/history'), async (req, res) => {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const row = await lockOwnPendingDeposit(client, Number(req.params.id), req.session.user.id);
    if (!row) {
      await client.query('ROLLBACK');
      req.flash('error', req.t('payment_request_not_found_or_processed'));
      return res.redirect('/payment/history');
    }
    await client.query(`UPDATE payment_requests SET status = 'cancelled', updated_at = NOW() WHERE id = $1 AND user_id = $2 AND status = 'pending'`, [row.id, req.session.user.id]);
    await client.query('COMMIT');
    req.flash('success', req.t('payment_deposit_cancelled'));
    res.redirect('/payment/history');
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    console.error('deposit cancel error:', err.message);
    req.flash('error', req.t('payment_generic_error'));
    res.redirect('/payment/history');
  } finally {
    client.release();
  }
});

const DEPOSIT_METHOD_META = {
  bkash:  { icon: 'fa-mobile-screen', label: 'bKash' },
  nagad:  { icon: 'fa-mobile-screen', label: 'Nagad' },
  rocket: { icon: 'fa-mobile-screen', label: 'Rocket' },
  upay:   { icon: 'fa-mobile-screen', label: 'Upay' },
  bank:   { icon: 'fa-university',    label: 'Bank Transfer' },
  crypto: { icon: 'fa-coins',         label: 'Crypto' }
};

function resolveDepositDateRange(query) {
  const { quick, from, to } = query;
  const range = businessTime.quickRange(quick);
  if (range && quick !== 'yesterday' && quick !== '7days') return range;
  return { dateFrom: from || '', dateTo: to || '' };
}

// মেথড-ভিত্তিক ডিপোজিট রিপোর্ট — আগে এই পেজেই তিন জায়গায় আলাদা করে
// ['bkash','nagad','rocket'] হার্ডকোড ছিল (ট্যাব, টোটাল কোয়েরি, ফলব্যাক),
// VALID_METHODS-এ থাকা upay/bank/crypto কোথাও ধরা পড়ত না — সবসময় HTTP 200
// আসায় লুকিয়ে থাকত। এখন VALID_METHODS-ই একমাত্র সত্যের উৎস।
router.get('/admin/deposits', isAdminForbidden, rbac.requirePermission('payments_view'), require('../middleware/dateRangeNormalize').dateRangeNormalize, async (req, res) => {
  const methods = VALID_METHODS.map((key) => ({ key, ...(DEPOSIT_METHOD_META[key] || { icon: 'fa-coins', label: key }) }));
  const rawMethod = String(req.query.method || '');
  const method = VALID_METHODS.includes(rawMethod) ? rawMethod : 'bkash';
  const { dateFrom, dateTo } = resolveDepositDateRange(req.query);
  const quick = req.query.quick || '';
  const from = dateFrom;
  const to = dateTo;

  try {
    const params = [method];
    let dateClause = '';
    if (dateFrom && dateTo) {
      dateClause = ` AND ${businessTime.sqlBusinessDate('pr.created_at', '$4')} BETWEEN $2 AND $3`;
      params.push(dateFrom, dateTo, businessTime.sqlTimezone());
    }

    const listRes = await pool.query(
      `SELECT ${PAYMENT_LIST_COLS} FROM payment_requests pr JOIN users u ON pr.user_id = u.id
       WHERE pr.type = 'deposit' AND pr.method = $1${dateClause}
       ORDER BY pr.created_at DESC LIMIT 500`,
      params
    );

    const totalsRes = await pool.query(
      `SELECT method, COUNT(*) AS cnt, COALESCE(SUM(amount),0) AS total
       FROM payment_requests
       WHERE type='deposit' AND status='approved' AND method = ANY($1::text[])
       ${dateFrom && dateTo ? `AND ${businessTime.sqlBusinessDate('created_at', '$4')} BETWEEN $2 AND $3` : ''}
       GROUP BY method`,
      dateFrom && dateTo ? [VALID_METHODS, dateFrom, dateTo, businessTime.sqlTimezone()] : [VALID_METHODS]
    );
    const totals = {};
    VALID_METHODS.forEach((m) => { totals[m] = { total: 0, cnt: 0 }; });
    totalsRes.rows.forEach((r) => { totals[r.method] = { total: Number(r.total), cnt: parseInt(r.cnt, 10) }; });

    res.render('payment/deposits', {
      user: req.session.user,
      methods, method, quick, from, to,
      totals,
      requests: listRes.rows
    });
  } catch (err) {
    console.error('admin deposits load error:', err.message);
    res.render('payment/deposits', {
      user: req.session.user,
      methods, method, quick, from, to,
      totals: Object.fromEntries(VALID_METHODS.map((m) => [m, { total: 0, cnt: 0 }])),
      requests: [],
      loadError: true
    });
  }
});

// ==================== আর্থিক রিপোর্ট → দৈনিক সারাংশ ====================
// মেনুতে "Daily Summary" লিংক আগে থেকেই ছিল, কিন্তু রুটটা কখনো বানানো হয়নি (404)।
// প্রতিটা ব্যবসায়িক দিনে (Asia/Dhaka) অনুমোদিত জমা-উত্তোলনের মোট ও সংখ্যা, নিট, আর
// অপেক্ষমাণ অনুরোধ। শুধু পড়া — টাকার কোনো হিসাব বদলায় না। ড্যাশবোর্ডের "আজকের
// ডিপোজিট"-এর মতোই created_at-এর ব্যবসায়িক দিন ধরে গোনা হয়।
const SUMMARY_MAX_DAYS = 366;
router.get('/admin/summary', isAdminForbidden, rbac.requirePermission('reports_view'), async (req, res) => {
  const quick = ['today', '7d', '30d', '90d'].includes(req.query.quick) ? req.query.quick : null;
  let from = businessTime.normalizeDay(req.query.from);
  let to = businessTime.normalizeDay(req.query.to);
  if (quick || !from || !to) {
    const r = businessTime.quickRange(quick || '30d');
    from = r.dateFrom; to = r.dateTo;
  }
  if (from > to) { const x = from; from = to; to = x; }
  if (businessTime.addDays(from, SUMMARY_MAX_DAYS) < to) from = businessTime.addDays(to, -SUMMARY_MAX_DAYS);
  const range = { from, to, quick: quick || (req.query.from || req.query.to ? null : '30d') };
  try {
    const day = businessTime.sqlBusinessDate('created_at', '$1');
    const r = await pool.query(
      `SELECT ${day} AS day,
              COALESCE(SUM(amount) FILTER (WHERE type='deposit'  AND status='approved'), 0) AS dep_amount,
              COUNT(*)             FILTER (WHERE type='deposit'  AND status='approved')      AS dep_count,
              COALESCE(SUM(amount) FILTER (WHERE type='withdraw' AND status='approved'), 0) AS wd_amount,
              COUNT(*)             FILTER (WHERE type='withdraw' AND status='approved')      AS wd_count,
              COUNT(*)             FILTER (WHERE status='pending')                            AS pending,
              COUNT(*)             FILTER (WHERE status='rejected')                           AS rejected
         FROM payment_requests
        WHERE ${day} BETWEEN $2::date AND $3::date
        GROUP BY 1 ORDER BY 1 DESC`,
      [businessTime.sqlTimezone(), from, to]
    );
    const days = r.rows.map((x) => ({
      day: x.day instanceof Date ? x.day.toISOString().slice(0, 10) : String(x.day).slice(0, 10),
      depAmount: Number(x.dep_amount) || 0, depCount: Number(x.dep_count) || 0,
      wdAmount: Number(x.wd_amount) || 0, wdCount: Number(x.wd_count) || 0,
      net: (Number(x.dep_amount) || 0) - (Number(x.wd_amount) || 0),
      pending: Number(x.pending) || 0, rejected: Number(x.rejected) || 0
    }));
    const totals = days.reduce((a, d) => ({
      depAmount: a.depAmount + d.depAmount, depCount: a.depCount + d.depCount,
      wdAmount: a.wdAmount + d.wdAmount, wdCount: a.wdCount + d.wdCount,
      net: a.net + d.net, pending: a.pending + d.pending
    }), { depAmount: 0, depCount: 0, wdAmount: 0, wdCount: 0, net: 0, pending: 0 });
    res.render('payment/summary', { days, totals, range });
  } catch (err) {
    console.error('admin payment summary error:', err.message);
    res.render('payment/summary', { days: [], totals: { depAmount: 0, depCount: 0, wdAmount: 0, wdCount: 0, net: 0, pending: 0 }, range, loadError: true });
  }
});

/** pending ডিপোজিটের পাশে SMS মিলের ফল: id → { ok, text, checks: [{ label, ok }] }। ব্যর্থ হলে পাতা ভাঙে না। */
async function smsResults(req, rows) {
  try {
    return Object.fromEntries([...await smsMatch.explain(rows)].map(([id, v]) => [id, {
      ok: v.ok,
      text: req.t(v.ok ? (v.mode === 'on' ? 'smsd_all_ok' : 'smsd_would') : (v.checks.length > 1 ? 'smsd_not_auto' : 'smsd_no_sms')),
      checks: v.checks.length > 1 ? v.checks.map((c) => ({ label: req.t(`smsd_chk_${c.key}`), ok: c.ok })) : []
    }]));
  } catch (e) {
    console.error('sms match results error:', e.message);
    return {};
  }
}

// অ্যাডমিন রিডিজাইন: পেজের ট্যাব (ডিপোজিট · উত্তোলন) URL-এর ?tab= দিয়ে, তাই প্রতিটা
// ট্যাব শুধু নিজের ধরনের অনুরোধ আনে। অপেক্ষমাণগুলো আগে, তারপর সাম্প্রতিক নিষ্পন্ন।
// ?format=json — নতুন অনুরোধ এলে পেজ রিফ্রেশ ছাড়াই কার্ড যোগ করার জন্য (একই permission)।
function paymentTab(req) { return req.query.tab === 'withdraw' ? 'withdraw' : 'deposit'; }

router.get('/admin/payments', isAdminForbidden, rbac.requirePermission('payments_view'), async (req, res) => {
  const tab = paymentTab(req);
  try {
    // আনবাউন্ডেড কোয়েরি ছিল — এখন সাম্প্রতিক ২,০০০টায় সীমাবদ্ধ (মেমরি/লেটেন্সি নিরাপত্তা)।
    const result = await pool.query(
      `SELECT ${PAYMENT_LIST_COLS} FROM payment_requests pr JOIN users u ON pr.user_id = u.id
        WHERE pr.type = $1
        ORDER BY (pr.status = 'pending') DESC, pr.created_at DESC LIMIT 2000`,
      [tab]
    );
    if (req.query.format === 'json') {
      const pend = result.rows.filter((r) => r.status === 'pending').slice(0, 200);
      const sms = await smsResults(req, pend);
      return res.json({ success: true, tab, requests: pend.map((r) => ({ ...paymentRow(r), sms: sms[r.id] })) });
    }
    const counts = await pool.query(
      `SELECT type, COUNT(*)::int AS c FROM payment_requests WHERE status = 'pending' GROUP BY type`
    );
    const pending = { deposit: 0, withdraw: 0 };
    counts.rows.forEach((r) => { pending[r.type] = r.c; });
    res.render('payment/admin', { user: req.session.user, requests: result.rows, tab, pending, sms: await smsResults(req, result.rows) });
  } catch (err) {
    console.error('admin payments load error:', err.message);
    if (req.query.format === 'json') return res.status(500).json({ success: false, requests: [] });
    res.render('payment/admin', { user: req.session.user, requests: [], tab, pending: { deposit: 0, withdraw: 0 }, loadError: true });
  }
});

// approve-এর মূল ক্রেডিট-লজিক — routes/admin.js-এর /api/deposits/:id/approve
// এই একই ফাংশন `creditApprovedDeposit` নামে ইমপোর্ট করে (require('./payment')
// থেকে destructure), কিন্তু ফাংশনটা আগে এই ফাইলে কখনো export-ই হতো না —
// ফলে সেই রুটটা প্রতিবার কল করলেই "creditApprovedDeposit is not a function"
// দিয়ে 500 দিত। এখন approve-এর সব পাথই (একক রুট, বাল্ক, admin/api,
// gatewayReconcile) এই একই ফাংশন ব্যবহার করে — লজিক আলাদা জায়গায় লিখে
// ফলাফল ফাঁক থাকার ঝুঁকি নেই। কলার আগেই SELECT ... FOR UPDATE করে pending
// নিশ্চিত করে রাখবে; এই ফাংশন শুধু ক্রেডিট + স্ট্যাটাস আপডেট + নোটিফিকেশন
// করে, নিজে BEGIN/COMMIT করে না।
async function creditApprovedDeposit(client, request) {
  let bonusGiven = 0;
  let fee = 0;

  if (request.type === 'deposit') {
    // একই ইউজারের একাধিক ডিপোজিট একসাথে অনুমোদনে সিরিয়াল ক্রম নিশ্চিত করতে ইউজার-সারিতে স্পষ্ট লক —
    // বোনাস-হার (approvedDepositCount) ও ফ্রি বেট পড়ার আগে। হিসাবের মান অপরিবর্তিত।
    await client.query('SELECT id FROM users WHERE id=$1 FOR UPDATE', [request.user_id]);
    await client.query('UPDATE users SET coins = coins + $1 WHERE id=$2', [request.amount, request.user_id]);
    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,$2,'deposit',$3)`,
      [request.user_id, request.amount, `ডিপোজিট অনুমোদন (#${request.id})`]
    );
    await client.query('UPDATE users SET total_deposited = COALESCE(total_deposited,0) + $1 WHERE id=$2', [request.amount, request.user_id]);

    // কমিশন (সেটিং; ডিফল্ট ০): আলাদা লেজার সারিতে, একই ট্রানজেকশনে
    fee = feeOf(request.amount, await feePercent('deposit', client));
    if (fee > 0) {
      await client.query('UPDATE users SET coins = coins - $1 WHERE id=$2', [fee, request.user_id]);
      await client.query(
        `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,$2,'deposit_fee',$3)`,
        [request.user_id, -fee, `ডিপোজিট কমিশন (#${request.id})`]
      );
      await client.query('UPDATE payment_requests SET fee_amount = $1 WHERE id = $2', [fee, request.id]);
    }

    if (request.want_bonus) {
      const before = await approvedDepositCount(client, request.user_id, request.id);
      const isFriday = businessTime.businessWeekday() === 5; // Asia/Dhaka বার (UTC নয়)
      const pct = bonusPercentFor(before, isFriday);
      bonusGiven = money.depositBonus(request.amount, pct);
      if (bonusGiven > 0) {
        await client.query('UPDATE users SET coins = coins + $1 WHERE id=$2', [bonusGiven, request.user_id]);
        await client.query(
          `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,$2,'deposit_bonus',$3)`,
          [request.user_id, bonusGiven, `ডিপোজিট বোনাস (#${request.id})`]
        );
      }
    }
    // প্রথম যোগ্য ডিপোজিটে একবার ফ্রি বেট — একই transaction, SAVEPOINT-এ আলাদা (এরর হলে ডিপোজিট চলে)।
    await grantFirstDepositFreeBet(client, request);
    // Turnover V2: প্রতিটি approved Deposit-এর আলাদা এন্ট্রি — required = Deposit × turnover_no_bonus_multiplier (ডিফল্ট ২)
    // + Bonus × turnover_multiplier (ডিফল্ট ৫); services/turnover.js createDepositTurnover।
    await createDepositTurnover(client, { userId: request.user_id, depositId: request.id, depositAmount: request.amount, bonusAmount: bonusGiven });
    // মেলা SMS থাকলে সেটাও এই transaction-এ used, যাতে আর কোনো ডিপোজিটে না লাগে
    await smsMatch.markUsedOnApprove(client, request);
    // রেফারেল বোনাস এখানে নয় — ডিপোজিট COMMIT-এর পরে আলাদা ট্রানজ্যাকশনে (services/referralRewards.js)।
  }

  await client.query(`UPDATE payment_requests SET status='approved', updated_at=NOW() WHERE id=$1`, [request.id]);

  const text = request.type === 'deposit'
    ? (bonusGiven > 0
      ? `আপনার ${request.amount} টাকার ডিপোজিট + ${bonusGiven} বোনাস যোগ হয়েছে! (টার্নওভার প্রযোজ্য)`
      : `আপনার ${request.amount} টাকার ডিপোজিট অনুমোদন হয়েছে!`)
    : `আপনার ${request.amount} টাকার উইথড্র অনুমোদন হয়েছে!`;
  const message = fee > 0 ? `${text} (কমিশন ${fee} টাকা কাটা হয়েছে)` : text;
  const notifRes = await client.query(
    `INSERT INTO notifications (user_id, title, message, type) VALUES ($1, $2, $3, 'success') RETURNING *`,
    [request.user_id, 'পেমেন্ট অনুমোদন', message]
  );

  return { bonusGiven, notification: notifRes.rows[0] };
}

// নিজের কানেকশন/ট্রানজেকশন খোলে, row-level লক (FOR UPDATE) দিয়ে concurrency-safe —
// একই id-তে একসাথে একাধিকবার কল হলেও ঠিক একবারই ক্রেডিট/স্ট্যাটাস-বদল হবে।
// একক রুট ও বাল্ক রুট দুটোই এই একই ফাংশন কল করে।
async function approvePaymentRequestById(id) {
  const client = await pool.connect();
  let referralPending = null; // ইঞ্জিন চলে client.release()-এর পরে (দুটো connection একসাথে ধরে pool আটকানো এড়াতে)
  try {
    await client.query('BEGIN');
    const result = await client.query('SELECT * FROM payment_requests WHERE id=$1 FOR UPDATE', [id]);
    const request = result.rows[0];
    if (!request || request.status !== 'pending') {
      await client.query('ROLLBACK');
      return { success: false, reason: 'not_found_or_processed' };
    }
    const extra = await creditApprovedDeposit(client, request);
    await client.query('COMMIT');
    if (request.type === 'deposit') referralPending = { userId: request.user_id, depositId: request.id };
    return { success: true, request, ...extra };
  } catch (err) {
    await client.query('ROLLBACK');
    console.error('approvePaymentRequestById error:', err.message);
    return { success: false, reason: 'error', error: err.message };
  } finally {
    client.release();
    if (referralPending) await referralAfterDepositCommit(referralPending.userId, referralPending.depositId);
  }
}

async function rejectPaymentRequestById(id) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const result = await client.query('SELECT * FROM payment_requests WHERE id=$1 FOR UPDATE', [id]);
    const request = result.rows[0];
    if (!request || request.status !== 'pending') {
      await client.query('ROLLBACK');
      return { success: false, reason: 'not_found_or_processed' };
    }
    if (request.type === 'withdraw') {
      await client.query('UPDATE users SET coins = coins + $1 WHERE id=$2', [request.amount, request.user_id]);
      await client.query(
        `INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,$2,'withdraw_refund',$3)`,
        [request.user_id, request.amount, `উইথড্র বাতিল, ফেরত (#${request.id})`]
      );
    }
    await client.query(`UPDATE payment_requests SET status='rejected', updated_at=NOW() WHERE id=$1`, [id]);
    const message = `আপনার ${request.amount} টাকার রিকোয়েস্ট বাতিল হয়েছে।`;
    const notifRes = await client.query(
      `INSERT INTO notifications (user_id, title, message, type) VALUES ($1, $2, $3, 'error') RETURNING *`,
      [request.user_id, 'পেমেন্ট বাতিল', message]
    );
    await client.query('COMMIT');
    return { success: true, request, notification: notifRes.rows[0] };
  } catch (err) {
    await client.query('ROLLBACK');
    console.error('rejectPaymentRequestById error:', err.message);
    return { success: false, reason: 'error', error: err.message };
  } finally {
    client.release();
  }
}

// public/js/payment-admin.js fetch দিয়ে পাঠায়; সাধারণ ফর্ম জমা আগের মতো redirect পায়
const wantsJson = (req) => { const a = req.get('accept') || ''; return a.includes('application/json') && !a.includes('text/html'); };

/** Rust অনুমোদন বা বাতিল COMMIT করার পরে Node-এর ভাগ। অঙ্ক ডাটাবেসের সারি থেকে। */
async function reviewed(req, b) {
  const rows = (await pool.query('SELECT id, user_id, type, amount FROM payment_requests WHERE id = ANY($1::int[]) ORDER BY id', [b.done])).rows;
  if (b.approve && b.sure) for (const r of rows) if (r.type === 'deposit') await referralAfterDepositCommit(r.user_id, r.id);
  const reason = rejectReason({ reason: b.reason });
  const who = { ...req, session: { user: { id: b.admin, username: b.username } } };
  if (b.bulk) {
    await logBulkPaymentAction(who, b.approve ? 'BULK_PAYMENT_APPROVE' : 'BULK_PAYMENT_REJECT',
      b.approve ? 'বাল্ক পেমেন্ট অনুমোদন' : 'বাল্ক পেমেন্ট বাতিল' + (reason ? ` (কারণ: ${reason})` : ''), b.bulk.succeeded, b.bulk.failed, b.bulk.ids);
    return;
  }
  for (const r of rows) await logAuditEvent({
    req, actorType: 'admin', actorId: b.admin, actorUsername: b.username, action: b.approve ? 'PAYMENT_APPROVED' : 'PAYMENT_REJECTED', category: 'financial',
    status: b.sure ? 'success' : 'failure', riskLevel: b.approve ? 'high' : 'medium',
    details: { requestId: r.id, userId: r.user_id, type: r.type, amount: r.amount, ...(b.approve ? {} : { reason }) }
  });
}

router.post('/admin/approve/:id', isAdminForbidden, rbac.requirePermission('payments_approve'), requireRecentAdmin2FA, async (req, res) => {
  const id = parseInt(req.params.id, 10);
  if (!Number.isInteger(id) || id <= 0) {
    req.flash('error', req.t('payment_invalid_request_id'));
    return res.redirect('/payment/admin/payments');
  }
  const result = await approvePaymentRequestById(id);
  if (!result.success) {
    if (wantsJson(req)) return res.json({ success: false, error: req.t(result.reason === 'error' ? 'payment_generic_error' : 'payment_request_not_found_or_processed') });
    req.flash('error', req.t('payment_request_not_found_or_processed'));
    return res.redirect('/payment/admin/payments');
  }
  await logAuditEvent({
    req,
    actorType: 'admin',
    actorId: req.session.user.id,
    actorUsername: req.session.user.username,
    action: 'PAYMENT_APPROVED',
    category: 'financial',
    riskLevel: 'high',
    details: { requestId: id, userId: result.request.user_id, type: result.request.type, amount: result.request.amount }
  }).catch((e) => console.error('audit log error:', e.message));
  if (wantsJson(req)) return res.json({ success: true, message: req.t('payment_approved') });
  req.flash('success', req.t('payment_approved'));
  res.redirect('/payment/admin/payments?tab=' + (result.request.type === 'withdraw' ? 'withdraw' : 'deposit'));
});

router.post('/admin/reject/:id', isAdminForbidden, rbac.requirePermission('payments_reject'), requireRecentAdmin2FA, async (req, res) => {
  const id = parseInt(req.params.id, 10);
  if (!Number.isInteger(id) || id <= 0) {
    req.flash('error', req.t('payment_invalid_request_id'));
    return res.redirect('/payment/admin/payments');
  }
  const result = await rejectPaymentRequestById(id);
  if (!result.success) {
    if (wantsJson(req)) return res.json({ success: false, error: req.t(result.reason === 'error' ? 'payment_generic_error' : 'payment_request_not_found_or_processed') });
    req.flash('error', req.t('payment_request_not_found_or_processed'));
    return res.redirect('/payment/admin/payments');
  }
  await logAuditEvent({
    req,
    actorType: 'admin',
    actorId: req.session.user.id,
    actorUsername: req.session.user.username,
    action: 'PAYMENT_REJECTED',
    category: 'financial',
    riskLevel: 'medium',
    // বাতিলের কারণ (অ্যাডমিন রিডিজাইন: বাতিল করলে কারণ লেখার ছোট ঘর) — শুধু অডিট লগে
    details: { requestId: id, userId: result.request.user_id, type: result.request.type, amount: result.request.amount, reason: rejectReason(req.body) }
  }).catch((e) => console.error('audit log error:', e.message));
  if (wantsJson(req)) return res.json({ success: true, message: req.t('payment_rejected') });
  req.flash('error', req.t('payment_rejected'));
  res.redirect('/payment/admin/payments?tab=' + (result.request.type === 'withdraw' ? 'withdraw' : 'deposit'));
});

// বাতিলের কারণ — ঐচ্ছিক, ৫০০ অক্ষরে কাটা, নিয়ন্ত্রণ-অক্ষর বাদ।
function rejectReason(body) {
  const r = body && typeof body.reason === 'string' ? body.reason : '';
  return r.replace(/[\u0000-\u001f\u007f]/g, ' ').trim().slice(0, 500) || null;
}

// --- বাল্ক অ্যাকশন — single approve/reject-এর concurrency-safe ফাংশনগুলোই
// পুনরায় ব্যবহার করে, যাতে ক্রেডিট-লজিক দুই জায়গায় আলাদাভাবে না লেখা হয়। ---
const BULK_MAX = 100;
function parseBulkIds(body) {
  const ids = Array.isArray(body.ids) ? body.ids : (body.ids ? [body.ids] : []);
  return [...new Set(ids.map((x) => parseInt(x, 10)).filter((x) => Number.isInteger(x) && x > 0))];
}

async function logBulkPaymentAction(req, actionType, label, succeeded, failed, ids) {
  try {
    await pool.query(
      `INSERT INTO admin_logs (admin_id, admin_username, action_type, details, ip_address) VALUES ($1,$2,$3,$4,$5)`,
      [req.session.user.id, req.session.user.username, actionType,
       `${label}: ${succeeded}টা সফল, ${failed}টা ব্যর্থ (আইডি: ${ids.join(',')})`, req.ip]
    );
  } catch (e) {
    console.error('admin_logs insert error:', e.message);
  }
}

router.post('/admin/payments/bulk-approve', isAdminForbidden, rbac.requirePermission('payments_approve'), requireRecentAdmin2FA, async (req, res) => {
  const cleanIds = parseBulkIds(req.body);
  if (cleanIds.length === 0) {
    return res.status(400).json({ success: false, error: req.t('payment_no_ids_selected') });
  }
  if (cleanIds.length > BULK_MAX) {
    return res.status(400).json({ success: false, error: req.t('payment_bulk_limit') });
  }
  const results = [];
  for (const id of cleanIds) {
    const r = await approvePaymentRequestById(id);
    results.push({ id, success: r.success });
  }
  const succeeded = results.filter((r) => r.success).length;
  const failed = results.length - succeeded;
  await logBulkPaymentAction(req, 'BULK_PAYMENT_APPROVE', 'বাল্ক পেমেন্ট অনুমোদন', succeeded, failed, cleanIds);
  res.json({ success: true, total: cleanIds.length, succeeded, failed, results });
});

router.post('/admin/payments/bulk-reject', isAdminForbidden, rbac.requirePermission('payments_reject'), requireRecentAdmin2FA, async (req, res) => {
  const cleanIds = parseBulkIds(req.body);
  if (cleanIds.length === 0) {
    return res.status(400).json({ success: false, error: req.t('payment_no_ids_selected') });
  }
  if (cleanIds.length > BULK_MAX) {
    return res.status(400).json({ success: false, error: req.t('payment_bulk_limit') });
  }
  const results = [];
  for (const id of cleanIds) {
    const r = await rejectPaymentRequestById(id);
    results.push({ id, success: r.success });
  }
  const succeeded = results.filter((r) => r.success).length;
  const failed = results.length - succeeded;
  const reason = rejectReason(req.body);
  await logBulkPaymentAction(req, 'BULK_PAYMENT_REJECT', 'বাল্ক পেমেন্ট বাতিল' + (reason ? ` (কারণ: ${reason})` : ''), succeeded, failed, cleanIds);
  res.json({ success: true, total: cleanIds.length, succeeded, failed, results });
});

// ---------------------------------------------------------------------------
// SSLCommerz গেটওয়ে রুট। commit bd8b1b2-এর rewrite এগুলো সম্পূর্ণ মুছে দিয়েছিল,
// যদিও services/sslcommerz.js আর middleware/csrf.js-এর CSRF-exemption রয়ে
// গিয়েছিল। ফলে গেটওয়ের success/fail/cancel/ipn কলব্যাক ৪০৪ পাচ্ছিল এবং অনলাইন
// ডিপোজিট কখনো ক্রেডিট হতো না। bd8b1b2~1 থেকে অপরিবর্তিত অবস্থায় ফেরানো হলো।
// ---------------------------------------------------------------------------
// একই টাকা দিয়ে সীমাহীন ক্রেডিট। এখন verification-এর tran_id অবশ্যই যে রিকোয়েস্টটা ক্রেডিট হচ্ছে
// তার gateway_tran_id-র সমান হতে হবে। গেটওয়ে tran_id না দিলে fail-closed (ক্রেডিট হবে না)।
function isVerificationForRequest(verification, request) {
  const returnedTran = verification && (verification.tran_id || verification.tranId);
  if (!returnedTran) return false;
  return String(returnedTran) === String(request.gateway_tran_id);
}

// গেটওয়ে স্পষ্টভাবে ব্যর্থ বললে তবেই rejected। অমিল বা অস্পষ্ট উত্তরে রো pending থাকে, যাতে IPN বা
// gatewayReconcile পরে আবার যাচাই করতে পারে।
const GATEWAY_FAILED_STATUSES = ['FAILED', 'CANCELLED', 'EXPIRED'];

function isExplicitGatewayFailure(verification, request) {
  return GATEWAY_FAILED_STATUSES.includes(String((verification && verification.status) || '').toUpperCase())
    && isVerificationForRequest(verification, request);
}

router.post('/sslcommerz/init', isAuth, requireFeature('deposit'), paymentLimiter, async (req, res) => {
  const wantBonus = req.body.want_bonus === 'yes';
  const amount = parseAmount(req.body.amount);
  const userId = req.session.user.id;

  const amountIssue = await depositRules.amountProblem(amount);
  if (amountIssue) {
    req.flash('error', depositRules.problemText(req, amountIssue));
    return res.redirect('/payment/deposit');
  }

  const tranId = `BET420${crypto.randomBytes(12).toString('hex')}`;

  // হাতে-দেওয়া ডিপোজিটের একই সীমা (দৈনিক সীমা ও অপেক্ষমাণ সংখ্যা), একই লকের ভেতরে
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const issue = await depositRules.lockAndCheckUser(client, userId, amount);
    if (issue) {
      await client.query('ROLLBACK');
      req.flash('error', depositRules.problemText(req, issue));
      return res.redirect('/payment/deposit');
    }
    await client.query(
      `INSERT INTO payment_requests (user_id, type, method, amount, status, want_bonus, gateway, gateway_tran_id)
       VALUES ($1, 'deposit', 'sslcommerz', $2, 'pending', $3, 'sslcommerz', $4)`,
      [userId, amount, wantBonus, tranId]
    );
    await client.query('COMMIT');
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    console.error('sslcommerz deposit create error:', err.message);
    req.flash('error', req.t('payment_generic_error'));
    return res.redirect('/payment/deposit');
  } finally {
    client.release();
  }

  try {

    const baseUrl = getBaseUrl(req);
    const gatewayUrl = await sslcommerz.initPayment({
      amount,
      tranId,
      customer: {
        name: req.session.user.username,
        email: req.session.user.email,
        phone: req.session.user.phone
      },
      baseUrl
    });

    res.redirect(gatewayUrl);
  } catch (err) {
    console.error('sslcommerz init error:', err.message);
    // গেটওয়ে সেশন শুরু করা যায়নি (timeout/network/config এরর) — উপরে ইতিমধ্যে ঢোকানো
    // pending রো-টা চিরস্থায়ীভাবে pending থেকে যাওয়ার বদলে rejected করে দেওয়া হচ্ছে,
    // নাহলে ইউজারের history/admin ড্যাশবোর্ডে একটা কখনো-সেটল-না-হওয়া রো থেকে যায়।
    await pool.query(
      `UPDATE payment_requests SET status='rejected', updated_at=NOW() WHERE gateway_tran_id=$1 AND status='pending'`,
      [tranId]
    ).catch((e) => console.error('sslcommerz init cleanup error:', e.message));
    req.flash('error', req.t('payment_gateway_init_failed'));
    res.redirect('/payment/deposit');
  }
});

// SSLCommerz পেমেন্ট সফল হলে ইউজারের ব্রাউজার এখানে রিডাইরেক্ট হয়ে আসে
router.post('/sslcommerz/success', as('callback'), async (req, res) => {
  const { tran_id, val_id } = req.body;
  let referralPending = null; // ইঞ্জিন client.release()-এর পরে চলে
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const result = await client.query(
      `SELECT * FROM payment_requests WHERE gateway_tran_id=$1 FOR UPDATE`, [tran_id]
    );
    const request = result.rows[0];

    if (!request) {
      await client.query('ROLLBACK');
      req.flash('error', req.t('payment_transaction_not_found'));
      return res.redirect('/payment/deposit');
    }
    if (request.status !== 'pending') {
      await client.query('ROLLBACK');
      return res.redirect('/payment/history'); // আগেই IPN দিয়ে ক্রেডিট হয়ে গেছে
    }

    const verification = await sslcommerz.validatePayment(val_id);
    const validStatus = verification.status === 'VALID' || verification.status === 'VALIDATED';
    // অঙ্ক তুলনা সবসময় স্টোর-কারেন্সির (BDT) মানের সাথে — currency_amount নয়।
    const amountMatches = paymentVerification.amountMatchesRequest(verification, request.amount);
    const tranMatches = isVerificationForRequest(verification, request);
    const currencyMatches = paymentVerification.isExpectedCurrency(verification);

    if (!validStatus || !amountMatches || !tranMatches || !currencyMatches) {
      const failed = isExplicitGatewayFailure(verification, request);
      await client.query(
        `UPDATE payment_requests SET status=$1, gateway_val_id=$2, gateway_response=$3, updated_at=NOW() WHERE id=$4`,
        [failed ? 'rejected' : 'pending', val_id, JSON.stringify(verification), request.id]
      );
      await client.query('COMMIT');
      if (failed) {
        req.flash('error', req.t('payment_failed'));
        return res.redirect('/payment/deposit');
      }
      req.flash('success', req.t('payment_verification_pending'));
      return res.redirect('/payment/history');
    }

    await client.query(
      `UPDATE payment_requests SET gateway_val_id=$1, gateway_response=$2 WHERE id=$3`,
      [val_id, JSON.stringify(verification), request.id]
    );
    await creditApprovedDeposit(client, request);
    await client.query('COMMIT');
    referralPending = { userId: request.user_id, depositId: request.id };

    if (req.session.user) {
      const u = await pool.query('SELECT coins FROM users WHERE id=$1', [request.user_id]);
      req.session.user.coins = u.rows[0].coins;
    }
    req.flash('success', req.t('payment_deposit_success_amount').replace('{value}', request.amount));
    res.redirect('/payment/history');
  } catch (err) {
    await client.query('ROLLBACK');
    console.error('sslcommerz success error:', err.message);
    req.flash('error', req.t('payment_error_contact_support'));
    res.redirect('/payment/deposit');
  } finally {
    client.release();
    if (referralPending) await referralAfterDepositCommit(referralPending.userId, referralPending.depositId);
  }
});

// fail/cancel কলব্যাক দুটো CSRF-এক্সেম্পট (middleware/csrf.js) এবং /success ও /ipn-এর মতো গেটওয়ে ভ্যালিডেশনও
// করে না — আগে শুধু tran_id মিললেই pending রিকোয়েস্ট rejected করে দিত। এখন দুই স্তরের যাচাই: ১) লগইন করা
// ইউজারের নিজের রিকোয়েস্ট হলে সরাসরি বাতিল করা যায় (user_id দিয়ে স্কোপড), ২) সেশন না থাকলে (গেটওয়ে সরাসরি
// সার্ভার-টু-সার্ভার পোস্ট করলে) গেটওয়েতে ভ্যালিডেট করে নিশ্চিত হওয়া হয় যে পেমেন্টটা আসলেই সফল হয়নি — তবেই
// rejected করা হয়।
async function rejectPendingGatewayRequest(req, tranId) {
  if (!tranId) return false;

  const sessionUserId = req.session && req.session.user ? req.session.user.id : null;
  if (sessionUserId) {
    const scoped = await pool.query(
      `UPDATE payment_requests SET status='rejected', updated_at=NOW()
       WHERE gateway_tran_id=$1 AND status='pending' AND user_id=$2`,
      [tranId, sessionUserId]
    );
    return scoped.rowCount > 0;
  }

  const existing = await pool.query(
    `SELECT id FROM payment_requests WHERE gateway_tran_id=$1 AND status='pending'`,
    [tranId]
  );
  if (!existing.rows[0]) return false;

  // সেশন নেই — গেটওয়ের কাছে যাচাই না করে কিছুতেই স্ট্যাটাস বদলানো হবে না।
  let verification = null;
  try {
    verification = await sslcommerz.validateByTransactionId(tranId);
  } catch (e) {
    console.error('sslcommerz fail/cancel validation error:', e.message);
    return false;
  }
  const paidStatus = verification && (verification.status === 'VALID' || verification.status === 'VALIDATED');
  if (paidStatus) return false; // আসলে পেমেন্ট সফল — /ipn এটাকে ক্রেডিট করবে, এখানে হাত দেওয়া যাবে না

  const updated = await pool.query(
    `UPDATE payment_requests SET status='rejected', gateway_response=$2, updated_at=NOW()
     WHERE gateway_tran_id=$1 AND status='pending'`,
    [tranId, JSON.stringify(verification || {})]
  );
  return updated.rowCount > 0;
}

router.post('/sslcommerz/fail', as('callback'), async (req, res) => {
  try {
    await rejectPendingGatewayRequest(req, req.body.tran_id);
  } catch (e) { console.error('sslcommerz fail error:', e.message); }
  req.flash('error', req.t('payment_failed'));
  res.redirect('/payment/deposit');
});

router.post('/sslcommerz/cancel', as('callback'), async (req, res) => {
  try {
    await rejectPendingGatewayRequest(req, req.body.tran_id);
  } catch (e) { console.error('sslcommerz cancel error:', e.message); }
  req.flash('error', req.t('payment_cancelled'));
  res.redirect('/payment/deposit');
});

// সার্ভার-টু-সার্ভার IPN — ব্যাকআপ হিসেবে, যদি ইউজারের ব্রাউজার success_url এ ফিরে না আসে
router.post('/sslcommerz/ipn', as('callback'), async (req, res) => {
  const { tran_id, val_id } = req.body;
  let credited = false;
  let referralPending = null; // ইঞ্জিন client.release()-এর পরে চলে
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const result = await client.query(
      `SELECT * FROM payment_requests WHERE gateway_tran_id=$1 FOR UPDATE`, [tran_id]
    );
    const request = result.rows[0];
    if (!request || request.status !== 'pending') {
      await client.query('ROLLBACK');
      return res.sendStatus(200);
    }

    const verification = await sslcommerz.validatePayment(val_id);
    const validStatus = verification.status === 'VALID' || verification.status === 'VALIDATED';
    // অঙ্ক তুলনা সবসময় স্টোর-কারেন্সির (BDT) মানের সাথে — currency_amount নয়।
    const amountMatches = paymentVerification.amountMatchesRequest(verification, request.amount);
    const tranMatches = isVerificationForRequest(verification, request);
    const currencyMatches = paymentVerification.isExpectedCurrency(verification);

    if (validStatus && amountMatches && tranMatches && currencyMatches) {
      await client.query(
        `UPDATE payment_requests SET gateway_val_id=$1, gateway_response=$2 WHERE id=$3`,
        [val_id, JSON.stringify(verification), request.id]
      );
      await creditApprovedDeposit(client, request);
      credited = true;
    } else if (isExplicitGatewayFailure(verification, request)) {
      await client.query(
        `UPDATE payment_requests SET status='rejected', gateway_val_id=$1, gateway_response=$2, updated_at=NOW() WHERE id=$3`,
        [val_id, JSON.stringify(verification), request.id]
      );
    }
    await client.query('COMMIT');
    if (credited) referralPending = { userId: request.user_id, depositId: request.id };
    res.sendStatus(200);
  } catch (err) {
    await client.query('ROLLBACK');
    console.error('sslcommerz ipn error:', err.message);
    // IPN হলো ব্রাউজার success_url-এ ফিরে না এলে ব্যাকআপ ডেলিভারি পথ (উপরের কমেন্ট দ্রষ্টব্য)।
    // আগে এখানে সবসময় 200 রিটার্ন হতো — অভ্যন্তরীণ ব্যর্থতাতেও (DB এরর, গেটওয়ে timeout) —
    // ফলে SSLCommerz সেটাকে "ডেলিভারড" ধরে নিয়ে আর রিট্রাই করত না, আর যে ডিপোজিট আসলে
    // সফল হয়েছিল সেটা চিরস্থায়ীভাবে pending থেকে যেতে পারত। এখন শুধু "কিছু করার নেই"
    // কেসগুলোতেই (রিকোয়েস্ট নেই / ইতিমধ্যে প্রসেসড — try ব্লকের প্রথম দিকে) 200 যায়;
    // সত্যিকারের অভ্যন্তরীণ ব্যর্থতায় 500 যায় যাতে গেটওয়ে তার নিজস্ব রিট্রাই নীতি অনুযায়ী আবার পাঠায়।
    res.sendStatus(500);
  } finally {
    client.release();
    if (referralPending) await referralAfterDepositCommit(referralPending.userId, referralPending.depositId);
  }
});

// স্বাক্ষর-যাচাইসহ বৈধ রুট: POST /wallet-callback/:provider (routes/walletCallback.js)।

/** সামনের Rust সার্ভার IPN-এ ডিপোজিট জমা করেছে (server-rs/src/gateway.rs) */
async function gatewayPaid(id) {
  const d = (await pool.query("SELECT user_id FROM payment_requests WHERE id = $1 AND type = 'deposit' AND status = 'approved'", [id])).rows[0];
  if (d) await referralAfterDepositCommit(d.user_id, id);
}

router.creditApprovedDeposit = creditApprovedDeposit;
// SMS মিলিয়ে ডিপোজিট: ফোন, নাম্বার, সীমা, চালু/বন্ধ
router.use(require('./smsAdmin'));

module.exports = router;
router.depositRequested = depositRequested;
router.withdrawRequested = withdrawRequested;
module.exports.creditApprovedDeposit = creditApprovedDeposit;
module.exports.reviewed = reviewed;
module.exports.gatewayPaid = gatewayPaid;
module.exports.approvePaymentRequestById = approvePaymentRequestById;
module.exports.rejectPaymentRequestById = rejectPaymentRequestById;
