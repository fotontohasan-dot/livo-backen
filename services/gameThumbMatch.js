// services/gameThumbMatch.js
// ছবির ফাইলের নাম থেকে কোন গেমের ছবি তা চেনা ("Dragon Tiger.png", "龙虎.jpg", "type-2006.webp"), আর ছবির মাপ পড়া।
// হিসাব Rust-এ: native/src/game_match.rs, চীনা নাম: native/data/game_names_cn.json
// হুবহু মিল আগে, তারপর সবচেয়ে লম্বা আংশিক মিল; দুই গেম সমান হলে কোনোটাই নয় (অনুমান করা হয় না)।
const { call, callBytes } = require('../utils/rustCore');

const { DB_LIVE_CN } = call('game_constants');

const str = (v) => String(v || '');
const gameKeys = (g) => ({ name: str(g.name), slug: str(g.slug), provider: String(g.provider), provider_game_id: str(g.provider_game_id) });

const normalize = (s) => call('game_normalize', str(s));
const stripCopyNumber = (s) => call('game_strip_copy_number', str(s));
const keysFor = (g) => call('game_keys_for', gameKeys(g));

/**
 * @param {string} fileName
 * @param {Array<{id,name,slug,provider,provider_game_id}>} games
 * @returns {{ game: object|null, reason: 'exact'|'partial'|'none'|'ambiguous' }}
 */
function matchGame(fileName, games) {
  const { index, reason } = call('game_match', { fileName: str(fileName), games: games.map(gameKeys) });
  return { game: index === null ? null : games[index], reason };
}

/** PNG, JPEG, GIF বা WebP বাইট থেকে { w, h }; চেনা না গেলে null */
const imageSize = (b) => (b && b.length ? callBytes('image_size', b) : null);

module.exports = { normalize, stripCopyNumber, keysFor, matchGame, imageSize, DB_LIVE_CN };
