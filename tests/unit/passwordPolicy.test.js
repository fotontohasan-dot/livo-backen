// tests/unit/passwordPolicy.test.js
// ইউজার কমপক্ষে ৮, স্টাফ ১৪ অক্ষর; সহজে অনুমান করা যায় এমন পাসওয়ার্ড এবং নিজের নাম/ফোন/ইমেইল চলে না।
const { validatePassword, validateForAccount, COMMON_PASSWORDS, MIN_LENGTH, ADMIN_MIN_LENGTH, BCRYPT_COST } = require('../../utils/passwordPolicy');

const OWN = ['Rakib_99', '01712345678', 'rakib.hasan@example.test', 'Rakib Hasan'];
const reason = (p, own = []) => validatePassword(p, { own }).reason;

test('bcrypt cost অন্তত ১২', () => { expect(BCRYPT_COST).toBeGreaterThanOrEqual(12); });

test('ন্যূনতম দৈর্ঘ্য: ইউজার ৮, স্টাফ ১৪', () => {
  expect([MIN_LENGTH, ADMIN_MIN_LENGTH]).toEqual([8, 14]);
  for (const p of ['', 'ab12345', '1234567', null, undefined, ['k4Lmw-29xQvT']]) expect(reason(p)).toBe('auth_password_min_length');
  for (const account of [{ role: 'admin' }, { role: 'user', role_key: 'support' }]) {
    expect(validateForAccount('k4Lmw-29xQvT1', account)).toEqual({ valid: false, reason: 'profile_password_min_length_admin' });
    expect(validateForAccount('k4Lmw-29xQvT12', account)).toEqual({ valid: true });
  }
  expect(validateForAccount('k4Lmw-29', { role: 'user' })).toEqual({ valid: true });
});

test('তালিকার প্রতিটা পাসওয়ার্ড বাতিল, বড় হাতের অক্ষরেও', () => {
  for (const p of COMMON_PASSWORDS) if (p.length >= MIN_LENGTH) for (const v of [p, p.toUpperCase()]) expect([v, reason(v)]).toEqual([v, 'auth_password_common']);
});

test.each(['12345678', '87654321', 'abcdefgh', 'aaaaaaaa', '@@@@@@@@', 'Password2026!', 'qwerty99887', 'Bangladesh71', 'P@ssw0rd!!'])('%s → সহজ, বাতিল', (p) => {
  expect(reason(p)).toBe('auth_password_common');
});

test.each(['rakib_99', 'xRAKIB_99x', '01712345678', '1712345678ab', '+8801712345678', 'rakib.hasan1', 'RakibHasan55'])('%s → নিজের পরিচয়, বাতিল', (p) => {
  expect(reason(p, OWN)).toBe('auth_password_own_identity');
});

test.each(['SecurePass123', 'my-long-pass-42', 'k4Lmw-29', 'আমার-গোপন-শব্দ', '98127364', 'passionfruit7'])('%s → চলে', (p) => {
  expect(validatePassword(p, { own: OWN })).toEqual({ valid: true });
});

test('ছোট নাম হলে শুধু হুবহু মিল বাতিল; ফাঁকা পরিচয়ে কিছু আটকায় না', () => {
  expect(validatePassword('joy-k4Lmw', { own: ['joy', '', null, undefined] })).toEqual({ valid: true });
});
