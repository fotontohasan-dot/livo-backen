// tests/parity/seamless.js
// DB Slots, DB eSports, Panda Sports-এর ওয়ালেট কলব্যাক: একই অনুরোধ দুই ইউজারের নামে, একজনেরটা Rust-এ (server-rs/src/seamless.rs)
// আর একজনেরটা Node-এ। DB_SLOTS_*, DB_ESPORTS_*, PANDA_SPORTS_* ও ঠিকানার তালিকা সার্ভারের সাথে এক।
const crypto = require('crypto');
const { RUST, NODE, TAG, q, ok, send, newUser, shape, finish } = require('./twins');
const { withoutNode } = require('./stopNode');
const slotsApi = require('../../services/dbGaming/slotsApi'); const { signParams } = require('../../services/dbGaming/esportsSeamless'); const { signFields } = require('../../services/dbGaming/pandaSeamless');

const E = process.env; const J = JSON.stringify;
let seed = 20261230; const rnd = (n) => { seed = (Math.imul(seed, 1103515245) + 12345) >>> 0; return Math.floor((seed / 2 ** 32) * n); };
const pick = (a) => a[rnd(a.length)]; const base = 1 + Math.floor(Date.now() / 1000) % 9e8; // একবারের চালানোয় একই নম্বর দুবার নয়
/** প্রতি পাশের লেনদেন নম্বর: পাশ (৭ বা ৮) + চালানোর নম্বর + ক্রম */
const num = (side, n) => `${side}${base}${String(n).padStart(8, '0')}`;
const same = (s) => s.replace(new RegExp(`[78](${base}\\d{8})`, 'g'), 'T$1').replace(/tw\w+_[ab]\b/g, 'U').replace(/"serverTime":"\d+"/g, '"serverTime":""');
const post = (door, path, body, query = '', type = 'text/plain', headers = {}) => send(door, 'POST', `/wallet-callback/${path}${query}`, { body, type, headers });
const slots = (door, action, p, { key = E.DB_SLOTS_SECRET_KEY, raw, sign, fill } = {}) => {
  const at = Math.floor(Date.now() / 1000); const s = new URLSearchParams({ agent: E.DB_SLOTS_MERCHANT_CODE, timestamp: at, randno: '123', sign: sign || slotsApi.makeSign(E.DB_SLOTS_MERCHANT_CODE, at, key, fill) });
  const c = crypto.createCipheriv('aes-128-cbc', E.DB_SLOTS_SECRET_KEY, E.DB_SLOTS_AES_IV); const text = raw || J(p);
  return post(door, `db-slots/${action}`, Buffer.concat([c.update(text, 'utf8'), c.final()]).toString('base64'), `?${s}`);
};
const open = (r) => { try { return slotsApi.decrypt(r.body, E.DB_SLOTS_SECRET_KEY, E.DB_SLOTS_AES_IV); } catch (_) { return r.body; } };
const esports = (door, action, p, { how = 'form', sign } = {}) => {
  const all = { ...p, sign: sign || signParams(p, E.DB_ESPORTS_SECRET_KEY) };
  if (how === 'query') return post(door, `db-esports/${action}`, '', `?${new URLSearchParams(all)}`);
  return how === 'json' ? post(door, `db-esports/${action}`, J(all), '', 'application/json') : post(door, `db-esports/${action}`, new URLSearchParams(all).toString(), '', 'application/x-www-form-urlencoded');
};
const FIELDS = { balance: ['merchantCode', 'userName', 'timestamp'], transfer: ['userName', 'bizType', 'merchantCode', 'transferId', 'amount', 'transferType', 'timestamp'], status: [] };
const panda = (door, action, p, { sign, name = 'signature' } = {}) => post(door, `panda-sports/${action}`, new URLSearchParams({ ...p, [name]: sign || signFields(FIELDS[action].map((k) => p[k]), E.PANDA_SPORTS_MD5_KEY) }).toString(), '', 'application/x-www-form-urlencoded');

async function member(over, side, provider, status) { const u = await newUser(over); u.name = `${TAG}${u.id}_${side}`; await q('INSERT INTO dbg_accounts (provider, user_id, login_name, provider_created, status) VALUES ($1,$2,$3,true,$4)', [provider, u.id, u.name, status]); return u; }
async function state(u) {
  const rows = async (sql) => (await q(sql, [u.id])).rows;
  return same(J({
    coins: await rows('SELECT coins::text FROM users WHERE id = $1'), ledger: await rows('SELECT amount::text, type, description FROM coin_transactions WHERE user_id = $1 ORDER BY id'),
    moves: await rows('SELECT provider, provider_tx_id, round_id, game_id, type, amount::text, currency, balance_before::text, balance_after::text, status, raw_payload FROM provider_transactions WHERE user_id = $1 ORDER BY id')
  }));
}
let n = 0;
async function compare(label, pair, go, show = (r) => r.body) {
  const [a, b] = await Promise.all([go(RUST, 7, pair[0]), go(NODE, 8, pair[1])]);
  ok(a.status === b.status && same(show(a)) === same(show(b)), `${label}: ${a.status} ${show(a)} ≠ ${b.status} ${show(b)}`); ok(shape(a) === shape(b), `${label}: হেডার\n  ${shape(a)}\n  ${shape(b)}`);
  const [s, t] = [await state(pair[0]), await state(pair[1])]; ok(s === t, `${label}:\n  Rust ${s.slice(-900)}\n  Node ${t.slice(-900)}`); return s === t;
}
const OVER = [{}, {}, {}, { is_banned: true }, { self_exclude_until: '2099-01-01' }, { self_exclude_until: '2020-01-01' }];

(async () => {
  for (let round = 0; round < 45; round++) {
    const which = round % 3; const provider = ['db-slots', 'db-esports', 'panda-sports'][which]; const over = pick(OVER); const status = pick(['active', 'active', 'active', 'suspended']);
    const pair = [await member(over, 'a', provider, status), await member(over, 'b', provider, status)]; const ids = [];
    for (let i = 0; i < 14; i++) {
      const id = ids.length && rnd(4) === 0 ? pick(ids) : ++n; if (!ids.includes(id)) ids.push(id); const ref = rnd(6) ? pick(ids) : ++n; const ghost = rnd(12) === 0; const who = (u) => (ghost ? 'nobody' : u.name); let fine;
      if (which === 0) {
        const action = pick(['balanceChange', 'balanceChange', 'balanceChange', 'balanceChange', 'queryBalance', 'queryOrderStatus']); const x = { tradeType: pick([1, 1, 1, 2, 2, 3, 3, 4, '1', '2', 5]), tradeAmount: pick([0, 1, 99, 500, 1234, 1050, 10010, 999999, '250', -5, 1.5]), currency: pick(['BDT', 'bdt', '', 'USD', undefined]), betId: pick([`B${i}`, 123456789012, undefined, '']), gameId: pick([1745, 'g', undefined, 0]) };
        const text = (side, u) => { const p = action === 'balanceChange' ? { memberId: who(u), tradeId: num(side, id), refTradeId: pick2(side, ref), ...x } : action === 'queryBalance' ? { memberId: who(u) } : { tradeId: num(side, id), tradeType: 1 }; return J(p).replace(/"(tradeId|refTradeId)":"(\d+)"/g, i % 2 ? '"$1":$2' : '"$1":"$2"'); };
        const pick2 = (side, r) => (r === null ? '' : num(side, r));
        fine = await compare(`স্লট ${round}.${i} ${action} ${J(x)} ${id}→${ref} ${J(over)} ${status}`, pair, (door, side, u) => slots(door, rnd(1) ? 'x' : (i % 5 === 0 ? 'queryBalance' : action), null, { raw: text(side, u) }), open);
      } else if (which === 1) {
        const action = pick(['transfer', 'transfer', 'transfer', 'transfer', 'balance']); const x = { type: pick(['1', '1', '1', '2', '2', '3', '8', '9', '7']), amount: pick(['1', '10.5', '0.001', '0.019', '33.333', '100.1', '5000', '0', '1.2345', 'x', ' 7 ', '-1']), currency_code: pick(['44', '44', '', '1']), time: String(Math.floor(Date.now() / 1000)), merchant: pick([E.DB_ESPORTS_MERCHANT_CODE, E.DB_ESPORTS_MERCHANT_CODE, E.DB_ESPORTS_MERCHANT_CODE, 'other']) }; const how = pick(['form', 'json', 'query']); const bare = rnd(10) === 0;
        fine = await compare(`ইস্পোর্টস ${round}.${i} ${action} ${how} ${J(x)} ${id} ${J(over)} ${status}`, pair, (door, side, u) => esports(door, action, action === 'balance' || bare ? { username: who(u), merchant: x.merchant, time: x.time } : { username: who(u), merOrderId: num(side, id), ...x }, { how }));
      } else {
        const action = pick(['transfer', 'transfer', 'transfer', 'transfer', 'transfer', 'balance', 'status', 'status']); const x = { bizType: pick(['1', '1', '1', '2', '3', '4', '5', '9']), transferType: pick(['1', '2', '2', '2', '3']), amount: pick(['1', '10.50', '0.001', '33.337', '100.1', '5000', '0', 'x']), timestamp: String(Date.now()), merchantCode: pick([E.PANDA_SPORTS_MERCHANT_CODE, E.PANDA_SPORTS_MERCHANT_CODE, E.PANDA_SPORTS_MERCHANT_CODE, 'zz']) };
        const more = { ...(rnd(2) ? { ticketId: `t${i}` } : {}), ...(rnd(2) ? { orderStr: pick(['[{"orderNo":"55"}]', '[{"orderNo":"55"},{"orderNo":"56"}]', '{oops', '{"orderNo":5512345678901234567}', J([{ orderNo: '9', name: 'দ'.repeat(4100) }])]) } : {}), ...(rnd(2) ? { secondSettleFlag: '1' } : {}) }; const st = pick(['0', '1', '1', '2']);
        fine = await compare(`পান্ডা ${round}.${i} ${action} ${J(x)} ${J(more).slice(0, 80)} ${id} ${st} ${J(over)} ${status}`, pair, (door, side, u) => (action === 'balance' ? panda(door, action, { merchantCode: x.merchantCode, userName: who(u), timestamp: x.timestamp }) : action === 'status' ? panda(door, action, { merchantCode: x.merchantCode, transferId: num(side, id), status: st, msg: i % 2 ? 'ok' : '' }) : panda(door, action, { ...x, ...more, transferId: num(side, id), userName: who(u) }, { name: i % 7 ? 'signature' : 'siganature' })));
      }
      if (!fine) break;
    }
  }
  const closed = async (side) => same(J((await q('SELECT transfer_id, status FROM panda_wallet_closed WHERE transfer_id LIKE $1 ORDER BY transfer_id', [`${side}${base}%`])).rows)); ok(await closed(7) === await closed(8) && (await closed(7)).length > 5, `বন্ধ করা লেনদেন: ${await closed(7)} ≠ ${await closed(8)}`);

  // ---- Node থামানো: তিনটাই Rust একা মেটায় ----
  const [s, e, p] = [await member({}, 'a', 'db-slots', 'active'), await member({}, 'a', 'db-esports', 'active'), await member({}, 'a', 'panda-sports', 'active')]; const now = () => String(Date.now()); const id = () => num(7, ++n);
  const alone = await withoutNode(async () => [
    open(await slots(RUST, 'balanceChange', { memberId: s.name, tradeId: id(), tradeType: 1, tradeAmount: 1000 })), open(await slots(RUST, 'queryBalance', { memberId: s.name })),
    (await esports(RUST, 'transfer', { username: e.name, merOrderId: id(), type: '1', amount: '10' })).body, (await esports(RUST, 'balance', { username: e.name })).body,
    (await panda(RUST, 'transfer', { userName: p.name, transferId: id(), bizType: '1', transferType: '2', amount: '10', timestamp: now(), merchantCode: E.PANDA_SPORTS_MERCHANT_CODE })).body, (await panda(RUST, 'balance', { userName: p.name, timestamp: now(), merchantCode: E.PANDA_SPORTS_MERCHANT_CODE })).body
  ]);
  ok(alone.every((x) => /9010|90\.1/.test(x)), `Node ছাড়া: ${alone.join('\n')}`);

  // ---- একসাথে একই লেনদেন, দুই দরজাতেই: একবারই ----
  const both = (go) => Promise.all(Array.from({ length: 12 }, (_, i) => go(i % 2 ? RUST : NODE))); const coins = async (u) => (await q('SELECT coins::text FROM users WHERE id = $1', [u.id])).rows[0].coins;
  let k = id(); await both((d) => slots(d, 'balanceChange', { memberId: s.name, tradeId: k, tradeType: 1, tradeAmount: 1000 })); ok(await coins(s) === '80.10', `স্লট একসাথে ${await coins(s)}`);
  const c = id(); await both((d) => slots(d, 'balanceChange', { memberId: s.name, tradeId: c, refTradeId: k, tradeType: 3, tradeAmount: 1000 })); ok(await coins(s) === '90.10', `স্লট বাতিল একসাথে ${await coins(s)}`);
  k = id(); await both((d) => esports(d, 'transfer', { username: e.name, merOrderId: k, type: '1', amount: '10' })); ok(await coins(e) === '80.10', `ইস্পোর্টস একসাথে ${await coins(e)}`);
  k = id(); await both((d) => panda(d, 'transfer', { userName: p.name, transferId: k, bizType: '1', transferType: '2', amount: '10', timestamp: '1', merchantCode: E.PANDA_SPORTS_MERCHANT_CODE })); ok(await coins(p) === '80.10', `পান্ডা একসাথে ${await coins(p)}`);
  await Promise.all(Array.from({ length: 12 }, (_, i) => { const x = id(); return esports(i % 2 ? RUST : NODE, 'transfer', { username: e.name, merOrderId: x, type: '1', amount: '20' }); })); ok(await coins(e) === '0.10', `আলাদা বাজি একসাথে ${await coins(e)}`);

  // ---- ভুল সই বা অচেনা ঠিকানা: টাকা নড়ে না ----
  const safe = async (label, u, r, want) => { ok(await coins(u) === want, `${label}: টাকা নড়েছে ${await coins(u)}`); ok(!/"code":(1000|0|"0000")[,}]/.test(open(r)), `${label}: ${open(r)}`); };
  await safe('স্লট সই', s, await slots(RUST, 'balanceChange', { memberId: s.name, tradeId: id(), tradeType: 2, tradeAmount: 1000 }, { key: 'x'.repeat(16) }), '90.10'); await safe('ইস্পোর্টস সই', e, await esports(RUST, 'transfer', { username: e.name, merOrderId: id(), type: '2', amount: '10' }, { sign: 'a'.repeat(32) }), '0.10');
  await safe('পান্ডা সই', p, await panda(RUST, 'transfer', { userName: p.name, transferId: id(), bizType: '2', transferType: '1', amount: '10', timestamp: now(), merchantCode: E.PANDA_SPORTS_MERCHANT_CODE }, { sign: 'a'.repeat(32) }), '80.10');
  const x = { username: e.name, merOrderId: id(), type: '2', amount: '10' }; const far = await post(RUST, 'db-esports/transfer', new URLSearchParams({ ...x, sign: signParams(x, E.DB_ESPORTS_SECRET_KEY) }).toString(), '', 'application/x-www-form-urlencoded', { 'x-forwarded-for': '203.0.113.77' }); ok(far.status === 403 && await coins(e) === '0.10', `অচেনা ঠিকানা: ${far.status}`);

  // ---- প্যানেলে চাবি বদলালে Rust-এ পুরনোটা সাথে সাথে অচল ----
  const { encrypt } = require('../../utils/secretBox'); const fresh = 'panel-key-12345'; const ask = (key) => { const y = { username: e.name, time: String(Math.floor(Date.now() / 1000)) }; return esports(RUST, 'balance', y, { sign: signParams(y, key) }); };
  await q("INSERT INTO provider_settings (env_key, value, is_secret) VALUES ('DB_ESPORTS_SECRET_KEY', $1, true) ON CONFLICT (env_key) DO UPDATE SET value = $1, is_secret = true", [encrypt(fresh)]);
  try { const good = await withoutNode(() => ask(fresh)); ok(/"status":"true"/.test(good.body), `প্যানেলের চাবি: ${good.body}`); const stale = await withoutNode(() => ask(E.DB_ESPORTS_SECRET_KEY)).catch(() => null); ok(stale && /wrong signature/.test(stale.body), `পুরনো চাবি চলেছে: ${stale && stale.body}`); } finally { await q("DELETE FROM provider_settings WHERE env_key = 'DB_ESPORTS_SECRET_KEY'"); }
})().then(() => undefined, (e) => e).then(async (e) => { for (const t of ['provider_transactions', 'dbg_accounts']) await q(`DELETE FROM ${t} WHERE user_id IN (SELECT id FROM users WHERE username LIKE $1)`, [`${TAG}%`]); return e; }).then(finish('ওয়ালেট', async () => { await q('DELETE FROM panda_wallet_closed WHERE transfer_id ~ $1', [`^[78]${base}`]); }));
