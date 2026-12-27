// tests/parity/gateway.js
// চলমান Rust সার্ভার আর সরাসরি Node-এর উত্তর মেলায় (jest নয়, আলাদা চলে):
//   GATEWAY_URL=http://127.0.0.1:4200 NODE_URL=http://127.0.0.1:4201 node tests/parity/gateway.js
const http = require('http');
const net = require('net');
const zlib = require('zlib');
const crypto = require('crypto');
const fs = require('fs');
const path = require('path');

const RUST = new URL(process.env.GATEWAY_URL || 'http://127.0.0.1:4200');
const NODE = new URL(process.env.NODE_URL || 'http://127.0.0.1:4201');
const PUBLIC = path.join(__dirname, '..', '..', 'public');
let checks = 0;
const failures = [];
const fail = (m) => { failures.push(m); };

/** path কাঁচা পাঠানো হয় (fetch হলে ../ গুছিয়ে ফেলত) */
function get(base, p, { method = 'GET', headers = {}, body } = {}) {
  return new Promise((resolve, reject) => {
    const req = http.request({ host: base.hostname, port: base.port, path: p, method, headers: { host: 'site.test', ...headers }, agent: false }, (res) => {
      const chunks = [];
      res.on('data', (c) => chunks.push(c));
      res.on('end', () => {
        const raw = Buffer.concat(chunks);
        const enc = res.headers['content-encoding'];
        const plain = enc === 'br' ? zlib.brotliDecompressSync(raw) : enc === 'gzip' ? zlib.gunzipSync(raw) : raw;
        resolve({ status: res.statusCode, headers: res.headers, body: plain, size: raw.length });
      });
      res.on('error', reject);
    });
    req.on('error', reject);
    req.end(body);
  });
}

// প্রতি অনুরোধে বা সংকোচনের ধরনে বদলায়; বাকি সব হেডার হুবহু মিলতে হবে
const VOLATILE = new Set(['date', 'connection', 'keep-alive', 'transfer-encoding', 'content-length', 'x-request-id', 'ratelimit-remaining', 'ratelimit-reset', 'content-security-policy', 'content-security-policy-report-only']);
// পাতার HTML-এ প্রতিবার নতুন nonce ও সেশন থাকে, তাই তার ETag ও কুকির মান মেলে না; কুকির নাম মেলানো হয়
const isPage = (r) => /text\/html/.test(r.headers['content-type'] || '') && !r.headers['last-modified'];
const headersOf = (r) => JSON.stringify(Object.entries(r.headers).filter(([k]) => !VOLATILE.has(k) && !(k === 'etag' && isPage(r)))
  .map(([k, v]) => [k, k === 'set-cookie' ? v.map((c) => c.split('=')[0]) : v]).sort());
const sha = (b) => crypto.createHash('sha1').update(b).digest('hex');

// ইচ্ছাকৃত পার্থক্য: ফোল্ডারের ঠিকানা ৪০৪, /health ও লাইব্রেরি নিজের ETag-এ, ভাঙা JSON-এও সুরক্ষা-হেডার, সীমার বাইরের range-এ বাড়তি হেডার নেই, মাপ না বললে ৪১১
async function near(p, opts, want) { const [a, b] = [await get(RUST, p, opts), await get(NODE, p, opts)]; checks++; if (a.status !== want[0] || b.status !== want[1]) fail(`${opts.method || 'GET'} ${p}: ${a.status} ≠ ${want[0]} (Node ${b.status})`); }
async function same(p, opts = {}, { body = true } = {}) {
  const [a, b] = [await get(RUST, p, opts), await get(NODE, p, opts)];
  checks++;
  const label = `${opts.method || 'GET'} ${p} ${JSON.stringify(opts.headers || {})}`;
  if (a.status !== b.status) return fail(`${label}: status ${a.status} ≠ ${b.status}`);
  if (headersOf(a) !== headersOf(b)) return fail(`${label}: হেডার\n  Rust ${headersOf(a)}\n  Node ${headersOf(b)}`);
  if (body && sha(a.body) !== sha(b.body)) return fail(`${label}: বডি আলাদা`);
  if (a.headers['content-length'] && opts.method !== 'HEAD' && a.status !== 304 && Number(a.headers['content-length']) !== a.size) fail(`${label}: content-length ভুল`);
}

function files(dir = PUBLIC, prefix = '') {
  return fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? files(path.join(dir, e.name), `${prefix}/${e.name}`) : [`${prefix}/${e.name}`]));
}

/** Socket.IO: প্রথমে polling, তারপর আসল WebSocket আপগ্রেড */
function websocket(base) {
  return new Promise((resolve, reject) => {
    const s = net.connect(base.port, base.hostname, () => s.write(
      `GET /socket.io/?EIO=4&transport=websocket HTTP/1.1\r\nHost: site.test\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: ${crypto.randomBytes(16).toString('base64')}\r\n\r\n`));
    let buf = '';
    s.setTimeout(8000, () => { s.destroy(); reject(new Error(`WebSocket সাড়া নেই: ${buf.slice(0, 80)}`)); });
    s.on('data', (d) => { buf += d.toString('latin1'); if (buf.includes('"sid"')) { s.destroy(); resolve(buf.split('\r\n')[0]); } });
    s.on('error', reject);
  });
}

let said = false; // মাঝপথে থেমে গেলে চুপচাপ পাস নয়
process.on('exit', (c) => { if (!said && !c) { console.error('✗ তুলনা শেষ হয়নি'); process.exitCode = 1; } });
(async () => {
  const all = files();
  for (const f of all.filter((f) => !f.startsWith('/uploads/'))) {
    const p = encodeURI(f);
    for (const enc of [undefined, 'gzip, deflate, br', 'gzip']) await same(p, enc ? { headers: { 'accept-encoding': enc } } : {});
    await same(`${p}?v=dev`, {}, { body: false });
    await same(p, { method: 'HEAD', headers: { 'accept-encoding': 'br' } });
  }
  const css = '/css/style.css';
  const { headers: h } = await get(NODE, css);
  const conditional = [{ 'if-none-match': h.etag }, { 'if-none-match': h.etag.slice(2) }, { 'if-none-match': '"x"' }, { 'if-none-match': '*' }, { 'if-modified-since': h['last-modified'] },
    { 'if-none-match': h.etag, 'if-modified-since': 'Sat, 01 Jan 2000 00:00:00 GMT' }, { 'if-none-match': h.etag, 'cache-control': 'no-cache' }, { range: 'bytes=0-9' }, { range: 'bytes=999999999-' },
    { 'accept-encoding': 'br;q=0, gzip' }, { 'accept-encoding': '*' }, { 'accept-encoding': 'identity' }, { 'accept-encoding': 'zstd' }, { 'accept-encoding': '' }];
  for (const headers of conditional) for (const p of [css, '/favicon.ico', '/fonts/admin/inter-latin-400-normal.woff2']) await (/9999/.test(headers.range) ? near(p, { headers }, [416, 416]) : same(p, { headers }));

  // ফায়ারওয়াল, ভুল পাথ ও সাধারণ রুট
  const odd = ['/.env', '/css/../package.json', '/css/%2e%2e/app.js', '/css/style.css%00', '/CSS/style.css', '/css/style.css/', '/css/style.css?x=1', "/css/style.css?v=1'%20OR%201=1", '/css/style.css?v=%3Cscript%3Ealert(1)%3C/script%3E',
    '/js/nope.js', '/js/app.js.map', '/uploads/.gitkeep', '/wp-login.php', '/server.js', '/robots.txt', '/sitemap.xml', '/login', '/register', '/no-such-page', '/admin', '/profile', '/api/ticker', '/%E0%A4%A', '/service-worker.js'];
  for (const p of odd) await same(p, {}, { body: false });
  await near('/css//style.css', {}, [404, 200]); await near('/css', {}, [404, 301]); await near('/health', {}, [200, 200]); await near('/js/vendor/confetti.browser.js', {}, [200, 200]);
  // প্রোভাইডার কলব্যাক না-এনকোড করা অক্ষর পাঠাতে পারে
  for (const c of ['|', '"', '{', '}', '[', ']', '^', '`', '\\', "'", '~', '!', '$', '(', ')', ',', ';', '@', ':', '#', '<', '>', '\u00e9']) {
    const [a, b] = [await get(RUST, `/health?x=a${c}b`), await get(NODE, `/health?x=a${c}b`)];
    checks++;
    // " < > না-এনকোড করা থাকলে Rust ৪০০ দেয় (RFC 3986-এ অবৈধ); Node মেনে নিত
    if (a.status !== (['"', '<', '>'].includes(c) ? 400 : b.status)) fail(`কাঁচা ${JSON.stringify(c)}: ${a.status} ≠ ${b.status}`);
  }
  for (const p of ['/login', '/payment/deposit', '/css/style.css', '/api/nope']) {
    await same(p, { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded' }, body: 'a=1' }, { body: false });
    await near(p, { method: 'POST', headers: { 'content-type': 'application/json' }, body: '{bad' }, [400, 400]);
  }

  // ভাগ করে পাঠানো (chunked) বড় বডি ও সেশন কুকি
  await near('/login', { method: 'POST', headers: { 'content-type': 'application/json', 'transfer-encoding': 'chunked' }, body: JSON.stringify({ x: 'y'.repeat(300000) }) }, [411, 413]);
  for (const base of [RUST, NODE]) {
    const page = await get(base, '/login');
    const cookie = (page.headers['set-cookie'] || []).map((c) => c.split(';')[0]).join('; ');
    const token = await get(base, '/csrf-token', { headers: { cookie } });
    checks++;
    if (!cookie || !JSON.parse(token.body).token || !page.body.toString().includes(JSON.parse(token.body).token)) fail(`${base.port}: সেশন কুকি ঠিকমতো ফেরেনি`);
  }

  // সকেট Rust নিজে ধরে (server-rs/src/hub.rs), ভেতরের Node আর ধরে না
  const ws = await websocket(RUST);
  checks++;
  if (!ws.includes('101')) fail(`WebSocket: ${ws}`);

  said = true;
  console.log(`${all.length}টা ফাইল, মোট ${checks}টা তুলনা, অমিল ${failures.length}`);
  failures.slice(0, 25).forEach((f) => console.error(`✗ ${f}`));
  process.exit(failures.length ? 1 : 0);
})().catch((e) => { console.error(e); process.exit(1); });
