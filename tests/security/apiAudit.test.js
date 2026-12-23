// docs/API_SECURITY_AUDIT.md-তে প্রতিটা রুট ও Socket event-এর একটা সারি আছে; অনুমতির ঘর আসল তালিকার সাথে মেলে।
const fs = require('fs');
const { routes } = require('../helpers/routeInventory'); // app লোডের আগে
const audit = require('../helpers/apiAudit');

if (process.env.WRITE_API_AUDIT === '1') fs.writeFileSync(audit.DOC, audit.render(routes));

const doc = fs.readFileSync(audit.DOC, 'utf8');
const listed = audit.documented();

test('প্রতিটা রুট ও Socket event লেখা আছে, পুরনো কিছু পড়ে নেই', () => {
  const real = [...routes.map((r) => r.key), ...audit.socketEvents()];
  expect(real.filter((k) => !listed.has(k))).toEqual([]);
  expect([...listed].filter((k) => !real.includes(k))).toEqual([]);
  expect(routes.length).toBeGreaterThan(500);
});

test('প্রতিটা সারিতে সাতটা ঘর ভরা, অজানা (?) কিছু নেই', () => {
  const rows = doc.split('\n').filter((l) => l.startsWith('| `'));
  const bad = rows.filter((l) => { const c = l.split(' | '); return c.length !== 8 || c.some((x) => !x.replace(/[|\s]/g, '') || x.trim() === '?'); });
  expect(bad).toEqual([]);
});

test('অনুমতির ঘর routeAccess.json-এর সাথে মেলে', () => {
  const stale = routes.filter((r) => {
    const line = doc.split('\n').find((l) => l.startsWith(`| \`${r.key}\` |`)) || '';
    const want = audit.describe(r).slice(2, 4).map((c) => c.replace(/\|/g, ' বা '));
    return !want.every((w, i) => line.split(' | ')[i + 2] === w);
  }).map((r) => r.key);
  expect(stale).toEqual([]);
});
