// /internal/reset-admin কোনো অবস্থাতেই নেই, পুরনো ADMIN_RESET_TOKEN সেট থাকলেও; রিকভারি শুধু scripts/resetAdmin.js দিয়ে।
const TOKEN = 'reset-token-for-regression-test-only';
Object.assign(process.env, { FIREWALL_URL_SCAN: 'false', ADMIN_RESET_TOKEN: TOKEN, NEW_ADMIN_EMAIL: 'secret-admin@internal.example', NEW_ADMIN_PASSWORD: 'SuperSecretAdminPassword123' });
const { getCsrfAgent } = require('../helpers/app');
const { pool } = require('../../db');

test.each(['/internal/reset-admin', '/internal/reset-admin/status', '/reset-admin'])('%s → 404, কোনো অ্যাকাউন্ট তৈরি হয় না', async (path) => {
  const { agent, token } = await getCsrfAgent('/login');
  for (const res of [
    await agent.get(path).set('x-admin-reset-token', TOKEN),
    await agent.post(path).set('x-admin-reset-token', TOKEN).type('form').send({ confirm: 'yes', token: TOKEN, _csrf: token })
  ]) {
    expect(res.status).toBe(404);
    expect(res.text).not.toContain('secret-admin@internal.example');
  }
  expect((await pool.query('SELECT 1 FROM users WHERE email = $1', ['secret-admin@internal.example'])).rowCount).toBe(0);
});
