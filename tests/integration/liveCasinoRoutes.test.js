// HTTP layer of /api/live-casino: auth, CSRF, status codes, idempotency header.
const { createMockProvider } = require('../helpers/liveCasinoMockProvider');
// must load at top level: it registers its own beforeAll/afterAll (server lifecycle)
const helpers = require('../helpers/app');

const AES_KEY = 'routes-key-16byt';
const MD5_KEY = 'routes-md5';
const mock = createMockProvider({ aesKey: AES_KEY, md5Key: MD5_KEY, merchantCode: 'MR' });

let pool; let api;
let agent; let token; let userId;

beforeAll(async () => {
  const root = await mock.listen();
  Object.assign(process.env, {
    LIVE_TRANSFER_QUERY_DELAY_MS: '0', LIVE_TRANSFER_NOTFOUND_GRACE_MS: '0', LIVE_SYNC_PAGE_DELAY_MS: '0', DB_LIVE_MIN_DEPOSIT: '1',
    LIVE_API_ROOT: root, DB_LIVE_DATA_URL: root, LIVE_MERCHANT_CODE: 'MR', LIVE_AES_KEY: AES_KEY, LIVE_MD5_KEY: MD5_KEY,
    LIVE_MERCHANT_PREFIX: 'rt', LIVE_DEFAULT_ODD_TYPE: '4331'
  });
  api = require('../../services/liveCasinoService');
  api.reloadConfig();
  ({ pool } = require('../../db'));

  ({ agent, token } = await helpers.getCsrfAgent('/register'));
  const username = helpers.uniqueUsername('lcr');
  await agent.post('/register').set('User-Agent', helpers.REALISTIC_UA).type('form').send({
    username, phone: helpers.uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  userId = (await pool.query('UPDATE users SET coins = 500 WHERE username = $1 RETURNING id', [username])).rows[0].id;
  const page = await agent.get('/profile');
  token = helpers.extractCsrfToken(page.text) || token;
});

afterAll(async () => { await mock.close(); });

const post = (path, body = {}, headers = {}) => {
  let r = agent.post(`/api/live-casino${path}`).set('x-csrf-token', token).set('Accept', 'application/json');
  for (const [k, v] of Object.entries(headers)) r = r.set(k, v);
  return r.send(body);
};

test('status is public and reports configuration', async () => {
  const r = await helpers.freshRequest().get('/api/live-casino/status');
  expect(r.status).toBe(200);
  expect(r.body).toMatchObject({ success: true, configured: true, maintenance: false });
});

test('money routes require a session', async () => {
  const r = await helpers.freshRequest().get('/api/live-casino/balance');
  expect([302, 401, 403]).toContain(r.status);
});

test('deposit without CSRF token is refused', async () => {
  const r = await agent.post('/api/live-casino/deposit').set('Accept', 'application/json').send({ amount: 10 });
  expect(r.status).toBe(403);
});

test('launch with deposit → URL, then balance shows both wallets', async () => {
  const r = await post('/launch', { depositAmount: 200, device: 'mobile' }, { 'Idempotency-Key': 'launch-0001-abc' });
  expect(r.status).toBe(200);
  expect(r.body.url).toMatch(/^https:\/\/game\.example/);
  expect(r.body.transfer.status).toBe('success');
  expect(mock.calls('forwardGame')[0].params.deviceType).toBe(2);

  const b = await agent.get('/api/live-casino/balance');
  expect(b.body).toMatchObject({ success: true, main: 300, live: 200 });
});

test('Idempotency-Key replay on deposit does not move money twice', async () => {
  const a = await post('/deposit', { amount: 25 }, { 'Idempotency-Key': 'dep-key-000001' });
  const b = await post('/deposit', { amount: 25 }, { 'Idempotency-Key': 'dep-key-000001' });
  expect(a.status).toBe(200);
  expect(b.body.duplicate).toBe(true);
  expect(b.body.transfer.transferNo).toBe(a.body.transfer.transferNo);
  const c = await pool.query('SELECT coins FROM users WHERE id = $1', [userId]);
  expect(Number(c.rows[0].coins)).toBe(275);
});

test('uncertain deposit answers 202 and can be polled', async () => {
  mock.plan('deposit', [{ executeThenCode: '98888' }]);
  mock.plan('transfer', [{ code: '96666' }]);
  const r = await post('/deposit', { amount: 5 });
  expect(r.status).toBe(202);
  expect(r.body.transfer.status).toBe('unknown');
  const poll = await agent.get(`/api/live-casino/transfers/${r.body.transfer.transferNo}`);
  expect(poll.body.transfer.status).toBe('unknown');
  // clean up so later tests are not blocked
  await require('../../services/liveCasinoWallet').resolveTransfer((await pool.query('SELECT id FROM live_wallet_transfers WHERE transfer_no = $1', [r.body.transfer.transferNo])).rows[0].id);
});

test('provider rejection surfaces a safe message plus the refunded transfer', async () => {
  mock.plan('deposit', [{ code: '92222' }]);
  const r = await post('/deposit', { amount: 5 });
  expect(r.status).toBe(503);
  expect(r.body.code).toBe('92222');
  expect(r.body.error).not.toMatch(/whitelist|IP/i);
  expect(r.body.transfer.status).toBe('refunded');
});

test('launch blocked by the provider (IP not whitelisted) → Telegram game alert, safe message to player', async () => {
  const gameAlerts = require('../../services/gameAlerts');
  const spy = jest.spyOn(gameAlerts, 'alert').mockReturnValue(true);
  try {
    mock.plan('forwardGame', [{ code: '92222' }]);
    // অন্য ডিভাইস — আগের টেস্টের ক্যাশ করা লঞ্চ URL যেন ফেরত না আসে
    const r = await post('/launch', { device: 'pc', depositAmount: 0 });
    expect(r.status).toBeGreaterThanOrEqual(400);
    expect(r.body.error).not.toMatch(/whitelist|IP/i);
    expect(spy).toHaveBeenCalledWith('launch_failed', 'db-live', expect.objectContaining({ path: '/launch' }));
  } finally { spy.mockRestore(); }
});

test('player-side errors (bad amount) do not alert', async () => {
  const gameAlerts = require('../../services/gameAlerts');
  const spy = jest.spyOn(gameAlerts, 'alert').mockReturnValue(true);
  try {
    const r = await post('/deposit', { amount: -5 });
    expect(r.status).toBe(400);
    expect(spy).not.toHaveBeenCalled();
  } finally { spy.mockRestore(); }
});

test('exit pulls everything back to main wallet', async () => {
  const r = await post('/exit');
  expect(r.status).toBe(200);
  expect(r.body.transfer.direction).toBe('out');
  const b = await agent.get('/api/live-casino/balance');
  expect(b.body.live).toBe(0);
  expect(b.body.main).toBe(500);
});

test('admin routes are closed to normal users', async () => {
  const r = await agent.get('/api/live-casino/admin/transfers');
  expect(r.status).toBe(404);
  expect(r.body.success).toBe(false);
});
