/**
 * pool.end() ফেরার পরেও সার্ভারে সংযোগটা এক মুহূর্ত থাকে; তখন FORCE চালালে সেটা কাটা পড়ে ও ধরা না পড়া error আসে।
 * তাই আগে সংযোগ শেষ হতে দেওয়া হয়। কেউ বন্ধ না করলে ৫ সেকেন্ড পরে FORCE-ই কাটে।
 */
module.exports = async function dropDatabase(pool, name) {
  for (const until = Date.now() + 5000; Date.now() < until;) {
    if (!(await pool.query('SELECT 1 FROM pg_stat_activity WHERE datname = $1', [name])).rowCount) break;
    await new Promise((resolve) => setTimeout(resolve, 25));
  }
  await pool.query(`DROP DATABASE IF EXISTS ${name} WITH (FORCE)`);
};
