// tests/parity/smsWords.js
// SMS-এর লেখা বোঝার নিয়মগুলোর নমুনা: Node-এর parser.js যা বলে → tests/fixtures/smsWords.json (server-rs/src/sms.rs-এর পরীক্ষা মেলায়)
const fs = require('fs'); const path = require('path'); const p = require('../../services/smsDeposit/parser');
let seed = 7; const rnd = (n) => { seed = (Math.imul(seed, 1103515245) + 12345) >>> 0; return Math.floor((seed / 2 ** 32) * n); }; const pick = (a) => a[rnd(a.length)];
const fixed = [
  'Your bKash PIN is 1234', '123456 is your code', 'Your verification code 998877', 'OTP: 4455', 'password=12345678', 'pin 12', 'Your code for login is : 778899', 'আপনার ওটিপি ৪৫৬৭', 'one time offer', 'one-time password', 'Use code SAVE20 today', 'Encoded 123456 thing',
  'You have received Tk 500.00 from 01711111111. Ref my pin 1234. Fee Tk 0.00. Balance Tk 1,500.00. TrxID ABCD1234EF at 01/02/2027 10:11', 'You have received Tk 500.00 from 01711111111. Ref otp 9999. Balance Tk 1500', 'Received Tk 5 .Ref-code 5555, Balance: 10.00 TxnID: ABCDEFGH12 Date: 1/2/27',
  'Bill successfully paid. Biller: DESCO. Amount: Tk 1,250.00 Fee: Tk 10 TrxID: BILL1234XY', 'Bill successfully paid. Biller: DESCO. Amount: Tk 1,250.567 TrxID: BILL1234XY', 'Bill successfully paid. Biller: X Amount: Tk 100 Amount: Tk 50 TrxID ABCDEFGH1', 'Bill successfully paid. Biller: X Amount: Tk 0 TrxID ABCDEFGH1', 'Bill successfully paid. Biller: X Amount: Tk 9 Balance 5 TrxID ABCDEFGH1', 'Bill successfully paid. Biller: X Amount:Tk900 Fee:Tk5 Fee:Tk6 TxnID ABCDEFGH1',
  'Your payment of Tk 50 has been reversed. TrxID AAAA1111BB', 'Transaction cancelled TrxID AAAA1111BB', 'Canceled', 'Payment failed. TrxID aaaa1111bb TxnID: CCCC2222DD', 'Your request is pending', 'refunded Tk 20.00 Balance Tk 120.00', '', '   ', 'abc_123456 x', 'A1B2C3 a1b2c abcdef 123456 ১২৩৪৫৬', 'Tk 1,234.567 Balance 1,234.56', 'Commission Tk 1,00,000.50 Balance: Tk 2,00,000', 'Tk 12,3 Balance Tk 1,2345'
];
const words = ['received', 'Commission', 'cash back', 'bonus', 'sent', 'payment', 'recharge', 'withdrawn', 'reversed', 'failed', 'pending', 'hello', 'টাকা', 'credited', 'debited'];
const num = () => pick([String(rnd(900) + 1), `${rnd(900)}.${rnd(99)}`, `${1 + rnd(99)},${String(rnd(1000)).padStart(3, '0')}.00`, `${rnd(9)},${String(rnd(100)).padStart(2, '0')},${String(rnd(1000)).padStart(3, '0')}`, '0', '12.345', '1234567890', `${rnd(99)},`]);
const id = () => Array.from({ length: 7 + rnd(8) }, () => pick([...'ABCDEFGHJ0123456789'])).join('');
const part = () => pick([() => `Tk ${num()}`, () => `Tk.${num()}`, () => `Tk${num()}`, () => `Fee Tk ${num()}`, () => `Fee: Tk. ${num()}`, () => `Balance Tk ${num()}`, () => `Balance: ${num()}`, () => `balance ${num()}`, () => `TrxID ${id()}`, () => `TxnID: ${id()}`, () => `trx id ${id().toLowerCase()}`, () => pick(words), () => pick(words), () => `017${rnd(1e8)}`, () => pick(['pin', 'code', 'otp', 'is', 'your', 'Ref ', 'at 1/2/2027'])])();
const texts = [...fixed]; while (texts.length < 1500) texts.push(Array.from({ length: 1 + rnd(7) }, part).join(pick([' ', '. ', ', ', ' '])));
const move = (m) => (m ? [m.amount, m.fee ?? null, m.balance, m.delta, m.trxKey ?? null] : null);
const out = [...new Set(texts)].map((text) => {
  const loose = p.looseMove(text, null); const sums = [...p.normalizeText(text).matchAll(/Tk\.? ?([\d,]+(?:\.\d{1,2})?)/g)].map((m) => p.toPaisa(m[1])).filter((n) => n); const b = /balance:? ?(?:Tk\.? ?)?([\d,.]+)/i.exec(text); const bal = b ? p.toPaisa(b[1]) : null;
  const now = bal === null || !sums.length ? pick([0, 10000]) : pick([bal - sums[0], bal + sums[0], bal]);
  return { text, secret: p.looksSecret(text), outcome: p.outcomeWord(text), ids: p.trxIdsIn(text), mask: p.maskText(text), none: p.lacksBalance(text), bill: move(p.billMove(text)), loose: move(loose), now, near: move(p.looseMove(text, now)) };
});
if (process.argv.includes('--check')) { const same = fs.readFileSync(path.join(__dirname, '../fixtures/smsWords.json'), 'utf8') === `${JSON.stringify(out)}\n`; console.log(same ? 'SMS নমুনা: ঠিক আছে' : 'SMS নমুনা: পুরনো'); process.exit(same ? 0 : 1); }
fs.writeFileSync(path.join(__dirname, '../fixtures/smsWords.json'), `${JSON.stringify(out)}\n`); console.log(`${out.length}টা লেখা; বিল ${out.filter((x) => x.bill).length}, আলগা ${out.filter((x) => x.loose).length}, কাছাকাছি ${out.filter((x) => x.near).length}, গোপন ${out.filter((x) => x.secret).length}`);
