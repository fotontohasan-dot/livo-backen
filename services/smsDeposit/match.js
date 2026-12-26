// services/smsDeposit/match.js
// SMS আর ডিপোজিট মেলানো। SMS এলে ও ইউজার জমা দিলে, দুই সময়েই চলে। সন্দেহ হলে pending থাকে; এখান থেকে কখনো reject হয় না,
// আর type='deposit' ছাড়া কিছুতে হাত দেয় না।
//
// লকের ক্রম (সব পথে এক): payment_requests → users → দৈনিক সীমার advisory lock → sms_accounts → sms_records।
// টাকা যোগ হয় শুধু routes/payment.js-এর creditApprovedDeposit দিয়ে; ক্রেডিট, approved ও SMS used এক transaction-এ।
const { pool } = require('../../db');
const { runAs } = require('../dbContext');
const businessTime = require('../../utils/businessTime');
const { toPaisa, sameNumber, PROVIDERS } = require('./parser');
const config = require('./config');
const alerts = require('./alerts');
const { gapNote } = require('./ledger');

const FRESH_MS = 60 * 60 * 1000;
const FUTURE_MS = 5 * 60 * 1000;
const trxKeyOf = (r) => String(r.transaction_id || '').trim().toUpperCase();

// অ্যাডমিন ও Telegram-এর জন্য; ইউজারকে কখনো দেখানো হয় না
const REASON_TEXT = {
  busy: 'একই সময়ে SMS এসেছে, আবার চেষ্টা হবে',
  sms: 'SMS এখনো আসেনি', provider: 'অন্য কোম্পানির SMS', number: 'গ্রাহকের নাম্বার মেলেনি', amount: 'টাকার পরিমাণ মেলেনি',
  incoming: 'টাকা আসার SMS নয়', unused: 'SMS আগেই ব্যবহার হয়েছে, মেয়াদ শেষ বা দ্বন্দ্বে আছে', live: 'SMS পরে তোলা (সরাসরি আসেনি)',
  fresh: 'SMS ৬০ মিনিটের বেশি পুরনো', clock: 'SMS-এ লেখা সময় ফোনে আসার সময়ের পরের',
  submitted: 'জমা দেওয়ার পরে লেনদেন হয়েছে', returned: 'ইউজারের আগের একটা ডিপোজিটের টাকা ফেরত যাওয়ার SMS এসেছে',
  balance: 'ব্যালেন্সের শিকল মেলেনি',
  format: 'SMS-এর ফরম্যাট এখনো নিশ্চিত করা হয়নি', hold: 'নাম্বারটা hold-এ', device: 'ফোন, SIM বা নাম্বার চেনা নয় বা বন্ধ',
  user: 'ইউজার ব্যান বা মুছে ফেলা', gateway: 'গেটওয়ের ডিপোজিট', rejected: 'এই TrxID আগে রিজেক্ট করা হয়েছে', reuse: 'এই নাম্বার আগে অন্য ইউজারের ডিপোজিটে আছে',
  limit_deposit: 'এক ডিপোজিটের সীমার বেশি', limit_user: 'ইউজারের দৈনিক অটো-সীমা শেষ', limit_day: 'সব মিলিয়ে দৈনিক অটো-সীমা শেষ'
};

/** নাম্বারটা যত রূপে জমা থাকতে পারে: ১১ অঙ্ক, Rocket-এর ১২ অঙ্ক, 88/+88 সহ */
function numberVariants(n) {
  const d = String(n || '').slice(0, 11);
  if (!/^01\d{9}$/.test(d)) return [];
  const all = [d, ...'0123456789'.split('').map((x) => d + x)];
  return all.flatMap((x) => [x, `88${x}`, `+88${x}`]);
}
const baseNumber = (n) => String(n || '').replace(/^\+?88(?=01)/, '').slice(0, 11);

/** যাচাইয়ের জন্য দরকারি সব তথ্য; একটা বা অনেক ডিপোজিটের জন্য */
async function loadFacts(db, requests) {
  const keys = [...new Set(requests.map(trxKeyOf).filter(Boolean))];
  const userIds = [...new Set(requests.map((r) => r.user_id))];
  // সাইটে নাম্বারটা এখন দেখানো হচ্ছে কি না (pm.status) দেখা হয় না: গ্রাহক টাকা পাঠানোর পরে মালিক নাম্বার পাল্টাতে পারেন।
  // অটো চলবে কি না তা ঠিক করে sms_accounts.mode।
  const records = (await db.query(
    `SELECT r.*, a.mode, a.hold, a.hold_reason, a.sim_ok, a.removed_at, d.status AS device_status,
            (pm.id IS NOT NULL AND pm.deleted_at IS NULL AND pm.method = a.provider
              AND pm.account_number = a.account_number AND pm.account_type = a.account_type) AS method_ok
       FROM sms_records r
       JOIN sms_devices d ON d.id = r.device_id
       LEFT JOIN sms_accounts a ON a.id = r.account_id
       LEFT JOIN payment_methods pm ON pm.id = a.payment_method_id
      WHERE r.trx_key = ANY($1::text[])`, [keys])).rows;
  const users = new Map((await db.query('SELECT id, is_banned, deleted_at FROM users WHERE id = ANY($1::int[])', [userIds])).rows.map((u) => [u.id, u]));
  const dayStart = businessTime.startOfDay();
  const spent = (await db.query(
    'SELECT matched_user_id AS uid, SUM(amount) AS s FROM sms_records WHERE auto_approved_at >= $1 GROUP BY 1', [dayStart])).rows;
  const numbers = [...new Set(requests.flatMap((r) => numberVariants(baseNumber(r.account_number))))];
  const owners = (await db.query(
    `SELECT DISTINCT user_id, account_number FROM payment_requests
      WHERE type = 'deposit' AND status IN ('approved','reversed') AND account_number = ANY($1::text[])`, [numbers])).rows;
  const rejected = new Set((await db.query(
    "SELECT DISTINCT trx_key FROM payment_requests WHERE type = 'deposit' AND status = 'rejected' AND gateway IS NULL AND trx_key = ANY($1::text[])", [keys])).rows.map((x) => x.trx_key));
  // জমা দেওয়ার সময়। created_at-এ টাইমজোন নেই, তাই ডাটাবেস নিজেই বদলায়
  const submitted = new Map((await db.query('SELECT id, created_at::timestamptz AS at FROM payment_requests WHERE id = ANY($1::int[])', [requests.map((r) => r.id)])).rows
    .map((x) => [x.id, x.at === null ? NaN : new Date(x.at).getTime()]));
  // ১ দিনে যাদের জমা হওয়া ডিপোজিটের টাকা ফেরত, ব্যর্থ বা বাতিল হওয়ার SMS এসেছে
  const returned = new Set((await db.query(
    `SELECT DISTINCT r.matched_user_id AS uid FROM sms_records v JOIN sms_records r ON r.provider = v.provider AND r.trx_key = ANY(v.void_trx)
      WHERE v.void_trx IS NOT NULL AND v.received_at > NOW() - INTERVAL '1 day' AND r.matched_user_id = ANY($1::int[])`, [userIds])).rows.map((x) => x.uid));
  return {
    submitted, returned, rejected, cfg: await config.getConfig(db), formats: await config.confirmedFormats(db), records, users, owners,
    userSpent: new Map(spent.map((x) => [x.uid, toPaisa(x.s)])), daySpent: spent.reduce((a, x) => a + toPaisa(x.s), 0)
  };
}

/**
 * একটা ডিপোজিটের সব শর্ত। ফেরত { ok, mode, record, checks: [{ key, ok }], failed: [key] }।
 * mode: 'none' (SMS বা নাম্বার নেই) | 'off' | 'watch' | 'on'
 */
function evaluate(request, facts, now = Date.now()) {
  const key = trxKeyOf(request);
  const hits = facts.records.filter((r) => r.trx_key === key);
  const r = hits.find((x) => x.provider === request.method) || hits[0] || null;
  const checks = [];
  const check = (k, ok) => checks.push({ key: k, ok: ok === true });
  check('sms', !!r);
  if (r) {
    const amount = toPaisa(request.amount);
    const u = facts.users.get(request.user_id);
    const times = [new Date(r.phone_time).getTime(), r.sms_time ? new Date(r.sms_time).getTime() : new Date(r.phone_time).getTime()];
    check('provider', r.provider === request.method);
    check('number', sameNumber(r.provider, r.customer_number, baseNumberFull(request.account_number)));
    check('amount', toPaisa(r.amount) === amount);
    check('incoming', r.kind === 'in');
    check('unused', r.status === 'unused' && r.matched_request_id === null);
    check('live', r.source === 'live');
    check('fresh', now - Math.min(...times) <= FRESH_MS && Math.max(...times) - now <= FUTURE_MS);
    check('clock', times[1] <= times[0] + FUTURE_MS); // SMS লেখা হওয়ার আগে ফোনে আসতে পারে না
    // TrxID লেনদেনের পরেই জানা যায়, তাই জমা দেওয়ার পরের লেনদেন মেলে না
    check('submitted', !!r.sms_time && times[1] <= facts.submitted.get(request.id) + FUTURE_MS);
    check('balance', r.balance_ok === true && r.chain_state === 'linked');
    check('format', facts.formats.has(r.format_key));
    // হিসাব না মিললে (gap) শুধু না-মেলা SMS আটকায় ('balance'); পুরো নাম্বার থামে না
    check('hold', r.account_id !== null && (r.hold === false || r.hold_reason === 'gap'));
    check('device', r.account_id !== null && r.removed_at === null && r.device_status === 'active' && r.sim_ok === true && r.method_ok === true);
    check('user', !!u && !u.is_banned && !u.deleted_at);
    check('gateway', !request.gateway && !request.gateway_tran_id);
    check('rejected', !facts.rejected.has(key));
    check('returned', !facts.returned.has(request.user_id));
    // Cash In-এ নাম্বারটা দোকান বা এজেন্টের: একই এজেন্ট থেকে অনেকের, অনেকবার টাকা আসা স্বাভাবিক
    check('reuse', /\.cash_in$/.test(r.format_key) || !facts.owners.some((o) => o.user_id !== request.user_id && baseNumber(o.account_number) === baseNumber(request.account_number)));
    check('limit_deposit', amount <= facts.cfg.max_per_deposit * 100);
    check('limit_user', (facts.userSpent.get(request.user_id) || 0) + amount <= facts.cfg.max_user_day * 100);
    check('limit_day', facts.daySpent + amount <= facts.cfg.max_total_day * 100);
  }
  const failed = checks.filter((c) => !c.ok).map((c) => c.key);
  return { ok: !!r && failed.length === 0 && request.type === 'deposit' && request.status === 'pending', mode: r && r.mode ? r.mode : 'none', record: r, checks, failed };
}
const baseNumberFull = (n) => String(n || '').replace(/^\+?88(?=01)/, '');

/**
 * একটা pending ডিপোজিট মেলানোর চেষ্টা। সব শর্ত সত্য আর mode 'on' হলে একই transaction-এ ক্রেডিট।
 * @returns {Promise<{ outcome: 'approved'|'would'|'pending'|'skip', failed?: string[], mode?: string }>}
 */
async function matchDeposit(requestId) {
  for (let i = 0; i < 3; i++) {
    const out = await tryMatch(requestId);
    if (out) return out;
  }
  return { outcome: 'pending', failed: ['busy'], mode: 'none' }; // প্রতি মিনিটের কাজ আবার চেষ্টা করে
}

/** @returns null = লক করা SMS আর যাচাই করা SMS এক নয় (ঠিক এই মুহূর্তে এসেছে বা বদলেছে): লক নিয়ে আবার */
async function tryMatch(requestId) {
  const client = await pool.connect();
  let done = null; let out = { outcome: 'skip' };
  try {
    await client.query('BEGIN');
    const request = (await client.query("SELECT * FROM payment_requests WHERE id = $1 AND type = 'deposit' FOR UPDATE", [requestId])).rows[0];
    if (!request || request.status !== 'pending' || !PROVIDERS.includes(request.method)) { await client.query('ROLLBACK'); return out; }
    const rec = (await client.query('SELECT id, account_id FROM sms_records WHERE provider = $1 AND trx_key = $2', [request.method, trxKeyOf(request)])).rows[0];
    if (rec) {
      await client.query('SELECT id FROM users WHERE id = $1 FOR UPDATE', [request.user_id]);
      await client.query("SELECT pg_advisory_xact_lock(hashtext('sms_auto_limits'))");
      if (rec.account_id) await client.query('SELECT id FROM sms_accounts WHERE id = $1 FOR UPDATE', [rec.account_id]);
      await client.query('SELECT id FROM sms_records WHERE id = $1 FOR UPDATE', [rec.id]);
    }
    const v = evaluate(request, await loadFacts(client, [request]));
    if (v.record && v.record.provider === request.method && (!rec || v.record.id !== rec.id || v.record.account_id !== rec.account_id)) {
      await client.query('ROLLBACK');
      return null;
    }
    out = { outcome: 'pending', failed: v.failed, mode: v.mode, recordId: v.record ? v.record.id : null };
    if (v.ok && v.mode === 'on') {
      const used = await client.query(
        `UPDATE sms_records SET status = 'used', matched_request_id = $2, matched_user_id = $3, auto_approved_at = NOW()
          WHERE id = $1 AND status = 'unused' AND matched_request_id IS NULL`, [v.record.id, request.id, request.user_id]);
      if (used.rowCount !== 1) throw new Error('sms record already used');
      const { creditApprovedDeposit } = require('../../routes/payment');
      const extra = await creditApprovedDeposit(client, request);
      done = { request, record: v.record, ...extra };
      out = { outcome: 'approved', failed: [], mode: 'on' };
    } else if (v.ok && v.mode === 'watch') {
      await client.query('UPDATE sms_records SET would_request_id = $2, would_approve_at = COALESCE(would_approve_at, NOW()) WHERE id = $1', [v.record.id, request.id]);
      out = { outcome: 'would', failed: [], mode: 'watch' };
    }
    await client.query('COMMIT');
  } catch (e) {
    done = null;
    await client.query('ROLLBACK').catch(() => {});
    throw e;
  } finally {
    client.release();
  }
  if (done) await afterApproved(done);
  return out;
}

/** COMMIT ও release-এর পরে: রেফারেল, ইউজারের নোটিফিকেশন, অডিট, Telegram। কোনোটার ভুলে টাকা বদলায় না। */
async function afterApproved({ request, record, notification }) {
  const safe = async (name, fn) => { try { await fn(); } catch (e) { console.error(`sms auto approve ${name} error:`, e.message); } };
  await safe('referral', () => require('../referralRewards').afterDepositCommit(request.user_id, request.id));
  await safe('notify', () => {
    const notify = require('../notify');
    notify.emitToUser(request.user_id, notification);
    notify.emitBadgeUpdate(request.user_id);
  });
  await safe('audit', () => require('../auditLog').logEvent({
    actorType: 'system', actorId: null, actorUsername: 'sms-deposit', action: 'PAYMENT_AUTO_APPROVED', category: 'financial', riskLevel: 'high',
    details: { requestId: request.id, userId: request.user_id, amount: request.amount, method: request.method, smsRecordId: record.id }
  }));
  await safe('telegram', async () => {
    const { escapeHtml } = require('../telegramApi');
    const u = (await pool.query('SELECT username FROM users WHERE id = $1', [request.user_id])).rows[0];
    await alerts.post(`approved:${request.id}`, { text: [
      '🤖✅ <b>অটো অ্যাপ্রুভ হয়েছে (SMS মিলেছে)</b>', `রেফারেন্স: <code>#${request.id}</code>`,
      `ইউজার: ${escapeHtml(u ? u.username : '')} (user_id: ${request.user_id})`, `পরিমাণ: ${escapeHtml(request.amount)} টাকা${require('../../utils/takaWords').takaNote(request.amount)}`,
      `মেথড: ${escapeHtml(request.method)}`, `ট্রানজ্যাকশন আইডি: <code>${escapeHtml(request.transaction_id)}</code>`
    ].join('\n') });
  });
}

/** সামনের Rust সার্ভার ডিপোজিট জমা করেছে (server-rs/src/sms.rs): COMMIT-এর পরের কাজ */
async function paidByRust({ request, record, notice }) {
  const one = async (sql, id) => (await pool.query(sql, [id])).rows[0];
  const [req, rec, note] = [await one("SELECT * FROM payment_requests WHERE id = $1 AND status = 'approved'", request), await one('SELECT * FROM sms_records WHERE id = $1', record), await one('SELECT id, title, message, type, is_read, created_at FROM notifications WHERE id = $1', notice)];
  if (req && rec && rec.matched_request_id === req.id) await afterApproved({ request: req, record: rec, notification: note });
}

/** হাতে (প্যানেল, bulk, Telegram) বা অন্য পথে অনুমোদনের transaction-এর ভেতরে: মেলা SMS-ও used। reversal হলেও used থাকে। */
async function markUsedOnApprove(client, request) {
  if (request.type !== 'deposit' || !PROVIDERS.includes(request.method) || !trxKeyOf(request)) return;
  await client.query(
    `UPDATE sms_records SET status = 'used', matched_request_id = $1, matched_user_id = $2
      WHERE provider = $3 AND trx_key = $4 AND kind = 'in' AND matched_request_id IS NULL`,
    [request.id, request.user_id, request.method, trxKeyOf(request)]);
}

/** ডিপোজিট আগেই হাতে অনুমোদিত, SMS পরে এসেছে */
async function settleApproved(requestId) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const p = (await client.query("SELECT * FROM payment_requests WHERE id = $1 AND type = 'deposit' AND status IN ('approved','reversed') FOR UPDATE", [requestId])).rows[0];
    if (p) await markUsedOnApprove(client, p);
    await client.query('COMMIT');
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    throw e;
  } finally {
    client.release();
  }
}

const reasonText = (failed) => (failed || []).map((k) => REASON_TEXT[k]).filter(Boolean).join('; ');

/** SMS জমা হওয়ার পরে; newId = এইমাত্র আসা SMS (মেলেনি জানানো হয় শুধু ওটার জন্য, একবার) */
async function afterSms(ids, newId) {
  for (const id of [...new Set([...(ids || []), newId].filter(Boolean))]) {
    const dep = (await pool.query(
      `SELECT p.id, p.status FROM sms_records r JOIN payment_requests p ON p.type = 'deposit' AND p.method = r.provider AND p.trx_key = r.trx_key
        WHERE r.id = $1 AND r.kind = 'in' AND r.status IN ('unused','expired') AND p.status IN ('pending','approved','reversed') LIMIT 1`, [id])).rows[0];
    if (!dep) continue;
    if (dep.status !== 'pending') { await settleApproved(dep.id); continue; }
    const out = await matchDeposit(dep.id);
    if (id === newId) { await auditCheck(dep.id, out); await notifyPending(dep.id, out, newId); }
  }
}
/** অটো না হলে কোন শর্ত মেলেনি তা অডিট লগে (অনুমোদন হলে PAYMENT_AUTO_APPROVED); নাম্বার বা SMS-এর লেখা যায় না */
async function auditCheck(requestId, out) {
  if (out.outcome !== 'pending' && out.outcome !== 'would') return;
  await require('../auditLog').logEvent({
    actorType: 'system', actorId: null, actorUsername: 'sms-deposit', action: 'PAYMENT_AUTO_CHECKED', category: 'financial', riskLevel: 'low',
    details: { requestId, outcome: out.outcome, mode: out.mode, failed: out.failed || [] }
  });
}
async function notifyPending(requestId, out, recordId) {
  if (out.outcome !== 'pending' && out.outcome !== 'would') return;
  if (out.mode !== 'on' && out.mode !== 'watch') return;
  const note = out.outcome === 'would' ? 'সব মিলেছে: "চালু" থাকলে অ্যাপ্রুভ হতো' : `অটো হয়নি: ${reasonText(out.failed)}${await gapNote(recordId)}${await receivedOn(recordId)}`;
  await alerts.post(`pending:${requestId}:${recordId}`, { requestId, note });
}

/** অন্তত একটা নাম্বারে 'চালু' বা 'শুধু দেখা' আছে কি না (এই কোম্পানির) */
async function isWatched(method) {
  const r = await pool.query("SELECT 1 FROM sms_accounts WHERE provider = $1 AND mode <> 'off' AND removed_at IS NULL LIMIT 1", [method]);
  return !!r.rows[0];
}

/**
 * ইউজার ডিপোজিট জমা দেওয়ার পরে (COMMIT ও release-এর পরে)। কখনো throw করে না।
 * @returns {Promise<{ approved: boolean, note: string|null }>} note শুধু অ্যাডমিনের Telegram-এ যায়
 */
async function onDepositCreated(requestId, method) {
  try {
    return await runAs('job', async () => {
      if (!PROVIDERS.includes(method) || !(await isWatched(method))) return { approved: false, note: null };
      const out = await matchDeposit(requestId);
      await auditCheck(requestId, out);
      if (out.outcome === 'approved') return { approved: true, note: null };
      if (out.outcome === 'would') return { approved: false, note: 'সব মিলেছে: "চালু" থাকলে অ্যাপ্রুভ হতো' };
      return { approved: false, note: out.failed ? `অটো হয়নি: ${reasonText(out.failed)}${await gapNote(out.recordId)}${await receivedOn(out.recordId)}` : null };
    });
  } catch (e) {
    console.error('sms deposit match error:', e.message);
    return { approved: false, note: null };
  }
}

/** প্রতি মিনিটে: সার্ভার মাঝপথে থেমে গিয়ে বাদ পড়া মিল আবার */
async function retryMissed() {
  const rows = (await pool.query(
    `SELECT DISTINCT p.id, p.status FROM sms_records r
       JOIN payment_requests p ON p.type = 'deposit' AND p.method = r.provider AND p.trx_key = r.trx_key
       LEFT JOIN sms_accounts a ON a.id = r.account_id
      WHERE r.kind = 'in' AND r.matched_request_id IS NULL AND r.received_at > NOW() - INTERVAL '1 day'
        AND ((p.status IN ('approved','reversed') AND r.status IN ('unused','expired'))
          OR (p.status = 'pending' AND r.status = 'unused' AND r.balance_ok AND r.source = 'live'
              AND (a.mode = 'on' OR (a.mode = 'watch' AND r.would_approve_at IS NULL)) AND r.phone_time > NOW() - INTERVAL '1 hour'))
      ORDER BY p.id LIMIT 50`)).rows;
  for (const r of rows) {
    try {
      if (r.status === 'pending') await matchDeposit(r.id); else await settleApproved(r.id);
    } catch (e) { console.error('sms deposit retry error:', e.message); }
  }
  return rows.length;
}

/** Telegram-এর জন্য: SMS কোন নাম্বারে এসেছে */
async function receivedOn(recordId) {
  const a = recordId && (await pool.query('SELECT a.provider, a.account_number, a.account_type FROM sms_records r JOIN sms_accounts a ON a.id = r.account_id WHERE r.id = $1', [recordId])).rows[0];
  return a ? `; যে নাম্বারে এসেছে: ${a.account_number} (${a.provider} ${{ agent: 'এজেন্ট', personal: 'পার্সোনাল', merchant: 'মার্চেন্ট' }[a.account_type]})` : '';
}

/**
 * প্রতি মিনিটে: সম্ভবত ফেক ডিপোজিট মালিককে একবার জানানো (Approve/Reject বোতামসহ)। ডিপোজিট pending-ই থাকে।
 *   ১) SMS এসেছে, কিন্তু টাকাটা ব্যালেন্সে যোগ হয়নি   ২) ১০ মিনিটেও TrxID-র কোনো SMS আসেনি, অথচ ওই কোম্পানির সব ফোন চালু
 */
async function reportFakes() {
  const rows = (await pool.query(
    `SELECT p.id, r.id AS sms FROM payment_requests p
       LEFT JOIN sms_records r ON r.provider = p.method AND r.trx_key = p.trx_key
       LEFT JOIN sms_accounts a ON a.id = r.account_id
      WHERE p.type = 'deposit' AND p.status = 'pending' AND p.gateway IS NULL AND p.created_at > NOW() - INTERVAL '1 day'
        AND NOT EXISTS (SELECT 1 FROM sms_alerts x WHERE x.key = 'fake:' || p.id)
        AND EXISTS (SELECT 1 FROM sms_accounts w WHERE w.provider = p.method AND w.mode <> 'off' AND w.removed_at IS NULL AND w.baseline_at < p.created_at)
        AND ((r.kind = 'in' AND NOT r.balance_ok AND r.chain_state IN ('waiting','orphan') AND a.balance IS NOT NULL
              AND r.phone_time > a.baseline_at AND r.received_at < NOW() - INTERVAL '2 minutes')
          OR (r.id IS NULL AND p.created_at < NOW() - INTERVAL '10 minutes'
              AND NOT EXISTS (SELECT 1 FROM sms_accounts w JOIN sms_devices d ON d.id = w.device_id
                WHERE w.provider = p.method AND w.mode <> 'off' AND w.removed_at IS NULL
                  AND (d.status <> 'active' OR d.last_seen_at IS NULL OR d.last_seen_at < NOW() - INTERVAL '10 minutes' OR d.permissions_ok IS FALSE OR NOT w.sim_ok))))
      ORDER BY p.id LIMIT 20`)).rows;
  for (const x of rows) {
    await alerts.post(`fake:${x.id}`, { requestId: x.id, note: (x.sms
      ? '🚨 ফেক হতে পারে: SMS এসেছে, কিন্তু টাকাটা ব্যালেন্সে যোগ হয়নি (বা মাঝের কোনো SMS আসেনি)। অ্যাপে মিলিয়ে দেখুন।'
      : '🚨 ফেক হতে পারে: ১০ মিনিটেও এই TrxID-র কোনো SMS আপনার কোনো জোড়া নাম্বারে আসেনি। অ্যাপে মিলিয়ে দেখুন।') + await receivedOn(x.sms) });
  }
  return rows.length;
}

/** অ্যাডমিন পাতা: pending ডিপোজিটের id → { mode, ok, checks }। SMS ডিপোজিট বসানো না থাকলে খালি। */
async function explain(requests) {
  const list = requests.filter((r) => r.status === 'pending' && r.type === 'deposit' && PROVIDERS.includes(r.method)).slice(0, 500);
  if (!list.length || !(await pool.query('SELECT 1 FROM sms_accounts WHERE removed_at IS NULL LIMIT 1')).rows[0]) return new Map();
  const full = (await pool.query('SELECT * FROM payment_requests WHERE id = ANY($1::int[])', [list.map((r) => r.id)])).rows;
  const facts = await loadFacts(pool, full);
  return new Map(full.map((r) => { const v = evaluate(r, facts); return [r.id, { mode: v.mode, ok: v.ok, checks: v.checks }]; }));
}

module.exports = { evaluate, loadFacts, matchDeposit, markUsedOnApprove, afterSms, paidByRust, onDepositCreated, retryMissed, reportFakes, explain, reasonText, numberVariants, REASON_TEXT, FRESH_MS };
