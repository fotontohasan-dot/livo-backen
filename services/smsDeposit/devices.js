// services/smsDeposit/devices.js
// ফোন জোড়া লাগানো, প্রতিটা অনুরোধের সই যাচাই, ফোন বাতিল।
const crypto = require('crypto');
const { pool } = require('../../db');
const secretBox = require('../../utils/secretBox');
const { PublicError } = require('../../utils/safeError');

const CODE_MINUTES = 10;
const CODE_ATTEMPTS = 5;
const SKEW_MS = 5 * 60 * 1000;
const ALPHABET = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789'; // O/0, I/1/L নেই: ফোনে হাতে লেখা হয়
const UUID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;
const NONCE_RE = /^[A-Za-z0-9_-]{16,64}$/;

const sha256 = (v) => crypto.createHash('sha256').update(v).digest('hex');
const randomCode = (n) => Array.from({ length: n }, () => ALPHABET[crypto.randomInt(ALPHABET.length)]).join('');
/** দৈর্ঘ্য আলাদা হলেও সময় একই: দুটোরই ছাপ তুলনা */
const safeEqual = (a, b) => crypto.timingSafeEqual(crypto.createHash('sha256').update(String(a)).digest(), crypto.createHash('sha256').update(String(b)).digest());

const cleanName = (raw) => String(raw || '').replace(/[\u0000-\u001f\u007f<>]/g, ' ').replace(/\s+/g, ' ').trim().slice(0, 60);

/** একবারের কোড (XXXX-XXXX-XXXX): প্রথম ৪ অক্ষর সারি খোঁজে, বাকি ৮টা গোপন (ডাটাবেসে শুধু ছাপ)। ১০ মিনিট চলে। */
async function createPairCode(deviceName, adminId) {
  const name = cleanName(deviceName);
  if (!name) throw new PublicError('ফোনের একটা নাম দিন।');
  if (!secretBox.isAvailable()) throw new PublicError('এনক্রিপশন কী সেট নেই, তাই ফোন জোড়া লাগানো যাচ্ছে না।');
  for (let i = 0; i < 5; i++) {
    const selector = randomCode(4);
    const secret = randomCode(8);
    const r = await pool.query(
      `INSERT INTO sms_pair_codes (selector, code_hash, device_name, created_by, expires_at)
       VALUES ($1, $2, $3, $4, NOW() + make_interval(mins => $5)) ON CONFLICT (selector) DO NOTHING RETURNING expires_at`,
      [selector, sha256(selector + secret), name, adminId, CODE_MINUTES]);
    if (r.rows[0]) return { code: `${selector}-${secret.slice(0, 4)}-${secret.slice(4)}`, expiresAt: r.rows[0].expires_at, name };
  }
  throw new Error('pair code: selector পাওয়া যায়নি');
}

/** কোড ঠিক হলে { deviceId, key }, নইলে null। ভুল চেষ্টা গোনা হয়, কোড একবারই চলে। */
async function pair(rawCode, appVersion) {
  const code = String(rawCode || '').toUpperCase().replace(/[\s-]/g, '');
  if (!/^[A-Z0-9]{12}$/.test(code)) return null;
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const row = (await client.query('SELECT * FROM sms_pair_codes WHERE selector = $1 FOR UPDATE', [code.slice(0, 4)])).rows[0];
    // কেন ঢুকতে পারল না তা অ্যাডমিন পাতায় দেখা যায় (health.js); ফোন সব ক্ষেত্রে একই উত্তর পায়
    const matches = !!row && safeEqual(sha256(code), row.code_hash);
    const locked = !!row && row.attempts >= CODE_ATTEMPTS;
    const expired = !!row && new Date(row.expires_at) <= new Date();
    if (!row || row.used_at || locked || expired || !matches) {
      if (!row || row.used_at) await client.query('UPDATE sms_settings SET unknown_code_at = NOW() WHERE id = 1');
      else {
        const result = locked || (!matches && !expired && row.attempts + 1 >= CODE_ATTEMPTS) ? 'locked' : (matches ? 'expired' : 'wrong');
        await client.query('UPDATE sms_pair_codes SET attempts = attempts + $2, last_try = $3, last_try_at = NOW() WHERE id = $1', [row.id, !matches && !locked && !expired ? 1 : 0, result]);
      }
      await client.query('COMMIT');
      return null;
    }
    const deviceId = crypto.randomUUID();
    const key = crypto.randomBytes(32).toString('hex');
    const d = (await client.query(
      `INSERT INTO sms_devices (device_uid, name, key_enc, app_version, created_by) VALUES ($1, $2, $3, $4, $5) RETURNING id`,
      [deviceId, row.device_name, secretBox.encrypt(key), appVersion, row.created_by])).rows[0];
    await client.query('UPDATE sms_pair_codes SET used_at = NOW(), device_id = $2 WHERE id = $1', [row.id, d.id]);
    await client.query('COMMIT');
    return { deviceId, key, id: d.id, name: row.device_name };
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    throw e;
  } finally {
    client.release();
  }
}

const signingString = (method, path, ts, nonce, body) => [method, path, ts, nonce, sha256(body)].join('\n');
const sign = (key, method, path, ts, nonce, body) => crypto.createHmac('sha256', Buffer.from(key, 'hex')).update(signingString(method, path, ts, nonce, body)).digest('hex');

/**
 * সই যাচাই। যেকোনো ভুলে { reason } (শুধু ভেতরের লগে), ঠিক হলে { device }।
 * nonce জমা হয় সই মেলার পরে, তাই কী ছাড়া কেউ টেবিল ভরাতে পারে না।
 */
async function authenticate(req, rawBody, now = Date.now()) {
  const [uid, ts, nonce, sig] = ['x-sms-device', 'x-sms-timestamp', 'x-sms-nonce', 'x-sms-signature'].map((h) => String(req.get(h) || ''));
  if (!UUID_RE.test(uid) || !/^\d{13}$/.test(ts) || !NONCE_RE.test(nonce) || !/^[0-9a-f]{64}$/.test(sig)) return { reason: 'headers' };
  if (Math.abs(now - Number(ts)) > SKEW_MS) return { reason: 'timestamp' };
  const device = (await pool.query("SELECT * FROM sms_devices WHERE device_uid = $1 AND status = 'active'", [uid])).rows[0];
  const key = device && device.key_enc ? secretBox.decrypt(device.key_enc) : null;
  // অচেনা ফোনেও একই পরিমাণ কাজ হয়
  const expected = sign(/^[0-9a-f]{64}$/.test(key || '') ? key : crypto.randomBytes(32).toString('hex'), req.method, req.originalUrl, ts, nonce, rawBody);
  if (!crypto.timingSafeEqual(Buffer.from(expected, 'hex'), Buffer.from(sig, 'hex')) || !key) return { reason: device ? 'signature' : 'device' };
  const fresh = await pool.query(
    `INSERT INTO sms_nonces (device_id, nonce, expires_at) VALUES ($1, $2, NOW() + INTERVAL '15 minutes') ON CONFLICT DO NOTHING`, [device.id, nonce]);
  if (fresh.rowCount !== 1) return { reason: 'nonce' };
  return { device };
}

/** বাতিল: কী মুছে যায়, এই ফোনের সব নাম্বারে অটো বন্ধ */
async function revoke(id, adminId) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const r = await client.query(
      `UPDATE sms_devices SET status = 'revoked', key_enc = NULL, revoked_at = NOW(), revoked_by = $2 WHERE id = $1 AND status = 'active' RETURNING id, name`, [id, adminId]);
    if (!r.rows[0]) { await client.query('ROLLBACK'); throw new PublicError('ফোনটা পাওয়া যায়নি বা আগেই বাতিল।'); }
    await client.query("UPDATE sms_accounts SET mode = 'off', updated_at = NOW() WHERE device_id = $1 AND mode <> 'off'", [id]);
    await client.query('COMMIT');
    return r.rows[0];
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    throw e;
  } finally {
    client.release();
  }
}

module.exports = { CODE_MINUTES, CODE_ATTEMPTS, SKEW_MS, createPairCode, pair, authenticate, revoke, sign, signingString };
