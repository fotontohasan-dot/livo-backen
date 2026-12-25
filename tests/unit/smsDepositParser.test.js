// SMS পার্সার: জানা ফরম্যাট, গঠনের কড়াকড়ি, টাকা ও নাম্বার। সব নাম্বার ও TrxID বানানো।
const p = require('../../services/smsDeposit/parser');
const { longestPath, cleanEvent } = require('../../services/smsDeposit/ledger');

/** ফরম্যাটের লেখা থেকেই নমুনা: সব ঐচ্ছিক অংশসহ বা ছাড়া */
const V = { amount: '1,250.50', fee: '5.00', commission: '2.05', balance: '10,000.00', phone: '01700000001', trx: 'TST1234567', time: '24/12/2026 14:05', ref: 'abc', name: 'Test Shop', biz: 'Test Ltd', code: 'AB-12', rate: '13.95' };
const sample = (text, full) => text.replace(/\[([^\]]*)\]/g, full ? '$1' : '').replace(/\{(\w+)\}/g, (_, k) => V[k]);

describe('প্রতিটা ফরম্যাট', () => {
  test('৪ কোম্পানির personal, agent ও merchant-এ টাকা আসা ও যাওয়া দুটোই আছে', () => {
    for (const provider of p.PROVIDERS) for (const type of ['personal', 'agent', 'merchant']) for (const kind of ['in', 'out']) {
      expect([provider, type, kind, p.TEMPLATES.some((t) => t.provider === provider && t.types.includes(type) && t.kind === kind)]).toEqual([provider, type, kind, true]);
    }
  });
  test.each(p.TEMPLATES.map((t) => [t.key, t]))('%s: নিজের নমুনা একাই ধরে, সূত্র ঠিক', (key, t) => {
    for (const full of [false, true]) {
      if (full && (t.text.match(/\{fee\}/g) || []).length > 1) continue; // ফি এক জায়গায়ই থাকে
      const text = sample(t.text, full);
      const r = p.parseSms(t.provider, t.types[0], text);
      expect(r).toMatchObject({ ok: true, formatKey: key, kind: t.kind, trxKey: 'TST1234567', amount: 125050, balance: 1000000 });
      const want = (t.sign.amount || 0) * 125050 + (r.fee ? t.sign.fee * 500 : 0) + (r.commission ? t.sign.commission * 205 : 0);
      expect(r.delta).toBe(want);
    }
  });
});

describe('গঠন পুরোটা মিলতে হয়', () => {
  const ok = 'You have received Tk 500.00 from 01700000001. Fee Tk 0.00. Balance Tk 1,500.00. TrxID TST1234567 at 24/12/2026 14:05';
  const parse = (s) => p.parseSms('bkash', 'personal', s);
  test('আগে বা পরে বাড়তি লেখা, কাটা লেখা, অন্য কোম্পানি বা ধরন: ধরে না', () => {
    expect(parse(ok).ok).toBe(true);
    for (const s of [`Hi ${ok}`, `${ok} thanks`, ok.slice(0, -4), ok.replace('Balance', 'Balnce'), 'received Tk 500 TrxID TST1234567', '']) expect(parse(s).ok).toBe(false);
    expect(p.parseSms('nagad', 'personal', ok).ok).toBe(false);
    expect(p.parseSms('bkash', 'merchant', ok).ok).toBe(false);
  });
  test('ref-এ নকল ব্যালেন্স ও TrxID লিখলেও আসল ঘরই পড়ে', () => {
    const r = parse('You have received Tk 10.00 from 01700000001. Ref Fee Tk 0.00. Balance Tk 9,999.00. TrxID FAKE999999 at 24/12/2026 14:00. Fee Tk 0.00. Balance Tk 110.00. TrxID TST1234567 at 24/12/2026 14:05');
    expect(r).toMatchObject({ ok: true, amount: 1000, balance: 11000, trxKey: 'TST1234567' });
  });
  test('বাংলা অঙ্ক, কমা, লাইন ভাঙা, দুই ভাগ জোড়া লাগা লেখা', () => {
    expect(parse(ok.replace('500.00', '৫০০.০০').replace('. Fee', '.\n Fee'))).toMatchObject({ ok: true, amount: 50000, balance: 150000 });
    expect(parse(ok.replace('500.00 from', '12,34,567.89 from')).amount).toBe(123456789);
  });
  test('সময়: বাংলাদেশ সময় ধরে, অসম্ভব তারিখ বাদ', () => {
    expect(parse(ok).smsTime.toISOString()).toBe('2026-12-24T08:05:00.000Z');
    expect(parse(ok.replace('24/12/2026', '31/02/2026')).ok).toBe(false);
    expect(p.parseTime('24-Dec-26 02:05:09 PM').toISOString()).toBe('2026-12-24T08:05:09.000Z');
  });
  test('ঢাকা নাম্বার: SMS পড়া যায়, কিন্তু গ্রাহকের নাম্বার null', () => {
    expect(parse(ok.replace('01700000001', '017****0001'))).toMatchObject({ ok: true, customerNumber: null });
  });
});

test.each(require('../fixtures/smsRealShapes.json').map((r) => [r.key, r]))('আসল SMS-এর গঠন (নাম্বার ও TrxID বানানো): %s', (key, r) => {
  expect(p.parseSms(r.provider, r.accountType || 'personal', r.text)).toMatchObject({ ok: true, formatKey: key, kind: r.kind, delta: r.delta, balance: r.balance, customerNumber: r.number });
  expect(p.looksSecret(r.text)).toBe(false);
});
test('নমুনার সব নাম্বার ও TrxID বানানো, আর সাইটের কোড কোনো নমুনা পড়ে না', () => {
  for (const { text } of require('../fixtures/smsRealShapes.json')) {
    for (const n of text.match(/\b01[\dX*]{9}\b/g) || []) expect(n).toMatch(/^017[0*]/);
    for (const [, trx] of text.matchAll(/T(?:rx|xn)ID:? ([A-Z0-9]+)/g)) expect(trx).toMatch(/^TST/);
  }
  const { execFileSync } = require('child_process');
  const files = execFileSync('git', ['ls-files', '*.js'], { cwd: require('path').join(__dirname, '../..'), encoding: 'utf8' }).split('\n')
    .filter((f) => /^(services|routes|middleware|utils|config|[^/]+\.js$)/.test(f) && !/\.test\.js$|^jest/.test(f));
  expect(files.length).toBeGreaterThan(50);
  const fs = require('fs'); const path = require('path');
  expect(files.filter((f) => /require\([^)]*tests\/|readFile\w*\([^)]*fixtures/.test(fs.readFileSync(path.join(__dirname, '../..', f), 'utf8')))).toEqual([]);
});
test('ব্যালেন্স ছাড়া বিলের SMS পড়া হয় না, আলাদা করে চেনা যায়', () => {
  const bill = 'Bill successfully paid.\nBiller: TEST\nMMYYYY/Contact: 102026\nA/C: 90000000\nAmount: Tk 904.00\nFee: Tk 0.00\nTrxID: TST5BA9IEX at 10/11/2026 18:44';
  expect(p.parseSms('bkash', 'personal', bill).ok).toBe(false);
  expect(p.lacksBalance(bill)).toBe(true);
  for (const t of p.TEMPLATES) expect(p.lacksBalance(sample(t.text, true))).toBe(false);
});
test('দুটো ফরম্যাট একসাথে মিললে কোনোটাই নয়', () => {
  const t = p.BY_KEY.get('bkash.receive');
  p.TEMPLATES.push({ ...t, key: 'bkash.twin' });
  try { expect(p.parseSms('bkash', 'personal', sample(t.text, true)).ok).toBe(false); } finally { p.TEMPLATES.pop(); }
});

test('নাম্বারের মিল: Rocket-এর ১১ ও ১২ অঙ্ক', () => {
  expect(p.sameNumber('rocket', '017000000015', '01700000001')).toBe(true);
  expect(p.sameNumber('rocket', '017000000015', '017000000016')).toBe(false);
  expect(p.sameNumber('rocket', '017000000025', '01700000001')).toBe(false);
  expect(p.sameNumber('bkash', '017000000015', '01700000001')).toBe(false);
  expect(p.sameNumber('bkash', null, null)).toBe(false);
});
test('ঢাকা নাম্বারের মিল: দেখা যাওয়া প্রতিটা অঙ্ক', () => {
  expect(p.sameNumber('bkash', '0170****052', '01700000052')).toBe(true);
  expect(p.sameNumber('bkash', '0170****052', '01700000053')).toBe(false);
  expect(p.sameNumber('bkash', '0170****052', '01800000052')).toBe(false);
  expect(p.sameNumber('bkash', '0170****052', '0170****052'.replace('0170', '0171'))).toBe(false);
  expect(p.sameNumber('bkash', '0170****052', '017000000052')).toBe(false);
});
test('ফেরত, ব্যর্থ ও অপেক্ষমাণ লেনদেনের লেখা, আর তার TrxID', () => {
  expect(p.outcomeWord('Your transaction TrxID TST1234567 of Tk 500.00 has been reversed.')).toBe('reversed');
  expect(p.outcomeWord('Cash Out Tk 500.00 failed. TrxID TST1234567')).toBe('failed');
  expect(p.outcomeWord('Send Money Tk 500.00 cancelled. TrxID TST1234567')).toBe('cancelled');
  expect(p.outcomeWord('Payment of Tk 500.00 is pending. TrxID TST1234567')).toBe('pending');
  expect(p.outcomeWord('You have received Tk 500.00')).toBe(null);
  expect(p.trxIdsIn('TrxID TST1234567, TxnID: TST12345')).toEqual(['TST1234567', 'TST12345']);
});
test('অচেনা SMS থেকে শুধু ব্যালেন্সের হিসাব', () => {
  const s = 'Agent commission Tk 30.00 credited. Balance Tk 130.00. TrxID TST1234567 at 24/12/2026 10:00';
  expect(p.looseMove(s, 10000)).toEqual({ amount: 3000, balance: 13000, delta: 3000 });
  expect(p.looseMove(s, null)).toMatchObject({ delta: 3000 });
  expect(p.looseMove('Service Tk 30.00. Fee Tk 1.00. Balance Tk 69.00. TrxID TST1234567', 10000)).toMatchObject({ delta: -3100 });
  expect(p.looseMove('Service Tk 30.00. Balance Tk 69.00. TrxID TST1234567', 5000)).toBe(null);
  expect(p.looseMove(s.replace(/TrxID \w+/, ''), 10000)).toMatchObject({ delta: 3000 });
  // ফেরত: হুবহু মিললে তবেই, শব্দ দেখে নয়
  expect(p.looseMove(s.replace('credited', 'reversed'), 10000)).toMatchObject({ delta: 3000 });
  expect(p.looseMove(s.replace('credited', 'reversed'), 5000)).toBe(null);
  for (const bad of [s.replace('credited', 'pending'), `${s} Balance Tk 5.00`, s.replace('credited', 'credited Tk 5.00'), `${s} TrxID TST7654321`]) expect(p.looseMove(bad, 10000)).toBe(null);
});
test('না-লেখা কমিশনের ছাড় শুধু bKash এজেন্টে, আর লেখা থাকলে নয়', () => {
  expect(p.hiddenCommission('bkash.agent_cash_out', 100000, null)).toBe(500);
  for (let a = 200; a <= 2000000; a += 200) if (p.hiddenCommission('bkash.agent_cash_out', a, null) !== a / 200) throw new Error(`${a}`); // এক পয়সাও বেশি নয়
  expect(p.hiddenCommission('bkash.agent_cash_out', 100000, 410)).toBe(0);
  expect(p.hiddenCommission('bkash.receive', 100000, null)).toBe(0);
  expect(p.hiddenCommission('nagad.agent_cash_out', 100000, null)).toBe(0);
});
test('OTP ও PIN-এর SMS ধরা পড়ে, লেনদেনের SMS নয়', () => {
  for (const s of ['Your OTP is 123456', '123456 is your verification code', 'PIN: 1234', 'আপনার ওটিপি ১২৩৪৫৬']) expect(p.looksSecret(s)).toBe(true);
  for (const t of p.TEMPLATES) expect(p.looksSecret(sample(t.text, true))).toBe(false);
});
test('Ref-এর লেখা বাদে OTP/PIN যাচাই: অ্যাপের সাথে একই নমুনা', () => {
  const fs = require('fs'); const path = require('path');
  const file = path.join(__dirname, '../fixtures/smsOutgoing.txt');
  const rows = fs.readFileSync(file, 'utf8').split('\n').filter((l) => /^(send|stop)\t/.test(l)).map((l) => l.replace(/\\n/g, '\n').split('\t'));
  expect(rows.length).toBeGreaterThan(12);
  for (const [kind, text] of rows) expect([text, p.looksSecret(text)]).toEqual([text, kind === 'stop']);
  const copy = path.join(__dirname, '../../android-app/core/src/test/resources/smsOutgoing.txt');
  if (fs.existsSync(path.dirname(copy))) expect(fs.readFileSync(copy, 'utf8')).toBe(fs.readFileSync(file, 'utf8'));
});
test('অচেনা SMS-এর ঢাকা রূপে কোনো অঙ্ক বা আইডি থাকে না', () => {
  const m = p.maskText('Offer 01700000001 Tk 55 TrxID ABC1234567');
  expect(m).not.toMatch(/\d|ABC/);
});
test('শিকল: উল্টো ক্রমের ৫টাই সাজায়, না-মেলা বাদ', () => {
  const rec = (id, balance, delta) => ({ id, balance, delta, kind: 'in' });
  const list = [rec(5, '1500.00', '100.00'), rec(3, '1300.00', '100.00'), rec(9, '9999.00', '50.00'), rec(1, '1100.00', '100.00'), rec(4, '1400.00', '100.00'), rec(2, '1200.00', '100.00')];
  expect(longestPath(100000, list).map((x) => x.id)).toEqual([1, 2, 3, 4, 5]);
  expect(longestPath(5, list)).toEqual([]);
});
test('শিকলের সময়: ২ মিনিটের বেশি পুরনো জোড়া লাগে না; hold-এ শুধু নতুনটার চেয়ে নতুনগুলো', () => {
  const t0 = Date.UTC(2026, 0, 1); const rec = (id, balance, delta, sec) => ({ id, balance, delta, phone_time: new Date(t0 + sec * 1000) });
  const ids = (...a) => longestPath(...a).map((x) => x.id);
  const next = rec(2, '1300.00', '200.00', 0);
  expect(ids(100000, [rec(1, '1100.00', '100.00', 120), next])).toEqual([1, 2]);
  expect(ids(100000, [rec(1, '1100.00', '100.00', 121), next])).toEqual([1]);
  // অল্প অল্প করেও পিছানো যায় না
  expect(ids(100000, [rec(1, '1100.00', '100.00', 200), rec(2, '1200.00', '100.00', 100), rec(3, '1300.00', '100.00', 10)])).toEqual([1, 2]);
  expect(ids(110000, [next], { lastAt: new Date(t0 + 121000) })).toEqual([]);
  expect(ids(110000, [next], { lastAt: new Date(t0 + 120000) })).toEqual([2]);
  const held = (sec) => ids(100000, [rec(1, '1100.00', '100.00', sec), next], { held: true, freshId: 1 });
  expect(held(1)).toEqual([1]); expect(held(-600)).toEqual([1, 2]);
});
test('ভুল আকারের event বাদ', () => {
  const good = { event_id: 'a'.repeat(32), sender: 'bKash', body: 'x', received_at: Date.now(), source: 'live', sim: { id: '1', slot: 0 } };
  expect(cleanEvent(good)).toBeTruthy();
  for (const bad of [{ event_id: 'short' }, { source: 'x' }, { received_at: Date.now() + 9e6 }, { received_at: '1' }, { body: '' }, { body: 5 }, { sender: null }]) expect(cleanEvent({ ...good, ...bad })).toBeNull();
});
