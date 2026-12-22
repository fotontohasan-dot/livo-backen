// middleware/liveCasinoAutoSweep.js
// ---------------------------------------------------------------------------
// DB Live (transfer wallet): bring the player's live casino balance back to the main
// wallet on the server, the first time they load any page of our site after a launch.
//
// Why: the browser-side sweep (public/js/db-live-launcher.js) depends on a sessionStorage
// flag in the same tab. A player who closes the game tab, opens a new tab, or types a URL
// lost that flag, so the money stayed inside DB Live and the main wallet showed 0.
//
// How: the launch routes set req.session.liveLaunchAt. On the next GET of an HTML page
// (not the launch route, not /api, not callbacks/static), we call dbLive.sweep() before the
// page renders, so the balance shown is already correct. The flag is cleared once the
// sweep succeeds or there is nothing to bring back; on failure it stays and the next page
// view retries (the background transfer resolver still covers timeouts).
// ---------------------------------------------------------------------------

const SKIP_RE = /^\/(api|games\/launch|wallet-callback|socket\.io|public|css|js|images|img|fonts|assets|uploads|favicon|manifest|sw\.js|robots\.txt|health)/i;
const TIMEOUT_MS = 8000;

function markLaunched(req) {
  try { if (req.session) req.session.liveLaunchAt = Date.now(); } catch (_) { /* no session */ }
}

function withTimeout(promise, ms) {
  let timer;
  return Promise.race([
    promise,
    new Promise((resolve) => { timer = setTimeout(() => resolve({ timedOut: true }), ms); })
  ]).finally(() => clearTimeout(timer));
}

function liveCasinoAutoSweep(options = {}) {
  const getService = options.getService || (() => require('../services/dbLiveService'));
  const timeoutMs = options.timeoutMs || TIMEOUT_MS;

  return async function autoSweep(req, res, next) {
    try {
      const s = req.session;
      if (!s || !s.liveLaunchAt || !s.user || !s.user.id) return next();
      if (req.method !== 'GET') return next();
      if (SKIP_RE.test(req.path || '/')) return next();
      const accept = String(req.get('Accept') || '');
      if (accept && !accept.includes('text/html') && !accept.includes('*/*')) return next();

      const out = await withTimeout(getService().sweep(s.user), timeoutMs);
      if (out && !out.timedOut) {
        const status = out.transfer && out.transfer.status;
        if (!out.transfer || status === 'success') delete s.liveLaunchAt;
        if (out.swept > 0 && status === 'success') {
          try {
            const { pool } = require('../db');
            const r = await pool.query('SELECT coins FROM users WHERE id = $1', [s.user.id]);
            if (r.rows.length) s.user.coins = r.rows[0].coins;
          } catch (_) { /* page reads the balance itself anyway */ }
          console.log(JSON.stringify({ svc: 'db-live', event: 'auto-sweep', user: s.user.id, amount: out.swept, path: req.path }));
        }
      }
    } catch (err) {
      // never block the page; the flag stays so the next page view retries
      console.warn(JSON.stringify({ svc: 'db-live', event: 'auto-sweep-failed', error: err && (err.code || err.message) }));
    }
    next();
  };
}

module.exports = { liveCasinoAutoSweep, markLaunched, SKIP_RE };
