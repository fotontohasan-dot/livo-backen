// tests/unit/gameThumbMatch.test.js — ফাইলের নাম থেকে গেম চেনা
const { matchGame, normalize, imageSize } = require('../../services/gameThumbMatch');

const games = [
  { id: 1, name: 'DB Live Casino', slug: 'db-live-lobby', provider: 'db-live', provider_game_id: 'lobby' },
  { id: 2, name: 'Classic Baccarat', slug: 'db-live-type-2001', provider: 'db-live', provider_game_id: 'type-2001' },
  { id: 3, name: 'Speed Baccarat', slug: 'db-live-type-2002', provider: 'db-live', provider_game_id: 'type-2002' },
  { id: 4, name: 'Dragon Tiger', slug: 'db-live-type-2006', provider: 'db-live', provider_game_id: 'type-2006' },
  { id: 5, name: 'Lucky Roulette', slug: 'db-live-type-2039', provider: 'db-live', provider_game_id: 'type-2039' },
  { id: 6, name: 'Roulette', slug: 'db-live-type-2007', provider: 'db-live', provider_game_id: 'type-2007' },
  { id: 8, name: 'Blackjack', slug: 'db-live-type-2021', provider: 'db-live', provider_game_id: 'type-2021' },
  { id: 9, name: 'Three Face', slug: 'db-live-type-2011', provider: 'db-live', provider_game_id: 'type-2011' },
  { id: 10, name: 'Anchor Baccarat', slug: 'db-live-type-2030', provider: 'db-live', provider_game_id: 'type-2030' },
  { id: 11, name: 'Lightning Baccarat', slug: 'db-live-type-2034', provider: 'db-live', provider_game_id: 'type-2034' },
  { id: 12, name: 'VIP Baccarat', slug: 'db-live-type-2004', provider: 'db-live', provider_game_id: 'type-2004' },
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

test('the provider\'s DB Live file names (Chinese, with PC/H5 suffix)', () => {
  expect(id('21点.png')).toBe(8);
  expect(id('三公.png')).toBe(9);
  expect(id('主播百家乐PC.png')).toBe(10);
  expect(id('闪电百家乐.png')).toBe(11);
  expect(id('包桌百家乐.png')).toBe(12);
  expect(id('六合彩.png')).toBeUndefined();
});

test('imageSize reads PNG and JPEG headers', () => {
  const png = Buffer.alloc(33); Buffer.from([0x89, 0x50, 0x4e, 0x47]).copy(png); png.writeUInt32BE(2560, 16); png.writeUInt32BE(1440, 20);
  expect(imageSize(png)).toEqual({ w: 2560, h: 1440 });
  const jpg = Buffer.from([0xff, 0xd8, 0xff, 0xe0, 0, 4, 0, 0, 0xff, 0xc0, 0, 11, 8, 0, 200, 1, 44, 3, 0, 0, 0, 0, 0, 0, 0]);
  expect(imageSize(jpg)).toEqual({ w: 300, h: 200 });
  expect(imageSize(Buffer.from('nope'))).toBeNull();
});

test('copy numbers are ignored ("三公 2.png"); generic baccarat names do not fall back to Classic', () => {
  expect(id('三公 2.png')).toBe(9);
  expect(id('龙虎 (3).png')).toBe(4);
  expect(id('21点 2.png')).toBe(8);
  expect(id('经典百家乐 1.png')).toBe(2);
  expect(matchGame('体育百家乐 2.png', games).game).toBeNull();
  expect(matchGame('劲舞百家乐 1.png', games).game).toBeNull();
  // a real game name ending in a number keeps its number
  const g2 = [{ id: 50, name: 'Fortune Gems 2', slug: 'fg2', provider: 'db-slots', provider_game_id: '9002' },
    { id: 51, name: 'Fortune Gems', slug: 'fg', provider: 'db-slots', provider_game_id: '9001' }];
  expect(matchGame('Fortune Gems 2.png', g2).game.id).toBe(50);
  expect(matchGame('Fortune Gems 1.png', g2).game.id).toBe(51);
});

test('DB Live-এর প্রতিটা গেমের নিজের ছবি আছে, manifest ও ফোল্ডারের ফাইল এক', () => {
  const fs = require('fs'); const path = require('path');
  const dir = path.join(__dirname, '../../public/images/games');
  const files = JSON.parse(fs.readFileSync(path.join(dir, 'manifest.json'), 'utf8'))['db-live'];
  expect(fs.readdirSync(path.join(dir, 'db-live')).sort()).toEqual(Object.keys(files).sort());
  const saved = process.env.DB_LIVE_GAMES; delete process.env.DB_LIVE_GAMES;
  const games = require('../../services/casinoProviders/dbLive')._catalog().filter((g) => g.providerGameId !== 'lobby')
    .map((g, id) => ({ id, name: g.name, slug: '', provider: 'db-live', provider_game_id: g.providerGameId }));
  if (saved !== undefined) process.env.DB_LIVE_GAMES = saved;
  const hit = new Set(Object.values(files).map((name) => require('../../services/gameThumbMatch').matchGame(name, games).game).filter(Boolean).map((g) => g.name));
  expect(games.filter((g) => !hit.has(g.name))).toEqual([]);
});
