// services/smsDeposit/jobs.js
// প্রতি মিনিটের কাজ (services/scheduler.js, 'job' scope)। কোনো ফোন জোড়া না থাকলে কিছুই করে না।
const { pool } = require('../../db');
const ledger = require('./ledger');
const match = require('./match');
const alerts = require('./alerts');

const SILENT_MINUTES = 15;
const RAW_DAYS = 90;

async function checkSilent() {
  const rows = (await pool.query(
    `SELECT id, name, battery, COALESCE(last_seen_at, created_at) AS seen FROM sms_devices
      WHERE status = 'active' AND COALESCE(last_seen_at, created_at) < NOW() - make_interval(mins => $1)`, [SILENT_MINUTES])).rows;
  for (const d of rows) {
    await alerts.raise(`silent:${d.id}`, `ফোন "${d.name}" ${SILENT_MINUTES} মিনিট ধরে চুপ`,
      [`শেষ যোগাযোগ: ${new Date(d.seen).toLocaleString('en-GB', { timeZone: 'Asia/Dhaka' })}`, d.battery === null ? '' : `শেষ ব্যাটারি: ${d.battery}%`, 'ফোন চালু, নেট ও অ্যাপ দেখুন।'].filter(Boolean));
  }
  return rows.length;
}

async function tick() {
  if (!(await pool.query('SELECT 1 FROM sms_devices LIMIT 1')).rows[0]) return 'কোনো ফোন জোড়া নেই';
  const held = await ledger.checkHolds();
  const retried = await match.retryMissed();
  const fakes = await match.reportFakes();
  const expired = (await pool.query("UPDATE sms_records SET status = 'expired' WHERE status = 'unused' AND phone_time < NOW() - INTERVAL '60 minutes'")).rowCount;
  const silent = await checkSilent();
  await alerts.flushDue();
  await pool.query('DELETE FROM sms_nonces WHERE expires_at < NOW()');
  await pool.query("DELETE FROM sms_pair_codes WHERE expires_at < NOW() - INTERVAL '1 day'");
  const purged = (await pool.query('UPDATE sms_records SET raw_text = NULL WHERE raw_text IS NOT NULL AND received_at < NOW() - make_interval(days => $1)', [RAW_DAYS])).rowCount;
  return `hold ${held}, আবার চেষ্টা ${retried}, সন্দেহজনক ${fakes}, মেয়াদ শেষ ${expired}, চুপ ফোন ${silent}, মূল লেখা মোছা ${purged}`;
}

module.exports = { tick, checkSilent, SILENT_MINUTES, RAW_DAYS };
