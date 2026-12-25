// অটো-অ্যাপ্রুভের প্রতিটা শর্ত আলাদা করে: সব ঠিক থাকলে ok, ঠিক একটা বদলালে শুধু সেই শর্তটাই আটকায়। সব মান বানানো।
const { evaluate } = require('../../services/smsDeposit/match');

const NOW = Date.UTC(2026, 0, 10, 12);
const MIN = 60 * 1000;
const at = (min) => new Date(NOW + min * MIN);
const good = () => ({
  request: { id: 1, user_id: 7, type: 'deposit', status: 'pending', method: 'bkash', amount: '500.50', transaction_id: ' tst1234567 ', account_number: '01700000001', gateway: null, gateway_tran_id: null },
  record: {
    id: 3, provider: 'bkash', trx_key: 'TST1234567', customer_number: '01700000001', amount: '500.50', kind: 'in', status: 'unused', matched_request_id: null, source: 'live',
    phone_time: at(-1), sms_time: at(-2), balance_ok: true, chain_state: 'linked', chain_first: false, format_key: 'bkash.receive', account_id: 5, hold: false, mode: 'on',
    removed_at: null, device_status: 'active', sim_ok: true, method_ok: true
  },
  user: { id: 7, is_banned: false, deleted_at: null },
  cfg: { max_per_deposit: 5000, max_user_day: 20000, max_total_day: 100000 },
  formats: ['bkash.receive'], owners: [], rejected: [], returned: [], submitted: 0, userSpent: 0, daySpent: 0
});
function run(change) {
  const x = good(); if (change) change(x);
  return evaluate(x.request, {
    records: x.record ? [x.record] : [], users: new Map(x.user ? [[7, x.user]] : []), cfg: x.cfg, formats: new Set(x.formats), owners: x.owners, rejected: new Set(x.rejected),
    returned: new Set(x.returned), submitted: new Map([[1, at(x.submitted).getTime()]]), userSpent: new Map([[7, x.userSpent]]), daySpent: x.daySpent
  }, NOW);
}

test('সব ঠিক থাকলে ok; ঠিক সীমায় থাকলেও', () => {
  expect(run()).toMatchObject({ ok: true, mode: 'on', failed: [] });
  expect(run((x) => { x.request.amount = x.record.amount = '5000'; x.userSpent = 1500000; x.daySpent = 9500000; x.record.sms_time = at(-60); }).ok).toBe(true);
  expect(run((x) => { x.owners = [{ user_id: 7, account_number: '01700000001' }]; }).ok).toBe(true);
});
test.each([
  ['sms', 'SMS নেই', (x) => { x.record = null; }],
  ['sms', 'অন্য TrxID', (x) => { x.record.trx_key = 'TST7654321'; }],
  ['provider', 'অন্য কোম্পানি', (x) => { x.record.provider = 'nagad'; }],
  ['number', 'অন্য নাম্বার', (x) => { x.record.customer_number = '01700000002'; }],
  ['number', 'নাম্বার ছাড়া', (x) => { x.record.customer_number = null; }],
  ['amount', 'এক পয়সা কম', (x) => { x.record.amount = '500.49'; }],
  ['incoming', 'টাকা যাওয়ার', (x) => { x.record.kind = 'out'; }],
  ['unused', 'used', (x) => { x.record.status = 'used'; }],
  ['unused', 'expired', (x) => { x.record.status = 'expired'; }],
  ['unused', 'conflict', (x) => { x.record.status = 'conflict'; }],
  ['unused', 'আরেক অনুরোধে মেলা', (x) => { x.record.matched_request_id = 9; }],
  ['live', 'পরে তোলা', (x) => { x.record.source = 'catchup'; }],
  ['fresh', 'ফোনে এসেছে ৬১ মিনিট আগে', (x) => { x.record.phone_time = x.record.sms_time = at(-61); }],
  ['fresh', 'লেখা সময় ৬১ মিনিট আগের', (x) => { x.record.sms_time = at(-61); }],
  ['fresh', 'ভবিষ্যতের', (x) => { x.record.phone_time = x.record.sms_time = at(6); x.submitted = 5; }],
  ['clock', 'লেখা সময় ফোনে আসার ১০ মিনিট পরের', (x) => { x.record.phone_time = at(-30); x.record.sms_time = at(-20); }],
  ['submitted', 'জমা দেওয়ার ১০ মিনিট পরের লেনদেন', (x) => { x.submitted = -12; }],
  ['submitted', 'SMS-এ সময় নেই', (x) => { x.record.sms_time = null; }],
  ['returned', 'আগের ডিপোজিটের টাকা ফেরত গেছে', (x) => { x.returned = [7]; }],
  ['balance', 'balance_ok নয়', (x) => { x.record.balance_ok = false; }],
  ['balance', 'শিকলের বাইরে', (x) => { x.record.chain_state = 'orphan'; }],
  ['first', 'প্রথম SMS', (x) => { x.record.chain_first = true; }],
  ['format', 'অনিশ্চিত ফরম্যাট', (x) => { x.formats = []; }],
  ['hold', 'hold', (x) => { x.record.hold = true; }],
  ['device', 'সরানো নাম্বার', (x) => { x.record.removed_at = at(-1); }],
  ['device', 'বাতিল ফোন', (x) => { x.record.device_status = 'revoked'; }],
  ['device', 'SIM নেই', (x) => { x.record.sim_ok = false; }],
  ['device', 'বদলানো পেমেন্ট মেথড', (x) => { x.record.method_ok = false; }],
  ['user', 'ইউজার নেই', (x) => { x.user = null; }],
  ['user', 'ব্যান', (x) => { x.user.is_banned = true; }],
  ['user', 'মুছে ফেলা', (x) => { x.user.deleted_at = at(-1); }],
  ['gateway', 'গেটওয়ে', (x) => { x.request.gateway = 'g'; }],
  ['gateway', 'গেটওয়ের আইডি', (x) => { x.request.gateway_tran_id = 'g1'; }],
  ['rejected', 'আগে রিজেক্ট', (x) => { x.rejected = ['TST1234567']; }],
  ['reuse', 'অন্য ইউজারের নাম্বার', (x) => { x.owners = [{ user_id: 8, account_number: '8801700000001' }]; }],
  ['limit_deposit', 'এক ডিপোজিটের সীমা', (x) => { x.cfg.max_per_deposit = 500; }],
  ['limit_user', 'ইউজারের দিনের সীমা', (x) => { x.userSpent = 1950000; }],
  ['limit_day', 'মোট দিনের সীমা', (x) => { x.daySpent = 9950000; }]
])('%s: %s', (key, _name, change) => {
  expect(run(change)).toMatchObject({ ok: false, failed: [key] });
});
test('নাম্বার জোড়া না থাকলে hold ও device দুটোই আটকায়', () => {
  expect(run((x) => { x.record.account_id = null; }).failed).toEqual(['hold', 'device']);
});
test('ডিপোজিট নয় বা pending নয়: সব মিললেও ok নয়', () => {
  for (const change of [(x) => { x.request.type = 'withdraw'; }, (x) => { x.request.status = 'approved'; }]) expect(run(change)).toMatchObject({ ok: false, failed: [] });
});
