// RLS চালু রেখে টেস্টের প্রস্তুতি (jest.rls.config.js): সীমিত ইউজার বানায়, তারপর আসল migration চালিয়ে
// সব টেবিলের আসল policy বসায়। শুধু টেস্ট ডাটাবেসে চলে।
const { ownerUrl, limitedUrl, ROLE, PASSWORD, ALL_TABLES } = require('./env');

module.exports = async function globalSetup() {
  process.env.NODE_ENV = 'test';
  const { Pool } = require('pg');
  const { buildSql } = require('../../services/appRole');
  const saved = { ...process.env };
  const owner = new Pool({ connectionString: ownerUrl(), ssl: false, max: 1 });
  try {
    await owner.query(buildSql(ROLE, PASSWORD));
    Object.assign(process.env, { DATABASE_URL: limitedUrl(), MIGRATION_DATABASE_URL: ownerUrl(), RLS_TABLES: ALL_TABLES });
    await require('../../migrations')();
    await owner.query('UPDATE feature_flags SET enabled = true');
    const on = await owner.query("SELECT COUNT(*)::int AS n FROM pg_class WHERE relrowsecurity AND relnamespace = 'public'::regnamespace");
    if (on.rows[0].n !== ALL_TABLES.split(',').length) throw new Error(`RLS চালু ${on.rows[0].n} টেবিলে, থাকার কথা ${ALL_TABLES.split(',').length}`);
    console.log(`[rls] সীমিত ইউজার ${ROLE}, ${on.rows[0].n} টেবিলে RLS চালু`);
  } finally {
    await owner.end();
    await require('../../db').pool.end().catch(() => {});
    for (const k of ['DATABASE_URL', 'MIGRATION_DATABASE_URL', 'RLS_TABLES']) { if (saved[k] === undefined) delete process.env[k]; else process.env[k] = saved[k]; }
  }
};
