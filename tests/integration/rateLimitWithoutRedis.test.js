// Redis ছাড়া রেট-লিমিট PostgreSQL-এ: একসাথে আসা অনুরোধ সব গোনা হয়, রিস্টার্টের পরও মনে থাকে, পুরনো সারি মুছে যায়।
const { spawn } = require('child_process');
const path = require('path');
const { Pool } = require('pg');

const ROOT = path.join(__dirname, '..', '..');
const TAG = 'norl' + Date.now().toString(36);
let pool;
beforeAll(() => { pool = new Pool({ connectionString: process.env.DATABASE_URL, ssl: false, max: 2 }); });
afterAll(async () => {
  await pool.query('DELETE FROM rate_limits WHERE key LIKE $1', [`%${TAG}%`]);
  await pool.end();
});

/** নতুন মডিউল = নতুন প্রসেসের মতো খালি মেমরি */
function freshStore(prefix, windowMs = 60000) {
  let store;
  jest.isolateModules(() => {
    jest.doMock('../../services/cache', () => ({ incrWithExpiry: async () => null, decrFloor: async () => null, resetKey: async () => false }));
    store = new (require('../../services/rateLimitStore'))(prefix);
  });
  store.init({ windowMs });
  return store;
}

describe('PostgreSQL স্টোর', () => {
  test('একসাথে ২০টা অনুরোধে প্রতিটা আলাদা সংখ্যা পায়, একটাও হারায় না', async () => {
    const s = freshStore('rl:login:acctip:');
    const hits = (await Promise.all(Array.from({ length: 20 }, () => s.increment(`${TAG}-a`)))).map((r) => r.totalHits);
    expect(hits.sort((a, b) => a - b)).toEqual(Array.from({ length: 20 }, (_, i) => i + 1));
  });
  test('নতুন প্রসেসেও আগের হিসাব থাকে; সফল অনুরোধে ১ কমে, ০-এর নিচে নয়; reset-এ মোছে', async () => {
    await freshStore('rl:2fa:').increment(`${TAG}-b`);
    const s = freshStore('rl:2fa:');
    expect((await s.increment(`${TAG}-b`)).totalHits).toBe(2);
    for (let i = 0; i < 3; i++) await s.decrement(`${TAG}-b`);
    expect((await s.increment(`${TAG}-b`)).totalHits).toBe(1);
    await s.resetKey(`${TAG}-b`);
    expect((await s.increment(`${TAG}-b`)).totalHits).toBe(1);
  });
  test('সময় পেরোলে আবার ১ থেকে, নতুন সময়সীমা সহ', async () => {
    const s = freshStore('rl:reset:ip:');
    await s.increment(`${TAG}-c`); await s.increment(`${TAG}-c`);
    await pool.query("UPDATE rate_limits SET reset_at = NOW() - INTERVAL '1 second' WHERE key LIKE $1", [`%${TAG}-c`]);
    const r = await s.increment(`${TAG}-c`);
    expect(r.totalHits).toBe(1);
    expect(r.resetTime.getTime()).toBeGreaterThan(Date.now() + 50000);
  });
  test('সাধারণ পেজের সীমা DB-তে লেখে না', async () => {
    await freshStore('rl:general:').increment(`${TAG}-d`);
    expect((await pool.query('SELECT 1 FROM rate_limits WHERE key LIKE $1', [`%${TAG}-d`])).rowCount).toBe(0);
  });
});

describe('Redis ছাড়া production-এর মতো সার্ভার', () => {
  const PORT = 14861;
  const LOGIN = `nobody_${TAG}`;

  async function withServer(fn) {
    const child = spawn(process.execPath, ['server.js'], {
      cwd: ROOT, stdio: ['ignore', 'pipe', 'pipe'],
      env: {
        ...process.env, NODE_ENV: 'development', PORT: String(PORT), DATABASE_SSL: 'false', PROCESS_ROLE: 'all',
        REDIS_ENABLED: 'false', REDIS_URL: '', SESSION_STORE_TYPE: 'postgres', QUEUE_POLL_INTERVAL_MS: '300',
        SESSION_SECRET: 'no_redis_runtime_test_secret_long_enough', FRONTEND_URL: 'http://localhost:4123'
      }
    });
    let out = '';
    child.stdout.on('data', (d) => { out += d; });
    child.stderr.on('data', (d) => { out += d; });
    const until = async (cond, label) => {
      const end = Date.now() + 40000;
      while (!(await cond())) {
        if (Date.now() > end) throw new Error(`timeout: ${label}\n${out.slice(-1500)}`);
        await new Promise((r) => setTimeout(r, 200));
      }
    };
    const exited = new Promise((r) => child.on('exit', r));
    try {
      await until(() => /Server running on port/.test(out), 'listen');
      return await fn({ out: () => out, until });
    } finally { child.kill('SIGTERM'); await exited; }
  }

  async function failLogin() {
    const base = `http://127.0.0.1:${PORT}`;
    const page = await fetch(`${base}/login`);
    const cookie = page.headers.getSetCookie().map((c) => c.split(';')[0]).join('; ');
    const csrf = /<meta name="csrf-token" content="([^"]+)"/.exec(await page.text())[1];
    const r = await fetch(`${base}/login`, {
      method: 'POST', redirect: 'manual', headers: { cookie, 'content-type': 'application/x-www-form-urlencoded' },
      body: new URLSearchParams({ identifier: LOGIN, username: LOGIN, password: 'wrong-password', _csrf: csrf })
    });
    return r.status;
  }

  test('চালু হয়, কিউ/শিডিউল/ব্যাকআপ চলে, আর লগইনের সীমা রিস্টার্টের পরও থাকে', async () => {
    await withServer(async ({ out, until }) => {
      expect(out()).toMatch(/Express session store: PostgreSQL/);
      await until(() => /Scheduler চালু হয়েছে/.test(out()) && /\[queue\] worker started/.test(out()), 'background');
      const { rows: [job] } = await pool.query(
        `INSERT INTO job_queue (type, payload) VALUES ('notification', $1) RETURNING id`, [JSON.stringify({ userIds: [] })]);
      await until(async () => (await pool.query('SELECT status FROM job_queue WHERE id = $1', [job.id])).rows[0]?.status === 'completed', 'queue job');
      const jobs = (await pool.query('SELECT key FROM cron_jobs')).rows.map((r) => r.key);
      expect(jobs).toEqual(expect.arrayContaining(['referral_loss_settle', 'live_bet_sync', 'dbg_bet_sync', 'gateway_deposit_reconcile']));
      let last;
      for (let i = 0; i < 11; i++) last = await failLogin();
      expect(last).toBe(429);
    });
    await withServer(async () => { expect(await failLogin()).toBe(429); });
  }, 120000);
});
