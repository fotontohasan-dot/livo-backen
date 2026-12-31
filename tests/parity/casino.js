// tests/parity/casino.js
// Scorpio-র ওয়ালেট কলব্যাক: একই অনুরোধ দুই ইউজারের নামে, একজনেরটা Rust-এ (server-rs/src/casino.rs) আর একজনেরটা Node-এ।
//   SCORPIO_API_URL ও SCORPIO_API_TOKEN সার্ভারের সাথে এক
const { RUST, NODE, TAG, q, ok, send, newUser, shape, finish } = require('./twins');
const { withoutNode } = require('./stopNode');
const { sign, signBody } = require('../../services/scorpio/signature');

const TOKEN = process.env.SCORPIO_API_TOKEN; const J = JSON.stringify;
let seed = 20261229; const rnd = (n) => { seed = (Math.imul(seed, 1103515245) + 12345) >>> 0; return Math.floor((seed / 2 ** 32) * n); };
const pick = (a) => a[rnd(a.length)];
const call = (base, body, { raw, sig, headers = {} } = {}) => { const text = raw || J(body); return send(base, 'POST', '/wallet-callback/plexaris', { body: text, type: 'application/json', headers: { ...(sig === null ? {} : { 'x-request-signature': sig || signBody(body, TOKEN) }), ...headers } }); };
/** দুই পাশের লেনদেনের নাম আলাদা হতেই হবে; তুলনার সময় এক করা */
const same = (s) => s.replace(new RegExp(`${TAG}[ab]_`, 'g'), 'T_').replace(/b420u\d+/g, 'P');
async function state(u) {
  const rows = async (sql) => (await q(sql, [u.id])).rows;
  return same(J({
    coins: await rows('SELECT coins::text FROM users WHERE id = $1'),
    ledger: await rows('SELECT amount::text, type, description FROM coin_transactions WHERE user_id = $1 ORDER BY id'),
    moves: await rows("SELECT provider, provider_tx_id, round_id, game_id, type, amount::text, currency, balance_before::text, balance_after::text, status, raw_payload FROM provider_transactions WHERE user_id = $1 ORDER BY id"),
    jobs: await rows("SELECT type, payload - 'userId' AS p, status, max_attempts, round(EXTRACT(EPOCH FROM available_at - created_at)) AS wait FROM job_queue WHERE payload->>'provider' = 'scorpio' AND (payload->>'userId')::int = $1 ORDER BY id")
  }));
}

(async () => {
  for (let round = 0; round < 40; round++) {
    const over = pick([{}, {}, {}, { is_banned: true }, { self_exclude_until: '2099-01-01' }, { self_exclude_until: '2020-01-01' }]);
    const pair = [await newUser(over), await newUser(over)]; const ids = [];
    for (let i = 0; i < 14; i++) {
      const command = pick(['balance', 'bet', 'bet', 'bet', 'win', 'win', 'cancel', 'cancel', 'BET', 'refund']);
      const id = ids.length && rnd(4) === 0 ? pick(ids) : `${round}-${i}`; if (!ids.includes(id)) ids.push(id);
      const ref = rnd(8) ? pick([...ids, 'unseen']) : ''; const amount = pick([0, 1, 5.5, 10.25, 33.333, 0.005, 1.005, 40, 100.1, 5000, '12.50', ' 7 ', '', null, true, 'x', -1]);
      const extra = { ...(rnd(2) ? { roundId: pick(['r-1', 77, 'র'.repeat(210)]) } : {}), ...(rnd(2) ? { gameCode: pick(['aviator', 12, 'g'.repeat(120)]), providerId: pick([5, 'pp', '']), providerName: 'Spribe' } : {}), ...(rnd(2) ? { gameName: pick(['Aviator', 'বাংলা খেলা', 'n'.repeat(90)]) } : {}), ...(rnd(3) ? { currency: pick(['BDT', 'bdt', 'USD', '']) } : {}), ...(rnd(2) ? { isRoundFinished: true, isCall: false } : {}), timestamp: 1790000000000 + i };
      const who = rnd(12) === 0 ? pick(['b420u0', 'b420u2147480000', 'x9', 'b420u01', '']) : null;
      const [a, b] = await Promise.all([[RUST, 'a', 0], [NODE, 'b', 1]].map(async ([base, side, k]) => {
        const body = { command, playerId: who === null ? `b420u${pair[k].id}` : who, transactionId: id === '' ? '' : `${TAG}${side}_${id}`, ...(command.toLowerCase() === 'cancel' || i % 5 === 0 ? { referenceId: ref ? `${TAG}${side}_${ref}` : '' } : {}), amount, ...extra };
        return call(base, body);
      }));
      const label = `${round}.${i} ${command} ${id}→${ref} ${J(amount)} ${J(over)} ${who ?? ''}`;
      ok(a.status === b.status && same(a.body) === same(b.body), `${label}: ${a.status} ${a.body} ≠ ${b.status} ${b.body}`); ok(shape(a) === shape(b), `${label}: হেডার\n  ${shape(a)}\n  ${shape(b)}`); ok(a.headers.etag && (a.body !== b.body || a.headers.etag === b.headers.etag), `${label}: etag`);
      const [s, t] = [await state(pair[0]), await state(pair[1])]; ok(s === t, `${label}:\n  Rust ${s.slice(-900)}\n  Node ${t.slice(-900)}`);
      if (s !== t) break;
    }
  }
  // Rust-এ জব আর লেনদেন একই ট্রানজেকশনে, তাই সময় হুবহু এক: কাজটা যে Rust করেছে তার প্রমাণ
  const mine = async (side) => (await q("SELECT count(*)::int AS n, count(*) FILTER (WHERE j.created_at = (t.created_at AT TIME ZONE 'UTC'))::int AS one FROM job_queue j JOIN provider_transactions t ON t.provider = 'scorpio' AND t.provider_tx_id = j.payload->>'providerTxId' WHERE j.type <> 'casino_bet_reversal' AND t.provider_tx_id LIKE $1", [`%${TAG}${side}\\_%`])).rows[0];
  const [r, n] = [await mine('a'), await mine('b')]; ok(r.n > 30 && r.one === r.n, `Rust করেনি: ${J(r)}`); ok(n.one === 0, `Node-এর পালায় Rust: ${J(n)}`);

  // ---- সই ও ভাঙা বডি ----
  const u = await newUser(); const p = `b420u${u.id}`; const bal = { command: 'balance', playerId: p, currency: 'BDT' };
  const alone = await withoutNode(() => call(RUST, bal)); ok(alone.body === '{"balance":100.1,"statusCode":"OK"}', `Node ছাড়া: ${alone.body}`);
  // প্যানেলে টোকেন বদলালে Rust-এ পুরনোটা সাথে সাথে অচল
  await q("INSERT INTO provider_settings (env_key, value, is_secret) VALUES ('SCORPIO_API_TOKEN', $1, true) ON CONFLICT (env_key) DO UPDATE SET value = $1, is_secret = true", [require('../../utils/secretBox').encrypt('panel-token')]);
  try { const [good, stale] = await withoutNode(async () => [await call(RUST, bal, { sig: signBody(bal, 'panel-token') }), await call(RUST, bal)]); ok(good.body.includes('"OK"') && stale.body === '{"statusCode":"ERR_INTEGRITY_CHECK_FAILED"}', `প্যানেলের টোকেন: ${good.body} ${stale.body}`); } finally { await q("DELETE FROM provider_settings WHERE env_key = 'SCORPIO_API_TOKEN'"); }
  const odd = {
    'সই নেই': [bal, { sig: null }], 'সই ভুল': [bal, { sig: 'AAAA' }], 'সই base64 নয়': [bal, { sig: '***' }], 'অন্য টোকেন': [bal, { sig: signBody(bal, 'other') }], 'বডি বদলানো': [{ ...bal, currency: 'USD' }, { sig: signBody(bal, TOKEN) }],
    'দশমিক যেমন লেখা': [bal, { raw: `{ "command" : "balance", "playerId":"${p}", "amount": 10.50 }`, sig: sign(`10.50,balance,${p}`, TOKEN) }], 'দশমিক ছোট করে': [bal, { raw: `{"command":"balance","playerId":"${p}","amount":10.50}`, sig: sign(`10.5,balance,${p}`, TOKEN) }],
    'ভেতরে বস্তু': [{ ...bal, x: { a: 1 } }], 'ঘর দুবার': [bal, { raw: `{"command":"bet","command":"balance","playerId":"${p}"}`, sig: sign(`balance,${p}`, TOKEN) }], 'JSON নয়': [bal, { raw: '{oops', sig: 'x' }], 'তালিকা': [[1], { sig: 'x' }], 'খালি বস্তু': [{}], 'বাংলা ঘর': [{ ...bal, 'ঘর': 'ক' }], 'সংকেত অক্ষর': [{ ...bal, n: 'a"b\\c\n😀' }], 'আদেশ নেই': [{ playerId: p }]
  };
  for (const [label, [body, opt]] of Object.entries(odd)) { const [a, b] = [await call(RUST, body, opt), await call(NODE, body, opt)]; ok(a.status === b.status && a.body === b.body && shape(a) === shape(b), `${label}: ${a.status} ${a.body} ≠ ${b.status} ${b.body}`); }

  // ---- একসাথে একই লেনদেন, দুই দরজাতেই: টাকা একবারই নড়ে ----
  const bet = (id, amount, command = 'bet', ref) => ({ command, playerId: p, transactionId: `${TAG}a_${id}`, ...(ref ? { referenceId: `${TAG}a_${ref}` } : {}), amount });
  const many = (body) => Promise.all(Array.from({ length: 12 }, (_, i) => call(i % 2 ? RUST : NODE, body)));
  const coins = async () => (await q('SELECT coins::text FROM users WHERE id = $1', [u.id])).rows[0].coins;
  let all = await many(bet('p1', 10)); ok(all.every((x) => x.body === '{"balance":90.1,"statusCode":"OK"}') && await coins() === '90.10', `একসাথে বাজি: ${all.map((x) => x.body)} ${await coins()}`);
  all = await many(bet('p2', 5, 'win')); ok(all.every((x) => x.body === '{"balance":95.1,"statusCode":"OK"}') && await coins() === '95.10', `একসাথে জয়: ${all.map((x) => x.body)} ${await coins()}`);
  all = await many(bet('p3', 10, 'cancel', 'p1')); ok(all.filter((x) => x.body.includes('"OK"')).length === 1 && await coins() === '105.10', `একসাথে বাতিল: ${all.map((x) => x.body)} ${await coins()}`);
  // আলাদা বাজি একসাথে: ব্যালেন্সের বেশি খরচ নয়
  all = await Promise.all(Array.from({ length: 12 }, (_, i) => call(i % 2 ? RUST : NODE, bet(`q${i}`, 20)))); ok(all.filter((x) => x.body.includes('"OK"')).length === 5 && await coins() === '5.10', `একসাথে আলাদা বাজি: ${all.map((x) => x.body)} ${await coins()}`);
  const sum = (await q('SELECT sum(amount)::text AS s FROM coin_transactions WHERE user_id = $1', [u.id])).rows[0].s; ok(sum === '-95.00', `খাতার যোগফল ${sum}`);
})().then(() => undefined, (e) => e).then(finish('ক্যাসিনো', async () => {
  await q("DELETE FROM job_queue WHERE payload->>'provider' = 'scorpio' AND payload->>'providerTxId' LIKE $1", [`%${TAG}%`]); await q("DELETE FROM provider_transactions WHERE provider = 'scorpio' AND provider_tx_id LIKE $1", [`%${TAG}%`]);
}));
