// db.js-এর জায়গায় বসে (শুধু jest.rls.config.js)। একই pool, দুই পথ:
//   • অ্যাপের কাজ (HTTP অনুরোধ, বা dbContext-এর কোনো scope/ইউজারের ভেতরে): আসল pool, সীমিত ইউজার, আসল policy ও context।
//   • টেস্ট ফাইলের নিজের SQL (তথ্য বসানো, ফল মেলানো): মালিক-সংযোগ।
// অনুরোধের ভেতরে context হারালেও সীমিত ইউজারেই যায়; সেই ভুল ধরাই উদ্দেশ্য।
const http = require('http');
const { Pool } = require('pg');
const real = require('../../db.js');
const dbContext = require('../../services/dbContext');
const { ownerUrl } = require('./env');

const { pool } = real;
const inHttp = http.Server.prototype[Symbol.for('livo.rls.http')];
const fromApp = () => !!(inHttp.getStore() || dbContext.store.getStore());
const owner = new Pool({ connectionString: ownerUrl(), ssl: false, max: pool.options.max, idleTimeoutMillis: pool.options.idleTimeoutMillis });
owner.on('error', () => {});

// policy-তে আটকানো লেখা কোডে catch হয়ে চুপচাপ হারাতে পারে; তাই এখানেই ধরে টেস্ট ব্যর্থ করা হয় (afterEnv.js)
const denied = (globalThis.__rlsDenied ??= []);
const textOf = (q) => String((q && q.text) || q).replace(/\s+/g, ' ').trim().slice(0, 160);
pool.on('connect', (client) => {
  const query = client.query;
  client.query = function (q, ...rest) {
    const out = query.call(this, q, ...rest);
    if (out && typeof out.then === 'function') out.then(null, (e) => { if (e && e.code === '42501') denied.push(`${e.message}: ${textOf(q)}`); });
    return out;
  };
});

for (const name of ['query', 'connect']) {
  const app = pool[name].bind(pool);
  pool[name] = (...args) => (fromApp() ? app(...args) : owner[name](...args));
}
const end = pool.end.bind(pool);
pool.end = async (...args) => { await owner.end().catch(() => {}); return end(...args); };

module.exports = real;
