// routes/gameImage.js
// ---------------------------------------------------------------------------
// GET /game-img/:id — the card image of game :id, fetched from the provider's own link
// (games.thumbnail_url) and served from our domain.
//
// Why: the page's CSP (img-src) shows only our own and Cloudinary images, and there is no
// media store now (MEDIA_STORE=db is gone), so provider links such as Scorpio's gameImage
// were blocked and the cards stayed blank. staticGameThumbs.withThumbs points those cards here.
//
// Safe by design: the caller gives only a game id; the link comes from our games table and
// must be https. Image types only, at most 3 MB. Cached in memory (small) and by the
// browser / Cloudflare for a day.
// ---------------------------------------------------------------------------

const express = require('express');
const { pool } = require('../db');

const router = express.Router();
const MAX_BYTES = 3 * 1024 * 1024;
const MEM_MAX = 300;
const mem = new Map(); // id → { type, buf, at }

async function fetchImage(url) {
  const ctrl = new AbortController();
  const t = setTimeout(() => ctrl.abort(), 8000);
  try {
    const r = await fetch(url, { signal: ctrl.signal, headers: { Accept: 'image/*' } });
    if (!r.ok) throw new Error(`http ${r.status}`);
    const type = String(r.headers.get('content-type') || '').split(';')[0].trim().toLowerCase();
    if (!/^image\/(png|jpe?g|webp|gif|avif|svg\+xml)$/.test(type)) throw new Error(`not an image: ${type}`);
    const len = Number(r.headers.get('content-length') || 0);
    if (len > MAX_BYTES) throw new Error('too large');
    const buf = Buffer.from(await r.arrayBuffer());
    if (buf.length > MAX_BYTES) throw new Error('too large');
    return { type, buf };
  } finally {
    clearTimeout(t);
  }
}

router.get('/:id', async (req, res) => {
  const id = Number(req.params.id);
  if (!Number.isInteger(id) || id <= 0) return res.status(404).end();
  try {
    let hit = mem.get(id);
    if (!hit || Date.now() - hit.at > 6 * 3600 * 1000) {
      const row = (await pool.query('SELECT thumbnail_url FROM games WHERE id = $1', [id])).rows[0];
      const url = row && String(row.thumbnail_url || '').trim();
      if (!url || !/^https:\/\//i.test(url)) return res.status(404).end();
      const img = await fetchImage(url);
      hit = { ...img, at: Date.now() };
      mem.delete(id);
      mem.set(id, hit);
      if (mem.size > MEM_MAX) mem.delete(mem.keys().next().value);
    }
    res.set('Content-Type', hit.type);
    res.set('Cache-Control', 'public, max-age=86400, stale-while-revalidate=604800');
    res.set('X-Content-Type-Options', 'nosniff');
    if (hit.type === 'image/svg+xml') res.set('Content-Security-Policy', "default-src 'none'; style-src 'unsafe-inline'");
    return res.send(hit.buf);
  } catch (e) {
    console.warn(JSON.stringify({ svc: 'game-img', id, error: e.message }));
    res.set('Cache-Control', 'public, max-age=300');
    return res.status(404).end();
  }
});

module.exports = router;
