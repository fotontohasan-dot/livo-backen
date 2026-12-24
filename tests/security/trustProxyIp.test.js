// ক্লায়েন্ট IP: TRUST_PROXY_HOPS=2 (Cloudflare + Render) — জাল X-Forwarded-For কখনো req.ip হয় না,
// এবং রেট-লিমিট ও allowlist সেই একই IP ব্যবহার করে। আসল app.js দিয়ে যাচাই।
process.env.TRUST_PROXY_HOPS = '2';
const express = require('express');
const request = require('supertest');
const { expressApp, app } = require('../helpers/app');
const { getClientIp } = require('../../services/ipRules');
const { resolveTrustProxyHops } = require('../../utils/trustProxy');
const { createAdminIpAllowlist } = require('../../middleware/adminIpAllowlist');
const { rateLimit } = require('express-rate-limit');
const { ipKey } = require('../../middleware/rateLimitPolicy');
const { runStartupValidation } = require('../../services/envValidator');

const CLIENT = '203.0.113.9';
const EDGE = '172.70.1.1'; // Cloudflare — Render এটাকে সবার ডানে যোগ করে
const xff = (...spoof) => [...spoof, CLIENT, EDGE].join(', ');

function probeApp() {
  const a = express();
  a.set('trust proxy', expressApp.get('trust proxy')); // আসল অ্যাপের মান
  a.use(createAdminIpAllowlist(CLIENT));
  a.get('/ip', (req, res) => res.json({ ip: req.ip, client: getClientIp(req) }));
  a.get('/admin', (req, res) => res.send('ok'));
  a.get('/limited', rateLimit({ windowMs: 60000, max: 2, keyGenerator: ipKey }), (req, res) => res.send('ok'));
  return a;
}

describe('TRUST_PROXY_HOPS=2', () => {
  test('আসল অ্যাপে hop = 2', () => expect(expressApp.get('trust proxy')).toBe(2));

  test.each([[[]], [['1.2.3.4']], [['1.2.3.4', '5.6.7.8', '127.0.0.1']], [['garbage']]])('জাল এন্ট্রি %j উপেক্ষিত', async (spoof) => {
    const r = await request(probeApp()).get('/ip').set('X-Forwarded-For', xff(...spoof))
      .set('CF-Connecting-IP', '9.9.9.9').set('X-Real-IP', '9.9.9.9');
    expect(r.body).toEqual({ ip: CLIENT, client: CLIENT });
  });

  test('রেট-লিমিট: প্রতিবার আলাদা জাল IP দিলেও একই বাকেট', async () => {
    const a = probeApp();
    const codes = [];
    for (let i = 0; i < 3; i++) codes.push((await request(a).get('/limited').set('X-Forwarded-For', xff(`1.1.1.${i}`))).status);
    expect(codes).toEqual([200, 200, 429]);
  });

  test('allowlist: জাল হেডারে ঢোকা যায় না, আসল IP-তে যায়', async () => {
    const a = probeApp();
    expect((await request(a).get('/admin').set('X-Forwarded-For', xff('8.8.8.8'))).status).toBe(200);
    expect((await request(a).get('/admin').set('X-Forwarded-For', `${CLIENT}, 198.51.100.7, ${EDGE}`)).status).toBe(404);
  });

  test('আসল অ্যাপ: রেজিস্ট্রেশনে login_logs-এ আসল IP লেখা হয়', async () => {
    const { pool } = require('../../db');
    const { extractCsrfToken, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
    const agent = request.agent(app);
    const ip = `198.51.100.${1 + Math.floor(Math.random() * 250)}`;
    const h = { 'X-Forwarded-For': `6.6.6.6, ${ip}, ${EDGE}`, 'User-Agent': REALISTIC_UA };
    const page = await agent.get('/register').set(h);
    const username = uniqueUsername('ip');
    await agent.post('/register').set(h).type('form').send({ username, phone: uniquePhone(), password: 'SecurePass123',
      confirmPassword: 'SecurePass123', _csrf: extractCsrfToken(page.text) });
    const r = await pool.query('SELECT last_ip FROM users WHERE username = $1', [username]);
    expect(r.rows[0].last_ip).toBe(ip);
  });
});

describe('ভুল বা না-থাকা মান বুট আটকায় না', () => {
  test.each([[undefined, 1], ['', 1], ['   ', 1], ['abc', 1], ['-1', 1], ['6', 1], ['1.5', 1], ['true', 1], ['0', 0], ['2', 2], [' 2 ', 2]])(
    '%j → %i', (raw, want) => expect(resolveTrustProxyHops(raw, () => {})).toBe(want));

  test('স্টার্টআপ-যাচাই TRUST_PROXY_HOPS-এর জন্য কখনো বন্ধ হয় না', () => {
    const saved = { ...process.env };
    const exit = jest.spyOn(process, 'exit').mockImplementation(() => { throw new Error('exit'); });
    try {
      Object.assign(process.env, { NODE_ENV: 'production', SESSION_SECRET: 'q7'.repeat(40), PUBLIC_APP_URL: 'https://example.com',
        DATABASE_URL: 'postgres://u:p@h/db', KYC_ENCRYPTION_KEY: 'k1'.repeat(32),
        SETTINGS_ENCRYPTION_KEY: 's2'.repeat(32), BACKUP_ENCRYPTION_KEY: 'b3'.repeat(32) });
      for (const v of [undefined, '', 'abc', '99']) {
        if (v === undefined) delete process.env.TRUST_PROXY_HOPS; else process.env.TRUST_PROXY_HOPS = v;
        expect(() => runStartupValidation()).not.toThrow();
      }
      // একই পথে ছোট SESSION_SECRET সত্যিই আটকায় (টেস্টটা ফাঁকা নয়)
      process.env.SESSION_SECRET = 'short';
      expect(() => runStartupValidation()).toThrow('exit');
    } finally {
      exit.mockRestore();
      for (const k of Object.keys(process.env)) if (!(k in saved)) delete process.env[k];
      Object.assign(process.env, saved);
    }
  });
});
