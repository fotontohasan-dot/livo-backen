// Unconfigured provider callback routes return 404 (route does not exist
// until configured). Configured e-wallet still reaches signature checks.
process.env.FIREWALL_URL_SCAN = 'false';
const { freshRequest } = require('../helpers/app');

describe('unconfigured provider callbacks -> 404', () => {
  const saved = { ...process.env };
  afterEach(() => { process.env = { ...saved }; });

  test('panda/esports/slots/scorpio/db-live unconfigured -> 404', async () => {
    for (const k of Object.keys(process.env)) {
      if (/^(PANDA_SPORTS|DB_ESPORTS|DB_SLOTS|SCORPIO|DB_LIVE|LIVE_CASINO)_/.test(k)) delete process.env[k];
    }
    for (const path of [
      '/wallet-callback/panda-sports/status',
      '/wallet-callback/db-esports/transfer',
      '/wallet-callback/db-slots/balanceChange',
      '/wallet-callback/plexaris',
      '/wallet-callback/db-live/betConfirm',
    ]) {
      const res = await freshRequest().post(path).send('{}');
      expect([path, res.status]).toEqual([path, 404]);
    }
  }, 60000);

  test('e-wallet provider without secret -> 404; with secret -> signature check (401)', async () => {
    delete process.env.WALLET_CALLBACK_BKASH_SECRET;
    expect((await freshRequest().post('/wallet-callback/bkash').send('{}')).status).toBe(404);
    process.env.WALLET_CALLBACK_BKASH_SECRET = 'test-secret-value';
    expect((await freshRequest().post('/wallet-callback/bkash').send('{}')).status).toBe(401);
  }, 60000);
});
