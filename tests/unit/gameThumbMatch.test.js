// tests/unit/gameThumbMatch.test.js — ফাইলের নাম থেকে গেম চেনা
const { matchGame, normalize } = require('../../services/gameThumbMatch');

const games = [
  { id: 1, name: 'DB Live Casino', slug: 'db-live-lobby', provider: 'db-live', provider_game_id: 'lobby' },
  { id: 2, name: 'Classic Baccarat', slug: 'db-live-type-2001', provider: 'db-live', provider_game_id: 'type-2001' },
  { id: 3, name: 'Speed Baccarat', slug: 'db-live-type-2002', provider: 'db-live', provider_game_id: 'type-2002' },
  { id: 4, name: 'Dragon Tiger', slug: 'db-live-type-2006', provider: 'db-live', provider_game_id: 'type-2006' },
  { id: 5, name: 'Lucky Roulette', slug: 'db-live-type-2039', provider: 'db-live', provider_game_id: 'type-2039' },
  { id: 6, name: 'Roulette', slug: 'db-live-type-2007', provider: 'db-live', provider_game_id: 'type-2007' },
  { id: 7, name: 'Fortune Gems', slug: 'db-slots-1001', provider: 'db-slots', provider_game_id: '1001' }
];
const id = (f) => (matchGame(f, games).game || {}).id;

test('normalize: folder, extension, case and punctuation dropped; Chinese kept', () => {
  expect(normalize('真人/Dragon_Tiger (1).PNG')).toBe('dragontiger1');
  expect(normalize('龙虎.jpg')).toBe('龙虎');
});

test('English name, Chinese name, id and slug all match', () => {
  expect(id('Dragon Tiger.png')).toBe(4);
  expect(id('dragon-tiger.webp')).toBe(4);
  expect(id('龙虎.jpg')).toBe(4);
  expect(id('2006.png')).toBe(4);
  expect(id('type-2006.png')).toBe(4);
  expect(id('极速百家乐.png')).toBe(3);
  expect(id('经典百家乐.png')).toBe(2);
  expect(id('1001.png')).toBe(7);
  expect(id('Fortune Gems icon.png')).toBe(7);
  expect(id('大厅.png')).toBe(1);
});

test('longest name wins; ties and unknown names are not guessed', () => {
  expect(id('Lucky Roulette 01.png')).toBe(5);
  expect(id('roulette.png')).toBe(6);
  expect(matchGame('Baccarat.png', games).reason).toBe('ambiguous');
  expect(matchGame('something else.png', games).reason).toBe('none');
  expect(id('1.png')).toBeUndefined();
});
