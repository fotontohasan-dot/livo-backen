// tests/parity/routeTable.js
// Express-এর রুট ও পাহারাদারের পুরো ক্রম → server-rs/assets/routes.json (server-rs/src/turned.rs পড়ে)।
// চালানো: node tests/parity/routeTable.js          (লেখে)
//         node tests/parity/routeTable.js --check  (কোডের সাথে মিলছে কি না; CI)
process.env.NODE_ENV = 'development'; process.env.RATE_LIMIT_GENERAL_STORE = 'memory'; process.env.API_DOCS_ACCESS = '';
process.env.SESSION_SECRET ||= 'x'.repeat(64); process.env.DATABASE_URL ||= 'postgres://x:x@127.0.0.1:1/x';
const Module = require('module'); const path = require('path'); const fs = require('fs'); const root = path.join(__dirname, '../..'); const load = Module._load;
const tag = (f, t) => { try { Object.defineProperty(f, '__t', { value: t, configurable: true }); } catch (e) { /* জমানো ফাংশন */ } return f; };
const T = (k) => `{${k}}`; const fake = (user, json) => ({ session: user ? { user: { id: 777, username: 'x' } } : {}, ip: '198.51.100.7', path: '/x', originalUrl: '/x', url: '/x', method: 'POST', body: {}, params: {}, query: {}, headers: json ? { accept: 'application/json' } : { accept: 'text/html' }, xhr: false, t: T, lang: 'bn', app: { get: () => () => ({ bn: new Proxy({}, { get: (_, k) => T(String(k)) }), en: {} }) }, flash: () => {}, get(h) { return this.headers[h.toLowerCase()]; } });
/** সীমা পেরোলে কী উত্তর যায়, আর কোন নামে গোনা হয়: আসল ফাংশনটাই ডেকে দেখা */
const probe = (o) => {
  const key = (user) => { try { const k = o.keyGenerator ? o.keyGenerator(fake(user), {}) : '198.51.100.7'; return typeof k === 'string' ? k.replace('777', '{user}').replace('198.51.100.7', '{ip}') : null; } catch (e) { return null; } };
  const say = (json) => { /* একই ফাংশনে দুই রকম অনুরোধ */
    const got = { status: 429, to: null, body: null, soft: false }; const req = fake(true, json);
    const res = { locals: {}, status(s) { got.status = s; return res; }, json(b) { got.body = b; got.json = true; return res; }, send(b) { got.body = b; return res; }, end() { return res; }, redirect(...a) { got.to = a[a.length - 1]; got.status = 302; }, set: () => res, setHeader: () => res, type: () => res, render: (v) => { got.view = v; } };
    try { if (o.handler) o.handler(req, res, () => { got.soft = true; }, o); else { const m = typeof o.message === 'function' ? o.message(req, res) : o.message === undefined ? 'Too many requests, please try again later.' : o.message; got.body = m; got.json = m && typeof m === 'object'; } } catch (e) { got.odd = true; }
    return got;
  };
  const max = o.max ?? o.limit; return { win: o.windowMs / 1000, max: typeof max === 'function' ? null : max, store: (o.store && o.store.prefix) || null, user: key(true), guest: key(false), html: say(false), json: say(true), name: /logRateLimitExceeded/.test(String(o.handler)) ? String((o.store && o.store.prefix) || '').replace(/^rl:|:$/g, '') || null : null, good: !!o.skipSuccessfulRequests };
};
Module._load = function (name, parent) {
  const m = load.apply(this, arguments); if (!m || m.__w) return m; const mark = () => Object.defineProperty(m, '__w', { value: 1 });
  if (name === 'express-rate-limit') { const o = m.rateLimit; const w = Object.assign((opt) => tag(o(opt), { limit: probe(opt) }), o); return new Proxy(m, { get: (t, k) => (k === 'rateLimit' || k === 'default' ? w : t[k]) }); }
  const from = path.isAbsolute(name) ? name : parent ? path.join(path.dirname(parent.filename || root), name) : name; const is = (f) => from === path.join(root, f);
  if (is('utils/i18n')) { m.tr = (_, k) => T(k); mark(); }
  if (is('middleware/featureGate')) { const o = m.requireFeature; m.requireFeature = (k) => tag(o(k), { feature: k }); mark(); }
  if (is('services/rbac')) { for (const k of ['requirePermission', 'requireSuperAdmin']) { const o = m[k]; m[k] = (p) => tag(o(p), { permission: p || 'super_admin' }); } mark(); }
  if (is('middleware/auth')) { for (const k of ['isAuth', 'isAdmin', 'isAdminForbidden', 'isAdminOrNotFound', 'requireVerifiedEmail']) tag(m[k], { auth: k }); mark(); }
  if (is('middleware/requireAdmin2FA')) { const o = m.requireAdmin2FA; m.requireAdmin2FA = (a) => o(a).map((f, i) => { if (i !== 2) return i ? f : tag(f, { pass: 1 }); let to; try { to = typeof a.redirectTo === 'function' ? a.redirectTo({ params: { id: '777', userId: '777' }, body: {}, query: {} }) : a.redirectTo; } catch (e) { to = null; } return tag(f, { twofa: a.action, to: String(to).replace('777', '{id}') }); }); mark(); }
  if (is('middleware/validate')) { for (const k of ['requireIntParam', 'requireAmount']) { const o = m[k]; m[k] = (...a) => tag(o(...a), k === 'requireIntParam' ? { int: a[0], to: a[1] || 'back' } : { amount: a[0], max: (a[1] || {}).max || 10000000, to: a[2] || 'back' }); } mark(); }
  if (is('middleware/requireRecentAdmin2FA')) { tag(m.requireRecentAdmin2FA, { recent: 1 }); mark(); }
  return m;
};
{ const R = require('router'); const use = R.prototype.use; R.prototype.use = function (p) { const n = this.stack.length; const r = use.apply(this, arguments); for (const l of this.stack.slice(n)) l.__p = typeof p === 'function' || (Array.isArray(p) && typeof p[0] === 'function') ? null : p; return r; }; }

process.chdir(root); const log = console.log; console.log = console.warn = () => {}; const app = require(path.join(root, 'app.js'));
// উত্তর দেয় না, শুধু তথ্য বসায় বা বডি পড়ে
const QUIET = [/^dateRangeNormalize$/, /^adminNavLocals$/, /^(json|raw|text|urlencoded)Parser$/, /^responseHelpers$/, /^attach$/, /^apiUsageLogger$/, /runAs\(scope/, /^\(req, res, next\) => \{ res\.set\(\{? ?'(Referrer|Cache)[^]*next\(\); ?\}$/, /^\(req, res, next\) => \{ res\.setHeader\('Cache[^]*next\(\); ?\}$/, /^\(req, res, next\) => \{ const uid = req\.method === 'POST'/];
const seen = new Map(); const guard = (f) => { if (f.__t) return f.__t; const src = String(f).replace(/\s+/g, ' '); const n = f.name && f.name !== '<anonymous>' ? f.name : null; if (/^\(req, res, next\) => \{ res\.set(Header)?\(/.test(src) && !/=> \{.*(if|return)\b/.test(src)) { const set = {}; const put = (k, v) => { if (typeof k === 'object') Object.assign(set, k); else set[k] = v; }; f({}, { set: put, setHeader: put }, () => {}); return { set }; }
  if (QUIET.some((q) => q.test(n || '') || q.test(src))) return null; if (/^\(req, res\) => res\.status\(404\)\.set\('Cache-Control', 'no-store'\)\.end\(\)$/.test(src)) return { missing: 1 }; const id = n || `fn:${require('crypto').createHash('sha1').update(src).digest('hex').slice(0, 8)}`; seen.set(id, src.slice(0, 160)); return { odd: id }; };
const out = []; const norm = (p) => (p.length > 1 ? p.replace(/\/$/, '') : p);
const walk = (stack, base) => {
  for (const l of stack) {
    if (l.route) for (const m of Object.keys(l.route.methods)) out.push({ m, base, p: [].concat(l.route.path).map((x) => norm(base + x)), g: l.route.stack.filter((s) => !s.method || s.method === m).slice(0, -1).map((s) => guard(s.handle)).filter((g) => g && !g.pass) });
    else if (l.handle && l.handle.stack) for (const b of [].concat(l.__p || '/')) walk(l.handle.stack, norm(b === '/' ? base : base + b));
    else { const g = l.handle.length === 4 ? null : guard(l.handle); if (g) out.push({ m: 'use', p: [].concat(l.__p || '/').map((b) => norm(b === '/' ? base || '/' : base + b)), g: [g] }); }
  }
};
const all = (app._router || app.router).stack; walk(all, ''); const at = out.findIndex((e) => e.m === 'use' && e.g[0].odd === 'maintenanceMiddleware');
const early = [...new Set(out.slice(0, at).filter((e) => e.m !== 'use').flatMap((e) => e.p))]; const first = out.slice(0, at).filter((e) => e.m === 'use' && e.g[0].limit && e.g[0].limit.max !== null && e.p[0] !== '/');
const table = `{"early":${JSON.stringify(early)},\n"first":[\n${first.map((e) => JSON.stringify(e)).join(',\n')}],\n"then":[\n${out.slice(at + 1, -1).map((e) => JSON.stringify(e)).join(',\n')}]}\n`; const file = path.join(root, 'server-rs/assets/routes.json');
if (process.argv.includes('--check')) { const same = fs.readFileSync(file, 'utf8') === table; log(same ? 'রুটের তালিকা কোডের সাথে মিলছে' : '✗ রুট বদলেছে: node tests/parity/routeTable.js চালান'); process.exit(same ? 0 : 1); }
fs.writeFileSync(file, table); log(`${out.length - at - 1}টা ধাপ, ${table.length} অক্ষর`); if (process.argv.includes('--odd')) for (const [k, v] of seen) log(k, '|', v); process.exit(0);
