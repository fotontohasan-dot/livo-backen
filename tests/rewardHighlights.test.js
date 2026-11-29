// ধাপ ৪: প্রমোশন/রিওয়ার্ড পেজে ক্লেইম-বাকি আইটেমের হাইলাইট; rewardBadges সার্ভিসের গণনা
const { pool } = require('../db');
const { getCsrfAgent, uniqueUsername, uniquePhone } = require('./helpers/app');
const { getRewardBadges } = require('../services/rewardBadges');
const redpacket = require('../services/redpacket');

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
    [userId, 'HL' + Date.now() + Math.random().toString(36).slice(2, 8)]
  );
}

describe('rewardBadges সার্ভিস', () => {
  test('ডিপোজিট ছাড়া: হুইল/ডিম/খাম ০; ডিপোজিটের পর ১ করে; খাম খুললে খামের ব্যাজ ০', async () => {
    const { id } = await makeUserAgent();
    let b = await getRewardBadges(id);
    expect(b.items.luckyWheel).toBe(0); expect(b.items.goldenEgg).toBe(0); expect(b.items.redPacket).toBe(0);
    expect(b.total).toBe(0);
    await deposit(id);
    b = await getRewardBadges(id);
    expect(b.items.luckyWheel).toBe(1); expect(b.items.goldenEgg).toBe(1); expect(b.items.redPacket).toBe(1);
    expect(b.total).toBe(3);
    expect((await redpacket.claimRedPacket(id, 'bn')).ok).toBe(true);
    b = await getRewardBadges(id);
    expect(b.items.redPacket).toBe(0);
    expect(b.total).toBe(2);
  });
  test('সক্রিয় ফ্রি বেট গোনা হয়', async () => {
    const { id } = await makeUserAgent();
    await pool.query(`INSERT INTO free_bets (user_id, amount, reason, status) VALUES ($1, 50, 'hl-test', 'active')`, [id]);
    expect((await getRewardBadges(id)).items.freeBet).toBe(1);
  });
});

describe('রিওয়ার্ড পেজের হাইলাইট', () => {
  test('ক্লেইম বাকি না থাকলে ধূসর, লাল ডট নেই', async () => {
    const { agent } = await makeUserAgent();
    const res = await agent.get('/profile/rewards');
    expect(res.status).toBe(200);
    expect(res.text).toContain('rw-gray');
    expect(res.text).not.toContain('data-rw="luckyWheel"');
  });
  test('ডিপোজিটের পর হুইল/ডিম/খামে লাল ডট ও স্পন্দিত ক্লেইম চিহ্ন', async () => {
    const { agent, id } = await makeUserAgent();
    await deposit(id);
    await pool.query(`INSERT INTO free_bets (user_id, amount, reason, status) VALUES ($1, 50, 'hl-test', 'active')`, [id]);
    const res = await agent.get('/profile/rewards');
    expect(res.text).toContain('data-rw="luckyWheel"');
    expect(res.text).toContain('data-rw="freeBet"');
    expect(res.text).toMatch(/id="goldenEggDot" data-rw="goldenEgg"(?! hidden)/);
    expect(res.text).toContain('rw-claim');
    expect(res.text).toContain('@keyframes rwPulse');
  });
  test('ক্লেইম-লজিক অপরিবর্তিত: ক্লেইম ফর্ম/রুট আগের মতোই', async () => {
    const { agent } = await makeUserAgent();
    const res = await agent.get('/profile/rewards');
    expect(res.text).toContain('href="/profile/wheel"');
    expect(res.text).toContain('href="/profile/missions"');
    expect(res.text).toContain('href="/profile/cashback"');
  });
});
