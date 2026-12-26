// services/oddsResolver.js
// বাজির অডস সবসময় সার্ভার থেকেই আসতে হবে।
//
// আগে routes/matches.js ক্লায়েন্টের পাঠানো `odd` সরাসরি bets.odd-এ লিখত, আর
// সেটেলমেন্টে পেআউট হিসাব হয় `stake * bets.odd` দিয়ে (routes/admin.js) — অর্থাৎ
// রিকোয়েস্টে বড় odd পাঠিয়ে দিলে জেতা বাজিতে যত খুশি টাকা তোলা যেত।
// services/accumulator.js-এও market.odds না থাকলে ক্লায়েন্টের odd fallback হিসেবে
// ব্যবহৃত হতো, একই সমস্যা।
//
// resolveOdd() শুধু সার্ভারে জমা market.odds ব্যবহার করে। কোনো ডিফল্ট অডস নেই: অডস না বসালে সেই মার্কেটে বাজি হয় না
// (ডিফল্টে সব ম্যাচে একই দাম চলত, আসল দাম যা-ই হোক)। ক্লায়েন্টের পাঠানো মান কখনো অডস হিসেবে গণ্য হয় না।

// পেআউট বিস্ফোরণ ঠেকাতে সর্বোচ্চ সীমা — কোনো বৈধ মার্কেটে এর বেশি অডস থাকা উচিত না।
const money = require('../utils/money');
const MAX_ODD = money.RULES.maxOdd;

function toValidOdd(raw) {
  const odd = money.validOdd(typeof raw === 'number' ? raw : parseFloat(raw));
  return Number.isNaN(odd) ? null : odd;
}

// markets.odds কলামটা JSONB, কিন্তু এতে দুই রকম আকার জমা হয়:
//
//   ১. অবজেক্ট — runner কী → অডস, যেমন {"0": 1.85, "1": 2.10}
//      (views/match-detail.ejs এই আকারই ধরে নেয়)
//   ২. একক সংখ্যা — অ্যাডমিন প্যানেলের ফর্ম (views/admin/markets.ejs) `odds`
//      ফিল্ডে একটাই সংখ্যা পাঠায় (`<input type="number" name="odds">`), আর
//      routes/admin.js সেটা সরাসরি JSONB-তে লেখে। Postgres সেটা বৈধ JSON
//      number হিসেবেই রাখে, অর্থাৎ market.odds === 1.85। এখানে পুরো মার্কেট
//      সারিটাই এক রানার (name = "Team A Win"), তাই ওই সংখ্যাটাই এই বাজির অডস।
//
// শুধু অবজেক্ট আকার ধরে নিলে অ্যাডমিনের তৈরি প্রতিটি মার্কেটে বাজি ধরা বন্ধ
// হয়ে যায় — দুটো আকারই সামলানো লাগে।
function readStoredOdd(market, key) {
  const odds = market.odds;
  if (odds === null || odds === undefined) return undefined;

  if (typeof odds === 'number' || typeof odds === 'string') {
    return odds;
  }
  if (typeof odds === 'object' && !Array.isArray(odds)) {
    return odds[key];
  }
  return undefined;
}

// market: markets টেবিলের রো (type, odds JSONB সহ)
// runner: ক্লায়েন্টের বেছে নেওয়া রানার কী — শুধু কোন অডস তুলতে হবে তা ঠিক করে,
//         মানটা নিজে কখনো অডস হয়ে যায় না।
// return: সংখ্যা, নাহলে null (তখন কলার বাজি বাতিল করবে)
function resolveOdd(market, runner) {
  if (!market) return null;

  const key = runner === null || runner === undefined ? null : String(runner);
  if (!key) return null;

  // রানার জমা অডসে না থাকলে null → কলার বাজি বাতিল করে (অচেনা রানারের বাজি কোনো ফলের সাথে মিলত না)
  return toValidOdd(readStoredOdd(market, key));
}

// Lay price comes ONLY from the feed's depth (markets.depth[runner].lay). There is
// no default: if the exchange shows no lay price the runner cannot be laid.
function resolveLayOdd(market, runner) {
  if (!market || runner === null || runner === undefined) return null;
  const depth = market.depth;
  if (!depth || typeof depth !== 'object') return null;
  const entry = depth[String(runner)];
  if (!entry) return null;
  return toValidOdd(entry.lay);
}

// true when the runner is individually suspended (market-level status is checked separately)
function isRunnerSuspended(market, runner) {
  const rs = market && market.runner_status;
  if (rs && typeof rs === 'object' && String(rs[String(runner)]).toLowerCase() === 'suspended') return true;
  // depth[runner].suspended === true is honoured too (older feed shape); more restrictive, never less.
  const d = market && market.depth;
  return !!(d && typeof d === 'object' && d[String(runner)] && d[String(runner)].suspended === true);
}

// মার্কেটের রানার-তালিকা। একক-সংখ্যার মার্কেট (পুরো সারিটাই এক রানার) → []
function runnerKeys(market) {
  const odds = market && market.odds;
  const keys = odds && typeof odds === 'object' && !Array.isArray(odds) ? Object.keys(odds) : [];
  if (!keys.length && market && market.type === 'bookmaker') return ['0', '1'];
  return keys;
}

/** খোলার আগে: প্রতিটা রানারের বৈধ অডস আছে কি না */
function hasUsableOdds(market) {
  if (!market) return false;
  if (typeof market.odds === 'number' || typeof market.odds === 'string') return toValidOdd(market.odds) !== null;
  const keys = runnerKeys(market);
  return keys.length > 0 && keys.every((k) => resolveOdd(market, k) !== null);
}

module.exports = { resolveOdd, resolveLayOdd, isRunnerSuspended, runnerKeys, hasUsableOdds, MAX_ODD };
