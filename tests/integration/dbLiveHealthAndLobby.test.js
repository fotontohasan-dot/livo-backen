// Admin health report, lobby adapter (catalog + redirect launch) and transfer-mode sweep.
const { createMockProvider } = require('../helpers/liveCasinoMockProvider');
// must load at top level: it registers its own beforeAll/afterAll (server lifecycle)
const helpers = require('../helpers/app');

const AES_KEY = 'health-key-16byt'.slice(0, 16);
const MD5_KEY = 'health-md5';
const mock = createMockProvider({ aesKey: AES_KEY, md5Key: MD5_KEY, merchantCode: '272AVA' });
let api; let dbLive; let pool; let adapter;
const created = [];

beforeAll(async () => {
  const root = await mock.listen();
  Object.assign(process.env, {
    LIVE_TRANSFER_QUERY_DELAY_MS: '0', LIVE_TRANSFER_NOTFOUND_GRACE_MS: '0', LIVE_SYNC_PAGE_DELAY_MS: '0', DB_LIVE_MIN_DEPOSIT: '1',
    DB_LIVE_API_URL: root, DB_LIVE_DATA_URL: root, DB_LIVE_MERCHANT_CODE: '272AVA',
    DB_LIVE_SECRET_KEY: AES_KEY, DB_LIVE_MD5_KEY: MD5_KEY, DB_LIVE_PREFIX: 'hlt', DB_LIVE_WALLET_MODE: 'transfer',
    DB_LIVE_GAMES: JSON.stringify([{ gameTypeId: '2001', name: 'Baccarat' }, { tableId: 'B01', name: 'Baccarat B01' }, { name: 'broken' }])
  });
  api = require('../../services/liveCasinoService');
  api.reloadConfig();
  dbLive = require('../../services/dbLiveService');
  adapter = require('../../services/casinoProviders/dbLive');
  ({ pool } = require('../../db'));
});

afterAll(async () => {
  for (const id of created) {
    for (const sql of ['DELETE FROM live_wallet_transfers WHERE user_id = $1', 'DELETE FROM live_casino_accounts WHERE user_id = $1',
      'DELETE FROM coin_transactions WHERE user_id = $1', 'DELETE FROM game_sessions WHERE user_id = $1', 'DELETE FROM users WHERE id = $1']) {
      await pool.query(sql, [id]).catch(() => {});
    }
  }
  await pool.query(`DELETE FROM games WHERE provider = 'db-live'`).catch(() => {});
  await mock.close();
});

describe('GET /api/admin/db-live/health', () => {
  test('healthy report: signature, reachability, sub-merchant, data API', async () => {
    const r = await dbLive.health();
    expect(r.ok).toBe(true);
    expect(r.signature).toMatchObject({ ok: true, aes: 'aes-128-ecb', envelopeFields: ['merchantCode', 'params', 'signature'] });
    expect(r.reachability.ok).toBe(true);
    expect(r.merchant).toMatchObject({ ok: true, active: true, maintenance: false });
    expect(r.dataApi.ok).toBe(true);
    expect(r.signedCall).toMatchObject({ ok: true, tables: 'PM桌台:116' });
    expect(r.egressIp).toBe('127.0.0.1');                    // from GET /api/merchant/ok (§4.12)
    expect(mock.calls('ok').pop().httpMethod).toBe('GET');
    expect(r.config.merchantCode).not.toBe('272AVA'); // masked
    expect(r.callbackUrl).toMatch(/\/wallet-callback\/db-live$/);
  });

  test('parent code 9JENAA is flagged and nothing is called', async () => {
    process.env.DB_LIVE_MERCHANT_CODE = '9JENAA'; api.reloadConfig();
    try {
      const before = mock.state.calls.length;
      const r = await dbLive.health();
      expect(r.ok).toBe(false);
      expect(r.config.problems.join(' ')).toMatch(/parent code/);
      // only the unsigned GET /api/merchant/ok (egress IP) may go out; no signed call with a parent code
      expect(mock.state.calls.slice(before).every((c) => c.method === 'ok')).toBe(true);
    } finally { process.env.DB_LIVE_MERCHANT_CODE = '272AVA'; api.reloadConfig(); }
  });

  test('IP not whitelisted (92222) surfaces a hint', async () => {
    mock.plan('ok', [{ code: '92222' }]);
    const r = await dbLive.health();
    expect(r.reachability).toMatchObject({ ok: false, code: '92222' });
    expect(r.reachability.hint).toMatch(/whitelist/);
  });

  test('route is hidden from non-admins', async () => {
    const r = await helpers.freshRequest().get('/api/admin/db-live/health');
    expect(r.status).toBe(404);
  });
});

describe('lobby adapter', () => {
  test('catalog: lobby + configured cards, invalid entries dropped, all category live', async () => {
    const games = await adapter.fetchGames();
    expect(games.map((g) => g.providerGameId)).toEqual(['lobby', 'type-2001', 'table-B01']);
    expect(games.every((g) => g.category === 'live')).toBe(true);
    expect(adapter.parseGameId('table-B01')).toEqual({ tableId: 'B01' });
    expect(adapter.parseGameId('lobby')).toEqual({});
    expect(adapter.verifySignature()).toBe(false);
  });

  test('/games/launch/db-live/:id deposits (transfer mode) and redirects top-level to the provider', async () => {
    const { syncAll } = require('../../services/casinoGameSync');
    await syncAll();
    const g = await pool.query(`SELECT provider_game_id, category FROM games WHERE provider = 'db-live' ORDER BY provider_game_id`);
    expect(g.rows.map((r) => r.provider_game_id)).toEqual(['lobby', 'table-B01', 'type-2001']);

    const { agent, token } = await helpers.getCsrfAgent('/register');
    const username = helpers.uniqueUsername('dbl');
    await agent.post('/register').set('User-Agent', helpers.REALISTIC_UA).type('form').send({
      username, phone: helpers.uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
    });
    const uid = (await pool.query('UPDATE users SET coins = 120 WHERE username = $1 RETURNING id', [username])).rows[0].id;
    created.push(uid);

    // টাকা সরে শুধু POST + CSRF-এ; GET কেবল ফর্ম দেখায়
    const coins = async () => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [uid])).rows[0].coins);
    const before = mock.calls('forwardGame').length;
    const form = await agent.get('/games/launch/db-live/type-2001').set('User-Agent', helpers.REALISTIC_UA).set('Sec-Fetch-Site', 'cross-site');
    expect(form.status).toBe(200);
    expect(form.text).toContain('action="/games/launch/db-live/type-2001"');
    expect(form.text).not.toContain('data-auto');
    expect((await agent.get('/games/launch/db-live/type-2001').set('Sec-Fetch-Site', 'same-origin')).text).toContain('data-auto="1"');
    const noToken = await agent.post('/games/launch/db-live/type-2001').set('User-Agent', helpers.REALISTIC_UA).type('form').send({});
    expect(noToken.status).toBe(403);
    expect([await coins(), mock.calls('forwardGame').length]).toEqual([120, before]);
    const r = await agent.post('/games/launch/db-live/type-2001').set('User-Agent', helpers.REALISTIC_UA).type('form').send({ _csrf: helpers.extractCsrfToken(form.text) });
    expect(r.status).toBe(200);
    expect(r.headers.refresh).toMatch(/^0;url=https:\/\/game\.example\/play/);
    expect(mock.calls('forwardGame').pop().params.gameTypeId).toBe(2001);
    // DB_LIVE_AUTO_TRANSFER=all (default): whole main wallet moved in
    expect(Number((await pool.query('SELECT coins FROM users WHERE id = $1', [uid])).rows[0].coins)).toBe(0);

    // returning to any page only marks the player as back; the money waits until the balance is quiet
    // (services/gameBalanceReturn.js, tests/integration/gameBalanceReturn.test.js)
    const page = await agent.get('/profile');
    let row;
    for (let i = 0; i < 50 && !(row && row.last_result); i++) {
      row = (await pool.query('SELECT arrived_at, last_result FROM game_balance_returns WHERE user_id = $1', [uid])).rows[0];
      await new Promise((resolve) => setTimeout(resolve, 50));
    }
    expect(row).toMatchObject({ last_result: 'watching' });
    expect(await coins()).toBe(0);

    // "return now" button: everything comes back once, a second press is a harmless no-op
    const csrf = helpers.extractCsrfToken(page.text);
    const sweepNow = () => agent.post('/api/live-casino/sweep').set('x-csrf-token', csrf).set('Accept', 'application/json');
    expect((await sweepNow()).body).toMatchObject({ success: true, swept: 120 });
    const s = await sweepNow();
    expect(s.status).toBe(200);
    expect(s.body.swept).toBe(0);
    expect(Number((await pool.query('SELECT coins FROM users WHERE id = $1', [uid])).rows[0].coins)).toBe(120);
  });
});

describe('dbLiveService facade (transfer mode)', () => {
  test('createMember / transferBalance IN+OUT with our order id / checkTransferOrder / getMemberBalance', async () => {
    const r = await pool.query(`INSERT INTO users (username, phone, password, coins) VALUES ($1,$2,'x',200) RETURNING id`,
      ['fac_' + Date.now(), '5' + String(Date.now()).slice(-9)]);
    const user = { id: r.rows[0].id };
    created.push(user.id);
    const m = await dbLive.createMember(user);
    expect(m.loginName).toMatch(/^hlt\d{5,}$/);

    const inT = await dbLive.transferBalance(user, 80, 'IN', 'ORDERIN0001');
    expect(inT).toMatchObject({ transferNo: 'ORDERIN0001', status: 'success', amount: 80 });
    expect((await dbLive.getMemberBalance(user)).balance).toBe(80);
    await expect(dbLive.transferBalance(user, 10, 'IN', 'ORDERIN0001')).resolves.toMatchObject({ transferNo: 'ORDERIN0001' }); // replay = same order

    const outT = await dbLive.transferBalance(user, 'all', 'OUT', 'ORDEROUT001');
    expect(outT).toMatchObject({ status: 'success', amount: 80 });
    expect(await dbLive.checkTransferOrder('ORDEROUT001')).toMatchObject({ status: 'success' });
    await expect(dbLive.transferBalance(user, 1, 'SIDEWAYS')).rejects.toMatchObject({ code: 'BAD_DIRECTION' });
  });
});
