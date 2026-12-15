// /game-img/:id + withThumbs: provider image links (blocked by CSP) are served from our domain.
const helpers = require('../helpers/app');

let pool;
const ids = [];
beforeAll(() => { ({ pool } = require('../../db')); });
afterAll(async () => { for (const id of ids) await pool.query('DELETE FROM games WHERE id = $1', [id]).catch(() => {}); });

async function game(thumb) {
  const s = `gi-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
  const r = await pool.query(
    `INSERT INTO games (slug, name, category, provider, provider_game_id, thumbnail_url)
     VALUES ($1,$1,'slots','scorpio',$1,$2) RETURNING id`, [s, thumb]);
  ids.push(r.rows[0].id);
  return r.rows[0].id;
}

test('withThumbs points external provider links at /game-img/<id>, keeps own and Cloudinary links', async () => {
  const { withThumbs } = require('../../services/staticGameThumbs');
  const out = await withThumbs([
    { id: 7, provider: 'scorpio', thumbnail_url: 'https://cdn.provider.example/g.png' },
    { id: 8, provider: 'scorpio', thumbnail_url: '/images/x.png' },
    { id: 9, provider: 'scorpio', thumbnail_url: 'https://res.cloudinary.com/a/b.png' },
    { id: 10, provider: 'scorpio', thumbnail_url: null }
  ]);
  expect(out.map((g) => g.thumbnail_url)).toEqual(['/game-img/7', '/images/x.png', 'https://res.cloudinary.com/a/b.png', null]);
});

test('/game-img: unknown id, non-https link, unreachable image → 404', async () => {
  const r1 = await helpers.freshRequest().get('/game-img/999999999');
  expect(r1.status).toBe(404);
  const a = await game('http://insecure.example/g.png');
  expect((await helpers.freshRequest().get(`/game-img/${a}`)).status).toBe(404);
  const b = await game('https://nonexistent.invalid/g.png');
  expect((await helpers.freshRequest().get(`/game-img/${b}`)).status).toBe(404);
  expect((await helpers.freshRequest().get('/game-img/abc')).status).toBe(404);
});
