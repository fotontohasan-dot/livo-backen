// Real stale-session proof for every /payment/admin/* route.
//
// A stale session is built honestly: register, promote in DB, make ONE
// successful admin request so the stored session itself says role='admin'
// (asserted against user_sessions), then change only the DB row. The next
// request must be denied by the DB-backed gate, never by the session role.
process.env.FIREWALL_URL_SCAN = 'false';
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { admin2faCode, enableAdmin2FA, confirmAdmin2FA } = require('../helpers/admin2fa');
const { pool } = require('../../db');
const rbac = require('../../services/rbac');
const { getActiveSessionStore, findStoredSidsForUser } = require('../../services/sessionStore');

const FULL_PAYMENT_PERMS = {
  payments_view: true, payments_approve: true, payments_reject: true,
  payment_methods_manage: true, withdrawal_window_manage: true, reports_view: true,
};

// All 14 /payment/admin/* routes. :id values are inert for deny tests:
// authorization runs before any handler touches them.
const ROUTES = [
  ['GET', '/payment/admin/payment-methods'],
  ['POST', '/payment/admin/payment-methods'],
  ['POST', '/payment/admin/payment-methods/1/update'],
  ['POST', '/payment/admin/payment-methods/1/status'],
  ['POST', '/payment/admin/payment-methods/1/delete'],
  ['GET', '/payment/admin/withdrawal-window'],
  ['POST', '/payment/admin/withdrawal-window'],
  ['GET', '/payment/admin/deposits'],
  ['GET', '/payment/admin/summary'],
  ['GET', '/payment/admin/payments'],
  ['POST', '/payment/admin/approve/1'],
  ['POST', '/payment/admin/reject/1'],
  ['POST', '/payment/admin/payments/bulk-approve'],
  ['POST', '/payment/admin/payments/bulk-reject'],
];

async function registerAgent() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const row = (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0];
  return { agent, token, userId: row.id, username };
}

// The suite must prove the same thing on both supported stores (Redis or Postgres).
const storeIsRedis = () => typeof getActiveSessionStore().all === 'function';
async function storedSessionCount(userId) {
  if (storeIsRedis()) return (await findStoredSidsForUser(userId)).length;
  return (await pool.query(`SELECT COUNT(*)::int AS n FROM user_sessions WHERE sess->'user'->>'id' = $1::text`, [String(userId)])).rows[0].n;
}
async function storedSessionRole(userId) {
  if (storeIsRedis()) {
    const [sid] = await findStoredSidsForUser(userId);
    const sess = sid && await new Promise((ok, no) => getActiveSessionStore().get(sid, (e, s) => (e ? no(e) : ok(s))));
    return sess && sess.user.role;
  }
  const r = await pool.query(
    `SELECT sess->'user'->>'role' AS role FROM user_sessions
      WHERE sess->'user'->>'id' = $1::text ORDER BY expire DESC LIMIT 1`, [String(userId)]);
  return r.rows[0] && r.rows[0].role;
}

// Admin whose STORED session genuinely says role='admin'.
async function staleAdminAgent({ roleKey = undefined } = {}) {
  const u = await registerAgent();
  await pool.query("UPDATE users SET role='admin', role_key = 'super_admin' WHERE id=$1", [u.userId]);
  if (roleKey !== undefined) await rbac.assignUserRole(u.userId, roleKey);
  const warm = await u.agent.get('/payment/admin/payments');
  expect(warm.status).toBe(200);
  expect(await storedSessionRole(u.userId)).toBe('admin');
  return u;
}

async function fullPermRole() {
  return rbac.createRole({ name: `FullPay-${uniqueUsername()}`, permissions: FULL_PAYMENT_PERMS });
}

async function callRoute(u, [method, path]) {
  const req = method === 'GET' ? u.agent.get(path) : u.agent.post(path);
  return req.set('X-CSRF-Token', u.token).send({ ids: [] });
}

describe('payment admin stale sessions — all 14 routes', () => {
  const scenarios = [
    ['demoted (role=user, role_key=NULL)', async (u) => {
      await pool.query("UPDATE users SET role='user', role_key=NULL WHERE id=$1", [u.userId]);
    }],
    ['demoted with retained role_key', async (u) => {
      await pool.query("UPDATE users SET role='user' WHERE id=$1", [u.userId]);
    }],
    ['banned admin', async (u) => {
      await pool.query('UPDATE users SET is_banned=true WHERE id=$1', [u.userId]);
    }],
    ['downgraded to role without payment permissions', async (u) => {
      const noPay = await rbac.createRole({ name: `NoPay-${uniqueUsername()}`, permissions: { users_view: true } });
      await rbac.assignUserRole(u.userId, noPay.key);
    }],
  ];

  for (const [name, mutate] of scenarios) {
    test(`${name}: 403 on every route`, async () => {
      const role = await fullPermRole();
      for (const route of ROUTES) {
        const u = await staleAdminAgent({ roleKey: role.key });
        await mutate(u);
        const res = await callRoute(u, route);
        expect({ route: route.join(' '), status: res.status }).toEqual({ route: route.join(' '), status: 403 });
      }
    }, 240000);
  }

  test('normal user session: 403 on every route', async () => {
    for (const route of ROUTES) {
      const u = await registerAgent();
      const res = await callRoute(u, route);
      expect({ route: route.join(' '), status: res.status }).toEqual({ route: route.join(' '), status: 403 });
    }
  }, 240000);

  test('role_key NULL gives no access; the assigned super_admin role keeps full access', async () => {
    const none = await staleAdminAgent();
    await rbac.assignUserRole(none.userId, null);
    for (const path of ['/payment/admin/payments', '/payment/admin/deposits']) {
      expect((await none.agent.get(path)).status).toBe(403);
    }
    const u = await staleAdminAgent();
    const row = (await pool.query('SELECT role, role_key FROM users WHERE id=$1', [u.userId])).rows[0];
    expect(row).toEqual({ role: 'admin', role_key: 'super_admin' });
    await confirmAdmin2FA(u.agent, u.userId);
    for (const path of ['/payment/admin/payments', '/payment/admin/deposits', '/payment/admin/summary',
      '/payment/admin/payment-methods', '/payment/admin/withdrawal-window']) {
      const res = await u.agent.get(path);
      expect({ path, status: res.status }).toEqual({ path, status: 200 });
    }
    // Money action works for that admin.
    const target = await registerAgent();
    const dep = await pool.query(
      `INSERT INTO payment_requests (user_id, type, method, amount, account_number, status)
       VALUES ($1,'deposit','bkash',500,'01700000000','pending') RETURNING id`, [target.userId]);
    const res = await u.agent.post('/payment/admin/payments/bulk-approve')
      .set('X-CSRF-Token', u.token).send({ ids: [dep.rows[0].id] });
    expect(res.status).toBe(200);
    expect(res.body.succeeded).toBe(1);
  }, 120000);

  test('RBAC cache: role permission removal applies on the very next request', async () => {
    const role = await fullPermRole();
    const u = await staleAdminAgent({ roleKey: role.key });
    // Warm the role-definition cache, then strip the permission via the
    // service (which must invalidate the cache immediately, not after TTL).
    expect(await rbac.hasPermission(u.userId, 'payments_view')).toBe(true);
    await rbac.updateRole(role.id, { name: role.name, permissions: { users_view: true } });
    expect(await rbac.hasPermission(u.userId, 'payments_view')).toBe(false);
    const res = await u.agent.get('/payment/admin/payments');
    expect(res.status).toBe(403);
  }, 120000);

  test('demote endpoint: role/role_key cleared, stored sessions revoked, stale agent denied', async () => {
    const role = await fullPermRole();
    const target = await staleAdminAgent({ roleKey: role.key });
    expect(await storedSessionRole(target.userId)).toBe('admin');

    // Drop the device row: an admin-panel login never creates one, yet must be revoked too.
    await pool.query('DELETE FROM device_sessions WHERE user_id = $1', [target.userId]);
    expect(await storedSessionCount(target.userId)).toBeGreaterThan(0);

    const boss = await staleAdminAgent(); // legacy super-admin
    await enableAdmin2FA(boss.userId);
    const res = await boss.agent.post(`/admin/settings/admins/${target.userId}/demote`)
      .set('X-CSRF-Token', boss.token)
      .send({ twofa_code: await admin2faCode(boss.userId) });
    expect([200, 302]).toContain(res.status);

    const row = (await pool.query('SELECT role, role_key FROM users WHERE id=$1', [target.userId])).rows[0];
    expect(row.role).toBe('user');
    expect(row.role_key).toBeNull();
    // No stored session for the demoted admin survives.
    expect(await storedSessionCount(target.userId)).toBe(0);
    const denied = await target.agent.get('/payment/admin/payments');
    expect(denied.status).toBe(403);
  }, 120000);
});
