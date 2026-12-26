// tests/parity/sms.js
// পেমেন্ট ফোনের SMS ও তা দিয়ে ডিপোজিট জমা: একই ফোন, একই SMS দুই কপি, একটা Rust-এ (server-rs/src/sms.rs) আর একটা Node-এ। সব বানানো তথ্য।
const crypto = require('crypto');
const { RUST, NODE, TAG, q, ok, send, newUser, snapshot, shape, finish } = require('./twins'); const { withoutNode } = require('./stopNode');
const devices = require('../../services/smsDeposit/devices'); const secretBox = require('../../utils/secretBox'); const { BY_KEY } = require('../../services/smsDeposit/parser');
const J = JSON.stringify; const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let seed = 20270101; const rnd = (n) => { seed = (Math.imul(seed, 1103515245) + 12345) >>> 0; return Math.floor((seed / 2 ** 32) * n); }; const pick = (a) => a[rnd(a.length)];
const run = crypto.randomBytes(3).toString('hex').toUpperCase(); let n = 0; const trx = (side, i) => `${side}${run}${String(i).padStart(3, '0')}`; const base = String(crypto.randomInt(1e4)).padStart(4, '0');
const number = (side, i) => `017${side === 'A' ? 1 : 2}${base}${String(i).padStart(3, '0')}`;
const money = (v) => Number(v).toFixed(2); const dhaka = (ms) => { const d = new Date(ms + 6 * 3600e3).toISOString(); return `${d.slice(8, 10)}/${d.slice(5, 7)}/${d.slice(0, 4)} ${d.slice(11, 16)}`; };
const FORMATS = ['bkash.receive', 'bkash.send_money', 'bkash.agent_cash_out', 'bkash.cash_in'];

async function phone(side, { type, mode, balance = 1000 }) {
  const key = crypto.randomBytes(32).toString('hex'); const p = { side, key, uid: crypto.randomUUID(), number: `019${side === 'A' ? 1 : 2}${base}${String(++n).padStart(3, '0')}` };
  p.id = (await q('INSERT INTO sms_devices (device_uid, name, key_enc) VALUES ($1,$2,$3) RETURNING id', [p.uid, TAG, secretBox.encrypt(key)])).rows[0].id;
  p.method = (await q("INSERT INTO payment_methods (method, account_number, account_type, status) VALUES ('bkash',$1,$2,'active') RETURNING id", [p.number, type])).rows[0].id;
  p.account = (await q("INSERT INTO sms_accounts (device_id, sim_id, sim_slot, provider, payment_method_id, account_number, account_type, mode, balance, baseline_at) VALUES ($1,'1',0,'bkash',$2,$3,$4,$5,$6,NOW() - INTERVAL '2 hours') RETURNING id", [p.id, p.method, p.number, type, mode, balance])).rows[0].id;
  return p;
}
function push(door, p, ev, { ip, ts = Date.now(), nonce = crypto.randomBytes(16).toString('hex'), key = p.key, body = J(ev) } = {}) {
  const path = '/wallet-callback/sms/event';
  return send(door, 'POST', path, { body, type: 'application/json', headers: { 'x-forwarded-for': ip, 'x-sms-device': p.uid, 'x-sms-timestamp': String(ts), 'x-sms-nonce': nonce, 'x-sms-signature': devices.sign(key, 'POST', path, String(ts), nonce, body) } });
}
const event = (text, over = {}) => ({ event_id: crypto.randomBytes(16).toString('hex'), sender: 'bKash', body: text, received_at: Date.now(), source: 'live', sim: { id: '1', slot: 0 }, ...over });
const received = ({ amount, from, balance, trx: t, at = Date.now() }) => `You have received Tk ${money(amount)} from ${from}. Fee Tk 0.00. Balance Tk ${money(balance)}. TrxID ${t} at ${dhaka(at)}`;
async function deposit(side, u, { amount, i, from, status = 'pending', old = false, gateway = null }) { return (await q(`INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, account_number, status, gateway, created_at) VALUES ($1,'deposit','bkash',$2,$3,$4,$5,$6,NOW() - $7::interval) RETURNING id`, [u.id, amount, trx(side, i), from, status, gateway, old ? '20 minutes' : '0'])).rows[0].id; }
const mask = (s) => s.replace(new RegExp(`[AB](${run}\\d{3})`, 'g'), 'T$1').replace(new RegExp(`01([79])[12](${base}\\d{3})`, 'g'), '01$1N$2').replace(/01([79])[12]((?:\*{4}|X{4})\d{3})/g, '01$1N$2').replace(/"serverTime":\d+/, '"serverTime":0');
async function state(p, users) {
  const rows = async (sql, v) => (await q(sql, v)).rows; const out = {};
  out.records = (await rows("SELECT provider, sender, format_key, kind, trx_key, customer_number, amount::text, fee::text, commission::text, balance::text, delta::text, prev_balance::text, sms_time, phone_time, source, balance_ok, chain_state, chain_first, status, matched_request_id IS NOT NULL AS matched, matched_user_id IS NOT NULL AS owner, auto_approved_at IS NOT NULL AS auto, would_approve_at IS NOT NULL AS would, void_trx, account_id IS NOT NULL AS account, sim_id, raw_text FROM sms_records WHERE device_id = $1 ORDER BY id", [p.id])).map((r) => ({ ...r, raw_text: secretBox.decrypt(r.raw_text) }));
  out.account = await rows('SELECT mode, balance::text, links, last_linked_at, last_sms_at, hold, hold_reason, sim_ok, baseline_auto FROM sms_accounts WHERE id = $1', [p.account]);
  out.users = []; for (const u of users) { const s = await snapshot(u); delete s.session; for (const k of ['coin_transactions', 'notifications']) s[k] = s[k].map((r) => ({ ...r, description: (r.description || '').replace(/#\d+/, '#') })); s.deposit_turnovers = s.deposit_turnovers.map((r) => ({ ...r, deposit_id: 1 })); s.req = await rows('SELECT amount::text, status FROM payment_requests WHERE user_id = $1 ORDER BY id', [u.id]); s.audit = (await rows("SELECT action, details - 'requestId' - 'userId' - 'smsRecordId' AS d FROM audit_logs WHERE action LIKE 'PAYMENT_AUTO%' AND details->>'requestId' IN (SELECT id::text FROM payment_requests WHERE user_id = $1) ORDER BY id", [u.id])).map(J).sort(); out.users.push(s); // এক SMS-এ একাধিক ডিপোজিট মেটালে অডিটের ক্রম আলাদা হতে পারে
  }
  out.nonces = (await rows('SELECT COUNT(*)::int AS n FROM sms_nonces WHERE device_id = $1', [p.id]))[0].n;
  out.alerts = (await rows("SELECT key, active FROM sms_alerts WHERE key IN ('silent:' || $1, 'hold:' || $2, 'sim:' || $2) OR key LIKE 'nosim:' || $1 || ':%' OR key LIKE '%' || $3 || '%' OR (key ~ '^(pending|approved):' AND split_part(key, ':', 2)::int IN (SELECT id FROM payment_requests WHERE user_id = ANY($4)))", [String(p.id), String(p.account), p.side + run, users.map((u) => u.id)])).map((r) => `${r.key.replace(/(?<=:)\d+/g, '#')} ${r.active}`).sort();
  return mask(J(out));
}

(async () => {
  const limits = (await q('SELECT max_per_deposit, max_user_day, max_total_day FROM sms_settings WHERE id = 1')).rows[0]; const formats = (await q('SELECT * FROM sms_formats')).rows;
  try {
    await q('UPDATE sms_settings SET max_per_deposit = 5000, max_user_day = 6000, max_total_day = 10000000 WHERE id = 1'); await q('DELETE FROM sms_formats'); for (const k of FORMATS.slice(0, 3)) await q('INSERT INTO sms_formats (format_key, template_hash) VALUES ($1,$2)', [k, BY_KEY.get(k).hash]);
    let rust = 0; let all = 0;
    for (let round = 0; round < 34; round++) {
      const type = pick(['personal', 'personal', 'agent']); const mode = pick(['on', 'on', 'on', 'watch', 'off']); const p = { A: await phone('A', { type, mode }), B: await phone('B', { type, mode }) }; const ip = `198.51.${round}.7`; const users = { A: [], B: [] }; const over = pick([{}, {}, {}, {}, { is_banned: true }]);
      for (const s of ['A', 'B']) for (let i = 0; i < 2; i++) users[s].push(await newUser(i ? over : {}));
      let balance = 1000; const steps = [];
      for (let i = 0; i < 7; i++) {
        const t = ++n; const amount = pick([500, 1000, 1500, 99.5, 250.75, 4000, 5500]); const who = rnd(2); const from = rnd(4) ? t : who + 1; const twist = pick(['', '', '', '', '', '', 'টাকা', 'নাম্বার', 'বাতিল', 'গেটওয়ে', 'নেই', 'মেটানো', 'দেরি']); const kind = pick(['in', 'in', 'in', 'in', 'in', 'out', 'odd', 'otp', 'reverse', 'cash_in', 'old', 'lost', 'late', 'catchup', 'sender', 'nosim']); const spread = type === 'agent' && kind === 'in';
        const next = spread ? balance + amount + Math.ceil(amount * 100 * 5 / 1000) / 100 : kind === 'out' ? balance - 50 : balance + amount; const at = Date.now(); const dep = twist !== 'নেই' && !['out', 'odd', 'otp'].includes(kind);
        const text = (s) => ({ out: `Send Money Tk 50.00 to ${number(s, from)} successful. Ref 1. Fee Tk 0.00. Balance Tk ${money(next)}. TrxID ${trx(s, t)} at ${dhaka(at)}`, odd: `Something new Tk 5.00 happened ${t}`, otp: `Your bKash verification code is 123456 for ${t}`, reverse: `Your payment of Tk 5.00 has been reversed. TrxID ${trx(s, Math.max(1, t - 1))} at ${dhaka(at)}`, cash_in: `Cash In Tk ${money(amount)} from ${number(s, from)} successful. Fee Tk 0.00. Balance Tk ${money(next)}. TrxID ${trx(s, t)} at ${dhaka(at)}`, old: received({ amount, from: number(s, from), balance: next, trx: trx(s, t), at: at - 100 * 60e3 }) }[kind] || (spread ? `Cash Out Tk ${money(amount)} from ${number(s, from).slice(0, 4)}XXXX${number(s, from).slice(8)} successful. Fee Tk 0.00. Balance Tk ${money(next)}. TrxID ${trx(s, t)} at ${dhaka(at)}` : received({ amount, from: number(s, from), balance: next, trx: trx(s, t), at })));
        if (['in', 'out', 'cash_in', 'old', 'late', 'catchup', 'lost'].includes(kind)) balance = Math.round(next * 100) / 100;
        if (dep) for (const s of ['A', 'B']) { const v = users[s][who]; if (twist === 'বাতিল') await deposit(s, v, { amount, i: t, from: number(s, from), status: 'rejected' }); await deposit(s, v, { amount: twist === 'টাকা' ? amount + 1 : amount, i: t, from: twist === 'নাম্বার' ? '01799999999' : `${rnd(1) ? '' : '+88'}${number(s, from)}`, status: twist === 'মেটানো' ? 'approved' : 'pending', old: twist === 'দেরি', gateway: twist === 'গেটওয়ে' ? 'x' : null }); }
        if (kind === 'lost') continue; // SMS আসেনি: শিকলে ফাঁক
        const id = crypto.randomBytes(16).toString('hex'); steps.push({ label: `${round}.${i} ${type} ${mode} ${kind} ${twist} ${amount} ${J(over)}`, ev: (s) => event(text(s), { event_id: id, received_at: at + i, source: kind === 'catchup' ? 'catchup' : 'live', ...(kind === 'sender' ? { sender: 'Friend' } : {}), ...(kind === 'nosim' ? { sim: { id: '9', slot: null } } : {}) }) });
        if (rnd(3) === 0 && steps.length > 1) steps.push(steps.splice(steps.length - 2, 1)[0]); // উল্টো ক্রমে
        if (rnd(8) === 0) steps.push(steps[steps.length - 1]); // একই SMS আবার
      }
      for (const { label, ev } of steps) {
        const [a, b] = await Promise.all([push(RUST, p.A, ev('A'), { ip }), push(NODE, p.B, ev('B'), { ip: ip.replace('.7', '.8') })]);
        ok(a.status === b.status && mask(a.body) === mask(b.body), `${label}: ${a.status} ${a.body} ≠ ${b.status} ${b.body}`); ok(shape(a) === shape(b), `${label}: হেডার\n  ${shape(a)}\n  ${shape(b)}`);
        let [s, t] = ['', '']; for (let k = 0; k < 40; k++) { [s, t] = [await state(p.A, users.A), await state(p.B, users.B)]; if (s === t) break; await wait(100); }
        ok(s === t, `${label}:\n  Rust ${s}\n  Node ${t}`); if (s !== t) { let i = 0; while (s[i] === t[i]) i++; ok(false, `  ${s.slice(Math.max(0, i - 200), i + 80)}\n  ${t.slice(Math.max(0, i - 200), i + 80)}`); break; }
      }
      all += 1; rust += (await q("SELECT COUNT(*)::int AS n FROM sms_records WHERE device_id = $1 AND auto_approved_at IS NOT NULL", [p.A.id])).rows[0].n;
    }
    ok(rust > 15, `অটো জমা খুব কম: ${rust}/${all}`);

    // ---- Node থামানো: SMS জমা, শিকল ও ডিপোজিট Rust একাই ----
    const a = await phone('A', { type: 'personal', mode: 'on' }); const u = await newUser(); const i = ++n; const d = await deposit('A', u, { amount: 500, i, from: number('A', i) }); const ev = event(received({ amount: 500, from: number('A', i), balance: 1500, trx: trx('A', i) }));
    const r = await withoutNode(() => push(RUST, a, ev, { ip: '198.51.100.31' })); const coins = async () => (await q('SELECT coins::text FROM users WHERE id = $1', [u.id])).rows[0].coins; ok(r.status === 200 && await coins() === '600.10' && (await q('SELECT status FROM payment_requests WHERE id = $1', [d])).rows[0].status === 'approved', `Node ছাড়া: ${r.status} ${r.body} ${await coins()}`);
    // ---- একই SMS একসাথে ১২ বার, দুই দরজাতেই: একবারই ----
    const j = ++n; await deposit('A', u, { amount: 700, i: j, from: number('A', j) }); const twice = event(received({ amount: 700, from: number('A', j), balance: 2200, trx: trx('A', j) })); await Promise.all(Array.from({ length: 12 }, (_, k) => push(k % 2 ? RUST : NODE, a, twice, { ip: '198.51.100.32' }))); await wait(1500); ok(await coins() === '1300.10', `একসাথে: ${await coins()}`);
    // ---- ভুল সই, পুরনো সময়, একই nonce, বদলানো বডি: কিছু জমা হয় না ----
    const k = ++n; await deposit('A', u, { amount: 300, i: k, from: number('A', k) }); const bad = event(received({ amount: 300, from: number('A', k), balance: 2500, trx: trx('A', k) })); const nonce = crypto.randomBytes(16).toString('hex'); const o = { ip: '198.51.100.33' };
    for (const [label, x] of Object.entries({ 'অন্য কী': { key: 'ab'.repeat(32) }, 'পুরনো': { ts: Date.now() - 6 * 60e3 } })) { const y = await push(RUST, a, bad, { ...o, ...x }); ok(y.status === 401 && await coins() === '1300.10', `${label}: ${y.status}`); }
    const y = await push(RUST, a, event('Friend says hi', { sender: 'Friend' }), { ...o, nonce }); const z = await push(RUST, a, bad, { ...o, nonce }); ok(y.status === 200 && z.status === 401 && await coins() === '1300.10', `nonce আবার: ${y.status} ${z.status}`);
    // ---- সীমা: মিনিটে ২৪০, দুই সার্ভার মিলিয়ে ----
    await q("INSERT INTO rate_limits (key, hits, reset_at) VALUES ('rl:sms-device:198.51.100.34', 240, NOW() + INTERVAL '1 minute') ON CONFLICT (key) DO UPDATE SET hits = 240, reset_at = EXCLUDED.reset_at"); const full = await push(RUST, a, bad, { ip: '198.51.100.34' }); ok(full.status === 429 && await coins() === '1300.10', `সীমা: ${full.status}`);
  } finally {
    await q('UPDATE sms_settings SET max_per_deposit = $1, max_user_day = $2, max_total_day = $3 WHERE id = 1', Object.values(limits)); await q('DELETE FROM sms_formats'); for (const f of formats) await q('INSERT INTO sms_formats (format_key, template_hash, confirmed_by, confirmed_at) VALUES ($1,$2,$3,$4)', [f.format_key, f.template_hash, f.confirmed_by, f.confirmed_at]);
    await wait(1500); const mine = 'IN (SELECT id FROM sms_devices WHERE name = $1)'; await q(`DELETE FROM sms_records WHERE device_id ${mine}`, [TAG]); const m = (await q(`DELETE FROM sms_accounts WHERE device_id ${mine} RETURNING payment_method_id AS m`, [TAG])).rows.map((x) => x.m); await q('DELETE FROM payment_methods WHERE id = ANY($1)', [m]); await q('DELETE FROM sms_devices WHERE name = $1', [TAG]); await q("DELETE FROM sms_alerts WHERE at > NOW() - INTERVAL '1 hour'"); await q("DELETE FROM rate_limits WHERE key LIKE 'rl:sms-device:%'");
  }
})().then(() => undefined, (e) => e).then(finish('SMS'));
