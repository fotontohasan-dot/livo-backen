// রিগ্রেশন: GOOGLE_CLIENT_ID/GOOGLE_CLIENT_SECRET আগে services/envValidator.js-এর
// OPTIONAL_GROUPS-এ ছিল না — Email/SSLCommerz/VAPID/Telegram সবগুলোর জন্য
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

  const KEYS = ['KYC_ENCRYPTION_KEY', 'SETTINGS_ENCRYPTION_KEY', 'BACKUP_ENCRYPTION_KEY'];
  const setKeys = (over = {}) => Object.assign(process.env, { SESSION_SECRET: 'a'.repeat(64), ...Object.fromEntries(KEYS.map((k) => [k, k.repeat(2)])), ...over });
  const keyErrors = () => validateEnv().errors.filter((e) => KEYS.some((k) => e.includes(k)));

  test('production: তিনটি আলাদা কী থাকলে চলে; যেকোনোটা না থাকলে, ফাঁকা বা ছোট হলে error', () => {
    process.env.NODE_ENV = 'production';
    setKeys();
    expect(keyErrors()).toEqual([]);
    for (const key of KEYS) for (const bad of ['', '   ', 'k'.repeat(31)]) {
      setKeys({ [key]: bad });
      expect([key, bad, keyErrors().length]).toEqual([key, bad, 1]);
      expect(validateEnv().ok).toBe(false);
    }
  });

  test('production: যেকোনো দুটো কী একই হলে error, আর মান বার্তায় থাকে না', () => {
    process.env.NODE_ENV = 'production';
    for (const [a, b] of [[0, 1], [0, 2], [1, 2]]) {
      setKeys({ [KEYS[a]]: 'same-value-'.repeat(4), [KEYS[b]]: ` ${'same-value-'.repeat(4)} ` });
      const errors = keyErrors();
      expect(errors).toHaveLength(1);
      expect(errors[0]).toContain(KEYS[a]);
      expect(errors[0]).toContain(KEYS[b]);
      expect(errors[0]).not.toContain('same-value');
    }
  });

  test('টেস্ট/ডেভেলপমেন্টে কী না থাকলেও চলে', () => {
    process.env.NODE_ENV = 'test';
    setKeys();
    KEYS.forEach((k) => delete process.env[k]);
    expect(keyErrors()).toEqual([]);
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

describe('envValidator — Cloudflare', () => {
  const ORIGINAL_ENV = { ...process.env };
  afterEach(() => { process.env = { ...ORIGINAL_ENV }; });
  const check = (over) => { process.env = { ...ORIGINAL_ENV, NODE_ENV: 'production', ORIGIN_VERIFY_SECRET: '', TURNSTILE_SITE_KEY: '', TURNSTILE_SECRET_KEY: '', ...over }; return validateEnv(); };

  test('production: ছোট ORIGIN_VERIFY_SECRET-এ সার্ভার ওঠে না; মান বার্তায় নেই', () => {
    const { ok, errors } = check({ ORIGIN_VERIFY_SECRET: 'short-value-123' });
    expect(ok).toBe(false);
    expect(errors.join()).toMatch(/ORIGIN_VERIFY_SECRET/);
    expect(errors.join()).not.toContain('short-value-123');
    expect(check({ ORIGIN_VERIFY_SECRET: 'x'.repeat(32) }).errors.join()).not.toMatch(/ORIGIN_VERIFY/);
  });

  test('না থাকলে বুটে লাল সতর্কতা, দুটোর জন্যই', () => {
    const red = (r) => r.warnings.filter((w) => w.startsWith('🔴')).join();
    expect(red(check({}))).toMatch(/Turnstile[\s\S]*ORIGIN_VERIFY_SECRET/);
    expect(red(check({ ORIGIN_VERIFY_SECRET: 'x'.repeat(40), TURNSTILE_SITE_KEY: 'a', TURNSTILE_SECRET_KEY: 'b' }))).toBe('');
  });
});
