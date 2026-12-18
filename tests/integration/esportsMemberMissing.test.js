// A player registered on DB eSports' TEST merchant has provider_created = true. After switching
// to the PRODUCTION merchant that player does not exist there: login answers "username not exist".
// Launch must register the player again and retry the login once.
const { DbgApiError } = require('../../services/dbGaming/client');

let pool; let dbGaming; let wallet;
const created = [];

beforeAll(async () => {
  Object.assign(process.env, { DB_ESPORTS_API_URL: 'https://esports.example.test', DB_ESPORTS_MERCHANT_CODE: '1797579434464', DB_ESPORTS_SECRET_KEY: 'k' });
  ({ pool } = require('../../db'));
  dbGaming = require('../../services/dbGaming');
  wallet = require('../../services/dbGaming/wallet');
});

afterAll(async () => {
  for (const id of created) {
    await pool.query('DELETE FROM dbg_accounts WHERE user_id = $1', [id]).catch(() => {});
    await pool.query('DELETE FROM users WHERE id = $1', [id]).catch(() => {});
  }
});

async function makeUser() {
  const r = await pool.query(
    `INSERT INTO users (username, phone, password, coins) VALUES ($1, $2, 'x', 0) RETURNING id`,
    ['em_' + Date.now() + Math.random().toString(36).slice(2, 6), '7' + String(Date.now()).slice(-9) + Math.floor(Math.random() * 9)]
  );
  created.push(r.rows[0].id);
  return r.rows[0].id;
}

function fakeProvider({ known = new Set() } = {}) {
  const calls = [];
  const callImpl = async (cfg, op, p) => {
    calls.push(op);
    if (op === 'register') { known.add(p.account); return { code: 'true', data: {}, raw: {} }; }
    if (op === 'login') {
      if (!known.has(p.account)) throw new DbgApiError('username not exist', { provider: 'db-esports', op, providerMessage: 'username not exist' });
      return { code: 'true', data: { pc: 'https://game.example/pc', h5: 'https://game.example/h5' }, raw: {} };
    }
    throw new Error(`unexpected op ${op}`);
  };
  return { calls, callImpl };
}

test('player registered on the old (test) merchant → re-registered on the new one, then launched', async () => {
  const uid = await makeUser();
  const first = fakeProvider();
  await dbGaming.launchGame('db-esports', { id: uid }, { callImpl: first.callImpl });
  expect((await wallet.getAccount('db-esports', uid)).provider_created).toBe(true);

  // production merchant: nobody registered yet
  const prod = fakeProvider();
  const out = await dbGaming.launchGame('db-esports', { id: uid }, { callImpl: prod.callImpl, isMobile: true });
  expect(out.url).toBe('https://game.example/h5');
  expect(prod.calls).toEqual(['login', 'register', 'login']);
});

test('login fails for another reason → no re-register, error is passed on', async () => {
  const uid = await makeUser();
  await dbGaming.launchGame('db-esports', { id: uid }, { callImpl: fakeProvider().callImpl });
  const calls = [];
  const callImpl = async (cfg, op) => { calls.push(op); throw new DbgApiError('HTTP_403', { provider: 'db-esports', op }); };
  await expect(dbGaming.launchGame('db-esports', { id: uid }, { callImpl })).rejects.toMatchObject({ code: 'HTTP_403' });
  expect(calls).toEqual(['login']);
});

test('still "username not exist" after re-register → only one retry', async () => {
  const uid = await makeUser();
  await dbGaming.launchGame('db-esports', { id: uid }, { callImpl: fakeProvider().callImpl });
  const calls = [];
  const callImpl = async (cfg, op) => {
    calls.push(op);
    if (op === 'register') return { code: 'true', data: {}, raw: {} };
    throw new DbgApiError('username not exist', { provider: 'db-esports', op });
  };
  await expect(dbGaming.launchGame('db-esports', { id: uid }, { callImpl })).rejects.toMatchObject({ code: 'username not exist' });
  expect(calls).toEqual(['login', 'register', 'login']);
});

test('health: GET provider (query-string parameters) → sample request shown, no crash', async () => {
  const client = require('../../services/dbGaming/client');
  const spy = jest.spyOn(client, 'call').mockRejectedValue(new DbgApiError('username not exist', { provider: 'db-esports', op: 'balance' }));
  const report = await dbGaming.health('db-esports');
  spy.mockRestore();
  expect(report.signature.error).toBeUndefined();
  expect(report.sampleRequest.url).toBe('https://esports.example.test/api/member/register');
  expect(report.sampleRequest.body.merchant).toBe('1797579434464');
  expect(report.sampleRequest.body.sign).toMatch(/…$/);
});

test('production answers "username or password is wrong" for a player it does not know → register again, then launch', async () => {
  const uid = await makeUser();
  await dbGaming.launchGame('db-esports', { id: uid }, { callImpl: fakeProvider().callImpl });
  const known = new Set();
  const calls = [];
  const callImpl = async (cfg, op, p) => {
    calls.push(op);
    if (op === 'register') { known.add(p.account); return { code: 'true', data: {}, raw: {} }; }
    if (!known.has(p.account)) throw new DbgApiError('username or password is wrong', { provider: 'db-esports', op });
    return { code: 'true', data: { pc: 'https://game.example/pc' }, raw: {} };
  };
  const out = await dbGaming.launchGame('db-esports', { id: uid }, { callImpl });
  expect(out.url).toBe('https://game.example/pc');
  expect(calls).toEqual(['login', 'register', 'login']);
});
