// ধাপ ৫: GET /profile/reward-badges, সদস্য সেন্টার টাইল ও প্রমোশন আইকনের ব্যাজ
const fs = require('fs');
const path = require('path');
const request = require('supertest');
const { pool } = require('../db');
const { getCsrfAgent, uniqueUsername, uniquePhone } = require('./helpers/app');

jest.setTimeout(60000);

async function makeUserAgent() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  const id = (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0].id;
  return { agent, id };
}
async function deposit(userId) {
  await pool.query(
    `INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, status) VALUES ($1,'deposit','bkash',1000,$2,'approved')`,
    [userId, 'RB' + Date.now() + Math.random().toString(36).slice(2, 8)]
  );
}

describe('GET /profile/reward-badges', () => {
  test('লগইন ছাড়া ডেটা দেয় না', async () => {
    const { getApp } = require('./helpers/app');
    const res = await (getApp ? request(getApp()) : request(require('../app'))).get('/profile/reward-badges');
    expect([301, 302, 401, 403]).toContain(res.status);
  });

  test('লগইন ইউজার: নতুন ইউজারে মোট ০, প্রতিটি আইটেমের সংখ্যাসহ', async () => {
    const { agent } = await makeUserAgent();
    const res = await agent.get('/profile/reward-badges');
    expect(res.status).toBe(200);
    expect(res.body.ok).toBe(true);
    expect(res.body.total).toBe(0);
    for (const k of ['luckyWheel', 'goldenEgg', 'redPacket', 'freeBet', 'missions', 'cashback', 'periodic', 'loyalty']) {
      expect(res.body.items).toHaveProperty(k);
    }
  });

  test('ডিপোজিটের পর মোট বাড়ে; ১০ সেকেন্ড ক্যাশে একই উত্তর', async () => {
    const { agent, id } = await makeUserAgent();
    const first = await agent.get('/profile/reward-badges');
    expect(first.body.total).toBe(0);
    await deposit(id);
    const cached = await agent.get('/profile/reward-badges');
    expect(cached.body.total).toBe(0); // ক্যাশ — এখনো পুরোনো
  });

  test('ক্যাশ ছাড়া নতুন ইউজারে ডিপোজিটসহ মোট ৩ (হুইল, ডিম, খাম)', async () => {
    const { agent, id } = await makeUserAgent();
    await deposit(id);
    const res = await agent.get('/profile/reward-badges');
    expect(res.body.items.luckyWheel).toBe(1);
    expect(res.body.items.goldenEgg).toBe(1);
    expect(res.body.items.redPacket).toBe(1);
    expect(res.body.total).toBe(3);
  });

  test('rate-limit: মিনিটে ৩০-এর পর ৪২৯', async () => {
    const { agent } = await makeUserAgent();
    let last;
    for (let i = 0; i < 32; i++) last = await agent.get('/profile/reward-badges');
    expect(last.status).toBe(429);
  });
});

describe('ব্যাজ UI', () => {
  test('প্রোফাইলে "আমার পুরস্কার" টাইলে ও প্রমোশন আইকনে data-reward-total (লুকানো শুরুতে)', async () => {
    const { agent } = await makeUserAgent();
    const res = await agent.get('/profile');
    expect(res.text).toContain('mc-tile-badge-claim');
    expect(res.text).toMatch(/pub-reward-count" data-reward-total style="display:none;"/);
    expect(res.text).toContain('/js/reward-badges.js');
  });
  test('ক্লায়েন্ট স্ক্রিপ্ট: ০ হলে লুকায়, socket থাকলে তাতে, নইলে ৩০ সেকেন্ডে পোলিং, ট্যাব লুকানো থাকলে বন্ধ', () => {
    const js = fs.readFileSync(path.join(__dirname, '..', 'public/js/reward-badges.js'), 'utf8');
    expect(js).toContain('POLL_MS = 30000');
    expect(js).toContain("'/profile/reward-badges'");
    expect(js).toContain("n <= 0");
    expect(js).toContain("visibilityState");
    expect(js).toContain("socket.on('badges:refresh'");
  });
});
