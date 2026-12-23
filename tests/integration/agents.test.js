// এজেন্ট সিস্টেম — ধাপ ১: অ্যাডমিন এজেন্ট তৈরি করে, ব্যালেন্স দেয় /কাটে (শুধু পরিমাণ; সাম্প্রতিক 2FA লাগে),
// এজেন্ট শুধু নিজের লিংকে লগইন করতে পারে, ব্লক/পাসওয়ার্ড বদলে পুরনো সেশন বাতিল হয়।
jest.mock('../../services/telegramNotify', () => ({
  notifyTelegram: jest.fn().mockResolvedValue({ sent: true })
}));

const request = require('supertest');
const { pool } = require('../../db');
const { app, getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken } = require('../helpers/app');
const { cleanupUsers } = require('../helpers/cleanup');
const { enableAdmin2FA, confirmAdmin2FA, passAgent2FA } = require('../helpers/admin2fa');
const agentsSvc = require('../../services/agents');

const created = [];
const agentIds = [];
const PASS = 'AgentPass#2026x';

async function register(prefix) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername(prefix);
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  const id = (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id;
  created.push(id);
  return { agent, username, id };
}

async function makeAdmin() {
  const a = await register('agadm');
  await pool.query("UPDATE users SET role = 'admin', role_key = 'super_admin' WHERE id = $1", [a.id]);
  await enableAdmin2FA(a.id);
  await confirmAdmin2FA(a.agent, a.id);
  return a;
}

const csrfFrom = async (agent, path) => extractCsrfToken((await agent.get(path)).text);
const agentName = () => ('ag' + Math.random().toString(36).slice(2, 10)).slice(0, 12);
const agentRow = async (id) => (await pool.query('SELECT * FROM agents WHERE id = $1', [id])).rows[0];

async function createViaAdmin(admin, username = agentName()) {
  const token = await csrfFrom(admin.agent, '/admin/agents');
  const res = await admin.agent.post('/admin/agents/create').type('form')
    .send({ _csrf: token, username, password: PASS, confirmPassword: PASS });
  const row = (await pool.query('SELECT * FROM agents WHERE username = $1', [username])).rows[0];
  if (row) agentIds.push(row.id);
  return { res, row, username };
}

// নতুন (লগইন-ছাড়া) ব্রাউজার থেকে এজেন্ট লগইন
async function agentLogin(code, username, password = PASS) {
  const browser = request.agent(app);
  const page = await browser.get(`/ag/${code}`).set('User-Agent', REALISTIC_UA);
  const token = extractCsrfToken(page.text);
  const res = await browser.post(`/ag/${code}/login`).set('User-Agent', REALISTIC_UA).type('form')
    .send({ _csrf: token, username, password });
  if (res.status !== 302) return { browser, res, page };
  return { browser, res: await passAgent2FA(browser, code), page };
}

afterAll(async () => {
  if (agentIds.length) await pool.query('DELETE FROM agents WHERE id = ANY($1::int[])', [agentIds]);
  await cleanupUsers(created);
});

describe('অ্যাডমিন: এজেন্ট তৈরি', () => {
  let admin;
  beforeAll(async () => { admin = await makeAdmin(); });

  test('তৈরি হয়, লিংক কোড থাকে, পাসওয়ার্ড হ্যাশ করা', async () => {
    const { res, row } = await createViaAdmin(admin);
    expect(res.status).toBe(302);
    expect(row).toBeTruthy();
    expect(row.link_code).toMatch(/^[a-z0-9]{10}$/);
    expect(row.password_hash).not.toContain(PASS);
    expect(Number(row.balance)).toBe(0);
    const page = await admin.agent.get(`/admin/agents/${row.id}?view=settings`); // লিংক এখন সেটিংস ক্যাটাগরিতে
    expect(page.status).toBe(200);
    expect(page.text).toContain(`/ag/${row.link_code}`);
  });

  test('সার্চ: এজেন্টের নাম আর এজেন্টের ইউজারের নাম দুটোই খুঁজে পায়', async () => {
    const { row, username } = await createViaAdmin(admin);
    const uname = ('srch' + Math.random().toString(36).slice(2, 8)).slice(0, 12);
    const u = await agentsSvc.createAgentUser(row.id, { username: uname, password: 'PlayerPass#2026z' });
    created.push(u.id);
    const byAgent = await admin.agent.get(`/admin/agents?q=${encodeURIComponent(username)}`);
    expect(byAgent.text).toContain(`/admin/agents/${row.id}`);
    const byUser = await admin.agent.get(`/admin/agents?q=${encodeURIComponent(uname.slice(0, 8))}`);
    expect(byUser.text).toContain(uname);
    expect(byUser.text).toContain(`/admin/users/${u.id}`);
    const none = await admin.agent.get('/admin/agents?q=%25');
    expect(none.status).toBe(200);
    await pool.query('UPDATE users SET agent_id = NULL WHERE id = $1', [u.id]); // এজেন্ট মোছার আগে
  });

  test('একই ইউজারনেম (বড়-ছোট হাতের পার্থক্যসহ) দুবার হয় না', async () => {
    const { username } = await createViaAdmin(admin);
    await createViaAdmin(admin, username.toUpperCase());
    const n = (await pool.query('SELECT COUNT(*)::int AS n FROM agents WHERE LOWER(username) = LOWER($1)', [username])).rows[0].n;
    expect(n).toBe(1);
  });

  test('দুর্বল পাসওয়ার্ড বা না-মেলা পাসওয়ার্ডে তৈরি হয় না', async () => {
    const u1 = agentName();
    let token = await csrfFrom(admin.agent, '/admin/agents');
    await admin.agent.post('/admin/agents/create').type('form').send({ _csrf: token, username: u1, password: 'short', confirmPassword: 'short' });
    const u2 = agentName();
    token = await csrfFrom(admin.agent, '/admin/agents');
    await admin.agent.post('/admin/agents/create').type('form').send({ _csrf: token, username: u2, password: PASS, confirmPassword: PASS + 'x' });
    const n = (await pool.query('SELECT COUNT(*)::int AS n FROM agents WHERE username = ANY($1)', [[u1, u2]])).rows[0].n;
    expect(n).toBe(0);
  });

  test('সাধারণ ইউজার /admin/agents খুলতে পারে না', async () => {
    const u = await register('agnorm');
    const res = await u.agent.get('/admin/agents');
    expect(res.status).not.toBe(200);
  });
});

describe('অ্যাডমিন: এজেন্টকে ব্যালেন্স দেওয়া/কাটা', () => {
  let admin; let ag;
  beforeAll(async () => { admin = await makeAdmin(); ag = (await createViaAdmin(admin)).row; });

  const post = async (path, body) => {
    const token = await csrfFrom(admin.agent, `/admin/agents/${ag.id}`);
    return admin.agent.post(`/admin/agents/${ag.id}/${path}`).type('form').send({ _csrf: token, ...body });
  };

  test('দেওয়া: শুধু পরিমাণ দিলেই যায় (নোট লাগে না); লেজারে সারি, balance_after মেলে', async () => {
    await post('credit', { amount: '500' });
    expect(Number((await agentRow(ag.id)).balance)).toBe(500);
    const l = (await pool.query('SELECT * FROM agent_ledger WHERE agent_id = $1 ORDER BY id', [ag.id])).rows;
    expect(l).toHaveLength(1);
    expect(l[0].kind).toBe('admin_credit');
    expect(Number(l[0].amount)).toBe(500);
    expect(Number(l[0].balance_after)).toBe(500);
    expect(l[0].admin_id).toBe(admin.id);
    const log = (await pool.query("SELECT COUNT(*)::int AS n FROM admin_logs WHERE action_type = 'AGENT_CREDIT' AND admin_id = $1", [admin.id])).rows[0].n;
    expect(log).toBe(1); // অডিট লগ থাকছে
  });

  test('এজেন্ট তালিকা: ডেস্কটপ মোড; প্রতি সারিতে দিন/নিন (শুধু পরিমাণ), ব্লক, ডিলিট; লেনদেন হিস্ট্রি', async () => {
    const page = await admin.agent.get('/admin/agents');
    expect(page.text).toContain('content="width=1280');
    const row = page.text.slice(page.text.indexOf(`/admin/agents/${ag.id}/credit`));
    expect(row.slice(0, row.indexOf('</form>'))).toContain('name="amount"');
    expect(page.text).toContain(`/admin/agents/${ag.id}/debit`);
    expect(page.text).toContain(`/admin/agents/${ag.id}/block`);
    expect(page.text).toContain(`/admin/agents/${ag.id}/delete`);
    expect(page.text).not.toContain('twofa_code');
    const hist = await admin.agent.get('/admin/agents?view=history');
    expect(hist.text).toContain(ag.username);
  });

  test('ক্যাটাগরি মেনু; ইউজার হোমে, ব্যালেন্স/সেটিংস আলাদা; কাজের পরে একই ক্যাটাগরিতে ফেরে', async () => {
    const home = await admin.agent.get(`/admin/agents/${ag.id}`);
    expect(home.text).toContain('adm-agnav__link');
    expect(home.text).not.toContain(`/admin/agents/${ag.id}/credit`);
    const other = (await createViaAdmin(admin)).row; // অন্য এজেন্ট — ag-এর হিসাব যেন না বদলায়
    const token = await csrfFrom(admin.agent, `/admin/agents/${other.id}`);
    const res = await admin.agent.post(`/admin/agents/${other.id}/credit`).type('form').send({ _csrf: token, amount: '1' });
    expect(res.headers.location).toBe(`/admin/agents/${other.id}?view=balance`);
  });

  test('ব্যালেন্সের বেশি কাটতে চাইলে কিছুই কাটে না', async () => {
    await post('debit', { amount: '501' });
    expect(Number((await agentRow(ag.id)).balance)).toBe(500);
    const n = (await pool.query("SELECT COUNT(*)::int AS n FROM agent_ledger WHERE agent_id = $1 AND kind = 'admin_debit'", [ag.id])).rows[0].n;
    expect(n).toBe(0);
  });

  test('কাটা: শুধু পরিমাণ দিলেই যায়', async () => {
    await post('debit', { amount: '200' });
    expect(Number((await agentRow(ag.id)).balance)).toBe(300);
    const totals = await agentsSvc.getTotals(ag.id);
    expect(totals).toEqual({ fromAdmin: 500, toAdmin: 200 });
  });

  test('তালিকা থেকে দিলে/নিলে তালিকাতেই ফেরে', async () => {
    const other = (await createViaAdmin(admin)).row;
    const token = await csrfFrom(admin.agent, '/admin/agents');
    const res = await admin.agent.post(`/admin/agents/${other.id}/credit`).type('form').send({ _csrf: token, amount: '5', back: 'list' });
    expect(res.headers.location).toBe('/admin/agents');
    expect(Number((await agentRow(other.id)).balance)).toBe(5);
  });

  test('ডিলিট: এজেন্ট বা তার ইউজারদের ব্যালেন্স থাকলেও সাথে সাথে হয় (মালিকের সিদ্ধান্ত) — তালিকা আর লগইন থেকে বাদ, লেজার থাকে', async () => {
    const { row, username } = await createViaAdmin(admin);
    await agentsSvc.creditAgent(row.id, 50, { adminId: admin.id });
    const pu = await agentsSvc.createAgentUser(row.id, { username: `du${Date.now().toString(36)}`, password: 'PlayerPass#2026z' });
    await agentsSvc.creditUser(row.id, pu.id, 20);
    const t2 = await csrfFrom(admin.agent, '/admin/agents');
    const res = await admin.agent.post(`/admin/agents/${row.id}/delete`).type('form').send({ _csrf: t2 });
    await pool.query('DELETE FROM users WHERE id = $1', [pu.id]).catch(() => {});
    expect(res.headers.location).toBe('/admin/agents');
    expect((await agentRow(row.id)).deleted_at).not.toBeNull();
    expect((await admin.agent.get('/admin/agents')).text).not.toContain(`/admin/agents/${row.id}/credit`);
    const login = await agentLogin(row.link_code, username);
    expect(login.page.status).toBe(404);
    await expect(agentsSvc.creditAgent(row.id, 10, { adminId: admin.id })).rejects.toThrow();
    const n = (await pool.query('SELECT COUNT(*)::int AS n FROM agent_ledger WHERE agent_id = $1', [row.id])).rows[0].n;
    expect(n).toBe(2);
  });

  test('একসাথে অনেক কাটার চেষ্টায় ব্যালেন্স কখনো শূন্যের নিচে নামে না', async () => {
    const results = await Promise.allSettled(
      Array.from({ length: 5 }, () => agentsSvc.debitAgent(ag.id, 100, { adminId: admin.id }))
    );
    expect(results.filter((r) => r.status === 'fulfilled')).toHaveLength(3);
    const row = await agentRow(ag.id);
    expect(Number(row.balance)).toBe(0);
    const sum = (await pool.query(
      "SELECT COALESCE(SUM(CASE WHEN kind='admin_credit' THEN amount ELSE -amount END),0) AS s FROM agent_ledger WHERE agent_id = $1", [ag.id]
    )).rows[0].s;
    expect(Number(sum)).toBe(0);
  });
});

describe('এজেন্টের লগইন — শুধু নিজের লিংকে', () => {
  let admin; let a1; let a2;
  beforeAll(async () => {
    admin = await makeAdmin();
    a1 = await createViaAdmin(admin);
    a2 = await createViaAdmin(admin);
  });

  test('নিজের লিংকে সঠিক তথ্যে লগইন হয়, প্যানেলে ব্যালেন্স দেখা যায়', async () => {
    await agentsSvc.creditAgent(a1.row.id, 123, { adminId: admin.id });
    const { browser, res, page } = await agentLogin(a1.row.link_code, a1.username);
    expect(page.status).toBe(200);
    expect(res.status).toBe(302);
    expect(res.headers.location).toBe(`/ag/${a1.row.link_code}/panel`);
    const panel = await browser.get(`/ag/${a1.row.link_code}/panel`);
    expect(panel.status).toBe(200);
    expect(panel.text).toContain('123.00');
  });

  test('ভুল পাসওয়ার্ডে লগইন হয় না', async () => {
    const { browser, res } = await agentLogin(a1.row.link_code, a1.username, 'WrongPass#2026x');
    expect(res.status).toBe(401);
    const panel = await browser.get(`/ag/${a1.row.link_code}/panel`);
    expect(panel.status).toBe(302);
  });

  test('অন্য এজেন্টের লিংকে এই এজেন্টের তথ্য কাজ করে না', async () => {
    const { res } = await agentLogin(a2.row.link_code, a1.username);
    expect(res.status).toBe(401);
  });

  test('মূল সাইটের /login-এ এজেন্টের তথ্য কাজ করে না', async () => {
    const { agent, token } = await getCsrfAgent('/login');
    await agent.post('/login').set('User-Agent', REALISTIC_UA).type('form')
      .send({ _csrf: token, identifier: a1.username, username: a1.username, password: PASS });
    const prof = await agent.get('/profile');
    expect(prof.status).toBe(302);
    expect(prof.headers.location).toMatch(/\/login/);
  });

  test('এজেন্টের সেশন দিয়ে মূল সাইটের প্রোফাইল বা অ্যাডমিন খোলে না', async () => {
    const { browser } = await agentLogin(a1.row.link_code, a1.username);
    const prof = await browser.get('/profile');
    expect(prof.status).toBe(302);
    const adm = await browser.get('/admin/agents');
    expect(adm.status).not.toBe(200);
  });

  test('এক এজেন্টের সেশন দিয়ে আরেক এজেন্টের প্যানেল খোলে না', async () => {
    const { browser } = await agentLogin(a1.row.link_code, a1.username);
    const other = await browser.get(`/ag/${a2.row.link_code}/panel`);
    expect(other.status).toBe(302);
    expect(other.headers.location).toBe(`/ag/${a2.row.link_code}`);
  });

  test('অচেনা লিংকে 404', async () => {
    const res = await request(app).get('/ag/zzzzzzzzzz').set('User-Agent', REALISTIC_UA);
    expect(res.status).toBe(404);
    const bad = await request(app).get('/ag/NOT-A-CODE').set('User-Agent', REALISTIC_UA);
    expect(bad.status).toBe(404);
  });

  test('লগআউটের পর প্যানেল খোলে না', async () => {
    const { browser } = await agentLogin(a1.row.link_code, a1.username);
    const token = extractCsrfToken((await browser.get(`/ag/${a1.row.link_code}/panel`)).text);
    await browser.post(`/ag/${a1.row.link_code}/logout`).type('form').send({ _csrf: token });
    const panel = await browser.get(`/ag/${a1.row.link_code}/panel`);
    expect(panel.status).toBe(302);
  });
});

describe('ব্লক ও পাসওয়ার্ড বদল — পুরনো সেশন সাথে সাথে বাতিল', () => {
  let admin; let a;
  beforeAll(async () => { admin = await makeAdmin(); a = await createViaAdmin(admin); });

  const adminPost = async (path, body) => {
    const token = await csrfFrom(admin.agent, `/admin/agents/${a.row.id}`);
    return admin.agent.post(`/admin/agents/${a.row.id}/${path}`).type('form').send({ _csrf: token, ...body });
  };

  test('ব্লক করলে খোলা সেশন বাতিল, নতুন লগইনও হয় না; আনব্লকে আবার হয়', async () => {
    const { browser } = await agentLogin(a.row.link_code, a.username);
    expect((await browser.get(`/ag/${a.row.link_code}/panel`)).status).toBe(200);
    await adminPost('block', { blocked: '1' });
    expect((await agentRow(a.row.id)).is_blocked).toBe(true);
    expect((await browser.get(`/ag/${a.row.link_code}/panel`)).status).toBe(302);
    expect((await agentLogin(a.row.link_code, a.username)).res.status).toBe(401);
    await adminPost('block', { blocked: '0' });
    expect((await agentLogin(a.row.link_code, a.username)).res.status).toBe(302);
  });

  test('পাসওয়ার্ড বদলালে পুরনো সেশন বাতিল, নতুন পাসওয়ার্ডে লগইন হয়', async () => {
    const { browser } = await agentLogin(a.row.link_code, a.username);
    const NEW = 'NewAgentPass#2026y';
    await adminPost('password', { password: NEW, confirmPassword: NEW });
    expect((await browser.get(`/ag/${a.row.link_code}/panel`)).status).toBe(302);
    expect((await agentLogin(a.row.link_code, a.username)).res.status).toBe(401);
    expect((await agentLogin(a.row.link_code, a.username, NEW)).res.status).toBe(302);
  });
});

describe('এজেন্টের 2FA', () => {
  let admin; let a;
  beforeAll(async () => { admin = await makeAdmin(); a = await createViaAdmin(admin); });

  const passwordOnly = async () => {
    const browser = request.agent(app);
    const token = extractCsrfToken((await browser.get(`/ag/${a.row.link_code}`)).text);
    const res = await browser.post(`/ag/${a.row.link_code}/login`).type('form').send({ _csrf: token, username: a.username, password: PASS });
    return { browser, res };
  };
  const sendCode = async (browser, token) => {
    const csrf = extractCsrfToken((await browser.get(`/ag/${a.row.link_code}/2fa`)).text);
    return browser.post(`/ag/${a.row.link_code}/2fa`).type('form').send({ _csrf: csrf, token });
  };

  test('শুধু পাসওয়ার্ডে প্যানেল খোলে না; ভুল কোডেও না; সেট করার পরেই খোলে', async () => {
    const { browser, res } = await passwordOnly();
    expect(res.headers.location).toBe(`/ag/${a.row.link_code}/2fa`);
    expect((await browser.get(`/ag/${a.row.link_code}/panel`)).status).toBe(302);
    expect((await sendCode(browser, '000000')).status).toBe(401);
    expect((await agentRow(a.row.id)).totp_enabled).toBe(false);
    expect((await passAgent2FA(browser, a.row.link_code)).headers.location).toBe(`/ag/${a.row.link_code}/panel`);
    expect((await browser.get(`/ag/${a.row.link_code}/panel`)).status).toBe(200);
    const row = await agentRow(a.row.id);
    expect(row.totp_enabled).toBe(true);
    expect(row.totp_secret).toMatch(/^v1:/); // সিক্রেট এনক্রিপ্টেড
  });

  test('চালু থাকলে সিক্রেট আর দেখানো হয় না; একই কোড দুবার চলে না', async () => {
    const { browser } = await passwordOnly();
    const page = await browser.get(`/ag/${a.row.link_code}/2fa`);
    expect(page.text).not.toContain('data-totp-secret');
    expect((await passAgent2FA(browser, a.row.link_code)).status).toBe(302);
    const step = (await agentRow(a.row.id)).totp_last_used_step;
    expect(await agentsSvc.verify2FA(a.row.id, '000000')).toBe(false);
    const code = require('speakeasy').totp({ secret: require('../../utils/secretBox').decrypt((await agentRow(a.row.id)).totp_secret), encoding: 'base32', time: Number(step) * 30 });
    expect(await agentsSvc.verify2FA(a.row.id, code)).toBe(false);
  });

  test('পাসওয়ার্ড ছাড়া 2FA পাতা খোলে না; অ্যাডমিন রিসেট করলে খোলা সেশন বাতিল ও নতুন করে সেট হয়', async () => {
    const guest = await request(app).get(`/ag/${a.row.link_code}/2fa`);
    expect(guest.headers.location).toBe(`/ag/${a.row.link_code}`);
    const { browser } = await agentLogin(a.row.link_code, a.username);
    expect((await browser.get(`/ag/${a.row.link_code}/panel`)).status).toBe(200);
    const token = await csrfFrom(admin.agent, `/admin/agents/${a.row.id}`);
    await admin.agent.post(`/admin/agents/${a.row.id}/2fa/reset`).type('form').send({ _csrf: token });
    expect((await agentRow(a.row.id)).totp_enabled).toBe(false);
    expect((await browser.get(`/ag/${a.row.link_code}/panel`)).status).toBe(302);
    const again = await passwordOnly();
    expect((await again.browser.get(`/ag/${a.row.link_code}/2fa`)).text).toContain('data-totp-secret');
  });
});
