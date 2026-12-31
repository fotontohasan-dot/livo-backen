// tests/e2e/adminHost.spec.js
// আলাদা অ্যাডমিন ডোমেইন (ADMIN_HOST): নতুন ব্রাউজারে লগইন, ২FA, ফর্ম, লাইভ সকেট ওই ডোমেইনেই চলে; মূল ডোমেইনে অ্যাডমিন নেই।
// নিজের সার্ভার নিজের পোর্টে চালায়। একই চালানোয় দেখা হয় লগে পাসওয়ার্ড, কোড, টোকেন বা কুকি লেখা থাকে না।
const { test, expect } = require('@playwright/test'); const { spawn } = require('child_process'); const http = require('http'); const { q, insert, newUser, id, otp, KEY, PASSWORD, CSRF, session } = require('./attackTools');
const PORT = 3177; const BOT = 3178; const sent = []; let telegram; const SITE = `localhost:${PORT}`; const ADMIN = `panel.localhost:${PORT}`; let server; let log = '';
const get = (host, path, headers = {}) => new Promise((resolve, reject) => { http.get({ host: '127.0.0.1', port: PORT, path, agent: false, headers: { host, accept: 'text/html', ...headers } }, (r) => { let b = ''; r.on('data', (d) => { b += d; }); r.on('end', () => resolve({ status: r.statusCode, headers: r.headers, body: b })); }).on('error', reject); });

test.beforeAll(async () => {
  telegram = http.createServer((req, res) => { let b = ''; req.on('data', (d) => { b += d; }); req.on('end', () => { sent.push(b); res.setHeader('content-type', 'application/json'); res.end('{"ok":true,"result":{"message_id":1}}'); }); }).listen(BOT, '127.0.0.1');
  server = spawn('./server-rs/target/release/livo_server', { env: { ...process.env, PORT: String(PORT), ADMIN_HOST: 'panel.localhost', PUBLIC_APP_URL: `http://${SITE}`, ALLOWED_ORIGINS: `http://${ADMIN}`, NODE_ENV: 'development', TELEGRAM_FAKE_PORT: String(BOT), TELEGRAM_BOT_TOKEN: '1234567890:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA', TELEGRAM_ADMIN_CHAT_ID: '1' } }); for (const s of [server.stdout, server.stderr]) s.on('data', (d) => { log += d; });
  for (let i = 0; i < 100; i++) { if ((await get(SITE, '/health').catch(() => ({}))).status === 200) return; await new Promise((r) => setTimeout(r, 300)); } throw new Error(log.slice(-2000));
});
test.afterAll(() => { server.kill('SIGTERM'); telegram.close(); });

test('অ্যাডমিন শুধু নিজের ডোমেইনে, আর সেখানে সব চলে', async ({ browser }) => {
  for (const p of ['/admin', '/admin/login', '/admin/users', '/payment/admin/payments', '/chat/admin', '/api/admin/db-gaming/status']) { const r = await get(SITE, p); expect(`${p} ${r.status} ${r.body}`).toBe(`${p} 404 `); }
  expect((await get(SITE, '/login')).status).toBe(200); expect((await get(ADMIN, '/')).headers.location).toBe('/admin/login'); expect((await get(ADMIN, '/admin/login')).status).toBe(200); expect((await get(ADMIN, '/csrf-token')).status).toBe(200); expect((await get(ADMIN, '/profile')).status).not.toBe(200);
  const hash = (await newUser()).password; const boss = await insert('users', { username: `host${id()}`, password: hash, role: 'admin', role_key: 'super_admin', totp_enabled: true, totp_secret: KEY }); const target = await newUser();
  const ctx = await browser.newContext(); const page = await ctx.newPage(); await page.route((u) => !/localhost/.test(u.hostname), (r) => r.abort()); const refused = []; page.on('response', (r) => { if (/localhost/.test(new URL(r.url()).hostname) && r.status() >= 400) refused.push(`${r.status()} ${r.url()}`); });
  const frames = []; page.on('websocket', (w) => { w.on('framereceived', (f) => frames.push(String(f.payload).slice(0, 40))); });
  await page.goto(`http://${ADMIN}/admin/login`); await page.fill('input[name="username"], input[name="identifier"]', boss.username); await page.fill('input[name="password"]', PASSWORD); await page.waitForTimeout(2500); await page.click('button[type="submit"]'); await page.waitForURL(/admin\/login\/2fa/);
  const code = otp(); const box = page.locator('input[name="code"], input[name="token"], input[name="twofa_code"]').first(); await box.fill(code); await page.keyboard.press('Enter').catch(() => {}); /* ছয় অঙ্ক হলে পাতা নিজেও পাঠায় */ await expect.poll(() => new URL(page.url()).pathname, { timeout: 15000 }).not.toContain('/login'); await page.waitForLoadState(); expect(new URL(page.url()).host).toBe(ADMIN); expect(new URL(page.url()).pathname).toMatch(/^\/admin/);
  // ফর্ম: ইউজারের নোট জমা
  await page.goto(`http://${ADMIN}/admin/users/${target.id}?tab=notes`); await page.locator('form[action$="/note"] textarea').first().fill('ডোমেইনের পরীক্ষা'); await page.locator('form[action$="/note"] button[type="submit"]').first().click(); await expect.poll(async () => (await q('SELECT admin_note FROM users WHERE id = $1', [target.id]))[0].admin_note).toBe('ডোমেইনের পরীক্ষা'); expect(new URL(page.url()).host).toBe(ADMIN);
  // লাইভ সকেট: প্রথম ফ্রেম 0{…} (খোলা), পরে 40{…} (যুক্ত)
  await page.goto(`http://${ADMIN}/chat/admin`); await expect.poll(() => frames.some((f) => f.startsWith('0{')) && frames.some((f) => f.startsWith('40')), { timeout: 15000 }).toBe(true); expect(refused).toEqual([]);
  // ঢোকা অবস্থাতেও মূল ডোমেইনে নেই
  const cookies = (await ctx.cookies(`http://${ADMIN}`)).map((c) => `${c.name}=${c.value}`).join('; '); expect((await get(SITE, '/admin', { cookie: cookies })).status).toBe(404);

  const sid = decodeURIComponent((await ctx.cookies(`http://${ADMIN}`)).find((c) => c.name === 'connect.sid').value); const csrf = (await q('SELECT sess FROM user_sessions WHERE sid = $1', [sid.slice(2).split('.')[0]]))[0].sess.csrfSecret; await ctx.close();
  expect(log.length).toBeGreaterThan(100); const leaks = Object.entries({ 'পাসওয়ার্ড': PASSWORD, 'পাসওয়ার্ডের হ্যাশ': hash, '২FA চাবি': KEY, 'সেশন': sid.slice(2, 26), 'CSRF টোকেন': csrf, 'সেশনের চাবি': process.env.SESSION_SECRET, 'ডাটাবেসের ঠিকানা': process.env.DATABASE_URL }).filter(([, v]) => v && log.includes(v)).map(([k]) => k); expect(leaks).toEqual([]); expect(new RegExp(`\\b${code}\\b`).test(log)).toBe(false);
});

test('পাসওয়ার্ড রিসেটের বার্তায় অ্যাডমিন ডোমেইনের লিংক যায়, মূল ডোমেইনের নয়', async () => {
  const u = await newUser(); const g = await session({}); const body = new URLSearchParams({ _csrf: CSRF, identifier: u.username, message: 'কোড পাইনি', website: '' }).toString();
  const status = await new Promise((resolve, reject) => { const req = http.request({ host: '127.0.0.1', port: PORT, method: 'POST', path: '/forgot-password/message', agent: false, headers: { host: SITE, origin: `http://${SITE}`, cookie: g.cookie, accept: 'text/html', 'user-agent': 'Mozilla/5.0 Chrome/140.0', 'content-type': 'application/x-www-form-urlencoded', 'content-length': Buffer.byteLength(body) } }, (r) => { r.resume(); r.on('end', () => resolve(r.statusCode)); }); req.on('error', reject); req.end(body); });
  await expect.poll(() => sent.some((b) => b.includes('কোড পাইনি')), { timeout: 15000, message: `উত্তর ${status}` }).toBe(true); const text = JSON.parse(sent.find((b) => b.includes('কোড পাইনি'))).text;
  expect(text).toContain('https://panel.localhost/admin/password-resets'); expect(text).not.toContain(`${SITE}/admin`);
});
