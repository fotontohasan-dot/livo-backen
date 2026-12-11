// tests/integration/adminGameThumbnail.test.js
// অ্যাডমিন → গেম: হাতে ছবি আপলোড (R2), আর প্রোভাইডার sync সেই ছবি বদলায় না

const { pool } = require('../../db');
const mediaStore = require('../../services/mediaStore');
const {
  getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken
} = require('../helpers/app');

const pngOf = (w, h) => { const b = Buffer.alloc(40); Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]).copy(b); b.writeUInt32BE(w, 16); b.writeUInt32BE(h, 20); return b; };
const PNG = Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), Buffer.alloc(32)]);


// a minimal "stored" (uncompressed) zip — enough for the upload path, no extra dependency
function storedZip(entries) {
  const { crc32 } = require('zlib');
  const locals = []; const central = []; let offset = 0;
  for (const [name, data] of entries) {
    const n = Buffer.from(name); const crc = crc32(data);
    const lh = Buffer.alloc(30); lh.writeUInt32LE(0x04034b50, 0); lh.writeUInt16LE(20, 4); lh.writeUInt32LE(crc, 14);
    lh.writeUInt32LE(data.length, 18); lh.writeUInt32LE(data.length, 22); lh.writeUInt16LE(n.length, 26);
    const ch = Buffer.alloc(46); ch.writeUInt32LE(0x02014b50, 0); ch.writeUInt16LE(20, 4); ch.writeUInt16LE(20, 6);
    ch.writeUInt32LE(crc, 16); ch.writeUInt32LE(data.length, 20); ch.writeUInt32LE(data.length, 24);
    ch.writeUInt16LE(n.length, 28); ch.writeUInt32LE(offset, 42);
    locals.push(lh, n, data); central.push(ch, n); offset += 30 + n.length + data.length;
  }
  const cd = Buffer.concat(central);
  const end = Buffer.alloc(22); end.writeUInt32LE(0x06054b50, 0); end.writeUInt16LE(entries.length, 8);
  end.writeUInt16LE(entries.length, 10); end.writeUInt32LE(cd.length, 12); end.writeUInt32LE(offset, 16);
  return Buffer.concat([...locals, cd, end]);
}

let adminAgent, csrf, gameId, game2Id;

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
  const r2 = await pool.query(
    `INSERT INTO games (slug, name, category, provider, provider_game_id, is_active)
     VALUES ($1, 'Thumb Bulk Two', 'live', 'thumbtest', $1, true) RETURNING id`, [slug + '-2']
  );
  game2Id = r2.rows[0].id;
});

afterEach(() => jest.restoreAllMocks());

afterAll(async () => {
  await pool.query('DELETE FROM games WHERE id = ANY($1)', [[gameId, game2Id].filter(Boolean)]).catch(() => {});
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

  test('একসাথে: ছবি ও zip, নাম দেখে গেমে বসে; না মিললে তালিকায়', async () => {
    jest.spyOn(mediaStore, 'isR2Configured').mockReturnValue(true);
    let n = 0;
    jest.spyOn(mediaStore, 'uploadBuffer').mockImplementation(async () => ({ secure_url: `/media/games/b${++n}.png` }));
    const zipBuf = storedZip([['folder/Thumb Bulk Two.png', PNG], ['folder/nobody knows.png', PNG], ['folder/readme.txt', Buffer.from('x')]]);
    const res = await adminAgent.post('/admin/games/thumbnails/bulk').set('x-csrf-token', csrf)
      .field('provider', 'thumbtest')
      .attach('images', PNG, { filename: 'Thumb Test.png', contentType: 'image/png' })
      .attach('images', zipBuf, { filename: 'drive.zip', contentType: 'application/zip' });
    expect(res.status).toBe(200);
    const by = Object.fromEntries(res.body.results.map((r) => [r.file, r]));
    expect(by['Thumb Test.png']).toMatchObject({ status: 'ok', game: 'Thumb Test' });
    expect(by['Thumb Bulk Two.png']).toMatchObject({ status: 'ok', game: 'Thumb Bulk Two' });
    expect(by['nobody knows.png'].status).toBe('unmatched');
    expect(by['readme.txt']).toBeUndefined();
    expect(res.body.ok).toBe(2);
    const rows = (await pool.query('SELECT id, thumbnail_url, thumbnail_locked FROM games WHERE id = ANY($1) ORDER BY id', [[gameId, game2Id]])).rows;
    expect(rows.every((r) => r.thumbnail_locked && /^\/media\/games\/b\d\.png$/.test(r.thumbnail_url))).toBe(true);
  });

  test('চাইনিজ নাম ঠিক পড়ে; একই গেমের ব্যানার আর আইকন থাকলে কার্ডের মাপের কাছেরটা বসে', async () => {
    jest.spyOn(mediaStore, 'isR2Configured').mockReturnValue(true);
    const put = jest.spyOn(mediaStore, 'uploadBuffer').mockResolvedValue({ secure_url: '/media/games/sq.png' });
    await pool.query("UPDATE games SET name = '龙虎测试' WHERE id = $1", [game2Id]);
    const res = await adminAgent.post('/admin/games/thumbnails/bulk').set('x-csrf-token', csrf)
      .field('provider', 'thumbtest')
      .attach('images', pngOf(2560, 1440), { filename: '龙虎测试 PC.png', contentType: 'image/png' })
      .attach('images', pngOf(200, 200), { filename: '龙虎测试.png', contentType: 'image/png' });
    expect(res.status).toBe(200);
    const by = Object.fromEntries(res.body.results.map((r) => [r.file, r.status]));
    expect(by).toEqual({ '龙虎测试.png': 'ok', '龙虎测试 PC.png': 'duplicate' });
    expect(put).toHaveBeenCalledTimes(1);
    expect(put.mock.calls[0][0].readUInt32BE(16)).toBe(200);
  });

  test('প্রোভাইডার sync হাতে বসানো ছবি বদলায় না', async () => {
    const syncSql = require('fs').readFileSync(require.resolve('../../services/casinoGameSync'), 'utf8');
    expect(syncSql).toMatch(/CASE WHEN games\.thumbnail_locked THEN games\.thumbnail_url/);
  });
});
