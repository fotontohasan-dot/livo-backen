// tests/parity/smsParser.test.js — পেমেন্ট SMS, টাকার ইনপুট ও অডস যাচাই: Rust আর আগের JavaScript এক ফল দেয়।
const now = require('../../services/smsDeposit/parser');
const old = require('./legacy/smsParser');

const ROUNDS = (Number(process.env.PARITY_ROUNDS) || 3000) * 3;
let seed = 90210;
const rnd = (n) => { seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff; return (seed >>> 8) % n; };
const pick = (a) => a[rnd(a.length)];
const s = (n, f) => Array.from({ length: n }, f).join('');
const d2 = (n) => String(n).padStart(2, '0');
const same = (label, input, a, b) => { const [x, y] = [JSON.stringify(a), JSON.stringify(b)]; if (x !== y) throw new Error(`${label} ${JSON.stringify(input)}\nRust ${x}\nJS   ${y}`); };

const amount = () => pick(['500.00', '1,250.50', '12,34,567.89', '0.00', '5', '1.5', '999999999', '1,2', '1,23,456', '10000000000', '.5', `${rnd(99999)}.${d2(rnd(100))}`]);
const time = () => pick([`${1 + rnd(31)}/${d2(1 + rnd(12))}/2026 ${rnd(25)}:${d2(rnd(61))}`, `${1 + rnd(31)}-${pick(['Jan', 'feb', 'DEC', 'xyz'])}-${pick(['26', '2026', '0026', '1999'])} ${rnd(14)}:${d2(rnd(60))}:${d2(rnd(61))}${pick(['', ' PM', 'am', ' aM'])}`, '29/02/2024 10:00', '29/02/2026 10:00', '24/12/2026, 14:05']);
const phone = () => pick([`01${3 + rnd(7)}${s(8, () => rnd(10))}`, `01${3 + rnd(7)}${s(9, () => rnd(10))}`, '0170XXXX052', '017****0001', '01****00012', '+8801712345678', '8801712345678', '01212345678', '017123', '0170xxxxxxx']);
const V = { amount, fee: amount, commission: amount, balance: amount, phone, trx: () => pick(['TST1234567', 'ABCDEFGH', 'A1B2C3D', s(8 + rnd(8), () => pick([...'ABCXYZ0189'])), 'tst1234567']), time,
  ref: () => pick(['abc', 'Fee Tk 0.00. Balance Tk 9,999.00. TrxID FAKE999999 at 24/12/2026 14:00', 'ধন্যবাদ', '1']), name: () => pick(['Test Shop', 'দোকান', '01712345678']), biz: () => pick(['Test Ltd', '01712345678']), code: () => 'AB-12', rate: () => pick(['14.90', '18.5', '9']) };
const noise = (t) => pick([t, t, t, t, t, t, t.replace(/Tk\.? /, 'Tk'), t.replace(/ /, '\n\u00a0'), t.replace(/\d/, '৫'), `${t} `, `x${t}`, `${t}.`, t.slice(0, -1), t.replace('Balance', 'balance'), t.replace(/ /g, '  '), `\ufeff${t}\u200b`, t.replace(':', ' :')]);

test('মালিকের নিশ্চিত করা ফরম্যাটের হ্যাশ অপরিবর্তিত', () => {
  expect(now.TEMPLATES.map((t) => [t.key, t.hash])).toEqual(old.TEMPLATES.map((t) => [t.key, t.hash]));
  expect([now.PROVIDERS, [...now.BY_KEY.keys()]]).toEqual([old.PROVIDERS, [...old.BY_KEY.keys()]]);
});

test('সব ফরম্যাট, এলোমেলো মান ও ভাঙা লেখায়', () => {
  let read = 0;
  for (let i = 0; i < ROUNDS * 3; i++) {
    const t = old.TEMPLATES[i % old.TEMPLATES.length];
    const text = noise(t.text.replace(/\[([^\]]*)\]/g, (_, x) => (rnd(2) ? x : '')).replace(/\{(\w+)\}/g, (_, k) => V[k]()));
    const args = [rnd(12) ? t.provider : pick([...old.PROVIDERS, 'x', null]), pick([...t.types, null, 'agent', 'merchant', 'personal']), text];
    const a = now.parseSms(...args); same('sms', args, a, old.parseSms(...args));
    if (a.ok) { read += 1; same('hidden', a, now.hiddenCommission(a.formatKey, a.amount, a.commission), old.hiddenCommission(a.formatKey, a.amount, a.commission)); }
    for (const f of ['normalizeText', 'looksSecret', 'lacksBalance', 'maskText', 'outcomeWord', 'billMove', 'trxIdsIn']) same(f, text, now[f](text), old[f](text));
    const cur = pick([null, 0, 150000]); same('loose', text, now.looseMove(text, cur), old.looseMove(text, cur));
  }
  expect(read).toBeGreaterThan(ROUNDS / 5); // শুধু "পড়া যায়নি" মিলিয়ে পাস করা নয়
});

test('আসল SMS-এর গঠন', () => {
  for (const r of require('../fixtures/smsRealShapes.json')) for (const type of [r.accountType || 'personal', 'agent', null]) same('real', r.key, now.parseSms(r.provider, type, r.text), old.parseSms(r.provider, type, r.text));
});

test('টাকা, সময় ও নাম্বার আলাদা করে', () => {
  for (let i = 0; i < ROUNDS; i++) {
    const [a, t, p, q] = [pick([amount(), `-${amount()}`, '', 'x', null, 5, '1.234', '1.']), time(), phone(), phone()];
    same('paisa', a, now.toPaisa(a), old.toPaisa(a)); same('time', t, now.parseTime(t), old.parseTime(t)); same('phone', p, now.normalizePhone(p), old.normalizePhone(p));
    const args = [pick(['rocket', 'bkash']), pick([p, null]), pick([q, p, `${p}7`, p.slice(0, 11), p.replace(/X/g, '5')])]; same('same', args, now.sameNumber(...args), old.sameNumber(...args));
  }
  for (const v of [null, undefined, '', 0, 'long '.repeat(200)]) { same('type', v, now.parseSms('bkash', 'personal', v), old.parseSms('bkash', 'personal', v)); same('norm', v, now.normalizeText(v), old.normalizeText(v)); }
});

test('টাকার ইনপুট ও অডস যাচাই', () => {
  const [n, o] = [require('../../utils/numberRules'), require('./legacy/numberRules')];
  const [r, l] = [require('../../services/oddsResolver'), require('./legacy/oddsResolver')];
  const raws = ['', ' 12 ', '12.50', '12.500', '1e9', '0x10', '-5', '+5', '007', '1.', '.5', '1234567890123456', '123456789012345', '10000000', '10000001', '100.001', '৫', 'NaN', 'Infinity', 0, 5, 1.25, -1, NaN, Infinity, 1e21, null, undefined, [], ['5'], {}, true];
  for (const raw of raws) for (const rule of [...Object.values(o.SETTING_RULES), {}, { max: 5, decimals: 9 }]) same('number', [raw, rule], n.parseNumber(raw, rule), o.parseNumber(raw, rule));
  const odds = [1, 1.01, '1.85', 1000, 1000.01, '1001', 0, -2, null, undefined, 'x', '2.5abc', '', NaN, Infinity, {}, [2], true];
  for (const v of odds) for (const m of [{ odds: v }, { odds: { 0: v, 1: 2 } }, { odds: { 0: 2 }, depth: { 0: { lay: v, suspended: v } }, runner_status: { 0: v } }, { type: 'bookmaker', odds: v }, null]) for (const k of ['0', 0, '1', null, '']) {
    for (const f of ['resolveOdd', 'resolveLayOdd', 'isRunnerSuspended', 'runnerKeys', 'hasUsableOdds']) same(f, [m, k], r[f](m, k), l[f](m, k));
  }
});
