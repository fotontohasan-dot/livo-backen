// রিগ্রেশন: GOOGLE_CLIENT_ID/GOOGLE_CLIENT_SECRET আগে services/envValidator.js-এর
// OPTIONAL_GROUPS-এ ছিল না — Cloudinary/Email/SSLCommerz/VAPID/Telegram সবগুলোর জন্য
// আংশিক কনফিগারেশন (একটা কী সেট, অন্যটা নেই) বুট-টাইমে warning দিলেও Google OAuth-এর
// জন্য কোনো সংকেত ছিল না, ফলে অপারেটর একটা টাইপো/আংশিক পেস্ট করা credential নিয়ে কিছু না
// জেনেই সার্ভার চালিয়ে যেতে পারতেন (Google লগইন বাটন নীরবে no-op হয়ে যেত)।
const { validateEnv } = require('../../services/envValidator');

describe('envValidator — Google OAuth আংশিক কনফিগারেশন সতর্কতা', () => {
  const ORIGINAL_ENV = { ...process.env };

  afterEach(() => {
    process.env = { ...ORIGINAL_ENV };
  });

  test('শুধু GOOGLE_CLIENT_ID সেট থাকলে (SECRET নেই) warning আসে', () => {
    delete process.env.GOOGLE_CLIENT_SECRET;
    process.env.GOOGLE_CLIENT_ID = 'some-client-id.apps.googleusercontent.com';
    const { warnings } = validateEnv();
    expect(warnings.some(w => w.includes('Google OAuth'))).toBe(true);
  });

  test('দুটোই সেট থাকলে বা দুটোই অনুপস্থিত থাকলে Google OAuth নিয়ে কোনো warning আসে না', () => {
    delete process.env.GOOGLE_CLIENT_ID;
    delete process.env.GOOGLE_CLIENT_SECRET;
    let { warnings } = validateEnv();
    expect(warnings.some(w => w.includes('Google OAuth'))).toBe(false);

    process.env.GOOGLE_CLIENT_ID = 'id';
    process.env.GOOGLE_CLIENT_SECRET = 'secret';
    ({ warnings } = validateEnv());
    expect(warnings.some(w => w.includes('Google OAuth'))).toBe(false);
  });
});

describe('envValidator — SESSION_SECRET fail-fast (64+)', () => {
  const ORIGINAL_ENV = { ...process.env };
  afterEach(() => { process.env = { ...ORIGINAL_ENV }; });

  test('production: missing SESSION_SECRET is an error', () => {
    process.env.NODE_ENV = 'production';
    delete process.env.SESSION_SECRET;
    const { ok, errors } = validateEnv();
    expect(ok).toBe(false);
    expect(errors.some(e => e.includes('SESSION_SECRET'))).toBe(true);
  });

  test('production: 63-char SESSION_SECRET is an error, 64-char passes', () => {
    process.env.NODE_ENV = 'production';
    process.env.SESSION_SECRET = 'a'.repeat(63);
    expect(validateEnv().errors.some(e => e.includes('SESSION_SECRET'))).toBe(true);
    process.env.SESSION_SECRET = 'a'.repeat(64);
    expect(validateEnv().errors.some(e => e.includes('SESSION_SECRET'))).toBe(false);
  });

  test('production: unset SETTINGS_ENCRYPTION_KEY warns but does not fail', () => {
    process.env.NODE_ENV = 'production';
    process.env.SESSION_SECRET = 'a'.repeat(64);
    delete process.env.SETTINGS_ENCRYPTION_KEY;
    const { errors, warnings } = validateEnv();
    expect(errors.some(e => e.includes('SETTINGS_ENCRYPTION_KEY'))).toBe(false);
    expect(warnings.some(w => w.includes('SETTINGS_ENCRYPTION_KEY'))).toBe(true);
  });

  test('production: weak SETTINGS_ENCRYPTION_KEY is an error', () => {
    process.env.NODE_ENV = 'production';
    process.env.SESSION_SECRET = 'a'.repeat(64);
    process.env.SETTINGS_ENCRYPTION_KEY = 'short';
    expect(validateEnv().errors.some(e => e.includes('SETTINGS_ENCRYPTION_KEY'))).toBe(true);
  });
});

describe('envMode — production unless explicitly development/test', () => {
  const { isProductionEnv } = require('../../utils/envMode');
  const ORIGINAL_ENV = { ...process.env };
  afterEach(() => { process.env = { ...ORIGINAL_ENV }; });

  test.each([
    [undefined, true], ['', true], ['production', true], ['staging', true],
    ['prod', true], ['Production', true], ['development', false],
    ['test', false], ['TEST', false], [' development ', false],
  ])('NODE_ENV=%p -> production=%p', (value, expected) => {
    expect(isProductionEnv(value === undefined ? {} : { NODE_ENV: value })).toBe(expected);
  });

  test.each([undefined, 'staging', 'prod'])(
    'NODE_ENV=%p: missing SESSION_SECRET is a boot error, not a warning',
    (value) => {
      if (value === undefined) delete process.env.NODE_ENV;
      else process.env.NODE_ENV = value;
      delete process.env.SESSION_SECRET;
      const { ok, errors } = validateEnv();
      expect(ok).toBe(false);
      expect(errors.some(e => e.includes('SESSION_SECRET'))).toBe(true);
    }
  );

  test('worker.js and server.js run the same startup validation as app.js', () => {
    const fs = require('fs');
    const path = require('path');
    for (const file of ['worker.js', 'server.js', 'app.js']) {
      const src = fs.readFileSync(path.join(__dirname, '../..', file), 'utf8');
      expect(src).toMatch(/envValidator'\)\.runStartupValidation\(\)/);
    }
  });
});
