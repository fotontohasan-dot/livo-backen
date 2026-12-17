// DB Gaming auto-suspend scope:
//  - background bet-record pulls are tracked as "casino:<id>:records", so a failing data feed
//    can never suspend (hide) the game itself ("casino:<id>")
//  - every DB adapter has probe(): a real signed call under "casino:<id>", so an auto-suspended
//    provider without a game-list API (eSports, Panda) can resume by itself
const calls = [];
jest.mock('../../utils/integrationHttp', () => ({
  integrationFetch: jest.fn(async (name) => {
    calls.push(name);
    return { ok: true, status: 200, text: async () => '{}', headers: { get: () => null } };
  })
}));

const ENV = {
  DB_ESPORTS_API_URL: 'https://api.example.com', DB_ESPORTS_DATA_URL: 'https://data.example.com',
  DB_ESPORTS_MERCHANT_CODE: 'M1', DB_ESPORTS_SECRET_KEY: 'k1',
  PANDA_SPORTS_API_URL: 'https://panda.example.com', PANDA_SPORTS_MERCHANT_CODE: 'P1', PANDA_SPORTS_SECRET_KEY: 'k2',
  DB_SLOTS_API_URL: 'https://slots.example.com', DB_SLOTS_DATA_URL: 'https://slotsdata.example.com',
  DB_SLOTS_MERCHANT_CODE: 'S1', DB_SLOTS_SECRET_KEY: '0123456789abcdef', DB_SLOTS_AES_IV: '0123456789abcdef'
};
const saved = {};
beforeAll(() => { for (const [k, v] of Object.entries(ENV)) { saved[k] = process.env[k]; process.env[k] = v; } });
afterAll(() => { for (const k of Object.keys(ENV)) { if (saved[k] === undefined) delete process.env[k]; else process.env[k] = saved[k]; } });
beforeEach(() => { calls.length = 0; });

const { readConfig } = require('../../services/dbGaming/config');

test('eSports record pull is tracked apart from the game', async () => {
  const pull = require('../../services/dbGaming/esportsPull');
  const cfg = readConfig('db-esports');
  await pull.fetchPage(cfg, Object.keys(pull.FEEDS)[0], { start: new Date(Date.now() - 60000), end: new Date() }).catch(() => {});
  expect(calls).toEqual(['casino:db-esports:records']);
});

test('generic betRecords call is tracked apart from the game', async () => {
  const client = require('../../services/dbGaming/client');
  const cfg = readConfig('panda-sports');
  await client.call(cfg, 'betRecords', { startTime: '1', endTime: '2', page: 1, pageSize: 10 }).catch(() => {});
  expect(calls[0]).toBe('casino:panda-sports:records');
  calls.length = 0;
  await client.call(cfg, 'balance', { account: 'x' }).catch(() => {});
  expect(calls[0]).toBe('casino:panda-sports');
});

test('slots order pull is tracked apart; the game list call is not', async () => {
  const slotsApi = require('../../services/dbGaming/slotsApi');
  const cfg = readConfig('db-slots');
  await slotsApi.queryGameOrders(cfg, { beginTime: 1, endTime: 2 }).catch(() => {});
  expect(calls).toEqual(['casino:db-slots:records']);
  calls.length = 0;
  await slotsApi.gameConfig(cfg).catch(() => {});
  expect(calls).toEqual(['casino:db-slots']);
});

test.each(['db-esports', 'panda-sports', 'db-slots'])('%s adapter probe makes a real call under its own name', async (id) => {
  const adapter = require('../../services/casinoProviders/dbGamingAdapter').create(id);
  expect(typeof adapter.probe).toBe('function');
  await adapter.probe();
  expect(calls.length).toBeGreaterThan(0);
  expect(calls.every((n) => n === `casino:${id}`)).toBe(true);
});

test('scheduler registers adapter.probe in preference to fetchGames', () => {
  const src = require('fs').readFileSync(require.resolve('../../services/scheduler.js'), 'utf8');
  expect(src).toMatch(/registerProbe\(`casino:\$\{a\.name\}`,\s*\(\)\s*=>\s*\(typeof a\.probe === 'function' \? a\.probe\(\) : a\.fetchGames\(\)\)\)/);
});
