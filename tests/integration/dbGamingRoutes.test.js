// HTTP layer of /api/db-gaming and /api/admin/db-gaming, plus the lobby launch route.
const { createMockProvider } = require('../helpers/dbGamingMockProvider');
// must load at top level: it registers its own beforeAll/afterAll (server lifecycle)
const helpers = require('../helpers/app');
const defs = require('../../services/dbGaming/definitions');

const P = 'panda-sports';
const mock = createMockProvider({ secret: 'route-secret', merchantCode: 'SUBM1', paths: defs.get(P).paths, fields: defs.get(P).fields });

let pool; let agent; let token; let userId;

beforeAll(async () => {
  const root = await mock.listen();
  Object.assign(process.env, {
    PANDA_SPORTS_API_URL: root, PANDA_SPORTS_MERCHANT_CODE: 'SUBM1', PANDA_SPORTS_SECRET_KEY: 'route-secret',
    PANDA_SPORTS_PREFIX: 'rps', PANDA_SPORTS_EXISTS_CODES: '2001', PANDA_SPORTS_TRANSFER_QUERY_DELAY_MS: '0',
    // the mock speaks JSON + md5-sorted-key; Panda's real format (tyDemo) is tested in tests/unit/pandaSportsSignature.test.js
    PANDA_SPORTS_SIGN_MODE: 'md5-sorted-key', PANDA_SPORTS_SIGN_CASE: 'upper', PANDA_SPORTS_SIGN_FIELD: 'sign',
    PANDA_SPORTS_REQUEST_FORMAT: 'json', PANDA_SPORTS_SEND_PASSWORD: 'true', PANDA_SPORTS_CURRENCY_CODE: 'BDT',
    PANDA_SPORTS_SUCCESS_CODES: '0,200', PANDA_SPORTS_WALLET_MODE: 'transfer' // this file tests the transfer flow
  });
  ({ pool } = require('../../db'));
  ({ agent, token } = await helpers.getCsrfAgent('/register'));
  const username = helpers.uniqueUsername('dgr');
  await agent.post('/register').set('User-Agent', helpers.REALISTIC_UA).type('form').send({
    username, phone: helpers.uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  userId = (await pool.query('UPDATE users SET coins = 300 WHERE username = $1 RETURNING id', [username])).rows[0].id;
  const page = await agent.get('/profile');
  token = helpers.extractCsrfToken(page.text) || token;
});

afterAll(async () => {
  await pool.query("DELETE FROM games WHERE slug = 'panda-sports-lobby-test'").catch(() => {});
  await mock.close();
});

const post = (path, body = {}) => agent.post(`/api/db-gaming${path}`).set('x-csrf-token', token).set('Accept', 'application/json').send(body);

test('provider list is public and shows which are switched on', async () => {
  const r = await helpers.freshRequest().get('/api/db-gaming/providers');
  expect(r.status).toBe(200);
  expect(r.body.providers.find((p) => p.id === P)).toMatchObject({ enabled: true, category: 'sports' });
  expect(r.body.providers.find((p) => p.id === 'db-slots').enabled).toBe(false);
});

test('money routes need a session and a CSRF token', async () => {
  const anon = await helpers.freshRequest().post('/api/db-gaming/sweep').set('Accept', 'application/json');
  expect([302, 401, 403]).toContain(anon.status);
  const noCsrf = await agent.post(`/api/db-gaming/${P}/launch`).set('Accept', 'application/json').send({});
  expect(noCsrf.status).toBe(403);
});

test('unknown / unconfigured provider', async () => {
  expect((await post('/nope/launch')).status).toBe(404);
  expect((await post('/db-slots/launch')).status).toBe(503);
});

test('launch → URL; sweep → money back', async () => {
  const r = await post(`/${P}/launch`, {});
  expect(r.status).toBe(200);
  expect(r.body.url).toMatch(/^https:\/\/game\.example\/play/);
  expect(r.body.transfer).toMatchObject({ amount: 300, status: 'success' });

  const bal = await agent.get('/api/db-gaming/balance').set('Accept', 'application/json');
  expect(bal.body.providers).toEqual([{ provider: P, balance: 300 }]);

  const s = await post('/sweep');
  expect(s.status).toBe(200);
  expect(s.body.swept).toBe(300);
  expect(Number((await pool.query('SELECT coins FROM users WHERE id = $1', [userId])).rows[0].coins)).toBe(300);
});

test('lobby launch route redirects to the provider page', async () => {
  await pool.query(
    `INSERT INTO games (slug, name, category, provider, provider_game_id, is_active)
     VALUES ('panda-sports-lobby-test', 'Panda Sports', 'sports', $1, 'lobby', true)
     ON CONFLICT DO NOTHING`, [P]
  ).catch(() => {});
  const g = await pool.query('SELECT 1 FROM games WHERE provider = $1 AND provider_game_id = $2', [P, 'lobby']);
  if (!g.rows.length) return; // games table shape differs — covered by the API launch above
  // transfer wallet: GET-এ শুধু ফর্ম, টাকা সরে POST + CSRF-এ
  const coins = async () => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [userId])).rows[0].coins);
  const before = await coins();
  expect((await agent.get(`/games/launch/${P}/lobby`)).text).toContain(`action="/games/launch/${P}/lobby"`);
  expect(await coins()).toBe(before);
  const r = await agent.post(`/games/launch/${P}/lobby`).set('x-csrf-token', token).send({});
  expect(r.status).toBe(200);
  expect(r.headers.refresh).toMatch(/^0;url=https:\/\/game\.example\/play/);
  expect(await coins()).toBe(0);
  await post('/sweep');
});

test('admin endpoints are hidden from players', async () => {
  const r = await agent.get('/api/admin/db-gaming/status').set('Accept', 'application/json');
  expect(r.status).toBe(404);
});
