// roles_manage থাকা সীমিত অ্যাডমিন কাকে কী role দিতে পারে।
process.env.FIREWALL_URL_SCAN = 'false';
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { confirmAdmin2FA } = require('../helpers/admin2fa');
const rbac = require('../../services/rbac');

const role = async (permissions) => (await rbac.createRole({ name: `RA-${uniqueUsername()}`, permissions })).key;
const roleOf = async (id) => (await pool.query('SELECT role_key FROM users WHERE id = $1', [id])).rows[0].role_key;
async function makeAdmin(key) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('ral');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const id = (await pool.query(`UPDATE users SET role = 'admin' WHERE username = $1 RETURNING id`, [username])).rows[0].id;
  await rbac.assignUserRole(id, key);
  await confirmAdmin2FA(agent, id);
  return { agent, token, id };
}
const assign = (by, target, key) => by.agent.post(`/admin/user-roles/${target.id}/assign`).type('form').send({ _csrf: by.token, role_key: key });

test('সীমিত role দিতে পারে; নিজেকে বেশি ক্ষমতা, super_admin দেওয়া বা super_admin-এর role বদল নয়', async () => {
  const small = await role({ support_view: true });
  const big = await role({ support_view: true, payments_approve: true });
  const manager = await makeAdmin(await role({ roles_manage: true, support_view: true }));
  const other = await makeAdmin(small);
  const boss = await makeAdmin('super_admin');

  const own = await roleOf(manager.id);
  await assign(manager, manager, big);
  expect(await roleOf(manager.id)).toBe(own);
  await assign(manager, other, big); // নিজের যা নেই তা অন্যকেও নয়
  expect(await roleOf(other.id)).toBe(small);
  await assign(manager, other, 'super_admin');
  expect(await roleOf(other.id)).toBe(small);
  await assign(manager, boss, small);
  expect(await roleOf(boss.id)).toBe('super_admin');
  const small2 = await role({ support_view: true });
  await assign(manager, other, small2);
  expect(await roleOf(other.id)).toBe(small2);
  await assign(boss, other, big);
  expect(await roleOf(other.id)).toBe(big);
  await assign(boss, other, '');
  expect(await roleOf(other.id)).toBe(big);
});

describe('ক্লোন, বাল্ক আপডেট ও import', () => {
  const perms = async (key) => (await pool.query('SELECT permissions FROM roles WHERE key = $1', [key])).rows[0]?.permissions;
  const post = (by, path, body) => by.agent.post(path).type('form').send({ _csrf: by.token, ...body });
  const upload = (by, data) => by.agent.post('/admin/roles/import').set('X-CSRF-Token', by.token).set('X-Requested-With', 'XMLHttpRequest')
    .attach('file', Buffer.from(JSON.stringify(data)), 'roles.json');
  let manager; let boss;
  beforeAll(async () => {
    manager = await makeAdmin(await role({ roles_manage: true, support_view: true }));
    boss = await makeAdmin('super_admin');
  });

  test('সীমিত অ্যাডমিন নিজের ক্ষমতার বাইরে কোনো পথেই role বানাতে পারে না', async () => {
    const big = await role({ support_view: true, payments_approve: true });
    const small = await role({ support_view: true });
    const id = async (key) => (await rbac.getRole(key)).id;
    const name = `RC-${uniqueUsername()}`;
    await post(manager, `/admin/roles/${await id(big)}/clone`, { name });
    expect((await pool.query('SELECT 1 FROM roles WHERE name = $1', [name])).rowCount).toBe(0);
    await post(manager, `/admin/roles/${await id(small)}/clone`, { name });
    expect((await pool.query('SELECT 1 FROM roles WHERE name = $1', [name])).rowCount).toBe(1);

    await post(manager, '/admin/roles/bulk-permission-update', { role_ids: String(await id(small)), perm_key: 'payments_approve', perm_value: 'true' });
    expect((await perms(small)).payments_approve).not.toBe(true);
    const key = `ri_${Date.now()}`;
    await upload(manager, [{ key, name: key, permissions: { payments_approve: true } }]);
    expect(await perms(key)).toBeUndefined();
    await upload(manager, [{ key, name: key, permissions: { support_view: true } }]);
    expect(await perms(key)).toEqual({ support_view: true });
  });

  test('বাল্ক আপডেট ও import বাটন কাজ করে; import-এর উত্তর পাতার ঠিকানা', async () => {
    const small = await role({ support_view: true });
    const r = await post(boss, '/admin/roles/bulk-permission-update', { role_ids: String((await rbac.getRole(small)).id), perm_key: 'payments_approve', perm_value: 'true' });
    expect(r.headers.location).toBe('/admin/roles/matrix');
    expect((await perms(small)).payments_approve).toBe(true);
    const key = `rb_${Date.now()}`;
    const up = await upload(boss, [{ key, name: key, permissions: { payments_view: true } }]);
    expect(up.body).toEqual({ redirect: '/admin/roles' });
    expect(await perms(key)).toEqual({ payments_view: true });
  });
});
