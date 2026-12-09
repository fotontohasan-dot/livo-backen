// অ্যাডমিন মেনুতে /admin/integrations — "সিস্টেম স্বাস্থ্য" পেজের একটা ট্যাব,
// পেজের নিজস্ব permission-এর সাথেই গেটেড।
const fs = require('fs');
const path = require('path');
const adminNav = require('../../utils/adminNav');

// মেনু আইটেম আর ট্যাব মিলিয়ে সব গন্তব্য
const entries = (nav) => nav.reduce((a, g) => a.concat(...g.items.map(adminNav.entriesOf)), []);

describe('admin nav: /admin/integrations', () => {
  test('ট্যাব আছে এবং permission পেজের রুটের permission-এর সমান', () => {
    const routeSrc = fs.readFileSync(path.join(__dirname, '..', '..', 'routes', 'adminHealthFix.js'), 'utf8');
    const m = /router\.get\('\/integrations',[^\n]*requirePermission\('([a-z_]+)'\)/.exec(routeSrc);
    expect(m).not.toBeNull();
    const tab = entries(adminNav.NAV).find((i) => i.href === '/admin/integrations');
    expect(tab).toBeDefined();
    expect(tab.permission).toBe(m[1]);
    expect(tab.active).toBe('integrations');
    const health = adminNav.allItems().find((i) => i.id === 'health');
    expect(health.tabs).toContain(tab);
  });

  test('শুধু ওই permission থাকলে দেখা যায়, না থাকলে লুকানো', () => {
    const withPerm = entries(adminNav.navFor(false, { system_diagnostics_view: true })).map((i) => i.href);
    const without = entries(adminNav.navFor(false, { settings_view: true })).map((i) => i.href);
    expect(withPerm).toContain('/admin/integrations');
    expect(without).not.toContain('/admin/integrations');
  });

  test('en/bn লেবেল আছে', () => {
    for (const l of ['en', 'bn']) {
      const j = JSON.parse(fs.readFileSync(path.join(__dirname, '..', '..', 'locales', `${l}.json`), 'utf8'));
      expect(j.anav_tab_integrations).toBeTruthy();
    }
  });
});
