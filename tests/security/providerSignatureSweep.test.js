// প্রতিটা প্রোভাইডারের callback রুটে (নতুন যোগ হলেও) স্বাক্ষর ছাড়া বা বানানো স্বাক্ষরে টাকা নড়ে না, ব্যালেন্সও দেখা যায় না।
// ঠিক ও ভুল কী-এর বিস্তারিত পরীক্ষা প্রতিটা প্রোভাইডারের নিজের *SingleWallet টেস্টে।
const { routes } = require('../helpers/routeInventory'); // app লোডের আগে
const { pool } = require('../../db');
const { freshRequest, uniqueUsername, uniquePhone } = require('../helpers/app');
const wallets = require('../../services/walletCallback').WALLETS;

const X = 'https://provider.example.test'; const KEY = 'A678Cb51413gyi66';
const ENV = {
  PROVIDER_SWEEP_SECRET: 'sweep-secret-0123456789', SCORPIO_API_URL: X, SCORPIO_API_TOKEN: 'sweep-token',
  DB_SLOTS_API_URL: X, DB_SLOTS_DATA_URL: X, DB_SLOTS_MERCHANT_CODE: 'M1', DB_SLOTS_SECRET_KEY: KEY, DB_SLOTS_AES_IV: '0102030405060708',
  DB_ESPORTS_API_URL: X, DB_ESPORTS_MERCHANT_CODE: 'M1', DB_ESPORTS_SECRET_KEY: KEY,
  PANDA_SPORTS_API_URL: X, PANDA_SPORTS_MERCHANT_CODE: 'M1', PANDA_SPORTS_MD5_KEY: KEY,
  DB_LIVE_API_URL: X, DB_LIVE_DATA_URL: X, DB_LIVE_MERCHANT_CODE: 'M1', DB_LIVE_SECRET_KEY: KEY, DB_LIVE_MD5_KEY: KEY, DB_LIVE_PREFIX: 'swp', DB_LIVE_WALLET_MODE: 'single', DB_LIVE_CURRENCY: 'BDT'
};
const COINS = 734512; // উত্তরে খুঁজে পাওয়ার মতো সংখ্যা
const callbacks = routes.filter((r) => /^\/(wallet-callback|provider)(\/|$)/.test(r.path));
let saved; let id; let token; const login = uniqueUsername('sw');

beforeAll(async () => {
  saved = Object.fromEntries(Object.keys(ENV).map((k) => [k, process.env[k]]));
  Object.assign(process.env, ENV);
  id = (await pool.query("INSERT INTO users (username, phone, password, coins) VALUES ($1, $2, 'x', $3) RETURNING id", [login, uniquePhone(), COINS])).rows[0].id;
  for (const p of ['db-slots', 'db-esports', 'panda-sports', 'db-live']) await pool.query('INSERT INTO dbg_accounts (provider, user_id, login_name, provider_created) VALUES ($1, $2, $3, true)', [p, id, login]);
  token = `sweep-${id}`;
  await pool.query("INSERT INTO game_sessions (session_token, user_id, provider, game_id, expires_at) VALUES ($1, $2, 'sweep', 'g1', NOW() + INTERVAL '1 hour')", [token, id]);
  await pool.query("INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, status) SELECT $1, 'deposit', w, 500, 'SWEEPTRX' || upper(w), 'pending' FROM unnest($2::text[]) w", [id, wallets]);
});
afterAll(() => { for (const [k, v] of Object.entries(saved)) if (v === undefined) delete process.env[k]; else process.env[k] = v; });

const state = async () => (await pool.query(`SELECT (SELECT coins::int FROM users WHERE id = $1) AS coins, (SELECT COUNT(*)::int FROM coin_transactions WHERE user_id = $1) AS tx,
  (SELECT COUNT(*)::int FROM provider_transactions WHERE user_id = $1) AS ptx, (SELECT COUNT(*)::int FROM payment_requests WHERE user_id = $1 AND status <> 'pending') AS paid`, [id])).rows[0];

test('callback রুট তালিকায় সব প্রোভাইডার আছে', () => {
  const all = callbacks.map((r) => r.path).join(' ');
  for (const p of ['db-slots', 'db-esports', 'panda-sports', 'db-live', 'plexaris', ':provider']) expect(all).toContain(p);
});

test('স্বাক্ষর ছাড়া ও বানানো স্বাক্ষরে কিছুই বদলায় না, ব্যালেন্সও আসে না', async () => {
  const before = await state(); const bad = []; let sent = 0;
  const now = Date.now();
  const base = { user_id: id, userId: id, username: login, userName: login, memberId: login, loginName: login, player: login, token, session_token: token,
    amount: '100', tradeAmount: 10000, transferAmount: 100, tx_id: `S${now}`, transferId: `S${now}`, tradeId: `S${now}`, betId: `S${now}`, round_id: 'r1', tradeType: 2, transferType: 1, bizType: 1,
    currency: 'BDT', merchantCode: 'M1', agent: 'M1', timestamp: now, time: Math.floor(now / 1000), trxID: 'SWEEPTRX', transactionStatus: 'Completed', status: 'Success' };
  for (const r of callbacks) {
    const names = r.path.includes(':provider') ? (r.path.startsWith('/provider') ? ['sweep'] : wallets) : [''];
    for (const name of names) {
      const url = r.path.replace(':provider', name).replace(':action', 'bet').replace(':txId', 'x1');
      const body = { ...base, trxID: `SWEEPTRX${name.toUpperCase()}` };
      for (const sign of [null, 'f'.repeat(32), 'f'.repeat(64)]) {
        const h = sign ? { 'x-signature': sign, signature: sign, 'x-timestamp': String(now), authorization: `Bearer ${sign}` } : {};
        const signed = sign ? { ...body, sign, signature: sign } : body;
        for (const type of ['application/json', 'application/x-www-form-urlencoded']) {
          const req = freshRequest()[r.method.toLowerCase()](url).query(sign ? { agent: 'M1', timestamp: now, sign } : {}).set(h);
          const res = r.method === 'GET' ? await req : await req.set('Content-Type', type).send(type.includes('json') ? JSON.stringify(signed) : new URLSearchParams(signed).toString());
          sent += 1;
          if (`${res.text}`.includes(String(COINS)) || res.status >= 500) bad.push(`${r.method} ${url} → ${res.status} ${String(res.text).slice(0, 80)}`);
        }
      }
    }
  }
  expect(bad).toEqual([]);
  expect(sent).toBeGreaterThan(100);
  expect(await state()).toEqual(before);
});
