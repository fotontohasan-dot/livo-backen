// tests/parity/schema.js
// ডাটাবেসের গঠন (server-rs/sql/schema.sql) ও migrations.js একই ফল দেয় কি না: দুটো ফাঁকা ডাটাবেসে আলাদা চালিয়ে গঠন ও শুরুর তথ্য মেলায়।
// দুটোর একটায় বদলালে এটা ধরা পড়ে।
const { execFileSync } = require('child_process'); const path = require('path'); const { Pool } = require('pg'); const { q, ok, finish } = require('./twins'); const root = path.join(__dirname, '../..');
const at = (db) => { const u = new URL(process.env.DATABASE_URL); u.pathname = `/${db}`; return u.toString(); }; const names = { Rust: `livo_schema_r${process.pid}`, Node: `livo_schema_n${process.pid}` };
const SHAPE = {
  কলাম: "SELECT table_name, column_name, data_type, udt_name, is_nullable, column_default, character_maximum_length, numeric_precision, numeric_scale, generation_expression FROM information_schema.columns WHERE table_schema = 'public' ORDER BY 1, 2",
  শর্ত: "SELECT conrelid::regclass::text AS t, conname, convalidated, pg_get_constraintdef(oid) AS def FROM pg_constraint WHERE connamespace = 'public'::regnamespace ORDER BY 1, 2", ইনডেক্স: "SELECT indexname, indexdef FROM pg_indexes WHERE schemaname = 'public' ORDER BY 1",
  ট্রিগার: "SELECT tgrelid::regclass::text AS t, tgname, pg_get_triggerdef(oid) AS def FROM pg_trigger WHERE NOT tgisinternal ORDER BY 1, 2", ফাংশন: "SELECT proname, regexp_replace(prosrc, '\\s+', ' ', 'g') AS src, prosecdef FROM pg_proc WHERE pronamespace = 'public'::regnamespace ORDER BY 1"
};
(async () => {
  const made = {};
  try {
    for (const [who, db] of Object.entries(names)) {
      await q(`CREATE DATABASE ${db}`); const env = { ...process.env, DATABASE_URL: at(db), MIGRATION_DATABASE_URL: '', APP_DB_PASSWORD: '', NODE_OPTIONS: '' };
      if (who === 'Node') execFileSync('node', ['scripts/migrate.js'], { cwd: root, env, stdio: 'ignore' }); else for (let i = 0; i < 2; i++) execFileSync(path.join(root, 'server-rs/target/release/livo_server'), ['migrate'], { cwd: root, env, stdio: 'ignore' });
      const pool = new Pool({ connectionString: at(db), ssl: false, max: 1 }); pool.on('error', (e) => { if (e.code !== '57P01') throw e; }); /* ডাটাবেস মোছার সময় কাটা সংযোগ */ const got = {}; for (const [k, sql] of Object.entries(SHAPE)) got[k] = (await pool.query(sql)).rows;
      for (const { t } of (await pool.query("SELECT table_name AS t FROM information_schema.tables WHERE table_schema = 'public' AND table_type = 'BASE TABLE' ORDER BY 1")).rows) got[`তথ্য ${t}`] = (await pool.query(`SELECT to_jsonb(x) - 'id' AS r FROM "${t}" x`)).rows.map(({ r }) => JSON.stringify(r).replace(/"\d{4}-\d\d-\d\d[T ][^"]*"/g, '"সময়"')).sort(); await pool.end(); made[who] = got;
    }
  } finally { for (const db of Object.values(names)) await q(`DROP DATABASE IF EXISTS ${db} WITH (FORCE)`); }
  // Rust-এ পরে ইচ্ছা করে যোগ করা: মালিকের টেবিল ও পাহারা (owner.rs), cron-এর দিনের সারাংশ, বড় জয়ের ইনডেক্স। ঠিক এগুলোই বাদ, আর এগুলো আছে কি না তাও দেখা; বাকি সব আগের মতো হুবহু
  const added = (r) => ['owner_account', 'cron_job_days'].some((t) => [r.table_name, r.t].includes(t)) || ['owner_account_pkey', 'trg_keep_owner', 'keep_owner', 'cron_job_days_pkey', 'idx_coin_tx_recent_wins'].includes(r.indexname || r.tgname || r.proname);
  for (const [k, n] of [['কলাম', 11], ['শর্ত'], ['ইনডেক্স', 3], ['ট্রিগার', 1], ['ফাংশন', 1]]) { const own = made.Rust[k].filter(added).length; ok(n ? own === n : own >= 3, `${k}: ইচ্ছা করে যোগ করা অংশ ${own}টা`); made.Rust[k] = made.Rust[k].filter((r) => !added(r)); }
  for (const k of new Set([...Object.keys(made.Rust), ...Object.keys(made.Node)])) { const [a, b] = [made.Rust[k] || [], made.Node[k] || []].map((l) => l.map((x) => (typeof x === 'string' ? x : JSON.stringify(x)))); const [sa, sb] = [new Set(a), new Set(b)]; ok(a.length === b.length && a.every((x) => sb.has(x)), `${k}:\n  শুধু Rust ${a.filter((x) => !sb.has(x)).slice(0, 3)}\n  শুধু Node ${b.filter((x) => !sa.has(x)).slice(0, 3)}`); }
  ok(made.Rust['কলাম'].length > 1000, 'কলাম কম');
})().then(finish('ডাটাবেসের গঠন'), finish('ডাটাবেসের গঠন'));
