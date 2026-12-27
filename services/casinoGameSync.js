// services/casinoGameSync.js
// ---------------------------------------------------------------------------
// প্রোভাইডার গেম ক্যাটালগ sync — "credential বসালেই গেম ভেসে ওঠে"-র ইঞ্জিন।
//
// পুরো মেকানিজমটা এইটুকুই:
//   .env-এ credential → অ্যাডাপ্টারের isEnabled() সত্য হয় → sync চলে →
//   গেম games টেবিলে ঢোকে → লবি DB থেকে পড়ে → গেম দেখা যায় ও খেলা যায়।
// কোনো ধাপেই কোড পরিবর্তন লাগে না।
//
// তিনভাবে ট্রিগার হয়:
//   ১. বুটে      — app.js (নতুন enabled প্রোভাইডার থাকলে সাথে সাথে)
//   ২. Cron      — services/scheduler.js-এর casino_game_sync জব
//   ৩. ম্যানুয়াল — অ্যাডমিন প্যানেলের "Sync Now" বোতাম
//
// সতর্কভাবে নেওয়া কয়েকটা সিদ্ধান্ত:
//
//   • এবারের sync-এ যে গেম আসেনি সেটা **ডিলিট নয়, is_active = false**।
//     ওই গেমের ঐতিহাসিক bet/provider_transactions সারি রয়ে গেছে; row মুছে
//     ফেললে রিপোর্টে অনাথ রেফারেন্স তৈরি হতো।
//
//   • admin_disabled কলাম sync কখনো লেখে না। অ্যাডমিন একটা গেম বন্ধ করলে
//     পরের sync সেটা আবার চালু করে দিলে অ্যাডমিনের সিদ্ধান্তের কোনো মূল্যই
//     থাকত না — তাই UPSERT-এর DO UPDATE তালিকায় ওটা ইচ্ছাকৃতভাবে নেই।
//
//   • একটা প্রোভাইডার ব্যর্থ হলে বাকিদের sync থামে না; প্রতিটার নিজস্ব
//     provider_sync_log সারি থাকে।
// ---------------------------------------------------------------------------

const { pool } = require('../db');
const registry = require('./casinoProviders');

// games.slug কলামটা UNIQUE NOT NULL এবং লেগেসি কোড/অ্যাডমিন UI এখনো এটা
// ব্যবহার করে। প্রোভাইডার গেমের জন্য slug = "<provider>:<providerGameId>" —
// দুই প্রোভাইডারে একই game id থাকলেও সংঘর্ষ হয় না।
function slugFor(provider, providerGameId) {
  return `${provider}:${providerGameId}`;
}

/**
 * গেম কার্ডের ছবির লিংক: প্রোভাইডারের ছবি ব্রাউজার সরাসরি প্রোভাইডার থেকে আনে (CSP img-src: utils/imageHosts.js)।
 * আমাদের সার্ভার/ডাটাবেস/মিডিয়া স্টোরে কিছু নামানো বা জমানো হয় না — শুধু যাচাই-করা https লিংক সেভ হয়।
 *
 * নিরাপত্তা: লিংক <img src> ছাড়া কোথাও চলে না (ছবি কোড চালাতে পারে না; script/style CSP আগের মতোই কড়া)।
 * তবু শুধু সাধারণ https URL নেওয়া হয় — ইউজারনেম/পাসওয়ার্ডসহ URL, লোকাল/প্রাইভেট হোস্ট, ফাঁকা স্থান বা
 * উদ্ধৃতি চিহ্নওয়ালা, অতি-দীর্ঘ লিংক বাদ (ছবি তখন প্লেসহোল্ডার/স্ট্যাটিক ছবি পায়)।
 */
function safeImageUrl(raw) {
  if (typeof raw !== 'string') return null;
  let t = raw.trim();
  if (!t || t.length > 500 || /[\s"'<>\\`]/.test(t)) return null;
  if (/^http:\/\//i.test(t)) t = `https://${t.slice(7)}`;
  else if (/^\/\/[^/]/.test(t)) t = `https:${t}`;
  let u;
  try { u = new URL(t); } catch (_) { return null; }
  if (u.protocol !== 'https:' || u.username || u.password) return null;
  const h = u.hostname.toLowerCase();
  if (!h.includes('.') || h === 'localhost' || h.endsWith('.local') || h.endsWith('.internal')) return null;
  if (/^\d{1,3}(\.\d{1,3}){3}$/.test(h) && /^(0|10|127|169\.254|172\.(1[6-9]|2\d|3[01])|192\.168)(\.|$)/.test(h)) return null;
  return u.toString();
}

async function uploadThumbnail(sourceUrl) {
  if (!sourceUrl) return null;
  if (/^\/(?!\/)/.test(String(sourceUrl))) return sourceUrl; // আমাদের নিজের (স্ট্যাটিক/আগের) ছবি
  return safeImageUrl(sourceUrl);
}

/** একটা প্রোভাইডারের সব গেম UPSERT করে; ফলাফলের গণনা ফেরত দেয়। */
async function syncProvider(adapter) {
  const started = await pool.query(
    `INSERT INTO provider_sync_log (provider, status) VALUES ($1, 'running') RETURNING id`,
    [adapter.name]
  );
  const logId = started.rows[0].id;

  let added = 0, updated = 0, removed = 0;
  try {
    const games = await adapter.fetchGames();
    if (!Array.isArray(games)) throw new Error('fetchGames() অ্যারে ফেরত দেয়নি');

    const seenIds = [];
    for (const g of games) {
      seenIds.push(g.providerGameId);
      const thumb = await uploadThumbnail(g.thumbnailUrl);

      // ON CONFLICT (provider, provider_game_id) — নতুন হলে INSERT, থাকলে
      // তথ্য হালনাগাদ। xmax = 0 দিয়ে বোঝা যায় সারিটা নতুন ছিল কি না।
      const r = await pool.query(
        `INSERT INTO games
           (slug, name, category, sub_category, provider, provider_game_id, thumbnail_url,
            rtp, has_demo, is_mobile, is_active, last_synced_at, raw_meta)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,NOW(),$12)
         ON CONFLICT (provider, provider_game_id) DO UPDATE SET
           name           = EXCLUDED.name,
           category       = EXCLUDED.category,
           sub_category   = EXCLUDED.sub_category,
           -- an image an admin uploaded by hand is kept; a provider sync never replaces it
           thumbnail_url  = CASE WHEN games.thumbnail_locked THEN games.thumbnail_url
                                 ELSE COALESCE(EXCLUDED.thumbnail_url, games.thumbnail_url) END,
           rtp            = EXCLUDED.rtp,
           has_demo       = EXCLUDED.has_demo,
           is_mobile      = EXCLUDED.is_mobile,
           is_active      = EXCLUDED.is_active,
           last_synced_at = NOW(),
           raw_meta       = EXCLUDED.raw_meta
         RETURNING (xmax = 0) AS inserted`,
        [
          slugFor(adapter.name, g.providerGameId), g.name, g.category, g.subCategory,
          adapter.name, g.providerGameId, thumb, g.rtp, g.hasDemo, g.isMobile, g.isActive,
          g.raw ? JSON.stringify(g.raw) : null
        ]
      );
      if (r.rows[0].inserted) added++; else updated++;
    }

    // এবার আসেনি এমন গেম নিষ্ক্রিয় — মোছা নয়।
    const deactivated = await pool.query(
      `UPDATE games SET is_active = false
        WHERE provider = $1 AND is_active = true AND NOT (provider_game_id = ANY($2::text[]))`,
      [adapter.name, seenIds]
    );
    removed = deactivated.rowCount;

    await pool.query(
      `UPDATE provider_sync_log
          SET finished_at = NOW(), status = 'success',
              games_added = $2, games_updated = $3, games_removed = $4
        WHERE id = $1`,
      [logId, added, updated, removed]
    );
    console.log(`✅ [casinoSync] ${adapter.name}: +${added} নতুন, ${updated} হালনাগাদ, ${removed} নিষ্ক্রিয়`);
    await require('./staticGameThumbs').applyStaticThumbs(adapter.name);
    return { provider: adapter.name, status: 'success', added, updated, removed };
  } catch (err) {
    await pool.query(
      `UPDATE provider_sync_log
          SET finished_at = NOW(), status = 'failed', error_message = $2,
              games_added = $3, games_updated = $4
        WHERE id = $1`,
      [logId, String(err.message).slice(0, 1000), added, updated]
    );
    console.error(`❌ [casinoSync] ${adapter.name} ব্যর্থ:`, err.message);
    require('./gameAlerts').alert('sync_failed', adapter.name, { error: err.message });
    return { provider: adapter.name, status: 'failed', error: err.message, added, updated, removed };
  }
}

/**
 * সব সক্রিয় প্রোভাইডার sync করে।
 * @param {string} [only] শুধু একটা প্রোভাইডার (অ্যাডমিনের "Sync Now")
 */
/**
 * Hide every game of a provider that is switched off (credentials removed or
 * <P>_LOBBY_ENABLED=false). The rows stay (bet history); the next successful sync
 * after the provider is switched back on sets is_active = true again.
 */
async function deactivateProvider(name) {
  const r = await pool.query(
    'UPDATE games SET is_active = false WHERE provider = $1 AND is_active = true',
    [name]
  );
  if (r.rowCount) console.log(`[casinoSync] ${name}: switched off — ${r.rowCount} games hidden`);
  return r.rowCount;
}

async function deactivateDisabledProviders() {
  const enabled = new Set(registry.getEnabledProviders().map((a) => a.name));
  let hidden = 0;
  // only the providers an admin can switch off in /admin/games/providers/setup
  for (const name of ['db-live', 'panda-sports', 'db-esports', 'db-slots', 'scorpio']) {
    if (!enabled.has(name)) hidden += await deactivateProvider(name);
  }
  return hidden;
}

async function syncAll(only) {
  if (!only) {
    try { await deactivateDisabledProviders(); } catch (e) { console.error('[casinoSync] deactivate error:', e.message); }
  }
  let adapters = registry.getEnabledProviders();
  if (only) adapters = adapters.filter(a => a.name === only);

  if (!adapters.length) {
    console.log('[casinoSync] কোনো প্রোভাইডার কনফিগার করা নেই — কিছু করা হয়নি');
    return { skipped: true, results: [] };
  }

  const results = [];
  for (const adapter of adapters) {
    results.push(await syncProvider(adapter));
  }
  return { skipped: false, results };
}

/**
 * "গেম নেই" প্রোভাইডার sync — লবি নিজে থেকে ভরে ওঠার ইঞ্জিন।
 *
 * যে প্রোভাইডার সক্রিয় (credential পুরো) কিন্তু লবিতে তার একটাও চালু গেম নেই —
 * নতুন যোগ হয়েছে, আগের sync ব্যর্থ হয়েছিল (whitelist/নেটওয়ার্ক), বা credential
 * পরে বসানো হয়েছে — শুধু সেগুলো sync হয়। যাদের গেম আছে তাদের পুরো ক্যাটালগ
 * আবার টানা হয় না (সেটা ৬ ঘণ্টার cron-এর কাজ)।
 *
 * তিন জায়গা থেকে ডাকা হয়: বুট, প্রতি ১০ মিনিটের cron, আর ফাঁকা লবি খোলা হলে
 * (routes/games.js, throttled)। একই প্রসেসে একসাথে দুটো চলে না; কখনো throw করে না।
 */
let missingRun = null;
async function syncMissingProviders() {
  if (missingRun) return missingRun;
  missingRun = (async () => {
    const results = [];
    try {
      const adapters = registry.getEnabledProviders();
      if (!adapters.length) return { skipped: true, results };
      const r = await pool.query(
        `SELECT provider FROM games
          WHERE provider = ANY($1::text[]) AND is_active = true AND admin_disabled = false
          GROUP BY provider`,
        [adapters.map(a => a.name)]
      );
      const have = new Set(r.rows.map(x => x.provider));
      const missing = adapters.filter(a => !have.has(a.name));
      if (missing.length) console.log(`[casinoSync] লবিতে গেম নেই: ${missing.map(a => a.name).join(', ')} — sync শুরু`);
      for (const adapter of missing) results.push(await syncProvider(adapter));
      return { skipped: false, results };
    } catch (e) {
      console.error('[casinoSync] missing-provider sync ব্যর্থ (নন-ব্লকিং):', e.message);
      return { skipped: false, results, error: e.message };
    } finally {
      missingRun = null;
    }
  })();
  return missingRun;
}

/**
 * পেজ খোলার সময় ডাকা হয় (হোম, /games)। প্রতি প্রসেসে ৫ মিনিটে একবারের বেশি নয়,
 * ব্যাকগ্রাউন্ডে চলে — পেজ লোড অপেক্ষা করে না। worker/cron বন্ধ বা Render-এর
 * free instance ঘুমিয়ে থাকলেও প্রথম ভিজিটরেই লবি ভরে ওঠে।
 */
const SELF_HEAL_EVERY_MS = 5 * 60 * 1000;
let lastSelfHeal = 0;
function selfHealSoon(now = Date.now()) {
  if (process.env.NODE_ENV === 'test' && process.env.LOBBY_SELF_HEAL !== 'true') return false;
  if (now - lastSelfHeal < SELF_HEAL_EVERY_MS) return false;
  lastSelfHeal = now;
  setImmediate(() => { syncMissingProviders().catch(() => {}); });
  return true;
}

/** বুট-টাইম sync (পুরোনো নাম রাখা হয়েছে) — এখন syncMissingProviders()। */
async function syncNewProvidersOnBoot() {
  await syncMissingProviders();
  await require('./staticGameThumbs').applyStaticThumbs();
}

/** অ্যাডমিন প্যানেলের জন্য শেষ কয়েকটা sync-এর ফলাফল। */
async function recentLogs(limit = 20) {
  const r = await pool.query(
    `SELECT * FROM provider_sync_log ORDER BY started_at DESC LIMIT $1`,
    [Math.min(Math.max(parseInt(limit, 10) || 20, 1), 100)]
  );
  return r.rows;
}

module.exports = { deactivateProvider, deactivateDisabledProviders, syncAll, syncProvider, syncMissingProviders, selfHealSoon, syncNewProvidersOnBoot, recentLogs, slugFor, safeImageUrl };
