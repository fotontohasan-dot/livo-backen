// ধাপ ৪ — শুধু UI: আয়ের লক্ষ্য, মিশন ট্যাব/টাইমলাইন, রিবেট ট্যাব, হুইল ডিজাইন (স্পিন লজিক অপরিবর্তিত), ট্রেজার বক্স।
const { pool } = require('../db');
const { getCsrfAgent, uniqueUsername, uniquePhone } = require('./helpers/app');
const fs = require('fs');
const path = require('path');

jest.setTimeout(60000);

async function login() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  return agent;
}

describe('ধাপ ৪ UI', () => {
  let agent;
  beforeAll(async () => { agent = await login(); });

  test('রেফারেল: আয়ের লক্ষ্য কার্ড, স্ট্যাটের IDs অক্ষত', async () => {
    const html = (await agent.get('/profile/referral')).text;
    expect(html).toContain('eg-goal');
    expect(html).toContain('eg-tile');
  });

  test('মিশন: ট্যাব ও টাইমলাইন কার্ড', async () => {
    const res = await agent.get('/profile/missions');
    expect(res.status).toBe(200);
    expect(res.text).toContain('rw-tabs');
    expect(res.text).toContain('ms-');
  });

  test('ক্যাশব্যাক: রিবেট ট্যাব ও সারি', async () => {
    const res = await agent.get('/profile/cashback');
    expect(res.status).toBe(200);
    expect(res.text).toContain('rw-tabs');
    expect(res.text).toContain('rb-');
    expect(res.text).toContain('rb-wrap');
    expect(res.text).toContain('class="rb-claim"');
  });

  test('আমার পুরস্কার: ট্রেজার ভাসমান বাটন (প্রমোশনে আর নেই)', async () => {
    const promo = await agent.get('/promotions');
    expect(promo.text).not.toContain('data-reward-modal="treasure"');
    const res = await agent.get('/profile/rewards');
    expect(res.text).toContain('rm-fab');
    expect(res.text).toContain('data-reward-modal="treasure"');
  });

  test('হুইল: ডিজাইন বদলেছে, স্পিন লজিক/এন্ডপয়েন্ট একই', () => {
    const js = fs.readFileSync(path.join(__dirname, '../public/js/reward-flows.js'), 'utf8');
    expect(js).toContain('createRadialGradient');
    expect(js).toContain('/profile/wheel/spin');
  });
});
