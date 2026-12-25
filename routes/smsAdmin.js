// routes/smsAdmin.js
// অ্যাডমিন → পেমেন্ট মেথড → SMS ডিপোজিট (docs/SMS_DEPOSIT.md)। routes/payment.js-এর /payment/admin-এর নিচে।
// অটো চালু করে বা টাকার হিসাব বদলায় এমন সব কাজে নতুন 2FA কোড; বন্ধ করতে লাগে না। প্রতিটা বদল অডিট লগে ও Telegram-এ।
const express = require('express');
const { isAdminForbidden } = require('../middleware/auth');
const { requireAdmin2FA } = require('../middleware/requireAdmin2FA');
const rbac = require('../services/rbac');
const { logEvent } = require('../services/auditLog');
const { notifySecurityEvent } = require('../services/telegramNotifications');
const { publicMessage } = require('../utils/safeError');
const admin = require('../services/smsDeposit/admin');
const devices = require('../services/smsDeposit/devices');
const health = require('../services/smsDeposit/health');
const ledger = require('../services/smsDeposit/ledger');
const config = require('../services/smsDeposit/config');

const router = express.Router();
const PAGE = '/payment/admin/sms-deposit';
const fa = (action) => requireAdmin2FA({ action, redirectTo: PAGE });

async function showPage(req, res, extra = {}) {
  res.set('Cache-Control', 'no-store');
  try {
    res.render('admin/sms-deposit', { user: req.session.user, data: await admin.pageData(), health: await health.overview(), pairCode: null, ...extra });
  } catch (e) {
    console.error('sms deposit page error:', e.message);
    res.status(500).render('error', { user: req.session.user, message: req.t('payment_generic_error') });
  }
}

/** fn-এর ফেরত দেওয়া details অডিটে যায়; গোপন কী বা কোড কখনো নয় */
const act = (action, title, fn) => async (req, res) => {
  const actor = { id: req.session.user.id, username: req.session.user.username };
  try {
    const details = await fn(req, actor.id);
    await logEvent({
      req, actorType: 'admin', actorId: actor.id, actorUsername: actor.username, action, category: 'financial', riskLevel: 'high',
      details: { ...details, secondFactor: req.adminSecondFactor ? req.adminSecondFactor.method : null }
    });
    notifySecurityEvent({ icon: '📩', title, actor, ip: req.ip, fields: Object.entries(details).map(([k, v]) => [k, typeof v === 'object' ? JSON.stringify(v) : v]) }).catch(() => {});
    req.flash('success', req.t('smsd_saved'));
  } catch (e) {
    console.error(`${action} error:`, e.message);
    req.flash('error', publicMessage(e, req.t('payment_generic_error')));
  }
  res.redirect(PAGE);
};

router.get('/admin/sms-deposit', isAdminForbidden, rbac.requirePermission('sms_deposit_manage'), (req, res) => showPage(req, res));

/** পাতা খোলা থাকলে শুধু "ফোনের অবস্থা" অংশটা বারবার আনা হয় (public/js/views/sms-health.js); একবার দেখানো কোড তাই পাতায় থেকে যায় */
router.get('/admin/sms-deposit/status', isAdminForbidden, rbac.requirePermission('sms_deposit_manage'), async (req, res) => {
  res.set('Cache-Control', 'no-store');
  try {
    res.render('admin/partials/sms-health', { health: await health.overview() });
  } catch (e) {
    console.error('sms health error:', e.message);
    res.status(500).end();
  }
});

router.post('/admin/sms-deposit/pair-code', isAdminForbidden, rbac.requirePermission('sms_deposit_manage'), ...fa('SMS_PAIR_CODE'), async (req, res) => {
  try {
    const out = await devices.createPairCode(req.body.device_name, req.session.user.id);
    await logEvent({ req, actorType: 'admin', actorId: req.session.user.id, actorUsername: req.session.user.username, action: 'SMS_PAIR_CODE_CREATED', category: 'security', riskLevel: 'high', details: { device: out.name } });
    return showPage(req, res, { pairCode: out }); // কোড একবারই দেখা যায়; কোথাও জমা থাকে না
  } catch (e) {
    console.error('sms pair code error:', e.message);
    req.flash('error', publicMessage(e, req.t('payment_generic_error')));
    return res.redirect(PAGE);
  }
});

router.post('/admin/sms-deposit/gate-pin', isAdminForbidden, rbac.requirePermission('sms_deposit_manage'), ...fa('SMS_GATE_PIN'), act('SMS_GATE_PIN_SET', 'অনুবাদ অ্যাপের গেট পিন বদলানো হয়েছে', async (req) => {
  await config.setGatePin(req.body.pin, req.session.user.id);
  return { note: 'পিন বদলানো হয়েছে (পিন লগে নেই)' };
}));

router.post('/admin/sms-deposit/stop-all', isAdminForbidden, rbac.requirePermission('sms_deposit_manage'), act('SMS_AUTO_STOP_ALL', 'SMS ডিপোজিট: সব অটো বন্ধ', async () => ({ stopped: await admin.stopAll() })));

router.post('/admin/sms-deposit/devices/:id/revoke', isAdminForbidden, rbac.requirePermission('sms_deposit_manage'), act('SMS_DEVICE_REVOKED', 'পেমেন্ট ফোন বাতিল', async (req, by) => {
  const d = await devices.revoke(admin.num(req.params.id), by);
  return { deviceId: d.id, device: d.name };
}));

router.post('/admin/sms-deposit/accounts', isAdminForbidden, rbac.requirePermission('sms_deposit_manage'), ...fa('SMS_ACCOUNT_SAVE'), act('SMS_ACCOUNT_SAVED', 'SMS ডিপোজিট: SIM-এর সাথে নাম্বার জোড়া', async (req, by) => {
  const { account, device, linked } = await admin.saveAccount(req.body, by);
  await require('../services/smsDeposit/match').afterSms(linked, null); // জোড়ার আগেই আসা SMS-এর ডিপোজিট
  return { account: ledger.label(account), device };
}));

router.post('/admin/sms-deposit/accounts/:id/off', isAdminForbidden, rbac.requirePermission('sms_deposit_manage'), act('SMS_ACCOUNT_OFF', 'SMS ডিপোজিট: একটা নাম্বারে অটো বন্ধ', async (req) => {
  const a = await admin.setMode(req.params.id, 'off');
  return { account: ledger.label(a), before: a.before, after: a.mode };
}));

router.post('/admin/sms-deposit/accounts/:id/mode', isAdminForbidden, rbac.requirePermission('sms_deposit_manage'), ...fa('SMS_ACCOUNT_MODE'), act('SMS_ACCOUNT_MODE', 'SMS ডিপোজিট: নাম্বারের অবস্থা বদল', async (req) => {
  const a = await admin.setMode(req.params.id, String(req.body.mode || ''));
  return { account: ledger.label(a), before: a.before, after: a.mode };
}));

router.post('/admin/sms-deposit/accounts/:id/balance', isAdminForbidden, rbac.requirePermission('sms_deposit_manage'), ...fa('SMS_ACCOUNT_BALANCE'), act('SMS_ACCOUNT_BALANCE', 'SMS ডিপোজিট: ব্যালেন্স বসানো', async (req) => {
  const r = await ledger.setBalance(admin.num(req.params.id), req.body.balance);
  return { account: ledger.label(r.account), before: r.before, after: r.after };
}));

router.post('/admin/sms-deposit/accounts/:id/remove', isAdminForbidden, rbac.requirePermission('sms_deposit_manage'), act('SMS_ACCOUNT_REMOVED', 'SMS ডিপোজিট: নাম্বার সরানো', async (req) => ({ account: ledger.label(await admin.removeAccount(req.params.id)) })));

router.post('/admin/sms-deposit/limits', isAdminForbidden, rbac.requirePermission('sms_deposit_manage'), ...fa('SMS_LIMITS'), act('SMS_LIMITS_CHANGED', 'SMS ডিপোজিট: অটো-সীমা বদল', async (req, by) => config.saveLimits(req.body, by)));

router.post('/admin/sms-deposit/senders', isAdminForbidden, rbac.requirePermission('sms_deposit_manage'), ...fa('SMS_SENDERS'), act('SMS_SENDERS_CHANGED', 'SMS ডিপোজিট: অফিসিয়াল sender বদল', async (req, by) => config.saveSenders(req.body, by)));

router.post('/admin/sms-deposit/formats/confirm', isAdminForbidden, rbac.requirePermission('sms_deposit_manage'), ...fa('SMS_FORMAT_CONFIRM'), act('SMS_FORMAT_CONFIRMED', 'SMS ডিপোজিট: ফরম্যাট নিশ্চিত', async (req, by) => ({ format: await config.confirmFormat(req.body.format_key, req.body.record_id, by) })));

router.post('/admin/sms-deposit/formats/unconfirm', isAdminForbidden, rbac.requirePermission('sms_deposit_manage'), act('SMS_FORMAT_UNCONFIRMED', 'SMS ডিপোজিট: ফরম্যাটের নিশ্চিতকরণ তুলে নেওয়া', async (req) => {
  const key = String(req.body.format_key || '').slice(0, 60);
  await config.unconfirmFormat(key);
  return { format: key };
}));

module.exports = router;
