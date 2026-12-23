// services/casinoProviders/dbGamingAdapter.js
// ---------------------------------------------------------------------------
// Lobby adapter factory for the DB Gaming providers (services/dbGaming):
//   panda-sports  → one "Panda Sports" card   (category sports)
//   db-esports    → one "DB eSports" card     (category esports)
//   db-slots      → one card per slot game    (category slots; game-list API or DB_SLOTS_GAMES)
//
// Wallet model: transfer wallet. Money never goes through routes/providerWallet.js for these
// providers — verifySignature() refuses every /provider/<name>/* callback.
// Launch: provider page opens top-level (<P>_LAUNCH_MODE=redirect, default) and sends the
// player back to /games?from=<provider>, where public/js/db-gaming-return.js sweeps the
// balance back into the main wallet.
// ---------------------------------------------------------------------------

const { normalizeAll } = require('./normalizedGame');
const defs = require('../dbGaming/definitions');

function create(id) {
  const def = defs.get(id);
  if (!def) throw new Error(`unknown DB Gaming provider ${id}`);
  const P = def.envPrefix;
  const cfg = () => require('../dbGaming/config').readConfig(id);

  function lobbyCard(c) {
    return { providerGameId: 'lobby', name: c.lobbyName, category: def.category, subCategory: 'lobby', thumbnailUrl: c.lobbyThumbnail };
  }

  function fromJson(c) {
    let list = [];
    try { list = JSON.parse(c.games); } catch (_) { list = []; }
    if (!Array.isArray(list)) return [];
    return list.filter((g) => g && (g.gameId || g.id) && g.name).map((g) => ({
      providerGameId: String(g.gameId || g.id), name: g.name, category: g.category || def.category,
      subCategory: g.subCategory || null, thumbnailUrl: g.thumbnail || g.icon || null, raw: g
    }));
  }

  async function fromSlots(c) {
    // DB Slots gameConfig: { gameId, gameName, status 1 on / 2 off, iconUrl, order, typeNames }
    const { games } = await require('../dbGaming/slotsApi').gameConfig(c);
    return games.filter((g) => g && g.gameId !== undefined && g.gameName).map((g) => ({
      providerGameId: String(g.gameId), name: String(g.gameName), category: def.category,
      subCategory: g.typeNames || null, thumbnailUrl: g.iconUrl || null,
      isActive: Number(g.status) !== 2, raw: g
    }));
  }

  async function fromApi(c) {
    if (c.signMode === 'slots-aes') return fromSlots(c);
    const client = require('../dbGaming/client');
    const r = await client.call(c, 'games', { lang: c.lang });
    return client.extractList(r.data).map((g) => ({
      providerGameId: String(client.firstDeep(g, ['gameId', 'gameCode', 'code', 'id']) ?? ''),
      name: client.firstDeep(g, ['gameName', 'name', 'nameEn', 'enName', 'title']),
      category: def.category,
      subCategory: client.firstDeep(g, ['gameType', 'type', 'category']) || null,
      thumbnailUrl: client.firstDeep(g, ['icon', 'image', 'img', 'imageUrl', 'logo', 'thumbnail']) || null,
      rtp: client.firstDeep(g, ['rtp']) || null,
      isActive: (() => { const s = client.firstDeep(g, ['status', 'state', 'enabled']); return s === undefined || [1, '1', true, 'true', 'online', 'active', 'ON'].includes(s); })(),
      raw: g
    }));
  }

  return {
    name: id,
    category: def.category,
    // env names the integration registry needs (values never leave the process)
    integrationEnv: [`${P}_API_URL`, `${P}_MERCHANT_CODE`],
    integrationEnvAny: [`${P}_SECRET_KEY`, `${P}_MD5_KEY`], // either key name works (config.js)

    get launchMode() { return cfg().launchMode; },

    isEnabled() {
      const { isConfigured } = require('../dbGaming/config');
      const c = cfg();
      return c.lobbyEnabled && isConfigured(c);
    },

    async fetchGames() {
      const c = cfg();
      if (!def.hasCatalogue) return normalizeAll([lobbyCard(c)]);
      const items = c.games ? fromJson(c) : (c.paths.games ? await fromApi(c) : []);
      return normalizeAll(items.length ? items : [lobbyCard(c)]);
    },

    /**
     * Auto-suspend probe: one cheap signed call under "casino:<id>" (fetchGames makes no call for
     * providers without a game-list API, so a suspended eSports/Panda would never resume).
     * The answer itself does not matter — integrationFetch records the outcome.
     */
    async probe() {
      const c = cfg();
      try {
        if (c.signMode === 'slots-aes') { await require('../dbGaming/slotsApi').gameConfig(c); return; }
        const client = require('../dbGaming/client');
        const wallet = require('../dbGaming/wallet');
        await client.call(c, c.paths.probe ? 'probe' : 'balance', { account: wallet.loginNameFor(1, c), currency: c.currencyParam });
      } catch (_) { /* outcome already recorded */ }
    },

    movesMoneyOnLaunch() { const c = cfg(); return c.signMode !== 'slots-aes' && c.walletMode !== 'single' && c.autoTransfer === 'all'; },

    async getLaunchUrl(user, game, opts = {}) {
      const dbGaming = require('../dbGaming');
      const out = await dbGaming.launchGame(id, user, {
        gameId: game.provider_game_id, isMobile: !!opts.isMobile, ip: opts.ip, lang: opts.lang, userAgent: opts.userAgent
      });
      return { url: out.url, method: 'GET', redirect: out.launchMode !== 'iframe' };
    },

    verifySignature() { return false; },
    parseWalletRequest() { return {}; },
    formatWalletResponse() { return { code: 'TRANSFER_WALLET', message: 'transfer wallet — no callbacks' }; },
    formatError() { return { code: 'TRANSFER_WALLET', message: 'transfer wallet — no callbacks' }; }
  };
}

module.exports = { create };
