// middleware/liveCasinoAutoSweep.js
// ---------------------------------------------------------------------------
// DB Live (transfer wallet): the first page a player loads on our site after a launch tells
// services/gameBalanceReturn.js that they are back. That service alone decides if and when the
// balance may move (no open round, no unresolved transfer, balance quiet, one lock per player).
//
// Works without the browser flag of public/js/db-live-launcher.js (closed tab, typed URL).
// The page is never delayed: the call is started and not awaited. At most one call per player
// per THROTTLE_MS; the session mark is dropped once the service has nothing left to watch.
// ---------------------------------------------------------------------------

const SKIP_RE = /^\/(api|games\/launch|wallet-callback|socket\.io|public|css|js|images|img|fonts|assets|uploads|favicon|manifest|sw\.js|robots\.txt|health)/i;
const THROTTLE_MS = 20 * 1000;
const MAX_TRACKED = 5000;

function markLaunched(req) {
  try { if (req.session) req.session.liveLaunchAt = Date.now(); } catch (_) { /* no session */ }
}

function liveCasinoAutoSweep(options = {}) {
  const getService = options.getService || (() => require('../services/gameBalanceReturn'));
  const throttleMs = options.throttleMs === undefined ? THROTTLE_MS : options.throttleMs;
  const seen = new Map(); // userId → { at, doneAt }

  return function autoSweep(req, res, next) {
    try {
      const s = req.session;
      if (!s || !s.liveLaunchAt || !s.user || !s.user.id) return next();
      if (req.method !== 'GET' || SKIP_RE.test(req.path || '/')) return next();
      const accept = String(req.get('Accept') || '');
      if (accept && !accept.includes('text/html') && !accept.includes('*/*')) return next();

      const id = s.user.id;
      const last = seen.get(id) || {};
      if (last.doneAt > s.liveLaunchAt) { delete s.liveLaunchAt; return next(); }
      if (last.at && Date.now() - last.at < throttleMs) return next();
      const entry = { at: Date.now() };
      seen.delete(id);
      seen.set(id, entry);
      if (seen.size > MAX_TRACKED) seen.delete(seen.keys().next().value);

      Promise.resolve(getService().onArrival(id, 'db-live'))
        .then((out) => { if (out && ['done', 'idle', 'returned'].includes(out.state)) entry.doneAt = Date.now(); })
        .catch((err) => console.warn(JSON.stringify({ svc: 'db-live', event: 'arrival-failed', error: err && (err.code || err.message) })));
    } catch (err) {
      console.warn(JSON.stringify({ svc: 'db-live', event: 'arrival-failed', error: err && (err.code || err.message) }));
    }
    next();
  };
}

module.exports = { liveCasinoAutoSweep, markLaunched, SKIP_RE };
