// services/smsDeposit/phoneView.js
// ফোনের SMS ব্রিজ অ্যাপের পাতাগুলোর তথ্য ও কাজ (routes/smsCallback.js)। সব অনুরোধ সই করা, আর ফোন শুধু নিজের নাম্বার দেখে।
// অ্যাপের লেখা ইংরেজি, তাই এখান থেকেও ছোট ইংরেজি শব্দ যায়।
const crypto = require('crypto');
const { pool } = require('../../db');
const secretBox = require('../../utils/secretBox');
const businessTime = require('../../utils/businessTime');
const { PublicError } = require('../../utils/safeError');
const { PROVIDERS, normalizeText } = require('./parser');
const admin = require('./admin');
const alerts = require('./alerts');
const ledger = require('./ledger');
const match = require('./match');

const PAGE = 30;
/** code অ্যাপে যায়; অ্যাপ সেটার লেখা দেখায় */
class PhoneError extends Error { constructor(code) { super(code); this.code = code; } }

const ownAccounts = async (device) => (await pool.query('SELECT * FROM sms_accounts WHERE device_id = $1 AND removed_at IS NULL ORDER BY sim_slot, id', [device.id])).rows;

/** heartbeat-এর সাথে: প্রতিটা নাম্বারের ব্যালেন্স, গরমিল, আর আজ কত এলো-গেল */
async function accounts(device) {
  const rows = await ownAccounts(device);
  if (!rows.length) return [];
  const today = new Map((await pool.query(
    `SELECT account_id, COALESCE(SUM(delta) FILTER (WHERE delta > 0), 0)::numeric(14,2) AS a, COALESCE(-SUM(delta) FILTER (WHERE delta < 0), 0)::numeric(14,2) AS b
       FROM sms_records WHERE account_id = ANY($1::int[]) AND balance_ok AND phone_time >= $2 GROUP BY 1`, [rows.map((x) => x.id), businessTime.startOfDay()])).rows.map((x) => [x.account_id, x]));
  const out = [];
  for (const a of rows) {
    const gap = await ledger.gapOf(pool, a);
    const t = today.get(a.id) || { a: '0.00', b: '0.00' };
    out.push({ id: a.id, provider: a.provider, type: a.account_type, number: a.account_number, slot: a.sim_slot, mode: a.mode, balance: a.balance,
      expected: gap ? gap.expected : null, actual: gap ? gap.actual : null, diff: gap ? gap.diff : null, inToday: t.a, outToday: t.b });
  }
  return out;
}

const TITLES = {
  receive: 'Received', cash_in: 'Cash In received', add_money: 'Added from bank', cash_out: 'Cash Out', send_money: 'Sent', payment: 'Payment', payment_of: 'Payment',
  payment_reserved: 'Payment', to_bank: 'Sent to bank', receive_business: 'Received', cashback: 'Cashback', recharge: 'Mobile recharge', recharge_request: 'Mobile recharge',
  agent_cash_out: 'Cash Out from customer', agent_cash_in: 'Cash In to customer', merchant_payment: 'Payment received', merchant_refund: 'Refund sent'
};
/** চেনা ফরম্যাট না হলে (বিল, কমিশন ইত্যাদি) SMS-এর লেখা থেকে */
function titleOf(r) {
  if (r.format_key) return TITLES[r.format_key.split('.')[1]] || (r.kind === 'in' ? 'Received' : 'Sent');
  const text = r.raw_text ? normalizeText(secretBox.decrypt(r.raw_text)) : '';
  for (const [re, name] of [[/^Bill /i, 'Bill paid'], [/commission/i, 'Commission'], [/refund|revers/i, 'Refund'], [/bonus|reward|cash ?back/i, 'Bonus']]) if (re.test(text)) return name;
  return Number(r.delta) >= 0 ? 'Other money in' : 'Other money out';
}
function stateOf(r) {
  if (r.matched_request_id && r.deposit_status === 'approved') return r.auto_approved_at ? 'approved_bot' : 'approved_admin';
  if (r.matched_request_id && r.deposit_status === 'reversed') return 'reversed';
  if (r.status === 'conflict') return 'review';
  if (r.kind === 'in' && r.pending_id) return 'waiting';
  if (r.chain_state === 'waiting' && r.balance !== null) return 'mismatch';
  return r.kind === 'in' && r.status === 'unused' ? 'no_deposit' : 'saved';
}

/** filter: { show: all|in|out|pending, account_id, trx, before, limit }; নতুন আগে। before = শেষ দেখা সারির id */
async function history(device, f) {
  const ids = (await ownAccounts(device)).map((a) => a.id);
  const only = Number.isSafeInteger(f.account_id) ? ids.filter((x) => x === f.account_id) : ids;
  const limit = Number.isSafeInteger(f.limit) && f.limit > 0 ? Math.min(f.limit, PAGE) : PAGE;
  const trx = typeof f.trx === 'string' ? f.trx.toUpperCase().replace(/[^A-Z0-9]/g, '').slice(0, 14) : '';
  const before = Number.isSafeInteger(f.before) ? f.before : null;
  const where = { in: 'AND r.delta > 0', out: 'AND r.delta < 0', pending: "AND r.kind = 'in' AND d.id IS NOT NULL" }[f.show] || '';
  const rows = (await pool.query(
    `SELECT r.*, m.status AS deposit_status, d.id AS pending_id FROM sms_records r
       LEFT JOIN payment_requests m ON m.id = r.matched_request_id
       LEFT JOIN LATERAL (SELECT p.id FROM payment_requests p WHERE p.type = 'deposit' AND p.status = 'pending' AND p.method = r.provider AND p.trx_key = r.trx_key LIMIT 1) d ON r.trx_key IS NOT NULL
      WHERE r.account_id = ANY($1::int[]) AND r.delta IS NOT NULL ${where}
        AND ($2 = '' OR r.trx_key LIKE $2 || '%')
        AND ($3::int IS NULL OR (r.phone_time, r.id) < (SELECT b.phone_time, b.id FROM sms_records b WHERE b.id = $3 AND b.account_id = ANY($1::int[])))
      ORDER BY r.phone_time DESC, r.id DESC LIMIT $4`, [only, trx, before, limit + 1])).rows;
  return {
    more: rows.length > limit,
    items: rows.slice(0, limit).map((r) => ({
      id: r.id, account_id: r.account_id, title: titleOf(r), incoming: Number(r.delta) >= 0, amount: r.amount, fee: r.fee, before: r.prev_balance, after: r.balance,
      at: new Date(r.phone_time).getTime(), other: r.customer_number, trx: r.trx_key, state: stateOf(r), deposit: r.matched_request_id || r.pending_id || null
    }))
  };
}

const digits = (v) => normalizeText(v).replace(/\D/g, '').replace(/^88(?=01)/, '');
async function record(device, action, title, fields, details) {
  await require('../auditLog').logEvent({
    actorType: 'system', actorId: null, actorUsername: 'sms-deposit', action, category: 'financial', riskLevel: 'high', details: { ...details, deviceId: device.id, device: device.name }
  });
  await alerts.post(`phone:${action}:${crypto.randomUUID()}`, { security: { icon: '📱', title, fields: [...fields, ['ফোন', device.name]] } });
}

/** এখনকার আসল ব্যালেন্স বসানো। প্রতিবার অডিট লগ ও Telegram। */
async function setBalance(device, { account_id: id, balance }) {
  if (!Number.isSafeInteger(id) || typeof balance !== 'string' || !(await ownAccounts(device)).some((a) => a.id === id)) throw new PhoneError('INVALID_BALANCE');
  const r = await ledger.setBalance(id, balance).catch((e) => { throw e instanceof PublicError ? new PhoneError('INVALID_BALANCE') : e; });
  await record(device, 'SMS_ACCOUNT_BALANCE_PHONE', 'ফোনের অ্যাপ থেকে ব্যালেন্স বসানো হয়েছে',
    [['নাম্বার', ledger.label(r.account)], ['আগে', r.before === null ? '—' : r.before], ['এখন', r.after]], { account: ledger.label(r.account), before: r.before, after: r.after });
}

/**
 * ফোনের একটা SIM-এ ডিপোজিট নাম্বার জোড়া। নাম্বারটা আগে সাইটের পেমেন্ট মেথডে থাকতে হয় (সেখানে 2FA লাগে), তাই ফোন যার হাতে সে নিজের
 * নাম্বার বসাতে পারে না। জোড়ার পরে অটো বন্ধ থাকে, চালু হয় শুধু অ্যাডমিন পাতা থেকে।
 */
async function addNumber(device, { sim_id: simId, provider, type, number, balance }) {
  const wanted = digits(number || '');
  if (!PROVIDERS.includes(provider) || !['personal', 'agent', 'merchant'].includes(type) || !/^01[3-9]\d{8,9}$/.test(wanted)) throw new PhoneError('INVALID_NUMBER');
  if (balance !== undefined && balance !== null && !(typeof balance === 'string' && /^\d{1,10}(\.\d{1,2})?$/.test(balance))) throw new PhoneError('INVALID_BALANCE');
  if (typeof simId !== 'string' || !(device.sims || []).some((s) => s.id === simId)) throw new PhoneError('SIM_NOT_FOUND');
  const pm = (await pool.query('SELECT id, account_number FROM payment_methods WHERE deleted_at IS NULL AND method = $1 AND account_type = $2 ORDER BY id', [provider, type])).rows
    .find((x) => digits(x.account_number) === wanted);
  if (!pm) throw new PhoneError('NUMBER_NOT_ON_SITE');
  const linked = (await pool.query(
    `SELECT a.id, a.device_id, a.sim_id, a.payment_method_id, d.status FROM sms_accounts a JOIN sms_devices d ON d.id = a.device_id
      WHERE a.removed_at IS NULL AND (a.payment_method_id = $1 OR (a.device_id = $2 AND a.sim_id = $3 AND a.provider = $4))`, [pm.id, device.id, simId, provider])).rows;
  const same = linked.find((a) => a.payment_method_id === pm.id);
  if (same && same.device_id !== device.id && same.status === 'active') throw new PhoneError('NUMBER_ON_OTHER_PHONE');
  if (linked.some((a) => a.payment_method_id !== pm.id)) throw new PhoneError('SIM_BUSY');
  let id = same && same.device_id === device.id && same.sim_id === simId ? same.id : null;
  if (!id) {
    const out = await admin.saveAccount({ sim: `${device.id}|${simId}`, payment_method_id: pm.id }, null);
    id = out.account.id;
    await match.afterSms(out.linked, null);
    await record(device, 'SMS_ACCOUNT_SAVED_PHONE', 'ফোনের অ্যাপ থেকে নাম্বার জোড়া হয়েছে (অটো বন্ধ, অ্যাডমিন পাতা থেকে চালু করুন)', [['নাম্বার', ledger.label(out.account)]], { account: ledger.label(out.account) });
  }
  if (balance) await setBalance(device, { account_id: id, balance });
}

module.exports = { accounts, history, setBalance, addNumber, PhoneError, PAGE };
