// ---------------------------------------------------------------------------
// tests/unit/passwordPolicy.test.js
//
// মালিকের সিদ্ধান্ত (2026-12): পুরো সাইটে শুধু একটাই নিয়ম — কমপক্ষে ৬ অক্ষর।
// অক্ষর, সংখ্যা, চিহ্ন, সব এক রকম অক্ষর — যা খুশি চলবে।
// ---------------------------------------------------------------------------

const { validatePassword, MIN_LENGTH, BCRYPT_COST } = require('../../utils/passwordPolicy');

describe('পাসওয়ার্ড নীতি (utils/passwordPolicy.js)', () => {
  test('bcrypt cost অন্তত ১২', () => {
    expect(BCRYPT_COST).toBeGreaterThanOrEqual(12);
  });

  test('ন্যূনতম দৈর্ঘ্য ৬', () => {
    expect(MIN_LENGTH).toBe(6);
  });

  describe('প্রত্যাখ্যান', () => {
    test.each([
      ['খালি', ''],
      ['৫ অক্ষর', 'ab123'],
      ['৫ সংখ্যা', '12345']
    ])('%s → বাতিল', (_label, password) => {
      const result = validatePassword(password);
      expect(result.valid).toBe(false);
      expect(result.reason).toBe('auth_password_min_length');
    });

    test('null/undefined ক্র্যাশ করে না', () => {
      expect(validatePassword(null).valid).toBe(false);
      expect(validatePassword(undefined).valid).toBe(false);
    });
  });

  describe('গ্রহণ — ৬ বা তার বেশি অক্ষর হলে যা খুশি', () => {
    test.each([
      '123456',
      'abcdef',
      'ABCDEFG',
      '@@@...',
      'aaaaaa',
      'password',
      'SecurePass123',
      'my-long-pass-42'
    ])('%s → গৃহীত', (password) => {
      expect(validatePassword(password).valid).toBe(true);
    });

    test('ইউজারনেম থাকলেও চলে', () => {
      expect(validatePassword('rakib1234', { username: 'rakib1234' }).valid).toBe(true);
    });
  });
});
