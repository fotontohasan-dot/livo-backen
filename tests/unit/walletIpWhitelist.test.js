// tests/unit/walletIpWhitelist.test.js
// ওয়ালেট কলব্যাক IP whitelist — অনুমোদিত IP পাস, বাকিরা 403/404, অন্য পাথে প্রভাব নেই।

const express = require('express');
const request = require('supertest');
const { createWalletIpWhitelist, DEFAULT_ALLOWED_IPS } = require('../../middleware/walletIpWhitelist');

function buildApp(opts, hops = 1) {
  const app = express();
  app.set('trust proxy', hops);
  app.use(createWalletIpWhitelist({ env: { NODE_ENV: 'test' }, ...opts }));
  app.all(/.*/, (req, res) => res.status(200).json({ ok: true }));
  return app;
}

describe('walletIpWhitelist', () => {
  test('ডিফল্ট তালিকায় দেওয়া দুটো IP আছে', () => {
    expect(DEFAULT_ALLOWED_IPS).toEqual(['16.163.151.167', '34.150.27.205']);
  });

  test.each(DEFAULT_ALLOWED_IPS)('অনুমোদিত IP %s পাস করে', async (ip) => {
    const res = await request(buildApp()).post('/wallet-callback/panda-sports/addDeduct').set('X-Forwarded-For', ip);
    expect(res.status).toBe(200);
  });

  test('অননুমোদিত IP 403 পায়', async () => {
    const app = buildApp();
    for (const p of ['/wallet-callback/panda-sports/balance', '/wallet-callback/panda-sports', '/WALLET-CALLBACK/panda-sports/trade']) {
      const res = await request(app).post(p).set('X-Forwarded-For', '198.51.100.7');
      expect(res.status).toBe(403);
    }
  });

  test('X-Forwarded-For-এর বাঁদিকে অনুমোদিত IP বসিয়ে ফাঁকি দেওয়া যায় না', async () => {
    const res = await request(buildApp())
      .post('/wallet-callback/panda-sports/trade')
      .set('X-Forwarded-For', '16.163.151.167, 198.51.100.7');
    expect(res.status).toBe(403);
  });

  test('WALLET_IP_DENY_STATUS=404 হলে 404', async () => {
    const app = buildApp({ env: { NODE_ENV: 'test', WALLET_IP_DENY_STATUS: '404' } });
    const res = await request(app).post('/wallet-callback/panda-sports/balance').set('X-Forwarded-For', '198.51.100.7');
    expect(res.status).toBe(404);
  });

  test('WALLET_ALLOWED_IPS (CIDR সহ) ডিফল্ট তালিকা বদলায়', async () => {
    const app = buildApp({ env: { NODE_ENV: 'test', WALLET_ALLOWED_IPS: '203.0.113.0/24' } });
    expect((await request(app).post('/wallet-callback/panda-sports/x').set('X-Forwarded-For', '203.0.113.9')).status).toBe(200);
    expect((await request(app).post('/wallet-callback/panda-sports/x').set('X-Forwarded-For', '16.163.151.167')).status).toBe(403);
  });

  test('অন্য পাথ (DB Live, /provider, ইউজার API, bKash, হেলথ) প্রভাবিত হয় না', async () => {
    const app = buildApp();
    for (const p of ['/wallet-callback/db-live/betConfirm', '/provider/db-games/bet', '/api/live-casino/balance', '/wallet-callback/bkash', '/health', '/wallet-callback/panda-sportsx']) {
      const res = await request(app).get(p).set('X-Forwarded-For', '198.51.100.7');
      expect(res.status).toBe(200);
    }
  });

  test('খালি তালিকা হলে fail-closed', async () => {
    const res = await request(buildApp({ allowedIps: '' })).post('/wallet-callback/panda-sports/x').set('X-Forwarded-For', '16.163.151.167');
    expect(res.status).toBe(403);
  });
});
