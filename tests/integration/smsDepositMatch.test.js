// SMS মিলিয়ে ডিপোজিট: সব ঠিক হলে ঠিক একবার জমা, একটা শর্তও না মিললে pending।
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
const ledger = require('../../services/smsDeposit/ledger');
const jobs = require('../../services/smsDeposit/jobs');
const alerts = require('../../services/smsDeposit/alerts');
const { notifyTelegram } = require('../../services/telegramNotify');
const payment = require('../../routes/payment');
const h = require('../helpers/smsPhone');
const { uniquePhone } = require('../helpers/app');

const job = (fn) => runAs('job', fn);
const submit = async (d) => { const out = await match.onDepositCreated(d.id, d.method); await alerts.idle(); return out; };
const late = () => pool.query("UPDATE sms_records SET received_at = NOW() - INTERVAL '3 minutes' WHERE chain_state = 'waiting'");
const money = async (d) => [await h.coins(d.userId), await h.status(d.id)];
beforeEach(async () => { await h.cleanupSms(); mockSent.length = 0; });
afterAll(h.cleanupSms);

describe('সব ঠিক', () => {
  test('SMS আগে, ডিপোজিট পরে', async () => {
    const f = await h.newPhone();
    const [trx, from] = [h.rnd(), uniquePhone()];
    expect((await h.sms(f, { amount: 500, trx, from })).body).toMatchObject({ success: true, outcome: 'accepted' });
    const d = await h.newDeposit({ trx, from });
    expect(await submit(d)).toEqual({ approved: true, note: null });
    expect(await money(d)).toEqual([500, 'approved']);
    expect(await h.record(trx)).toMatchObject({ status: 'used', matched_request_id: d.id, matched_user_id: d.userId, balance_ok: true });
    expect(mockSent.filter((t) => t.includes('অটো অ্যাপ্রুভ হয়েছে'))).toHaveLength(1);
    expect((await pool.query("SELECT 1 FROM audit_logs WHERE action = 'PAYMENT_AUTO_APPROVED' AND details->>'requestId' = $1", [String(d.id)])).rowCount).toBe(1);
  });
  test('ডিপোজিট আগে, SMS পরে; পয়সাসহ, একই event আবার এলে 200 কিন্তু আর কাজ নয়', async () => {
    const f = await h.newPhone();
    const d = await h.newDeposit({ amount: 250.75 });
    expect((await submit(d)).approved).toBe(false);
    const ev = h.event(f, h.receiveText(f, { amount: 250.75, trx: d.trx, from: d.from }));
    expect((await h.call(f, 'event', ev)).body.outcome).toBe('accepted');
    expect(await money(d)).toEqual([250.75, 'approved']);
    for (let i = 0; i < 3; i++) { const r = await h.call(f, 'event', ev); expect([r.status, r.body.outcome]).toEqual([200, 'duplicate']); }
    expect(await money(d)).toEqual([250.75, 'approved']);
  });
  test('দুটো একসাথে, আর একই SMS ১০ বার একসাথে: ঠিক একবার', async () => {
    const f = await h.newPhone();
    const d = await h.newDeposit();
    const ev = h.event(f, h.receiveText(f, { amount: 500, trx: d.trx, from: d.from }));
    await Promise.all([submit(d), ...Array.from({ length: 10 }, () => h.call(f, 'event', ev)), submit(d)]);
    expect(await money(d)).toEqual([500, 'approved']);
  });
  test('একই মিনিটে ৫টা SMS উল্টো ক্রমে: ৫টাই জমা', async () => {
    const f = await h.newPhone();
    const ds = [];
    for (let i = 0; i < 5; i++) ds.push(await h.newDeposit({ amount: 100 + i }));
    const evs = ds.map((d) => h.event(f, h.receiveText(f, { amount: d.amount, trx: d.trx, from: d.from })));
    for (const ev of evs.reverse()) await h.call(f, 'event', ev);
    for (const d of ds) expect(await money(d)).toEqual([d.amount, 'approved']);
    expect(Number((await h.account(f)).balance)).toBe(f.balance);
  });
  test('Rocket-এর ১২ অঙ্ক SMS-এ, ইউজার লিখেছে ১১ অঙ্ক', async () => {
    const f = await h.newPhone({ provider: 'rocket', primed: false });
    const text = (amt, bal, trx, from) => `Tk${amt} received from A/C:${from} Fee:Tk0.00, Your A/C Balance: Tk${bal} TxnId:${trx} Date:${h.dhaka(Date.now())}.`;
    await h.call(f, 'event', h.event(f, text('1.00', '1001.00', h.rnd(), '017000000015'), { sender: '16216' }));
    const d = await h.newDeposit({ method: 'rocket' });
    await h.call(f, 'event', h.event(f, text('500.00', '1501.00', d.trx, d.from + '7'), { sender: '16216' }));
    expect(await money(d)).toEqual([500, 'approved']);
  });
  test('কমিশনসহ এজেন্ট: ব্যালেন্স = আগের + টাকা + কমিশন', async () => {
    const f = await h.newPhone({ type: 'agent' });
    const d = await h.newDeposit();
    const body = `Cash Out Tk 500.00 from ${d.from} successful. Fee Tk 0.00. Comm Tk 2.05. Balance Tk 1503.05. TrxID ${d.trx} at ${h.dhaka(Date.now())}`;
    await h.call(f, 'event', h.event(f, body));
    expect(await money(d)).toEqual([500, 'approved']);
    expect(Number((await h.account(f)).balance)).toBe(1503.05);
  });
  // এজেন্টের আসল গঠন: নাম্বারের মাঝে ঢাকা, bKash-এ কমিশন লেখা নেই কিন্তু ব্যালেন্সে যোগ হয়
  const cashOut = (d, balance, from = `${d.from.slice(0, 4)}XXXX${d.from.slice(8)}`) =>
    `Cash Out Tk ${d.amount.toFixed(2)} from ${from} successful. Fee Tk 0.00. Balance Tk ${balance}. TrxID ${d.trx} at ${h.dhaka(Date.now())}`;
  test('bKash এজেন্ট: ঢাকা নাম্বার ও না-লেখা কমিশন, পরপর দুটো', async () => {
    const f = await h.newPhone({ type: 'agent' });
    const [a, b] = [await h.newDeposit(), await h.newDeposit({ amount: 1000 })];
    await h.call(f, 'event', h.event(f, cashOut(a, '1503.00')));
    await h.call(f, 'event', h.event(f, cashOut(b, '2507.00')));
    expect(await money(a)).toEqual([500, 'approved']);
    expect(await money(b)).toEqual([1000, 'approved']);
    expect(Number((await h.account(f)).balance)).toBe(2507);
  });
  test('bKash এজেন্ট: দেখা যাওয়া অঙ্ক না মিললে, বা ব্যালেন্স কম বা বেশি হলে pending', async () => {
    for (const [balance, change, failed] of [['1503.00', true, 'number'], ['1500.99', false, 'balance'], ['1503.51', false, 'balance']]) {
      await h.cleanupSms();
      const f = await h.newPhone({ type: 'agent' });
      const d = await h.newDeposit();
      const last = change ? String((Number(d.from.slice(-1)) + 1) % 10) : d.from.slice(-1);
      await h.call(f, 'event', h.event(f, cashOut(d, balance, `${d.from.slice(0, 4)}XXXX${d.from.slice(8, 10)}${last}`)));
      expect(await money(d)).toEqual([0, 'pending']);
      expect((await job(() => match.matchDeposit(d.id))).failed).toEqual(expect.arrayContaining([failed]));
    }
  });
  test('Nagad এজেন্ট: ঢাকা নাম্বার, লেখা কমিশন', async () => {
    const f = await h.newPhone({ provider: 'nagad', type: 'agent', primed: false });
    const { BY_KEY } = require('../../services/smsDeposit/parser');
    await pool.query("INSERT INTO sms_formats (format_key, template_hash) VALUES ('nagad.agent_cash_out', $1) ON CONFLICT (format_key) DO UPDATE SET template_hash = EXCLUDED.template_hash", [BY_KEY.get('nagad.agent_cash_out').hash]);
    const text = (amt, from, trx, comm, bal) => `Cash Out Received.\nAmount: Tk ${amt}\nCustomer: ${from.slice(0, 3)}****${from.slice(7)}\nTxnID: ${trx}\nComm: Tk ${comm}\nBalance: Tk ${bal}\n${h.dhaka(Date.now())}`;
    await h.call(f, 'event', h.event(f, text('100.00', '01700000001', h.rnd(8), '0.41', '1100.41'), { sender: 'NAGAD' }));
    const d = await h.newDeposit({ method: 'nagad', trx: h.rnd(8) });
    await h.call(f, 'event', h.event(f, text('500.00', d.from, d.trx, '2.05', '1602.46'), { sender: 'NAGAD' }));
    expect(await money(d)).toEqual([500, 'approved']);
  });
});

describe('একটা শর্তও না মিললে pending', () => {
  /** SMS পাঠানো ও জমা দেওয়ার পরে pending, টাকা নড়েনি, আর কোন শর্ত মেলেনি */
  async function stays(d, failed) {
    const out = await job(() => match.matchDeposit(d.id));
    expect(await money(d)).toEqual([0, 'pending']);
    expect(out.outcome).toBe('pending');
    if (failed) expect(out.failed).toContain(failed);
  }
  test('ভুল TrxID, নাম্বার, টাকা, provider', async () => {
    const f = await h.newPhone();
    const a = await h.newDeposit(); await h.sms(f, { amount: 500, from: a.from }); await stays(a, 'sms');
    const b = await h.newDeposit(); await h.sms(f, { amount: 500, trx: b.trx, from: '01700000099' }); await stays(b, 'number');
    const c = await h.newDeposit(); await h.sms(f, { amount: 500.01, trx: c.trx, from: c.from }); await stays(c, 'amount');
    const d = await h.newDeposit({ method: 'nagad' }); await h.sms(f, { amount: 500, trx: d.trx, from: d.from }); await stays(d);
  });
  test('ঢাকা নাম্বার (***)', async () => {
    const f = await h.newPhone(); const d = await h.newDeposit();
    await h.sms(f, { amount: 500, trx: d.trx, from: '017****0099' });
    await stays(d, 'number');
  });
  test('৬০ মিনিটের পুরনো SMS, আর SMS-এর ভেতরের সময় পুরনো', async () => {
    const f = await h.newPhone(); const old = Date.now() - 61 * 60 * 1000;
    const a = await h.newDeposit(); await h.sms(f, { amount: 500, trx: a.trx, from: a.from, at: old }, { received_at: old }); await stays(a, 'fresh');
    const b = await h.newDeposit(); await h.sms(f, { amount: 500, trx: b.trx, from: b.from, at: old }); await stays(b, 'fresh');
  });
  test('পরে তোলা SMS (catchup) শিকল এগোয়, কিন্তু অটো নয়', async () => {
    const f = await h.newPhone(); const d = await h.newDeposit();
    await h.sms(f, { amount: 500, trx: d.trx, from: d.from }, { source: 'catchup' });
    await stays(d, 'live');
    expect(Number((await h.account(f)).balance)).toBe(f.balance);
  });
  test('ব্যালেন্স বসানোর পরের প্রথম SMS, আর ব্যালেন্স না বসালে', async () => {
    const f = await h.newPhone({ primed: false });
    const a = await h.newDeposit(); await h.sms(f, { amount: 500, trx: a.trx, from: a.from }); expect(await money(a)).toEqual([500, 'approved']);
    await h.cleanupSms();
    const g = await h.newPhone({ balance: null, primed: false }); g.balance = 1000;
    const b = await h.newDeposit(); await h.sms(g, { amount: 500, trx: b.trx, from: b.from }); await stays(b, 'balance');
  });
  test('অনিশ্চিত ফরম্যাট; কোডের ফরম্যাট বদলালে পুরনো নিশ্চিতকরণ খাটে না', async () => {
    const f = await h.newPhone();
    await pool.query("UPDATE sms_formats SET template_hash = 'old' WHERE format_key = 'bkash.receive'");
    const d = await h.newDeposit(); await h.sms(f, { amount: 500, trx: d.trx, from: d.from }); await stays(d, 'format');
  });
  test('ব্যান ইউজার, গেটওয়ে ডিপোজিট, বাতিল ফোন, SIM নেই, বদলানো পেমেন্ট মেথড', async () => {
    const f = await h.newPhone();
    const make = async (sql, arg) => { const d = await h.newDeposit(); if (sql) await pool.query(sql, [arg(d)]); await h.sms(f, { amount: 500, trx: d.trx, from: d.from }); return d; };
    await stays(await make('UPDATE users SET is_banned = true WHERE id = $1', (d) => d.userId), 'user');
    await stays(await make("UPDATE payment_requests SET gateway = 'sslcommerz' WHERE id = $1", (d) => d.id), 'gateway');
    for (const [off, on] of [["UPDATE sms_accounts SET sim_ok = false", 'UPDATE sms_accounts SET sim_ok = true'], ["UPDATE payment_methods SET account_type = 'agent' WHERE id = " + f.methodId, "UPDATE payment_methods SET account_type = 'personal' WHERE id = " + f.methodId], ["UPDATE payment_methods SET deleted_at = NOW() WHERE id = " + f.methodId, "UPDATE payment_methods SET deleted_at = NULL WHERE id = " + f.methodId]]) {
      await pool.query(off); await stays(await make(), 'device'); await pool.query(on);
    }
    // SMS আসার পরে, জমা দেওয়ার আগে ফোন বাতিল
    const trx = h.rnd(); await h.sms(f, { amount: 500, trx, from: '01700000033' });
    await pool.query("UPDATE sms_devices SET status = 'revoked'");
    await stays(await h.newDeposit({ trx, from: '01700000033' }), 'device');
  });
  test('সাইটে নাম্বার পাল্টানো: এজেন্ট ও পার্সোনাল দুটোই জোড়া, গ্রাহক টাকা পাঠানোর পরে নাম্বার বন্ধ হলেও অটো', async () => {
    const [agent, personal] = [await h.newPhone({ type: 'agent' }), await h.newPhone()];
    const show = (on, off) => pool.query("UPDATE payment_methods SET status = CASE WHEN id = $1 THEN 'active' ELSE 'inactive' END WHERE id = ANY($2)", [on.methodId, [on.methodId, off.methodId]]);
    const cashOut = async (d) => { agent.balance += d.amount; await h.call(agent, 'event', h.event(agent, `Cash Out Tk ${d.amount}.00 from ${d.from} successful. Fee Tk 0.00. Balance Tk ${agent.balance.toFixed(2)}. TrxID ${d.trx} at ${h.dhaka(Date.now())}`)); };
    await show(agent, personal);
    const early = { trx: h.rnd(), from: uniquePhone(), amount: 500 };
    await cashOut(early); // টাকা এজেন্টে গেছে
    await show(personal, agent); // তারপর নাম্বার পাল্টানো
    const a = await h.newDeposit(early); await submit(a); expect(await money(a)).toEqual([500, 'approved']);
    const b = await h.newDeposit(); await h.sms(personal, { amount: 500, trx: b.trx, from: b.from }); expect(await money(b)).toEqual([500, 'approved']);
    await show(agent, personal);
    const c = await h.newDeposit(); await cashOut(c); expect(await money(c)).toEqual([500, 'approved']);
  });
  test('নাম্বারটা আগে অন্য ইউজারের অনুমোদিত ডিপোজিটে (88 সহ লেখা) আছে', async () => {
    const f = await h.newPhone(); const old = await h.newDeposit();
    await pool.query("UPDATE payment_requests SET status = 'approved', account_number = '88' || account_number WHERE id = $1", [old.id]);
    const d = await h.newDeposit({ from: old.from }); await h.sms(f, { amount: 500, trx: d.trx, from: d.from });
    await stays(d, 'reuse');
  });
  test('সীমা: প্রতি ডিপোজিট, প্রতি ইউজার দিনে, মোট দিনে', async () => {
    const f = await h.newPhone();
    const big = await h.newDeposit({ amount: 5001 }); await h.sms(f, { amount: 5001, trx: big.trx, from: big.from }); await stays(big, 'limit_deposit');
    await pool.query('UPDATE sms_settings SET max_user_day = 900');
    const a = await h.newDeposit(); await h.sms(f, { amount: 500, trx: a.trx, from: a.from }); expect(await h.status(a.id)).toBe('approved');
    const b = await h.newDeposit({ userId: a.userId, from: a.from }); await h.sms(f, { amount: 500, trx: b.trx, from: b.from });
    expect((await job(() => match.matchDeposit(b.id))).failed).toEqual(['limit_user']);
    expect(await h.coins(a.userId)).toBe(500);
    await pool.query('UPDATE sms_settings SET max_user_day = 20000, max_total_day = 900');
    const c = await h.newDeposit(); await h.sms(f, { amount: 500, trx: c.trx, from: c.from }); await stays(c, 'limit_day');
  });
  test('একসাথে অনেক ডিপোজিটেও মোট দৈনিক সীমা পেরোয় না', async () => {
    const f = await h.newPhone({ mode: 'off' });
    const ds = []; for (let i = 0; i < 6; i++) { const d = await h.newDeposit(); ds.push(d); await h.sms(f, { amount: 500, trx: d.trx, from: d.from }); }
    await pool.query("UPDATE sms_settings SET max_total_day = 1500"); await pool.query("UPDATE sms_accounts SET mode = 'on'");
    await job(() => Promise.all(ds.map((d) => match.matchDeposit(d.id))));
    expect((await Promise.all(ds.map((d) => h.status(d.id)))).filter((s) => s === 'approved')).toHaveLength(3);
  });
  test('একই TrxID-তে ভিন্ন তথ্য: শুধু ওই TrxID আটকায়, একবার অ্যালার্ট, পরেরটা চলে', async () => {
    const f = await h.newPhone(); const trx = h.rnd();
    await h.sms(f, { amount: 500, trx, from: '01700000041' });
    await h.call(f, 'event', h.event(f, h.receiveText(f, { amount: 900, trx, from: '01700000041', balance: 5000 })));
    const d = await h.newDeposit({ trx, from: '01700000041' });
    await stays(d, 'unused');
    expect((await h.account(f)).hold).toBe(false);
    const e = await h.newDeposit(); await h.sms(f, { amount: 500, trx: e.trx, from: e.from }); expect(await h.status(e.id)).toBe('approved');
    expect(mockSent.filter((t) => t.includes('একই TrxID, আলাদা তথ্য'))).toHaveLength(1);
  });
  test('একই TrxID আবার জমা (আগেরটা অটো-অ্যাপ্রুভ): SMS দ্বিতীয়বার লাগে না', async () => {
    const f = await h.newPhone(); const a = await h.newDeposit(); await h.sms(f, { amount: 500, trx: a.trx, from: a.from });
    expect(await h.status(a.id)).toBe('approved');
    await pool.query("UPDATE payment_requests SET status = 'reversed' WHERE id = $1", [a.id]);
    expect((await h.record(a.trx)).status).toBe('used');
    const v = match.evaluate({ ...(await pool.query('SELECT * FROM payment_requests WHERE id = $1', [a.id])).rows[0], status: 'pending' }, await match.loadFacts(pool, [{ ...a, user_id: a.userId, transaction_id: a.trx, account_number: a.from }]));
    expect(v.ok).toBe(false); expect(v.failed).toContain('unused');
  });
  test('withdraw-এর তথ্য মিললেও কিছু হয় না', async () => {
    const f = await h.newPhone(); const w = await h.newDeposit({ type: 'withdraw' });
    await h.sms(f, { amount: 500, trx: w.trx, from: w.from });
    expect(await job(() => match.matchDeposit(w.id))).toEqual({ outcome: 'skip' });
    await submit(w); await job(() => jobs.tick());
    expect(await money(w)).toEqual([0, 'pending']);
  });
  test('mode বন্ধ: কিছু নয়; শুধু দেখা: "হতো" লেখা, টাকা নড়ে না', async () => {
    const f = await h.newPhone({ mode: 'off' });
    const a = await h.newDeposit(); await h.sms(f, { amount: 500, trx: a.trx, from: a.from });
    expect(await money(a)).toEqual([0, 'pending']); expect(mockSent.some((t) => t.includes(`#${a.id}`))).toBe(false);
    await pool.query("UPDATE sms_accounts SET mode = 'watch'");
    const b = await h.newDeposit(); await h.sms(f, { amount: 500, trx: b.trx, from: b.from });
    expect(await money(b)).toEqual([0, 'pending']);
    expect(await h.record(b.trx)).toMatchObject({ status: 'unused', would_request_id: b.id, matched_request_id: null });
    expect(mockSent.filter((t) => t.includes(`#${b.id}`) && t.includes('অ্যাপ্রুভ হতো'))).toHaveLength(1);
  });
});

describe('শিকল ও জাল SMS', () => {
  test('জাল ব্যালেন্স, পরপর দুটো জাল SMS (একে অন্যের সাথে মেলানো): শিকল এগোয় না, ২ মিনিটে hold, একবার অ্যালার্ট', async () => {
    const f = await h.newPhone();
    const [a, b] = [await h.newDeposit(), await h.newDeposit()];
    await h.sms(f, { amount: 500, trx: a.trx, from: a.from, balance: 7000 });
    await h.sms(f, { amount: 500, trx: b.trx, from: b.from, balance: 7500 });
    for (const d of [a, b]) { expect(await money(d)).toEqual([0, 'pending']); expect((await h.record(d.trx)).balance_ok).not.toBe(true); }
    expect(Number((await h.account(f)).balance)).toBe(1001);
    expect((await h.account(f)).hold).toBe(false);
    await pool.query("UPDATE sms_records SET received_at = NOW() - INTERVAL '3 minutes' WHERE chain_state = 'waiting'");
    await job(() => jobs.tick()); await job(() => jobs.tick());
    expect(await h.account(f)).toMatchObject({ hold: true, hold_reason: 'gap', balance: '1001.00' });
    expect(mockSent.filter((t) => t.includes('ব্যালেন্স মিলছে না'))).toHaveLength(1);
    // একটা সন্দেহজনক SMS-এ নাম্বার থামে না: আসল SMS চলে, জালগুলো চিরতরে বাদ, নাম্বার নিজে ঠিক হয়
    const c = await h.newDeposit(); await h.sms(f, { amount: 500, trx: c.trx, from: c.from }); expect(await h.status(c.id)).toBe('approved');
    for (const d of [a, b]) { expect(await money(d)).toEqual([0, 'pending']); expect((await h.record(d.trx)).chain_state).toBe('orphan'); }
    expect((await h.account(f)).hold).toBe(false);
  });
  test('মাঝের SMS হারানো: hold; পরে catchup হয়ে এলে নিজে ওঠে ও পরেরটা জমা হয়', async () => {
    const f = await h.newPhone();
    const missing = h.event(f, h.receiveText(f, { amount: 50 }), { source: 'catchup' });
    const d = await h.newDeposit(); await h.sms(f, { amount: 500, trx: d.trx, from: d.from });
    await pool.query("UPDATE sms_records SET received_at = NOW() - INTERVAL '3 minutes' WHERE chain_state = 'waiting'");
    await job(() => jobs.tick());
    expect((await h.account(f)).hold).toBe(true); expect(await money(d)).toEqual([0, 'pending']);
    await h.call(f, 'event', missing);
    expect((await h.account(f)).hold).toBe(false); expect(await money(d)).toEqual([500, 'approved']);
    expect(mockSent.filter((t) => t.includes('ব্যালেন্স আবার মিলছে'))).toHaveLength(1);
  });
  test('hold-এ পরের আসল SMS এলে শিকল এগোয়, কিন্তু পুরনো অপেক্ষমাণ SMS চিরতরে বাদ; hold ওঠে', async () => {
    for (const ago of [10 * 60 * 1000, 30 * 1000]) {
      await h.cleanupSms();
      const f = await h.newPhone(); const d = await h.newDeposit(); const at = Date.now() - ago;
      await h.sms(f, { amount: 500, trx: d.trx, from: d.from, balance: 1601, at }, { received_at: at });
      await late(); await job(() => jobs.tick());
      expect(await h.account(f)).toMatchObject({ hold: true, hold_reason: 'gap' });
      await h.sms(f, { amount: 100 });
      await job(() => jobs.tick());
      expect(await h.account(f)).toMatchObject({ hold: false, balance: '1101.00' });
      expect((await h.record(d.trx))).toMatchObject({ balance_ok: false, chain_state: 'orphan' });
      expect(await money(d)).toEqual([0, 'pending']);
      // পরে আরও SMS এলে বা মালিক ব্যালেন্স বসালেও ওই SMS কাজে লাগে না
      await h.sms(f, { amount: 1, balance: 9999 }); await job(() => jobs.tick());
      expect(await money(d)).toEqual([0, 'pending']);
      await job(() => ledger.setBalance(f.accountId, '1101')); await job(() => jobs.tick());
      expect((await h.account(f)).hold).toBe(false); expect(await money(d)).toEqual([0, 'pending']);
    }
  });
  test('hold হওয়ার আগেও ২ মিনিটের বেশি পুরনো SMS জোড়া লাগে না', async () => {
    const f = await h.newPhone(); const d = await h.newDeposit(); const at = Date.now() - 10 * 60 * 1000;
    await h.sms(f, { amount: 500, trx: d.trx, from: d.from, balance: 1601, at }, { received_at: at });
    await h.sms(f, { amount: 100 });
    expect(await h.account(f)).toMatchObject({ balance: '1101.00', hold: false }); expect(await money(d)).toEqual([0, 'pending']);
  });
  test('Ref-এ pin লেখা থাকলেও SMS জমা হয় ও মেলে', async () => {
    const f = await h.newPhone(); const d = await h.newDeposit(); f.balance += 500;
    await h.call(f, 'event', h.event(f, `You have received Tk 500.00 from ${d.from}. Ref pin 1234. Fee Tk 0.00. Balance Tk ${f.balance}.00. TrxID ${d.trx} at ${h.dhaka(Date.now())}`));
    expect(await money(d)).toEqual([500, 'approved']); expect((await h.account(f)).hold).toBe(false);
  });
  test('একই SMS আগে SIM ছাড়া, পরে SIM সহ: এক সারি, শিকলে লাগে, অটো নয়; উল্টো ক্রমেও দ্বন্দ্ব নয়', async () => {
    const f = await h.newPhone(); const d = await h.newDeposit();
    const text = h.receiveText(f, { amount: 500, trx: d.trx, from: d.from });
    await h.call(f, 'event', h.event(f, text, { sim: null }));
    const again = h.event(f, text, { source: 'catchup' });
    for (const ev of [again, again, h.event(f, text, { sim: null }), h.event(f, text)]) expect((await h.call(f, 'event', ev)).status).toBe(200);
    await late(); await job(() => jobs.tick());
    expect(await h.account(f)).toMatchObject({ hold: false, balance: '1501.00' });
    expect(await h.record(d.trx)).toMatchObject({ account_id: f.accountId, chain_state: 'linked', status: 'unused', source: 'catchup' });
    expect(await money(d)).toEqual([0, 'pending']);
    expect(mockSent.filter((t) => t.includes('আলাদা তথ্য'))).toHaveLength(0);
    // SIM আগে, তারপর SIM ছাড়া
    const e = await h.newDeposit(); const t2 = h.receiveText(f, { amount: 500, trx: e.trx, from: e.from });
    await h.call(f, 'event', h.event(f, t2)); await h.call(f, 'event', h.event(f, t2, { sim: null }));
    expect(await money(e)).toEqual([500, 'approved']); expect((await h.account(f)).hold).toBe(false);
  });
  test('SIM ছাড়া আসা SMS-এর পরে SIM সহ ভিন্ন তথ্য: দ্বন্দ্ব', async () => {
    const f = await h.newPhone(); const trx = h.rnd();
    await h.sms(f, { amount: 500, trx }, { sim: null }); await h.sms(f, { amount: 900, trx }, { source: 'catchup' });
    expect((await h.account(f)).hold).toBe(false); expect((await h.record(trx)).status).toBe('conflict');
  });
  test('পেমেন্ট "reserved" ও "successful" একই TrxID ও ব্যালেন্সে: একবারই গোনা, দ্বন্দ্ব বা hold নয়; পরের টাকা অটো', async () => {
    const f = await h.newPhone();
    const [trx, at] = [h.rnd(), h.dhaka(Date.now())];
    f.balance -= 200;
    const end = `Balance Tk ${f.balance.toFixed(2)}. TrxID ${trx} at ${at}`;
    for (const s of [`Payment of Tk 200.00 is being reserved for TEST PLC. ${end}`, `Payment of Tk 200.00 to TEST PLC is successful. ${end}`]) await h.call(f, 'event', h.event(f, s));
    await late(); await job(() => jobs.tick());
    expect(await h.account(f)).toMatchObject({ hold: false });
    const d = await h.newDeposit();
    await h.sms(f, { amount: 500, trx: d.trx, from: d.from });
    expect(await money(d)).toEqual([500, 'approved']);
  });
  test('টাকা যাওয়ার SMS শিকলে লাগে, ডিপোজিটে নয়', async () => {
    const f = await h.newPhone(); const d = await h.newDeposit();
    f.balance = 900.5;
    await h.call(f, 'event', h.event(f, `Send Money Tk 100.00 to ${d.from} successful. Fee Tk 0.50. Balance Tk 900.50. TrxID ${d.trx} at ${h.dhaka(Date.now())}`));
    expect(Number((await h.account(f)).balance)).toBe(900.5); expect(await money(d)).toEqual([0, 'pending']);
  });
  test('মালিক আসল ব্যালেন্স বসালে hold ওঠে, পুরনো না-মেলা SMS আর কখনো শিকলে ঢোকে না', async () => {
    const f = await h.newPhone(); const d = await h.newDeposit();
    await h.sms(f, { amount: 500, trx: d.trx, from: d.from, balance: 7000 });
    await pool.query("UPDATE sms_accounts SET hold = true, hold_reason = 'gap'");
    await job(() => ledger.setBalance(f.accountId, '6500.00'));
    expect(await h.account(f)).toMatchObject({ hold: false, links: 0, balance: '6500.00' });
    f.balance = 6500; await h.sms(f, { amount: 1 }, { received_at: Date.now() + 1000 });
    expect((await h.record(d.trx)).chain_state).toBe('orphan'); expect(await money(d)).toEqual([0, 'pending']);
  });
  test('জাল sender কিছুই জমা করে না; অচেনা ফরম্যাট unknown, Telegram-এ নাম্বার ছাড়া', async () => {
    const f = await h.newPhone(); const d = await h.newDeposit();
    const n = async () => (await pool.query('SELECT COUNT(*)::int n FROM sms_records')).rows[0].n; const before = await n();
    for (const sender of ['bKash ', 'BKASH', 'xbKash', '01700000001', 'bKash1']) expect((await h.sms(f, { amount: 500, trx: d.trx, from: d.from, balance: 1501 }, { sender })).status).toBe(200);
    await h.call(f, 'event', h.event(f, 'Your bKash verification code is 123456'));
    expect(await n()).toBe(before);
    await h.call(f, 'event', h.event(f, 'New style: got 500.00 from 01700000077 id ZZTOP12345'));
    const u = (await pool.query("SELECT * FROM sms_records WHERE status = 'unknown'")).rows; expect(u).toHaveLength(1); expect(u[0].raw_text).not.toContain('01700000077');
    const t = mockSent.filter((x) => x.includes('অচেনা ফরম্যাট')); expect(t).toHaveLength(1); expect(t[0]).not.toMatch(/01700000077|ZZTOP/);
    expect(await money(d)).toEqual([0, 'pending']);
  });
  test('অচেনা SIM বা SIM ছাড়া: অটো নয়, একবার অ্যালার্ট; একই ঘরে নতুন SIM এলে নাম্বারের অটো বন্ধ', async () => {
    const f = await h.newPhone(); const d = await h.newDeposit();
    await h.sms(f, { amount: 500, trx: d.trx, from: d.from }, { sim: { id: '7', slot: 0 } });
    await h.sms(f, { amount: 5 }, { sim: null });
    expect(await money(d)).toEqual([0, 'pending']); expect((await h.account(f)).sim_ok).toBe(false);
    expect(mockSent.filter((t) => t.includes('SIM বদলেছে'))).toHaveLength(1);
  });
});

describe('একসাথে হাতে ও অটো', () => {
  const race = async (other) => {
    const f = await h.newPhone(); const d = await h.newDeposit();
    const ev = h.event(f, h.receiveText(f, { amount: 500, trx: d.trx, from: d.from }));
    await Promise.all([h.call(f, 'event', ev), other(d), h.call(f, 'event', ev)]);
    const [bal, st] = await money(d);
    expect(bal).toBe(st === 'approved' ? 500 : 0);
    await job(() => match.retryMissed());
    expect(await money(d)).toEqual([bal, st]);
    return { st, rec: await h.record(d.trx) };
  };
  const actor = { type: 'admin', id: null, username: 'race' };
  test('অটো ও হাতে Approve: একবারই জমা, SMS used', async () => {
    for (let i = 0; i < 4; i++) { const r = await race((d) => job(() => payment.approvePaymentRequestById(d.id, actor)).catch(() => {})); expect(r.st).toBe('approved'); expect(r.rec.status).toBe('used'); }
  });
  test('অটো ও Reject; অটো ও ইউজারের বাতিল', async () => {
    for (let i = 0; i < 4; i++) {
      expect(['approved', 'rejected']).toContain((await race((d) => job(() => payment.rejectPaymentRequestById(d.id, 'x', actor)).catch(() => {}))).st);
      expect(['approved', 'cancelled']).toContain((await race((d) => pool.query("UPDATE payment_requests SET status = 'cancelled' WHERE id = $1 AND status = 'pending'", [d.id]))).st);
    }
  });
  test('হাতে অ্যাপ্রুভ আগে, SMS পরে (বা mode বন্ধ): SMS used, আবার জমা নয়; reversal-এও used', async () => {
    const f = await h.newPhone({ mode: 'off' }); const d = await h.newDeposit();
    await job(() => payment.approvePaymentRequestById(d.id, actor));
    await h.sms(f, { amount: 500, trx: d.trx, from: d.from });
    expect(await h.record(d.trx)).toMatchObject({ status: 'used', matched_request_id: d.id, auto_approved_at: null });
    expect(await money(d)).toEqual([500, 'approved']);
  });
  test('transaction-এর মাঝে ব্যর্থ হলে কিছুই বদলায় না, পরে আবার চেষ্টায় ঠিক একবার', async () => {
    const f = await h.newPhone(); const [trx, from] = [h.rnd(), uniquePhone()]; await h.sms(f, { amount: 500, trx, from });
    const d = await h.newDeposit({ trx, from });
    const real = payment.creditApprovedDeposit;
    payment.creditApprovedDeposit = async (c, r) => { await real(c, r); throw new Error('mid-transaction'); };
    try { expect(await submit(d)).toEqual({ approved: false, note: null }); } finally { payment.creditApprovedDeposit = real; }
    expect(await money(d)).toEqual([0, 'pending']); expect(await h.record(trx)).toMatchObject({ status: 'unused', matched_request_id: null });
    await job(() => jobs.tick());
    expect(await money(d)).toEqual([500, 'approved']);
  });
});

describe('রিজেক্ট, লক ও Telegram', () => {
  const actor = { type: 'admin', id: null, username: 'owner' };
  test('রিজেক্ট করা TrxID আবার জমা: pending, কারণ Telegram-এর লেখায়; ইউজারের বাতিলের পরে আগের মতো', async () => {
    const f = await h.newPhone(); const [trx, from, trx2] = [h.rnd(), uniquePhone(), h.rnd()];
    const a = await h.newDeposit({ trx, from }); await job(() => payment.rejectPaymentRequestById(a.id, 'x', actor));
    expect(await h.status(a.id)).toBe('rejected');
    await h.sms(f, { amount: 500, trx, from });
    const b = await h.newDeposit({ trx, from, userId: a.userId });
    const out = await submit(b); await job(() => jobs.tick());
    expect(out.approved).toBe(false); expect(out.note).toContain('রিজেক্ট'); expect(await money(b)).toEqual([0, 'pending']);
    const c = await h.newDeposit({ trx: trx2 }); await pool.query("UPDATE payment_requests SET status = 'cancelled' WHERE id = $1", [c.id]);
    await h.sms(f, { amount: 500, trx: trx2, from: c.from });
    const d = await h.newDeposit({ trx: trx2, from: c.from, userId: c.userId });
    expect((await submit(d)).approved).toBe(true); expect(await money(d)).toEqual([500, 'approved']);
  });
  test('যাচাইয়ের মাঝে SMS এলে লক নিয়ে আবার, ঠিক একবার জমা', async () => {
    const f = await h.newPhone(); const d = await h.newDeposit();
    const device = (await pool.query('SELECT * FROM sms_devices WHERE id = $1', [f.deviceId])).rows[0];
    const ev = h.event(f, h.receiveText(f, { amount: 500, trx: d.trx, from: d.from }));
    const connect = pool.connect.bind(pool); const steps = []; let inside = false;
    const spy = jest.spyOn(pool, 'connect').mockImplementation(async (...args) => {
      const client = await connect(...args);
      if (inside || args.length) return client;
      const query = client.query; const release = client.release;
      client.query = async function (sql, ...rest) {
        if (/sms_auto_limits/.test(sql)) steps.push('lock');
        if (/auto_approved_at = NOW/.test(sql)) steps.push('approve');
        const out = await query.call(client, sql, ...rest);
        if (/^SELECT id, account_id FROM sms_records/.test(sql) && !steps.includes('sms')) {
          steps.push('sms'); inside = true; await job(() => ledger.ingest(device, ev)); inside = false;
        }
        return out;
      };
      client.release = (...a) => { client.query = query; client.release = release; return release.apply(client, a); };
      return client;
    });
    try { await job(() => match.matchDeposit(d.id)); } finally { spy.mockRestore(); }
    expect(steps).toEqual(['sms', 'lock', 'approve']);
    expect(await money(d)).toEqual([500, 'approved']);
    await job(() => match.matchDeposit(d.id)); expect(await money(d)).toEqual([500, 'approved']);
  });
  test('Telegram ধীর হলেও ফোন ও গ্রাহক সাথে সাথে উত্তর পায়; না গেলে পরে আবার যায়', async () => {
    const f = await h.newPhone(); const [d, e] = [await h.newDeposit(), await h.newDeposit()];
    mockSent.length = 0;
    const send = notifyTelegram.getMockImplementation();
    try {
      notifyTelegram.mockImplementation(async () => { await new Promise((r) => setTimeout(r, 3000)); return { sent: false, reason: 'network_error' }; });
      const t0 = Date.now();
      await h.call(f, 'event', h.event(f, h.receiveText(f, { amount: 500, trx: d.trx, from: d.from })), { noWait: true });
      await h.call(f, 'event', h.event(f, h.receiveText(f, { amount: 500, trx: e.trx, from: e.from, balance: 9000 })), { noWait: true });
      const g = await h.newDeposit(); await match.onDepositCreated(g.id, 'bkash');
      expect(Date.now() - t0).toBeLessThan(2000);
      expect(await money(d)).toEqual([500, 'approved']);
      await alerts.idle(); expect(mockSent).toHaveLength(0);
    } finally { notifyTelegram.mockImplementation(send); }
    await pool.query('UPDATE sms_alerts SET next_try_at = NOW()');
    await job(() => jobs.tick()); await job(() => jobs.tick());
    expect(mockSent.filter((t) => t.includes('অটো অ্যাপ্রুভ হয়েছে') && t.includes(`#${d.id}`))).toHaveLength(1);
    expect(mockSent.filter((t) => t.includes(`#${e.id}`))).toHaveLength(1);
  }, 30000);
  test('একই TrxID-র ভিন্ন তথ্য ৫ বার: একটাই অ্যালার্ট', async () => {
    const f = await h.newPhone(); const trx = h.rnd(); await h.sms(f, { amount: 500, trx });
    for (let i = 1; i <= 5; i++) await h.sms(f, { amount: 500 + i, trx, balance: 5000 + i });
    expect(mockSent.filter((t) => t.includes('একই TrxID, আলাদা তথ্য'))).toHaveLength(1);
  });
});

test('প্রতি মিনিটের কাজ: চুপ ফোনে একবার অ্যালার্ট ও ফিরলে জানায়, মেয়াদ শেষ, ৯০ দিনের পরে শুধু মূল লেখা মোছে', async () => {
  const f = await h.newPhone();
  await h.sms(f, { amount: 5 });
  await pool.query("UPDATE sms_devices SET last_seen_at = NOW() - INTERVAL '16 minutes'");
  await pool.query("UPDATE sms_records SET received_at = NOW() - INTERVAL '91 days', phone_time = NOW() - INTERVAL '91 days'");
  await job(() => jobs.tick()); await job(() => jobs.tick());
  expect(mockSent.filter((t) => t.includes('মিনিট ধরে চুপ'))).toHaveLength(1);
  const rows = (await pool.query('SELECT raw_text, status, amount FROM sms_records')).rows;
  expect(rows.every((r) => r.raw_text === null && r.status === 'expired' && r.amount !== null)).toBe(true);
  expect((await h.call(f, 'heartbeat', { battery: 80, charging: true, sims: [{ id: '1', slot: 0 }], queue: 0, permissions_ok: true, app_version: '1.0.0' })).status).toBe(200);
  expect(mockSent.filter((t) => t.includes('আবার যুক্ত'))).toHaveLength(1);
});
test('heartbeat-এ SIM না থাকলে অটো বন্ধ ও একবার অ্যালার্ট, ফিরলে জানায়', async () => {
  const f = await h.newPhone(); const beat = (sims) => h.call(f, 'heartbeat', { sims });
  await beat([]); await beat([]); expect((await h.account(f)).sim_ok).toBe(false);
  expect(mockSent.filter((t) => t.includes('SIM পাওয়া যাচ্ছে না'))).toHaveLength(1);
  await beat([{ id: '1', slot: 0 }]); expect((await h.account(f)).sim_ok).toBe(true);
  expect(mockSent.filter((t) => t.includes('SIM আবার পাওয়া গেছে'))).toHaveLength(1);
});
test('অনুমতি উঠে গেলে ও চার্জ কমলে একবার করে জানায়; ঠিক হলে আবার জানানো যায়', async () => {
  const f = await h.newPhone(); const count = (x) => mockSent.filter((t) => t.includes(x)).length;
  const beat = (o) => h.call(f, 'heartbeat', { sims: [{ id: '1', slot: 0 }], permissions_ok: true, battery: 80, charging: true, ...o });
  await beat({}); expect(count('অনুমতি')).toBe(0);
  await beat({ permissions_ok: false }); await beat({ permissions_ok: false }); expect(count('অ্যাপের অনুমতি বন্ধ')).toBe(1);
  await beat({}); expect(count('অনুমতি আবার ঠিক আছে')).toBe(1);
  await beat({ battery: 12 }); expect(count('চার্জে নেই')).toBe(0); // চার্জে আছে
  await beat({ battery: 12, charging: false }); await beat({ battery: 11, charging: false }); expect(count('চার্জে নেই')).toBe(1);
  await beat({ battery: 20, charging: false }); await beat({ battery: 14, charging: false }); expect(count('চার্জে নেই')).toBe(1);
  await beat({ battery: 14 }); await beat({ battery: 13, charging: false }); expect(count('চার্জে নেই')).toBe(2);
});
