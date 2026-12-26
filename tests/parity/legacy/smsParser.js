// services/smsDeposit/parser.js
// পেমেন্ট SMS পড়া। শুধু হিসাব, ডাটাবেস বা নেটওয়ার্ক নেই।
//
// প্রতিটা ফরম্যাট পুরো SMS-এর গঠন (শুরু থেকে শেষ), আংশিক মিল চলে না। গ্রাহকের লেখা অংশ ({ref}, {name}) শুধু
// নির্দিষ্ট ঘরের মাঝে থাকতে পারে; তার আগের ও পরের ঘরগুলো শুরু ও শেষ থেকে বাঁধা, তাই ref-এ "Balance Tk …" লিখলেও
// আসল ঘরের জায়গা নেয় না। দুটো ফরম্যাট একসাথে মিললে কোনোটাই ধরা হয় না।
//
// bKash ও Nagad personal, bKash agent (Cash Out, Cash In) ও Nagad agent (Cash Out)-এর আসল SMS-এর সাথে মেলানো
// (tests/fixtures/smsRealShapes.json); Nagad agent Cash In, merchant, Rocket ও Upay-এর আসল নমুনা এখনো নেই।
// তবু সব ফরম্যাট শুরুতে "অনিশ্চিত"। মালিক আসল SMS দেখে 2FA দিয়ে নিশ্চিত করলে তবেই অটোতে লাগে
// (sms_formats)। কোনো ফরম্যাটের লেখা বা সূত্র বদলালে templateHash বদলায়, আর আগের নিশ্চিতকরণ নিজে বাতিল হয়।
const crypto = require('crypto');

const PROVIDERS = ['bkash', 'nagad', 'rocket', 'upay'];

const AMOUNT = '((?:\\d{1,3}(?:,\\d{2,3})+|\\d{1,9})(?:\\.\\d{1,2})?)';
const TOKENS = {
  amount: AMOUNT, fee: AMOUNT, commission: AMOUNT, balance: AMOUNT,
  phone: '((?:\\+?88)?01[0-9Xx*]{9,10})',
  trx: '([A-Z0-9]{8,14})',
  time: '(\\d{1,2}[/-](?:\\d{1,2}|[A-Za-z]{3})[/-]\\d{2,4},? \\d{1,2}:\\d{2}(?::\\d{2})?(?: ?[AaPp][Mm])?)'
};
// biz: অক্ষর দিয়ে শুরু, তাই কখনো ফোন নাম্বার নয়
const FREE = { name: '.{1,60}?', ref: '.{1,120}?', biz: '[A-Za-z].{0,59}?', code: '[A-Za-z0-9-]{1,40}', rate: '\\d{1,3}(?:\\.\\d{1,2})?' };

// সূত্র: ব্যালেন্সের বদল = amount, fee ও commission-এর যোগ-বিয়োগ (চিহ্ন প্রতিটা ফরম্যাটে আলাদা)
const IN = { amount: 1, fee: -1 };
const OUT = { amount: -1, fee: -1 };
const AGENT_IN = { amount: 1, fee: -1, commission: 1 };
const AGENT_OUT = { amount: -1, fee: -1, commission: 1 };

// [] = থাকতেও পারে, না-ও পারে। Tk-এর পরে ফাঁকা থাকা বা না থাকা দুটোই চলে।
const BK_END = 'Balance Tk {balance}. TrxID {trx} at {time}[.][ Download App: https://bKa.sh/8app]';
const PRIYO = 'Priyo Cash Out at {rate}/thousand'; // তারিখের পরে, ফাঁকা ছাড়াও আসে
const RK_END = 'Your A/C Balance: Tk{balance} TxnId:{trx} Date:{time}.[ Download https://bit.ly/nexuspay]';
const T = (key, provider, types, kind, sign, text) => ({ key, provider, types, kind, sign, text });
const TEMPLATES = [
  // ---- bKash ----
  T('bkash.receive', 'bkash', ['personal', 'agent'], 'in', IN, `You have received Tk {amount} from {phone}.[ Ref {ref}.][ Fee Tk {fee}.] ${BK_END}`),
  T('bkash.cash_in', 'bkash', ['personal'], 'in', IN, `Cash In Tk {amount} from {phone} successful.[ Fee Tk {fee}.] ${BK_END}`),
  T('bkash.add_money', 'bkash', ['personal', 'agent', 'merchant'], 'in', IN, `You have received deposit from iBanking of Tk {amount} from {name}.[ Fee Tk {fee}.] ${BK_END}`),
  T('bkash.cash_out', 'bkash', ['personal', 'merchant'], 'out', OUT, `Cash Out Tk {amount} to {phone} successful.[ Fee Tk {fee}.] ${BK_END}[${PRIYO}][ ${PRIYO}]`),
  T('bkash.send_money', 'bkash', ['personal', 'agent'], 'out', OUT, `Send Money Tk {amount} to {phone} successful.[ Ref {ref}.][ Fee Tk {fee}.] ${BK_END}`),
  T('bkash.payment', 'bkash', ['personal', 'merchant'], 'out', OUT, `Payment Tk {amount} to {name} successful.[ Ref {ref}.][ Fee Tk {fee}.] ${BK_END}`),
  T('bkash.payment_of', 'bkash', ['personal', 'merchant'], 'out', OUT, `Payment of Tk {amount} to {name} is successful.[ Ref {ref}.][ Fee Tk {fee}.] ${BK_END}`),
  // একই TrxID-তে পরে "is successful" আসে, ব্যালেন্স একই থাকে; দ্বিতীয়টা তাই "আগেই এসেছে" ধরা হয় (ledger.js)
  T('bkash.payment_reserved', 'bkash', ['personal', 'merchant'], 'out', OUT, `Payment of Tk {amount} is being reserved for {name}.[ Fee Tk {fee}.] ${BK_END}`),
  T('bkash.to_bank', 'bkash', ['personal', 'agent', 'merchant'], 'out', OUT, `bKash to Bank of Tk {amount} for {name} is successful.[ Fee Tk {fee}.] ${BK_END}`),
  // প্রতিষ্ঠান থেকে আসা টাকা ও ক্যাশব্যাক: গ্রাহকের নাম্বার নেই, তাই অটো হয় না; শুধু ব্যালেন্সের হিসাবে লাগে
  T('bkash.receive_business', 'bkash', ['personal', 'agent', 'merchant'], 'in', IN, `You have received Tk {amount} from {biz}.[ Fee Tk {fee}.] ${BK_END}[ Ecommerce COD Payment of {code}]`),
  T('bkash.cashback', 'bkash', ['personal', 'agent', 'merchant'], 'in', IN, 'Congratulations! You have received Cashback Tk {amount}. Balance Tk {balance}. TrxID {trx} at {time}[.][ Explore bKash My Offers!][ Thank You]'),
  T('bkash.recharge', 'bkash', ['personal', 'agent'], 'out', OUT, `Mobile Recharge Tk {amount} to {phone} successful.[ Fee Tk {fee}.] ${BK_END}`),
  T('bkash.agent_cash_out', 'bkash', ['agent'], 'in', AGENT_IN, `Cash Out Tk {amount} from {phone} successful.[ Fee Tk {fee}.][ Comm Tk {commission}.] ${BK_END}`),
  T('bkash.agent_cash_in', 'bkash', ['agent'], 'out', AGENT_OUT, `Cash In Tk {amount} to {phone} successful.[ Fee Tk {fee}.][ Comm Tk {commission}.] ${BK_END}`),
  T('bkash.merchant_payment', 'bkash', ['merchant'], 'in', IN, `You have received payment Tk {amount} from {phone}.[ Ref {ref}.][ Fee Tk {fee}.] ${BK_END}`),
  T('bkash.merchant_refund', 'bkash', ['merchant'], 'out', OUT, `Refund Tk {amount} to {phone} successful.[ Fee Tk {fee}.] ${BK_END}`),
  // ---- Nagad (কয়েক লাইনের; লাইন ভাঙা এক ফাঁকা ধরা হয়) ----
  T('nagad.receive', 'nagad', ['personal', 'agent'], 'in', IN, 'Money Received. Amount: Tk {amount} Sender: {phone}[ Ref: {ref}] TxnID: {trx}[ Fee: Tk {fee}] Balance: [Tk ]{balance} {time}'),
  T('nagad.cash_in', 'nagad', ['personal'], 'in', IN, 'Cash In Received. Amount: Tk {amount} Uddokta: {phone} TxnID: {trx}[ Fee: Tk {fee}] Balance: [Tk ]{balance} {time}'),
  T('nagad.send_money', 'nagad', ['personal', 'agent'], 'out', OUT, 'Send Money Successful. Amount: Tk {amount} Receiver: {phone}[ Ref: {ref}][ Fee: Tk {fee}] TxnID: {trx}[ Fee: Tk {fee}] Balance: [Tk ]{balance} {time}'),
  T('nagad.cash_out', 'nagad', ['personal', 'merchant'], 'out', OUT, 'Cash Out Successful. Amount: Tk {amount} Uddokta: {phone}[ Fee: Tk {fee}] TxnID: {trx}[ Fee: Tk {fee}] Balance: [Tk ]{balance} {time}'),
  T('nagad.payment', 'nagad', ['personal'], 'out', OUT, 'Payment Successful. Amount: Tk {amount} Merchant: {name}[ Ref: {ref}] TxnID: {trx}[ Fee: Tk {fee}] Balance: [Tk ]{balance} {time}'),
  T('nagad.recharge', 'nagad', ['personal', 'agent'], 'out', OUT, 'Mobile Recharge Successful. Amount: Tk {amount} Mobile: {phone} TxnID: {trx} Balance: [Tk ]{balance} {time}'),
  T('nagad.recharge_request', 'nagad', ['personal', 'agent'], 'out', OUT, 'Mobile Recharge Request Received. Amount: Tk {amount} Mobile: {phone} TxnID: {trx} Balance: [Tk ]{balance} {time}'),
  T('nagad.agent_cash_out', 'nagad', ['agent'], 'in', AGENT_IN, 'Cash Out Received. Amount: Tk {amount} Customer: {phone} TxnID: {trx}[ Comm: Tk {commission}] Balance: [Tk ]{balance} {time}'),
  T('nagad.agent_cash_in', 'nagad', ['agent'], 'out', AGENT_OUT, 'Cash In Successful. Amount: Tk {amount} Customer: {phone} TxnID: {trx}[ Comm: Tk {commission}] Balance: [Tk ]{balance} {time}'),
  T('nagad.merchant_payment', 'nagad', ['merchant'], 'in', IN, 'Payment Received. Amount: Tk {amount} Customer: {phone}[ Ref: {ref}] TxnID: {trx}[ Fee: Tk {fee}] Balance: [Tk ]{balance} {time}'),
  T('nagad.merchant_refund', 'nagad', ['merchant'], 'out', OUT, 'Refund Successful. Amount: Tk {amount} Customer: {phone} TxnID: {trx}[ Fee: Tk {fee}] Balance: [Tk ]{balance} {time}'),
  // ---- Rocket (গ্রাহকের নাম্বার ১২ অঙ্ক: ১১ অঙ্ক + চেক অঙ্ক) ----
  T('rocket.receive', 'rocket', ['personal', 'agent'], 'in', IN, `Tk{amount} received from A/C:{phone}[ Ref:{ref}] Fee:Tk{fee}, ${RK_END}`),
  T('rocket.cash_in', 'rocket', ['personal'], 'in', IN, `Tk{amount} Cash-In from A/C:{phone} Fee:Tk{fee}, ${RK_END}`),
  T('rocket.send_money', 'rocket', ['personal', 'agent'], 'out', OUT, `Tk{amount} sent to A/C:{phone}[ Ref:{ref}] Fee:Tk{fee}, ${RK_END}`),
  T('rocket.cash_out', 'rocket', ['personal', 'merchant'], 'out', OUT, `Tk{amount} Cash-Out to A/C:{phone} Fee:Tk{fee}, ${RK_END}`),
  T('rocket.payment', 'rocket', ['personal'], 'out', OUT, `Tk{amount} paid to {name} Fee:Tk{fee}, ${RK_END}`),
  T('rocket.agent_cash_out', 'rocket', ['agent'], 'in', AGENT_IN, `Tk{amount} Cash-Out from A/C:{phone} Fee:Tk{fee},[ Comm:Tk{commission},] ${RK_END}`),
  T('rocket.agent_cash_in', 'rocket', ['agent'], 'out', AGENT_OUT, `Tk{amount} Cash-In to A/C:{phone} Fee:Tk{fee},[ Comm:Tk{commission},] ${RK_END}`),
  T('rocket.merchant_payment', 'rocket', ['merchant'], 'in', IN, `Tk{amount} payment received from A/C:{phone}[ Ref:{ref}] Fee:Tk{fee}, ${RK_END}`),
  T('rocket.merchant_refund', 'rocket', ['merchant'], 'out', OUT, `Tk{amount} refunded to A/C:{phone} Fee:Tk{fee}, ${RK_END}`),
  // ---- Upay ----
  T('upay.receive', 'upay', ['personal', 'agent'], 'in', IN, 'Tk. {amount} has been received from {phone}.[ Ref-{ref}.][ Fee Tk. {fee}.] Balance Tk. {balance}. TrxID {trx} at {time}[.]'),
  T('upay.cash_in', 'upay', ['personal'], 'in', IN, 'Cash-in of Tk. {amount} from {phone} is successful.[ Fee Tk. {fee}.] Balance Tk. {balance}. TrxID {trx} at {time}[.]'),
  T('upay.send_money', 'upay', ['personal', 'agent'], 'out', OUT, 'Tk. {amount} has been sent to {phone}.[ Ref-{ref}.][ Fee Tk. {fee}.] Balance Tk. {balance}. TrxID {trx} at {time}[.]'),
  T('upay.cash_out', 'upay', ['personal', 'merchant'], 'out', OUT, 'Cash-out of Tk. {amount} to {phone} is successful.[ Fee Tk. {fee}.] Balance Tk. {balance}. TrxID {trx} at {time}[.]'),
  T('upay.payment', 'upay', ['personal'], 'out', OUT, 'Payment of Tk. {amount} to {name} is successful.[ Fee Tk. {fee}.] Balance Tk. {balance}. TrxID {trx} at {time}[.]'),
  T('upay.agent_cash_out', 'upay', ['agent'], 'in', AGENT_IN, 'Cash-out of Tk. {amount} from {phone} is successful.[ Fee Tk. {fee}.][ Commission Tk. {commission}.] Balance Tk. {balance}. TrxID {trx} at {time}[.]'),
  T('upay.agent_cash_in', 'upay', ['agent'], 'out', AGENT_OUT, 'Cash-in of Tk. {amount} to {phone} is successful.[ Fee Tk. {fee}.][ Commission Tk. {commission}.] Balance Tk. {balance}. TrxID {trx} at {time}[.]'),
  T('upay.merchant_payment', 'upay', ['merchant'], 'in', IN, 'Payment of Tk. {amount} has been received from {phone}.[ Ref-{ref}.][ Fee Tk. {fee}.] Balance Tk. {balance}. TrxID {trx} at {time}[.]'),
  T('upay.merchant_refund', 'upay', ['merchant'], 'out', OUT, 'Refund of Tk. {amount} to {phone} is successful.[ Fee Tk. {fee}.] Balance Tk. {balance}. TrxID {trx} at {time}[.]')
];

function compile(text) {
  const fields = [];
  let out = '';
  for (const part of text.split(/(\{\w+\}|\[|\])/)) {
    const name = (/^\{(\w+)\}$/.exec(part) || [])[1];
    if (name && FREE[name]) out += FREE[name];
    else if (name) { fields.push(name); out += TOKENS[name]; }
    else if (part === '[') out += '(?:';
    else if (part === ']') out += ')?';
    else out += part.replace(/[.*+?^${}()|\\/]/g, '\\$&').replace(/(Tk(?:\\\.)?) ?/g, '$1 ?').replace(/: ?/g, ': ?');
  }
  return { re: new RegExp(`^${out}$`), fields };
}
for (const t of TEMPLATES) {
  Object.assign(t, compile(t.text));
  t.hash = crypto.createHash('sha256').update(JSON.stringify([t.text, t.sign, t.kind, t.types, TOKENS])).digest('hex').slice(0, 16);
}
const BY_KEY = new Map(TEMPLATES.map((t) => [t.key, t]));

const BN = '০১২৩৪৫৬৭৮৯';
/** বাংলা অঙ্ক ইংরেজিতে, সব ধরনের ফাঁকা ও লাইন ভাঙা এক ফাঁকায় */
const normalizeText = (s) => String(s == null ? '' : s).normalize('NFC')
  .replace(/[০-৯]/g, (c) => BN.indexOf(c)).replace(/[\u200b-\u200f\u2060\ufeff]/g, '').replace(/[\s\u00a0]+/g, ' ').trim();

// OTP/PIN বা গোপন কোডের SMS কখনো রাখা হয় না (অ্যাপও পাঠায় না; android-app-এর SmsFilter-এ একই নিয়ম)
// গ্রাহকের লেখা Ref অংশ দেখা হয় না, যদি তার আগে টাকা আর পরে লেনদেনের বাকি ঘরগুলো (Balance, TrxID, সময়) ঠিকঠাক থাকে।
const SECRET_VALUE = /\b(otp|pin|password|(?:verification|security|activation|login) code|code)\b\s*(?:is|:|-|=)?\s*\d{4,8}\b|\b\d{4,8}\b\s+is\s+(?:your|the)\b|\b(?:otp|pin|password|code)\b.{0,80}?\bis\s*:?\s*\d{4,8}\b/i;
const SECRET_WORD = /\b(otp|one[- ]time|verification code|security code|activation code)\b|ওটিপি|যাচাই কোড/i;
const REF_START = /\bTk\.? ?\d[^\n]*?[ .]Ref(?: |: ?|-)/;
const REF_TAIL = /^.{1,120}(?=(?:[.,]? (?:Fee:? ?Tk\.? ?[\d,.]+|(?:Your A\/C )?Balance:? ?(?:Tk\.? ?)?[\d,.]+|T(?:rx|xn)I[Dd]:? ?[A-Z0-9]{8,14})){2,4}(?: at| Date:)? ?\d{1,2}[/-])/;
function dropRef(s) {
  const m = s.length <= 700 ? REF_START.exec(s) : null;
  if (!m) return s;
  const from = m.index + m[0].length;
  return s.slice(0, from) + s.slice(from).replace(REF_TAIL, '');
}
const looksSecret = (text) => { const s = dropRef(normalizeText(text)); return SECRET_VALUE.test(s) || SECRET_WORD.test(s); };

/** "1,234.50" → পয়সা (পূর্ণসংখ্যা) */
function toPaisa(v) {
  const m = /^(-?)(\d+)(?:\.(\d{1,2}))?$/.exec(String(v).replace(/,/g, ''));
  if (!m) return null;
  const n = Number(m[2]) * 100 + Number((m[3] || '0').padEnd(2, '0'));
  return m[1] ? -n : n;
}
const fromPaisa = (p) => (p / 100).toFixed(2);

const MONTHS = ['jan', 'feb', 'mar', 'apr', 'may', 'jun', 'jul', 'aug', 'sep', 'oct', 'nov', 'dec'];
/** SMS-এর ভেতরের সময় (দিন/মাস/বছর, বাংলাদেশ সময়) → Date; ভুল হলে null */
function parseTime(text) {
  const m = /^(\d{1,2})[/-](\d{1,2}|[A-Za-z]{3})[/-](\d{4}|\d{2}),? (\d{1,2}):(\d{2})(?::(\d{2}))?(?: ?([AaPp])[Mm])?$/.exec(text);
  if (!m) return null;
  const month = /\d/.test(m[2]) ? Number(m[2]) : MONTHS.indexOf(m[2].toLowerCase()) + 1;
  const year = m[3].length === 2 ? 2000 + Number(m[3]) : Number(m[3]);
  let hour = Number(m[4]);
  if (m[7]) {
    if (hour < 1 || hour > 12) return null;
    hour = (hour % 12) + (m[7].toLowerCase() === 'p' ? 12 : 0);
  }
  const [day, min, sec] = [Number(m[1]), Number(m[5]), Number(m[6] || 0)];
  if (month < 1 || month > 12 || day < 1 || hour > 23 || min > 59 || sec > 59) return null;
  const local = new Date(Date.UTC(year, month - 1, day, hour, min, sec));
  if (local.getUTCDate() !== day) return null; // ৩১ ফেব্রুয়ারি
  return new Date(local.getTime() - 6 * 3600 * 1000);
}

/** 01XXXXXXXXX (Rocket-এ ১২ অঙ্কও); ঢাকা (***) বা অসম্পূর্ণ হলে null */
function normalizePhone(raw) {
  const d = String(raw || '').replace(/^\+?88(?=01)/, '');
  return /^01[3-9]\d{8,9}$/.test(d) ? d : null;
}

/** এজেন্টের Cash Out SMS-এ নাম্বারের মাঝের অঙ্ক ঢাকা: "0170XXXX052" → "0170****052"। ৭ অঙ্কের কম দেখা গেলে null */
function maskedPhone(raw) {
  const d = String(raw || '').replace(/^\+?88(?=01)/, '').replace(/[Xx]/g, '*');
  return /^01[\d*]{6}\d{3}$/.test(d) && d.includes('*') && d.replace(/\*/g, '').length >= 7 ? d : null;
}

// bKash এজেন্টের SMS-এ কমিশন লেখা থাকে না, অথচ ব্যালেন্সে যোগ হয় (আসল SMS-এ হাজারে ৩.৭৫ ও ৪ টাকা)।
// তাই ব্যালেন্স হিসাবের চেয়ে সর্বোচ্চ হাজারে ৫ টাকা বেশি হতে পারে, কম কখনো নয়।
const HIDDEN_COMMISSION = new Set(['bkash.agent_cash_out', 'bkash.agent_cash_in']);
const hiddenCommission = (formatKey, amount, commission) => (HIDDEN_COMMISSION.has(formatKey) && commission === null ? Math.ceil((amount * 5) / 1000) : 0);

/**
 * গ্রাহকের দুই নাম্বার একই কি না। a = SMS-এর নাম্বার; ঢাকা থাকলে দেখা যাওয়া প্রতিটা অঙ্ক একই জায়গায় মিলতে হয়। Rocket-এর ১২তম অঙ্কটা চেক অঙ্ক: একপাশে না থাকলে প্রথম ১১ অঙ্ক মেলে,
 * দুপাশেই থাকলে পুরোটা মিলতে হয়।
 */
function sameNumber(provider, a, b) {
  if (!a || !b) return false;
  if (a === b) return true;
  if (a.includes('*')) return /^01\d{9}$/.test(b) && a.length === b.length && [...a].every((c, i) => c === '*' || c === b[i]);
  return provider === 'rocket' && a.length !== b.length && a.slice(0, 11) === b.slice(0, 11);
}

/**
 * @returns {{ ok: true, formatKey, kind, trxKey, customerNumber, amount, fee, commission, balance, delta, smsTime } | { ok: false }}
 * টাকার ঘর পয়সায়। customerNumber null হলে নাম্বার নেই বা ঢাকা; শুধু এজেন্টের Cash Out-এ ঢাকা নাম্বার "0170****052" রূপে থাকে।
 */
function parseSms(provider, accountType, body) {
  const text = normalizeText(body);
  if (!text || text.length > 700) return { ok: false };
  const hits = TEMPLATES.filter((t) => t.provider === provider && (!accountType || t.types.includes(accountType)))
    .map((t) => ({ t, m: t.re.exec(text) })).filter((x) => x.m);
  if (hits.length !== 1) return { ok: false };
  const { t, m } = hits[0];
  const f = {};
  t.fields.forEach((name, i) => { if (m[i + 1] !== undefined) f[name] = m[i + 1]; });
  const money = Object.fromEntries(['amount', 'fee', 'commission', 'balance'].map((k) => [k, f[k] === undefined ? null : toPaisa(f[k])]));
  const smsTime = f.time ? parseTime(f.time) : null;
  if (!money.amount || money.balance === null || (f.time && !smsTime)) return { ok: false };
  const delta = Object.entries(t.sign).reduce((sum, [k, s]) => sum + s * (money[k] || 0), 0);
  const customerNumber = normalizePhone(f.phone) || (t.key.endsWith('.agent_cash_out') ? maskedPhone(f.phone) : null);
  return { ok: true, formatKey: t.key, kind: t.kind, trxKey: f.trx.toUpperCase(), customerNumber, ...money, delta, smsTime };
}

/** যেসব লেনদেনের SMS-এ ব্যালেন্স লেখা থাকে না: পড়া যায় না, আর পরের SMS-এ ব্যালেন্স মেলে না */
const lacksBalance = (text) => /^Bill successfully paid\. Biller:/.test(normalizeText(text));

/** চেনা ফরম্যাটে না পড়া SMS-এ লেনদেন ফেরত, ব্যর্থ, বাতিল বা অপেক্ষমাণ লেখা আছে কি না */
function outcomeWord(body) {
  const s = normalizeText(body);
  if (/\b(?:revers(?:ed|al)|refunded)\b/i.test(s)) return 'reversed';
  if (/\bcancell?ed\b/i.test(s)) return 'cancelled';
  if (/\b(?:failed|unsuccessful|declined)\b/i.test(s)) return 'failed';
  return /\b(?:pending|processing)\b/i.test(s) ? 'pending' : null;
}
/**
 * অচেনা ফরম্যাটের SMS (কমিশন, বোনাস ইত্যাদি) থেকে শুধু ব্যালেন্সের হিসাবের জন্য টাকা ও ব্যালেন্স। ডিপোজিটে কখনো লাগে না।
 * টাকা এলো না গেল: current (পয়সা) থেকে হুবহু মিললে সেটাই, নইলে লেখার শব্দ দেখে; বোঝা না গেলে null।
 */
const LOOSE_IN = /\b(?:received|commission|cash ?back|bonus|reward|credited|added)\b/i;
const LOOSE_OUT = /\b(?:sent|send money|paid|payment|cash ?out|transferred|debited|purchased?|recharge|withdrawn?)\b/i;
function looseMove(body, current) {
  const s = normalizeText(body);
  const outcome = outcomeWord(s);
  if (s.length > 700 || outcome === 'pending' || trxIdsIn(s).length > 1) return null;
  const balances = [...s.matchAll(new RegExp(`\\bBalance:? ?(?:Tk\\.? ?)?${AMOUNT}(?![\\d,])`, 'gi'))];
  if (balances.length !== 1) return null;
  const rest = s.replace(balances[0][0], ' ');
  const fee = new RegExp(`\\bFee:? ?Tk\\.? ?${AMOUNT}`, 'i').exec(rest);
  const amounts = [...(fee ? rest.replace(fee[0], ' ') : rest).matchAll(new RegExp(`\\bTk\\.? ?${AMOUNT}(?![\\d,])`, 'gi'))];
  if (amounts.length !== 1) return null;
  const [amount, balance, cost] = [toPaisa(amounts[0][1]), toPaisa(balances[0][1]), fee ? toPaisa(fee[1]) : 0];
  if (!amount || balance === null) return null;
  const [plus, minus] = [amount - cost, -amount - cost];
  if (current !== null && current + plus === balance) return { amount, balance, delta: plus };
  if (current !== null && current + minus === balance) return { amount, balance, delta: minus };
  if (outcome) return null; // ফেরত বা বাতিল লেখা থাকলে শব্দ দেখে আন্দাজ নয়, শুধু হুবহু মিললে
  const [isIn, isOut] = [LOOSE_IN.test(s), LOOSE_OUT.test(s)];
  return isIn === isOut ? null : { amount, balance, delta: isIn ? plus : minus };
}

/** বিল দেওয়ার SMS: ব্যালেন্স লেখা নেই, কিন্তু টাকা ও ফি আছে। কত কমল তা জানা যায়, পরের SMS-এর ব্যালেন্স তা নিশ্চিত করে (ledger.js) */
function billMove(body) {
  const s = normalizeText(body);
  if (!lacksBalance(s) || s.length > 700 || /\bBalance\b/i.test(s)) return null;
  const one = (label) => [...s.matchAll(new RegExp(`\\b${label}: ?Tk ?${AMOUNT}(?![\\d,])`, 'g'))].map((m) => toPaisa(m[1]));
  const [amounts, fees, ids] = [one('Amount'), one('Fee'), trxIdsIn(s)];
  if (amounts.length !== 1 || !amounts[0] || fees.length > 1 || ids.length !== 1) return null;
  return { amount: amounts[0], fee: fees[0] || 0, balance: null, delta: -amounts[0] - (fees[0] || 0), trxKey: ids[0] };
}

/** এগুলোর TrxID দিয়ে আর অটো নয় */
const VOID_TEXT = { reversed: 'লেনদেন ফেরত গেছে', failed: 'লেনদেন ব্যর্থ', cancelled: 'লেনদেন বাতিল' };
const trxIdsIn = (body) => [...new Set([...normalizeText(body).matchAll(/\bT(?:rx|xn) ?ID:? ?([A-Z0-9]{8,14})\b/gi)].map((m) => m[1].toUpperCase()))].slice(0, 5);

/** অচেনা SMS-এর গঠন: অঙ্ক ও আইডি ঢাকা, তাই কোনো নাম্বার বা টাকা থাকে না */
const maskText = (body) => normalizeText(body).replace(/\b(?=\w*\d)[A-Za-z0-9]{6,}\b/g, '#').replace(/\d/g, '#');

module.exports = { PROVIDERS, TEMPLATES, BY_KEY, normalizeText, looksSecret, toPaisa, fromPaisa, parseTime, normalizePhone, sameNumber, hiddenCommission, parseSms, lacksBalance, maskText, outcomeWord, looseMove, billMove, VOID_TEXT, trxIdsIn };
