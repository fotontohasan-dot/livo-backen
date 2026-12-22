// ঠিকানায় থাকা টোকেন/কোড, রিডাইরেক্ট, পাথ ও ঠিকানা-ভিত্তিক কাজের নিয়ম।
process.env.FIREWALL_URL_SCAN = 'false';
const fs = require('fs');
const path = require('path');
const { pool } = require('../../db');
const { getCsrfAgent, freshRequest, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { backUrl } = require('../../utils/redirectBack');
const { resolveRedirect } = require('../../middleware/requireAdmin2FA');
const { lobbyReturnFrom } = require('../../routes/games');

const EVIL = ['//evil.example', '/\\evil.example', '\\\\evil.example', 'https://evil.example/x', 'http:evil.example', 'javascript:alert(1)', 'data:text/html,x',
  '/%2f%2fevil.example', '%2f%2fevil.example', '/%5cevil.example', '/\t/evil.example', '/\n/evil.example', ' //evil.example', 'https://good.example@evil.example', 'https://good.example.evil.example/x'];
/** ব্রাউজার যেভাবে Location পড়ে — শেষে নিজের সাইটেই থাকে তো? */
const staysHome = (loc) => { const u = new URL(String(loc), 'https://good.example/here'); return u.origin === 'https://good.example'; };
const encodeurl = require('encodeurl');

describe('রিডাইরেক্ট', () => {
  test.each(EVIL)('Referer/redirectTo = %j', (bad) => {
    const req = { get: (h) => (/refer/i.test(h) ? bad : h.toLowerCase() === 'host' ? 'good.example' : undefined) };
    expect(staysHome(encodeurl(backUrl(req, '/')))).toBe(true);
    expect(staysHome(encodeurl(resolveRedirect(bad, req)))).toBe(true);
    const lobby = lobbyReturnFrom(bad, 'good.example');
    expect(lobby === null || staysHome(encodeurl(lobby))).toBe(true);
  });
  test.each(EVIL)('/lang, ফর্ম redirect_to, পুরোনো অ্যাডমিন লিংকের query, টুর্নামেন্ট ও এজেন্ট পাথ: %j', async (bad) => {
    const header = bad.replace(/[\n]/g, '');
    const paths = [`/lang/en?next=${encodeURIComponent(bad)}`, `/login?next=${encodeURIComponent(bad)}`, `/tournaments/${encodeURIComponent(bad)}`, `/ag/${encodeURIComponent(bad)}`,
      `/ag/${encodeURIComponent(bad)}/panel`, `/p/${encodeURIComponent(bad)}`, `/reset-password/${encodeURIComponent(bad)}`, `/verify-email/${encodeURIComponent(bad)}`, `/admin/deposits?tab=${encodeURIComponent(bad)}`];
    for (const p of paths) {
      const r = await freshRequest().get(p).set('User-Agent', REALISTIC_UA).set('Referer', header);
      if (r.headers.location) expect(staysHome(r.headers.location)).toBe(true);
    }
  });
  test('রুটে রিকোয়েস্টের মান সরাসরি res.redirect()-এ যায় না', () => {
    const root = path.join(__dirname, '../..');
    const files = ['app.js', ...fs.readdirSync(path.join(root, 'routes')).map((f) => `routes/${f}`), ...fs.readdirSync(path.join(root, 'middleware')).map((f) => `middleware/${f}`)].filter((f) => f.endsWith('.js'));
    const hits = [];
    for (const f of files) fs.readFileSync(path.join(root, f), 'utf8').split('\n').forEach((l, i) => {
      if (/redirect\(\s*(30\d\s*,\s*)?(req\.(query|body|params|headers|get)|decodeURI)/.test(l)) hits.push(`${f}:${i + 1}`);
      if (/redirect\(\s*(30\d\s*,\s*)?`\$\{req\.(query|params|headers|get)/.test(l)) hits.push(`${f}:${i + 1}`);
    });
    expect(hits).toEqual([]);
  });
});

describe('টোকেন/কোড থাকা ঠিকানা', () => {
  test.each(['/reset-password/abc123', '/reset-password/code', '/verify-email/abc123', '/ag/ABCDEFGH', '/ag/ABCDEFGH/panel', '/p/ABCDEFGH', '/tickets/verify/TK-1'])('%s: no-referrer ও no-store', async (p) => {
    const r = await freshRequest().get(p).set('User-Agent', REALISTIC_UA);
    expect(r.headers['referrer-policy']).toBe('no-referrer');
    expect(r.headers['cache-control']).toMatch(/no-store/);
  });
  test('সাধারণ পেজের নীতি অপরিবর্তিত', async () => {
    expect((await freshRequest().get('/login')).headers['referrer-policy']).toBe('strict-origin-when-cross-origin');
  });
  test('ওই পেজগুলোর নিজের ফর্ম চলে (Origin: null + same-origin), বাইরের বা টোকেনহীন জমা আটকায়', async () => {
    const { agent, token } = await getCsrfAgent('/reset-password/code');
    const post = (p, h, body) => agent.post(p).set('User-Agent', REALISTIC_UA).set(h).type('form').send(body);
    const same = { Origin: 'null', 'Sec-Fetch-Site': 'same-origin' };
    expect((await post('/reset-password/code', same, { _csrf: token })).status).toBe(302);
    expect((await post('/reset-password/code', same, {})).status).toBe(403);
    expect((await post('/reset-password/code', { Origin: 'null', 'Sec-Fetch-Site': 'cross-site' }, { _csrf: token })).status).toBe(403);
    expect((await post('/reset-password/code', { Origin: 'null' }, { _csrf: token })).status).toBe(403);
    expect((await post('/login', same, { _csrf: token })).status).toBe(403);
    expect((await post('/reset-password/code', { Origin: 'https://evil.example', 'Sec-Fetch-Site': 'same-origin' }, { _csrf: token })).status).toBe(403);
  });
});

describe('পাথ ট্রাভার্সাল', () => {
  const UP = ['../', '..%2f', '%2e%2e/', '%2e%2e%2f', '..%5c', '..\\', '%252e%252e%252f', '....//', '%2e%2e%5c', '%00/../', '..%c0%af'];
  const TARGETS = ['package.json', 'app.js', '.env', '.env.test', 'etc/passwd'];
  const raw = (p) => new Promise((resolve, reject) => { // supertest/URL পাথ "ঠিক" করে ফেলে, তাই কাঁচা রিকোয়েস্ট
    const { server } = require('../helpers/app');
    const req = require('http').request({ port: server.address().port, path: p, headers: { 'User-Agent': REALISTIC_UA } }, (res) => {
      let b = ''; res.on('data', (d) => { b += d; }); res.on('end', () => resolve({ status: res.statusCode, body: b }));
    });
    req.on('error', reject); req.end();
  });
  beforeAll(async () => { await require('../helpers/app').ensureListening(); });
  test.each(['/', '/js/', '/css/', '/js/vendor/', '/uploads/', '/media/', '/admin/backups/'])('%s থেকে সার্ভারের ফাইল পাওয়া যায় না', async (base) => {
    for (const up of UP) for (const t of TARGETS) {
      const r = await raw(base + up.repeat(3) + t);
      expect(r.body).not.toMatch(/"dependencies"|root:x:0|SESSION_SECRET|DATABASE_URL|require\('express'\)/);
      expect(r.status === 200 && !/<html/i.test(r.body)).toBe(false);
    }
  });
  test('ব্যাকআপ ফাইলের পাথ ফোল্ডারের বাইরে যায় না', () => {
    const bm = require('../../services/backupManager');
    for (const f of ['../../etc/passwd', '..\\..\\x', '/etc/passwd', 'a/../../b.bak', 'db-1.bak\0.txt', '%2e%2e%2fx', '']) expect(() => bm.getBackupFilePath({ filename: f })).toThrow();
  });
});

describe('ঠিকানায় গোপন মান', () => {
  test('গেটওয়ে যাচাইয়ের পাসওয়ার্ড লগ বা এররে আসে না', async () => {
    jest.resetModules();
    const env = { ...process.env };
    Object.assign(process.env, { SSLCZ_STORE_ID: 'store-x', SSLCZ_STORE_PASSWD: 'PASSWD-SENTINEL' });
    const logs = []; const spies = ['log', 'warn', 'error', 'info'].map((k) => jest.spyOn(console, k).mockImplementation((...a) => { logs.push(a.map((x) => (x && x.stack) || String(x)).join(' ')); }));
    const realFetch = global.fetch; let url;
    global.fetch = jest.fn(async (u) => { url = String(u); throw new Error(`request to ${u} failed`); });
    try {
      const ssl = require('../../services/sslcommerz');
      for (const f of [() => ssl.validatePayment('v'), () => ssl.validateByTransactionId('t')]) await f().catch((e) => logs.push(e.stack, String(e.cause && e.cause.stack)));
    } finally { global.fetch = realFetch; spies.forEach((s) => s.mockRestore()); process.env = env; }
    expect(url).toContain('PASSWD-SENTINEL');
    expect(logs.join('\n')).not.toContain('PASSWD-SENTINEL');
  });
  test('টিকেট QR কোনো পাবলিক ফাইল নয়, data URL', async () => {
    const src = fs.readFileSync(path.join(__dirname, '../../services/tickets.js'), 'utf8');
    expect(src).toMatch(/QRCode\.toDataURL/);
    expect(src).not.toMatch(/QRCode\.toFile|writeFile/);
  });
});
