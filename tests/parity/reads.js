// tests/parity/reads.js
// Rust-এর শুধু-পড়া রুট (server-rs/src/reads.rs) আর Node-এর উত্তর মেলায়, এবং অস্বাভাবিক সেশনে Rust সরে দাঁড়ায় কি না দেখে।
//   DATABASE_URL, SESSION_SECRET সার্ভারের সাথে এক; GATEWAY_URL ও NODE_URL চলমান সার্ভার। শুধু পরীক্ষার ডাটাবেসে চালান।
const http = require('http');
const zlib = require('zlib');
const crypto = require('crypto');
const { Pool } = require('pg');

const RUST = new URL(process.env.GATEWAY_URL || 'http://127.0.0.1:4200');
const NODE = new URL(process.env.NODE_URL || 'http://127.0.0.1:4201');
const pool = new Pool({ connectionString: process.env.DATABASE_URL, ssl: false, max: 2 });
const DAY = 86400000;
const TAG = `rs${Date.now().toString(36)}`;
const extra = []; let checks = 0; const failures = [];
const ok = (cond, label) => { checks++; if (!cond) failures.push(label); };

function get(base, path, headers = {}) {
  return new Promise((resolve, reject) => {
    http.get({ host: base.hostname, port: base.port, path, agent: false, headers: { host: 'site.test', accept: '*/*', 'x-forwarded-proto': 'https', 'x-forwarded-for': headers.ip || '198.51.100.7', ...headers } }, (res) => {
      const c = []; res.on('data', (d) => c.push(d));
      res.on('end', () => {
        const raw = Buffer.concat(c); const e = res.headers['content-encoding'];
        resolve({ status: res.statusCode, headers: res.headers, body: (e === 'br' ? zlib.brotliDecompressSync(raw) : e === 'gzip' ? zlib.gunzipSync(raw) : raw).toString(), rust: res.headers['content-security-policy'] === "default-src 'none'; frame-ancestors 'self'" });
      });
    }).on('error', reject);
  });
}
const sign = (sid, secret = process.env.SESSION_SECRET) => `s:${sid}.${crypto.createHmac('sha256', secret).update(sid).digest('base64').replace(/=+$/, '')}`;
const cookieOf = (sid, secret) => `connect.sid=${encodeURIComponent(sign(sid, secret))}`;

async function newUser(over = {}) {
  const u = { username: `${TAG}${crypto.randomBytes(3).toString('hex')}`, coins: '1234.50', role: 'user', ...over };
  const keys = Object.keys(u);
  return (await pool.query(`INSERT INTO users (password, phone, ${keys.join(', ')}) VALUES ('x', $1, ${keys.map((_, i) => `$${i + 2}`).join(', ')}) RETURNING id, role, coins::text`, [`019${String(crypto.randomInt(1e8)).padStart(8, '0')}`, ...Object.values(u)])).rows[0];
}
async function newSession(user, over = {}) {
  const sid = crypto.randomBytes(18).toString('base64url'); const ms = user ? 30 * DAY : 2 * 3600000;
  const sess = { cookie: { originalMaxAge: ms, expires: new Date(Date.now() + ms).toISOString(), httpOnly: true, secure: process.env.NODE_ENV === 'production', sameSite: 'lax', path: '/' }, csrfSecret: 'a'.repeat(48),
    ...(user ? { user: { id: user.id, role: user.role, coins: user.coins, username: 'x' }, langRestored: true, lang: 'bn' } : {}), ...over };
  await pool.query("INSERT INTO user_sessions (sid, sess, expire) VALUES ($1, $2, NOW() + INTERVAL '1 hour')", [sid, JSON.stringify(sess)]);
  return sid;
}

// CSP Rust-এ কড়া; বাকি সব হেডার হুবহু মিলতে হবে
const VOLATILE = new Set(['date', 'connection', 'keep-alive', 'transfer-encoding', 'content-length', 'x-request-id', 'ratelimit-remaining', 'ratelimit-reset', 'etag', 'content-security-policy', 'content-security-policy-report-only']);
const shape = (r) => JSON.stringify(Object.entries(r.headers).filter(([k]) => !VOLATILE.has(k)).map(([k, v]) => [k, k === 'set-cookie' ? v.map((c) => c.replace(/Expires=[^;]+/, 'Expires')) : v]).sort());

/** দুই সার্ভারের উত্তর এক, আর Rust-ই দিয়েছে (byRust) কি না */
async function compare(label, path, headers, byRust = true) {
  const [a, b] = [await get(RUST, path, headers), await get(NODE, path, headers)];
  ok(a.rust === byRust, `${label} ${path}: উত্তর দিয়েছে ${a.rust ? 'Rust' : 'Node'}`);
  // টুর্নামেন্টের বাকি সেকেন্ড দুই সার্ভারে আলাদা মুহূর্তে গোনা (ক্যাশ ১০ সেকেন্ড)
  const same = (t) => t.replace(/"secondsLeft":[1-9]\d*/g, '"secondsLeft":N');
  ok(a.status === b.status && same(a.body) === same(b.body), `${label} ${path}: ${a.status} ${a.body.slice(0, 200)} ≠ ${b.status} ${b.body.slice(0, 200)}`);
  if (same(a.body) === a.body) ok(a.headers.etag === b.headers.etag, `${label} ${path}: ETag`);
  ok(shape(a) === shape(b), `${label} ${path}: হেডার\n  Rust ${shape(a)}\n  Node ${shape(b)}`);
  return a;
}
/** Rust সরে দাঁড়ায় */
const toNode = async (label, path, headers) => { const r = await get(RUST, path, headers); ok(!r.rust, `${label} ${path}: Node-এর কাজ Rust করেছে (${r.status} ${r.body.slice(0, 80)})`); return r; };

const PRIVATE = ['/profile/api/balance', '/coins/balance', '/notifications/badges', '/notifications/count'];
const PUBLIC = ['/matches/api/live', '/api/ticker/active'];

(async () => {
  const user = await newUser(); const other = await newUser({ coins: '0' });
  await pool.query(`INSERT INTO notifications (user_id, title, message, category, is_read) VALUES ($1,'t','m','reward',false),($1,'t','m','mission',false),($1,'t','m','mission',false),($1,'t','m','general',false),($1,'t','m','reward',true),($2,'t','m','reward',false)`, [user.id, other.id]);
  await pool.query('INSERT INTO chat_messages (sender_id, receiver_id, message, is_admin, is_read) VALUES ($1,$1,$2,true,false),($1,$1,$2,false,false)', [user.id, TAG]);
  await pool.query(`INSERT INTO matches (title, sport, team_a, team_b, status, league, score_a, score_b, overs, start_time, provider, synced_at, logo_a) VALUES
    ($1,'cricket','ঢাকা','','live','BPL','120/3',NULL,'14.2',NOW() - INTERVAL '1 hour',NULL,NULL,'/x.png'), ('','football','A "q" <b>','B','upcoming',NULL,'0','','',NOW() + INTERVAL '3 days 0.123 seconds','feed',NOW() - INTERVAL '5 minutes',''),
    ($1,'tennis',NULL,NULL,NULL,'','1','2',NULL,NULL,'feed',NOW() - INTERVAL '9 hours',NULL), ($1,'kabaddi','K','L','live',NULL,NULL,NULL,NULL,NOW(),'feed',NULL,NULL), ($1,'cricket','x','y','finished',NULL,NULL,NULL,NULL,'2026-01-02 03:04:05','',NOW(),NULL)`, [TAG]);
  await pool.query(`INSERT INTO announcements (type, title_bn, message_bn, message_en, active, starts_at, expires_at, target_type, target_role, target_user_id) VALUES
    ('scrolling','t','সবার','all',true,NOW() - INTERVAL '1 hour',NULL,'all',NULL,NULL), ('scrolling','t','শুধু বাংলা','',true,NOW() - INTERVAL '2 hours',NOW() + INTERVAL '1 hour','role','user',NULL), ('scrolling','t','নিজের','mine',true,NOW() - INTERVAL '1 minute',NULL,'user',NULL,$1),
    ('scrolling','t','অন্যের','other',true,NOW() - INTERVAL '1 minute',NULL,'user',NULL,$2), ('scrolling','t','শেষ','old',true,NOW() - INTERVAL '2 days',NOW() - INTERVAL '1 day','all',NULL,NULL), ('scrolling','t','বন্ধ','off',false,NOW(),NULL,'all',NULL,NULL), ('popup','t','পপআপ','popup',true,NOW(),NULL,'all',NULL,NULL)`, [user.id, other.id]);

  const sid = await newSession(user); const cookie = cookieOf(sid);
  const english = cookieOf(await newSession(user, { lang: 'en' })); const guest = cookieOf(await newSession(null));

  // ---- স্বাভাবিক: Rust উত্তর দেয়, হুবহু এক ----
  for (const p of [...PRIVATE, ...PUBLIC]) for (const c of [cookie, english]) for (const enc of [undefined, 'gzip, deflate, br, zstd', 'gzip']) await compare('লগইন', p, { cookie: c, ...(enc ? { 'accept-encoding': enc } : {}) });
  for (const p of PUBLIC) { await compare('অতিথি', p, {}); await compare('অতিথি en', p, { cookie: 'lang=en' }); await compare('অতিথি সেশন', p, { cookie: guest }); }
  const r = await compare('লগইন', '/notifications/badges', { cookie });
  ok(r.body === '{"reward":1,"mission":2,"message":1,"inbox":4,"total":4}', `ব্যাজ: ${r.body}`);
  ok((await compare('304', '/coins/balance', { cookie, 'if-none-match': (await get(RUST, '/coins/balance', { cookie })).headers.etag })).status === 304, '304 আসেনি');
  const mine = await newUser({ coins: '77.10' }); ok((await get(RUST, '/coins/balance', { cookie: cookieOf(await newSession(mine)) })).body.includes('77.10'), 'প্রত্যেকে নিজের ব্যালেন্স');

  // ---- জয়, টুর্নামেন্ট, VIP, দৈনিক পুরস্কার ----
  const VIEWS = ['/games/api/recent-wins', '/tournaments/api/list', '/profile/api/vip-progress', '/profile/daily-rewards/status'];
  await compare('খালি', '/games/api/recent-wins', {});
  for (const [i, [name, amount, description]] of [['ab', '10', null], ['নাম', '5.50', ''], ['x', '1234567.89', 'A "q" <b>'], ['long', '100.10', 'গেম'], ['z', '-5', 'হার']].entries()) {
    const u = await newUser({ username: name === 'long' || name === 'x' || name === 'z' ? `${TAG}w${name}` : `${name}${TAG.slice(-1)}`.slice(0, name === 'ab' ? 2 : 9) + (name === 'ab' ? '' : crypto.randomBytes(2).toString('hex')) });
    extra.push(u.id);
    await pool.query("INSERT INTO coin_transactions (user_id, amount, type, description, created_at) VALUES ($1,$2,'game_play',$3,NOW() - $4 * INTERVAL '1 minute')", [u.id, amount, description, i]);
  }
  const wins = JSON.parse((await compare('জয়', '/games/api/recent-wins', {})).body).wins;
  ok(wins.length >= 4 && wins.every((w) => w.amount > 0 && /^\*{6}.{0,3}$/.test(w.user)), `জয়ের নাম ঢাকা নেই: ${JSON.stringify(wins)}`);
  const tid = (await pool.query(`INSERT INTO tournaments (name, sport, entry_fee, prize_pool, max_participants, end_date, status, created_at) VALUES
    ($1,'cricket',50,1000,10,NOW() + INTERVAL '3 days','live',NOW() + INTERVAL '3 seconds'), ($1,NULL,NULL,NULL,NULL,NULL,NULL,NOW() + INTERVAL '2 seconds'), ($1,'football',0,5,0,NOW() - INTERVAL '3 days','finished',NOW() + INTERVAL '1 second') RETURNING id`, [TAG])).rows.map((x) => x.id);
  await pool.query('INSERT INTO tournament_participants (tournament_id, user_id) VALUES ($1,$2),($1,$3),($4,$3)', [tid[0], user.id, other.id, tid[2]]);
  const levels = (await pool.query('SELECT level, min_turnover::float8 AS min FROM vip_levels ORDER BY level')).rows;
  const top = levels[levels.length - 1];
  const states = [{}, { total_turnover: '0.01', vip_level: 0 }, { total_turnover: null, vip_level: null }, { total_turnover: '999999999.99', vip_level: 0 }, { total_turnover: String(top.min + 0.1), vip_level: top.level }, { total_turnover: '5', vip_level: 99 },
    ...levels.slice(0, -1).map((l, i) => ({ total_turnover: (l.min + (levels[i + 1].min - l.min) / 3).toFixed(2), vip_level: l.level })), { total_turnover: '10', vip_level: levels[1].level }];
  for (const [i, over] of states.entries()) {
    const u = await newUser(over); const c = { cookie: cookieOf(await newSession(u)) };
    if (i === 1) await pool.query("INSERT INTO daily_rewards (user_id, reward_type, amount, claim_date) VALUES ($1,'red_packet',5,(NOW() AT TIME ZONE 'Asia/Dhaka')::date),($1,'golden_egg',5,(NOW() AT TIME ZONE 'Asia/Dhaka')::date - 1)", [u.id]);
    // ডিপোজিট: আজকের অনুমোদিত, আজকের অপেক্ষমাণ, ঢাকার দিন শুরুর এক সেকেন্ড আগে ও ঠিক শুরুতে
    const dep = { 2: ['approved', 'NOW()'], 3: ['pending', 'NOW()'], 4: ['approved', "(date_trunc('day', NOW() AT TIME ZONE 'Asia/Dhaka') AT TIME ZONE 'Asia/Dhaka') - INTERVAL '1 second'"], 5: ['approved', "date_trunc('day', NOW() AT TIME ZONE 'Asia/Dhaka') AT TIME ZONE 'Asia/Dhaka'"] }[i];
    if (dep) await pool.query(`INSERT INTO payment_requests (user_id, type, method, amount, status, updated_at) VALUES ($1,'deposit','bkash',500,$2,${dep[1]})`, [u.id, dep[0]]);
    const s = JSON.parse((await compare(`পুরস্কার ${i}`, '/profile/daily-rewards/status', c)).body).status;
    if (dep) ok(s.goldenEgg.locked === (i === 3 || i === 4), `ডিপোজিট ${i}: ${JSON.stringify(s)}`);
    for (const p of VIEWS.slice(0, 3)) await compare(`অবস্থা ${i}`, p, c);
  }
  for (const id of tid) { await compare('টুর্নামেন্ট', `/tournaments/api/${id}/summary`, { cookie }); await compare('টুর্নামেন্ট en', `/tournaments/api/${id}/summary`, { cookie: english }); }
  // ভুল নম্বরে Node সেশনে flash রাখে, তাই আলাদা সেশন
  const spare = cookieOf(await newSession(user));
  for (const id of ['0', '01', '+1', '1e1', 'abc', '-1', '2147483647', '99999999999', '%31']) await toNode('অন্য রূপের নম্বর', `/tournaments/api/${id}/summary`, { cookie: spare });
  for (const p of [...VIEWS.slice(1), `/tournaments/api/${tid[0]}/summary`]) await toNode('লগইন ছাড়া', p, {});

  // ---- মেয়াদ বাড়ে ----
  const expiry = async (id) => Number((await pool.query("SELECT EXTRACT(EPOCH FROM expire AT TIME ZONE current_setting('TimeZone') - NOW()) AS s FROM user_sessions WHERE sid = $1", [id])).rows[0].s);
  ok(Math.abs(await expiry(sid) - 30 * 86400) < 120, 'সেশনের মেয়াদ ৩০ দিন হয়নি');

  // ---- অস্বাভাবিক: Rust সরে দাঁড়ায় ----
  for (const p of PRIVATE) {
    const anon = await toNode('লগইন ছাড়া', p, {}); ok(anon.status === 302 && anon.headers.location === '/login', `লগইন ছাড়া ${p}: ${anon.status}`);
    ok(!(await toNode('জাল সই', p, { cookie: cookieOf(sid, 'wrong-secret') })).body.includes('1234.50'), `জাল সইয়ে তথ্য ${p}`);
    await toNode('অচেনা সেশন', p, { cookie: cookieOf('does-not-exist') });
  }
  const gone = await newSession(user); await pool.query("UPDATE user_sessions SET expire = NOW() - INTERVAL '1 second' WHERE sid = $1", [gone]);
  await toNode('মেয়াদ শেষ', '/coins/balance', { cookie: cookieOf(gone) });
  const revoked = await newSession(user); await get(RUST, '/coins/balance', { cookie: cookieOf(revoked) }); await pool.query('DELETE FROM user_sessions WHERE sid = $1', [revoked]);
  await toNode('বাতিল করা সেশন সাথে সাথে অচল', '/coins/balance', { cookie: cookieOf(revoked) });
  for (const [label, over] of [['ব্যান', { is_banned: true }], ['সেলফ-এক্সক্লুশন', { self_exclude_until: new Date(Date.now() + DAY) }], ['পাসওয়ার্ড বদল বাকি', { must_reset_password: true }], ['মোছা অ্যাকাউন্ট', { deleted_at: new Date() }], ['অ্যাডমিন', { role: 'admin' }]]) {
    const u = await newUser(over); await toNode(label, '/coins/balance', { cookie: cookieOf(await newSession(u)) });
  }
  const demoted = await newUser(); const fake = await newSession({ ...demoted, role: 'staff' }); await toNode('সেশনের ভূমিকা পুরনো', '/coins/balance', { cookie: cookieOf(fake) });
  for (const [label, over] of [['flash বার্তা', { flash: { error: ['x'] } }], ['গেম থেকে ফেরা', { liveLaunchAt: Date.now() }], ['ভাষা এখনো পড়া হয়নি', { langRestored: undefined }], ['এজেন্ট', { agent: { id: 1 } }]]) await toNode(label, '/matches/api/live', { cookie: cookieOf(await newSession(user, over)) });
  await toNode('রিফ্রেশ কুকি, সেশন নেই', '/matches/api/live', { cookie: `livo_rt=${'a'.repeat(64)}` });
  for (const [label, h] of [['Origin', { origin: 'https://evil.example' }], ['q-মান', { 'accept-encoding': 'br;q=0' }]]) await toNode(label, '/matches/api/live', h);
  await toNode('query', '/matches/api/live?x=1', {}); await toNode('শেষে স্ল্যাশ', '/coins/balance/', { cookie });

  // ---- ব্যালেন্স বদলালে Node সেশন হালনাগাদ করে, তারপর আবার Rust ----
  await pool.query('UPDATE users SET coins = 999.25 WHERE id = $1', [user.id]);
  ok((await toNode('ব্যালেন্স বদলেছে', '/profile/api/balance', { cookie })).body.includes('999.25'), 'নতুন ব্যালেন্স আসেনি');
  ok((await compare('হালনাগাদের পর', '/profile/api/balance', { cookie })).body.includes('999.25'), 'পুরনো ব্যালেন্স');

  // ---- অ্যাডমিনের সুইচ ----
  const wait = () => new Promise((res) => setTimeout(res, 5500));
  await pool.query("UPDATE feature_flags SET enabled = false WHERE key = 'sports'"); await wait();
  await toNode('স্পোর্টস বন্ধ', '/matches/api/live', {}); await compare('অন্য রুট চলে', '/api/ticker/active', {});
  await pool.query("UPDATE feature_flags SET enabled = true WHERE key = 'sports'");
  await pool.query("INSERT INTO site_settings (key, value) VALUES ('maintenance_mode', 'true') ON CONFLICT (key) DO UPDATE SET value = 'true'"); await wait();
  await toNode('রক্ষণাবেক্ষণ', '/api/ticker/active', {});
  await pool.query("UPDATE site_settings SET value = 'false' WHERE key = 'maintenance_mode'"); await wait();
  // Node সেটিং ৩০ সেকেন্ড পর্যন্ত ধরে রাখে (services/settings.js); পরের পরীক্ষা যেন স্বাভাবিক সার্ভার পায়
  let open = false; for (let i = 0; i < 45 && !open; i++) { open = (await get(NODE, '/login', { ip: '198.51.100.201', 'x-forwarded-for': '198.51.100.201' })).status === 200; if (!open) await new Promise((res) => setTimeout(res, 1000)); }
  ok(open, 'রক্ষণাবেক্ষণ বন্ধের পরও Node খোলেনি');

  // ---- সীমা: মিনিটে ৬০-এর পর Node ----
  const ip = '198.51.100.200'; let served = 0; for (let i = 0; i < 65; i++) served += (await get(RUST, '/matches/api/live', { ip, 'x-forwarded-for': ip })).rust ? 1 : 0;
  ok(served === 60, `সীমার আগে Rust ${served} বার দিয়েছে, ৬০ হওয়ার কথা`);
})().catch((e) => failures.push(e.stack)).finally(async () => {
  await pool.query('DELETE FROM matches WHERE title = $1 OR team_a = $2', [TAG, 'A "q" <b>']).catch(() => {});
  await pool.query("DELETE FROM announcements WHERE title_bn = 't'").catch(() => {});
  await pool.query("UPDATE feature_flags SET enabled = true WHERE key = 'sports'").catch(() => {});
  await pool.query("DELETE FROM site_settings WHERE key = 'maintenance_mode'").catch(() => {});
  await pool.query('DELETE FROM tournaments WHERE name = $1', [TAG]).catch(() => {});
  await pool.query('DELETE FROM users WHERE id = ANY($1)', [extra]).catch(() => {});
  await pool.query('DELETE FROM chat_messages WHERE message = $1', [TAG]).catch(() => {});
  await pool.query('DELETE FROM user_sessions').catch(() => {}); await pool.query('DELETE FROM users WHERE username LIKE $1', [`${TAG}%`]).catch(() => {});
  await pool.end();
  console.log(`শুধু-পড়া রুট: ${checks}টা যাচাই, অমিল ${failures.length}`); failures.slice(0, 20).forEach((f) => console.error(`✗ ${f}`));
  process.exit(failures.length ? 1 : 0);
});
