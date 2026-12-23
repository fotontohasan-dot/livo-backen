// টেবিল না থাকলেই তৈরি করে। আগে দেখে নেওয়া দরকার, কারণ অ্যাপের সীমিত ডাটাবেস ইউজার CREATE চালাতে পারে না
// (IF NOT EXISTS থাকলেও না); তার টেবিলগুলো migration-এর ইউজার আগেই বানিয়ে রাখে।
async function ensureTable(db, name, ...statements) {
  const r = await db.query('SELECT to_regclass($1) IS NOT NULL AS found', [name]);
  if (r && r.rows && r.rows[0] && r.rows[0].found) return;
  for (const sql of statements) await db.query(sql);
}

module.exports = { ensureTable };
