// utils/liveCardParser.js
// লাইভ ক্যাসিনোর cardInfo → কার্ড, হাত ও বিজয়ী। হিসাব Rust-এ: native/src/live_cards.rs, টেবিল: native/data/live_cards.json
//
//   parseResult('dragon_tiger', '10;12') → { kind, raw, hands: [...], winner: 'tiger', summary }
//
// প্রোভাইডারের ভুল ডেটায় throw করে না: { kind, raw, error } ফেরত দেয়, যাতে একটা ভাঙা লেখা পুরো sync আটকে না দেয়।
const { call } = require('./rustCore');

const { SUITS, RANK_LABELS, PAI_GOW_PATTERNS, PAI_GOW_TILES, GAME_TYPE_IDS, GAME_TYPE_NAMES, BLACKJACK_BET_POINTS } = call('live_constants');

const decodeCards = (list) => call('live_decode_cards', list.map(String));
const decodeCard = (code) => decodeCards([code])[0];
const evaluateBull = (cards) => call('live_evaluate_bull', cards.map((c) => c.code));
const describePaiGowPattern = (id) => call('live_describe_pai_gow', id ?? null);

/** বাজির রেকর্ড থেকে পার্সার ঠিক করে। LIVE_GAME_TYPE_MAP (JSON {"gameTypeId":"kind"}) আগে গণ্য হয়। */
function resolveGameKind({ gameTypeId, gameTypeName } = {}) {
  return call('live_resolve_kind', {
    gameTypeId: gameTypeId === undefined || gameTypeId === null ? null : String(gameTypeId),
    gameTypeName: String(gameTypeName || ''),
    overrides: process.env.LIVE_GAME_TYPE_MAP || '{}'
  });
}

/**
 * @param {string} kind   resolveGameKind-এর ফল
 * @param {string} raw    cardInfo
 * @param {object} extra  যেমন { blackjackResultMap, patterns, text, points }
 */
function parseResult(kind, raw, extra = {}) {
  if (raw === null || raw === undefined || String(raw).trim() === '') return { kind, raw: raw ?? null, empty: true };
  try {
    return call('live_parse_result', { kind, raw: String(raw), extra });
  } catch (err) {
    return { kind, raw: String(raw), error: err.message };
  }
}

module.exports = {
  decodeCard, decodeCards, evaluateBull, parseResult, resolveGameKind, describePaiGowPattern,
  SUITS, RANK_LABELS, PAI_GOW_PATTERNS, PAI_GOW_TILES, GAME_TYPE_IDS, GAME_TYPE_NAMES, BLACKJACK_BET_POINTS
};
