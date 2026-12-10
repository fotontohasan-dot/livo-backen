// tests/unit/ipList.test.js — কমা-বিভক্ত IP env তালিকার পার্স/ভ্যালিডেশন + প্রোভাইডার env নাম
const express = require('express');
const request = require('supertest');
const { parseIpList, isIpAllowed } = require('../../utils/ipList');
const { createWalletIpWhitelist } = require('../../middleware/walletIpWhitelist');

const DB_LIVE = '18.166.41.182,43.198.147.84,34.92.128.142,34.150.113.151';
const DB_ESPORTS = '18.166.217.100,18.167.182.10,34.80.167.252,34.81.70.114';
const DB_SLOTS = '34.92.22.180,18.167.201.126';

describe('parseIpList', () => {
  test.each([
    ['DB_LIVE', DB_LIVE, 4],
    ['DB_ESPORTS', DB_ESPORTS, 4],
    ['DB_SLOTS', DB_SLOTS, 2]
  ])('%s: সব IP বৈধ, কোনোটা invalid নয়', (_n, raw, count) => {
    const { rules, invalid } = parseIpList(raw);
    expect(rules).toHaveLength(count);
    expect(invalid).toEqual([]);
    raw.split(',').forEach((ip) => expect(isIpAllowed(ip, rules)).toBe(true));
    expect(isIpAllowed('198.51.100.7', rules)).toBe(false);
  });

  test('ফাঁকা, কোটেশন, শেষের কমা, ডুপ্লিকেট সামলায়', () => {
    const { rules, invalid } = parseIpList(' "1.1.1.1" , 2.2.2.2 ,, \'3.3.3.3\',1.1.1.1, ');
    expect(rules.map((r) => r.ip)).toEqual(['1.1.1.1', '2.2.2.2', '3.3.3.3']);
    expect(invalid).toEqual([]);
  });

  test('ভুল এন্ট্রি invalid হয়, rule হয় না', () => {
    const { rules, invalid } = parseIpList('1.1.1.1,999.1.1.1,18.166.41.18a,example.com,10.0.0.0/abc,10.0.0.0/33,10.0.0.0/0,::1/64');
    expect(rules).toHaveLength(1);
    expect(invalid).toEqual(['999.1.1.1', '18.166.41.18a', 'example.com', '10.0.0.0/abc', '10.0.0.0/33', '10.0.0.0/0', '::1/64']);
  });

  test('CIDR, IPv6 ও IPv4-mapped মিলে', () => {
    const { rules } = parseIpList('203.0.113.0/24,::1,2001:db8::1');
    expect(isIpAllowed('203.0.113.200', rules)).toBe(true);
    expect(isIpAllowed('::ffff:203.0.113.5', rules)).toBe(true);
    expect(isIpAllowed('203.0.114.1', rules)).toBe(false);
    expect(isIpAllowed('::1', rules)).toBe(true);
    expect(isIpAllowed('2001:DB8::1', rules)).toBe(true);
  });

  test('খালি/undefined → কোনো rule নেই', () => {
    expect(parseIpList(undefined)).toEqual({ rules: [], invalid: [] });
    expect(parseIpList('  ,, ')).toEqual({ rules: [], invalid: [] });
  });
});

function appWith(env) {
  const app = express();
  app.set('trust proxy', 1);
  app.use(createWalletIpWhitelist({ env: { NODE_ENV: 'test', ...env } }));
  app.all(/.*/, (req, res) => res.status(200).json({ ok: true }));
  return app;
}
const hit = (app, path, ip) => request(app).post(path).set('X-Forwarded-For', ip).then((r) => r.status);

describe('DB_*_ALLOWED_IPS env নাম', () => {
  test('DB_LIVE_ALLOWED_IPS ডিফল্ট বদলায়', async () => {
    const app = appWith({ DB_LIVE_ALLOWED_IPS: '203.0.113.5, 203.0.113.6' });
    expect(await hit(app, '/wallet-callback/db-live/x', '203.0.113.6')).toBe(200);
    expect(await hit(app, '/wallet-callback/db-live/x', '18.166.41.182')).toBe(403);
  });

  test('নতুন নাম পুরনো নামের চেয়ে অগ্রাধিকার পায়', async () => {
    const app = appWith({ DB_SLOTS_ALLOWED_IPS: '203.0.113.5', WALLET_ALLOWED_IPS_DB_SLOTS: '198.51.100.9' });
    expect(await hit(app, '/wallet-callback/db-slots/x', '203.0.113.5')).toBe(200);
    expect(await hit(app, '/wallet-callback/db-slots/x', '198.51.100.9')).toBe(403);
  });

  test('পুরনো নাম এখনো কাজ করে', async () => {
    const app = appWith({ WALLET_ALLOWED_IPS_DB_ESPORTS: '203.0.113.5' });
    expect(await hit(app, '/wallet-callback/db-esports/x', '203.0.113.5')).toBe(200);
  });

  test('একটা এন্ট্রি ভুল হলে বাকিগুলো চলে, ভুলটা কিছু খোলে না', async () => {
    const app = appWith({ DB_LIVE_ALLOWED_IPS: '18.166.41.182,10.0.0.0/abc,junk' });
    expect(await hit(app, '/wallet-callback/db-live/x', '18.166.41.182')).toBe(200);
    expect(await hit(app, '/wallet-callback/db-live/x', '198.51.100.7')).toBe(403);
  });

  test('সব এন্ট্রি ভুল হলে ডিফল্ট IP-তে ফেরে (কখনো সবাইকে অনুমতি নয়)', async () => {
    const app = appWith({ DB_LIVE_ALLOWED_IPS: '999.9.9.9,0.0.0.0/0' });
    expect(await hit(app, '/wallet-callback/db-live/x', '18.166.41.182')).toBe(200);
    expect(await hit(app, '/wallet-callback/db-live/x', '198.51.100.7')).toBe(403);
  });

  test('আপনার তিনটা তালিকা দিলে প্রতিটা নিজের পাথে মাত্র নিজের IP পায়', async () => {
    const app = appWith({ DB_LIVE_ALLOWED_IPS: DB_LIVE, DB_ESPORTS_ALLOWED_IPS: DB_ESPORTS, DB_SLOTS_ALLOWED_IPS: DB_SLOTS });
    expect(await hit(app, '/wallet-callback/db-live/x', '34.150.113.151')).toBe(200);
    expect(await hit(app, '/wallet-callback/db-live/x', '34.81.70.114')).toBe(403);
    expect(await hit(app, '/wallet-callback/db-esports/x', '34.81.70.114')).toBe(200);
    expect(await hit(app, '/wallet-callback/db-slots/x', '18.167.201.126')).toBe(200);
    expect(await hit(app, '/wallet-callback/db-slots/x', '18.166.41.182')).toBe(403);
  });
});
