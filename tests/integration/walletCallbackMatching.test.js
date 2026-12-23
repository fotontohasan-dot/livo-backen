// চার ওয়ালেটের কলব্যাক — আসল ডাটাবেজে মিল, একবারই জমা, একই paymentId একবার।
jest.mock('express-rate-limit', () => {
  const real = jest.requireActual('express-rate-limit');
  const off = () => (req, res, next) => next();
  return Object.assign(off, real, { rateLimit: off, default: off });
});
process.env.FIREWALL_URL_SCAN = 'false';
const crypto = require('crypto');
const { pool } = require('../../db');
const { freshRequest, uniqueUsername, uniquePhone } = require('../helpers/app');
// আগে একটা অনুমোদিত ডিপোজিট রাখা হয়, যাতে প্রথম-ডিপোজিট বোনাস জমার হিসাবে না মেশে
async function createUser(coins) {
  const id = (await pool.query("INSERT INTO users (username, phone, password, coins) VALUES ($1,$2,'x',$3) RETURNING id", [uniqueUsername('wc'), uniquePhone(), coins])).rows[0].id;
  await pool.query("INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, status) VALUES ($1,'deposit','bank',1000,$2,'approved')", [id, 'WC' + uniq()]);
  return id;
}
const keys = crypto.generateKeyPairSync('rsa', { modulusLength: 2048 });
const SECRET = crypto.randomBytes(24).toString('hex');
const W = {
  bkash: { trx: 'trxID', pay: 'customerMsisdn', id: 'paymentID', st: ['transactionStatus', 'Completed'], h: 'x-bkash-signature' },
  nagad: { trx: 'issuerPaymentRefNo', pay: 'clientMobileNo', id: 'paymentRefId', st: ['status', 'Success'], h: 'x-nd-signature' },
  rocket: { trx: 'txnId', pay: 'sender', id: 'reference', st: ['status', 'Success'], h: 'x-rocket-signature' },
  upay: { trx: 'transactionId', pay: 'sender', id: 'merchantTxnId', st: ['status', 'Success'], h: 'x-upay-signature' }
};
const uniq = () => crypto.randomBytes(8).toString('hex').toUpperCase();
const saved = { ...process.env };
beforeAll(() => {
  for (const w of ['BKASH', 'ROCKET', 'UPAY']) process.env[`WALLET_CALLBACK_${w}_SECRET`] = SECRET;
  process.env.WALLET_CALLBACK_NAGAD_PUBLIC_KEY = keys.publicKey.export({ type: 'spki', format: 'pem' });
});
afterAll(() => { process.env = saved; });

async function deposit(w, over = {}) {
  const userId = await createUser(0);
  const trx = uniq();
  const id = (await pool.query(`INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, account_number, status) VALUES ($1,'deposit',$2,500,$3,'01711111111','pending') RETURNING id`, [userId, w, trx])).rows[0].id;
  const c = W[w];
  return { userId, id, body: { [c.trx]: trx, amount: '500.00', currency: 'BDT', [c.pay]: '8801711111111', [c.id]: `PAY-${trx}`, [c.st[0]]: c.st[1], ...over } };
}
function send(w, body) {
  const raw = JSON.stringify(body);
  const sig = w === 'nagad' ? crypto.createSign('RSA-SHA256').update(raw).sign(keys.privateKey, 'base64') : crypto.createHmac('sha256', SECRET).update(raw).digest('hex');
  return freshRequest().post(`/wallet-callback/${w}`).set('Content-Type', 'application/json').set(W[w].h, sig).send(raw);
}
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id=$1', [id])).rows[0].coins);
const status = async (id) => (await pool.query('SELECT status FROM payment_requests WHERE id=$1', [id])).rows[0].status;

describe.each(Object.keys(W))('%s', (w) => {
  test('১০০টা একসাথে একই কলব্যাক → ঠিক একবার জমা', async () => {
    const d = await deposit(w);
    const out = (await Promise.all(Array.from({ length: 100 }, () => send(w, d.body)))).map((r) => r.body.outcome);
    expect(out.filter((o) => o === 'credited')).toHaveLength(1);
    expect(out.filter((o) => o === 'already_processed')).toHaveLength(99);
    expect(await coins(d.userId)).toBe(500);
    expect((await send(w, d.body)).body.outcome).toBe('already_processed'); // পরে আবার পাঠালে
    expect(await coins(d.userId)).toBe(500);
  });
  test.each([['amount', '500.01', 'amount_mismatch'], ['currency', 'USD', 'amount_mismatch'], ['pay', '01799999999', 'payer_mismatch'], ['pay', undefined, 'missing_fields'], ['id', undefined, 'missing_fields'], ['currency', undefined, 'missing_fields'], ['trx', 'UNKNOWN999', 'unmatched']])('%s=%s → %s, টাকা নড়ে না', async (f, v, outcome) => {
    const d = await deposit(w);
    const r = await send(w, { ...d.body, [W[w][f] || f]: v });
    expect(r.body).toEqual({ success: true, outcome });
    expect([await coins(d.userId), await status(d.id)]).toEqual([0, 'pending']);
  });
  test('একই paymentId দিয়ে একসাথে দুই ডিপোজিট → একটাই জমা', async () => {
    const shared = `PAY-${uniq()}`;
    const [a, b] = [await deposit(w, { [W[w].id]: shared }), await deposit(w, { [W[w].id]: shared })];
    const out = (await Promise.all([send(w, a.body), send(w, b.body)])).map((r) => r.body.outcome).sort();
    expect(out).toEqual(['already_processed', 'credited']);
    expect(await coins(a.userId) + await coins(b.userId)).toBe(500);
  });
  test('অন্য ওয়ালেটের ডিপোজিট এই ওয়ালেটের কলব্যাকে মেলে না', async () => {
    const other = w === 'bkash' ? 'upay' : 'bkash';
    const d = await deposit(other);
    const trx = d.body[W[other].trx];
    const r = await send(w, { [W[w].trx]: trx, amount: '500.00', currency: 'BDT', [W[w].pay]: '01711111111', [W[w].id]: 'PAY-X' + trx, [W[w].st[0]]: W[w].st[1] });
    expect(r.body.outcome).toBe('unmatched');
    expect(await coins(d.userId)).toBe(0);
  });
});
test('ডাটাবেজে TrxID ও paymentId-র unique index আছে', async () => {
  const r = await pool.query(`SELECT indexname FROM pg_indexes WHERE tablename='payment_requests' AND indexdef LIKE 'CREATE UNIQUE%'`);
  expect(r.rows.map((x) => x.indexname)).toEqual(expect.arrayContaining(['idx_pr_deposit_trxid_global_unique', 'idx_pr_wallet_payment_unique']));
});
