// services/smsDeposit/ledger.js
// ফোন থেকে আসা SMS জমা রাখা ও প্রতিটা নাম্বারের ব্যালেন্সের শিকল।
//
// শিকল: পরের SMS সেটাই, যার (নতুন ব্যালেন্স − এই লেনদেনের বদল) = এখনকার ব্যালেন্স। যেটা মেলে না সেটা 'waiting' থাকে;
// (bKash এজেন্টের SMS-এ কমিশন লেখা থাকে না, তাই ওখানে সামান্য বেশি ব্যালেন্স চলে: parser.hiddenCommission।)
// না-মেলা SMS দিয়ে শিকল কখনো এগোয় না বা নতুন করে শুরু হয় না। তাই জাল SMS-এর পরে তার সাথে মেলানো আরেকটা
// জাল SMS-ও আটকায়। ১ মিনিটেও ফাঁক না ভরলে hold: মালিককে জানানো হয়, না-মেলা SMS আটকে থাকে, মেলা SMS চলে; হারানো পুরনো SMS এসে ফাঁক ভরলে নিজে ওঠে, নইলে মালিক
// ব্যালেন্স বসালে ওঠে।
//
// সময়ের নিয়ম: শিকলের কোনো SMS তার আগেরগুলোর চেয়ে ২ মিনিটের বেশি পুরনো হতে পারে না (ORDER_MS)। hold-এ থাকলে আরও কড়া:
// এইমাত্র আসা SMS শুধু তার চেয়ে নতুন অপেক্ষমাণ SMS-কে জোড়া লাগাতে পারে।
//
// লকের ক্রম: sms_accounts → sms_records। এখানে payment_requests বা users লক হয় না; মিলানো COMMIT-এর পরে (match.js)।
const crypto = require('crypto');
const { pool } = require('../../db');
const secretBox = require('../../utils/secretBox');
const { PublicError } = require('../../utils/safeError');
const config = require('./config');
const parser = require('./parser');
const alerts = require('./alerts');

const GAP_SECONDS = 60;
const ORDER_MS = 2 * 60 * 1000;
const OLD_MS = 3 * 3600 * 1000;
const MAX_FUTURE_MS = 5 * 60 * 1000;
const { toPaisa, fromPaisa } = parser;

async function inTx(fn) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const out = await fn(client);
    await client.query('COMMIT');
    return out;
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    throw e;
  } finally {
    client.release();
  }
}

const lockAccount = async (client, id) => (await client.query('SELECT * FROM sms_accounts WHERE id = $1 FOR UPDATE', [id])).rows[0];
const label = (a) => `${String(a.provider).toUpperCase()} …${String(a.account_number).slice(-3)} (${a.account_type})`;

const ms = (t) => (t ? new Date(t).getTime() : null);
/**
 * এখনকার ব্যালেন্স থেকে শুরু করে waiting SMS-গুলোর সবচেয়ে লম্বা সাজানো ক্রম।
 * lastAt: আগে জোড়া লাগা সবচেয়ে নতুন SMS-এর সময়; held: hold-এ আছে; freshId: এইমাত্র আসা SMS।
 */
function longestPath(balance, waiting, { lastAt = null, held = false, freshId = null, agent = false } = {}) {
  // বিলের SMS-এ ব্যালেন্স নেই (known: false): পরের কোনো SMS-এর ব্যালেন্সে মিললে তবেই ধরা হয়, একা কখনো শিকল এগোয় না
  const items = waiting.map((r) => ({ id: r.id, known: r.balance !== null, delta: toPaisa(r.delta), from: toPaisa(r.balance === null ? '0' : r.balance) - toPaisa(r.delta), to: toPaisa(r.balance === null ? '0' : r.balance), at: ms(r.phone_time),
    slack: r.format_key ? parser.hiddenCommission(r.format_key, toPaisa(r.amount), r.commission === null ? null : toPaisa(r.commission)) : 0 }));
  const freshAt = held ? (items.find((x) => x.id === freshId) || { at: null }).at : null;
  const inOrder = (it, newest) => it.at === null || ((newest === null || it.at >= newest - ORDER_MS)
    && (freshAt === null || !used.has(freshId) || it.at >= freshAt));
  let best = []; let steps = 0;
  const used = new Set(); const path = [];
  // extra: এজেন্ট বিলের কমিশন পেলে তা SMS-এ লেখা থাকে না, তাই পরের ব্যালেন্স হাজারে ৫ টাকা পর্যন্ত বেশি হতে পারে
  (function walk(bal, newest, extra) {
    if (path.length > best.length && path[path.length - 1].known) best = path.slice();
    if (best.length === items.length || ++steps > 5000) return;
    for (const it of items) {
      if (used.has(it.id) || (it.known && (it.from < bal || it.from > bal + it.slack + extra)) || (!it.known && bal + it.delta < 0) || !inOrder(it, newest)) continue;
      const to = it.known ? it.to : bal + it.delta;
      used.add(it.id); path.push({ ...it, to });
      walk(to, Math.max(newest === null ? it.at : newest, it.at), it.known ? 0 : extra + (agent ? Math.ceil((-it.delta * 5) / 1000) : 0));
      used.delete(it.id); path.pop();
    }
  }(balance, ms(lastAt), 0));
  return best;
}

/** শিকল যতদূর এগোয় এগিয়ে দেয়; নতুন জোড়া লাগা SMS-এর id ফেরত। account আগেই লক করা। */
async function advance(client, account, freshId) {
  if (account.balance === null) return [];
  const waiting = (await client.query(
    "SELECT id, balance, delta, phone_time, format_key, amount, commission, source FROM sms_records WHERE account_id = $1 AND chain_state = 'waiting' ORDER BY phone_time, id LIMIT 60", [account.id])).rows;
  const path = longestPath(toPaisa(account.balance), waiting, { lastAt: account.last_linked_at, held: account.hold, freshId, agent: account.account_type === 'agent' });
  if (!path.length) return [];
  const ids = path.map((x) => x.id);
  const before = path.map((_, i) => (i ? fromPaisa(path[i - 1].to) : account.balance));
  await client.query(
    `UPDATE sms_records r SET chain_state = 'linked', balance_ok = true, chain_first = (r.id IS NOT DISTINCT FROM $2::int), prev_balance = b.prev, balance = b.after
       FROM unnest($1::int[], $3::numeric[], $4::numeric[]) AS b(id, prev, after) WHERE r.id = b.id`,
    [ids, account.links === 0 ? path.find((x) => x.known).id : null, before, path.map((x) => fromPaisa(x.to))]);
  account.balance = fromPaisa(path[path.length - 1].to);
  account.links += ids.length;
  if (waiting.some((w) => w.source === 'live' && ids.includes(w.id))) account.baseline_auto = false;
  account.last_linked_at = new Date(Math.max(ms(account.last_linked_at) || 0, ...path.map((x) => x.at)));
  await client.query('UPDATE sms_accounts SET balance = $2, links = $3, last_linked_at = $4, baseline_auto = $5, updated_at = NOW() WHERE id = $1',
    [account.id, account.balance, account.links, account.last_linked_at, account.baseline_auto]);
  // শিকল এগিয়ে গেছে, তাই এর আগের বিল আর কখনো মিলবে না
  await client.query("UPDATE sms_records SET chain_state = 'orphan' WHERE account_id = $1 AND chain_state = 'waiting' AND balance IS NULL AND phone_time < $2::timestamptz - make_interval(secs => $3)", [account.id, account.last_linked_at, ORDER_MS / 1000]);
  // হিসাব না মেলার সময়ে শিকল এগোলে তার আগের না-মেলা SMS আর কখনো জোড়া লাগে না (জাল বা ভুল); নাম্বারটা নিজে ঠিক হয়
  if (account.hold) await client.query("UPDATE sms_records SET chain_state = 'orphan' WHERE account_id = $1 AND chain_state = 'waiting' AND phone_time <= $2", [account.id, account.last_linked_at]);
  return ids;
}

/** ফাঁক ১ মিনিটের বেশি থাকলে hold (সতর্কতা ও কড়া ক্রম; মেলা SMS-এর অটো চলে); ফাঁকের কারণে হওয়া hold ফাঁক ভরলে নিজে ওঠে। 'held' | 'lifted' | null */
async function refreshHold(client, account) {
  const w = (await client.query(
    `SELECT COUNT(*)::int AS n, COALESCE(MIN(received_at) < NOW() - make_interval(secs => $2), false) AS late
       FROM sms_records WHERE account_id = $1 AND chain_state = 'waiting' AND balance IS NOT NULL`, [account.id, GAP_SECONDS])).rows[0];
  if (!account.hold && w.late) return setHold(client, account, 'gap');
  if (account.hold && account.hold_reason === 'gap' && w.n === 0) {
    await client.query('UPDATE sms_accounts SET hold = false, hold_reason = NULL, hold_at = NULL, updated_at = NOW() WHERE id = $1', [account.id]);
    account.hold = false;
    return 'lifted';
  }
  return null;
}
async function setHold(client, account, reason) {
  await client.query(
    `UPDATE sms_accounts SET hold = true, hold_at = COALESCE(hold_at, NOW()), hold_reason = $2, updated_at = NOW() WHERE id = $1`, [account.id, reason]);
  account.hold = true; account.hold_reason = reason;
  return 'held';
}

/** প্রথম (বা recordId-র) না-মেলা SMS: হিসাবে কত থাকার কথা, SMS-এ কত, ফারাক কত */
async function gapOf(db, account, recordId = null) {
  if (account.balance === null) return null;
  const w = (await db.query(
    "SELECT trx_key, balance, delta FROM sms_records WHERE account_id = $1 AND chain_state = 'waiting' AND balance IS NOT NULL AND ($2::int IS NULL OR id = $2) ORDER BY phone_time, id LIMIT 1", [account.id, recordId])).rows[0];
  if (!w) return null;
  const bills = (await db.query("SELECT COALESCE(SUM(delta), 0)::numeric(14,2) AS s FROM sms_records WHERE account_id = $1 AND chain_state = 'waiting' AND balance IS NULL", [account.id])).rows[0].s;
  const expected = toPaisa(account.balance) + toPaisa(w.delta) + toPaisa(bills);
  return { trx: w.trx_key, expected: fromPaisa(expected), actual: w.balance, diff: fromPaisa(toPaisa(w.balance) - expected) };
}

/** Telegram-এর জন্য এক লাইন; ব্যালেন্স না মেলার কারণ না হলে খালি */
async function gapNote(recordId) {
  const a = recordId && (await pool.query('SELECT a.* FROM sms_accounts a JOIN sms_records r ON r.account_id = a.id WHERE r.id = $1', [recordId])).rows[0];
  const gap = a ? await gapOf(pool, a, recordId) : null;
  return gap ? `; ব্যালেন্স থাকার কথা ${gap.expected}, SMS-এ ${gap.actual}। আসল ব্যালেন্স ফোনের SMS ব্রিজ অ্যাপে বা অ্যাডমিন পাতায় বসান` : '';
}

const HOLD_TEXT = { gap: 'ব্যালেন্স মিলছে না: মাঝের কোনো SMS আসেনি, বা কোনো SMS জাল।', conflict: 'একই TrxID-তে আলাদা তথ্যের SMS এসেছে।' };
async function announceHold(account, change) {
  if (change === 'held') {
    const gap = account.hold_reason === 'gap' ? await gapOf(pool, account) : null;
    await alerts.raise(`hold:${account.id}`, `${label(account)}: ব্যালেন্স মিলছে না`,
      [HOLD_TEXT[account.hold_reason],
        ...(gap ? [`${gap.trx ? `TrxID ${gap.trx}: ` : ''}হিসাবের চেয়ে ${gap.diff.replace('-', '')} টাকা ${gap.diff.startsWith('-') ? 'কম। মাঝে টাকা বেরিয়েছে কি না দেখুন।' : 'বেশি। মাঝে টাকা ঢুকেছে কি না দেখুন।'}`] : []),
        'শুধু না-মেলা লেনদেন আটকে আছে। পরেরগুলোও না মিললে আসল ব্যালেন্স বসান: ফোনের SMS ব্রিজ অ্যাপে, বা অ্যাডমিন → SMS ডিপোজিট পাতায়।']);
  } else if (change === 'lifted') {
    await alerts.clear(`hold:${account.id}`, `${label(account)}: ব্যালেন্স আবার মিলছে`);
  }
}

/** যে নাম্বারের সিম ফোনে নেই বা বদলেছে সেগুলোয় অটো বন্ধ; ফিরলে আবার ঠিক। sims null = ফোন সিম চিনতে পারেনি। */
async function applySims(device, sims) {
  const present = new Set((sims || []).map((s) => s.id));
  const accounts = (await pool.query('SELECT * FROM sms_accounts WHERE device_id = $1 AND removed_at IS NULL ORDER BY id', [device.id])).rows;
  for (const a of accounts) {
    const ok = present.has(a.sim_id);
    if (ok !== a.sim_ok) await pool.query('UPDATE sms_accounts SET sim_ok = $2, updated_at = NOW() WHERE id = $1', [a.id, ok]);
    if (!ok) await alerts.raise(`sim:${a.id}`, `${label(a)}: SIM পাওয়া যাচ্ছে না বা বদলেছে, অটো বন্ধ`, [`ফোন: ${device.name}`]);
    else if (!a.sim_ok) await alerts.clear(`sim:${a.id}`, `${label(a)}: SIM আবার পাওয়া গেছে`, [`ফোন: ${device.name}`]);
  }
}

const str = (v, re) => (typeof v === 'string' && re.test(v) ? v : null);
function cleanSims(list) {
  if (!Array.isArray(list)) return null;
  return list.slice(0, 4).map((s) => ({
    id: str(s && s.id, /^[\w:.-]{1,64}$/), slot: Number.isInteger(s && s.slot) && s.slot >= 0 && s.slot < 8 ? s.slot : null,
    label: String((s && s.label) || '').replace(/[<>\u0000-\u001f]/g, '').slice(0, 40)
  })).filter((s) => s.id);
}

/** ফোনের সাথে যোগাযোগ হয়েছে; চুপ থাকার অ্যালার্ট গিয়ে থাকলে ফিরেছে বলে জানায় */
async function touch(device) {
  await pool.query('UPDATE sms_devices SET last_seen_at = NOW() WHERE id = $1', [device.id]);
  await alerts.clear(`silent:${device.id}`, `ফোন "${device.name}" আবার যুক্ত হয়েছে`);
}

async function heartbeat(device, body) {
  const sims = cleanSims(body.sims);
  const int = (v, max) => (Number.isInteger(v) && v >= 0 && v <= max ? v : null);
  await pool.query(
    `UPDATE sms_devices SET battery = $2, charging = $3, app_version = COALESCE($4, app_version), queue_count = $5, permissions_ok = $6, sims = $7 WHERE id = $1`,
    [device.id, int(body.battery, 100), typeof body.charging === 'boolean' ? body.charging : null, str(body.app_version, /^[\w.+-]{1,20}$/),
      int(body.queue, 1000000), typeof body.permissions_ok === 'boolean' ? body.permissions_ok : null, JSON.stringify(sims || [])]);
  await touch(device);
  await applySims(device, sims);
  await checkPhone(device, body);
  const version = str(body.app_version, /^[\w.+-]{1,20}$/);
  if (version && device.app_version && version !== device.app_version) {
    await alerts.post(`updated:${device.id}:${version}`, { security: { icon: '📲', title: 'পেমেন্ট ফোনের অ্যাপ আপডেট হয়েছে', fields: [['ফোন', device.name], ['ভার্সন', version]] } });
  }
}

const LOW_BATTERY = 15;
/** অনুমতি উঠে গেলে SMS আসা থেমে যায়, অথচ heartbeat চলতে থাকে; তাই আলাদা করে জানানো। চার্জ কমলেও একবার। */
async function checkPhone(device, { permissions_ok: allowed, battery, charging }) {
  const phone = `ফোন "${device.name}"`;
  if (allowed === false) await alerts.raise(`perm:${device.id}`, `${phone}: অ্যাপের অনুমতি বন্ধ, SMS আসবে না`, ['ফোনে SMS ব্রিজ অ্যাপ খুলে "অনুমতি দিন" চাপুন।']);
  else if (allowed === true) await alerts.clear(`perm:${device.id}`, `${phone}: অনুমতি আবার ঠিক আছে`);
  if (!Number.isInteger(battery)) return;
  if (battery <= LOW_BATTERY && charging === false) await alerts.raise(`battery:${device.id}`, `${phone}: চার্জ ${battery}%, চার্জে নেই`, ['বন্ধ হয়ে গেলে ওই ফোনের নাম্বারে অটো হবে না। চার্জে দিন।']);
  else if (charging === true || battery >= LOW_BATTERY * 2) await alerts.clear(`battery:${device.id}`);
}

function cleanEvent(b, now = Date.now()) {
  const eventId = str(b.event_id, /^[A-Za-z0-9_-]{16,64}$/);
  const sender = str(b.sender, /^[^\u0000-\u001f]{1,40}$/);
  const text = typeof b.body === 'string' && b.body.length > 0 && b.body.length <= 2000 ? b.body : null;
  const at = Number.isSafeInteger(b.received_at) && b.received_at > 1.5e12 && b.received_at <= now + MAX_FUTURE_MS ? new Date(b.received_at) : null;
  if (!eventId || !sender || !text || !at || !['live', 'catchup'].includes(b.source)) return null;
  const sim = (b.sim && cleanSims([b.sim])[0]) || null;
  return { eventId, sender, text, at, source: b.source, sim };
}

const sameMoney = (a, b) => (a === null || a === undefined ? null : toPaisa(a)) === (b === null || b === undefined ? null : toPaisa(b));
const cents = (p) => (p === null || p === undefined ? null : fromPaisa(p));

const chainState = (account, at) => (account.balance === null || new Date(at) <= new Date(account.baseline_at) ? 'orphan' : 'waiting');
async function joinChain(client, account, recordId, at) {
  await client.query('UPDATE sms_accounts SET last_sms_at = GREATEST(COALESCE(last_sms_at, $2), $2) WHERE id = $1', [account.id, at]);
  return advance(client, account, recordId);
}
/** এই SMS-এর ব্যালেন্স থেকে হিসাব শুরু; এর পরে আসা অপেক্ষমাণ SMS থাকলে জোড়া লাগে। @returns জোড়া লাগা id */
async function startFrom(client, account, { balance, at, auto }) {
  Object.assign(account, { balance, baseline_at: at, last_linked_at: at, links: Math.max(1, account.links), baseline_auto: auto });
  await client.query("UPDATE sms_records SET chain_state = 'orphan' WHERE account_id = $1 AND chain_state = 'waiting' AND phone_time <= $2", [account.id, at]);
  await client.query('UPDATE sms_accounts SET balance = $2, baseline_at = $3, last_linked_at = $3, links = $4, baseline_auto = $5, updated_at = NOW() WHERE id = $1',
    [account.id, balance, at, account.links, auto]);
  return advance(client, account, null);
}

/**
 * নাম্বার জোড়ার পরে: ফোনের আগের SMS (৭ দিন) এই নাম্বারের হিসাবে নেওয়া। পরপর যেগুলোর ব্যালেন্স মেলে সেগুলো জোড়া লাগে,
 * আর শেষ SMS-এর ব্যালেন্স থেকে হিসাব শুরু হয়। @returns { balance, linked }
 */
async function importHistory(accountId) {
  return inTx(async (client) => {
    const account = await lockAccount(client, accountId);
    if (!account || account.removed_at || account.balance !== null) return { balance: account ? account.balance : null, linked: [] };
    const rows = (await client.query(
      `SELECT * FROM sms_records WHERE provider = $2 AND status <> 'conflict' AND phone_time > NOW() - INTERVAL '7 days'
          AND (account_id = $1 OR (account_id IS NULL AND device_id = $3 AND sim_id = $4)
            OR account_id IN (SELECT id FROM sms_accounts WHERE provider = $2 AND account_number = $5 AND account_type = $6 AND removed_at IS NOT NULL))
          AND (device_id <> $3 OR sim_id = $4) -- ভুল SIM-এ জুড়ে পরে ঠিক করলে আগের SIM-এর SMS অন্য নাম্বারের
        ORDER BY phone_time, id LIMIT 5000 FOR UPDATE`,
      [account.id, account.provider, account.device_id, account.sim_id, account.account_number, account.account_type])).rows;
    const agent = account.account_type === 'agent';
    const linked = new Map(); // id → { prev, after }
    let [balance, last, bills] = [null, null, []];
    const take = (path) => path.forEach((x, i) => linked.set(x.id, { prev: fromPaisa(i ? path[i - 1].to : balance), after: fromPaisa(x.to) }));
    const known = [];
    for (const row of rows) {
      if (row.account_id === null && row.raw_text) await readAgain(client, account, row, balance);
      if (row.delta === null) continue;
      if (row.balance === null) { bills.push(row); continue; }
      const path = balance === null ? [] : longestPath(balance, [...bills, row], { agent });
      if (path.length && path[path.length - 1].id === row.id) take(path);
      [balance, last, bills] = [toPaisa(row.balance), row, []];
      known.push(row);
    }
    if (last) {
      // শেষ কয়েকটা উল্টো ক্রমে এসে থাকলে সবশেষ ব্যালেন্সটা ঠিক করা
      const near = known.filter((x) => x.id !== last.id && !linked.has(x.id) && ms(last.phone_time) - ms(x.phone_time) <= ORDER_MS);
      const path = longestPath(balance, near, { agent });
      if (path.length) { take(path); balance = path[path.length - 1].to; }
    }
    await client.query("UPDATE sms_records SET account_id = $2, chain_state = 'orphan', balance_ok = false WHERE id = ANY($1::int[]) AND delta IS NOT NULL", [rows.map((x) => x.id), account.id]);
    const ids = [...linked.keys()];
    await client.query(
      `UPDATE sms_records r SET chain_state = 'linked', balance_ok = true, prev_balance = b.prev, balance = b.after
         FROM unnest($1::int[], $2::numeric[], $3::numeric[]) AS b(id, prev, after) WHERE r.id = b.id`,
      [ids, ids.map((id) => linked.get(id).prev), ids.map((id) => linked.get(id).after)]);
    if (!last) return { balance: null, linked: [] };
    await client.query("UPDATE sms_records SET chain_state = 'waiting' WHERE id = ANY($1::int[])", [bills.map((x) => x.id)]);
    await client.query('UPDATE sms_accounts SET last_sms_at = $2 WHERE id = $1', [account.id, rows[rows.length - 1].phone_time]);
    await startFrom(client, account, { balance: fromPaisa(balance), at: last.phone_time, auto: true });
    return { balance: account.balance, linked: ids };
  });
}
/** নাম্বার জানা না থাকায় আগে ঠিকমতো পড়া যায়নি এমন SMS, এখন ধরন জেনে আবার পড়া; row বদলে যায় */
async function readAgain(client, account, row, balance) {
  const text = secretBox.decrypt(row.raw_text);
  const p = parser.parseSms(account.provider, account.account_type, text);
  const m = p.ok ? p : parser.billMove(text) || parser.looseMove(text, balance);
  if (!m) return;
  let { trx_key: trx, status } = row;
  if (!trx && m.trxKey) {
    if ((await client.query('SELECT 1 FROM sms_records WHERE provider = $1 AND trx_key = $2', [account.provider, m.trxKey])).rowCount) return;
    trx = m.trxKey; status = p.ok && p.kind === 'in' ? 'unused' : 'used';
  }
  Object.assign(row, { trx_key: trx, status, format_key: p.formatKey || null, kind: p.kind || (m.delta < 0 ? 'out' : null), customer_number: p.customerNumber || null,
    amount: cents(m.amount), fee: cents(m.fee), commission: cents(m.commission), balance: cents(m.balance), delta: cents(m.delta) });
  await client.query(
    `UPDATE sms_records SET trx_key = $2, status = $3, format_key = $4, kind = $5, customer_number = $6, amount = $7, fee = $8, commission = $9, balance = $10, delta = $11,
       sms_time = COALESCE(sms_time, $12) WHERE id = $1`,
    [row.id, row.trx_key, row.status, row.format_key, row.kind, row.customer_number, row.amount, row.fee, row.commission, row.balance, row.delta, p.smsTime || null]);
}

/** SIM ছাড়া জমা থাকা SMS-কে তার নাম্বার দেওয়া। শুধু ব্যালেন্সের হিসাবে লাগে: source catchup, তাই অটো-অ্যাপ্রুভ হয় না। */
async function adopt(client, account, old, p) {
  await client.query(
    `UPDATE sms_records SET account_id = $2, format_key = $3, delta = $4, chain_state = $5, source = 'catchup', received_at = NOW() WHERE id = $1`,
    [old.id, account.id, p.formatKey, cents(p.delta), chainState(account, old.phone_time)]);
  const linked = await joinChain(client, account, old.id, old.phone_time);
  return { result: 'stored', linked, recordId: old.id, account, hold: await refreshHold(client, account), other: null };
}

/** আগেই জমা হওয়া ডিপোজিটের টাকা ফেরত গেছে: অডিট লগ ও মালিককে জানানোর লেখা। টাকা কাটে না, উইথড্রয়ালে হাত দেয় না। */
async function afterVoid({ matched_request_id: id, matched_user_id: userId, trx_key: trx }, outcome) {
  const dep = (await pool.query('SELECT status FROM payment_requests WHERE id = $1', [id])).rows[0];
  if (!dep || dep.status !== 'approved') return [];
  await require('../auditLog').logEvent({
    actorType: 'system', actorId: null, actorUsername: 'sms-deposit', action: 'PAYMENT_VOID_SMS', category: 'financial', riskLevel: 'high', details: { requestId: id, userId, trx, outcome }
  });
  const w = (await pool.query("SELECT COUNT(*)::int AS n FROM payment_requests WHERE user_id = $1 AND type = 'withdraw' AND status = 'pending'", [userId])).rows[0].n;
  return [`ডিপোজিট #${id}-এ এই টাকা আগেই জমা হয়েছে (user_id: ${userId})। কোম্পানির অ্যাপে মিলিয়ে দেখুন; ফেরত গেলে ডিপোজিটটা রিভার্স করুন।`,
    ...(w ? [`এই ইউজারের ${w}টা উইথড্রয়াল অপেক্ষায় আছে, আগে এটা দেখুন।`] : [])];
}

/**
 * একটা SMS জমা। ফেরত: { result: 'invalid'|'ignored'|'duplicate'|'conflict'|'unknown'|'stored', linked: [id], recordId }।
 * একই event আবার এলে কিছুই হয় না।
 */
async function ingest(device, body) {
  const ev = cleanEvent(body || {});
  if (!ev) return { result: 'invalid', linked: [] };
  const cfg = await config.getConfig();
  const provider = config.providerOf(cfg.senders, ev.sender);
  if (!provider || parser.looksSecret(ev.text)) return { result: 'ignored', linked: [] };

  const found = ev.sim && (await pool.query(
    'SELECT id, account_type FROM sms_accounts WHERE device_id = $1 AND sim_id = $2 AND provider = $3 AND removed_at IS NULL', [device.id, ev.sim.id, provider])).rows[0];
  if (!found) {
    if (ev.sim && ev.sim.slot !== null) {
      // একই ঘরে অন্য SIM: আগের নাম্বারের অটো বন্ধ
      const moved = (await pool.query(
        'UPDATE sms_accounts SET sim_ok = false, updated_at = NOW() WHERE device_id = $1 AND sim_slot = $2 AND sim_id <> $3 AND removed_at IS NULL RETURNING *',
        [device.id, ev.sim.slot, ev.sim.id])).rows;
      for (const a of moved) await alerts.raise(`sim:${a.id}`, `${label(a)}: SIM বদলেছে, অটো বন্ধ`, [`ফোন: ${device.name}`]);
    }
    await alerts.raise(`nosim:${device.id}:${provider}:${ev.sim ? ev.sim.id : 'none'}`, `${provider.toUpperCase()} SMS এসেছে, কিন্তু কোন SIM/নাম্বার তা চেনা যায়নি`,
      [`ফোন: ${device.name}`, 'অ্যাডমিন → SMS ডিপোজিট পাতায় SIM-এর সাথে নাম্বার জুড়ুন।']);
  }
  const p = parser.parseSms(provider, found ? found.account_type : null, ev.text);
  const raw = secretBox.encrypt(ev.text);
  const outcome = p.ok ? null : parser.outcomeWord(ev.text);
  const voidText = parser.VOID_TEXT[outcome];
  const trxIds = voidText ? parser.trxIdsIn(ev.text).sort() : [];

  const out = await inTx(async (client) => {
    const account = found ? await lockAccount(client, found.id) : null;
    const seen = await client.query('SELECT id FROM sms_records WHERE device_id = $1 AND event_id = $2', [device.id, ev.eventId]);
    if (seen.rows[0]) return { result: 'duplicate', linked: [], recordId: seen.rows[0].id };

    let status = p.ok ? 'unused' : 'unknown';
    let trxKey = p.ok ? p.trxKey : null;
    let other = null;
    if (p.ok) {
      await client.query('SELECT pg_advisory_xact_lock(hashtext($1))', [`sms_trx:${provider}:${p.trxKey}`]);
      const old = (await client.query('SELECT * FROM sms_records WHERE provider = $1 AND trx_key = $2 FOR UPDATE', [provider, p.trxKey])).rows[0];
      if (old) {
        const same = old.kind === p.kind && old.customer_number === p.customerNumber
          && ['amount', 'balance', 'fee', 'commission'].every((k) => sameMoney(old[k], cents(p[k])));
        const place = account && account.id;
        // নাম্বারটা সরিয়ে আবার জোড়া হয়েছে, ফোন আগের SMS আবার পাঠিয়েছে
        const gone = same && old.account_id !== null && (await client.query('SELECT 1 FROM sms_accounts WHERE id = $1 AND removed_at IS NOT NULL', [old.account_id])).rowCount > 0;
        // আগে SIM চেনা যায়নি, এখন গেছে: আগের সারিটাই এই নাম্বারের শিকলে বসে
        if (same && place && old.account_id === null && old.status !== 'conflict') return adopt(client, account, old, p);
        if (same && (!place || gone || old.account_id === null || old.account_id === place)) return { result: 'duplicate', linked: [], recordId: old.id };
        const own = account && old.account_id && old.account_id !== account.id && old.kind !== p.kind && sameMoney(old.amount, cents(p.amount));
        trxKey = null;
        if (own) {
          // নিজের দুই নাম্বারের মধ্যে টাকা সরানো: একই TrxID-তে এক পাশে যাওয়া, আরেক পাশে আসা। কোনো ডিপোজিটে লাগবে না।
          status = 'used';
          await client.query("UPDATE sms_records SET status = 'used' WHERE id = $1 AND status IN ('unused','expired')", [old.id]);
        } else {
          status = 'conflict';
          other = old.account_id;
          await client.query("UPDATE sms_records SET status = 'conflict' WHERE id = $1 AND status IN ('unused','expired')", [old.id]);
        }
      }
    }
    // ফেরত বা ব্যর্থ হওয়ার SMS আগে এসে গেছে, আসলটা পরে
    let voided = false;
    if (p.ok && status === 'unused' && p.kind === 'in') {
      voided = (await client.query('SELECT 1 FROM sms_records WHERE provider = $1 AND void_trx @> ARRAY[$2]::text[] LIMIT 1', [provider, p.trxKey])).rowCount > 0;
    }
    // ব্যালেন্স বসানোর আগে আসা SMS শিকলের বাইরে; conflict ও অচেনা কখনো শিকলে ঢোকে না
    let chain = !account || !p.ok || status === 'conflict' ? 'excluded' : chainState(account, ev.at);
    const bill = account && !p.ok ? parser.billMove(ev.text) : null;
    const move = bill || (account && !p.ok ? parser.looseMove(ev.text, account.balance === null ? null : toPaisa(account.balance)) : null);
    if (bill) {
      // একই টাকার দুটো আলাদা বিল হতে পারে, তাই চেনা হয় TrxID দিয়ে
      await client.query('SELECT pg_advisory_xact_lock(hashtext($1))', [`sms_trx:${provider}:${bill.trxKey}`]);
      const old = (await client.query('SELECT id FROM sms_records WHERE provider = $1 AND trx_key = $2', [provider, bill.trxKey])).rows[0];
      if (old) return { result: 'duplicate', linked: [], recordId: old.id };
      trxKey = bill.trxKey; status = 'used'; chain = chainState(account, ev.at);
    } else if (move && !(await client.query(
      `SELECT 1 FROM sms_records WHERE account_id = $1 AND status = 'unknown' AND amount = $2 AND balance = $3 AND delta = $4 AND phone_time > $5::timestamptz - INTERVAL '1 day' LIMIT 1`,
      [account.id, cents(move.amount), cents(move.balance), cents(move.delta), ev.at])).rowCount) chain = chainState(account, ev.at);
    const sums = move || p;
    const ins = await client.query(
      `INSERT INTO sms_records (device_id, account_id, event_id, provider, sender, format_key, kind, trx_key, customer_number, amount, fee, commission,
         balance, delta, sms_time, phone_time, raw_text, source, chain_state, status, sim_id)
       VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21) ON CONFLICT (device_id, event_id) DO NOTHING RETURNING id`,
      [device.id, account && account.id, ev.eventId, provider, ev.sender, p.formatKey || null, p.kind || (bill ? 'out' : null), trxKey, p.customerNumber || null,
        cents(sums.amount), cents(bill ? bill.fee : p.fee), cents(p.commission), cents(sums.balance), cents(sums.delta), p.smsTime || null, ev.at, raw, ev.source, chain, voided ? 'conflict' : status, ev.sim ? ev.sim.id : null]);
    if (!ins.rows[0]) return { result: 'duplicate', linked: [] };
    const recordId = ins.rows[0].id;
    const cancelled = [];
    if (trxIds.length) {
      // টাকা ফেরত গেছে বা লেনদেন ব্যর্থ: ওই TrxID দিয়ে আর অটো নয়। আগে জমা হওয়া টাকায় হাত পড়ে না, শুধু জানানো হয়।
      for (const k of trxIds) await client.query('SELECT pg_advisory_xact_lock(hashtext($1))', [`sms_trx:${provider}:${k}`]);
      await client.query('UPDATE sms_records SET void_trx = $2 WHERE id = $1', [recordId, trxIds]);
      cancelled.push(...(await client.query(
        "SELECT trx_key, matched_request_id, matched_user_id FROM sms_records WHERE provider = $1 AND trx_key = ANY($2::text[]) AND kind = 'in' ORDER BY id FOR UPDATE", [provider, trxIds])).rows);
      await client.query("UPDATE sms_records SET status = 'conflict' WHERE provider = $1 AND trx_key = ANY($2::text[]) AND kind = 'in' AND status IN ('unused','expired')", [provider, trxIds]);
    }
    let linked = []; let hold = null;
    if (account) {
      linked = await joinChain(client, account, recordId, ev.at);
      // হিসাব শুরু: প্রথম পাওয়া ব্যালেন্স। আগের SMS তোলার সময় মাঝেরটা মুছে গিয়ে থাকলে পরেরটা থেকে আবার শুরু।
      // সরাসরি আসা SMS একবার মিললে আর নিজে বদলায় না: তারপর গরমিল মানে মালিক দেখবেন।
      if (status !== 'conflict' && sums.balance !== null && sums.balance !== undefined && !linked.includes(recordId)
        && (account.balance === null || (account.baseline_auto && ev.source === 'catchup' && ev.at > new Date(account.baseline_at)))) {
        linked = linked.concat(await startFrom(client, account, { balance: cents(sums.balance), at: ev.at, auto: ev.source === 'catchup' }));
      }
      hold = await refreshHold(client, account); // দ্বন্দ্বে শুধু ওই TrxID আটকায়, নাম্বার নয়
    }
    return { result: status === 'conflict' || status === 'unknown' ? status : 'stored', linked, recordId, account, hold, other, cancelled };
  });

  if (out.account) await announceHold(out.account, out.hold);
  if (out.result === 'conflict') {
    await alerts.raise(`conflict:${provider}:${p.trxKey}`, `একই TrxID, আলাদা তথ্য (${provider.toUpperCase()})`, [`TrxID: ${p.trxKey}`, `ফোন: ${device.name}`, 'এই TrxID-তে অটো হবে না, হাতে মিলিয়ে দেখুন। বাকি লেনদেন চলবে।']);
  }
  if (out.result === 'unknown' && trxIds.length) {
    const lines = [];
    for (const x of (out.cancelled || []).filter((c) => c.matched_request_id)) lines.push(...await afterVoid(x, outcome));
    await alerts.raise(`outcome:${provider}:${trxIds.join(',')}`, `${provider.toUpperCase()}: ${voidText}`, [`TrxID: ${trxIds.join(', ')}`, ...lines, 'এই TrxID দিয়ে আর অটো হবে না।']);
  } else if (out.result === 'unknown' && Date.now() - ev.at > OLD_MS) {
    // আগের SMS তোলার সময় পুরনো অচেনা SMS নিয়ে Telegram-এ জানানো হয় না; অ্যাডমিন পাতায় থাকে
  } else if (out.result === 'unknown') {
    const shape = crypto.createHash('sha256').update(parser.maskText(ev.text)).digest('hex').slice(0, 16);
    await alerts.raise(`unknown:${provider}:${shape}`, `অচেনা ফরম্যাটের SMS (${provider.toUpperCase()})`,
      [`গঠন: ${parser.maskText(ev.text).slice(0, 400)}`, 'পুরো লেখা অ্যাডমিন → SMS ডিপোজিট পাতায়। এই SMS দিয়ে অটো হবে না।',
        ...((out.linked || []).includes(out.recordId) ? ['ব্যালেন্সের হিসাবে ধরা হয়েছে।'] : []),
        ...(parser.lacksBalance(ev.text) ? ['বিলের SMS, কিন্তু টাকা বা TrxID পড়া যায়নি। পরের SMS-গুলোর হিসাব না মিললে আসল ব্যালেন্স আবার বসান।'] : [])]);
  } else if (out.result === 'stored' && p.ok && !(await config.confirmedFormats()).has(p.formatKey)) {
    await alerts.raise(`format:${p.formatKey}:${parser.BY_KEY.get(p.formatKey).hash}`, `নতুন ফরম্যাটের আসল SMS এসেছে: ${p.formatKey}`,
      ['অ্যাডমিন → SMS ডিপোজিট পাতায় মূল লেখা ও পড়া তথ্য মিলিয়ে "ঠিক আছে" দিন। না দেওয়া পর্যন্ত অটো হবে না।']);
  }
  return { result: out.result, linked: out.linked, recordId: out.recordId };
}

/** মালিক আসল ব্যালেন্স বসালে শিকল সেখান থেকে শুরু; আগের না-মেলা SMS বাদ, hold ওঠে */
async function setBalance(accountId, raw) {
  const p = /^\d{1,10}(\.\d{1,2})?$/.test(String(raw).trim()) ? toPaisa(String(raw).trim()) : null;
  if (p === null) throw new PublicError('ব্যালেন্স সংখ্যায় দিন, যেমন 1234.50');
  const res = await inTx(async (client) => {
    const a = await lockAccount(client, accountId);
    if (!a || a.removed_at) throw new PublicError('নাম্বারটা পাওয়া যায়নি।');
    await client.query("UPDATE sms_records SET chain_state = 'orphan' WHERE account_id = $1 AND chain_state = 'waiting'", [a.id]);
    await client.query(
      `UPDATE sms_accounts SET balance = $2, baseline_at = NOW(), links = 0, last_linked_at = NULL, baseline_auto = false, hold = false, hold_reason = NULL, hold_at = NULL, updated_at = NOW() WHERE id = $1`, [a.id, fromPaisa(p)]);
    return { account: a, before: a.balance, after: fromPaisa(p) };
  });
  await alerts.clear(`hold:${accountId}`);
  return res;
}

const PROVIDER_NAME = { bkash: 'বিকাশ', nagad: 'নগদ', rocket: 'রকেট', upay: 'উপায়' };
const TYPE_NAME = { agent: 'এজেন্ট', personal: 'পার্সোনাল', merchant: 'মার্চেন্ট' };
/** ফোনের অ্যাপে দেখানোর জন্য: এই ফোনে জোড়া নাম্বার ও বটের হিসাবের ব্যালেন্স */
async function accountsOf(device) {
  const rows = (await pool.query('SELECT id, provider, account_type, account_number, balance, hold FROM sms_accounts WHERE device_id = $1 AND removed_at IS NULL ORDER BY id', [device.id])).rows;
  return rows.map((a) => ({ id: a.id, name: `${PROVIDER_NAME[a.provider]} ${TYPE_NAME[a.account_type]} …${String(a.account_number).slice(-4)}`, balance: a.balance, mismatch: a.hold }));
}
/** ফোনের অ্যাপ থেকে ব্যালেন্স বসানো: শুধু এই ফোনে জোড়া নাম্বারে। প্রতিবার অডিট লগ ও Telegram; পরের প্রথম SMS-এ অটো হয় না। */
async function setBalanceFromPhone(device, { account_id: id, balance }) {
  if (!Number.isSafeInteger(id) || typeof balance !== 'string') throw new PublicError('পাওয়া যায়নি।');
  if (!(await pool.query('SELECT 1 FROM sms_accounts WHERE id = $1 AND device_id = $2 AND removed_at IS NULL', [id, device.id])).rowCount) throw new PublicError('পাওয়া যায়নি।');
  const r = await setBalance(id, balance);
  await require('../auditLog').logEvent({
    actorType: 'system', actorId: null, actorUsername: 'sms-deposit', action: 'SMS_ACCOUNT_BALANCE_PHONE', category: 'financial', riskLevel: 'high',
    details: { account: label(r.account), deviceId: device.id, device: device.name, before: r.before, after: r.after }
  });
  await alerts.post(`balance:${id}:${crypto.randomUUID()}`, { security: { icon: '💰', title: 'ফোনের অ্যাপ থেকে ব্যালেন্স বসানো হয়েছে', fields: [['নাম্বার', label(r.account)], ['ফোন', device.name], ['আগে', r.before === null ? '—' : r.before], ['এখন', r.after]] } });
  return r;
}

/** প্রতি মিনিটে: ১ মিনিটের বেশি ফাঁক থাকলে hold */
async function checkHolds() {
  const due = (await pool.query(
    `SELECT DISTINCT a.id FROM sms_accounts a JOIN sms_records r ON r.account_id = a.id AND r.chain_state = 'waiting' AND r.balance IS NOT NULL
      WHERE NOT a.hold AND r.received_at < NOW() - make_interval(secs => $1)`, [GAP_SECONDS])).rows;
  for (const { id } of due) {
    const res = await inTx(async (client) => { const a = await lockAccount(client, id); return { a, change: await refreshHold(client, a) }; });
    await announceHold(res.a, res.change);
  }
  // আগের বার Telegram-এ না গিয়ে থাকলে আবার
  for (const a of (await pool.query('SELECT * FROM sms_accounts WHERE hold AND removed_at IS NULL')).rows) await announceHold(a, 'held');
  return due.length;
}

module.exports = { ingest, heartbeat, touch, setBalance, checkHolds, inTx, label, longestPath, gapOf, gapNote, accountsOf, setBalanceFromPhone, importHistory, cleanEvent, GAP_SECONDS };
