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
  // SMS-এর ইতিহাস অসম্পূর্ণ থাকলে পরেরটাও আন্দাজে অনুমোদন নয়
  const c = await h.newDeposit(); await h.sms(f, { amount: 500, trx: c.trx, from: c.from }); await stays(c, 'balance');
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
test('না মেলার কারণ অডিট লগে', async () => {
  const f = await h.newPhone(); const d = await h.newDeposit();
  await h.sms(f, { amount: 499, trx: d.trx, from: d.from }); await stays(d, 'amount');
  const log = (await pool.query("SELECT details FROM audit_logs WHERE action = 'PAYMENT_AUTO_CHECKED' AND details->>'requestId' = $1", [String(d.id)])).rows;
  expect(log).toHaveLength(1); expect(log[0].details).toMatchObject({ outcome: 'pending', failed: ['amount'] });
});

test('জমা হওয়ার পরে টাকা ফেরত: একবার জানায়, অডিট লগ, অপেক্ষমাণ উইথড্রয়ালের কথা; টাকা ও উইথড্রয়াল নড়ে না; পরের ডিপোজিট হাতে', async () => {
  const f = await h.newPhone(); const d = await h.newDeposit();
  await h.sms(f, { amount: 500, trx: d.trx, from: d.from }); expect(await money(d)).toEqual([500, 'approved']);
  const w = await h.newDeposit({ userId: d.userId, type: 'withdraw', amount: 100 });
  for (let i = 0; i < 2; i++) await h.call(f, 'event', h.event(f, `Transaction reversed. Tk 500.00 TrxID ${d.trx} at ${h.dhaka(Date.now())}`));
  expect(await money(d)).toEqual([500, 'approved']); expect(await h.status(w.id)).toBe('pending');
  const sent = mockSent.filter((t) => t.includes(`ডিপোজিট #${d.id}-এ`));
  expect(sent).toHaveLength(1); expect(sent[0]).toContain('১টা উইথড্রয়াল'.replace('১', '1'));
  expect((await pool.query("SELECT 1 FROM audit_logs WHERE action = 'PAYMENT_VOID_SMS' AND details->>'requestId' = $1", [String(d.id)])).rowCount).toBeGreaterThan(0);
  const next = await h.newDeposit({ userId: d.userId }); await h.sms(f, { amount: 500, trx: next.trx, from: next.from });
  expect((await check(next)).failed).toContain('returned'); expect(await h.status(next.id)).toBe('pending');
  // মালিক রিভার্স করলে একবারই কাটে, SMS আবার কাজে লাগে না
  const { reverseDeposit } = require('../../services/depositReversal');
  const admin = await h.newUser();
  expect((await reverseDeposit({ depositId: d.id, adminId: admin, reason: 'test' })).ok).toBe(true);
  expect((await reverseDeposit({ depositId: d.id, adminId: admin, reason: 'test' })).result).toBe('already_reversed');
  expect(await money(d)).toEqual([0, 'reversed']); expect((await h.record(d.trx)).status).toBe('used');
});
test.each(['reversed', 'failed', 'cancelled'])('%s SMS আসল SMS-এর আগে এলেও অটো নয়', async (word) => {
  const f = await h.newPhone(); const d = await h.newDeposit();
  await h.call(f, 'event', h.event(f, `Transaction ${word}. Tk 500.00 TrxID ${d.trx} at ${h.dhaka(Date.now())}`));
  await h.sms(f, { amount: 500, trx: d.trx, from: d.from }); await stays(d, 'unused');
});
test('জমা দেওয়ার অনেক পরে হওয়া লেনদেন', async () => {
  const f = await h.newPhone(); const d = await h.newDeposit();
  await pool.query("UPDATE payment_requests SET created_at = NOW() - INTERVAL '30 minutes' WHERE id = $1", [d.id]);
  await h.sms(f, { amount: 500, trx: d.trx, from: d.from }); await stays(d, 'submitted');
});
test('এজেন্ট: ছোট একটা SMS দেরিতে এলে বড়টা আগে মিলতে পারে; টাকা ভুল জমা হয় না, শেষ ব্যালেন্স আসলটার সমান, নাম্বার hold হয়', async () => {
  const f = await h.newPhone({ type: 'agent' }); // 1001
  const text = (d, bal) => `Cash Out Tk ${d.amount.toFixed(2)} from ${d.from} successful. Fee Tk 0.00. Balance Tk ${bal}. TrxID ${d.trx} at ${h.dhaka(Date.now())}`;
  const [small, big] = [await h.newDeposit({ amount: 1 }), await h.newDeposit({ amount: 5000 })];
  await h.call(f, 'event', h.event(f, text(big, '6022.00'))); await h.call(f, 'event', h.event(f, text(small, '1002.00')));
  expect(await money(big)).toEqual([5000, 'approved']); expect(await money(small)).toEqual([0, 'pending']);
  await pool.query("UPDATE sms_records SET received_at = NOW() - INTERVAL '3 minutes' WHERE chain_state = 'waiting'"); await job(() => jobs.tick());
  expect(await h.account(f)).toMatchObject({ balance: '6022.00', hold: true });
});

test('একই এজেন্ট থেকে দিনে ১৫ বার, আলাদা ইউজারের জন্যও, মাঝে ব্যালেন্স প্রায় শেষ হয়ে আবার: সব আলাদা যাচাই হয়ে জমা; মাঝের একটা ভুল শুধু নিজে আটকায়', async () => {
  const f = await h.newPhone(); const agent = uniquePhone(); const same = await h.newUser(); const ds = [];
  await pool.query("INSERT INTO sms_formats (format_key, template_hash) VALUES ('bkash.cash_in', $1) ON CONFLICT (format_key) DO UPDATE SET template_hash = EXCLUDED.template_hash", [require('../../services/smsDeposit/parser').BY_KEY.get('bkash.cash_in').hash]);
  const cashIn = (d, balance) => h.call(f, 'event', h.event(f, `Cash In Tk ${d.amount}.00 from ${agent} successful. Fee Tk 0.00. Balance Tk ${balance.toFixed(2)}. TrxID ${d.trx} at ${h.dhaka(Date.now())}. Download App: https://bKa.sh/8app`));
  for (let i = 0; i < 15; i++) {
    if (i === 7) {
      const wrong = await h.newDeposit({ from: agent }); await cashIn(wrong, 99999); await stays(wrong, 'balance');
      await pool.query("UPDATE sms_records SET received_at = NOW() - INTERVAL '3 minutes' WHERE chain_state = 'waiting'"); await job(() => jobs.tick());
      const out = f.balance - 1; f.balance = 1; // সব টাকা বেরিয়ে গেছে
      await h.call(f, 'event', h.event(f, `Send Money Tk ${out.toFixed(2)} to 01700000009 successful. Fee Tk 0.00. Balance Tk 1.00. TrxID ${h.rnd()} at ${h.dhaka(Date.now())}`));
    }
    const d = await h.newDeposit({ from: agent, ...(i % 2 ? { userId: same } : {}) }); ds.push(d);
    f.balance += 500; await cashIn(d, f.balance);
  }
  expect(await Promise.all(ds.map((d) => h.status(d.id)))).toEqual(Array(15).fill('approved'));
  expect((await h.account(f)).hold).toBe(false);
});

test('মালিকের উদাহরণ: ৫০০ → ৩০০ → ২০০ → ডিপোজিটে ৭০০ → ০ → কমিশনে ৩০ → ডিপোজিটে ১৩০; তারপর ৬০০ টাকার ফেক pending ও Telegram-এ', async () => {
  const f = await h.newPhone({ balance: 499 }); // প্রথম SMS-এ ৫০০
  const at = () => h.dhaka(Date.now());
  const send = (amount) => { f.balance -= amount; return h.call(f, 'event', h.event(f, `Send Money Tk ${amount}.00 to 01700000009 successful. Fee Tk 0.00. Balance Tk ${f.balance.toFixed(2)}. TrxID ${h.rnd()} at ${at()}`)); };
  await send(200); await send(100);
  const a = await h.newDeposit({ amount: 500 }); await h.sms(f, { amount: 500, trx: a.trx, from: a.from });
  expect(await money(a)).toEqual([500, 'approved']); expect(f.balance).toBe(700);
  await send(700); expect((await h.account(f)).balance).toBe('0.00');
  f.balance = 30; const bonus = h.event(f, `Agent commission Tk 30.00 credited. Balance Tk 30.00. TrxID ${h.rnd()} at ${at()}`);
  await h.call(f, 'event', bonus); await h.call(f, 'event', { ...bonus, event_id: h.rnd(20) });
  expect((await h.account(f)).balance).toBe('30.00');
  // আগের ও পরের ব্যালেন্স প্রতিটা লেনদেনে
  expect((await pool.query('SELECT prev_balance, balance FROM sms_records WHERE balance_ok ORDER BY id')).rows.map((x) => [+x.prev_balance, +x.balance])).toEqual([[499, 500], [500, 300], [300, 200], [200, 700], [700, 0], [0, 30]]);
  const b = await h.newDeposit({ amount: 100 }); await h.sms(f, { amount: 100, trx: b.trx, from: b.from });
  expect(await money(b)).toEqual([100, 'approved']); expect((await h.account(f)).balance).toBe('130.00');

  const fake = await h.newDeposit({ amount: 600 }); await h.sms(f, { amount: 600, trx: fake.trx, from: fake.from, balance: 9600 });
  const none = await h.newDeposit({ amount: 600 }); // SMS-ই নেই
  await pool.query("UPDATE sms_records SET received_at = NOW() - INTERVAL '3 minutes' WHERE chain_state = 'waiting'");
  await pool.query("UPDATE payment_requests SET created_at = NOW() - INTERVAL '11 minutes' WHERE id = $1", [none.id]);
  await pool.query('UPDATE sms_devices SET last_seen_at = NOW()');
  await pool.query("UPDATE payment_requests SET status = 'cancelled' WHERE status = 'pending' AND type = 'deposit' AND id <> ALL($1::int[])", [[fake.id, none.id]]); // শেয়ার করা টেস্ট DB-র পুরনোগুলো
  const posts = jest.spyOn(alerts, 'post');
  await job(() => jobs.tick()); await job(() => jobs.tick());
  const about = (d) => posts.mock.calls.filter(([k]) => k === `fake:${d.id}`).map(([, x]) => x.note);
  expect(about(fake)).toEqual([expect.stringContaining('ব্যালেন্সে যোগ হয়নি')]); expect(about(none)).toEqual([expect.stringContaining('কোনো জোড়া নাম্বারে আসেনি')]);
  expect(about(fake)[0]).toContain(`${f.number} (bkash পার্সোনাল)`);
  posts.mockRestore();
  for (const d of [fake, none]) expect(await money(d)).toEqual([0, 'pending']);
  // এর পরেও আসল ডিপোজিট চলে
  const c = await h.newDeposit({ amount: 100 }); await h.sms(f, { amount: 100, trx: c.trx, from: c.from }); expect(await money(c)).toEqual([100, 'approved']);
});
test('ফোন বন্ধ থাকলে SMS না আসাকে ফেক বলা হয় না', async () => {
  const f = await h.newPhone(); const d = await h.newDeposit();
  await pool.query("UPDATE payment_requests SET created_at = NOW() - INTERVAL '11 minutes' WHERE id = $1", [d.id]);
  await pool.query("UPDATE sms_devices SET last_seen_at = NOW() - INTERVAL '12 minutes' WHERE id = $1", [f.deviceId]);
  await job(() => jobs.tick());
  expect((await pool.query("SELECT 1 FROM sms_alerts WHERE key = $1", [`fake:${d.id}`])).rowCount).toBe(0);
});
test('ইউজার ভুল নাম্বার দিয়ে পরে বাতিল করে ঠিক দিলে সাথে সাথে জমা', async () => {
  const f = await h.newPhone(); const wrong = await h.newDeposit(); const from = uniquePhone();
  await h.sms(f, { amount: 500, trx: wrong.trx, from }); await stays(wrong, 'number');
  await pool.query("UPDATE payment_requests SET status = 'cancelled' WHERE id = $1", [wrong.id]);
  const right = await h.newDeposit({ userId: wrong.userId, trx: wrong.trx, from });
  expect((await job(() => match.onDepositCreated(right.id, 'bkash'))).approved).toBe(true);
  expect(await money(right)).toEqual([500, 'approved']);
});

test('রিফান্ডের SMS ব্যালেন্সে মিললে হিসাবে ধরা হয়, পরের ডিপোজিট চলে', async () => {
  const f = await h.newPhone(); // 1001
  f.balance = 1051; await h.call(f, 'event', h.event(f, `Transaction refunded Tk 50.00. Balance Tk 1051.00. TrxID ${h.rnd()} at ${h.dhaka(Date.now())}`));
  expect((await h.account(f)).balance).toBe('1051.00');
  const d = await h.newDeposit(); await h.sms(f, { amount: 500, trx: d.trx, from: d.from }); expect(await money(d)).toEqual([500, 'approved']);
});

describe('দোকানদারের বিল', () => {
  const pay = async (f, amount, { fee = 0, trx = h.rnd() } = {}) => expect((await h.call(f, 'event', h.event(f, `Bill successfully paid.\nBiller: TEST\nMMYYYY/Contact: 102026\nA/C: 90000000\nAmount: Tk ${amount}.00\nFee: Tk ${fee}.00\nTrxID: ${trx} at ${h.dhaka(Date.now())}`))).status).toBe(200);
  test('একই টাকার দুটো বিল, ফিসহ একটা: পরের ডিপোজিটে ব্যালেন্স মিলে অটো; একই বিলের SMS দুবার এলেও একবার', async () => {
    const f = await h.newPhone({ balance: 4999 }); const trx = h.rnd(); // ৫০০০
    await pay(f, 900, { trx }); await pay(f, 900, { trx }); await pay(f, 900); await pay(f, 200, { fee: 5 });
    await pool.query("UPDATE sms_records SET received_at = NOW() - INTERVAL '3 minutes' WHERE chain_state = 'waiting'"); await job(() => jobs.tick());
    expect((await h.account(f)).hold).toBe(false); expect(mockSent.filter((t) => t.includes('অচেনা') || t.includes('মিলছে না'))).toHaveLength(0);
    f.balance = 2995; const d = await h.newDeposit(); await h.sms(f, { amount: 500, trx: d.trx, from: d.from });
    expect(await money(d)).toEqual([500, 'approved']); expect((await h.account(f)).balance).toBe('3495.00');
    expect(await h.record(trx)).toMatchObject({ prev_balance: '5000.00', balance: '4100.00', kind: 'out', status: 'used' });
  });
  test('বিলের পরে ফেক: ব্যালেন্স না মিললে pending, তারপর আসলটা চলে', async () => {
    const f = await h.newPhone({ balance: 1999 }); await pay(f, 500); // ২০০০ → ১৫০০
    const fake = await h.newDeposit(); await h.sms(f, { amount: 500, trx: fake.trx, from: fake.from, balance: 2600 }); await stays(fake, 'balance');
    f.balance = 1500; const d = await h.newDeposit(); await h.sms(f, { amount: 500, trx: d.trx, from: d.from }); expect(await money(d)).toEqual([500, 'approved']);
    expect((await h.account(f)).balance).toBe('2000.00');
  });
  test('এজেন্ট নাম্বারে বিলের কমিশন ব্যালেন্সে যোগ হলেও মেলে, এর বেশি হলে নয়', async () => {
    for (const [balance, result] of [['2003.00', 'approved'], ['2005.01', 'pending']]) {
      await h.cleanupSms();
      const f = await h.newPhone({ type: 'agent', balance: 1999 }); await pay(f, 500); // বিল ও ডিপোজিট, দুটোতেই কমিশন সর্বোচ্চ ২.৫০
      const d = await h.newDeposit(); const text = `Cash Out Tk 500.00 from ${d.from} successful. Fee Tk 0.00. Balance Tk ${balance}. TrxID ${d.trx} at ${h.dhaka(Date.now())}`;
      await h.call(f, 'event', h.event(f, text)); expect(await h.status(d.id)).toBe(result);
    }
  });
  test('ব্যালেন্স বসানোর পরে প্রথমে বিল এলেও প্রথম ডিপোজিট থেকেই অটো', async () => {
    const f = await h.newPhone({ primed: false }); await pay(f, 100); f.balance = 900;
    const d = await h.newDeposit(); await h.sms(f, { amount: 500, trx: d.trx, from: d.from }); expect(await money(d)).toEqual([500, 'approved']);
  });
});

test('ব্যালেন্স না মিললে সাথে সাথে Telegram-এর লেখায় কত থাকার কথা আর কত আছে; SMS আগে বা ডিপোজিট আগে, দুভাবেই', async () => {
  const f = await h.newPhone(); // 1001
  const posts = jest.spyOn(alerts, 'post');
  const a = await h.newDeposit(); await h.sms(f, { amount: 500, trx: a.trx, from: a.from, balance: 1200 });
  const note = posts.mock.calls.find(([k]) => k.startsWith(`pending:${a.id}:`))[1].note; posts.mockRestore();
  expect(note).toContain('থাকার কথা 1501.00, SMS-এ 1200.00');
  const [trx, from] = [h.rnd(), uniquePhone()]; await h.sms(f, { amount: 500, trx, from, balance: 1300 });
  const b = await h.newDeposit({ trx, from });
  expect((await job(() => match.onDepositCreated(b.id, 'bkash'))).note).toContain('থাকার কথা 1501.00, SMS-এ 1300.00');
});

describe('আগের SMS থেকে নিজে হিসাব শুরু', () => {
  const admin = require('../../services/smsDeposit/admin');
  const MIN = 60 * 1000;
  /** জোড়া লাগানো ফোন, এখনো কোনো নাম্বার জোড়া নয় */
  async function bare() {
    const f = await h.newPhone({ primed: false });
    await pool.query('DELETE FROM sms_accounts WHERE id = $1', [f.accountId]);
    await h.call(f, 'heartbeat', { sims: [{ id: '1', slot: 0 }] });
    return f;
  }
  const text = (kind, amount, balance, { trx = h.rnd(), from = '01700000001', at = Date.now() } = {}) => (kind === 'in'
    ? `You have received Tk ${amount}.00 from ${from}. Fee Tk 0.00. Balance Tk ${balance}. TrxID ${trx} at ${h.dhaka(at)}`
    : `Send Money Tk ${amount}.00 to 01700000009 successful. Fee Tk 0.00. Balance Tk ${balance}. TrxID ${trx} at ${h.dhaka(at)}`);
  const old = (f, body, ago) => h.call(f, 'event', h.event(f, body, { source: 'catchup', received_at: Date.now() - ago }));
  const link = async (f) => { f.accountId = (await job(() => admin.saveAccount({ sim: `${f.deviceId}|1`, payment_method_id: f.methodId }, null))).account.id; await pool.query("UPDATE sms_accounts SET mode = 'on' WHERE id = $1", [f.accountId]); return h.account(f); };

  test('মালিকের উদাহরণ: শেষ SMS-এ ৫৩০.৪২, তারপর ১০০ এলে ৬৩০.৪২: প্রথম ডিপোজিটই অটো, হাতে কিছু বসাতে হয় না', async () => {
    const f = await bare();
    await old(f, text('in', 700, '700.42'), 3 * 24 * 60 * MIN); await old(f, text('out', 170, '530.42'), 60 * MIN);
    expect(await link(f)).toMatchObject({ balance: '530.42', hold: false });
    const [trx, from] = [h.rnd(), uniquePhone()];
    await h.call(f, 'event', h.event(f, text('in', 100, '630.42', { trx, from })));
    const d = await h.newDeposit({ amount: 100, trx, from }); expect((await job(() => match.onDepositCreated(d.id, 'bkash'))).approved).toBe(true);
    expect(await money(d)).toEqual([100, 'approved']);
    // আগের SMS-ও জমা আছে, আগের ও পরের ব্যালেন্সসহ
    expect((await pool.query('SELECT prev_balance, balance FROM sms_records WHERE account_id = $1 ORDER BY phone_time', [f.accountId])).rows).toEqual([
      { prev_balance: null, balance: '700.42' }, { prev_balance: '700.42', balance: '530.42' }, { prev_balance: '530.42', balance: '630.42' }]);
  });
  test('মাঝের SMS মুছে গেছে, শেষে বিল: শেষ ব্যালেন্স থেকে শুরু; গরমিল হলে থেমে মালিকের জন্য', async () => {
    const f = await bare();
    await old(f, text('in', 100, '9000.00'), 90 * MIN); await old(f, text('in', 50, '1200.00'), 60 * MIN);
    await old(f, `Bill successfully paid.\nBiller: TEST\nMMYYYY/Contact: 102026\nA/C: 90000000\nAmount: Tk 200.00\nFee: Tk 0.00\nTrxID: ${h.rnd()} at ${h.dhaka(Date.now())}`, 30 * MIN);
    expect((await link(f)).balance).toBe('1200.00');
    const d = await h.newDeposit(); await h.call(f, 'event', h.event(f, text('in', 500, '1500.00', d))); expect(await money(d)).toEqual([500, 'approved']);
    const bad = await h.newDeposit(); await h.call(f, 'event', h.event(f, text('in', 500, '7000.00', bad))); await stays(bad, 'balance');
    expect((await h.account(f)).balance).toBe('1500.00');
  });
  test('নাম্বার আগে জোড়া, আগের SMS পরে আসছে, মাঝখানে সরাসরি একটা: শেষে সব মিলে যায়', async () => {
    const f = await bare(); expect((await link(f)).balance).toBeNull();
    await old(f, text('in', 100, '4000.00'), 90 * MIN); expect((await h.account(f)).balance).toBe('4000.00');
    const d = await h.newDeposit(); await h.call(f, 'event', h.event(f, text('in', 500, '1500.00', d))); expect(await h.status(d.id)).toBe('pending');
    await old(f, text('out', 100, '1000.00'), 60 * MIN);
    expect(await money(d)).toEqual([500, 'approved']); expect(await h.account(f)).toMatchObject({ balance: '1500.00', baseline_auto: false });
    // একবার সরাসরি মেলার পরে পরে-তোলা গরমিল SMS দিয়ে হিসাব আর বদলায় না
    await old(f, text('in', 10, '8000.00'), -1000); expect((await h.account(f)).balance).toBe('1500.00');
  });
  test('পুরনো SMS দিয়ে নতুন ডিপোজিট হয় না', async () => {
    const f = await bare(); const [trx, from] = [h.rnd(), uniquePhone()];
    await old(f, text('in', 500, '500.00', { trx, from }), 5 * 60 * MIN); await link(f);
    const d = await h.newDeposit({ trx, from }); await stays(d, 'live');
  });
  test('নাম্বার সরিয়ে আবার জুড়লে ও ফোন সব আবার পাঠালে: দ্বন্দ্ব নয়, ব্যালেন্স নিজে ফেরে', async () => {
    const f = await bare(); const body = text('in', 500, '500.00'); await old(f, body, 60 * MIN); await link(f);
    await job(() => admin.removeAccount(f.accountId)); expect((await link(f)).balance).toBe('500.00');
    expect((await old(f, body, 60 * MIN)).body.outcome).toBe('duplicate');
    expect((await h.account(f)).hold).toBe(false);
  });
});
