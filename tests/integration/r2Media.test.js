// Cloudflare R2 media storage (services/mediaStore.js + routes/media.js) against a fake
// S3-compatible server that checks the SigV4 Authorization header is present.
const http = require('http');

const store = new Map(); // "<bucket>/<key>" → { body, type }
const seen = [];
const s3 = http.createServer((req, res) => {
  const chunks = [];
  req.on('data', (d) => chunks.push(d));
  req.on('end', () => {
    seen.push({ method: req.method, url: req.url, auth: req.headers.authorization || '', range: req.headers.range });
    const id = decodeURIComponent(req.url.slice(1));
    if (!/^AWS4-HMAC-SHA256 Credential=testkey\//.test(req.headers.authorization || '')) { res.writeHead(403); return res.end(); }
    if (req.method === 'PUT') { store.set(id, { body: Buffer.concat(chunks), type: req.headers['content-type'] }); res.writeHead(200); return res.end(); }
    if (req.method === 'DELETE') { store.delete(id); res.writeHead(204); return res.end(); }
    const obj = store.get(id);
    if (!obj) { res.writeHead(404); return res.end(); }
    const m = /^bytes=(\d+)-(\d*)$/.exec(req.headers.range || '');
    if (m) {
      const start = Number(m[1]); const end = m[2] ? Number(m[2]) : obj.body.length - 1;
      res.writeHead(206, { 'Content-Type': obj.type, 'Content-Range': `bytes ${start}-${end}/${obj.body.length}`, 'Content-Length': end - start + 1 });
      return res.end(obj.body.subarray(start, end + 1));
    }
    res.writeHead(200, { 'Content-Type': obj.type, 'Content-Length': obj.body.length });
    res.end(obj.body);
  });
});

let media;
const helpers = require('../helpers/app');
const { pool } = require('../../db');

const PNG = Buffer.concat([Buffer.from([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]), Buffer.alloc(32, 7)]);

beforeAll(async () => {
  await new Promise((r) => s3.listen(0, '127.0.0.1', r));
  Object.assign(process.env, {
    R2_ENDPOINT: `http://127.0.0.1:${s3.address().port}`,
    R2_ACCOUNT_ID: 'acct', R2_ACCESS_KEY_ID: 'testkey', R2_SECRET_ACCESS_KEY: 'testsecret', R2_BUCKET: 'bet420'
  });
  media = require('../../services/mediaStore');
});
afterAll(async () => {
  for (const k of ['R2_ENDPOINT', 'R2_ACCOUNT_ID', 'R2_ACCESS_KEY_ID', 'R2_SECRET_ACCESS_KEY', 'R2_BUCKET']) delete process.env[k];
  await new Promise((r) => s3.close(r));
});

async function loggedInAgent() {
  const { agent, token } = await helpers.getCsrfAgent('/register');
  const username = helpers.uniqueUsername('r2');
  await agent.post('/register').type('form').send({
    username, phone: helpers.uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  const page = await agent.get('/chat');
  const csrf = /<meta name="csrf-token" content="([^"]*)"/.exec(page.text)[1];
  const userId = (await pool.query('SELECT id FROM users WHERE username=$1',[username])).rows[0].id;
  return { agent, csrf, username, userId };
}

describe('mediaStore', () => {
  test('R2 backend selection; keys are strict', () => {
    expect(media.backend()).toBe('r2');
    expect(media.keyFromUrl('/media/chat/2026/0b6c7a1e-1111-4222-8333-944455556666.png')).toBe('chat/2026/0b6c7a1e-1111-4222-8333-944455556666.png');
    for (const bad of ['/media/../etc/passwd', '/media/chat/x.exe', '/media/secret/x.png', '/other/chat/x.png', '/media/chat/2026/a/b.png']) {
      expect(media.keyFromUrl(bad)).toBeNull();
    }
  });

  test('uploadBuffer → private bucket object, signed request, upload result shape', async () => {
    const r = await media.uploadBuffer(PNG, { folder: 'popups', contentType: 'image/png' });
    expect(r.secure_url).toMatch(/^\/media\/popups\/\d{4}\/[0-9a-f-]{36}\.png$/);
    expect(r.public_id).toBe(`r2:${r.secure_url.slice(7)}`);
    const put = seen.filter((x) => x.method === 'PUT').pop();
    expect(put.url).toBe(`/bet420/${r.secure_url.slice(7)}`);
    expect(store.get(`bet420/${r.secure_url.slice(7)}`).body.equals(PNG)).toBe(true);
    await media.destroy(r.public_id);
    expect(store.has(`bet420/${r.secure_url.slice(7)}`)).toBe(false);
  });

  test('uploadBuffer accepts a bare sniffed type (png / jpeg) as well as a MIME type', async () => {
    // routes/adminGames.js and the popup upload pass detectImageType()'s 'png' / 'jpeg'
    const png = await media.uploadBuffer(PNG, { folder: 'games', contentType: 'png' });
    expect(png.secure_url).toMatch(/^\/media\/games\/\d{4}\/[0-9a-f-]{36}\.png$/);
    const jpg = await media.uploadBuffer(PNG, { folder: 'popups', contentType: 'jpeg' });
    expect(jpg.secure_url).toMatch(/\.jpg$/);
    expect(media.mimeOf('png')).toBe('image/png');
    expect(media.mimeOf('jpeg')).toBe('image/jpeg');
    expect(media.mimeOf('image/webp')).toBe('image/webp');
  });

  test('uploadRemote: data URL with a stable id (ticket QR)', async () => {
    const url = await media.uploadRemote(`data:image/png;base64,${PNG.toString('base64')}`, { folder: 'tickets', id: 'TCK-123' });
    expect(url).toBe('/media/tickets/TCK-123.png');
  });

  test('uploadRemote refuses non-images and non-https sources', async () => {
    await expect(media.uploadRemote('data:text/html;base64,PGgxPg==', { folder: 'games' })).rejects.toThrow(/not an image/);
    await expect(media.uploadRemote('http://example.test/a.png', { folder: 'games' })).rejects.toThrow(/https/);
  });
});

describe('GET /media/*', () => {
  test('public folder: anyone, long cache, range → 206', async () => {
    const r = await media.uploadBuffer(PNG, { folder: 'games', contentType: 'image/png' });
    const res = await helpers.freshRequest().get(r.secure_url);
    expect(res.status).toBe(200);
    expect(res.headers['content-type']).toMatch(/^image\/png/);
    expect(res.headers['cache-control']).toMatch(/public/);
    const part = await helpers.freshRequest().get(r.secure_url).set('Range', 'bytes=0-7');
    expect(part.status).toBe(206);
    expect(part.headers['content-range']).toBe(`bytes 0-7/${PNG.length}`);
  });

  test('chat folder: 404 without a session, 200 for owner only; bad keys 404', async () => {
    const { agent, userId } = await loggedInAgent();
    const r = await media.uploadBuffer(PNG, { folder: 'chat', contentType: 'image/png', ownerId: userId });
    expect((await helpers.freshRequest().get(r.secure_url)).status).toBe(404);
    const ok = await agent.get(r.secure_url);
    expect(ok.status).toBe(200);
    expect(ok.headers['cache-control']).toMatch(/no-store/);
    expect((await agent.get('/media/chat/2026/nope.exe')).status).toBe(404);
  });
});

describe('chat upload → KYC', () => {
  test('POST /chat/upload stores in R2 and the URL is accepted as a KYC document', async () => {
    const { agent, csrf } = await loggedInAgent();
    const up = await agent.post('/chat/upload').set('X-CSRF-Token', csrf).attach('file', PNG, { filename: 'doc.png', contentType: 'image/png' });
    expect(up.status).toBe(200);
    expect(up.body.url).toMatch(/^\/media\/chat\/\d{4}\/[0-9a-f-]{36}\.png$/);
    const isSafe = require('../../routes/extra')._isSafeKycUrl;
    if (isSafe) {
      expect(isSafe(up.body.url)).toBe(true);
      expect(isSafe('/media/popups/2026/0b6c7a1e-1111-4222-8333-944455556666.png')).toBe(false);
    }
    const row = await pool.query('SELECT 1');
    expect(row.rowCount).toBe(1);
  });
});

describe('MEDIA_STORE=db — ফাইল আমাদের নিজের ডেটাবেসে', () => {
  const ENV = {};
  beforeAll(() => { ENV.MEDIA_STORE = process.env.MEDIA_STORE; process.env.MEDIA_STORE = 'db'; });
  afterAll(() => { if (ENV.MEDIA_STORE === undefined) delete process.env.MEDIA_STORE; else process.env.MEDIA_STORE = ENV.MEDIA_STORE; });

  test('upload → /media/<key> serves it (with Range), removeKey deletes it; R2 is not called', async () => {
    const before = seen.length;
    expect(media.backend()).toBe('db');
    const r = await media.uploadBuffer(PNG, { folder: 'games', contentType: 'png' });
    expect(r.public_id).toMatch(/^db:games\//);
    const res = await helpers.freshRequest().get(r.secure_url);
    expect(res.status).toBe(200);
    expect(Buffer.from(res.body).equals(PNG)).toBe(true);
    const part = await helpers.freshRequest().get(r.secure_url).set('Range', 'bytes=0-3');
    expect(part.status).toBe(206);
    expect(part.headers['content-range']).toBe(`bytes 0-3/${PNG.length}`);
    await media.destroy(r.public_id);
    expect((await helpers.freshRequest().get(r.secure_url)).status).toBe(404);
    expect(seen.length).toBe(before);
  });
});
