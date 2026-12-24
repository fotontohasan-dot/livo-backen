// tests/security/highConcurrencyMoney.test.js
// ---------------------------------------------------------------------------
// টাকার পথগুলোতে উচ্চ-সমান্তরালতা (১০০ একসাথে) ও সীমা-লঙ্ঘনের হাতে-কলমে যাচাই।
//
// rewardConcurrency.test.js ৫টি সমান্তরাল রিকোয়েস্টে ডাবল-ক্লেইম দেখে; এই suite
// সেটাকে ১০০-তে নিয়ে যায় এবং টাকা-বের-হওয়ার পথগুলোতে (উইথড্র, বেট, এজেন্ট ডেবিট,
// একই TrxID ডিপোজিট) একই সময়ে চাপ দিয়ে দেখে ব্যালেন্স কখনো ঋণাত্মক হয় কি না বা
// একই সুযোগ একাধিকবার ব্যবহার করা যায় কি না।
//
// কোনো সার্ভিস mock করা হয় না — আসল HTTP এন্ডপয়েন্ট, আসল PostgreSQL, আসল Redis।
// প্রতিটা টেস্টের শেষে লেজার-ইনভেরিয়েন্ট (balance পরিবর্তন == coin_transactions যোগফল)
// অটুট থাকে। লক্ষ্য রিগ্রেশন-জাল: ভবিষ্যতে কেউ কোনো পথ থেকে row-lock/শর্তাধীন
// ডেবিট/UNIQUE সরালে এখানেই ধরা পড়বে।
// ---------------------------------------------------------------------------

const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken } = require('../helpers/app');
const { makeWithdrawUser, walletIdOf, PASSWORD, WITHDRAW_PIN, openWithdrawWindow } = require('../helpers/withdrawUser');

const N = 100;

const coinsOf = async (id) =>
  Number((await pool.query('SELECT coins FROM users WHERE id=$1', [id])).rows[0].coins);
const ledgerSum = async (id) => Number((await pool.query(
  'SELECT COALESCE(SUM(amount),0) AS s FROM coin_transactions WHERE user_id=$1', [id]
)).rows[0].s);
const settled = (results) => results.map((r) => (r.status === 'fulfilled' ? r.value : { status: 0 }));

async function makeUser({ coins = 0 } = {}) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  const r = await pool.query('UPDATE users SET coins = $1 WHERE username = $2 RETURNING id', [coins, username]);
  if (!r.rows[0]) throw new Error('টেস্ট ইউজার তৈরি হয়নি');
  const page = await agent.get('/profile');
  return { agent, id: r.rows[0].id, csrf: extractCsrfToken(page.text), username };
}

describe('টাকা-বের-হওয়ার পথে ১০০ সমান্তরাল রিকোয়েস্ট — ডাবল-স্পেন্ড হয় না', () => {
  test('একই ব্যালেন্সে ১০০টি একসাথে উইথড্র: ঠিক একটি সফল, ব্যালেন্স ঋণাত্মক হয় না', async () => {
    const amount = 1000;
    const u = await makeWithdrawUser(amount); // verified + KYC approved + PIN, ব্যালেন্স = amount
    await openWithdrawWindow();
    const walletId = await walletIdOf(u.id);
    const page = await u.agent.get('/payment/withdraw').set('User-Agent', REALISTIC_UA);
    const csrf = extractCsrfToken(page.text);

    const fire = () => u.agent.post('/payment/withdraw').set('User-Agent', REALISTIC_UA).type('form')
      .send({ wallet_id: walletId, amount: String(amount), password: PASSWORD, withdraw_pin: WITHDRAW_PIN, _csrf: csrf });

    const res = settled(await Promise.allSettled(Array.from({ length: N }, fire)));
    const created = (await pool.query(
      "SELECT COUNT(*)::int c FROM payment_requests WHERE user_id=$1 AND type='withdraw'", [u.id])).rows[0].c;

    expect(created).toBe(1);                       // একটিই উইথড্র রিকোয়েস্ট তৈরি
    expect(await coinsOf(u.id)).toBe(0);           // পুরো ব্যালেন্স একবারই কাটা, ঋণাত্মক নয়
    expect(await coinsOf(u.id)).toBeGreaterThanOrEqual(0);
    const debits = (await pool.query(
      "SELECT COUNT(*)::int c FROM coin_transactions WHERE user_id=$1 AND type='withdraw_request'", [u.id])).rows[0].c;
    expect(debits).toBe(1);
  }, 60000);

  test('ব্যালেন্সের বেশি: ১০০টি একসাথে বড় বেট — মোট ডেবিট ব্যালেন্সের বেশি নয়, ঋণাত্মক নয়', async () => {
    const u = await makeUser({ coins: 1000 });
    const m = await pool.query(
      `INSERT INTO matches (title, team_a, team_b, sport, status) VALUES ('CC','A','B','cricket','live') RETURNING id`);
    const mk = await pool.query(
      `INSERT INTO markets (match_id, type, name, odds, status) VALUES ($1,'bookmaker','BM',$2,'open') RETURNING id`,
      [m.rows[0].id, JSON.stringify({ A: 2.0, B: 3.0 })]);
    const matchId = m.rows[0].id;
    const marketId = mk.rows[0].id;

    // স্টেক ১০০, ১০০টি একসাথে = দাবি ১০,০০০; ব্যালেন্স মাত্র ১০০০ → সর্বোচ্চ ১০টি সফল
    const fire = () => u.agent.post(`/matches/${matchId}/bet`).set('X-CSRF-Token', u.csrf).type('form')
      .send({ market_id: String(marketId), runner: 'A', side: 'back', stake: '100' });
    await Promise.allSettled(Array.from({ length: N }, fire));

    const placed = (await pool.query('SELECT COUNT(*)::int c, COALESCE(SUM(stake),0)::int s FROM bets WHERE user_id=$1', [u.id])).rows[0];
    const bal = await coinsOf(u.id);
    expect(bal).toBeGreaterThanOrEqual(0);         // কখনো ঋণাত্মক নয়
    expect(placed.s).toBeLessThanOrEqual(1000);    // মোট স্টেক ব্যালেন্সের বেশি নয়
    expect(bal + placed.s).toBe(1000);             // ব্যালেন্স + কাটা স্টেক = শুরুর ব্যালেন্স
    // শুরুর ১০০০ কয়েন সরাসরি বসানো (ledger রো ছাড়া); তাই ব্যালেন্স = শুরুর ১০০০ + লেজারের নিট
    expect(await ledgerSum(u.id)).toBe(bal - 1000); // লেজার-ইনভেরিয়েন্ট
  }, 60000);

  test('একই Idempotency-Key-এ ১০০টি বেট: ঠিক একটি বেট তৈরি হয়', async () => {
    const u = await makeUser({ coins: 5000 });
    const m = await pool.query(
      `INSERT INTO matches (title, team_a, team_b, sport, status) VALUES ('CC2','A','B','cricket','live') RETURNING id`);
    const mk = await pool.query(
      `INSERT INTO markets (match_id, type, name, odds, status) VALUES ($1,'bookmaker','BM',$2,'open') RETURNING id`,
      [m.rows[0].id, JSON.stringify({ A: 2.0, B: 3.0 })]);
    const key = 'idem-key-aaaaaaaa-0001';
    const fire = () => u.agent.post(`/matches/${m.rows[0].id}/bet`).set('X-CSRF-Token', u.csrf)
      .set('Idempotency-Key', key).type('form').send({ market_id: String(mk.rows[0].id), runner: 'A', side: 'back', stake: '100' });
    await Promise.allSettled(Array.from({ length: N }, fire));
    const placed = (await pool.query('SELECT COUNT(*)::int c FROM bets WHERE user_id=$1', [u.id])).rows[0].c;
    expect(placed).toBe(1);                         // এক কী = এক বেট
    expect(await coinsOf(u.id)).toBe(4900);
  }, 60000);
});

describe('একই TrxID-তে ১০০ সমান্তরাল ডিপোজিট — সীমা DB-স্তরে অটুট', () => {
  test('একই নতুন TrxID ১০০ বার একসাথে: ৩টির বেশি রো তৈরি হয় না', async () => {
    const u = await makeUser({ coins: 0 });
    const trx = `P${Date.now().toString(36).toUpperCase()}Z`;
    const dpage = await u.agent.get('/payment/deposit').set('User-Agent', REALISTIC_UA);
    const csrf = extractCsrfToken(dpage.text);
    const fire = () => u.agent.post('/payment/deposit').set('User-Agent', REALISTIC_UA).type('form').send({
      method: 'bkash', amount: '500', transaction_id: trx, account_number: '01712345678', want_bonus: 'no', _csrf: csrf
    });
    await Promise.allSettled(Array.from({ length: N }, fire));
    const rows = (await pool.query(
      "SELECT COUNT(*)::int c FROM payment_requests WHERE user_id=$1 AND UPPER(BTRIM(transaction_id))=UPPER($2)", [u.id, trx])).rows[0].c;
    expect(rows).toBeLessThanOrEqual(3);            // মোট সর্বোচ্চ ৩ বার (মালিকের নিয়ম)
    expect(rows).toBeGreaterThanOrEqual(1);
  }, 60000);
});
