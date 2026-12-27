// middleware/gatewayReports.js
// অ্যাডমিন পাতার যে তথ্য এই প্রসেসেরই অবস্থা (কিউ, ক্যাশ, শিডিউলার, প্রোভাইডারের সেটিং, Telegram, Sentry ...) সেটা Rust সার্ভার
// (server-rs/src/watch.rs) এখান থেকে নেয়। শুধু-পড়া। অ্যাডমিন যাচাই, সীমা ও পাতা বানানো Rust করে।
const svc = (name) => require(`../services/${name}`);
const registry = () => svc('casinoProviders');

const REPORTS = {
  system: () => svc('adminStatus').systemStatus(),
  providerStates: () => svc('adminStatus').providerStates(),
  redis: () => svc('cache').getStatus(),
  cache: () => svc('cache').getDetailedStats(),
  queues: () => require('../queues').getQueueHealthStats(),
  jobs: ({ queue, state }) => require('../queues').getRecentJobs(queue, state, 30),
  worker: () => svc('queue').getHealthStatus(),
  checks: () => svc('healthCheck').runAllChecks(),
  integrations: () => svc('integrationStatus').buildStatusReport(),
  telegram: () => svc('telegramConfig').getStatus(),
  telegramNames: () => ({ categoryLabels: svc('telegramConfig').CATEGORY_LABELS, categories: svc('telegramConfig').CATEGORIES }),
  sentry: () => svc('sentry').getStatus(),
  security: ({ ip, forwarded }) => svc('securityStatus').build({ ip, headers: { 'x-forwarded-for': forwarded } }),
  queueStarted: () => svc('queue').isStarted(),
  cronStarted: () => svc('scheduler').isStarted(),
  cron: async () => svc('scheduler').listJobs(),
  backups: async ({ type }) => ({ backups: await svc('backupManager').listUsableBackups({ type }), encryptionEnabled: svc('backupManager').isEncryptionEnabled() }),
  smsHealth: () => require('../services/smsDeposit/health').overview(),
  smsPage: () => require('../services/smsDeposit/admin').pageData(),
  sms: async ({ requests }) => [...await require('../services/smsDeposit/match').explain(requests)],
  providerSetup: () => svc('providerSettings').view(),
  providers: () => {
    const enabled = new Set(registry().getEnabledProviders().map((a) => a.name)); const { providerOffReasons } = require('../routes/adminGames');
    return registry().visibleAdapters().map((a) => ({ name: a.name, enabled: enabled.has(a.name), problems: enabled.has(a.name) ? [] : providerOffReasons(a.name) }));
  },
  stuck: async () => {
    const s = svc('stuckCasinoRounds'); const client = await require('../db').pool.connect();
    try { await client.query('BEGIN READ ONLY'); return await s.findStuckRounds(client, { hours: s.thresholdHours(), limit: 200 }); } finally { await client.query('ROLLBACK').catch(() => {}); client.release(); }
  }
};

/** তারিখ {"$d": ms} হয়ে যায়, যাতে পাতায় আবার তারিখই হয় */
function pack(v) {
  if (v instanceof Date) return Number.isNaN(v.getTime()) ? null : { $d: v.getTime() };
  if (Array.isArray(v)) return v.map(pack);
  if (v && typeof v === 'object') return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, pack(x)]));
  return v;
}

/** @param {Array<[string, object?]>} wanted */
async function reports(wanted) {
  const list = await Promise.all(wanted.map(async ([name, args]) => pack(await REPORTS[name](args || {}))));
  return Object.fromEntries(wanted.map(([name], i) => [name, list[i] === undefined ? null : list[i]]));
}

module.exports = { reports, REPORTS };
