// services/casinoProviders/scorpio.js
// ---------------------------------------------------------------------------
// Scorpio Play Casino API as a lobby provider (name: 'scorpio').
//
// One API carries many game studios (Pragmatic Play, JILI, PG …). Catalogue sync asks
// /v1/provider/list, then /v1/game/list/:providerId for each active studio (optionally only
// SCORPIO_PROVIDER_IDS). Each game is stored as provider 'scorpio',
// provider_game_id '<providerId>:<gameID>', sub_category = the studio name.
// gameType 0 → slots, 1 → live, 2 → other.
//
// Launch: /v1/player/create (links the player; safe to repeat), then /v1/game/launch → a
// one-time gameUrl. Money moves only through the Seamless Wallet callbacks at
// /wallet-callback/plexaris (routes/scorpioCallback.js), never through routes/providerWallet.js,
// so verifySignature() below refuses every /provider/scorpio/* request.
//
// Separate from the DB providers: nothing here reads or changes DB Live / Panda / eSports / Slots.
// ---------------------------------------------------------------------------

const { normalizeAll } = require('./normalizedGame');
const config = require('../scorpio/config');
const api = require('../scorpio/api');

const NAME = 'scorpio';
const CATEGORY = { 0: 'slots', 1: 'live', 2: 'other' };

/** '<providerId>:<gameCode>' → { providerId, gameCode } (null if malformed) */
function parseGameId(id) {
  const m = /^(\d+):(.+)$/.exec(String(id || ''));
  return m ? { providerId: Number(m[1]), gameCode: m[2] } : null;
}

async function withRetry(fn) {
  try { return await fn(); } catch (e) {
    await new Promise((r) => setTimeout(r, 1000));
    return fn();
  }
}

/**
 * Studio logo for the lobby's provider row. Copied to our media store (Cloudinary / own store),
 * because the page's CSP only shows images from there. Not available → null (the row shows the name).
 */
async function storeLogo(p, o = {}) {
  if (!p.logo || o.skipLogos) return null;
  try {
    const url = await require('../mediaStore').uploadRemote(String(p.logo), { folder: 'providers', id: `scorpio-${p.providerId}` });
    return url || null;
  } catch (e) {
    console.warn(JSON.stringify({ svc: 'scorpio', warn: 'logo_upload_failed', provider: p.providerName, error: e.message }));
    return null;
  }
}

async function catalogue(o = {}) {
  const c = o.c || config.readConfig();
  const providers = (await api.providerList({ ...o, c }))
    .filter((p) => p && Number(p.status) === 1)
    .filter((p) => !c.providerIds.length || c.providerIds.includes(Number(p.providerId)));
  const items = [];
  for (const p of providers) {
    const games = await withRetry(() => api.gameList(p.providerId, { ...o, c }));
    const providerLogo = await storeLogo(p, o);
    for (const g of games) {
      if (!g || g.gameID === undefined || g.gameID === null || !g.gameName) continue;
      items.push({
        providerGameId: `${p.providerId}:${g.gameID}`,
        name: String(g.gameName),
        category: CATEGORY[Number(g.gameType)] || 'other',
        subCategory: p.providerName ? String(p.providerName) : null,
        thumbnailUrl: g.gameImage || null,
        isActive: g.inMaintenance !== true,
        raw: { providerId: p.providerId, providerName: p.providerName, providerLogo, gameID: g.gameID, gameType: g.gameType }
      });
    }
  }
  return normalizeAll(items);
}

module.exports = {
  name: NAME,
  integrationEnv: ['SCORPIO_API_URL', 'SCORPIO_API_TOKEN'],

  get launchMode() { return config.readConfig().launchMode; },

  isEnabled() {
    const c = config.readConfig();
    return c.lobbyEnabled && config.isConfigured(c);
  },

  async fetchGames() { return catalogue(); },

  async getLaunchUrl(user, game, opts = {}) {
    const ids = parseGameId(game.provider_game_id);
    if (!ids) throw new Error(`scorpio: bad game id ${game.provider_game_id}`);
    const c = config.readConfig();
    try { await api.createPlayer(user.id, { c }); } catch (e) {
      // already linked / transient: launch tells us if the player really is missing
      console.warn(JSON.stringify({ svc: 'scorpio', warn: 'player_create_failed', error: e.providerMessage || e.message }));
    }
    const url = await api.launchGame(user.id, { ...ids, lang: opts.lang === 'bn' ? 'en' : opts.lang }, { c });
    return { url, method: 'GET', redirect: c.launchMode !== 'iframe' };
  },

  verifySignature() { return false; },
  parseWalletRequest() { return {}; },
  formatWalletResponse() { return { statusCode: 'ERR_UNKNOWN', message: 'use /wallet-callback/plexaris' }; },
  formatError() { return { statusCode: 'ERR_UNKNOWN', message: 'use /wallet-callback/plexaris' }; },

  parseGameId,
  _catalogue: catalogue
};
