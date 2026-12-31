// tests/parity/twins.js
// টাকার রুট মেলানোর সরঞ্জাম (claims.js, bets.js): একই অবস্থার দুই ইউজার, একজন Rust-এ আর একজন Node-এ একই কাজ করে।
//   DATABASE_URL, SESSION_SECRET সার্ভারের সাথে এক; GATEWAY_URL ও NODE_URL চলমান সার্ভার। শুধু পরীক্ষার ডাটাবেসে চালান।
const http = require('http');
const crypto = require('crypto');
const { Pool } = require('pg');

const RUST = new URL(process.env.GATEWAY_URL || 'http://127.0.0.1:4200');
const NODE = new URL(process.env.NODE_URL || 'http://127.0.0.1:4201');
const SITE = new URL(process.env.PUBLIC_APP_URL || 'http://localhost:4200');
const pool = new Pool({ connectionString: process.env.DATABASE_URL, ssl: false, max: 6 });
const q = (sql, p) => pool.query(sql, p);
const TAG = `tw${Date.now().toString(36)}`;
const CSRF = 'ab'.repeat(24);
const TODAY = "(NOW() AT TIME ZONE 'Asia/Dhaka')::date";
let checks = 0; const failures = [];
const ok = (cond, label) => { checks++; if (!cond) failures.push(label); };

/** Rust-এর পাতায় চালু নীতিটা জানানোরটার আগে */
const first = (raw) => { const at = (n) => raw.findIndex((x, i) => i % 2 === 0 && x.toLowerCase() === n); const [on, report] = [at('content-security-policy'), at('content-security-policy-report-only')]; return report !== -1 && on !== -1 && on < report; };
function send(base, method, path, { cookie, body, type, headers = {} } = {}) {
  return new Promise((resolve, reject) => {
    const h = { host: SITE.host, 'x-forwarded-proto': SITE.protocol.slice(0, -1) === 'https' ? 'https' : 'http', 'x-forwarded-for': '198.51.100.9', ...(cookie ? { cookie } : {}), ...(method === 'POST' ? { 'content-length': Buffer.byteLength(body || '') } : {}), ...(type ? { 'content-type': type } : {}), ...headers };
    const req = http.request({ host: base.hostname, port: base.port, method, path, agent: false, headers: h }, (res) => {
      const c = []; res.on('data', (d) => c.push(d)); res.on('end', () => resolve({ status: res.statusCode, headers: res.headers, body: Buffer.concat(c).toString(), rust: first(res.rawHeaders) || res.headers['content-security-policy'] === "default-src 'none'; frame-ancestors 'self'" }));
    });
    req.on('error', reject); req.end(body || undefined);
  });
}
const FORM = 'application/x-www-form-urlencoded';
const claim = (base, u, path, fields = {}, opt = {}) => send(base, 'POST', path, { cookie: u.cookie, body: new URLSearchParams({ _csrf: CSRF, ...fields }).toString(), type: FORM, ...opt, headers: { origin: SITE.origin, accept: 'text/html,application/xhtml+xml', ...(opt.headers || {}) } });

/** নতুন ফোন নম্বর: এলোমেলো জায়গা থেকে পরপর, যাতে এক টেস্টের হাজারো ইউজারে একই নম্বর দুবার না আসে */
let dial = crypto.randomInt(1e8);
const phone = (prefix) => `${prefix}${String((dial = (dial + 1) % 1e8)).padStart(8, '0')}`;

let n = 0;
async function newUser(over = {}, sess = {}) {
  const u = { username: `${TAG}${(n++).toString(36)}`, coins: '100.10', ...over }; const keys = Object.keys(u);
  const row = (await q(`INSERT INTO users (password, phone, ${keys.join(', ')}) VALUES ('x', $1, ${keys.map((_, i) => `$${i + 2}`).join(', ')}) RETURNING id, role, coins::text`, [phone('018'), ...Object.values(u)])).rows[0];
  const sid = crypto.randomBytes(18).toString('base64url'); const ms = 30 * 86400000;
  await q("INSERT INTO user_sessions (sid, sess, expire) VALUES ($1, $2, NOW() + INTERVAL '1 hour')", [sid, JSON.stringify({ cookie: { originalMaxAge: ms, expires: new Date(Date.now() + ms).toISOString(), httpOnly: true, secure: process.env.NODE_ENV === 'production', sameSite: 'lax', path: '/' }, csrfSecret: CSRF, user: { id: row.id, role: row.role, coins: row.coins, username: 'x' }, langRestored: true, lang: 'bn', ...sess })]);
  const sig = crypto.createHmac('sha256', process.env.SESSION_SECRET).update(sid).digest('base64').replace(/=+$/, '');
  return { id: row.id, sid, cookie: `connect.sid=${encodeURIComponent(`s:${sid}.${sig}`)}` };
}

// ইউজারের সাথে জড়ানো সব টেবিল; id আলাদা হবেই, সময় শুধু আছে কি নেই
const TABLES = ['coin_transactions', 'notifications', 'deposit_turnovers', 'wheel_spins', 'daily_rewards', 'user_missions', 'mission_claims', 'user_daily_rewards', 'daily_losses', 'periodic_claims', 'loyalty_ledger', 'user_badges', 'streak_bonuses', 'free_bets', 'social_shares', 'vip_scratch_cards', 'vip_reward_history', 'bets', 'accumulators'];
async function snapshot(u) {
  const out = {};
  for (const t of TABLES) {
    out[t] = (await q(`SELECT to_jsonb(t) AS r FROM ${t} t WHERE user_id = $1 ORDER BY id`, [u.id])).rows.map(({ r }) => Object.fromEntries(Object.entries(r).filter(([k]) => !['id', 'user_id', 'ref_bet_id'].includes(k)).map(([k, v]) => [k, /_at$/.test(k) && v ? 'সময়' : v])));
  }
  out.users = (await q('SELECT coins::text, loyalty_points::text, last_bonus_date IS NOT NULL AS bonus FROM users WHERE id = $1', [u.id])).rows[0];
  const s = (await q("SELECT sess, expire - NOW() > INTERVAL '29 days' AS long FROM user_sessions WHERE sid = $1", [u.sid])).rows[0];
  out.session = { flash: s.sess.flash && Object.keys(s.sess.flash).length ? s.sess.flash : null, coins: s.sess.user.coins, csrf: s.sess.csrfSecret, lang: s.sess.lang, long: s.long };
  return out;
}
const VOLATILE = new Set(['date', 'connection', 'keep-alive', 'content-length', 'transfer-encoding', 'x-request-id', 'ratelimit-remaining', 'ratelimit-reset', 'etag', 'retry-after', 'content-security-policy', 'content-security-policy-report-only']);
const shape = (r) => JSON.stringify(Object.entries(r.headers).filter(([k]) => !VOLATILE.has(k)).map(([k, v]) => [k, k === 'set-cookie' ? v.map((c) => c.replace(/connect\.sid=[^;]+/, 'sid').replace(/Expires=[^;]+/, 'Expires')) : v]).sort());
/** shape()-এর লেখায় hide() দিয়ে নিজস্ব মান ঢাকা; অনুরোধের সীমা (600;w=900) বাদে, নইলে নাম্বারের শেষ ৩ অঙ্ক বা id ৬০০ হলে সীমাটাই ঢেকে যায় */
const hideShape = (text, hide) => JSON.stringify(JSON.parse(text).map(([k, v]) => [k, k.startsWith('ratelimit') ? v : JSON.parse(hide(JSON.stringify(v)))]));

/** setup(u) দিয়ে দুজনকে একই অবস্থায় এনে একই দাবি; times বার পরপর */
async function twins(label, path, { setup = async () => {}, fields, user, sess, times = 2, mask = (x) => x, opt } = {}) {
  const [a, b] = [await newUser(user, sess), await newUser(user, sess)];
  const [ia, ib] = [await setup(a), await setup(b)]; const p = (i) => (typeof path === 'function' ? path(i) : path);
  let last;
  for (let i = 0; i < times; i++) {
    const [ra, rb] = [await claim(RUST, a, p(ia), fields, opt), await claim(NODE, b, p(ib), fields, opt)];
    ok(ra.rust, `${label} #${i}: উত্তর দিয়েছে Node`);
    ok(ra.status === rb.status && mask(ra.body) === mask(rb.body), `${label} #${i}: ${ra.status} ${ra.body.slice(0, 250)} ≠ ${rb.status} ${rb.body.slice(0, 250)}`);
    ok(shape(ra) === shape(rb), `${label} #${i}: হেডার\n  Rust ${shape(ra)}\n  Node ${shape(rb)}`);
    const [sa, sb] = [await snapshot(a), await snapshot(b)];
    for (const k of Object.keys(sa)) ok(mask(JSON.stringify(sa[k])) === mask(JSON.stringify(sb[k])), `${label} #${i} ${k}:\n  Rust ${JSON.stringify(sa[k])}\n  Node ${JSON.stringify(sb[k])}`);
    last = { a: sa, b: sb, ra, rb };
    // পাতা খুললে বার্তা মুছে যায়; পরের দাবির আগে একই অবস্থা
    for (const u of [a, b]) await q("UPDATE user_sessions SET sess = jsonb_set(sess::jsonb, '{flash}', '{}')::json WHERE sid = $1", [u.sid]);
  }
  return { ...last, users: [a, b] };
}
const deposit = (u, amount = 100, at = 'NOW()', status = 'approved') => q(`INSERT INTO payment_requests (user_id, type, method, amount, status, updated_at) VALUES ($1,'deposit','bkash',$2,$3,${at})`, [u.id, amount, status]);
const paidOnce = (label, r, amount) => {
  for (const [who, s] of [['Rust', r.a], ['Node', r.b]]) {
    const sum = s.coin_transactions.reduce((t, x) => t + Number(x.amount), 0);
    ok(s.coin_transactions.length === 1 && Math.abs(Number(s.users.coins) - 100.1 - sum) < 1e-6 && (amount === undefined || sum === amount), `${label} ${who}: একবার ${amount ?? ''} টাকা হওয়ার কথা, হয়েছে ${JSON.stringify(s.coin_transactions)} ব্যালেন্স ${s.users.coins}`);
  }
};
const unpaid = (label, r) => { for (const s of [r.a, r.b]) ok(s.coin_transactions.length === 0 && s.users.coins === '100.10', `${label}: টাকা যোগ হয়েছে`); };
const count = () => checks;
const finish = (title, clean = async () => {}) => async (err) => {
  if (err) failures.push(err.stack);
  const ids = (await q('SELECT id FROM users WHERE username LIKE $1', [`${TAG}%`])).rows.map((r) => r.id);
  for (const t of [...TABLES, 'turnover_events', 'payment_requests', 'bank_cards', 'withdraw_pin_logs', 'tournament_participants', 'live_casino_accounts']) await q(`DELETE FROM ${t} WHERE user_id = ANY($1)`, [ids]).catch((e) => failures.push(`মোছা ${t}: ${e.message}`));
  await q('DELETE FROM referrals WHERE referrer_id = ANY($1) OR referred_id = ANY($1)', [ids]); await q('UPDATE users SET referred_by_id = NULL WHERE referred_by_id = ANY($1)', [ids]); await q('DELETE FROM admin_logs WHERE admin_id = ANY($1)', [ids]);
  const links = await q("SELECT c.conrelid::regclass::text AS t, a.attname AS c FROM pg_constraint c JOIN pg_attribute a ON a.attrelid = c.conrelid AND a.attnum = c.conkey[1] WHERE c.contype = 'f' AND c.confrelid = 'users'::regclass AND c.confdeltype = 'a' AND c.conrelid <> c.confrelid");
  for (const { t, c } of links.rows) await q(`DELETE FROM ${t} WHERE ${c} = ANY($1)`, [ids]).catch(() => {});
  await q("DELETE FROM user_sessions WHERE (sess->'user'->>'id')::int = ANY($1)", [ids]); await q('DELETE FROM users WHERE id = ANY($1)', [ids]).catch((e) => failures.push(`মোছা: ${e.message}`));
  await clean(); await pool.end();
  console.log(`${title}: ${count()}টা যাচাই, অমিল ${failures.length}`); failures.slice(0, Number(process.env.SHOW) || 20).forEach((f) => console.error(`✗ ${f}`));
  process.exit(failures.length ? 1 : 0);
};

module.exports = { RUST, NODE, SITE, TAG, CSRF, TODAY, FORM, q, ok, send, claim, newUser, phone, snapshot, shape, hideShape, twins, deposit, paidOnce, unpaid, finish };
