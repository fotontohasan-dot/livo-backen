// এজেন্ট সিস্টেম — ধাপ ২-৪: এজেন্ট ইউজার তৈরি করে ও ব্যালেন্স দেয়/নেয়; ইউজার শুধু নিজের
// এজেন্টের লিংকে ঢোকে; সাইট সীমিত (ডিপোজিট/উইথড্র/প্রোমো বন্ধ); খেলা কোনো হিসাবে গোনা হয় না;
// এজেন্ট/ইউজার ব্লক; অ্যাডমিনের রিপোর্টে সাধারণ + এজেন্ট = সব।
jest.mock('../../services/telegramNotify', () => ({
  notifyTelegram: jest.fn().mockResolvedValue({ sent: true })
}));

const request = require('supertest');
const { pool } = require('../../db');
const { walletIdOf } = require('../helpers/withdrawUser');
const { app, getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken } = require('../helpers/app');
const { cleanupUsers } = require('../helpers/cleanup');
const { passAgent2FA } = require('../helpers/admin2fa');
const agentsSvc = require('../../services/agents');
const cache = require('../../services/cache');
const cacheKeys = require('../../services/cacheKeys');

const PASS = 'AgentPass#2026x';
const UPASS = 'PlayerPass#2026z';
const userIds = [];
const agentIds = [];

const name = (p) => (p + Math.random().toString(36).slice(2, 10)).slice(0, 14);

async function makeAgent(balance = 0) {
  const username = name('ag');
  const a = await agentsSvc.createAgent({ username, password: PASS });
  agentIds.push(a.id);
  if (balance) await agentsSvc.creditAgent(a.id, balance, {});
  return { ...a, username };
}

async function agentBrowser(a) {
  const b = request.agent(app);
  const page = await b.get(`/ag/${a.link_code}`).set('User-Agent', REALISTIC_UA);
  const res = await b.post(`/ag/${a.link_code}/login`).set('User-Agent', REALISTIC_UA).type('form')
    .send({ _csrf: extractCsrfToken(page.text), username: a.username, password: PASS });
  expect(res.status).toBe(302);
  expect((await passAgent2FA(b, a.link_code)).status).toBe(302);
  const post = async (path, body) => {
    const tok = extractCsrfToken((await b.get(`/ag/${a.link_code}/panel`)).text);
    return b.post(`/ag/${a.link_code}${path}`).type('form').send({ _csrf: tok, ...body });
  };
  return { b, post };
}

async function createUserVia(ab, username = name('pu')) {
  await ab.post('/users', { username, password: UPASS, confirmPassword: UPASS });
  const row = (await pool.query('SELECT * FROM users WHERE username = $1', [username])).rows[0];
  if (row) userIds.push(row.id);
  return { row, username };
}

async function userLogin(code, username, password = UPASS) {
  const b = request.agent(app);
  const page = await b.get(`/p/${code}`).set('User-Agent', REALISTIC_UA);
  const res = await b.post(`/p/${code}/login`).set('User-Agent', REALISTIC_UA).type('form')
    .send({ _csrf: extractCsrfToken(page.text), username, password });
  return { b, res, page };
}

const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins);
const agentBal = async (id) => Number((await pool.query('SELECT balance FROM agents WHERE id = $1', [id])).rows[0].balance);
const clearStatus = async (id) => {
  await cache.del(cacheKeys.userActiveStatus(id)).catch(() => {});
  await cache.del(agentsSvc.agentUserCacheKey(id)).catch(() => {});
};

afterAll(async () => {
  if (userIds.length) {
    await pool.query('DELETE FROM provider_transactions WHERE user_id = ANY($1::int[])', [userIds]).catch(() => {});
    await pool.query('DELETE FROM coin_transactions WHERE user_id = ANY($1::int[])', [userIds]).catch(() => {});
    await pool.query('DELETE FROM agent_ledger WHERE user_id = ANY($1::int[])', [userIds]).catch(() => {});
  }
  await cleanupUsers(userIds);
  if (agentIds.length) {
    // cleanupUsers কিছু ইউজার মুছতে না পারলে (সুরক্ষিত রেকর্ড) অ্যানোনিমাইজ করে — তাদের এজেন্ট-লিংক খুলে দেওয়া
    await pool.query('UPDATE users SET agent_id = NULL WHERE agent_id = ANY($1::int[])', [agentIds]);
    await pool.query('DELETE FROM agents WHERE id = ANY($1::int[])', [agentIds]);
  }
});

describe('এজেন্ট প্যানেল: ইউজার তৈরি ও ব্যালেন্স', () => {
  let a; let ab; let u;
  beforeAll(async () => {
    a = await makeAgent(1000);
    ab = await agentBrowser(a);
    u = (await createUserVia(ab)).row;
  });

  test('ইউজার তৈরি হয়, এজেন্টের সাথে যুক্ত, ব্যালেন্স ০', () => {
    expect(u).toBeTruthy();
    expect(u.agent_id).toBe(a.id);
    expect(Number(u.coins)).toBe(0);
  });

  test('সাধারণ ইউজারের ইউজারনেম (বড়-ছোট হাতের পার্থক্যসহ) নেওয়া যায় না', async () => {
    const { agent, token } = await getCsrfAgent('/register');
    const taken = uniqueUsername('agclash');
    await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
      .send({ username: taken, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
    const normal = (await pool.query('SELECT id FROM users WHERE username = $1', [taken])).rows[0];
    userIds.push(normal.id);
    await ab.post('/users', { username: taken.toUpperCase(), password: UPASS, confirmPassword: UPASS });
    const n = (await pool.query('SELECT COUNT(*)::int AS n FROM users WHERE LOWER(username) = LOWER($1)', [taken])).rows[0].n;
    expect(n).toBe(1);
  });

  test('ইউজারকে দেওয়া: এজেন্টের কমে, ইউজারের বাড়ে, দুই লেজারে সারি', async () => {
    await ab.post(`/users/${u.id}/credit`, { amount: '300' });
    expect(await agentBal(a.id)).toBe(700);
    expect(await coins(u.id)).toBe(300);
    const ct = (await pool.query("SELECT amount FROM coin_transactions WHERE user_id = $1 AND type = 'agent_credit'", [u.id])).rows;
    expect(ct.map((r) => Number(r.amount))).toEqual([300]);
    const l = (await pool.query("SELECT amount, balance_after FROM agent_ledger WHERE user_id = $1 AND kind = 'user_credit'", [u.id])).rows;
    expect(Number(l[0].amount)).toBe(300);
    expect(Number(l[0].balance_after)).toBe(700);
  });

  test('নিজের ব্যালেন্সের বেশি দেওয়া যায় না', async () => {
    await ab.post(`/users/${u.id}/credit`, { amount: '701' });
    expect(await agentBal(a.id)).toBe(700);
    expect(await coins(u.id)).toBe(300);
  });

  test('ইউজারের ব্যালেন্সের বেশি নেওয়া যায় না; কম হলে নেওয়া যায় ও এজেন্টে ফেরে', async () => {
    await ab.post(`/users/${u.id}/debit`, { amount: '301' });
    expect(await coins(u.id)).toBe(300);
    await ab.post(`/users/${u.id}/debit`, { amount: '100' });
    expect(await coins(u.id)).toBe(200);
    expect(await agentBal(a.id)).toBe(800);
    const ct = (await pool.query("SELECT amount FROM coin_transactions WHERE user_id = $1 AND type = 'agent_debit'", [u.id])).rows;
    expect(ct.map((r) => Number(r.amount))).toEqual([-100]);
  });

  test('এজেন্ট আর ইউজার মিলিয়ে টাকা কখনো তৈরি বা হারায় না', async () => {
    expect(await agentBal(a.id) + await coins(u.id)).toBe(1000);
  });

  test('অন্য এজেন্টের ইউজারে হাত দেওয়া যায় না', async () => {
    const other = await makeAgent(500);
    const ob = await agentBrowser(other);
    await ob.post(`/users/${u.id}/credit`, { amount: '50' });
    await ob.post(`/users/${u.id}/debit`, { amount: '50' });
    await ob.post(`/users/${u.id}/block`, { blocked: '1' });
    expect(await coins(u.id)).toBe(200);
    expect(await agentBal(other.id)).toBe(500);
    expect((await pool.query('SELECT is_banned FROM users WHERE id = $1', [u.id])).rows[0].is_banned).not.toBe(true);
    const page = await ob.b.get(`/ag/${other.link_code}/users/${u.id}`);
    expect(page.status).toBe(302);
  });
});

describe('এজেন্ট-ইউজারের লগইন — শুধু নিজের এজেন্টের লিংকে', () => {
  let a; let u;
  beforeAll(async () => {
    a = await makeAgent(500);
    const ab = await agentBrowser(a);
    u = await createUserVia(ab);
    await agentsSvc.creditUser(a.id, u.row.id, 200);
  });

  test('নিজের লিংকে লগইন হয়, সাইট খোলে', async () => {
    const { b, res } = await userLogin(a.user_link_code, u.username);
    expect(res.status).toBe(302);
    const home = await b.get('/');
    expect(home.status).toBe(200);
  });

  test('মূল /login-এ একই তথ্য কাজ করে না', async () => {
    const { agent, token } = await getCsrfAgent('/login');
    await agent.post('/login').set('User-Agent', REALISTIC_UA).type('form').send({ _csrf: token, identifier: u.username, password: UPASS });
    const prof = await agent.get('/profile');
    expect(prof.status).toBe(302);
    expect(prof.headers.location).toMatch(/\/login/);
  });

  test('অন্য এজেন্টের ইউজার-লিংকে কাজ করে না; এজেন্টের নিজের লিংকেও না', async () => {
    const other = await makeAgent();
    expect((await userLogin(other.user_link_code, u.username)).res.status).toBe(401);
    const b = request.agent(app);
    const page = await b.get(`/ag/${a.link_code}`).set('User-Agent', REALISTIC_UA);
    const r = await b.post(`/ag/${a.link_code}/login`).set('User-Agent', REALISTIC_UA).type('form')
      .send({ _csrf: extractCsrfToken(page.text), username: u.username, password: UPASS });
    expect(r.status).toBe(401);
  });

  test('সাধারণ ইউজার এজেন্টের ইউজার-লিংকে ঢুকতে পারে না', async () => {
    const { agent, token } = await getCsrfAgent('/register');
    const normal = uniqueUsername('agnrm');
    await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
      .send({ username: normal, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
    userIds.push((await pool.query('SELECT id FROM users WHERE username = $1', [normal])).rows[0].id);
    expect((await userLogin(a.user_link_code, normal, 'SecurePass123')).res.status).toBe(401);
  });

  test('অচেনা ইউজার-লিংকে 404', async () => {
    const res = await request(app).get('/p/zzzzzzzzzz').set('User-Agent', REALISTIC_UA);
    expect(res.status).toBe(404);
  });
});

describe('সীমিত সাইট: খেলা আর ইতিহাস ছাড়া কিছু নেই', () => {
  let a; let u; let b;
  beforeAll(async () => {
    a = await makeAgent(500);
    const ab = await agentBrowser(a);
    u = await createUserVia(ab);
    await agentsSvc.creditUser(a.id, u.row.id, 200);
    b = (await userLogin(a.user_link_code, u.username)).b;
  });

  test.each([
    '/payment/deposit', '/payment/withdraw', '/payment/history', '/profile/rewards', '/profile/vip', '/profile/cashback',
    '/profile/referral', '/profile/missions', '/profile/wheel', '/profile/security', '/extra/invitation', '/promotions',
    '/chat', '/help-center', '/leaderboard', '/tournaments', '/tickets', '/coins/daily-bonus'
  ])('GET %s খোলে না', async (path) => {
    const res = await b.get(path);
    expect(res.status).toBe(302);
    expect(['/', '/profile']).toContain(res.headers.location);
  });

  test('ডিপোজিট বা উইথড্র রিকোয়েস্ট পাঠানো যায় না (সার্ভারে আটকায়)', async () => {
    const token = extractCsrfToken((await b.get('/profile')).text);
    await b.post('/payment/deposit').type('form').send({ _csrf: token, amount: '500', method: 'bkash', transaction_id: 'AGTEST12345', account_number: '01712345678' });
    await b.post('/payment/withdraw').type('form').send({ _csrf: token, amount: '100', wallet_id: await walletIdOf(u.row.id) });
    const n = (await pool.query('SELECT COUNT(*)::int AS n FROM payment_requests WHERE user_id = $1', [u.row.id])).rows[0].n;
    expect(n).toBe(0);
    expect(await coins(u.row.id)).toBe(200);
  });

  test('JSON API বন্ধ জায়গায় 403', async () => {
    const res = await b.get('/profile/api/vip-progress').set('Accept', 'application/json');
    expect(res.status).toBe(403);
  });

  test('প্রোফাইল = নিজের সাদামাটা পেজ: ব্যালেন্স, এজেন্টের দেওয়া, ইতিহাস; ডিপোজিট লিংক নেই', async () => {
    const res = await b.get('/profile');
    expect(res.status).toBe(200);
    expect(res.text).toContain(u.username);
    expect(res.text).toContain('200.00');
    expect(res.text).toContain('/profile/history');
    expect(res.text).not.toContain('/payment/deposit');
    expect(res.text).not.toContain('/profile/rewards');
  });

  test.each(['/profile/history', '/profile/stats', '/profile/transactions', '/my-bets'])('GET %s খোলে', async (path) => {
    expect((await b.get(path)).status).toBe(200);
  });

  test('হোমে ডিপোজিট/উইথড্র/প্রোমো/আমন্ত্রণ/সাপোর্টের লিংক নেই', async () => {
    const res = await b.get('/');
    expect(res.status).toBe(200);
    for (const href of ['/payment/deposit', '/payment/withdraw', '/extra/invitation', 'href="/promotions', 'href="/chat"', '/profile/rewards', '/profile/cashback']) {
      expect(res.text).not.toContain(href);
    }
  });

  test('সাধারণ ইউজারের হোমে আগের মতোই সব আছে', async () => {
    const { agent, token } = await getCsrfAgent('/register');
    const normal = uniqueUsername('agnh');
    await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
      .send({ username: normal, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
    userIds.push((await pool.query('SELECT id FROM users WHERE username = $1', [normal])).rows[0].id);
    const res = await agent.get('/');
    expect(res.text).toContain('/payment/deposit');
    expect(res.text).toContain('/extra/invitation');
  });

  test('লগআউট হলে নিজের লিংকের লগইন পেজে ফেরে', async () => {
    const { b: b2 } = await userLogin(a.user_link_code, u.username);
    const token = extractCsrfToken((await b2.get('/profile')).text);
    const res = await b2.post('/logout').type('form').send({ _csrf: token });
    expect(res.status).toBe(302);
    expect(res.headers.location).toBe(`/p/${a.user_link_code}`);
  });
});

describe('এজেন্ট-ইউজারের খেলা কোনো হিসাবে গোনা হয় না', () => {
  let agentUser; let normalUser;
  beforeAll(async () => {
    const a = await makeAgent();
    const r1 = await pool.query("INSERT INTO users (username, password, role, coins, agent_id) VALUES ($1, 'x', 'user', 0, $2) RETURNING id", [name('agfx'), a.id]);
    agentUser = r1.rows[0].id; userIds.push(agentUser);
    const r2 = await pool.query("INSERT INTO users (username, password, role, coins) VALUES ($1, 'x', 'user', 0) RETURNING id", [name('nfx')]);
    normalUser = r2.rows[0].id; userIds.push(normalUser);
  });

  test('টার্নওভারে যোগ হয় না', async () => {
    const { addTurnover } = require('../../services/turnover');
    const r = await addTurnover(agentUser, 'casino', 100, { ref: `agtest:${agentUser}` });
    expect(r.counted).toBe(0);
    expect(r.reason).toBe('agent_user');
  });

  test('ক্যাসিনো বাজির হিসাব (VIP, ক্যাশব্যাক, কমিশন, মিশন, পয়েন্ট) চলে না; সাধারণ ইউজারের চলে', async () => {
    const { runProviderWalletEffects } = require('../../services/queueHandlers');
    await runProviderWalletEffects({ kind: 'bet', userId: agentUser, amount: 100, provider: 'scorpio', providerTxId: `agfx-${agentUser}` }, { id: 1 });
    const a = await pool.query('SELECT COUNT(*)::int AS n FROM effect_log WHERE ref LIKE $1', [`%agfx-${agentUser}`]);
    expect(a.rows[0].n).toBe(0);
    await runProviderWalletEffects({ kind: 'bet', userId: normalUser, amount: 100, provider: 'scorpio', providerTxId: `nfx-${normalUser}` }, { id: 2 });
    const n = await pool.query('SELECT COUNT(*)::int AS n FROM effect_log WHERE ref LIKE $1', [`%nfx-${normalUser}`]);
    expect(n.rows[0].n).toBeGreaterThan(0);
  });

  test('স্পোর্টস বাজির হিসাব চলে না', async () => {
    const { runSportsBetEffects } = require('../../services/queueHandlers');
    await runSportsBetEffects({ betId: 900000000 + agentUser, userId: agentUser, risk: 50 });
    const a = await pool.query('SELECT COUNT(*)::int AS n FROM effect_log WHERE ref = $1', [`bet:${900000000 + agentUser}`]);
    expect(a.rows[0].n).toBe(0);
    const pts = (await pool.query('SELECT COALESCE(total_points,0) AS p, COALESCE(total_turnover,0) AS t FROM users WHERE id = $1', [agentUser])).rows[0];
    expect(Number(pts.p)).toBe(0);
    expect(Number(pts.t)).toBe(0);
  });
});

describe('ব্লক ও পাসওয়ার্ড', () => {
  test('এজেন্ট ব্লক → তার ইউজার সাথে সাথে বের হয়ে যায় ও ঢুকতে পারে না', async () => {
    const a = await makeAgent(100);
    const ab = await agentBrowser(a);
    const u = await createUserVia(ab);
    const { b } = await userLogin(a.user_link_code, u.username);
    expect((await b.get('/profile')).status).toBe(200);
    await agentsSvc.setBlocked(a.id, true);
    const res = await b.get('/profile');
    expect(res.status).toBe(302);
    expect((await userLogin(a.user_link_code, u.username)).res.status).toBe(401);
    await agentsSvc.setBlocked(a.id, false);
    await clearStatus(u.row.id);
    expect((await userLogin(a.user_link_code, u.username)).res.status).toBe(302);
  });

  test('এজেন্ট ইউজার ব্লক করলে ঢুকতে পারে না; পাসওয়ার্ড বদলালে পুরনোটা চলে না', async () => {
    const a = await makeAgent(100);
    const ab = await agentBrowser(a);
    const u = await createUserVia(ab);
    await ab.post(`/users/${u.row.id}/block`, { blocked: '1' });
    expect((await userLogin(a.user_link_code, u.username)).res.status).toBe(401);
    await ab.post(`/users/${u.row.id}/block`, { blocked: '0' });
    const NEW = 'NewPlayerPass#2026q';
    await ab.post(`/users/${u.row.id}/password`, { password: NEW, confirmPassword: NEW });
    expect((await userLogin(a.user_link_code, u.username)).res.status).toBe(401);
    expect((await userLogin(a.user_link_code, u.username, NEW)).res.status).toBe(302);
  });
});

describe('অ্যাডমিন রিপোর্ট: সাধারণ + এজেন্ট = সব', () => {
  test('এজেন্ট-ইউজারের ক্যাসিনো বাজি এজেন্টের সারি আর এজেন্ট-ভাগে আসে', async () => {
    const a = await makeAgent(1000);
    const r = await pool.query("INSERT INTO users (username, password, role, coins, agent_id) VALUES ($1, 'x', 'user', 0, $2) RETURNING id", [name('agrp'), a.id]);
    const uid = r.rows[0].id; userIds.push(uid);
    await agentsSvc.creditUser(a.id, uid, 400);
    await pool.query(
      `INSERT INTO provider_transactions (provider, provider_tx_id, round_id, user_id, type, amount, balance_before, balance_after)
       VALUES ('scorpio', $1, $2, $3, 'debit', 100, 400, 300), ('scorpio', $4, $2, $3, 'credit', 30, 300, 330)`,
      [`agrp-b-${uid}`, `agrp-r-${uid}`, uid, `agrp-w-${uid}`]
    );
    const bt = require('../../utils/businessTime');
    const { getOverview } = require('../../services/agentReports');
    const o = await getOverview(bt.today(), bt.today());
    const row = o.rows.find((x) => x.id === a.id);
    expect(row.usersCount).toBe(1);
    expect(row.activeUsers).toBe(1);
    expect(row.usersBalance).toBe(400);
    expect(row.balance).toBe(600);
    expect(row.given).toBe(400);
    expect(row.staked).toBe(100);
    expect(row.profit).toBe(70);
    const s = o.split;
    expect(s.agentUsers.staked + s.normalUsers.staked).toBeCloseTo(s.all.staked, 2);
    expect(s.agentUsers.profit + s.normalUsers.profit).toBeCloseTo(s.all.profit, 2);
    expect(s.agentUsers.staked).toBeGreaterThanOrEqual(100);
  });
});

describe('এজেন্ট প্যানেলের লেআউট: ডেস্কটপ মোড, হোমে শুধু ইউজার, বাকি ওপরের ক্যাটাগরি মেনুতে', () => {
  let a, ab, u;
  beforeAll(async () => {
    a = await makeAgent(500);
    ab = await agentBrowser(a);
    u = await createUserVia(ab);
    await ab.post(`/users/${u.row.id}/credit`, { amount: 75 });
  });

  test('হোমে ইউজারের সারি (নাম, আইডি, ব্যালেন্স) আর ওপরে ব্যালেন্স; ফর্ম বা লেনদেনের টেবিল নেই', async () => {
    const res = await ab.b.get(`/ag/${a.link_code}/panel`);
    expect(res.status).toBe(200);
    expect(res.text).toContain(u.username);
    expect(res.text).toContain(`/users/${u.row.id}/credit`);
    expect(res.text).toContain('75.00');
    expect(res.text).toContain('425.00');
    expect(res.text).toContain('ag-nav__link');
    expect(res.text).toContain('content="width=1280');
    expect(res.text).not.toContain(`action="/ag/${a.link_code}/users"`);
    expect(res.text).not.toContain('ag-copy__text');
    // প্রতি সারিতে দিন/নিন/ব্লক/ডিলিট; ক্রমিক নম্বর ১ থেকে; আলাদা "খুলুন" পেজ নেই
    for (const act of ['credit', 'debit', 'block', 'delete']) expect(res.text).toContain(`/ag/${a.link_code}/users/${u.row.id}/${act}`);
    expect(res.text).toMatch(/class="u-mono ag-sn">1</);
    expect(res.text).not.toContain(`href="/ag/${a.link_code}/users/${u.row.id}"`);
  });

  test.each([
    ['create', `action="/ag/CODE/users"`],
    ['link', '/p/'],
    ['ledger', 'ag-statement'],
    ['summary', 'ag-kpis']
  ])('?view=%s মেনু থেকে খোলে', async (view, marker) => {
    const res = await ab.b.get(`/ag/${a.link_code}/panel?view=${view}`);
    expect(res.status).toBe(200);
    expect(res.text).toContain(marker.replace('CODE', a.link_code));
  });

  test('লেনদেন হিস্ট্রি: ইউজারদের দেওয়া-নেওয়া', async () => {
    const res = await ab.b.get(`/ag/${a.link_code}/panel?view=history`);
    expect(res.status).toBe(200);
    expect(res.text).toContain(u.username);
    expect(res.text).toContain('75.00');
  });

  test('তালিকা থেকে দিলে প্যানেলেই ফেরে; ব্যালেন্স থাকলেও ডিলিট হয় ও লগইন বন্ধ', async () => {
    const x = await createUserVia(ab);
    let res = await ab.post(`/users/${x.row.id}/credit`, { amount: 20 });
    expect(res.headers.location).toBe(`/ag/${a.link_code}/panel`);
    res = await ab.post(`/users/${x.row.id}/delete`, {});
    expect(res.headers.location).toBe(`/ag/${a.link_code}/panel`);
    expect((await pool.query('SELECT deleted_at FROM users WHERE id = $1', [x.row.id])).rows[0].deleted_at).not.toBeNull();
    const login = await userLogin(a.user_link_code, x.username);
    expect(login.res.headers.location || '').not.toMatch(/\/(profile|games)?$/);
    expect((await ab.b.get(`/ag/${a.link_code}/panel`)).text).not.toContain(x.username);
  });

  test('অচেনা view হলে হোম (ইউজার তালিকা)', async () => {
    const res = await ab.b.get(`/ag/${a.link_code}/panel?view=bogus`);
    expect(res.status).toBe(200);
    expect(res.text).toContain(`/users/${u.row.id}/credit`);
  });

  test('ইউজার তৈরিতে ভুল হলে তৈরির পেজেই ফেরে', async () => {
    const res = await ab.post('/users', { username: 'x', password: UPASS, confirmPassword: UPASS });
    expect(res.status).toBe(302);
    expect(res.headers.location).toBe(`/ag/${a.link_code}/panel?view=create`);
  });
});

test('অ্যাডমিনের ব্যান এজেন্ট তুলতে পারে না; নিজের ব্লক তুলতে পারে', async () => {
  const a = await makeAgent();
  const id = (await pool.query("INSERT INTO users (username, phone, password, role, agent_id) VALUES ($1,$2,'x','user',$3) RETURNING id", [name('pb'), uniquePhone(), a.id])).rows[0].id;
  userIds.push(id);
  const banned = async () => (await pool.query('SELECT is_banned FROM users WHERE id = $1', [id])).rows[0].is_banned;
  await agentsSvc.setUserBlocked(a.id, id, true);
  await agentsSvc.setUserBlocked(a.id, id, false);
  expect(await banned()).toBe(false);

  await pool.query('UPDATE users SET is_banned = true, banned_by_agent = false WHERE id = $1', [id]); // অ্যাডমিনের ব্যান
  await agentsSvc.setUserBlocked(a.id, id, true); // এজেন্ট আবার ব্লক চাপলেও ব্যানটা অ্যাডমিনেরই থাকে
  await expect(agentsSvc.setUserBlocked(a.id, id, false)).rejects.toMatchObject({ message: 'agent_err_banned_by_admin' });
  expect(await banned()).toBe(true);
  const other = await makeAgent();
  await expect(agentsSvc.setUserBlocked(other.id, id, false)).rejects.toMatchObject({ message: 'agent_err_user_not_found' });
});
