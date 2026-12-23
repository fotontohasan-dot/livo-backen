// অনুমোদিত ঠিকানা শুধু PUBLIC_APP_URL ও ALLOWED_ORIGINS থেকে আসে; কোডে স্থায়ী কোনো হোস্ট নেই।
const fs = require('fs');
const path = require('path');

const KEYS = ['PUBLIC_APP_URL', 'BASE_URL', 'ALLOWED_ORIGINS', 'RENDER_EXTERNAL_URL', 'TELEGRAM_WEBHOOK_SECRET', 'TELEGRAM_BOT_TOKEN'];
const saved = Object.fromEntries(KEYS.map((k) => [k, process.env[k]]));
const load = (file, env = {}) => {
  KEYS.forEach((k) => { delete process.env[k]; });
  Object.assign(process.env, env);
  let mod;
  jest.isolateModules(() => { mod = require(file); });
  return mod;
};
afterAll(() => KEYS.forEach((k) => { if (saved[k] === undefined) delete process.env[k]; else process.env[k] = saved[k]; }));

const ORIGINS = '../../utils/allowedOrigins';

test('কিছু সেট না থাকলে কোনো ঠিকানাই বিশ্বস্ত নয়', () => {
  const m = load(ORIGINS);
  expect(m.ALLOWED_ORIGINS).toEqual([]);
  expect(m.isAllowedOrigin('https://bet420-backen.onrender.com')).toBe(false);
});

test('PUBLIC_APP_URL ও ALLOWED_ORIGINS থেকে আসে; পাথ ও শেষের / বাদ যায়, ভুল মান উপেক্ষা হয়', () => {
  const m = load(ORIGINS, { PUBLIC_APP_URL: 'https://site.example.test/', ALLOWED_ORIGINS: 'https://a.example.test/, https://b.example.test:8443/x,not a url,javascript:alert(1),*' });
  expect(m.ALLOWED_ORIGINS).toEqual(['https://site.example.test', 'https://a.example.test', 'https://b.example.test:8443']);
  expect(m.isAllowedOrigin('https://site.example.test')).toBe(true);
  for (const bad of ['http://site.example.test', 'https://site.example.test:444', 'https://site.example.test.evil.example', 'null']) expect(m.isAllowedOrigin(bad)).toBe(false);
});

test('সার্ভারের চলমান কোডে পুরনো ঠিকানা কোথাও নেই', () => {
  const root = path.join(__dirname, '..', '..');
  const files = ['app.js', 'telegram-bot.js', 'migrations.js', 'render.yaml', '.env.example'];
  const walk = (dir) => fs.readdirSync(path.join(root, dir), { withFileTypes: true }).forEach((e) => (e.isDirectory() ? walk(`${dir}/${e.name}`) : files.push(`${dir}/${e.name}`)));
  ['config', 'middleware', 'routes', 'services', 'utils', 'views', 'public/js', 'locales'].filter((d) => fs.existsSync(path.join(root, d))).forEach(walk);
  expect(files.filter((f) => /bet420-backen\.onrender\.com/.test(fs.readFileSync(path.join(root, f), 'utf8')))).toEqual([]);
});

test('Telegram webhook সাইটের নিজের ঠিকানায় যায়; সেটি না থাকলে Render-এর ঠিকানা', async () => {
  const realFetch = global.fetch;
  const urls = [];
  global.fetch = async (_u, o) => { urls.push(JSON.parse(o.body).url); return new Response('{"ok":true,"result":true}', { status: 200 }); };
  try {
    const env = { TELEGRAM_WEBHOOK_SECRET: 's', TELEGRAM_BOT_TOKEN: '1234567:unit-test', RENDER_EXTERNAL_URL: 'https://old.example.test' };
    for (const extra of [{ PUBLIC_APP_URL: 'https://site.example.test/' }, {}]) {
      const m = load('../../services/telegramWebhookSetup', { ...env, ...extra });
      expect((await m.registerWebhook()).ok).toBe(true);
    }
  } finally { global.fetch = realFetch; }
  expect(urls).toEqual(['https://site.example.test/api/telegram/webhook', 'https://old.example.test/api/telegram/webhook']);
});
