// নতুন IP/ডিভাইস থেকে সাধারণ ইউজারের লগইন আটকায় না — সর্বোচ্চ একটা ইমেইল-কোড চাওয়া হয়।
jest.mock('../../services/vpnDetection', () => ({ checkIp: jest.fn() }));
const request = require('supertest');
const { pool } = require('../../db');
const { checkIp } = require('../../services/vpnDetection');
const { app, extractCsrfToken, uniqueUsername, uniquePhone, fakeIp, wrapAgentWithIp, getCsrfAgent } = require('../helpers/app');

const PASSWORD = 'SecurePass123';
const intel = (o) => ({ isVpn: false, isProxy: false, isTor: false, isHosting: false, riskScore: 0, isp: null, countryCode: null, ...o });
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

beforeEach(() => checkIp.mockResolvedValue(intel()));

test('পরপর ৪টা নতুন IP ও দুই রকম ডিভাইস — প্রতিবারই সরাসরি ঢোকে', async () => {
  const u = await user(true);
  for (const ua of [LAPTOP, PHONE, LAPTOP, PHONE]) {
    const { agent, res } = await login(u, ua);
    expect(res.headers.location).not.toMatch(/login|verify-access/);
    expect(await inside(agent)).toBe(true);
  }
});
test.each([['VPN/প্রক্সি', { isVpn: true, isProxy: true, riskScore: 60 }, false], ['VPN সার্ভার (ডেটাসেন্টার)', { isVpn: true, isProxy: true, isHosting: true, riskScore: 80 }, false], ['Tor', { isTor: true, riskScore: 90 }, false],
  ['যাচাই করা ইমেইল + সাধারণ প্রক্সি', { isVpn: true, isProxy: true, riskScore: 60 }, true]])('%s: লগইন আটকায় না', async (_n, o, verified) => {
  const u = await user(verified);
  checkIp.mockResolvedValue(intel(o));
  const { agent, res } = await login(u, LAPTOP);
  expect(res.headers.location).not.toMatch(/login|verify-access/);
  expect(await inside(agent)).toBe(true);
});
test('বেশি ঝুঁকির IP + যাচাই করা ইমেইল: ব্লক নয়, ইমেইলের কোড দিলে ঢোকে', async () => {
  const u = await user(true);
  checkIp.mockResolvedValue(intel({ isVpn: true, isProxy: true, isHosting: true, riskScore: 80 }));
  const { agent, res } = await login(u, LAPTOP);
  expect(res.headers.location).toBe('/verify-access');
  const code = (await pool.query(`SELECT s.code FROM step_up_verifications s JOIN users u ON u.id=s.user_id WHERE u.username=$1 ORDER BY s.id DESC LIMIT 1`, [u])).rows[0].code;
  const page = await agent.get('/verify-access');
  await agent.post('/verify-access').type('form').send({ code, _csrf: extractCsrfToken(page.text) });
  expect(await inside(agent)).toBe(true);
});
test('IP যাচাইয়ের সার্ভিস বন্ধ থাকলেও লগইন চলে', async () => {
  const u = await user(true);
  checkIp.mockRejectedValue(new Error('down'));
  expect(await inside((await login(u, PHONE)).agent)).toBe(true);
});
