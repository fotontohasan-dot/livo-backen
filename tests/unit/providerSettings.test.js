// services/providerSettings.js — admin-panel provider credentials → process.env
process.env.SETTINGS_ENCRYPTION_KEY = 'test-settings-key';
delete process.env.DB_ESPORTS_MERCHANT_CODE;
delete process.env.DB_ESPORTS_SECRET_KEY;
process.env.DB_ESPORTS_CURRENCY = 'BDT';

// In-memory provider_settings table
const table = new Map();
function runQuery(sql, params = []) {
  if (/^SELECT env_key/i.test(sql)) {
    return { rows: [...table.entries()].map(([env_key, r]) => ({ env_key, ...r })) };
  }
  if (/^\s*INSERT INTO provider_settings/i.test(sql)) {
    table.set(params[0], { value: params[1], is_secret: params[2], updated_at: new Date() });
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
