// services/rateLimitStore.js
// express-rate-limit-এর Store। Redis থাকলে Redis; না থাকলে PostgreSQL-এর rate_limits, তাই লগইন, রিসেট, 2FA ও
// টাকার সীমা রিস্টার্টের পরও মনে থাকে। দুটোই না পেলে এই প্রসেসের মেমরি: সীমা চালু থাকে, অনুরোধ ব্যর্থ হয় না।
const cache = require('./cache');

// প্রতি অনুরোধে বা অন্য সার্ভারের কলে চলা সীমা; এগুলো DB-তে লেখা হয় না, Redis না থাকলে মেমরিতে
const HIGH_VOLUME = new Set(['rl:general:', 'rl:api:ip:', 'rl:api:key:', 'rl:public_api:', 'rl:telegram-webhook:',
  'rl:wallet-callback:', 'rl:provider-wallet:', 'rl:live_casino_money:', 'rl:db_gaming_money:', 'rl:match-bet:']);
const CLEANUP_MS = 10 * 60 * 1000;
let lastCleanup = Date.now();

const query = (sql, params) => require('../db').pool.query(sql, params);

function cleanupExpired() {
  if (Date.now() - lastCleanup < CLEANUP_MS) return;
  lastCleanup = Date.now();
  query('DELETE FROM rate_limits WHERE reset_at <= NOW()').catch((e) => console.error('rate_limits cleanup error:', e.message));
}

class RateLimitStore {
  constructor(prefix) {
    this.prefix = prefix || 'rl:';
    this.windowMs = 60 * 1000; // init()-এ আসল মান বসে
    this.durable = !HIGH_VOLUME.has(this.prefix);
    this.memory = new Map(); // key -> { count, resetAt }
  }

  init(options) {
    this.windowMs = options.windowMs;
  }

  _memoryIncr(key) {
    const now = Date.now();
    if (this.memory.size > 10000) {
      for (const [k, v] of this.memory) if (v.resetAt <= now) this.memory.delete(k);
    }
    let rec = this.memory.get(key);
    if (!rec || rec.resetAt <= now) {
      rec = { count: 0, resetAt: now + this.windowMs };
      this.memory.set(key, rec);
    }
    rec.count += 1;
    return { totalHits: rec.count, resetTime: new Date(rec.resetAt) };
  }

  /** এক UPSERT: একসাথে আসা অনুরোধও সবগুলো গোনা হয়। DB না পেলে null। */
  async _dbIncr(key) {
    try {
      const r = await query(
        `INSERT INTO rate_limits AS l (key, hits, reset_at) VALUES ($1, 1, NOW() + make_interval(secs => $2))
         ON CONFLICT (key) DO UPDATE SET
           hits = CASE WHEN l.reset_at <= NOW() THEN 1 ELSE l.hits + 1 END,
           reset_at = CASE WHEN l.reset_at <= NOW() THEN EXCLUDED.reset_at ELSE l.reset_at END
         RETURNING hits, reset_at`, [this.prefix + key, this.windowMs / 1000]);
      cleanupExpired();
      return { totalHits: r.rows[0].hits, resetTime: r.rows[0].reset_at };
    } catch (err) {
      console.error('rate_limits increment error:', err.message);
      return null;
    }
  }

  async increment(key) {
    const result = await cache.incrWithExpiry(this.prefix + key, Math.ceil(this.windowMs / 1000));
    if (result !== null) return { totalHits: result.count, resetTime: new Date(Date.now() + result.ttl * 1000) };
    return (this.durable && await this._dbIncr(key)) || this._memoryIncr(key);
  }

  // skipSuccessfulRequests সীমা সফল অনুরোধের পর ডাকে: ১ কমে, ০-এর নিচে নয়
  async decrement(key) {
    const rec = this.memory.get(key);
    if (rec && rec.count > 0) rec.count -= 1;
    if (await cache.decrFloor(this.prefix + key) !== null || !this.durable) return;
    await query('UPDATE rate_limits SET hits = GREATEST(hits - 1, 0) WHERE key = $1', [this.prefix + key])
      .catch((e) => console.error('rate_limits decrement error:', e.message));
  }

  async resetKey(key) {
    this.memory.delete(key);
    await cache.resetKey(this.prefix + key);
    if (this.durable) await query('DELETE FROM rate_limits WHERE key = $1', [this.prefix + key]).catch(() => {});
  }
}

module.exports = RateLimitStore;
