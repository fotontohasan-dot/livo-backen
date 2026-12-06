// DB eSports Single Wallet callbacks over real HTTP + Postgres.
// Provider side re-implemented from the doc (§2.3): sign = md5(sorted k=v& of all params + key), lowercase.
const crypto = require('crypto');
// must load at top level: it registers its own beforeAll/afterAll (server lifecycle)
const helpers = require('../helpers/app');

const KEY = '34d97ae4ef4ff618506870b2c2a2e9ca';
const MERCHANT = '376523290039260';
const md5 = (s) => crypto.createHash('md5').update(String(s), 'utf8').digest('hex');
const sign = (params, key = KEY) => md5(Object.keys({ ...params, key }).sort().map((k) => `${k}=${{ ...params, key }[k]}`).join('&'));

let pool;
const created = [];
let seq = 0;
const orderId = () => `2797483417${String(Date.now()).slice(-8)}${String(++seq).padStart(3, '0')}`; // 21 digits

const post = (path, params, { asQuery = false, key = KEY } = {}) => {
  const signed = { ...params, sign: sign(params, key) };
  const qs = new URLSearchParams(signed).toString();
  const req = helpers.freshRequest().post(`/wallet-callback/db-esports/${path}${asQuery ? `?${qs}` : ''}`);
  return asQuery ? req.send('') : req.set('Content-Type', 'application/x-www-form-urlencoded').send(qs);
};
const time = () => String(Math.floor(Date.now() / 1000));
const transfer = (username, o = {}) => {
  const params = { username, type: o.type || '1', amount: o.amount || '10', merOrderId: o.id || orderId(), time: time(), currency_code: '44' };
  return post('transfer', params, o).then((res) => ({ res, id: params.merOrderId, params }));
};

async function makePlayer(coins = 500) {
  const r = await pool.query(
    `INSERT INTO users (username, phone, password, coins) VALUES ($1,$2,'x',$3) RETURNING id`,
    ['es_' + Date.now() + Math.random().toString(36).slice(2, 6), '5' + String(Date.now()).slice(-9) + Math.floor(Math.random() * 9), coins]
  );
  const id = r.rows[0].id;
  created.push(id);
  const username = `est${String(id).padStart(8, '0')}`;
  await pool.query(`INSERT INTO dbg_accounts (provider, user_id, login_name, provider_created) VALUES ('db-esports', $1, $2, true)`, [id, username]);
  return { id, username };
}
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins);

beforeAll(async () => {
  Object.assign(process.env, { DB_ESPORTS_API_URL: 'https://esports.example.test', DB_ESPORTS_MERCHANT_CODE: MERCHANT, DB_ESPORTS_SECRET_KEY: KEY });
  ({ pool } = require('../../db'));
});

afterAll(async () => {
  for (const id of created) {
    for (const sql of ['DELETE FROM provider_transactions WHERE user_id = $1', 'DELETE FROM dbg_accounts WHERE user_id = $1',
      'DELETE FROM coin_transactions WHERE user_id = $1', 'DELETE FROM users WHERE id = $1']) {
      await pool.query(sql, [id]).catch(() => {});
    }
  }
});

test('doc §2.3 worked example: our signer gives the documented sign', () => {
  const { signParams } = require('../../services/dbGaming/esportsSeamless');
  expect(signParams({ amount: '10', merOrderId: '279748341717647995961', merchant: MERCHANT, time: '1685168956', type: '1', username: 'test001' }, KEY))
    .toBe('e84ef8ea90c278de834acaa352337885');
});

describe('balance', () => {
  test('signed (form body or query string) → balance rounded down to 2 dp', async () => {
    const p = await makePlayer(123.2);
    const a = await post('balance', { username: p.username, time: time() });
    expect(a.body).toEqual({ status: 'true', data: 123.2, message: 'success' });
    const b = await post('balance', { username: p.username, time: time() }, { asQuery: true });
    expect(b.body.status).toBe('true');
  });

  test('wrong key / missing sign / unknown user → status false', async () => {
    const p = await makePlayer();
    expect((await post('balance', { username: p.username, time: time() }, { key: 'nope' })).body).toMatchObject({ status: 'false', message: 'wrong signature' });
    const noSign = await helpers.freshRequest().post('/wallet-callback/db-esports/balance').type('form').send(`username=${p.username}&time=1`);
    expect(noSign.body).toMatchObject({ status: 'false', message: 'missing sign' });
    expect((await post('balance', { username: 'nobody99', time: time() })).body.status).toBe('false');
  });
});

describe('transfer', () => {
  test('type 1 deducts, type 2 adds; response follows the doc', async () => {
    const p = await makePlayer(500);
    const bet = await transfer(p.username, { type: '1', amount: '100' });
    expect(bet.res.body).toEqual({ status: 'true', code: 0, message: '', retry: 0, account_balance: 400 });
    const win = await transfer(p.username, { type: '2', amount: '250.5' });
    expect(win.res.body.account_balance).toBe(650.5);
    expect(await coins(p.id)).toBe(650.5);
  });

  test('3-dp amounts: a deduct rounds up, an add rounds down', async () => {
    const p = await makePlayer(100);
    await transfer(p.username, { type: '1', amount: '10.001' });
    expect(await coins(p.id)).toBe(89.99);
    await transfer(p.username, { type: '2', amount: '0.019' });
    expect(await coins(p.id)).toBe(90);
  });

  test('a repeated merOrderId moves money once (also in parallel) and returns the same answer', async () => {
    const p = await makePlayer(300);
    const id = orderId();
    const [a, b] = await Promise.all([transfer(p.username, { id, amount: '50' }), transfer(p.username, { id, amount: '50' })]);
    const c = await transfer(p.username, { id, amount: '50' });
    expect(a.res.body).toEqual(b.res.body);
    expect(c.res.body).toEqual(a.res.body);
    expect(await coins(p.id)).toBe(250);
  });

  test('long merOrderId is stored exactly', async () => {
    const p = await makePlayer(100);
    const id = '27974834171764799596112345678901';
    await transfer(p.username, { id, amount: '1' });
    const r = await pool.query("SELECT provider_tx_id FROM provider_transactions WHERE provider = 'db_esports' AND user_id = $1", [p.id]);
    expect(r.rows.map((x) => x.provider_tx_id)).toContain(`es:${id}`);
  });

  test('not enough money → code 600, nothing moves', async () => {
    const p = await makePlayer(20);
    const { res } = await transfer(p.username, { amount: '20.01' });
    expect(res.body).toMatchObject({ status: 'false', code: 600, account_balance: 0 });
    expect(await coins(p.id)).toBe(20);
  });

  test('unknown user → 601; wrong sign → 101; bad type / amount refused', async () => {
    const p = await makePlayer(100);
    expect((await transfer('nobody99')).res.body.code).toBe(601);
    expect((await transfer(p.username, { key: 'nope' })).res.body.code).toBe(101);
    expect((await transfer(p.username, { type: '3' })).res.body.status).toBe('false');
    expect((await transfer(p.username, { amount: '-1' })).res.body.status).toBe('false');
    expect(await coins(p.id)).toBe(100);
  });

  test('banned player cannot bet, but money can still be paid back', async () => {
    const p = await makePlayer(100);
    await pool.query('UPDATE users SET is_banned = true WHERE id = $1', [p.id]);
    expect((await transfer(p.username, { type: '1' })).res.body.status).toBe('false');
    expect((await transfer(p.username, { type: '2', amount: '5' })).res.body.status).toBe('true');
    expect(await coins(p.id)).toBe(105);
  });
});

test('caller outside the DB eSports IP list → 403', async () => {
  const res = await helpers.freshRequest().post('/wallet-callback/db-esports/balance').set('X-Forwarded-For', '16.163.151.167').send('');
  expect(res.status).toBe(403);
});
