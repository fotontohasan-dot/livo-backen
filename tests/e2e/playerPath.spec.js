// মোবাইলে সাধারণ ইউজারের পুরো পথ: রেজিস্ট্রেশন → PIN ও অ্যাকাউন্ট → ডিপোজিট → খেলা → পাসওয়ার্ড রিসেট → সাথে সাথে PIN দিয়ে উইথড্র।
// অ্যাডমিনের অনুমোদন ও টার্নওভার পূরণ ডাটাবেসে বসানো হয়; আসল অনুমোদন ও টার্নওভার tests/integration/fullPlayerPath.test.js-এ।
const { test, expect, devices } = require('@playwright/test');
const { Pool } = require('pg');
const crypto = require('crypto');

const pool = new Pool({ connectionString: process.env.DATABASE_URL, ssl: false });
const username = `pp${Date.now().toString().slice(-9)}`;
const [P1, P2, PIN, NUMBER] = ['FirstPass12345', 'SecondPass67890', '582913', '01711113333'];
const { defaultBrowserType, ...pixel } = devices['Pixel 5'];
test.use(pixel);
test.setTimeout(90000);
let method; let matchId;

test.afterAll(async () => {
  await pool.query("DELETE FROM site_settings WHERE key = 'withdrawal_window_mode'");
  if (method) await pool.query('DELETE FROM payment_methods WHERE id = $1', [method]);
  if (matchId) await pool.query("UPDATE matches SET status = 'finished' WHERE id = $1", [matchId]);
  await pool.end();
});

test('রেজিস্ট্রেশন থেকে রিসেটের পরের উইথড্র পর্যন্ত', async ({ page, context }) => {
  const octet = () => Math.floor(Math.random() * 250) + 1;
  await context.setExtraHTTPHeaders({ 'X-Forwarded-For': `10.${octet()}.${octet()}.${octet()}` });
  await context.addCookies([{ name: 'bet420_age_verified', value: '1', domain: 'localhost', path: '/' }]);
  await context.route((url) => url.hostname !== 'localhost', (route) => route.abort());
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('response', (r) => { if (r.status() >= 500) errors.push(`${r.status()} ${r.url()}`); });
  const open = (path) => page.goto(path, { waitUntil: 'domcontentloaded' });
  const human = () => page.waitForTimeout(2000); // ফর্ম খোলার সাথে সাথে জমা দিলে বট ধরা হয়
  const one = async (sql, p) => (await pool.query(sql, p)).rows[0];

  await open('/register');
  await page.fill('#username', username);
  await page.fill('#password', P1);
  await page.fill('#confirmPassword', P1);
  await human();
  await Promise.all([page.waitForURL((u) => !u.pathname.includes('/register')), page.click('#registerSubmitBtn')]);
  const { id } = await one('SELECT id FROM users WHERE username = $1', [username]);
  await pool.query("INSERT INTO site_settings (key, value) VALUES ('withdrawal_window_mode', 'open') ON CONFLICT (key) DO UPDATE SET value = 'open'");
  method = (await one("INSERT INTO payment_methods (method, account_number, account_name, account_type, status) VALUES ('nagad', '01712345678', 'E2E', 'agent', 'active') RETURNING id")).id;

  await test.step('PIN', async () => {
    await open('/profile/security/security');
    await page.locator('[data-pin-form="create"]').first().click();
    const form = page.locator('form[action="/profile/withdraw-pin/create"]:visible');
    await form.locator('[name="pin"]').fill(PIN);
    await form.locator('[name="confirmPin"]').fill(PIN);
    await form.locator('button[type="submit"]').click();
    await expect.poll(async () => (await one('SELECT withdraw_pin_hash IS NOT NULL AS ok FROM users WHERE id = $1', [id])).ok).toBe(true);
  });
  await test.step('ডিপোজিট', async () => {
    await open('/payment/deposit');
    await page.fill('#amountInput', '500');
    await page.click('#depNextBtn');
    await page.fill('input[name="transaction_id"]', `E2EPP${Date.now()}`);
    await page.fill('input[name="account_number"]', NUMBER);
    await page.click('#depSubmitBtn');
    await expect.poll(async () => (await one("SELECT COUNT(*)::int AS n FROM payment_requests WHERE user_id = $1 AND type = 'deposit' AND status = 'pending'", [id])).n).toBe(1);
    await pool.query("UPDATE payment_requests SET status = 'approved' WHERE user_id = $1", [id]);
    await pool.query('UPDATE users SET coins = coins + 500 WHERE id = $1', [id]);
  });
  await test.step('বাজি', async () => {
    matchId = (await one("INSERT INTO matches (title, team_a, team_b, sport, status) VALUES ('E2E Match', 'X', 'Y', 'cricket', 'live') RETURNING id")).id;
    await pool.query(`INSERT INTO markets (match_id, type, name, odds, status) VALUES ($1, 'match_winner', 'Match Winner', '{"X":1.80,"Y":2.10}', 'open')`, [matchId]);
    await open(`/matches/${matchId}`);
    await page.locator('.odds.back[data-runner="X"]').first().click();
    await page.fill('#bsStake', '50');
    await page.click('#bsPlace');
    await expect.poll(async () => (await one('SELECT COUNT(*)::int AS n FROM bets WHERE user_id = $1 AND stake = 50', [id])).n).toBe(1);
  });
  await test.step('রিসেট ও নতুন পাসওয়ার্ডে লগইন', async () => {
    await page.goto('about:blank'); // আগের পাতার চলমান অনুরোধ কুকি মোছার পরে নতুন অতিথি-সেশন বসালে ফর্মের টোকেন মেলে না
    await context.clearCookies({ name: /^(?!bet420_age_verified)/ });
    await open('/forgot-password');
    await page.fill('#identifier', username);
    await expect(page.locator('#password')).toHaveCount(0);
    await human();
    await page.locator('form[action="/forgot-password"] button[type="submit"]').click();
    await expect(page.locator('body')).toContainText('অনুরোধ নেওয়া হয়েছে');
    // মেইলে লিংক পৌঁছানোর পরীক্ষা tests/security/hard.js reset-এ; এখানে মেইলের টোকেনের জায়গায় নিজের একটা
    const token = crypto.randomBytes(32).toString('hex');
    await one("UPDATE users SET reset_token = $2, reset_token_expiry = NOW() + INTERVAL '15 minutes' WHERE username = $1 RETURNING id", [username, crypto.createHash('sha256').update(token).digest('hex')]);
    await open(`/reset-password/${token}`);
    await page.fill('input[name="password"]', P2);
    await page.fill('input[name="confirmPassword"]', P2);
    await Promise.all([page.waitForURL('**/login'), page.locator('form button[type="submit"]').last().click()]);
    await page.fill('#identifier', username);
    await page.fill('#password', P2);
    await human();
    await Promise.all([page.waitForURL((u) => !u.pathname.includes('/login')), page.click('#loginSubmitBtn')]);
  });
  await test.step('সাথে সাথে উইথড্র', async () => {
    await open('/payment/withdraw');
    await page.locator('#addWalletLink').click();
    await page.waitForURL('**/profile/cards?from=withdraw');
    await page.selectOption('#ewalletTypeField select', 'bKash');
    await page.locator('#bottomSheet input[name="account_number"]').fill(NUMBER);
    await Promise.all([page.waitForURL('**/payment/withdraw'), page.locator('#bottomSheet .sheet-submit').click()]);
    await page.fill('#withdrawForm input[name="amount"]', '300');
    await page.fill('#withdrawForm input[name="withdraw_pin"]', PIN);
    await page.locator('#withdrawSubmitBtn').click();
    await Promise.all([page.waitForURL('**/payment/history'), page.locator('.uc-ok').click()]);
  });
  const rows = (await pool.query("SELECT account_number, amount::int, status FROM payment_requests WHERE user_id = $1 AND type = 'withdraw'", [id])).rows;
  expect(rows).toEqual([{ account_number: NUMBER, amount: 300, status: 'pending' }]);
  expect(errors).toEqual([]);
});
