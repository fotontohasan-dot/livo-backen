// No external sports API provider is configured; registry must stay empty
// and match sync must degrade gracefully (nothing to fetch).
const registry = require('../../services/providers');
describe('sports provider registry', () => {
  test('no providers enabled', () => {
    expect(registry.ADAPTERS).toEqual([]);
    expect(registry.getEnabledProviders()).toEqual([]);
  });
  test('sync interval has a safe floor', () => {
    expect(registry.getSyncIntervalMs()).toBeGreaterThanOrEqual(5 * 60 * 1000);
  });
});
