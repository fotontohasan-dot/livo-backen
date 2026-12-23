// middleware/queryNormalize.js
// URL-এর query সবসময় সাধারণ স্ট্রিং: একই নাম দুবার এলে প্রথমটা; পেজের সংখ্যা অবৈধ হলে বাদ (রুটের ডিফল্ট চলে)।
const PAGING = new Set(['page', 'limit', 'offset', 'size']);

function queryNormalize(req, res, next) {
  const q = req.query;
  const keys = q ? Object.keys(q) : [];
  if (!keys.some((k) => typeof q[k] !== 'string' || PAGING.has(k) || q[k].includes('\0'))) return next();
  const fixed = {};
  for (const k of keys) {
    const v = Array.isArray(q[k]) ? q[k][0] : q[k];
    if (typeof v !== 'string' || (PAGING.has(k) && !/^\s*\d{1,6}\s*$/.test(v))) continue;
    fixed[k] = v.replaceAll('\0', ''); // PostgreSQL এই অক্ষর নেয় না
  }
  // Express 5-এ req.query getter, তাই নিজস্ব মান বসানো হয়
  Object.defineProperty(req, 'query', { value: fixed, writable: true, configurable: true, enumerable: true });
  next();
}

/** ফর্ম/JSON বডির লেখা থেকেও শূন্য-অক্ষর বাদ (কাঁচা বডি, যার উপর স্বাক্ষর হিসাব হয়, বদলায় না)। */
function stripNull(v, depth = 0) {
  if (typeof v === 'string') return v.includes('\0') ? v.replaceAll('\0', '') : v;
  if (v && typeof v === 'object' && depth < 40) for (const k of Object.keys(v)) v[k] = stripNull(v[k], depth + 1);
  return v;
}
function bodyNormalize(req, res, next) {
  if (req.body) req.body = stripNull(req.body);
  next();
}

module.exports = { queryNormalize, bodyNormalize };
