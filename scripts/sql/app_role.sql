-- অ্যাপের জন্য আলাদা ডাটাবেস ইউজার: শুধু এই ডাটাবেসের public schema, আর কিছু নয়।
-- অ্যাপ বুটে নিজেই migration চালায়, তাই নিজের টেবিলের মালিকানা লাগে; superuser, নতুন ডাটাবেস বা নতুন ইউজার বানানোর ক্ষমতা লাগে না।
-- চালানো (ডাটাবেসের মালিক ইউজার দিয়ে, খালি ডাটাবেসে):
--   psql "$OWNER_DATABASE_URL" -v app_password="'<নতুন লম্বা পাসওয়ার্ড>'" -f scripts/sql/app_role.sql
\set ON_ERROR_STOP on
CREATE ROLE livo_app LOGIN PASSWORD :app_password NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS CONNECTION LIMIT 60;
SELECT format('REVOKE ALL ON DATABASE %I FROM PUBLIC', current_database()) \gexec
SELECT format('GRANT CONNECT, TEMPORARY ON DATABASE %I TO livo_app', current_database()) \gexec
REVOKE ALL ON SCHEMA public FROM PUBLIC;
GRANT USAGE, CREATE ON SCHEMA public TO livo_app;
