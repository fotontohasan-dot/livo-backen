'use strict';
// services/gameLaunchStatus.js
// ---------------------------------------------------------------------------
// Does a game open? One row per game in game_launch_status with the LAST launch result:
//   • every real player launch (routes/games.js)           source 'launch'
//   • the admin "check popular games" run (checkPopular)   source 'check'
// The home page's popular row (services/homeCasino.js) shows only games whose last result is ok,
// so a game that stops opening drops out on its own at the next failed launch.
//
// POPULAR: games that are popular in Bangladesh (JILI, PG Soft, Spribe, Pragmatic Play and more, round-robin by studio),
// matched by name against our catalogue. HOME_POPULAR_GAMES (comma separated names) replaces it.
// ---------------------------------------------------------------------------

const { pool } = require('../db');

// স্টুডিও অনুযায়ী জনপ্রিয় গেম। সারিতে একই স্টুডিওর গেম একটানা না এসে পালা করে আসে (round-robin),
// যাতে প্রথম ২৪টায় সব বড় স্টুডিওর গেম থাকে (মালিকের নির্দেশ, ১৮ ডিসেম্বর: JILI থাকবে, সাথে অন্যরাও)।
const POPULAR_BY_STUDIO = [
  // JILI
  ['Super Ace', 'Fortune Gems', 'Boxing King', 'Money Coming', 'Golden Empire', 'Fortune Gems 2', 'Crazy777', 'Mega Ace',
    'Super Ace Deluxe', 'Fortune Gems 3', 'Fortune King Jackpot', 'Charge Buffalo', 'Wild Ace', 'Money Coming Expanded Bets',
    'Super Elements', 'Magic Ace Wild Lock', 'Circus Joker 4096', 'Lucky Coming', 'Pharaoh Treasure', 'Golden Bank',
    'Ali Baba', 'Agent Ace', 'Jackpot Fishing', 'Happy Fishing'],
  // PG Soft
  ['Fortune Tiger', 'Mahjong Ways 2', 'Lucky Neko', 'Treasures of Aztec', 'Fortune Rabbit', 'Wild Bandito', 'Mahjong Ways',
    'Fortune Ox', 'Ganesha Gold', 'Fortune Dragon', 'Wild Bounty Showdown', 'Fortune Mouse', 'Caishen Wins', 'Dragon Hatch',
    'Ways of the Qilin', 'Midas Fortune', 'Leprechaun Riches', 'Dreams of Macau', 'Double Fortune', 'Fortune Gods',
    'Lucky Piggy', 'Asgardian Rising', 'Cocktail Nights', 'Queen of Bounty'],
  // Spribe
  ['Aviator', 'Mines', 'Plinko', 'Goal', 'Dice', 'Hi Lo', 'Keno'],
  // Pragmatic Play
  ['Gates of Olympus', 'Sweet Bonanza', 'Starlight Princess', 'Sugar Rush', 'Gates of Olympus 1000', 'Sweet Bonanza 1000',
    'The Dog House', 'Big Bass Bonanza', 'Starlight Princess 1000', 'Sugar Rush 1000', 'Wild West Gold', 'Wolf Gold',
    'Great Rhino', 'Fruit Party', 'Gems Bonanza', 'Big Bass Splash', 'Aztec Gems', 'Mahjong Wins', 'The Dog House Megaways',
    'Madame Destiny Megaways', 'Buffalo King Megaways'],
  // Habanero, Hacksaw, Nolimit City, BGaming, Amusnet, CQ9
  ['Hot Hot Fruit', 'Koi Gate', 'Wealth Inn', 'Fortune Dogs', 'Lucky Fortune Cat'],
  ['Wanted Dead or a Wild', 'Chaos Crew', 'Le Bandit', 'Hand of Anubis', 'RIP City'],
  ['Mental', 'San Quentin xWays', 'Tombstone RIP', 'Fire in the Hole xBomb'],
  ['Elvis Frog in Vegas', 'Aztec Magic', 'Lucky Lady Moon'],
  ['40 Super Hot', '20 Super Hot', 'Shining Crown', 'Burning Hot'],
  ['Jump High', 'Fa Cai Shen']
];

/** পালা করে সাজানো: প্রতি স্টুডিওর ১ম, তারপর ২য় … (খালি হয়ে গেলে সেই স্টুডিও বাদ) */
function roundRobin(groups) {
  const out = [];
  for (let i = 0; groups.some((g) => i < g.length); i++) groups.forEach((g) => { if (i < g.length) out.push(g[i]); });
  return out;
}

const DEFAULT_POPULAR = roundRobin(POPULAR_BY_STUDIO);

/** "Super Ace" / "SuperAce" / "super-ace" → "superace" */
const normName = (s) => String(s || '').toLowerCase().replace(/[^a-z0-9]+/g, '');

function popularNames(env = process.env) {
  const own = String(env.HOME_POPULAR_GAMES || '').split(',').map((x) => x.trim()).filter(Boolean);
  return own.length ? own : DEFAULT_POPULAR;
}

/** Save the last launch result for a game. Never throws (a launch must not fail because of this). */
async function record(provider, providerGameId, ok, { error = null, source = 'launch' } = {}) {
  if (!provider || !providerGameId) return;
  try {
    await pool.query(
      `INSERT INTO game_launch_status (provider, provider_game_id, ok, error, source, checked_at)
       VALUES ($1, $2, $3, $4, $5, NOW())
       ON CONFLICT (provider, provider_game_id)
       DO UPDATE SET ok = EXCLUDED.ok, error = EXCLUDED.error, source = EXCLUDED.source, checked_at = NOW()`,
      [String(provider), String(providerGameId), !!ok, error ? String(error).slice(0, 300) : null, source]
    );
  } catch (e) {
    console.warn(JSON.stringify({ svc: 'game-launch-status', warn: 'record_failed', error: e.message }));
  }
}

/**
 * Catalogue games whose name is on the popular list, in list order (one per name and studio).
 * @returns {Promise<Array<{id,name,provider,provider_game_id,studio,rank,ok,error,checked_at}>>}
 */
async function popularGames({ providers = ['scorpio'] } = {}) {
  const names = popularNames();
  const rank = new Map();
  names.forEach((n, i) => { const k = normName(n); if (k && !rank.has(k)) rank.set(k, i); });
  const r = await pool.query(
    `SELECT g.id, g.name, g.provider, g.provider_game_id, g.sub_category AS studio,
            s.ok, s.error, s.checked_at
       FROM games g
       LEFT JOIN game_launch_status s ON s.provider = g.provider AND s.provider_game_id = g.provider_game_id
      WHERE g.is_active = true AND g.admin_disabled = false
        AND g.provider = ANY($1::text[]) AND g.provider_game_id IS NOT NULL`,
    [providers]
  );
  const seen = new Set();
  return r.rows
    .map((g) => ({ ...g, rank: rank.get(normName(g.name)) }))
    .filter((g) => g.rank !== undefined)
    .sort((a, b) => a.rank - b.rank || String(a.studio || '').localeCompare(String(b.studio || '')) || a.id - b.id)
    .filter((g) => { const k = `${normName(g.name)}|${g.studio || ''}`; if (seen.has(k)) return false; seen.add(k); return true; });
}

/**
 * Admin check: ask Scorpio for a launch URL for every popular game (as the admin's own player).
 * No money moves; one request at a time so the free server is not loaded.
 * @returns {Promise<{ checked:number, ok:number, failed:Array<{name,studio,error}> }>}
 */
async function checkPopular(adminUserId, { api = require('./scorpio/api'), config = require('./scorpio/config'), pauseMs = 150 } = {}) {
  const c = config.readConfig();
  if (!config.isConfigured(c)) throw new Error('Scorpio is not configured');
  const { parseGameId } = require('./casinoProviders/scorpio');
  try { await api.createPlayer(adminUserId, { c }); } catch (_) { /* already linked */ }
  const games = await popularGames();
  const failed = [];
  let ok = 0;
  for (const g of games) {
    const ids = parseGameId(g.provider_game_id);
    try {
      if (!ids) throw new Error('bad game id');
      await api.launchGame(adminUserId, { ...ids, lang: 'en' }, { c });
      await record(g.provider, g.provider_game_id, true, { source: 'check' });
      ok += 1;
    } catch (e) {
      const error = e.providerMessage || e.message || 'failed';
      await record(g.provider, g.provider_game_id, false, { error, source: 'check' });
      failed.push({ name: g.name, studio: g.studio, error });
    }
    if (pauseMs) await new Promise((r) => setTimeout(r, pauseMs));
  }
  return { checked: games.length, ok, failed };
}

module.exports = {
  roundRobin, record, popularGames, checkPopular, popularNames, normName, DEFAULT_POPULAR };
