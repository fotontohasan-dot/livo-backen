// services/keyRotation.js
// এনক্রিপ্ট করে রাখা মানগুলো SETTINGS_ENCRYPTION_KEY দিয়ে আবার লেখা, যাতে SESSION_SECRET শুধু সেশনের কাজে থাকে
// ও স্বাধীনভাবে বদলানো যায় (docs/ENV_RENDER.md)। KYC ও ব্যাকআপের নিজের কী আছে, তাই তালিকায় নেই।
// পাসওয়ার্ড-রিসেট কোড অল্প সময়ের; কী বদলালে শুধু অপেক্ষমাণ কোড আবার নিতে হয়।
const { pool } = require('../db');
const secretBox = require('../utils/secretBox');

const TARGET_KEY = 'SETTINGS_ENCRYPTION_KEY';
const MIN_LENGTH = 32;

// নামগুলো স্থির, বাইরের কোনো মান SQL-এ যায় না
const STORES = [
  { table: 'users', pk: 'id', column: 'totp_secret' },
  { table: 'agents', pk: 'id', column: 'totp_secret' },
  { table: 'provider_settings', pk: 'env_key', column: 'value', where: 'is_secret = true' },
  { table: 'telegram_settings', pk: 'id', column: 'bot_token_enc' },
  { table: 'live_casino_accounts', pk: 'id', column: 'login_password_enc' },
  { table: 'dbg_accounts', pk: 'id', column: 'login_password_enc' },
  { table: 'sms_devices', pk: 'id', column: 'key_enc' },
  { table: 'sms_records', pk: 'id', column: 'raw_text' }
];

const targetReady = () => String(process.env[TARGET_KEY] || '').length >= MIN_LENGTH;

async function rowsOf(s) {
  const r = await pool.query(
    `SELECT ${s.pk} AS pk, ${s.column} AS value FROM ${s.table}
      WHERE ${s.column} IS NOT NULL AND ${s.column} <> ''${s.where ? ` AND ${s.where}` : ''}`);
  return r.rows;
}

/** { total, onTarget, onSession, other, unreadable }: onSession শূন্য হলে SESSION_SECRET-এর ওপর কোনো ডেটা নির্ভর করে না */
async function status() {
  const out = { ready: targetReady(), total: 0, onTarget: 0, onSession: 0, other: 0, unreadable: 0 };
  for (const s of STORES) {
    for (const row of await rowsOf(s)) {
      const box = secretBox.open(row.value);
      out.total++;
      if (box.value === null) out.unreadable++;
      else if (box.keyName === TARGET_KEY) out.onTarget++;
      else if (box.keyName === 'SESSION_SECRET') out.onSession++;
      else out.other++;
    }
  }
  return out;
}

/** যা অন্য কী-তে (বা খোলা) আছে তা TARGET_KEY দিয়ে আবার লেখে। যেটা খোলে না তাতে হাত দেয় না। বারবার চালানো নিরাপদ। */
async function reencrypt() {
  if (!targetReady()) return { ok: false, moved: 0 };
  let moved = 0;
  for (const s of STORES) {
    for (const row of await rowsOf(s)) {
      const box = secretBox.open(row.value);
      if (box.value === null || box.keyName === TARGET_KEY) continue;
      const next = secretBox.encrypt(box.value);
      if (secretBox.decrypt(next) !== box.value) throw new Error('re-encryption check failed');
      // পুরনো মান মিললেই বদল, যাতে একই সময়ের নতুন সেভ মুছে না যায়
      const u = await pool.query(
        `UPDATE ${s.table} SET ${s.column} = $1 WHERE ${s.pk} = $2 AND ${s.column} = $3`, [next, row.pk, row.value]);
      moved += u.rowCount;
    }
  }
  return { ok: true, moved };
}

module.exports = { status, reencrypt, targetReady, TARGET_KEY, STORES };
