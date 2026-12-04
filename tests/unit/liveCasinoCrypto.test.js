const crypto = require('crypto');
const api = require('../../services/liveCasinoService');
const E = require('../../utils/liveErrorHandler');

const cfg = { merchantCode: 'M1', aesKey: '0123456789abcdef', md5Key: 'k' };

describe('request envelope', () => {
  test('exactly 3 fields; params = Base64(AES-128-ECB/PKCS5(json)); signature = UPPER(md5(json + md5Key))', () => {
    const params = { loginName: 'abc12345', timestamp: 1733300000000 };
    const { sourceJson, body } = api.buildRequestBody(params, cfg);
    expect(Object.keys(body).sort()).toEqual(['merchantCode', 'params', 'signature']);
    expect(sourceJson).toBe('{"loginName":"abc12345","timestamp":1733300000000}');

    // independent reference implementation
    const c = crypto.createCipheriv('aes-128-ecb', Buffer.from(cfg.aesKey), null);
    const expected = Buffer.concat([c.update(sourceJson, 'utf8'), c.final()]).toString('base64');
    expect(body.params).toBe(expected);
    expect(api.aesDecrypt(body.params, cfg.aesKey)).toBe(sourceJson);
    expect(body.signature).toBe(crypto.createHash('md5').update(sourceJson + 'k').digest('hex').toUpperCase());
    expect(body.signature).toMatch(/^[0-9A-F]{32}$/);
  });

  test('32-byte key selects AES-256', () => {
    const key = 'x'.repeat(32);
    const enc = api.aesEncrypt('hello', key);
    const d = crypto.createDecipheriv('aes-256-ecb', Buffer.from(key), null);
    expect(Buffer.concat([d.update(Buffer.from(enc, 'base64')), d.final()]).toString()).toBe('hello');
  });

  test('invalid key length → CONFIG error', () => {
    expect(() => api.aesEncrypt('x', 'short')).toThrow(E.LiveApiError);
  });

  test('timestamp is 13 digits', () => {
    expect(String(api.timestamp())).toMatch(/^\d{13}$/);
  });

  test('provider time formatting in GMT+8', () => {
    const d = new Date(Date.UTC(2026, 11, 4, 18, 30, 5));
    expect(api.formatProviderDateTime(d, '+08:00')).toBe('2026-12-05 02:30:05');
    expect(api.formatProviderDate(d, '+08:00')).toBe('20261205');
    expect(api.parseProviderDateTime('2026-12-05 02:30:05', '+08:00').toISOString()).toBe(d.toISOString());
  });

  test('legacy LIVE_API_ROOT values are normalised', () => {
    expect(api.readConfig({ LIVE_API_ROOT: 'https://h.example/api/merchant/' }).apiRoot).toBe('https://h.example');
    expect(api.readConfig({ LIVE_API_ROOT: 'https://h.example/' }).apiRoot).toBe('https://h.example');
  });

  test('local validation mirrors provider rules', () => {
    api.reloadConfig({ ...process.env, LIVE_MERCHANT_PREFIX: 'ab' });
    expect(() => api.assertLoginName('xx123456')).toThrow(expect.objectContaining({ code: '10000' }));
    expect(() => api.assertLoginName('ab1')).toThrow(expect.objectContaining({ code: '20002' }));
    expect(() => api.assertLoginName('ab12345-')).toThrow(expect.objectContaining({ code: '20006' }));
    expect(() => api.assertPassword('12345')).toThrow(expect.objectContaining({ code: '20003' }));
    expect(() => api.assertAmount(0)).toThrow(expect.objectContaining({ code: '30000' }));
    expect(() => api.assertTransferNo('x'.repeat(51))).toThrow(expect.objectContaining({ code: '30005' }));
    api.reloadConfig();
  });

  test('interfaces match docs.1roho.com §1.1 / §4 / §5', () => {
    const E2 = api.ENDPOINTS;
    expect(E2.checkMaintaince.path).toBe('/api/merchant/checkMaintaince/v1');
    expect(E2.ok).toMatchObject({ path: '/api/merchant/ok', get: true });
    expect(E2.agentTableNumber.path).toBe('/api/merchant/agentTableNumber/v1');
    expect(E2.lives.path).toBe('/data/merchant/lives/v2');
    for (const k of ['tryPlay', 'betLimit', 'betRecord']) expect(E2[k].deprecated).toBe(true);   // struck through in §1.1
    for (const k of ['create', 'fastGame', 'forwardGame']) expect(E2[k].versioned).toBe(true);
    const data = Object.values(E2).filter((e) => e.data);
    expect(data.every((e) => e.path.startsWith('/data/merchant/'))).toBe(true);
    for (const k of ['betHistoryRecord', 'reportAgent', 'reportPlayer', 'activityRecord', 'rewardRecordList', 'matchAccountChange',
      'queryAbnormalBettingData', 'goodRoadTables', 'playerIsOnline', 'getAnchorSchedulingOfDate', 'onlineUsers']) expect(E2[k].data).toBe(true);
  });

  test('§4.4 minimum deposit table', () => {
    expect(api.MIN_DEPOSIT.BDT).toBe(16);
    expect(api.MIN_DEPOSIT.CNY).toBe(1);
    expect(api.MIN_DEPOSIT.INR).toBe(13);
  });

  test('API version: v2 by default (no oddType), v1 on request', () => {
    expect(api.readConfig({}).apiVersion).toBe('v2');
    expect(api.readConfig({ DB_LIVE_API_VERSION: 'v1' }).apiVersion).toBe('v1');
    expect(api.readConfig({}).playerLanguage).toBe('en');
  });
});

describe('error matrix', () => {
  const all = ['200', '10000', ...Array.from({ length: 10 }, (_, i) => String(20000 + i)),
    ...['30000', '30001', '30002', '30003', '30004', '30005', '30006', '30007', '30008', '30009', '30010', '30011', '30012', '30016', '30017'],
    '40443', '40444', '40445', '40446', '40447',
    '90000', '90001', '90002', '90003', '90004', '90005', '90006', '90007', '90010', '91110', '91111', '92222', '93333', '93334', '93335',
    '94444', '95555', '96666', '97777', '97778', '97779', '97780', '97781', '98888', '97788', '99999'];

  test.each(all)('code %s is mapped', (code) => {
    expect(E.CODES[code]).toBeDefined();
  });

  test('money-safety classification', () => {
    for (const c of ['98888', '95555', '96666', '99999', '30006', '30008']) expect(new E.LiveApiError(c).isUncertain).toBe(true);
    for (const c of ['30001', '30002', '97777', '97778', '40445', '90005']) expect(new E.LiveApiError(c).isRejected).toBe(true);
    expect(new E.LiveApiError('TIMEOUT').isUncertain).toBe(true);
    expect(new E.LiveApiError('HTTP_503').isUncertain).toBe(true);
    expect(new E.LiveApiError('HTTP_404').isRejected).toBe(true);
    expect(new E.LiveApiError('12345').isUncertain).toBe(true); // unknown code → assume worst
  });

  test('rate-limit codes are retryable', () => {
    for (const c of ['40443', '40444', '40445', '40446', '40447', '94444']) expect(E.isRateLimited(c)).toBe(true);
    expect(E.isRateLimited('98888')).toBe(false);
  });

  test('user messages never leak merchant internals', () => {
    expect(new E.LiveApiError('92222').userMessage).not.toMatch(/whitelist|IP/i);
    expect(new E.LiveApiError('97779').userMessage).toMatch(/maintenance/i);
  });
});

describe('DB_LIVE_* configuration', () => {
  const base = { DB_LIVE_MERCHANT_CODE: '272AVA', DB_LIVE_SECRET_KEY: '0123456789abcdef', DB_LIVE_MD5_KEY: 'm' };

  test('defaults to the official hosts and transfer mode; DB_LIVE_* wins over LIVE_*', () => {
    const c = api.readConfig({ ...base, LIVE_MERCHANT_CODE: 'OLD' });
    expect(c.apiRoot).toBe('https://api.obothapi.com');
    expect(c.dataApiRoot).toBe('https://api-data.obothapi.com');
    expect(c.merchantCode).toBe('272AVA');
    expect(c.walletMode).toBe('transfer');
    expect(api.configProblems(c)).toEqual([]);
    expect(api.readConfig({ ...base, DB_LIVE_WALLET_MODE: 'SINGLE' }).walletMode).toBe('single');
  });

  test('the Line Provider parent code is rejected', () => {
    const c = api.readConfig({ ...base, DB_LIVE_MERCHANT_CODE: '9jenaa' });
    expect(api.configProblems(c).join()).toMatch(/parent code/);
    expect(api.isConfigured(c)).toBe(false);
  });

  test('non-BDT currency needs DB_LIVE_RATE; conversion never over-credits', () => {
    expect(api.configProblems(api.readConfig({ ...base, DB_LIVE_CURRENCY: 'LGC' })).join()).toMatch(/DB_LIVE_RATE/);
    const c = api.readConfig({ ...base, DB_LIVE_CURRENCY: 'LGC', DB_LIVE_RATE: '3' });
    expect(api.toProvider(10, c)).toBe(30);
    expect(api.fromProvider(10, c)).toBe(3.33);
    expect(api.fromProvider(10, api.readConfig(base))).toBe(10);
  });

  test('CBC mode with IV round-trips and matches a reference implementation', () => {
    const c = api.readConfig({ ...base, DB_LIVE_AES_MODE: 'cbc', DB_LIVE_AES_IV: 'iviviviviviviviv' });
    const enc = api.aesEncrypt('{"a":1}', c.aesKey, c);
    const d = crypto.createDecipheriv('aes-128-cbc', Buffer.from(c.aesKey), Buffer.from('iviviviviviviviv'));
    expect(Buffer.concat([d.update(Buffer.from(enc, 'base64')), d.final()]).toString()).toBe('{"a":1}');
    expect(api.configProblems(api.readConfig({ ...base, DB_LIVE_AES_MODE: 'cbc' })).join()).toMatch(/DB_LIVE_AES_IV/);
  });

  test('signature compare is constant-time and case-insensitive; mask hides values', () => {
    expect(api.signatureMatches('ABCDEF', 'abcdef')).toBe(true);
    expect(api.signatureMatches('ABCDEF', 'ABCDEE')).toBe(false);
    expect(api.signatureMatches('', '')).toBe(false);
    expect(api.mask('272AVA')).toBe('272***VA');
  });
});
