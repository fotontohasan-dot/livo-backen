// অ্যাডমিন প্যানেলের লাভ-লস (services/betStats.getHouseSportsPL): Lay-এ ঝুঁকি liability, ডেমো ও void বাদ,
// অ্যাকুমুলেটর যোগ, তারিখ settled_at-এর ব্যবসায়িক দিন। আলাদা পুরনো তারিখে, যাতে অন্য টেস্টের ডেটা না মেশে।
const { pool } = require('../../db');
const { getHouseSportsPL } = require('../../services/betStats');

const DAY = '2001-03-05';
const at = (d, h = 12) => new Date(`${d}T${String(h).padStart(2, '0')}:00:00+06:00`);
let matchId; let marketId; let u;

beforeAll(async () => {
  matchId = (await pool.query(`INSERT INTO matches (sport, team_a, team_b, title, status) VALUES ('cricket','A','B','A v B','live') RETURNING id`)).rows[0].id;
  marketId = (await pool.query(`INSERT INTO markets (match_id, type, name, odds, status) VALUES ($1,'bookmaker','MW','{}','open') RETURNING id`, [matchId])).rows[0].id;
  u = (await pool.query(`INSERT INTO users (username, password, coins) VALUES ($1,'x',0) RETURNING id`, [`hpl_${Date.now()}`])).rows[0].id;
});
afterAll(async () => {
  await pool.query('DELETE FROM bets WHERE match_id = $1', [matchId]);
  await pool.query('DELETE FROM accumulators WHERE user_id = $1', [u]).catch(() => {});
});

const bet = (o) => pool.query(
  `INSERT INTO bets (user_id, match_id, market_id, market_type, runner, odd, stake, status, bet_type, liability, potential_payout, is_demo, created_at, settled_at)
   VALUES ($1,$2,$3,'bookmaker','0',$4,$5,$6,$7,$8,$9,$10,$11,$12)`,
  [u, matchId, marketId, o.odd || 2, o.stake, o.status, o.type || 'back', o.liability || 0, o.payout || 0, !!o.demo,
    o.createdAt || o.settledAt, o.settledAt]);

test('Back/Lay, ডেমো, void, অ্যাকুমুলেটর ও সেটেলের তারিখ', async () => {
  const base = await getHouseSportsPL(DAY, DAY);
  await bet({ stake: 100, status: 'lost', settledAt: at(DAY) });                                   // হাউস +100
  await bet({ stake: 100, odd: 2.5, status: 'won', payout: 250, settledAt: at(DAY) });             // হাউস −150
  await bet({ stake: 100, odd: 3, type: 'lay', liability: 200, status: 'lost', settledAt: at(DAY) }); // Lay হার: হাউস +200 (liability)
  await bet({ stake: 100, odd: 3, type: 'lay', liability: 200, status: 'won', payout: 300, settledAt: at(DAY) }); // Lay জয়: হাউস −100
  await bet({ stake: 999, status: 'lost', demo: true, settledAt: at(DAY) });                       // ডেমো — বাদ
  await bet({ stake: 999, status: 'void', settledAt: at(DAY) });                                   // void — বাদ
  await bet({ stake: 500, status: 'lost', createdAt: at('2001-03-04'), settledAt: at(DAY) });      // আগের দিন ধরা, আজ সেটেল — আজ
  await bet({ stake: 700, status: 'lost', createdAt: at(DAY), settledAt: at('2001-03-06') });      // আজ ধরা, কাল সেটেল — আজ নয়
  await pool.query(
    `INSERT INTO accumulators (user_id, stake, total_odd, potential_win, status, created_at, settled_at)
     VALUES ($1, 50, 4, 200, 'won', $2, $2)`, [u, '2001-03-05 12:00:00']
  );                                                                                                // অ্যাকুমুলেটর জয়: হাউস −150

  const r = await getHouseSportsPL(DAY, DAY);
  const staked = 100 + 100 + 200 + 200 + 500 + 50;
  const paid = 250 + 300 + 200;
  expect(r.staked - base.staked).toBe(staked);
  expect(r.paidout - base.paidout).toBe(paid);
  expect(r.profit - base.profit).toBe(staked - paid);
});

test('ক্যাসিনো: বাতিল বাদ, জয় বাদ দিয়ে হাউসের লাভ; মোট = স্পোর্টস + ক্যাসিনো', async () => {
  const { getHouseCasinoPL, getHouseTotalPL, getHouseSportsPL } = require('../../services/betStats');
  const base = await getHouseCasinoPL(DAY, DAY);
  const pt = (tx, type, amount, status = 'completed') => pool.query(
    `INSERT INTO provider_transactions (provider, provider_tx_id, round_id, user_id, game_id, type, amount, balance_before, balance_after, status, created_at)
     VALUES ('scorpio',$1,'r',$2,'1:x',$3,$4,0,0,$5,$6)`, [`hpl${Date.now()}${tx}`, u, type, amount, status, at(DAY)]);
  await pt('a', 'debit', 300); await pt('b', 'credit', 120); await pt('c', 'debit', 999, 'cancelled');
  const c = await getHouseCasinoPL(DAY, DAY);
  expect(c.staked - base.staked).toBe(300);
  expect(c.paidout - base.paidout).toBe(120);
  const t = await getHouseTotalPL(DAY, DAY);
  const s = await getHouseSportsPL(DAY, DAY);
  expect(t.profit).toBe(s.profit + c.profit);
  await pool.query(`DELETE FROM provider_transactions WHERE user_id = $1`, [u]);
});
