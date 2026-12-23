// Panda Sports Single Wallet callbacks over real HTTP + Postgres.
// The provider side is re-implemented here from the API doc ("Dock PC&H5"):
//   Add/Deduct   sig = md5(md5(userName&bizType&merchantCode&transferId&amount&transferType&timestamp)&key)
//   Player Bal   sig = md5(md5(merchantCode&userName&timestamp)&key)
//   Callback Trade (status) has no signature.
const crypto = require('crypto');
// must load at top level: it registers its own beforeAll/afterAll (server lifecycle)
const helpers = require('../helpers/app');

const KEY = 'panda-md5-key';
const MERCHANT = '399659';
const md5 = (s) => crypto.createHash('md5').update(String(s), 'utf8').digest('hex');
const sig = (vals, key = KEY) => md5(`${md5(vals.join('&'))}&${key}`);

let pool;
const created = [];
let seq = 0;
// 19-digit ids, built as strings (never through a JS number)
const tid = () => `90016513466${String(Date.now()).slice(-6)}${String(++seq).padStart(2, '0')}`;

const form = (o) => new URLSearchParams(o).toString();
const post = (path, body) => helpers.freshRequest().post(`/wallet-callback/panda-sports/${path}`)
  .set('Content-Type', 'application/x-www-form-urlencoded').send(typeof body === 'string' ? body : form(body));

function transferBody(userName, { transferId = tid(), amount = '100', transferType = '2', bizType = '1', key = KEY, merchant = MERCHANT } = {}) {
  const timestamp = String(Date.now());
  return {
    transferId,
    body: {
      userName, bizType, merchantCode: merchant, transferId, amount, transferType,
      orderStr: JSON.stringify([{ amount: Number(amount), orderNo: '1366123' }]),
      timestamp, signature: sig([userName, bizType, merchant, transferId, amount, transferType, timestamp], key),
      secondSettleFlag: '1', version: '1'
    }
  };
}
const transfer = (userName, o) => { const t = transferBody(userName, o); return post('transfer', t.body).then((res) => ({ res, transferId: t.transferId })); };
const status = (transferId, s, merchant = MERCHANT) => post('status', {
  merchantCode: merchant, transferId, timestamp: String(Date.now()), status: s, msg: s === '1' ? 'success' : 'fail', orderList: '[]'
});

async function makePlayer(coins = 500) {
  const r = await pool.query(
    `INSERT INTO users (username, phone, password, coins) VALUES ($1,$2,'x',$3) RETURNING id`,
    ['pd_' + Date.now() + Math.random().toString(36).slice(2, 6), '7' + String(Date.now()).slice(-9) + Math.floor(Math.random() * 9), coins]
  );
  const id = r.rows[0].id;
  created.push(id);
  const loginName = `pdt${String(id).padStart(8, '0')}`;
  await pool.query(`INSERT INTO dbg_accounts (provider, user_id, login_name, provider_created) VALUES ('panda-sports', $1, $2, true)`, [id, loginName]);
  return { id, loginName };
}
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins);

beforeAll(async () => {
  Object.assign(process.env, {
    PANDA_SPORTS_API_URL: 'https://sandbox.example.test', PANDA_SPORTS_MERCHANT_CODE: MERCHANT, PANDA_SPORTS_MD5_KEY: KEY
  });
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

describe('Callback Player Bal', () => {
  test('signed request → balance as a 2-dp string', async () => {
    const p = await makePlayer(1234.5);
    const ts = String(Date.now());
    const res = await post('balance', { merchantCode: MERCHANT, userName: p.loginName, timestamp: ts, signature: sig([MERCHANT, p.loginName, ts]) });
    expect(res.status).toBe(200);
    expect(res.body).toMatchObject({ code: '0000', msg: 'success', data: '1234.50', status: true });
  });

  test('bad signature → 1003, unknown player → 2002, wrong merchant → 2001', async () => {
    const p = await makePlayer();
    const ts = String(Date.now());
    expect((await post('balance', { merchantCode: MERCHANT, userName: p.loginName, timestamp: ts, signature: sig([MERCHANT, p.loginName, ts], 'nope') })).body.code).toBe('1003');
    expect((await post('balance', { merchantCode: MERCHANT, userName: 'nobody123', timestamp: ts, signature: sig([MERCHANT, 'nobody123', ts]) })).body.code).toBe('2002');
    expect((await post('balance', { merchantCode: '111111', userName: p.loginName, timestamp: ts, signature: sig(['111111', p.loginName, ts]) })).body.code).toBe('2001');
  });
});

describe('Add/Deduct', () => {
  test('bet deduct (transferType 2) then payout (transferType 1): balance and response follow the doc', async () => {
    const p = await makePlayer(500);
    const bet = await transfer(p.loginName, { amount: '100', transferType: '2', bizType: '1' });
    expect(bet.res.body).toEqual({ code: '0000', msg: 'deduct success', data: { balance: 400 } });
    const win = await transfer(p.loginName, { amount: '250.5', transferType: '1', bizType: '2' });
    expect(win.res.body).toEqual({ code: '0000', msg: 'add success', data: { balance: 650.5 } });
    expect(await coins(p.id)).toBe(650.5);
  });

  test('a retried transferId moves money once and returns the same answer', async () => {
    const p = await makePlayer(300);
    const t = transferBody(p.loginName, { amount: '50' });
    const [a, b] = await Promise.all([post('transfer', t.body), post('transfer', t.body)]);
    const c = await post('transfer', t.body);
    expect(a.body).toEqual(b.body);
    expect(c.body).toEqual(a.body);
    expect(await coins(p.id)).toBe(250);
  });

  test('19-digit transferId is stored exactly', async () => {
    const p = await makePlayer(100);
    const transferId = '9223372036854775801';
    await transfer(p.loginName, { transferId, amount: '1' });
    const r = await pool.query("SELECT provider_tx_id FROM provider_transactions WHERE provider = 'panda_sports' AND user_id = $1", [p.id]);
    expect(r.rows.map((x) => x.provider_tx_id)).toContain(`pt:${transferId}`);
  });

  test('not enough money → 3001 and nothing moves', async () => {
    const p = await makePlayer(20);
    expect((await transfer(p.loginName, { amount: '20.01' })).res.body.code).toBe('3001');
    expect(await coins(p.id)).toBe(20);
  });

  test('bad signature / wrong merchant / bad transferType / bad amount are refused', async () => {
    const p = await makePlayer(100);
    expect((await transfer(p.loginName, { key: 'nope' })).res.body.code).toBe('1003');
    expect((await transfer(p.loginName, { merchant: '111111' })).res.body.code).toBe('2001');
    expect((await transfer(p.loginName, { transferType: '3' })).res.body.code).toBe('6002');
    expect((await transfer(p.loginName, { amount: '-5' })).res.body.code).toBe('6001');
    expect(await coins(p.id)).toBe(100);
  });

  test('banned player cannot bet, but a payout still lands', async () => {
    const p = await makePlayer(100);
    await pool.query('UPDATE users SET is_banned = true WHERE id = $1', [p.id]);
    expect((await transfer(p.loginName, { transferType: '2', bizType: '1', amount: '10' })).res.body.code).toBe('2004');
    expect((await transfer(p.loginName, { transferType: '1', bizType: '2', amount: '10' })).res.body.code).toBe('0000');
    expect(await coins(p.id)).toBe(110);
  });

  test('2nd settlement from the doc: payout +100, rollback −100, payout +50', async () => {
    const p = await makePlayer(0);
    await transfer(p.loginName, { transferType: '1', bizType: '2', amount: '100' });
    await transfer(p.loginName, { transferType: '2', bizType: '5', amount: '100' });
    await transfer(p.loginName, { transferType: '1', bizType: '2', amount: '50' });
    expect(await coins(p.id)).toBe(50);
  });
});

describe('Callback Trade (status)', () => {
  test('status 1 → nothing changes; repeated → still success', async () => {
    const p = await makePlayer(100);
    const { transferId } = await transfer(p.loginName, { amount: '30' });
    expect((await status(transferId, '1')).body.code).toBe('0000');
    expect((await status(transferId, '1')).body.code).toBe('0000');
    expect(await coins(p.id)).toBe(70);
  });

  test('status 0 on a deduct → refunded once', async () => {
    const p = await makePlayer(100);
    const { transferId } = await transfer(p.loginName, { amount: '30' });
    expect((await status(transferId, '0')).body.code).toBe('0000');
    expect((await status(transferId, '0')).body.code).toBe('0000');
    expect(await coins(p.id)).toBe(100);
  });

  test('status 0 on an add → taken back', async () => {
    const p = await makePlayer(100);
    const { transferId } = await transfer(p.loginName, { amount: '40', transferType: '1', bizType: '2' });
    await status(transferId, '0');
    expect(await coins(p.id)).toBe(100);
  });

  test('status 0 before the add/deduct arrived → the late add/deduct is refused', async () => {
    const p = await makePlayer(100);
    const t = transferBody(p.loginName, { amount: '25' });
    expect((await status(t.transferId, '0')).body.code).toBe('0000');
    expect((await post('transfer', t.body)).body.code).toBe('6002');
    expect(await coins(p.id)).toBe(100);
  });

  test('status 0 reversal writes audit log + caller ip, non-digit id refused', async () => {
    const p = await makePlayer(100);
    const { transferId } = await transfer(p.loginName, { amount: '30' });
    expect((await status(transferId, '0')).body.code).toBe('0000');
    expect(await coins(p.id)).toBe(100);
    // লগ উত্তরের পরে আলাদাভাবে লেখা হয়, তাই একটু অপেক্ষা
    let audit;
    for (let i = 0; i < 50; i += 1) {
      audit = await pool.query(
        "SELECT details FROM admin_logs WHERE action_type='PANDA_STATUS_REVERSAL' AND details LIKE $1",
        [`%transferId=${transferId}%`]);
      if (audit.rows.length) break;
      await new Promise((r) => setTimeout(r, 100));
    }
    expect(audit.rows.length).toBeGreaterThanOrEqual(1);
    const raw = await pool.query(
      "SELECT raw_payload FROM provider_transactions WHERE provider='panda_sports' AND provider_tx_id=$1",
      [`pt-status:${transferId}`]);
    expect(raw.rows[0].raw_payload.ip).toBeTruthy();
    expect((await status('abc123', '0')).body.code).toBe('1001');
    // already reversed: idempotent, no double refund
    expect((await status(transferId, '0')).body.code).toBe('0000');
    expect(await coins(p.id)).toBe(100);
  });

  test('status 1 for an unknown transferId → 6004; wrong merchant → 2001', async () => {
    expect((await status(tid(), '1')).body.code).toBe('6004');
    expect((await status(tid(), '1', '111111')).body.code).toBe('2001');
  });
});

describe('provider registered only the base URL (or its own path names)', () => {
  const postBase = (path, body) => helpers.freshRequest().post(`/wallet-callback/panda-sports${path}`)
    .set('Content-Type', 'application/x-www-form-urlencoded').send(form(body));

  test('balance, add/deduct and callback trade all work on the base URL', async () => {
    const p = await makePlayer(300);
    const ts = String(Date.now());
    const bal = await postBase('', { merchantCode: MERCHANT, userName: p.loginName, timestamp: ts, signature: sig([MERCHANT, p.loginName, ts]) });
    expect(bal.body).toMatchObject({ code: '0000', data: '300.00' });
    const t = transferBody(p.loginName, { amount: '50', transferType: '2', bizType: '1' });
    const bet = await postBase('', t.body);
    expect(bet.body).toEqual({ code: '0000', msg: 'deduct success', data: { balance: 250 } });
    const st = await postBase('', { merchantCode: MERCHANT, transferId: t.transferId, timestamp: String(Date.now()), status: '0', msg: 'fail', orderList: '[]' });
    expect(st.body.code).toBe('0000');
    expect(await coins(p.id)).toBe(300);
  });

  test('an unknown path name is routed by the body too; an empty body is refused', async () => {
    const p = await makePlayer(120);
    const ts = String(Date.now());
    const bal = await postBase('/callbackPlayerBal', { merchantCode: MERCHANT, userName: p.loginName, timestamp: ts, signature: sig([MERCHANT, p.loginName, ts]) });
    expect(bal.body).toMatchObject({ code: '0000', data: '120.00' });
    const empty = await postBase('', {});
    expect(empty.body.code).toBe('1001');
  });
});

describe('IP allow-list', () => {
  test('a caller outside WALLET_ALLOWED_IPS gets 403 before any handler runs', async () => {
    const res = await helpers.freshRequest().post('/wallet-callback/panda-sports/balance')
      .set('X-Forwarded-For', '198.51.100.9').type('form').send('merchantCode=399659');
    expect(res.status).toBe(403);
  });
});

describe('launch in Single Wallet mode', () => {
  test('opens the game without moving any money, even when a deposit is asked for', async () => {
    const dbGaming = require('../../services/dbGaming');
    const r = await pool.query(
      `INSERT INTO users (username, phone, password, coins) VALUES ($1,$2,'x',500) RETURNING id`,
      ['pl_' + Date.now(), '8' + String(Date.now()).slice(-9) + '1']
    );
    const id = r.rows[0].id;
    created.push(id);
    const ops = [];
    const callImpl = async (cfg, op) => {
      ops.push(op);
      return op === 'login' ? { ok: true, data: { url: 'https://sports.example/lobby?t=1' }, raw: {} } : { ok: true, data: {}, raw: {} };
    };
    const out = await dbGaming.launchGame('panda-sports', id, { depositAmount: 200, callImpl });
    expect(out.url).toBe('https://sports.example/lobby?t=1');
    expect(out.transfer).toBeNull();
    expect(ops).not.toContain('deposit');
    expect(await coins(id)).toBe(500);
    expect((await dbGaming.sweep('panda-sports', id, { callImpl })).swept).toBe(0);
    expect(ops).not.toContain('withdraw');
  });
});
