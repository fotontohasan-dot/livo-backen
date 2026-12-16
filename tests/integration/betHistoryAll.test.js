// বাজির ইতিহাস ও লাভ-লস: স্পোর্টস + ক্যাসিনো এক জায়গায়, ধরন অনুযায়ী ট্যাব, প্রোভাইডারের নাম নেই।
const { pool } = require('../../db');
const { getBetHistory } = require('../../services/betHistory');

const TAG = 'bh' + Date.now().toString(36);
let u; let matchId; let marketId;
const ids = { games: [] };

beforeAll(async () => {
  u = (await pool.query(`INSERT INTO users (username, password, coins) VALUES ($1,'x',0) RETURNING id`, [`${TAG}_u`])).rows[0].id;
  matchId = (await pool.query(`INSERT INTO matches (sport, team_a, team_b, title, status) VALUES ('cricket','Tigers','Lions','T v L','live') RETURNING id`)).rows[0].id;
  marketId = (await pool.query(`INSERT INTO markets (match_id, type, name, odds, status) VALUES ($1,'bookmaker','MW','{}','open') RETURNING id`, [matchId])).rows[0].id;
  for (const [code, cat, name] of [[`1:${TAG}slot`, 'slots', 'Gates Test'], [`1:${TAG}live`, 'live', 'Live Baccarat Test']]) {
    ids.games.push((await pool.query(
      `INSERT INTO games (slug, name, category, provider, provider_game_id, is_active) VALUES ($1,$2,$3,'scorpio',$4,true) RETURNING id`,
      [`${TAG}-${cat}`, name, cat, code])).rows[0].id);
  }
  const pt = (provider, tx, round, game, type, amount, status = 'completed') => pool.query(
    `INSERT INTO provider_transactions (provider, provider_tx_id, round_id, user_id, game_id, type, amount, balance_before, balance_after, status)
     VALUES ($1,$2,$3,$4,$5,$6,$7,0,0,$8)`, [provider, `${TAG}${tx}`, round ? `${TAG}${round}` : null, u, game, type, amount, status]);
  // স্লট রাউন্ড: বাজি 100, জয় 250 → জয়, লাভ 150
  await pt('scorpio', 'a1', 'r1', `1:${TAG}slot`, 'debit', 100); await pt('scorpio', 'a2', 'r1', `1:${TAG}slot`, 'credit', 250);
  // লাইভ রাউন্ড: বাজি 200, জয় 0 → হার
  await pt('scorpio', 'b1', 'r2', `1:${TAG}live`, 'debit', 200);
  // বাতিল রাউন্ড: লাভ-লসে নেই
  await pt('scorpio', 'c1', 'r3', `1:${TAG}slot`, 'debit', 80, 'cancelled');
  // DB Slots (খেলাধুলা নয়, স্লট)
  await pt('db_slots', 'd1', 'r4', '999', 'debit', 40);
  // স্পোর্টস বাজি: হার 300
  await pool.query(
    `INSERT INTO bets (user_id, match_id, market_id, market_type, runner, odd, stake, status, bet_type, potential_payout, settled_at)
     VALUES ($1,$2,$3,'bookmaker','Tigers',2,300,'lost','back',600,NOW())`, [u, matchId, marketId]);
});
afterAll(async () => {
  await pool.query('DELETE FROM provider_transactions WHERE user_id = $1', [u]);
  await pool.query('DELETE FROM bets WHERE user_id = $1', [u]);
  await pool.query('DELETE FROM games WHERE id = ANY($1)', [ids.games]);
});

test('সব ট্যাব: সব খেলা, প্রোভাইডারের নাম নেই, সারাংশ ঠিক', async () => {
  const h = await getBetHistory(u, { quick: 'today' });
  expect(h.items).toHaveLength(5);
  expect(JSON.stringify(h.items)).not.toMatch(/scorpio|db_slots|pragmatic/i);
  // বেট 100+200+0+40+300 = 640; বৈধ (জয়/হার) একই 640; জয় 250; লাভ-লস 250−640
  expect(h.summary).toMatchObject({ n: 5, stake: 640, valid: 640, win: 250, pnl: -390 });
});

test('ধরন অনুযায়ী ট্যাব', async () => {
  const h = await getBetHistory(u, { quick: 'today' });
  expect(h.byTab.slots).toMatchObject({ n: 3, stake: 140, valid: 140, win: 250 });
  expect(h.byTab.live).toMatchObject({ n: 1, stake: 200, win: 0, pnl: -200 });
  expect(h.byTab.sports).toMatchObject({ n: 1, stake: 300, pnl: -300 });
  const live = await getBetHistory(u, { quick: 'today', tab: 'live' });
  expect(live.items.map((i) => i.title)).toEqual(['Live Baccarat Test']);
  const cancelled = (await getBetHistory(u, { quick: 'today', tab: 'slots', status: 'void' })).items;
  expect(cancelled).toHaveLength(1);
});

describe('পেজ', () => {
  const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
  test('বাজির ইতিহাস ও লাভ-লস পেজে ক্যাসিনো খেলা ও সারাংশ দেখায়, প্রোভাইডারের নাম নয়, পপআপ নয়', async () => {
    const a = await getCsrfAgent('/register');
    const username = uniqueUsername('bhp');
    await a.agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
      .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: a.token });
    const id = (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id;
    await pool.query(`INSERT INTO provider_transactions (provider, provider_tx_id, round_id, user_id, game_id, type, amount, balance_before, balance_after)
      VALUES ('scorpio',$1,$2,$3,$4,'debit',123,0,0)`, [`${TAG}p1`, `${TAG}pr`, id, `1:${TAG}slot`]);
    const hist = await a.agent.get('/profile/history?tab=slots').set('User-Agent', REALISTIC_UA);
    expect(hist.status).toBe(200);
    expect(hist.text).toContain('Gates Test');
    expect(hist.text).toMatch(/123\.00|১২৩\.০০/);
    expect(hist.text).not.toMatch(/scorpio/i);
    expect(hist.text).not.toContain('data-pm-row');
    const st = await a.agent.get('/profile/stats').set('User-Agent', REALISTIC_UA);
    expect(st.status).toBe(200);
    expect(st.text).toContain('bh-table');
    await pool.query('DELETE FROM provider_transactions WHERE user_id = $1', [id]);
  });
});
