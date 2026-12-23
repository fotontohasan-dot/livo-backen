// Unconfigured provider callback routes answer 404: the route does not
// exist until that provider is configured, so probes learn nothing and no
// provider error codes leak configuration state.
function providerConfigured(check) {
  return (req, res, next) => {
    let ok = false;
    try { ok = !!check(req); } catch (_) { ok = false; }
    if (!ok) return res.status(404).end();
    return next();
  };
}
module.exports = { providerConfigured };
