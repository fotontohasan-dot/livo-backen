// ধাপ ৫: GET /profile/reward-badges, সদস্য সেন্টার টাইল ও প্রমোশন আইকনের ব্যাজ
const fs = require('fs');
const path = require('path');
const { pool } = require('../db');
const { getCsrfAgent, freshRequest, uniqueUsername, uniquePhone } = require('./helpers/app');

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
    const res = await freshRequest().get('/profile/reward-badges');
    expect([301, 302, 401, 403]).toContain(res.status);
  });

  test('লগইন ইউজার: নতুন ইউজারে মোট ০, প্রতিটি আইটেমের সংখ্যাসহ', async () => {
    const { agent } = await makeUserAgent();
    const res = await agent.get('/profile/reward-badges');
    expect(res.status).toBe(200);
    expect(res.body.ok).toBe(true);
    expect(res.body.total).toBe(0);
    for (const k of ['luckyWheel', 'goldenEgg', 'redPacket', 'freeBet', 'missions', 'cashback', 'periodic', 'loyalty', 'sportsTurnover', 'badges', 'streak', 'vipCard']) {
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

  test('স্পোর্টস টার্নওভার, ব্যাজ, স্ট্রিক ও ভিআইপি কার্ডও গোনা হয়; ক্লেমের পরে সংখ্যা কমে', async () => {
    const { agent, id } = await makeUserAgent();
    await deposit(id);
    const today = require('../utils/businessTime').today();
    await pool.query('INSERT INTO user_daily_rewards (user_id, reward_date, sports_turnover) VALUES ($1, $2, 6000)', [id, today]);
    await pool.query("INSERT INTO user_badges (user_id, badge_code, reward) VALUES ($1, 'first_bet', 20)", [id]);
    await pool.query('INSERT INTO streak_bonuses (user_id, streak, amount) VALUES ($1, 3, 5)', [id]);
    await pool.query("INSERT INTO vip_scratch_cards (user_id, to_level, level_name, amount) VALUES ($1, 1, 'Silver', 200)", [id]);
    const before = (await agent.get('/profile/reward-badges')).body;
    expect(before.items).toMatchObject({ sportsTurnover: 1, badges: 1, streak: 1, vipCard: 1 });
    expect(before.total).toBe(7);
    const token = (await agent.get('/csrf-token')).body.token;
    await agent.post('/profile/badges/first_bet/claim').set('X-CSRF-Token', token).send({});
    expect((await agent.get('/profile/reward-badges')).body.total).toBe(6); // ১০ সেকেন্ড অপেক্ষা নয়
  });

  test('rate-limit: মিনিটে ৩০-এর পর ৪২৯', async () => {
    const { agent } = await makeUserAgent();
    let last;
    for (let i = 0; i < 32; i++) last = await agent.get('/profile/reward-badges');
    expect(last.status).toBe(429);
  });
});

describe('ব্যাজ UI', () => {
  test('প্রোফাইলে "আমার পুরস্কার" টাইলে ও নিচের প্রোফাইল আইকনে data-reward-total (লুকানো শুরুতে)', async () => {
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

describe('উপরের মেসেজ আইকন ও সাইড মেনু', () => {
  test('পাঠানো মেসেজের সংখ্যা আসে, পাতা খুললে মুছে যায়; ঘণ্টা নেই, চ্যাট নিচের সেবায়', async () => {
    const { agent, id } = await makeUserAgent();
    const inbox = async () => (await agent.get('/notifications/badges')).body.inbox;
    const start = await inbox();
    await pool.query("INSERT INTO notifications (user_id, title, message, type, category) VALUES ($1, 'ক', 'খ', 'announcement', 'message'), ($1, 'গ', 'ঘ', 'info', 'general')", [id]);
    expect(await inbox()).toBe(start + 2);
    const home = (await agent.get('/')).text;
    expect(home).toMatch(/href="\/notifications"[\s\S]{0,160}fa-envelope[\s\S]{0,80}data-badge="inbox"/);
    expect(home).not.toContain('fa-bell"></i>\n          <span class="badge-dot"');
    expect(home).not.toContain('href="/profile/chat" class="nav-icon-link"');
    for (const h of ['/payment/deposit', '/payment/withdraw', '/extra/invitation', '/profile/history', '/chat', '/app/update', '/lang/en', '/logout']) expect(home.slice(home.indexOf('id="sideMenu"'), home.indexOf('id="menuOverlay"'))).toContain(`href="${h}"`);
    await agent.get('/notifications');
    expect(await inbox()).toBe(0);
  });
});
