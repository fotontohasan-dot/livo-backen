// ছোট/পুরোনো কী বদলানো: আগের মান *_PREVIOUS-এ রাখলে পুরোনো তথ্য খোলে, নতুন লেখা সবসময় নতুন কী দিয়ে।
const crypto = require('crypto');
const NAMES = ['KYC_ENCRYPTION_KEY', 'SETTINGS_ENCRYPTION_KEY', 'TELEGRAM_SETTINGS_KEY', 'BACKUP_ENCRYPTION_KEY', 'SESSION_SECRET',
  'SETTINGS_ENCRYPTION_KEY_PREVIOUS', 'BACKUP_ENCRYPTION_KEY_PREVIOUS'];
const saved = {};
beforeAll(() => NAMES.forEach((n) => { saved[n] = process.env[n]; }));
beforeEach(() => NAMES.forEach((n) => { delete process.env[n]; }));
afterAll(() => NAMES.forEach((n) => { if (saved[n] === undefined) delete process.env[n]; else process.env[n] = saved[n]; }));

const box = require('../../utils/secretBox');
const long = () => crypto.randomBytes(32).toString('hex');

test('আগের ছোট কী দিয়ে লেখা মান নতুন কী বসানোর পরও খোলে', () => {
  process.env.SETTINGS_ENCRYPTION_KEY = 'short-old';
  const packed = box.encrypt('2fa-secret');
  process.env.SETTINGS_ENCRYPTION_KEY = long();
  jest.spyOn(console, 'error').mockImplementationOnce(() => {});
  expect(box.decrypt(packed)).toBeNull(); // আগের মান না রাখলে হারায়
  process.env.SETTINGS_ENCRYPTION_KEY_PREVIOUS = 'short-old';
  expect(box.open(packed)).toMatchObject({ value: '2fa-secret', current: false, keyName: 'SETTINGS_ENCRYPTION_KEY_PREVIOUS' });
  const next = box.encrypt('2fa-secret');
  delete process.env.SETTINGS_ENCRYPTION_KEY_PREVIOUS;
  expect(box.open(next)).toMatchObject({ value: '2fa-secret', current: true, keyName: 'SETTINGS_ENCRYPTION_KEY' });
});

test('আগের কী দিয়ে কখনো নতুন কিছু লেখা হয় না', () => {
  process.env.SETTINGS_ENCRYPTION_KEY_PREVIOUS = 'short-old';
  expect(box.isAvailable()).toBe(false);
  expect(() => box.encrypt('x')).toThrow();
});

test('বুট যাচাই: *_PREVIOUS ছোট হলেও চলে, মূল কী ছোট হলে আটকায়', () => {
  const { validateEnv } = require('../../services/envValidator');
  const mode = process.env.NODE_ENV;
  process.env.NODE_ENV = 'production';
  try {
    process.env.KYC_ENCRYPTION_KEY = long();
    process.env.SETTINGS_ENCRYPTION_KEY = long();
    process.env.BACKUP_ENCRYPTION_KEY = long();
    process.env.SETTINGS_ENCRYPTION_KEY_PREVIOUS = 'a';
    process.env.BACKUP_ENCRYPTION_KEY_PREVIOUS = 'b';
    expect(validateEnv().errors.filter((e) => /ENCRYPTION_KEY/.test(e))).toEqual([]);
    process.env.SETTINGS_ENCRYPTION_KEY = 'short';
    expect(validateEnv().errors.some((e) => /SETTINGS_ENCRYPTION_KEY/.test(e))).toBe(true);
  } finally { process.env.NODE_ENV = mode; }
});

test('আগের কী দিয়ে নেওয়া ব্যাকআপ খোলে', () => {
  const load = () => { let m; jest.isolateModules(() => { m = require('../../services/backupManager'); }); return m; };
  process.env.BACKUP_ENCRYPTION_KEY = 'short-backup';
  const packed = load().packBuffer(Buffer.from('dump'));
  process.env.BACKUP_ENCRYPTION_KEY = long();
  const now = load();
  expect(() => now.unpackBuffer(packed)).toThrow();
  process.env.BACKUP_ENCRYPTION_KEY_PREVIOUS = 'short-backup';
  expect(now.unpackBuffer(packed).toString()).toBe('dump');
});
