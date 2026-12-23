// tests/render/adminShell.test.js
// ---------------------------------------------------------------------------
// অ্যাডমিন রিডিজাইন ধাপ ২ — একটাই লেআউট, নতুন সাইডবার/টপবার/নিচের বার,
// কমান্ড প্যালেট, ট্যাব, পুরোনো URL-এর redirect আর লাইভ API।
// আসল অ্যাপ আর আসল ডাটাবেসে রেন্ডার করে দেখা হয়।
// ---------------------------------------------------------------------------

const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { pool } = require('../../db');
const { cleanupUsers } = require('../helpers/cleanup');
const rbac = require('../../services/rbac');
const adminNav = require('../../utils/adminNav');
const bn = require('../../locales/bn.json');
const en = require('../../locales/en.json');

const createdUserIds = [];
const createdRoleKeys = [];
afterAll(async () => {
  await cleanupUsers(createdUserIds);
  for (const k of createdRoleKeys) await pool.query('DELETE FROM roles WHERE key=$1', [k]).catch(() => {});
});

async function makeAdmin(lang) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('shl');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  await pool.query("UPDATE users SET role='admin', role_key = 'super_admin' WHERE username=$1", [username]);
  const r = await pool.query('SELECT id FROM users WHERE username=$1', [username]);
  createdUserIds.push(r.rows[0].id);
  if (lang) await agent.get('/lang/' + lang);
  return { agent, userId: r.rows[0].id, username };
}

async function makeRestricted(perms) {
  const a = await makeAdmin();
  const role = await rbac.createRole({ name: `Shell ${uniqueUsername()}`, permissions: perms });
  createdRoleKeys.push(role.key);
  await rbac.assignUserRole(a.userId, role.key);
  return a;
}

let su;
beforeAll(async () => { su = await makeAdmin(); });

describe('একটাই লেআউট', () => {
  const PAGES = ['/admin', '/admin/kyc', '/admin/promotions', '/admin/users', '/chat/admin',
    '/payment/admin/payments', '/payment/admin/deposits', '/admin/leaderboard', '/admin/system-settings',
    '/admin/vip', '/admin/queues', '/payment/admin/summary'];

  test.each(PAGES)('%s — ঠিক একবার শেল, সাইডবার, টপবার, নিচের বার', async (p) => {
    const res = await su.agent.get(p);
    expect(res.status).toBe(200);
    const count = (re) => (res.text.match(re) || []).length;
    expect(count(/class="adm-shell"/g)).toBe(1);
    expect(count(/id="adminSidebar"/g)).toBe(1);
    expect(count(/id="adminTopbar"/g)).toBe(1);
    expect(count(/class="admin-bottom-nav"/g)).toBe(1);
    expect(count(/<html\b/g)).toBe(1);
    expect(count(/\/js\/ui-hooks\.js/g)).toBe(1);
    expect(count(/\/js\/csrf-inject\.js/g)).toBe(1);
  });

  test('বাইরের CDN থেকে কিছু লোড হয় না — ফন্ট ও আইকন নিজেদের সার্ভারে', async () => {
    for (const p of ['/admin', '/admin/kyc', '/chat/admin']) {
      const res = await su.agent.get(p);
      expect(res.text).not.toMatch(/(src|href)="https?:\/\/(cdnjs|fonts\.googleapis|fonts\.gstatic|cdn\.jsdelivr)/);
      expect(res.text).toContain('/fonts/fontawesome/css/all.min.css');
    }
  });

  test('কোনো ইনলাইন <script> নেই — শুধু src বা JSON ডেটা ব্লক', async () => {
    const res = await su.agent.get('/admin/system-settings');
    const inline = (res.text.match(/<script(?![^>]*\bsrc=)(?![^>]*type="application\/json")[^>]*>/g) || []);
    expect(inline).toEqual([]);
  });
});

describe('সাইডবার ও টপবার', () => {
  test('ব্রেডক্রাম্ব — গ্রুপ / পেজ / ট্যাব', async () => {
    const res = await su.agent.get('/admin/system-settings');
    expect(res.text).toMatch(/<nav class="adm-crumbs"[\s\S]*?সিস্টেম[\s\S]*?সেটিংস[\s\S]*?aria-current="page">সিস্টেম<\/li>/);
  });

  test('সক্রিয় লিংক চিহ্নিত, তার গ্রুপ খোলা', async () => {
    const res = await su.agent.get('/admin/kyc');
    expect(res.text).toMatch(/<a href="\/admin\/kyc" class="adm-nav__link is-active" aria-current="page"/);
    expect(res.text).toMatch(/aria-expanded="true" aria-controls="navgrp-users" data-nav-current/);
  });

  test('লাইভ ব্যাজের জায়গা: পেমেন্ট, KYC, টিকেট, লাইভ চ্যাট', async () => {
    const res = await su.agent.get('/admin');
    for (const b of ['payments', 'kyc', 'support', 'chats']) expect(res.text).toContain(`data-live-badge="${b}"`);
  });

  test('টপবারের চারটা জিনিস: সার্চ, ঘণ্টা, স্ট্যাটাস বিন্দু, ছবি', async () => {
    const res = await su.agent.get('/admin');
    const top = res.text.slice(res.text.indexOf('id="adminTopbar"'), res.text.indexOf('id="adm-content"'));
    expect(top).toContain('data-palette-open');
    expect(top).toContain('id="adminBell"');
    expect(top).toContain('id="adminStatusDot"');
    expect(top).toContain('href="/admin/system-diagnostics"');
    expect(top).toContain('data-ui-menu-toggle="admTopMenu"');
  });

  test('প্রোফাইল মেনু: প্রোফাইল, 2FA, ভাষা, থিম, সাইটে ফেরা, লগআউট', async () => {
    const res = await su.agent.get('/admin');
    const menu = res.text.slice(res.text.indexOf('id="admProfileMenu"'));
    for (const h of ['href="/profile"', 'href="/admin/2fa/setup"', 'href="/lang/bn"', 'href="/lang/en"', 'data-ui-theme-toggle', 'href="/"', 'href="/admin/logout"']) {
      expect(menu).toContain(h);
    }
  });

  test('ভাষা অনুযায়ী মেনুর লেবেল', async () => {
    const e = await makeAdmin('en');
    const res = await e.agent.get('/admin');
    expect(res.text).toContain('>' + en.anav_payment_approval + '<');
    expect(res.text).toContain('lang="en"');
    const resBn = await su.agent.get('/admin');
    expect(resBn.text).toContain('>' + bn.anav_payment_approval + '<');
  });
});

describe('ট্যাব — একই কাজের পেজ এক জায়গায়', () => {
  test('সেটিংস: সাইট · সিস্টেম · ফিচার · ভাষা — প্রতিটার নিজের URL, সক্রিয়টা চিহ্নিত', async () => {
    const res = await su.agent.get('/admin/features');
    expect(res.status).toBe(200);
    const tabs = res.text.slice(res.text.indexOf('class="ui-tabs"'));
    for (const h of ['/admin/settings', '/admin/system-settings', '/admin/features', '/admin/localization']) expect(tabs).toContain(`href="${h}"`);
    expect(tabs).toMatch(/<a class="ui-tab is-active" href="\/admin\/features" aria-current="page">/);
    expect(res.text).toContain('<h1 class="ui-page-head__title">' + bn.anav_settings + '</h1>');
  });

  test('পেমেন্ট: query দিয়ে ট্যাব (ডিপোজিট · উত্তোলন)', async () => {
    const res = await su.agent.get('/payment/admin/payments?tab=withdraw');
    expect(res.text).toMatch(/<a class="ui-tab is-active" href="\/payment\/admin\/payments\?tab=withdraw"/);
  });

  test('মেনুর বাইরে পড়ে থাকা পেজ এখন ট্যাবে: প্রোভাইডার সেটআপ, কনটেস্ট পেআউট, আটকে থাকা রাউন্ড, টিকেট', async () => {
    const cases = [
      ['/admin/games/providers', '/admin/games/providers/setup'],
      ['/admin/leaderboard', '/admin/leaderboard/contest/payouts'],
      ['/admin/bets', '/admin/stuck-rounds'],
      ['/admin/support', '/admin/tickets']
    ];
    for (const [page, tab] of cases) {
      const res = await su.agent.get(page);
      expect(res.status).toBe(200);
      expect(res.text).toContain(`class="ui-tab" href="${tab}"`);
    }
  });
});

describe('সীমিত permission-এর অ্যাডমিন শুধু নিজের অনুমতির মেনু আর ট্যাব দেখেন', () => {
  test('settings_view — সেটিংসের সাইট/সিস্টেম ট্যাব আছে, ফিচার/ভাষা নেই; ইউজার মেনু নেই', async () => {
    const a = await makeRestricted({ dashboard_view: true, settings_view: true });
    const res = await a.agent.get('/admin/settings');
    expect(res.status).toBe(200);
    const nav = res.text.slice(res.text.indexOf('id="adminNavRoot"'), res.text.indexOf('class="adm-profile"'));
    expect(nav).not.toContain('href="/admin/users"');
    expect(nav).not.toContain('href="/payment/admin/payments');
    expect(nav).toContain('href="/admin/settings"');
    const tabs = res.text.slice(res.text.indexOf('class="ui-tabs"'), res.text.indexOf('</nav>', res.text.indexOf('class="ui-tabs"')));
    expect(tabs).toContain('href="/admin/system-settings"');
    expect(tabs).not.toContain('href="/admin/features"');
    expect(tabs).not.toContain('href="/admin/localization"');
  });

  test('কমান্ড প্যালেটেও শুধু অনুমোদিত পেজ ও দ্রুত কাজ', async () => {
    const a = await makeRestricted({ dashboard_view: true, users_view: true });
    const res = await a.agent.get('/admin/users');
    const json = JSON.parse(res.text.match(/<script type="application\/json" id="admin-palette-data">([\s\S]*?)<\/script>/)[1]);
    const hrefs = json.items.map((i) => i.href);
    expect(hrefs).toContain('/admin/users');
    expect(hrefs).not.toContain('/admin/backups');
    expect(json.actions.map((x) => x.id)).not.toContain('clear-cache');
    expect(json.canSearchUsers).toBe(true);
    expect(json.canSearchTx).toBe(false);
  });

  test('মেনু লুকানো শুধু দেখার সুবিধা — রুট নিজেই আটকায়', async () => {
    const a = await makeRestricted({ dashboard_view: true });
    const res = await a.agent.get('/admin/backups');
    expect([302, 403]).toContain(res.status);
  });
});

describe('পুরোনো URL কাজ করে বা ঠিক জায়গায় 301 redirect হয়', () => {
  test.each(Object.entries(adminNav.REDIRECTS))('%s → 301 → %s', async (from, to) => {
    const res = await su.agent.get(from);
    expect(res.status).toBe(301);
    expect(res.headers.location).toBe(to);
    const follow = await su.agent.get(to);
    expect(follow.status).toBe(200);
  });

  test('redirect পুরোনো query রাখে', async () => {
    const res = await su.agent.get('/admin/feature-flags?created=x');
    expect(res.headers.location).toBe('/admin/features?created=x');
  });

  test('মেনু আর ট্যাবের প্রতিটা গন্তব্য খোলে (404/500 নয়)', async () => {
    const failures = [];
    for (const d of adminNav.allDestinations()) {
      const res = await su.agent.get(d);
      if (res.status >= 400) failures.push(`${d} → ${res.status}`);
    }
    expect(failures).toEqual([]);
  });
});

describe('লাইভ API', () => {
  test('notification-counts — পেমেন্ট, KYC, টিকেট, চ্যাট', async () => {
    const res = await su.agent.get('/admin/api/notification-counts');
    expect(res.status).toBe(200);
    for (const k of ['deposits', 'withdrawals', 'payments', 'kyc', 'chats', 'support']) expect(typeof res.body[k]).toBe('number');
    expect(res.body.payments).toBe(res.body.deposits + res.body.withdrawals);
  });

  test('notification-feed — শেষ ২০টা ঘটনা', async () => {
    const res = await su.agent.get('/admin/api/notification-feed');
    expect(res.body.success).toBe(true);
    expect(Array.isArray(res.body.events)).toBe(true);
    expect(res.body.events.length).toBeLessThanOrEqual(20);
  });

  test('notification-feed — পেমেন্টের অনুমতি না থাকলে পেমেন্টের ঘটনা আসে না', async () => {
    const a = await makeRestricted({ dashboard_view: true });
    const res = await a.agent.get('/admin/api/notification-feed');
    expect(res.body.events.filter((e) => e.kind === 'deposit' || e.kind === 'withdraw')).toEqual([]);
  });

  test('system-status — সবুজ/হলুদ/লাল/অজানা আর উপাদানগুলো', async () => {
    const res = await su.agent.get('/admin/api/system-status');
    expect(['ok', 'warn', 'down', 'unknown']).toContain(res.body.level);
    expect(res.body.components.map((c) => c.key)).toEqual(expect.arrayContaining(['server', 'database', 'redis', 'queue', 'backup', 'providers']));
  });

  test('প্যালেট: ইউজার খোঁজা — নাম/আইডি দিয়ে JSON', async () => {
    const byName = await su.agent.get('/admin/users?format=json&search=' + encodeURIComponent(su.username));
    expect(byName.body.users.map((u) => u.id)).toContain(su.userId);
    const byId = await su.agent.get('/admin/users?format=json&search=' + su.userId);
    expect(byId.body.users.map((u) => u.id)).toContain(su.userId);
    expect(Object.keys(byId.body.users[0]).sort()).toEqual(['id', 'is_banned', 'phone', 'username']);
  });

  test('প্যালেট: TrxID দিয়ে লেনদেন — অনুমতি ছাড়া 403', async () => {
    const ok = await su.agent.get('/admin/api/palette/transactions?q=ab');
    expect(ok.body.results).toEqual([]);
    const a = await makeRestricted({ dashboard_view: true });
    const denied = await a.agent.get('/admin/api/palette/transactions?q=abcdef');
    expect(denied.status).toBe(403);
  });
});

describe('আর্থিক রিপোর্ট → দৈনিক সারাংশ', () => {
  test('পেজ খোলে, KPI আর দিনভিত্তিক টেবিল', async () => {
    const res = await su.agent.get('/payment/admin/summary?quick=7d');
    expect(res.status).toBe(200);
    expect(res.text).toContain('data-ui-table="psum-table"');
    expect(res.text).toContain(bn.afs_total_deposit);
    expect(res.text).toMatch(/<a class="ui-tab is-active" href="\/payment\/admin\/summary"/);
  });
  test('অবৈধ তারিখেও 500 নয়', async () => {
    const res = await su.agent.get('/payment/admin/summary?from=abc&to=2026-99-99');
    expect(res.status).toBe(200);
  });
});
