// services/dbGaming: config, signer, request building, response interpretation, adapters.
const crypto = require('crypto');
const { readConfig, configProblems } = require('../../services/dbGaming/config');
const signer = require('../../services/dbGaming/signer');
const client = require('../../services/dbGaming/client');
const defs = require('../../services/dbGaming/definitions');

const md5 = (s) => crypto.createHash('md5').update(s, 'utf8').digest('hex');

const BASE_ENV = {
  DB_ESPORTS_API_URL: 'https://api.example.com/',
  DB_ESPORTS_MERCHANT_CODE: 'M123',
  DB_ESPORTS_SECRET_KEY: 'secret-key',
  // these tests use db-esports as a generic provider with the generic defaults;
  // its real (doc-verified) defaults are tested in tests/integration/esportsSingleWallet.test.js
  DB_ESPORTS_SIGN_MODE: 'md5-sorted-key', DB_ESPORTS_SIGN_CASE: 'upper', DB_ESPORTS_TIMESTAMP_UNIT: 'ms',
  DB_ESPORTS_CURRENCY_CODE: 'BDT', DB_ESPORTS_WALLET_MODE: 'transfer',
  DB_ESPORTS_REQUEST_FORMAT: 'json', DB_ESPORTS_CODE_FIELD: 'code', DB_ESPORTS_SUCCESS_CODES: '0,200', DB_ESPORTS_STRICT_FIELDS: 'false',
  DB_ESPORTS_TRANSFER_SUCCESS_STATUSES: 'success', DB_ESPORTS_TRANSFER_FAILED_STATUSES: 'failed,fail', DB_ESPORTS_LANG: 'en',
  DB_ESPORTS_FIELD_MERCHANT_CODE: 'merchantId', DB_ESPORTS_FIELD_ORDER_NO: 'orderNo', DB_ESPORTS_FIELD_TIMESTAMP: 'timestamp',
  DB_ESPORTS_FIELD_CURRENCY: 'currency', DB_ESPORTS_FIELD_PASSWORD: 'loginPassword',
  DB_ESPORTS_PATH_BALANCE: '/api/member/balance'
};

describe('config', () => {
  test('unconfigured provider reports what is missing', () => {
    const cfg = readConfig('panda-sports', {});
    const p = configProblems(cfg);
    expect(p.join(' ')).toMatch(/PANDA_SPORTS_API_URL/);
    expect(p.join(' ')).toMatch(/PANDA_SPORTS_MERCHANT_CODE/);
    expect(p.join(' ')).toMatch(/PANDA_SPORTS_SECRET_KEY/);
  });

  test('complete config has no problems; trailing slash is stripped; data URL falls back to API URL', () => {
    const cfg = readConfig('db-esports', BASE_ENV);
    expect(configProblems(cfg)).toEqual([]);
    expect(cfg.apiUrl).toBe('https://api.example.com');
    expect(cfg.dataUrl).toBe('https://api.example.com');
    expect(cfg.rate).toBe(1);
    expect(cfg.returnUrl).toMatch(/\/games\?from=db-esports$/);
  });

  test('parent / channel codes are refused', () => {
    const panda = readConfig('panda-sports', { PANDA_SPORTS_API_URL: 'https://x.y', PANDA_SPORTS_MERCHANT_CODE: 'V266', PANDA_SPORTS_SECRET_KEY: 'k' });
    expect(configProblems(panda).join(' ')).toMatch(/parent\/channel code/);
    const slots = readConfig('db-slots', { DB_SLOTS_API_URL: 'https://x.y', DB_SLOTS_MERCHANT_CODE: 'l1e44n01u80wzs2u5y', DB_SLOTS_SECRET_KEY: 'k' });
    expect(configProblems(slots).join(' ')).toMatch(/parent\/channel code/);
  });

  test('non-BDT currency needs a rate', () => {
    const cfg = readConfig('db-esports', { ...BASE_ENV, DB_ESPORTS_CURRENCY: 'CNY' });
    expect(configProblems(cfg).join(' ')).toMatch(/DB_ESPORTS_RATE required/);
    expect(configProblems(readConfig('db-esports', { ...BASE_ENV, DB_ESPORTS_CURRENCY: 'CNY', DB_ESPORTS_RATE: '0.06' }))).toEqual([]);
  });

  test('paths and field names can be overridden from env without code changes', () => {
    const cfg = readConfig('db-esports', { ...BASE_ENV, DB_ESPORTS_PATH_TRANSFER_QUERY: '/x/q', DB_ESPORTS_FIELD_ORDER_NO: 'billNo' });
    expect(cfg.paths.transferQuery).toBe('/x/q');
    expect(cfg.fields.orderNo).toBe('billNo');
  });

  test('aes envelope needs a 16/24/32 char key', () => {
    const cfg = readConfig('db-esports', { ...BASE_ENV, DB_ESPORTS_SIGN_MODE: 'aes-md5-envelope' });
    expect(configProblems(cfg).join(' ')).toMatch(/16, 24 or 32/);
  });
});

describe('signer', () => {
  const cfg = (mode, extra = {}) => ({ ...readConfig('db-esports', BASE_ENV), signMode: mode, ...extra });
  const params = { b: 2, a: 'x', empty: '', z: null };

  test('md5-sorted-key', () => {
    expect(signer.sign(params, cfg('md5-sorted-key'))).toBe(md5('a=x&b=2&key=secret-key').toUpperCase());
  });
  test('md5-sorted-concat, lower case', () => {
    expect(signer.sign(params, cfg('md5-sorted-concat', { signCase: 'lower' }))).toBe(md5('a=x&b=2secret-key'));
  });
  test('md5-values', () => {
    expect(signer.sign({ b: 2, a: 'x' }, cfg('md5-values'))).toBe(md5('x2secret-key').toUpperCase());
  });
  test('md5-json', () => {
    expect(signer.sign({ a: 1 }, cfg('md5-json'))).toBe(md5('{"a":1}secret-key').toUpperCase());
  });
  test('hmac-sha256-sorted', () => {
    const want = crypto.createHmac('sha256', 'secret-key').update('a=x&b=2').digest('hex').toUpperCase();
    expect(signer.sign(params, cfg('hmac-sha256-sorted'))).toBe(want);
  });
  test('aes-md5-envelope round-trips and signs the plain JSON', () => {
    const c = cfg('aes-md5-envelope', { secretKey: 'abcdefghijklmnop', md5Key: 'm5' });
    const { body, sourceJson } = signer.buildBody({ loginName: 'u1', amount: 5 }, c);
    expect(Object.keys(body).sort()).toEqual(['merchantCode', 'params', 'signature']);
    expect(signer.aesDecrypt(body.params, c)).toBe(sourceJson);
    expect(body.signature).toBe(md5(`${sourceJson}m5`).toUpperCase());
  });
  test('signatureMatches is case-insensitive and rejects empty', () => {
    expect(signer.signatureMatches('ABC', 'abc')).toBe(true);
    expect(signer.signatureMatches('', '')).toBe(false);
    expect(signer.signatureMatches('ABC', 'ABD')).toBe(false);
  });
});

describe('client', () => {
  const cfg = readConfig('db-esports', BASE_ENV);

  test('buildRequest renames generic fields, adds merchant + timestamp and signs', () => {
    const req = client.buildRequest(cfg, 'deposit', { account: 'livo0001', amount: 10, orderNo: 'ESI1', timestamp: 123 });
    expect(req.url).toBe(`https://api.example.com${cfg.paths.deposit}`);
    const body = JSON.parse(req.body);
    expect(body).toMatchObject({ merchantId: 'M123', username: 'livo0001', amount: 10, orderNo: 'ESI1', timestamp: 123 });
    const { sign, ...rest } = body;
    expect(sign).toBe(signer.sign(rest, cfg));
  });

  test('betRecords goes to the data host', () => {
    const c = readConfig('db-esports', { ...BASE_ENV, DB_ESPORTS_DATA_URL: 'https://pull.example.com' });
    expect(client.buildRequest(c, 'betRecords', {}).url).toBe(`https://pull.example.com${c.paths.betRecords}`);
  });

  test('form encoding', () => {
    const c = readConfig('db-esports', { ...BASE_ENV, DB_ESPORTS_REQUEST_FORMAT: 'form' });
    const req = client.buildRequest(c, 'balance', { account: 'a', timestamp: 1 });
    expect(req.headers['Content-Type']).toBe('application/x-www-form-urlencoded');
    expect(new URLSearchParams(req.body).get('username')).toBe('a');
  });

  test('interpret: success codes, data extraction', () => {
    expect(client.interpret(cfg, 'balance', { code: 0, data: { balance: 5 } })).toMatchObject({ ok: true, code: '0', data: { balance: 5 } });
    expect(client.interpret(cfg, 'balance', { code: 200, result: 7 })).toMatchObject({ ok: true, data: 7 });
    expect(client.interpret(cfg, 'balance', { code: 1002, msg: 'bad sign' })).toMatchObject({ ok: false, code: '1002', message: 'bad sign' });
    expect(client.interpret(cfg, 'balance', { success: true, data: 1 })).toMatchObject({ ok: true });
  });

  const fakeFetch = (status, body) => async () => ({ status, ok: status >= 200 && status < 300, text: async () => (typeof body === 'string' ? body : JSON.stringify(body)) });

  test('money call: business error is uncertain unless listed in REJECTED_CODES', async () => {
    await expect(client.call(cfg, 'deposit', { account: 'a', amount: 1, orderNo: 'x' }, { fetchImpl: fakeFetch(200, { code: 5, msg: 'x' }) }))
      .rejects.toMatchObject({ code: '5', outcome: 'uncertain' });
    const c2 = { ...cfg, rejectedCodes: ['5'] };
    await expect(client.call(c2, 'deposit', { account: 'a', amount: 1, orderNo: 'x' }, { fetchImpl: fakeFetch(200, { code: 5 }) }))
      .rejects.toMatchObject({ outcome: 'rejected' });
  });

  test('money call: 5xx, garbage and network errors are uncertain; read calls are rejected', async () => {
    await expect(client.call(cfg, 'withdraw', {}, { fetchImpl: fakeFetch(502, 'x') })).rejects.toMatchObject({ code: 'HTTP_5XX', outcome: 'uncertain' });
    await expect(client.call(cfg, 'withdraw', {}, { fetchImpl: fakeFetch(200, '<html>') })).rejects.toMatchObject({ code: 'BAD_RESPONSE', outcome: 'uncertain' });
    await expect(client.call(cfg, 'deposit', {}, { fetchImpl: async () => { throw new Error('socket hang up'); } })).rejects.toMatchObject({ code: 'NETWORK', outcome: 'uncertain' });
    await expect(client.call({ ...cfg, readRetries: 0 }, 'balance', {}, { fetchImpl: fakeFetch(200, { code: 9 }) })).rejects.toMatchObject({ outcome: 'rejected' });
  });

  test('read calls retry transport errors', async () => {
    let n = 0;
    const f = async () => { n++; if (n === 1) throw new Error('ECONNRESET'); return { status: 200, ok: true, text: async () => '{"code":0,"data":{"balance":3}}' }; };
    const r = await client.call({ ...cfg, readRetries: 1 }, 'balance', {}, { fetchImpl: f });
    expect(n).toBe(2);
    expect(client.extractBalance(r.data)).toBe(3);
  });

  test('extractors', () => {
    expect(client.extractLaunchUrl({ gameUrl: 'https://g.example/x' })).toBe('https://g.example/x');
    expect(client.extractLaunchUrl({ inner: { h5Url: 'https://h5' } })).toBe('https://h5');
    expect(client.extractLaunchUrl('https://direct')).toBe('https://direct');
    expect(client.extractLaunchUrl({ url: 'javascript:alert(1)' })).toBe(null);
    expect(client.extractBalance('12.5')).toBe(12.5);
    expect(client.extractBalance({ money: '4' })).toBe(4);
    expect(client.extractBalance({})).toBe(null);
    expect(client.extractList({ page: { records: [1, 2] } })).toEqual([1, 2]);
  });
});

describe('lobby adapters', () => {
  const ENV_KEYS = ['PANDA_SPORTS_API_URL', 'PANDA_SPORTS_MERCHANT_CODE', 'PANDA_SPORTS_SECRET_KEY', 'DB_SLOTS_API_URL', 'DB_SLOTS_MERCHANT_CODE', 'DB_SLOTS_SECRET_KEY', 'DB_SLOTS_GAMES'];
  const saved = {};
  beforeAll(() => { for (const k of ENV_KEYS) saved[k] = process.env[k]; });
  afterAll(() => { for (const k of ENV_KEYS) { if (saved[k] === undefined) delete process.env[k]; else process.env[k] = saved[k]; } });

  test('registered in the casino registry and off until configured', () => {
    const reg = require('../../services/casinoProviders');
    const names = reg.ADAPTERS.map((a) => a.name);
    expect(names).toEqual(expect.arrayContaining(defs.IDS));
    for (const k of ENV_KEYS) delete process.env[k];
    expect(reg.getEnabledProviders().map((a) => a.name)).not.toEqual(expect.arrayContaining(['panda-sports']));
  });

  test('sports adapter = single lobby card in its category', async () => {
    Object.assign(process.env, { PANDA_SPORTS_API_URL: 'https://x.example', PANDA_SPORTS_MERCHANT_CODE: 'SUB1', PANDA_SPORTS_SECRET_KEY: 'k' });
    const a = require('../../services/casinoProviders/pandaSports');
    expect(a.isEnabled()).toBe(true);
    const games = await a.fetchGames();
    expect(games).toHaveLength(1);
    expect(games[0]).toMatchObject({ providerGameId: 'lobby', category: 'sports', name: 'Panda Sports' });
    expect(a.verifySignature()).toBe(false);
  });

  test('slots adapter reads DB_SLOTS_GAMES', async () => {
    Object.assign(process.env, {
      DB_SLOTS_API_URL: 'https://x.example', DB_SLOTS_MERCHANT_CODE: 'j1ualxpr249qby3l1x', DB_SLOTS_SECRET_KEY: 'k',
      DB_SLOTS_GAMES: JSON.stringify([{ gameId: '1001', name: 'Fortune Tiger', thumbnail: 'https://img/1.png' }, { name: 'no id' }])
    });
    const games = await require('../../services/casinoProviders/dbSlots').fetchGames();
    expect(games).toEqual([expect.objectContaining({ providerGameId: '1001', name: 'Fortune Tiger', category: 'slots' })]);
  });

  test('integration registry uses the adapter env names', () => {
    const { listIntegrations } = require('../../services/integrationRegistry');
    const panda = listIntegrations({}).find((d) => d.id === 'casino:panda-sports');
    expect(panda.all).toEqual(['PANDA_SPORTS_API_URL', 'PANDA_SPORTS_MERCHANT_CODE']);
    expect(panda.any).toEqual(['PANDA_SPORTS_SECRET_KEY', 'PANDA_SPORTS_MD5_KEY']);
    const { computeEnvFlags } = require('../../services/integrationRegistry');
    const base = { PANDA_SPORTS_API_URL: 'https://x', PANDA_SPORTS_MERCHANT_CODE: 'M' };
    expect(computeEnvFlags({ ...base, PANDA_SPORTS_MD5_KEY: 'k' })['casino:panda-sports']).toBe(true);
    expect(computeEnvFlags(base)['casino:panda-sports']).toBe(false);
  });
});
