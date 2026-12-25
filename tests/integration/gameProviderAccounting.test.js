// গেম কোম্পানির বাজি: ক্যাশব্যাক, টানা জয়, ইতিহাস, সাইটের লাভ-লস আর বাতিলের হিসাব।
const { pool } = require('../../db');
const queue = require('../../services/queue');
const handlers = {};
const register = queue.registerHandler;
queue.registerHandler = (t, fn) => { handlers[t] = fn; return register(t, fn); };
require('../../services/queueHandlers');
queue.registerHandler = register;
const dbg = require('../../workers/dbGamingSync');
const live = require('../../workers/dbLiveBetSync');
const { getBetHistory } = require('../../services/betHistory');
const { getHouseCasinoPL } = require('../../services/betStats');
const { pullWindow } = require('../../services/recordEffects');
const { voidMarketBets } = require('../../services/settlement');
const businessTime = require('../../utils/businessTime');

const TAG = 'gpa' + Date.now().toString(36);
let n = 0;
const users = [];
const newUser = async () => {
  const id = (await pool.query(`INSERT INTO users (username, password, coins) VALUES ($1,'x',1000) RETURNING id`, [`${TAG}_${++n}`])).rows[0].id;
  users.push(id);
  return id;
};
const runJobs = async (userId, ids = []) => {
  for (;;) {
    const r = await pool.query(`UPDATE job_queue SET status = 'completed' WHERE status = 'pending' AND (payload->>'userId' = $1 OR payload->>'betId' = ANY($2)) RETURNING id, type, payload`, [String(userId), ids.map(String)]);
    if (!r.rows.length) return;
    for (const j of r.rows.sort((a, b) => a.id - b.id)) await handlers[j.type](j.payload, { id: j.id });
  }
};
const one = async (sql, p) => (await pool.query(sql, p)).rows[0];
const day = async (u, cat) => { const r = await one('SELECT total_bet, total_win FROM daily_losses WHERE user_id = $1 AND loss_date = $2 AND category = $3', [u, businessTime.today(), cat]); return r ? [Number(r.total_bet), Number(r.total_win)] : null; };
const reward = async (u) => { const r = await one('SELECT total_turnover, loyalty_points, win_streak FROM users WHERE id = $1', [u]); return [Number(r.total_turnover || 0), Number(r.loyalty_points || 0), r.win_streak || 0]; };
const pt = (u, provider, tx, type, amount, { status = 'completed', raw = {}, round = null } = {}) => pool.query(
  `INSERT INTO provider_transactions (provider, provider_tx_id, round_id, user_id, type, amount, balance_before, balance_after, status, raw_payload)
   VALUES ($1,$2,$3,$4,$5,$6,0,0,$7,$8)`, [provider, `${TAG}${tx}`, round && `${TAG}${round}`, u, type, amount, status, JSON.stringify(raw)]);

const slotRow = (u, id, bet, net, extra = {}) => ({ betId: `${TAG}${id}`, loginName: `${TAG}l${u}`, gameId: null, betAmount: bet, validBetAmount: bet, payoutAmount: bet + net, netAmount: net,
  status: '1', isSettled: true, isVoid: false, betTime: new Date(), settleTime: new Date(), raw: { id, net, ...extra }, ...extra });
const account = (u, provider) => pool.query('INSERT INTO dbg_accounts (provider, user_id, login_name) VALUES ($1,$2,$3)', [provider, u, `${TAG}l${u}`]);

afterAll(async () => {
  for (const t of ['provider_transactions', 'dbg_bet_records', 'live_bet_records', 'dbg_accounts', 'daily_losses', 'turnover_events']) await pool.query(`DELETE FROM ${t} WHERE user_id = ANY($1)`, [users]);
});

test('আংশিক ফেরত ক্ষতি থেকে বাদ যায়; বাজির চেয়ে কম ফেরত "জয়" নয়', async () => {
  const u = await newUser(); await account(u, 'db-slots');
  await dbg.upsertRecords('db-slots', [slotRow(u, 'a', 100, 50)]);
  await dbg.applyBetEffects({ limit: 5000 }); await runJobs(u);
  expect((await reward(u))[2]).toBe(1);
  await dbg.upsertRecords('db-slots', [slotRow(u, 'b', 100, -40), slotRow(u, 'c', 100, -100)]);
  await dbg.applyBetEffects({ limit: 5000 }); await runJobs(u);
  expect(await day(u, 'casino')).toEqual([300, 210]); // আসল ক্ষতি ৯০
  expect((await reward(u))[2]).toBe(0);
});

test('গোনার পরে বাতিল হলে টার্নওভার, VIP, ক্যাশব্যাক, পয়েন্ট, মিশন ফেরত, ঠিক একবার; ইতিহাসে বাতিল', async () => {
  const u = await newUser(); await account(u, 'db-esports');
  await dbg.upsertRecords('db-esports', [slotRow(u, 'v', 200, 100)]);
  await dbg.applyBetEffects({ limit: 5000 }); await runJobs(u);
  expect(await day(u, 'casino')).toEqual([200, 300]);
  expect((await reward(u)).slice(0, 2)).toEqual([200, 2]);
  expect((await getBetHistory(u)).items.map((i) => i.status)).toEqual(['won']);
  for (let i = 0; i < 2; i++) {
    await dbg.upsertRecords('db-esports', [slotRow(u, 'v', 200, 0, { isVoid: true, validBetAmount: 0 })]);
    await dbg.applyBetEffects({ limit: 5000 }); await runJobs(u);
  }
  expect(await day(u, 'casino')).toEqual([0, 0]);
  expect((await reward(u)).slice(0, 2)).toEqual([0, 0]);
  expect(await one('SELECT bet_count, turnover::float8 FROM user_missions WHERE user_id = $1', [u])).toEqual({ bet_count: 0, turnover: 0 });
  expect((await getBetHistory(u)).items.map((i) => i.status)).toEqual(['void']);
});

test('ফল বদলালে (হার → জয়) ইতিহাস বদলায়, বাজি আবার গোনা হয় না', async () => {
  const u = await newUser(); await account(u, 'db-esports');
  await dbg.upsertRecords('db-esports', [slotRow(u, 'x', 100, -100)]);
  await dbg.applyBetEffects({ limit: 5000 }); await runJobs(u);
  await dbg.upsertRecords('db-esports', [slotRow(u, 'x', 100, 80)]);
  await dbg.applyBetEffects({ limit: 5000 }); await runJobs(u);
  expect((await getBetHistory(u)).items).toMatchObject([{ status: 'won', win: 180 }]);
  expect((await reward(u))[0]).toBe(100);
});

test('লাইভ বাজি গোনার পরে বাতিল হলেও ফেরত', async () => {
  const u = await newUser(); const id = `${TAG}L`;
  await pool.query(`INSERT INTO live_bet_records (bet_id, user_id, login_name, bet_amount, valid_bet_amount, net_amount, payout_amount, is_settled, raw) VALUES ($1,$2,'l',100,100,-100,0,true,'{}')`, [id, u]);
  await live.applyBetEffects({ betIds: [id] }); await runJobs(u);
  expect(await day(u, 'live')).toEqual([100, 0]);
  await pool.query('UPDATE live_bet_records SET is_void = true, is_settled = false WHERE bet_id = $1', [id]);
  await live.applyBetEffects(); await runJobs(u);
  expect(await day(u, 'live')).toEqual([0, 0]);
});

test('Scorpio: হারলে টানা জয় ভাঙে; রাউন্ডে লাভ হলে তবেই জয়, একবার', async () => {
  const u = await newUser();
  const bet = async (r, stake, wins) => {
    await pt(u, 'scorpio', `sc:${r}`, 'debit', stake, { round: r });
    for (const [i, w] of wins.entries()) {
      await pt(u, 'scorpio', `sc-win:${r}${i}`, 'credit', w, { round: r });
      await handlers.provider_wallet_effects({ kind: 'win', userId: u, provider: 'scorpio', amount: w, providerTxId: `${TAG}sc-win:${r}${i}` }, { id: 1 });
    }
    await handlers.casino_bet_effects({ kind: 'bet', userId: u, provider: 'scorpio', amount: stake, providerTxId: `${TAG}sc:${r}` }, { id: 1 });
  };
  await bet('r1', 100, [150, 50]);
  expect((await reward(u))[2]).toBe(1);
  await bet('r2', 100, [300]);
  expect((await reward(u))[2]).toBe(2);
  await bet('r3', 100, [40]);
  expect((await reward(u))[2]).toBe(0);
  await bet('r4', 100, [200]); await bet('r5', 100, []);
  expect((await reward(u))[2]).toBe(0);
  expect(await day(u, 'casino')).toEqual([500, 740]);
});

test('ইতিহাস ও সাইটের লাভ এক: বাতিল জয়, ফেরত নেওয়া জয়, বাতিল বাজির ফেরত', async () => {
  const u = await newUser(); const today = businessTime.today();
  const base = await getHouseCasinoPL(today, today);
  await pt(u, 'db_slots', 's1', 'debit', 100, { round: 's' }); await pt(u, 'db_slots', 's2', 'credit', 500, { round: 's', status: 'cancelled' });
  await pt(u, 'panda_sports', 'p1', 'debit', 100, { round: 'p', raw: { bizType: '1' } }); await pt(u, 'panda_sports', 'p2', 'credit', 190, { round: 'p', raw: { bizType: '2' } });
  await pt(u, 'panda_sports', 'p3', 'debit', 190, { round: 'p', raw: { bizType: '5' } }); await pt(u, 'panda_sports', 'p4', 'credit', 150, { round: 'p', raw: { bizType: '2' } });
  await pt(u, 'panda_sports', 'q1', 'debit', 70, { round: 'q', raw: { bizType: '1' } }); await pt(u, 'panda_sports', 'q2', 'credit', 70, { round: 'q', raw: { bizType: '3' } });
  await pt(u, 'panda_sports', 'f', 'debit', 60, { round: 'f', status: 'reversed', raw: { bizType: '1' } });
  await pt(u, 'db_live', 'l1', 'bet', 50, { round: 'l' }); await pt(u, 'db_live', 'l2', 'win', 90, { round: 'l' }); await pt(u, 'db_live', 'l3', 'adjust', 90, { round: 'l' });
  await pt(u, 'db_live', 'm1', 'bet', 30, { round: 'm' });
  const h = await getBetHistory(u);
  const got = Object.fromEntries(h.items.map((i) => [`${i.stake}/${i.win}`, i.status]));
  expect(got).toEqual({ '100/0': 'lost', '100/150': 'won', '0/0': 'void', '50/0': 'lost', '30/0': 'pending' });
  const c = await getHouseCasinoPL(today, today);
  expect([c.staked - base.staked, c.paidout - base.paidout, c.profit - base.profit]).toEqual([280, 150, 130]);
});

test('Panda: ticketId না থাকলেও এক বাজির কাটা ও জয় এক সারিতে', async () => {
  const src = require('fs').readFileSync(require.resolve('../../services/dbGaming/pandaSeamless'), 'utf8');
  expect(src).toContain('p.ticketId || soleOrderNo(p.orderStr)');
  const { soleOrderNo } = require('../../services/dbGaming/pandaSeamless');
  expect(soleOrderNo('[{"orderNo":"77"}]')).toBe('77');
  expect(soleOrderNo('[{"orderNo":"77"},{"orderNo":"78"}]')).toBeNull();
  expect(soleOrderNo('x')).toBeNull();
});

test('পাতার সীমা পেরোলে জানালা ছোট হয়, রেকর্ড বাদ পড়ে না; খুব ছোট হলে থামে', async () => {
  const start = new Date(0); const end = new Date(1800000); const asked = [];
  const to = await pullWindow(start, end, 60000, async (u) => { asked.push(u.getTime()); return u.getTime() <= 500000; });
  expect([to.getTime(), asked]).toEqual([450000, [1800000, 900000, 450000]]);
  await expect(pullWindow(start, end, 60000, async () => false)).rejects.toThrow('too many records');
});

test('স্পোর্টস বাজি বাতিল: VIP, পয়েন্ট, মিশন, দৈনিক টার্নওভার ফেরত', async () => {
  const u = await newUser();
  const m = (await one(`INSERT INTO matches (title, team_a, team_b, sport, status) VALUES ('GPA','a','b','cricket','finished') RETURNING id`)).id;
  const k = (await one(`INSERT INTO markets (match_id, type, name, odds, status) VALUES ($1,'bookmaker','B','{"A":2}','closed') RETURNING id`, [m])).id;
  const ids = [];
  for (let i = 0; i < 2; i++) ids.push((await one(`INSERT INTO bets (user_id, match_id, market_id, runner, odd, stake, status, bet_type, side) VALUES ($1,$2,$3,'A',2,300,'pending','back','back') RETURNING id`, [u, m, k])).id);
  await handlers.sports_bet_effects({ betId: ids[0], userId: u, risk: 300 });
  expect((await reward(u)).slice(0, 2)).toEqual([300, 3]);
  const c = await pool.connect();
  await c.query('BEGIN'); await voidMarketBets(c, k, 'x'); await c.query('COMMIT'); c.release();
  await runJobs(u, ids);
  await handlers.sports_bet_effects({ betId: ids[1], userId: u, risk: 300 }); // দেরিতে চলা হিসাব: বাতিল, তাই গোনা নয়
  expect((await reward(u)).slice(0, 2)).toEqual([0, 0]);
  expect((await one('SELECT sports_turnover::float8 AS t FROM user_daily_rewards WHERE user_id = $1', [u])).t).toBe(0);
  expect(Number((await one('SELECT coins FROM users WHERE id = $1', [u])).coins)).toBe(1600);
});
