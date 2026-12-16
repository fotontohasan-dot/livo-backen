// স্পোর্টস ক্যাশব্যাক ও সাপ্তাহিক: সেটেল হওয়া বেট থেকে (settled_at, ব্যবসায়িক দিন), ডেমো ও void বাদ,
// Lay-এ ঝুঁকি = liability। হার ও সীমা কোডেরই (CASHBACK_RATE ইত্যাদি) — টেস্ট সংখ্যা বসায় না, তুলনা করে।
const { pool } = require('../../db');
const { getCashbackStatus, claimCashback, CASHBACK_RATE } = require('../../services/cashback');
const { getWeeklyStatus } = require('../../services/periodicReward');
const businessTime = require('../../utils/businessTime');

let matchId; let marketId;
const yesterdayNoon = () => new Date(businessTime.startOfDay(businessTime.addDays(businessTime.today(), -1)).getTime() + 12 * 3600e3);

beforeAll(async () => {
  matchId = (await pool.query(`INSERT INTO matches (sport, team_a, team_b, title, status) VALUES ('cricket','A','B','A v B','live') RETURNING id`)).rows[0].id;
  marketId = (await pool.query(`INSERT INTO markets (match_id, type, name, odds, status) VALUES ($1,'bookmaker','MW','{}','open') RETURNING id`, [matchId])).rows[0].id;
});

async function user() {
  return (await pool.query(`INSERT INTO users (username, password, coins) VALUES ($1,'x',0) RETURNING id`, [`cb_${Date.now()}_${Math.random().toString(36).slice(2, 7)}`])).rows[0].id;
}

async function bet(userId, o) {
  await pool.query(
    `INSERT INTO bets (user_id, match_id, market_id, market_type, runner, odd, stake, status, bet_type, liability, potential_payout, is_demo, created_at, settled_at)
     VALUES ($1,$2,$3,'bookmaker','0',$4,$5,$6,$7,$8,$9,$10,$11,$12)`,
    [userId, matchId, marketId, o.odd || 2, o.stake, o.status, o.type || 'back', o.liability || 0, o.payout || 0,
      !!o.demo, o.createdAt || o.settledAt || yesterdayNoon(), o.settledAt || yesterdayNoon()]
  );
}

const sportsStatus = async (id) => (await getCashbackStatus(id)).byCategory.sports;

test('একই দিনে জিতে নেট লাভে থাকলে ক্যাশব্যাক ০', async () => {
  const u = await user();
  await bet(u, { stake: 1000, status: 'lost' });
  await bet(u, { stake: 1000, status: 'won', payout: 2500 });
  const s = await sportsStatus(u);
  expect(s.amount).toBe(0);
  expect(s.available).toBe(false);
  expect((await claimCashback(u, 'sports')).success).toBe(false);
});

test('নেট লোকসানে ক্যাশব্যাক = লোকসান × CASHBACK_RATE; ক্লেইম একবারই', async () => {
  const u = await user();
  await bet(u, { stake: 1000, status: 'lost' });
  const s = await sportsStatus(u);
  expect(s.netLoss).toBe(1000);
  expect(s.amount).toBe(Math.floor(1000 * CASHBACK_RATE));
  expect((await claimCashback(u, 'sports')).success).toBe(true);
  expect((await claimCashback(u, 'sports')).success).toBe(false);
});

test('বেট আগে প্লেস, গতকাল সেটেল → গতকালের হিসাবে; আজ সেটেল হওয়া গতকালে নয়', async () => {
  const u = await user();
  await bet(u, { stake: 800, status: 'lost', createdAt: new Date(Date.now() - 5 * 86400e3) });
  await bet(u, { stake: 500, status: 'lost', settledAt: new Date() });
  expect((await sportsStatus(u)).netLoss).toBe(800);
});

test('void ও ডেমো গোনা হয় না; Lay-এ ঝুঁকি liability', async () => {
  const u = await user();
  await bet(u, { stake: 900, status: 'void' });
  await bet(u, { stake: 900, status: 'lost', demo: true });
  await bet(u, { stake: 100, status: 'lost', type: 'lay', liability: 400 });
  expect((await sportsStatus(u)).netLoss).toBe(400);
});

test('সাপ্তাহিক একই সূত্র: জয় বাদ যায়, void/ডেমো বাদ', async () => {
  const u = await user();
  await bet(u, { stake: 5000, status: 'lost' });
  await bet(u, { stake: 1000, status: 'won', payout: 3000 });
  await bet(u, { stake: 9000, status: 'void' });
  await bet(u, { stake: 9000, status: 'lost', demo: true });
  expect((await getWeeklyStatus(u)).netLoss).toBe(5000 + 1000 - 3000);
});

afterAll(async () => {
  await pool.query('DELETE FROM bets WHERE match_id=$1', [matchId]).catch(() => {});
});

test('সামারি: স্পোর্টস বাজি/জয় সেটেল হওয়া বেট থেকে, "মোট ক্যাশব্যাক" = আসলে পাওয়া ক্যাশব্যাক', async () => {
  const u = await user();
  await bet(u, { stake: 1000, status: 'lost' });
  expect((await claimCashback(u, 'sports')).success).toBe(true);
  const got = Math.floor(1000 * CASHBACK_RATE);
  // daily_losses-এ স্পোর্টসের পুরনো (ভুল) গণনা থাকলেও সামারিতে আসবে না
  await pool.query(`UPDATE daily_losses SET total_bet = 99999, total_win = 0 WHERE user_id = $1 AND category = 'sports'`, [u]);
  const { weekly, monthly } = await getCashbackStatus(u);
  for (const p of [weekly, monthly]) {
    expect(p.totalBet).toBe(1000);
    expect(p.totalWin).toBe(0);
    expect(p.cashbackEarned).toBe(got);
  }
});
