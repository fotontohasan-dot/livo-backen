// tests/integration/adminGameThumbnail.test.js
// অ্যাডমিন → গেম: ছবি আপলোড বন্ধ (পরিষ্কার বার্তা), আর প্রোভাইডার sync সেই ছবি বদলায় না

const { pool } = require('../../db');
const {
  getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken
} = require('../helpers/app');

const PNG = Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), Buffer.alloc(32)]);


let adminAgent, csrf, gameId, game2Id;

beforeAll(async () => {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  await pool.query("UPDATE users SET role = $1, role_key = 'super_admin' WHERE username = $2", ['admin', username]);
  adminAgent = agent;
  csrf = extractCsrfToken((await adminAgent.get('/admin/games')).text);
  if (!csrf) throw new Error('CSRF token not found on /admin/games');
  const slug = 'thumb-test-' + Date.now();
  const r = await pool.query(
    `INSERT INTO games (slug, name, category, provider, provider_game_id, is_active)
     VALUES ($1, 'Thumb Test', 'live', 'thumbtest', $1, true) RETURNING id`, [slug]
  );
  gameId = r.rows[0].id;
  const r2 = await pool.query(
    `INSERT INTO games (slug, name, category, provider, provider_game_id, is_active)
     VALUES ($1, 'Thumb Bulk Two', 'live', 'thumbtest', $1, true) RETURNING id`, [slug + '-2']
  );
  game2Id = r2.rows[0].id;
});

afterAll(async () => {
  await pool.query('DELETE FROM games WHERE id = ANY($1)', [[gameId, game2Id].filter(Boolean)]).catch(() => {});
  await pool.end().catch(() => {});
});

const upload = (id, buf) => {
  const req = adminAgent.post(`/admin/games/${id}/thumbnail`).set('x-csrf-token', csrf);
  return buf ? req.attach('image', buf, { filename: 'a.png', contentType: 'image/png' }) : req;
};

describe('POST /admin/games/:id/thumbnail', () => {
  test('একটা ছবি বা অনেক ছবি/zip: 503 ও পরিষ্কার বার্তা, গেমের ছবি বদলায় না', async () => {
    const before = (await pool.query('SELECT thumbnail_url, thumbnail_locked FROM games WHERE id = $1', [gameId])).rows[0];
    for (const res of [
      await upload(gameId, PNG), await upload(gameId),
      await adminAgent.post('/admin/games/thumbnails/bulk').set('x-csrf-token', csrf)
        .attach('images', PNG, { filename: 'Thumb Test.png', contentType: 'image/png' })
    ]) {
      expect(res.status).toBe(503);
      expect(res.body.code).toBe('UPLOADS_DISABLED');
      expect(res.body.error.length).toBeGreaterThan(10);
    }
    expect((await pool.query('SELECT thumbnail_url, thumbnail_locked FROM games WHERE id = $1', [gameId])).rows[0]).toEqual(before);
  });

  test('প্রোভাইডার sync হাতে বসানো ছবি বদলায় না', async () => {
    const syncSql = require('fs').readFileSync(require.resolve('../../services/casinoGameSync'), 'utf8');
    expect(syncSql).toMatch(/CASE WHEN games\.thumbnail_locked THEN games\.thumbnail_url/);
  });
});
