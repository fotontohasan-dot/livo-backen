// tests/render/adminNavIntegrity.test.js
// ---------------------------------------------------------------------------
// অ্যাডমিন নেভিগেশনের রিগ্রেশন গার্ড (রিডিজাইন: ১০টা গ্রুপ, ট্যাব দিয়ে একত্রীকরণ)।
//
// পুনর্গঠনের সবচেয়ে বড় ঝুঁকি হলো নীরবে কোনো গন্তব্য হারিয়ে ফেলা — একটা ফিচার
// কোড-এ থেকেই যায় কিন্তু আর কোনো লিংক থেকে পৌঁছানো যায় না। নিয়ম: আগের প্রতিটা
// href হয় মেনুতে আছে, নয়তো কোনো ট্যাবে আছে, নয়তো 301-এ নতুন জায়গায় যায়।
// ---------------------------------------------------------------------------

const fs = require('fs');
const path = require('path');
const adminNav = require('../../utils/adminNav');
const rbac = require('../../services/rbac');
const bn = require('../../locales/bn.json');
const en = require('../../locales/en.json');

const ROOT = path.join(__dirname, '..', '..');

// রিডিজাইনের আগে সাইডবারে যত গন্তব্য ছিল (git HEAD-এর utils/adminNav.js থেকে)।
// এই তালিকা ইচ্ছাকৃতভাবে হার্ডকোড — এটাই "আগে কী ছিল"-র রেকর্ড।
const LEGACY_DESTINATIONS = [
  '/admin', '/admin/activity', '/admin/announcements', '/admin/api-keys', '/admin/api-logs',
  '/admin/audit-logs', '/admin/backups', '/admin/bets', '/admin/bonuses', '/admin/bot-logs',
  '/admin/bot-monitoring', '/admin/bot-monitoring/ip-rules', '/admin/cache', '/admin/cron-jobs',
  '/admin/diagnostics', '/admin/duplicate-accounts', '/admin/fraud-logs', '/admin/fraud-monitoring',
  '/admin/games', '/admin/kyc', '/admin/leaderboard', '/admin/localization', '/admin/login-history',
  '/admin/matches', '/admin/news', '/admin/notification-templates', '/admin/notifications',
  '/admin/promotions', '/admin/queues', '/admin/referrals', '/admin/reports', '/admin/roles',
  '/admin/roles/matrix', '/admin/security-overview', '/admin/sentry-status', '/admin/settings',
  '/admin/support', '/admin/system-diagnostics', '/admin/system-settings', '/admin/telegram',
  '/admin/tournaments', '/admin/transactions', '/admin/user-roles', '/admin/users', '/admin/vip',
  '/admin/vip/history', '/chat/admin', '/payment/admin/deposits', '/payment/admin/payments',
  '/payment/admin/summary', '/admin/features', '/admin/integrations', '/admin/password-resets',
  '/payment/admin/payment-methods', '/payment/admin/withdrawal-window', '/admin/popups'
];

// ব্রিফের "মেনুতে নেই এমন পেজ" — এখন মেনুতে বা ট্যাবে থাকতেই হবে
const PREVIOUSLY_HIDDEN = [
  '/admin/games/providers', '/admin/games/providers/setup',
  '/admin/leaderboard/contest/payouts', '/admin/leaderboard/contest/history',
  '/admin/stuck-rounds', '/admin/tickets'
];

const entries = (nav) => nav.reduce((a, g) => a.concat(...g.items.map(adminNav.entriesOf)), []);

describe('অ্যাডমিন নেভিগেশন — কোনো গন্তব্য হারায়নি', () => {
  const dest = adminNav.allDestinations();

  test.each(LEGACY_DESTINATIONS)('%s মেনুতে বা কোনো ট্যাবে আছে, নয়তো 301-এ সরানো', (d) => {
    const inNav = dest.includes(d);
    const redirected = Object.prototype.hasOwnProperty.call(adminNav.REDIRECTS, d);
    expect(inNav || redirected).toBe(true);
  });

  test.each(PREVIOUSLY_HIDDEN)('মেনুর বাইরে পড়ে থাকা %s এখন মেনু/ট্যাবে আছে', (d) => {
    expect(dest).toContain(d);
  });

  test('পুরোনো ডিপোজিট/উত্তোলন আর /admin/feature-flags 301-এ নতুন জায়গায় যায়', () => {
    expect(adminNav.REDIRECTS['/admin/deposits']).toBe('/payment/admin/payments?tab=deposit');
    expect(adminNav.REDIRECTS['/admin/withdrawals']).toBe('/payment/admin/payments?tab=withdraw');
    expect(adminNav.REDIRECTS['/admin/feature-flags']).toBe('/admin/features');
    // redirect-এর গন্তব্য নিজেই মেনু/ট্যাবে আছে
    for (const to of Object.values(adminNav.REDIRECTS)) expect(dest).toContain(to);
  });

  test('মেনুতে কোনো লিংক দুইবার আসেনি, ট্যাবের URL-ও ইউনিক', () => {
    const hrefs = adminNav.allHrefs();
    expect(hrefs.filter((h, i) => hrefs.indexOf(h) !== i)).toEqual([]);
    const tabHrefs = entries(adminNav.NAV).map((e) => e.href);
    expect(tabHrefs.filter((h, i) => tabHrefs.indexOf(h) !== i)).toEqual([]);
  });
});

describe('ব্রিফের নতুন মেনু কাঠামো', () => {
  test('১০টা গ্রুপ, সব মিলিয়ে ৩৫টার মতো লিংক', () => {
    expect(adminNav.NAV.length).toBe(10);
    const n = adminNav.allItems().length;
    expect(n).toBeGreaterThanOrEqual(32);
    expect(n).toBeLessThanOrEqual(38);
  });

  test('গ্রুপের ক্রম — সবচেয়ে বেশি করা কাজ উপরে', () => {
    expect(adminNav.NAV.map((g) => g.id)).toEqual(
      ['dashboard', 'payments', 'users', 'games', 'rewards', 'support', 'content', 'security', 'reports', 'system']);
    expect(adminNav.NAV[1].items[0].id).toBe('payment-approval');
  });

  test('ভুল জায়গার পেজগুলো ঠিক গ্রুপে', () => {
    const groupOf = (href) => adminNav.NAV.find((g) => g.items.some((i) => adminNav.entriesOf(i).some((e) => e.href.split('?')[0] === href))).id;
    expect(groupOf('/admin/bets')).toBe('games');
    expect(groupOf('/admin/leaderboard')).toBe('rewards');
    expect(groupOf('/admin/duplicate-accounts')).toBe('security');
    expect(groupOf('/admin/login-history')).toBe('security');
    expect(groupOf('/admin/activity')).toBe('security');
    expect(groupOf('/admin/api-logs')).toBe('security');
    expect(groupOf('/admin/telegram')).toBe('content');
    expect(groupOf('/payment/admin/withdrawal-window')).toBe('payments');
  });

  test('একই কাজের পেজ একটা আইটেমের ট্যাবে', () => {
    const tabsOf = (id) => adminNav.allItems().find((i) => i.id === id).tabs.map((t) => t.href);
    expect(tabsOf('settings')).toEqual(['/admin/settings', '/admin/system-settings', '/admin/features', '/admin/localization']);
    expect(tabsOf('health')).toEqual(['/admin/system-diagnostics', '/admin/security-status', '/admin/diagnostics', '/admin/integrations', '/admin/sentry-status']);
    expect(tabsOf('tickets')).toEqual(['/admin/support', '/admin/tickets']);
    expect(tabsOf('finance-reports')).toEqual(['/payment/admin/summary', '/payment/admin/deposits']);
    expect(tabsOf('logs')).toEqual(['/admin/audit-logs', '/admin/activity', '/admin/login-history', '/admin/api-logs']);
    expect(tabsOf('roles')).toEqual(['/admin/roles', '/admin/roles/matrix', '/admin/user-roles']);
  });

  test('প্রতিটা আইটেম/ট্যাবে href, অনুবাদ key, আইকন আর active key আছে', () => {
    for (const item of adminNav.allItems()) {
      expect(item.labelKey).toBeTruthy();
      expect(item.icon).toBeTruthy();
      for (const e of adminNav.entriesOf(item)) {
        expect(e.href.startsWith('/')).toBe(true);
        expect(e.labelKey).toBeTruthy();
        expect(e.active).toBeTruthy();
        expect(e.permission).toBeTruthy();
      }
    }
  });

  test('প্রতিটা অনুবাদ key দুই locale-এই আছে', () => {
    const keys = [];
    for (const g of adminNav.NAV) {
      keys.push(g.labelKey);
      for (const i of g.items) {
        keys.push(i.labelKey);
        if (i.descKey) keys.push(i.descKey);
        (i.tabs || []).forEach((t) => keys.push(t.labelKey));
      }
    }
    adminNav.QUICK_ACTIONS.forEach((a) => { keys.push(a.labelKey); if (a.confirmKey) keys.push(a.confirmKey); });
    for (const k of keys) { expect(bn[k]).toBeTruthy(); expect(en[k]).toBeTruthy(); }
  });

  test('নেস্টিং: গ্রুপ → আইটেম → ট্যাব, এর বেশি নয়', () => {
    for (const item of adminNav.allItems()) {
      expect(item.items).toBeUndefined();
      (item.tabs || []).forEach((t) => expect(t.tabs).toBeUndefined());
    }
  });
});

describe('permission-ভিত্তিক ফিল্টার (ট্যাব-সহ)', () => {
  test('super admin সব গ্রুপ দেখেন', () => {
    expect(adminNav.navFor(true, {}).length).toBe(adminNav.NAV.length);
  });

  test('permission ছাড়া অ্যাডমিনের নেভ খালি', () => {
    expect(adminNav.navFor(false, {}).length).toBe(0);
  });

  test('কোনো ট্যাবের permission না থাকলে সেই ট্যাব দেখায় না; মেনুর href প্রথম অনুমোদিত ট্যাব', () => {
    const nav = adminNav.navFor(false, { settings_view: true });
    const settings = nav.reduce((a, g) => a.concat(g.items), []).find((i) => i.id === 'settings');
    expect(settings.tabs.map((t) => t.href)).toEqual(['/admin/settings', '/admin/system-settings']);
    const roles = adminNav.navFor(false, { system_diagnostics_view: true }).reduce((a, g) => a.concat(g.items), []);
    const health = roles.find((i) => i.id === 'health');
    expect(health.href).toBe('/admin/system-diagnostics');
  });

  test('একটা পেজের সব ট্যাব লুকানো থাকলে মেনুর লিংকও দেখায় না', () => {
    const nav = adminNav.navFor(false, { users_view: true });
    const ids = nav.reduce((a, g) => a.concat(g.items.map((i) => i.id)), []);
    expect(ids).toEqual(expect.arrayContaining(['users', 'password-resets']));
    expect(ids).not.toContain('settings');
    expect(ids).not.toContain('logs');
    for (const g of nav) expect(g.items.length).toBeGreaterThan(0);
  });

  test('প্রথম ট্যাব নিষিদ্ধ হলে মেনুর লিংক পরের অনুমোদিত ট্যাবে যায়', () => {
    const nav = adminNav.navFor(false, { reports_view: true });
    const logs = nav.reduce((a, g) => a.concat(g.items), []).find((i) => i.id === 'logs');
    expect(logs.href).toBe('/admin/api-logs');
    expect(logs.tabs.length).toBe(1);
  });

  test('প্রতিটা permission key services/rbac.js-এর ক্যাটালগে আছে', () => {
    const known = Object.keys(rbac.PERMISSIONS || {});
    for (const e of entries(adminNav.NAV)) expect(known).toContain(e.permission);
    for (const a of adminNav.QUICK_ACTIONS) expect(known).toContain(a.permission);
  });
});

describe('মেনু/ট্যাবের permission রুটের requirePermission()-এর সাথে হুবহু এক', () => {
  // রুট ফাইল থেকে "পাথ → permission" টেবিল (মাউন্ট প্রিফিক্সসহ)
  const MOUNTS = [
    ['routes/admin.js', '/admin'], ['routes/adminHealthFix.js', '/admin'], ['routes/adminGames.js', '/admin/games'],
    ['routes/adminTickets.js', '/admin/tickets'], ['routes/adminTelegram.js', '/admin/telegram'],
    ['routes/adminLeaderboard.js', '/admin/leaderboard'], ['routes/adminAgents.js', '/admin/agents'], ['routes/payment.js', '/payment'],
    ['routes/smsAdmin.js', '/payment']
  ];
  const routePerm = {};
  for (const [file, base] of MOUNTS) {
    const src = fs.readFileSync(path.join(ROOT, file), 'utf8');
    const re = /router\.get\('([^']+)',[^\n]*?requirePermission\('([a-z_]+)'\)/g;
    let m;
    while ((m = re.exec(src))) {
      const full = (base + (m[1] === '/' ? '' : m[1])) || '/';
      if (!routePerm[full]) routePerm[full] = m[2];
    }
  }
  const tabsAndItems = entries(adminNav.NAV);
  test.each(tabsAndItems.map((e) => [e.href, e.permission]))('%s → %s', (href, perm) => {
    const p = href.split('?')[0];
    if (p === '/chat/admin') { expect(perm).toBe('support_view'); return; }
    if (p === '/admin/tickets') {
      const src = fs.readFileSync(path.join(ROOT, 'routes/adminTickets.js'), 'utf8');
      expect(src).toContain(`const PERM = '${perm}'`);
      return;
    }
    expect(routePerm[p]).toBe(perm);
  });
});

describe('বর্তমান URL → গ্রুপ/আইটেম/ট্যাব', () => {
  test('ট্যাবের নিজের URL দিয়ে সক্রিয় ট্যাব', () => {
    const r = adminNav.resolve(adminNav.NAV, '/admin/system-settings', {});
    expect(r.item.id).toBe('settings');
    expect(r.tab.href).toBe('/admin/system-settings');
    expect(r.group.id).toBe('system');
  });
  test('query দিয়ে আলাদা ট্যাব (পেমেন্ট), query না থাকলে ডিফল্ট', () => {
    expect(adminNav.resolve(adminNav.NAV, '/payment/admin/payments', { tab: 'withdraw' }).tab.query.tab).toBe('withdraw');
    expect(adminNav.resolve(adminNav.NAV, '/payment/admin/payments', {}).tab.query.tab).toBe('deposit');
  });
  test('উপ-পাথ (ইউজার বিস্তারিত) তার মেনু আইটেমের অংশ', () => {
    expect(adminNav.resolve(adminNav.NAV, '/admin/users/42', {}).item.id).toBe('users');
    expect(adminNav.resolve(adminNav.NAV, '/admin/roles/3/edit', {}).item.id).toBe('roles');
  });
  test('tabsFor — অনুমোদিত ট্যাব, সক্রিয়টা চিহ্নিত', () => {
    const r = adminNav.resolve(adminNav.NAV, '/admin/cache', {});
    const tabs = adminNav.tabsFor(r, (k) => k);
    expect(tabs.map((t) => t.active)).toEqual([false, true]);
  });
});
