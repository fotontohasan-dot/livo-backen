// মোবাইল: সেভ করা অ্যাকাউন্ট নেই এমন ইউজার উইথড্র পাতা থেকেই অ্যাকাউন্ট যোগ করে ফিরে এসে টাকা তোলে।
const { test, expect, devices } = require('@playwright/test');
const bcrypt = require('bcryptjs');
const { Pool } = require('pg');

const pool = new Pool({ connectionString: process.env.DATABASE_URL, ssl: false });
const username = `wa${Date.now().toString().slice(-9)}`;
const PASSWORD = 'SecurePass123';
const PIN = '482915';
const { defaultBrowserType, ...pixel } = devices['Pixel 5'];
test.use(pixel);
test.setTimeout(30000);

test.afterAll(async () => {
  await pool.query("DELETE FROM site_settings WHERE key = 'withdrawal_window_mode'");
  await pool.end();
});

test('অ্যাকাউন্ট যোগ করে উইথড্র পাতায় ফেরা ও টাকা তোলা', async ({ page, context }) => {
  const octet = () => Math.floor(Math.random() * 250) + 1;
  await context.setExtraHTTPHeaders({ 'X-Forwarded-For': `10.${octet()}.${octet()}.${octet()}` });
  await context.addCookies([{ name: 'bet420_age_verified', value: '1', domain: 'localhost', path: '/' }]);
  await context.route((url) => url.hostname !== 'localhost', (route) => route.abort());
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('response', (r) => { if (r.status() >= 500) errors.push(`${r.status()} ${r.url()}`); });

  await page.goto('/register', { waitUntil: 'domcontentloaded' });
  await page.fill('#username', username);
  await page.fill('#password', PASSWORD);
  await page.fill('#confirmPassword', PASSWORD);
  await page.waitForTimeout(2000); // ফর্ম খোলার সাথে সাথে জমা দিলে বট ধরা হয়
  await Promise.all([page.waitForURL((u) => !u.pathname.includes('/register')), page.click('#registerSubmitBtn')]);
  const id = (await pool.query('UPDATE users SET coins = 1000, withdraw_pin_hash = $2 WHERE username = $1 RETURNING id',
    [username, await bcrypt.hash(PIN, 4)])).rows[0].id;
  await pool.query(`INSERT INTO kyc_requests (user_id, full_name, document_type, document_number, status) VALUES ($1, 'Test User', 'nid', '1234567890', 'approved')`, [id]);
  await pool.query(`INSERT INTO site_settings (key, value) VALUES ('withdrawal_window_mode', 'open') ON CONFLICT (key) DO UPDATE SET value = 'open'`);

  await page.goto('/payment/withdraw', { waitUntil: 'domcontentloaded' });
  await expect(page.locator('#withdrawSubmitBtn')).toBeDisabled();
  await page.locator('#addWalletLink').click();
  await page.waitForURL('**/profile/cards?from=withdraw');
  const number = page.locator('#bottomSheet input[name="account_number"]');
  await expect(number).toBeInViewport();
  await page.selectOption('#ewalletTypeField select', 'bKash');
  await number.fill('01711112222');
  await Promise.all([page.waitForURL('**/payment/withdraw'), page.locator('#bottomSheet .sheet-submit').click()]);

  await expect(page.locator('#addWalletLink')).toHaveCount(0);
  await expect(page.locator('#walletSelect')).toContainText('01711112222');
  // মোবাইলে পাশে স্ক্রল হয় না
  expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(1);
  await page.fill('#withdrawForm input[name="amount"]', '500');
  await page.fill('#secPassword', PASSWORD);
  await page.fill('#withdrawForm input[name="withdraw_pin"]', PIN);
  await page.locator('#withdrawSubmitBtn').click();
  const confirm = page.locator('.uc-ok');
  await Promise.all([page.waitForURL('**/payment/history'), confirm.click()]);
  const rows = (await pool.query("SELECT account_number, amount::int, status FROM payment_requests WHERE user_id = $1 AND type = 'withdraw'", [id])).rows;
  expect(rows).toEqual([{ account_number: '01711112222', amount: 500, status: 'pending' }]);
  expect(errors).toEqual([]);
});
