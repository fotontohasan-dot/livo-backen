// services/restorePlan.js
// রিস্টোরের জন্য টেবিলের গঠন ডাটাবেস থেকেই পড়া: কোন কলাম, কোন কী, কোন টেবিল কার পরে।
// হাতে লেখা তালিকা হলে নতুন টেবিল বাদ পড়ে যেত আর তার ডেটা রিস্টোরে ফিরত না।
const { pool } = require('../db');

const ident = (name) => '"' + String(name).replace(/"/g, '""') + '"';

/** @returns {Promise<{order:string[], tables:Map<string,{columns:string[], json:Set, bytea:Set, time:Set, pk:string[], selfRefs:string[], serials:Array, parents:Set}>}>} order: FK অনুযায়ী আগে-পরে */
async function loadPlan(db = pool) {
  const tables = new Map();
  const cols = await db.query(
    `SELECT c.table_name, c.column_name, c.data_type, pg_get_serial_sequence(quote_ident(c.table_schema) || '.' || quote_ident(c.table_name), c.column_name) AS seq
       FROM information_schema.columns c JOIN information_schema.tables t USING (table_schema, table_name)
      WHERE c.table_schema = 'public' AND t.table_type = 'BASE TABLE' AND c.is_generated = 'NEVER' ORDER BY c.table_name, c.ordinal_position`);
  for (const r of cols.rows) {
    if (!tables.has(r.table_name)) tables.set(r.table_name, { columns: [], json: new Set(), bytea: new Set(), time: new Set(), pk: [], selfRefs: [], serials: [], parents: new Set() });
    const t = tables.get(r.table_name);
    t.columns.push(r.column_name);
    if (/^jsonb?$/.test(r.data_type)) t.json.add(r.column_name);
    if (/^(date|time)/.test(r.data_type)) t.time.add(r.column_name);
    if (r.data_type === 'bytea') t.bytea.add(r.column_name);
    if (r.seq) t.serials.push({ column: r.column_name, seq: r.seq });
  }
  const keys = await db.query(
    `SELECT c.contype, rel.relname AS tbl, ref.relname AS parent,
            (SELECT array_agg(a.attname::text ORDER BY k.n) FROM unnest(c.conkey) WITH ORDINALITY k(num, n)
               JOIN pg_attribute a ON a.attrelid = c.conrelid AND a.attnum = k.num) AS cols
       FROM pg_constraint c JOIN pg_class rel ON rel.oid = c.conrelid JOIN pg_namespace ns ON ns.oid = rel.relnamespace
       LEFT JOIN pg_class ref ON ref.oid = c.confrelid
      WHERE ns.nspname = 'public' AND c.contype IN ('p', 'f')`);
  for (const k of keys.rows) {
    const t = tables.get(k.tbl);
    if (!t) continue;
    if (k.contype === 'p') t.pk = k.cols;
    else if (k.parent === k.tbl) t.selfRefs.push(...k.cols);
    else t.parents.add(k.parent);
  }
  const order = [];
  const seen = new Set();
  const visit = (name) => {
    if (seen.has(name) || !tables.has(name)) return;
    seen.add(name);
    [...tables.get(name).parents].sort().forEach(visit);
    order.push(name);
  };
  [...tables.keys()].sort().forEach(visit);
  return { order, tables };
}

module.exports = { loadPlan, ident };
