// KYC documents: private kyc/ folder, never served by /media, only via the
// admin proxy with RBAC kyc_view. Upload validates type/size/magic bytes and
// fails friendly when no media store is configured.
process.env.FIREWALL_URL_SCAN = 'false';
const { getCsrfAgent, freshRequest, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { pool } = require('../../db');
const rbac = require('../../services/rbac');

// 1x1 transparent PNG
const PNG = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8Xw8AAwMCAO+ip1sAAAAASUVORK5CYII=',
  'base64');

async function registerAgent() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const row = (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0];
  return { agent, token, userId: row.id };
}

describe('KYC private folder', () => {
  const savedEnv = { ...process.env };
  beforeAll(() => { process.env.MEDIA_STORE = 'db'; });
  afterAll(() => { process.env = savedEnv; });

  test('upload lands in kyc/, direct /media is 404 for owner/other/anon, admin proxy serves it', async () => {
    const user = await registerAgent();
    const up = await user.agent.post('/extra/kyc/upload')
      .set('X-CSRF-Token', user.token)
      .attach('file', PNG, { filename: 'nid.png', contentType: 'image/png' });
    expect(up.status).toBe(200);
    expect(up.body.url).toMatch(/^\/media\/kyc\/\d{4}\/[0-9a-f-]+\.png$/);

    // Direct access: nobody gets it, not even the owner.
    expect((await user.agent.get(up.body.url)).status).toBe(404);
    const other = await registerAgent();
    expect((await other.agent.get(up.body.url)).status).toBe(404);
    expect((await freshRequest().get(up.body.url)).status).toBe(404);

    // Submit KYC with the uploaded document.
    const { extractCsrfToken } = require('../helpers/app');
    const page = await user.agent.get('/extra/kyc');
    const submit = await user.agent.post('/extra/kyc').type('form').send({
      full_name: 'Rahim Uddin', document_type: 'nid', document_number: 'NID-999',
      document_url: up.body.url, _csrf: extractCsrfToken(page.text),
    });
    expect(submit.status).toBe(302);
    const kyc = (await pool.query('SELECT id FROM kyc_requests WHERE user_id=$1', [user.userId])).rows[0];
    expect(kyc).toBeTruthy();

    // Admin without kyc_view: denied. Admin with kyc_view: served + audited.
    const noView = await registerAgent();
    await pool.query("UPDATE users SET role='admin' WHERE id=$1", [noView.userId]);
    const noRole = await rbac.createRole({ name: `NoKyc-${uniqueUsername()}`, permissions: { users_view: true } });
    await rbac.assignUserRole(noView.userId, noRole.key);
    const denied = await noView.agent.get(`/admin/kyc/${kyc.id}/document`);
    expect([302, 403]).toContain(denied.status);

    const admin = await registerAgent();
    await pool.query("UPDATE users SET role='admin' WHERE id=$1", [admin.userId]);
    const viewRole = await rbac.createRole({ name: `KycView-${uniqueUsername()}`, permissions: { kyc_view: true } });
    await rbac.assignUserRole(admin.userId, viewRole.key);
    const served = await admin.agent.get(`/admin/kyc/${kyc.id}/document`);
    expect(served.status).toBe(200);
    expect(served.headers['content-type']).toMatch(/image\/png/);
    expect(served.headers['cache-control']).toMatch(/no-store/);
    const audit = await pool.query(
      `SELECT COUNT(*)::int AS n FROM admin_logs WHERE admin_id=$1 AND action_type='KYC_DOCUMENT_VIEWED'`,
      [admin.userId]);
    expect(audit.rows[0].n).toBeGreaterThanOrEqual(1);
  }, 120000);

  test('upload rejects video, magic-byte mismatch, and oversize type claims', async () => {
    const user = await registerAgent();
    const mp4 = Buffer.concat([Buffer.from([0, 0, 0, 24]), Buffer.from('ftypisom'), Buffer.alloc(16)]);
    const video = await user.agent.post('/extra/kyc/upload')
      .set('X-CSRF-Token', user.token)
      .attach('file', mp4, { filename: 'doc.mp4', contentType: 'video/mp4' });
    expect(video.status).toBe(400);

    const fakePng = await user.agent.post('/extra/kyc/upload')
      .set('X-CSRF-Token', user.token)
      .attach('file', Buffer.from('not an image at all........'), { filename: 'doc.png', contentType: 'image/png' });
    expect(fakePng.status).toBe(400);

    const wrongExt = await user.agent.post('/extra/kyc/upload')
      .set('X-CSRF-Token', user.token)
      .attach('file', PNG, { filename: 'doc.jpg', contentType: 'image/jpeg' });
    expect(wrongExt.status).toBe(400);
  }, 120000);

  test('fabricated document_url is rejected on submit', async () => {
    const user = await registerAgent();
    const { extractCsrfToken } = require('../helpers/app');
    const page = await user.agent.get('/extra/kyc');
    await user.agent.post('/extra/kyc').type('form').send({
      full_name: 'Rahim Uddin', document_type: 'nid', document_number: 'NID-111',
      document_url: '/media/kyc/2026/00000000-0000-4000-8000-000000000000.png',
      _csrf: extractCsrfToken(page.text),
    });
    const rows = await pool.query('SELECT id FROM kyc_requests WHERE user_id=$1', [user.userId]);
    expect(rows.rows).toHaveLength(0);
  }, 120000);

  test('no media store configured: friendly 503, no crash', async () => {
    const user = await registerAgent();
    const keep = { ...process.env };
    delete process.env.MEDIA_STORE;
    for (const k of ['R2_ACCOUNT_ID', 'R2_ACCESS_KEY_ID', 'R2_SECRET_ACCESS_KEY', 'R2_BUCKET', 'R2_ENDPOINT']) delete process.env[k];
    try {
      const res = await user.agent.post('/extra/kyc/upload')
        .set('X-CSRF-Token', user.token)
        .attach('file', PNG, { filename: 'nid.png', contentType: 'image/png' });
      expect(res.status).toBe(503);
      expect(res.body.error).toBeTruthy();
    } finally {
      process.env = keep;
    }
  }, 120000);
});
