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
    expect(cfg.currencyParam).toBe('1');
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
      merchantCode: 'M123', userName: 'livo00000001', currency: '1', timestamp: String(ts), signature: expected
    });
    expect(body.signature).toMatch(/^[0-9a-f]{32}$/);
    expect(body).not.toHaveProperty('loginPassword');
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
    const es = readConfig('db-esports', {});
    expect(es.signMode).toBe('md5-sorted-key');
    expect(es.requestFormat).toBe('json');
  });
});
