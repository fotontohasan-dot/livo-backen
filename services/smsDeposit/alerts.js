// services/smsDeposit/alerts.js
// Telegram-এ একবার করে অ্যালার্ট: সমস্যা চলতে থাকলে আবার পাঠায় না, মিটলে জানায় (sms_alerts)। কখনো throw করে না।
const { pool } = require('../../db');
const { escapeHtml } = require('../telegramApi');

const send = (text) => require('../telegramNotify').notifyTelegram(text, { category: 'deposit', disablePreview: true });
const RETRY = ['network_error', 'api_error', 'config_error'];

/** নতুন সমস্যা হলে true (তখনই শুধু পাঠায়) */
async function raise(key, title, lines = []) {
  try {
    const r = await pool.query(
      `INSERT INTO sms_alerts (key) VALUES ($1) ON CONFLICT (key) DO UPDATE SET active = true, at = NOW() WHERE NOT sms_alerts.active RETURNING key`, [key]);
    if (!r.rows[0]) return false;
    const out = await send([`⚠️ <b>${escapeHtml(title)}</b>`, ...lines.map(escapeHtml)].join('\n'));
    // নেটওয়ার্কের কারণে না গেলে পরের মিনিটের চেকে আবার চেষ্টা
    if (out && !out.sent && RETRY.includes(out.reason)) await pool.query('UPDATE sms_alerts SET active = false WHERE key = $1', [key]);
    return true;
  } catch (e) {
    console.error('sms alert error:', e.message);
    return false;
  }
}

/** সমস্যাটা আগে জানানো হয়ে থাকলে মিটেছে বলে একবার জানায় */
async function clear(key, title, lines = []) {
  try {
    const r = await pool.query('UPDATE sms_alerts SET active = false, at = NOW() WHERE key = $1 AND active RETURNING key', [key]);
    if (!r.rows[0]) return false;
    if (title) await send([`✅ <b>${escapeHtml(title)}</b>`, ...lines.map(escapeHtml)].join('\n'));
    return true;
  } catch (e) {
    console.error('sms alert error:', e.message);
    return false;
  }
}

module.exports = { raise, clear, send };
