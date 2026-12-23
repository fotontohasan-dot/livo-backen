// প্রতিটা JSON রুট ও Socket event কোন কোন ঘর পাঠাতে পারে তার তালিকা config/responseSchemas.json-এ।
// তালিকার বাইরের ঘর পাঠানোর আগে বাদ যায় ও নিরাপদ সতর্কবার্তা ওঠে (শুধু ঘরের নাম, মান নয়); পাতা ভাঙে না।
// টেস্টে এমন ঘর পেলে টেস্ট ব্যর্থ হয় (tests/afterEnv.js)।
//
// ঘরের পথ: 'user.id', 'items[].name'; '.*' = যেকোনো নামের ঘর (যেমন id-ভিত্তিক map); '**' = এর নিচে সব
// (শুধু অ্যাডমিনের ডায়াগনস্টিকে প্রোভাইডারের কাঁচা উত্তর)।
const SCHEMAS = require('../config/responseSchemas.json');

function compile(paths) {
  const root = {};
  for (const p of paths) {
    let node = root;
    for (const part of p.replace(/\[\]/g, '.[]').split('.').filter(Boolean)) {
      if (!Object.hasOwn(node, part)) node[part] = {};
      node = node[part];
    }
  }
  return root;
}
const COMMON = SCHEMAS.common;
const compiled = new Map();
function treeOf(kind, key) {
  const id = `${kind} ${key}`;
  if (!compiled.has(id)) {
    const own = Object.hasOwn(SCHEMAS[kind], key) ? SCHEMAS[kind][key] : null;
    compiled.set(id, { known: !!own, tree: compile([...(kind === 'routes' ? COMMON : []), ...(own || [])]) });
  }
  return compiled.get(id);
}

const isLeaf = (v) => v === null || typeof v !== 'object' || typeof v.toJSON === 'function' || Buffer.isBuffer(v);

/** তালিকার বাইরের ঘর বাদ দেওয়া কপি; কিছু বাদ না গেলে আসলটাই ফেরত */
function prune(value, tree, at, extra) {
  if (isLeaf(value) || Object.hasOwn(tree, '**')) return value;
  if (Array.isArray(value)) {
    if (!Object.hasOwn(tree, '[]')) { if (value.length) { extra.add(`${at}[]`); return []; } return value; }
    let out = value;
    value.forEach((v, i) => {
      const kept = prune(v, tree['[]'], `${at}[]`, extra);
      if (kept !== v) { if (out === value) out = value.slice(); out[i] = kept; }
    });
    return out;
  }
  let out = value;
  for (const k of Object.keys(value)) {
    const v = value[k];
    if (v === undefined || typeof v === 'function') continue;
    const next = Object.hasOwn(tree, k) ? tree[k] : (Object.hasOwn(tree, '*') ? tree['*'] : null);
    const kept = next ? prune(v, next, at ? `${at}.${k}` : k, extra) : undefined;
    if (!next) extra.add(at ? `${at}.${k}` : k);
    if (kept !== v) {
      if (out === value) out = { ...value };
      if (next) out[k] = kept; else delete out[k];
    }
  }
  return out;
}

const alerted = new Set();
function report(kind, key, extra) {
  if (Array.isArray(globalThis.__responseGuardViolations)) globalThis.__responseGuardViolations.push(...[...extra].map((f) => `${key}: ${f}`));
  for (const f of extra) {
    const id = `${key}: ${f}`;
    if (alerted.has(id) || alerted.size > 500) continue;
    alerted.add(id);
    console.error(`[response-guard] তালিকার বাইরের ঘর বাদ গেছে: ${id}`);
  }
}

function filter(kind, key, payload) {
  const { tree, known } = treeOf(kind, key);
  const extra = new Set();
  const out = prune(payload, tree, '', extra);
  if (!known && extra.size) extra.add('(রুটটা তালিকায় নেই)');
  if (extra.size) report(kind, key, extra);
  return out;
}

const routeKey = (req) => {
  if (!req.route) return 'middleware';
  const p = req.route.path;
  return `${req.method === 'HEAD' ? 'GET' : req.method} ${`${req.baseUrl || ''}${p === '/' ? '' : p}` || '/'}`;
};

/** Express middleware: res.json-এর সব উত্তর তালিকার ভেতর দিয়ে যায় */
function responseGuard(req, res, next) {
  const json = res.json;
  res.json = function guardedJson(body) { return json.call(this, filter('routes', routeKey(req), body)); };
  next();
}

/** Socket: .to()/.in() ধরে রেখে emit-এর পে-লোড তালিকার ভেতর দিয়ে পাঠায় */
function guardBus(bus) {
  if (!bus) return bus;
  return {
    to: (room) => guardBus(bus.to(room)),
    in: (room) => guardBus(bus.in(room)),
    emit: (event, payload) => bus.emit(event, filter('events', event, payload)),
    disconnectSockets: (close) => bus.disconnectSockets(close)
  };
}

module.exports = { responseGuard, guardBus, filter, routeKey, SCHEMAS };
