// প্রোভাইডার ওয়ালেট: বডির user_id একা কখনো টাকা নড়াতে পারে না — সেশন টোকেন বা একই প্রোভাইডারের আগের bet লাগে।
const crypto = require('crypto');
const P = 'bindtest';
process.env.PROVIDER_BINDTEST_SECRET = crypto.randomBytes(24).toString('hex');
const { pool } = require('../../db');
const { freshRequest, uniqueUsername, uniquePhone } = require('../helpers/app');
const { sign } = require('../../services/wallet/signature');

let n = 0;
const tx = () => `bt-${Date.now()}-${n++}`;
async function call(op, body, { provider = P } = {}) {
  const raw = JSON.stringify(body); const ts = String(Date.now());
  return freshRequest().post(`/provider/${provider}/${op}`).set('Content-Type', 'application/json')
    .set('x-timestamp', ts).set('x-signature', sign(ts + raw, process.env.PROVIDER_BINDTEST_SECRET)).send(raw);
}
const makeUser = async () => (await pool.query(`INSERT INTO users (username, phone, password, coins) VALUES ($1,$2,'x',1000) RETURNING id`, [uniqueUsername('bt'), uniquePhone()])).rows[0].id;
async function session(userId, { provider = P, ttl = '1 hour' } = {}) {
  const t = crypto.randomBytes(16).toString('hex');
  await pool.query(`INSERT INTO game_sessions (session_token, user_id, provider, game_id, expires_at) VALUES ($1,$2,$3,'g1',NOW() + $4::interval)`, [t, userId, provider, ttl]);
  return t;
}
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id=$1', [id])).rows[0].coins);

test('শুধু user_id দিয়ে কোনো কাজই হয় না, স্বাক্ষর বৈধ হলেও', async () => {
  const u = await makeUser();
  for (const op of ['balance', 'bet', 'win', 'rollback', 'account/activate']) {
    const r = await call(op, { user_id: u, tx_id: tx(), round_id: tx(), amount: 100 });
    expect([op, r.status, r.body.error]).toEqual([op, 401, 'SESSION_INVALID']);
  }
  expect(await coins(u)).toBe(1000);
  expect((await pool.query('SELECT 1 FROM provider_transactions WHERE user_id=$1', [u])).rowCount).toBe(0);
});

test('টোকেন দিয়ে bet → win → balance চলে; ভিন্ন user_id দিলে প্রত্যাখ্যাত', async () => {
  const u = await makeUser(); const other = await makeUser(); const token = await session(u); const round = tx();
  expect((await call('balance', { token })).body.balance).toBe(1000);
  expect((await call('bet', { token, tx_id: tx(), round_id: round, amount: 100 })).body).toMatchObject({ success: true, balance: 900 });
  expect((await call('win', { token, tx_id: tx(), round_id: round, amount: 250 })).body.balance).toBe(1150);
  expect((await call('win', { token, user_id: other, tx_id: tx(), round_id: round, amount: 250 })).status).toBe(401);
  expect([await coins(u), await coins(other)]).toEqual([1150, 1000]);
});

test('অন্য প্রোভাইডারের টোকেন চলে না; মেয়াদোত্তীর্ণ টোকেনে bet নয়, কিন্তু পাওনা win জমা হয়', async () => {
  const u = await makeUser();
  expect((await call('bet', { token: await session(u, { provider: 'someone-else' }), tx_id: tx(), amount: 10 })).status).toBe(401);
  const old = await session(u, { ttl: '-1 hour' });
  expect((await call('bet', { token: old, tx_id: tx(), amount: 10 })).status).toBe(401);
  expect((await call('win', { token: old, tx_id: tx(), round_id: 'r', amount: 40 })).body.balance).toBe(1040);
});

test('টোকেন ছাড়া win/rollback শুধু একই প্রোভাইডারের আগের bet-এর ইউজারকেই দেয়', async () => {
  const u = await makeUser(); const thief = await makeUser(); const token = await session(u);
  const bet = tx(); const round = tx();
  await call('bet', { token, tx_id: bet, round_id: round, amount: 100 });
  expect((await call('win', { user_id: thief, tx_id: tx(), round_id: round, amount: 500 })).status).toBe(401);
  expect((await call('win', { user_id: u, tx_id: tx(), round_id: round, amount: 50 })).body.balance).toBe(950);
  expect((await call('rollback', { tx_id: tx(), reference_tx_id: bet })).body.balance).toBe(1050);
  expect(await coins(thief)).toBe(1000);
});

test('একই round-এ দুই ইউজার থাকলে টোকেন ছাড়া অনুমান করা হয় না', async () => {
  const [a, b] = [await makeUser(), await makeUser()]; const round = tx();
  for (const id of [a, b]) await call('bet', { token: await session(id), tx_id: tx(), round_id: round, amount: 10 });
  expect((await call('win', { tx_id: tx(), round_id: round, amount: 500 })).status).toBe(401);
});

test('rollback: একই bet-এর ২০টা আলাদা rollback-এ একবারই ফেরত; অন্যের bet বা win ফেরত হয় না', async () => {
  const u = await makeUser(); const other = await makeUser(); const token = await session(u); const bet = tx(); const win = tx();
  await call('bet', { token, tx_id: bet, round_id: tx(), amount: 100 });
  await call('win', { token, tx_id: win, round_id: tx(), amount: 70 });
  const theirs = await session(other);
  expect((await call('rollback', { token: theirs, tx_id: tx(), reference_tx_id: bet })).status).toBe(404);
  expect((await call('rollback', { token, tx_id: tx(), reference_tx_id: win })).status).toBe(404);
  await Promise.all(Array.from({ length: 20 }, () => call('rollback', { token, tx_id: tx(), reference_tx_id: bet })));
  expect([await coins(u), await coins(other)]).toEqual([1070, 1000]);
  expect((await pool.query(`SELECT 1 FROM coin_transactions WHERE user_id=$1 AND type='casino_rollback'`, [u])).rowCount).toBe(1);
});
