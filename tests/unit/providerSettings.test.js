// services/providerSettings.js — admin-panel provider credentials → process.env
process.env.SETTINGS_ENCRYPTION_KEY = 'test-settings-key';
delete process.env.DB_ESPORTS_MERCHANT_CODE;
delete process.env.DB_ESPORTS_SECRET_KEY;
process.env.DB_ESPORTS_CURRENCY = 'BDT';

// In-memory provider_settings table
const table = new Map();
function runQuery(sql, params = []) {
  if (/^SELECT env_key/i.test(sql)) {
    const rows = [...table.entries()].map(([env_key, r]) => ({ env_key, ...r }));
    return { rows: /is_secret = true/.test(sql) ? rows.filter((r) => r.is_secret) : rows };
  }
  if (/^\s*INSERT INTO provider_settings/i.test(sql)) {
    table.set(params[0], { value: params[1], is_secret: params[2], updated_at: new Date() });
    return { rows: [] };
  }
  if (/^UPDATE provider_settings/i.test(sql)) {
    table.get(params[0]).value = params[1];
    return { rows: [] };
  }
  if (/^DELETE FROM provider_settings/i.test(sql)) {
    for (const k of params[0]) table.delete(k);
    return { rows: [] };
  }
  return { rows: [] };
}
jest.mock('../../db', () => ({
  pool: {
    query: jest.fn(async (sql, params) => runQuery(sql, params)),
    connect: jest.fn(async () => ({ query: async (sql, params) => runQuery(sql, params), release: () => {} }))
  }
}));
jest.mock('../../services/liveCasinoService', () => ({ reloadConfig: jest.fn(), configProblems: () => [] }));

const ps = require('../../services/providerSettings');

beforeEach(async () => { table.clear(); await ps.load(); });

test('saved values reach process.env, secrets are encrypted at rest and masked in the view', async () => {
  const out = await ps.saveFromForm({
    f__DB_ESPORTS_MERCHANT_CODE: '1790018173194',
    f__DB_ESPORTS_SECRET_KEY: 'super-secret-key-1234'
  }, 1);
  expect(out.errors).toEqual([]);
  expect(out.providers).toEqual(['db-esports']);
  expect(process.env.DB_ESPORTS_MERCHANT_CODE).toBe('1790018173194');
  expect(process.env.DB_ESPORTS_SECRET_KEY).toBe('super-secret-key-1234');

  const raw = table.get('DB_ESPORTS_SECRET_KEY');
  expect(raw.is_secret).toBe(true);
  expect(raw.value).not.toContain('super-secret');

  const esports = ps.view().find((p) => p.id === 'db-esports');
  const secret = esports.fields.find((f) => f.key === 'DB_ESPORTS_SECRET_KEY');
  expect(secret.value).toBe('');
  expect(secret.masked).toBe('••••1234');
  expect(JSON.stringify(ps.view())).not.toContain('super-secret');
});

test('empty secret keeps the saved one; clear removes it and restores the env', async () => {
  await ps.saveFromForm({ f__DB_ESPORTS_SECRET_KEY: 'abcdefgh' }, 1);
  await ps.saveFromForm({ f__DB_ESPORTS_SECRET_KEY: '' }, 1);
  expect(process.env.DB_ESPORTS_SECRET_KEY).toBe('abcdefgh');
  await ps.saveFromForm({ clear__DB_ESPORTS_SECRET_KEY: '1' }, 1);
  expect(process.env.DB_ESPORTS_SECRET_KEY).toBeUndefined();
});

test('admin value overrides the server env and removing it restores the env value', async () => {
  await ps.saveFromForm({ f__DB_ESPORTS_CURRENCY: 'CNY' }, 1);
  expect(process.env.DB_ESPORTS_CURRENCY).toBe('CNY');
  await ps.saveFromForm({ f__DB_ESPORTS_CURRENCY: '' }, 1);
  expect(process.env.DB_ESPORTS_CURRENCY).toBe('BDT');
});

test('unknown keys are ignored and bad values are rejected', async () => {
  const before = process.env.NODE_OPTIONS;
  const out = await ps.saveFromForm({
    f__NODE_OPTIONS: '--require /tmp/x.js',
    f__DB_ESPORTS_API_URL: 'javascript:alert(1)',
    f__DB_LIVE_WALLET_MODE: 'free-money',
    f__DB_LIVE_RATE: '-1'
  }, 1);
  expect(out.errors.length).toBe(3);
  expect(table.size).toBe(0);
  expect(process.env.NODE_OPTIONS).toBe(before);
});

describe('encryption key change', () => {
  const secretBox = require('../../utils/secretBox');
  const KEY = 'DB_ESPORTS_SECRET_KEY';
  const status = () => ps.view().find((p) => p.id === 'db-esports').fields.find((f) => f.key === KEY).keyStatus;
  const names = ['SETTINGS_ENCRYPTION_KEY', 'TELEGRAM_SETTINGS_KEY', 'BACKUP_ENCRYPTION_KEY', 'SESSION_SECRET'];
  const saved = Object.fromEntries(names.map((n) => [n, process.env[n]]));
  const only = (env) => names.forEach((n) => { if (env[n]) process.env[n] = env[n]; else delete process.env[n]; });
  afterEach(() => only(saved));

  test.each(names.slice(1))('value written under %s still opens after a dedicated key is added, and moves to it on the next save', async (legacy) => {
    only({ [legacy]: 'legacy-key-value' });
    await ps.saveFromForm({ [`f__${KEY}`]: 'my-provider-secret' }, 1);
    only({ [legacy]: 'legacy-key-value', SETTINGS_ENCRYPTION_KEY: 'dedicated-key-value' });
    await ps.load();
    expect(process.env[KEY]).toBe('my-provider-secret');
    expect(status()).toBe('ok');
    expect(secretBox.open(table.get(KEY).value).current).toBe(false);

    await ps.saveFromForm({ [`f__${KEY}`]: '', f__DB_ESPORTS_CURRENCY: 'CNY' }, 1);
    only({ SETTINGS_ENCRYPTION_KEY: 'dedicated-key-value' });
    expect(secretBox.open(table.get(KEY).value)).toEqual({ value: 'my-provider-secret', current: true, keyName: 'SETTINGS_ENCRYPTION_KEY' });
  });

  test('no key opens it: status asks to re-enter, a save leaves it alone, typing it again repairs it', async () => {
    only({ SESSION_SECRET: 'old-one' });
    await ps.saveFromForm({ [`f__${KEY}`]: 'my-provider-secret' }, 1);
    only({ SETTINGS_ENCRYPTION_KEY: 'dedicated-key-value', SESSION_SECRET: 'new-one' });
    const log = jest.spyOn(console, 'error').mockImplementation(() => {});
    await ps.load();
    expect(status()).toBe('unreadable');
    const before = table.get(KEY).value;
    await ps.saveFromForm({ f__DB_ESPORTS_CURRENCY: 'CNY' }, 1);
    expect(table.get(KEY).value).toBe(before);
    await ps.saveFromForm({ [`f__${KEY}`]: 'typed-again-secret' }, 1);
    expect(status()).toBe('ok');
    expect(JSON.stringify(ps.view())).not.toContain('typed-again');
    expect(log.mock.calls.join()).not.toContain('provider-secret');
    log.mockRestore();
  });
});
