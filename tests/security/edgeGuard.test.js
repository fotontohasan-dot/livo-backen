// HTTPS রিডাইরেক্ট ও CDN হেডার যাচাই (middleware/edgeGuard.js)
const express = require('express');
const request = require('supertest');
const { httpsRedirect, originGuard, originVerified } = require('../../middleware/edgeGuard');

const app = express();
app.set('trust proxy', 1);
app.use(httpsRedirect, originGuard);
app.use((req, res) => res.send('ok'));

const saved = { ...process.env };
afterEach(() => { process.env = { ...saved }; });

test('প্রোডাকশনে http → https, শুধু নিজের হোস্টে', async () => {
  process.env.NODE_ENV = 'production';
  process.env.CANONICAL_HOST = 'site.example';
  const r = await request(app).get('/login?a=1').set('X-Forwarded-Proto', 'http').set('Host', 'other.example');
  expect(r.status).toBe(301);
  expect(r.headers.location).toBe('https://site.example/login?a=1');
  expect((await request(app).get('/login').set('X-Forwarded-Proto', 'https')).status).toBe(200);
  expect((await request(app).get('/health').set('X-Forwarded-Proto', 'http')).status).toBe(200);
  expect((await request(app).post('/login').set('X-Forwarded-Proto', 'http')).status).toBe(200);
});

test('নিজের হোস্ট জানা না থাকলে রিডাইরেক্ট নয়', async () => {
  process.env.NODE_ENV = 'production';
  delete process.env.CANONICAL_HOST;
  delete process.env.PUBLIC_APP_URL;
  expect((await request(app).get('/').set('X-Forwarded-Proto', 'http').set('Host', 'other.example')).status).toBe(200);
});

test('ORIGIN_VERIFY_SECRET: হেডার ছাড়া বা ভুল হলে 403, প্রোব চলে', async () => {
  delete process.env.ORIGIN_VERIFY_SECRET;
  expect((await request(app).get('/')).status).toBe(200);
  const key = 'k'.repeat(40);
  process.env.ORIGIN_VERIFY_SECRET = key;
  expect((await request(app).get('/')).status).toBe(403);
  expect((await request(app).get('/').set('x-origin-verify', 'k'.repeat(39))).status).toBe(403);
  expect((await request(app).get('/').set('x-origin-verify', key)).status).toBe(200);
  expect((await request(app).get('/health')).status).toBe(200);
  expect(originVerified({})).toBe(false);
});
