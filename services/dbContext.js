// services/dbContext.js
// এই মুহূর্তের কাজটা কার হয়ে চলছে: একজন ইউজার, নাকি অ্যাপের কোনো নির্দিষ্ট কাজ (scope)।
// ডাটাবেসের সারি-ভিত্তিক সুরক্ষা (services/rowSecurity.js) এটা দেখে ঠিক করে কোন সারি দেখা যাবে।
// কিছু বলা না থাকলে কোনো সারি আসে না।
const { AsyncLocalStorage } = require('node:async_hooks');
const path = require('node:path');

const store = new AsyncLocalStorage();
const SCOPES = [
  'staff',    // অ্যাডমিন প্যানেল (অনুমতি যাচাইয়ের পরে) ও টেলিগ্রামের Approve/Reject
  'callback', // গেটওয়ে ও প্রোভাইডারের callback (স্বাক্ষর যাচাই রুটেই হয়)
  'job',      // ব্যাকগ্রাউন্ড কাজ, settlement, রেফারেল ও প্রতারণা যাচাই, যেখানে একাধিক ইউজারের সারি লাগে
  'backup',   // ব্যাকআপ ও ফেরানো
  'public'    // সবার জন্য দেখানো মোট হিসাব (সাম্প্রতিক জয়, জ্যাকপট): শুধু পড়া
];
// নিজে চালানো স্ক্রিপ্ট (scripts/) ব্যাকগ্রাউন্ড কাজের মতো
const SCRIPT = require.main && path.dirname(require.main.filename) === path.join(__dirname, '..', 'scripts') ? { scope: 'job' } : null;

/** fn-এর ভেতরের সব ডাটাবেস কাজ এই scope-এ */
function runAs(scope, fn) {
  if (!SCOPES.includes(scope)) throw new Error(`অচেনা scope: ${scope}`);
  return store.run({ scope }, fn);
}
/** session পরে বদলালেও (লগইন, লগআউট) সেই মুহূর্তের ইউজারই ধরা হয় */
const runForSession = (getSession, fn) => store.run({ getSession }, fn);
const runForUser = (userId, fn) => store.run({ userId }, fn);
/** মডিউলের যে ফাংশনগুলো একাধিক ইউজারের সারি মেলায় সেগুলো এই scope-এ চলে */
const scoped = (scope, api) => Object.fromEntries(Object.entries(api).map(([k, v]) => [k, typeof v === 'function' ? (...args) => runAs(scope, () => v(...args)) : v]));
const as = (scope) => (req, res, next) => runAs(scope, () => next());
const requestContext = (req, res, next) => runForSession(() => req.session, () => next());

const id = (v) => (Number.isSafeInteger(Number(v)) && Number(v) > 0 ? String(Number(v)) : '');
/** @returns {{ userId: string, agentId: string, scope: string }} */
function current() {
  const c = store.getStore() || SCRIPT || {};
  const s = (c.getSession && c.getSession()) || {};
  return { userId: id(c.userId || (s.user && s.user.id)), agentId: id(s.agent && s.agent.id), scope: c.scope || '' };
}

module.exports = { store, SCOPES, runAs, runForSession, runForUser, scoped, as, requestContext, current };
