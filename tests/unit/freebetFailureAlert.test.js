// K8 — ফ্রি বেট নীরবে বাদ পড়া: গণনা + ঘণ্টায় ১টি অ্যালার্ট; ডিপোজিট-চলে-যাওয়ার আচরণ অক্ষুণ্ণ।
const fs = require('fs');
const path = require('path');

jest.mock('../../services/telegramNotify', () => ({ notifyTelegram: jest.fn().mockResolvedValue({ sent: true }) }));
const { notifyTelegram } = require('../../services/telegramNotify');
const alertSvc = require('../../services/freebetAlert');
const { grantFirstDepositFreeBet } = require('../../services/freebet');

const flush = () => new Promise((r) => setImmediate(r));

beforeEach(() => { alertSvc._resetForTest(); notifyTelegram.mockClear(); });

describe('recordFreeBetGrantFailure', () => {
  test('প্রথম ব্যর্থতায় অ্যালার্ট (category system), শুধু ইউজার-আইডি ও সংখ্যা', async () => {
    const r = alertSvc.recordFreeBetGrantFailure(42, { now: 1_000_000 });
    await flush();
    expect(r).toEqual({ counted: true, alerted: true });
    expect(notifyTelegram).toHaveBeenCalledTimes(1);
    const [text, opts] = notifyTelegram.mock.calls[0];
    expect(text).toContain('ফ্রি বেট দিতে ব্যর্থ');
    expect(text).toContain('42');
    expect(opts.category).toBe('system');
    expect(text).not.toMatch(/token|password|secret|postgres:\/\//i);
  });

  test('এক ঘণ্টার মধ্যে আর অ্যালার্ট নয়, কিন্তু গণনা বাড়ে', async () => {
    const t0 = 5_000_000;
    alertSvc.recordFreeBetGrantFailure(1, { now: t0 });
    alertSvc.recordFreeBetGrantFailure(2, { now: t0 + 10 * 60 * 1000 });
    alertSvc.recordFreeBetGrantFailure(3, { now: t0 + alertSvc.ALERT_INTERVAL_MS - 1 });
    await flush();
    expect(notifyTelegram).toHaveBeenCalledTimes(1);
    expect(alertSvc.getFreeBetFailureCount()).toBe(3);
  });

  test('এক ঘণ্টা পর আবার অ্যালার্ট, মেসেজে জমে থাকা সংখ্যা', async () => {
    const t0 = 9_000_000;
    alertSvc.recordFreeBetGrantFailure(1, { now: t0 });
    alertSvc.recordFreeBetGrantFailure(2, { now: t0 + 1000 });
    alertSvc.recordFreeBetGrantFailure(3, { now: t0 + 2000 });
    alertSvc.recordFreeBetGrantFailure(4, { now: t0 + alertSvc.ALERT_INTERVAL_MS });
    await flush();
    expect(notifyTelegram).toHaveBeenCalledTimes(2);
    expect(notifyTelegram.mock.calls[1][0]).toContain('ইউজার আইডি: 4');
    expect(notifyTelegram.mock.calls[1][0]).toMatch(/মোট ব্যর্থতা: 3/);
  });

  test('টেলিগ্রাম ব্যর্থ/throw করলেও কখনো throw করে না', async () => {
    const boom = jest.fn(() => { throw new Error('tg down'); });
    expect(() => alertSvc.recordFreeBetGrantFailure(7, { now: 1, notify: boom })).not.toThrow();
    const rej = jest.fn().mockRejectedValue(new Error('tg rejected'));
    alertSvc._resetForTest();
    expect(() => alertSvc.recordFreeBetGrantFailure(8, { now: 1, notify: rej })).not.toThrow();
    await flush();
  });

  test('অবৈধ ইউজার-আইডিতেও মেসেজ বানায়, কোনো ইনজেকশন নয়', async () => {
    alertSvc.recordFreeBetGrantFailure('<script>x</script>', { now: 1 });
    await flush();
    expect(notifyTelegram.mock.calls[0][0]).not.toContain('<script>');
  });
});

describe('grantFirstDepositFreeBet — ব্যর্থতায় আচরণ অপরিবর্তিত + গণনা', () => {
  const REQ = { type: 'deposit', want_bonus: false, amount: 1000, user_id: 99 };
  function fakeClient(failOn) {
    const calls = [];
    return {
      calls,
      query: jest.fn(async (sql) => {
        calls.push(String(sql));
        if (failOn && String(sql).includes(failOn)) throw new Error('db boom');
        return { rowCount: 0, rows: [] };
      }),
    };
  }

  test('ফ্রি বেট অংশে এরর: ০ ফেরত, SAVEPOINT রোলব্যাক, এবং ব্যর্থতা গোনা + অ্যালার্ট', async () => {
    const c = fakeClient('SELECT 1 FROM free_bets');
    const spy = jest.spyOn(console, 'error').mockImplementation(() => {});
    const r = await grantFirstDepositFreeBet(c, REQ);
    spy.mockRestore();
    await flush();
    expect(r).toBe(0);
    expect(c.calls).toContain('ROLLBACK TO SAVEPOINT first_deposit_freebet');
    expect(c.calls).toContain('RELEASE SAVEPOINT first_deposit_freebet');
    expect(alertSvc.getFreeBetFailureCount()).toBe(1);
    expect(notifyTelegram).toHaveBeenCalledTimes(1);
  });

  test('SAVEPOINT নিজেই ব্যর্থ: ০ ফেরত + গণনা', async () => {
    const c = fakeClient('SAVEPOINT first_deposit_freebet');
    const spy = jest.spyOn(console, 'error').mockImplementation(() => {});
    const r = await grantFirstDepositFreeBet(c, REQ);
    spy.mockRestore();
    expect(r).toBe(0);
    expect(alertSvc.getFreeBetFailureCount()).toBe(1);
  });

  test('সফল/যোগ্য-নয় পথে কোনো ব্যর্থতা গোনা হয় না', async () => {
    const ok = fakeClient(null); // exists.rowCount=0 → grantFreeBetWithClient চলে (insert rowCount=0 → granted=false) → ০
    await grantFirstDepositFreeBet(ok, REQ);
    await grantFirstDepositFreeBet(fakeClient(null), { ...REQ, amount: 100 });      // যোগ্য নয়
    await grantFirstDepositFreeBet(fakeClient(null), { ...REQ, want_bonus: true }); // বোনাস নেওয়া
    expect(alertSvc.getFreeBetFailureCount()).toBe(0);
    expect(notifyTelegram).not.toHaveBeenCalled();
  });
});

describe('ডক ও মেট্রিক', () => {
  test('docs/ALERTS.md-এ নতুন অ্যালার্ট লেখা আছে', () => {
    const md = fs.readFileSync(path.join(__dirname, '../../docs/ALERTS.md'), 'utf8');
    expect(md).toContain('bet420_freebet_grant_failures_total');
    expect(md).toContain('ফ্রি বেট দিতে ব্যর্থ');
    expect(md).toMatch(/ঘণ্টায় \*\*?১টি|ঘণ্টায় ১টি/);
  });
  test('metrics.js incFreeBetGrantFailure এক্সপোর্ট করে', () => {
    expect(typeof require('../../services/metrics').incFreeBetGrantFailure).toBe('function');
  });
});
