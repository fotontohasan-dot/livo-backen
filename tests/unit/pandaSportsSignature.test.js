// tests/unit/pandaSportsSignature.test.js
// Panda Sports (TY) — প্রোভাইডারের নমুনা tyDemo.java (POST /api/user/create)-এর সাথে হুবহু মেলানো:
//   form-urlencoded { merchantCode, userName, timestamp(ms), currency: 1, signature }
//   signature = md5( md5(userName&merchantCode&timestamp) & md5Key ), ৩২ অক্ষর ছোট হাতের

const crypto = require('crypto');
const { readConfig, configProblems } = require('../../services/dbGaming/config');
const client = require('../../services/dbGaming/client');

const md5 = (s) => crypto.createHash('md5').update(s, 'utf8').digest('hex');
const ENV = {
  PANDA_SPORTS_API_URL: 'https://api.example.test',
  PANDA_SPORTS_MERCHANT_CODE: 'M123',
  PANDA_SPORTS_MD5_KEY: 'k3y-from-provider'
};

describe('Panda Sports — tyDemo.java অনুযায়ী অনুরোধ', () => {
  test('শুধু API_URL + MERCHANT_CODE + MD5_KEY দিলেই চালু', () => {
    const cfg = readConfig('panda-sports', ENV);
    expect(configProblems(cfg)).toEqual([]);
    expect(cfg.signMode).toBe('md5-double');
    expect(cfg.requestFormat).toBe('form');
    expect(cfg.sendPassword).toBe(false);
    expect(cfg.currencyParam).toBe('44'); // Appendix → Supported currency: 44 = BDT
    expect(cfg.successCodes).toEqual(['0000']);
    expect(cfg.walletMode).toBe('single'); // provider confirmed Single Wallet
    expect(readConfig('db-slots', {}).walletMode).toBe('single'); // DB Slots: Single Wallet too (slotsSeamless.js)
  });

  test('/api/user/create — বডি ও signature জাভা নমুনার সাথে হুবহু', () => {
    const cfg = readConfig('panda-sports', ENV);
    const ts = 1765000000000;
    const req = client.buildRequest(cfg, 'register', { account: 'livo00000001', currency: cfg.currencyParam, timestamp: ts });
    expect(req.url).toBe('https://api.example.test/api/user/create');
    expect(req.headers['Content-Type']).toBe('application/x-www-form-urlencoded');

    const body = Object.fromEntries(new URLSearchParams(req.body));
    const expected = md5(`${md5(`livo00000001&M123&${ts}`)}&k3y-from-provider`);
    expect(body).toEqual({
      merchantCode: 'M123', userName: 'livo00000001', currency: '44', timestamp: String(ts), signature: expected
    });
    expect(body.signature).toMatch(/^[0-9a-f]{32}$/);
    expect(body).not.toHaveProperty('loginPassword');
  });

  test('User Login: /api/user/login, terminal pc|mobile, currency, only documented fields, signed', () => {
    const cfg = readConfig('panda-sports', ENV);
    expect([cfg.devicePc, cfg.deviceMobile]).toEqual(['pc', 'mobile']);
    const req = client.buildRequest(cfg, 'login', {
      account: 'u1', device: cfg.deviceMobile, currency: cfg.currencyParam, lang: 'en', ip: '1.2.3.4',
      gameId: 'x', password: 'nope', returnUrl: 'https://bet420.net/games', timestamp: 5
    });
    expect(req.url).toBe('https://api.example.test/api/user/login');
    const body = Object.fromEntries(new URLSearchParams(req.body));
    expect(Object.keys(body).sort()).toEqual(['callbackUrl', 'currency', 'ip', 'language', 'merchantCode', 'signature', 'terminal', 'timestamp', 'userName']);
    expect(body).toMatchObject({ terminal: 'mobile', currency: '44', language: 'en' });
    expect(body.signature).toBe(md5(`${md5('M123&u1&mobile&5')}&k3y-from-provider`));
  });

  test('login answer: url / loginUrl from the doc example', () => {
    const data = { userId: '1', domain: 'https://h5.pandasports.live', loginUrl: 'https://h5.pandasports.live?token=abc', url: 'https://h5.pandasports.live?token=abc&activity=1' };
    expect(client.extractLaunchUrl(data)).toBe('https://h5.pandasports.live?token=abc&activity=1');
  });

  test('"0000" সফল হিসেবে ধরা হয়', () => {
    const cfg = readConfig('panda-sports', ENV);
    expect(client.interpret(cfg, 'login', { status: true, msg: 'success', code: '0000', data: { url: 'https://x/y' } }).ok).toBe(true);
    expect(client.interpret(cfg, 'login', { status: false, msg: 'bad', code: '1001' }).ok).toBe(false);
  });

  test('env দিয়ে প্রতি অপারেশনের সাইন-ফিল্ড বদলানো যায়', () => {
    const cfg = readConfig('panda-sports', { ...ENV, PANDA_SPORTS_SIGN_FIELDS_DEPOSIT: 'userName,transferId,amount,merchantCode,timestamp' });
    const req = client.buildRequest(cfg, 'deposit', { account: 'u1', orderNo: 'T9', amount: 50, timestamp: 1 });
    const body = Object.fromEntries(new URLSearchParams(req.body));
    expect(body.signature).toBe(md5(`${md5('u1&T9&50&M123&1')}&k3y-from-provider`));
  });

  test('পুরনো SECRET_KEY নামও চলে; অন্য প্রোভাইডারের ডিফল্ট বদলায়নি', () => {
    const cfg = readConfig('panda-sports', { ...ENV, PANDA_SPORTS_MD5_KEY: '', PANDA_SPORTS_SECRET_KEY: 's' });
    expect(configProblems(cfg)).toEqual([]);
    // each provider keeps its own doc-verified defaults
    expect(readConfig('db-slots', {}).signMode).toBe('slots-aes');
    expect(readConfig('db-esports', {}).signMode).toBe('md5-sorted-inline');
  });
});

// Provider "Merchant dock API" doc (Dec 2026): health probe, bet list V2, get-a-transaction
describe('Panda Sports — doc endpoints (probe / bet list / transaction)', () => {
  const ts = 1765000000000;
  const body = (req) => Object.fromEntries(new URLSearchParams(req.body));

  test('health probe → /api/user/checkUserOnline, md5(md5(merchantCode&userName&timestamp)&key)', () => {
    const cfg = readConfig('panda-sports', ENV);
    const req = client.buildRequest(cfg, 'probe', { account: 'livo00000001', currency: cfg.currencyParam, timestamp: ts });
    expect(req.url).toBe('https://api.example.test/api/user/checkUserOnline');
    expect(body(req)).toEqual({
      userName: 'livo00000001', merchantCode: 'M123', timestamp: String(ts),
      signature: md5(`${md5(`M123&livo00000001&${ts}`)}&k3y-from-provider`)
    });
  });

  test('bet list → /api/bet/queryBetListV2, md5(md5(merchantCode&startTime&endTime&timestamp)&key)', () => {
    const cfg = readConfig('panda-sports', ENV);
    expect(cfg.syncTimeFormat).toBe('ms');
    const req = client.buildRequest(cfg, 'betRecords', { startTime: 1764990000000, endTime: 1764991800000, page: 2, pageSize: 200, timestamp: ts });
    expect(req.url).toBe('https://api.example.test/api/bet/queryBetListV2');
    expect(body(req)).toEqual({
      merchantCode: 'M123', startTime: '1764990000000', endTime: '1764991800000', pageNum: '2', pageSize: '200', timestamp: String(ts),
      signature: md5(`${md5(`M123&1764990000000&1764991800000&${ts}`)}&k3y-from-provider`)
    });
  });

  test('get a transaction → /api/fund/getTransferRecord, md5(md5(merchantCode&transferId&timestamp)&key)', () => {
    const cfg = readConfig('panda-sports', ENV);
    const req = client.buildRequest(cfg, 'transferQuery', { account: 'livo00000001', orderNo: '1234567890123456789', timestamp: ts });
    expect(req.url).toBe('https://api.example.test/api/fund/getTransferRecord');
    expect(body(req)).toEqual({
      merchantCode: 'M123', transferId: '1234567890123456789', timestamp: String(ts),
      signature: md5(`${md5(`M123&1234567890123456789&${ts}`)}&k3y-from-provider`)
    });
  });

  test('"player repeat" (2003) counts as already exists', () => {
    expect(readConfig('panda-sports', ENV).existsCodes).toEqual(['2003']);
  });
});
