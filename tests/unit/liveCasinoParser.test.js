const P = require('../../utils/liveCardParser');

describe('decodeCard — 52-card formula', () => {
  test.each([
    [0, 'A', 'diamonds'], [1, 'A', 'clubs'], [2, 'A', 'hearts'], [3, 'A', 'spades'],
    [36, '10', 'diamonds'], [40, 'J', 'diamonds'], [47, 'Q', 'spades'], [51, 'K', 'spades']
  ])('%i → %s of %s', (code, rank, suit) => {
    const c = P.decodeCard(code);
    expect(c.rankLabel).toBe(rank);
    expect(c.suit).toBe(suit);
  });
  test('out of range is flagged, not thrown', () => {
    expect(P.decodeCard(52).valid).toBe(false);
    expect(P.decodeCard('x').valid).toBe(false);
  });
});

describe('game parsers', () => {
  test('dragon tiger 10;12 → tiger (3 vs 4)', () => {
    const r = P.parseResult('dragon_tiger', '10;12');
    expect(r.hands[0].cards[0].label).toBe('3♥');
    expect(r.hands[1].cards[0].label).toBe('4♦');
    expect(r.winner).toBe('tiger');
    expect(r.hands.map((h) => h.ownerCode)).toEqual([0, 1]);
  });

  test('niu niu sample: 5 segments with owner codes 0..4 and banker comparison', () => {
    const r = P.parseResult('niuniu', '9; 2:16:13:17:10; 31:38:51:45:38; 33:42:3:4:14; 17:17:28:13:20');
    expect(r.hands.map((h) => h.ownerZh)).toEqual(['头牌', '庄', '闲1', '闲2', '闲3']);
    expect(r.hands[1].hand.niu).toBeGreaterThanOrEqual(0);
    expect(Object.keys(r.playerResults)).toEqual(['player1', 'player2', 'player3']);
  });

  test('bull evaluation: 10-J-Q-K-? is a bull', () => {
    const cards = P.decodeCards([36, 40, 44, 48, 4]); // 10 J Q K 2
    expect(P.evaluateBull(cards).niu).toBe(2);
  });

  test('three cards (三公) variant', () => {
    const r = P.parseResult('three_cards', '9; 40:44:48; 0:4:8; 1:5:9; 2:6:10');
    expect(r.hands[1].hand.label).toMatch(/三公/);
    expect(r.playerResults.player1).toBe('lose');
  });

  test('roulette', () => {
    expect(P.parseResult('roulette', '11')).toMatchObject({ number: 11, color: 'black', parity: 'odd', dozen: 1, column: 2 });
    expect(P.parseResult('roulette', '0')).toMatchObject({ color: 'green', parity: null });
    expect(P.parseResult('roulette', '37').error).toBeTruthy();
  });

  test('sic bo triple loses big/small', () => {
    expect(P.parseResult('sicbo', '1:1:1')).toMatchObject({ sum: 3, triple: true, bigSmall: null });
    expect(P.parseResult('sicbo', '4:5:6')).toMatchObject({ sum: 15, bigSmall: 'big', oddEven: 'odd' });
  });

  test('blackjack standard', () => {
    const r = P.parseResult('blackjack', '32:22:12;13:28:46');
    expect(r.hands[0].total).toBe(9 + 6 + 4);
    expect(r.hands[1].total).toBe(4 + 8 + 10);   // 22 → bust
    expect(r.hands[1].bust).toBe(true);
    expect(r.winner).toBe('banker');
  });

  test('new blackjack (§6.9): seats, split hands and blackjackResultMap', () => {
    const map = '{"4706":"3:6:48:49;18:6:19:5:50;7-1","4402":"3;8:49;2-1","4601":"1:50;;1-1;1","4247":"3:6:48:49;8:29:6:47;1-1"}';
    const r = P.parseResult('new_blackjack', '1:48;12:24:49&33:21;12:24:49&33:21', { blackjackResultMap: map });
    expect(r.hands[0].cards.map((c) => c.label)).toEqual(['A♣', 'K♦']);
    expect(r.seats[0].hands.map((h) => h.hand)).toEqual(['left', 'right']);
    expect(r.sideBets['4601']).toMatchObject({ betType: 'insurance', betName: '闲1_保险', seat: 1, hand: 'right', result: 'win' });
    expect(r.sideBets['4402']).toMatchObject({ betType: '21+3', seat: 2 });
    expect(r.sideBets['4706']).toMatchObject({ betType: 'side_bet', seat: 7 });
    expect(r.sideBets['4247']).toMatchObject({ betType: 'base_right', seat: 1 });
  });

  test('insurance baccarat (§6.9)', () => {
    const r = P.parseResult('baccarat_insurance', '1:2:3;4:5:6|2|1|1:2:3;4:5:6');
    expect(r.winner).toBe('player');
    expect(r.insurance).toMatchObject({ code: 1, bankerInsurance: 'win', playerInsurance: 'lose' });
  });

  test('golden flower: trio beats straight flush', () => {
    const r = P.parseResult('golden_flower', '0:1:2;4:8:12'); // AAA vs 2-3-4♦
    expect(r.hands[0].hand.type).toBe(6);
    expect(r.hands[1].hand.type).toBe(5);
    expect(r.winner).toBe('dragon');
  });

  test('bull fight', () => {
    const r = P.parseResult('bull_fight', '11:18:7:47:23;15:36:22:9:17');
    expect(['black_bull', 'red_bull', 'tie']).toContain(r.winner);
    expect(r.hands[1].ownerZh).toBe('红牛');
  });

  test('texas hold\'em: best 5 of 7 and extra segments kept', () => {
    // banker A♠ A♥ ; player Q♠ Q♥ ; board A♦ K♦ K♣ 7♣ 9♥
    const r = P.parseResult('texas_holdem', '3:2;47:46;0:48:49:25:34;10:2:2:2:2');
    expect(r.hands[0].hand.label).toBe('Full House');   // AAA KK
    expect(r.hands[1].hand.label).toBe('Two Pair');     // KK QQ
    expect(r.winner).toBe('banker');
    expect(r.extraSegments).toEqual(['10:2:2:2:2']);
  });

  test('fan tan: sum % 4, 0 → 4', () => {
    expect(P.parseResult('fantan', '1:1:2').result).toBe(4);
    expect(P.parseResult('fantan', '1:1:1').result).toBe(3);
  });

  test('pai gow: owners, tiles and §6.9 pattern enum', () => {
    const r = P.parseResult('paigow', '1:1;2:2;3:3;4:4', { patterns: ['PAI_GOW_PT5', 'PAI_GOW_ZZ', 'PAI_GOW_PT9', 'PAI_GOW_PT0'] });
    expect(r.hands.map((h) => h.ownerZh)).toEqual(['到门', '庄', '顺门', '出门']);
    expect(r.hands.map((h) => h.tiles[0].name)).toEqual(['天牌', '地牌', '人牌', '和牌']);   // §6.9 example
    expect(r.hands[1].pattern).toMatchObject({ name: '至尊', code: 29, rank: 20 });
    expect(P.describePaiGowPattern(31)).toMatchObject({ name: '双天', rank: 22 });
    expect(r.playerResults).toEqual({ dao_men: 'lose', shun_men: 'lose', chu_men: 'lose' });
  });

  test('sedie', () => {
    expect(P.parseResult('sedie', '3')).toMatchObject({ red: 3, white: 1, oddEven: 'odd' });
  });

  test('andar bahar: side whose last card matches the joker rank wins', () => {
    const r = P.parseResult('andar_bahar', '7;3:11:4:7;6:8:2'); // joker 2♠; andar ends 2♠(7)
    expect(r.joker.rankLabel).toBe('2');
    expect(r.winner).toBe('andar');
  });

  test('teen patti (§6.9): A ; B ; 红利6', () => {
    const r = P.parseResult('teen_patti', '1:10:20;30:40:50;1:10:20:30:40');
    expect(r.hands[0].cards.map((c) => c.label)).toEqual(['A♣', '3♥', '6♦']);   // "A: 梅花1,红桃3,方片6"
    expect(r.hands[1].cards.map((c) => c.label)).toEqual(['8♥', 'J♦', 'K♥']);   // "B: 红桃8,方片J,红桃K"
    expect(r.hands[2]).toMatchObject({ owner: 'bonus6' });
    expect(r.winner).toBe('A');                                               // A-high beats K-high
  });

  test("texas hold'em (§6.9) keeps the provider's best hands", () => {
    const r = P.parseResult('texas_holdem', '1:10;47:23;15:36:22:9:17;8:1:1:1:1;10:2:2:2:2');
    expect(r.hands[0].cards.map((c) => c.label)).toEqual(['A♣', '3♥']);         // "庄:梅花1,红桃3"
    expect(r.providerBest.banker.map((c) => c.label)).toEqual(['3♦', 'A♣', 'A♣', 'A♣', 'A♣']);
  });

  test('§6.1 addstr1 / addstr2 are passed through', () => {
    const r = P.parseResult('baccarat', '1:2:3;4:5:6', { text: '庄:♥K', points: '庄:1;闲:6' });
    expect(r).toMatchObject({ text: '庄:♥K', points: '庄:1;闲:6' });
  });

  test('rolling ball', () => {
    expect(P.parseResult('rolling_ball', '5:2:7:8:4:2:1:3')).toMatchObject({ champion: 5, runnerUp: 2, third: 7 });
  });

  test('mark six & 5D/3D', () => {
    expect(P.parseResult('mark_six', '23:9:34:21:5:41:8')).toMatchObject({ special: 8, specialInfo: { bigSmall: 'small', oddEven: 'even', wave: 'red' } });
    const d = P.parseResult('lottery_5d', '5:2:3:6:7;1:1;0:0;0:1;1:0;1:1');
    expect(d.positions.map((p) => p.bigSmallZh + p.oddEvenZh)).toEqual(['大单', '小双', '小单', '大双', '大单']);
  });

  test('lightning: 4 parts', () => {
    const r = P.parseResult('lightning', '1:10;20:30&12:5;30:8&banker:50&2:3:5');
    expect(r.hands).toHaveLength(2);
    expect(r.lightningCards[0]).toMatchObject({ multiplier: 5 });
    expect(r.betSpots[0]).toEqual({ spot: 'banker', maxPayout: 50 });
    expect(r.multipliers).toEqual([2, 3, 5]);
  });

  test('bad input never throws', () => {
    expect(P.parseResult('sicbo', 'garbage').error).toBeTruthy();
    expect(P.parseResult('nope', '1').error).toBe('unsupported_game');
    expect(P.parseResult('roulette', '').empty).toBe(true);
  });
});

describe('resolveGameKind', () => {
  test('name keywords (Chinese & English)', () => {
    expect(P.resolveGameKind({ gameTypeName: '闪电百家乐' })).toBe('lightning');
    expect(P.resolveGameKind({ gameTypeName: '新21点' })).toBe('new_blackjack');
    expect(P.resolveGameKind({ gameTypeName: '印度炸金花' })).toBe('teen_patti');
    expect(P.resolveGameKind({ gameTypeName: 'Bull Fight' })).toBe('bull_fight');
    expect(P.resolveGameKind({ gameTypeName: 'Baccarat' })).toBe('baccarat');
  });
  test('§6.4 gameTypeId map is built in', () => {
    expect(P.resolveGameKind({ gameTypeId: 2001 })).toBe('baccarat');
    expect(P.resolveGameKind({ gameTypeId: 2006 })).toBe('dragon_tiger');
    expect(P.resolveGameKind({ gameTypeId: 2016 })).toBe('baccarat_insurance');
    expect(P.resolveGameKind({ gameTypeId: 2021 })).toBe('new_blackjack');
    expect(P.resolveGameKind({ gameTypeId: 2023 })).toBe('paigow');
    expect(P.resolveGameKind({ gameTypeId: 2034 })).toBe('lightning');
  });
  test('LIVE_GAME_TYPE_MAP overrides', () => {
    process.env.LIVE_GAME_TYPE_MAP = '{"2002":"dragon_tiger"}';
    P._resetTypeIdMap();
    expect(P.resolveGameKind({ gameTypeId: 2002, gameTypeName: 'whatever' })).toBe('dragon_tiger');
    delete process.env.LIVE_GAME_TYPE_MAP; P._resetTypeIdMap();
  });
});
