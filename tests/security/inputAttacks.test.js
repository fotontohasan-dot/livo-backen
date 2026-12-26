// বিপজ্জনক ইনপুট: prototype, ফাইলের পথ, দ্ব্যর্থক HTTP অনুরোধ, ত্রুটির পাতা ও সমস্যার নম্বর।
jest.mock('express-rate-limit', () => {
  const off = () => (req, res, next) => next();
  return Object.assign(off, jest.requireActual('express-rate-limit'), { rateLimit: off, default: off });
});
process.env.FIREWALL_URL_SCAN = 'false'; // ফায়ারওয়াল ছাড়াও ভেতরের কোড নিরাপদ থাকতে হবে
const net = require('net');
const fs = require('fs');
const path = require('path');
const { pool } = require('../../db');
const { server, freshRequest, getCsrfAgent, REALISTIC_UA } = require('../helpers/app');

const ROOT = path.join(__dirname, '..', '..');

test('prototype: JSON ও ফর্ম দুভাবেই পাঠালে কোনো অবজেক্ট বদলায় না', async () => {
  const { agent, token } = await getCsrfAgent('/register');
  const paths = ['/login', '/register', '/forgot-password', '/chat/send', '/payment/deposit', '/payment/withdraw', '/profile/update', '/accumulator/place', '/matches/1/bet', '/support/report', '/wallet-callback/bkash'];
  for (const p of paths) {
    for (const body of ['{"__proto__":{"polluted":1},"a":{"constructor":{"prototype":{"polluted":1}}}}', '{"constructor":{"prototype":{"polluted":1}}}']) {
      expect((await agent.post(p).set('X-CSRF-Token', token).set('User-Agent', REALISTIC_UA).set('Content-Type', 'application/json').send(body)).status).not.toBe(500);
    }
    expect((await agent.post(p).set('X-CSRF-Token', token).set('User-Agent', REALISTIC_UA).type('form')
      .send('__proto__[polluted]=1&constructor[prototype][polluted]=1&a[__proto__][polluted]=1')).status).not.toBe(500);
    await agent.get(`${p}?__proto__[polluted]=1&constructor[prototype][polluted]=1`).set('User-Agent', REALISTIC_UA);
    expect({}.polluted).toBeUndefined();
  }
});

test('Content-Type: অচেনা ধরনের বডি পড়া হয় না, তাই তার ভেতরের CSRF টোকেন বা তথ্য কাজে লাগে না', async () => {
  const { agent, token } = await getCsrfAgent('/register');
  const username = `ct${Date.now().toString(36)}`;
  const fields = { username, phone: '01712345678', password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token };
  for (const type of ['text/plain', 'application/xml', 'text/html', 'application/octet-stream']) {
    for (const body of [JSON.stringify(fields), new URLSearchParams(fields).toString()]) {
      expect([type, (await agent.post('/register').set('User-Agent', REALISTIC_UA).set('Content-Type', type).send(body)).status]).toEqual([type, 403]);
    }
  }
  expect((await pool.query('SELECT 1 FROM users WHERE username = $1', [username])).rowCount).toBe(0);
});

test('ফাইলের পথ: ফোল্ডারের বাইরের ফাইল পড়া যায় না', async () => {
  const up = ['../', '..%2f', '%2e%2e/', '%2e%2e%2f', '..%5c', '%252e%252e%252f', '....//'];
  for (const base of ['/js/', '/css/', '/images/', '/uploads/', '/media/', '/media/docs/', '/locales/']) {
    for (const u of up) {
      for (const file of ['package.json', 'server.js', '.env.example']) {
        for (const depth of [1, 2, 4]) {
          const res = await raw(`GET ${base}${u.repeat(depth)}${file} HTTP/1.1\r\nHost: localhost\r\nUser-Agent: ${REALISTIC_UA}\r\nConnection: close\r\n\r\n`);
          expect(res).not.toMatch(/"dependencies"|assertClientBuild|SESSION_SECRET=/);
        }
      }
    }
  }
});

// কাঁচা সংযোগ: supertest পথ ও হেডার নিজে ঠিক করে দেয়, তাই এখানে সরাসরি
function raw(text) {
  return new Promise((resolve, reject) => {
    const s = net.connect(server.address().port, '127.0.0.1', () => s.write(text));
    let out = '';
    s.setTimeout(5000, () => { s.destroy(); resolve(out); });
    s.on('data', (d) => { out += d; });
    s.on('close', () => resolve(out));
    s.on('error', reject);
  });
}

test.each([
  ['Content-Length ও Transfer-Encoding একসাথে', 'Content-Length: 6\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\nX'],
  ['দুটো আলাদা Content-Length', 'Content-Length: 1\r\nContent-Length: 6\r\n\r\nabcdef'],
  ['অচেনা Transfer-Encoding', 'Transfer-Encoding: xchunked\r\n\r\n0\r\n\r\n'],
  ['হেডারের নামে ফাঁকা', 'Transfer-Encoding : chunked\r\n\r\n0\r\n\r\n']
])('দ্ব্যর্থক HTTP অনুরোধ ফেরত (%s)', async (_n, tail) => {
  const res = await raw(`POST /login HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/x-www-form-urlencoded\r\n${tail}`);
  expect(res).toMatch(/^HTTP\/1\.1 400 /);
  expect(res.match(/HTTP\/1\.1 \d+/g)).toHaveLength(1);
});

test('বাইরের কমান্ড শুধু tar ও df, শেল ছাড়া', () => {
  const files = ['routes', 'services', 'utils', 'middleware', 'queues'].flatMap((d) => fs.readdirSync(path.join(ROOT, d), { recursive: true })
    .filter((f) => f.endsWith('.js')).map((f) => path.join(d, f)));
  const using = files.filter((f) => /require\(['"](node:)?child_process['"]\)/.test(fs.readFileSync(path.join(ROOT, f), 'utf8')));
  expect(using.sort()).toEqual(['services/backupManager.js', 'services/healthCheck.js']);
  for (const f of using) {
    const src = fs.readFileSync(path.join(ROOT, f), 'utf8');
    expect(src).not.toMatch(/shell:\s*true|\bexecSync\(|[^.\w]exec\(/);
    for (const [, cmd] of src.matchAll(/(?:spawn|execFileSync)\(([^,]+),/g)) expect(["'tar'", "'df'"]).toContain(cmd);
  }
});

describe('ত্রুটির উত্তর', () => {
  const fail = async (accept) => {
    const spy = jest.spyOn(console, 'error').mockImplementation(() => {});
    const real = pool.query.bind(pool);
    const q = jest.spyOn(pool, 'query').mockImplementation((sql, ...rest) => (/INSERT INTO error_logs/.test(sql) ? real(sql, ...rest)
      : Promise.reject(new Error('relation "secret_table" does not exist at /srv/app/db.js:12'))));
    try {
      const { app } = require('../helpers/app');
      const layer = (req, res, next) => next(new Error('relation "secret_table" does not exist at /srv/app/db.js:12'));
      const stack = (app.expressApp || require('../helpers/app').expressApp).router.stack;
      stack.splice(stack.length - 3, 0, ...makeLayer(layer));
      const res = await freshRequest().get('/__boom').set('User-Agent', REALISTIC_UA).set('Accept', accept);
      return { res, logged: spy.mock.calls.map((c) => c.join(' ')).join('\n') };
    } finally { q.mockRestore(); spy.mockRestore(); }
  };
  const makeLayer = (fn) => { const e = require('express')(); e.get('/__boom', fn); return e.router.stack.slice(-1); };

  test.each(['application/json', 'text/html'])('%s: সহজ বার্তা ও নম্বর; ভেতরের তথ্য নয়', async (accept) => {
    const { res, logged } = await fail(accept);
    expect(res.status).toBe(500);
    expect(res.text).not.toMatch(/secret_table|\/srv\/app|db\.js|stack/i);
    const id = res.headers['x-request-id'];
    expect(res.text).toContain(id);
    expect(logged).toContain(id);
  });

  test('বাইরে থেকে পাঠানো নম্বর শুধু সাধারণ আইডি হলে চলে', async () => {
    const send = async (v) => (await freshRequest().get('/healthz').set('X-Request-Id', v)).headers['x-request-id'];
    expect(await send('abc-12345678')).toBe('abc-12345678');
    for (const bad of ['<script>alert(1)</script>', 'x'.repeat(300), 'a b c d e f g h', '../../etc/passwd']) expect(await send(bad)).toMatch(/^[0-9a-f-]{36}$/);
  });
});
