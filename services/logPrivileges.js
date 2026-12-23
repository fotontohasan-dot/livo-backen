// লগ ও টাকার খাতা অ্যাপ থেকে বদলানো বা মোছা যায় না।
// সীমিত ডাটাবেস ইউজার চালু থাকলে (scripts/sql/app_role.sql + MIGRATION_DATABASE_URL) migration-এর শেষে
// তার UPDATE ও DELETE তুলে নেওয়া হয়। ৯০ দিনের পুরনো admin_logs মোছে আলাদা role `<ইউজার>_logs`,
// একটা ফাংশনের মাধ্যমে, যেটা এর চেয়ে নতুন সারি মুছতে পারে না।
const { pool } = require('../db');

const KEEP_FOREVER = ['audit_logs', 'coin_transactions', 'agent_ledger', 'withdraw_pin_logs', 'security_reset_actions'];
const CLEANED = ['admin_logs'];
const APPEND_ONLY = [...KEEP_FOREVER, ...CLEANED];
const PURGE_TABLES = ['admin_logs', 'error_logs', 'bot_activity_logs'];

const quote = (name) => `"${String(name).replace(/"/g, '""')}"`;

/** অ্যাপের ইউজার মালিক ইউজারের থেকে আলাদা হলে তার নাম, নইলে null */
function limitedUser(env = process.env) {
  const owner = (env.MIGRATION_DATABASE_URL || '').trim();
  if (!owner || !env.DATABASE_URL) return null;
  const user = (url) => decodeURIComponent(new URL(url).username);
  const name = user(env.DATABASE_URL);
  return name && name !== user(owner) ? name : null;
}

/** মালিক ইউজারের সংযোগে চলে (migrations.js) */
async function protectLogTables(db, env = process.env) {
  const app = limitedUser(env);
  if (!app) return false;
  const cleaner = `${app}_logs`;
  const tables = APPEND_ONLY.map(quote).join(', ');
  await db.query(`REVOKE UPDATE, DELETE, TRUNCATE ON ${tables} FROM ${quote(app)}`);
  if (!(await db.query('SELECT 1 FROM pg_roles WHERE rolname = $1', [cleaner])).rowCount) return true;
  const c = quote(cleaner);
  const cleaned = CLEANED.map(quote).join(', ');
  await db.query(`GRANT SELECT, DELETE ON ${cleaned} TO ${c}`);
  await db.query(`GRANT USAGE, CREATE ON SCHEMA public TO ${c}`); // ফাংশনের মালিক হতে CREATE লাগে; পরেই তুলে নেওয়া হয়
  await db.query(`CREATE OR REPLACE FUNCTION purge_old_admin_logs() RETURNS INTEGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog AS $$
    DECLARE n INTEGER;
    BEGIN
      DELETE FROM public.admin_logs WHERE created_at < NOW() - INTERVAL '90 days';
      GET DIAGNOSTICS n = ROW_COUNT;
      RETURN n;
    END $$`);
  await db.query(`ALTER FUNCTION purge_old_admin_logs() OWNER TO ${c}`);
  await db.query(`REVOKE CREATE ON SCHEMA public FROM ${c}`);
  await db.query('REVOKE ALL ON FUNCTION purge_old_admin_logs() FROM PUBLIC');
  await db.query(`GRANT EXECUTE ON FUNCTION purge_old_admin_logs() TO ${quote(app)}`);
  return true;
}

/** ৯০ দিনের পুরনো সারি মোছে, কতটা মুছল ফেরায় */
async function purgeOldRows(table) {
  if (!PURGE_TABLES.includes(table)) throw new Error('এই টেবিল পরিষ্কারের তালিকায় নেই');
  if (CLEANED.includes(table) && limitedUser()) return Number((await pool.query('SELECT purge_old_admin_logs() AS n')).rows[0].n);
  return (await pool.query(`DELETE FROM ${table} WHERE created_at < NOW() - INTERVAL '90 days'`)).rowCount;
}

module.exports = { protectLogTables, purgeOldRows, limitedUser, APPEND_ONLY };
