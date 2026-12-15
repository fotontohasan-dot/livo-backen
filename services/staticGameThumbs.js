// services/staticGameThumbs.js
// গেম কার্ডের ছবি কোডের সাথে থাকে (public/images/games/<provider>/), ডাটাবেসে না।
// manifest.json: { provider: { "<file>": "<প্রোভাইডারের দেওয়া আসল ফাইলের নাম>" } }
// আসল নাম দেখে gameThumbMatch দিয়ে সঠিক গেম খোঁজা হয়; ডাটাবেসে শুধু URL লেখা হয়।
// কোনো ছবি না মিললে "__default__" (প্রোভাইডারের সাধারণ ছবি) বসে — শুধু যেখানে ছবিই নেই।
// অ্যাডমিন হাতে বসানো ছবি (thumbnail_locked) কখনো বদলায় না।

const fs = require('fs');
const path = require('path');
const { pool } = require('../db');
const { matchGame } = require('./gameThumbMatch');

const ROOT = path.join(__dirname, '..', 'public', 'images', 'games');
let manifest = null;
function load() {
  if (!manifest) {
    try { manifest = JSON.parse(fs.readFileSync(path.join(ROOT, 'manifest.json'), 'utf8')); } catch (_) { manifest = {}; }
  }
  return manifest;
}

async function applyStaticThumbs(only) {
  const m = load();
  for (const provider of Object.keys(m)) {
    if (only && provider !== only) continue;
    try {
      const games = (await pool.query(
        'SELECT id, name, slug, provider, provider_game_id, thumbnail_url, thumbnail_locked FROM games WHERE provider = $1',
        [provider]
      )).rows;
      if (!games.length) continue;
      const url = (file) => `/images/games/${provider}/${file}`;
      const pick = new Map(); // game id → url (প্রথম মিলটাই থাকে)
      let def = null;
      for (const [file, orig] of Object.entries(m[provider])) {
        if (orig === '__default__') { def = url(file); continue; }
        const { game } = matchGame(orig, games);
        if (game && !pick.has(game.id)) pick.set(game.id, url(file));
      }
      let set = 0;
      const missing = [];
      for (const g of games) {
        if (g.thumbnail_locked) continue;
        let u = pick.get(g.id);
        if (!u) {
          if (g.thumbnail_url && !g.thumbnail_url.startsWith('/images/games/')) continue; // প্রোভাইডারের নিজের ছবি আছে
          missing.push(g.name);
          u = def;
        }
        if (!u || u === g.thumbnail_url) continue;
        await pool.query('UPDATE games SET thumbnail_url = $2 WHERE id = $1', [g.id, u]);
        set++;
      }
      console.log(`🖼️ [staticThumbs] ${provider}: ${pick.size} ছবি মিলেছে, ${set} হালনাগাদ` +
        (missing.length ? `; নিজস্ব ছবি নেই (সাধারণ ছবি বসেছে): ${missing.join(', ')}` : ''));
    } catch (e) {
      console.error(`[staticThumbs] ${provider} ব্যর্থ:`, e.message);
    }
  }
}

module.exports = { applyStaticThumbs };

// ---- পেজ দেখানোর সময় ছবি বসানো (ডাটাবেসে লেখা ব্যর্থ হলেও কার্ডে ছবি আসে) ----
// প্রতি প্রোভাইডারে game id → ছবির URL, ১০ মিনিট মেমোরিতে।
const mapCache = new Map();
async function providerMap(provider) {
  const c = mapCache.get(provider);
  if (c && Date.now() - c.at < 600000) return c;
  const files = load()[provider];
  let entry = { at: Date.now(), pick: new Map(), def: null };
  if (files) {
    const games = (await pool.query(
      'SELECT id, name, slug, provider, provider_game_id FROM games WHERE provider = $1', [provider]
    )).rows;
    for (const [file, orig] of Object.entries(files)) {
      const u = `/images/games/${provider}/${file}`;
      if (orig === '__default__') { entry.def = u; continue; }
      const { game } = matchGame(orig, games);
      if (game && !entry.pick.has(game.id)) entry.pick.set(game.id, u);
    }
  }
  mapCache.set(provider, entry);
  return entry;
}

// প্রোভাইডারের বাইরের লিংক (যেমন Scorpio-র gameImage) CSP-তে ব্লক হয়, তাই কার্ডে /game-img/<id>
// (routes/gameImage.js) বসে — ছবিটা আমাদের ডোমেইন দিয়ে আসে। Cloudinary আর নিজের পাথ যেমন আছে তেমনই।
function viaOwnDomain(g) {
  const u = String(g.thumbnail_url || '');
  if (!/^https:\/\//i.test(u) || /^https:\/\/res\.cloudinary\.com\//i.test(u) || !Number.isInteger(Number(g.id))) return g;
  return { ...g, thumbnail_url: `/game-img/${Number(g.id)}` };
}

/** কার্ডের তালিকায় ছবি বসায়: মিলে যাওয়া ছবি, না হলে (ছবি নেই বা বাইরের লিংক) প্রোভাইডারের সাধারণ ছবি। */
async function withThumbs(games) {
  try {
    const provs = [...new Set(games.map((g) => g.provider).filter((p) => load()[p]))];
    const maps = new Map(await Promise.all(provs.map(async (p) => [p, await providerMap(p)])));
    return games.map((g) => {
      const m = maps.get(g.provider);
      if (!m) return viaOwnDomain(g);
      const u = m.pick.get(g.id) || ((!g.thumbnail_url || !g.thumbnail_url.startsWith('/')) ? m.def : null);
      return u ? { ...g, thumbnail_url: u } : viaOwnDomain(g);
    });
  } catch (e) {
    console.error('[staticThumbs] overlay ব্যর্থ:', e.message);
    return games;
  }
}

module.exports.withThumbs = withThumbs;
