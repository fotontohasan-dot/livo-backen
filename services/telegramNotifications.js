// services/telegramNotifications.js
// অ্যাডমিনের Telegram-এ ডিপোজিট/উইথড্র (ইনলাইন বাটনসহ) ও সাপোর্ট মেসেজ নোটিফিকেশন।
// বাটন/রিপ্লাই প্রসেস করে services/telegramAdmin.js। দুটো ফাংশনই কখনো throw করে না।
const { pool } = require('../db');
const { notifyTelegram } = require('./telegramNotify');
const { escapeHtml } = require('./telegramApi');
const { configProblem, webhookRegistrationFailure } = require('./telegramWebhookSetup');
const { CATEGORIES } = require('./supportReports');

const SUPPORT_PREVIEW_LEN = 3000;
const LABEL = { deposit: 'ডিপোজিট', withdraw: 'উইথড্র' };

const clip = (v, max) => {
  const s = String(v == null ? '' : v);
  return s.length > max ? `${s.slice(0, max)}…` : s;
};

function paymentKeyboard(type, id) {
  const name = type === 'deposit' ? 'Deposit' : 'Withdraw';
  return {
    inline_keyboard: [[
      { text: `✅ Approve ${name}`, callback_data: `pay:approve:${type}:${id}` },
      { text: `❌ Reject ${name}`, callback_data: `pay:reject:${type}:${id}` }
    ]]
  };
}

const PAYMENT_SELECT = `SELECT pr.*, u.username FROM payment_requests pr JOIN users u ON u.id = pr.user_id`;

/** একটা pending রিকোয়েস্টের মেসেজ ও বাটন (নোটিফিকেশন ও /pending দুটোই ব্যবহার করে)। */
function buildPaymentMessage(p) {
  const lines = [
    `${p.type === 'deposit' ? '💰' : '🏧'} <b>নতুন ${LABEL[p.type]} রিকোয়েস্ট</b>`,
    `রেফারেন্স: <code>#${p.id}</code>`,
    `ইউজার: ${escapeHtml(p.username)} (user_id: ${p.user_id})`,
    `পরিমাণ: ${escapeHtml(p.amount)} টাকা`,
    `মেথড: ${escapeHtml(p.method)}`
  ];
  if (p.account_number) lines.push(`অ্যাকাউন্ট: <code>${escapeHtml(clip(p.account_number, 100))}</code>`);
  // ডিপোজিটে লাইনটা সবসময় থাকে, যাতে TrxID না থাকাটাও অ্যাডমিনের চোখে পড়ে
  if (p.type === 'deposit' || p.transaction_id) {
    lines.push(`ট্রানজ্যাকশন আইডি: ${p.transaction_id ? `<code>${escapeHtml(clip(p.transaction_id, 100))}</code>` : 'নেই'}`);
  }
  if (p.want_bonus) lines.push('বোনাস: নিতে চায়');

  // বাটন কাজ না করার কারণ থাকলে নীরবে লুকানো হয় না, মেসেজেই লেখা থাকে
  const blocked = configProblem();
  if (blocked) lines.push('', `⚠️ বাটন বন্ধ: ${escapeHtml(blocked)}`);
  else if (webhookRegistrationFailure()) lines.push('', `⚠️ Webhook রেজিস্টার হয়নি: ${escapeHtml(webhookRegistrationFailure())}`);

  return { text: lines.join('\n'), replyMarkup: blocked ? undefined : paymentKeyboard(p.type, p.id) };
}

async function notifyPaymentRequest(requestId) {
  try {
    const r = await pool.query(`${PAYMENT_SELECT} WHERE pr.id = $1`, [requestId]);
    const p = r.rows[0];
    if (!p || !LABEL[p.type] || p.status !== 'pending') return { sent: false, reason: 'not_pending' };

    const { text, replyMarkup } = buildPaymentMessage(p);
    return await notifyTelegram(text, { category: p.type, replyMarkup });
  } catch (err) {
    console.error('telegram payment notification error:', err.message);
    return { sent: false, reason: 'error' };
  }
}

/** ম্যানুয়াল (গেটওয়ে নয়) pending রিকোয়েস্ট, পুরনোটা আগে। */
async function listPendingPayments(limit = 10) {
  const r = await pool.query(
    `${PAYMENT_SELECT} WHERE pr.status = 'pending' AND pr.type IN ('deposit','withdraw') AND pr.gateway IS NULL
     ORDER BY pr.created_at ASC, pr.id ASC LIMIT $1`,
    [limit]
  );
  return r.rows;
}

/**
 * প্রথম লাইনটা (`🎫 SUPPORT #U<userId>`) সার্ভার-নির্ধারিত — Telegram থেকে Reply দিলে
 * services/telegramAdmin.js শুধু এই লাইন থেকেই ইউজার চেনে। ইউজারের লেখা কখনো প্রথম লাইনে যায় না।
 */
async function notifySupportMessage({ userId, username, messageId, message, liveAgent = false, topic = null }) {
  try {
    const id = Number(userId);
    if (!Number.isSafeInteger(id) || id <= 0) return { sent: false, reason: 'invalid_user' };
    const body = liveAgent
      ? `🙋 লাইভ এজেন্ট রিকোয়েস্ট${topic ? `\nবিষয়: ${escapeHtml(topic)}` : ''}`
      : (message ? escapeHtml(clip(message, SUPPORT_PREVIEW_LEN)) : '(ফাইল পাঠানো হয়েছে — অ্যাডমিন প্যানেলে দেখুন)');
    return await sendSupportText({ id, username, messageId, bodyLines: [body] });
  } catch (err) {
    console.error('telegram support notification error:', err.message);
    return { sent: false, reason: 'error' };
  }
}

function sendSupportText({ id, username, messageId, bodyLines }) {
  const text = [
    `🎫 SUPPORT #U${id}${messageId ? ` #M${Number(messageId)}` : ''}`,
    `ইউজার: ${escapeHtml(clip(username || 'ইউজার', 100))} (user_id: ${id})`,
    '',
    ...bodyLines,
    '',
    `↩️ এই মেসেজে Reply দিন, অথবা <code>/reply ${id} আপনার উত্তর</code>`
  ].join('\n');
  return notifyTelegram(text, { category: 'support', disablePreview: true });
}

/** লাইভ চ্যাটের ডিপোজিট/উইথড্র সমস্যার ফর্ম — নির্দিষ্ট ফরম্যাটে (data আগেই যাচাই করা)। */
// /media/… (R2) is relative — Telegram needs a full link
function absoluteMediaUrl(u) {
  const s = String(u || '');
  if (!s.startsWith('/')) return s;
  try { return require('../utils/publicUrl').buildUrl(null, s); } catch (_) { return s; }
}

async function notifySupportReport({ userId, username, messageId, reportId, category, data, files = [] }) {
  try {
    const id = Number(userId);
    if (!Number.isSafeInteger(id) || id <= 0 || !CATEGORIES[category]) return { sent: false, reason: 'invalid_report' };
    const value = (v) => (v ? `<code>${escapeHtml(v)}</code>` : 'দেওয়া হয়নি');
    return await sendSupportText({
      id, username, messageId,
      bodyLines: [
        `${CATEGORIES[category].icon} <b>${CATEGORIES[category].adminLabel}</b> — রিপোর্ট <code>#R${Number(reportId)}</code>`,
        `প্রেরকের নম্বর: ${value(data.senderNumber)}`,
        `রিসিভার নম্বর: ${value(data.receiverNumber)}`,
        `ট্রানজ্যাকশন আইডি: ${value(data.transactionId)}`,
        `সময়: ${data.occurredAt ? escapeHtml(data.occurredAt) : 'দেওয়া হয়নি'}`,
        ...files.map((f, i) => `${f.fileType === 'video' ? '🎥 ভিডিও' : '🖼 স্ক্রিনশট'} ${i + 1}: ${escapeHtml(absoluteMediaUrl(f.url))}`)
      ]
    });
  } catch (err) {
    console.error('telegram support report error:', err.message);
    return { sent: false, reason: 'error' };
  }
}

// ==================== ডিপোজিট নাম্বার (payment_methods) পরিবর্তনের অ্যালার্ট ====================
// অ্যাডমিন প্যানেল থেকে বিকাশ/নগদ/রকেটসহ যেকোনো নাম্বার যোগ, পরিবর্তন, চালু/বন্ধ বা
// ডিলিট হলে সাথে সাথে Telegram-এ জানানো হয় — কেউ অননুমোদিতভাবে নাম্বার বদলালে
// অ্যাডমিন তৎক্ষণাৎ টের পান। 'security' ক্যাটাগরি (Telegram সেটিংসে বন্ধ করা যায়)।
// এই নাম্বারগুলো ইউজারদের ডিপোজিট পেজেই দেখানো হয়, তাই পুরো নাম্বার দেখানো হচ্ছে;
// 2FA কোড বা কোনো সিক্রেট কখনো মেসেজে যায় না। কখনো throw করে না।
const PM_ACTION_LABEL = {
  created: { icon: '🆕', title: 'নতুন ডিপোজিট নাম্বার যোগ হয়েছে' },
  updated: { icon: '✏️', title: 'ডিপোজিট নাম্বার পরিবর্তন হয়েছে' },
  status: { icon: '🔁', title: 'ডিপোজিট নাম্বারের স্ট্যাটাস পরিবর্তন হয়েছে' },
  deleted: { icon: '🗑️', title: 'ডিপোজিট নাম্বার ডিলিট হয়েছে' }
};
const PM_2FA_LABEL = { totp: 'অথেন্টিকেটর কোড', backup_code: 'ব্যাকআপ কোড' };

function describePaymentMethod(m) {
  if (!m) return '—';
  const name = m.account_name ? ` (${escapeHtml(clip(m.account_name, 60))})` : '';
  return `${escapeHtml(String(m.method || '').toUpperCase())} <code>${escapeHtml(clip(m.account_number, 40))}</code>${name}` +
    ` — ${escapeHtml(m.account_type || 'personal')}, ${m.status === 'active' ? 'চালু' : 'বন্ধ'}`;
}

function buildPaymentMethodChangeMessage({ action, before, after, actor, ip, secondFactor, at }) {
  const label = PM_ACTION_LABEL[action];
  if (!label) return null;
  const record = after || before;
  const lines = [`${label.icon} <b>${label.title}</b>`];
  if (record && record.id) lines.push(`রেফারেন্স: <code>#PM${Number(record.id)}</code>`);
  if (action === 'created') {
    lines.push(`নাম্বার: ${describePaymentMethod(after)}`);
  } else if (action === 'deleted') {
    lines.push(`নাম্বার: ${describePaymentMethod(before)}`);
  } else {
    lines.push(`আগে: ${describePaymentMethod(before)}`);
    lines.push(`এখন: ${describePaymentMethod(after)}`);
  }
  const who = actor && actor.username ? escapeHtml(clip(actor.username, 60)) : 'অজানা';
  lines.push(`অ্যাডমিন: ${who}${actor && actor.id ? ` (user_id: ${Number(actor.id)})` : ''}`);
  lines.push(`2FA: ${secondFactor ? `✅ যাচাই হয়েছে (${PM_2FA_LABEL[secondFactor] || escapeHtml(secondFactor)})` : '—'}`);
  if (ip) lines.push(`IP: <code>${escapeHtml(clip(ip, 64))}</code>`);
  lines.push(`সময়: ${escapeHtml((at || new Date()).toISOString())}`);
  lines.push('', '⚠️ এই পরিবর্তন আপনি না করে থাকলে এখনই অ্যাডমিন পাসওয়ার্ড ও 2FA রিসেট করুন।');
  return lines.join('\n');
}

async function notifyPaymentMethodChange(opts) {
  try {
    const text = buildPaymentMethodChangeMessage(opts || {});
    if (!text) return { sent: false, reason: 'invalid_action' };
    return await notifyTelegram(text, { category: 'security', disablePreview: true });
  } catch (err) {
    console.error('telegram payment-method notification error:', err.message);
    return { sent: false, reason: 'error' };
  }
}

// ==================== সাধারণ নিরাপত্তা অ্যালার্ট ====================
// অ্যাডমিন লগইন, অ্যাডমিন বানানো/সরানো, প্রোভাইডার ক্রেডেনশিয়াল বা Telegram সেটিংস
// বদল, ম্যানুয়াল ব্যালেন্স পরিবর্তন, অ্যাডমিন রিকভারি — এগুলো ঘটলেই মালিক যেন সাথে
// সাথে জানেন। কেউ অ্যাডমিন অ্যাকাউন্ট দখল করলে প্রথম কাজগুলোই এগুলো।
// 'security' ক্যাটাগরি; কোনো পাসওয়ার্ড/কোড/সিক্রেট কখনো মেসেজে যায় না। কখনো throw করে না।
function buildSecurityEventMessage({ icon = '🛡️', title, fields = [], actor, ip, at }) {
  if (!title) return null;
  const lines = [`${icon} <b>${escapeHtml(clip(title, 120))}</b>`];
  for (const [label, value] of fields) {
    if (value === undefined || value === null || value === '') continue;
    lines.push(`${escapeHtml(clip(label, 40))}: ${escapeHtml(clip(value, 200))}`);
  }
  if (actor && (actor.username || actor.id)) {
    lines.push(`অ্যাডমিন: ${escapeHtml(clip(actor.username || '', 60))}${actor.id ? ` (user_id: ${Number(actor.id)})` : ''}`);
  }
  if (ip) lines.push(`IP: <code>${escapeHtml(clip(ip, 64))}</code>`);
  lines.push(`সময়: ${escapeHtml((at || new Date()).toISOString())}`);
  lines.push('', '⚠️ এটা আপনি না করে থাকলে এখনই অ্যাডমিন পাসওয়ার্ড ও 2FA রিসেট করুন।');
  return lines.join('\n');
}

async function notifySecurityEvent(opts) {
  try {
    const text = buildSecurityEventMessage(opts || {});
    if (!text) return { sent: false, reason: 'invalid' };
    return await notifyTelegram(text, { category: 'security', disablePreview: true });
  } catch (err) {
    console.error('telegram security notification error:', err.message);
    return { sent: false, reason: 'error' };
  }
}

/** রিকোয়েস্ট থেকে অ্যাডমিন + IP সহ, fire-and-forget। */
function alertSecurityEvent(req, opts) {
  const user = req && req.session && req.session.user;
  notifySecurityEvent({
    actor: user ? { id: user.id, username: user.username } : null,
    ip: req ? req.ip : null,
    ...opts
  }).catch(() => {});
}

module.exports = {
  notifyPaymentRequest, notifySupportMessage, notifySupportReport, buildPaymentMessage, listPendingPayments,
  notifyPaymentMethodChange, buildPaymentMethodChangeMessage,
  notifySecurityEvent, buildSecurityEventMessage, alertSecurityEvent
};
