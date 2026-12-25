// services/pendingDepositReminder.js
// ১০ মিনিটের বেশি pending থাকা হাতে-যাচাইয়ের ডিপোজিট থাকলে প্রতি ঘণ্টায় একবার Telegram-এ তালিকা যায়।
// শুধু জানায়: ডিপোজিট অনুমোদন, বাতিল বা বদল কিছুই করে না। উইথড্র এখানে আসে না।
// শেষ কখন গেছে তা ডাটাবেসে (sms_alerts), তাই রিস্টার্ট বা Deploy-এ ঘণ্টার হিসাব হারায় না, দুবারও যায় না।
const { pool } = require('../db');
const { takaNote } = require('../utils/takaWords');
const { escapeHtml } = require('./telegramApi');

const KEY = 'reminder:pending-deposits';
const WAIT_MINUTES = 10;
const SHOW = 10; // Telegram-এর একটা মেসেজে যতটা ধরে; বাকিগুলোর শুধু সংখ্যা
const RETRY = ['network_error', 'api_error', 'config_error'];

const clip = (v, max) => { const s = String(v == null ? '' : v); return s.length > max ? `${s.slice(0, max)}…` : s; };

function waited(minutes) {
  const m = Math.floor(minutes);
  if (m < 60) return `${m} মিনিট`;
  if (m < 1440) return `${Math.floor(m / 60)} ঘণ্টা ${m % 60} মিনিট`;
  return `${Math.floor(m / 1440)} দিন ${Math.floor((m % 1440) / 60)} ঘণ্টা`;
}

/** বট কেন নিজে অনুমোদন করেনি: ডিপোজিটের id → লেখা। কারণ বের করা না গেলেও তালিকা যায়। */
async function reasons(rows) {
  try {
    const match = require('./smsDeposit/match');
    const found = await match.explain(rows);
    return new Map([...found].map(([id, v]) => [id, v.ok
      ? 'সব মিলেছে, কিন্তু এই নাম্বারে অটো অনুমোদন চালু নেই'
      : match.reasonText(v.checks.filter((c) => !c.ok).map((c) => c.key))]));
  } catch (e) {
    console.error('pending deposit reasons error:', e.message);
    return new Map();
  }
}

function buildMessage(rows, total, why = new Map()) {
  const lines = [`⏰ <b>${total}টা ডিপোজিট pending-এ আটকে আছে</b>`, 'টাকা এসেছে কি না ঠিকমতো যাচাই করে Approve বা Reject করুন।'];
  rows.forEach((p, i) => {
    lines.push('', `${i + 1}) <code>#${p.id}</code> ${escapeHtml(clip(p.username, 30))}: <b>${escapeHtml(p.amount)} টাকা</b>${takaNote(p.amount)}, ${escapeHtml(clip(p.method, 20))}`,
      `TrxID: ${p.transaction_id ? `<code>${escapeHtml(clip(p.transaction_id, 40))}</code>` : 'নেই'}, অপেক্ষা: ${waited(p.minutes)}`);
    if (why.get(p.id)) lines.push(`কারণ: ${escapeHtml(clip(why.get(p.id), 150))}`);
  });
  if (total > rows.length) lines.push('', `আরও ${total - rows.length}টা আছে, অ্যাডমিন প্যানেলে দেখুন।`);
  lines.push('', 'Approve ও Reject বোতাম পেতে চাপুন: /pending');
  return lines.join('\n');
}

/** প্রতি ৫ মিনিটে ডাকা হয়; ঘণ্টায় একবারের বেশি পাঠায় না। না গেলে ৫ মিনিট পরে আবার। */
async function remind() {
  const rows = (await pool.query(
    `SELECT p.*, u.username, EXTRACT(EPOCH FROM (NOW() - p.created_at)) / 60 AS minutes, COUNT(*) OVER ()::int AS total
       FROM payment_requests p JOIN users u ON u.id = p.user_id
      WHERE p.type = 'deposit' AND p.status = 'pending' AND p.gateway IS NULL AND p.created_at <= NOW() - make_interval(mins => $1)
      ORDER BY p.created_at, p.id LIMIT $2`, [WAIT_MINUTES, SHOW])).rows;
  if (!rows.length) return 'আটকে থাকা ডিপোজিট নেই';
  // কাজটা ৫ মিনিট পরপর চলে, তাই ঘণ্টার মাপে ১ মিনিট ছাড়: নাহলে ৬৫ মিনিট হয়ে যেত
  const turn = await pool.query(
    `INSERT INTO sms_alerts (key) VALUES ($1)
     ON CONFLICT (key) DO UPDATE SET at = NOW() WHERE sms_alerts.at <= NOW() - INTERVAL '59 minutes' RETURNING key`, [KEY]);
  if (!turn.rowCount) return `${rows[0].total}টা আটকে আছে, এই ঘণ্টায় জানানো হয়েছে`;

  const text = buildMessage(rows, rows[0].total, await reasons(rows));
  const out = await require('./telegramNotify').notifyTelegram(text, { category: 'deposit', disablePreview: true });
  if (out.sent) return `${rows[0].total}টা আটকে আছে, Telegram-এ জানানো হলো`;
  if (RETRY.includes(out.reason)) await pool.query("UPDATE sms_alerts SET at = NOW() - INTERVAL '55 minutes' WHERE key = $1", [KEY]);
  return `${rows[0].total}টা আটকে আছে, Telegram-এ যায়নি (${out.reason})`;
}

module.exports = { remind, buildMessage, waited, KEY };
