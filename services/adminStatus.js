// services/adminStatus.js
// ---------------------------------------------------------------------------
// অ্যাডমিন শেলের তিনটে লাইভ জিনিসের ডেটা — সব শুধু পড়া (SELECT), কোনো লেখা নয়:
//
//   pendingCounts()      সাইডবার/বটম-বারের লাইভ ব্যাজ: পেমেন্ট, KYC, টিকেট, চ্যাট
//   notificationFeed()   টপবারের ঘণ্টা: শেষ ২০টা ঘটনা (ডিপোজিট, উত্তোলন, প্রোভাইডারের সমস্যা)
//   systemStatus()       টপবারের বিন্দু: সার্ভার, ডাটাবেস, Redis, কিউ, ব্যাকআপ, প্রোভাইডার
//
// systemStatus() আর ড্যাশবোর্ডের "সিস্টেম স্ট্রিপ" একই হিসাব ব্যবহার করে, তাই
// দুই জায়গায় কখনো আলাদা রং দেখায় না। ৩০ সেকেন্ড ক্যাশ — প্রতিটা পেজ-লোডে
// সব চেক আবার চালানো হয় না।
// ---------------------------------------------------------------------------

const os = require('os');
const { pool } = require('../db');

const STATUS_TTL_MS = 30 * 1000;
let statusCache = null;

function levelOf(raw) {
  const s = String(raw || '').toLowerCase();
  if (['healthy', 'ok', 'success', 'connected'].includes(s)) return 'ok';
  if (['warning', 'degraded', 'warn'].includes(s)) return 'warn';
  if (['critical', 'down', 'error', 'failed'].includes(s)) return 'down';
  return 'unknown';
}

function worst(levels) {
  if (levels.includes('down')) return 'down';
  if (levels.includes('warn')) return 'warn';
  if (levels.length && levels.every((l) => l === 'unknown')) return 'unknown';
  return 'ok';
}

async function count(sql, params) {
  try {
    const r = await pool.query(sql, params || []);
    return r.rows[0] ? Number(r.rows[0].c) || 0 : 0;
  } catch (e) {
    return 0;
  }
}

/** লাইভ ব্যাজের সংখ্যা। support = এমন ইউজার যাদের না-পড়া মেসেজ আছে (খোলা কথোপকথন)। */
async function pendingCounts(can = { payments: true, kyc: true, support: true }) {
  const zero = Promise.resolve(0);
  const [deposits, withdrawals, chats, kyc, support] = await Promise.all([
    can.payments ? count(`SELECT COUNT(*)::int AS c FROM payment_requests WHERE type='deposit' AND status='pending'`) : zero,
    can.payments ? count(`SELECT COUNT(*)::int AS c FROM payment_requests WHERE type='withdraw' AND status='pending'`) : zero,
    can.support ? count(`SELECT COUNT(*)::int AS c FROM chat_messages WHERE is_admin=false AND is_read=false`) : zero,
    can.kyc ? count(`SELECT COUNT(*)::int AS c FROM kyc_requests WHERE status='pending'`) : zero,
    can.support ? count(`SELECT COUNT(DISTINCT sender_id)::int AS c FROM chat_messages WHERE is_admin=false AND is_read=false`) : zero
  ]);
  return { deposits, withdrawals, payments: deposits + withdrawals, chats, kyc, support };
}

/** প্রোভাইডারের সমস্যা — স্থগিত ইন্টিগ্রেশন আর ব্যর্থ sync। */
async function providerIssues(limit) {
  const out = [];
  try {
    const s = await pool.query(
      `SELECT name, reason, detail, suspended_at FROM integration_suspend
        WHERE suspended = true ORDER BY suspended_at DESC NULLS LAST LIMIT $1`, [limit]);
    s.rows.forEach((r) => out.push({ kind: 'provider', name: r.name, detail: r.detail || r.reason || '', at: r.suspended_at }));
  } catch (e) { /* টেবিল না থাকলে বাদ */ }
  try {
    const f = await pool.query(
      `SELECT provider, error_message, COALESCE(finished_at, started_at) AS at FROM provider_sync_log
        WHERE status = 'failed' AND started_at > NOW() - INTERVAL '7 days'
        ORDER BY started_at DESC LIMIT $1`, [limit]);
    f.rows.forEach((r) => out.push({ kind: 'provider-sync', name: r.provider, detail: r.error_message || '', at: r.at }));
  } catch (e) { /* টেবিল না থাকলে বাদ */ }
  return out;
}

/**
 * শেষ ২০টা ঘটনা। perms: { payments: bool, providers: bool } — যে অংশ দেখার
 * অনুমতি নেই সেটা আনাই হয় না।
 */
async function notificationFeed(perms, limit) {
  const n = Math.min(Math.max(parseInt(limit, 10) || 20, 1), 50);
  const events = [];
  if (perms.payments) {
    try {
      const r = await pool.query(
        `SELECT pr.id, pr.type, pr.amount, pr.status, pr.created_at, u.username
           FROM payment_requests pr LEFT JOIN users u ON u.id = pr.user_id
          ORDER BY pr.created_at DESC LIMIT $1`, [n]);
      r.rows.forEach((p) => events.push({
        kind: p.type === 'withdraw' ? 'withdraw' : 'deposit',
        id: p.id, amount: Number(p.amount) || 0, status: p.status, user: p.username || '', at: p.created_at,
        href: '/payment/admin/payments?tab=' + (p.type === 'withdraw' ? 'withdraw' : 'deposit')
      }));
    } catch (e) { /* বাদ */ }
  }
  if (perms.providers) {
    (await providerIssues(n)).forEach((p) => events.push(Object.assign(p, { href: '/admin/games/providers' })));
  }
  events.sort((a, b) => new Date(b.at || 0) - new Date(a.at || 0));
  return events.slice(0, n);
}

async function backupComponent() {
  try {
    const b = await pool.query(`
      SELECT MAX(created_at) FILTER (WHERE status = 'completed') AS last_success,
             MAX(created_at) FILTER (WHERE status = 'failed')    AS last_failed
        FROM backup_history`);
    const lastSuccess = b.rows[0] && b.rows[0].last_success ? new Date(b.rows[0].last_success) : null;
    const lastFailed = b.rows[0] && b.rows[0].last_failed ? new Date(b.rows[0].last_failed) : null;
    const ageHours = lastSuccess ? (Date.now() - lastSuccess.getTime()) / 36e5 : null;
    let level = 'ok';
    if (!lastSuccess || ageHours > 48) level = 'down';
    else if (lastFailed && lastFailed > lastSuccess) level = 'warn';
    return { key: 'backup', level, at: lastSuccess };
  } catch (e) {
    return { key: 'backup', level: 'unknown', at: null };
  }
}

async function computeStatus() {
  const components = [];

  // সার্ভার (মেমরি)
  const free = os.freemem(), total = os.totalmem();
  const usedPct = total > 0 ? Math.round(((total - free) / total) * 100) : 0;
  components.push({ key: 'server', level: usedPct > 90 ? 'down' : usedPct > 75 ? 'warn' : 'ok', value: usedPct + '%' });

  // ডাটাবেস
  try {
    const t0 = Date.now();
    await pool.query('SELECT 1');
    const ms = Date.now() - t0;
    components.push({ key: 'database', level: ms > 1500 ? 'warn' : 'ok', value: ms + 'ms' });
  } catch (e) {
    components.push({ key: 'database', level: 'down', value: null });
  }

  // Redis — বন্ধ রাখা (REDIS_ENABLED=false) কোনো ত্রুটি নয়
  try {
    const st = require('./cache').getStatus();
    components.push({ key: 'redis', level: !st.enabled ? 'ok' : (st.connected ? 'ok' : 'down'), value: !st.enabled ? 'off' : null });
  } catch (e) {
    components.push({ key: 'redis', level: 'unknown', value: null });
  }

  // কিউ (BullMQ)
  try {
    const h = await require('../queues').getQueueHealthStats();
    const failed = (h.queues || []).reduce((a, q) => a + ((q.counts && q.counts.failed) || 0), 0);
    components.push({ key: 'queue', level: !h.redisConnected ? 'warn' : (failed > 0 ? 'warn' : 'ok'), value: failed ? String(failed) : null });
  } catch (e) {
    components.push({ key: 'queue', level: 'unknown', value: null });
  }

  components.push(await backupComponent());

  // গেম প্রোভাইডার — স্থগিত ইন্টিগ্রেশন
  const suspended = await count(`SELECT COUNT(*)::int AS c FROM integration_suspend WHERE suspended = true`);
  components.push({ key: 'providers', level: suspended > 0 ? 'warn' : 'ok', value: suspended ? String(suspended) : null });

  return { level: worst(components.map((c) => c.level)), components, checkedAt: new Date().toISOString() };
}

async function systemStatus(opts) {
  const now = Date.now();
  if (!(opts && opts.fresh) && statusCache && now - statusCache.at < STATUS_TTL_MS) return statusCache.value;
  const value = await computeStatus();
  statusCache = { at: now, value };
  return value;
}

/**
 * প্রতিটা গেম প্রোভাইডারের অবস্থা (ড্যাশবোর্ডের সিস্টেম স্ট্রিপ):
 * চালু → ok, স্থগিত (integration_suspend) → down, সেটআপ বাকি/বন্ধ → warn।
 */
async function providerStates() {
  let registry;
  try { registry = require('./casinoProviders'); } catch (e) { return []; }
  const enabled = new Set((registry.getEnabledProviders ? registry.getEnabledProviders() : []).map((a) => a.name));
  const suspended = new Set();
  try {
    const r = await pool.query(`SELECT name FROM integration_suspend WHERE suspended = true`);
    r.rows.forEach((x) => suspended.add(String(x.name)));
  } catch (e) { /* টেবিল না থাকলে বাদ */ }
  return (registry.visibleAdapters ? registry.visibleAdapters() : (registry.ADAPTERS || [])).map((a) => ({
    name: a.name,
    level: suspended.has(a.name) ? 'down' : (enabled.has(a.name) ? 'ok' : 'warn'),
    state: suspended.has(a.name) ? 'suspended' : (enabled.has(a.name) ? 'live' : 'setup')
  }));
}

module.exports = { pendingCounts, notificationFeed, systemStatus, providerStates, levelOf, worst };
