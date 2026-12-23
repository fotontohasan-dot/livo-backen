// CSP: বাইরের ছবি শুধু ব্যবহৃত ডোমেইন থেকে; ফন্ট ও stylesheet শুধু নিজের সার্ভার থেকে
const fs = require('fs');
const path = require('path');
const { pool } = require('../../db');
const { freshRequest } = require('../helpers/app');
const imageHosts = require('../../utils/imageHosts');

const TAG = `imghost${Date.now()}`;
const csp = async () => {
  const res = await freshRequest().get('/login');
  const out = {};
  for (const d of res.headers['content-security-policy'].split(';')) { const [k, ...v] = d.trim().split(/\s+/); out[k] = v; }
  return out;
};

afterEach(async () => {
  await pool.query('DELETE FROM games WHERE slug LIKE $1', [`${TAG}%`]);
  await pool.query('DELETE FROM news WHERE title = $1', [TAG]);
  await pool.query('DELETE FROM promotions WHERE title = $1', [TAG]);
  await pool.query('DELETE FROM ticket_events WHERE title = $1', [TAG]);
  await imageHosts.refresh();
});

test('যেকোনো https ছবি আর অনুমোদিত নয়; ফন্ট ও stylesheet-এ বাইরের ডোমেইন নেই', async () => {
  const p = await csp();
  for (const v of ['https:', 'http:', '*']) expect(p['img-src']).not.toContain(v);
  for (const h of imageHosts.STATIC_HOSTS) expect(p['img-src']).toContain(`https://${h}`);
  for (const d of ['style-src', 'style-src-elem', 'font-src', 'script-src']) expect(p[d].join(' ')).not.toMatch(/https?:|\*/);
});

test('গেম, খবর, প্রমোশন ও টিকিটের ছবির ডোমেইন তালিকায় আসে, মুছলে সরে যায়', async () => {
  const game = (n, url) => pool.query(
    "INSERT INTO games (slug, name, category, provider, provider_game_id, thumbnail_url) VALUES ($1, $1, 'slot', $2, $1, $3)", [`${TAG}${n}`, TAG, url]);
  await game(1, 'https://img.prov-a.example/x/1.png');
  await game(2, 'http://img.prov-b.example/2.png'); // দেখানোর সময় https হয়
  await game(3, '//cdn.prov-c.example:8443/3.png');
  await game(4, '/images/games/x.webp');
  await pool.query('INSERT INTO news (title, image_url) VALUES ($1, $2)', [TAG, 'https://News.Example/a.jpg']);
  await pool.query('INSERT INTO promotions (title, image_url) VALUES ($1, $2)', [TAG, 'https://promo.example/a.jpg']);
  await pool.query("INSERT INTO ticket_events (title, event_date, banner_url) VALUES ($1, NOW(), 'https://tickets.example/b.jpg')", [TAG]);
  await imageHosts.refresh();
  const want = ['img.prov-a.example', 'img.prov-b.example', 'cdn.prov-c.example:8443', 'news.example', 'promo.example', 'tickets.example'].map((h) => `https://${h}`);
  expect((await csp())['img-src']).toEqual(expect.arrayContaining(want));
  await pool.query('DELETE FROM games WHERE slug LIKE $1', [`${TAG}%`]);
  await imageHosts.refresh();
  expect((await csp())['img-src']).not.toContain(want[0]);
});

test('ইউজারের অবতার থেকে কোনো ডোমেইন যোগ হয় না', async () => {
  const u = (await pool.query("INSERT INTO users (username, password, avatar) VALUES ($1, 'x', 'https://user-pick.example/a.png') RETURNING id", [TAG])).rows[0];
  try { expect(await imageHosts.refresh()).not.toContain('user-pick.example'); } finally { await pool.query('DELETE FROM users WHERE id = $1', [u.id]); }
});

test('হেডার ভাঙতে পারে এমন হোস্ট নেওয়া হয় না', () => {
  for (const bad of ["https://a.example;script-src *", 'https://a.example, b', 'https://*.example.com/x', "https://'unsafe-inline'/x", 'https://user@a.example/x', 'https://localhost/x', 'javascript:alert(1)', '/local.png', null]) expect(imageHosts.hostOf(bad)).toBeNull();
  expect(imageHosts.hostOf('https://CDN.Example.com/a?b')).toBe('cdn.example.com');
});

test('ডাটাবেস না পেলে আগের তালিকাই থাকে', async () => {
  const before = imageHosts.imgSrcHosts();
  const spy = jest.spyOn(pool, 'query').mockRejectedValueOnce(new Error('down'));
  const warn = jest.spyOn(console, 'warn').mockImplementation(() => {});
  try { expect(await imageHosts.refresh()).toBe(before); } finally { spy.mockRestore(); warn.mockRestore(); }
});

test('fonts.css-এর প্রতিটা ফাইল আছে ও পাওয়া যায়; কোথাও বাইরের ফন্ট বা আইকনের লিংক নেই', async () => {
  const root = path.join(__dirname, '..', '..');
  const css = fs.readFileSync(path.join(root, 'public/css/fonts.css'), 'utf8');
  const urls = [...css.matchAll(/url\('([^']+)'\)/g)].map((m) => m[1]);
  expect(urls).toHaveLength(18);
  for (const u of urls) {
    const res = await freshRequest().get(u);
    expect([u, res.status, res.headers['content-type']]).toEqual([u, 200, 'font/woff2']);
  }
  const walk = (d) => fs.readdirSync(d, { withFileTypes: true }).flatMap((f) => (f.isDirectory() ? walk(path.join(d, f.name)) : [path.join(d, f.name)]));
  for (const f of walk(path.join(root, 'views'))) expect([f, /cdnjs\.|fonts\.(googleapis|gstatic)|cdn\.jsdelivr/.test(fs.readFileSync(f, 'utf8'))]).toEqual([f, false]);
});
