// bets.settled_at: settleBet (won/lost) ও voidBet-এ NOW(); pending-এ NULL।
const { pool } = require('../../db');
const { settleBet, voidBet } = require('../../services/settlement');

let matchId; let marketId; let userId;

beforeAll(async () => {
  userId = (await pool.query(
    `INSERT INTO users (username, password, coins) VALUES ($1, 'x', 1000) RETURNING id`, [`sa_${Date.now()}`]
  )).rows[0].id;
  matchId = (await pool.query(
    `INSERT INTO matches (sport, team_a, team_b, title, status) VALUES ('cricket','A','B','A v B','live') RETURNING id`
  )).rows[0].id;
  marketId = (await pool.query(
    `INSERT INTO markets (match_id, type, name, odds, status) VALUES ($1,'bookmaker','MW',$2,'open') RETURNING id`,
    [matchId, { 0: 2.0, 1: 3.0 }]
  )).rows[0].id;
});

async function bet() {
  return (await pool.query(
    `INSERT INTO bets (user_id, match_id, market_id, market_type, runner, odd, stake, status, bet_type, potential_payout)
     VALUES ($1,$2,$3,'bookmaker','0',2.0,50,'pending','back',100) RETURNING *`,
    [userId, matchId, marketId]
  )).rows[0];
}

async function inTx(fn) {
  const c = await pool.connect();
  try { await c.query('BEGIN'); await fn(c); await c.query('COMMIT'); } finally { c.release(); }
}

const settledAt = async (id) => (await pool.query('SELECT status, settled_at FROM bets WHERE id=$1', [id])).rows[0];

test('pending বেটে settled_at NULL', async () => {
  const b = await bet();
  expect((await settledAt(b.id)).settled_at).toBeNull();
});

test.each([[true, 'won'], [false, 'lost']])('settleBet(won=%s) → %s, settled_at বসে', async (won, status) => {
  const b = await bet();
  const before = Date.now() - 5000;
  await inTx((c) => settleBet(c, b, won));
  const r = await settledAt(b.id);
  expect(r.status).toBe(status);
  expect(new Date(r.settled_at).getTime()).toBeGreaterThan(before);
});

test('voidBet → void, settled_at বসে', async () => {
  const b = await bet();
  await inTx((c) => voidBet(c, b, 'test'));
  const r = await settledAt(b.id);
  expect(r.status).toBe('void');
  expect(r.settled_at).not.toBeNull();
});
