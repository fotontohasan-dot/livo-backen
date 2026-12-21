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
 * Studio logo for the lobby's provider row. Copied to our media store (media store / own store),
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

// ---- গেমের ছবি ----
// বেশিরভাগ স্টুডিও ছবি দেয় gameImage-এ। কোনো স্টুডিও (যেমন EGT Digital) অন্য নামের ঘরে দিলে সেটাও পড়া হয়।
const IMAGE_KEYS = ['gameImage', 'gameIcon', 'image', 'imageUrl', 'image_url', 'icon', 'iconUrl', 'img', 'imgUrl',
  'thumbnail', 'thumbnailUrl', 'thumb', 'logo', 'cover', 'picture'];
const looksLikeImageUrl = (v) => typeof v === 'string' && /^(https?:)?\/\/[^\s]+$/i.test(v.trim());

const IMAGE_OBJECT_PATHS = [
  ['mobile', 'squareTile'], ['squareTile'], ['desktop', 'squareTile'],
  ['mobile', 'icon', 'medium'], ['desktop', 'landscapeTile'], ['mobile', 'icon', 'small'],
  ['desktop', 'gameCover'], ['mobile', 'verticalTile', 'small']
];
function imageFromObject(obj) {
  for (const path of IMAGE_OBJECT_PATHS) {
    const v = path.reduce((o, k) => (o && typeof o === 'object' ? o[k] : undefined), obj);
    if (looksLikeImageUrl(v)) return v.trim();
  }
  const seen = (o, depth) => {
    if (!o || typeof o !== 'object' || depth > 4) return null;
    for (const v of Object.values(o)) {
      if (looksLikeImageUrl(v)) return v.trim();
      const f = seen(v, depth + 1);
      if (f) return f;
    }
    return null;
  };
  return seen(obj, 0);
}

/** গেম-অবজেক্ট থেকে ছবির লিংক: পরিচিত ঘর আগে, তারপর নামে img/image/icon/thumb আছে এমন যেকোনো ঘর (এক স্তর ভেতর পর্যন্ত)। */
function pickImage(g) {
  if (!g || typeof g !== 'object') return null;
  // gameImage আগের মতোই যা আসে তাই (যাচাই পরে safeImageUrl-এ — বাতিল হলে রিপোর্টে "rejected" দেখায়)
  if (typeof g.gameImage === 'string' && g.gameImage.trim()) return g.gameImage.trim();
  // EGT Digital: gameImage একটা অবজেক্ট — { mobile: { squareTile, icon: { small, medium } … }, desktop: { … } }।
  // কার্ড বর্গাকার, তাই squareTile আগে; না থাকলে অন্য মাপ, শেষে ভেতরের যেকোনো ছবির লিংক।
  if (g.gameImage && typeof g.gameImage === 'object') {
    const fromObj = imageFromObject(g.gameImage);
    if (fromObj) return fromObj;
  }
  for (const k of IMAGE_KEYS) if (looksLikeImageUrl(g[k])) return g[k].trim();
  const scan = (obj, depth) => {
    for (const [k, v] of Object.entries(obj)) {
      if (/img|image|icon|thumb|logo|cover/i.test(k) && looksLikeImageUrl(v)) return v.trim();
      if (depth < 1 && v && typeof v === 'object' && !Array.isArray(v)) { const f = scan(v, depth + 1); if (f) return f; }
    }
    return null;
  };
  return scan(g, 0);
}

// প্রোভাইডার কোনো স্টুডিওর ছবি না দিলে একই গেমের অন্য স্টুডিও-নামের ছবি নেওয়া হয়।
// EGT Digital ২০২৩-এ নাম বদলে Amusnet — একই গেম দুই নামে আসে, Amusnet-এর ছবি থাকে।
const IMAGE_DONORS = [{ studio: /^egt/i, donors: [/amusnet/i, /^egt/i] }];
// নামের শেষের সংস্করণ-চিহ্ন (একই ছবি): "5 Burning Clover High RTP" → "5 Burning Clover"
const NAME_SUFFIX = /\s*(?:[-–(]\s*)?(?:high\s*rtp|progressive(?:\s*jp)?|jackpot|jp)\s*\)?\s*$/i;
function nameKeys(name) {
  const { normalize } = require('../gameThumbMatch');
  const keys = [normalize(name)];
  let t = String(name || '');
  for (let i = 0; i < 3 && NAME_SUFFIX.test(t); i++) { t = t.replace(NAME_SUFFIX, ''); keys.push(normalize(t)); }
  return [...new Set(keys.filter((k) => k.length >= 3))];
}

/** ছবি-ছাড়া গেমে donor স্টুডিওর একই-নামের গেমের ছবি বসায় (items বদলায়); কতটা বসল ফেরত দেয়। */
function fillMissingImages(items) {
  let filled = 0;
  for (const rule of IMAGE_DONORS) {
    const needs = items.filter((it) => !it.thumbnailUrl && rule.studio.test(it.subCategory || ''));
    if (!needs.length) continue;
    const byKey = new Map(); // key → { url, rank }
    for (const it of items) {
      if (!it.thumbnailUrl) continue;
      const rank = rule.donors.findIndex((re) => re.test(it.subCategory || ''));
      if (rank < 0) continue;
      for (const k of nameKeys(it.name)) {
        const cur = byKey.get(k);
        if (!cur || rank < cur.rank) byKey.set(k, { url: it.thumbnailUrl, rank });
      }
    }
    for (const it of needs) {
      const hit = nameKeys(it.name).map((k) => byKey.get(k)).find(Boolean);
      if (hit) { it.thumbnailUrl = hit.url; it.imageFrom = 'donor'; filled++; }
    }
  }
  return filled;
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
        thumbnailUrl: pickImage(g),
        isActive: g.inMaintenance !== true,
        raw: { providerId: p.providerId, providerName: p.providerName, providerLogo, gameID: g.gameID, gameType: g.gameType }
      });
    }
  }
  fillMissingImages(items);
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
  pickImage,
  fillMissingImages,
  _catalogue: catalogue
};
