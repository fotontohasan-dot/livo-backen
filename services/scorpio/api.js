// services/scorpio/api.js
// ---------------------------------------------------------------------------
// Scorpio Play Main API (bet420 → Scorpio). Every call: Authorization: Bearer <API_TOKEN>,
// JSON in/out, answer { success, message, data }. Calls go out as integration
// 'casino:scorpio', so the fixed-IP proxy (utils/providerProxy.js, scope "casino:")
// carries them — that IP must be in the back office [Settings] → Allowed IP.
// ---------------------------------------------------------------------------

const { integrationFetch } = require('../../utils/integrationHttp');
const { readConfig, configProblems, externalId } = require('./config');

const NAME = 'casino:scorpio';

class ScorpioError extends Error {
  constructor(message, { status, providerMessage } = {}) {
    super(message);
    this.code = 'SCORPIO_API';
    this.status = status;
    this.providerMessage = providerMessage;
  }
}

async function call(method, path, { body, query, c = readConfig(), fetchImpl } = {}) {
  const problems = configProblems(c);
  if (problems.length) throw new ScorpioError(`Scorpio not configured: ${problems.join('; ')}`);
  let url = `${c.apiUrl}${path}`;
  if (query) url += `?${new URLSearchParams(Object.entries(query).filter(([, v]) => v !== undefined && v !== null))}`;
  const opts = {
    method,
    headers: { Authorization: `Bearer ${c.apiToken}`, Accept: 'application/json', 'Content-Type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body)
  };
  const res = fetchImpl
    ? await fetchImpl(url, opts)
    : await integrationFetch(NAME, url, opts, { timeoutMs: c.timeoutMs });
  let json = null;
  try { json = await res.json(); } catch (_) { json = null; }
  if (!res.ok || !json || json.success !== true) {
    const msg = (json && json.message) || `HTTP ${res.status}`;
    throw new ScorpioError(`Scorpio ${method} ${path} failed: ${msg}`, { status: res.status, providerMessage: msg });
  }
  return json.data;
}

const operatorInfo = (o) => call('GET', '/v1/operator/info', o);
const providerList = async (o) => {
  const d = await call('GET', '/v1/provider/list', o);
  return Array.isArray(d) ? d : [];
};
const gameList = async (providerId, o) => {
  const d = await call('GET', `/v1/game/list/${encodeURIComponent(providerId)}`, o);
  return Array.isArray(d) ? d : [];
};
const createPlayer = (userId, o = {}) => {
  const c = o.c || readConfig();
  return call('POST', '/v1/player/create', { ...o, c, body: { playerExternalId: externalId(userId, c) } });
};

/** @returns {Promise<string>} one-time game URL */
async function launchGame(userId, { providerId, gameCode, lang, returnUrl }, o = {}) {
  const c = o.c || readConfig();
  const data = await call('POST', '/v1/game/launch', {
    ...o,
    c,
    body: {
      playerExternalId: externalId(userId, c),
      providerId: Number(providerId),
      gameCode: String(gameCode),
      language: lang || c.lang,
      currency: c.currency,
      returnUrl: returnUrl || c.returnUrl,
      rtp: c.rtp
    }
  });
  if (!data || !data.gameUrl) throw new ScorpioError('Scorpio game launch: no gameUrl in answer');
  return data.gameUrl;
}

module.exports = { call, operatorInfo, providerList, gameList, createPlayer, launchGame, ScorpioError, NAME };
