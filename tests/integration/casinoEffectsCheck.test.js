// অ্যাডমিন চেক: ক্যাসিনো খেলার হিসাব আসলে গোনা হচ্ছে কিনা (গত ২৪ ঘণ্টা)
const express = require('express');
const request = require('supertest');
const { pool } = require('../../db');

let u; const TAG = 'cec' + Date.now();
beforeAll(async () => {
  u = (await pool.query(`INSERT INTO users (username, password, coins) VALUES ($1,'x',0) RETURNING id`, [TAG])).rows[0].id;
  await pool.query(`INSERT INTO provider_transactions (provider, provider_tx_id, user_id, type, amount, balance_before, balance_after)
    VALUES ('db_slots',$1,$2,'debit',50,0,0)`, [TAG + 's', u]);
});
afterAll(async () => { await pool.query('DELETE FROM provider_transactions WHERE user_id = $1', [u]); });

test('ওয়ালেটে বাজি আছে কিন্তু sync-এ নেই → সতর্কবার্তা', async () => {
  const app = express();
  app.use(require('../../routes/dbGamingAdmin'));
  const r = await request(app).get('/casino-effects-check');
  expect(r.body.success).toBe(true);
  const slots = r.body.providers.find((p) => p.provider === 'db_slots');
  expect(slots.walletBets24h).toBeGreaterThanOrEqual(1);
  expect(Array.isArray(r.body.syncState)).toBe(true);
  if (!slots.synced || slots.synced.counted === 0) expect(slots.counted).toBe(false);
});
