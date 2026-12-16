// routes/media.js
// ---------------------------------------------------------------------------
// GET /media/<key> — files kept in our private R2 bucket or our own database (services/mediaStore.js).
//
//   chat/…, support-reports/…   logged-in users only (payment proofs, KYC documents);
//                               never cached by shared caches
//   popups/…, games/…, tickets/… public, cached for a year (keys never change content)
//
// Range requests pass through, so videos seek/play on iOS Safari (needs 206).
// Only keys matching mediaStore's strict pattern are fetched — nothing user-supplied
// reaches the bucket path otherwise.
// ---------------------------------------------------------------------------

const express = require('express');
const { Readable } = require('stream');
const media = require('../services/mediaStore');

const router = express.Router();

router.get(/^\/(.+)$/, async (req, res) => {
  const key = req.params[0];
  // গেম-ছবি (games/…) স্টোর কনফিগার না থাকলেও আমাদের ডাটাবেস থেকে দেওয়া হয় (uploadGameFallback)
  if (!media.isValidKey(key) || !(media.isOwnStore() || media.folderOf(key) === 'games')) return res.status(404).end();
  const priv = media.isPrivateKey(key);
  if (priv && !(req.session && req.session.user)) return res.status(404).end();

  let upstream;
  try {
    upstream = await media.getObject(key, { range: req.get('range') || undefined });
  } catch (err) {
    console.error('[media] fetch failed:', err.message);
    return res.status(502).end();
  }
  if (upstream.status === 404) return res.status(404).end();
  if (!(upstream.status === 200 || upstream.status === 206)) {
    console.error('[media] upstream status', upstream.status);
    return res.status(502).end();
  }

  res.status(upstream.status);
  // type from our own key, not from the store: what we serve is what we validated on upload
  res.set('Content-Type', media.contentTypeOf(key));
  res.set('X-Content-Type-Options', 'nosniff');
  res.set('Accept-Ranges', 'bytes');
  for (const h of ['content-length', 'content-range', 'etag', 'last-modified']) {
    const v = upstream.headers.get(h);
    if (v) res.set(h, v);
  }
  res.set('Cache-Control', priv ? 'private, no-store' : 'public, max-age=31536000, immutable');
  if (priv) res.set('Referrer-Policy', 'no-referrer');

  if (!upstream.body) return res.end();
  Readable.fromWeb(upstream.body).on('error', () => res.destroy()).pipe(res);
});

module.exports = router;
