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

  test('অন্য পাথ (/provider, ইউজার API, bKash, হেলথ) প্রভাবিত হয় না', async () => {
    const app = buildApp();
    for (const p of ['/provider/db-games/bet', '/api/live-casino/balance', '/wallet-callback/bkash', '/health', '/wallet-callback/panda-sportsx']) {
      const res = await request(app).get(p).set('X-Forwarded-For', '198.51.100.7');
      expect(res.status).toBe(200);
    }
  });

  test('খালি তালিকা হলে fail-closed', async () => {
    const res = await request(buildApp({ allowedIps: '' })).post('/wallet-callback/panda-sports/x').set('X-Forwarded-For', '16.163.151.167');
    expect(res.status).toBe(403);
  });

  test.each([
    ['db-live', '/wallet-callback/db-live/betConfirm', '18.166.41.182', '34.150.113.151'],
    ['db-esports', '/wallet-callback/db-esports/transfer', '18.166.217.100', '34.81.70.114'],
    ['db-slots', '/wallet-callback/db-slots/balanceChange', '34.92.22.180', '18.167.201.126']
  ])('%s: নিজের IP পাস, অন্য সবাই (Panda-র IP সহ) 403', async (_id, path, ipA, ipB) => {
    const app = buildApp();
    expect((await request(app).post(path).set('X-Forwarded-For', ipA)).status).toBe(200);
    expect((await request(app).post(path).set('X-Forwarded-For', ipB)).status).toBe(200);
    expect((await request(app).post(path).set('X-Forwarded-For', '16.163.151.167')).status).toBe(403);
    expect((await request(app).post(path).set('X-Forwarded-For', '198.51.100.7')).status).toBe(403);
  });

  test('প্রোভাইডারভিত্তিক env ডিফল্ট বদলায়; Panda-র IP DB Live-এ চলে না', async () => {
    const app = buildApp({ env: { NODE_ENV: 'test', WALLET_ALLOWED_IPS_DB_LIVE: '203.0.113.0/24' } });
    expect((await request(app).post('/wallet-callback/db-live/x').set('X-Forwarded-For', '203.0.113.5')).status).toBe(200);
    expect((await request(app).post('/wallet-callback/db-live/x').set('X-Forwarded-For', '18.166.41.182')).status).toBe(403);
    expect((await request(app).post('/wallet-callback/panda-sports/x').set('X-Forwarded-For', '18.166.41.182')).status).toBe(403);
  });

  test('production Panda without explicit env allowlist denies even default IPs', async () => {
    const app = buildApp({ env: { NODE_ENV: 'production' } });
    expect((await request(app).post('/wallet-callback/panda-sports/x').set('X-Forwarded-For', '16.163.151.167')).status).toBe(403);
    const ok = buildApp({ env: { NODE_ENV: 'production', WALLET_ALLOWED_IPS_PANDA_SPORTS: '203.0.113.9' } });
    expect((await request(ok).post('/wallet-callback/panda-sports/x').set('X-Forwarded-For', '203.0.113.9')).status).toBe(200);
    expect((await request(ok).post('/wallet-callback/panda-sports/x').set('X-Forwarded-For', '16.163.151.167')).status).toBe(403);
  });
});
