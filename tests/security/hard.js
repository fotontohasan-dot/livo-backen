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
  const both = await kit.newUser(); const P2 = PORT + 1; const twin = spawn(server.spawnfile, [], { cwd: HOME, env: { ...server.env, PORT: String(P2) }, stdio: 'ignore' }); const at = (port) => new Promise((r) => { const q = require('node:http').get({ host: '127.0.0.1', port, path: '/profile', agent: false, headers: { cookie: both.cookie, host: kit.BASE.host, 'x-forwarded-for': '10.3.3.3', 'user-agent': 'Mozilla/5.0 Chrome/140.0' } }, (x) => { x.resume(); x.on('end', () => r(x.statusCode)); }); q.on('error', () => r(0)); });
  for (let i = 0; i < 60 && !(await at(P2)); i++) await sleep(1000); const many = async (port, n) => { const out = []; for (let i = 0; i < n; i += 10) out.push(...await Promise.all(Array.from({ length: 10 }, () => at(port)))); return out; };
  const [x, y] = await Promise.all([many(PORT, 340), many(P2, 340)]); await sleep(21000); await Promise.all([many(PORT, 10), many(P2, 10)]); await sleep(21000); const late = [...await many(PORT, 10), ...await many(P2, 10)]; ok('দুটো সার্ভার চললেও সীমা একটাই (২০ সেকেন্ডে মেলে)', x.every((s) => s === 200) && y.every((s) => s === 200) && late.every((s) => s === 429), `আগে ${[...new Set([...x, ...y])]}, পরে ${[...new Set(late)]}`);
  const spoof = []; for (let i = 0; i < 30; i++) spoof.push((await kit.send('GET', '/profile', { cookie: u.cookie, headers: { 'x-forwarded-for': `8.8.${i}.1, 10.0.0.1`, 'cf-connecting-ip': `9.9.${i}.1`, 'x-real-ip': `9.8.${i}.1`, 'true-client-ip': `9.7.${i}.1` } })).status); ok('নকল ঠিকানার হেডারে সীমা এড়ানো যায় না', spoof.every((s) => s === 429), [...new Set(spoof)].join('/')); twin.kill('SIGTERM'); await kit.unlimited();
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
  for (const [name, f] of Object.entries({ http, crowd, slow, pages, fuzz, reset, limits, lag, memory, database, hashes, rights, halt, restart })) { if (only.length && !only.includes(name)) continue; if (name === 'restart' && !server.over) { server.kill('SIGTERM'); await server.gone; } console.log(`\n— ${name}`); try { await f(); } catch (e) { ok(name, false, e.stack); } }
  if (!server.over) server.kill('SIGTERM'); await kit.pool.end(); for (const d of [HOME, BACKUPS]) fs.rmSync(d, { recursive: true, force: true }); console.log(`\nচাপ ও ভাঙা অবস্থা: ${good}টা ঠিক, ${bad}টা ভুল`); process.exit(bad ? 1 : 0);
})().catch((e) => { console.error(e); if (server) server.kill('SIGKILL'); process.exit(1); });
