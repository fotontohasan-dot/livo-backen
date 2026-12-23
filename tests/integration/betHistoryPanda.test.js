// Panda Sports: ম্যাচ শেষ হওয়ার আগে বাজি "হার" নয়, pending; ব্যর্থ (reversed) লেনদেন গোনা হয় না।
const { pool } = require('../../db');
const { getBetHistory } = require('../../services/betHistory');

const TAG = 'bhp' + Date.now().toString(36);
let u;
const pt = (tx, type, amount, { status = 'completed', order = null, days = 0 } = {}) => pool.query(
  `INSERT INTO provider_transactions (provider, provider_tx_id, round_id, user_id, type, amount, balance_before, balance_after, status, raw_payload, created_at)
   VALUES ('panda_sports', $1, $2, $3, $4, $5, 0, 0, $6, $7, NOW() - $8 * INTERVAL '1 day')`,
  [`pt:${TAG}${tx}${type}`, `${TAG}${tx}`, u, type, amount, status, JSON.stringify({ orderStr: order && JSON.stringify([{ orderNo: `${TAG}${order}` }]) }), days]);

beforeAll(async () => {
  u = (await pool.query(`INSERT INTO users (username, password, coins) VALUES ($1,'x',0) RETURNING id`, [`${TAG}_u`])).rows[0].id;
  await pt('open', 'debit', 150, { order: 'o1' });                                    // চলছে
  await pt('won', 'debit', 100); await pt('won', 'credit', 250);                      // জয়
  await pt('lost0', 'debit', 60); await pt('lost0', 'credit', 0);                     // হার (০ জমা)
  await pt('lostr', 'debit', 70, { order: 'o2' });                                    // হার (settled রেকর্ড)
  await pt('failed', 'debit', 80, { status: 'reversed' });                            // ব্যর্থ, টাকা ফেরত
  await pt('old', 'debit', 90, { days: 10 });                                         // পুরোনো, ফল আসেনি
  await pool.query(
    `INSERT INTO dbg_bet_records (provider, bet_id, user_id, login_name, bet_amount, valid_bet_amount, payout_amount, net_amount, status, is_settled, is_void, bet_time)
     VALUES ('panda-sports', $1, $2, 'x', 70, 70, 0, -70, '1', true, false, NOW())`, [`${TAG}o2`, u]);
});
afterAll(async () => {
  await pool.query('DELETE FROM provider_transactions WHERE user_id = $1', [u]);
  await pool.query('DELETE FROM dbg_bet_records WHERE user_id = $1', [u]);
  await pool.query('DELETE FROM users WHERE id = $1', [u]);
});

test('Panda বাজির অবস্থা ঠিক', async () => {
  const h = await getBetHistory(u, { quick: '30days', tab: 'sports' });
  const by = Object.fromEntries(h.items.map((i) => [i.stake, i.status]));
  expect(by).toEqual({ 150: 'pending', 100: 'won', 60: 'lost', 70: 'lost', 0: 'void', 90: 'lost' });
  // বৈধ 100+60+70+90 = 320, জয় 250
  expect(h.summary).toMatchObject({ stake: 470, valid: 320, win: 250, pnl: -70 });
});
