// ---------------------------------------------------------------------------
// tests/unit/passwordPolicy.test.js
//
// মালিকের সিদ্ধান্ত (2026-12): পুরো সাইটে শুধু একটাই নিয়ম — কমপক্ষে ৬ অক্ষর।
// অক্ষর, সংখ্যা, চিহ্ন, সব এক রকম অক্ষর — যা খুশি চলবে।
// ---------------------------------------------------------------------------

const { validatePassword, MIN_LENGTH, ADMIN_MIN_LENGTH, BCRYPT_COST } = require('../../utils/passwordPolicy');

describe('পাসওয়ার্ড নীতি (utils/passwordPolicy.js)', () => {
  test('bcrypt cost অন্তত ১২', () => {
    expect(BCRYPT_COST).toBeGreaterThanOrEqual(12);
  });

  test('ন্যূনতম দৈর্ঘ্য: user ৮, admin ১০', () => {
    expect(MIN_LENGTH).toBe(8);
    expect(ADMIN_MIN_LENGTH).toBe(10);
    expect(validatePassword('a'.repeat(9), { minLength: ADMIN_MIN_LENGTH }).valid).toBe(false);
    expect(validatePassword('a'.repeat(10), { minLength: ADMIN_MIN_LENGTH }).valid).toBe(true);
  });

  describe('প্রত্যাখ্যান', () => {
    test.each([
      ['খালি', ''],
      ['৭ অক্ষর', 'ab12345'],
      ['৭ সংখ্যা', '1234567']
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
      '12345678',
      'abcdefgh',
      'ABCDEFGH',
      '@@@@....',
      'aaaaaaaa',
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
