// সীমা পেরোলে নিরাপত্তা-লগে ওঠে। আগে rateLimitFactory এমন একটা ফাংশন ডাকত যা ছিলই না, আর try/catch ভুলটা ঢেকে রাখত।
const express = require('express');
const request = require('supertest');
const { pool } = require('../../db');

afterAll(() => pool.end());
test('সীমা পেরোলে ৪২৯, আর প্রতি মিনিটে একটাই audit সারি', async () => {
  const name = `t-${Date.now()}`;
  const { createLimiter } = require('../../middleware/rateLimitFactory');
  const app = express().use(createLimiter(name, { windowMs: 60000, max: 1, message: 'ধীরে' })).get('/x', (req, res) => res.end('ok'));
  const codes = []; for (let i = 0; i < 6; i++) codes.push((await request(app).get('/x?token=গোপন').set('accept', 'application/json')).status);
  // Redis থাকলে তার সংযোগ তৈরি হওয়ার আগের অনুরোধ অন্য খাতায় গোনা হয়, তাই ঠিক কোন অনুরোধে সীমা পড়ে তা ধরা হয় না
  expect(codes[0]).toBe(200);
  expect(codes.slice(-3)).toEqual([429, 429, 429]);
  await new Promise((r) => setTimeout(r, 300));
  const rows = (await pool.query("SELECT * FROM audit_logs WHERE action = 'RATE_LIMIT_EXCEEDED' AND details::text LIKE $1", [`%${name}%`])).rows;
  expect(rows).toHaveLength(1);
  expect(rows[0]).toMatchObject({ category: 'security', status: 'failure' });
  expect(JSON.stringify(rows[0])).not.toContain('গোপন');
});
