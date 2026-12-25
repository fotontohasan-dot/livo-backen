// মালিকের তালিকার পরিস্থিতিগুলো এক জায়গায়: ঠিক লেনদেন একবার জমা হয়, বাকি সব pending থাকে। সব নাম্বার ও SMS বানানো।
// গেটওয়ের API timeout ও ব্যর্থতা: tests/unit/sslcommerzTimeout.test.js, tests/integration/sslcommerzPendingVerification.test.js
jest.mock('express-rate-limit', () => {
  const real = jest.requireActual('express-rate-limit');
  const off = () => (req, res, next) => next();
  return Object.assign(off, real, { rateLimit: off, default: off });
});
const mockSent = [];
jest.mock('../../services/telegramNotify', () => ({ ...jest.requireActual('../../services/telegramNotify'), notifyTelegram: jest.fn(async (text) => { mockSent.push(text); return { sent: true }; }) }));
const { pool } = require('../../db');
const { runAs } = require('../../services/dbContext');
const match = require('../../services/smsDeposit/match');
const jobs = require('../../services/smsDeposit/jobs');
const alerts = require('../../services/smsDeposit/alerts');
const h = require('../helpers/smsPhone');
const { uniquePhone } = require('../helpers/app');

const job = (fn) => runAs('job', fn);
const check = (d) => job(() => match.matchDeposit(d.id));
const money = async (d) => [await h.coins(d.userId), await h.status(d.id)];
async function stays(d, reason) {
  const out = await check(d);
  expect(await money(d)).toEqual([0, 'pending']);
  expect(out.failed).toContain(reason);
}
beforeEach(async () => { await h.cleanupSms(); mockSent.length = 0; });
afterAll(h.cleanupSms);

test('১. সঠিক লেনদেন: একবার জমা', async () => {
  const f = await h.newPhone(); const d = await h.newDeposit();
  await h.sms(f, { amount: 500, trx: d.trx, from: d.from });
  expect(await money(d)).toEqual([500, 'approved']);
});
test('২, ৪. ভুল পাঠানোর নাম্বার বা ভুল টাকা', async () => {
  const f = await h.newPhone();
  const a = await h.newDeposit(); await h.sms(f, { amount: 500, trx: a.trx, from: uniquePhone() }); await stays(a, 'number');
  const b = await h.newDeposit(); await h.sms(f, { amount: 499, trx: b.trx, from: b.from }); await stays(b, 'amount');
});
test('৩. টাকা মালিকের জোড়া নাম্বারে আসেনি: SMS নেই, বা জোড়া নয় এমন SIM-এ এসেছে', async () => {
  const f = await h.newPhone();
  const a = await h.newDeposit(); await stays(a, 'sms');
  const b = await h.newDeposit(); await h.sms(f, { amount: 500, trx: b.trx, from: b.from }, { sim: { id: '9', slot: 1 } }); await stays(b, 'device');
});
test('৫, ১২, ১৩. একই TrxID ও SMS বারবার, আরেক ইউজারের নামেও: একবারই জমা', async () => {
  const f = await h.newPhone(); const d = await h.newDeposit();
  const ev = h.event(f, h.receiveText(f, { amount: 500, trx: d.trx, from: d.from }));
  await Promise.all([1, 2, 3].map(() => h.call(f, 'event', ev))); await Promise.all([1, 2, 3].map(() => check(d)));
  expect(await money(d)).toEqual([500, 'approved']);
  await expect(h.newDeposit({ trx: d.trx, from: d.from })).rejects.toMatchObject({ code: '23505' });
});
test('৬. দেরিতে আসা SMS: রিজেক্ট নয়, pending; হাতে দেখা যায়', async () => {
  const f = await h.newPhone(); const d = await h.newDeposit();
  await h.sms(f, { amount: 500, trx: d.trx, from: d.from, at: Date.now() - 90 * 60 * 1000 }); await stays(d, 'fresh');
});
test('৭. জাল SMS: অন্য sender থেকে এলে জমাই হয় না; বানানো ব্যালেন্সে pending', async () => {
  const f = await h.newPhone(); const d = await h.newDeposit();
  await h.sms(f, { amount: 500, trx: d.trx, from: d.from, balance: 1501 }, { sender: 'bKash-BD' }); await stays(d, 'sms');
  await h.sms(f, { amount: 500, trx: d.trx, from: d.from, balance: 9000 }); await stays(d, 'balance');
});
test('৭ক. SMS-এ লেখা সময় ফোনে আসার সময়ের পরের', async () => {
  const f = await h.newPhone(); const d = await h.newDeposit(); const now = Date.now();
  await h.sms(f, { amount: 500, trx: d.trx, from: d.from, at: now }, { received_at: now - 20 * 60 * 1000 });
  await stays(d, 'clock');
});
test('৮, ৯. মাঝে SMS ছাড়া টাকা বেরোলে pending ও hold, Telegram-এ ফারাক কত; Cash Out-এর SMS থাকলে হিসাব মেলে', async () => {
  const f = await h.newPhone(); const a = await h.newDeposit();
  f.balance -= 200; await h.call(f, 'event', h.event(f, `Send Money Tk 200.00 to 01700000009 successful. Fee Tk 0.00. Balance Tk ${f.balance.toFixed(2)}. TrxID ${h.rnd()} at ${h.dhaka(Date.now())}`));
  await h.sms(f, { amount: 500, trx: a.trx, from: a.from }); expect(await money(a)).toEqual([500, 'approved']);
  f.balance -= 300; // SMS আসেনি
  const b = await h.newDeposit(); await h.sms(f, { amount: 500, trx: b.trx, from: b.from }); await stays(b, 'balance');
  await pool.query("UPDATE sms_records SET received_at = NOW() - INTERVAL '3 minutes' WHERE chain_state = 'waiting'");
  await job(() => jobs.tick()); await alerts.idle();
  expect((await h.account(f)).hold).toBe(true);
  expect(mockSent.filter((t) => t.includes('300.00 টাকা কম'))).toHaveLength(1);
});
test('১৪. আগের হিসাব নেই (ব্যালেন্স বসানো হয়নি)', async () => {
  const f = await h.newPhone({ balance: null, primed: false }); f.balance = 1000;
  const d = await h.newDeposit(); await h.sms(f, { amount: 500, trx: d.trx, from: d.from }); await stays(d, 'balance');
});
test('১৫. ডিপোজিটে দেওয়া তথ্য আর SMS আলাদা: SMS-এর তথ্যই ধরা হয়, না মিললে pending', async () => {
  const f = await h.newPhone(); const d = await h.newDeposit({ amount: 5000 });
  await h.sms(f, { amount: 50, trx: d.trx, from: d.from }); await stays(d, 'amount');
});
test('ফেরত যাওয়া লেনদেন: আগে এলে আর অটো নয়; জমা হওয়ার পরে এলে শুধু জানায়, টাকা নড়ে না', async () => {
  const f = await h.newPhone(); const back = (trx) => h.call(f, 'event', h.event(f, `Transaction reversed. Tk 500.00 TrxID ${trx} at ${h.dhaka(Date.now())}`));
  const [trx, from] = [h.rnd(), uniquePhone()];
  await h.sms(f, { amount: 500, trx, from }); await back(trx);
  await stays(await h.newDeposit({ trx, from }), 'unused');
  const d = await h.newDeposit(); await h.sms(f, { amount: 500, trx: d.trx, from: d.from }); await back(d.trx);
  expect(await money(d)).toEqual([500, 'approved']);
  expect(mockSent.filter((t) => t.includes('লেনদেন ফেরত গেছে'))).toHaveLength(2);
  expect(mockSent.filter((t) => t.includes(`ডিপোজিট #${d.id}-এ`))).toHaveLength(1);
});
test('বারবার রিজেক্ট হওয়া ইউজার: ৩টার পরে হাতে দেখা; ফল অডিট লগে', async () => {
  const f = await h.newPhone(); const userId = await h.newUser();
  for (let i = 0; i < 3; i++) { const x = await h.newDeposit({ userId }); await pool.query("UPDATE payment_requests SET status = 'rejected' WHERE id = $1", [x.id]); }
  const d = await h.newDeposit({ userId }); await h.sms(f, { amount: 500, trx: d.trx, from: d.from }); await stays(d, 'pattern');
  const log = (await pool.query("SELECT details FROM audit_logs WHERE action = 'PAYMENT_AUTO_CHECKED' AND details->>'requestId' = $1", [String(d.id)])).rows;
  expect(log).toHaveLength(1); expect(log[0].details).toMatchObject({ outcome: 'pending', failed: ['pattern'] });
});
