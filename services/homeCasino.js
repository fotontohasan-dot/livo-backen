'use strict';
// হোমপেজের ক্যাসিনো-প্রথম লেআউটের ডেটা-পড়া (শুধু SELECT — ওয়ালেট/সেটেলমেন্ট/ডিপোজিট অক্ষত)।
//
// কোয়েরির সংখ্যা ধ্রুবক (N+1 নয়): facets ১টা, গরম ১টা (window function), ব্যানার ১টা — সবগুলো ৬০ সেকেন্ড ক্যাশে। গ্রিড ১টা কোয়েরি।
// ফিল্টার (ক্যাটাগরি/প্রোভাইডার/অক্ষর/সার্চ) সম্পূর্ণ সার্ভার-সাইডে।

const { pool } = require('../db');
const cache = require('./cache');
const autoSuspend = require('./autoSuspend');

const GRID_PAGE_SIZE = 48;
const ROW_SIZE = 12;
const MATCH_SIDEBAR_MAX = 8; // ডেস্কটপ ডান সাইডবার
const MATCH_MOBILE_MAX = 5;  // মোবাইল ছোট সারি
const LETTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ'.split('');
const CACHE_TTL = 60;

// শুধু যে গেম সত্যিই লঞ্চ করা যায় (provider + provider_game_id আছে)।
const BASE_WHERE = `is_active = true AND admin_disabled = false
                    AND provider IS NOT NULL AND provider_game_id IS NOT NULL`;
const CARD_COLS = 'id, slug, name, category, provider, provider_game_id, thumbnail_url';

// ===== মূল ট্যাব (মালিকের ক্রম): গরম, স্লট, লাইভ, পোকার, স্পোর্টস (শুধু Panda), ফিশিং, লটারি, ই-স্পোর্টস (একদম শেষে) =====
// প্রতিটা গেম ঠিক একটা ট্যাবে পড়ে (TAB_SQL)। ই-স্পোর্টস ট্যাবে শুধু DB eSports, স্পোর্টস ট্যাবে শুধু Panda Sports —
// এই দুটো আর কোথাও (গরম, সারি, সব গেম) দেখায় না।
const TABS = ['hot', 'slots', 'live', 'poker', 'sports', 'fishing', 'lottery', 'esports'];
const SPORTS_PROVIDERS = ['panda-sports', 'db-esports'];
const SPORTS_IN = SPORTS_PROVIDERS.map((p) => `'${p}'`).join(',');
const TAB_SQL = `(CASE
  WHEN provider = 'db-esports' THEN 'esports'
  WHEN provider = 'panda-sports' THEN 'sports'
  WHEN category ~* 'live' THEN 'live'
  WHEN category ~* 'fish' OR name ~* '(fishing|ocean king|fish hunter|dinosaur tycoon|boom legend)' THEN 'fishing'
  WHEN category ~* '(lotter|keno|bingo|lotto)' OR name ~* '(lottery|keno|bingo|lotto)' THEN 'lottery'
  WHEN category ~* '(poker|table|card|baccarat|blackjack|roulette)'
    OR name ~* '(poker|baccarat|blackjack|teen ?patti|andar|rummy|dragon ?(&|and)? ?tiger|sic ?bo|roulette|callbreak|ludo|domino|jhandi|tongits|pusoy)' THEN 'poker'
  ELSE 'slots' END)`;
// প্রোভাইডার ফিল্টার (লোগো সারি): Scorpio-র গেমে আসল স্টুডিও (sub_category), বাকিদের নিজের নাম
const BRAND_SQL = `(CASE WHEN provider = 'scorpio' AND sub_category IS NOT NULL THEN sub_category ELSE provider END)`;
const NOT_SPORTS = `provider NOT IN (${SPORTS_IN})`;
const BRAND_LABELS = { 'db-live': 'DB Live', 'db-slots': 'DB Slots', 'panda-sports': 'Panda Sports', 'db-esports': 'DB eSports' };
// public/images/providers/<file>.jpg যেগুলো আছে — নামের বানান ভিন্ন হলে এখানে মিল
const LOCAL_LOGOS = {
  'pragmatic-play': 'pragmatic-play', jili: 'jili', pgsoft: 'pg-soft', 'pg-soft': 'pg-soft', spribe: 'spribe',
  hacksaw: 'hacksaw-gaming', 'hacksaw-gaming': 'hacksaw-gaming', 'nolimit-city': 'nolimit-city', evolution: 'evolution',
  netent: 'netent', 'red-tiger': 'red-tiger', microgaming: 'microgaming', playson: 'playson', 'playn-go': 'playn-go',
  wazdan: 'wazdan', yggdrasil: 'yggdrasil', 'relax-gaming': 'relax-gaming', spinomenal: 'spinomenal', quickspin: 'quickspin',
  betsoft: 'betsoft', 'big-time-gaming': 'big-time-gaming'
};
const slugify = (s) => String(s || '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
/** নিজের সার্ভার বা Cloudinary-র ছবি — CSP (img-src) এগুলোই দেখায়; বাকি হলে লোগোর বদলে নাম। */
function safeLogo(u) {
  const s = String(u || '').trim();
  return /^\/(?!\/)/.test(s) || /^https:\/\/res\.cloudinary\.com\//i.test(s) ? s : null;
}
function brandView(name, logo) {
  const local = LOCAL_LOGOS[slugify(name)];
  return { name, label: BRAND_LABELS[name] || name, logo: local ? `/images/providers/${local}.jpg` : safeLogo(logo) };
}
// গত ৩০ দিনে কতবার খোলা হয়েছে (game_sessions) — "গরম" ক্রম
const PLAYS_JOIN = `LEFT JOIN (SELECT provider AS p_provider, game_id AS p_game, COUNT(*)::int AS plays
                                 FROM game_sessions WHERE created_at > NOW() - INTERVAL '30 days'
                                GROUP BY provider, game_id) pl
                     ON pl.p_provider = games.provider AND pl.p_game = games.provider_game_id`;

// ক্যাটাগরি যেমন প্রোভাইডার থেকে আসে (free text) — পরিচিতগুলোর জন্য লোকেল-কী, বাকিগুলো কাঁচা নামেই।
const CATEGORY_ORDER = ['slots', 'live', 'crash', 'table', 'fishing', 'lottery', 'poker', 'esports', 'sports'];
function categoryKey(category) {
  const c = String(category || '').toLowerCase();
  if (/slot/.test(c)) return 'slots';
  if (/live/.test(c)) return 'live';
  if (/crash/.test(c)) return 'crash';
  if (/table|card|baccarat|roulette|blackjack/.test(c)) return 'table';
  if (/fish/.test(c)) return 'fishing';
  if (/lotter|keno|bingo/.test(c)) return 'lottery';
  if (/poker/.test(c)) return 'poker';
  if (/e-?sport/.test(c)) return 'esports';
  if (/sport/.test(c)) return 'sports';
  return null;
}
function categoryRank(category) {
  const k = categoryKey(category);
  const i = k ? CATEGORY_ORDER.indexOf(k) : -1;
  return i === -1 ? CATEGORY_ORDER.length : i;
}

function escapeLike(s) {
  return String(s).replace(/[\\%_]/g, (m) => '\\' + m);
}

/** ইনপুট স্যানিটাইজ: অজানা/অবৈধ মান নিঃশব্দে বাদ (খালি = ফিল্টার নেই)। */
function parseFilters(query) {
  const q = String((query && query.q) || '').trim().slice(0, 60);
  const category = String((query && query.category) || '').trim().slice(0, 60);
  const provider = String((query && query.provider) || '').trim().slice(0, 60);
  const rawLetter = String((query && query.letter) || '').trim().toUpperCase();
  const letter = /^[A-Z]$/.test(rawLetter) ? rawLetter : '';
  const page = Math.min(Math.max(parseInt(query && query.page, 10) || 1, 1), 10000);
  const rawTab = String((query && query.tab) || '').trim().toLowerCase();
  const tab = TABS.includes(rawTab) ? rawTab : '';
  const brand = tab || provider === 'scorpio' ? String((query && query.brand) || '').trim().slice(0, 60) : '';
  return { q, category, provider, letter, page, tab, brand };
}

function hasActiveFilter(f) {
  return !!(f.q || f.category || f.provider || f.letter || f.tab);
}

/** ট্যাব → প্রোভাইডার (লোগো) তালিকা, গেম-সংখ্যাসহ। একটাই কোয়েরি, ক্যাশড। */
async function getTabBrands() {
  return cache.getOrSet('home:casino:brands', CACHE_TTL, async () => {
    const r = await pool.query(
      `SELECT ${TAB_SQL} AS tab, ${BRAND_SQL} AS brand, COUNT(*)::int AS n, MAX(raw_meta->>'providerLogo') AS logo
         FROM games WHERE ${BASE_WHERE}
        GROUP BY 1, 2`
    );
    const out = {};
    for (const t of TABS) out[t] = [];
    for (const row of r.rows) {
      if (!row.brand || !out[row.tab]) continue;
      out[row.tab].push({ ...brandView(row.brand, row.logo), count: row.n });
      if (row.tab !== 'sports' && row.tab !== 'esports') out.hot.push({ ...brandView(row.brand, row.logo), count: row.n });
    }
    // গরম = সব (স্পোর্টস বাদে) — একই প্রোভাইডার একবার
    const merged = new Map();
    for (const b of out.hot) merged.set(b.name, merged.has(b.name) ? { ...b, count: merged.get(b.name).count + b.count } : b);
    out.hot = [...merged.values()];
    for (const t of TABS) out[t].sort((a, b) => b.count - a.count || a.label.localeCompare(b.label));
    return out;
  });
}

/** একটাই কোয়েরিতে ক্যাটাগরি/প্রোভাইডার/অক্ষরের গণনা (ক্যাশড)। খালি ক্যাটাগরি স্বভাবতই আসে না। */
async function getFacets() {
  return cache.getOrSet('home:casino:facets', CACHE_TTL, async () => {
    const r = await pool.query(
      `SELECT category, provider, UPPER(LEFT(LTRIM(name), 1)) AS letter, COUNT(*)::int AS n
         FROM games WHERE ${BASE_WHERE}
        GROUP BY category, provider, UPPER(LEFT(LTRIM(name), 1))`
    );
    const cats = new Map();
    const provs = new Map();
    const letters = new Set();
    for (const row of r.rows) {
      if (row.category) cats.set(row.category, (cats.get(row.category) || 0) + row.n);
      if (row.provider) provs.set(row.provider, (provs.get(row.provider) || 0) + row.n);
      if (row.letter && /^[A-Z]$/.test(row.letter)) letters.add(row.letter);
    }
    const categories = [...cats.entries()]
      .filter(([, n]) => n > 0)
      .map(([name, count]) => ({ name, count, key: categoryKey(name) }))
      .sort((a, b) => categoryRank(a.name) - categoryRank(b.name) || a.name.localeCompare(b.name));
    const providers = [...provs.entries()]
      .map(([name, count]) => ({ name, count }))
      .sort((a, b) => a.name.localeCompare(b.name));
    return { categories, providers, letters: LETTERS.filter((l) => letters.has(l)) };
  });
}

// হোমের "গরম" গ্রিড: প্রতি (ধরন, প্রোভাইডার) থেকে সর্বোচ্চ HOT_PER_GROUP টা, মোট HOT_SIZE (env দিয়ে বদলানো যায়)।
const HOT_PER_GROUP = Math.max(parseInt(process.env.HOME_HOT_PER_GROUP, 10) || 2, 1);
const HOT_SIZE = Math.max(parseInt(process.env.HOME_HOT_SIZE, 10) || 30, 3);
const nameKey = (g) => String(g.name || '').toLowerCase().replace(/\s+/g, ' ').trim();

/** ধরন অনুযায়ী round-robin; পরপর একই ধরন নয়; একই গেম (id বা নাম) একবারই। rows আগে থেকে জনপ্রিয়তা ক্রমে সাজানো। */
function mixHot(rows, shown = [], perGroup = HOT_PER_GROUP, size = HOT_SIZE) {
  const ids = new Set(shown.map((g) => g.id));
  const names = new Set(shown.map(nameKey));
  const used = new Map();
  const queues = new Map(TABS.map((t) => [t, []]));
  for (const g of [...rows].sort((a, b) => a.rn - b.rn)) {
    const group = `${g.tab}|${g.provider}`;
    if (ids.has(g.id) || names.has(nameKey(g)) || (used.get(group) || 0) >= perGroup || !queues.has(g.tab)) continue;
    ids.add(g.id); names.add(nameKey(g)); used.set(group, (used.get(group) || 0) + 1);
    queues.get(g.tab).push(g);
  }
  const out = [];
  while (out.length < size) {
    // শেষ কার্ডের ধরন বাদে যার বাকি সবচেয়ে বেশি (সমান হলে ট্যাব-ক্রম)
    const last = out.length ? out[out.length - 1].tab : null;
    const next = [...queues.entries()].filter(([t, q]) => t !== last && q.length).sort((a, b) => b[1].length - a[1].length)[0];
    if (!next) break;
    out.push(next[1].shift());
  }
  return out;
}

/** Scorpio পেজের সাব-ক্যাটাগরি (স্টুডিও) ও ধরন — একটা কোয়েরি, ক্যাশড। */
async function getScorpioGroups() {
  return cache.getOrSet('home:casino:scorpioGroups', CACHE_TTL, async () => {
    const r = await pool.query(
      `SELECT sub_category AS studio, category, COUNT(*)::int AS n FROM games
        WHERE ${BASE_WHERE} AND provider = 'scorpio' GROUP BY sub_category, category`
    );
    const studios = [...new Set(r.rows.map((x) => x.studio).filter(Boolean))].sort((a, b) => a.localeCompare(b));
    const types = [...new Set(r.rows.map((x) => x.category).filter(Boolean))].sort();
    return { studios: studios.map((s) => brandView(s)), types };
  });
}

async function getHotPool() {
  return cache.getOrSet('home:casino:hot', CACHE_TTL, async () => {
    const r = await pool.query(
      `SELECT * FROM (
         SELECT ${CARD_COLS}, ${TAB_SQL} AS tab,
                ROW_NUMBER() OVER (PARTITION BY ${TAB_SQL}, provider
                  ORDER BY sort_order ASC, COALESCE(pl.plays, 0) DESC, (thumbnail_url IS NULL), name ASC, id ASC) AS rn
           FROM games ${PLAYS_JOIN} WHERE ${BASE_WHERE} AND ${NOT_SPORTS}
       ) t WHERE rn <= ${HOT_PER_GROUP + 6} ORDER BY rn`
    );
    return r.rows.map((g) => ({ ...g, rn: Number(g.rn) }));
  });
}

/** সক্রিয় প্রোমো ব্যানার (বিদ্যমান promotions টেবিল, অ্যাডমিন থেকে নিয়ন্ত্রিত)। শুধু নিরাপদ URL। */
function safeUrl(u) {
  const s = String(u || '').trim();
  if (/^\/(?!\/)/.test(s) || /^https:\/\//i.test(s)) return s;
  return '';
}
async function getBanners() {
  return cache.getOrSet('home:casino:banners', CACHE_TTL, async () => {
    const r = await pool.query(
      `SELECT id, title, image_url, link_url FROM promotions
        WHERE active = true ORDER BY position ASC, created_at DESC LIMIT 8`
    );
    return r.rows
      .map((b) => ({ id: b.id, title: b.title || '', image: safeUrl(b.image_url), link: safeUrl(b.link_url) }))
      .filter((b) => b.image);
  });
}

/** "সব গেম" গ্রিড — A-Z ক্রম, আইডেম্পোটেন্ট পেজিনেশন (ORDER BY name, id; একই URL = একই ফল)। */
async function getGrid(f) {
  const where = [BASE_WHERE];
  const params = [];
  if (f.tab === 'sports') where.push(`provider = 'panda-sports'`);
  else if (f.tab === 'esports') where.push(`provider = 'db-esports'`);
  else if (!(f.provider && SPORTS_PROVIDERS.includes(f.provider))) where.push(NOT_SPORTS);
  if (f.tab && f.tab !== 'hot' && f.tab !== 'sports' && f.tab !== 'esports') { params.push(f.tab); where.push(`${TAB_SQL} = $${params.length}`); }
  if (f.brand) { params.push(f.brand); where.push(`${BRAND_SQL} = $${params.length}`); }
  if (f.category) { params.push(f.category); where.push(`category = $${params.length}`); }
  if (f.provider) { params.push(f.provider); where.push(`provider = $${params.length}`); }
  if (f.letter) { params.push(f.letter); where.push(`UPPER(LEFT(LTRIM(name), 1)) = $${params.length}`); }
  if (f.q) {
    params.push(`%${escapeLike(f.q)}%`);
    const byLike = `name ILIKE $${params.length} ESCAPE '\\'`;
    // ইংরেজি/বাংলা নামে সার্চ করলেও প্রোভাইডারের (চীনা) নামের গেমটা মেলে
    const zh = require('./gameNameLocale').providerNamesMatching(f.q);
    if (zh.length) { params.push(zh); where.push(`(${byLike} OR name = ANY($${params.length}::text[]))`); }
    else where.push(byLike);
  }
  const offset = (f.page - 1) * GRID_PAGE_SIZE;
  // গরম: সবচেয়ে বেশি খেলা আগে; বাকিগুলো A-Z (একই URL = একই ফল)
  const hot = f.tab === 'hot' || f.provider === 'scorpio'; // Scorpio পেজ: জনপ্রিয়তা, তারপর নাম
  const r = await pool.query(
    `SELECT ${CARD_COLS} FROM games ${hot ? PLAYS_JOIN : ''} WHERE ${where.join(' AND ')}
      ORDER BY ${hot ? 'COALESCE(pl.plays, 0) DESC, sort_order ASC, ' : ''}name ASC, id ASC LIMIT ${GRID_PAGE_SIZE + 1} OFFSET ${offset}`,
    params
  );
  return { games: r.rows.slice(0, GRID_PAGE_SIZE), hasMore: r.rows.length > GRID_PAGE_SIZE, page: f.page };
}


// হোমের ওপরের ৩টা সারি (মালিকের ক্রম): DB Live, DB Slots, Scorpio — প্রতিটায় নিজের গেম।
// শিরোনামে প্রোভাইডারের নাম দেখানো হয় না (মালিকের নির্দেশ): ROW_TITLES থেকে ভাষা অনুযায়ী।
// Panda Sports / DB eSports এখানে নেই (ওরা স্পোর্টস ট্যাবে আলাদা)। এই সারির গেম নিচের সাধারণ সারিতেও থাকে।
const PROVIDER_ROWS = [
  { provider: 'db-live', label: 'DB Live' },
  { provider: 'db-slots', label: 'DB Slots' },
  { provider: 'scorpio', label: 'Scorpio' }
];
const ROW_TITLES = {
  'db-live': { bn: 'লাইভ ক্যাসিনো', en: 'Live Casino' },
  'db-slots': { bn: 'স্লট', en: 'Slots' },
  scorpio: { bn: 'সব গেম (A-Z)', en: 'All games (A-Z)' }
};
const rowTitle = (provider, label, lang) => (ROW_TITLES[provider] ? ROW_TITLES[provider][lang === 'en' ? 'en' : 'bn'] : label);
async function getProviderRows() {
  return cache.getOrSet('home:casino:providerRows', CACHE_TTL, async () => {
    const r = await pool.query(
      `SELECT * FROM (
         SELECT ${CARD_COLS},
                ROW_NUMBER() OVER (PARTITION BY provider ORDER BY sort_order ASC, name ASC, id ASC) AS rn
           FROM games WHERE ${BASE_WHERE} AND provider = ANY($1::text[])
       ) t WHERE rn <= ${ROW_SIZE} ORDER BY rn`,
      [PROVIDER_ROWS.map((p) => p.provider)]
    );
    return PROVIDER_ROWS
      .map((p) => ({ ...p, games: r.rows.filter((g) => g.provider === p.provider) }))
      .filter((row) => row.games.length);
  });
}

// হোমের প্রথম সারি "জনপ্রিয় গেম": বাংলাদেশে জনপ্রিয় গেম (services/gameLaunchStatus.js-এর তালিকা),
// শুধু যেগুলোর শেষ লঞ্চ সফল (game_launch_status.ok = true) — না-খোলা গেম ইউজারকে দেখানো হয় না।
const POPULAR_SIZE = Math.max(parseInt(process.env.HOME_POPULAR_SIZE, 10) || 24, 3);
async function getPopularRow() {
  return cache.getOrSet('home:casino:popular', CACHE_TTL, async () => {
    const list = await require('./gameLaunchStatus').popularGames();
    const okIds = list.filter((g) => g.ok === true).map((g) => g.id);
    if (!okIds.length) return [];
    const r = await pool.query(`SELECT ${CARD_COLS} FROM games WHERE id = ANY($1::int[]) AND ${BASE_WHERE}`, [okIds]);
    const byId = new Map(r.rows.map((g) => [g.id, g]));
    const names = new Set();
    return okIds.map((id) => byId.get(id)).filter(Boolean)
      .filter((g) => { const k = nameKey(g); if (names.has(k)) return false; names.add(k); return true; })
      .slice(0, POPULAR_SIZE);
  }).catch(() => []);
}

/** সাসপেন্ড থাকা প্রোভাইডারের গেমে suspended=true (ফেইল-ওপেন: ত্রুটিতে সবই চালু, লবির মতোই)। */
async function markSuspended(lists, lang) {
  const down = await autoSuspend.suspendedCasinoProviders().catch(() => new Set());
  const mark = (arr) => arr.map((g) => ({ ...g, suspended: down.has(g.provider) }));
  const { withThumbs } = require('./staticGameThumbs');
  const { localizeGames } = require('./gameNameLocale');
  return Promise.all(lists.map(async (l) => localizeGames(await withThumbs(mark(l)), lang)));
}

async function getHomeCasino(query, lang) {
  const filters = parseFilters(query);
  const filtered = hasActiveFilter(filters);
  const [facets, brands, banners, grid, hotPool, provRows, popular] = await Promise.all([
    getFacets(),
    getTabBrands(),
    getBanners(),
    filtered ? getGrid(filters) : Promise.resolve({ games: [], hasMore: false, page: 1 }),
    filtered ? Promise.resolve([]) : getHotPool(),
    filtered ? Promise.resolve([]) : getProviderRows(),
    filtered ? Promise.resolve([]) : getPopularRow()
  ]);
  const scorpio = filters.provider === 'scorpio' && !filters.tab ? await getScorpioGroups() : null;
  let providerRows = [];
  let gridGames;
  if (!filtered) {
    // এক গেম হোমে একবারই: আগের সারিতে থাকলে পরের সারি/গরম গ্রিডে আসে না
    const seen = [];
    const popularRow = popular.length
      ? [{ provider: 'scorpio', popular: true, label: lang === 'bn' ? 'জনপ্রিয় গেম' : 'Popular games', games: popular }]
      : [];
    const rows = [...popularRow, ...provRows].map((row) => {
      const games = row.games.filter((g) => !seen.some((s) => s.id === g.id || nameKey(s) === nameKey(g)));
      seen.push(...games);
      return { ...row, games };
    }).filter((row) => row.games.length);
    const [hot, ...lists] = await markSuspended([mixHot(hotPool, seen), ...rows.map((row) => row.games)], lang);
    gridGames = hot;
    providerRows = rows.map((row, i) => ({ provider: row.provider, label: row.popular ? row.label : rowTitle(row.provider, row.label, lang), games: lists[i] }));
  } else {
    [gridGames] = await markSuspended([grid.games], lang);
  }
  // "লাইভ ক্যাসিনো" ন্যাভ-লিংক: DB-তে থাকা live-জাতীয় ক্যাটাগরিতে (না থাকলে ক্যাসিনো সেকশনে)
  const liveCat = facets.categories.find((c) => c.key === 'live');
  const slotsCat = facets.categories.find((c) => c.key === 'slots');
  const esportsCat = facets.categories.find((c) => c.key === 'esports');
  return {
    filters, filtered, banners, tabs: TABS, brands: scorpio ? scorpio.studios : brandsFor(brands, filters), types: scorpio ? scorpio.types : [],
    categories: facets.categories, providers: facets.providers, letters: facets.letters,
    providerRows,
    grid: { games: gridGames, hasMore: grid.hasMore, page: grid.page },
    liveCategory: liveCat ? liveCat.name : null,
    slotsCategory: slotsCat ? slotsCat.name : null,
    esportsCategory: esportsCat ? esportsCat.name : null,
    matchCaps: { sidebar: MATCH_SIDEBAR_MAX, mobile: MATCH_MOBILE_MAX }
  };
}

/** নির্বাচিত ট্যাবের প্রোভাইডার সারি (স্পোর্টসে দরকার নেই — মাত্র দুটো কার্ড) */
function brandsFor(brands, f) {
  if (!f.tab || f.tab === 'sports' || f.tab === 'esports') return [];
  return (brands && brands[f.tab]) || [];
}

/** DB ত্রুটিতে হোম যেন না ভাঙে: খালি অবস্থা (গ্রিডে "কোনো গেম নেই"), ম্যাচ সেকশন আগের মতোই কাজ করে। */
function emptyHomeCasino(query) {
  const filters = parseFilters(query);
  return {
    filters, filtered: hasActiveFilter(filters), banners: [], tabs: TABS, brands: [], types: [], categories: [], providers: [], letters: [],
    providerRows: [], grid: { games: [], hasMore: false, page: 1 },
    liveCategory: null, slotsCategory: null, esportsCategory: null, matchCaps: { sidebar: MATCH_SIDEBAR_MAX, mobile: MATCH_MOBILE_MAX }
  };
}

module.exports = {
  getHomeCasino, emptyHomeCasino, mixHot, parseFilters, categoryKey, TABS, SPORTS_PROVIDERS, brandView,
  GRID_PAGE_SIZE, ROW_SIZE, MATCH_SIDEBAR_MAX, MATCH_MOBILE_MAX, LETTERS
};
