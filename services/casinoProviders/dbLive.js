// services/casinoProviders/dbLive.js
// ---------------------------------------------------------------------------
// DB Live Casino as a lobby provider (name: 'db-live').
//
// Puts DB Live entries into the `games` table through the normal catalog sync
// (services/casinoGameSync.js), so the home-page "Live Casino" link, the /games
// lobby filters and admin enable/disable all work unchanged. Cards are category
// 'live'.
//
// Catalog: DB Live has no game-list interface. The lobby entry is always present, plus one
// card per online game type from docs §6.4 (DB_LIVE_GAMES empty). DB_LIVE_GAMES=none → lobby only;
// or give your own list (JSON array):
//   [{"gameTypeId":"2001","name":"Baccarat","thumbnail":"https://…"},
//    {"tableId":"B01","name":"Baccarat B01"}]
//
// Launch: the provider page is opened top-level (redirect), not in our iframe —
// DB Live sends the player back to DB_LIVE_RETURN_URL (/games?from=db-live), where
// public/js/db-live-launcher.js sweeps the transfer wallet and refreshes the balance.
//
// Money never goes through routes/providerWallet.js for this provider: single-wallet
// callbacks use their own envelope at /wallet-callback/db-live (routes/dbLiveCallback.js),
// so verifySignature() below refuses everything on /provider/db-live/*.
// ---------------------------------------------------------------------------

const api = require('../liveCasinoService');
const { normalizeAll } = require('./normalizedGame');

const NAME = 'db-live';

// docs §6.4: game types that are online and can be opened directly with gameTypeId
// (2013 multi-table "不支持gameTypeId直接进入", struck-through and "暂未上线" types left out)
const DEFAULT_GAME_TYPES = [2001, 2002, 2003, 2004, 2005, 2006, 2007, 2008, 2009, 2010, 2011, 2014, 2016, 2019,
  2020, 2021, 2022, 2023, 2025, 2026, 2030, 2034, 2037, 2038, 2039];

function catalog() {
  const raw = String(process.env.DB_LIVE_GAMES || '').trim();
  let extra = [];
  if (!raw) {
    const { GAME_TYPE_NAMES } = require('../../utils/liveCardParser');
    extra = DEFAULT_GAME_TYPES.map((id) => ({ gameTypeId: String(id), name: GAME_TYPE_NAMES[id] || `Live ${id}` }));
  } else if (raw.toLowerCase() !== 'none') {
    try { extra = JSON.parse(raw); } catch (_) { extra = []; }
  }
  if (!Array.isArray(extra)) extra = [];
  const lobby = { providerGameId: 'lobby', name: process.env.DB_LIVE_LOBBY_NAME || 'DB Live Casino', category: 'live', subCategory: 'lobby', thumbnailUrl: process.env.DB_LIVE_LOBBY_THUMBNAIL || null };
  const items = extra.map((g) => {
    if (!g || typeof g !== 'object' || !g.name) return null;
    if (g.tableId) return { providerGameId: `table-${g.tableId}`, name: g.name, category: 'live', subCategory: g.subCategory || 'table', thumbnailUrl: g.thumbnail || null, raw: g };
    if (g.gameTypeId) return { providerGameId: `type-${g.gameTypeId}`, name: g.name, category: 'live', subCategory: g.subCategory || 'game', thumbnailUrl: g.thumbnail || null, raw: g };
    return null;
  }).filter(Boolean);
  return normalizeAll([lobby, ...items]);
}

/** 'lobby' | 'type-2001' | 'table-B01' → launch options */
function parseGameId(id) {
  const s = String(id || 'lobby');
  if (s.startsWith('type-')) return { gameTypeId: s.slice(5) };
  if (s.startsWith('table-')) return { tableId: s.slice(6) };
  return {};
}

module.exports = {
  name: NAME,
  launchMode: 'redirect',
  integrationEnv: ['DB_LIVE_API_URL', 'DB_LIVE_MERCHANT_CODE', 'DB_LIVE_SECRET_KEY', 'DB_LIVE_MD5_KEY'],

  isEnabled() {
    return api.isConfigured() && String(process.env.DB_LIVE_LOBBY_ENABLED || 'true') !== 'false';
  },

  async fetchGames() {
    return catalog();
  },

  movesMoneyOnLaunch() {
    return api.getConfig().walletMode === 'transfer' && (process.env.DB_LIVE_AUTO_TRANSFER || 'all').toLowerCase() === 'all';
  },

  async getLaunchUrl(user, game, opts = {}) {
    const dbLive = require('../dbLiveService');
    const out = await dbLive.launchGame(user, {
      ...parseGameId(game.provider_game_id),
      isMobile: !!opts.isMobile,
      ip: opts.ip
    });
    return { url: out.url, method: 'GET', redirect: true };
  },

  verifySignature() { return false; },
  parseWalletRequest() { return {}; },
  formatWalletResponse() { return { code: '90000', message: 'use /wallet-callback/db-live' }; },
  formatError() { return { code: '90000', message: 'use /wallet-callback/db-live' }; },

  _catalog: catalog,
  parseGameId
};
