// অনুরোধের সময়সীমা: আসল `node server.js` বুট করে, কাঁচা TCP সংযোগে ধীরে পাঠানো অনুরোধ কাটা পড়ে কিনা।
const { spawn } = require('node:child_process');
const net = require('node:net');
const path = require('node:path');

jest.setTimeout(90000);
const ROOT = path.join(__dirname, '..', '..');
// ৩২৭৬৮-এর নিচে: এর ওপরের port সিস্টেম নিজে অন্য সংযোগে দেয়, তখন সার্ভার উঠতে পারে না
const PORT = 21000 + Math.floor(Math.random() * 2000);
let child; let out = '';

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** parts = [পাঠানোর লেখা, পরের অপেক্ষা ms] …; সংযোগ বন্ধ হলে (বা waitMs পেরোলে) ফল। */
function talk(parts, waitMs = 5000) {
  return new Promise((resolve) => {
    const started = Date.now();
    let data = ''; let closed = false;
    const s = net.connect(PORT, '127.0.0.1');
    const done = () => { if (closed) return; closed = true; clearTimeout(t); s.destroy(); resolve({ data, ms: Date.now() - started }); };
    const t = setTimeout(() => { data += '[STILL OPEN]'; done(); }, waitMs);
    s.on('data', (d) => { data += d; });
    s.on('error', () => {});
    s.on('close', done);
    s.on('connect', async () => { for (const [text, wait] of parts) { if (closed) return; s.write(text); await sleep(wait || 0); } });
  });
}
const status = (r) => (/^HTTP\/1\.1 (\d+)/.exec(r.data) || [])[1];

beforeAll(async () => {
  child = spawn(process.execPath, ['-r', path.join(ROOT, 'tests/helpers/shrinkTimeouts.preload.js'), path.join(ROOT, 'server.js')], {
    cwd: ROOT,
    env: {
      ...process.env, NODE_ENV: 'development', PROCESS_ROLE: 'web', PORT: String(PORT), DATABASE_SSL: 'false', REDIS_ENABLED: 'false', REDIS_URL: '',
      SESSION_SECRET: 'server_timeouts_test_secret_key_long_enough', SSLCZ_IS_LIVE: 'false', QUEUE_POLL_INTERVAL_MS: '600000'
    }
  });
  child.stdout.on('data', (d) => { out += d; });
  child.stderr.on('data', (d) => { out += d; });
  for (let i = 0; i < 300 && !out.includes('Server running on port'); i++) await sleep(200);
  if (!out.includes('Server running on port')) throw new Error(`server did not boot: ${out.slice(-600)}`);
});
afterAll(async () => {
  const exited = new Promise((r) => { child.once('exit', r); });
  child.kill('SIGKILL');
  await exited;
});

test('server.js হেডারে ৩০ ও পুরো অনুরোধে ৬০ সেকেন্ডের সীমা বসায়', () => {
  expect(out).toContain('TIMEOUTS headers=30000 request=60000');
});

test('হেডার শেষ না করে ঝুলিয়ে রাখলে সংযোগ কাটে', async () => {
  const r = await talk([['GET /health HTTP/1.1\r\nHost: localhost\r\nX-Slow: 1']]);
  expect(status(r)).toBe('408');
  expect(r.ms).toBeGreaterThanOrEqual(450);
});

test('একটু একটু করে হেডার পাঠাতে থাকলেও সীমা বাড়ে না', async () => {
  const drip = Array.from({ length: 40 }, (_, i) => [`X-${i}: 1\r\n`, 100]);
  const r = await talk([['GET /health HTTP/1.1\r\nHost: localhost\r\n', 50], ...drip]);
  expect(status(r)).toBe('408');
  expect(r.ms).toBeLessThan(2500);
});

test('বডি শেষ না করলে সংযোগ কাটে', async () => {
  const r = await talk([['POST /login HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: 500\r\n\r\nusername=a']]);
  expect(status(r)).toBe('408');
  expect(r.ms).toBeGreaterThanOrEqual(950);
});

test('স্বাভাবিক অনুরোধ চলে, আর সীমার ভেতরে দুই ভাগে পাঠালেও', async () => {
  const r = await talk([['GET /health HTTP/1.1\r\nHost: localhost\r\n', 200], ['Connection: close\r\n\r\n']]);
  expect(status(r)).toBe('200');
});
