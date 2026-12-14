// services/scorpio/config.js
// ---------------------------------------------------------------------------
// Scorpio Play Casino API (Plexaris / Gambit Soft) — settings.
//
// Completely separate from the DB providers (services/dbGaming, DB Live): its own env
// keys (SCORPIO_*), its own callback path (/wallet-callback/plexaris), its own
// provider_transactions rows (provider 'scorpio'). Nothing here reads or changes DB settings.
//
// Values come from process.env; the admin setup page (/admin/games/providers/setup,
// services/providerSettings.js) can store them too. Nothing is cached — every call
// reads process.env, so a change in the admin panel applies within a minute.
//
//   SCORPIO_API_URL          API base URL, e.g. https://api.example.com   (no /v1)
//   SCORPIO_API_TOKEN        API_TOKEN from the back office (Bearer + HMAC key for callbacks)
//   SCORPIO_CURRENCY         BDT (one back-office account = one currency)
//   SCORPIO_LANG             game language, default en
//   SCORPIO_RTP              0 = the operator's global RTP from the back office
//   SCORPIO_PLAYER_PREFIX    playerExternalId = <prefix><user id>, default b420u
//   SCORPIO_PROVIDER_IDS     optional: only these provider IDs (comma separated) go to the lobby
//   SCORPIO_CALLBACK_IPS     optional: callback source IPs allowed (empty = any; HMAC is always checked)
//   SCORPIO_LAUNCH_MODE      redirect (default) | iframe
//   SCORPIO_LOBBY_ENABLED    true (default) | false
// ---------------------------------------------------------------------------

function e(env, k, d = '') {
  const v = env[`SCORPIO_${k}`];
  return v === undefined || v === null || String(v).trim() === '' ? d : String(v).trim();
}
const csv = (s) => String(s || '').split(/[\s,]+/).map((x) => x.trim()).filter(Boolean);

function publicBase() {
  try { return String(require('../../utils/publicUrl').getBaseUrl()).replace(/\/+$/, ''); } catch (_) { return ''; }
}

function readConfig(env = process.env) {
  const rtp = Number(e(env, 'RTP', '0'));
  return {
    apiUrl: e(env, 'API_URL').replace(/\/+$/, '').replace(/\/v1$/i, ''),
    apiToken: e(env, 'API_TOKEN'),
    currency: e(env, 'CURRENCY', 'BDT').toUpperCase(),
    lang: e(env, 'LANG', 'en'),
    rtp: Number.isFinite(rtp) && rtp >= 0 ? rtp : 0,
    playerPrefix: e(env, 'PLAYER_PREFIX', 'b420u'),
    providerIds: csv(e(env, 'PROVIDER_IDS')).map(Number).filter((n) => Number.isInteger(n) && n > 0),
    callbackIps: csv(e(env, 'CALLBACK_IPS')),
    launchMode: e(env, 'LAUNCH_MODE', 'redirect') === 'iframe' ? 'iframe' : 'redirect',
    lobbyEnabled: e(env, 'LOBBY_ENABLED', 'true') !== 'false',
    returnUrl: e(env, 'RETURN_URL') || `${publicBase() || 'https://bet420.net'}/games`,
    timeoutMs: Number(e(env, 'TIMEOUT_MS', '15000')) || 15000
  };
}

/** Problems that keep Scorpio switched off. Empty = usable. */
function configProblems(c = readConfig()) {
  const p = [];
  if (!/^https?:\/\/\S+$/.test(c.apiUrl)) p.push('SCORPIO_API_URL missing or not a URL');
  if (!c.apiToken) p.push('SCORPIO_API_TOKEN missing');
  if (!/^[A-Z]{3,5}$/.test(c.currency)) p.push('SCORPIO_CURRENCY must be a currency code like BDT');
  if (!/^[A-Za-z0-9_]{1,12}$/.test(c.playerPrefix)) p.push('SCORPIO_PLAYER_PREFIX must be 1–12 letters/digits');
  return p;
}

const isConfigured = (c = readConfig()) => configProblems(c).length === 0;

/** bet420 user id → playerExternalId */
function externalId(userId, c = readConfig()) { return `${c.playerPrefix}${Number(userId)}`; }

/** playerExternalId → bet420 user id (null when it is not one of ours) */
function userIdOf(playerId, c = readConfig()) {
  const s = String(playerId || '');
  if (!s.startsWith(c.playerPrefix)) return null;
  const rest = s.slice(c.playerPrefix.length);
  if (!/^[1-9]\d{0,9}$/.test(rest)) return null;
  return Number(rest);
}

module.exports = { readConfig, configProblems, isConfigured, externalId, userIdOf };
