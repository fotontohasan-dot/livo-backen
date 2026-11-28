// tests/security/claimRateLimit.test.js
// claimLimiter (প্রতি ইউজার মিনিটে ১০) এখন সব বোনাস-ক্লেইম পথে। আসল HTTP; প্রতি এন্ডপয়েন্টে আলাদা ইউজার।
// প্রথম ১০ রিকোয়েস্ট ৪২৯ নয়; ১১তম থেকে ৪২৯।
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken } = require('../helpers/app');

async function makeUser() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123',
    confirmPassword: 'SecurePass123', _csrf: token
  });
  const page = await agent.get('/profile');
  return { agent, csrf: extractCsrfToken(page.text) };
}
afterAll(async () => { await pool.end().catch(() => {}); });

const PATHS = [
  '/profile/cashback/claim',
  '/profile/loyalty/redeem',
  '/profile/freebet/claim/999999',
  '/profile/share/claim',
  '/profile/missions/claim/999999',
  '/profile/rewards/claim',
  '/coins/daily-bonus'
];

describe.each(PATHS)('claimLimiter: POST %s', (path) => {
  test('১০টি পর্যন্ত চলে, তারপর ৪২৯', async () => {
    const u = await makeUser();
    const statuses = [];
    for (let i = 0; i < 12; i++) {
      const r = await u.agent.post(path).type('form').send({ _csrf: u.csrf, points: 1, category: 'sports' }).redirects(0);
      statuses.push(r.status);
    }
    expect(statuses.slice(0, 10).every((s) => s !== 429)).toBe(true);
    expect(statuses.slice(10).every((s) => s === 429)).toBe(true);
  });
});
