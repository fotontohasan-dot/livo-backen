// tests/security/criticalAdminStepUp.test.js
// ---------------------------------------------------------------------------
// অ্যাডমিন সেশন চুরি হলেও যেন সবচেয়ে বিপজ্জনক কাজগুলো করা না যায়, আর যা-ই ঘটুক
// মালিক যেন সাথে সাথে Telegram-এ জানেন:
//   • ম্যানুয়াল টাকা যোগ/কমানো, ফ্রি বেট, অ্যাডমিন বানানো, প্রোভাইডার ক্রেডেনশিয়াল,
//     Telegram সেটিংস — প্রতিবার নতুন অথেন্টিকেটর কোড ছাড়া হয় না।
//   • অ্যাডমিন লগইন ও এসব কাজ Telegram 'security' অ্যালার্ট পাঠায়।
//   • নিজের 2FA বন্ধ করলে সেশন শেষ (বাধ্যতামূলক 2FA নীতি এড়ানো যায় না)।
//   • রেজিস্ট্রেশনে সেশন আইডি রোটেট হয় (session fixation)।
//   • তৃতীয় পক্ষের স্ক্রিপ্ট নিজের অরিজিন থেকে; CSP-তে খোলা CDN নেই।
//   • ঐচ্ছিক অ্যাডমিন IP allow-list।
// ---------------------------------------------------------------------------

jest.mock('../../services/telegramNotify', () => ({
  notifyTelegram: jest.fn().mockResolvedValue({ sent: true })
}));

const express = require('express');
const request = require('supertest');
const speakeasy = require('speakeasy');
const { pool } = require('../../db');
const { app, getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken } = require('../helpers/app');
const { cleanupUsers } = require('../helpers/cleanup');
const { enableAdmin2FA, admin2faCode } = require('../helpers/admin2fa');
const { notifyTelegram } = require('../../services/telegramNotify');
const { createAdminIpAllowlist, isAllowed, parseRules } = require('../../middleware/adminIpAllowlist');
const { resolveRedirect } = require('../../middleware/requireAdmin2FA');

const created = [];

async function register(prefix = 'su') {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername(prefix);
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  const id = (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id;
  created.push(id);
  return { agent, token, username, id };
}

async function makeAdmin() {
  const a = await register('suadm');
  await pool.query("UPDATE users SET role = 'admin', role_key = 'super_admin' WHERE id = $1", [a.id]);
  await enableAdmin2FA(a.id);
  return a;
}

async function csrfFrom(agent, path) {
  return extractCsrfToken((await agent.get(path)).text);
}

const lastTelegramText = () => {
  const calls = notifyTelegram.mock.calls;
  return calls.length ? calls[calls.length - 1][0] : '';
};

beforeEach(() => notifyTelegram.mockClear());

afterAll(async () => {
  await pool.query("DELETE FROM provider_settings WHERE env_key = 'DB_LIVE_API_URL' AND value = 'https://evil.example.com'").catch(() => {});
  await cleanupUsers(created);
});

describe('ম্যানুয়াল টাকা/ফ্রি বেট — প্রতিবার 2FA', () => {
  let admin;
  let victim;
  beforeAll(async () => {
    admin = await makeAdmin();
    victim = await register('suvic');
  });
  const coins = async () => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [victim.id])).rows[0].coins);

  test('কোড ছাড়া টাকা যোগ হয় না, অ্যালার্টও যায় না', async () => {
    const before = await coins();
    const token = await csrfFrom(admin.agent, `/admin/users/${victim.id}`);
    const res = await admin.agent.post(`/admin/users/${victim.id}/coins/add`).type('form')
      .send({ _csrf: token, amount: '5000' });
    expect(res.status).toBe(302);
    expect(res.headers.location).toBe(`/admin/users/${victim.id}`);
    expect(await coins()).toBe(before);
    expect(notifyTelegram).not.toHaveBeenCalled();
  });

  test('সঠিক কোডে টাকা যোগ হয় এবং Telegram অ্যালার্ট যায়', async () => {
    const before = await coins();
    const token = await csrfFrom(admin.agent, `/admin/users/${victim.id}`);
    await admin.agent.post(`/admin/users/${victim.id}/coins/add`).type('form')
      .send({ _csrf: token, amount: '250', twofa_code: await admin2faCode(admin.id) });
    expect(await coins()).toBe(before + 250);
    expect(lastTelegramText()).toContain('ম্যানুয়ালি টাকা যোগ');
    expect(lastTelegramText()).toContain(admin.username);
  });

  test('কোড ছাড়া টাকা কমানো ও ফ্রি বেট হয় না', async () => {
    const before = await coins();
    let token = await csrfFrom(admin.agent, `/admin/users/${victim.id}`);
    await admin.agent.post(`/admin/users/${victim.id}/coins/remove`).type('form').send({ _csrf: token, amount: '10' });
    expect(await coins()).toBe(before);
    token = await csrfFrom(admin.agent, `/admin/users/${victim.id}`);
    await admin.agent.post(`/admin/users/${victim.id}/freebet`).type('form').send({ _csrf: token, amount: '10' });
    const fb = await pool.query("SELECT COUNT(*)::int AS n FROM free_bets WHERE user_id = $1 AND reason LIKE 'admin:%'", [victim.id]);
    expect(fb.rows[0].n).toBe(0);
  });

  test('ইউজার-পেজে 2FA কোডের ঘর আছে', async () => {
    const html = (await admin.agent.get(`/admin/users/${victim.id}`)).text;
    expect((html.match(/name="twofa_code"/g) || []).length).toBeGreaterThanOrEqual(3);
  });
});

describe('অ্যাডমিন বানানো, প্রোভাইডার ও Telegram সেটিংস — প্রতিবার 2FA', () => {
  let admin;
  beforeAll(async () => { admin = await makeAdmin(); });

  test('কোড ছাড়া কাউকে অ্যাডমিন বানানো যায় না; কোড দিলে যায় ও অ্যালার্ট যায়', async () => {
    const target = await register('sutgt');
    let token = await csrfFrom(admin.agent, '/admin/settings');
    await admin.agent.post('/admin/settings/admins/promote').type('form').send({ _csrf: token, username: target.username });
    expect((await pool.query('SELECT role FROM users WHERE id = $1', [target.id])).rows[0].role).toBe('user');

    token = await csrfFrom(admin.agent, '/admin/settings');
    await admin.agent.post('/admin/settings/admins/promote').type('form')
      .send({ _csrf: token, username: target.username, twofa_code: await admin2faCode(admin.id) });
    expect((await pool.query('SELECT role FROM users WHERE id = $1', [target.id])).rows[0].role).toBe('admin');
    expect(lastTelegramText()).toContain('নতুন অ্যাডমিন');
    expect(lastTelegramText()).toContain(target.username);
  });

  test('কোড ছাড়া প্রোভাইডার URL বদলানো যায় না', async () => {
    const token = await csrfFrom(admin.agent, '/admin/games/providers/setup');
    await admin.agent.post('/admin/games/providers/setup').type('form')
      .send({ _csrf: token, DB_LIVE_API_URL: 'https://evil.example.com' });
    const r = await pool.query("SELECT 1 FROM provider_settings WHERE env_key = 'DB_LIVE_API_URL' AND value = 'https://evil.example.com'");
    expect(r.rows).toHaveLength(0);
  });

  test('কোড ছাড়া Telegram chat id বদলানো যায় না', async () => {
    const telegramConfig = require('../../services/telegramConfig');
    const before = await telegramConfig.getStatus();
    const token = await csrfFrom(admin.agent, '/admin/telegram');
    await admin.agent.post('/admin/telegram/settings').type('form')
      .send({ _csrf: token, enabled: 'true', chat_id: '999000111' });
    const after = await telegramConfig.getStatus();
    expect(after.chatId).toBe(before.chatId);
  });
});

describe('লগইন ও 2FA নীতি', () => {
  test('অ্যাডমিন লগইন (2FA সম্পন্ন) হলে Telegram অ্যালার্ট যায়', async () => {
    const a = await register('sulog');
    const secret = speakeasy.generateSecret({ length: 20 }).base32;
    const secretBox = require('../../utils/secretBox');
    await pool.query("UPDATE users SET role = 'admin', role_key = 'super_admin', totp_enabled = true, totp_secret = $1 WHERE id = $2",
      [secretBox.encrypt(secret), a.id]);
    const { agent, token } = await getCsrfAgent('/admin/login');
    await agent.post('/admin/login').type('form').send({ _csrf: token, username: a.username, password: 'SecurePass123' });
    const t2 = extractCsrfToken((await agent.get('/admin/login/2fa')).text);
    notifyTelegram.mockClear();
    const res = await agent.post('/admin/login/2fa').type('form')
      .send({ _csrf: t2, token: speakeasy.totp({ secret, encoding: 'base32' }) });
    expect(res.headers.location).toBe('/admin');
    expect(lastTelegramText()).toContain('অ্যাডমিন প্যানেলে লগইন');
  });

  test('নিজের 2FA বন্ধ করলে সেশন শেষ — 2FA ছাড়া প্যানেলে থাকা যায় না', async () => {
    const admin = await makeAdmin();
    const token = await csrfFrom(admin.agent, '/admin/2fa/setup');
    const res = await admin.agent.post('/admin/2fa/disable').type('form')
      .send({ _csrf: token, password: 'SecurePass123', token: await admin2faCode(admin.id) });
    expect(res.headers.location).toBe('/admin/login');
    const after = await admin.agent.get('/admin').redirects(0);
    expect(after.status).toBe(302);
    expect(after.headers.location).toMatch(/\/admin\/login/);
    expect((await pool.query('SELECT totp_enabled FROM users WHERE id = $1', [admin.id])).rows[0].totp_enabled).toBe(false);
  });

  test('রেজিস্ট্রেশনে সেশন আইডি বদলায় (session fixation নেই)', async () => {
    const sidFrom = (res) => {
      const c = (res.headers['set-cookie'] || []).find((x) => /^(connect\.sid|bet420\.sid|[^=]*sid)=/i.test(x));
      return c ? c.split(';')[0] : null;
    };
    const agent = request.agent(app);
    const page = await agent.get('/register');
    const before = sidFrom(page);
    const token = extractCsrfToken(page.text);
    const username = uniqueUsername('sufx');
    const reg = await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
      username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
    });
    created.push((await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id);
    const after = sidFrom(reg);
    expect(before).toBeTruthy();
    expect(after).toBeTruthy();
    expect(after).not.toBe(before);
    // নতুন সেশনে লগইন থাকে
    expect((await agent.get('/profile').redirects(0)).status).toBe(200);
  });
});

describe('তৃতীয় পক্ষের স্ক্রিপ্ট ও CSP', () => {
  test.each(['chart.umd.min.js', 'confetti.browser.js', 'three.module.js', 'three.core.js'])('/js/vendor/%s নিজের সার্ভার থেকে আসে', async (f) => {
    const res = await request(app).get(`/js/vendor/${f}`);
    expect(res.status).toBe(200);
    expect(res.headers['content-type']).toMatch(/javascript/);
    expect(res.text.length).toBeGreaterThan(10000);
    expect(res.text).not.toMatch(/sourceMappingURL/);
  });

  test('অজানা vendor ফাইল নেই', async () => {
    expect((await request(app).get('/js/vendor/evil.js')).status).toBe(404);
  });

  test('প্রয়োগ করা CSP-র script-src-এ কোনো CDN নেই', async () => {
    const res = await request(app).get('/login');
    const csp = res.headers['content-security-policy'];
    const scriptSrc = (csp.split(';').find((d) => d.trim().startsWith('script-src ')) || '');
    expect(scriptSrc).toContain("'self'");
    expect(scriptSrc).not.toMatch(/jsdelivr|cdnjs|https:/);
  });

  // Turnstile নিজের সার্ভারে রাখা যায় না; শুধু ওই একটি ফাইলে হুবহু ওই একটি ঠিকানা থাকতে পারে
  test('Turnstile ছাড়া কোনো ভিউ বাইরের স্ক্রিপ্ট লোড করে না', () => {
    const { execSync } = require('child_process');
    const out = execSync('grep -rnoE "<script[^>]+src=\\"https?://[^>]*" views || true', { cwd: require('path').join(__dirname, '..', '..') }).toString().trim();
    expect(out.split('\n').map((l) => l.replace(/:\d+:/, ':'))).toEqual(['views/partials/captcha-field.ejs:<script src="https://challenges.cloudflare.com/turnstile/v0/api.js" async defer']);
  });
});

describe('ঐচ্ছিক অ্যাডমিন IP allow-list', () => {
  function mini(raw) {
    const a = express();
    a.set('trust proxy', 1);
    a.use(createAdminIpAllowlist(raw));
    a.use((req, res) => res.send('ok'));
    return a;
  }

  test('সেট না থাকলে কিছুই আটকায় না', async () => {
    expect((await request(mini('')).get('/admin')).status).toBe(200);
  });

  test('তালিকার বাইরের IP অ্যাডমিন পাথে 404, সাধারণ পাথে বাধা নেই', async () => {
    const a = mini('10.9.8.7');
    for (const p of ['/admin', '/admin/users', '/payment/admin/payment-methods', '/chat/admin', '/api/admin/db-live/x']) {
      const res = await request(a).get(p).set('X-Forwarded-For', '1.2.3.4');
      expect(res.status).toBe(404);
      expect(res.text).toBe('');
    }
    expect((await request(a).get('/').set('X-Forwarded-For', '1.2.3.4')).status).toBe(200);
    expect((await request(a).get('/payment/deposit').set('X-Forwarded-For', '1.2.3.4')).status).toBe(200);
    expect((await request(a).get('/admin').set('X-Forwarded-For', '10.9.8.7')).status).toBe(200);
  });

  test('CIDR ও IPv4-mapped IPv6 মেলে', () => {
    const rules = parseRules('203.0.113.0/24, 2001:db8::1');
    expect(isAllowed('203.0.113.77', rules)).toBe(true);
    expect(isAllowed('::ffff:203.0.113.5', rules)).toBe(true);
    expect(isAllowed('203.0.114.1', rules)).toBe(false);
    expect(isAllowed('2001:db8::1', rules)).toBe(true);
  });
});

describe('step-up redirect নিরাপদ', () => {
  test('শুধু সাইটের ভেতরের পাথ; বাইরের URL হলে /admin', () => {
    expect(resolveRedirect('/admin/users/5', {})).toBe('/admin/users/5');
    expect(resolveRedirect(() => '//evil.com', {})).toBe('/admin');
    expect(resolveRedirect('https://evil.com', {})).toBe('/admin');
    expect(resolveRedirect('/\\evil.com', {})).toBe('/admin');
  });
});
