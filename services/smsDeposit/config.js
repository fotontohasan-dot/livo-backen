// services/smsDeposit/config.js
// সীমা, অফিসিয়াল sender-এর তালিকা ও নিশ্চিত করা ফরম্যাট। ক্যাশ নেই: প্রতিবার ডাটাবেস থেকে, যাতে বদল সাথে সাথে চলে।
const crypto = require('crypto');
const { pool } = require('../../db');
const { PublicError } = require('../../utils/safeError');
const { parseNumber } = require('../../utils/numberRules');
const { PROVIDERS, TEMPLATES, BY_KEY } = require('./parser');

const LIMIT_KEYS = ['max_per_deposit', 'max_user_day', 'max_total_day'];
const LIMIT_RULE = { min: 0, max: 10000000, decimals: 0 };

async function getConfig(db = pool) {
  const r = (await db.query('SELECT max_per_deposit, max_user_day, max_total_day, senders FROM sms_settings WHERE id = 1')).rows[0];
  if (!r) throw new Error('sms_settings নেই');
  return { ...Object.fromEntries(LIMIT_KEYS.map((k) => [k, Number(r[k])])), senders: r.senders };
}

async function saveLimits(body, adminId) {
  const v = LIMIT_KEYS.map((k) => parseNumber(body[k], LIMIT_RULE));
  if (v.includes(null)) throw new PublicError('সীমা শুধু পূর্ণ সংখ্যায় দিন।');
  const before = await getConfig();
  await pool.query(
    'UPDATE sms_settings SET max_per_deposit = $1, max_user_day = $2, max_total_day = $3, updated_by = $4, updated_at = NOW() WHERE id = 1', [...v, adminId]);
  return { before: LIMIT_KEYS.map((k) => before[k]), after: v };
}

/** sender হুবহু মেলে কি না (বড়-ছোট হাতের অক্ষরসহ); মিললে provider */
function providerOf(senders, sender) {
  const hits = PROVIDERS.filter((p) => Array.isArray(senders[p]) && senders[p].includes(sender));
  return hits.length === 1 ? hits[0] : null;
}

// ছদ্মবেশী অনুবাদ অ্যাপের গেট পিন। অ্যাপের core/Gate.kt-এর হ্যাশের সাথে হুবহু এক।
const GATE_SALT = 'bet420.gate.v1\n';
const gatePinHash = (pin) => crypto.createHash('sha256').update(GATE_SALT + pin).digest('hex');
async function getGatePinHash(db = pool) {
  const r = (await db.query('SELECT gate_pin_hash FROM sms_settings WHERE id = 1')).rows[0];
  return r ? r.gate_pin_hash : null;
}
async function setGatePin(pin, adminId) {
  if (!/^[0-9]{4,8}$/.test(String(pin || ''))) throw new PublicError('পিন ৪ থেকে ৮ অঙ্কের সংখ্যা হতে হবে।');
  await pool.query('UPDATE sms_settings SET gate_pin_hash = $1, updated_by = $2, updated_at = NOW() WHERE id = 1', [gatePinHash(pin), adminId]);
}

const SENDER_RE = /^[A-Za-z0-9][A-Za-z0-9 ._-]{1,19}$/;
// সাধারণ ফোন নাম্বার কখনো অফিসিয়াল sender নয় (যে কেউ ওই নাম্বার থেকে SMS পাঠাতে পারে)
const LOOKS_PHONE = /^\+?\d{9,}$/;
async function saveSenders(body, adminId) {
  const senders = {};
  for (const p of PROVIDERS) {
    const list = [...new Set(String(body[`senders_${p}`] || '').split(',').map((s) => s.trim()).filter(Boolean))];
    if (list.length > 10 || list.some((s) => !SENDER_RE.test(s) || LOOKS_PHONE.test(s))) {
      throw new PublicError('sender নাম ঠিক নয়। কমা দিয়ে আলাদা করুন; সাধারণ ফোন নাম্বার চলবে না।');
    }
    senders[p] = list;
  }
  const all = Object.values(senders).flat();
  if (new Set(all).size !== all.length) throw new PublicError('একই sender দুই জায়গায় দেওয়া যাবে না।');
  const before = (await getConfig()).senders;
  await pool.query('UPDATE sms_settings SET senders = $1, updated_by = $2, updated_at = NOW() WHERE id = 1', [JSON.stringify(senders), adminId]);
  return { before, after: senders };
}

/** মালিকের নিশ্চিত করা, আর কোডে এখনো একই আছে, এমন ফরম্যাট */
async function confirmedFormats(db = pool) {
  const r = await db.query('SELECT format_key, template_hash FROM sms_formats');
  return new Set(r.rows.filter((x) => BY_KEY.has(x.format_key) && BY_KEY.get(x.format_key).hash === x.template_hash).map((x) => x.format_key));
}

/** recordId: যে আসল SMS দেখে মালিক ঠিক বলেছেন; সেটা এই ফরম্যাটেরই হতে হবে */
async function confirmFormat(key, recordId, adminId) {
  const t = BY_KEY.get(String(key));
  const id = Number(recordId);
  if (!t || !Number.isSafeInteger(id) || id <= 0) throw new PublicError('ফরম্যাট পাওয়া যায়নি।');
  const rec = await pool.query("SELECT id FROM sms_records WHERE id = $1 AND format_key = $2 AND status <> 'unknown'", [id, t.key]);
  if (!rec.rows[0]) throw new PublicError('এই ফরম্যাটের কোনো আসল SMS এখনো আসেনি।');
  await pool.query(
    `INSERT INTO sms_formats (format_key, template_hash, confirmed_by, record_id) VALUES ($1, $2, $3, $4)
     ON CONFLICT (format_key) DO UPDATE SET template_hash = EXCLUDED.template_hash, confirmed_by = EXCLUDED.confirmed_by,
       record_id = EXCLUDED.record_id, confirmed_at = NOW()`, [t.key, t.hash, adminId, id]);
  return t.key;
}
async function unconfirmFormat(key) {
  await pool.query('DELETE FROM sms_formats WHERE format_key = $1', [String(key)]);
}

module.exports = { LIMIT_KEYS, getConfig, saveLimits, saveSenders, getGatePinHash, setGatePin, gatePinHash, providerOf, confirmedFormats, confirmFormat, unconfirmFormat, TEMPLATES };
