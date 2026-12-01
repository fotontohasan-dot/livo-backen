// পুরস্কার মোডালের শুধু-পড়া রুট: লগইন লাগে, সার্ভারের ঘড়ি/ডেটা থেকে উত্তর, কিছু লেখে না
const { pool } = require('../db');
const { getSegments } = require('../services/wheel');
const { getTodayReward } = require('../services/dailyReward');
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

describe('মোডালের শুধু-পড়া রুট', () => {
  test.each(['/profile/api/reward-reset', '/profile/api/wheel-status', '/profile/api/daily-turnover'])(
    'লগইন ছাড়া %s ডেটা দেয় না', async (url) => {
      const res = await freshRequest().get(url);
      expect([301, 302, 401, 403]).toContain(res.status);
    });

  test('reward-reset: বাকি সেকেন্ড সার্ভারের Asia/Dhaka মধ্যরাত পর্যন্ত (০ < s ≤ ৮৬৪০০)', async () => {
    const { agent } = await makeUserAgent();
    const res = await agent.get('/profile/api/reward-reset');
    expect(res.status).toBe(200);
    expect(res.body.ok).toBe(true);
    expect(res.body.secondsLeft).toBeGreaterThan(0);
    expect(res.body.secondsLeft).toBeLessThanOrEqual(86400);
    const q = await pool.query(
      "SELECT EXTRACT(EPOCH FROM ((date_trunc('day', now() AT TIME ZONE 'Asia/Dhaka') + interval '1 day') - (now() AT TIME ZONE 'Asia/Dhaka')))::int AS s"
    );
    expect(Math.abs(res.body.secondsLeft - q.rows[0].s)).toBeLessThanOrEqual(12); // ১০ সেকেন্ড ক্যাশ + টেস্ট বিলম্ব
  });

  test('wheel-status: ঘরের অঙ্ক সার্ভারের getSegments()-এর সঙ্গে হুবহু; ডিপোজিট ছাড়া locked', async () => {
    const { agent } = await makeUserAgent();
    const res = await agent.get('/profile/api/wheel-status');
    expect(res.status).toBe(200);
    expect(res.body.segments).toEqual(getSegments());
    expect(res.body.canSpin).toBe(false);
    expect(res.body.locked).toBe(true);
  });

  test('wheel-status: ডিপোজিটের পর canSpin true', async () => {
    const { agent, id } = await makeUserAgent();
    await pool.query(
      `INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, status) VALUES ($1,'deposit','bkash',1000,$2,'approved')`,
      [id, 'RM' + Date.now() + Math.random().toString(36).slice(2, 8)]
    );
    const res = await agent.get('/profile/api/wheel-status');
    expect(res.body.canSpin).toBe(true);
    expect(res.body.locked).toBe(false);
  });

  test('daily-turnover: বিদ্যমান getTodayReward-এর সঙ্গে হুবহু (টার্নওভার, টিয়ার)', async () => {
    const { agent, id } = await makeUserAgent();
    const res = await agent.get('/profile/api/daily-turnover?fresh=1');
    const r = await getTodayReward(id);
    expect(res.status).toBe(200);
    expect(res.body.ok).toBe(true);
    expect(res.body.turnover).toBe(r.turnover);
    expect(res.body.claimed).toBe(!!r.claimed);
    expect(res.body.nextTier ? res.body.nextTier.min : null).toBe(r.nextTier ? Number(r.nextTier.min_turnover) : null);
    expect(res.body.nextTier ? res.body.nextTier.bonus : null).toBe(r.nextTier ? Number(r.nextTier.bonus_amount) : null);
  });

  test('রুটগুলো কিছু লেখে না (users/ওয়ালেট অপরিবর্তিত)', async () => {
    const { agent, id } = await makeUserAgent();
    const before = (await pool.query('SELECT coins FROM users WHERE id=$1', [id])).rows[0];
    await agent.get('/profile/api/reward-reset');
    await agent.get('/profile/api/wheel-status');
    await agent.get('/profile/api/daily-turnover?fresh=1');
    const after = (await pool.query('SELECT coins FROM users WHERE id=$1', [id])).rows[0];
    expect(after).toEqual(before);
  });
});

describe('পুরস্কার পাতা', () => {
  test('/promotions-এ আর পুরস্কার-মোডাল হুক নেই (এগুলো এখন আমার পুরস্কারে)', async () => {
    const res = await freshRequest().get('/promotions');
    expect(res.status).toBe(200);
    expect(res.text).not.toContain('data-reward-modal=');
    expect(res.text).not.toContain('data-rm2=');
    expect(res.text).not.toContain('/js/reward-flows.js');
  });

  test('/profile/rewards: হুইল, VIP ও ভাসমান ট্রেজার বক্স মোডাল হুক, স্ক্রিপ্ট ও লেবেল ব্লক সহ', async () => {
    const { agent } = await makeUserAgent();
    const res = await agent.get('/profile/rewards');
    expect(res.status).toBe(200);
    const hooks = (res.text.match(/data-reward-modal="([a-z]+)"/g) || []).sort();
    expect(hooks).toEqual(['data-reward-modal="achievements"', 'data-reward-modal="daily"', 'data-reward-modal="daily"', 'data-reward-modal="egg"', 'data-reward-modal="red"', 'data-reward-modal="treasure"', 'data-reward-modal="vip"', 'data-reward-modal="wheel"']);
    expect(res.text).toContain('href="/profile/wheel"'); // JS ছাড়াও পুরোনো লিংক কাজ করে
    expect(res.text).toContain('/js/reward-modal.js');
    expect(res.text).toContain('/js/reward-flows.js');
    expect(res.text).toContain('id="rm-labels"');
  });

  test('পুরোনো আলাদা পাতার রুট আছে (সরাসরি লিংকের জন্য)', async () => {
    const res = await freshRequest().get('/profile/wheel');
    expect([301, 302, 401, 403]).toContain(res.status); // মোছা হয়নি — লগইনে পাঠায়, ৪০৪ নয়
    expect(res.status).not.toBe(404);
  });
});
