// টাকার প্রতিটা পথে একসাথে ২০টা রিকোয়েস্ট: ঠিক একটা সফল, ব্যালেন্স কখনো ঋণাত্মক নয়, আর ব্যালেন্সের বদল == লেজারের যোগফল।
// রেট-লিমিট এখানে বন্ধ, যাতে ২০টাই আসল কোড পর্যন্ত পৌঁছায় (নইলে লিমিটারই রেস লুকিয়ে ফেলত)।
jest.mock('express-rate-limit', () => {
  const real = jest.requireActual('express-rate-limit');
  const off = () => (req, res, next) => next();
  return Object.assign(off, real, { rateLimit: off, default: off });
});
process.env.FIREWALL_URL_SCAN = 'false';
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, extractCsrfToken, REALISTIC_UA } = require('../helpers/app');
const { walletIdOf, openWithdrawWindow, makeWithdrawUser, PASSWORD, WITHDRAW_PIN } = require('../helpers/withdrawUser');
const businessTime = require('../../utils/businessTime');

const N = 20;
jest.setTimeout(90000);
const one = async (sql, args) => (await pool.query(sql, args)).rows[0];
const coins = async (id) => Number((await one('SELECT coins FROM users WHERE id=$1', [id])).coins);
const ledger = async (id) => Number((await one('SELECT COALESCE(SUM(amount),0) s FROM coin_transactions WHERE user_id=$1', [id])).s);
const parallel = (fn) => Promise.all(Array.from({ length: N }, (_, i) => fn(i)));

async function makeUser(balance = 0, { deposit = true } = {}) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('mc');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone: uniquePhone(), password: PASSWORD, confirmPassword: PASSWORD, _csrf: token
  });
  const id = (await one('UPDATE users SET coins = $1 WHERE username = $2 RETURNING id', [balance, username])).id;
  if (deposit) await pool.query(`INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, status) VALUES ($1,'deposit','bkash',1000,$2,'approved')`, [id, `MC${id}X${Date.now()}`]);
  return { agent, id, token, start: balance, ledger0: await ledger(id) };
}
const post = (u, path, body = {}) => u.agent.post(path).set('X-CSRF-Token', u.token).set('User-Agent', REALISTIC_UA).type('form').send({ _csrf: u.token, ...body });
async function balanced(u) {
  const c = await coins(u.id);
  expect(c).toBeGreaterThanOrEqual(0);
  expect(c - u.start).toBe((await ledger(u.id)) - u.ledger0);
  return c;
}
async function market() {
  const m = await one(`INSERT INTO matches (title, team_a, team_b, sport, status) VALUES ('MC20','A','B','cricket','live') RETURNING id`);
  const depth = JSON.stringify({ A: { name: 'A', back: 2, lay: 2.5 }, B: { name: 'B', back: 3, lay: 3.4 } });
  const k = await one(`INSERT INTO markets (match_id, type, name, odds, depth, status) VALUES ($1,'bookmaker','B',$2,$3,'open') RETURNING id`, [m.id, JSON.stringify({ A: 2, B: 3 }), depth]);
  return { matchId: m.id, marketId: k.id };
}
beforeAll(openWithdrawWindow);
afterAll(() => pool.query("UPDATE matches SET status='finished' WHERE title='MC20'"));

describe('২০টা সমান্তরাল রিকোয়েস্ট — HTTP রুট', () => {
  test('উইথড্র: একটার টাকাই আছে → একটা রিকোয়েস্ট', async () => {
    const w = await makeWithdrawUser(500);
    const token = extractCsrfToken((await w.agent.get('/payment/withdraw').set('User-Agent', REALISTIC_UA)).text);
    const u = { ...w, token, start: 500, ledger0: await ledger(w.id) };
    const wallet_id = await walletIdOf(w.id);
    const res = await parallel(() => post(u, '/payment/withdraw', { wallet_id, amount: '500', password: PASSWORD, withdraw_pin: WITHDRAW_PIN }));
    expect(res.every((r) => r.status === 302)).toBe(true);
    expect(Number((await one(`SELECT COUNT(*) n FROM payment_requests WHERE user_id=$1 AND type='withdraw'`, [u.id])).n)).toBe(1);
    expect(await balanced(u)).toBe(0);
  });

  test('একক বাজি: একটার টাকাই আছে → একটা বাজি', async () => {
    const u = await makeUser(100, { deposit: false }); const { matchId, marketId } = await market();
    const res = await parallel(() => post(u, `/matches/${matchId}/bet`, { market_id: marketId, runner: 'A', stake: '100' }));
    expect(res.filter((r) => r.status === 200 && r.body.success)).toHaveLength(1);
    expect(Number((await one('SELECT COUNT(*) n FROM bets WHERE user_id=$1', [u.id])).n)).toBe(1);
    expect(await coins(u.id)).toBeGreaterThanOrEqual(0);
    expect(Number((await one('SELECT COALESCE(SUM(amount),0) s FROM coin_transactions WHERE user_id=$1 AND ref_bet_id IS NOT NULL', [u.id])).s)).toBe(-100);
  });

  test('অ্যাকুমুলেটর: একটার টাকাই আছে → একটা স্লিপ', async () => {
    const u = await makeUser(100, { deposit: false }); const a = await market(); const b = await market();
    const selections = [a, b].map((x) => ({ match_id: x.matchId, market_id: x.marketId, runner: 'A' }));
    const res = await parallel(() => u.agent.post('/accumulator/place').set('X-CSRF-Token', u.token).set('User-Agent', REALISTIC_UA).send({ stake: 100, selections }));
    expect(res.filter((r) => r.body && r.body.success)).toHaveLength(1);
    expect(Number((await one('SELECT COUNT(*) n FROM accumulators WHERE user_id=$1', [u.id])).n)).toBe(1);
    expect(await coins(u.id)).toBeGreaterThanOrEqual(0);
  });

  test('দৈনিক বোনাস: একবার', async () => {
    const u = await makeUser(0);
    await parallel(() => post(u, '/coins/daily-bonus'));
    expect(Number((await one(`SELECT COUNT(*) n FROM coin_transactions WHERE user_id=$1 AND type='daily_bonus'`, [u.id])).n)).toBe(1);
    expect(await balanced(u)).toBe(100);
  });

  test('টুর্নামেন্টে যোগ: একবার, একটাই ফি', async () => {
    const u = await makeUser(1000, { deposit: false });
    const t = await one(`INSERT INTO tournaments (name, entry_fee, prize_pool, max_participants, status) VALUES ('MC20', 100, 0, 50, 'upcoming') RETURNING id`);
    await parallel(() => post(u, `/tournaments/${t.id}/join`));
    expect(Number((await one('SELECT COUNT(*) n FROM tournament_participants WHERE tournament_id=$1', [t.id])).n)).toBe(1);
    expect(await balanced(u)).toBe(900);
  });

  test('ডিপোজিট বাতিল: একবার; বাতিল হওয়া ডিপোজিট আর অনুমোদন হয় না', async () => {
    const u = await makeUser(0, { deposit: false });
    const d = await one(`INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, status) VALUES ($1,'deposit','bkash',700,$2,'pending') RETURNING id`, [u.id, `MCC${u.id}`]);
    const { approvePaymentRequestById } = require('../../routes/payment');
    const res = await parallel((i) => (i % 2 ? post(u, `/payment/deposit/${d.id}/cancel`).then(() => null) : approvePaymentRequestById(d.id)));
    const approved = res.filter((r) => r && r.success).length;
    const status = (await one('SELECT status FROM payment_requests WHERE id=$1', [d.id])).status;
    expect(approved).toBe(status === 'approved' ? 1 : 0);
    expect(['approved', 'cancelled']).toContain(status);
    expect((await balanced(u)) >= 700).toBe(status === 'approved');
  });

  test('টিকেটের দাম দেওয়া: একবার কাটে', async () => {
    const tickets = require('../../services/tickets');
    const u = await makeUser(500, { deposit: false });
    const e = await one(`INSERT INTO ticket_events (title, venue, event_date, status) VALUES ('MC20','S',NOW()+INTERVAL '9 days','on_sale') RETURNING id`);
    const c = await one(`INSERT INTO ticket_categories (event_id, name, price, total_qty, max_per_user) VALUES ($1,'G',500,5,4) RETURNING id`, [e.id]);
    const order = await tickets.reserve({ userId: u.id, categoryId: c.id, qty: 1 });
    await parallel(() => post(u, `/tickets/checkout/${order.order_ref || order.orderRef}/pay`));
    expect((await one('SELECT status FROM ticket_orders WHERE user_id=$1', [u.id])).status).toMatch(/paid|issued/);
    expect(await balanced(u)).toBe(0);
  });
});

describe('২০টা সমান্তরাল ক্লেম', () => {
  const cases = {
    'লাকি হুইল': { fn: (id) => require('../../services/wheel').spin(id), rows: 'SELECT COUNT(*) n FROM wheel_spins WHERE user_id=$1' },
    'দৈনিক রিওয়ার্ড': {
      seed: (id) => pool.query(`INSERT INTO user_daily_rewards (user_id, reward_date, sports_turnover) VALUES ($1,$2,1000000) ON CONFLICT (user_id, reward_date) DO UPDATE SET sports_turnover = 1000000`, [id, businessTime.today()]),
      fn: (id) => require('../../services/dailyReward').claimDailyReward(id, 'bn')
    },
    'ক্যাশব্যাক': {
      seed: (id) => pool.query(`INSERT INTO daily_losses (user_id, loss_date, category, total_bet, total_win) VALUES ($1,$2,'casino',100000,0)`, [id, businessTime.addDays(businessTime.today(), -1)]),
      fn: (id) => require('../../services/cashback').claimCashback(id, 'casino', 'bn')
    },
    'মিশন': {
      seed: async (id) => {
        const def = await one(`SELECT * FROM mission_defs WHERE period='daily' AND active = true ORDER BY id LIMIT 1`);
        await pool.query(`INSERT INTO user_missions (user_id, mission_date, bet_count, turnover, claimed_ids) VALUES ($1,$2,9999,99999999,ARRAY[]::int[]) ON CONFLICT (user_id, mission_date) DO UPDATE SET bet_count=9999, turnover=99999999`, [id, businessTime.today()]);
        return def.id;
      },
      fn: (id, ref) => require('../../services/missions').claimMission(id, ref, 'bn')
    },
    'ফ্রি বেট': {
      seed: async (id) => (await one(`INSERT INTO free_bets (user_id, amount, reason, status) VALUES ($1,50,'t','active') RETURNING id`, [id])).id,
      fn: (id, ref) => require('../../services/freebet').claimFreeBet(id, ref)
    },
    'লয়্যালটি': { seed: (id) => pool.query('UPDATE users SET loyalty_points = 100 WHERE id=$1', [id]), fn: (id) => require('../../services/loyalty').redeemPoints(id, 100, 'bn') },
    'টানা-জয়': {
      seed: async (id) => { for (let i = 0; i < 3; i++) await require('../../services/streak').recordGameResult(id, true, 1000); return (await one('SELECT id FROM streak_bonuses WHERE user_id=$1', [id])).id; },
      fn: (id, ref) => require('../../services/streak').claimStreakBonus(id, ref)
    },
    'ব্যাজ': {
      seed: async (id) => { await pool.query(`INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,-10,'bet','t')`, [id]); await pool.query(`INSERT INTO payment_requests (user_id, type, method, amount, status) VALUES ($1,'deposit','bkash',500,'approved')`, [id]); await require('../../services/badges').checkBadges(id); },
      fn: (id) => require('../../services/badges').claimBadgeReward(id, 'first_bet')
    },
    'সাপ্তাহিক': {
      seed: (id) => pool.query(`INSERT INTO daily_losses (user_id, loss_date, category, total_bet, total_win) SELECT $1, ($2::date - g), 'casino', 100000, 0 FROM generate_series(1, 6) g`, [id, businessTime.today()]),
      fn: (id) => require('../../services/periodicReward').claimWeekly(id, 'bn')
    },
    'শেয়ার': { fn: (id) => require('../../services/social').claimShare(id, 'bn') }
  };
  test.each(Object.keys(cases))('%s: ঠিক একবার', async (name) => {
    const k = cases[name];
    const u = await makeUser(0);
    const ref = k.seed ? await k.seed(u.id) : null;
    u.start = await coins(u.id); u.ledger0 = await ledger(u.id);
    const res = await parallel(() => k.fn(u.id, ref).catch(() => ({ success: false })));
    expect(res.filter((r) => r && r.success)).toHaveLength(1);
    if (k.rows) expect(Number((await one(k.rows, [u.id])).n)).toBe(1); // হুইলের পুরস্কার ০ হতে পারে
    else expect(await coins(u.id)).toBeGreaterThan(u.start);
    await balanced(u);
  });
});

describe('২০টা সমান্তরাল অ্যাডমিন সিদ্ধান্ত', () => {
  const { approvePaymentRequestById, rejectPaymentRequestById } = require('../../routes/payment');
  test('ডিপোজিট অনুমোদন: একবার ক্রেডিট', async () => {
    const u = await makeUser(0, { deposit: false });
    const d = await one(`INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, status) VALUES ($1,'deposit','bkash',700,$2,'pending') RETURNING id`, [u.id, `MCA${u.id}`]);
    const res = await parallel(() => approvePaymentRequestById(d.id));
    expect(res.filter((r) => r.success)).toHaveLength(1);
    expect(Number((await one(`SELECT COALESCE(SUM(amount),0) s FROM coin_transactions WHERE user_id=$1 AND type='deposit'`, [u.id])).s)).toBe(700);
    await balanced(u);
  });
  test('উইথড্র বাতিল বনাম অনুমোদন: সব মিলিয়ে একটাই সিদ্ধান্ত, ফেরত সর্বোচ্চ একবার', async () => {
    const u = await makeUser(0, { deposit: false });
    const d = await one(`INSERT INTO payment_requests (user_id, type, method, amount, status) VALUES ($1,'withdraw','bkash',300,'pending') RETURNING id`, [u.id]);
    const res = await parallel((i) => (i % 2 ? rejectPaymentRequestById(d.id) : approvePaymentRequestById(d.id)));
    expect(res.filter((r) => r.success)).toHaveLength(1);
    const st = (await one('SELECT status FROM payment_requests WHERE id=$1', [d.id])).status;
    expect(await balanced(u)).toBe(st === 'rejected' ? 300 : 0);
  });
});
