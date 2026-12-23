// min_deposit, min_withdraw, max_daily_bets ও কমিশনের সেটিং সার্ভারেই কার্যকর; ডিফল্টে আচরণ আগের মতো।
jest.mock('express-rate-limit', () => {
  const real = jest.requireActual('express-rate-limit');
  const off = () => (req, res, next) => next();
  return Object.assign(off, real, { rateLimit: off, default: off });
});
jest.mock('../../services/sslcommerz', () => ({ initPayment: jest.fn(async ({ tranId }) => `https://sandbox.sslcommerz.com/pay/${tranId}`), validatePayment: jest.fn(), validateByTransactionId: jest.fn() }));
process.env.FIREWALL_URL_SCAN = 'false';
const { pool } = require('../../db');
const { extractCsrfToken, REALISTIC_UA } = require('../helpers/app');
const { openWithdrawWindow, makeWithdrawUser, withdraw } = require('../helpers/withdrawUser');
const { invalidateSettingsCache } = require('../../services/settings');
const payment = require('../../routes/payment');
const { feeOf } = require('../../services/paymentFees');
const { enableAdmin2FA, admin2faCode } = require('../helpers/admin2fa');
const { reverseDeposit } = require('../../services/depositReversal');

jest.setTimeout(90000);
const KEYS = ['min_deposit', 'min_withdraw', 'max_daily_bets', 'deposit_commission_percent', 'withdraw_commission_percent', 'commission_enforcement_enabled'];
const set = async (o) => {
  for (const [k, v] of Object.entries(o)) await pool.query('INSERT INTO site_settings (key, value) VALUES ($1,$2) ON CONFLICT (key) DO UPDATE SET value = $2', [k, v]);
  await invalidateSettingsCache();
};
const clear = async () => { await pool.query('DELETE FROM site_settings WHERE key = ANY($1)', [KEYS]); await invalidateSettingsCache(); };
const one = async (sql, args) => (await pool.query(sql, args)).rows[0];
const coins = async (id) => Number((await one('SELECT coins FROM users WHERE id=$1', [id])).coins);
const ledger = async (id, type) => (await pool.query('SELECT amount FROM coin_transactions WHERE user_id=$1 AND type=$2', [id, type])).rows.map((r) => Number(r.amount));
const reqs = async (id, type) => (await pool.query('SELECT id, amount, fee_amount FROM payment_requests WHERE user_id=$1 AND type=$2 ORDER BY id', [id, type])).rows;
let seq = 0;
async function user(balance = 0) {
  const u = await makeWithdrawUser(balance);
  u.token = extractCsrfToken((await u.agent.get('/payment/deposit').set('User-Agent', REALISTIC_UA)).text);
  return u;
}
const deposit = {
  manual: (u, amount) => u.agent.post('/payment/deposit').type('form').send({ method: 'bkash', amount, account_number: '01711111111', transaction_id: `MS${Date.now().toString(36).toUpperCase()}${seq++}`, _csrf: u.token }),
  gateway: (u, amount) => u.agent.post('/payment/sslcommerz/init').type('form').send({ amount, _csrf: u.token })
};
let original;
beforeAll(async () => {
  original = (await pool.query('SELECT key, value FROM site_settings WHERE key = ANY($1)', [KEYS])).rows;
  await openWithdrawWindow();
});
beforeEach(clear);
afterAll(async () => { await clear(); await set(Object.fromEntries(original.map((r) => [r.key, r.value]))); await pool.query("UPDATE matches SET status='finished' WHERE title='MSET'"); });

describe.each(['manual', 'gateway'])('min_deposit: %s', (path) => {
  test.each([['ডিফল্ট', null, 99, 100], ['নষ্ট মান', 'abc', 99, 100], ['বাড়ানো', '250', 249, 250], ['কমানো', '50', 49, 50]])('%s', async (_n, value, low, ok) => {
    if (value) await set({ min_deposit: value });
    const u = await user();
    await deposit[path](u, String(low));
    expect(await reqs(u.id, 'deposit')).toHaveLength(0);
    await deposit[path](u, String(ok));
    expect((await reqs(u.id, 'deposit')).map((r) => Number(r.amount))).toEqual([ok]);
  });
});

test.each([['ডিফল্ট', null, 199, 200], ['নষ্ট মান', '-5', 199, 200], ['বাড়ানো', '350', 349, 350]])('min_withdraw: %s', async (_n, value, low, ok) => {
  if (value) await set({ min_withdraw: value });
  const u = await user(1000);
  await withdraw(u, low);
  expect(await reqs(u.id, 'withdraw')).toHaveLength(0);
  await withdraw(u, ok);
  expect((await reqs(u.id, 'withdraw')).map((r) => Number(r.amount))).toEqual([ok]);
});

test('পেজে আসল সীমা দেখায়', async () => {
  await set({ min_deposit: '250', min_withdraw: '350', withdraw_commission_percent: '2', commission_enforcement_enabled: 'true' });
  const u = await user(1000);
  expect((await u.agent.get('/payment/deposit').set('User-Agent', REALISTIC_UA)).text).toContain('min="250"');
  const page = (await u.agent.get('/payment/withdraw').set('User-Agent', REALISTIC_UA)).text;
  expect(page).toContain('min="350"');
  expect(page).toContain('2%');
});

describe('max_daily_bets', () => {
  async function market() {
    const m = await one(`INSERT INTO matches (title, team_a, team_b, sport, status) VALUES ('MSET','A','B','cricket','live') RETURNING id`);
    const depth = JSON.stringify({ A: { name: 'A', back: 2, lay: 2.5 }, B: { name: 'B', back: 3, lay: 3.4 } });
    const k = await one(`INSERT INTO markets (match_id, type, name, odds, depth, status) VALUES ($1,'bookmaker','B',$2,$3,'open') RETURNING id`, [m.id, JSON.stringify({ A: 2, B: 3 }), depth]);
    return { match_id: m.id, market_id: k.id, runner: 'A' };
  }
  const bet = (u, k) => u.agent.post(`/matches/${k.match_id}/bet`).set('X-CSRF-Token', u.token).set('User-Agent', REALISTIC_UA).type('form').send({ market_id: k.market_id, runner: 'A', stake: '100', _csrf: u.token });
  const acca = (u, selections) => u.agent.post('/accumulator/place').set('X-CSRF-Token', u.token).set('User-Agent', REALISTIC_UA).send({ stake: 100, selections });
  const count = async (id) => Number((await one('SELECT (SELECT COUNT(*) FROM bets WHERE user_id=$1) + (SELECT COUNT(*) FROM accumulators WHERE user_id=$1) n', [id])).n);

  test('০ = সীমা নেই; সীমা দিলে একক ও অ্যাকুমুলেটর মিলিয়ে গোনে; আগের দিনের বাজি গোনে না', async () => {
    const u = await user(5000); const a = await market(); const b = await market();
    await set({ max_daily_bets: '0' });
    await bet(u, a); await bet(u, a);
    expect(await count(u.id)).toBe(2);
    await pool.query("UPDATE bets SET created_at = created_at - INTERVAL '2 days' WHERE user_id = $1", [u.id]);
    await set({ max_daily_bets: '2' });
    await bet(u, a);
    expect((await acca(u, [a, b])).body.success).toBe(true);
    const before = await coins(u.id);
    const r = await bet(u, a);
    expect([r.status, r.body.code]).toEqual([400, 'DAILY_BET_LIMIT']);
    expect((await acca(u, [a, b])).body.success).toBe(false);
    expect([await count(u.id), await coins(u.id)]).toEqual([4, before]);
  });
  test('একসাথে ২০টা এলেও সীমা পেরোয় না', async () => {
    const u = await user(5000); const a = await market(); const b = await market();
    await set({ max_daily_bets: '3' });
    await Promise.all(Array.from({ length: 20 }, (_, i) => (i % 2 ? bet(u, a) : acca(u, [a, b]))));
    expect(await count(u.id)).toBe(3);
    expect(await coins(u.id)).toBe(4700);
  });
});

describe('কমিশন', () => {
  const makeDeposit = async (id, amount) => (await one(`INSERT INTO payment_requests (user_id,type,method,amount,transaction_id,status) VALUES ($1,'deposit','bkash',$2,$3,'pending') RETURNING id`, [id, amount, `FE${Date.now().toString(36).toUpperCase()}${seq++}`])).id;
  test('হিসাব পয়সা পর্যন্ত, নিচের দিকে', () => {
    expect([feeOf(1000, 2.5), feeOf(333, 1.85), feeOf(100, 0), feeOf(100, 100)]).toEqual([25, 6.16, 0, 100]);
  });
  test.each([[null], ['0'], ['abc']])('সেটিং %s: কিছু কাটে না', async (v) => {
    await set({ commission_enforcement_enabled: 'true' });
    if (v) await set({ deposit_commission_percent: v, withdraw_commission_percent: v });
    const u = await user(1000);
    await withdraw(u, 300); // আগে উইথড্র: ডিপোজিটের পরে টার্নওভার লাগে
    const id = await makeDeposit(u.id, 500);
    expect((await payment.approvePaymentRequestById(id)).success).toBe(true);
    expect(await coins(u.id)).toBe(1200);
    expect(await ledger(u.id, 'deposit_fee')).toEqual([]);
    expect(Number((await reqs(u.id, 'withdraw'))[0].fee_amount)).toBe(0);
  });
  test('একসাথে ২০টা অনুমোদন, সেটিং ক্যাশ ফাঁকা: একটাই সফল, কোনোটা কানেকশনের অপেক্ষায় আটকায় না', async () => {
    const u = await user(0);
    const id = await makeDeposit(u.id, 500);
    await invalidateSettingsCache();
    const out = await Promise.all(Array.from({ length: 20 }, () => payment.approvePaymentRequestById(id)));
    expect(out.filter((r) => r.success)).toHaveLength(1);
    expect(out.filter((r) => r.reason === 'not_found_or_processed')).toHaveLength(19);
    expect(await coins(u.id)).toBe(500);
  });
  test('ডিপোজিট: ব্যালেন্সে কমিশন বাদ, আলাদা লেজার; রিভার্সে শুধু জমা হওয়া অংশ ফেরত যায়', async () => {
    await set({ commission_enforcement_enabled: 'true', deposit_commission_percent: '2.5' });
    const u = await user(0);
    const id = await makeDeposit(u.id, 1000);
    await payment.approvePaymentRequestById(id);
    expect(await coins(u.id)).toBe(975);
    expect(await ledger(u.id, 'deposit_fee')).toEqual([-25]);
    expect(Number((await reqs(u.id, 'deposit'))[0].fee_amount)).toBe(25);
    const admin = await user(0);
    const r = await reverseDeposit({ depositId: id, adminId: admin.id, reason: 'commission test' });
    expect(r).toMatchObject({ ok: true });
    expect(await coins(u.id)).toBe(0);
    const d = await one('SELECT due_amount FROM deposit_reversals WHERE deposit_id = $1', [id]);
    expect(Number(d.due_amount)).toBe(0);
  });
  test('উইথড্র: পুরো টাকা কাটে, কমিশন লেখা থাকে; পরে হার বদলালেও আগেরটা বদলায় না; বাতিলে পুরো ফেরত', async () => {
    await set({ commission_enforcement_enabled: 'true', withdraw_commission_percent: '10' });
    const u = await user(1000);
    await withdraw(u, 500);
    const [w] = await reqs(u.id, 'withdraw');
    expect([await coins(u.id), Number(w.fee_amount)]).toEqual([500, 50]);
    await set({ withdraw_commission_percent: '20' });
    await payment.rejectPaymentRequestById(w.id);
    expect(await coins(u.id)).toBe(1000);
    expect(Number((await reqs(u.id, 'withdraw'))[0].fee_amount)).toBe(50);
  });

  test.each([[null], ['false'], ['0'], ['1'], ['TRUE'], ['']])('সুইচ %s: শতাংশ সেভ থাকলেও কিছু কাটে না, পেজেও দেখায় না', async (sw) => {
    await set({ deposit_commission_percent: '5', withdraw_commission_percent: '10' });
    if (sw !== null) await set({ commission_enforcement_enabled: sw });
    const u = await user(1000);
    expect((await u.agent.get('/payment/withdraw')).text).not.toMatch(/10\s*%/);
    await withdraw(u, 300);
    const id = await makeDeposit(u.id, 500);
    expect((await payment.approvePaymentRequestById(id)).success).toBe(true);
    expect(await coins(u.id)).toBe(1200);
    expect(await ledger(u.id, 'deposit_fee')).toEqual([]);
    expect(Number((await reqs(u.id, 'withdraw'))[0].fee_amount)).toBe(0);
  });
});

describe('অ্যাডমিন সেটিংস পাতা', () => {
  const stored = async () => ((await one("SELECT value FROM site_settings WHERE key = 'commission_enforcement_enabled'")) || {}).value;
  const admin = async (role) => {
    const u = await user(0);
    await pool.query("UPDATE users SET role = 'admin', role_key = $2 WHERE id = $1", [u.id, role || 'super_admin']);
    await enableAdmin2FA(u.id);
    return u;
  };
  const save = async (a, value, code, url = '/admin/settings/commission') => a.agent.post(url).type('form').send({
    commission_enforcement_enabled: value, ...(code ? { twofa_code: code } : {}),
    _csrf: extractCsrfToken((await a.agent.get('/admin/settings')).text) });
  const states = (html) => Object.fromEntries([...html.matchAll(/data-enforce="(\w+)" data-on="(\d)"/g)].map((m) => [m[1], m[2]]));

  test('পাঁচটা মানের প্রতিটার আসল অবস্থা দেখায়', async () => {
    const a = await admin();
    await set({ deposit_commission_percent: '5', withdraw_commission_percent: '0' });
    expect(states((await a.agent.get('/admin/settings')).text)).toEqual({
      min_deposit: '1', min_withdraw: '1', max_daily_bets: '0', deposit_commission_percent: '0', withdraw_commission_percent: '0' });
    await set({ commission_enforcement_enabled: 'true', max_daily_bets: '9' });
    expect(states((await a.agent.get('/admin/settings')).text)).toEqual({
      min_deposit: '1', min_withdraw: '1', max_daily_bets: '1', deposit_commission_percent: '1', withdraw_commission_percent: '0' });
  });

  test('সুইচ: 2FA, পারমিশন, বৈধ মান লাগে; সাধারণ সেভে বদলায় না; অডিট হয়', async () => {
    const a = await admin();
    await save(a, 'true');
    await save(a, 'yes', await admin2faCode(a.id));
    await save(a, 'true', null, '/admin/settings/update');
    const key = `t_comm_${Date.now()}`;
    await pool.query('INSERT INTO roles (key, name, is_system, permissions) VALUES ($1, $1, false, $2)', [key, JSON.stringify({ settings_view: true })]);
    const viewer = await admin(key);
    await save(viewer, 'true', await admin2faCode(viewer.id));
    expect(await stored()).toBeUndefined();
    await save(a, 'true', await admin2faCode(a.id));
    expect(await stored()).toBe('true');
    const log = await one("SELECT details FROM audit_logs WHERE action = 'COMMISSION_ENFORCEMENT_CHANGED' AND actor_id = $1", [a.id]);
    expect(log.details).toMatchObject({ old: 'false', new: 'true' });
  });
});
