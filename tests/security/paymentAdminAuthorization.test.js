// Payment admin authorization: every /payment/admin/* route must pass the
// DB-backed admin check (role + ban + deleted, never the session role) AND
// the per-action RBAC permission. Deny is 403.
process.env.FIREWALL_URL_SCAN = 'false';
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { pool } = require('../../db');
const rbac = require('../../services/rbac');
const { confirmAdmin2FA } = require('../helpers/admin2fa');

async function registerAgent() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const row = (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0];
  return { agent, token, userId: row.id, username };
}

async function makeAdmin() {
  const u = await registerAgent();
  await pool.query("UPDATE users SET role='admin', role_key = 'super_admin' WHERE id=$1", [u.userId]);
  await confirmAdmin2FA(u.agent, u.userId);
  return u;
}

async function pendingDeposit(userId) {
  const r = await pool.query(
    `INSERT INTO payment_requests (user_id, type, method, amount, account_number, status)
     VALUES ($1,'deposit','bkash',1000,'01700000000','pending') RETURNING id`, [userId]);
  return r.rows[0].id;
}

async function bulkApprove(agent, token, id) {
  return agent.post('/payment/admin/payments/bulk-approve')
    .set('X-CSRF-Token', token).send({ ids: [id] });
}

describe('payment admin authorization (403 matrix)', () => {
  test('(a) sub-admin without payment permission gets 403', async () => {
    const admin = await makeAdmin();
    const role = await rbac.createRole({ name: `NoPay-${uniqueUsername()}`, permissions: { users_view: true } });
    await rbac.assignUserRole(admin.userId, role.key);
    const target = await registerAgent();
    const depId = await pendingDeposit(target.userId);
    const res = await bulkApprove(admin.agent, admin.token, depId);
    expect(res.status).toBe(403);
    const check = await pool.query('SELECT status FROM payment_requests WHERE id=$1', [depId]);
    expect(check.rows[0].status).toBe('pending');
  });

  test('(b) demoted admin (stale session + retained role_key) gets 403', async () => {
    const admin = await makeAdmin();
    const role = await rbac.createRole({ name: `Pay-${uniqueUsername()}`, permissions: { payments_approve: true } });
    await rbac.assignUserRole(admin.userId, role.key);
    // Demote in DB only; session still says admin, role_key retained.
    await pool.query("UPDATE users SET role='user' WHERE id=$1", [admin.userId]);
    const target = await registerAgent();
    const depId = await pendingDeposit(target.userId);
    const res = await bulkApprove(admin.agent, admin.token, depId);
    expect(res.status).toBe(403);
    const check = await pool.query('SELECT status FROM payment_requests WHERE id=$1', [depId]);
    expect(check.rows[0].status).toBe('pending');
  });

  test('(c) banned admin gets 403', async () => {
    const admin = await makeAdmin();
    await pool.query('UPDATE users SET is_banned=true WHERE id=$1', [admin.userId]);
    const target = await registerAgent();
    const depId = await pendingDeposit(target.userId);
    const res = await bulkApprove(admin.agent, admin.token, depId);
    expect(res.status).toBe(403);
    const check = await pool.query('SELECT status FROM payment_requests WHERE id=$1', [depId]);
    expect(check.rows[0].status).toBe('pending');
  });

  test('(d) normal user gets 403', async () => {
    const user = await registerAgent();
    const depId = await pendingDeposit(user.userId);
    const res = await bulkApprove(user.agent, user.token, depId);
    expect(res.status).toBe(403);
  });

  test('(e) legitimate permitted admin still works', async () => {
    const admin = await makeAdmin();
    const role = await rbac.createRole({ name: `PayOk-${uniqueUsername()}`, permissions: { payments_approve: true } });
    await rbac.assignUserRole(admin.userId, role.key);
    const target = await registerAgent();
    const depId = await pendingDeposit(target.userId);
    const res = await bulkApprove(admin.agent, admin.token, depId);
    expect(res.status).toBe(200);
    expect(res.body.succeeded).toBe(1);
  });

  test('single approve also requires payments_approve permission (403 without)', async () => {
    const admin = await makeAdmin();
    const role = await rbac.createRole({ name: `NoPay2-${uniqueUsername()}`, permissions: {} });
    await rbac.assignUserRole(admin.userId, role.key);
    const target = await registerAgent();
    const depId = await pendingDeposit(target.userId);
    const res = await admin.agent.post(`/payment/admin/approve/${depId}`)
      .set('X-CSRF-Token', admin.token).send({});
    expect(res.status).toBe(403);
    const check = await pool.query('SELECT status FROM payment_requests WHERE id=$1', [depId]);
    expect(check.rows[0].status).toBe('pending');
  });
});
