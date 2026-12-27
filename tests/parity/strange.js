// tests/parity/strange.js
// অদ্ভুত তথ্য: প্রতিটা টেবিলে ফাঁকা ঘর, ইমোজি, অন্য লিপি, উল্টাপাল্টা JSON ও চরম সংখ্যার সারি বসিয়ে প্রতিটা পাতা খোলা হয়।
// Node যেখানে উত্তর দেয় সেখানে Rust ৫০০ দিতে পারে না। ডাটাবেস ভরে যায়, তাই শুধু আলাদা ডাটাবেসে চালান।
const crypto = require('crypto'); const { Pool } = require('pg'); const { RUST, NODE, TAG, q, ok, send, newUser, finish } = require('./twins'); const { newAdmin } = require('./admins');
const table = require('../../server-rs/assets/routes.json'); const J = JSON.stringify; const only = process.env.ONLY; const owner = new Pool({ connectionString: process.env.DATABASE_URL, ssl: false, max: 1 });
const SKIP = new Set(['users', 'user_sessions', 'session', 'rate_limits', 'firewall_bans', 'ip_rules', 'site_settings', 'feature_flags', 'roles', 'agents', 'telegram_settings', 'provider_settings', 'integration_suspend', 'cron_jobs', 'process_heartbeat', 'refresh_tokens', 'device_sessions', 'maintenance_mode']);
const TEXT = [null, 'ক😀é龙 "<b>\\x', '', '  Zé ', '0', 'https://x.test/a.png']; const JSONS = [null, [], { a: [1, null], 'ক': { x: '😀' } }, 5, 'x', { 1: '2.5x', 0: null, z: [1], over: { lay: 'x' } }];
const WORDS = { status: ['pending', 'approved', 'active', 'open', 'won', 'lost', 'settled', 'completed', 'live', 'upcoming', 'failed', 'rejected'], type: ['deposit', 'withdraw', 'bet', 'win', 'match_odds', 'over_under', 'database', 'email'], method: ['bkash', 'nagad', 'zz'], provider: ['scorpio', 'db-live', 'zz😀'], category: ['slots', 'live', 'ক'] };
const TIMES = [null, '2001-02-03 04:05:06', '2026-12-31 23:59:59.999', '2099-01-01']; const NUMS = [null, 0, -1, 7, 2147483, 1];
async function fill(user, agent) {
  const c = await owner.connect(); await c.query('SET session_replication_role = replica');
  const cols = (await c.query("SELECT table_name AS t, column_name AS c, is_nullable = 'YES' AS nul, column_default AS d, data_type AS k, udt_name AS u, character_maximum_length AS max, numeric_precision AS p, numeric_scale AS s, is_identity = 'YES' OR is_generated = 'ALWAYS' AS own FROM information_schema.columns JOIN information_schema.tables USING (table_schema, table_name) WHERE table_schema = 'public' AND table_type = 'BASE TABLE' ORDER BY ordinal_position")).rows;
  const links = (await c.query("SELECT c.conrelid::regclass::text AS t, a.attname AS c, c.confrelid::regclass::text AS to FROM pg_constraint c JOIN pg_attribute a ON a.attrelid = c.conrelid AND a.attnum = c.conkey[1] WHERE c.contype = 'f'")).rows; const checks = (await c.query("SELECT conrelid::regclass::text AS t, conname, pg_get_constraintdef(oid) AS def FROM pg_constraint WHERE contype = 'c'")).rows;
  const tables = [...new Set(cols.map((x) => x.t))].filter((t) => !SKIP.has(t)); const made = {}; const lost = {};
  for (const t of tables) for (let i = 0; i < 12; i++) {
    const row = {}; const mine = cols.filter((x) => x.t === t);
    for (const x of mine) {
      if (x.own || /^nextval/.test(x.d || '')) continue; const l = links.find((k) => k.t === t && k.c === x.c); const at = i % 6; if (at === 0 && x.d && !x.nul) continue;
      if ((l && l.to === 'users') || /^(user_id|earner_id|referrer_id|referred_id|from_user_id)$/.test(x.c)) row[x.c] = at === 0 && x.nul && i > 6 ? null : user; else if ((l && l.to === 'agents') || x.c === 'agent_id') row[x.c] = agent; else if (l) row[x.c] = 1 + (i % 6);
      else if (at === 0 && x.nul) row[x.c] = null; else if (WORDS[x.c]) row[x.c] = WORDS[x.c][i % WORDS[x.c].length]; else if (/json/.test(x.u)) row[x.c] = JSONS[at] === null ? (x.nul ? null : '{}') : J(JSONS[at]);
      else if (/^(int|float|numeric)/.test(x.u)) { let v = NUMS[at]; if (v === null) v = 0; if (x.u === 'int2') v = Math.min(v, 9); if (x.p && x.s !== null && x.u === 'numeric') v = Math.min(v, 10 ** (x.p - x.s) - 1); row[x.c] = v; } else if (/^(timestamp|date)/.test(x.u)) row[x.c] = TIMES[1 + (at % 3)]; else if (x.u === 'bool') row[x.c] = /active|enabled/.test(x.c) ? true : /disabled|hidden|deleted/.test(x.c) ? false : i % 2 === 0; else if (x.u === 'uuid') row[x.c] = crypto.randomUUID(); else if (x.u === 'inet') row[x.c] = '::1'; else if (x.u === 'bytea') row[x.c] = Buffer.from('x'); else if (x.k === 'ARRAY') row[x.c] = [];
      else if (/^(varchar|text|bpchar|citext)/.test(x.u)) { const v = [...(TEXT[at] ?? 'x')].slice(0, Math.max(1, (x.max || 99) - 6)).join(''); row[x.c] = v; }
    }
    for (let go = 0; go < 14; go++) {
      const keys = Object.keys(row); await c.query('BEGIN');
      try { await c.query(keys.length ? `INSERT INTO "${t}" (${keys.map((k) => `"${k}"`).join(', ')}) VALUES (${keys.map((_, j) => `$${j + 1}`).join(', ')})` : `INSERT INTO "${t}" DEFAULT VALUES`, Object.values(row)); await c.query('COMMIT'); made[t] = (made[t] || 0) + 1; break; } catch (e) {
        await c.query('ROLLBACK'); lost[t] = e.message; if (e.code === '23505') { const k = (/Key \((\w+)/.exec(e.detail || '') || [])[1]; const x = mine.find((m) => m.c === k); if (!x || x.c === 'user_id' || x.c.endsWith('_id')) break; row[k] = typeof row[k] === 'number' ? go * 100 + i : `${String(row[k]).slice(0, (x.max || 60) - 5)}${i}${go}`; } else if (e.code === '23514') {
          const def = (checks.find((k) => k.t === t && k.conname === e.constraint) || {}).def || ''; const col = mine.filter((m) => new RegExp(`\\b${m.c}\\b`).test(def)).pop(); if (!col) break; const words = [...def.matchAll(/'([^']+)'::/g)].map((m) => m[1]); row[col.c] = words.length ? words[(i + go) % words.length] : go === 0 ? 1 : go === 1 ? 0 : col.nul ? null : go;
        } else if (e.code === '23502') { row[e.column] = /int|numeric/.test((mine.find((m) => m.c === e.column) || {}).u) ? 1 : 'x'; } else break;
      }
    }
  }
  c.release(); const none = tables.filter((t) => !made[t]); console.log(`  ${Object.keys(made).length}টা টেবিলে ${Object.values(made).reduce((a, b) => a + b, 0)}টা সারি; বসেনি: ${none.map((t) => `${t} (${lost[t]})`).join('; ') || 'নেই'}`);
}
let n = 0; const seen = new Set(); const differ = {};
const bare = (r) => r.body.replace(/nonce="[^"]+"/g, '').replace(/\b[0-9a-f]{48}\b/g, '').replace(/"(time|generatedAt|now|serverTime)":[^,}]+/g, '').replace(/[0-9a-f]{8}-[0-9a-f-]{27}/g, '').replace(/form_rendered_at" value="\d+|"latencyMs":\d+|\d+ ms|T\d\d:\d\d:\d\d\.\d+Z|ক[😀\ufffd]\*\*\*/gu, '').replace(/\s+/g, ' ');
async function look(who, path, people) {
  if (only && !path.includes(only)) return; const got = []; for (const [i, base] of [RUST, NODE].entries()) got.push(await send(base, 'GET', path, { cookie: people[i].cookie, headers: { accept: path.includes('/api/') ? 'application/json' : 'text/html', 'x-forwarded-for': `10.7${i}.${(n >> 8) & 255}.${n & 255}` } })); n++;
  const [a, b] = got; const kind = `${who} ${path.replace(/\d+/g, 'N')} ${a.status}`; ok(a.status === b.status || b.status === 429 || (b.status >= 500 && a.status < 500) || seen.has(kind), `${who} ${path}: ${a.status} ${a.headers.location || ''} ≠ ${b.status} ${b.headers.location || ''} ${a.status >= 500 ? '' : a.body.slice(0, 150)}`); if (a.status !== b.status) seen.add(kind); if (b.status === 429) { await q("DELETE FROM rate_limits WHERE key LIKE 'rl:%'"); }
  if (a.status === 200 && b.status === 200) { const [x, y] = [bare(a), bare(b)]; if (x !== y) { let d = 0; while (x[d] === y[d]) d++; differ[path.replace(/\d+/g, 'N')] = `Rust …${x.slice(Math.max(0, d - 60), d + 160)}\n      Node …${y.slice(Math.max(0, d - 60), d + 160)}`; } }
}
(async () => {
  const link = crypto.randomBytes(5).toString('hex'); const code = crypto.randomBytes(5).toString('hex'); const agent = (await q("INSERT INTO agents (username, password_hash, link_code, user_link_code, balance) VALUES ($1,'x',$2,$3,500) RETURNING id, session_version", [`${TAG}s`, link, code])).rows[0];
  const user = await newUser({ coins: '5000', username: `ক😀${TAG}`, withdraw_pin_hash: 'x', withdraw_pin_locked_until: new Date(Date.now() + 9e5), password_reset_at: new Date(), full_name: null }); const admin = await newAdmin(); const tied = await newUser({ agent_id: agent.id }); const boss = await newUser(); await q("UPDATE user_sessions SET sess = jsonb_set(sess::jsonb - 'user', '{agent}', $2::jsonb)::json WHERE sid = $1", [boss.sid, J({ id: agent.id, username: `${TAG}s`, v: agent.session_version, loginAt: Date.now() })]).catch(() => {});
  await fill(user.id, agent.id); await q("INSERT INTO promo_popup_settings (id, settings) VALUES (1, $1) ON CONFLICT (id) DO UPDATE SET settings = $1", [J({ enabled: 'on', delaySeconds: '99', slideSeconds: null, shape: 'zz', borderColor: ' #ABCDEF ', maxWidthPx: 333.5, showNav: 0, radiusPx: [], blurPx: 'x' })]).catch((e) => ok(false, e.message)); await q("UPDATE promo_popup_slides SET image_url = '/images/popups/x.png', active = true, starts_at = NULL, expires_at = NULL, link_url = CASE id % 3 WHEN 0 THEN 'https://t.me/x' WHEN 1 THEN 'javascript:x' ELSE '/games' END");
  await q("INSERT INTO site_settings (key, value) VALUES ('post_reset_hold_hours', '24') ON CONFLICT (key) DO UPDATE SET value = '24'"); await new Promise((r) => { setTimeout(r, only ? 1000 : 65000); });
  const paths = []; const had = new Set(); for (const e of table.then) if (e.m === 'get') for (const p of e.p) { const path = p.replace(/\{\/:\w+\}/, ''); if (!had.has(path) && !/^\/(logout|admin\/logout|auth|health|ready|metrics|payment\/sslcommerz|api\/docs|admin\/backups\/\d|admin\/2fa|admin\/login|provider)/.test(path)) { had.add(path); paths.push(path); } }
  const none = { cookie: '' }; const round = async () => { let i = 0; for (const p of paths) {
    if (++i % 20 === 0) await q("DELETE FROM rate_limits WHERE key LIKE 'rl:%'"); const people = p.startsWith('/admin') || /\/admin\b/.test(p) ? [['অ্যাডমিন', admin]] : p.startsWith('/ag') ? [['এজেন্ট', boss]] : p.startsWith('/p/') ? [['অতিথি', none]] : [['ইউজার', user], ['অতিথি', none], ['এজেন্টের ইউজার', tied]];
    for (const [name, w] of people) for (const id of p.includes(':') ? [1, 2, 3, 4, 5, 6] : ['']) await look(name, p.replace(/:(\w+)/g, (_, k) => (k === 'code' ? (p.startsWith('/ag') ? link : code) : k === 'userId' || p.startsWith('/admin/users/') ? user.id : id)), [w, w]);
  } }; await round();
  // সেটিংয়ে আজেবাজে মান
  const keys = (await q("SELECT key FROM site_settings WHERE key !~ 'maintenance|captcha|enabled'")).rows.map((r) => r.key); for (const v of ['abc', '', '[{"a":1}]']) { await q('UPDATE site_settings SET value = $1 WHERE key = ANY($2)', [v, keys]); await new Promise((r) => { setTimeout(r, only ? 1000 : 32000); }); await round(); }
  console.log(`  ${n}টা পাতা; দুই পাশে লেখা আলাদা ${Object.keys(differ).length}টায়`); if (process.env.SHOW_TEXT) for (const [k, v] of Object.entries(differ)) console.log(`  ≠ ${k}\n      ${v}`);
})().then(() => finish('অদ্ভুত তথ্য', () => owner.end())(), finish('অদ্ভুত তথ্য', () => owner.end()));
