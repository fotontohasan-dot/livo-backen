const express = require('express');
const request = require('supertest');
const { getClientIp } = require('../../services/ipRules');
describe('client IP from trust proxy, not raw XFF leftmost', () => {
  test('spoofed XFF first entry ignored when trust proxy=1', async () => {
    const app = express(); app.set('trust proxy', 1);
    app.get('/ip', (req, res) => res.json({ ip: req.ip, client: getClientIp(req) }));
    const r = await request(app).get('/ip').set('X-Forwarded-For', '1.2.3.4, 203.0.113.9');
    expect(r.body.ip).toBe('203.0.113.9');
    expect(r.body.client).toBe('203.0.113.9');
  });
});
