// Optional replay protection for provider callbacks.
//
// A captured signed callback never expires on its own: the timestamp is only
// a signature input. When PROVIDER_CALLBACK_MAX_AGE_SECONDS is set to a
// positive number, callbacks whose timestamp is older (or further in the
// future) than that tolerance are rejected. Unset/0 keeps the previous
// behaviour, so enabling it is an operator decision after confirming the
// provider's clock and retry behaviour (some providers retry with the
// original timestamp, so pick a tolerance that covers their retry window).
function maxAgeSeconds(env = process.env) {
  const n = Number(env.PROVIDER_CALLBACK_MAX_AGE_SECONDS);
  return Number.isFinite(n) && n > 0 ? n : 0;
}

function isFreshTimestamp(ts, nowMs = Date.now(), env = process.env) {
  const tolerance = maxAgeSeconds(env);
  if (!tolerance) return true;
  const n = Number(ts);
  if (!Number.isFinite(n) || n <= 0) return false;
  const tsMs = n > 1e12 ? n : n * 1000; // accept seconds or milliseconds
  return Math.abs(nowMs - tsMs) <= tolerance * 1000;
}

module.exports = { isFreshTimestamp, maxAgeSeconds };
