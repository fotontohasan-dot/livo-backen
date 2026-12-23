// অ্যাপের আসল রুট-তালিকা: app.js লোডের আগে router প্যাচ করে প্রতিটা রুট (মাউন্ট পাথসহ) ধরা হয়, তাই নতুন রুট
// নিজে থেকেই তালিকায় আসে। প্রোব হেডার থাকলে শেষ হ্যান্ডলারের বদলে ২৯৯ যায়: সব আসল মিডলওয়্যার চলে,
// কাজটা হয় না — অর্থাৎ ২৯৯ মানে "অনুমতি পেরিয়েছে"।
// ব্যবহার: অন্য কিছু require করার আগে এই ফাইল।
const Router = require('router');
const Route = Router.Route;

const PROBE_HEADER = 'x-route-probe';
const REACHED = 299;
const entries = new Map(); // router -> [{use|route}]
const list = (r) => { if (!entries.has(r)) entries.set(r, []); return entries.get(r); };
const METHODS = ['get', 'post', 'put', 'delete', 'patch', 'all'];

const proto = Router.prototype;
const origUse = proto.use;
proto.use = function use(...args) {
  const first = [args[0]].flat(Infinity)[0];
  const hasPath = typeof first !== 'function';
  const paths = hasPath ? [args[0]].flat(Infinity) : ['/'];
  list(this).push({ use: true, paths, handlers: (hasPath ? args.slice(1) : args).flat(Infinity) });
  return origUse.apply(this, args);
};
const origRoute = proto.route;
proto.route = function route(path) {
  const r = origRoute.call(this, path);
  const entry = { paths: [path].flat(Infinity), methods: [], source: {} };
  r.inventory = entry;
  list(this).push(entry);
  return r;
};
for (const m of METHODS) {
  const orig = Route.prototype[m];
  Route.prototype[m] = function method(...args) {
    if (!this.inventory) return orig.apply(this, args);
    const handlers = args.flat(Infinity);
    const last = handlers.pop();
    this.inventory.methods.push(m);
    this.inventory.source[m] = [...handlers, last].map(String).join('\n'); // audit তালিকার জন্য
    const probed = function probed(req, res, next) {
      if (req.headers[PROBE_HEADER]) return res.status(REACHED).end();
      return last.call(this, req, res, next);
    };
    return orig.call(this, ...handlers, probed);
  };
}

const { expressApp } = require('./app'); // প্যাচের পরে, তাই এখানে

function walk(router, prefix, out) {
  for (const e of entries.get(router) || []) {
    for (const p of e.paths) {
      const full = prefix + (String(p) === '/' ? '' : String(p));
      if (e.use) {
        for (const h of e.handlers) if (entries.has(h) && h !== router) walk(h, full, out);
      } else {
        for (const m of e.methods) out.push({ method: m.toUpperCase(), path: full || '/', source: e.source[m] });
      }
    }
  }
  return out;
}

const seen = new Set();
const routes = walk(expressApp.router, '', []).map((r) => ({ ...r, key: `${r.method} ${r.path}` }))
  .filter((r) => !seen.has(r.key) && seen.add(r.key));

module.exports = { routes, PROBE_HEADER, REACHED };
