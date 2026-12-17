// DB eSports বাজির ইতিহাস: কলব্যাকে বাজির আইডি থাকে না (শুধু merOrderId), তাই provider_transactions-এ
// বাজি আর জয় আলাদা সারি হতো। এখন ইতিহাস আসে dbg_bet_records থেকে — এক বাজি = এক সারি।
// আর sync-এ রেকর্ড আগে এসে পরে অ্যাকাউন্ট মিললে user_id বসে যায় (নইলে হিসাবে কখনো গোনা হতো না)।
const { pool } = require('../../db');
const { getBetHistory } = require('../../services/betHistory');
const sync = require('../../workers/dbGamingSync');

const TAG = 'bhe' + Date.now().toString(36);
let u; let other;

const rec = (user, id, bet, payout, status, settled, isVoid) => pool.query(
  `INSERT INTO dbg_bet_records (provider, bet_id, user_id, login_name, game_id, bet_amount, valid_bet_amount, payout_amount, net_amount,
                                status, is_settled, is_void, bet_time)
   VALUES ('db-esports', $1, $2, 'x', '1', $3::numeric, $3::numeric, $4::numeric, $4::numeric - $3::numeric, $5, $6, $7, NOW())`,
  [`${TAG}${id}`, user, bet, payout, status, settled, isVoid]);

beforeAll(async () => {
  u = (await pool.query(`INSERT INTO users (username, password, coins) VALUES ($1,'x',0) RETURNING id`, [`${TAG}_u`])).rows[0].id;
  other = (await pool.query(`INSERT INTO users (username, password, coins) VALUES ($1,'x',0) RETURNING id`, [`${TAG}_o`])).rows[0].id;
  // কলব্যাকের টাকা-নড়া (merOrderId আলাদা): বাজি কাটা, জয় যোগ, রোলব্যাক কাটা — এগুলো ইতিহাসে আসবে না
  const pt = (tx, type, amount) => pool.query(
    `INSERT INTO provider_transactions (provider, provider_tx_id, round_id, user_id, game_id, type, amount, balance_before, balance_after, status)
     VALUES ('db_esports', $1, NULL, $2, NULL, $3, $4, 0, 0, 'completed')`, [`${TAG}${tx}`, u, type, amount]);
  await pt('m1', 'debit', 200); await pt('m2', 'credit', 380); await pt('m3', 'debit', 50);
  // বাজির রেকর্ড (প্রোভাইডার থেকে টানা)
  await rec(u, 'b1', 200, 380, '5', true, false);   // জয়
  await rec(u, 'b2', 100, 0, '6', true, false);     // হার
  await rec(u, 'b3', 50, 0, '3', false, false);     // চলছে
  await rec(u, 'b4', 70, 70, '7', true, true);      // বাতিল
  await rec(u, 'b5', 30, 30, '10', true, false);    // ড্র — বাজি ফেরত
  await rec(other, 'b6', 999, 0, '6', true, false); // অন্য ইউজার
});
afterAll(async () => {
  await pool.query('DELETE FROM provider_transactions WHERE user_id = ANY($1)', [[u, other]]);
  await pool.query("DELETE FROM dbg_bet_records WHERE bet_id LIKE $1", [`${TAG}%`]);
  await pool.query('DELETE FROM dbg_accounts WHERE login_name = $1', [`${TAG}acc`.slice(0, 50)]);
  await pool.query('DELETE FROM users WHERE id = ANY($1)', [[u, other]]);
});

test('eSports: এক বাজি = এক সারি, কলব্যাকের আলাদা টাকা-নড়ার সারি নেই', async () => {
  const h = await getBetHistory(u, { quick: 'today', tab: 'sports' });
  expect(h.items).toHaveLength(5);
  const byStake = Object.fromEntries(h.items.map((i) => [i.stake, i]));
  expect(byStake[200]).toMatchObject({ status: 'won', win: 380 });
  expect(byStake[100]).toMatchObject({ status: 'lost', win: 0 });
  expect(byStake[50]).toMatchObject({ status: 'pending', win: 0 });
  expect(byStake[70]).toMatchObject({ status: 'void' });
  expect(byStake[30]).toMatchObject({ status: 'void' });
  expect(h.items.some((i) => i.stake === 0)).toBe(false); // আগের "৳০ বাজি, জয়" সারি নেই
});

test('eSports লাভ-লস: শুধু জয়/হার গোনা, বাতিল/ড্র/চলমান বাদ', async () => {
  const h = await getBetHistory(u, { quick: 'today' });
  // বেট 200+100+50+70+30 = 450; বৈধ 300; জয় 380; লাভ-লস +80
  expect(h.byTab.sports).toMatchObject({ n: 5, stake: 450, valid: 300, win: 380, pnl: 80 });
});

test('sync: রেকর্ড আগে এলে পরে অ্যাকাউন্ট মিললে user_id বসে যায়', async () => {
  const login = `${TAG}acc`.slice(0, 50);
  const row = (status, settled) => ({
    betId: `${TAG}s1`, loginName: login, gameId: '1', betAmount: 10, validBetAmount: 10, payoutAmount: 0, netAmount: -10,
    status, isSettled: settled, isVoid: false, betTime: new Date(), settleTime: null, raw: {}
  });
  await sync.upsertRecords('db-esports', [row('3', false)]);
  let r = (await pool.query('SELECT user_id FROM dbg_bet_records WHERE provider = $1 AND bet_id = $2', ['db-esports', `${TAG}s1`])).rows[0];
  expect(r.user_id).toBeNull();
  await pool.query(`INSERT INTO dbg_accounts (provider, user_id, login_name, login_password_enc) VALUES ('db-esports', $1, $2, 'x')`, [u, login]);
  await sync.upsertRecords('db-esports', [row('6', true)]);
  r = (await pool.query('SELECT user_id, is_settled FROM dbg_bet_records WHERE provider = $1 AND bet_id = $2', ['db-esports', `${TAG}s1`])).rows[0];
  expect(r).toMatchObject({ user_id: u, is_settled: true });
});
