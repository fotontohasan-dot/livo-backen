const { mixHot } = require('../../services/homeCasino');

const g = (id, name, tab, provider, rn = 1) => ({ id, name, tab, provider, rn });

test('গরম গ্রিড: পরপর একই ধরন নয়, ডুপ্লিকেট নয়, প্রতি গ্রুপে সীমা', () => {
  const rows = [
    g(1, 'A', 'slots', 'x', 1), g(2, 'B', 'slots', 'x', 2), g(3, 'C', 'slots', 'x', 3),
    g(4, 'D', 'live', 'y', 1), g(5, 'a ', 'poker', 'y', 1), g(6, 'E', 'poker', 'y', 2), g(7, 'F', 'live', 'y', 2)
  ];
  const out = mixHot(rows, [g(7, 'F', 'live', 'y')], 2, 30);
  expect(out.map((x) => x.id)).toEqual([1, 4, 2, 6]);
});
