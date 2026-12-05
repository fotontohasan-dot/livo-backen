const { resetTokenTtlMinutes } = require('../../utils/resetTokenTtl');

describe('resetTokenTtlMinutes', () => {
  const orig = process.env.RESET_TOKEN_TTL_MINUTES;
  afterEach(() => { if (orig === undefined) delete process.env.RESET_TOKEN_TTL_MINUTES; else process.env.RESET_TOKEN_TTL_MINUTES = orig; });

  test.each([
    [undefined, 15], ['', 15], ['abc', 15], ['0', 15], ['-3', 15],
    ['5', 5], ['15', 15], ['30', 30], ['60', 60],
    ['1', 5], ['600', 60], ['10.9', 10]
  ])('RESET_TOKEN_TTL_MINUTES=%p → %p', (value, expected) => {
    if (value === undefined) delete process.env.RESET_TOKEN_TTL_MINUTES; else process.env.RESET_TOKEN_TTL_MINUTES = value;
    expect(resetTokenTtlMinutes()).toBe(expected);
  });
});
