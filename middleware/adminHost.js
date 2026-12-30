// middleware/adminHost.js
// ---------------------------------------------------------------------------
// Optional separate admin domain.
//
//   ADMIN_HOST=adminbet.tech
//   CANONICAL_HOST=bet420.net   (main user site, already used elsewhere)
//
// When ADMIN_HOST is set:
//   - admin paths (/admin, /payment/admin, /chat/admin, /api/admin) answer
//     ONLY on ADMIN_HOST (or www.ADMIN_HOST). On every other host they get a
//     plain empty 404, same as the IP allowlist, so the panel is not
//     discoverable from the user site.
//   - on ADMIN_HOST, "/" redirects to /admin/login, and non-admin page GETs
//     redirect to the main site (CANONICAL_HOST) when that is configured.
//     Health/ready probes and static assets still pass so the panel loads.
// When ADMIN_HOST is NOT set this middleware does nothing: admin stays on
// the main domain exactly as before. That is the lockout fallback - removing
// ADMIN_HOST in Render and redeploying restores the old behaviour.
// ---------------------------------------------------------------------------

const ADMIN_PATH_RE = /^\/(admin|payment\/admin|chat\/admin|api\/admin)(\/|$)/i;
const PASS_PATH_RE = /^\/(health|ready|metrics|favicon\.ico|robots\.txt)(\/|$)/i;
const STATIC_RE = /\.(css|js|mjs|png|jpe?g|gif|svg|ico|webp|woff2?|ttf|map|json|txt|webmanifest)$/i;

function normHost(raw) {
  return String(raw || '').trim().toLowerCase().replace(/:\d+$/, '').replace(/\.$/, '');
}

function createAdminHost(env = process.env) {
  const adminHost = normHost(env.ADMIN_HOST);
  const mainHost = normHost(env.CANONICAL_HOST);
  return function adminHostGuard(req, res, next) {
    if (!adminHost) return next();
    const host = normHost(req.hostname || req.headers?.host);
    const onAdminHost = host === adminHost || host === 'www.' + adminHost;
    const path = req.path || '/';
    if (ADMIN_PATH_RE.test(path)) {
      if (onAdminHost) return next();
      return res.status(404).end();
    }
    if (!onAdminHost) return next();
    if (PASS_PATH_RE.test(path) || STATIC_RE.test(path)) return next();
    if (path === '/' || path === '') return res.redirect(302, '/admin/login');
    if ((req.method === 'GET' || req.method === 'HEAD') && mainHost && mainHost !== adminHost) {
      return res.redirect(302, 'https://' + mainHost + req.originalUrl);
    }
    return res.status(404).end();
  };
}

module.exports = { createAdminHost, normHost, ADMIN_PATH_RE };
