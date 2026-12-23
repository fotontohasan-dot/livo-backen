const { isFreshTimestamp } = require('../../utils/callbackFreshness');
describe('callbackFreshness', () => {
  const now = 1700000000000;
  test('disabled by default (no tolerance configured)', () => {
    expect(isFreshTimestamp(1, now, {})).toBe(true);
    expect(isFreshTimestamp('garbage', now, {})).toBe(true);
  });
  test('enforces tolerance in seconds and milliseconds', () => {
    const env = { PROVIDER_CALLBACK_MAX_AGE_SECONDS: '300' };
    expect(isFreshTimestamp(now / 1000 - 299, now, env)).toBe(true);
    expect(isFreshTimestamp(now - 299000, now, env)).toBe(true);
    expect(isFreshTimestamp(now / 1000 - 301, now, env)).toBe(false);
    expect(isFreshTimestamp(now / 1000 + 301, now, env)).toBe(false);
    expect(isFreshTimestamp('garbage', now, env)).toBe(false);
  });
});
