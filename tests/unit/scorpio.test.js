// Scorpio Play: signature, config, adapter catalogue + launch (no network — fetchImpl stub).
const crypto = require('crypto');
const signature = require('../../services/scorpio/signature');
const config = require('../../services/scorpio/config');

const TOKEN = 'my_super_secret_token';

describe('signature (doc example)', () => {
  test('values of sorted keys joined by comma, HMAC-SHA512 base64', () => {
    const body = { timestamp: 1713792000, playerId: 'user123', currency: 'USD', amount: 1500 };
    expect(signature.signingStrings(body)[0]).toBe('1500,USD,user123,1713792000');
    const expected = crypto.createHmac('sha512', TOKEN).update('1500,USD,user123,1713792000').digest('base64');
    expect(signature.verify(body, JSON.stringify(body), expected, TOKEN)).toBe(true);
    expect(signature.verify(body, JSON.stringify(body), expected, 'other')).toBe(false);
    expect(signature.verify(body, JSON.stringify(body), '', TOKEN)).toBe(false);
  });
  test('raw numbers are read as written', () => {
    expect(signature.rawValues('{"a":10.50,"b":"x,\\"y","c":true}')).toEqual({ a: '10.50', b: '"x,\\"y"', c: 'true' });
    expect(signature.rawValues('{"a":{"b":1}}')).toBeNull();
  });
});

describe('config', () => {
  const env = { SCORPIO_API_URL: 'https://api.example.test/v1/', SCORPIO_API_TOKEN: 't' };
  test('strips /v1 and trailing slash; player id mapping round-trips', () => {
    const c = config.readConfig(env);
    expect(c.apiUrl).toBe('https://api.example.test');
    expect(config.configProblems(c)).toEqual([]);
    expect(config.externalId(42, c)).toBe('b420u42');
    expect(config.userIdOf('b420u42', c)).toBe(42);
    expect(config.userIdOf('b420u042', c)).toBeNull();
    expect(config.userIdOf('x42', c)).toBeNull();
  });
  test('missing values are reported', () => {
    expect(config.configProblems(config.readConfig({}))).toHaveLength(2);
  });
});

describe('api + adapter', () => {
  const api = require('../../services/scorpio/api');
  const c = config.readConfig({ SCORPIO_API_URL: 'https://api.example.test', SCORPIO_API_TOKEN: 'tok' });
  const calls = [];
  const fetchImpl = async (url, opts) => {
    calls.push({ url, opts });
    const path = new URL(url).pathname;
    const ok = (data) => ({ ok: true, status: 200, json: async () => ({ success: true, message: 'OK', data }) });
    if (path === '/v1/provider/list') return ok([{ providerId: 1, providerName: 'Pragmatic Play', status: 1 }, { providerId: 2, providerName: 'Off', status: 0 }]);
    if (path === '/v1/game/list/1') return ok([{ gameID: 'vswaysdogs', gameName: 'The Dog House', gameImage: 'https://i/1.png', gameType: 0, inMaintenance: false }, { gameID: 'lv1', gameName: 'Live 1', gameType: 1, inMaintenance: true }]);
    if (path === '/v1/game/launch') return ok({ gameUrl: 'https://play.example/x' });
    return { ok: false, status: 400, json: async () => ({ success: false, message: 'BAD' }) };
  };

  test('catalogue: active studios only, ids <providerId>:<gameID>, categories', async () => {
    const games = await require('../../services/casinoProviders/scorpio')._catalogue({ c, fetchImpl });
    expect(games.map((g) => [g.providerGameId, g.category, g.subCategory, g.isActive])).toEqual([
      ['1:vswaysdogs', 'slots', 'Pragmatic Play', true],
      ['1:lv1', 'live', 'Pragmatic Play', false]
    ]);
    expect(calls[0].opts.headers.Authorization).toBe('Bearer tok');
  });

  test('launch sends BDT, rtp 0, our player id', async () => {
    const url = await api.launchGame(7, { providerId: 1, gameCode: 'vswaysdogs' }, { c, fetchImpl });
    expect(url).toBe('https://play.example/x');
    const body = JSON.parse(calls[calls.length - 1].opts.body);
    expect(body).toMatchObject({ playerExternalId: 'b420u7', providerId: 1, gameCode: 'vswaysdogs', currency: 'BDT', rtp: 0 });
  });

  test('provider error message is surfaced', async () => {
    await expect(api.call('GET', '/v1/nope', { c, fetchImpl })).rejects.toMatchObject({ providerMessage: 'BAD' });
  });

  test('registered in the casino registry; off without settings', () => {
    const reg = require('../../services/casinoProviders');
    expect(reg.ADAPTERS.map((a) => a.name)).toContain('scorpio');
    const a = reg.ADAPTERS.find((x) => x.name === 'scorpio');
    expect(a.parseGameId('12:abc:d')).toEqual({ providerId: 12, gameCode: 'abc:d' });
    expect(a.verifySignature()).toBe(false);
  });
});
