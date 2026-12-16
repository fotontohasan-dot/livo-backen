'use strict';
// শুধু-পড়া অডিট: প্রোভাইডার-ভিত্তিক খালি ও ভাঙা ছবি। চালান: node scripts/auditGameThumbs.js [--check=200]
// --check=N: প্রতি প্রোভাইডারে সর্বোচ্চ N টা বাইরের লিংক HEAD করে দেখে। DB-তে কিছু লেখে না।
const { pool } = require('../db');

async function loads(url) {
  try {
    const r = await fetch(url, { method: 'HEAD', signal: AbortSignal.timeout(8000) });
    return r.ok;
  } catch (_) { return false; }
}

(async () => {
  const limit = Number((process.argv.find((a) => a.startsWith('--check=')) || '').split('=')[1]) || 100;
  const { rows } = await pool.query(
    `SELECT provider, COUNT(*)::int AS total,
            COUNT(*) FILTER (WHERE COALESCE(thumbnail_url, '') = '')::int AS empty,
            (array_agg(thumbnail_url) FILTER (WHERE thumbnail_url ~* '^https://')) AS links
       FROM games WHERE is_active = true AND admin_disabled = false GROUP BY provider ORDER BY provider`);
  for (const p of rows) {
    const links = (p.links || []).slice(0, limit);
    let broken = 0;
    for (let i = 0; i < links.length; i += 5) {
      broken += (await Promise.all(links.slice(i, i + 5).map(loads))).filter((ok) => !ok).length;
    }
    console.log(`${p.provider}: মোট ${p.total}, খালি ${p.empty}, পরীক্ষিত ${links.length}, ভাঙা ${broken}`);
  }
  await pool.end();
})().catch((e) => { console.error(e.message); process.exit(1); });
