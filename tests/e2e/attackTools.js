// tests/e2e/attackTools.js
// আক্রমণের টেস্টের সরঞ্জাম (zyAttacks.spec.js, adminHost.spec.js, zzStoredXss.spec.js): সরাসরি HTTP, আর ডাটাবেসে বানানো নকল ইউজার, অ্যাডমিন, এজেন্ট।
const http = require('http'); const fs = require('fs'); const path = require('path'); const crypto = require('crypto'); const { Pool } = require('pg'); const bcrypt = require('bcryptjs'); const speakeasy = require('speakeasy');
const BASE = new URL(process.env.E2E_BASE_URL || 'http://localhost:3000');
const pool = new Pool({ connectionString: process.env.DATABASE_URL, max: 8 });
const q = async (sql, p) => (await pool.query(sql, p)).rows; const one = async (sql, p) => (await q(sql, p))[0];
const CSRF = 'cd'.repeat(24); const PASSWORD = 'Str0ng!Pass_9x'; const HASH = bcrypt.hashSync(PASSWORD, 10); const PIN = '482913'; const PIN_HASH = bcrypt.hashSync(PIN, 10); const KEY = 'JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP';
const id = () => crypto.randomBytes(5).toString('hex'); const octet = () => crypto.randomInt(1, 255); const newIp = () => `10.${octet()}.${octet()}.${octet()}`;
const otp = () => speakeasy.totp({ secret: KEY, encoding: 'base32' });

function send(method, path, { cookie, body, json, headers = {}, ip = newIp(), raw } = {}) {
  const data = raw ?? (body === undefined ? '' : json ? JSON.stringify(body) : new URLSearchParams(body).toString()); const post = method !== 'GET';
  return new Promise((resolve, reject) => {
    const req = http.request({ host: BASE.hostname, port: BASE.port, method, path, agent: false, headers: { host: BASE.host, accept: 'text/html,application/xhtml+xml', 'user-agent': 'Mozilla/5.0 (Windows NT 10.0) Chrome/140.0', 'x-forwarded-for': ip, ...(cookie ? { cookie } : {}), ...(post ? { origin: BASE.origin, 'content-type': json ? 'application/json' : 'application/x-www-form-urlencoded', 'content-length': Buffer.byteLength(data) } : {}), ...headers } }, (res) => {
      const c = []; res.on('data', (d) => c.push(d)); res.on('end', () => resolve({ status: res.statusCode, headers: res.headers, body: Buffer.concat(c).toString() }));
    });
    req.on('error', reject); req.end(data);
  });
}
const sign = (sid) => `connect.sid=${encodeURIComponent(`s:${sid}.${crypto.createHmac('sha256', process.env.SESSION_SECRET).update(sid).digest('base64').replace(/=+$/, '')}`)}`;
async function session(data, life = 2 * 3600000) {
  const sid = crypto.randomBytes(18).toString('base64url'); const cookie = { originalMaxAge: life, expires: new Date(Date.now() + life).toISOString(), httpOnly: true, secure: false, sameSite: 'lax', path: '/' };
  await q("INSERT INTO user_sessions (sid, sess, expire) VALUES ($1, $2, NOW() + INTERVAL '1 hour')", [sid, JSON.stringify({ cookie, csrfSecret: CSRF, langRestored: true, lang: 'bn', ...data })]);
  return { sid, cookie: sign(sid) };
}
const insert = (table, row) => { const k = Object.keys(row); return one(`INSERT INTO ${table} (${k.map((x) => `"${x}"`)}) VALUES (${k.map((_, i) => `$${i + 1}`)}) RETURNING *`, Object.values(row)); };
async function newUser(over = {}) {
  let phone; do phone = `017${String(crypto.randomInt(1e8)).padStart(8, '0')}`; while (await one('SELECT 1 FROM users WHERE phone = $1', [phone]));
  const u = await insert('users', { username: `atk${id()}`, password: HASH, phone, coins: '1000.00', role: 'user', withdraw_pin_hash: PIN_HASH, ...over });
  return { ...u, ...(await session({ user: { id: u.id, role: u.role, username: u.username, coins: u.coins } })) };
}
async function newAdmin(over = {}) {
  const u = await insert('users', { username: `adm${id()}`, password: HASH, role: 'admin', role_key: 'super_admin', coins: '0', ...over }); const now = Date.now();
  return { ...u, ...(await session({ user: { id: u.id, role: 'admin', username: u.username, coins: '0' }, adminLoginAt: now - 5000, adminSeenAt: now - 5000, adminStepUp: { id: u.id, at: now } })) };
}
async function newAgent(over = {}) {
  const code = () => Array.from({ length: 10 }, () => 'abcdefghjkmnpqrstuvwxyz23456789'[crypto.randomInt(31)]).join('');
  const a = await insert('agents', { username: `agt${id()}`, password_hash: HASH, link_code: code(), user_link_code: code(), balance: '5000.00', totp_enabled: true, totp_secret: KEY, ...over });
  return { ...a, ...(await session({ agent: { id: a.id, code: a.link_code, sv: a.session_version } })) };
}
const coins = async (u) => Number((await one('SELECT coins FROM users WHERE id = $1', [u.id])).coins);
/** সীমা (rate limit) যেন অন্য পাহারার পরীক্ষা ঢেকে না দেয় */
const unlimited = (sql = "DELETE FROM rate_limits") => q(sql);
const act = (who, path, body = {}, opt = {}) => send('POST', path, { cookie: who && who.cookie, body: { _csrf: CSRF, ...body }, ...opt });
/** server-rs/assets/routes.json: সাইটের সব ঠিকানা ও সেগুলোর পাহারা */
const table = require('../../server-rs/assets/routes.json');
const routes = (m) => [...new Set(table.then.filter((e) => e.m === m).flatMap((e) => e.p))];
// এগুলো পাতার শর্ত; আক্রমণের লেখা দিলে সারিটাই পাতায় আসে না
const REAL = { status: ['open', 'active', 'pending', 'approved', 'live', 'published', 'completed', 'success', 'sent', 'enabled'], type: ['deposit', 'withdraw', 'info', 'bet'], method: ['bkash'], sport: ['cricket', 'football'], category: ['casino', 'auth', 'other'], role: ['user'], audience: ['all'], target: ['all'], language: ['bn'], lang: ['bn'], risk_level: ['high'], severity: ['high'], wallet_kind: ['personal'], actor_type: ['user'], provider: ['db-live'] };

const why = {};
/** একটা টেবিলে কয়েকটা সারি; CHECK-এর তালিকা থাকলে সেই মান */
async function poison(table, user, { long: LONG, short: SHORT, link: LINK }) {
  const cols = await q("SELECT column_name AS c, data_type AS t, is_nullable = 'YES' AS free, column_default AS d, character_maximum_length AS len FROM information_schema.columns WHERE table_schema = 'public' AND table_name = $1 AND is_generated = 'NEVER' AND is_identity = 'NO'", [table]);
  const allowed = {}; for (const { d } of await q("SELECT pg_get_constraintdef(oid) AS d FROM pg_constraint WHERE contype = 'c' AND conrelid = $1::regclass", [`public."${table}"`])) { const m = /\(*(\w+)\)?(?:::text)? = ANY/.exec(d); if (m) allowed[m[1]] = [...d.matchAll(/'([^']+)'/g)].map((x) => x[1]); }
  const parents = {}; for (const r of await q("SELECT a.attname AS c, k.confrelid::regclass::text AS p, b.attname AS k FROM pg_constraint k JOIN pg_attribute a ON a.attrelid = k.conrelid AND a.attnum = k.conkey[1] JOIN pg_attribute b ON b.attrelid = k.confrelid AND b.attnum = k.confkey[1] WHERE k.contype = 'f' AND k.conrelid = $1::regclass", [`public."${table}"`])) parents[r.c] = r;
  let good = 0;
  for (let i = 0; i < 6; i++) {
    const row = {};
    for (const { c, t, free, d, len } of cols) {
      if (/nextval/.test(d || '')) continue;
      if (parents[c]) { const { p, k } = parents[c]; if (p === 'users') row[c] = user.id; else { const x = await one(`SELECT ${k} AS v FROM ${p} ORDER BY ctid DESC LIMIT 1`); if (x) row[c] = x.v; } continue; }
      if (/^(user_id|sender_id|actor_id|earner_id)$/.test(c)) { row[c] = user.id; continue; }
      if (/deleted_at|revoked_at|cancelled_at|expired_at|read_at|used_at/.test(c)) continue;
      if (/int|numeric|double|real/.test(t)) { if (!free && !d) row[c] = 5 + i; } else if (t === 'boolean') row[c] = !/delet|hidden|read|revoked|banned|bot|disabled/.test(c);
      else if (/timestamp|date/.test(t)) row[c] = /end|expire|until|valid/.test(c) ? new Date(Date.now() + 864e5) : new Date(Date.now() - 6e4); else if (/json/.test(t)) row[c] = /^'\[/.test(d || '') ? JSON.stringify([{ id: 1, name: LONG, label: LONG, slot: 0 }]) : JSON.stringify({ [LONG]: LONG, name: LONG, 0: 1.5 }); else if (t === 'ARRAY') { if (!free) row[c] = '{}'; } else if (t === 'uuid') { if (!d) row[c] = require('crypto').randomUUID(); } else if (t === 'inet') row[c] = '10.0.0.1'; else if (/bytea|interval|time/.test(t)) continue;
      else if (allowed[c]) row[c] = allowed[c][i % allowed[c].length]; else if (REAL[c] && i < 5) row[c] = REAL[c][(i + good) % REAL[c].length];
      else { const base = /url|link|href|image|avatar|logo|banner|icon/.test(c) && i % 2 ? LINK : LONG; const text = len && len < base.length ? SHORT : base; row[c] = len && len < text.length ? (d ? undefined : 'x'.repeat(Math.min(len, 2))) : text; if (row[c] === undefined) delete row[c]; }
    }
    const put = (r) => { const k = Object.keys(r); return pool.query(`INSERT INTO "${table}" (${k.map((x) => `"${x}"`)}) VALUES (${k.map((_, n) => `$${n + 1}`)})`, Object.values(r)); };
    // একক (unique) ঘর হলে শেষে আলাদা লেখা
    try { await put(row); good++; } catch (e) { if (e.code === '23505') { for (const c of Object.keys(row)) if (typeof row[c] === 'string' && (row[c].startsWith(LONG) || row[c].startsWith(SHORT))) { const { len } = cols.find((x) => x.c === c); row[c] = len ? `${SHORT}${id()}`.slice(0, len) : row[c] + id(); } try { await put(row); good++; } catch (_) { why[table] = _.message; } } else why[table] = e.message; }
  }
  return good;
}
const machine = /^\/(provider|payment\/sslcommerz\/(success|fail|cancel|ipn)|api\/admin\/feed-update|wallet-callback)/; // যন্ত্রের পথ: সই দিয়ে চেনা হয়, tests/parity-তে পরীক্ষা
const ADMIN = /^\/(admin|payment\/admin|chat\/admin|api\/admin|api\/live-casino\/admin)(\/|$)/; const OPEN = /^\/admin\/(login|logout|2fa\/mandatory)/;
const fill = (p, v) => p.replace(/\{\/:\w+\}/, '').replace(/:(\w+)/g, (_, k) => (/provider/i.test(k) ? 'db-live' : v));
/** টেমপ্লেটে যত ফর্মের ঘরের নাম আছে */
const FIELDS = [...new Set(['partials', 'views_user', 'views_admin', 'views_agent', 'views_payment'].map((f) => `server-rs/src/${f}.rs`).concat(...fs.readdirSync('views', { recursive: true }).filter((f) => f.endsWith('.ejs')).map((f) => path.join('views', f))).flatMap((f) => [...fs.readFileSync(f, 'utf8').matchAll(/\bname=\\?"([a-zA-Z_]\w*)\\?"/g)].map((m) => m[1])))].filter((n) => !/csrf|website|password|twofa|^pin|_pin|captcha/i.test(n));
module.exports = { BASE, pool, q, one, CSRF, PASSWORD, PIN, KEY, id, otp, newIp, send, session, insert, newUser, newAdmin, newAgent, coins, unlimited, act, routes, why, poison, machine, ADMIN, OPEN, fill, FIELDS };
