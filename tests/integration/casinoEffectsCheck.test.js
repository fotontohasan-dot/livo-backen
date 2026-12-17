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

test('eSports: ইউজার না মিললে "no_user"; সব ঠিক কিন্তু বাজি শেষ না হলে "not_settled"', async () => {
  await pool.query(`INSERT INTO provider_transactions (provider, provider_tx_id, user_id, type, amount, balance_before, balance_after)
    VALUES ('db_esports',$1,$2,'debit',20,0,0)`, [TAG + 'e', u]);
  await pool.query(`INSERT INTO dbg_bet_records (provider, bet_id, user_id, bet_amount, valid_bet_amount, status, is_settled, bet_time)
    VALUES ('db-esports',$1,$2,20,20,'3',false,NOW()), ('db-esports',$3,NULL,20,20,'3',false,NOW())`, [TAG + 'r1', u, TAG + 'r2']);
  try {
    const app = express();
    app.use(require('../../routes/dbGamingAdmin'));
    const r = await request(app).get('/casino-effects-check');
    const es = r.body.providers.find((p) => p.provider === 'db_esports');
    expect(es.synced).toMatchObject({ settled: expect.any(Number), pending: expect.any(Number), noUser: expect.any(Number) });
    expect(es.synced.pending).toBeGreaterThanOrEqual(2);
    expect(es.synced.noUser).toBeGreaterThanOrEqual(1);
    if (!es.counted) expect(es.reason).toBe('no_user'); // ইউজার না মেলা আগে দেখানো হয়
    await pool.query('DELETE FROM dbg_bet_records WHERE bet_id = $1', [TAG + 'r2']);
    const r2 = await request(app).get('/casino-effects-check');
    const es2 = r2.body.providers.find((p) => p.provider === 'db_esports');
    if (es2.synced.settled === 0 && es2.synced.noUser === 0) expect(es2.reason).toBe('not_settled');
  } finally {
    await pool.query('DELETE FROM dbg_bet_records WHERE bet_id LIKE $1', [TAG + '%']);
  }
});

test('Scorpio: বাজি-প্রতি ভাগ — গোনা, এজেন্ট-ইউজার, অপেক্ষায়, বাদ পড়া (missing)', async () => {
  await pool.query(`INSERT INTO provider_transactions (provider, provider_tx_id, user_id, type, amount, balance_before, balance_after, created_at)
    VALUES ('scorpio',$1,$2,'debit',30,0,0, NOW() - INTERVAL '1 hour'), ('scorpio',$3,$2,'debit',30,0,0, NOW() - INTERVAL '1 hour')`,
  ['sc:' + TAG + 'a', u, 'sc:' + TAG + 'b']);
  await pool.query("INSERT INTO effect_log (ref, step) VALUES ($1, 'turnover')", ['pwe:bet:scorpio:sc:' + TAG + 'a']);
  try {
    const app = express();
    app.use(require('../../routes/dbGamingAdmin'));
    const r = await request(app).get('/casino-effects-check');
    const sc = r.body.providers.find((p) => p.provider === 'scorpio');
    expect(sc.synced).toMatchObject({ total: expect.any(Number), counted: expect.any(Number), agentUsers: expect.any(Number), waiting: expect.any(Number) });
    expect(sc.synced.missing).toBeGreaterThanOrEqual(1);
    expect(sc.counted).toBe(false);
    expect(sc.reason).toBe('not_counted');
  } finally {
    await pool.query("DELETE FROM effect_log WHERE ref = $1", ['pwe:bet:scorpio:sc:' + TAG + 'a']);
    await pool.query("DELETE FROM provider_transactions WHERE provider = 'scorpio' AND provider_tx_id LIKE $1", ['sc:' + TAG + '%']);
  }
});
