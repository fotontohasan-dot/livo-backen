// প্রতিটা ইউজার-রুটে আসল হ্যান্ডলারসহ দুই ইউজার: A-র নামে user_id থাকা প্রতিটা টেবিলে একই id-র একটা করে সারি বসে,
// তারপর B প্রতিটা রুটে (পাথ, query ও body-তে) সেই id পাঠায়। A-র কোনো চিহ্ন B-র উত্তরে আসবে না, A-র কোনো সারি বদলাবে না।
jest.mock('express-rate-limit', () => { // এক পরিচয় থেকে শত শত অনুরোধ; সীমাগুলোর নিজের টেস্ট আলাদা
  const pass = () => (req, res, next) => next();
  return Object.assign(pass, jest.requireActual('express-rate-limit'), { rateLimit: pass, default: pass });
});
const fs = require('fs');
const path = require('path');
const { routes } = require('../helpers/routeInventory'); // app লোডের আগে
const { pool } = require('../../db');
const { capture, hit, register, makeAgent } = require('../helpers/routeIdentity');
const featureFlags = require('../../services/featureFlags');
const cache = require('../../services/cache');
const { publicName } = require('../../utils/publicName');
const ACCESS = require('../fixtures/routeAccess.json');

jest.setTimeout(240000);
jest.spyOn(featureFlags, 'isEnabled').mockResolvedValue(true);
jest.spyOn(console, 'warn').mockImplementation(() => {});
jest.spyOn(console, 'error').mockImplementation(() => {});

const ID = 900000000 + (process.pid % 1000) * 1000 + Math.floor(Math.random() * 1000);
const MARK = `ZQ${ID}`;
// A-র ব্যালেন্স ও লেনদেনের চেনা মান; পাতায় কমা দিয়েও লেখা হতে পারে
const BALANCE = 7391846; const AMOUNT = 6283185;
const money = (n) => [String(n), n.toLocaleString('en-US'), n.toLocaleString('en-IN'), n.toLocaleString('bn-BD')];
// অন্য কারো পরিচয় দাবি করা header
const SPOOF = Object.fromEntries(['X-User-Id', 'X-User', 'X-Account-Id', 'X-Forwarded-User', 'X-Auth-User', 'X-Agent-Id'].map((h) => [h, String(ID)]));
const RULES = routes.map((r) => ({ ...r, who: (ACCESS[r.key] || '').split(' ')[0] }));
// পরিচয় ছাড়া চলা রুটের মধ্যে যেগুলো সেশন বানায়/ভাঙে (লগইন, রিসেট…) বা যন্ত্রের জন্য, সেগুলোর নিজের টেস্ট আছে
const NOT_HERE = /^\/(login|register|logout|auth|forgot-password|reset-password|verify-email|verify-access|resend-verification|admin|ag|p|wallet-callback|telegram-webhook|api\/telegram|api\/admin|csp-report)(\/|$)/;
const mine = RULES.filter((r) => r.who === 'login' || (r.who === 'public' && !NOT_HERE.test(r.path)));

// রুট ও সার্ভিস যেসব ঘর পড়ে তার সবগুলোতে A-র id/ref
const fields = new Set();
for (const f of fs.readdirSync(path.join(__dirname, '../../routes'))) {
  const src = fs.readFileSync(path.join(__dirname, '../../routes', f), 'utf8');
  for (const m of src.matchAll(/req\.(?:body|query)\.(\w+)/g)) fields.add(m[1]);
  for (const m of src.matchAll(/\{([^{}]*)\}\s*=\s*\(?req\.(?:body|query)/g)) m[1].split(',').forEach((x) => { const n = x.split(/[:=]/)[0].trim(); if (/^\w+$/.test(n)) fields.add(n); });
}
const payload = { user_id: ID, userId: ID };
for (const n of fields) {
  if (/(^|_)ids?$|Ids?$/.test(n)) payload[n] = ID;
  else if (/ref$|tran_id|transfer|token$|_no$|No$/i.test(n)) payload[n] = MARK;
  else if (/amount|stake/i.test(n)) payload[n] = 100;
}

const SPECIAL = { // CHECK বা আলাদা অর্থের ঘর
  payment_requests: { type: 'deposit', status: 'pending', method: 'bkash', amount: AMOUNT, gateway: undefined, gateway_tran_id: undefined },
  coin_transactions: { amount: AMOUNT },
  live_wallet_transfers: { direction: 'in', status: 'success' },
  dbg_transfers: { direction: 'in', status: 'success' },
  ticket_orders: { status: 'reserved' },
  chat_messages: { is_admin: false },
  bot_activity_logs: { risk_level: 'low' },
  fraud_flags: { risk_level: 'low' },
  agent_ledger: { kind: 'user_credit' },
  security_reset_actions: { action: 'pin_reset' }
};
let userTables;

/** user_id থাকা প্রতিটা টেবিলে A-র একটা সারি: id সবখানে একই, লেখার ঘরে MARK। */
async function seedEverywhere(userId) {
  const cols = (await pool.query(`SELECT c.table_name t, c.column_name n, c.data_type d, c.is_nullable = 'NO' req, c.column_default def, c.character_maximum_length len
    FROM information_schema.columns c JOIN information_schema.tables x USING (table_schema, table_name)
    WHERE c.table_schema = 'public' AND x.table_type = 'BASE TABLE' AND c.is_generated = 'NEVER' ORDER BY c.ordinal_position`)).rows;
  const checked = new Set((await pool.query(`SELECT r.relname || '.' || a.attname k FROM pg_constraint c JOIN pg_class r ON r.oid = c.conrelid
    JOIN pg_attribute a ON a.attrelid = r.oid AND a.attnum = ANY(c.conkey) WHERE c.contype = 'c'`)).rows.map((r) => r.k));
  const tables = {};
  for (const c of cols) (tables[c.t] = tables[c.t] || []).push(c);
  userTables = Object.keys(tables).filter((t) => tables[t].some((c) => ['user_id', 'sender_id'].includes(c.n)));
  const valueOf = (t, c) => {
    if (SPECIAL[t] && c.n in SPECIAL[t]) return SPECIAL[t][c.n];
    if (c.n === 'user_id' || c.n === 'sender_id') return userId;
    if (c.n === 'id') return ID;
    if (/^(character varying|text|character)$/.test(c.d)) {
      if (checked.has(`${t}.${c.n}`) || /status|type|kind|category|mode|odd_type|_enc$/.test(c.n)) return c.req && c.def === null ? 'x' : undefined;
      return c.len && c.len < MARK.length ? (c.req ? 'x' : undefined) : MARK;
    }
    if (!c.req || c.def !== null) return /amount|reward|bonus$/.test(c.n) && /numeric|integer/.test(c.d) ? 700 : undefined;
    if (/int|numeric/.test(c.d)) return /_id$/.test(c.n) ? ID : 1;
    if (/timestamp|date/.test(c.d)) return '2099-01-01';
    if (c.d === 'uuid') return '00000000-0000-4000-8000-000000000001';
    if (c.d === 'jsonb') return '{}';
    return c.d === 'boolean' ? false : MARK;
  };
  const db = await pool.connect();
  const failed = [];
  try {
    await db.query("SET session_replication_role = 'replica'"); // FK-র জন্য আলাদা করে মূল সারি লাগে না
    for (const t of userTables) {
      const set = tables[t].map((c) => [c.n, valueOf(t, c)]).filter(([, v]) => v !== undefined);
      try {
        await db.query(`INSERT INTO ${t} (${set.map(([n]) => `"${n}"`).join(',')}) VALUES (${set.map((_, i) => `$${i + 1}`).join(',')})`, set.map(([, v]) => v));
      } catch (e) { failed.push(`${t}: ${e.message}`); }
    }
  } finally { await db.query("SET session_replication_role = 'origin'"); db.release(); }
  return failed;
}

const LOG_ONLY = new Set(['api_logs', 'activity_logs', 'error_logs', 'login_logs']);
async function rowsOf(userId) {
  const out = {};
  for (const t of userTables.filter((x) => !LOG_ONLY.has(x))) {
    const col = t === 'chat_messages' ? 'sender_id' : 'user_id';
    out[t] = (await pool.query(`SELECT to_jsonb(x) j FROM ${t} x WHERE ${col} = $1 ORDER BY x::text`, [userId])).rows.map((r) => r.j);
  }
  out.users = (await pool.query('SELECT to_jsonb(u) j FROM users u WHERE id = $1', [userId])).rows.map((r) => r.j);
  return out;
}
const diff = (a, b) => Object.keys(a).filter((t) => JSON.stringify(a[t]) !== JSON.stringify(b[t]))
  .map((t) => `${t}: ${JSON.stringify(a[t]).slice(0, 200)} → ${JSON.stringify(b[t]).slice(0, 200)}`);

let A; let B; let secrets; let before;
beforeAll(async () => {
  const a = await register('owna');
  await pool.query('UPDATE users SET email = $2, full_name = $3, coins = $4, total_points = 2000000000 WHERE id = $1', [a.id, `${MARK}@example.com`.toLowerCase(), MARK, BALANCE]);
  A = await capture(a.agent, a);
  const b = await register('ownb');
  await pool.query('UPDATE users SET coins = 5000 WHERE id = $1', [b.id]);
  B = await capture(b.agent, b);
  expect(await seedEverywhere(a.id)).toEqual([]);
  await pool.query("INSERT INTO tournaments (id, name, status) VALUES ($1, 'T', 'upcoming')", [ID]);
  await pool.query('UPDATE tournament_participants SET tournament_id = $1 WHERE user_id = $2', [ID, a.id]);
  await cache.del('leaderboard:top50'); // A সবার উপরে, তাই লিডারবোর্ড ও টুর্নামেন্টের পাতায় অবশ্যই আছে
  secrets = [MARK, MARK.toLowerCase(), a.username, a.phone, ...money(BALANCE), ...money(AMOUNT)];
  Object.keys(SPOOF).forEach((h) => { SPOOF[h] = String(a.id); });
  before = await rowsOf(a.id);
});
afterAll(async () => {
  const db = await pool.connect();
  await db.query("SET session_replication_role = 'replica'");
  for (const t of userTables) await db.query(`DELETE FROM ${t} WHERE ${t === 'chat_messages' ? 'sender_id' : 'user_id'} = ANY($1::int[])`, [[A.id, B.id]]);
  await db.query('DELETE FROM tournaments WHERE id = $1', [ID]);
  await db.query('DELETE FROM users WHERE id = ANY($1::int[])', [[A.id, B.id]]);
  await db.query("SET session_replication_role = 'origin'");
  db.release();
});

const textOf = (res) => `${res.text || ''} ${JSON.stringify(res.headers)}`;
const send = (who, r, id = ID, ref = MARK) => hit(who, r, {
  vars: { '*': String(id), ref, transferNo: ref, code: ref, token: ref }, query: payload, body: payload, headers: SPOOF
});
// B-র নিজের পাঠানো MARK ফেরত দেখালে (খোঁজার ঘর, রিডাইরেক্ট) সেটা ফাঁস নয়
const withoutEcho = (text) => text.replace(new RegExp(`[?&"'=/\\s][^"'\\s<>]*${MARK}[^"'\\s<>]*`, 'gi'), (m) => (/[?&=/]/.test(m) ? ' ' : m));

test('তুলনা: A নিজের জিনিস দেখতে পায়, তাই চিহ্নগুলো সত্যিই পেজে আসে', async () => {
  const seen = []; let sawBalance = 0; let sawAmount = 0;
  for (const r of mine.filter((x) => x.method === 'GET' && x.who === 'login')) {
    const res = await send(A, r);
    const body = withoutEcho(textOf(res));
    if (body.includes(MARK)) seen.push(r.key);
    if (money(BALANCE).some((v) => body.includes(v))) sawBalance++;
    if (money(AMOUNT).some((v) => body.includes(v))) sawAmount++;
  }
  expect(seen.length).toBeGreaterThan(8);
  expect(sawBalance).toBeGreaterThan(3);
  expect(sawAmount).toBeGreaterThan(0);
  before = await rowsOf(A.id); // নিজে দেখলে is_read, claim ইত্যাদি বদলাতে পারে
});

test('B প্রতিটা GET রুটে A-র id পাঠায়: A-র কোনো তথ্য আসে না', async () => {
  const leaks = []; const loggedOut = [];
  for (const r of mine.filter((x) => x.method === 'GET')) {
    const res = await send(B, r);
    const body = withoutEcho(textOf(res));
    for (const s of secrets) if (body.includes(s)) leaks.push(`${r.key}: ${s === MARK ? 'MARK' : s}`);
    if (r.who === 'login' && /^\/login/.test(res.headers.location || '')) loggedOut.push(r.key);
  }
  expect(leaks).toEqual([]);
  expect(loggedOut).toEqual([]); // সব অনুরোধ লগইন করা অবস্থাতেই গেছে
  expect(diff(before, await rowsOf(A.id))).toEqual([]);
});

test('লিডারবোর্ড ও টুর্নামেন্ট: অন্যের নাম ঢাকা, নিজেরটা পুরো', async () => {
  for (const [method, path] of [['GET', '/leaderboard'], ['GET', '/tournaments/:id']]) {
    const other = await send(B, { method, path });
    expect(other.text).toContain(publicName(A.username));
    expect(other.text).not.toContain(A.username);
    expect((await send(A, { method, path })).text).toContain(A.username);
  }
});

test('B প্রতিটা বদলানোর রুটে A-র id পাঠায়: A-র একটা সারিও বদলায় না, তথ্যও আসে না', async () => {
  const bad = []; const loggedOut = [];
  const writes = mine.filter((x) => x.method !== 'GET');
  expect(writes.length).toBeGreaterThan(50);
  for (const r of writes) {
    const res = await send(B, r);
    const body = withoutEcho(textOf(res));
    for (const s of secrets) if (body.includes(s)) bad.push(`${r.key} দেখায় ${s}`);
    const now = await rowsOf(A.id);
    const changed = diff(before, now);
    if (changed.length) { bad.push(`${r.key} বদলায় ${changed.join(' | ')}`); before = now; }
    if (r.who === 'login' && /^\/login/.test(res.headers.location || '')) loggedOut.push(r.key);
  }
  expect(bad).toEqual([]);
  expect(loggedOut).toEqual([]);
});

test('তুলনা: একই অনুরোধগুলো A নিজে পাঠালে তার সারি বদলায়, তাই আগের টেস্টে অনুরোধগুলো অকেজো ছিল না', async () => {
  const worked = new Set();
  let prev = await rowsOf(A.id);
  for (const r of mine.filter((x) => x.method !== 'GET' && x.path.includes(':'))) {
    await send(A, r);
    const now = await rowsOf(A.id);
    if (diff(prev, now).length) worked.add(r.key);
    prev = now;
  }
  expect([...worked]).toEqual(expect.arrayContaining([
    'POST /payment/deposit/:id/cancel', 'POST /profile/delete-bank-card/:id', 'POST /profile/vip/scratch/:id', 'POST /profile/streak/claim/:id',
    'POST /profile/freebet/claim/:id', 'POST /profile/devices/:id/logout', 'POST /tickets/checkout/:ref/pay'
  ]));
});

const VIEWS = ['users', 'create', 'link', 'history', 'ledger', 'summary']; // routes/agentPortal.js-এর PANEL_VIEWS
test('এজেন্ট Y নিজের প্যানেল থেকে এজেন্ট X-এর ইউজারকে দেখতে বা বদলাতে পারে না', async () => {
  const [X, Y] = [await makeAgent(), await makeAgent()];
  const c = await register('ownc');
  await pool.query('UPDATE users SET agent_id = $2, coins = 900 WHERE id = $1', [c.id, X.agentId]);
  await pool.query('UPDATE agents SET balance = 5000 WHERE id = ANY($1::int[])', [[X.agentId, Y.agentId]]);
  const state = async () => (await pool.query(`SELECT to_jsonb(u) u, (SELECT balance FROM agents WHERE id = $2) x, (SELECT balance FROM agents WHERE id = $3) y
    FROM users u WHERE id = $1`, [c.id, X.agentId, Y.agentId])).rows[0];
  const was = await state();
  const own = RULES.filter((r) => r.who === 'agent' && r.path.includes(':uid'));
  expect(own.length).toBeGreaterThanOrEqual(6);
  const vars = (code) => ({ vars: { code, uid: String(c.id) }, body: { amount: 10, password: 'NewPass#2026z', confirmPassword: 'NewPass#2026z', confirm: 'yes', block: '1' } });
  for (const r of own) {
    const res = await hit(Y, r, vars(Y.code));
    expect(res.text || '').not.toContain(c.username);
    expect(await state()).toEqual(was);
  }
  const page = own.find((r) => r.method === 'GET');
  expect((await hit(X, page, vars(X.code))).text).toContain(c.username); // তুলনা: নিজের এজেন্ট পারে

  // প্যানেলের সব তালিকায়ও না; X-এর লিংকের কোড বা header-এ X-এর id দিলেও না
  await pool.query('UPDATE users SET coins = $2 WHERE id = $1', [c.id, BALANCE]);
  const panel = RULES.find((r) => r.key === 'GET /ag/:code/panel');
  let xSaw = 0;
  for (const view of [undefined, ...VIEWS]) {
    for (const code of [Y.code, X.code]) {
      const res = await hit(Y, panel, { vars: { code }, query: { view, user_id: c.id, agent_id: X.agentId, q: c.username.slice(0, 4) }, headers: { 'X-Agent-Id': String(X.agentId) } });
      for (const s of [c.username, ...money(BALANCE)]) expect([view, code === X.code, (res.text || '').includes(s)]).toEqual([view, code === X.code, false]);
    }
    if ((await hit(X, panel, { vars: { code: X.code }, query: { view } })).text.includes(c.username)) xSaw++;
  }
  expect(xSaw).toBeGreaterThan(0);
});
