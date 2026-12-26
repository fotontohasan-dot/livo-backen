// Rust সার্ভারকে ব্লক তালিকা দেওয়া (middleware/gatewayBans.js): শুধু সঠিক টোকেনে, নইলে রুটটাই নেই
const express = require('express');
const request = require('supertest');
const { gatewayBans } = require('../../middleware/gatewayBans');
const shield = require('../../services/securityShield');

const appWith = (token) => express().use(gatewayBans(token)).use((req, res) => res.status(404).end());
const saved = process.env.FIREWALL_BAN_ENABLED;
beforeEach(() => {
  process.env.FIREWALL_BAN_ENABLED = 'true';
  shield._reset();
  shield._state.bans.set('203.0.113.5', { until: Date.now() + 60000, reason: 't', offenses: 1 });
  shield._state.bans.set('203.0.113.6', { until: Date.now() - 1000, reason: 't', offenses: 1 });
});
afterAll(() => { shield._reset(); if (saved === undefined) delete process.env.FIREWALL_BAN_ENABLED; else process.env.FIREWALL_BAN_ENABLED = saved; });

test('সঠিক টোকেনে শুধু চালু ব্লকগুলো', async () => {
  const r = await request(appWith('secret')).get('/__livo/bans').set('x-livo-gateway', 'secret');
  expect([r.status, r.text]).toEqual([200, '203.0.113.5']);
});
test('টোকেন ভুল, নেই, বা Rust সামনে না থাকলে 404', async () => {
  expect((await request(appWith('secret')).get('/__livo/bans').set('x-livo-gateway', 'wrong')).status).toBe(404);
  expect((await request(appWith('secret')).get('/__livo/bans')).status).toBe(404);
  expect((await request(appWith('')).get('/__livo/bans').set('x-livo-gateway', '')).status).toBe(404);
});
test('COMMIT-এর পরের কাজের পথ: টোকেন ছাড়া নেই, ভুল নম্বর বা অচেনা কাজে 400', async () => {
  const get = (token, qs) => request(appWith('secret')).get(`/__livo/after${qs}`).set('x-livo-gateway', token);
  expect((await get('wrong', '?kind=notice&user=1&id=1')).status).toBe(404);
  expect((await get('secret', '?kind=notice&user=1')).status).toBe(400);
  expect((await get('secret', '?kind=notice&user=1;drop&id=2')).status).toBe(400);
  expect((await get('secret', '?kind=x&user=1&id=2')).status).toBe(400);
});
test('ব্লক বন্ধ থাকলে তালিকা খালি', async () => {
  process.env.FIREWALL_BAN_ENABLED = 'false';
  expect((await request(appWith('secret')).get('/__livo/bans').set('x-livo-gateway', 'secret')).text).toBe('');
});
