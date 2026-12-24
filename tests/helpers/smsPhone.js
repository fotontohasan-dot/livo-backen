// tests/helpers/smsPhone.js
// নকল পেমেন্ট ফোন: জোড়া লাগানো, সই করা অনুরোধ, আর bKash personal-এর বানানো SMS। কোনো আসল নাম্বার বা SMS নেই।
const crypto = require('crypto');
const { pool } = require('../../db');
const { freshRequest, uniqueUsername, uniquePhone } = require('./app');
const devices = require('../../services/smsDeposit/devices');
const { BY_KEY } = require('../../services/smsDeposit/parser');
const { runAs } = require('../../services/dbContext');
const alerts = require('../../services/smsDeposit/alerts');

const rnd = (n = 10) => crypto.randomBytes(12).toString('hex').toUpperCase().slice(0, n);
const money = (v) => Number(v).toFixed(2);
const dhaka = (ms) => { const d = new Date(ms + 6 * 3600 * 1000).toISOString(); return `${d.slice(8, 10)}/${d.slice(5, 7)}/${d.slice(0, 4)} ${d.slice(11, 16)}`; };

async function call(phone, name, body, over = {}) {
  const raw = over.raw || JSON.stringify(body);
  const path = `/wallet-callback/sms/${name}`;
  const ts = String(over.ts || Date.now()); const nonce = over.nonce || crypto.randomBytes(16).toString('hex');
  const sig = over.sig || devices.sign(over.key || phone.key, 'POST', over.signPath || path, ts, nonce, over.signBody || raw);
  const res = await freshRequest().post(path).set({ 'Content-Type': 'application/json', 'X-Sms-Device': phone.uid, 'X-Sms-Timestamp': ts, 'X-Sms-Nonce': nonce, 'X-Sms-Signature': sig }).responseType(over.binary ? 'blob' : '').send(raw);
  if (!over.noWait) await alerts.idle(); // পেছনে পাঠানো Telegram
  return res;
}

/** জোড়া লাগানো ফোন + এক SIM + এক নাম্বার; balance বসানো ও প্রথম SMS এসে গেছে (primed) */
async function newPhone({ provider = 'bkash', type = 'personal', mode = 'on', balance = 1000, primed = true } = {}) {
  const { code } = await runAs('job', () => devices.createPairCode('test phone', null));
  const res = await freshRequest().post('/wallet-callback/sms/pair').send({ code, app_version: '1.0.0' });
  const phone = { uid: res.body.device_id, key: res.body.key, sim: { id: '1', slot: 0 }, provider };
  phone.deviceId = (await pool.query('SELECT id FROM sms_devices WHERE device_uid = $1', [phone.uid])).rows[0].id;
  phone.number = uniquePhone();
  phone.methodId = (await pool.query("INSERT INTO payment_methods (method, account_number, account_type, status) VALUES ($1,$2,$3,'active') RETURNING id", [provider, phone.number, type])).rows[0].id;
  phone.accountId = (await pool.query(
    `INSERT INTO sms_accounts (device_id, sim_id, sim_slot, provider, payment_method_id, account_number, account_type, mode, balance, baseline_at)
     VALUES ($1,'1',0,$2,$3,$4,$5,$6,$7,NOW() - INTERVAL '2 hours') RETURNING id`, [phone.deviceId, provider, phone.methodId, phone.number, type, mode, balance])).rows[0].id;
  phone.balance = balance;
  for (const k of ['bkash.receive', 'bkash.send_money', 'bkash.agent_cash_out', 'rocket.receive']) {
    await pool.query('INSERT INTO sms_formats (format_key, template_hash) VALUES ($1,$2) ON CONFLICT (format_key) DO UPDATE SET template_hash = EXCLUDED.template_hash', [k, BY_KEY.get(k).hash]);
  }
  if (primed) { const r = await sms(phone, { amount: 1 }); if (r.status !== 200) throw new Error(r.text); }
  return phone;
}

/** টাকা আসার SMS-এর লেখা; phone.balance এগোয় (advance: false দিলে নয়) */
function receiveText(phone, { amount, trx = rnd(), from = '01700000001', balance, at = Date.now(), fee = 0 }) {
  if (balance === undefined) { phone.balance = Number((phone.balance + amount - fee).toFixed(2)); balance = phone.balance; }
  return `You have received Tk ${money(amount)} from ${from}. Fee Tk ${money(fee)}. Balance Tk ${money(balance)}. TrxID ${trx} at ${dhaka(at)}`;
}
const event = (phone, body, over = {}) => ({ event_id: crypto.randomBytes(16).toString('hex'), sender: 'bKash', body, received_at: Date.now(), source: 'live', sim: phone.sim, ...over });
const sms = (phone, opts, over) => call(phone, 'event', event(phone, receiveText(phone, opts), over));

async function newUser() {
  const id = (await pool.query("INSERT INTO users (username, phone, password, coins) VALUES ($1,$2,'x',0) RETURNING id", [uniqueUsername('sms'), uniquePhone()])).rows[0].id;
  await pool.query("INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, status) VALUES ($1,'deposit','bank',1000,$2,'approved')", [id, 'SMSB' + rnd()]);
  return id;
}
async function newDeposit(over = {}) {
  const d = { userId: over.userId || await newUser(), trx: over.trx || rnd(), amount: 500, from: over.from || uniquePhone(), method: 'bkash', type: 'deposit', ...over };
  d.id = (await pool.query(`INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, account_number, status) VALUES ($1,$2,$3,$4,$5,$6,'pending') RETURNING id`,
    [d.userId, d.type, d.method, d.amount, d.trx, d.from])).rows[0].id;
  return d;
}
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins);
const status = async (id) => (await pool.query('SELECT status FROM payment_requests WHERE id = $1', [id])).rows[0].status;
const record = async (trx) => (await pool.query('SELECT * FROM sms_records WHERE trx_key = $1', [trx])).rows[0];
const account = async (phone) => (await pool.query('SELECT * FROM sms_accounts WHERE id = $1', [phone.accountId])).rows[0];

/** শেয়ার করা টেস্ট DB: পরের suite-এ চালু ফোন বা নাম্বার না থাকে */
async function cleanupSms() {
  await alerts.idle();
  await pool.query('TRUNCATE sms_records, sms_accounts, sms_nonces, sms_pair_codes, sms_devices, sms_formats, sms_alerts RESTART IDENTITY CASCADE');
  await pool.query("UPDATE sms_settings SET max_per_deposit = 5000, max_user_day = 20000, max_total_day = 100000");
}
module.exports = { call, newPhone, sms, event, receiveText, newUser, newDeposit, coins, status, record, account, cleanupSms, rnd, dhaka };
