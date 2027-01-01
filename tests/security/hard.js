// tests/security/hard.js
// চাপে ও ভাঙা অবস্থায় সার্ভার: দ্ব্যর্থক HTTP, বিশাল ও ধীর অনুরোধ, এলোমেলো তথ্য (fuzz), ডাটাবেস হারানো ও ফেরা, পাসওয়ার্ডের hash, restart-এর পরে দৈনিক কাজ, থামা।
//   DATABASE_URL=… npm run test:hard      (শুধু পরীক্ষার ডাটাবেসে; আগে npm run build ও cargo build --release)
// FUZZ_SEED দিলে আগের এলোমেলো তথ্যই আবার আসে।
const net = require('node:net'); const fs = require('node:fs'); const path = require('node:path'); const crypto = require('node:crypto'); const { spawn } = require('node:child_process');
const ROOT = path.join(__dirname, '../..'); const PORT = Number(process.env.HARD_PORT || 3190); const DB = new URL(process.env.DATABASE_URL);
if (!/test|fresh|parity|hard/.test(DB.pathname)) { console.error('ডাটাবেসের নামে test, fresh, parity বা hard নেই, তাই চালানো হলো না'); process.exit(2); }
Object.assign(process.env, { SESSION_SECRET: 'hard_only_session_secret_hard_only_session_secret_hard_only_0123456789', E2E_BASE_URL: `http://127.0.0.1:${PORT}` });
const kit = require('../e2e/attackTools'); const bcrypt = require('bcryptjs'); const smuggle = require('../../scripts/stagingHttpCheck');
const sleep = (ms) => new Promise((r) => setTimeout(r, ms)); let bad = 0; let good = 0;
const ok = (name, pass, more = '') => { if (pass) good++; else bad++; console.log(`${pass ? '✅' : '❌'} ${name}${more === '' ? '' : `: ${more}`}`); };

// ---------- ডাটাবেসের সামনে একটা দরজা, যেটা ইচ্ছেমতো বন্ধ করা যায় ----------
const gate = { mode: 'open', all: new Set(), lag: 0 };
const door = net.createServer((a) => {
  if (gate.mode === 'shut') return a.destroy();
  gate.all.add(a); a.on('error', () => {}); a.on('close', () => gate.all.delete(a));
  if (gate.mode === 'silent') return; // সংযোগ নেয়, উত্তর দেয় না
  const b = net.connect(Number(DB.port) || 5432, DB.hostname); b.on('error', () => a.destroy());
  // চুপ অবস্থায় চলতি সংযোগেও কিছু যায় না
  a.on('data', (d) => { if (gate.mode !== 'silent') b.write(d); }); b.on('data', (d) => { if (gate.mode === 'silent') return; if (gate.lag) setTimeout(() => a.write(d), gate.lag); else a.write(d); });
  a.on('close', () => b.destroy()); b.on('close', () => a.destroy());
});
const setGate = (mode, cut = true) => { gate.mode = mode; if (cut) for (const s of gate.all) s.destroy(); };

// ---------- সার্ভার ----------
// সার্ভার যেখানে লেখে (ভাষা, ছবি) সেটা আলাদা কপি; নইলে এলোমেলো অনুরোধ রিপোর ফাইল বদলে দিত
const HOME = fs.mkdtempSync('/tmp/hard-site-'); for (const d of ['locales', 'public', 'build']) if (fs.existsSync(path.join(ROOT, d))) fs.cpSync(path.join(ROOT, d), path.join(HOME, d), { recursive: true, preserveTimestamps: true });
for (const f of ['server-rs', 'assets', 'config', '.env.example', 'package.json']) fs.symlinkSync(path.join(ROOT, f), path.join(HOME, f));
let server; let log = ''; const BACKUPS = fs.mkdtempSync('/tmp/hard-backups-');
async function boot(more = {}) {
  const url = new URL(DB); url.hostname = '127.0.0.1'; url.port = door.address().port; log = '';
  const env = { APP_ROOT: HOME, PATH: process.env.PATH, HOME: '/tmp', NODE_ENV: 'test', PORT: String(PORT), DATABASE_URL: String(url), DATABASE_SSL: 'false', SESSION_SECRET: process.env.SESSION_SECRET, PUBLIC_APP_URL: kit.BASE.origin, TRUST_PROXY_HOPS: '1', DISABLE_BACKGROUND_WORKER: 'true', FIREWALL_BAN_ENABLED: 'false', BACKUP_DIR: BACKUPS, ...more };
  server = spawn(process.env.SERVER || path.join(ROOT, 'server-rs/target/release/livo_server'), [], { cwd: HOME, env }); server.env = env;
  server.gone = new Promise((r) => server.on('exit', (code, signal) => { server.over = { code, signal }; r(server.over); }));
  for (const s of [server.stdout, server.stderr]) s.on('data', (d) => { log = (log + d).slice(-400000); });
  for (let i = 0; i < 90; i++) { if (server.over) break; if (await status('/health') === 200) return; await sleep(1000); }
  console.log(log.slice(-3000)); throw new Error('সার্ভার ওঠেনি');
}
const status = (p, ms = 15000) => Promise.race([kit.send('GET', p).then((r) => r.status, () => 0), sleep(ms).then(() => -1)]);
const rss = () => Math.round(Number(/VmRSS:\s+(\d+)/.exec(fs.readFileSync(`/proc/${server.pid}/status`, 'utf8'))[1]) / 1024);
const raw = (text, ms = 4000) => new Promise((res) => { let out = ''; const s = net.connect(PORT, '127.0.0.1', () => { s.write(text); }); const end = () => { s.destroy(); res(out); }; s.setTimeout(ms, end); s.on('data', (d) => { out += d.toString('latin1'); }); s.on('close', end); s.on('error', end); });
const alive = async (name) => ok(`${name}: তারপরও সার্ভার চলে`, !server.over && await status('/health') === 200 && await status('/login') === 200);
/** ভেতরের খবর: ডাটাবেসের বার্তা, কোডের ঠিকানা, panic */
const LEAK = /\bat (src|server-rs)\/|panicked at|SQLSTATE|syntax error at or near|relation "|invalid input syntax|tokio|deadpool|postgres(ql)?:\/\/|\/home\/|\/src\/|RUST_BACKTRACE/i;

async function http() {
  const lines = []; const code = await smuggle.run({ env: { APP_ENV: 'staging', PUBLIC_APP_URL: kit.BASE.origin }, log: { log: (l) => lines.push(l), error: (l) => lines.push(l) }, waitMs: 2500 });
  ok('দ্ব্যর্থক HTTP অনুরোধ (request smuggling)', code === 0, code === 0 ? `${smuggle.CASES.length}টা ধরন` : lines.join(' | '));
  const big = 'x'.repeat(24 * 1024 * 1024); const before = rss();
  const all = await Promise.all(Array.from({ length: 6 }, () => kit.send('POST', '/login', { raw: big }).then((r) => r.status, () => 'বন্ধ')));
  ok('একসাথে ৬টা ২৪ MB অনুরোধ নেওয়া হয় না', all.every((s) => s === 'বন্ধ' || (s >= 400 && s < 500)), all.join(', ')); ok('তাতে মেমোরি বাড়ে না', rss() - before < 60, `${before} → ${rss()} MB`);
  const head = await raw(`GET / HTTP/1.1\r\nHost: ${kit.BASE.host}\r\nX-Long: ${'y'.repeat(900000)}\r\n\r\n`); ok('৯০০ KB হেডার নেওয়া হয় না', !/^HTTP\/1\.1 2/.test(head), head.split('\r\n')[0] || 'সংযোগ বন্ধ');
  const many = await raw(`GET / HTTP/1.1\r\nHost: ${kit.BASE.host}\r\n${Array.from({ length: 500 }, (_, i) => `X-${i}: 1`).join('\r\n')}\r\n\r\n`); ok('৫০০টা হেডার নেওয়া হয় না', !/^HTTP\/1\.1 2/.test(many), many.split('\r\n')[0] || 'সংযোগ বন্ধ');
  await alive('ভাঙা HTTP');
}
async function crowd() {
  // অসংখ্য আলাদা ঠিকানার পরীক্ষা limits.rs-এর নিজের টেস্টে
  const ip = '10.77.1.1'; const got = {}; const from = '/payment/sslcommerz/fail'; await Promise.all(Array.from({ length: 24 }, async () => { for (let i = 0; i < 130; i++) { const s = (await kit.send('POST', from, { ip, raw: 'tran_id=x' }).catch(() => ({ status: 0 }))).status; got[s] = (got[s] || 0) + 1; } }));
  ok('সীমা পেরোলে গেটওয়ে-ফেরত পাতা ৪২৯ দেয়, ৫০০ নয়', got[429] > 0 && !Object.keys(got).some((s) => s >= 500 || s <= 0), JSON.stringify(got));
}
async function slow() {
  const held = await Promise.all(Array.from({ length: 700 }, (_, i) => new Promise((r) => { const s = net.connect(PORT, '127.0.0.1', () => { s.write(i % 2 ? `GET / HTTP/1.1\r\nHost: ${kit.BASE.host}\r\nX-Slow: ` : `POST /login HTTP/1.1\r\nHost: ${kit.BASE.host}\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: 5000\r\n\r\na=`); r(s); }); s.on('error', () => { s.dead = true; r(s); }); s.on('close', () => { s.dead = true; }); s.resume(); })));
  const t = Date.now(); const s = await status('/login'); const ms = Date.now() - t; ok('৭০০টা অর্ধেক-পাঠানো সংযোগের মধ্যেও পাতা খোলে', s === 200 && ms < 3000, `${s}, ${ms} ms, ${rss()} MB`);
  for (let i = 0; i < 40 && held.some((h) => !h.dead); i++) await sleep(1000);
  ok('ধীর সংযোগগুলো ৪০ সেকেন্ডের মধ্যে নিজে কাটা পড়ে', held.every((h) => h.dead), `${held.filter((h) => !h.dead).length}টা বাকি`); held.forEach((h) => h.destroy());
}
async function pages() {
  // প্রতিটা পাতা, তিন রকম মানুষ, পাতার নম্বরে ভুল মান
  const wrong = []; let n = 0; const who = { অতিথি: () => null, ইউজার: () => kit.newUser(), অ্যাডমিন: () => kit.newAdmin() }; const list = kit.routes('get').filter((p) => !/logout|backup|restore/.test(p));
  for (const [name, make] of Object.entries(who)) for (const page of ['0', '-1', 'abc', '99999999999999999999']) { const w = await make(); await kit.unlimited(); const queue = [...list]; await Promise.all(Array.from({ length: 8 }, async () => { for (let p; (p = queue.shift());) { const url = `${kit.fill(p, '1')}?page=${page}&limit=${page}&offset=${page}`; const r = await kit.send('GET', url, { cookie: w && w.cookie }).catch(() => ({ status: 0, body: '' })); n++; if (r.status <= 0 || (r.status >= 500 && !(r.status === 503 && (/NOT_CONFIGURED|UPLOADS_DISABLED|not configured/i.test(r.body) || url.startsWith('/api/admin/db-live/health'))))) wrong.push(`${r.status} ${url} [${name}]`); } })); }
  ok(`প্রতিটা পাতা ভুল পাতা-নম্বরেও চলে (${n}টা)`, !wrong.length, wrong.slice(0, 20).join('\n   '));
}
async function fuzz() {
  const seed = process.env.FUZZ_SEED || crypto.randomBytes(6).toString('hex'); let n = 0;
  const num = (max) => crypto.createHash('sha256').update(`${seed}:${n++}`).digest().readUInt32BE(0) % max; const pick = (l) => l[num(l.length)];
  const ODD = ['%00', '%ff%fe', '..%2f..%2fetc%2fpasswd', '%', '%0d%0aX-Bad:1', '\'"`;--', '{}', '[]', '-1', '0', '99999999999999999999', '1e309', 'NaN', 'null', '٣٤', '%F0%9F%92%A5', '<svg/onload=1>', '${7*7}', 'a'.repeat(3000), '2147483648', '1.5', '%E0%A6'];
  const deep = (k) => '['.repeat(k) + ']'.repeat(k); const enc = (s) => encodeURIComponent(s).replace(/%25/g, '%');
  // একজনের সীমা (১৫ মিনিটে ৬০০) যেন বাকি পাহারা ঢেকে না দেয়, তাই অনেকজন
  const who = [null, null]; for (let i = 0; i < 10; i++) who.push(await kit.newUser(), await kit.newAdmin()); for (let i = 0; i < 4; i++) who.push(await kit.newAgent()); const list = { GET: kit.routes('get'), POST: kit.routes('post') };
  // এগুলো সবার লগইন, পাসওয়ার্ড বা ডাটাবেস বদলায়; এলোমেলো চাপে পরের পরীক্ষা ভাঙত
  const skip = /logout|restore|backup|broadcast|sync|reset|clean/i; const BODY = [(f) => [new URLSearchParams(Object.fromEntries(f)).toString(), 'application/x-www-form-urlencoded'], (f) => [JSON.stringify(Object.fromEntries(f)), 'application/json'], () => [`{"_csrf":"${kit.CSRF}","a":${deep(5000)}}`, 'application/json'], () => [crypto.createHash('sha512').update(String(n)).digest().toString('latin1'), 'application/json'], (f) => [`--b\r\nContent-Disposition: form-data; name="${f[0][0]}"; filename="../../x.php"\r\n\r\n<?php\r\n--b`, 'multipart/form-data; boundary=b'], () => ['', 'text/xml']];
  const seen = {}; const wrong = []; const leaks = []; const TOTAL = Number(process.env.FUZZ_N || 6000); let done = 0;
  const one = async () => {
    const method = pick(['GET', 'GET', 'POST', 'POST', 'POST', 'PUT', 'DELETE', 'PATCH', 'OPTIONS', 'HEAD', 'TRACE']); const src = pick(list[method] || list.GET); const odd = pick(ODD); let p = kit.fill(src, num(3) ? String(num(50)) : odd);
    if (skip.test(p)) return; if (num(2)) p += `?${pick(kit.FIELDS)}=${pick(ODD)}&page=${pick(ODD)}&${pick(kit.FIELDS)}[a][b]=${pick(ODD)}`; p = p.replace(/[^\x21-\x7e]/g, enc).replace(/[<>"`{}\s]/g, encodeURIComponent);
    const f = [['_csrf', kit.CSRF], ...Array.from({ length: 1 + num(6) }, () => [pick(kit.FIELDS), pick(ODD)])]; const [body, type] = pick(BODY)(f); const w = pick(who);
    const r = await Promise.race([kit.send(method, p, { cookie: w && w.cookie, raw: method === 'GET' || method === 'HEAD' ? '' : Buffer.from(body, 'latin1'), headers: { 'content-type': type } }).catch((e) => ({ status: 0, body: e.message })), sleep(20000).then(() => ({ status: -1, body: '' }))]); done++;
    const at = `${method} ${p.slice(0, 120)} [${w ? w.username : 'অতিথি'}] ${type.slice(0, 24)}`; // যে সেবার কী বা আপলোড এখানে বসানো নেই সেটার সৎ উত্তর ৫০৩
    seen[r.status] = (seen[r.status] || 0) + 1; const unset = r.status === 503 && (/NOT_CONFIGURED|UPLOADS_DISABLED|not configured|"configured":false/i.test(r.body) || method === 'HEAD' || p.startsWith('/api/admin/db-live/health')); if ((r.status >= 500 && !unset) || r.status <= 0) wrong.push(`${r.status} ${at}`); if (LEAK.test(r.body)) leaks.push(`${LEAK.exec(r.body)[0]} ← ${at}`);
  };
  const clear = setInterval(() => kit.unlimited().catch(() => {}), 400); await Promise.all(Array.from({ length: 12 }, async () => { while (done < TOTAL && !server.over) await one(); })); clearInterval(clear);
  ok(`এলোমেলো ${done}টা অনুরোধে 5xx বা ঝুলে থাকা নেই (seed ${seed})`, !wrong.length, wrong.length ? `${wrong.length}টা\n   ${wrong.slice(0, 25).join('\n   ')}` : ''); console.log(`   উত্তর: ${JSON.stringify(seen)}`); ok('ভেতরের খবর ফাঁস হয় না', !leaks.length, leaks.slice(0, 10).join('\n   '));
  ok('লগে panic নেই', !/panicked at/.test(log), (/.*panicked at.*/.exec(log) || [''])[0]); await alive('fuzz');
}
async function database() {
  const u = await kit.newUser(); const pages = ['/', '/login', '/games', '/profile', '/notifications'];
  for (const [mode, name] of [['shut', 'ডাটাবেস বন্ধ'], ['silent', 'ডাটাবেস চুপ (সংযোগ আছে, উত্তর নেই)']]) {
    setGate(mode, mode === 'shut'); await sleep(500); const t = Date.now();
    const all = await Promise.all(pages.map((p) => Promise.race([kit.send('GET', p, { cookie: u.cookie }).catch(() => ({ status: 0, body: '' })), sleep(60000).then(() => ({ status: -1, body: '' }))]))); const ms = Date.now() - t;
    ok(`${name}: প্রতিটা পাতা "একটু পরে" বলে, ঝুলে থাকে না`, all.every((r) => r.status === 503 && r.headers['retry-after']) && ms < 40000, `${all.map((r) => r.status).join(', ')} (${ms} ms)`); ok(`${name}: ভেতরের খবর ফাঁস হয় না`, all.every((r) => !LEAK.test(r.body)));
    const [h, r] = [await status('/health'), await status('/ready', 30000)]; ok(`${name}: /health 200, /ready 503`, h === 200 && r === 503, `${h}, ${r}`);
    setGate('open'); let back = 0; const from = Date.now(); while (Date.now() - from < 40000 && !back) { if (await status('/ready') === 200 && (await kit.send('GET', '/profile', { cookie: u.cookie })).status === 200) back = Date.now() - from; else await sleep(500); }
    ok(`${name}, তারপর ফিরলে সাইট নিজে ঠিক হয়`, back > 0 && !server.over, `${back} ms`);
  }
}
async function hashes() {
  await kit.unlimited(); const plain = 'Purono#Pass_81'; const u = await kit.insert('users', { username: `old${kit.id()}`, password: bcrypt.hashSync(plain, 12), role: 'user', coins: '0' }); const kind = async () => (await kit.one('SELECT password FROM users WHERE id = $1', [u.id])).password.slice(0, 40);
  const login = async (password) => { const g = await kit.session({}); return kit.send('POST', '/login', { cookie: g.cookie, body: { _csrf: kit.CSRF, username: u.username, email: u.username, identifier: u.username, password } }); }; const inside = (r) => r.status === 302 && !/login/.test(r.headers.location || '');
  ok('ভুল পাসওয়ার্ডে ঢোকা যায় না, hash-ও বদলায় না', !inside(await login('Bhul#Pass_81')) && (await kind()).startsWith('$2'));
  ok('পুরনো bcrypt পাসওয়ার্ডে আগের মতোই ঢোকা যায়', inside(await login(plain))); ok('ঢোকার পরে hash Argon2id হয়ে যায়', (await kind()).startsWith('$argon2id$v=19$m=19456,t=2,p=1$'), (await kind()).slice(0, 30));
  ok('Argon2id দিয়েও একই পাসওয়ার্ডে ঢোকা যায়', inside(await login(plain))); ok('Argon2id-তে ভুল পাসওয়ার্ড চলে না', !inside(await login(`${plain}x`)));
  const fresh = await kit.newUser({ withdraw_pin_hash: null }); const r = await kit.act(fresh, '/profile/change-password', { current_password: kit.PASSWORD, currentPassword: kit.PASSWORD, new_password: 'Notun#Pass_82', newPassword: 'Notun#Pass_82', confirm_password: 'Notun#Pass_82', confirmPassword: 'Notun#Pass_82' }); const now = (await kit.one('SELECT password FROM users WHERE id = $1', [fresh.id])).password; ok('নতুন পাসওয়ার্ড Argon2id-তে জমা হয়', now.startsWith('$argon2id$'), `${r.status}, ${now.slice(0, 12)}`);
  await kit.unlimited(); const before = rss(); let top = before; const watch = setInterval(() => { top = Math.max(top, rss()); }, 20); const t = Date.now(); const all = await Promise.all(Array.from({ length: 40 }, () => login(plain))); clearInterval(watch);
  ok('একসাথে ৪০টা লগইনে মেমোরি সীমায় থাকে', top < 250 && all.every((x) => x.status < 500), `সর্বোচ্চ ${top} MB, ${Date.now() - t} ms, উত্তর ${[...new Set(all.map((x) => x.status))].join('/')}`);
}
async function restart() {
  await kit.q("UPDATE cron_jobs SET last_run_at = NOW() - INTERVAL '2 days', enabled = true WHERE key IN ('daily_cleanup', 'old_log_cleanup')"); await kit.q("UPDATE cron_jobs SET last_run_at = NOW() - INTERVAL '20 minutes' WHERE key = 'session_cleanup'"); await kit.q("DELETE FROM cron_job_logs WHERE job_key IN ('daily_cleanup', 'old_log_cleanup', 'session_cleanup', 'sms_deposit')");
  for (const [d, s] of [[15, 'success'], [13, 'success'], [15, 'error']]) await kit.q("INSERT INTO cron_job_logs (job_key, started_at, status) VALUES ('sms_deposit', NOW() - make_interval(days => $1::int), $2)", [d, s]); await kit.q("INSERT INTO cron_job_logs (job_key, started_at, status, message) VALUES ('daily_cleanup', NOW() - INTERVAL '15 days', 'success', 'hard')");
  await boot({ DISABLE_BACKGROUND_WORKER: 'false' }); const ran = async (key) => (await kit.one("SELECT COUNT(*)::int AS n FROM cron_job_logs WHERE job_key = $1 AND status = 'success' AND started_at > NOW() - INTERVAL '5 minutes'", [key])).n; for (let i = 0; i < 160 && !(await ran('daily_cleanup') && await ran('old_log_cleanup')); i++) await sleep(1000);
  ok('বাদ পড়া দৈনিক কাজ সার্ভার চালুর পরে নিজে চলে', await ran('daily_cleanup') === 1 && await ran('old_log_cleanup') === 1); ok('যেটার সময় হয়নি সেটা চলে না', await ran('session_cleanup') === 0);
  const left = (await kit.q("SELECT job_key, status, ROUND(EXTRACT(EPOCH FROM NOW() - started_at) / 86400)::int AS d FROM cron_job_logs WHERE started_at < NOW() - INTERVAL '10 days' AND job_key IN ('sms_deposit', 'daily_cleanup') ORDER BY 1, 2, 3")).map((r) => `${r.job_key} ${r.status} ${r.d}`).join(', '); ok('ঘন কাজের পুরনো সফল সারি মোছে, ভুলের সারি ও দৈনিক কাজের সারি থাকে', left === 'daily_cleanup success 15, sms_deposit error 15, sms_deposit success 13', left);
}
async function rights() {
  // Cloudflare Access চালু করলে প্রতি অনুরোধে বাড়তি হেডার ও বড় কুকি আসে
  const jwt = `eyJhbGciOiJSUzI1NiJ9.${'a'.repeat(900)}.${'b'.repeat(342)}`; const access = { 'cf-access-jwt-assertion': jwt, 'cf-access-authenticated-user-email': 'a@example.com', 'cf-ray': 'x-y' }; const gate1 = await kit.session({}); const chief = await kit.newAdmin({ totp_enabled: true, totp_secret: kit.KEY }); const withIt = (c) => `CF_Authorization=${jwt}; CF_AppSession=${'c'.repeat(32)}; ${c}`;
  const seen = [(await kit.send('GET', '/admin/login', { cookie: withIt(gate1.cookie), headers: access })).status, (await kit.send('POST', '/admin/login', { cookie: withIt(gate1.cookie), headers: access, body: { _csrf: kit.CSRF, username: chief.username, password: kit.PASSWORD } })).headers.location, (await kit.send('GET', '/admin', { cookie: withIt(chief.cookie), headers: access })).status, (await kit.send('GET', '/admin/api/notification-counts', { cookie: withIt(chief.cookie), headers: { ...access, accept: 'application/json' } })).status, Number((await raw(`GET /socket.io/?EIO=4&transport=websocket HTTP/1.1\r\nHost: ${kit.BASE.host}\r\nOrigin: ${kit.BASE.origin}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nCf-Access-Jwt-Assertion: ${jwt}\r\nCookie: ${withIt(chief.cookie)}\r\n\r\n`, 1500)).split(' ')[1])];
  ok('Cloudflare Access-এর হেডার ও কুকি থাকলেও অ্যাডমিন লগইন, পাতা, API ও লাইভ খবর চলে', seen[0] === 200 && seen[1] === '/admin/login/2fa' && seen[2] === 200 && seen[3] === 200 && seen[4] === 101, seen.join(', '));
  // ব্যাকআপ নেওয়ার ক্ষমতা থাকলেও ফেরানো শুধু সুপার অ্যাডমিনের; নইলে সাজানো ব্যাকআপ ফিরিয়ে নিজের ক্ষমতা বাড়ানো যেত
  const key = `hard${kit.id()}`; await kit.q('INSERT INTO roles (key, name, permissions) VALUES ($1, $1, $2)', [key, JSON.stringify({ backups_manage: true })]);
  const clerk = await kit.newAdmin({ role_key: key, totp_enabled: true, totp_secret: kit.KEY }); const boss = await kit.newAdmin({ totp_enabled: true, totp_secret: kit.KEY });
  fs.writeFileSync(path.join(BACKUPS, 'hard-db.gz.enc'), 'x'); const b = await kit.insert('backup_history', { type: 'database', filename: 'hard-db.gz.enc', status: 'completed', source: 'manual' }); const errors = async () => (await kit.one("SELECT COUNT(*)::int AS n FROM audit_logs WHERE action LIKE 'BACKUP_RESTORE%' AND details->>'backupId' = $1", [String(b.id)])).n;
  const page = async (w) => (await kit.send('GET', '/admin/backups', { cookie: w.cookie })); const [cp, bp] = [await page(clerk), await page(boss)]; const has = (r) => r.body.includes(`/admin/backups/${b.id}/restore`);
  ok('রিস্টোরের বোতাম শুধু সুপার অ্যাডমিন দেখে', cp.status === 200 && bp.status === 200 && !has(cp) && has(bp), `${cp.status}/${has(cp)}, ${bp.status}/${has(bp)}`);
  const no = await kit.act(clerk, `/admin/backups/${b.id}/restore`, { twofa_code: kit.otp(), code: kit.otp(), token: kit.otp() }); await sleep(800); ok('অন্য অ্যাডমিন সঠিক 2FA দিয়েও ফেরাতে পারে না', no.status === 403 || no.status === 302 && !/restored=/.test(no.headers.location || '') && await errors() === 0, `${no.status} ${no.headers.location || ''}`);
}
async function reset() {
  // মালিকের সিদ্ধান্ত: পাতা দেখা যায়, রিসেট কাজ করে না
  await kit.unlimited(); const u = await kit.newUser({ email: `r${kit.id()}@example.com`, phone: `017${String(Date.now()).slice(-8)}` }); const row = async () => (await kit.one('SELECT password, must_reset_password FROM users WHERE id = $1', [u.id])).password; const was = await row(); const g = await kit.session({});
  const page = await kit.send('GET', '/forgot-password', { cookie: g.cookie }); ok('ভুলে-যাওয়া-পাসওয়ার্ড পাতা খোলে, ফর্ম নেই', page.status === 200 && page.body.includes('data-reset-closed') && !/name="confirmPassword"/.test(page.body), page.status);
  ok('লগইন পাতায় লিংক আগের মতো আছে', (await kit.send('GET', '/login', { cookie: g.cookie })).body.includes('/forgot-password'));
  const token = crypto.randomBytes(32).toString('hex'); await kit.q("UPDATE users SET reset_token = $2, reset_token_expiry = NOW() + INTERVAL '1 hour' WHERE id = $1", [u.id, crypto.createHash('sha256').update(token).digest('hex')]);
  const body = { _csrf: kit.CSRF, username: u.username, identifier: u.username, email: u.username, message: 'help me please', code: 'ABCDEFGH', password: 'Churi#Pass_99', confirmPassword: 'Churi#Pass_99' }; const got = [];
  for (const p of ['/forgot-password', '/forgot-password/', '/Forgot-Password', '/forgot-password?x=1', '//forgot-password', '/forgot%2dpassword', '/forgot-password/message', '/reset-password/code', `/reset-password/${token}`, `/reset-password/${token}/`, `/Reset-Password/${token}`]) for (const cookie of [g.cookie, u.cookie]) got.push((await kit.send('POST', p, { cookie, body })).status);
  ok('রিসেটের ১১ রকম ঠিকানার কোনোটাতেই পাসওয়ার্ড বদলায় না', (await row()) === was && got.every((s) => s < 500 && s !== 200), got.join(',')); const read = await kit.send('GET', `/reset-password/${token}`, { cookie: g.cookie }); ok('পুরনো রিসেট লিংক রিসেট-পাতায় ফেরায়', read.status === 302 && read.headers.location === '/forgot-password', `${read.status} ${read.headers.location}`);
  ok('রিসেটের অনুরোধও জমা হয় না', (await kit.one('SELECT COUNT(*)::int AS n FROM password_reset_requests WHERE user_id = $1', [u.id])).n === 0);
  const own = await kit.act(u, '/profile/change-password', { current_password: kit.PASSWORD, currentPassword: kit.PASSWORD, new_password: 'Nijer#Pass_83', newPassword: 'Nijer#Pass_83', confirm_password: 'Nijer#Pass_83', confirmPassword: 'Nijer#Pass_83' }); ok('লগইন করা ইউজার নিজের পাসওয়ার্ড আগের মতো বদলাতে পারে', (await row()) !== was, own.status);
}
async function limits() {
  // সাধারণ সীমা: অনেক সার্ভারেও একটাই, আর restart-এও মোছে না
  await kit.unlimited(); const u = await kit.newUser(); const spend = async (n) => { const got = {}; let left = n; await Promise.all(Array.from({ length: 10 }, async () => { while (left-- > 0) { const s = (await kit.send('GET', '/profile', { cookie: u.cookie })).status; got[s] = (got[s] || 0) + 1; } })); return got; };
  const first = await spend(580); ok('সীমার আগে আটকায় না', !first[429], JSON.stringify(first)); server.kill('SIGTERM'); await server.gone; const kept = await kit.one('SELECT hits::int AS n FROM rate_limits WHERE key = $1', [`rl:all:u:${u.id}`]); ok('থামার আগে হিসাব ডাটাবেসে জমা হয়', kept && kept.n >= 570, kept && kept.n);
  await boot(); const second = await spend(60); ok('আবার চালু হলেও হিসাব শূন্য হয় না', second[429] > 0, JSON.stringify(second)); const other = await kit.newUser(); ok('অন্য ইউজার আটকায় না', (await kit.send('GET', '/profile', { cookie: other.cookie })).status < 400);
  // একই ডাটাবেসে দ্বিতীয় সার্ভার: প্রত্যেকে সীমার নিচে, একসাথে ওপরে
  let sent = 0; const both = await kit.newUser(); const P2 = PORT + 1; const twin = spawn(server.spawnfile, [], { cwd: HOME, env: { ...server.env, PORT: String(P2) }, stdio: 'ignore' }); const at = (port) => new Promise((r) => { const q = require('node:http').get({ host: '127.0.0.1', port, path: '/profile', agent: false, headers: { cookie: both.cookie, host: kit.BASE.host, 'x-forwarded-for': '10.3.3.3', 'user-agent': 'Mozilla/5.0 Chrome/140.0' } }, (x) => { x.resume(); x.on('end', () => { sent++; r(x.statusCode); }); }); q.on('error', () => r(0)); });
  for (let i = 0; i < 60 && !(await at(P2)); i++) await sleep(1000); const many = async (port, n) => { const out = []; for (let i = 0; i < n; i += 10) out.push(...await Promise.all(Array.from({ length: 10 }, () => at(port)))); return out; };
  const [x, y] = await Promise.all([many(PORT, 340), many(P2, 340)]); await sleep(21000); await Promise.all([many(PORT, 10), many(P2, 10)]); await sleep(21000); const late = [...await many(PORT, 10), ...await many(P2, 10)]; ok('দুটো সার্ভার চললেও সীমা একটাই (২০ সেকেন্ডে মেলে)', x.every((s) => s === 200) && y.every((s) => s === 200) && late.every((s) => s === 429), `আগে ${[...new Set([...x, ...y])]}, পরে ${[...new Set(late)]}`);
  // দুই সার্ভারের মোট ডাটাবেসে হুবহু মেলে: কোনো গোনা হারায় না, দুবারও হয় না
  const sum = (await kit.one('SELECT hits::int AS n FROM rate_limits WHERE key = $1', [`rl:all:u:${both.id}`])).n; let exact = sum; for (let i = 0; i < 30 && exact !== sent; i++) { await sleep(1000); exact = (await kit.one('SELECT hits::int AS n FROM rate_limits WHERE key = $1', [`rl:all:u:${both.id}`])).n; } ok('দুই সার্ভারের গোনার যোগফল পাঠানো অনুরোধের হুবহু সমান', exact === sent, `${exact} = ${sent}`);
  const spoof = []; for (let i = 0; i < 30; i++) spoof.push((await kit.send('GET', '/profile', { cookie: u.cookie, headers: { 'x-forwarded-for': `8.8.${i}.1, 10.0.0.1`, 'cf-connecting-ip': `9.9.${i}.1`, 'x-real-ip': `9.8.${i}.1`, 'true-client-ip': `9.7.${i}.1` } })).status); ok('নকল ঠিকানার হেডারে সীমা এড়ানো যায় না', spoof.every((s) => s === 429), [...new Set(spoof)].join('/')); twin.kill('SIGTERM'); await kit.unlimited();
}
// ---------- পেমেন্ট কলব্যাক ও এজেন্টের SMS: টাকা হারায় না, দুবারও জমা হয় না ----------
const PAY = { bkash: 'hard_bkash_secret', panda: 'hard_panda_key', merchant: 'hard_merchant', ip: '198.51.100.9' };
const PAY_ENV = { WALLET_CALLBACK_BKASH_SECRET: PAY.bkash, WALLET_CALLBACK_BKASH_DOC_CONFIRMED: 'true', PANDA_SPORTS_API_URL: 'http://127.0.0.1:9', PANDA_SPORTS_MERCHANT_CODE: PAY.merchant, PANDA_SPORTS_MD5_KEY: PAY.panda, WALLET_ALLOWED_IPS_PANDA_SPORTS: PAY.ip };
const md5 = (v) => crypto.createHash('md5').update(v).digest('hex'); const upper = () => crypto.randomBytes(5).toString('hex').toUpperCase();
const coins = async (id) => Number((await kit.one('SELECT coins::text AS c FROM users WHERE id = $1', [id])).c);
async function deposit(amount, from) { const u = await kit.newUser({ coins: '0' }); const trx = `H${upper()}`; await kit.insert('payment_requests', { user_id: u.id, type: 'deposit', method: 'bkash', amount, transaction_id: trx, account_number: from, status: 'pending' }); return { u, trx, want: amount }; }
const CHANNELS = {
  'bKash কলব্যাক': async () => {
    const d = await deposit(500, '01711111111'); const raw = JSON.stringify({ trxID: d.trx, amount: '500.00', currency: 'BDT', customerMsisdn: '8801711111111', paymentID: d.trx, transactionStatus: 'Completed' });
    return { ...d, go: () => kit.send('POST', '/wallet-callback/bkash', { ip: PAY.ip, raw, headers: { 'content-type': 'application/json', 'x-bkash-signature': crypto.createHmac('sha256', PAY.bkash).update(raw).digest('hex') } }), took: (r) => r.status === 200 };
  },
  'এজেন্টের SMS': async () => {
    const from = `0171${String(crypto.randomInt(1e7)).padStart(7, '0')}`; const mine = `0191${String(crypto.randomInt(1e7)).padStart(7, '0')}`; const d = await deposit(500, from); const key = crypto.randomBytes(32).toString('hex'); const uid = crypto.randomUUID();
    const dev = await kit.insert('sms_devices', { device_uid: uid, name: 'hard', key_enc: key }); const pay = await kit.insert('payment_methods', { method: 'bkash', account_number: mine, account_type: 'personal', status: 'active' });
    await kit.q("INSERT INTO sms_accounts (device_id, sim_id, sim_slot, provider, payment_method_id, account_number, account_type, mode, balance, baseline_at) VALUES ($1,'1',0,'bkash',$2,$3,'personal','on',1000,NOW() - INTERVAL '2 hours')", [dev.id, pay.id, mine]);
    const at = new Date(Date.now() + 6 * 3600e3).toISOString(); const body = `You have received Tk 500.00 from ${from}. Fee Tk 0.00. Balance Tk 1500.00. TrxID ${d.trx} at ${at.slice(8, 10)}/${at.slice(5, 7)}/${at.slice(0, 4)} ${at.slice(11, 16)}`;
    const raw = JSON.stringify({ event_id: crypto.randomBytes(16).toString('hex'), sender: 'bKash', body, received_at: Date.now(), source: 'live', sim: { id: '1', slot: 0 } }); const where = '/wallet-callback/sms/event'; // ফোন একই SMS নতুন সময় ও nonce দিয়ে আবার পাঠায় (android-app Uploader.kt)
    return { ...d, go: () => { const ts = String(Date.now()); const nonce = crypto.randomBytes(16).toString('hex'); const sig = crypto.createHmac('sha256', Buffer.from(key, 'hex')).update(['POST', where, ts, nonce, crypto.createHash('sha256').update(raw).digest('hex')].join('\n')).digest('hex'); return kit.send('POST', where, { raw, headers: { 'content-type': 'application/json', 'x-sms-device': uid, 'x-sms-timestamp': ts, 'x-sms-nonce': nonce, 'x-sms-signature': sig } }); }, took: (r) => r.status === 200, later: true };
  },
  'গেমের ওয়ালেট': async () => {
    const u = await kit.newUser({ coins: '100' }); const name = `hard${u.id}`; await kit.insert('dbg_accounts', { provider: 'panda-sports', user_id: u.id, login_name: name, provider_created: true, status: 'active' }); const p = { userName: name, bizType: '1', merchantCode: PAY.merchant, transferId: String(Date.now()) + crypto.randomInt(1e5), amount: '10', transferType: '2', timestamp: String(Date.now()) };
    const body = { ...p, signature: md5(`${md5([p.userName, p.bizType, p.merchantCode, p.transferId, p.amount, p.transferType, p.timestamp].join('&'))}&${PAY.panda}`) }; return { u, want: 90, go: () => kit.send('POST', '/wallet-callback/panda-sports/transfer', { ip: PAY.ip, body }), took: (r) => { try { return r.status === 200 && JSON.parse(r.body).code === '0000'; } catch { return false; } } };
  }
};
async function exact() {
  // দুই সার্ভারে একসাথে চাপ: টাকা ও লগইনের সীমায় একটাও বেশি যায় না
  await kit.unlimited(); const P2 = PORT + 1; const twin = spawn(server.spawnfile, [], { cwd: HOME, env: { ...server.env, PORT: String(P2) }, stdio: 'ignore' }); twin.gone = new Promise((r) => twin.on('exit', r));
  const at = (port, method, p, { cookie, body, ip } = {}) => new Promise((r) => { const data = body ? new URLSearchParams(body).toString() : ''; const q = require('node:http').request({ host: '127.0.0.1', port, method, path: p, agent: false, headers: { host: kit.BASE.host, origin: kit.BASE.origin, accept: 'application/json', 'x-forwarded-for': ip || '10.4.4.4', 'user-agent': 'Mozilla/5.0 (Windows NT 10.0) Chrome/140.0', 'x-csrf-token': kit.CSRF, ...(cookie ? { cookie } : {}), ...(data ? { 'content-type': 'application/x-www-form-urlencoded', 'content-length': Buffer.byteLength(data) } : {}) } }, (x) => { x.resume(); x.on('end', () => r(x.statusCode)); }); q.on('error', () => r(0)); q.end(data); });
  for (let i = 0; i < 60 && await at(P2, 'GET', '/health') !== 200; i++) await sleep(1000);
  const u = await kit.newUser(); const g = await kit.session({}); const c = { _csrf: kit.CSRF }; const JOBS = [
    ['ম্যাচে বাজি', 60, 'rl:match-bet:', '/matches/1/bet', { cookie: u.cookie, body: { ...c, market_id: '1', stake: '10' } }], ['একসাথে কয়েক বাজি', 60, 'rl:acca-bet:', '/accumulator/place', { cookie: u.cookie, body: { ...c, stake: '10' } }], ['বোনাস দাবি', 10, 'rl:claim:', '/profile/rewards/claim', { cookie: u.cookie, body: c }],
    ['ডিপোজিট ও উইথড্র', 15, 'rl:payment:', '/payment/withdraw', { cookie: u.cookie, body: { ...c, amount: '100', method: 'bkash' } }], ['উইথড্র PIN', 6, 'rl:account_security:', '/profile/withdraw-pin/change', { cookie: u.cookie, body: { ...c, oldPin: '1', newPin: '2' } }], ['লগইন', 10, 'login', '/login', { cookie: g.cookie, body: { ...c, username: u.username, identifier: u.username, password: 'Bhul#Pass_1' } }], ['অ্যাডমিন লগইন', 8, 'adminlogin', '/admin/login', { cookie: g.cookie, body: { ...c, username: 'nei_admin', password: 'Bhul#Pass_1' } }]
  ];
  for (const [name, max, key, p, o] of JOBS) {
    await kit.unlimited(); const from = Date.now(); const n = max * 2 + 10; const all = await Promise.all(Array.from({ length: n }, (_, i) => at(i % 2 ? P2 : PORT, 'POST', p, o))); const rows = (await kit.q('SELECT key, hits::int AS n FROM rate_limits WHERE key LIKE $1 ORDER BY hits DESC', [`%${key}%`])); const passed = all.filter((s) => s !== 429).length; const top = rows[0] && rows[0].n;
    ok(`দুই সার্ভারে একসাথে ${n}টা ${name}: সর্বোচ্চ ${max}টাই ঢোকে`, all.every((s) => s > 0 && s < 500) && passed === max, `ঢুকেছে ${passed}, গোনা ${top}, ${Date.now() - from} ms, উত্তর ${[...new Set(all)].join('/')}`);
  }
  twin.kill('SIGTERM'); await twin.gone; await kit.unlimited();
}
// ---------- আক্রমণ চেনা, সাড়া ও সতর্কবার্তা; সব নকল Telegram-এ ----------
async function watch() {
  const box = []; let broken = false; const post = require('node:http').createServer((r, a) => { const c = []; r.on('data', (d) => c.push(d)); r.on('end', () => { const b = Buffer.concat(c); const doc = r.url.endsWith('/sendDocument'); if (!broken && (doc || r.url.endsWith('/sendMessage'))) box.push({ at: Date.now(), doc, raw: b, text: doc ? '' : JSON.parse(b).text }); a.writeHead(broken ? 500 : 200, { 'content-type': 'application/json' }); a.end(JSON.stringify({ ok: !broken, result: { message_id: box.length } })); }); });
  await new Promise((r) => post.listen(0, '127.0.0.1', r)); setGate('open', false); server.kill('SIGTERM'); await server.gone; for (const t of ['rate_limits', 'firewall_bans', 'failed_login_attempts', 'job_queue', 'dead_letter_jobs', 'backup_history']) await kit.q(`DELETE FROM ${t}`); await kit.q("DELETE FROM audit_logs WHERE action LIKE 'ADMIN%FAILED'");
  const more = { NODE_ENV: 'development', TELEGRAM_FAKE_PORT: String(post.address().port), TELEGRAM_BOT_TOKEN: '1:hard', TELEGRAM_ADMIN_CHAT_ID: '5', TELEGRAM_WEBHOOK_SECRET: 'hard_hook', DISABLE_BACKGROUND_WORKER: 'false', FIREWALL_BAN_ENABLED: 'true', BACKUP_ENCRYPTION_KEY: 'hard-backup-key-hard-backup-key-0001', SETTINGS_ENCRYPTION_KEY: 'hard-settings-key-hard-settings-01', BACKUP_SCHEDULE_HOURS: '24', BACKUP_FIRST_AFTER_SECONDS: '5', BACKUP_TO_TELEGRAM: 'true' };
  await boot(more); const begun = Date.now();
  /** ms: শেষ অনুরোধ থেকে বার্তা পৌঁছাতে কতক্ষণ */
  const wait = async (re, from, most = 25000) => { for (const end = Date.now() + most; Date.now() < end; await sleep(50)) { const m = box.find((b) => b.at >= from - 50 && re.test(b.text)); if (m) return { ms: Math.max(0, m.at - from), at: m.at, text: m.text }; } return { ms: -1, text: '' }; };
  const PC = 'Mozilla/5.0 (Windows NT 10.0) Chrome/140.0'; const PHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) Version/18.0 Mobile Safari/604.1';
  const login = async (name, password, ip, ua = PC) => { const g = await kit.session({}); return kit.send('POST', '/login', { ip, cookie: g.cookie, headers: { 'user-agent': ua }, body: { _csrf: kit.CSRF, identifier: name, username: name, password } }); };
  const open = async (cookie, p, ip = '203.0.113.200', ua = PC) => (await kit.send('GET', p, { cookie, ip, headers: { 'user-agent': ua } })).status;

  // ১. স্বাভাবিক ব্যবহার আগে: এতে একটাও নিরাপত্তার বার্তা আসা চলবে না
  const people = await Promise.all(Array.from({ length: 25 }, () => kit.newUser())); const from0 = Date.now(); const said = {};
  await Promise.all(people.map(async (u, i) => { const ip = '203.0.113.77'; /* সবাই এক মোবাইল নেটের ঠিকানায় */ if (i % 3 === 0) await login(u.username, 'Bhul#Pass_1', ip); const r = await login(u.username, kit.PASSWORD, ip); said[`login ${r.status}`] = (said[`login ${r.status}`] || 0) + 1; for (const p of ['/', '/games', '/profile', '/matches/999999', '/news/1', '/payment/deposit', '/notifications', '/profile/api/balance']) { const s = await open(u.cookie, p, ip); said[s] = (said[s] || 0) + 1; } }));
  await sleep(7000); const noise = box.filter((b) => b.at > from0 && /🚨/.test(b.text)); const bans = await kit.q('SELECT ip FROM firewall_bans');
  ok('২৫ জন এক ঠিকানা থেকে স্বাভাবিক ব্যবহার করলে কেউ আটকায় না, সতর্কও নয়', !bans.length && !noise.length && !said[403], `${JSON.stringify(said)}${noise.map((n) => n.text).join('|')}`);

  // ২. এক ঠিকানা থেকে অনেক অ্যাকাউন্টে আন্দাজ
  const bad1 = '198.51.100.66'; let turned = 0; for (let i = 0; i < 60; i++) { const r = await login(`nei_${i}_${kit.id()}`, 'Bhul#Pass_1', bad1); if (r.status === 429) { turned++; if (turned > 5) break; } if (r.status === 403) break; } const t2 = Date.now(); const a2 = await wait(/আন্দাজে লগইন|বারবার ভুল লগইন/, t2 - 60000); await sleep(3000);
  const tried = (await kit.q('SELECT COUNT(*)::int AS n FROM failed_login_attempts WHERE ip = $1', [bad1]))[0].n;
  ok('এক ঠিকানা থেকে ৬০টা অ্যাকাউন্টে আন্দাজ: পাসওয়ার্ড দেখাই থামে, আর খবর আসে', a2.ms >= 0 && tried > 0 && tried <= 20, `পাসওয়ার্ড দেখা হয়েছে ${tried}টার, খবর ${a2.at - t2} ms`);
  ok('তখনও অন্য ঠিকানা থেকে ঢোকা যায়', (await login(people[1].username, kit.PASSWORD, '203.0.113.78')).status === 302);
  // ধীরে, সীমার নিচে থেকে বাড়ানো: নিশ্চিত আক্রমণ হলে ব্লক; একই ঠিকানায় আসল ইউজার থাকলে নয়
  for (const [ip, real] of [['198.51.100.67', false], ['203.0.113.77', true]]) { await kit.q("INSERT INTO failed_login_attempts (identifier, ip) SELECT 'x' || i, $1 FROM generate_series(1, 22) i", [ip]); const t = Date.now(); await login(`nei_${kit.id()}`, 'Bhul#Pass_1', ip); await sleep(6000); const b = await kit.q('SELECT EXTRACT(EPOCH FROM until - NOW())::int AS s FROM firewall_bans WHERE ip = $1', [ip]); const s = await open('', '/login', ip); ok(real ? 'একই ঠিকানায় আসল ইউজার থাকলে ২০+ ভুলেও ব্লক নয়' : '২০+ আলাদা অ্যাকাউন্টে ভুল, একটাও সফল নয়: সাময়িক ব্লক', real ? !b.length && s === 200 : b.length === 1 && b[0].s > 1500 && b[0].s <= 1800 && s === 403, `${b.length ? `${b[0].s} সেকেন্ড` : 'ব্লক নেই'}, পাতা ${s}, খবর ${real ? '' : `${(await wait(/আন্দাজে লগইন/, t)).ms} ms`}`); }

  // ৩. অ্যাকাউন্ট দখল
  const v = await kit.newUser(); await kit.q("INSERT INTO failed_login_attempts (identifier, user_id, ip) SELECT $1, $2, '198.51.100.9' FROM generate_series(1, 6)", [v.username, v.id]); await kit.q("INSERT INTO login_logs (user_id, ip, device_signature) VALUES ($1, '203.0.113.5', 'onno')", [v.id]).catch(() => {});
  let t = Date.now(); const r3 = await login(v.username, kit.PASSWORD, '198.51.100.9', PHONE); let m = await wait(/দখল হয়ে/, t); ok('অনেক ভুলের পরে নতুন যন্ত্রে সফল লগইন: খবর আসে, ইউজার আটকায় না', r3.status === 302 && m.ms >= 0 && m.text.includes(`#${v.id}`), `${m.ms} ms`);

  // ৪. অন্যের তথ্য খোঁজা
  const thief = await kit.newUser(); const calm = await kit.newUser(); let last = 0; t = Date.now(); let n = 0; for (; n < 60 && last !== 429; n++) last = await open(thief.cookie, `/tickets/checkout/T${1000 + n}`); m = await wait(/তথ্য খোঁজার/, t);
  ok('নম্বর বদলে অন্যের তথ্য খোঁজা: খবর আসে ও নম্বরের পাতা থামে', last === 429 && n <= 41 && m.ms >= 0, `${n}টার পরে থেমেছে, প্রথম অনুরোধ থেকে খবর ${m.ms} ms`);
  ok('তার বাকি সাইট চলে, অন্যরা কিছুই টের পায় না', await open(thief.cookie, '/profile') === 200 && await open(thief.cookie, '/payment/deposit') === 200 && await open(calm.cookie, '/tickets/checkout/T1') !== 429);

  // ৫. অনুমতির বাইরের অ্যাডমিন
  const key = `hr_${kit.id()}`; await kit.q("INSERT INTO roles (key, name, permissions) VALUES ($1, $1, '{\"users_view\":true}')", [key]); const clerk = await kit.newAdmin({ role_key: key, totp_enabled: true, totp_secret: kit.KEY }); const boss = await kit.newAdmin({ totp_enabled: true, totp_secret: kit.KEY }); t = Date.now(); for (let i = 0; i < 12; i++) { await open(clerk.cookie, '/admin/roles'); await sleep(60); } m = await wait(/সেশন বাতিল/, t);
  ok('বারবার অনুমতির বাইরে গেলে সেই অ্যাডমিনের সেশন বাতিল', m.ms >= 0 && !(await kit.q('SELECT 1 FROM user_sessions WHERE sid = $1', [clerk.sid])).length && await open(boss.cookie, '/admin') === 200, `${m.ms} ms, সুপার অ্যাডমিন আগের মতো`);

  // ৬. চুরি হওয়া অ্যাডমিন কুকি
  ok('একই যন্ত্রে অ্যাডমিন বারবার ঢুকতে পারে, IP বদলালেও', await open(boss.cookie, '/admin', '203.0.113.9') === 200 && await open(boss.cookie, '/admin', '198.18.4.4') === 200); t = Date.now(); const stolen = await open(boss.cookie, '/admin', '198.51.100.80', PHONE); m = await wait(/অন্য যন্ত্র থেকে/, t);
  ok('অন্য যন্ত্রে সেই কুকি চলে না, সেশন শেষ, খবর আসে', stolen === 302 && m.ms >= 0 && await open(boss.cookie, '/admin') === 302, `${m.ms} ms`);
  const mine = await kit.newAdmin({ totp_enabled: true, totp_secret: kit.KEY }); const desktop = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) Version/18.0 Safari/605.1.15'; ok('iPhone-এ "Request Desktop Site" দিলে বাদ পড়ে না', await open(mine.cookie, '/admin', undefined, PHONE) === 200 && await open(mine.cookie, '/admin', undefined, desktop) === 200);

  t = Date.now(); for (let i = 0; i < 6; i++) { const g = await kit.session({}); await kit.send('POST', '/admin/login', { ip: `198.51.100.${100 + i}`, cookie: g.cookie, body: { _csrf: kit.CSRF, username: boss.username, password: 'Bhul#Pass_1' } }); } await kit.q("DELETE FROM rate_limits WHERE key = 'alert:admin'"); m = await wait(/অ্যাডমিন লগইন\/2FA ভুল: [5-9]/, t); ok('অ্যাডমিনের পাসওয়ার্ড আন্দাজ করলে খবর আসে', m.ms >= 0, `৬টা চেষ্টা, প্রথমটা থেকে ${m.ms} ms`);

  // ৬খ. এক ইউজার ২০০ বার সীমায়; ডাটাবেসের চাপ; অ্যাডমিনের অস্বাভাবিক কাজ
  const greedy = await kit.newUser(); t = Date.now(); let hit = 0; const calmly = await kit.newUser(); for (let k = 0; k < 40 && hit < 200; k++) hit += (await Promise.all(Array.from({ length: 15 }, () => kit.send('POST', '/profile/rewards/claim', { cookie: greedy.cookie, ip: '203.0.113.150', body: { _csrf: kit.CSRF } })))).filter((r) => r.status === 429).length; m = await wait(/বারবার সীমায়/, t);
  ok('এক ইউজার ২০০ বার সীমা পেরোলে খবর আসে, অন্যরা চলে', hit >= 200 && m.ms >= 0 && m.text.includes(`#${greedy.id}`) && await open(calmly.cookie, '/profile') === 200, `${hit}টা 429, ${m.ms} ms`);
  const job = async () => { const a = await kit.newAdmin({ totp_enabled: true, totp_secret: kit.KEY }); await kit.q("DELETE FROM rate_limits WHERE key LIKE 'alert:db%' OR key LIKE 'alert:activity%'"); t = Date.now(); const r = await kit.act(a, '/admin/cron-jobs/security_watch/run', { twofa_code: kit.otp() }); return r.status; };
  const { Client } = require('pg'); await job(); await sleep(1500); ok('স্বাভাবিক অবস্থায় ডাটাবেসের খবর আসে না', !box.some((b) => /অস্বাভাবিক চাপ/.test(b.text)));
  const slow = new Client({ connectionString: process.env.DATABASE_URL }); await slow.connect(); const long = slow.query('SELECT pg_sleep(75)').catch(() => {}); await sleep(62000); await job(); m = await wait(/অস্বাভাবিক চাপ/, t); ok('১ মিনিটের বেশি চলা ক্যোয়ারির খবর আসে', m.ms >= 0 && Number(/ক্যোয়ারি: (\d+) সেকেন্ড/.exec(m.text)[1]) >= 60, `${(/ক্যোয়ারি: .*/.exec(m.text) || [''])[0]}, দেখার ${m.ms} ms পরে`); await kit.q("SELECT pg_cancel_backend(pid) FROM pg_stat_activity WHERE query LIKE 'SELECT pg_sleep(75)%'"); await long; await slow.end();
  const most = Number((await kit.q('SHOW max_connections'))[0].max_connections); const used = async () => (await kit.q('SELECT COUNT(*)::int AS n FROM pg_stat_activity'))[0].n; const held = []; while (await used() < most * 0.82) { const c = new Client({ connectionString: process.env.DATABASE_URL }); await c.connect(); held.push(c); } await job(); m = await wait(/অস্বাভাবিক চাপ/, t); await Promise.all(held.map((c) => c.end())); ok('ডাটাবেসের সংযোগ ৮০% পেরোলে খবর আসে', m.ms >= 0 && /সংযোগ: \d+-এর মধ্যে/.test(m.text), `${(/সংযোগ: .*/.exec(m.text) || [''])[0]}, দেখার ${m.ms} ms পরে`);
  await kit.q("INSERT INTO audit_logs (actor_type, actor_id, actor_username, action, category, status, risk_level, details) SELECT 'admin', $1, 'x', 'COIN_ADD', 'financial', 'success', 'high', '{}' FROM generate_series(1, 35)", [boss.id]); await job(); m = await wait(/অ্যাডমিনের ঝুঁকির কাজ/, t); ok('অ্যাডমিনের ঝুঁকির কাজ হঠাৎ বেড়ে গেলে খবর আসে', m.ms >= 0, `৩৫টা কাজ, দেখার ${m.ms} ms পরে`);

  // ৭. বার্তার ধরন, একই খবর বারবার নয়
  const alarms = box.filter((b) => /🚨/.test(b.text)); const codes = new Set(alarms.map((b) => (/SEC-[0-9A-F]{8}/.exec(b.text) || [])[0])); ok('প্রতিটা সতর্কবার্তায় গুরুত্ব, সময় ও আলাদা ঘটনা-নম্বর', alarms.length > 4 && codes.size === alarms.length && !codes.has(undefined) && alarms.every((b) => /সময়: \d{4}-/.test(b.text) && /গুরুত্ব: (🔴|🟠|🟡)/.test(b.text)), `${alarms.length}টা`);
  const one = [...codes][0]; ok('ঘটনা-নম্বর দিয়ে খাতায় পাওয়া যায়', (await kit.q("SELECT 1 FROM audit_logs WHERE action = 'SECURITY_ALERT' AND details::text LIKE $1", [`%${one}%`])).length === 1);
  const twice = box.filter((b) => /তথ্য খোঁজার/.test(b.text)).length; ok('একই আক্রমণে বার্তার বন্যা হয় না', twice <= 2, `${n}টা অনুরোধে ${twice}টা বার্তা`);
  const hidden = (await kit.q("SELECT string_agg(details::text, ' ') AS t FROM audit_logs")).map((r) => r.t || '').join(' '); ok('খাতায় পাসওয়ার্ড বা সেশনের মান নেই', ![kit.PASSWORD, 'Bhul#Pass_1', clerk.sid, boss.sid, '1:hard'].some((x) => hidden.includes(x)));

  // ৮. Telegram না নিলে
  broken = true; const clerk2 = await kit.newAdmin({ role_key: key, totp_enabled: true, totp_secret: kit.KEY }); for (let i = 0; i < 12; i++) { await open(clerk2.cookie, '/admin/roles'); await sleep(60); } await sleep(1500); const stuck = await kit.q("SELECT id FROM job_queue WHERE type = 'alert' AND status = 'pending'"); broken = false; await kit.q("UPDATE job_queue SET available_at = NOW() WHERE type = 'alert'"); t = Date.now(); m = await wait(new RegExp(`user_id: ${clerk2.id}\\b`), t, 90000);
  ok('Telegram বন্ধ থাকলে বার্তা কিউতে থাকে, ফিরলে পৌঁছায়', stuck.length > 0 && m.ms >= 0, `জমা ${stuck.length}, ফেরার ${m.ms} ms পরে`);

  // ৯. নিয়মিত ব্যাকআপ ও বাইরের কপি
  for (const end = begun + 90000; Date.now() < end && !box.some((b) => b.doc); await sleep(500)); const doc = box.find((b) => b.doc); const rows = await kit.q("SELECT status, encrypted, size_bytes::int AS n, checksum FROM backup_history WHERE type = 'database' AND source = 'scheduled'");
  const at = doc ? doc.raw.indexOf('application/octet-stream\r\n\r\n') + 28 : 0; const file = doc ? doc.raw.subarray(at, at + (rows[0] ? rows[0].n : 0)) : Buffer.alloc(0);
  ok('নিয়মিত ব্যাকআপ হয়, যাচাই হয়, আর হুবহু এনক্রিপ্ট করা কপি বাইরে যায়', rows.length === 1 && rows[0].status === 'completed' && rows[0].encrypted && crypto.createHash('sha256').update(file).digest('hex') === rows[0].checksum && !file.includes('coin_transactions'), rows[0] ? `${rows[0].n} বাইট` : log.slice(-300));
  // ডিপ্লয়ে ডিস্ক মোছে: সারি থাকলেও ফাইল না থাকলে আবার নেয়; ফাইল থাকলে নয়
  const made = async () => (await kit.q("SELECT COUNT(*)::int AS n FROM backup_history WHERE type = 'database' AND source = 'scheduled' AND status = 'completed'"))[0].n; const turn = async (want) => { server.kill('SIGTERM'); await server.gone; await boot({ ...more, BACKUP_FIRST_AFTER_SECONDS: '2', BACKUP_TO_TELEGRAM: '' }); for (let i = 0; i < 40 && !(want > 1 && await made() >= want && /নিয়মিত ব্যাকআপ শেষ/.test(log)) && !(want === 1 && i >= 20); i++) await sleep(1000); return made(); }; const kept = await turn(1); for (const f of fs.readdirSync(BACKUPS)) fs.rmSync(path.join(BACKUPS, f)); const fresh = await turn(2);
  ok('ফাইল থাকলে আবার চালু হলেও নতুন ব্যাকআপ নয়; ডিস্ক মুছে গেলে সাথে সাথে নতুন', kept === 1 && fresh === 2 && fs.readdirSync(BACKUPS).some((f) => f.startsWith('db-')), `${kept}, ${fresh}`);
  post.close(); server.kill('SIGTERM'); await server.gone; for (const x of ['rate_limits', 'firewall_bans', 'failed_login_attempts']) await kit.q(`DELETE FROM ${x}`); await boot();
}
// ---------- বাইরে যাওয়া অনুরোধ: ভেতরের কোথাও নয়; আর ইমেইলের পথ ----------
async function outside() {
  const http = require('node:http'); const hits = []; const trap = http.createServer((r, a) => { hits.push(r.url); a.end('{}'); }); await new Promise((r) => trap.listen(0, '127.0.0.1', r)); const P = trap.address().port;
  // ৪৪৩-এ শোনা গেলে https-এর চেষ্টাও ধরা পড়ে
  const knock = []; const tls = net.createServer((c) => { knock.push(1); c.destroy(); }); const on443 = await new Promise((r) => { tls.once('error', () => r(false)); tls.listen(443, '127.0.0.1', () => r(true)); });
  const again = async (more) => { server.kill('SIGTERM'); await server.gone; hits.length = 0; await boot(more); };
  const scorpio = { SCORPIO_API_URL: `http://127.0.0.1:${P}/latest/meta-data`, SCORPIO_API_TOKEN: 'x', DISABLE_BACKGROUND_WORKER: 'false', FEED_API_KEY: 'hard_feed_key_hard_feed_key_0001' };
  await again({ ...scorpio, NODE_ENV: 'development' }); for (let i = 0; i < 40 && !hits.length; i++) await sleep(500); ok('ফাঁদ কাজ করে: পরীক্ষার মোডে প্রোভাইডারের অনুরোধ এই মেশিনে আসে', hits.length > 0, `${hits.length}টা`);
  for (const host of [`127.0.0.1:${P}`, `localhost:${P}`, `2130706433:${P}`, `127.1:${P}`]) { await again({ ...scorpio, NODE_ENV: 'production', SETTINGS_ENCRYPTION_KEY: 'hard-settings-key-hard-settings-01', BACKUP_ENCRYPTION_KEY: 'hard-backup-key-hard-backup-key-0001', DATABASE_SSL: 'false', PUBLIC_APP_URL: kit.BASE.origin, SCORPIO_API_URL: `http://${host}` }); await sleep(8000); ok(`প্রোভাইডারের ঠিকানা ভেতরের হলে (${host.split(':')[0]}) একটাও অনুরোধ যায় না`, hits.length === 0 && /blocked address/.test(log), `${hits.length}টা, লগে blocked address ${/blocked address/.test(log)}`); }
  const urls = ['https://localhost/a.png', 'https://127.0.0.1/a.png', 'https://2130706433/a.png', 'https://0x7f000001/a.png', 'https://127.1/a.png', 'https://169.254.169.254/latest/meta-data/', 'https://metadata.google.internal/computeMetadata/v1/', 'https://10.0.0.1/a.png', 'https://[::1]/a.png', `http://127.0.0.1:${P}/a.png`, `https://127.0.0.1:${P}/a.png`, 'https://user:pass@127.0.0.1/a.png', 'file:///etc/passwd'];
  const r = await kit.send('POST', '/api/admin/feed-update', { json: true, headers: { 'x-feed-key': scorpio.FEED_API_KEY }, body: { provider: 'hard', matches: urls.map((u, i) => ({ external_id: `ssrf${kit.id()}${i}`, sport: 'Cricket', team_a: 'A', team_b: 'B', logo_a: u, logo_b: u })) } }); await sleep(6000); const kept = await kit.q("SELECT COUNT(*)::int AS n FROM matches WHERE external_id LIKE 'ssrf%' AND (logo_a LIKE '/images/teams/%' OR logo_b LIKE '/images/teams/%')");
  ok('ফিডের ছবির ঠিকানা দিয়ে ভেতরে ঢোকা যায় না', r.status === 200 && hits.length === 0 && knock.length === 0 && kept[0].n === 0, `${urls.length}টা ঠিকানা, সংযোগ ${hits.length + knock.length}${on443 ? '' : ' (৪৪৩ শোনা যায়নি)'}`);
  trap.close(); tls.close();

  // ইমেইল: প্রতিটা সেবার আকারে যায়; Telegram না নিলে সতর্কবার্তা ইমেইলে
  const got = []; let sick = 0; const post = http.createServer((q, a) => { const c = []; q.on('data', (d) => c.push(d)); q.on('end', () => { const b = Buffer.concat(c).toString(); const say = (s, v, h = {}) => { a.writeHead(s, { 'content-type': 'application/json', ...h }); a.end(JSON.stringify(v)); }; if (q.url.includes('/sendMessage')) return say(500, { ok: false }); if (q.url === '/done') return say(200, { ok: true }); if (sick > 0) { sick--; return say(500, { message: 'x' }); } got.push({ url: q.url, h: q.headers, b: b && JSON.parse(b) }); if (q.url.startsWith('/macros/')) return say(302, {}, { location: `http://127.0.0.1:${post.address().port}/done` }); say(200, { id: 1 }); }); });
  await new Promise((r2) => post.listen(0, '127.0.0.1', r2)); const port = String(post.address().port); const owner = await kit.newAdmin({ email: `malik${kit.id()}@example.com` }); await kit.q("UPDATE users SET email = NULL WHERE role = 'admin' AND id <> $1", [owner.id]);
  const mail = { NODE_ENV: 'development', DISABLE_BACKGROUND_WORKER: 'false', TELEGRAM_FAKE_PORT: port, BREVO_FAKE_PORT: port, TELEGRAM_BOT_TOKEN: '1:hard', TELEGRAM_ADMIN_CHAT_ID: '5', MAIL_FROM: 'no-reply@example.com', EMAIL_API_KEY: 'hard_mail_key' };
  const KINDS = { brevo: ['/v3/smtp/email', (x) => x.h['api-key'] === 'hard_mail_key' && x.b.to[0].email === owner.email], resend: ['/emails', (x) => x.h.authorization === 'Bearer hard_mail_key' && x.b.to[0] === owner.email], sendgrid: ['/v3/mail/send', (x) => x.h.authorization === 'Bearer hard_mail_key' && x.b.personalizations[0].to[0].email === owner.email], google: ['/macros/s/x/exec', (x) => x.b.key === 'hard_mail_key' && x.b.to === owner.email] };
  for (const [name, [url, good]] of Object.entries(KINDS)) {
    got.length = 0; await kit.q("DELETE FROM job_queue"); await kit.q("DELETE FROM integration_status WHERE name = 'email'").catch(() => {}); await again({ ...mail, EMAIL_API: name, EMAIL_API_URL: name === 'google' ? 'https://script.google.com/macros/s/x/exec' : '' }); if (name === 'resend') sick = 1;
    await kit.q("INSERT INTO job_queue (type, payload, attempts, max_attempts) VALUES ('alert', $1, 2, 6)", [JSON.stringify({ text: '🚨 <b>পরীক্ষা</b>', kind: 'security', ref: 'SEC-00000001', title: 'পরীক্ষা', level: 'high' })]); let done; for (let i = 0; i < 60 && done !== 'completed'; i++) { await sleep(500); await kit.q("UPDATE job_queue SET available_at = NOW() WHERE status = 'pending'"); done = ((await kit.q("SELECT status FROM job_queue WHERE type = 'alert'"))[0] || {}).status; }
    const x = got.find((g) => g.url === url); ok(`Telegram বন্ধ: সতর্কবার্তা ইমেইলে যায় (${name})${name === 'resend' ? ', প্রথমবার না নিলেও' : ''}`, done === 'completed' && !!x && good(x) && /পরীক্ষা/.test(JSON.stringify(x.b)), x ? x.url : `যায়নি, ${done}`);
  }
  post.close(); await again({});
}
// ---------- পুরো সার্ভার ও ডাটাবেস হারানোর মহড়া: নতুন ডাটাবেস, নতুন সার্ভার, চাবি বদলানো ----------
async function drill() {
  const K1 = 'hard-old-backup-key-hard-old-0001'; const K2 = 'hard-new-backup-key-hard-new-0002'; const again = async (more) => { server.kill('SIGTERM'); await server.gone; await boot(more); };
  await again({ BACKUP_ENCRYPTION_KEY: K1 }); await kit.q('DELETE FROM backup_history'); const plain = 'Mohora#Pass_77'; const rich = await kit.insert('users', { username: `mohora${kit.id()}`, password: bcrypt.hashSync(plain, 10), role: 'user', coins: '4321.50', phone: `018${String(crypto.randomInt(1e8)).padStart(8, '0')}` }); await kit.insert('coin_transactions', { user_id: rich.id, amount: '4321.50', type: 'deposit', description: 'x' });
  const counts = async (q) => (await q("SELECT (SELECT COUNT(*) FROM users)::int AS users, (SELECT COUNT(*) FROM coin_transactions)::int AS ledger, (SELECT COALESCE(SUM(coins), 0) FROM users)::text AS coins"))[0]; const a = await kit.newAdmin({ totp_enabled: true, totp_secret: kit.KEY }); const was = await counts(kit.q);
  await kit.act(a, '/admin/backups/create', { type: 'database', twofa_code: kit.otp() }); let row; for (let i = 0; i < 60 && !row; i++) { await sleep(500); [row] = await kit.q("SELECT filename FROM backup_history WHERE type = 'database' AND status = 'completed'"); } const file = row && fs.readFileSync(path.join(BACKUPS, row.filename)); ok('মহড়া: এনক্রিপ্ট করা ব্যাকআপ হাতে', !!file && !file.includes(rich.username), file ? `${file.length} বাইট` : 'হয়নি'); if (!file) return;
  // দুর্ঘটনা: সার্ভার, ডিস্ক ও ডাটাবেস সব গেছে
  server.kill('SIGTERM'); await server.gone; const began = Date.now(); for (const f of fs.readdirSync(BACKUPS)) fs.rmSync(path.join(BACKUPS, f)); const name = `${DB.pathname.slice(1)}_mohora`; await kit.q(`DROP DATABASE IF EXISTS ${name} WITH (FORCE)`); await kit.q(`CREATE DATABASE ${name}`); const fresh = new URL(DB); fresh.pathname = `/${name}`; const { Pool } = require('pg'); const pool = new Pool({ connectionString: String(fresh), max: 2 }); const q = async (x, p) => (await pool.query(x, p)).rows; const gateUrl = new URL(fresh); gateUrl.hostname = '127.0.0.1'; gateUrl.port = door.address().port;
  const CRLF = '\r\n'; const start = async (more) => { if (!server.over) { server.kill('SIGTERM'); await server.gone; } await boot({ DATABASE_URL: String(gateUrl), ...more }); };
  const enter = async () => { const [u] = await q("INSERT INTO users (username, password, role, role_key, coins, totp_enabled, totp_secret) VALUES ($1, 'x', 'admin', 'super_admin', 0, true, $2) RETURNING id, username", [`notun${kit.id()}`, kit.KEY]); const sid = crypto.randomBytes(18).toString('base64url'); const now = Date.now(); await q("INSERT INTO user_sessions (sid, sess, expire) VALUES ($1, $2, NOW() + INTERVAL '1 hour')", [sid, JSON.stringify({ cookie: { originalMaxAge: 7200000, expires: new Date(now + 7200000).toISOString(), httpOnly: true, secure: false, sameSite: 'lax', path: '/' }, csrfSecret: kit.CSRF, langRestored: true, lang: 'bn', user: { id: u.id, role: 'admin', username: u.username, coins: '0' }, adminLoginAt: now, adminSeenAt: now, adminStepUp: { id: u.id, at: now } })]); return { ...u, cookie: `connect.sid=${encodeURIComponent(`s:${sid}.${crypto.createHmac('sha256', process.env.SESSION_SECRET).update(sid).digest('base64').replace(/=+$/, '')}`)}` }; };
  const upload = async (who) => { const b = `x${kit.id()}`; const body = Buffer.concat([Buffer.from(`--${b}${CRLF}Content-Disposition: form-data; name="twofa_code"${CRLF}${CRLF}${kit.otp()}${CRLF}--${b}${CRLF}Content-Disposition: form-data; name="file"; filename="a.bak"${CRLF}Content-Type: application/octet-stream${CRLF}${CRLF}`), file, Buffer.from(`${CRLF}--${b}--${CRLF}`)]); await kit.send('POST', '/admin/backups/upload', { cookie: who.cookie, raw: body, headers: { 'content-type': `multipart/form-data; boundary=${b}`, 'x-csrf-token': kit.CSRF } }); return (await q("SELECT id FROM backup_history WHERE source = 'manual' AND type = 'database' AND status = 'completed' ORDER BY id DESC LIMIT 1"))[0]; };
  await start({ BACKUP_ENCRYPTION_KEY: K2 }); ok('চাবি হারালে বা ভুল হলে ব্যাকআপ খোলে না', !(await upload(await enter())));
  await start({ BACKUP_ENCRYPTION_KEY: K2, BACKUP_ENCRYPTION_KEY_PREVIOUS: K1 }); const boss = await enter(); const up = await upload(boss); ok('চাবি বদলানোর পরেও পুরনো চাবি PREVIOUS-এ থাকলে খোলে', !!up); if (!up) return;
  await q('UPDATE users SET totp_last_used_step = NULL').catch(() => {}); await q('DELETE FROM rate_limits'); const r = await kit.send('POST', `/admin/backups/${up.id}/restore`, { cookie: boss.cookie, body: { _csrf: kit.CSRF, twofa_code: kit.otp() } }); const now = await counts(q);
  const g = { sid: crypto.randomBytes(18).toString('base64url') }; await q("INSERT INTO user_sessions (sid, sess, expire) VALUES ($1, $2, NOW() + INTERVAL '1 hour')", [g.sid, JSON.stringify({ cookie: { originalMaxAge: 7200000, httpOnly: true, path: '/' }, csrfSecret: kit.CSRF })]); const into = await kit.send('POST', '/login', { cookie: `connect.sid=${encodeURIComponent(`s:${g.sid}.${crypto.createHmac('sha256', process.env.SESSION_SECRET).update(g.sid).digest('base64').replace(/=+$/, '')}`)}`, body: { _csrf: kit.CSRF, identifier: rich.username, username: rich.username, password: plain } });
  const [me] = await q('SELECT coins::text AS c FROM users WHERE id = $1', [rich.id]); ok('মহড়া: খালি ডাটাবেস ও নতুন সার্ভারে সব ফেরে, হিসাব হুবহু, আগের পাসওয়ার্ডে ঢোকা যায়', /restored=database/.test(r.headers.location || '') && JSON.stringify(now) === JSON.stringify(was) && me && me.c === '4321.50' && into.status === 302 && !/login/.test(into.headers.location), `${Math.round((Date.now() - began) / 1000)} সেকেন্ডে; ${JSON.stringify(now)}; লগইন ${into.headers.location}`);
  server.kill('SIGTERM'); await server.gone; await pool.end(); await kit.q(`DROP DATABASE IF EXISTS ${name} WITH (FORCE)`); await boot();
}
// ---------- ডাটাবেসের TLS: ভুল certificate বা ভুল সেটিংয়ে পাসওয়ার্ড এক বাইটও বেরোয় না ----------
async function secure() {
  const tls = require('node:tls'); const dir = fs.mkdtempSync('/tmp/hard-tls-'); const { execFileSync } = require('node:child_process'); const run = (...a) => execFileSync('openssl', a, { stdio: 'ignore', cwd: dir }); const make = (n, cn) => { run('req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-keyout', `${n}ca.key`, '-out', `${n}ca.crt`, '-days', '2', '-subj', '/CN=hard'); run('req', '-newkey', 'rsa:2048', '-nodes', '-keyout', `${n}.key`, '-out', `${n}.csr`, '-subj', `/CN=${cn}`); fs.writeFileSync(`${dir}/x`, `subjectAltName=DNS:${cn}`); run('x509', '-req', '-in', `${n}.csr`, '-CA', `${n}ca.crt`, '-CAkey', `${n}ca.key`, '-CAcreateserial', '-out', `${n}.crt`, '-days', '2', '-extfile', 'x'); }; make('a', 'localhost'); make('b', 'onno.example'); const read = (f) => fs.readFileSync(`${dir}/${f}`, 'utf8');
  for (const [name, which, ca, more, want] of [['অচেনা certificate', 'a', '', {}, 0], ['অন্য নামের certificate', 'b', 'b', {}, 0], ['যাচাই বন্ধের env প্রোডাকশনে', 'a', '', { DATABASE_SSL_INSECURE: 'true' }, 0], ['ঠিক certificate (তুলনার জন্য)', 'a', 'a', {}, 1]]) {
    let knocks = 0; let open = 0; let inside = 0; const pg = net.createServer((c) => { knocks++; c.on('error', () => {}); c.once('data', (d) => { if (d.length !== 8 || d.readInt32BE(4) !== 80877103) { open++; return c.destroy(); } c.write('S'); const t = new tls.TLSSocket(c, { isServer: true, key: read(`${which}.key`), cert: read(`${which}.crt`) }); t.on('error', () => {}); t.on('data', () => { inside++; t.destroy(); }); }); }); await new Promise((r) => pg.listen(0, '127.0.0.1', r));
    const p = spawn(server.spawnfile, [], { cwd: HOME, stdio: 'ignore', env: { ...server.env, NODE_ENV: 'production', PORT: String(PORT + 2), SETTINGS_ENCRYPTION_KEY: 'hard-settings-key-hard-settings-01', BACKUP_ENCRYPTION_KEY: 'hard-backup-key-hard-backup-key-0001', DATABASE_SSL: '', DATABASE_CA_CERT: ca && read(`${ca}ca.crt`), DATABASE_URL: `postgres://u:gopon@localhost:${pg.address().port}/hard_test`, ...more } }); await sleep(3500); p.kill('SIGKILL'); pg.close();
    ok(`ডাটাবেস: ${name}${want ? ' হলে তবেই লগইনের তথ্য যায়' : ' হলে লগইনের তথ্য যায় না'}`, open === 0 && (want ? inside > 0 : inside === 0), `সংযোগের চেষ্টা ${knocks}, খোলা পথে ${open}, ভেতরে ${inside}`);
  }
  fs.rmSync(dir, { recursive: true, force: true });
}
async function callbacks() {
  await kit.unlimited(); server.kill('SIGTERM'); await server.gone; await boot({ ...PAY_ENV, DISABLE_BACKGROUND_WORKER: 'false' }); await kit.q('UPDATE sms_settings SET max_per_deposit = 5000, max_user_day = 1000000, max_total_day = 100000000 WHERE id = 1'); await kit.q("INSERT INTO sms_formats (format_key, template_hash) VALUES ('bkash.receive', '82de8fbe302b1457') ON CONFLICT (format_key) DO UPDATE SET template_hash = EXCLUDED.template_hash");
  const safe = (c) => c.go().catch(() => ({ status: 0, body: '' })); const settle = async (c) => { let r; for (let i = 0; i < 40; i++) { r = await safe(c); if (c.took(r)) return r; await sleep(500); } return r; }; const ready = async () => { for (let i = 0; i < 80 && await status('/ready') !== 200; i++) await sleep(250); };
  for (const [name, make] of Object.entries(CHANNELS)) {
    const calm = await make(); const before = await coins(calm.u.id); const r = await safe(calm); ok(`${name}: সাধারণ অবস্থায় টাকা ঠিক নড়ে`, calm.took(r) && await coins(calm.u.id) === calm.want, `${before} → ${await coins(calm.u.id)}, ${r.status} ${r.body.slice(0, 120)}`);
    await Promise.all(Array.from({ length: 10 }, () => safe(calm))); ok(`${name}: একই খবর আরও ১০ বার একসাথে এলে আর নড়ে না`, await coins(calm.u.id) === calm.want, await coins(calm.u.id));
    for (const [mode, say] of [['shut', 'বন্ধ'], ['silent', 'চুপ']]) { const c = await make(); const old = await coins(c.u.id); setGate(mode, mode === 'shut'); await sleep(200); const no = await Promise.race([safe(c), sleep(40000).then(() => ({ status: -1, body: '' }))]); setGate('open'); await ready(); const mid = await coins(c.u.id); await settle(c); ok(`${name}: ডাটাবেস ${say} থাকলে "হয়েছে" বলে না, পরে আবার এলে একবারই জমা`, !c.took(no) && no.status !== -1 && mid === old && await coins(c.u.id) === c.want, `${no.status} ${no.body.slice(0, 80)}; ${old} → ${mid} → ${await coins(c.u.id)}`); }
    // মাঝপথে যেকোনো মুহূর্তে সংযোগ কাটা: উত্তর যা-ই হোক, আবার পাঠালে মোট একবার
    // আগে মাপা হয় পুরো কাজে কত সময় লাগে, তারপর শুরু থেকে শেষের পরে পর্যন্ত সমান ফাঁকে কাটা
    let span = 0; for (let i = 0; i < 3; i++) { const c = await make(); gate.lag = 4; const t = Date.now(); await safe(c); span = Math.max(span, Date.now() - t); gate.lag = 0; }
    const torn = []; const tries = []; let lost = 0; let told = 0; for (let i = 0; i < 40; i++) { const c = await make(); gate.lag = 4; const call = safe(c); await sleep(span * 1.2 * i / 39); setGate('shut'); const first = await call; gate.lag = 0; setGate('open'); await ready(); const got = await coins(c.u.id); if (c.took(first)) told++; if (!c.took(first) && got === c.want) lost++; if (c.took(first) && got !== c.want && !c.later) torn.push(`${i}: "হয়েছে" বলেছে, টাকা ${got}`); await settle(c); tries.push([i, c]); }
    // SMS জমা হয়েও টাকা মাঝপথে আটকালে প্রতি মিনিটের sms_deposit কাজ সেটা মেটায়; বাকিগুলো সাথে সাথেই
    const due = Date.now() + (tries[0][1].later ? 200000 : 0); const left = async () => { const out = []; for (const [i, c] of tries) if (await coins(c.u.id) !== c.want) out.push(i); return out; }; const atOnce = 40 - (await left()).length; while ((await left()).length && Date.now() < due) await sleep(3000);
    for (const [, c] of tries) await safe(c); await sleep(1500); for (const [i, c] of tries) if (await coins(c.u.id) !== c.want) torn.push(`${i}: শেষে ${await coins(c.u.id)}`);
    ok(`${name}: ৪০টা আলাদা মুহূর্তে ডাটাবেস কাটলেও টাকা হারায় না, দুবারও নয়`, !torn.length && told > 0 && told + lost < 40, torn.length ? torn.join('; ') : `কাটার আগেই শেষ ${told}, জমা হয়েও উত্তর যায়নি ${lost}, মাঝপথে বাতিল ${40 - told - lost} (পুরো কাজ ${span} ms); আবার পাঠানোয় সাথে সাথে মিটেছে ${atOnce}, বাকি ${40 - atOnce} মিনিটের কাজে`);
  }
  // সাইটে প্রচণ্ড চাপের মধ্যে
  const all = []; for (const make of Object.values(CHANNELS)) for (let i = 0; i < 4; i++) all.push(await make()); gate.lag = 60; let on = true; const crowd = Promise.all(Array.from({ length: 250 }, async () => { while (on) { await status('/games', 60000); await sleep(20); } })); await sleep(2000); const firsts = await Promise.all(all.map(async (c) => c.took(await safe(c)))); on = false; gate.lag = 0; await crowd; await ready(); for (const c of all) await settle(c);
  for (let i = 0; i < 45 && !(await Promise.all(all.map(async (c) => await coins(c.u.id) === c.want))).every(Boolean); i++) await sleep(2000);
  ok('সাইট চাপে থাকলেও কলব্যাক ও SMS প্রথমবারেই নেওয়া হয়, টাকা ঠিক', firsts.every(Boolean) && (await Promise.all(all.map(async (c) => await coins(c.u.id) === c.want))).every(Boolean), `প্রথমবারেই ${firsts.filter(Boolean).length}/${firsts.length}`); await kit.unlimited();
}
async function lag() {
  const u = await kit.newUser(); gate.lag = 150; const t = Date.now(); const one = await status('/games', 60000); const alone = Date.now() - t; ok('ডাটাবেস প্রতিবার ১৫০ ms দেরি করলেও পাতা আসে', one === 200, `${alone} ms`);
  const got = {}; const times = []; const from = Date.now(); await Promise.all(Array.from({ length: 400 }, async (_, i) => { const a = Date.now(); const s = await Promise.race([kit.send('GET', i % 2 ? '/profile' : '/games', { cookie: i % 2 ? u.cookie : '' }).then((r) => r.status, () => 0), sleep(60000).then(() => -1)]); got[s] = (got[s] || 0) + 1; times.push(Date.now() - a); })); times.sort((a, b) => a - b);
  ok('ধীর ডাটাবেসে একসাথে ৪০০ জন: কেউ ঝুলে থাকে না, বাড়তিরা "একটু পরে" পায়', Object.keys(got).every((s) => s === '200' || s === '503') && got[200] > 0 && times.at(-1) < 40000, `${JSON.stringify(got)}, সবচেয়ে দেরি ${times.at(-1)} ms`);
  const h = await status('/health'); gate.lag = 0; let back = 0; while (Date.now() - from < 90000 && !back) { if (await status('/games') === 200) back = 1; else await sleep(300); } ok('চাপ কমলে সাইট স্বাভাবিক', h === 200 && back === 1 && !server.over);
}
async function memory() {
  const round = async () => { await kit.unlimited(); for (let k = 0; k < 6; k++) { await Promise.all(Array.from({ length: 150 }, (_, i) => status(['/', '/games', '/login', '/matches', '/news'][i % 5]))); await kit.unlimited(); } await sleep(1500); return rss(); };
  // প্রথম কয়েক দফায় সার্ভার তার কাজের জায়গা নেয় (১২ → ৫০ MB), তারপর স্থির; leak হলে পরের দফাগুলোতেও বাড়ত
  const seen = []; for (let i = 0; i < 12; i++) seen.push(await round()); ok('বারবার চাপে মেমোরি বাড়তে থাকে না', seen[11] - seen[4] < 15, `${seen.join(' ')} MB, ১০,৮০০ পাতা`);
}
async function halt() {
  const busy = Array.from({ length: 20 }, () => status('/')); await sleep(30); const t = Date.now(); server.kill('SIGTERM'); const all = await Promise.all(busy); const over = await Promise.race([server.gone, sleep(20000).then(() => ({ code: 'থামেনি' }))]);
  ok('থামতে বললে চলতি অনুরোধ শেষ করে থামে', over.code === 0 && all.every((s) => s === 200), `কোড ${over.code}, ${Date.now() - t} ms, ${[...new Set(all)].join('/')}`);
}
(async () => {
  await new Promise((r) => door.listen(0, '127.0.0.1', r)); await boot(); const only = process.argv.slice(2);
  for (const [name, f] of Object.entries({ http, crowd, slow, pages, fuzz, reset, limits, exact, watch, outside, secure, drill, callbacks, lag, memory, database, hashes, rights, halt, restart })) { if (only.length && !only.includes(name)) continue; if (name === 'restart' && !server.over) { server.kill('SIGTERM'); await server.gone; } console.log(`\n— ${name}`); try { await f(); } catch (e) { ok(name, false, e.stack); } }
  if (!server.over) server.kill('SIGTERM'); await kit.pool.end(); for (const d of [HOME, BACKUPS]) fs.rmSync(d, { recursive: true, force: true }); console.log(`\nচাপ ও ভাঙা অবস্থা: ${good}টা ঠিক, ${bad}টা ভুল`); process.exit(bad ? 1 : 0);
})().catch((e) => { console.error(e); if (server) server.kill('SIGKILL'); process.exit(1); });
