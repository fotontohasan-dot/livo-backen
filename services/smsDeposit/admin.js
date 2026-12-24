// services/smsDeposit/admin.js
// অ্যাডমিনের "SMS ডিপোজিট" পাতার তথ্য ও বদল (routes/smsAdmin.js)।
const { pool } = require('../../db');
const secretBox = require('../../utils/secretBox');
const { PublicError } = require('../../utils/safeError');
const { PROVIDERS, BY_KEY } = require('./parser');
const config = require('./config');

const num = (v) => { const n = Number(v); if (!Number.isSafeInteger(n) || n <= 0) throw new PublicError('পাওয়া যায়নি।'); return n; };
const withRaw = (r) => ({ ...r, raw: r.raw_text ? secretBox.decrypt(r.raw_text) : null, raw_text: undefined });

async function pageData() {
  const q = async (sql, args) => (await pool.query(sql, args)).rows;
  const devices = await q(`SELECT id, name, status, last_seen_at, battery, charging, app_version, queue_count, permissions_ok, sims, created_at, revoked_at,
      (status = 'active' AND COALESCE(last_seen_at, created_at) < NOW() - INTERVAL '15 minutes') AS silent
    FROM sms_devices WHERE status = 'active' OR revoked_at > NOW() - INTERVAL '30 days' ORDER BY status, id DESC LIMIT 50`);
  const accounts = await q(`SELECT a.*, d.name AS device_name, d.status AS device_status, d.sims,
      (pm.deleted_at IS NULL AND pm.status = 'active' AND pm.account_number = a.account_number AND pm.account_type = a.account_type AND pm.method = a.provider) AS method_ok,
      (SELECT COUNT(*)::int FROM sms_records r WHERE r.account_id = a.id AND r.chain_state = 'waiting') AS waiting
    FROM sms_accounts a JOIN sms_devices d ON d.id = a.device_id JOIN payment_methods pm ON pm.id = a.payment_method_id
    WHERE a.removed_at IS NULL ORDER BY a.id`);
  const methods = await q(`SELECT id, method, account_number, account_type FROM payment_methods
    WHERE deleted_at IS NULL AND method = ANY($1::text[]) ORDER BY method, id`, [PROVIDERS]);
  const FIELDS = `r.id, r.provider, r.sender, r.format_key, r.kind, r.trx_key, r.customer_number, r.amount, r.fee, r.commission, r.balance, r.sms_time, r.phone_time,
    r.received_at, r.source, r.status, r.balance_ok, r.matched_request_id, r.auto_approved_at, r.would_request_id`;
  const unknown = (await q(`SELECT ${FIELDS}, r.raw_text FROM sms_records r WHERE r.status IN ('unknown','conflict') ORDER BY r.id DESC LIMIT 30`)).map(withRaw);
  const samples = (await q(`SELECT DISTINCT ON (r.format_key) ${FIELDS}, r.raw_text FROM sms_records r
    WHERE r.format_key IS NOT NULL AND r.raw_text IS NOT NULL ORDER BY r.format_key, r.id DESC`)).map(withRaw);
  const confirmed = await config.confirmedFormats();
  const recent = await q(`SELECT ${FIELDS}, a.account_number FROM sms_records r LEFT JOIN sms_accounts a ON a.id = r.account_id ORDER BY r.id DESC LIMIT 30`);
  const cfg = await config.getConfig();
  return {
    devices, accounts, methods, unknown, recent, cfg, providers: PROVIDERS,
    formats: samples.filter((s) => BY_KEY.has(s.format_key)).map((s) => ({ ...s, confirmed: confirmed.has(s.format_key) })).sort((a, b) => a.confirmed - b.confirmed),
    totalFormats: BY_KEY.size, confirmedCount: confirmed.size
  };
}

/** SIM-এর সাথে ডিপোজিট নাম্বার জোড়া। আগে জোড়া থাকলে নতুন ফোন/SIM-এ যায়; তখন অটো বন্ধ ও ব্যালেন্স আবার বসাতে হয়। */
async function saveAccount(body, adminId) {
  const m = /^(\d{1,9})\|([\w:.-]{1,64})$/.exec(String(body.sim || ''));
  if (!m) throw new PublicError('ফোন ও SIM বেছে নিন।');
  const dev = (await pool.query("SELECT id, name, sims FROM sms_devices WHERE id = $1 AND status = 'active'", [num(m[1])])).rows[0];
  const sim = dev && (dev.sims || []).find((s) => s.id === m[2]);
  if (!sim) throw new PublicError('এই SIM ফোনে এখন পাওয়া যাচ্ছে না। অ্যাপ খুলে এক মিনিট পরে আবার দেখুন।');
  const pm = (await pool.query('SELECT id, method, account_number, account_type FROM payment_methods WHERE id = $1 AND deleted_at IS NULL AND method = ANY($2::text[])',
    [num(body.payment_method_id), PROVIDERS])).rows[0];
  if (!pm) throw new PublicError('ডিপোজিট নাম্বার বেছে নিন।');
  const args = [dev.id, sim.id, sim.slot, pm.method, pm.id, pm.account_number, pm.account_type, adminId];
  try {
    const r = await pool.query(
      `INSERT INTO sms_accounts (device_id, sim_id, sim_slot, provider, payment_method_id, account_number, account_type, created_by)
       VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
       ON CONFLICT (payment_method_id) WHERE removed_at IS NULL DO UPDATE SET device_id = EXCLUDED.device_id, sim_id = EXCLUDED.sim_id, sim_slot = EXCLUDED.sim_slot,
         provider = EXCLUDED.provider, account_number = EXCLUDED.account_number, account_type = EXCLUDED.account_type, mode = 'off', balance = NULL,
         baseline_at = NULL, links = 0, hold = false, hold_reason = NULL, hold_at = NULL, sim_ok = true, updated_at = NOW()
       RETURNING *`, args);
    return { account: r.rows[0], device: dev.name };
  } catch (e) {
    if (e.code === '23505') throw new PublicError('এই SIM-এ এই কোম্পানির আরেকটা নাম্বার জোড়া আছে। আগে সেটা সরান।');
    throw e;
  }
}

async function setMode(id, mode) {
  if (!['off', 'watch', 'on'].includes(mode)) throw new PublicError('ভুল অবস্থা।');
  const r = await pool.query(
    `UPDATE sms_accounts a SET mode = $2, updated_at = NOW() FROM (SELECT id, mode FROM sms_accounts WHERE id = $1 FOR UPDATE) old
      WHERE a.id = old.id AND a.removed_at IS NULL AND ($2 = 'off' OR a.balance IS NOT NULL) RETURNING a.*, old.mode AS before`, [num(id), mode]);
  if (!r.rows[0]) throw new PublicError('নাম্বারটা নেই, বা এখনো ব্যালেন্স বসানো হয়নি।');
  return r.rows[0];
}

/** বড় বোতাম: সব নাম্বারে অটো বন্ধ */
async function stopAll() {
  return (await pool.query("UPDATE sms_accounts SET mode = 'off', updated_at = NOW() WHERE mode <> 'off'")).rowCount;
}

async function removeAccount(id) {
  const r = await pool.query("UPDATE sms_accounts SET mode = 'off', removed_at = NOW(), updated_at = NOW() WHERE id = $1 AND removed_at IS NULL RETURNING *", [num(id)]);
  if (!r.rows[0]) throw new PublicError('নাম্বারটা পাওয়া যায়নি।');
  return r.rows[0];
}

module.exports = { pageData, saveAccount, setMode, stopAll, removeAccount, num };
