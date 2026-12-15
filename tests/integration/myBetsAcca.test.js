// /matches/api/my-bets: অ্যাকুমুলেটর type:'acca' সহ মার্জ, যুগ্ম কার্সারে পাতা, ট্যাব-কাউন্টে acca,
// অজানা status 'other', ?demo ফিল্টার, Lay-এর ফাঁকা potential_payout-এ সূত্র।
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');

let agent; let userId; let matchId; let marketId;
beforeAll(async () => {
  const a = await getCsrfAgent('/register');
  agent = a.agent;
  const username = uniqueUsername('mb');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: a.token });
  userId = (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0].id;
  matchId = (await pool.query(`INSERT INTO matches (sport, team_a, team_b, title, status) VALUES ('cricket','A','B','A v B','live') RETURNING id`)).rows[0].id;
  marketId = (await pool.query(`INSERT INTO markets (match_id, type, name, odds, status) VALUES ($1,'bookmaker','MW','{}','open') RETURNING id`, [matchId])).rows[0].id;
});

const t = (minAgo) => new Date(Date.now() - minAgo * 60e3);
const single = (o) => pool.query(
  `INSERT INTO bets (user_id, match_id, market_id, market_type, runner, odd, stake, status, bet_type, liability, potential_payout, is_demo, created_at)
   VALUES ($1,$2,$3,'bookmaker','0',$4,$5,$6,$7,$8,$9,$10,$11) RETURNING id`,
  [userId, matchId, marketId, o.odd || 2, o.stake || 10, o.status || 'pending', o.type || 'back', o.liability || 0, o.payout || 0, !!o.demo, o.at]).then((r) => r.rows[0].id);
const acca = async (o) => {
  const id = (await pool.query(
    `INSERT INTO accumulators (user_id, stake, total_odd, potential_win, selection_count, status, created_at)
     VALUES ($1, 20, 4, 80, 2, $2, $3) RETURNING id`, [userId, o.status || 'pending', o.at])).rows[0].id;
  await pool.query(`INSERT INTO accumulator_selections (acca_id, match_id, market_id, market_name, runner, odd) VALUES ($1,$2,$3,'MW','A',2),($1,$2,$3,'MW','B',2)`, [id, matchId, marketId]);
  return id;
};
const get = async (qs = '') => (await agent.get('/matches/api/my-bets' + qs)).body;

test('সিঙ্গেল ও অ্যাকা মিলিয়ে নতুন→পুরনো; কার্সারে বাদ/দ্বিগুণ ছাড়া সব পাতা', async () => {
  const s1 = await single({ at: t(50) });
  const a1 = await acca({ at: t(40) });
  const s2 = await single({ at: t(30), status: 'weird_status' });
  const a2 = await acca({ at: t(20), status: 'won' });
  const s3 = await single({ at: t(10), type: 'lay', stake: 100, odd: 3, liability: 200, payout: 0, status: 'won' });

  const first = await get('?limit=2');
  expect(first.bets.map((b) => [b.type, b.id])).toEqual([['single', s3], ['acca', a2]]);
  expect(first.counts).toMatchObject({ total: 5, acca: 2, other: 1, open: 2, won: 2 });

  const seen = [...first.bets];
  let next = first.nextBefore;
  while (next) {
    const page = await get(`?limit=2&before=${encodeURIComponent(next)}`);
    seen.push(...page.bets);
    next = page.nextBefore;
  }
  expect(seen.map((b) => [b.type, b.id])).toEqual([['single', s3], ['acca', a2], ['single', s2], ['acca', a1], ['single', s1]]);

  const lay = seen[0];
  expect(lay.potentialReturn).toBe(300); // stake + liability
  expect(lay.payout).toBe(300);
  const odd = seen.find((b) => b.id === s2 && b.type === 'single');
  expect(odd.statusGroup).toBe('other');
  const ac = seen.find((b) => b.type === 'acca' && b.id === a2);
  expect(ac.legs).toHaveLength(2);
  expect(ac.payout).toBe(80);
});

test('?status=other ও ?demo=1 ফিল্টার তালিকা ও কাউন্টে', async () => {
  expect((await get('?status=other')).bets.every((b) => b.statusGroup === 'other')).toBe(true);
  const d = await single({ at: t(1), demo: true });
  const demo = await get('?demo=1');
  expect(demo.bets.map((b) => b.id)).toEqual([d]);
  expect(demo.counts).toMatchObject({ total: 1, acca: 0 });
  const real = await get('?demo=0');
  expect(real.bets.some((b) => b.id === d && b.type === 'single')).toBe(false);
});

afterAll(async () => {
  await pool.query('DELETE FROM accumulators WHERE user_id=$1', [userId]).catch(() => {});
  await pool.query('DELETE FROM bets WHERE user_id=$1', [userId]).catch(() => {});
});
