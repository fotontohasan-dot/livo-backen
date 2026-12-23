// বাইরে থেকে দেখা যায় এমন ছোট বিষয়: নাম ঢাকা, static ফাইলের হেডার, বাইরের CSS-এর integrity।
const { pool } = require('../../db');
const { freshRequest } = require('../helpers/app');
const { publicName, withPublicNames } = require('../../utils/publicName');

test('publicName', () => {
  expect(publicName('sakib2026')).toBe('sa***6');
  expect(publicName('abc')).toBe('a***');
  expect(publicName(null)).toBe('***');
  const rows = [{ id: 1, username: 'sakib2026' }, { id: 2, username: 'rahim777' }];
  expect(withPublicNames(rows, { ownId: 2 }).map((r) => r.username)).toEqual(['sa***6', 'rahim777']);
  expect(rows[0].username).toBe('sakib2026');
});

test('খবরের পাতায় লেখকের লগইন নাম দেখায় না', async () => {
  const name = `newsadm${Date.now().toString(36)}`;
  const u = (await pool.query("INSERT INTO users (username, password, role) VALUES ($1, 'x', 'user') RETURNING id", [name])).rows[0];
  const n = (await pool.query("INSERT INTO news (title, content, author_id) VALUES ('T', 'c', $1) RETURNING id", [u.id])).rows[0];
  for (const path of ['/news', `/news/${n.id}`]) {
    const res = await freshRequest().get(path);
    expect(res.status).toBe(200);
    expect(res.text).toContain(publicName(name));
    expect(res.text).not.toContain(name);
  }
  await pool.query('DELETE FROM news WHERE id = $1', [n.id]);
  await pool.query('DELETE FROM users WHERE id = $1', [u.id]);
});

test.each(['/js/team-crest.js', '/js/vendor/chart.umd.min.js', '/manifest.json'])('%s: nosniff', async (path) => {
  const res = await freshRequest().get(path);
  expect(res.status).toBe(200);
  expect(res.headers['x-content-type-options']).toBe('nosniff');
});

test.each(['/', '/login', '/help', '/no-such-page-xyz'])('%s: বাইরের কোনো CSS বা ফন্ট নেই', async (path) => {
  const res = await freshRequest().get(path);
  expect(res.text).not.toMatch(/<link[^>]*rel="(stylesheet|preconnect)"[^>]*https?:|@import url\(/);
  expect(res.text).not.toMatch(/cdnjs\.cloudflare|fonts\.(googleapis|gstatic)/);
});
