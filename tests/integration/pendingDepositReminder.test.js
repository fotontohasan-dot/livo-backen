// আটকে থাকা ডিপোজিটের ঘণ্টার মনে করানো: তালিকা ঠিক, ঘণ্টায় একবার, কিছু বদলায় না।
const mockSent = [];
let mockOut = { sent: true };
jest.mock('../../services/telegramNotify', () => ({ notifyTelegram: jest.fn(async (text, opts) => { mockSent.push({ text, opts }); return mockOut; }) }));
const { pool } = require('../../db');
const { runAs } = require('../../services/dbContext');
const { remind, buildMessage, waited, KEY } = require('../../services/pendingDepositReminder');
const scheduler = require('../../services/scheduler');
const h = require('../helpers/smsPhone');

const run = () => runAs('job', remind);
const age = (id, mins) => pool.query('UPDATE payment_requests SET created_at = NOW() - make_interval(mins => $2) WHERE id = $1', [id, mins]);
const lastSent = (mins) => pool.query('UPDATE sms_alerts SET at = NOW() - make_interval(mins => $2) WHERE key = $1', [KEY, mins]);
const stuck = async (mins, opts) => { const d = await h.newDeposit(opts); await age(d.id, mins); return d; };
const clean = async () => {
  await h.cleanupSms();
  await pool.query('DELETE FROM sms_alerts WHERE key = $1', [KEY]);
  await pool.query("UPDATE payment_requests SET status = 'cancelled' WHERE type = 'deposit' AND status = 'pending'");
};
beforeEach(async () => { await clean(); mockSent.length = 0; mockOut = { sent: true }; });
afterAll(clean);

test('আটকে থাকাগুলোর এক মেসেজ: পরিমাণ, TrxID, অপেক্ষা; ডিপোজিট বা ব্যালেন্স বদলায় না', async () => {
  const [a, b] = [await stuck(125, { amount: 700 }), await stuck(20, { amount: 300 })];
  await run();
  expect(mockSent).toHaveLength(1);
  const { text, opts } = mockSent[0];
  expect(opts.category).toBe('deposit');
  expect(text).toContain('2টা ডিপোজিট');
  expect(text).toContain('700.00 টাকা</b> (সাতশত টাকা)');
  expect(text).toContain('2 ঘণ্টা 5 মিনিট');
  expect(text).toContain('/pending');
  for (const d of [a, b]) {
    expect(text).toContain(`#${d.id}<`);
    expect(text).toContain(d.trx);
    expect([await h.coins(d.userId), await h.status(d.id)]).toEqual([0, 'pending']);
  }
});

test('একই ঘণ্টায় আর নয় (একসাথে দুটো চললেও); এক ঘণ্টা পরে আবার', async () => {
  await stuck(30);
  await Promise.all([run(), run()]);
  await run();
  expect(mockSent).toHaveLength(1);
  await lastSent(60);
  await run();
  expect(mockSent).toHaveLength(2);
});

test('নতুন, নিষ্পত্তি হওয়া, গেটওয়ের ডিপোজিট আর উইথড্র আসে না', async () => {
  await stuck(5);
  const done = await stuck(30); const gate = await stuck(30); const out = await stuck(30);
  await pool.query("UPDATE payment_requests SET status = 'rejected' WHERE id = $1", [done.id]);
  await pool.query("UPDATE payment_requests SET gateway = 'sslcommerz' WHERE id = $1", [gate.id]);
  await pool.query("UPDATE payment_requests SET type = 'withdraw' WHERE id = $1", [out.id]);
  await run();
  await pool.query("UPDATE payment_requests SET status = 'cancelled' WHERE id = $1", [out.id]);
  expect(mockSent).toHaveLength(0);
});

test('Telegram-এ না গেলে ৫ মিনিট পরে আবার, এক ঘণ্টা অপেক্ষা নয়', async () => {
  await stuck(30);
  mockOut = { sent: false, reason: 'network_error' };
  await run();
  mockOut = { sent: true };
  await run();
  expect(mockSent).toHaveLength(1);
  await lastSent(60); // ৫৫ + ৫ মিনিট
  await run();
  expect(mockSent).toHaveLength(2);
});

test('পেমেন্ট ফোন জোড়া থাকলে বট কেন অনুমোদন করেনি তা লেখা থাকে', async () => {
  await h.newPhone();
  await stuck(30);
  await run();
  expect(mockSent.map((m) => m.text).find((t) => t.includes('আটকে আছে'))).toContain('কারণ: SMS এখনো আসেনি');
});

test('অনেকগুলো হলে ১০টা দেখায়, বাকির সংখ্যা; ইউজারের লেখা HTML হয় না; Telegram-এর সীমার মধ্যে', () => {
  const rows = Array.from({ length: 10 }, (_, i) => ({ id: 1000000 + i, username: '<b>x', amount: '9999999.00', method: 'bkash', transaction_id: 'T'.repeat(90), minutes: 3000 }));
  const text = buildMessage(rows, 14, new Map(rows.map((r) => [r.id, 'ক'.repeat(400)])));
  expect(text).toContain('আরও 4টা');
  expect(text).not.toContain('<b>x');
  expect(text.length).toBeLessThan(4096);
  expect(waited(3000)).toBe('2 দিন 2 ঘণ্টা');
});

test('কাজটা শিডিউলে চালু', () => {
  expect(scheduler.JOB_DEFINITIONS.pending_deposit_reminder).toMatchObject({ defaultEnabled: true, defaultIntervalMs: 300000 });
});
