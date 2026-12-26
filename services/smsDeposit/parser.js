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

// ফরম্যাট ও পড়ার নিয়ম: native/src/sms.rs, native/data/sms_templates.json
//   types: নাম্বারের ধরন; kind: টাকা এলো (in) না গেল (out); sign: ব্যালেন্সের বদল = amount, fee ও commission-এর যোগ-বিয়োগ
//   {ঘর}; [] = থাকতেও পারে, না-ও পারে
const { call } = require('../../utils/rustCore');
const money = require('../../utils/money');

const { PROVIDERS, TOKENS, TEMPLATES, HIDDEN_COMMISSION } = call('sms_constants');
const AMOUNT = TOKENS.amount;
for (const t of TEMPLATES) {
  t.hash = crypto.createHash('sha256').update(JSON.stringify([t.text, t.sign, t.kind, t.types, TOKENS])).digest('hex').slice(0, 16);
}
const BY_KEY = new Map(TEMPLATES.map((t) => [t.key, t]));

/** বাংলা অঙ্ক ইংরেজিতে, সব ধরনের ফাঁকা ও লাইন ভাঙা এক ফাঁকায় */
const normalizeText = (s) => call('sms_normalize', String(s == null ? '' : s));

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
const toPaisa = (v) => call('sms_to_paisa', String(v));
const fromPaisa = (p) => (p / 100).toFixed(2);

/** SMS-এর ভেতরের সময় (দিন/মাস/বছর, বাংলাদেশ সময়) → Date; ভুল হলে null */
const toDate = (ms) => (ms === null ? null : new Date(ms));
const parseTime = (text) => toDate(call('sms_parse_time', String(text)));

/** 01XXXXXXXXX (Rocket-এ ১২ অঙ্কও); ঢাকা (***) বা অসম্পূর্ণ হলে null */
const normalizePhone = (raw) => call('sms_normalize_phone', String(raw || ''));

// bKash এজেন্টের SMS-এ কমিশন লেখা থাকে না, অথচ ব্যালেন্সে যোগ হয় (আসল SMS-এ হাজারে ৩.৭৫ ও ৪ টাকা)।
// তাই ব্যালেন্স হিসাবের চেয়ে সর্বোচ্চ হাজারে ৫ টাকা বেশি হতে পারে, কম কখনো নয়।
const hiddenCommission = (formatKey, amount, commission) => (HIDDEN_COMMISSION.includes(formatKey) && commission === null ? money.hiddenCommission(amount) : 0);

/**
 * গ্রাহকের দুই নাম্বার একই কি না। a = SMS-এর নাম্বার; ঢাকা থাকলে দেখা যাওয়া প্রতিটা অঙ্ক একই জায়গায় মিলতে হয়। Rocket-এর ১২তম অঙ্কটা চেক অঙ্ক: একপাশে না থাকলে প্রথম ১১ অঙ্ক মেলে,
 * দুপাশেই থাকলে পুরোটা মিলতে হয়।
 */
const sameNumber = (provider, a, b) => call('sms_same_number', { provider, a: a || null, b: b || null });

/**
 * @returns {{ ok: true, formatKey, kind, trxKey, customerNumber, amount, fee, commission, balance, delta, smsTime } | { ok: false }}
 * টাকার ঘর পয়সায়। customerNumber null হলে নাম্বার নেই বা ঢাকা; শুধু এজেন্টের Cash Out-এ ঢাকা নাম্বার "0170****052" রূপে থাকে।
 */
function parseSms(provider, accountType, body) {
  const r = call('sms_parse', { provider, accountType: accountType || null, body: String(body == null ? '' : body) });
  return r.ok ? { ...r, smsTime: toDate(r.smsTime) } : r;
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
