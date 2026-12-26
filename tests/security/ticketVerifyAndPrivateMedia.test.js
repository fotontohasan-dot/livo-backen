process.env.FIREWALL_URL_SCAN = 'false';
const { getCsrfAgent, freshRequest, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken } = require('../helpers/app');
const { pool } = require('../../db');
const rbac = require('../../services/rbac');
const PNG = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8Xw8AAwMCAO+ip1sAAAAASUVORK5CYII=', 'base64');
async function registerAgent() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const row = (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0];
  return { agent, token, userId: row.id };
}
async function makeStaff(permissions) {
  const u = await registerAgent();
  await pool.query("UPDATE users SET role='admin', role_key = 'super_admin' WHERE id=$1", [u.userId]);
  const role = await rbac.createRole({ name: `Staff-${uniqueUsername()}`, permissions });
  await rbac.assignUserRole(u.userId, role.key);
  return u;
}
describe('ticket verify + private media ownership', () => {
  test('verify: anon/user denied, GET does not mark used, POST+CSRF marks used once', async () => {
    const owner = await registerAgent();
    const ev = (await pool.query(`INSERT INTO ticket_events (title, venue, event_date, status) VALUES ('Gate Test','Stadium',NOW()+INTERVAL '7 days','on_sale') RETURNING id`)).rows[0];
    const cat = (await pool.query(`INSERT INTO ticket_categories (event_id,name,price,total_qty,max_per_user) VALUES ($1,'General',100,10,4) RETURNING id`, [ev.id])).rows[0];
    const order = (await pool.query(`INSERT INTO ticket_orders (order_ref,user_id,event_id,category_id,qty,unit_price,total,status) VALUES ($1,$2,$3,$4,1,100,100,'paid') RETURNING id`,
      [`ORD-${uniqueUsername()}`, owner.userId, ev.id, cat.id])).rows[0];
    const code = `TCK${uniqueUsername().replace(/[^A-Za-z0-9]/g, '').toUpperCase()}XYZ`;
    await pool.query(`INSERT INTO issued_tickets (order_id, ticket_code, status) VALUES ($1,$2,'valid')`, [order.id, code]);

    expect((await freshRequest().get(`/tickets/verify/${code}`)).status).toBe(403);
    expect((await owner.agent.get(`/tickets/verify/${code}`)).status).toBe(403);
    const noPerm = await makeStaff({ users_view: true });
    expect([302, 403]).toContain((await noPerm.agent.get(`/tickets/verify/${code}`)).status);

    const staff = await makeStaff({ tickets_verify: true });
    const seen = await staff.agent.get(`/tickets/verify/${code}`);
    expect(seen.status).toBe(200);
    expect(seen.body.valid).toBe(true);
    let st = (await pool.query('SELECT status FROM issued_tickets WHERE ticket_code=$1', [code])).rows[0];
    expect(st.status).toBe('valid');

    const noCsrf = await staff.agent.post(`/tickets/verify/${code}`).type('form').send({});
    expect(noCsrf.status).toBe(403);
    st = (await pool.query('SELECT status FROM issued_tickets WHERE ticket_code=$1', [code])).rows[0];
    expect(st.status).toBe('valid');

    const page = await staff.agent.get('/tickets');
    const done = await staff.agent.post(`/tickets/verify/${code}`).type('form')
      .send({ _csrf: extractCsrfToken(page.text) || seen.body.csrfToken });
    expect(done.status).toBe(200);
    st = (await pool.query('SELECT status FROM issued_tickets WHERE ticket_code=$1', [code])).rows[0];
    expect(st.status).toBe('used');
  }, 120000);
  test('chat upload refused with a clear message; every old /media link is a plain 404', async () => {
    const owner = await registerAgent();
    const up = await owner.agent.post('/chat/upload').set('X-CSRF-Token', owner.token)
      .attach('file', PNG, { filename: 'proof.png', contentType: 'image/png' });
    expect(up.status).toBe(503);
    expect(up.body.code).toBe('UPLOADS_DISABLED');
    const url = '/media/chat/2026/0b6c7a1e-1111-4222-8333-944455556666.png';
    await pool.query(`INSERT INTO chat_messages (sender_id, message, is_admin, file_url, file_type, created_at) VALUES ($1,'old',false,$2,'image',NOW())`, [owner.userId, url]);
    const staff = await makeStaff({ support_view: true });
    for (const who of [owner.agent, staff.agent, freshRequest()]) {
      for (const u of [url, '/media/popups/2026/a.png', '/media/docs/2026/a.png', '/media/%2e%2e/%2e%2e/etc/passwd', '/media/']) {
        const r = await who.get(u);
        expect(r.status).toBe(404);
        expect(r.text || '').not.toMatch(/root:/);
      }
    }
    // the conversation itself still loads
    expect((await owner.agent.get('/chat/history')).body[0].message).toBe('old');
  }, 120000);
});
