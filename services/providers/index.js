// services/providers/index.js
// Sports data provider registry. No external sports API provider is
// currently configured; match sync simply has nothing to fetch and the
// site serves whatever matches are already in the database.
function getEnabledProviders() {
  return [];
}
function getSyncIntervalMs() {
  const minutes = parseInt(process.env.MATCH_SYNC_INTERVAL_MINUTES || '15', 10);
  const safe = Number.isFinite(minutes) && minutes >= 5 ? minutes : 15;
  return safe * 60 * 1000;
}
module.exports = { ADAPTERS: [], getEnabledProviders, getSyncIntervalMs };
