// লগ ও টাকার খাতা অ্যাপ থেকে বদলানো বা মোছা যায় না।
// সীমিত ডাটাবেস ইউজার চালু থাকলে (scripts/sql/app_role.sql + MIGRATION_DATABASE_URL) migration-এর শেষে
// তার UPDATE ও DELETE তুলে নেওয়া হয়। ৯০ দিনের পুরনো admin_logs মোছে আলাদা role `<ইউজার>_logs`,
// একটা ফাংশনের মাধ্যমে, যেটা এর চেয়ে নতুন সারি মুছতে পারে না।
const { pool } = require('../db');
const { limitedUser } = require('../utils/dbUsers');

const KEEP_FOREVER = ['audit_logs', 'coin_transactions', 'agent_ledger', 'withdraw_pin_logs', 'security_reset_actions'];
const APPEND_ONLY = [...KEEP_FOREVER, 'admin_logs'];
const PURGE = { // ৯০ দিন রাখা হয়
  admin_logs: "DELETE FROM admin_logs WHERE created_at < NOW() - INTERVAL '90 days'",
  error_logs: "DELETE FROM error_logs WHERE created_at < NOW() - INTERVAL '90 days'",
  bot_activity_logs: "DELETE FROM bot_activity_logs WHERE created_at < NOW() - INTERVAL '90 days'"
};

// নামগুলো সেশনের সেটিং থেকে আসে, format('%I') দিয়ে বসে
const PROTECT_SQL = `DO $do$
DECLARE
  app TEXT := current_setting('livo.app_role');
  cleaner TEXT := current_setting('livo.app_role') || '_logs';
  t TEXT;
BEGIN
  FOREACH t IN ARRAY string_to_array(current_setting('livo.append_only'), ',') LOOP
    EXECUTE format('REVOKE UPDATE, DELETE, TRUNCATE ON public.%I FROM %I', t, app);
  END LOOP;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = cleaner) THEN RETURN; END IF;
  EXECUTE format('GRANT SELECT, DELETE ON public.admin_logs TO %I', cleaner);
  EXECUTE format('GRANT USAGE, CREATE ON SCHEMA public TO %I', cleaner); -- ফাংশনের মালিক হতে CREATE লাগে; পরেই তুলে নেওয়া হয়
  CREATE OR REPLACE FUNCTION public.purge_old_admin_logs() RETURNS INTEGER LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog AS $fn$
    DECLARE n INTEGER;
    BEGIN
      DELETE FROM public.admin_logs WHERE created_at < NOW() - INTERVAL '90 days';
      GET DIAGNOSTICS n = ROW_COUNT;
      RETURN n;
    END $fn$;
  EXECUTE format('ALTER FUNCTION public.purge_old_admin_logs() OWNER TO %I', cleaner);
  EXECUTE format('REVOKE CREATE ON SCHEMA public FROM %I', cleaner);
  REVOKE ALL ON FUNCTION public.purge_old_admin_logs() FROM PUBLIC;
  EXECUTE format('GRANT EXECUTE ON FUNCTION public.purge_old_admin_logs() TO %I', app);
END $do$`;

/** মালিক ইউজারের সংযোগে চলে (migrations.js) */
async function protectLogTables(db, env = process.env) {
  const app = limitedUser(env);
  if (!app) return false;
  await db.query("SELECT set_config('livo.app_role', $1, false), set_config('livo.append_only', $2, false)", [app, APPEND_ONLY.join(',')]);
  await db.query(PROTECT_SQL);
  return true;
}

/** role-কে সব টেবিলের অনুমতি দেওয়ার পরপরই, একই transaction-এ: তালিকার টেবিলের বদল ও মোছা তুলে নেয় (services/appRole.js) */
async function lockAppendOnly(db, app) {
  const { rows } = await db.query(`SELECT format('REVOKE UPDATE, DELETE, TRUNCATE ON public.%I FROM %I', t, $2::text) AS sql
    FROM unnest($1::text[]) t WHERE to_regclass('public.' || quote_ident(t)) IS NOT NULL`, [APPEND_ONLY, app]);
  for (const r of rows) await db.query(r.sql);
}

/** ৯০ দিনের পুরনো সারি মোছে, কতটা মুছল ফেরায় */
async function purgeOldRows(table) {
  if (!Object.hasOwn(PURGE, table)) throw new Error('এই টেবিল পরিষ্কারের তালিকায় নেই');
  if (table === 'admin_logs' && limitedUser()) return Number((await pool.query('SELECT purge_old_admin_logs() AS n')).rows[0].n);
  return (await pool.query(PURGE[table])).rowCount;
}

module.exports = { protectLogTables, lockAppendOnly, purgeOldRows, limitedUser, APPEND_ONLY };
