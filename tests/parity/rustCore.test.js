// tests/parity/rustCore.test.js
// Rust কোরের ফল আগের JavaScript-এর (tests/parity/legacy/) সাথে হুবহু মেলে কি না — সঠিক, এলোমেলো ও ভাঙা ইনপুটে।
// তুলনা JSON-এ, কারণ parsed_result ডাটাবেসে JSON হয়েই জমা হয় (NaN দুই পাশেই null)।
const fs = require('fs');
const path = require('path');
const { sourceHash } = require('../../scripts/buildRust');

const ROUNDS = Number(process.env.PARITY_ROUNDS) || 3000;
let seed = 20261226;
const rnd = (n) => { seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff; return (seed >>> 8) % n; };
const pick = (a) => a[rnd(a.length)];
const times = (n, f) => Array.from({ length: n }, f);
const json = (v) => JSON.parse(JSON.stringify(v));

function same(label, input, now, old) {
  const a = JSON.stringify(sortKeys(json({ v: now() }))); const b = JSON.stringify(sortKeys(json({ v: old() })));
  if (a === b) return;
  const at = Math.max(0, [...a].findIndex((c, i) => c !== b[i]) - 60);
  throw new Error(`${label} মেলেনি\nইনপুট: ${JSON.stringify(input)}\nRust: …${a.slice(at, at + 200)}\nJS:   …${b.slice(at, at + 200)}`);
}
const sortKeys = (v) => (Array.isArray(v) ? v.map(sortKeys) : v && typeof v === 'object' ? Object.fromEntries(Object.keys(v).sort().map((k) => [k, sortKeys(v[k])])) : v);

test('কমিট করা wasm বর্তমান Rust সোর্স থেকে বানানো', () => {
  expect(fs.readFileSync(path.join(__dirname, '../../native/livo_core.source.sha256'), 'utf8').trim()).toBe(sourceHash());
});

describe('liveCardParser', () => {
  const now = require('../../utils/liveCardParser');
  const old = require('./legacy/liveCardParser');
  const JUNK = ['', ' ', 'x', '-1', '52', '99', '-0', '007', '1.5', '1e3', '99999999999999999999999', '9'.repeat(400), '\u{FEFF}7', '\u0085', '♠', 'undefined', '0x10', ':', ';', '&', '|'];
  const card = () => (rnd(25) ? String(rnd(52)) : pick(JUNK));
  const cards = (n) => times(n, card).join(':');
  const small = (max) => (rnd(25) ? String(rnd(max + 1)) : pick(JUNK));
  const SHAPES = {
    baccarat: () => `${cards(rnd(4))};${cards(rnd(4))}`,
    baccarat_insurance: () => `${cards(3)};${cards(2)}|${small(4)}|${small(4)}|${pick(['', `${cards(2)};${cards(3)}`])}`,
    dragon_tiger: () => `${card()};${card()}`,
    niuniu: () => [card(), ...times(rnd(6), () => cards(pick([5, 5, 5, 5, 3, 0])))].join(';'),
    three_cards: () => [card(), ...times(rnd(6), () => cards(pick([3, 3, 3, 3, 2, 0])))].join('; '),
    roulette: () => small(38), sicbo: () => times(pick([3, 3, 3, 2]), () => small(7)).join(pick([':', ';'])),
    blackjack: () => `${cards(1 + rnd(5))};${cards(1 + rnd(5))}`,
    new_blackjack: () => [cards(1 + rnd(4)), ...times(rnd(8), () => pick([cards(2), `${cards(2)}&${cards(3)}`, '', cards(4)]))].join(';'),
    golden_flower: () => `${cards(pick([3, 3, 3, 2, 0]))};${cards(3)}`,
    bull_fight: () => `${cards(pick([5, 5, 5, 4]))};${cards(5)}`,
    texas_holdem: () => [cards(2), cards(2), cards(pick([5, 5, 5, 3, 2])), ...times(rnd(3), () => cards(5))].join(';'),
    fantan: () => times(3, () => small(8)).join(':'), paigow: () => times(rnd(6), () => `${small(22)}:${small(22)}`).join(';'),
    sedie: () => small(5), andar_bahar: () => `${card()};${cards(rnd(6))};${cards(rnd(6))}`,
    teen_patti: () => `${cards(pick([3, 3, 4, 6, 2, 0]))};${cards(pick([3, 5]))};${cards(rnd(6))}`,
    rolling_ball: () => times(rnd(9), () => small(9)).join(':'), mark_six: () => times(pick([7, 7, 7, 6]), () => small(50)).join(':'),
    lottery_5d: () => `${times(5, () => small(9)).join(':')};${times(rnd(6), () => `${rnd(2)}:${rnd(2)}`).join(';')}`,
    lottery_3d: () => `${times(3, () => small(9)).join(':')};${times(rnd(4), () => `${rnd(2)}`).join(';')}`,
    lightning: () => `${cards(2)};${cards(3)} & ${card()}:${small(9)};${card()} & banker:${pick(['50', '1.5', '', 'x', '0x1f', '1e400', '+7'])} & 2:3;${pick(['5', ' ', '2.5', 'inf'])}`
  };
  SHAPES.lightning_dragon_tiger = SHAPES.lightning;

  test('সব গেমের পার্সার আছে', () => { expect(Object.keys(SHAPES).sort()).toEqual(Object.keys(old.PARSERS).sort()); });

  test.each(Object.keys(SHAPES))('%s', (kind) => {
    for (let i = 0; i < ROUNDS; i++) {
      const raw = rnd(20) ? SHAPES[kind]() : times(rnd(12), () => pick(['1', '12', ':', ';', '&', '|', ' ', 'x', '-', ...JUNK])).join('');
      const extra = {};
      if (kind === 'new_blackjack' && rnd(3)) {
        const map = Object.fromEntries(times(rnd(5), () => [pick(['4247', '4706', '4601', '21', '21+3', '对子', 'Pair', '保险', 'INSUR', 'zz', '4402']),
          pick([`${cards(2)};${cards(2)};${1 + rnd(8)}-${rnd(3)}${pick(['', ';1', ';0', ';7'])}`, 'abc;1', 'x-0', '', 1, null, true, [1, 2], { a: 1 }])]));
        extra.blackjackResultMap = pick([map, JSON.stringify(map), '{bad', '[]', '["1;2;3-1"]', 'null', '5']);
      }
      if (kind === 'paigow' && rnd(3)) {
        const p = times(rnd(6), () => pick(['PAI_GOW_PT5', 'PAI_GOW_ZZ', '12', 31, 0, '', null, 'কিছু', 'PAI_GOW_TIAN']));
        extra.patterns = pick([p, p.join(';'), p.join(','), null]);
      }
      if (!rnd(4)) Object.assign(extra, { text: pick(['庄:♥K', '', 0, 5]), points: pick(['庄:1;闲:6', null]) });
      same(kind, { raw, extra }, () => now.parseResult(kind, raw, extra), () => old.parseResult(kind, raw, extra));
    }
  });

  test('খালি, অচেনা গেম ও সংখ্যা ইনপুট', () => {
    for (const [k, r] of [['nope', '1'], ['roulette', ''], ['roulette', null], ['roulette', undefined], ['roulette', 17], [null, '1'], ['sedie', 3]]) same(k, r, () => now.parseResult(k, r), () => old.parseResult(k, r));
  });

  test('decodeCard, evaluateBull, 牌九 প্যাটার্ন', () => {
    for (const c of [...times(54, (_, i) => i - 1), ...JUNK, null, undefined]) same('decodeCard', c, () => now.decodeCard(c), () => old.decodeCard(c));
    for (let i = 0; i < ROUNDS; i++) { const c = times(pick([5, 5, 4]), () => rnd(52)); same('bull', c, () => now.evaluateBull(now.decodeCards(c)), () => old.evaluateBull(old.decodeCards(c))); }
    for (const id of [null, undefined, '', 0, 31, 32, 'PAI_GOW_FT', 'x', ...Object.keys(old.PAI_GOW_PATTERNS)]) same('paigow', id, () => now.describePaiGowPattern(id), () => old.describePaiGowPattern(id));
  });

  test('গেমের ধরন চেনা', () => {
    const parts = ['闪电', '龙虎', 'Lightning', 'dragon', 'New', 'Black', 'jack', '21点', 'teen', 'Patti', 'win', 'three', 'cards', 'bull', 'fight', 'niu', 'sic', 'bo', 'mark', 'six', '5D', '3d', 'Baccarat', ' ', '-', '\n', '\r', 'ball', 'hold', 'em', 'xoc', '百家乐', 'Roulette', 'X'];
    for (let i = 0; i < ROUNDS; i++) { const g = { gameTypeName: times(1 + rnd(5), () => pick(parts)).join('') }; same('name', g, () => now.resolveGameKind(g), () => old.resolveGameKind(g)); }
    for (let id = 1995; id < 2045; id++) for (const gameTypeId of [id, String(id)]) same('id', gameTypeId, () => now.resolveGameKind({ gameTypeId }), () => old.resolveGameKind({ gameTypeId }));
    same('none', null, () => now.resolveGameKind(), () => old.resolveGameKind());
  });
});

describe('passwordPolicy', () => {
  const now = require('../../utils/passwordPolicy');
  const old = require('./legacy/passwordPolicy');
  test('পাসওয়ার্ড ও নিজের পরিচয়', () => {
    const own = ['Rakib_99', '01712345678', '+880 1712-345678', 'rakib.hasan@example.test', 'Rakib Hasan', 'joy', 'রাকিব', '', null, undefined, 12345];
    const parts = ['password', 'P@ssw0rd', 'qwerty', 'Bet', 'livo', 'rakib', 'RAKIB_99', '1712345678', '12345', '6789', 'abcdefgh', 'hgfedcba', 'aaaa', '!', '-', ' ', '২০২৬', 'রাকিব', '😀', '\ud83d', 'İ', 'K4x', 'Σ', 'joy', 'z'];
    for (let i = 0; i < ROUNDS * 4; i++) {
      const p = rnd(10) ? times(1 + rnd(4), () => pick(parts)).join('') : pick([...old.COMMON_PASSWORDS]);
      const o = { own: times(rnd(4), () => pick(own)), minLength: pick([1, 8, 8, 14]) };
      same('password', { p, o }, () => now.validatePassword(p, o), () => old.validatePassword(p, o));
    }
    for (const p of [null, undefined, 5, {}, ['k4Lmw-29xQvT']]) same('type', p, () => now.validatePassword(p), () => old.validatePassword(p));
    expect([...now.COMMON_PASSWORDS]).toEqual([...old.COMMON_PASSWORDS]);
  });
});

describe('contentFilter', () => {
  const now = require('../../utils/contentFilter');
  const old = require('./legacy/contentFilter');
  test('শব্দ, ১৮+ প্যাটার্ন ও লিংক', () => {
    const words = [...old.BANGLA_BAD_WORDS, ...old.ENGLISH_BAD_WORDS, ...old.ADULT_KEYWORDS, ...old.ADULT_DOMAINS];
    const parts = ['hello', 'ডিপোজিট কখন হবে', 'class', 'pass', '18+', '18 +', '18\u00a0+', 'nsfw', 'nud3', 's3x', 'chat', 'escorts', 'p0rnx', 'https://a.b/c', 'www.x', 'google.com', 'bKash', '500', 'photo', 'f u c k', 'f.u-c_k', 'fück', '$h!t', '@ss', '\u{FEFF}', '\n', '😀', '\ud83d', 'é', 'ﬁ', 'a.co', 'Ａss', 'ı', 'ſ'];
    for (let i = 0; i < ROUNDS * 2; i++) {
      const t = times(rnd(5), () => (rnd(4) ? pick(parts) : pick(words))).join(pick([' ', '', '-', '\n']));
      for (const f of ['containsBadContent', 'containsBadLink', 'checkContent']) same(f, t.toWellFormed(), () => now[f](t), () => old[f](t.toWellFormed()));
    }
    for (const w of words) same('word', w, () => now.checkContent(w), () => old.checkContent(w));
    for (const v of [null, undefined, 5, {}, '', '  ']) same('type', v, () => now.checkContent(v), () => old.checkContent(v));
  });
});

describe('gameThumbMatch', () => {
  const now = require('../../services/gameThumbMatch');
  const old = require('./legacy/gameThumbMatch');
  const names = ['Dragon Tiger', '龙虎', '百家乐', '体育百家乐', 'Fortune Gems', 'Fortune Gems 2', 'Fortune Gems 3', '三公', 'Aviator', 'Mines', 'Crash X', 'Élan', '২১', 'ＡＢＣ', 'Gems', 'Ⅳ slot', 'a', '1', '2006', '牌九', 'कमल', 'Super Ace'];
  test('ফাইলের নাম থেকে গেম', () => {
    for (let i = 0; i < ROUNDS; i++) {
      const games = times(rnd(9), (_, id) => ({ id, name: pick([...names, null]), slug: pick(['dragon-tiger', 'gems', '', undefined, 'aviator']), provider: pick(['db-live', 'jili', undefined]), provider_game_id: pick(['type-2006', 'type-2001', 'type-9', 'table-7', 'lobby', '', null, 2010, '77']) }));
      const file = pick(['', 'dir/', 'a\\b\\']) + pick(names) + pick(['', ' 2', ' (3)', '_1', '（4）', '-12', ' x']) + pick(['.png', '.WEBP', '', '.jpeg', '.a']);
      same('match', { file, games }, () => now.matchGame(file, games), () => old.matchGame(file, games));
      same('normalize', file, () => [now.normalize(file), now.stripCopyNumber(file)], () => [old.normalize(file), old.stripCopyNumber(file)]);
      games.forEach((g) => same('keys', g, () => now.keysFor(g), () => old.keysFor(g)));
    }
  });
  test('ছবির মাপ, কাটা ও এলোমেলো ফাইলসহ', () => {
    const heads = [[0x89, 0x50], [...Buffer.from('GIF89a')], [0xff, 0xd8, 0xff], ...['VP8X', 'VP8L', 'VP8 ', 'VP8Z'].map((k) => [...Buffer.from('RIFF0000WEBP'), ...Buffer.from(k)]), [1, 2]];
    for (let i = 0; i < ROUNDS * 3; i++) {
      const b = Buffer.from([...pick(heads), ...times(rnd(60), () => (rnd(4) ? rnd(256) : pick([0xff, 0xc0, 0xc4, 0xda, 0])))]);
      same('size', b.toString('hex'), () => now.imageSize(b), () => old.imageSize(b));
    }
    for (const v of [null, undefined, Buffer.alloc(0)]) same('empty', v, () => now.imageSize(v), () => old.imageSize(v));
  });
});
