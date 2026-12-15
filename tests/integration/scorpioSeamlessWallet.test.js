// Scorpio Play Seamless Wallet over real HTTP + Postgres.
// Scorpio side re-implemented from its doc: POST JSON to /wallet-callback/plexaris,
// X-Request-Signature = Base64(HMAC-SHA512(API_TOKEN, values of sorted keys joined by ",")).
const crypto = require('crypto');
// must load at top level: it registers its own beforeAll/afterAll (server lifecycle)
const helpers = require('../helpers/app');

const TOKEN = 'ed45553e-1702-4342-a70d-09bf7ff7f568';
const sig = (body, token = TOKEN) => {
  const data = Object.keys(body).sort().map((k) => String(body[k])).join(',');
  return crypto.createHmac('sha512', token).update(data).digest('base64');
};

let pool;
const created = [];
let seq = 0;
const tid = () => `SP${Date.now()}${String(++seq).padStart(4, '0')}`;

async function post(body, { token = TOKEN, signature, raw } = {}) {
  const req = helpers.freshRequest().post('/wallet-callback/plexaris')
    .set('Content-Type', 'application/json')
    .set('X-Request-Signature', signature || sig(body, token));
  const res = await req.send(raw || JSON.stringify(body));
  expect(res.status).toBe(200);
  return res.body;
}
const base = (playerId, o = {}) => ({
  transactionId: o.tx || tid(), playerId, roundId: o.round || 'R1', providerId: 1, providerName: 'Pragmatic Play',
  gameCode: 'vswaysdogs', gameName: 'The Dog House Megaways', currency: 'BDT', amount: o.amount,
  isRoundFinished: false, isCall: false, timestamp: Date.now()
});
const bet = (p, o) => post({ command: 'bet', ...base(p, o) });
const win = (p, o) => post({ command: 'win', ...base(p, o) });
const cancel = (p, ref, o = {}) => {
  const b = { command: 'cancel', ...base(p, o), referenceId: ref };
  delete b.isRoundFinished; delete b.isCall;
  return post(b);
};

async function makePlayer(coins = 500) {
  const r = await pool.query(
    `INSERT INTO users (username, phone, password, coins) VALUES ($1,$2,'x',$3) RETURNING id`,
    ['sc_' + Date.now() + Math.random().toString(36).slice(2, 6), '5' + String(Date.now()).slice(-9) + Math.floor(Math.random() * 9), coins]
  );
  const id = r.rows[0].id;
  created.push(id);
  return { id, playerId: `b420u${id}` };
}
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins);

beforeAll(async () => {
  Object.assign(process.env, { SCORPIO_API_URL: 'https://api.scorpio.example.test', SCORPIO_API_TOKEN: TOKEN });
  ({ pool } = require('../../db'));
});

afterAll(async () => {
  for (const id of created) {
    for (const sql of ['DELETE FROM provider_transactions WHERE user_id = $1', 'DELETE FROM coin_transactions WHERE user_id = $1', 'DELETE FROM users WHERE id = $1']) {
      await pool.query(sql, [id]).catch(() => {});
    }
  }
});

describe('balance', () => {
  test('returns the main wallet balance', async () => {
    const p = await makePlayer(1501.52);
    const r = await post({ command: 'balance', playerId: p.playerId, currency: 'BDT', timestamp: Date.now() });
    expect(r).toEqual({ balance: 1501.52, statusCode: 'OK' });
  });
  test('unknown player → ERR_INVALID_PLAYER_ID; wrong currency → ERR_INVALID_ACCOUNT', async () => {
    expect((await post({ command: 'balance', playerId: 'b420u999999999', currency: 'BDT', timestamp: 1 })).statusCode).toBe('ERR_INVALID_PLAYER_ID');
    expect((await post({ command: 'balance', playerId: 'someone', currency: 'BDT', timestamp: 1 })).statusCode).toBe('ERR_INVALID_PLAYER_ID');
    const p = await makePlayer();
    expect((await post({ command: 'balance', playerId: p.playerId, currency: 'EUR', timestamp: 1 })).statusCode).toBe('ERR_INVALID_ACCOUNT');
  });
  test('bad signature → ERR_INTEGRITY_CHECK_FAILED, still HTTP 200', async () => {
    const p = await makePlayer();
    const body = { command: 'balance', playerId: p.playerId, currency: 'BDT', timestamp: 1 };
    expect((await post(body, { token: 'wrong-token' })).statusCode).toBe('ERR_INTEGRITY_CHECK_FAILED');
    expect((await post(body, { signature: 'x' })).statusCode).toBe('ERR_INTEGRITY_CHECK_FAILED');
  });
  test('decimal written as 10.50 is accepted when signed as written', async () => {
    const p = await makePlayer(100);
    const tx = tid();
    const raw = `{"command":"bet","transactionId":"${tx}","playerId":"${p.playerId}","roundId":"R9","providerId":1,"providerName":"PP","gameCode":"g","gameName":"G","currency":"BDT","amount":10.50,"isRoundFinished":true,"isCall":false,"timestamp":1}`;
    const keys = ['amount', 'command', 'currency', 'gameCode', 'gameName', 'isCall', 'isRoundFinished', 'playerId', 'providerId', 'providerName', 'roundId', 'timestamp', 'transactionId'];
    const vals = { amount: '10.50', command: 'bet', currency: 'BDT', gameCode: 'g', gameName: 'G', isCall: 'false', isRoundFinished: 'true', playerId: p.playerId, providerId: '1', providerName: 'PP', roundId: 'R9', timestamp: '1', transactionId: tx };
    const signature = crypto.createHmac('sha512', TOKEN).update(keys.map((k) => vals[k]).join(',')).digest('base64');
    const r = await post(null, { raw, signature });
    expect(r).toEqual({ balance: 89.5, statusCode: 'OK' });
  });
});

describe('bet / win', () => {
  test('bet debits, win credits, both idempotent', async () => {
    const p = await makePlayer(500);
    const b = { command: 'bet', ...base(p.playerId, { amount: 10 }) };
    expect(await post(b)).toEqual({ balance: 490, statusCode: 'OK' });
    expect(await post(b)).toEqual({ balance: 490, statusCode: 'OK' });
    const w = { command: 'win', ...base(p.playerId, { amount: 100 }) };
    expect(await post(w)).toEqual({ balance: 590, statusCode: 'OK' });
    expect(await post(w)).toEqual({ balance: 590, statusCode: 'OK' });
    expect(await coins(p.id)).toBe(590);
  });
  test('parallel copies of the same bet move money once', async () => {
    const p = await makePlayer(100);
    const b = { command: 'bet', ...base(p.playerId, { amount: 7 }) };
    const rs = await Promise.all([post(b), post(b), post(b)]);
    for (const r of rs) expect(r.statusCode).toBe('OK');
    expect(await coins(p.id)).toBe(93);
  });
  test('not enough money → ERR_NOT_ENOUGH_MONEY with balance, nothing moved', async () => {
    const p = await makePlayer(5);
    expect(await bet(p.playerId, { amount: 10 })).toEqual({ balance: 5, statusCode: 'ERR_NOT_ENOUGH_MONEY' });
    expect(await coins(p.id)).toBe(5);
  });
  test('banned player cannot bet but still gets a win', async () => {
    const p = await makePlayer(50);
    await pool.query('UPDATE users SET is_banned = true WHERE id = $1', [p.id]);
    expect((await bet(p.playerId, { amount: 1 })).statusCode).toBe('ERR_NOT_AUTHENTICATED');
    expect(await win(p.playerId, { amount: 5 })).toEqual({ balance: 55, statusCode: 'OK' });
  });
});

describe('cancel', () => {
  test('refunds the referenced bet once; a repeated or second cancel → ERR_TRANSACTION_ROLLED_BACK', async () => {
    const p = await makePlayer(100);
    const tx = tid();
    await bet(p.playerId, { amount: 30, tx });
    const c1 = tid();
    expect(await cancel(p.playerId, tx, { amount: 30, tx: c1 })).toEqual({ balance: 100, statusCode: 'OK' });
    expect(await cancel(p.playerId, tx, { amount: 30, tx: c1 })).toEqual({ balance: 100, statusCode: 'ERR_TRANSACTION_ROLLED_BACK' });
    expect(await cancel(p.playerId, tx, { amount: 30 })).toEqual({ balance: 100, statusCode: 'ERR_TRANSACTION_ROLLED_BACK' });
    expect(await coins(p.id)).toBe(100);
  });
  test('cancel for an unknown bet → ERR_TRANSACTION_DOES_NOT_EXIST; that bet arriving late is refused', async () => {
    const p = await makePlayer(100);
    const tx = tid();
    expect((await cancel(p.playerId, tx, { amount: 10 })).statusCode).toBe('ERR_TRANSACTION_DOES_NOT_EXIST');
    expect((await bet(p.playerId, { amount: 10, tx })).statusCode).toBe('ERR_UNKNOWN');
    expect(await coins(p.id)).toBe(100);
  });
});

describe('Seamless Test (back office) cases', () => {
  test('a win and a cancel may share one transactionId (as in the test samples)', async () => {
    const p = await makePlayer(100.5);
    const betTx = tid();
    const shared = tid();
    expect(await bet(p.playerId, { amount: 10, tx: betTx })).toEqual({ balance: 90.5, statusCode: 'OK' });
    expect(await win(p.playerId, { amount: 100, tx: shared })).toEqual({ balance: 190.5, statusCode: 'OK' });
    expect(await cancel(p.playerId, betTx, { amount: 10, tx: shared })).toEqual({ balance: 200.5, statusCode: 'OK' });
    expect(await coins(p.id)).toBe(200.5);
  });
  test('a repeated bet answers with the balance of the first answer', async () => {
    const p = await makePlayer(100.5);
    const b = { command: 'bet', ...base(p.playerId, { amount: 10 }) };
    expect(await post(b)).toEqual({ balance: 90.5, statusCode: 'OK' });
    await win(p.playerId, { amount: 5 });
    expect(await post(b)).toEqual({ balance: 90.5, statusCode: 'OK' });
    expect(await coins(p.id)).toBe(95.5);
  });
  test('balance: blocked player → ERR_NOT_AUTHENTICATED (checked before currency)', async () => {
    const p = await makePlayer(10);
    await pool.query('UPDATE users SET is_banned = true WHERE id = $1', [p.id]);
    expect((await post({ command: 'balance', playerId: p.playerId, currency: 'EUR', timestamp: 1 })).statusCode).toBe('ERR_NOT_AUTHENTICATED');
  });
  test('cancel: unknown referenceId → ERR_TRANSACTION_DOES_NOT_EXIST; bad signature → ERR_INTEGRITY_CHECK_FAILED', async () => {
    const p = await makePlayer(10);
    expect((await cancel(p.playerId, tid(), { amount: 1 })).statusCode).toBe('ERR_TRANSACTION_DOES_NOT_EXIST');
    const b = { command: 'cancel', ...base(p.playerId, { amount: 1 }), referenceId: tid() };
    expect((await post(b, { token: 'wrong' })).statusCode).toBe('ERR_INTEGRITY_CHECK_FAILED');
  });
});

describe('isolation from DB providers', () => {
  test('rows are written under provider "scorpio" only', async () => {
    const p = await makePlayer(20);
    await bet(p.playerId, { amount: 2 });
    const r = await pool.query('SELECT DISTINCT provider FROM provider_transactions WHERE user_id = $1', [p.id]);
    expect(r.rows.map((x) => x.provider)).toEqual(['scorpio']);
  });
});
