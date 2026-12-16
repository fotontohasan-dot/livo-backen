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
  // doc: time in MILLISECONDS on this callback
  const params = { username, type: o.type || '1', amount: o.amount || '10', merOrderId: o.id || orderId(), time: String(Date.now()), currency_code: '44' };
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

  test('balance parameters sent to the transfer URL → balance answer, no money moves', async () => {
    const p = await makePlayer(77.5);
    const r = await post('transfer', { username: p.username, time: String(Date.now()) });
    expect(r.body).toEqual({ status: 'true', data: 77.5, message: 'success' });
    const u = await pool.query('SELECT coins FROM users WHERE id = $1', [p.id]);
    expect(Number(u.rows[0].coins)).toBe(77.5);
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
  test('all five doc types: 1 bet −, 2 settle +, 3 rollback −, 8 other −, 9 other +', async () => {
    const p = await makePlayer(100);
    await transfer(p.username, { type: '1', amount: '10' });   // 90
    await transfer(p.username, { type: '2', amount: '30' });   // 120
    await transfer(p.username, { type: '3', amount: '20' });   // 100
    await transfer(p.username, { type: '8', amount: '5' });    // 95
    await transfer(p.username, { type: '9', amount: '7.5' });  // 102.5
    expect(await coins(p.id)).toBe(102.5);
  });

  test('type 1 deducts, type 2 adds; response follows the doc', async () => {
    const p = await makePlayer(500);
    const bet = await transfer(p.username, { type: '1', amount: '100' });
    expect(bet.res.body).toEqual({ status: 'true', code: 0, message: '', retry: 0, account_balance: 400 });
    const win = await transfer(p.username, { type: '2', amount: '250.5' });
    expect(win.res.body.account_balance).toBe(650.5);
    expect(await coins(p.id)).toBe(650.5);
  });

  test('0.001 is the smallest amount the doc allows', async () => {
    const p = await makePlayer(10);
    expect((await transfer(p.username, { type: '2', amount: '0.001' })).res.body.status).toBe('true');
    expect((await transfer(p.username, { type: '2', amount: '0.0001' })).res.body.status).toBe('false');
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
    expect((await transfer(p.username, { type: '4' })).res.body.status).toBe('false');
    expect((await transfer(p.username, { id: '12345' })).res.body.status).toBe('false'); // < 12 digits
    expect((await transfer(p.username, { amount: '-1' })).res.body.status).toBe('false');
    expect(await coins(p.id)).toBe(100);
  });

  test('banned player cannot bet, but a rollback (type 3) can still be taken back', async () => {
    const p = await makePlayer(100);
    await pool.query('UPDATE users SET is_banned = true WHERE id = $1', [p.id]);
    expect((await transfer(p.username, { type: '3', amount: '5' })).res.body.status).toBe('true');
    expect(await coins(p.id)).toBe(95);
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

describe('outbound API (doc: register / login / pull)', () => {
  const { readConfig } = require('../../services/dbGaming/config');
  const client = require('../../services/dbGaming/client');
  const cfgOf = () => readConfig('db-esports', { DB_ESPORTS_API_URL: 'https://api.x', DB_ESPORTS_DATA_URL: 'https://pull.x', DB_ESPORTS_MERCHANT_CODE: MERCHANT, DB_ESPORTS_SECRET_KEY: KEY });

  test('register: GET with exactly the documented fields, signed per §2.3', () => {
    const req = client.buildRequest(cfgOf(), 'register', { account: 'jinxi03', password: 'Pass1234', currency: '44', timestamp: 1640346539 });
    expect(req.method).toBe('GET');
    const u = new URL(req.url);
    expect(u.pathname).toBe('/api/member/register');
    const q = Object.fromEntries(u.searchParams);
    expect(Object.keys(q).sort()).toEqual(['currency_code', 'merchant', 'password', 'sign', 'tester', 'time', 'username']);
    expect(q).toMatchObject({ username: 'jinxi03', currency_code: '44', tester: '0', merchant: MERCHANT, time: '1640346539' });
    const { sign, ...rest } = q;
    expect(sign).toBe(sign_(rest));
  });

  test('login: /api/v2/member/login, client_ip as a long, no extra fields; pc / h5 URL by device', () => {
    const req = client.buildRequest(cfgOf(), 'login', { account: 'u1', password: 'p', lang: 'en', ip: '103.112.33.18', device: '1', currency: '44', returnUrl: 'x', timestamp: 1 });
    const u = new URL(req.url);
    expect(u.pathname).toBe('/api/v2/member/login');
    const q = Object.fromEntries(u.searchParams);
    expect(Object.keys(q).sort()).toEqual(['client_ip', 'lang', 'merchant', 'password', 'sign', 'time', 'username']);
    expect(q.client_ip).toBe(String(103 * 2 ** 24 + 112 * 2 ** 16 + 33 * 256 + 18));
    const data = { h5: 'https://h5.example/?token=1', pc: 'https://pc.example/?token=1', token: '1' };
    expect(client.extractLaunchUrl(data, { mobile: true })).toBe('https://h5.example/?token=1');
    expect(client.extractLaunchUrl(data, { mobile: false })).toBe('https://pc.example/?token=1');
  });

  test('responses: {status:"true"} ok; "already registered" is recognised as exists', () => {
    const c = cfgOf();
    expect(client.interpret(c, 'register', { status: 'true', data: 'succeed' }).ok).toBe(true);
    const r = client.interpret(c, 'register', { status: 'false', data: 'the username is already registered' });
    expect(r.ok).toBe(false);
    expect(c.existsCodes).toContain(r.code);
  });

  test('pull sign: doc example md5, interference at 0 / 9 / 17 / end', () => {
    const pull = require('../../services/dbGaming/esportsPull');
    const hex = pull.pullMd5({ agency: 'false', currency_code: 0, end_time: 1685170740, last_order_id: 0, merchant: 376523290039260, page_size: 1000, start_time: 1685168940 }, KEY);
    expect(hex).toBe('a68297eba3b670404d8ff6a3f89726dd');
    expect(pull.withInterference(hex, () => 'pm')).toBe('pma68297ebapm3b670404pmd8ff6a3f89726ddpm');
  });

  test('bet sync: pages by last_order_id, keeps 18-digit ids exact, settled bets ready for effects', async () => {
    const p = await makePlayer(0);
    const w = require('../../workers/dbGamingSync');
    Object.assign(process.env, { DB_ESPORTS_DATA_URL: 'https://pull.x', DB_ESPORTS_SYNC_INITIAL_LOOKBACK_MS: String(40 * 60 * 1000) });
    await pool.query("DELETE FROM dbg_sync_state WHERE provider IN ('db-esports','db-esports:ticket')");
    const urls = [];
    const fetchImpl = async (url) => {
      urls.push(url);
      const u = new URL(url);
      const isTicket = u.pathname === '/pull/ticketOrder/query';
      const body = isTicket
        ? `{"status":"true","data":"success","lastOrderID":0,"ticketOrder":[{"order_id":1609760262758334480,"member_account":"${p.username}","game_id":10158428472914228,"bet_amount":5,"win_amount":0,"bet_status":6,"bet_time":1672633131000,"settle_time":1672633136}]}`
        : `{"status":"true","data":"success","lastOrderID":0,"bet":[{"id":343694503144376512,"member_account":"${p.username}","game_id":257289795134339,"bet_amount":100,"win_amount":124.3,"bet_status":5,"bet_time":1610350107500,"settle_time":1604149113,"update_time":1604149113},{"id":343694503144376513,"member_account":"${p.username}","bet_amount":50,"win_amount":0,"bet_status":4}]}`;
      return { ok: true, status: 200, text: async () => body };
    };
    const { readConfig: rc } = require('../../services/dbGaming/config');
    const out = await w.syncEsports(rc('db-esports'), { fetchImpl, pageDelayMs: 0 });
    expect(out.error).toBeUndefined();
    expect(urls.some((x) => x.includes('/v2/pull/order/queryScroll'))).toBe(true);
    expect(new URL(urls[0]).searchParams.get('sign')).toHaveLength(40);
    const rows = (await pool.query("SELECT bet_id, user_id, valid_bet_amount, payout_amount, net_amount, is_settled, is_void FROM dbg_bet_records WHERE provider = 'db-esports' AND login_name = $1 ORDER BY bet_id", [p.username])).rows;
    expect(rows.map((r) => r.bet_id)).toEqual(['343694503144376512', '343694503144376513', 't:1609760262758334480']);
    expect(rows[0]).toMatchObject({ user_id: p.id, is_settled: true, is_void: false });
    expect(Number(rows[0].net_amount)).toBe(24.3);
    expect(rows[1].is_void).toBe(true);
    await pool.query("DELETE FROM dbg_bet_records WHERE provider = 'db-esports' AND login_name = $1", [p.username]);
  });
});

function sign_(params) { return sign(params); }
