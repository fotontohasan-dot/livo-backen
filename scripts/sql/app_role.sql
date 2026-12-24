-- অ্যাপের জন্য সীমিত ডাটাবেস ইউজার livo_app: শুধু টেবিলের তথ্য পড়া-লেখা। টেবিল বানানো, বদলানো বা মোছা,
-- নতুন ইউজার বা ডাটাবেস বানানো, কোনোটাই পারে না। migration চলে মালিক ইউজার দিয়ে।
-- সাধারণত হাতে চালাতে হয় না: APP_DB_PASSWORD থাকলে অ্যাপ বুটে নিজেই চালায় (services/appRole.js)। হাতে চালাতে, মালিক ইউজার দিয়ে:
--   psql "$OWNER_DATABASE_URL" -v app_password="'<নতুন লম্বা পাসওয়ার্ড>'" -f scripts/sql/app_role.sql
-- তারপর সার্ভারে: DATABASE_URL = livo_app-এর ঠিকানা, MIGRATION_DATABASE_URL = মালিক ইউজারের ঠিকানা।
-- ফেরানো: DATABASE_URL-এ আবার মালিক ইউজারের ঠিকানা দিন ও MIGRATION_DATABASE_URL মুছুন।
\set ON_ERROR_STOP on
DO $$ BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'livo_app') THEN CREATE ROLE livo_app; END IF;
  -- শুধু ৯০ দিনের পুরনো লগ মোছার আলাদা role; এটা দিয়ে লগইন করা যায় না (services/logPrivileges.js)
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'livo_app_logs') THEN CREATE ROLE livo_app_logs NOLOGIN; END IF;
  -- নতুন role-এ এগুলো এমনিতেই থাকে না; থাকলেই তোলা হয়, কারণ তুলতে মালিকের নিজেরও CREATEDB লাগে (হোস্টিং-এ না-ও থাকতে পারে)
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'livo_app' AND (rolcreatedb OR rolcreaterole)) THEN ALTER ROLE livo_app NOCREATEDB NOCREATEROLE; END IF;
  EXECUTE format('GRANT livo_app_logs TO %I', current_user);
  EXECUTE format('REVOKE ALL ON DATABASE %I FROM PUBLIC', current_database());
  EXECUTE format('GRANT CONNECT ON DATABASE %I TO livo_app', current_database());
END $$;
ALTER ROLE livo_app LOGIN PASSWORD :app_password CONNECTION LIMIT 60;
REVOKE ALL ON SCHEMA public FROM PUBLIC;
REVOKE CREATE ON SCHEMA public FROM livo_app;
GRANT USAGE ON SCHEMA public TO livo_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO livo_app;
GRANT USAGE, SELECT, UPDATE ON ALL SEQUENCES IN SCHEMA public TO livo_app;
-- পরে migration যে টেবিল বানাবে সেগুলোতেও একই অনুমতি (যে ইউজার এই ফাইল চালাচ্ছে তার বানানো টেবিলে)
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO livo_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT USAGE, SELECT, UPDATE ON SEQUENCES TO livo_app;
