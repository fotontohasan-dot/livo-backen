const { parseFilters } = require('../../services/homeCasino');

test('স্টুডিও ফিল্টার Scorpio পেজে কাজ করে, অন্য প্রোভাইডারে নয়', () => {
  expect(parseFilters({ provider: 'scorpio', brand: 'JILI' }).brand).toBe('JILI');
  expect(parseFilters({ provider: 'db-live', brand: 'JILI' }).brand).toBe('');
});
