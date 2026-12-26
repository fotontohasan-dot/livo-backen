// tests/parity/pages.js
// Rust-এ বানানো পাতা (server-rs/src/pages.rs) আর Node-এর পাতার HTML ও হেডার হুবহু এক কি না; শুধু nonce আলাদা।
const http = require('http');
const zlib = require('zlib');
const { RUST, NODE, SITE, TAG, q, ok, newUser, shape, finish } = require('./twins');

function get(base, path, { cookie, headers = {} } = {}) {
  return new Promise((resolve, reject) => {
    http.get({ host: base.hostname, port: base.port, path, agent: false, headers: { host: SITE.host, accept: 'text/html', 'user-agent': 'Mozilla/5.0 (Linux; Android 14) Chrome/126', 'x-forwarded-proto': SITE.protocol === 'https:' ? 'https' : 'http', 'x-forwarded-for': '198.51.100.31', ...(cookie ? { cookie } : {}), ...headers } }, (res) => {
      const c = []; res.on('data', (d) => c.push(d));
      res.on('end', () => {
        const raw = Buffer.concat(c); const e = res.headers['content-encoding']; const names = res.rawHeaders.filter((_, i) => i % 2 === 0).map((n) => n.toLowerCase());
        // Rust চালু নীতিটা আগে লেখে, Node পরে
        const [on, report] = ['content-security-policy', 'content-security-policy-report-only'].map((n) => names.indexOf(n));
        resolve({ status: res.statusCode, headers: res.headers, body: (e === 'br' ? zlib.brotliDecompressSync(raw) : e === 'gzip' ? zlib.gunzipSync(raw) : raw).toString(), rust: on !== -1 && (report === -1 || on < report) });
      });
    }).on('error', reject);
  });
}
const nonceOf = (r) => (/'nonce-([^']+)'/.exec(r.headers['content-security-policy'] || '') || [])[1];
const plain = (r) => { const n = nonceOf(r); return n ? r.body.split(n).join('NONCE').split(n.replace(/\+/g, '&#43;')).join('NONCE') : r.body; };
const csp = (r) => ['content-security-policy', 'content-security-policy-report-only'].map((h) => String(r.headers[h]).split(nonceOf(r)).join('NONCE')).join('\n');
/** প্রথম অমিলের চারপাশ */
const differ = (a, b) => { let i = 0; while (i < a.length && a[i] === b[i]) i++; return `${i}: …${a.slice(Math.max(0, i - 60), i + 90)}… ≠ …${b.slice(Math.max(0, i - 60), i + 90)}…`; };
async function compare(label, path, opt = {}, byRust = true) {
  const [a, b] = [await get(RUST, path, opt), await get(NODE, path, opt)]; const [x, y] = [plain(a), plain(b)];
  ok(a.rust === byRust, `${label} ${path}: উত্তর দিয়েছে ${a.rust ? 'Rust' : 'Node'} (${a.status})`);
  ok(a.status === b.status && x === y, `${label} ${path}: ${a.status}/${b.status} ${differ(x, y)}`);
  ok(shape(a) === shape(b), `${label} ${path}: হেডার\n  Rust ${shape(a)}\n  Node ${shape(b)}`);
  ok(csp(a) === csp(b), `${label} ${path}: নীতি\n  Rust ${csp(a)}\n  Node ${csp(b)}`);
  return a;
}

let seed = 20261226; const rnd = (n) => { seed = (Math.imul(seed, 1103515245) + 12345) >>> 0; return Math.floor((seed / 2 ** 32) * n); };
const pick = (a) => a[rnd(a.length)]; const money = (max) => (rnd(max * 100) / 100).toFixed(2);

const OPEN = ['/privacy', '/terms', '/rules', '/promotions', '/extra/faq', '/help-center', '/sports', '/sports/football', '/sports/tennis', '/sports/cricket', '/matches', '/matches/worldcup', '/matches/cricket', '/matches/tennis', '/matches/football', '/news', '/leaderboard', '/tournaments'];
const MINE = ['/extra/promotion', '/my-bets', '/chat', '/profile/chat', '/profile/feedback', '/profile/support', '/profile/claim-center', '/notifications', '/coins', '/coins/history', '/profile/transactions', '/profile/account-record', '/profile/cards', '/profile', '/profile/responsible'];
const all = [...OPEN, ...MINE];

async function fill(u, i) {
  for (let k = 0; k < i * 9; k++) await q("INSERT INTO coin_transactions (user_id, amount, type, description, created_at) VALUES ($1,$2,$3,$4,NOW() - $5 * INTERVAL '7213.219 seconds')", [u.id, pick(['-', '']) + money(rnd(2) ? 90000 : 20), pick(['bet', 'win', 'deposit', 'withdraw_request', 'feedback', 'bonus', 'weird']), pick([null, 'A "q" <b>', 'বেট: ম্যাচ', '']), k]);
  for (let k = 0; k < i * 3; k++) await q("INSERT INTO notifications (user_id, title, message, type, category, is_read, created_at) VALUES ($1,$2,$3,$4,'general',true,NOW() - $5 * INTERVAL '3 hours')", [u.id, pick(['শিরোনাম', '<i>x</i>', '']), 'বার্তা & "লেখা"', pick(['info', 'success', 'warning', null]), k]);
  for (let k = 0; k < i; k++) await q("INSERT INTO bank_cards (user_id, bank_name, account_number, holder_name, wallet_kind, created_at) VALUES ($1,$2,$3,'x',$4,NOW() - $5 * INTERVAL '1 hour')", [u.id, pick(['bKash', 'Nagad', 'USDT (TRC20)', 'Rocket']), `0171234567${k}`, pick(['ewallet', 'crypto']), k]);
}

(async () => {
  for (const [lang, headers] of [['bn', {}], ['en', { cookie: 'lang=en' }]]) for (const p of OPEN) await compare(`অতিথি ${lang}`, p, { headers });
  await compare('অ্যাপ', '/promotions', { headers: { 'user-agent': 'Mozilla/5.0 Bet420App/12' } });
  await compare('চাপা', '/rules', { headers: { 'accept-encoding': 'gzip, br' } });

  const [a, b] = [await newUser({ username: `${TAG}news` }), await newUser()]; await q("UPDATE users SET username = 'ab1' WHERE id = $1", [b.id]);
  for (let i = 0; i < 5; i++) await q("INSERT INTO news (title, content, image_url, sport, views, author_id, created_at) VALUES ($1,$2,$3,$4,$5,$6,NOW() - $7 * INTERVAL '30 hours')", [TAG, pick(['<script>x</script>', 'লম্বা লেখা '.repeat(40), 'ছোট']), pick([null, 'https://img.example.com/a.png', '/x.png']), pick(['cricket', 'football', null]), rnd(99999), pick([null, a.id, b.id]), i]);
  const tid = []; for (let i = 0; i < 5; i++) tid.push((await q("INSERT INTO tournaments (name, sport, description, entry_fee, prize_pool, max_participants, start_date, end_date, status, created_at) VALUES ($1,$2,$3,$4,$5,$6,NOW() - INTERVAL '1 day',$7,$8,NOW() - $9 * INTERVAL '1 hour') RETURNING id", [TAG, pick(['cricket', null, 'football']), pick([null, 'A <b>']), pick([0, 50, 1000]), rnd(1e6), pick([null, 10, 100]), pick([null, new Date(Date.now() + 9e8)]), pick(['upcoming', 'live', 'finished', null]), i])).rows[0].id);
  const people = [];
  for (let i = 0; i < 8; i++) {
    const u = await newUser({ coins: pick(['0', '1234567.89', '50.5']), total_points: 9e5 + rnd(1e5), vip_level: rnd(5), full_name: pick([null, 'নাম <b>', 'Rahim']), email: `${TAG}${i}@x.test`, avatar: pick([null, '/a.png']), email_verified: rnd(2) === 1, kyc_status: pick([null, 'approved', 'pending']), daily_deposit_limit: pick([null, 500]), referral_code: `${TAG}${i}`.toUpperCase().slice(0, 18) }, i % 2 ? { lang: 'en' } : {});
    await fill(u, i); people.push(u);
    for (let k = 0; k < i; k++) await q("INSERT INTO bets (user_id, stake, odd, status) VALUES ($1,10,2,$2)", [u.id, pick(['won', 'lost', 'void'])]);
    for (const t of tid) if (rnd(2)) await q('INSERT INTO tournament_participants (tournament_id, user_id, points, final_rank, prize_awarded) VALUES ($1,$2,$3,$4,$5)', [t, u.id, rnd(1000), pick([null, 1, 2]), pick([null, 100])]);
  }
  await q("INSERT INTO announcements (type, title_bn, title_en, message_bn, message_en, active, starts_at, expires_at, target_type, target_role, target_user_id) VALUES ('popup',$1,'T','বার্তা <b>','msg',true,NOW() - INTERVAL '1 hour',NULL,'all',NULL,NULL), ('inapp',$1,NULL,'ভেতরে',NULL,true,NOW() - INTERVAL '2 hours',NOW() + INTERVAL '1 day','role','user',NULL), ('scrolling',$1,NULL,'নিজের','mine',true,NOW() - INTERVAL '3 hours',NULL,'user',NULL,$2)", [TAG, people[1].id]);
  await new Promise((r) => setTimeout(r, 61000)); // Node-এর তালিকার ক্যাশ (লিডারবোর্ড, ছবির ঠিকানা) শেষ হওয়া
  for (const p of ['/news', '/tournaments', '/leaderboard', '/rules']) await compare('তথ্যসহ অতিথি', p);
  for (const [i, u] of people.entries()) {
    for (const p of [...(i < 2 ? all : MINE), '/leaderboard', '/tournaments', ...tid.map((t) => `/tournaments/${t}`)]) await compare(`ইউজার ${i}`, p, { cookie: u.cookie });
  }

  // ---- Rust সরে দাঁড়ায় ----
  const u = people[0];
  for (const p of MINE) await compare('লগইন ছাড়া', p, {}, false);
  await q("INSERT INTO notifications (user_id, title, message, is_read) VALUES ($1,'t','m',false)", [u.id]);
  const first = await get(RUST, '/notifications', { cookie: u.cookie }); ok(!first.rust, 'অপঠিত বার্তা থাকলে Node'); await compare('পড়ার পর', '/notifications', { cookie: u.cookie });
  for (const p of ['/tournaments/0', '/tournaments/abc', '/tournaments/2147483647', '/rules/', '/news?sport=cricket']) await compare('অন্য রূপ', p, { headers: { 'x-forwarded-for': '198.51.100.32' } }, false);
})().then(() => undefined, (e) => e).then(finish('পাতা', async () => {
  await q("DELETE FROM users WHERE username = 'ab1'"); await q('DELETE FROM news WHERE title = $1', [TAG]); await q('DELETE FROM tournaments WHERE name = $1', [TAG]); await q('DELETE FROM announcements WHERE title_bn = $1', [TAG]);
}));
