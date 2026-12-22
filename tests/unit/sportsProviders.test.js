// No external sports API provider is configured; registry must stay empty
// and match sync must degrade gracefully (nothing to fetch).
const registry = require('../../services/providers');
describe('sports provider registry', () => {
  const ORIGINAL = process.env.MATCH_SYNC_INTERVAL_MINUTES;
  afterEach(() => {
    if (ORIGINAL === undefined) delete process.env.MATCH_SYNC_INTERVAL_MINUTES;
    else process.env.MATCH_SYNC_INTERVAL_MINUTES = ORIGINAL;
  });
  test('no providers enabled', () => {
    expect(registry.ADAPTERS).toEqual([]);
    expect(registry.getEnabledProviders()).toEqual([]);
  });
  test('sync interval: default exactly 15 minutes', () => {
    delete process.env.MATCH_SYNC_INTERVAL_MINUTES;
    expect(registry.getSyncIntervalMs()).toBe(15 * 60 * 1000);
  });
  test('sync interval: unsafe values fall back to exactly 15 minutes', () => {
    for (const v of ['1', '0', '-5', 'abc']) {
      process.env.MATCH_SYNC_INTERVAL_MINUTES = v;
      expect(registry.getSyncIntervalMs()).toBe(15 * 60 * 1000);
    }
  });
  test('sync interval: configured 30 minutes is honoured exactly', () => {
    process.env.MATCH_SYNC_INTERVAL_MINUTES = '30';
    expect(registry.getSyncIntervalMs()).toBe(30 * 60 * 1000);
  });
});
