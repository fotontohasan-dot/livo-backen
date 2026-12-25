// services/smsDeposit/alerts.js
// Telegram-এ একবার করে অ্যালার্ট: সমস্যা চলতে থাকলে আবার পাঠায় না, মিটলে জানায় (sms_alerts)। কখনো throw করে না।
//
// লেখাটা আগে ডাটাবেসে জমা হয়, পাঠানো হয় পেছনে: Telegram ধীর হলেও ফোন বা গ্রাহক অপেক্ষা করে না। না গেলে payload থেকে
// যায়, আর প্রতি মিনিটের কাজ (flushDue) আবার পাঠায়, এক দিন পর্যন্ত। রিস্টার্ট হলেও হারায় না।
const { pool } = require('../../db');
const { escapeHtml } = require('../telegramApi');

const RETRY = ['network_error', 'api_error', 'config_error', 'error'];

/** payload: { text } | { requestId, note } (Approve/Reject বোতামসহ) | { security } */
function transmit(p) {
  if (p.requestId) return require('../telegramNotifications').notifyPaymentRequest(p.requestId, { note: p.note });
  if (p.security) return require('../telegramNotifications').notifySecurityEvent(p.security);
  return require('../telegramNotify').notifyTelegram(p.text, { category: 'deposit', disablePreview: true });
}

/** একটা জমা লেখা পাঠায়। next_try_at এগিয়ে দিয়ে নেওয়া হয়, তাই দুই জায়গা থেকে একসাথে যায় না। @returns false = যায়নি, পরে আবার */
async function deliver(key) {
  try {
    const row = (await pool.query(
      `UPDATE sms_alerts SET next_try_at = NOW() + INTERVAL '1 minute' WHERE key = $1 AND payload IS NOT NULL AND next_try_at <= NOW() RETURNING payload`, [key])).rows[0];
    if (!row) return true;
    const out = await transmit(row.payload);
    if (out && !out.sent && RETRY.includes(out.reason)) return false;
    await pool.query('UPDATE sms_alerts SET payload = NULL WHERE key = $1 AND payload = $2::jsonb', [key, JSON.stringify(row.payload)]);
    return true;
  } catch (e) {
    console.error('sms alert error:', e.message);
    return false;
  }
}
let tail = Promise.resolve();
const inBackground = (key) => { tail = tail.then(() => deliver(key)); };
/** পেছনে যা পাঠানো হচ্ছে তা শেষ হওয়া পর্যন্ত */
const idle = () => tail;

/** নতুন হলে true (তখনই শুধু পাঠায়) */
async function post(key, payload) {
  try {
    const r = await pool.query(
      `INSERT INTO sms_alerts (key, payload) VALUES ($1, $2::jsonb)
       ON CONFLICT (key) DO UPDATE SET active = true, at = NOW(), payload = EXCLUDED.payload, next_try_at = NOW() WHERE NOT sms_alerts.active RETURNING key`,
      [key, JSON.stringify(payload)]);
    if (!r.rows[0]) return false;
    inBackground(key);
    return true;
  } catch (e) {
    console.error('sms alert error:', e.message);
    return false;
  }
}
const textOf = (icon, title, lines) => [`${icon} <b>${escapeHtml(title)}</b>`, ...lines.map(escapeHtml)].join('\n');
const raise = (key, title, lines = []) => post(key, { text: textOf('⚠️', title, lines) });

/** সমস্যাটা আগে জানানো হয়ে থাকলে মিটেছে বলে একবার জানায় */
async function clear(key, title, lines = []) {
  try {
    const r = await pool.query(
      'UPDATE sms_alerts SET active = false, at = NOW(), payload = $2::jsonb, next_try_at = NOW() WHERE key = $1 AND active RETURNING key',
      [key, title ? JSON.stringify({ text: textOf('✅', title, lines) }) : null]);
    if (!r.rows[0]) return false;
    if (title) inBackground(key);
    return true;
  } catch (e) {
    console.error('sms alert error:', e.message);
    return false;
  }
}

/** প্রতি মিনিটে: না যাওয়াগুলো আবার, পুরনো আগে। Telegram বন্ধ থাকলে প্রথমটাতেই থামে। */
async function flushDue() {
  await idle();
  await pool.query("UPDATE sms_alerts SET payload = NULL, active = false WHERE payload IS NOT NULL AND at < NOW() - INTERVAL '1 day'");
  const due = (await pool.query('SELECT key FROM sms_alerts WHERE payload IS NOT NULL AND next_try_at <= NOW() ORDER BY at LIMIT 20')).rows;
  for (const { key } of due) { inBackground(key); if (!(await idle())) break; }
  // একবারের খবর (কোনো চলমান সমস্যা নয়) রেখে দেওয়ার দরকার নেই
  await pool.query("DELETE FROM sms_alerts WHERE payload IS NULL AND at < NOW() - INTERVAL '7 days' AND key ~ '^(approved|pending|paired|app|updated|fake|balance):'");
}

module.exports = { post, raise, clear, flushDue, idle };
