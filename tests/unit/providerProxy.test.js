// utils/providerProxy.js + integrationFetch — গেম প্রোভাইডারের কল নিজেদের প্রক্সি দিয়ে
const http = require('http');
const net = require('net');

let target, proxy, targetUrl, proxyUrl;
const tunnels = [];

beforeAll(async () => {
  target = http.createServer((req, res) => { res.setHeader('content-type', 'application/json'); res.end(JSON.stringify({ ok: true, path: req.url })); });
  await new Promise((r) => target.listen(0, '127.0.0.1', r));
  targetUrl = `http://127.0.0.1:${target.address().port}`;

  // CONNECT-টানেল প্রক্সি (Squid/tinyproxy যেভাবে কাজ করে); Basic auth যাচাই করে
  proxy = http.createServer((req, res) => { res.statusCode = 405; res.end(); });
  proxy.on('connect', (req, client, head) => {
    const auth = req.headers['proxy-authorization'] || '';
    tunnels.push({ to: req.url, auth });
    if (auth !== `Basic ${Buffer.from('u:p@ss').toString('base64')}`) {
      client.end('HTTP/1.1 407 Proxy Authentication Required\r\n\r\n');
      return;
    }
    const [host, port] = req.url.split(':');
    const upstream = net.connect(Number(port), host, () => {
      client.write('HTTP/1.1 200 Connection Established\r\n\r\n');
      if (head && head.length) upstream.write(head);
      upstream.pipe(client); client.pipe(upstream);
    });
    upstream.on('error', () => client.destroy());
  });
  await new Promise((r) => proxy.listen(0, '127.0.0.1', r));
  proxyUrl = `http://u:${encodeURIComponent('p@ss')}@127.0.0.1:${proxy.address().port}`;
});

afterAll(async () => {
  await new Promise((r) => target.close(r));
  await new Promise((r) => proxy.close(r));
});

beforeEach(() => {
  tunnels.length = 0;
  delete process.env.PROVIDER_PROXY_URL;
  delete process.env.PROVIDER_PROXY_SCOPE;
  require('../../utils/providerProxy')._reset();
});

const pp = () => require('../../utils/providerProxy');

test('scope: শুধু প্রোভাইডার integration, পেমেন্ট/Telegram নয়', () => {
  const env = { PROVIDER_PROXY_URL: 'http://1.2.3.4:3128' };
  expect(pp().inScope('casino:db-esports', env)).toBe(true);
  expect(pp().inScope('casino:db-slots', env)).toBe(true);
  expect(pp().inScope('live-casino', env)).toBe(true);
  expect(pp().inScope('wallet:live-casino', env)).toBe(true);
  expect(pp().inScope('telegram', env)).toBe(false);
  expect(pp().inScope('payment:sslcommerz', env)).toBe(false);
  expect(pp().inScope('live-casino-extra', env)).toBe(false);
  expect(pp().inScope('casino:db-esports', {})).toBe(false); // URL না থাকলে কখনো নয়
  expect(pp().inScope('telegram', { ...env, PROVIDER_PROXY_SCOPE: 'telegram' })).toBe(true);
});

test('masked: পাসওয়ার্ড লগে যায় না', () => {
  expect(pp().masked('http://user:secret@162.218.244.173:3128')).toBe('http://***@162.218.244.173:3128');
  expect(pp().masked('http://162.218.244.173:3128')).toBe('http://162.218.244.173:3128');
});

test('integrationFetch: casino:* প্রক্সির টানেল দিয়ে যায়, telegram সরাসরি', async () => {
  process.env.PROVIDER_PROXY_URL = proxyUrl;
  const { integrationFetch } = require('../../utils/integrationHttp');

  const r1 = await integrationFetch('casino:db-esports', `${targetUrl}/api/x`, {}, { breaker: false });
  expect(await r1.json()).toEqual({ ok: true, path: '/api/x' });
  expect(tunnels).toHaveLength(1);
  expect(tunnels[0].to).toBe(`127.0.0.1:${target.address().port}`);

  const r2 = await integrationFetch('telegram', `${targetUrl}/send`, {}, { breaker: false });
  expect(r2.status).toBe(200);
  expect(tunnels).toHaveLength(1); // নতুন টানেল নেই
});

test('integrationFetch: breaker-পথেও প্রক্সি (live-casino)', async () => {
  process.env.PROVIDER_PROXY_URL = proxyUrl;
  const { integrationFetch } = require('../../utils/integrationHttp');
  const r = await integrationFetch('live-casino', `${targetUrl}/api/merchant/x`, { method: 'POST', body: '{}' });
  expect(r.status).toBe(200);
  expect(tunnels.length).toBeGreaterThanOrEqual(1);
});

test('প্রক্সির পাসওয়ার্ড ভুল → কল ব্যর্থ হয় (সরাসরি চলে যায় না)', async () => {
  process.env.PROVIDER_PROXY_URL = proxyUrl.replace(encodeURIComponent('p@ss'), 'wrong');
  const { integrationFetch } = require('../../utils/integrationHttp');
  await expect(integrationFetch('casino:db-slots', `${targetUrl}/x`, {}, { breaker: false })).rejects.toBeTruthy();
});

test('ভুল PROVIDER_PROXY_URL (socks) → স্পষ্ট error', async () => {
  process.env.PROVIDER_PROXY_URL = 'socks5://1.2.3.4:1080';
  const { integrationFetch } = require('../../utils/integrationHttp');
  await expect(integrationFetch('casino:db-slots', `${targetUrl}/x`, {}, { breaker: false })).rejects.toThrow(/http:\/\/ or https:\/\//);
});

test('PROVIDER_PROXY_URL না থাকলে আচরণ অপরিবর্তিত', async () => {
  const { integrationFetch } = require('../../utils/integrationHttp');
  const r = await integrationFetch('casino:db-esports', `${targetUrl}/y`, {}, { breaker: false });
  expect(r.status).toBe(200);
  expect(tunnels).toHaveLength(0);
});

test('DB Live health ping (GET /api/merchant/ok) প্রক্সির টানেল দিয়ে যায়', async () => {
  process.env.PROVIDER_PROXY_URL = proxyUrl;
  const api = require('../../services/liveCasinoService');
  api.reloadConfig({ ...process.env, DB_LIVE_API_URL: targetUrl });
  try {
    // টার্গেট সার্ভার DB-র মতো উত্তর দেয় না, তাই ping ব্যর্থ — আমরা শুধু দেখি কলটা প্রক্সি দিয়ে গেছে কিনা
    await api.ping({ timeoutMs: 3000 }).catch(() => {});
    expect(tunnels).toHaveLength(1);
    expect(tunnels[0].to).toBe(targetUrl.replace('http://', ''));
  } finally { api.reloadConfig(); }
});
