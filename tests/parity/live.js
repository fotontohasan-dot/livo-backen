// tests/parity/live.js
// DB Live-এর ওয়ালেট কলব্যাক: একই অনুরোধ দুই ইউজারের নামে, একজনেরটা Rust-এ (server-rs/src/live.rs) আর একজনেরটা Node-এ।
const { RUST, NODE, TAG, q, ok, send, newUser, shape, finish } = require('./twins');
const { withoutNode } = require('./stopNode');
const api = require('../../services/liveCasinoService'); const { verifyResponse } = require('../../services/dbLiveSeamless');

const E = process.env; const J = JSON.stringify;
let seed = 20261231; const rnd = (n) => { seed = (Math.imul(seed, 1103515245) + 12345) >>> 0; return Math.floor((seed / 2 ** 32) * n); };
const pick = (a) => a[rnd(a.length)]; const run = 1e8 + Math.floor(Date.now() / 1000) % 8e8;
/** ১৮ অঙ্কের নম্বর: পাশ (৭ বা ৮) + চালানোর নম্বর + ক্রম; JSON-এ খালি অঙ্ক হিসেবেও যায় */
const num = (side, n) => `${side}${run}${String(n).padStart(8, '0')}`;
const same = (s) => s.replace(new RegExp(`[78](${run}\\d{8})`, 'g'), 'T$1').replace(/tw\w+_[ab]\b/gi, (m) => (m === m.toUpperCase() ? 'V' : 'U')).replace(/"signature":"[0-9A-F]{32}"/g, '"signature":""');
/** params-এর লেখা (বড় নম্বর খালি অঙ্কে) → সই করা খাম */
function envelope(text, { how = 'text', key = E.DB_LIVE_MD5_KEY, extra = {} } = {}) {
  const outer = { merchantCode: E.DB_LIVE_MERCHANT_CODE, signature: api.md5Sign(text, key), timestamp: Date.now(), ...extra }; const head = J(outer).replace(/"(transferNo)":"(\d+)"/, '"$1":$2').slice(0, -1);
  return how === 'object' ? `${head},"params":${text}}` : `${head},"params":${J(how === 'secret' ? api.aesEncrypt(text, E.DB_LIVE_SECRET_KEY) : text)}}`;
}
const post = (door, path, body, headers = {}) => send(door, 'POST', `/wallet-callback/db-live${path}`, { body, type: 'application/json', headers });
const bare = (o) => J(o).replace(/"(\d{16,})"(?!:)/g, '$1'); // ১৬+ অঙ্ক উদ্ধৃতি ছাড়া

async function member(over, side, status = 'active') { const u = await newUser(over); u.name = `${TAG}${u.id}_${side}`; await q("INSERT INTO live_casino_accounts (user_id, login_name, login_password_enc, odd_type, status, provider_created) VALUES ($1,$2,'x','A',$3,true)", [u.id, u.name, status]); return u; }
async function state(u) {
  const rows = async (sql) => (await q(sql, [u.id])).rows;
  return same(J({
    coins: await rows('SELECT coins::text FROM users WHERE id = $1'), ledger: await rows('SELECT amount::text, type, description FROM coin_transactions WHERE user_id = $1 ORDER BY id'),
    moves: await rows('SELECT provider, provider_tx_id, round_id, game_id, type, amount::text, currency, balance_before::text, balance_after::text, status, raw_payload FROM provider_transactions WHERE user_id = $1 ORDER BY id'),
    debts: await rows('SELECT transfer_no, payout_amount::text, deducted::text, bad_amount::text FROM live_bad_debts WHERE user_id = $1 ORDER BY id'), records: await rows('SELECT bet_id, is_void, is_settled FROM live_bet_records WHERE user_id = $1 ORDER BY id')
  }));
}
let n = 0; const coins = async (u) => (await q('SELECT coins::text FROM users WHERE id = $1', [u.id])).rows[0].coins;

(async () => {
  for (let round = 0; round < 40; round++) {
    const over = pick([{}, {}, {}, {}, { is_banned: true }, { self_exclude_until: '2099-01-01' }, { self_exclude_until: '2020-01-01' }]); const status = pick(['active', 'active', 'active', 'suspended']);
    const pair = [await member(over, 'a', status), await member(over, 'b', status)]; const moves = []; const bets = [];
    for (let i = 0; i < 14; i++) {
      const what = pick(['betConfirm', 'betConfirm', 'betConfirm', 'betConfirm', 'gamePayout', 'gamePayout', 'betCancel', 'betCancel', 'activityPayout', 'activityPayout', 'getBalance', 'getBatchBalance']);
      const id = moves.length && rnd(4) === 0 ? pick(moves) : ++n; if (!moves.includes(id)) moves.push(id); const mine = Array.from({ length: pick([1, 1, 2, 3]) }, () => (bets.length && rnd(8) === 0 ? pick(bets) : ++n)); if (what === 'betConfirm') for (const b of mine) if (!bets.includes(b)) bets.push(b);
      const some = [...new Set([pick(bets.length ? bets : [1]), ...(rnd(2) ? [pick(bets.length ? bets : [1])] : [])])]; const amt = Array.from({ length: 3 }, () => pick([1, 5.5, 10.25, 33.333, 0.001, 40, 100.1, 5000, '12.50', 0, -1])); const v = pick([0, 5, 10.255, 33.3333, 0.004, '7.50', -5, -10.255, -5000, 'x', null]);
      const ghost = rnd(14) === 0; const upper = rnd(5) === 0; const x = { currency: pick(['BDT', 'bdt', '--', undefined, 'USD']), gameTypeId: pick([2001, undefined, '2003']), roundNo: pick(['GP01', undefined, 77]) }; const kind = pick([undefined, 'PAYOUT', 'DEDUCTION', 'DEDUCTION', 'ROLLBACK', 'odd']); const type = pick([undefined, 'PAYOUT', 'discard', 'TIP', 'ODD']); const total = rnd(4); const how = pick(['text', 'object', 'secret']); const path = pick(['', `/${what}`, `/${what}`, `/${what.toLowerCase()}`]); const outside = rnd(3) === 0 && what !== 'betCancel' && what !== 'betConfirm'; const partial = rnd(2) ? pick(['map', 'text']) : null;
      const build = (side, u) => {
        const loginName = ghost ? 'nobody' : upper ? u.name.toUpperCase() : u.name; const transferNo = num(side, id);
        const p = what === 'betConfirm' ? { transferNo, loginName, betInfo: mine.map((b, j) => ({ betId: num(side, b), betPointId: 3001 + j, betAmount: amt[j] })), ...(total === 0 ? {} : { betTotalAmount: total === 1 ? 77 : Math.round(mine.reduce((s, _, j) => s + Number(amt[j]), 0) * 1e4) / 1e4 }), ...x }
          : what === 'betCancel' ? { transferNo, loginName, cancelTime: 1, ...x, ...(partial ? { betPayoutMap: ((m) => (partial === 'map' ? m : bare(m)))(Object.fromEntries(some.map((b, j) => [num(side, b), amt[j]]))) } : {}) }
            : what === 'gamePayout' ? { ...(outside ? {} : { transferNo }), loginName, payoutAmount: v, transferType: type, ...(rnd(1) ? {} : { betPayoutMap: { [num(side, some[0])]: 10.5 } }), ...x }
              : what === 'activityPayout' ? { ...(outside ? {} : { transferNo }), loginName, payoutAmount: v, payoutType: kind || (path ? undefined : 'PAYOUT'), transferType: type, currency: x.currency }
                : what === 'getBatchBalance' ? { loginNames: [loginName, 'nobody', u.name] } : { loginName };
        return envelope(bare(p), { how, extra: outside ? { transferNo } : {} });
      };
      const [a, b] = await Promise.all([post(RUST, path, build(7, pair[0])), post(NODE, path, build(8, pair[1]))]);
      const label = `${round}.${i} ${what} ${path} ${how} ${id} ${J(mine)} ${J(some)} ${J(amt)} ${J(v)} ${J(x)} ${kind} ${type} ${J(over)} ${status}`;
      ok(a.status === b.status && same(a.body) === same(b.body), `${label}: ${a.status} ${a.body} ≠ ${b.status} ${b.body}`); ok(shape(a) === shape(b), `${label}: হেডার\n  ${shape(a)}\n  ${shape(b)}`); ok(verifyResponse(JSON.parse(a.body)), `${label}: উত্তরের সই`);
      const [s, t] = [await state(pair[0]), await state(pair[1])]; ok(s === t, `${label}:\n  Rust ${s.slice(-900)}\n  Node ${t.slice(-900)}`); if (s !== t) break;
    }
  }
  // ---- Node থামানো ----
  const u = await member({}, 'a'); const bet = (no, b, amount) => envelope(bare({ transferNo: no, loginName: u.name, betInfo: [{ betId: b, betPointId: 1, betAmount: amount }] })); const [t1, b1, t2, t3] = [num(7, ++n), num(7, ++n), num(7, ++n), num(7, ++n)];
  await q("INSERT INTO live_bet_records (bet_id, user_id, login_name, bet_amount, valid_bet_amount, net_amount, payout_amount, is_settled, is_void, raw) VALUES ($1,$2,$3,10,10,0,0,true,false,'{}')", [b1, u.id, u.name]);
  const alone = await withoutNode(async () => { const out = []; for (const [p, body] of [['/betConfirm', bet(t1, b1, 10)], ['/betConfirm', bet(t1, b1, 10)], ['/gamePayout', envelope(bare({ transferNo: t2, loginName: u.name, payoutAmount: 5 }))], ['/betCancel', envelope(bare({ transferNo: t1, loginName: u.name }))], ['/activityPayout', envelope(bare({ transferNo: t3, loginName: u.name, payoutAmount: 1, payoutType: 'DEDUCTION' }))], ['', envelope(bare({ loginName: u.name }))], ['', envelope(bare({ loginNames: [u.name] }))]]) out.push(await post(RUST, p, body)); return out; });
  ok(alone.every((r) => JSON.parse(r.body).code === 200 && verifyResponse(JSON.parse(r.body))) && alone[0].body === alone[1].body && await coins(u) === '104.10', `Node ছাড়া: ${await coins(u)} ${alone.map((r) => r.body).join('\n')}`); ok((await state(u)).includes('"is_void":true,"is_settled":false'), 'বাতিল বাজির রেকর্ড');
  // ---- একসাথে একই লেনদেন, দুই দরজাতেই: একবারই ----
  const both = (path, body) => Promise.all(Array.from({ length: 12 }, (_, i) => post(i % 2 ? RUST : NODE, path, body))); const c1 = num(7, ++n);
  let all = await both('/betConfirm', bet(c1, num(7, ++n), 20)); ok(await coins(u) === '84.10' && all.every((r) => r.body === all[0].body), `বাজি একসাথে ${await coins(u)}`);
  await both('/betCancel', envelope(bare({ transferNo: c1, loginName: u.name }))); ok(await coins(u) === '104.10', `বাতিল একসাথে ${await coins(u)}`);
  all = await both('/gamePayout', envelope(bare({ transferNo: num(7, ++n), loginName: u.name, payoutAmount: 5 }))); ok(await coins(u) === '109.10' && all.every((r) => r.body === all[0].body), `জয় একসাথে ${await coins(u)}`);
  // ---- ভুল সই, অচেনা ঠিকানা ----
  const win = (key) => envelope(bare({ transferNo: num(7, ++n), loginName: u.name, payoutAmount: 5 }), { key }); const bad = JSON.parse((await post(RUST, '/gamePayout', win('wrong'))).body); ok(bad.code === 90001 && await coins(u) === '109.10', `ভুল সই: ${J(bad)}`);
  const far = await post(RUST, '/gamePayout', win(), { 'x-forwarded-for': '203.0.113.77' }); ok(far.status === 403 && await coins(u) === '109.10', `অচেনা ঠিকানা: ${far.status}`);
})().then(() => undefined, (e) => e).then(async (e) => { for (const t of ['provider_transactions', 'live_bad_debts', 'live_bet_records', 'live_casino_accounts']) await q(`DELETE FROM ${t} WHERE user_id IN (SELECT id FROM users WHERE username LIKE $1)`, [`${TAG}%`]); return e; }).then(finish('লাইভ ক্যাসিনো'));
