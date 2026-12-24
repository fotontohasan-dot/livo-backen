// SMS পার্সার: জানা ফরম্যাট, গঠনের কড়াকড়ি, টাকা ও নাম্বার। সব নাম্বার ও TrxID বানানো।
const p = require('../../services/smsDeposit/parser');
const { longestPath, cleanEvent } = require('../../services/smsDeposit/ledger');

/** ফরম্যাটের লেখা থেকেই নমুনা: সব ঐচ্ছিক অংশসহ বা ছাড়া */
const V = { amount: '1,250.50', fee: '5.00', commission: '2.05', balance: '10,000.00', phone: '01700000001', trx: 'TST1234567', time: '24/12/2026 14:05', ref: 'abc', name: 'Test Shop' };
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

test('নাম্বারের মিল: Rocket-এর ১১ ও ১২ অঙ্ক', () => {
  expect(p.sameNumber('rocket', '017000000015', '01700000001')).toBe(true);
  expect(p.sameNumber('rocket', '017000000015', '017000000016')).toBe(false);
  expect(p.sameNumber('rocket', '017000000025', '01700000001')).toBe(false);
  expect(p.sameNumber('bkash', '017000000015', '01700000001')).toBe(false);
  expect(p.sameNumber('bkash', null, null)).toBe(false);
});
test('OTP ও PIN-এর SMS ধরা পড়ে, লেনদেনের SMS নয়', () => {
  for (const s of ['Your OTP is 123456', '123456 is your verification code', 'PIN: 1234', 'আপনার ওটিপি ১২৩৪৫৬']) expect(p.looksSecret(s)).toBe(true);
  for (const t of p.TEMPLATES) expect(p.looksSecret(sample(t.text, true))).toBe(false);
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
test('ভুল আকারের event বাদ', () => {
  const good = { event_id: 'a'.repeat(32), sender: 'bKash', body: 'x', received_at: Date.now(), source: 'live', sim: { id: '1', slot: 0 } };
  expect(cleanEvent(good)).toBeTruthy();
  for (const bad of [{ event_id: 'short' }, { source: 'x' }, { received_at: Date.now() + 9e6 }, { received_at: '1' }, { body: '' }, { body: 5 }, { sender: null }]) expect(cleanEvent({ ...good, ...bad })).toBeNull();
});
