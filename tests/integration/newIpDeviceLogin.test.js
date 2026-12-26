// যেকোনো নতুন IP (VPN হোক বা না হোক) বা ডিভাইস থেকে সাধারণ ইউজার সরাসরি ঢোকে; কোনো কোড চাওয়া হয় না।
const request = require('supertest');
const { pool } = require('../../db');
const { app, extractCsrfToken, uniqueUsername, uniquePhone, fakeIp, wrapAgentWithIp, getCsrfAgent } = require('../helpers/app');

const PASSWORD = 'SecurePass123';
const PHONE = 'Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36';
const LAPTOP = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15';

async function user(verifiedEmail) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('nd');
  await agent.post('/register').set('User-Agent', PHONE).type('form').send({ username, phone: uniquePhone(), password: PASSWORD, confirmPassword: PASSWORD, _csrf: token });
  if (verifiedEmail) await pool.query('UPDATE users SET email=$2, email_verified=true WHERE username=$1', [username, `${username}@nd.test`]);
  return username;
}
async function login(username, ua) {
  const agent = wrapAgentWithIp(request.agent(app), fakeIp());
  const page = await agent.get('/login').set('User-Agent', ua);
  const res = await agent.post('/login').set('User-Agent', ua).type('form').send({ identifier: username, password: PASSWORD, _csrf: extractCsrfToken(page.text) });
  return { agent, res };
}
const inside = async (agent) => (await agent.get('/profile')).status === 200;

test('পরপর ৪টা নতুন IP ও দুই রকম ডিভাইস — প্রতিবারই সরাসরি ঢোকে', async () => {
  const u = await user(true);
  for (const ua of [LAPTOP, PHONE, LAPTOP, PHONE]) {
    const { agent, res } = await login(u, ua);
    expect(res.headers.location).not.toMatch(/login/);
    expect(await inside(agent)).toBe(true);
  }
});
test('VPN যাচাইয়ের পাতা, সার্ভিস, সেটিং ও লেখা আর নেই', async () => {
  const { execFileSync } = require('node:child_process');
  const { agent } = await login(await user(false), LAPTOP);
  expect((await agent.get('/verify-access')).status).toBe(404);
  let left = '';
  try {
    left = execFileSync('grep', ['-rlP', 'vpnDetection|VPN|is_vpn|checkIp\\(|block_proxy_on_game|verify-access|torproject|ip-api', 'app.js', 'migrations.js', 'routes', 'services', 'middleware', 'views', 'locales', 'config', 'server-rs/src'],
      { cwd: require('node:path').join(__dirname, '../..'), encoding: 'utf8' });
  } catch (e) { if (e.status !== 1) throw e; }
  expect(left).toBe('');
});
