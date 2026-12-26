// routes/adminTelegram.js
// ---------------------------------------------------------------------------
// Admin → Telegram Integration সেটিংস পেজ।
//
// নিরাপত্তা স্তরগুলো:
//  • isAdmin — app.js-এ মাউন্ট করার সময় বসানো (routes/admin.js-এর মতোই প্রথম গেট)
//  • rbac.requirePermission('settings_view' / 'settings_edit') — সূক্ষ্ম RBAC স্তর
//  • CSRF — middleware/csrf.js পুরো অ্যাপে গ্লোবাল; admin layout প্রতিটা form/fetch-এ
//    টোকেন বসিয়ে দেয়, তাই আলাদা কিছু করতে হয় না (এই রুটগুলো কোনো exempt প্রিফিক্সে পড়ে না)
//  • rate limit — টেস্ট/সেভ এন্ডপয়েন্টে আলাদা কড়া সীমা (Telegram API abuse ঠেকাতে)
//  • Audit — প্রতিটা mutation admin_logs + audit_logs দুই জায়গাতেই লেখা হয়
//
// Bot token কখনো response/view/লগে যায় না — শুধু masked hint দেখানো হয়।
// ---------------------------------------------------------------------------

const express = require('express');
const router = express.Router();
const { rateLimit } = require('express-rate-limit');

const { pool } = require('../db');
const rbac = require('../services/rbac');
const { isAdmin } = require('../middleware/auth');
const { requireAdmin2FA } = require('../middleware/requireAdmin2FA');
const { notifySecurityEvent } = require('../services/telegramNotifications');

// নিরাপত্তা অ্যালার্ট কোথায় যাবে (chat id) আর কোন বট পাঠাবে (token) — এগুলো বদলানো মানে
// মালিকের কাছে আর কোনো অ্যালার্ট না পৌঁছানো। তাই প্রতিবার নতুন 2FA কোড লাগে, আর
// বদলানোর *আগেই* পুরনো চ্যাটে জানানো হয় (সর্বোচ্চ ৩ সেকেন্ড অপেক্ষা — Telegram ধীর
// হলেও সেভ আটকায় না)।
const telegram2FA = (action) => requireAdmin2FA({ action, redirectTo: '/admin/telegram' });
async function alertBeforeChange(req, title) {
  const user = req.session && req.session.user;
  const send = notifySecurityEvent({
    icon: '📵', title,
    actor: user ? { id: user.id, username: user.username } : null,
    ip: req.ip
  });
  await Promise.race([send, new Promise((r) => setTimeout(r, 3000))]).catch(() => {});
}
const RateLimitStore = require('../services/rateLimitStore');
const { logAdminAction, logEvent: logAuditEvent } = require('../services/auditLog');
const telegramConfig = require('../services/telegramConfig');
const { notifyTelegram } = require('../services/telegramNotify');
const { registerWebhook } = require('../services/telegramWebhookSetup');
const { tr } = require('../utils/i18n');

// Telegram API-তে বাইরের কল যায় এমন রুটে (test/test-notification) কড়া সীমা
const telegramTestLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  max: 20,
  standardHeaders: true,
  legacyHeaders: false,
  message: (req) => tr(req, 'admin_rate_limited_test'),
  store: new RateLimitStore('rl:tgtest:'),
  handler: (req, res) => res.status(429).json({ success: false, error: tr(req, 'admin_rate_limited_test') })
});

const telegramSaveLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  max: 40,
  standardHeaders: true,
  legacyHeaders: false,
  message: (req) => tr(req, 'admin_rate_limited_save'),
  store: new RateLimitStore('rl:tgsave:')
});

// ফর্মে লুকানো ঘর আর টিক-ঘর/বোতামের নাম এক, তাই দুটোই আসে: শেষেরটাই ব্যবহারকারীর
const last = (v) => (Array.isArray(v) ? v[v.length - 1] : v);
function actorOf(req) {
  return {
    id: req.session && req.session.user ? req.session.user.id : null,
    username: req.session && req.session.user ? req.session.user.username : 'UNKNOWN'
  };
}

/** admin_logs + audit_logs — দুটোর কোনোটাই মূল অ্যাকশনকে ব্লক/ব্যর্থ করে না */
async function audit(req, { actionType, details, action, riskLevel = 'medium', status = 'success', meta = {} }) {
  const actor = actorOf(req);
  try {
    await logAdminAction(actor.id, actor.username, actionType, details, req.ip);
  } catch (e) {
    console.error('adminTelegram logAdminAction error:', e.message);
  }
  logAuditEvent({
    req, actorType: 'admin', actorId: actor.id, actorUsername: actor.username,
    action, category: 'settings', status, riskLevel, details: meta
  }).catch(e => console.error(`adminTelegram logAuditEvent (${action}) error:`, e.message));
}

// বট বদলালে নতুন বটে webhook না বসালে তার বাটন/রিপ্লাই সার্ভারে পৌঁছায় না
function reregisterWebhook() {
  if (process.env.NODE_ENV === 'test') return;
  registerWebhook().then((r) => { if (!r.ok) console.warn('Telegram webhook রেজিস্টার হয়নি:', r.description); });
}

// ==================== পেজ ====================
router.get('/', rbac.requirePermission('settings_view'), async (req, res) => {
  try {
    const status = await telegramConfig.getStatus();
    res.render('admin/telegram', {
      status,
      categoryLabels: telegramConfig.CATEGORY_LABELS,
      categories: telegramConfig.CATEGORIES,
      saved: req.query.saved === '1',
      saveError: req.query.error ? String(req.query.error) : ''
    });
  } catch (err) {
    console.error('Telegram settings load error:', err && err.stack ? err.stack : err);
    res.render('admin/telegram', { loadError: true,
      status: {
        enabled: false, chatId: null, categories: telegramConfig.DEFAULT_CATEGORIES, tokenSet: false,
        tokenMasked: '', tokenSource: 'none', chatIdSource: 'none', ready: false, active: false,
        encryptionAvailable: telegramConfig.isEncryptionAvailable(), webhookSecretSet: false, configuredInDb: false
      },
      categoryLabels: telegramConfig.CATEGORY_LABELS,
      categories: telegramConfig.CATEGORIES,
      saved: false,
      saveError: 'সেটিংস লোড করা যায়নি।'
    });
  }
});

// ==================== নিজের Telegram অ্যাকাউন্ট যুক্ত করা ====================
// প্রত্যেক অ্যাডমিন শুধু নিজের অ্যাকাউন্টে বসাতে পারে (অন্যের হয়ে নয়), তাই settings_* অনুমতি লাগে না; বদলাতে 2FA লাগে।
// Telegram-এর পেমেন্ট বাটন এই সংযোগ ও ওই অ্যাডমিনের payments_* অনুমতি দেখে (services/telegramAdmin.js)।
router.get('/my-link', isAdmin, async (req, res) => {
  res.set('Cache-Control', 'no-store, private');
  try {
    const r = await pool.query('SELECT telegram_user_id FROM users WHERE id = $1', [req.session.user.id]);
    res.render('admin/telegram-link', { current: r.rows[0] && r.rows[0].telegram_user_id ? String(r.rows[0].telegram_user_id) : '' });
  } catch (err) {
    console.error('telegram link load error:', err.message);
    req.flash('error', req.t('common_server_error_short'));
    res.redirect('/admin');
  }
});

router.post('/my-link', isAdmin, telegramSaveLimiter, ...requireAdmin2FA({ action: 'TELEGRAM_ACCOUNT_LINK', redirectTo: '/admin/telegram/my-link' }), async (req, res) => {
  const back = '/admin/telegram/my-link';
  try {
    const raw = typeof req.body.telegram_user_id === 'string' ? req.body.telegram_user_id.trim() : '';
    if (raw && !/^[1-9]\d{4,14}$/.test(raw)) { req.flash('error', req.t('tg_link_invalid')); return res.redirect(back); }
    await pool.query('UPDATE users SET telegram_user_id = $1 WHERE id = $2', [raw || null, req.session.user.id]);
    await audit(req, {
      actionType: 'TELEGRAM_ACCOUNT_LINK', details: raw ? `Telegram ID ${raw} যুক্ত` : 'Telegram ID সরানো',
      action: raw ? 'TELEGRAM_ACCOUNT_LINKED' : 'TELEGRAM_ACCOUNT_UNLINKED', riskLevel: 'high', meta: { telegramUserId: raw || null }
    });
    await alertBeforeChange(req, raw ? `অ্যাডমিন নিজের Telegram ID যুক্ত করেছে: ${raw}` : 'অ্যাডমিন নিজের Telegram ID সরিয়েছে');
    req.flash('success', req.t('tg_link_saved'));
  } catch (err) {
    if (err.code === '23505') req.flash('error', req.t('tg_link_taken'));
    else { console.error('telegram link save error:', err.message); req.flash('error', req.t('common_server_error_short')); }
  }
  return res.redirect(back);
});

// JSON স্ট্যাটাস (পেজের auto-refresh ব্যাজের জন্য) — টোকেন কখনো এখানে থাকে না
router.get('/status', rbac.requirePermission('settings_view'), async (req, res) => {
  try {
    res.json({ success: true, status: await telegramConfig.getStatus() });
  } catch (err) {
    res.status(500).json({ success: false, error: req.t('admin_status_load_failed') });
  }
});

// ==================== সেটিংস সেভ (chat id + notification টগল) ====================
router.post('/settings', telegramSaveLimiter, rbac.requirePermission('settings_edit'), ...telegram2FA('TELEGRAM_SETTINGS_UPDATE'), async (req, res) => {
  try {
    const rawChatId = req.body.chat_id === undefined || req.body.chat_id === null ? '' : String(req.body.chat_id).trim();
    if (rawChatId && !telegramConfig.isValidChatId(rawChatId)) {
      return res.redirect('/admin/telegram?error=' + encodeURIComponent(req.t('admin_chat_id_invalid')));
    }

    const enabled = ['true', 'on', '1'].includes(String(last(req.body.enabled)).toLowerCase());
    const categories = telegramConfig.normalizeCategories(req.body.categories || {});

    await alertBeforeChange(req, 'Telegram নোটিফিকেশন সেটিংস (chat id / চালু-বন্ধ / ক্যাটাগরি) বদলানো হচ্ছে');
    const { changed } = await telegramConfig.saveConfig(
      { enabled, chatId: rawChatId || null, categories },
      actorOf(req)
    );

    await audit(req, {
      actionType: 'TELEGRAM_SETTINGS_UPDATE',
      details: `Telegram ইন্টিগ্রেশন সেটিংস পরিবর্তন (${changed.join(', ') || 'কোনো পরিবর্তন নেই'})`,
      action: 'TELEGRAM_SETTINGS_CHANGED',
      riskLevel: 'medium',
      meta: { changed, enabled, categories, chatIdSet: !!rawChatId }
    });

    return res.redirect('/admin/telegram?saved=1');
  } catch (err) {
    console.error('Telegram settings save error:', err && err.stack ? err.stack : err);
    if (!res.headersSent) return res.redirect('/admin/telegram?error=' + encodeURIComponent(req.t('admin_settings_save_failed')));
  }
});

// ==================== Bot token সেট/রোটেট/ক্লিয়ার ====================
router.post('/token', telegramSaveLimiter, rbac.requirePermission('settings_edit'), ...telegram2FA('TELEGRAM_TOKEN_UPDATE'), async (req, res) => {
  try {
    const action = String(last(req.body.action) || 'set');

    if (action === 'clear') {
      await alertBeforeChange(req, 'Telegram বট টোকেন মুছে ফেলা হচ্ছে');
      await telegramConfig.saveConfig({ botToken: null }, actorOf(req));
      reregisterWebhook();
      await audit(req, {
        actionType: 'TELEGRAM_TOKEN_CLEARED',
        details: 'Telegram bot token ডাটাবেস থেকে মুছে ফেলা হয়েছে (.env ফলব্যাক সক্রিয়)',
        action: 'TELEGRAM_TOKEN_CLEARED',
        riskLevel: 'high'
      });
      return res.redirect('/admin/telegram?saved=1');
    }

    const token = String(req.body.bot_token || '').trim();
    if (!telegramConfig.isValidBotToken(token)) {
      return res.redirect('/admin/telegram?error=' + encodeURIComponent(req.t('admin_bot_token_format_invalid')));
    }
    if (!telegramConfig.isEncryptionAvailable()) {
      return res.redirect('/admin/telegram?error=' + encodeURIComponent(req.t('admin_encryption_key_missing')));
    }

    await alertBeforeChange(req, 'Telegram বট টোকেন বদলানো হচ্ছে');
    await telegramConfig.saveConfig({ botToken: token }, actorOf(req));
    reregisterWebhook();

    // লগে কখনো পুরো টোকেন যায় না — শুধু masked hint
    await audit(req, {
      actionType: 'TELEGRAM_TOKEN_ROTATED',
      details: `Telegram bot token পরিবর্তন করা হয়েছে (${telegramConfig.maskToken(token)})`,
      action: 'TELEGRAM_TOKEN_ROTATED',
      riskLevel: 'high',
      meta: { tokenHint: telegramConfig.maskToken(token) }
    });

    return res.redirect('/admin/telegram?saved=1');
  } catch (err) {
    console.error('Telegram token save error:', err && err.stack ? err.stack : err);
    if (!res.headersSent) return res.redirect('/admin/telegram?error=' + encodeURIComponent(req.t('admin_token_save_failed')));
  }
});

// ==================== কানেকশন টেস্ট (getMe, ঐচ্ছিকভাবে টেস্ট মেসেজ) ====================
router.post('/test', telegramTestLimiter, rbac.requirePermission('settings_edit'), async (req, res) => {
  try {
    const sendMessage = req.body.send_message === true || ['true', 'on', '1'].includes(String(req.body.send_message).toLowerCase());
    const result = await telegramConfig.testConnection({ sendMessage });

    await telegramConfig.recordTestResult({
      status: result.success ? 'success' : 'failure',
      error: result.success ? null : result.error,
      botUsername: result.botUsername || null
    });

    await audit(req, {
      actionType: 'TELEGRAM_CONNECTION_TEST',
      details: `Telegram কানেকশন টেস্ট: ${result.success ? 'সফল' : 'ব্যর্থ'}${result.error ? ' — ' + result.error : ''}`,
      action: 'TELEGRAM_CONNECTION_TESTED',
      status: result.success ? 'success' : 'failure',
      riskLevel: 'low',
      meta: { sendMessage, botUsername: result.botUsername || null, error: result.error || null }
    });

    const status = await telegramConfig.getStatus();
    return res.status(result.success ? 200 : 400).json({ ...result, status });
  } catch (err) {
    console.error('Telegram test error:', err && err.stack ? err.stack : err);
    return res.status(500).json({ success: false, error: req.t('admin_test_run_failed') });
  }
});

// ==================== টেস্ট নোটিফিকেশন (আসল notifyTelegram ফ্লো দিয়ে) ====================
// এটা testConnection()-এর মতো সরাসরি API কল না — enabled/category গেটসহ পুরো
// প্রোডাকশন নোটিফিকেশন পাথ ব্যবহার করে, তাই টগলগুলো আসলেই কাজ করছে কিনা যাচাই হয়।
router.post('/test-notification', telegramTestLimiter, rbac.requirePermission('settings_edit'), async (req, res) => {
  try {
    const category = telegramConfig.CATEGORIES.includes(String(req.body.category)) ? String(req.body.category) : null;
    const actor = actorOf(req);
    const result = await notifyTelegram(
      `🧪 <b>Bet420 Admin — টেস্ট নোটিফিকেশন</b>\nপাঠিয়েছেন: ${actor.username}${category ? `\nক্যাটাগরি: ${telegramConfig.CATEGORY_LABELS[category]}` : ''}`,
      { category }
    );

    const reasonText = {
      disabled: 'ইন্টিগ্রেশন বন্ধ আছে।',
      not_configured: 'Bot token বা Chat ID সেট করা নেই।',
      category_disabled: 'এই ক্যাটাগরির নোটিফিকেশন বন্ধ আছে।',
      api_error: req.t('admin_telegram_api_rejected'),
      network_error: req.t('admin_telegram_api_unreachable'),
      config_error: req.t('admin_config_load_failed')
    };

    await audit(req, {
      actionType: 'TELEGRAM_TEST_NOTIFICATION',
      details: `Telegram টেস্ট নোটিফিকেশন (${category || 'general'}): ${result.sent ? 'পাঠানো হয়েছে' : 'পাঠানো হয়নি — ' + (result.reason || 'unknown')}`,
      action: 'TELEGRAM_TEST_NOTIFICATION_SENT',
      status: result.sent ? 'success' : 'failure',
      riskLevel: 'low',
      meta: { category, sent: result.sent, reason: result.reason || null }
    });

    if (result.sent) return res.json({ success: true, message: req.t('admin_test_notification_sent') });
    return res.status(400).json({ success: false, error: reasonText[result.reason] || req.t('admin_notification_send_failed'), reason: result.reason });
  } catch (err) {
    console.error('Telegram test notification error:', err && err.stack ? err.stack : err);
    return res.status(500).json({ success: false, error: req.t('admin_test_notification_failed') });
  }
});

module.exports = router;
