// D8: /internal/reset-admin must not exist when ADMIN_RESET_TOKEN is absent.
process.env.FIREWALL_URL_SCAN = 'false';
delete process.env.ADMIN_RESET_TOKEN;
const { freshRequest } = require('../helpers/app');

describe('/internal/reset-admin without ADMIN_RESET_TOKEN', () => {
  test('GET returns 404', async () => {
    const res = await freshRequest().get('/internal/reset-admin');
    expect(res.status).toBe(404);
  });
  test('POST is rejected (CSRF 403 before routing; route itself is unregistered)', async () => {
    const res = await freshRequest().post('/internal/reset-admin').type('form').send({ confirm: 'yes' });
    expect([403, 404]).toContain(res.status);
  });
});
