'use strict';
const path = require('path');
const names = require('../../services/gameNames');
const manifest = require(path.join('..', '..', 'public', 'images', 'games', 'manifest.json'));

describe('gameNames — চীনা নামের ইংরেজি/বাংলা প্রদর্শন', () => {
  test('DB Slots: সাইটের ভাষা অনুযায়ী নাম', () => {
    const g = { provider: 'db-slots', name: '大闹天宫', provider_game_id: '1745' };
    expect(names.displayName(g, 'en')).toBe('Havoc in Heaven');
    expect(names.displayName(g, 'bn')).toBe('হ্যাভক ইন হেভেন');
  });

  test('DB Live: provider_game_id (type-NNNN) দিয়ে, DB-তে নাম যা-ই থাকুক', () => {
    const g = { provider: 'db-live', name: '龙虎', provider_game_id: 'type-2006' };
    expect(names.displayName(g, 'en')).toBe('Dragon Tiger');
    expect(names.displayName(g, 'bn')).toBe('ড্রাগন টাইগার');
    expect(names.displayName({ provider: 'db-live', name: 'x', provider_game_id: 'lobby' }, 'en')).toBe('DB Live Casino');
  });

  test('অজানা নাম ও অন্য প্রোভাইডারের নাম অপরিবর্তিত', () => {
    expect(names.displayName({ provider: 'scorpio', name: 'Gates of Olympus', provider_game_id: 'a1' }, 'bn')).toBe('Gates of Olympus');
    expect(names.displayName({ provider: 'db-slots', name: '未知游戏', provider_game_id: '9' }, 'en')).toBe('未知游戏');
  });

  test('localizeGames আসল নাম name_original-এ রাখে, বাকি গেম ছোঁয় না', () => {
    const out = names.localizeGames([
      { provider: 'db-slots', name: '宙斯', provider_game_id: '1' },
      { provider: 'scorpio', name: 'Zeus Wild', provider_game_id: '2' }
    ], 'en');
    expect(out[0]).toMatchObject({ name: 'Zeus', name_original: '宙斯' });
    expect(out[1].name).toBe('Zeus Wild');
  });

  test('ইংরেজি/বাংলায় সার্চ করলে চীনা নাম ও DB Live টাইপ মেলে; চীনা সার্চে কিছু যোগ হয় না', () => {
    expect(names.searchKeys('zeus').names).toContain('宙斯');
    expect(names.searchKeys('টাইগার').liveIds).toContain('type-2006');
    expect(names.searchKeys('宙斯')).toEqual({ names: [], liveIds: [] });
    expect(names.searchKeys('a')).toEqual({ names: [], liveIds: [] });
  });

  test('ম্যানিফেস্টের প্রতিটা DB Slots গেমের অনুবাদ আছে', () => {
    const missing = Object.values(manifest['db-slots'])
      .filter((v) => v !== '__default__')
      .map((v) => v.replace(/\.[a-z0-9]+$/i, ''))
      .filter((n) => names.displayName({ provider: 'db-slots', name: n, provider_game_id: '1' }, 'en') === n);
    expect(missing).toEqual([]);
  });
});
