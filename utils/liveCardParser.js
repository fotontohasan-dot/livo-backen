// utils/liveCardParser.js
// ---------------------------------------------------------------------------
// Decodes the raw `cardInfo` / result strings of the Live Client Dock API bet
// history into UI-ready cards, hand values and winners.
//
//   const { parseResult, resolveGameKind } = require('./liveCardParser');
//   parseResult('dragon_tiger', '10;12')
//   → { kind, hands: [{ owner:'dragon', cards:[…] }, …], winner: 'tiger', summary: 'Tiger wins (4♠ vs 3♥)' }
//
// Pure functions, no I/O. Never throws on bad provider data: returns
// { kind, raw, error } instead so a malformed string can't break a sync batch.
//
// Standard 52-card formula (cardNumber 0..51):
//   rank = floor(cardNumber / 4) + 1     1=A … 11=J 12=Q 13=K
//   suit = cardNumber % 4                0=♦ 1=♣ 2=♥ 3=♠
// The Lightning mapping (1=♣ 2=♥ 3=♠ 4=♦) is the same table with 4 ≡ 0, so
// `code % 4` decodes both.
// ---------------------------------------------------------------------------

const SUITS = [
  { key: 'diamonds', symbol: '♦', zh: '方块', color: 'red' },
  { key: 'clubs', symbol: '♣', zh: '梅花', color: 'black' },
  { key: 'hearts', symbol: '♥', zh: '红桃', color: 'red' },
  { key: 'spades', symbol: '♠', zh: '黑桃', color: 'black' }
];
const RANK_LABELS = [null, 'A', '2', '3', '4', '5', '6', '7', '8', '9', '10', 'J', 'Q', 'K'];

// ==================== low-level helpers ====================

const toInt = (v) => {
  const s = String(v).trim();
  return /^-?\d+$/.test(s) ? Number(s) : NaN;
};
const splitSeg = (raw, sep = ';') => String(raw).split(sep).map((s) => s.trim());
const ints = (seg, sep = ':') => (seg === '' || seg === undefined ? [] : String(seg).split(sep).map(toInt).filter((n) => Number.isFinite(n)));

/** One card from a 0..51 code. */
function decodeCard(code) {
  const n = toInt(code);
  if (!Number.isFinite(n) || n < 0 || n > 51) return { code: n, valid: false, label: '?' };
  const rank = Math.floor(n / 4) + 1;
  const suit = SUITS[n % 4];
  return {
    code: n, valid: true, rank, rankLabel: RANK_LABELS[rank],
    suit: suit.key, suitSymbol: suit.symbol, suitZh: suit.zh, color: suit.color,
    label: `${RANK_LABELS[rank]}${suit.symbol}`
  };
}
const decodeCards = (list) => list.map(decodeCard);
const labels = (cards) => cards.map((c) => c.label).join(' ');

// ---- point systems ----
const baccaratValue = (c) => (c.rank >= 10 ? 0 : c.rank);
const tenValue = (c) => Math.min(c.rank, 10);              // Niu Niu / Bull / 三公 base value
const highRank = (c) => (c.rank === 1 ? 14 : c.rank);       // A high (poker family)

// ==================== hand evaluators ====================

function baccaratPoints(cards) {
  return cards.reduce((s, c) => s + baccaratValue(c), 0) % 10;
}

/** Niu Niu / Bull Fight: 3 cards summing to a multiple of 10 make a "bull". */
function evaluateBull(cards) {
  const v = cards.map(tenValue);
  const maxCard = Math.max(...cards.map((c) => c.code));
  if (cards.length !== 5) return { niu: 0, label: '—', maxCard };
  for (let i = 0; i < 5; i++) {
    for (let j = i + 1; j < 5; j++) {
      for (let k = j + 1; k < 5; k++) {
        if ((v[i] + v[j] + v[k]) % 10 === 0) {
          const rest = v.reduce((s, x, idx) => (idx === i || idx === j || idx === k ? s : s + x), 0) % 10;
          const niu = rest === 0 ? 10 : rest;
          return { niu, label: niu === 10 ? '牛牛 (Bull Bull)' : `牛${niu} (Bull ${niu})`, maxCard };
        }
      }
    }
  }
  return { niu: 0, label: '无牛 (No Bull)', maxCard };
}
/** >0 → a wins. Tie-break on highest single card (rank, then suit ♠>♥>♣>♦ = code). */
const compareBull = (a, b) => (a.niu !== b.niu ? a.niu - b.niu : a.maxCard - b.maxCard);

/** 三公 Three Cards (simplified standard ranking): 炸弹 > 三公 > points (more face cards break ties). */
function evaluateThreeCards(cards) {
  const faces = cards.filter((c) => c.rank >= 11).length;
  const points = cards.reduce((s, c) => s + (c.rank >= 10 ? 0 : c.rank), 0) % 10;
  const trips = cards.length === 3 && cards.every((c) => c.rank === cards[0].rank);
  const maxCard = Math.max(...cards.map((c) => c.code));
  if (trips) return { tier: 3, points, faces, maxCard, label: `炸弹 (Three ${cards[0].rankLabel})` };
  if (faces === 3) return { tier: 2, points, faces, maxCard, label: '三公 (Three Faces)' };
  return { tier: 1, points, faces, maxCard, label: `${points}点 (${points} points)` };
}
const compareThreeCards = (a, b) => (a.tier - b.tier) || (a.points - b.points) || (a.faces - b.faces) || (a.maxCard - b.maxCard);

/** 炸金花 Golden Flower / Teen Patti 3-card ranking. */
const GF_TYPES = { 6: '豹子 (Trio)', 5: '顺金 (Straight Flush)', 4: '金花 (Flush)', 3: '顺子 (Straight)', 2: '对子 (Pair)', 1: '单张 (High Card)' };
function evaluateThreeCardPoker(cards) {
  const r = cards.map(highRank).sort((a, b) => b - a);
  const flush = cards.every((c) => c.suit === cards[0].suit);
  let straightHigh = 0;
  if (r[0] - r[1] === 1 && r[1] - r[2] === 1) straightHigh = r[0];
  else if (r[0] === 14 && r[1] === 3 && r[2] === 2) straightHigh = 3; // A-2-3
  let type; let kickers;
  if (r[0] === r[1] && r[1] === r[2]) { type = 6; kickers = [r[0]]; }
  else if (straightHigh && flush) { type = 5; kickers = [straightHigh]; }
  else if (flush) { type = 4; kickers = r; }
  else if (straightHigh) { type = 3; kickers = [straightHigh]; }
  else if (r[0] === r[1] || r[1] === r[2]) { type = 2; const p = r[1]; kickers = [p, r[0] === p ? r[2] : r[0]]; }
  else { type = 1; kickers = r; }
  return { type, kickers, label: GF_TYPES[type] };
}
function compareRanked(a, b) {
  if (a.type !== b.type) return a.type - b.type;
  for (let i = 0; i < Math.max(a.kickers.length, b.kickers.length); i++) {
    const d = (a.kickers[i] || 0) - (b.kickers[i] || 0);
    if (d) return d;
  }
  return 0;
}
/** best 3-card hand out of n cards (Teen Patti variants deal more than 3) */
function bestThreeOf(cards) {
  if (cards.length <= 3) return evaluateThreeCardPoker(cards);
  let best = null;
  for (let i = 0; i < cards.length; i++) for (let j = i + 1; j < cards.length; j++) for (let k = j + 1; k < cards.length; k++) {
    const e = evaluateThreeCardPoker([cards[i], cards[j], cards[k]]);
    if (!best || compareRanked(e, best) > 0) best = e;
  }
  return best;
}

/** Texas Hold'em: best 5 of up to 7. */
const POKER_TYPES = { 9: 'Straight Flush', 8: 'Four of a Kind', 7: 'Full House', 6: 'Flush', 5: 'Straight', 4: 'Three of a Kind', 3: 'Two Pair', 2: 'One Pair', 1: 'High Card' };
function evaluateFive(cards) {
  const r = cards.map(highRank).sort((a, b) => b - a);
  const flush = cards.every((c) => c.suit === cards[0].suit);
  const uniq = [...new Set(r)];
  let straightHigh = 0;
  if (uniq.length === 5 && r[0] - r[4] === 4) straightHigh = r[0];
  if (uniq.length === 5 && r[0] === 14 && r[1] === 5 && r[4] === 2) straightHigh = 5; // wheel
  const counts = {};
  r.forEach((x) => { counts[x] = (counts[x] || 0) + 1; });
  const groups = Object.entries(counts).map(([k, c]) => [Number(k), c]).sort((a, b) => b[1] - a[1] || b[0] - a[0]);
  const byGroup = groups.map((g) => g[0]);
  let type; let kickers;
  if (straightHigh && flush) { type = 9; kickers = [straightHigh]; }
  else if (groups[0][1] === 4) { type = 8; kickers = byGroup; }
  else if (groups[0][1] === 3 && groups[1][1] === 2) { type = 7; kickers = byGroup; }
  else if (flush) { type = 6; kickers = r; }
  else if (straightHigh) { type = 5; kickers = [straightHigh]; }
  else if (groups[0][1] === 3) { type = 4; kickers = byGroup; }
  else if (groups[0][1] === 2 && groups[1][1] === 2) { type = 3; kickers = byGroup; }
  else if (groups[0][1] === 2) { type = 2; kickers = byGroup; }
  else { type = 1; kickers = r; }
  return { type, kickers, label: POKER_TYPES[type] };
}
function bestPokerHand(cards) {
  if (cards.length < 5) return null;
  let best = null;
  const n = cards.length;
  for (let a = 0; a < n; a++) for (let b = a + 1; b < n; b++) for (let c = b + 1; c < n; c++) for (let d = c + 1; d < n; d++) for (let e = d + 1; e < n; e++) {
    const h = evaluateFive([cards[a], cards[b], cards[c], cards[d], cards[e]]);
    if (!best || compareRanked(h, best) > 0) best = { ...h, cards: [cards[a], cards[b], cards[c], cards[d], cards[e]].map((x) => x.label) };
  }
  return best;
}

/** Blackjack total (aces soft when possible). */
function blackjackTotal(cards) {
  let total = 0; let aces = 0;
  cards.forEach((c) => { if (c.rank === 1) { aces++; total += 11; } else total += Math.min(c.rank, 10); });
  while (total > 21 && aces > 0) { total -= 10; aces--; }
  return {
    total,
    soft: aces > 0 && total <= 21,
    bust: total > 21,
    blackjack: cards.length === 2 && total === 21
  };
}

// ==================== game parsers ====================

const winnerLabel = (cmp, a, b, tie = 'tie') => (cmp > 0 ? a : cmp < 0 ? b : tie);

function parseBaccarat(raw) {
  const [b, p] = splitSeg(raw);
  const banker = decodeCards(ints(b)); const player = decodeCards(ints(p));
  const bp = baccaratPoints(banker); const pp = baccaratPoints(player);
  const winner = winnerLabel(bp - pp, 'banker', 'player');
  return {
    hands: [
      { owner: 'banker', ownerCode: 0, ownerZh: '庄', cards: banker, points: bp },
      { owner: 'player', ownerCode: 1, ownerZh: '闲', cards: player, points: pp }
    ],
    winner,
    pairs: { banker: banker.length >= 2 && banker[0].rank === banker[1].rank, player: player.length >= 2 && player[0].rank === player[1].rank },
    summary: `${winner === 'tie' ? 'Tie' : winner === 'banker' ? 'Banker wins' : 'Player wins'} (${bp} vs ${pp})`
  };
}

/** §6.9 保险百家乐 "1:2:3;4:5:6|1|1|1:2:3;4:5:6": cards | result 1 banker 2 player 3 tie | insurance | cards when insurance triggered */
function parseInsuranceBaccarat(raw) {
  const [cards = '', result = '', insurance = '', insuranceCards = ''] = String(raw).split('|');
  const base = parseBaccarat(cards);
  const resultCode = toInt(result);
  const ins = toInt(insurance);
  return {
    ...base,
    winner: resultCode === 1 ? 'banker' : resultCode === 2 ? 'player' : resultCode === 3 ? 'tie' : base.winner,
    insurance: Number.isFinite(ins) ? {
      code: ins,
      // banker-insurance bet: 1 win, 2 lose, 3 tie; player-insurance bet: 1 lose, 2 win, 3 tie
      bankerInsurance: ins === 1 ? 'win' : ins === 2 ? 'lose' : 'tie',
      playerInsurance: ins === 1 ? 'lose' : ins === 2 ? 'win' : 'tie',
      triggeredCards: insuranceCards ? parseBaccarat(insuranceCards).hands : null
    } : null
  };
}

function parseDragonTiger(raw) {
  const [d, t] = splitSeg(raw);
  const dragon = decodeCard(d); const tiger = decodeCard(t);
  const winner = winnerLabel(dragon.rank - tiger.rank, 'dragon', 'tiger');
  return {
    hands: [
      { owner: 'dragon', ownerCode: 0, ownerZh: '龙', cards: [dragon] },
      { owner: 'tiger', ownerCode: 1, ownerZh: '虎', cards: [tiger] }
    ],
    winner,
    summary: `${winner === 'tie' ? 'Tie' : winner === 'dragon' ? 'Dragon wins' : 'Tiger wins'} (${dragon.label} vs ${tiger.label})`
  };
}

const NIU_OWNERS = [
  { owner: 'first_card', zh: '头牌' }, { owner: 'banker', zh: '庄' },
  { owner: 'player1', zh: '闲1' }, { owner: 'player2', zh: '闲2' }, { owner: 'player3', zh: '闲3' }
];

/** Niu Niu & 三公 share the 5-segment layout: first card ; banker ; player1..3 */
function parseNiuNiuFamily(raw, variant) {
  const segs = splitSeg(raw);
  const evalFn = variant === 'three_cards' ? evaluateThreeCards : evaluateBull;
  const cmpFn = variant === 'three_cards' ? compareThreeCards : compareBull;
  const hands = segs.map((seg, i) => {
    const meta = NIU_OWNERS[i] || { owner: `extra${i}`, zh: '' };
    const cards = decodeCards(ints(seg));
    const h = { owner: meta.owner, ownerCode: i, ownerZh: meta.zh, cards };
    if (i > 0 && cards.length) h.hand = evalFn(cards);
    return h;
  });
  const banker = hands[1];
  const results = {};
  if (banker && banker.hand) {
    hands.slice(2).forEach((h) => {
      if (h.hand) results[h.owner] = cmpFn(h.hand, banker.hand) > 0 ? 'win' : 'lose'; // banker takes ties
    });
  }
  return {
    hands,
    playerResults: results,
    winner: null,
    summary: Object.entries(results).map(([k, v]) => `${k} ${v}`).join(', ') || null
  };
}

const ROULETTE_RED = new Set([1, 3, 5, 7, 9, 12, 14, 16, 18, 19, 21, 23, 25, 27, 30, 32, 34, 36]);
function parseRoulette(raw) {
  const n = toInt(String(raw).split(/[;:]/)[0]);
  if (!Number.isFinite(n) || n < 0 || n > 36) throw new Error('roulette number out of range');
  const zero = n === 0;
  return {
    number: n,
    color: zero ? 'green' : ROULETTE_RED.has(n) ? 'red' : 'black',
    parity: zero ? null : n % 2 ? 'odd' : 'even',
    range: zero ? null : n <= 18 ? 'low' : 'high',
    dozen: zero ? null : Math.ceil(n / 12),
    column: zero ? null : ((n - 1) % 3) + 1,
    winner: String(n),
    summary: `${n} ${zero ? 'green' : ROULETTE_RED.has(n) ? 'red' : 'black'}`
  };
}

function parseSicBo(raw) {
  const dice = ints(String(raw).replace(/;/g, ':'));
  if (dice.length !== 3 || dice.some((d) => d < 1 || d > 6)) throw new Error('sic bo expects 3 dice 1..6');
  const sum = dice[0] + dice[1] + dice[2];
  const triple = dice[0] === dice[1] && dice[1] === dice[2];
  const counts = {}; dice.forEach((d) => { counts[d] = (counts[d] || 0) + 1; });
  return {
    dice, sum, triple,
    doubles: Object.keys(counts).filter((k) => counts[k] >= 2).map(Number),
    bigSmall: triple ? null : sum >= 11 ? 'big' : 'small',   // triples lose big/small
    oddEven: triple ? null : sum % 2 ? 'odd' : 'even',
    winner: triple ? `triple_${dice[0]}` : sum >= 11 ? 'big' : 'small',
    summary: `${dice.join('-')} = ${sum}${triple ? ' (triple)' : sum >= 11 ? ' big' : ' small'}`
  };
}

function parseBlackjack(raw) {
  const [b, p] = splitSeg(raw);
  const banker = decodeCards(ints(b)); const player = decodeCards(ints(p));
  const bt = blackjackTotal(banker); const pt = blackjackTotal(player);
  let winner;
  if (pt.bust) winner = 'banker';
  else if (bt.bust) winner = 'player';
  else if (pt.blackjack && !bt.blackjack) winner = 'player';
  else if (bt.blackjack && !pt.blackjack) winner = 'banker';
  else winner = winnerLabel(pt.total - bt.total, 'player', 'banker', 'push');
  return {
    hands: [
      { owner: 'banker', ownerCode: 0, ownerZh: '庄', cards: banker, ...bt },
      { owner: 'player', ownerCode: 1, ownerZh: '闲', cards: player, ...pt }
    ],
    winner,
    summary: `${winner} (player ${pt.total}${pt.bust ? ' bust' : ''} vs banker ${bt.total}${bt.bust ? ' bust' : ''})`
  };
}

// §6.5.1 "21点" bet points (seat 1,2,3,5,6,7,8 — there is no seat 4)
const BLACKJACK_BET_POINTS = {};
(() => {
  const seats = [1, 2, 3, 5, 6, 7, 8];
  const add = (base, type, name, perSeat) => seats.forEach((seat, i) => { BLACKJACK_BET_POINTS[String(base + i)] = { type, name: name.replace('{s}', seat), seat }; });
  add(4247, 'base_right', '闲{s}_右_底注'); add(4254, 'base_left', '闲{s}_左_底注');
  add(4301, 'double_right', '闲{s}_右_加倍'); add(4308, 'double_left', '闲{s}_左_加倍');
  add(4401, '21+3', '闲{s}_21+3'); add(4501, 'perfect_pair', '闲{s}_完美对子');
  add(4601, 'insurance', '闲{s}_保险'); add(4701, 'side_bet', '闲{s}_旁注');
})();

/**
 * New Blackjack: "banker;seat1;…;seat8", split hands joined with '&' (left&right).
 * blackjackResultMap (object or JSON string): values ending in 1 = win, 0 = lose,
 * keyed by seat/bet type (21, 21+3, 对子 pair, 保险 insurance).
 */
function parseNewBlackjack(raw, extra = {}) {
  const segs = splitSeg(raw);
  const banker = decodeCards(ints(segs[0]));
  const bt = blackjackTotal(banker);
  const seats = segs.slice(1).map((seg, i) => {
    if (!seg) return { seat: i + 1, empty: true, hands: [] };
    const hands = seg.split('&').map((h, hi) => {
      const cards = decodeCards(ints(h));
      const t = blackjackTotal(cards);
      let result;
      if (t.bust) result = 'lose';
      else if (bt.bust) result = 'win';
      else if (t.blackjack && !bt.blackjack) result = 'win';
      else if (bt.blackjack && !t.blackjack) result = 'lose';
      else result = t.total > bt.total ? 'win' : t.total < bt.total ? 'lose' : 'push';
      return { hand: seg.includes('&') ? (hi === 0 ? 'left' : 'right') : 'main', handZh: seg.includes('&') ? (hi === 0 ? '左手' : '右手') : '', cards, ...t, result };
    });
    return { seat: i + 1, hands };
  });

  // §6.9 blackjackResultMap: { "<betPointId>": "<banker cards>;<player cards>;<seat>-<hand>[;<insurance 1 win|0 lose>]" }
  //   hand: 1 = right hand, 2 = left hand (split). betPointId per §6.5.1 "21点".
  let resultMap = extra.blackjackResultMap;
  if (typeof resultMap === 'string') { try { resultMap = JSON.parse(resultMap); } catch (_) { resultMap = null; } }
  const sideBets = {};
  if (resultMap && typeof resultMap === 'object') {
    for (const [key, val] of Object.entries(resultMap)) {
      const parts = String(val).split(';');
      const [seat, hand] = String(parts[2] || '').split('-').map((x) => Number(x));
      const bankerCards = decodeCards(ints(parts[0] || ''));
      const playerCards = decodeCards(ints(parts[1] || ''));
      const betType = BLACKJACK_BET_POINTS[key] || null;
      const entry = {
        betPointId: key,
        betType: betType ? betType.type : (/21\+3/.test(key) ? '21+3' : /对子|pair/i.test(key) ? 'pair' : /保险|insur/i.test(key) ? 'insurance' : /21/.test(key) ? '21' : key),
        betName: betType ? betType.name : null,
        seat: Number.isFinite(seat) ? seat : null,
        hand: hand === 2 ? 'left' : hand === 1 ? 'right' : null,
        bankerCards, playerCards,
        bankerTotal: bankerCards.length ? blackjackTotal(bankerCards).total : null,
        playerTotal: playerCards.length ? blackjackTotal(playerCards).total : null,
        value: val
      };
      if (parts[3] !== undefined && parts[3] !== '') entry.result = parts[3] === '1' ? 'win' : parts[3] === '0' ? 'lose' : 'unknown';
      else {
        const s = String(val);
        if (/[;-][01]$/.test(s) && !parts[2]) entry.result = s.endsWith('1') ? 'win' : 'lose';
      }
      sideBets[key] = entry;
    }
  }
  return {
    hands: [{ owner: 'banker', ownerCode: 0, ownerZh: '庄', cards: banker, ...bt }],
    seats,
    sideBets,
    winner: null,
    summary: `banker ${bt.total}${bt.bust ? ' bust' : ''}`
  };
}

function parseGoldenFlower(raw) {
  const [d, p] = splitSeg(raw);
  const dragon = decodeCards(ints(d)); const phoenix = decodeCards(ints(p));
  const dh = evaluateThreeCardPoker(dragon); const ph = evaluateThreeCardPoker(phoenix);
  const winner = winnerLabel(compareRanked(dh, ph), 'dragon', 'phoenix');
  return {
    hands: [
      { owner: 'dragon', ownerCode: 0, ownerZh: '龙', cards: dragon, hand: dh },
      { owner: 'phoenix', ownerCode: 1, ownerZh: '凤', cards: phoenix, hand: ph }
    ],
    winner,
    summary: `${winner} (${dh.label} vs ${ph.label})`
  };
}

function parseBullFight(raw) {
  const [b, r] = splitSeg(raw);
  const black = decodeCards(ints(b)); const red = decodeCards(ints(r));
  const bh = evaluateBull(black); const rh = evaluateBull(red);
  const winner = winnerLabel(compareBull(bh, rh), 'black_bull', 'red_bull');
  return {
    hands: [
      { owner: 'black_bull', ownerCode: 0, ownerZh: '黑牛', cards: black, hand: bh },
      { owner: 'red_bull', ownerCode: 1, ownerZh: '红牛', cards: red, hand: rh }
    ],
    winner,
    summary: `${winner} (${bh.label} vs ${rh.label})`
  };
}

function parseTexas(raw) {
  const segs = splitSeg(raw);
  const banker = decodeCards(ints(segs[0])); const player = decodeCards(ints(segs[1]));
  const community = decodeCards(ints(segs[2]));
  const bh = bestPokerHand([...banker, ...community]); const ph = bestPokerHand([...player, ...community]);
  const winner = bh && ph ? winnerLabel(compareRanked(bh, ph), 'banker', 'player') : null;
  return {
    hands: [
      { owner: 'banker', ownerCode: 0, ownerZh: '庄', cards: banker, hand: bh },
      { owner: 'player', ownerCode: 1, ownerZh: '闲', cards: player, hand: ph },
      { owner: 'community', ownerCode: 2, ownerZh: '公共区域', cards: community }
    ],
    providerBest: {
      banker: segs[3] ? decodeCards(ints(segs[3])) : null,
      player: segs[4] ? decodeCards(ints(segs[4])) : null
    },
    extraSegments: segs.slice(3),
    winner,
    summary: winner ? `${winner} (${bh.label} vs ${ph.label})` : null
  };
}

function parseFanTan(raw) {
  const nums = ints(String(raw).replace(/;/g, ':'));
  if (nums.length !== 3 || nums.some((n) => n < 0 || n > 7)) throw new Error('fan tan expects 3 numbers 0..7');
  const sum = nums[0] + nums[1] + nums[2];
  const result = sum % 4 === 0 ? 4 : sum % 4;
  return { numbers: nums, sum, result, oddEven: result % 2 ? 'odd' : 'even', winner: String(result), summary: `Fan ${result}` };
}

// Wenzhou Pai Gow — docs §6.9 enum PAI_GOW_xxx("name", code, rank). Higher rank wins.
const PAI_GOW_PATTERNS = {};
[
  ['PT0', '0点', 0, 0], ['PT1', '1点', 1, 1], ['PT2', '2点', 2, 2], ['PT3', '3点', 3, 3], ['PT4', '4点', 4, 4],
  ['PT5', '5点', 5, 5], ['PT6', '6点', 6, 6], ['PT7', '7点', 7, 7], ['PT8', '8点', 8, 8], ['PT9', '9点', 9, 9],
  ['DG9', '地高九', 10, 10], ['TG9', '天高九', 11, 11], ['DG', '地杠', 12, 11], ['TG', '天杠', 13, 12],
  ['DW', '地九王', 14, 13], ['TW', '天九王', 15, 14], ['Z5', '双杂五', 16, 15], ['Z7', '双杂七', 17, 15],
  ['Z8', '双杂八', 18, 15], ['Z9', '双杂九', 19, 15], ['TC6', '双铜锤', 20, 16], ['GJ7', '双高脚', 21, 16],
  ['HT10', '双红头', 22, 16], ['FT', '双斧头', 23, 16], ['BD', '双板凳', 24, 17], ['CH3', '双长', 25, 17],
  ['MEI', '双梅', 26, 17], ['HE', '双和', 27, 18], ['REN', '双人', 28, 19], ['ZZ', '至尊', 29, 20],
  ['DI', '双地', 30, 21], ['TIAN', '双天', 31, 22]
].forEach(([id, name, code, rank]) => {
  PAI_GOW_PATTERNS[`PAI_GOW_${id}`] = { name, code, rank };
  PAI_GOW_PATTERNS[String(code)] = { name, code, rank, id: `PAI_GOW_${id}` };
});
// Tile values 1–21. 1 天, 2 地, 3 人, 4 和 are confirmed by the §6.9 example ("到门(天牌,天牌),
// 庄(地牌,地牌),顺门(人牌,人牌),出门(和牌,和牌)" for 1:1;2:2;3:3;4:4); 5–21 follow the
// standard Wenzhou pai gow tile order.
const PAI_GOW_TILES = [null, '天牌', '地牌', '人牌', '和牌', '梅牌', '长三', '板凳', '斧头', '红头十', '高脚七', '零霖六',
  '杂九', '杂九', '杂八', '杂八', '杂七', '杂七', '杂五', '杂五', '二四', '丁三'];
function registerPaiGowPatterns(map) { Object.assign(PAI_GOW_PATTERNS, map || {}); }
function describePaiGowPattern(id) {
  if (id === undefined || id === null || id === '') return null;
  const p = PAI_GOW_PATTERNS[String(id)];
  return p ? { id: p.id || String(id), name: p.name, code: p.code, rank: p.rank } : { id: String(id), name: String(id), rank: null };
}

const PAI_GOW_OWNERS = [{ owner: 'dao_men', zh: '到门' }, { owner: 'banker', zh: '庄' }, { owner: 'shun_men', zh: '顺门' }, { owner: 'chu_men', zh: '出门' }];
function parsePaiGow(raw, extra = {}) {
  const segs = splitSeg(raw);
  const patterns = Array.isArray(extra.patterns) ? extra.patterns : (typeof extra.patterns === 'string' ? extra.patterns.split(/[;,]/) : []);
  const hands = segs.map((seg, i) => {
    const tiles = ints(seg);
    const meta = PAI_GOW_OWNERS[i] || { owner: `seat${i}`, zh: '' };
    return {
      owner: meta.owner, ownerCode: i, ownerZh: meta.zh,
      tiles: tiles.map((t) => ({ value: t, valid: t >= 1 && t <= 21, name: PAI_GOW_TILES[t] || null })),
      pattern: describePaiGowPattern(patterns[i])
    };
  });
  const banker = hands[1];
  const results = {};
  if (banker && banker.pattern && banker.pattern.rank !== null) {
    hands.forEach((h, i) => {
      if (i === 1 || !h.pattern || h.pattern.rank === null) return;
      results[h.owner] = h.pattern.rank > banker.pattern.rank ? 'win' : 'lose';
    });
  }
  return { hands, playerResults: results, winner: null, summary: null };
}

function parseSedie(raw) {
  const red = toInt(raw);
  if (!Number.isFinite(red) || red < 0 || red > 4) throw new Error('sedie expects 0..4');
  return {
    red, white: 4 - red,
    oddEven: red % 2 ? 'odd' : 'even',     // 单 / 双
    winner: `${red}red_${4 - red}white`,
    summary: `${red} red / ${4 - red} white (${red % 2 ? '单 odd' : '双 even'})`
  };
}

function parseAndarBahar(raw) {
  const [j, a, b] = splitSeg(raw);
  const joker = decodeCard(j);
  const andar = decodeCards(ints(a)); const bahar = decodeCards(ints(b));
  const lastMatch = (cards) => cards.length && cards[cards.length - 1].rank === joker.rank;
  let winner = null;
  if (lastMatch(andar) && !lastMatch(bahar)) winner = 'andar';
  else if (lastMatch(bahar) && !lastMatch(andar)) winner = 'bahar';
  else if (andar.some((c) => c.rank === joker.rank)) winner = 'andar';
  else if (bahar.some((c) => c.rank === joker.rank)) winner = 'bahar';
  return {
    joker,
    hands: [
      { owner: 'andar', ownerCode: 0, ownerZh: '安达', cards: andar },
      { owner: 'bahar', ownerCode: 1, ownerZh: '巴哈', cards: bahar }
    ],
    winner,
    totalCardsDealt: andar.length + bahar.length,
    summary: winner ? `${winner} wins (joker ${joker.label})` : null
  };
}

function parseTeenPatti(raw) {
  // §6.9 "1:10:20;30:40:50;1:10:20:30:40" → A (3) ; B (3) ; 红利6 bonus cards
  const [a, b, bonus] = splitSeg(raw);
  const ca = decodeCards(ints(a)); const cb = decodeCards(ints(b));
  const ha = bestThreeOf(ca); const hb = bestThreeOf(cb);
  const winner = ha && hb ? winnerLabel(compareRanked(ha, hb), 'A', 'B') : null;
  const bonusCards = decodeCards(ints(bonus));
  return {
    hands: [
      { owner: 'A', ownerCode: 0, cards: ca, hand: ha },
      { owner: 'B', ownerCode: 1, cards: cb, hand: hb },
      { owner: 'bonus6', ownerCode: 2, ownerZh: '红利6', cards: bonusCards }
    ],
    winner,
    summary: winner ? `${winner === 'tie' ? 'Tie' : `Player ${winner} wins`} (${ha.label} vs ${hb.label})` : null
  };
}

function parseRollingBall(raw) {
  const order = ints(String(raw).replace(/;/g, ':'));
  if (!order.length || order.some((n) => n < 1 || n > 8)) throw new Error('rolling ball expects balls 1..8');
  return {
    order,
    champion: order[0], runnerUp: order[1] ?? null, third: order[2] ?? null,
    winner: String(order[0]),
    summary: `1st ${order[0]}, 2nd ${order[1]}, 3rd ${order[2]}`
  };
}

const MARK_SIX_WAVE = {
  red: [1, 2, 7, 8, 12, 13, 18, 19, 23, 24, 29, 30, 34, 35, 40, 45, 46],
  blue: [3, 4, 9, 10, 14, 15, 20, 25, 26, 31, 36, 37, 41, 42, 47, 48],
  green: [5, 6, 11, 16, 17, 21, 22, 27, 28, 32, 33, 38, 39, 43, 44, 49]
};
const waveOf = (n) => Object.keys(MARK_SIX_WAVE).find((k) => MARK_SIX_WAVE[k].includes(n)) || null;
function parseMarkSix(raw) {
  const nums = ints(String(raw).replace(/;/g, ':'));
  if (nums.length !== 7 || nums.some((n) => n < 1 || n > 49)) throw new Error('mark six expects 7 numbers 1..49');
  const special = nums[6];
  return {
    regular: nums.slice(0, 6),
    special,
    specialInfo: { bigSmall: special >= 25 ? 'big' : 'small', oddEven: special % 2 ? 'odd' : 'even', wave: waveOf(special) },
    winner: String(special),
    summary: `${nums.slice(0, 6).join(' ')} + ${special}`
  };
}

/** 5D / 3D: "d1:d2:…;b:o;b:o;…" → digits plus 大/小 & 单/双 flags per position (1=big/odd). */
function parseDigitLottery(raw, digitsExpected) {
  const segs = splitSeg(raw);
  const digits = ints(segs[0]);
  if (digitsExpected && digits.length !== digitsExpected) throw new Error(`expected ${digitsExpected} digits`);
  const positions = digits.map((d, i) => {
    const flags = ints(segs[i + 1] || '');
    const big = flags.length ? flags[0] === 1 : d >= 5;
    const odd = flags.length > 1 ? flags[1] === 1 : d % 2 === 1;
    return { position: i + 1, digit: d, bigSmall: big ? 'big' : 'small', bigSmallZh: big ? '大' : '小', oddEven: odd ? 'odd' : 'even', oddEvenZh: odd ? '单' : '双' };
  });
  const sum = digits.reduce((s, d) => s + d, 0);
  return { digits, positions, sum, winner: digits.join(''), summary: digits.join(' ') };
}

/**
 * Lightning games: "part1 & part2 & part3 & part4"
 *   part1  banker;player cards
 *   part2  lightning cards with multiplier   card:mult[;card:mult…]
 *   part3  bet spot with max payout          spot:max[;spot:max…]
 *   part4  lightning multipliers             m1[:m2…] or m1;m2
 */
function parseLightning(raw, baseKind = 'baccarat') {
  const [p1 = '', p2 = '', p3 = '', p4 = ''] = String(raw).split('&');
  const base = baseKind === 'dragon_tiger' ? parseDragonTiger(p1) : parseBaccarat(p1);
  const pairs = (s) => s.split(';').filter(Boolean).map((x) => x.split(':').map((y) => y.trim()));
  return {
    ...base,
    lightningCards: pairs(p2).map(([c, m]) => ({ card: decodeCard(c), multiplier: Number(m) })),
    betSpots: pairs(p3).map(([spot, max]) => ({ spot, maxPayout: Number(max) })),
    multipliers: p4.split(/[;:,]/).map((x) => x.trim()).filter(Boolean).map(Number),
    lightning: true
  };
}

// ==================== registry ====================

const PARSERS = {
  baccarat: parseBaccarat,
  baccarat_insurance: parseInsuranceBaccarat,
  dragon_tiger: parseDragonTiger,
  niuniu: (r) => parseNiuNiuFamily(r, 'niuniu'),
  three_cards: (r) => parseNiuNiuFamily(r, 'three_cards'),
  roulette: parseRoulette,
  sicbo: parseSicBo,
  blackjack: parseBlackjack,
  new_blackjack: parseNewBlackjack,
  golden_flower: parseGoldenFlower,
  bull_fight: parseBullFight,
  texas_holdem: parseTexas,
  fantan: parseFanTan,
  paigow: parsePaiGow,
  sedie: parseSedie,
  andar_bahar: parseAndarBahar,
  teen_patti: parseTeenPatti,
  rolling_ball: parseRollingBall,
  mark_six: parseMarkSix,
  lottery_5d: (r) => parseDigitLottery(r, 5),
  lottery_3d: (r) => parseDigitLottery(r, 3),
  lightning: (r) => parseLightning(r, 'baccarat'),
  lightning_dragon_tiger: (r) => parseLightning(r, 'dragon_tiger')
};

// Name keywords → kind (Chinese + English). Order matters: most specific first.
const NAME_RULES = [
  [/闪电.*龙虎|lightning.*dragon/i, 'lightning_dragon_tiger'],
  [/闪电|lightning/i, 'lightning'],
  [/新21|new.?black.?jack/i, 'new_blackjack'],
  [/21点|black.?jack/i, 'blackjack'],
  [/印度炸金花|teen.?patti/i, 'teen_patti'],
  [/炸金花|golden.?flower|win.?three/i, 'golden_flower'],
  [/斗牛|bull.?fight/i, 'bull_fight'],
  [/牛牛|niu|bull/i, 'niuniu'],
  [/三公|three.?cards?/i, 'three_cards'],
  [/龙虎|dragon/i, 'dragon_tiger'],
  [/轮盘|roulette/i, 'roulette'],
  [/骰宝|sic.?bo|dice/i, 'sicbo'],
  [/德州|texas|hold.?em/i, 'texas_holdem'],
  [/番摊|fan.?tan/i, 'fantan'],
  [/牌九|pai.?gow/i, 'paigow'],
  [/色碟|sedie|xoc/i, 'sedie'],
  [/安达|andar|bahar/i, 'andar_bahar'],
  [/滚球|rolling|ball/i, 'rolling_ball'],
  [/六合彩|mark.?six/i, 'mark_six'],
  [/5d/i, 'lottery_5d'],
  [/3d/i, 'lottery_3d'],
  [/百家乐|baccarat/i, 'baccarat']
];

// docs §6.4 游戏类型 → parser (struck-through types kept so old records still decode)
const GAME_TYPE_IDS = Object.freeze({
  2001: 'baccarat', 2002: 'baccarat', 2003: 'baccarat', 2004: 'baccarat', 2005: 'baccarat',
  2006: 'dragon_tiger', 2007: 'roulette', 2008: 'sicbo', 2009: 'niuniu', 2010: 'golden_flower', 2011: 'three_cards',
  2012: 'blackjack', 2014: 'baccarat', 2015: 'bull_fight', 2016: 'baccarat_insurance', 2017: 'baccarat',
  2019: 'texas_holdem', 2020: 'fantan', 2021: 'new_blackjack', 2022: 'sedie', 2023: 'paigow', 2025: 'andar_bahar',
  2026: 'teen_patti', 2027: 'baccarat', 2028: 'rolling_ball', 2029: 'mark_six', 2030: 'baccarat', 2031: 'lottery_3d',
  2032: 'lottery_5d', 2034: 'lightning', 2037: 'texas_holdem', 2038: 'baccarat', 2039: 'roulette'
});
const GAME_TYPE_NAMES = Object.freeze({
  2001: 'Classic Baccarat', 2002: 'Speed Baccarat', 2003: 'Squeeze Baccarat', 2004: 'VIP Baccarat', 2005: 'Co-Squeeze Baccarat',
  2006: 'Dragon Tiger', 2007: 'Roulette', 2008: 'Sic Bo', 2009: 'Niu Niu', 2010: 'Win Three Cards', 2011: 'Three Face',
  2013: 'Multi-Table', 2014: 'High Roller Baccarat', 2016: 'Insurance Baccarat', 2019: "Texas Hold'em", 2020: 'Fan Tan',
  2021: 'Blackjack', 2022: 'Xoc Dia', 2023: 'Wenzhou Pai Gow', 2025: 'Andar Bahar', 2026: 'Teen Patti',
  2030: 'Anchor Baccarat', 2034: 'Lightning Baccarat', 2037: "Casino Hold'em", 2038: 'Phone-Bet Baccarat', 2039: 'Lucky Roulette'
});

let typeIdMap = null;
function gameTypeIdMap() {
  if (typeIdMap) return typeIdMap;
  try { typeIdMap = JSON.parse(process.env.LIVE_GAME_TYPE_MAP || '{}') || {}; } catch (_) { typeIdMap = {}; }
  return typeIdMap;
}

/** Decide which parser to use from a bet record. LIVE_GAME_TYPE_MAP (JSON {"gameTypeId":"kind"}) wins. */
function resolveGameKind({ gameTypeId, gameTypeName } = {}) {
  const id = gameTypeId !== undefined && gameTypeId !== null ? String(gameTypeId) : null;
  const byEnv = id ? gameTypeIdMap()[id] : null;              // LIVE_GAME_TYPE_MAP override
  if (byEnv && PARSERS[byEnv]) return byEnv;
  if (id && GAME_TYPE_IDS[id]) return GAME_TYPE_IDS[id];
  const name = String(gameTypeName || '');
  for (const [re, kind] of NAME_RULES) if (re.test(name)) return kind;
  return null;
}

/**
 * @param {string} kind   key of PARSERS (see resolveGameKind)
 * @param {string} raw    cardInfo string
 * @param {object} extra  e.g. { blackjackResultMap, patterns }
 */
function parseResult(kind, raw, extra = {}) {
  if (raw === null || raw === undefined || String(raw).trim() === '') return { kind, raw: raw ?? null, empty: true };
  const fn = PARSERS[kind];
  if (!fn) return { kind, raw: String(raw), error: 'unsupported_game' };
  try {
    const out = { kind, raw: String(raw), ...fn(String(raw).trim(), extra) };
    if (extra.text) out.text = String(extra.text);       // §6.1 addstr1: provider's own human-readable result
    if (extra.points) out.points = String(extra.points); // §6.1 addstr2: "庄:1;闲:6"
    return out;
  } catch (err) {
    return { kind, raw: String(raw), error: err.message };
  }
}

module.exports = {
  decodeCard, decodeCards, labels,
  baccaratPoints, evaluateBull, evaluateThreeCards, evaluateThreeCardPoker, bestPokerHand, blackjackTotal,
  parseResult, resolveGameKind, registerPaiGowPatterns, describePaiGowPattern,
  PARSERS, SUITS, RANK_LABELS, PAI_GOW_PATTERNS, PAI_GOW_TILES, GAME_TYPE_IDS, GAME_TYPE_NAMES, BLACKJACK_BET_POINTS,
  _resetTypeIdMap: () => { typeIdMap = null; }
};
