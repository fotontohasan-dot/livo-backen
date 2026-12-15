// প্রোফাইল লাভ-লস (services/betStats.js): Back/Lay জয়-হার, ডেমো ও void বাদ, অ্যাকুমুলেটর যোগ, তারিখ settled_at।
const { pool } = require('../../db');
const { getBetStats } = require('../../services/betStats');
const businessTime = require('../../utils/businessTime');

let matchId; let marketId;
beforeAll(async () => {
  matchId = (await pool.query(`INSERT INTO matches (sport, team_a, team_b, title, status) VALUES ('cricket','A','B','A v B','live') RETURNING id`)).rows[0].id;
  marketId = (await pool.query(`INSERT INTO markets (match_id, type, name, odds, status) VALUES ($1,'bookmaker','MW','{}','open') RETURNING id`, [matchId])).rows[0].id;
});
afterAll(async () => { await pool.query('DELETE FROM bets WHERE match_id=$1', [matchId]).catch(() => {}); });

const user = async () => (await pool.query(`INSERT INTO users (username, password, coins) VALUES ($1,'x',0) RETURNING id`, [`ps_${Date.now()}_${Math.random().toString(36).slice(2, 7)}`])).rows[0].id;
const bet = (u, o) => pool.query(
  `INSERT INTO bets (user_id, match_id, market_id, market_type, runner, odd, stake, status, bet_type, liability, potential_payout, is_demo, settled_at)
   VALUES ($1,$2,$3,'bookmaker','0',$4,$5,$6,$7,$8,$9,$10,$11)`,
  [u, matchId, marketId, o.odd || 2, o.stake, o.status, o.type || 'back', o.liability || 0, o.payout || 0, !!o.demo,
    o.status === 'pending' ? null : (o.settledAt || new Date())]);

test('Back জয়: লাভ = ফেরত − স্টেক', async () => {
  const u = await user();
  await bet(u, { stake: 100, odd: 2.5, status: 'won', payout: 250 });
  const s = await getBetStats(u);
  expect(s).toMatchObject({ won: 1, lost: 0, total_won_amount: 250, net_profit: 150 });
});

test('Back হার: লাভ = −স্টেক', async () => {
  const u = await user();
  await bet(u, { stake: 100, status: 'lost' });
  expect((await getBetStats(u)).net_profit).toBe(-100);
});

test('Lay জয়: ঝুঁকি liability, ফেরত stake+liability → লাভ = stake', async () => {
  const u = await user();
  await bet(u, { stake: 100, odd: 3, status: 'won', type: 'lay', liability: 200, payout: 300 });
  expect((await getBetStats(u)).net_profit).toBe(100);
});

test('Lay হার: লাভ = −liability', async () => {
  const u = await user();
  await bet(u, { stake: 100, odd: 3, status: 'lost', type: 'lay', liability: 200 });
  const s = await getBetStats(u);
  expect(s.net_profit).toBe(-200);
  expect(s.total_staked).toBe(200);
});

test('ডেমো ও void বাদ', async () => {
  const u = await user();
  await bet(u, { stake: 500, status: 'lost', demo: true });
  await bet(u, { stake: 500, status: 'void' });
  await bet(u, { stake: 100, status: 'lost' });
  const s = await getBetStats(u);
  expect(s.net_profit).toBe(-100);
  expect(s.total).toBe(1);
});

test('অ্যাকুমুলেটর যোগ হয়', async () => {
  const u = await user();
  await pool.query(`INSERT INTO accumulators (user_id, stake, total_odd, potential_win, selection_count, status, settled_at)
                    VALUES ($1, 100, 4, 400, 2, 'won', NOW()), ($1, 50, 3, 150, 2, 'lost', NOW())`, [u]);
  const s = await getBetStats(u);
  expect(s).toMatchObject({ won: 1, lost: 1, total_won_amount: 400, net_profit: 400 - 150 });
});

test('তারিখ settled_at ধরে: গতকাল সেটেল আজকের ফিল্টারে নেই', async () => {
  const u = await user();
  const y = businessTime.addDays(businessTime.today(), -1);
  await bet(u, { stake: 100, status: 'lost', settledAt: new Date(businessTime.startOfDay(y).getTime() + 3600e3) });
  const t = businessTime.today();
  expect((await getBetStats(u, { dateFrom: t, dateTo: t })).lost).toBe(0);
  expect((await getBetStats(u, { dateFrom: y, dateTo: y })).lost).toBe(1);
});
