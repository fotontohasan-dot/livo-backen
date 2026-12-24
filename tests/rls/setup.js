// RLS চালু রেখে টেস্ট: প্রতিটা ফাইলের শুরুতে অ্যাপকে সীমিত ইউজার দেয়, আর HTTP অনুরোধ চেনার ব্যবস্থা বসায়।
const http = require('http');
const { AsyncLocalStorage } = require('async_hooks');
const { ownerUrl, limitedUrl, ALL_TABLES } = require('./env');

process.env.RLS_TEST_OWNER_URL = ownerUrl();
process.env.DATABASE_URL = limitedUrl();
process.env.MIGRATION_DATABASE_URL = ownerUrl();
process.env.RLS_TABLES = ALL_TABLES;

// http মডিউল সব টেস্ট ফাইলে একই, তাই একবারই মোড়ানো হয়
const KEY = Symbol.for('livo.rls.http');
const proto = http.Server.prototype;
if (!proto[KEY]) {
  const als = new AsyncLocalStorage();
  const emit = proto.emit;
  proto[KEY] = als;
  proto.emit = function (event, ...args) {
    return event === 'request' || event === 'upgrade' ? als.run(true, () => emit.call(this, event, ...args)) : emit.call(this, event, ...args);
  };
}
