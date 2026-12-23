// Cloudflare Turnstile: রেজিস্ট্রেশনে সবসময়, লগইনে সন্দেহ হলে; hostname ও action মিলতে হয়; রিসেট পাতা আগের মতো।
const { pool } = require('../../db');
const { getCsrfAgent, freshRequest, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');

const ENV = { TURNSTILE_SITE_KEY: 'site-key-test', TURNSTILE_SECRET_KEY: 'secret-key-test', TURNSTILE_HOSTNAMES: 'play.example.com' };
const saved = {}; const realFetch = global.fetch;
let answer; let sent;

beforeEach(() => {
  for (const k of Object.keys(ENV)) { saved[k] = process.env[k]; process.env[k] = ENV[k]; }
  answer = { success: true, hostname: 'play.example.com', action: 'register' }; sent = [];
  global.fetch = async (url, opts) => {
    if (!String(url).includes('challenges.cloudflare.com')) return realFetch(url, opts);
    sent.push(Object.fromEntries(new URLSearchParams(opts.body)));
    if (answer instanceof Error) throw answer;
    return { status: 200, json: async () => answer };
  };
});
afterEach(() => {
  global.fetch = realFetch;
  for (const k of Object.keys(ENV)) { if (saved[k] === undefined) delete process.env[k]; else process.env[k] = saved[k]; }
});

async function register(extra) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('ts');
  const res = await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'Str0ngPassw0rd', confirmPassword: 'Str0ngPassw0rd', _csrf: token, ...extra });
  const made = (await pool.query('SELECT 1 FROM users WHERE username = $1', [username])).rowCount;
  return { res, made };
}

test('পাতায় widget আছে, অঙ্কের প্রশ্ন নেই; CSP-তে Turnstile শুধু লগইন ও রেজিস্ট্রেশনে', async () => {
  const page = await freshRequest().get('/register').set('User-Agent', REALISTIC_UA);
  expect(page.text).toContain('data-sitekey="site-key-test" data-action="register"');
  expect(page.text).not.toContain('captcha_answer');
  expect(page.text).not.toContain('secret-key-test');
  const csp = (r) => r.headers['content-security-policy'];
  const has = (r, d) => new RegExp(`${d} [^;]*https://challenges\\.cloudflare\\.com`).test(csp(r));
  expect(has(page, 'script-src') && has(page, 'frame-src')).toBe(true);
  expect(has(await freshRequest().get('/login'), 'script-src')).toBe(true);
  for (const p of ['/', '/forgot-password', '/terms']) expect(csp(await freshRequest().get(p))).not.toContain('challenges.cloudflare.com');
});

test('ঠিক টোকেনে রেজিস্ট্রেশন হয়; টোকেন ও গোপন কী শুধু Cloudflare-এ যায়', async () => {
  const { made } = await register({ 'cf-turnstile-response': 'tok-1' });
  expect(made).toBe(1);
  expect(sent).toEqual([{ secret: 'secret-key-test', response: 'tok-1' }]);
});

test.each([
  ['টোকেন নেই', {}, null],
  ['টোকেন লেখা নয়', { 'cf-turnstile-response': ['a', 'b'] }, null],
  ['Cloudflare মানেনি', { 'cf-turnstile-response': 'x' }, { success: false, 'error-codes': ['timeout-or-duplicate'] }],
  ['অন্য সাইটের টোকেন', { 'cf-turnstile-response': 'x' }, { success: true, hostname: 'evil.example', action: 'register' }],
  ['অন্য ফর্মের টোকেন', { 'cf-turnstile-response': 'x' }, { success: true, hostname: 'play.example.com', action: 'login' }],
  ['যোগাযোগ ব্যর্থ', { 'cf-turnstile-response': 'x' }, new Error('network')]
])('রেজিস্ট্রেশন হয় না: %s', async (_n, body, reply) => {
  if (reply) answer = reply;
  const { res, made } = await register(body);
  expect(made).toBe(0);
  expect(res.headers.location).toBe('/register');
  if (!reply) expect(sent).toHaveLength(0);
});

test('লগইনে সন্দেহ না হলে লাগে না; হলে লাগে, আর পরের পাতায় widget আসে', async () => {
  const g = await getCsrfAgent('/login');
  const post = (extra) => g.agent.post('/login').set('User-Agent', REALISTIC_UA).type('form')
    .send({ identifier: 'nobody_ts', password: 'wrong', _csrf: g.token, ...extra });
  await post({});
  expect(sent).toHaveLength(0);
  await post({ website: 'http://spam.example' }); // হানিপট
  const page = await g.agent.get('/login').set('User-Agent', REALISTIC_UA);
  expect(page.text).toContain('data-action="login"');
  answer = { success: true, hostname: 'play.example.com', action: 'login' };
  await post({ website: 'x', 'cf-turnstile-response': 'tok-2' });
  expect(sent).toEqual([{ secret: 'secret-key-test', response: 'tok-2' }]);
});

test('Cloudflare সাড়া না দিলে আলাদা সহজ বার্তা ও আবার চেষ্টার বোতাম; ভুল উত্তরে আগের বার্তা', async () => {
  const visit = async (reply) => {
    answer = reply;
    const { agent, token } = await getCsrfAgent('/register');
    await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
      .send({ username: uniqueUsername('ts'), phone: uniquePhone(), password: 'Str0ngPassw0rd', confirmPassword: 'Str0ngPassw0rd', _csrf: token, 'cf-turnstile-response': 'x' });
    return (await agent.get('/register').set('User-Agent', REALISTIC_UA)).text.replace(/<div id="captchaFailed"[\s\S]*?<\/div>/, '');
  };
  const { error_captcha_unavailable: down, captcha_retry: retry } = require('../../locales/bn.json');
  expect(await visit(new Error('network'))).toContain(down);
  expect(await visit({ success: false, 'error-codes': ['internal-error'] })).toContain(down);
  expect(await visit({ success: false, 'error-codes': ['invalid-input-response'] })).not.toContain(down);
  const page = (await freshRequest().get('/register').set('User-Agent', REALISTIC_UA)).text;
  expect(page).toMatch(/id="captchaFailed" role="alert" hidden/);
  expect(page).toContain(retry);
});

test('রিসেট পাতায় Turnstile নেই', async () => {
  const page = await freshRequest().get('/forgot-password').set('User-Agent', 'curl/8');
  expect(page.text).toContain('name="captcha_answer"');
  expect(page.text).not.toContain('cf-turnstile');
});

test('কী না থাকলে আগের যাচাই চলে', async () => {
  delete process.env.TURNSTILE_SECRET_KEY;
  expect((await register({})).made).toBe(1);
  expect((await freshRequest().get('/register').set('User-Agent', 'curl/8')).text).toContain('captcha_answer');
  expect(sent).toHaveLength(0);
});
