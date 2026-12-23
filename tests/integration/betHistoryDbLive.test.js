// DB Live transfer wallet: বাজির কলব্যাক নেই, তাই ইতিহাস আসে live_bet_records থেকে।
// single wallet-এর বাজি provider_transactions-এও থাকে — সেটা যেন দুবার না আসে।
const { pool } = require('../../db');
const { getBetHistory } = require('../../services/betHistory');

const TAG = 'bhl' + Date.now().toString(36);
let u; let other;

const rec = (user, id, bet, net, { settled = true, isVoid = false, name = '经典百家乐', kind = 'baccarat' } = {}) => pool.query(
  `INSERT INTO live_bet_records (bet_id, user_id, login_name, game_type_name, game_kind, bet_amount, valid_bet_amount, net_amount,
                                 is_settled, is_void, bet_time, raw)
   VALUES ($1, $2, 'x', $3, $4, $5::numeric, $5::numeric, $6, $7, $8, NOW(), '{}')`,
  [`${TAG}${id}`, user, name, kind, bet, net, settled, isVoid]);

beforeAll(async () => {
  const mk = async (n) => (await pool.query(`INSERT INTO users (username, password, coins) VALUES ($1,'x',0) RETURNING id`, [`${TAG}_${n}`])).rows[0].id;
  u = await mk('u'); other = await mk('o');
  await rec(u, 'b1', 20, 20);                                          // জয়
  await rec(u, 'b2', 21, -21, { name: 'Roulette', kind: 'roulette' }); // হার
  await rec(u, 'b3', 22, 0, { settled: false });                       // চলছে
  await rec(u, 'b4', 23, 0, { isVoid: true, settled: false });         // বাতিল
  await rec(u, 'b5', 24, 0);                                           // টাই — বাজি ফেরত
  await rec(other, 'b6', 999, -999);                                   // অন্য ইউজার
  // single wallet: একই বাজি দুই টেবিলে
  await rec(u, 's1', 50, -50);
  await pool.query(
    `INSERT INTO provider_transactions (provider, provider_tx_id, round_id, user_id, game_id, type, amount, balance_before, balance_after, status)
     VALUES ('db_live', $1, $2, $3, '2001', 'bet', 50, 0, 0, 'completed')`, [`bet:${TAG}s1`, `${TAG}r1`, u]);
});
afterAll(async () => {
  await pool.query('DELETE FROM provider_transactions WHERE user_id = $1', [u]);
  await pool.query('DELETE FROM live_bet_records WHERE user_id = ANY($1)', [[u, other]]);
  await pool.query('DELETE FROM users WHERE id = ANY($1)', [[u, other]]);
});

test('DB Live: এক বাজি = এক সারি, single wallet-এর বাজি দুবার নয়', async () => {
  const h = await getBetHistory(u, { quick: 'today', tab: 'live' });
  expect(h.items).toHaveLength(6);
  const by = Object.fromEntries(h.items.map((i) => [i.stake, i]));
  expect(by[20]).toMatchObject({ status: 'won', win: 40, title: 'Baccarat' });
  expect(by[21]).toMatchObject({ status: 'lost', win: 0, title: 'Roulette' });
  expect(by[22]).toMatchObject({ status: 'pending', win: 0 });
  expect(by[23]).toMatchObject({ status: 'void', win: 0 });
  expect(by[24]).toMatchObject({ status: 'void' });
  expect(by[50]).toMatchObject({ status: 'lost' });
});

test('DB Live লাভ-লস: শুধু জয়/হার গোনা', async () => {
  const h = await getBetHistory(u, { quick: 'today' });
  // বেট 20+21+22+23+24+50 = 160; বৈধ 20+21+50 = 91; জয় 40; লাভ-লস −51
  expect(h.byTab.live).toMatchObject({ n: 6, stake: 160, valid: 91, win: 40, pnl: -51 });
});
