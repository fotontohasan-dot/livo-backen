// services/gameThumbMatch.js
// Bulk game images: work out which game an image belongs to from its file name.
//
// The provider sends images named after the game (English or Chinese, sometimes with the
// game id), e.g. "Dragon Tiger.png", "龙虎.jpg", "2006.png", "type-2006.webp". We compare a
// normalised file name with each game's name, slug and provider game id (plus Chinese names
// of DB Live game types). An exact match wins; otherwise the longest key the file name
// contains, or that contains the file name. Two games tied → no match (never guess).

// DB Live game types (docs §6.4) — Chinese names as the provider writes them
const DB_LIVE_CN = {
  2001: ['经典百家乐', '百家乐'], 2002: ['极速百家乐'], 2003: ['咪牌百家乐'], 2004: ['vip百家乐', '包桌百家乐'],
  2005: ['共咪百家乐'], 2006: ['龙虎'], 2007: ['轮盘'], 2008: ['骰宝'], 2009: ['牛牛'], 2010: ['炸金花'],
  2011: ['三公'], 2013: ['多台'], 2014: ['高额百家乐'], 2016: ['保险百家乐'], 2019: ['德州扑克'], 2020: ['番摊'],
  2021: ['21点', '二十一点'], 2022: ['色碟'], 2023: ['温州牌九', '牌九'], 2025: ['安达巴哈'], 2026: ['印度炸金花'],
  2030: ['主播百家乐'], 2034: ['闪电百家乐'], 2037: ['赌场德州'], 2038: ['电投百家乐'], 2039: ['幸运轮盘']
};

/** lower-case, no extension, no folder, only letters/digits (any script) */
function normalize(s) {
  let t = String(s || '');
  t = t.split(/[\\/]/).pop();
  t = t.replace(/\.[a-z0-9]{2,5}$/i, '');
  try { t = t.normalize('NFKC'); } catch (_) { /* old runtimes */ }
  return t.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '');
}

/** every name a game can be recognised by */
function keysFor(g) {
  const keys = new Set();
  const add = (v) => { const n = normalize(v); if (n.length >= 2) keys.add(n); };
  add(g.name);
  add(g.slug);
  const pid = String(g.provider_game_id || '');
  if (pid && pid !== 'lobby') {
    add(pid);
    const bare = pid.replace(/^(type|table)-/, '');
    add(bare);
    if (g.provider === 'db-live' && /^type-\d+$/.test(pid)) (DB_LIVE_CN[bare] || []).forEach(add);
  }
  if (pid === 'lobby') { add(`${g.provider} lobby`); add('lobby'); add('大厅'); }
  return [...keys];
}

/**
 * @param {string} fileName
 * @param {Array<{id,name,slug,provider,provider_game_id}>} games
 * @returns {{ game: object|null, reason: 'exact'|'partial'|'none'|'ambiguous' }}
 */
function matchGame(fileName, games) {
  const f = normalize(fileName);
  if (!f) return { game: null, reason: 'none' };
  const exact = games.filter((g) => keysFor(g).includes(f));
  if (exact.length === 1) return { game: exact[0], reason: 'exact' };
  if (exact.length > 1) return { game: null, reason: 'ambiguous' };

  // partial: the longest key wins; a tie between games is refused. Pure numbers must match
  // exactly ("1" must not hit every id with a 1 in it).
  let best = 0;
  let hits = [];
  for (const g of games) {
    let len = 0;
    for (const k of keysFor(g)) {
      if (/^\d+$/.test(k) || k.length < 3) continue;
      if (f.includes(k) || (f.length >= 3 && k.includes(f))) len = Math.max(len, Math.min(k.length, f.length));
    }
    if (!len) continue;
    if (len > best) { best = len; hits = [g]; } else if (len === best) hits.push(g);
  }
  if (hits.length === 1) return { game: hits[0], reason: 'partial' };
  return { game: null, reason: hits.length ? 'ambiguous' : 'none' };
}

module.exports = { normalize, keysFor, matchGame, DB_LIVE_CN };
