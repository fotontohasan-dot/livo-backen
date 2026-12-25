const { takaWords, takaNote, SMALL } = require('../../utils/takaWords');

test('টাকার অঙ্ক বাংলা কথায়', () => {
  expect(SMALL).toHaveLength(100);
  expect(new Set(SMALL).size).toBe(100);
  expect([100, '200.00', 500, 1550, 25000, 100000, 12345678].map(takaWords)).toEqual(['একশত টাকা', 'দুইশত টাকা', 'পাঁচশত টাকা',
    'এক হাজার পাঁচশত পঞ্চাশ টাকা', 'পঁচিশ হাজার টাকা', 'এক লক্ষ টাকা', 'এক কোটি তেইশ লক্ষ পঁয়তাল্লিশ হাজার ছয়শত আটাত্তর টাকা']);
  expect(takaWords('300.50')).toBe('তিনশত টাকা পঞ্চাশ পয়সা');
  expect(takaNote(500)).toBe(' (পাঁচশত টাকা)');
  expect([takaNote('abc'), takaNote(-5), takaNote(undefined)]).toEqual(['', '', '']);
});
