const { localizeName, localizeGames } = require('../../services/gameNameLocale');

describe('gameNameLocale (display only)', () => {
  // মালিকের নির্দেশ (১৮ ডিসেম্বর): সাইট বাংলা হোক বা ইংরেজি, গেমের নাম সবসময় ইংরেজিতে
  test('Chinese provider names are always shown in English, whatever the site language', () => {
    expect(localizeName('龙虎', 'en')).toBe('Dragon Tiger');
    expect(localizeName('龙虎', 'bn')).toBe('Dragon Tiger');
    expect(localizeName('宙斯', 'en')).toBe('Zeus');
    expect(localizeName('宙斯', 'bn')).toBe('Zeus');
    expect(localizeGames([{ id: 1, name: '宙斯' }], 'bn')[0].name).toBe('Zeus');
  });
  test('English or unknown names are left exactly as they are', () => {
    expect(localizeName('Dragon Tiger', 'bn')).toBe('Dragon Tiger');
    expect(localizeName('未知游戏', 'en')).toBe('未知游戏');
  });
  test('localizeGames returns copies and never mutates the originals', () => {
    const src = [{ id: 1, name: '宙斯', provider: 'db-slots' }];
    const out = localizeGames(src, 'en');
    expect(out[0].name).toBe('Zeus');
    expect(src[0].name).toBe('宙斯');
  });
});

describe('search by localized name', () => {
  const { providerNamesMatching } = require('../../services/gameNameLocale');
  test('English and Bengali names find the provider (Chinese) name', () => {
    expect(providerNamesMatching('zeus')).toContain('宙斯');
    expect(providerNamesMatching('dragon tiger')).toContain('龙虎');
    expect(providerNamesMatching('ড্রাগন টাইগার')).toContain('龙虎');
  });
  test('too-short or unknown queries match nothing', () => {
    expect(providerNamesMatching('z')).toEqual([]);
    expect(providerNamesMatching('no such game xyz')).toEqual([]);
  });
});
