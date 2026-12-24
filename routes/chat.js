const express = require('express');
const router = express.Router();
const path = require('path');
const { pool } = require('../db');
const { requireFeature } = require('../middleware/featureGate');
const multer = require('multer');
const { uploadsDisabled } = require('../middleware/uploadsDisabled');
const { notifyUserSeen, notifyAdminsSeen, notifySupportStatus, emitUserSupportMessage } = require('../services/socket');
const { createLimiter } = require('../middleware/rateLimitFactory');
const supportReports = require('../services/supportReports');


const isAuth = (req, res, next) => {
  if (req.session.user) return next();
  res.redirect('/login');
};

// এখন প্রতিটা রিকোয়েস্টে DB থেকে বর্তমান role যাচাই করা হয় (middleware/auth.js-এর isAdmin-এর একই প্যাটার্ন),
// এই রাউটারের সব admin এন্ডপয়েন্ট AJAX/JSON হওয়ায় আগের মতোই JSON 403 রেসপন্স রাখা হয়েছে।
const rbac = require('../services/rbac');
const { today: businessToday, sqlBusinessDate, sqlTimezone } = require('../utils/businessTime');

// chat admin route-এ support_view permission লাগে (super_admin সবসময় পায়)।
const { pickFields } = require('../utils/pickFields');
const publicMessage = pickFields(['id', 'sender_id', 'receiver_id', 'message', 'is_admin', 'is_read', 'is_bot', 'file_url', 'file_type', 'created_at']);
const conversationRow = pickFields(['id', 'username', 'support_status', 'last_message', 'last_message_time', 'last_file_url', 'last_is_admin', 'unread_count']);
const requireSupportView = rbac.requirePermission('support_view');

const isAdmin = async (req, res, next) => {
  if (!req.session || !req.session.user) {
    return res.status(403).send('Access denied');
  }
  try {
    const result = await pool.query(
      'SELECT role, is_banned, deleted_at FROM users WHERE id = $1', [req.session.user.id]
    );
    const row = result.rows[0];
    const currentRole = row && row.role;
    // middleware/auth.js-এর মতোই ban/deleted state যাচাই।
    if (row && (row.is_banned || row.deleted_at)) {
      req.session.destroy(() => {});
      return res.status(403).send('Access denied');
    }
    if (currentRole !== 'admin') {
      req.session.destroy(() => {});
      return res.status(403).send('Access denied');
    }
    req.session.user.role = currentRole;
    return require('../services/dbContext').runAs('staff', () => next());
  } catch (err) {
    console.error('chat isAdmin role check error:', err.message);
    return res.status(403).send('Access denied');
  }
};

// ==================== ফাইল আপলোড: শুধু নির্দিষ্ট image/video ফরম্যাট ====================
// একটা কথোপকথনে সর্বোচ্চ কতগুলো মেসেজ ফেরত যাবে (সবচেয়ে সাম্প্রতিকগুলো)
const MAX_HISTORY_MESSAGES = 500;

router.get('/', isAuth, requireFeature('live_chat'), (req, res) => {
  res.render('profile/chat', { user: req.session.user, supportCategories: supportReports.MENU_CATEGORIES });
});

// ফর্ম ও ক্যাটাগরি রিকোয়েস্ট প্রতিটাই অ্যাডমিনের Telegram-এ যায় — তাই ইউজারপ্রতি সীমা
const supportReportLimiter = createLimiter('support_report', {
  windowMs: 10 * 60 * 1000,
  max: 10,
  keyGenerator: (req) => `u:${req.session.user.id}`,
  handler: (req, res) => res.status(429).json({ error: req.t('common_rate_limited') })
});

// ফর্ম multipart/urlencoded/JSON যেভাবেই আসুক পড়া হয়; সাথে ফাইল থাকলে পরিষ্কার বার্তা, কিছু জমা হয় না।
const CHAT_COLS = 'id, sender_id, receiver_id, message, is_admin, is_read, is_bot, file_url, file_type, created_at';

const parseTextForm = multer().none();
function receiveTextForm(req, res, next) {
  parseTextForm(req, res, (err) => {
    if (!err) return next();
    if (err.code === 'LIMIT_UNEXPECTED_FILE') return uploadsDisabled(req, res);
    return res.status(400).json({ error: req.t('chat_report_invalid') });
  });
}

// ডিপোজিট/উইথড্র সমস্যার ফর্ম: লেখা তথ্য জমা → DB → চ্যাটে বসা → অ্যাডমিন প্যানেল ও Telegram
router.post('/report', isAuth, requireFeature('live_chat'), supportReportLimiter, receiveTextForm, async (req, res) => {
  const checked = supportReports.validateReport(req.body || {});
  if (!checked.ok) {
    return res.status(400).json({ error: req.t('chat_report_invalid'), field: checked.field });
  }
  try {
    const { id: userId, username } = req.session.user;
    const result = await supportReports.createReport({
      userId, category: checked.category, data: checked.data, t: req.t
    });
    if (!result.duplicate) {
      emitUserSupportMessage(userId, result.chat);
      if (result.statusChanged) notifySupportStatus(userId, result.status);
      require('../services/telegramNotifications').notifySupportReport({
        userId, username, messageId: result.chat.id, reportId: result.reportId,
        category: checked.category, data: checked.data
      });
    }
    res.json({
      reportId: result.reportId,
      status: result.status,
      duplicate: result.duplicate,
      message: result.chat ? { message: result.chat.message, createdAt: result.chat.createdAt } : null
    });
  } catch (err) {
    console.error('chat report error:', err.message);
    res.status(500).json({ error: req.t('chat_report_failed') });
  }
});

// এজেন্ট/অ্যাডমিন: একটি রিপোর্টের প্রমাণ-ফাইল দ্রুত দেখার জন্য
router.get('/report/:id/files', isAdmin, requireSupportView, async (req, res) => {
  const id = Number(req.params.id);
  if (!Number.isSafeInteger(id) || id <= 0) return res.status(400).json({ error: 'invalid id' });
  try {
    res.json(await supportReports.getReportFiles(id));
  } catch (err) {
    console.error('report files error:', err.message);
    res.status(500).json({ error: req.t('common_server_error_short') });
  }
});

router.get('/admin', isAdmin, requireSupportView, (req, res) => {
  res.render('admin/chat', { user: req.session.user });
});

router.post('/upload', isAuth, uploadsDisabled);

router.get('/history', isAuth, requireFeature('live_chat'), async (req, res) => {
  try {
    const userId = req.session.user.id;
    // সার্ভার-সাইড বাউন্ড: আগে পুরো কথোপকথন LIMIT ছাড়াই ফেরত যেত, তাই দীর্ঘদিনের
    // চ্যাটে রেসপন্স অনির্দিষ্টভাবে বড় হতে পারত। সবচেয়ে সাম্প্রতিক MAX_HISTORY_MESSAGES
    // টা নেওয়া হয়, তারপর আগের মতোই পুরনো→নতুন ক্রমে সাজিয়ে দেওয়া হয় — রেসপন্সের
    // আকার (প্লেইন অ্যারে) ও ক্রম অপরিবর্তিত, তাই ফ্রন্টএন্ড কনট্র্যাক্ট ভাঙে না।
    const result = await pool.query(
      `SELECT * FROM (
         SELECT ${CHAT_COLS} FROM chat_messages
          WHERE sender_id = $1 OR receiver_id = $1
          ORDER BY created_at DESC
          LIMIT $2
       ) t ORDER BY created_at ASC`,
      [userId, MAX_HISTORY_MESSAGES]
    );
    const upd = await pool.query(
      `UPDATE chat_messages SET is_read = true WHERE receiver_id = $1 AND is_admin = true AND is_read = false`,
      [userId]
    );
    if (upd.rowCount > 0) {
      notifyAdminsSeen(userId);
      // ইউজার চ্যাট খুলে মেসেজ পড়ে ফেললে 'ইনটারনাল মেসেজ' ব্যাজ সাথে সাথে ক্লিয়ার হবে
      require('../services/notify').emitBadgeUpdate(userId);
    }
    res.json(result.rows.map(publicMessage));
  } catch (err) {
    res.status(500).json({ error: req.t('common_server_error_short') });
  }
});

// ==================== লাইভ সাপোর্ট স্ট্যাটাস ====================
// এই চারটি রুট নতুন কোনো chat/conversation সিস্টেম তৈরি করে না — বিদ্যমান
// users.support_status কলাম (উপরে migrations.js) ও বিদ্যমান socket infra
// (services/socket.js-এর user:<id>/admins room) ব্যবহার করে। 'ai' মানটি পুরনো ডেটার
// সাথে সামঞ্জস্যের জন্য রাখা — এর অর্থ এখন "কোনো সক্রিয় সাপোর্ট অনুরোধ নেই"।

// ইউজার নিজের বর্তমান support_status জানতে চাইলে (পেজ লোড/রিফ্রেশে)
router.get('/status', isAuth, requireFeature('live_chat'), async (req, res) => {
  try {
    const result = await pool.query('SELECT support_status FROM users WHERE id = $1', [req.session.user.id]);
    const status = (result.rows[0] && result.rows[0].support_status) || 'ai';
    res.json({ status });
  } catch (err) {
    res.status(500).json({ error: req.t('common_server_error_short') });
  }
});

// মেনু থেকে লাইভ এজেন্ট চাওয়া (ঐচ্ছিক category সহ)। ইউজার নিজের জন্যই status বদলাতে
// পারে, session থেকে userId নেওয়া হয় (client থেকে userId কখনো বিশ্বাস করা হয় না)।
router.post('/live-agent', isAuth, requireFeature('live_chat'), supportReportLimiter, async (req, res) => {
  try {
    const userId = req.session.user.id;
    const username = req.session.user.username;
    const requested = req.body && req.body.category;
    if (requested !== undefined && !supportReports.getCategory(requested)) {
      return res.status(400).json({ error: req.t('chat_report_invalid'), field: 'category' });
    }

    let result;
    if (requested) {
      result = await supportReports.startCategoryChat({ userId, category: requested, t: req.t });
    } else {
      // ইতিমধ্যে waiting/connected থাকলে আবার waiting-এ ফেরত পাঠানো হবে না (একই user-এর
      // জন্য একাধিক active human support request তৈরি হওয়া আটকানো — রিকোয়ারমেন্ট #4)
      const upd = await pool.query(
        `UPDATE users SET support_status = 'waiting', support_status_updated_at = NOW()
          WHERE id = $1 AND support_status NOT IN ('waiting', 'connected') RETURNING support_status`,
        [userId]
      );
      if (!upd.rowCount) {
        const cur = await pool.query('SELECT support_status FROM users WHERE id = $1', [userId]);
        return res.json({ status: cur.rows[0] && cur.rows[0].support_status });
      }
      result = { status: 'waiting', statusChanged: true, duplicate: false };
    }

    if (result.chat) emitUserSupportMessage(userId, result.chat);
    if (result.statusChanged) {
      notifySupportStatus(userId, result.status);
      // অ্যাডমিন প্যানেলে "নতুন লাইভ সাপোর্ট অনুরোধ" alert — বিদ্যমান emitAdminAlert ইনফ্রা
      try {
        const { emitAdminAlert } = require('../services/socket');
        emitAdminAlert('chat', {
          title: req.t ? req.t('admin_chat_live_request_title') : 'Live agent requested',
          message: username || ''
        });
      } catch (e) { /* alert ব্যর্থ হলেও handoff চলবে */ }
    }
    // emitAdminAlert শুধু অ্যাডমিন প্যানেলে যায়, Telegram-এ নয় — তাই এখানে আলাদা করে পাঠানো হচ্ছে
    if (!result.duplicate) {
      require('../services/telegramNotifications').notifySupportMessage({
        userId, username, liveAgent: true,
        messageId: result.chat ? result.chat.id : null,
        topic: requested ? supportReports.CATEGORIES[requested].adminLabel : null
      });
    }
    res.json({
      status: result.status,
      message: result.chat ? { message: result.chat.message, createdAt: result.chat.createdAt } : null
    });
  } catch (err) {
    console.error('chat live-agent error:', err.message);
    res.status(500).json({ error: req.t('common_server_error_short') });
  }
});

// Admin conversation accept করলে (existing admin chat-এ কনভারসেশন খোলা) status → connected
router.post('/admin/accept/:userId', isAdmin, requireSupportView, async (req, res) => {
  try {
    const rawUserId = String(req.params.userId || '');
    if (!/^[0-9]+$/.test(rawUserId)) return res.status(400).json({ error: 'invalid user id' });
    const targetUserId = parseInt(rawUserId, 10);
    if (!Number.isSafeInteger(targetUserId) || targetUserId <= 0) {
      return res.status(400).json({ error: 'invalid user id' });
    }
    // একই সময়ে দুইজন admin যেন একই conversation accept করতে না পারে — শুধুমাত্র
    // 'ai' বা 'waiting' অবস্থা থেকেই 'connected'-এ যাওয়া যাবে, একটি atomic UPDATE দিয়ে।
    // conversation ইতিমধ্যে অন্য admin accept করে ফেললে (status আর 'waiting' নেই),
    // এই UPDATE কোনো row বদলাবে না এবং already-connected জানানো হবে।
    const result = await pool.query(
      `UPDATE users SET support_status = 'connected', support_status_updated_at = NOW()
       WHERE id = $1 AND support_status IN ('ai', 'waiting')
       RETURNING support_status`,
      [targetUserId]
    );
    if (result.rowCount === 0) {
      const cur = await pool.query('SELECT support_status FROM users WHERE id = $1', [targetUserId]);
      return res.json({ status: (cur.rows[0] && cur.rows[0].support_status) || 'connected', alreadyHandled: true });
    }
    notifySupportStatus(targetUserId, 'connected');
    res.json({ status: 'connected' });
  } catch (err) {
    console.error('chat admin/accept error:', err.message);
    res.status(500).json({ error: req.t('common_server_error_short') });
  }
});

// Admin conversation resolve/close করলে status → resolved (পরের বার ইউজার নতুন করে
// "Talk to Live Agent" চাপলে আবার waiting থেকে শুরু হবে)
router.post('/admin/resolve/:userId', isAdmin, requireSupportView, async (req, res) => {
  try {
    const rawUserId = String(req.params.userId || '');
    if (!/^[0-9]+$/.test(rawUserId)) return res.status(400).json({ error: 'invalid user id' });
    const targetUserId = parseInt(rawUserId, 10);
    if (!Number.isSafeInteger(targetUserId) || targetUserId <= 0) {
      return res.status(400).json({ error: 'invalid user id' });
    }
    await pool.query(
      `UPDATE users SET support_status = 'resolved', support_status_updated_at = NOW() WHERE id = $1`,
      [targetUserId]
    );
    notifySupportStatus(targetUserId, 'resolved');
    res.json({ status: 'resolved' });
  } catch (err) {
    console.error('chat admin/resolve error:', err.message);
    res.status(500).json({ error: req.t('common_server_error_short') });
  }
});

router.get('/admin/conversations', isAdmin, requireSupportView, async (req, res) => {
  try {
    const result = await pool.query(`
      SELECT u.id, u.username,
        u.support_status,
        lm.message AS last_message,
        lm.created_at AS last_message_time,
        lm.file_url AS last_file_url,
        lm.is_admin AS last_is_admin,
        COALESCE(uc.unread, 0) AS unread_count
      FROM users u
      JOIN LATERAL (
        SELECT message, created_at, file_url, is_admin
        FROM chat_messages
        WHERE sender_id = u.id OR receiver_id = u.id
        ORDER BY created_at DESC
        LIMIT 1
      ) lm ON true
      LEFT JOIN LATERAL (
        SELECT COUNT(*)::int AS unread
        FROM chat_messages
        WHERE sender_id = u.id AND is_admin = false AND is_read = false
      ) uc ON true
      WHERE u.role != 'admin'
      ORDER BY lm.created_at DESC
    `);
    res.json(result.rows.map(conversationRow));
  } catch (err) {
    console.error('admin/conversations error:', err.message);
    res.status(500).json({ error: req.t('common_server_error_short') });
  }
});

// সাপোর্ট চ্যাট পেজের ওপরের চারটা কার্ড — আগে এগুলো HTML-এ হার্ডকোড করা ডেমো সংখ্যা
// (124/18/7/42) ছিল। এখন সব ডেটাবেস থেকে রিয়েল-টাইমে হিসাব হয়:
//  total    = যতজন ইউজার অন্তত একবার মেসেজ করেছেন/পেয়েছেন
//  active   = এই মুহূর্তে লাইভ এজেন্টের অপেক্ষায় (waiting) বা কানেক্টেড (connected)
//  pending  = যাদের সর্বশেষ মেসেজ ইউজারের পাঠানো, অর্থাৎ অ্যাডমিনের উত্তর বাকি
//  resolved = আজ (Asia/Dhaka ব্যবসায়িক দিন; আগে UTC মধ্যরাত) যাদের সমস্যা সমাধান (resolved) করা হয়েছে
router.get('/admin/stats', isAdmin, requireSupportView, async (req, res) => {
  try {
    const result = await pool.query(`
      SELECT
        COUNT(*)::int AS total,
        COUNT(*) FILTER (WHERE support_status IN ('waiting', 'connected'))::int AS active,
        COUNT(*) FILTER (WHERE last_is_admin = false)::int AS pending,
        COUNT(*) FILTER (
          WHERE support_status = 'resolved'
            AND ${sqlBusinessDate('support_status_updated_at', '$1')} = $2
        )::int AS resolved_today
      FROM (
        SELECT u.support_status, u.support_status_updated_at, lm.is_admin AS last_is_admin
        FROM users u
        JOIN LATERAL (
          SELECT is_admin
          FROM chat_messages
          WHERE sender_id = u.id OR receiver_id = u.id
          ORDER BY created_at DESC, id DESC
          LIMIT 1
        ) lm ON true
        WHERE u.role != 'admin'
      ) c
    `, [sqlTimezone(), businessToday()]);
    const row = result.rows[0] || {};
    res.json({
      total: row.total || 0,
      active: row.active || 0,
      pending: row.pending || 0,
      resolved: row.resolved_today || 0
    });
  } catch (err) {
    console.error('admin/stats error:', err.message);
    res.status(500).json({ error: req.t('common_server_error_short') });
  }
});

router.get('/admin/history/:userId', isAdmin, requireSupportView, async (req, res) => {
  try {
    // উপরের /history-এর মতোই বাউন্ড
    // :userId অবশ্যই positive integer হতে হবে
    // :userId অবশ্যই পুরোপুরি একটি positive integer হতে হবে।
    // parseInt() একা যথেষ্ট নয় — সেটি '1;DROP'-কে 1 বানিয়ে ফেলে, অর্থাৎ
    // আবর্জনাযুক্ত input চুপচাপ গ্রহণ করা হত। তাই আগে strict regex।
    const rawUserId = String(req.params.userId || '');
    if (!/^[0-9]+$/.test(rawUserId)) {
      return res.status(400).json({ error: 'invalid user id' });
    }
    const targetUserId = parseInt(rawUserId, 10);
    if (!Number.isSafeInteger(targetUserId) || targetUserId <= 0) {
      return res.status(400).json({ error: 'invalid user id' });
    }
    const result = await pool.query(
      `SELECT * FROM (
         SELECT ${CHAT_COLS} FROM chat_messages
          WHERE sender_id = $1 OR receiver_id = $1
          ORDER BY created_at DESC
          LIMIT $2
       ) t ORDER BY created_at ASC`,
      [targetUserId, MAX_HISTORY_MESSAGES]
    );
    const upd = await pool.query(
      `UPDATE chat_messages SET is_read = true WHERE sender_id = $1 AND is_admin = false AND is_read = false`,
      [targetUserId]
    );
    if (upd.rowCount > 0) notifyUserSeen(targetUserId);
    res.json(result.rows.map(publicMessage));
  } catch (err) {
    res.status(500).json({ error: req.t('common_server_error_short') });
  }
});

module.exports = router;
