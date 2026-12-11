// tests/integration/adminGameThumbnail.test.js
// অ্যাডমিন → গেম: হাতে ছবি আপলোড (R2), আর প্রোভাইডার sync সেই ছবি বদলায় না

const { pool } = require('../../db');
const mediaStore = require('../../services/mediaStore');
const {
  getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken
} = require('../helpers/app');

const PNG = Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), Buffer.alloc(32)]);

let adminAgent, csrf, gameId;

beforeAll(async () => {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  await pool.query('UPDATE users SET role = $1 WHERE username = $2', ['admin', username]);
  adminAgent = agent;
  csrf = extractCsrfToken((await adminAgent.get('/admin/games')).text);
  if (!csrf) throw new Error('CSRF token not found on /admin/games');
  const slug = 'thumb-test-' + Date.now();
  const r = await pool.query(
    `INSERT INTO games (slug, name, category, provider, provider_game_id, is_active)
     VALUES ($1, 'Thumb Test', 'live', 'thumbtest', $1, true) RETURNING id`, [slug]
  );
  gameId = r.rows[0].id;
});

afterEach(() => jest.restoreAllMocks());

afterAll(async () => {
  if (gameId) await pool.query('DELETE FROM games WHERE id = $1', [gameId]).catch(() => {});
  await pool.end().catch(() => {});
});

const upload = (id, buf) => {
  const req = adminAgent.post(`/admin/games/${id}/thumbnail`).set('x-csrf-token', csrf);
  return buf ? req.attach('image', buf, { filename: 'a.png', contentType: 'image/png' }) : req;
};

describe('POST /admin/games/:id/thumbnail', () => {
  test('ফাইল নেই / ছবি নয় → 400; R2 না থাকলে 503', async () => {
    expect((await upload(gameId)).status).toBe(400);
    expect((await upload(gameId, Buffer.from('<?php echo 1; ?> not an image'))).status).toBe(400);
    jest.spyOn(mediaStore, 'isR2Configured').mockReturnValue(false);
    expect((await upload(gameId, PNG)).status).toBe(503);
  });

  test('ঠিক ছবি → R2-এ যায়, গেমে বসে ও lock হয়; অজানা id → 404', async () => {
    jest.spyOn(mediaStore, 'isR2Configured').mockReturnValue(true);
    const put = jest.spyOn(mediaStore, 'uploadBuffer').mockResolvedValue({ secure_url: '/media/games/abc.png' });
    const res = await upload(gameId, PNG);
    expect(res.status).toBe(200);
    expect(res.body.url).toBe('/media/games/abc.png');
    expect(put.mock.calls[0][1]).toMatchObject({ folder: 'games', contentType: 'png' });
    const row = (await pool.query('SELECT thumbnail_url, thumbnail_locked FROM games WHERE id = $1', [gameId])).rows[0];
    expect(row).toEqual({ thumbnail_url: '/media/games/abc.png', thumbnail_locked: true });
    expect((await upload(999999999, PNG)).status).toBe(404);
  });

  test('প্রোভাইডার sync হাতে বসানো ছবি বদলায় না', async () => {
    const syncSql = require('fs').readFileSync(require.resolve('../../services/casinoGameSync'), 'utf8');
    expect(syncSql).toMatch(/CASE WHEN games\.thumbnail_locked THEN games\.thumbnail_url/);
  });
});
