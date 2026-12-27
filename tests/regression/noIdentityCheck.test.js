// পরিচয়পত্র যাচাই (KYC) মালিকের সিদ্ধান্তে পুরো বাদ: পাতা নেই, উইথড্র তার জন্য আটকায় না, কোডে ফেরেও না।
const { execFileSync } = require('node:child_process');
const path = require('node:path');
const { pool } = require('../../db');
const { makeWithdrawUser, withdraw, openWithdrawWindow } = require('../helpers/withdrawUser');

const GONE = ['/kyc', '/extra/kyc'];

test('পুরনো ঠিকানা ৪০৪', async () => {
  const u = await makeWithdrawUser(0);
  for (const p of GONE) expect([p, (await u.agent.get(p)).status]).toEqual([p, 404]);
});

test('সেটিং চালু থেকে গেলেও (পুরনো ডাটাবেস) উইথড্র হয়', async () => {
  await openWithdrawWindow();
  await pool.query("INSERT INTO site_settings (key, value) VALUES ('kyc_required_for_withdrawal', '1') ON CONFLICT (key) DO UPDATE SET value = '1'");
  try {
    const u = await makeWithdrawUser(5000);
    await withdraw(u, 500);
    expect((await pool.query("SELECT COUNT(*)::int AS n FROM payment_requests WHERE user_id = $1 AND type = 'withdraw'", [u.id])).rows[0].n).toBe(1);
  } finally { await pool.query("DELETE FROM site_settings WHERE key IN ('kyc_required_for_withdrawal', 'withdrawal_window_mode')"); }
});

test('RLS_TABLES-এ পুরনো নাম থাকলেও বুট আটকায় না', () => {
  const { enabledTables } = require('../../services/rowSecurity');
  expect(() => enabledTables({ RLS_TABLES: 'bank_cards,kyc_requests' })).not.toThrow();
});

test('রুট, সার্ভিস, পাতা ও লেখায় আর নেই', () => {
  const left = (() => {
    try {
      return execFileSync('grep', ['-rliI', 'kyc', 'app.js', 'migrations.js', 'routes', 'services', 'middleware', 'utils', 'views', 'locales', 'config', 'public/js', 'public/css', 'server-rs/src'],
        { cwd: path.join(__dirname, '../..'), encoding: 'utf8' }).trim().split('\n');
    } catch (e) { if (e.status === 1) return []; throw e; }
  })();
  expect(left.sort()).toEqual(['migrations.js', 'server-rs/src/schema.rs', 'services/rowSecurity.js']); // শুধু জমা তথ্য মোছা, আর পুরনো RLS_TABLES সহ্য করার নামটুকু
});
