// tests/security/contentManagePermission.test.js
// ---------------------------------------------------------------------------
// অ্যাডমিন রিডিজাইন ধাপ ৩ — নতুন permission `content_manage`।
//
// প্রোমোশন, ঘোষণা আর খবর আগে মেনুতে games_manage আর রুটে settings_edit-এর
// আওতায় ছিল। এখন নিজস্ব permission। শর্ত:
//   • services/rbac.js-এর ক্যাটালগে আছে; super_admin সবসময় পায়
//   • migration আগের games_manage / settings_edit-ধারী রোলকে content_manage দেয়
//     (কারো অ্যাক্সেস হঠাৎ চলে যায় না), কিন্তু কেউ ইচ্ছা করে বন্ধ করলে আবার চালু করে না
//   • তিনটে পেজের সব রুট (GET + POST) content_manage চায়
// ---------------------------------------------------------------------------

const fs = require('fs');
const path = require('path');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { pool } = require('../../db');
const { cleanupUsers } = require('../helpers/cleanup');
const rbac = require('../../services/rbac');
const runMigrations = require('../../migrations');

const createdUserIds = [];
const createdRoleKeys = [];
afterAll(async () => {
  await cleanupUsers(createdUserIds);
  for (const k of createdRoleKeys) await pool.query('DELETE FROM roles WHERE key=$1', [k]).catch(() => {});
});

async function adminWithRole(perms) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('cmp');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  await pool.query("UPDATE users SET role='admin', role_key = 'super_admin' WHERE username=$1", [username]);
  const id = (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0].id;
  createdUserIds.push(id);
  const role = await rbac.createRole({ name: `CM ${uniqueUsername()}`, permissions: perms });
  createdRoleKeys.push(role.key);
  await rbac.assignUserRole(id, role.key);
  return { agent, id, role };
}

// createRole() নতুন key-গুলো ক্যাটালগ দিয়ে পূরণ করতে পারে, তাই migration-এর আগের
// অবস্থা সরাসরি SQL দিয়ে বানানো হয় (content_manage key একদম ছাড়া)।
async function rawRole(perms) {
  const key = 'cm_' + uniqueUsername().toLowerCase().replace(/[^a-z0-9_]/g, '');
  await pool.query('INSERT INTO roles (key, name, permissions) VALUES ($1, $2, $3)', [key, key, JSON.stringify(perms)]);
  createdRoleKeys.push(key);
  return key;
}
async function permsOf(key) {
  return (await pool.query('SELECT permissions FROM roles WHERE key=$1', [key])).rows[0].permissions;
}

describe('content_manage — ক্যাটালগ', () => {
  test('ক্যাটালগে আছে, Content গ্রুপে', () => {
    expect(rbac.PERMISSIONS.content_manage).toBeTruthy();
    expect(rbac.PERMISSIONS.content_manage.group).toBe('Content');
  });
  test('super_admin রোলে আছে', async () => {
    expect((await permsOf('super_admin')).content_manage).toBe(true);
  });
});

describe('content_manage — migration', () => {
  let gm, se, none, off;
  beforeAll(async () => {
    gm = await rawRole({ dashboard_view: true, games_manage: true });
    se = await rawRole({ dashboard_view: true, settings_edit: true });
    none = await rawRole({ dashboard_view: true, users_view: true });
    off = await rawRole({ games_manage: true, content_manage: false });
    await runMigrations();
  }, 120000);

  test('games_manage-ধারী রোল content_manage পায়', async () => {
    expect((await permsOf(gm)).content_manage).toBe(true);
  });
  test('settings_edit-ধারী রোল (আগে রুট এটাই চাইত) content_manage পায়', async () => {
    expect((await permsOf(se)).content_manage).toBe(true);
  });
  test('অন্য রোল পায় না', async () => {
    expect((await permsOf(none)).content_manage).toBeUndefined();
  });
  test('ইচ্ছা করে বন্ধ করা (false) থাকলে আবার চালু হয় না — idempotent', async () => {
    expect((await permsOf(off)).content_manage).toBe(false);
    await runMigrations();
    expect((await permsOf(off)).content_manage).toBe(false);
    expect((await permsOf(gm)).content_manage).toBe(true);
  }, 120000);
});

describe('content_manage — রুট', () => {
  test('প্রোমোশন/ঘোষণা/খবরের প্রতিটা রুট content_manage চায়', () => {
    const src = fs.readFileSync(path.join(__dirname, '..', '..', 'routes', 'admin.js'), 'utf8');
    const routes = [...src.matchAll(/router\.(get|post)\('\/(promotions|announcements|news)[^']*', rbac\.requirePermission\('([a-z_]+)'\)/g)];
    expect(routes.length).toBeGreaterThanOrEqual(13);
    for (const r of routes) expect(r[3]).toBe('content_manage');
  });

  test('content_manage থাকলে তিনটে পেজই খোলে', async () => {
    const { agent } = await adminWithRole({ dashboard_view: true, content_manage: true });
    for (const p of ['/admin/promotions', '/admin/announcements', '/admin/news']) {
      const res = await agent.get(p);
      expect(res.status).toBe(200);
    }
  });

  test('শুধু games_manage বা settings_edit থাকলে (content_manage ছাড়া) ঢোকা যায় না', async () => {
    const { agent } = await adminWithRole({ dashboard_view: true, games_manage: true, settings_edit: true, content_manage: false });
    for (const p of ['/admin/promotions', '/admin/announcements', '/admin/news']) {
      const res = await agent.get(p);
      expect(res.status).not.toBe(200);
    }
  });

  test('মেনু: content_manage ছাড়া "ঘোষণা, পপআপ, খবর"-এ শুধু পপআপ ট্যাব', async () => {
    const { agent } = await adminWithRole({ dashboard_view: true, settings_edit: true, content_manage: false });
    const res = await agent.get('/admin/popups');
    expect(res.status).toBe(200);
    expect(res.text).not.toContain('href="/admin/promotions"');
    expect(res.text).not.toContain('href="/admin/news"');
  });
});
