// tests/parity/deskTools.js
// ADMIN_ACTION: যে কাজ Node খাতায় লিখত না, Rust লেখে; তাই মেলানোয় বাদ (tests/e2e/zyAttacks.spec.js দেখে)
// একই কাজ একবার Rust-এ, একবার Node-এ, একই রকম দুটো সারির উপর; তারপর উত্তর, বার্তা, সারি, খাতা ও অডিট মেলানো (desk.js, cash.js)
const { RUST, NODE, SITE, TAG, CSRF, q, ok, send, newUser, shape } = require('./twins'); const { newAdmin } = require('./admins');
const J = JSON.stringify; const wait = (ms) => new Promise((r) => setTimeout(r, ms)); const rows = async (s, p) => (await q(s, p)).rows; const one = async (s, p) => (await rows(s, p))[0]; const run = Date.now() % 200; let ip = 0;
const UA = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/120.0'; const back = `${SITE.origin}/admin/users?page=2`;
const post = (base, a, path, body, opt = {}) => send(base, 'POST', path, { cookie: a.cookie, type: opt.json ? 'application/json' : 'application/x-www-form-urlencoded', body: opt.json ? J(body) : new URLSearchParams([['_csrf', CSRF], ...(Array.isArray(body) ? body : Object.entries(body || {}))]).toString(), headers: { origin: SITE.origin, accept: opt.json ? 'application/json' : 'text/html,application/xhtml+xml', 'user-agent': UA, referer: opt.referer === undefined ? back : opt.referer, 'x-forwarded-for': `10.81.${run}.${1 + (ip % 250)}`, ...(opt.json ? { 'x-csrf-token': CSRF } : {}), ...(opt.headers || {}) } });
const clock = (v) => (typeof v === 'string' && /^\d{4}-\d\d-\d\d[T ]\d\d:/.test(v) && Math.abs(Date.now() - new Date(/[zZ+]/.test(v.slice(10)) ? v : `${v}Z`)) < 120000 ? 'এখন' : v);
/** দুই পাশের নিজস্ব নাম ও সংখ্যা একই চিহ্নে */
const hide = (s, tokens) => tokens.filter(([a]) => a !== null && a !== undefined).sort((a, b) => String(b[0]).length - String(a[0]).length).reduce((t, [a, b]) => t.replace(new RegExp(`(?<![0-9A-Za-z.])${String(a).replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}(?!\\.?[0-9A-Za-z])`, 'g'), b), s);
const kit = { admins: null }; const sides = [['a', RUST], ['b', NODE]]; const tidy = []; const seen = new Set();
/**
 * make(side) → { id, tokens }: কাজের আগের সারি; look(ctx) → কাজের পরের অবস্থা
 */
/** Node অডিটগুলো একসাথে পাঠায়, তাই ক্রম বদলাতে পারে */
const same = (k, s) => (k === 'audit' ? s.split('},{"actor_type"').map((p) => p.replace(/^\[\{"actor_type"|\}\]$/g, '')).sort().join('|') : s);
/** পাতার প্রতিবার-বদলানো চিহ্ন বাদে */
const page = (g) => hide((g.shown || g.r.body).replace(/nonce="[^"]+"/g, 'nonce').replace(/( data-reltime>)[^<]*/g, '$1'), g.tokens);
const apart = (a, b) => { let i = 0; while (i < a.length && a[i] === b[i]) i++; return `…${a.slice(Math.max(0, i - 80), i + 120)} ≠ …${b.slice(Math.max(0, i - 80), i + 120)}`; };
async function pair(label, path, { make = async () => ({}), body = {}, look = async () => null, opt = {}, rust = true, who = kit.admins, quiet = false, before = null, mask = null, secret = false, soft = null } = {}) {
  const got = []; ip++;
  for (const [i, [side, base]] of sides.entries()) {
    const a = who[i]; if (before) await before(a); const c = { side, ...(await make(side)) }; const mark = (await one('SELECT COALESCE(MAX(id),0)::int AS n FROM admin_logs')).n; const am = (await one('SELECT COALESCE(MAX(id),0)::int AS n FROM audit_logs')).n; const cm = (await one('SELECT COALESCE(MAX(id),0)::int AS n FROM activity_logs')).n;
    const r = await post(base, a, typeof path === 'function' ? path(c) : path, typeof body === 'function' ? body(c) : body, opt); const tokens = [[c.id, 'ID'], [a.id, 'ADM'], [a.name, 'NAME'], ...(c.tokens || [])];
    const state = await look(c); tokens.push([c.made, 'NEW'], ...(c.more || [])); const flash = (await one("SELECT sess->'flash' AS f FROM user_sessions WHERE sid = $1", [a.sid])); await q("UPDATE user_sessions SET sess = jsonb_set(sess::jsonb, '{flash}', '{}')::json WHERE sid = $1", [a.sid]);
    got.push({ r, c, a, tokens, mark, am, cm, state, flash: flash && flash.f && Object.keys(flash.f).length ? flash.f : null });
  }
  await wait(quiet ? 0 : 350);
  for (const g of got) {
    g.logs = await rows('SELECT admin_username, action_type, details, ip_address FROM admin_logs WHERE id > $1 AND admin_id = $2 AND action_type <> $$ADMIN_ACTION$$ ORDER BY id', [g.mark, g.a.id]); g.audit = await rows("SELECT actor_type, actor_username, action, category, status, risk_level, details, ip_address, device_name, browser, os, location, request_id IS NOT NULL AS rid FROM audit_logs WHERE id > $1 AND actor_id = $2 ORDER BY id", [g.am, g.a.id]);
  }
  const text = (g, v) => { const t = hide(J(v, (k, x) => clock(x)) ?? 'null', g.tokens); return soft ? t.replace(soft, '#') : t; }; const [x, y] = got; if (secret) { ok(/no-store/.test(x.r.headers['cache-control']), `${label}: গোপন মান ক্যাশ হতে পারে`); for (const g of got) delete g.r.headers['cache-control']; } if (mask) for (const g of got) g.shown = g.r.body.replace(mask, 'গোপন');
  ok((x.r.rust || (!process.env.STRICT && !(rust))), `${label}: উত্তর দিয়েছে ${x.r.rust ? 'Rust' : 'Node'} ${x.r.status} ${x.r.headers.location || x.r.body.slice(0, 120)}`); ok(x.r.status === y.r.status && page(x) === page(y), `${label}: ${x.r.status} ≠ ${y.r.status} ${apart(page(x), page(y))}`);
  const heads = (g) => shape({ ...g.r, headers: { ...g.r.headers, ...(g.r.headers.location ? { location: hide(g.r.headers.location, g.tokens) } : {}) } }); /* আইডি শুধু ঠিকানায় থাকে; সীমার 600 বা 900 আইডি নয় */ ok(heads(x) === heads(y), `${label}: হেডার\n  ${shape(x.r)}\n  ${shape(y.r)}`);
  for (const k of ['state', 'flash', 'logs', 'audit']) ok(same(k, text(x, x[k])) === same(k, text(y, y[k])), `${label} ${k}:\n  Rust ${text(x, x[k])}\n  Node ${text(y, y[k])}`);
  for (const g of got) for (const l of g.logs) seen.add(l.action_type); tidy.push(got); return got;
}
const row = (table, cols = '*') => async (c) => one(`SELECT to_jsonb(t) - 'id' AS r FROM (SELECT ${cols} FROM ${table} WHERE id = $1) t`, [c.id]).then((x) => (x ? x.r : null));
const last = (table) => async (c) => one(`SELECT id, to_jsonb(t) - 'id' AS r FROM (SELECT * FROM ${table} ORDER BY id DESC LIMIT 1) t`).then((x) => { if (x) c.made = x.id; return x ? x.r : null; });
const total = (table) => async () => one(`SELECT COUNT(*)::int AS n FROM ${table}`);
const insert = (sql, args = () => []) => async (side) => ({ id: (await one(`${sql} RETURNING id`, args(side))).id });

let raised = false; // ফাঁকা ডাটাবেসে অ্যাডমিনের id ১, ২ হলে মেলানোর সময় সব ১, ২-ই বদলে যায়
const adminPair = async (over, sess) => { if (!raised) { raised = true; await raise(['users'], 950000); } const out = [await newAdmin(over, sess), await newAdmin(over, sess)]; for (const a of out) a.name = (await one('SELECT username FROM users WHERE id = $1', [a.id])).username; return out; };
/** ছোট id (১০, ৮১ ...) অন্য লেখার সাথে গুলিয়ে যায়, তাই ক্রম বড় সংখ্যা থেকে; পেছায় না, নইলে মোছা ইউজারের id ও পুরনো খাতা আবার জোড়া লাগে */
const raise = async (tables, base = 700000) => { for (const [i, t] of tables.entries()) { const s = (await one("SELECT pg_get_serial_sequence($1, 'id') AS s", [t])).s; await q(`SELECT setval('${s}', GREATEST((SELECT last_value FROM ${s}), (SELECT COALESCE(MAX(id), 0) FROM ${t}), ${base + i * 20000}))`); } };
const member = async (over) => { const u = await newUser(typeof over === 'object' ? over : {}); const r = await one('SELECT username, phone FROM users WHERE id = $1', [u.id]); return { id: u.id, sid: u.sid, tokens: [[r.username, 'USER'], [r.phone, 'OLD']] }; };
/** একটু পরে ব্যাচে লেখা কাজের খাতা (activity_logs) */
async function ledger() {
  await wait(3500); for (const g of tidy) { const [x, y] = await Promise.all(g.map(async (s) => hide(J(await rows('SELECT username, action_type, details, ip_address FROM activity_logs WHERE id > $1 AND user_id = $2 AND details = ANY($3::text[]) ORDER BY action_type, details, ip_address', [s.cm, s.a.id, s.logs.map((l) => l.details)])), s.tokens))); ok(x === y || J(x).length > 0 && g[0].logs.length === 0, `কাজের খাতা ${g[0].logs[0] && g[0].logs[0].action_type}:\n  ${x}\n  ${y}`); }
}
module.exports = { J, wait, rows, one, run, post, pair, row, last, total, insert, kit, adminPair, raise, member, ledger, seen };
