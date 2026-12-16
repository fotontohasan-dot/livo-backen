// GET /profile/modal/:name — শুধু-পড়া ফ্র্যাগমেন্ট রুট (ডিবি লাগে; CI-তে চলে)
const { app, getCsrfAgent, uniqueUsername, uniquePhone } = require('./helpers/app');
const request = require('supertest');

async function makeUserAgent() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  return { agent, username };
}

const NAMES = ['streak', 'badges', 'vip', 'login-history', 'app-download', 'support', 'claim-center', 'referral', 'feedback', 'share', 'responsible', 'loyalty', 'cards'];

describe('GET /profile/modal/:name', () => {
  let agent;
  beforeAll(async () => { ({ agent } = await makeUserAgent()); });

  test.each(NAMES)('%s: লগইন করা ইউজারে 200, শুধু ফ্র্যাগমেন্ট (লেআউট নেই), no-store', async (n) => {
    const res = await agent.get('/profile/modal/' + n).set('X-Requested-With', 'XMLHttpRequest');
    expect(res.status).toBe(200);
    expect(res.headers['cache-control']).toMatch(/no-store/);
    expect(res.text).toMatch(/class="pm-frag" data-pm-title="[^"]+"/);
    expect(res.text).not.toMatch(/<html|<head|<body|bottom-nav/);
  });

  test('অজানা নাম ও পাথ-ট্র্যাভার্সাল চেষ্টা → 404 (খালি)', async () => {
    for (const bad of ['nope', '..%2Fsecurity', 'constructor', '__proto__', 'toString']) {
      const res = await agent.get('/profile/modal/' + bad);
      expect(res.status).toBe(404);
      expect(res.text).toBe('');
    }
  });

  test('লগইন ছাড়া ফ্র্যাগমেন্ট পাওয়া যায় না', async () => {
    const res = await request(app).get('/profile/modal/streak').redirects(0);
    expect([301, 302, 401, 403]).toContain(res.status);
    expect(res.text).not.toMatch(/pm-frag/);
  });

  test('ফ্র্যাগমেন্ট শুধু GET; POST চলে না', async () => {
    const { agent: a2, token } = await getCsrfAgent('/register');
    const res = await a2.post('/profile/modal/streak').type('form').send({ _csrf: token });
    expect([403, 404]).toContain(res.status);
  });

  test('লগইন-হিস্ট্রি পেজিং: page=999 খালি তালিকা বার্তা দেয়, 200', async () => {
    const res = await agent.get('/profile/modal/login-history?page=999');
    expect(res.status).toBe(200);
    expect(res.text).toContain('pm-frag');
  });

  test('পুরনো পেজগুলো (ফলব্যাক) এখনো কাজ করে', async () => {
    for (const p of ['/profile/streak', '/profile/badges', '/profile/vip', '/profile/login-history', '/profile/app-download', '/profile/support', '/profile/claim-center', '/profile/referral', '/profile/feedback', '/profile/share']) {
      const res = await agent.get(p);
      expect(res.status).toBe(200);
    }
  });

  test('হোম, রিওয়ার্ড ও সিকিউরিটি পেজে হুক ও অ্যাসেট আছে', async () => {
    const home = await agent.get('/profile');
    expect(home.text).toContain('data-pm="vip"');
    expect(home.text).toContain('/js/profile-modal.js');
    const rw = await agent.get('/profile/rewards');
    expect(rw.text).toContain('data-pm="streak"');
    expect(rw.text).not.toContain('data-pm="claim-center"'); // বোতাম সরানো; পপআপ রুট আছে
    const sec = await agent.get('/profile/security/devices');
    expect(sec.text).toContain('data-pm="login-history"');
    const promo = await agent.get('/promotions');
    expect(promo.text).not.toContain('data-pm=');
  });

  test('পুরনো POST /profile/feedback এখনো কাজ করে (রিডাইরেক্ট) এবং ফ্র্যাগমেন্ট ফর্মে CSRF টোকেন বসে', async () => {
    const frag = await agent.get('/profile/modal/feedback');
    const m = /name="_csrf" value="([^"]+)"/.exec(frag.text);
    expect(m).not.toBeNull();
    const res = await agent.post('/profile/feedback').type('form').send({ message: 'test message', _csrf: m[1] }).redirects(0);
    expect(res.status).toBe(302);
    expect(res.headers.location).toBe('/profile/feedback');
    const page = await agent.get('/profile/feedback');
    expect(page.text).toMatch(/alert-success|alert-error/);
  });

  test('শেয়ার-ক্লেইম POST রুট এখনো রিডাইরেক্ট করে (লজিক অপরিবর্তিত); CSRF ছাড়া 403', async () => {
    const frag = await agent.get('/profile/modal/share');
    const m = /name="_csrf" value="([^"]+)"/.exec(frag.text);
    expect(m).not.toBeNull();
    const noCsrf = await agent.post('/profile/share/claim').type('form').send({});
    expect(noCsrf.status).toBe(403);
    const ok = await agent.post('/profile/share/claim').type('form').send({ _csrf: m[1] }).redirects(0);
    expect(ok.status).toBe(302);
    expect(ok.headers.location).toBe('/profile/share');
  });
});
