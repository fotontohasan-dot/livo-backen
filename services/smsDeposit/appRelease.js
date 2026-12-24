// services/smsDeposit/appRelease.js
// পেমেন্ট ফোনের অ্যাপের সবশেষ ভার্সন। GitHub Actions (android-app/tools/publish.py) APK বানিয়ে এখানে দেয়, ফোনগুলো heartbeat-এ
// নতুন ভার্সনের খবর পেয়ে নিজে নামায়।
//
// কে দিতে পারে: শুধু অ্যাপের signing key যার কাছে। আলাদা কোনো পাসওয়ার্ড নেই; সই যাচাই হয় নিচের public key দিয়ে, আর Android নিজেও
// একই key-তে সই করা না হলে আপডেট বসায় না। ভার্সন শুধু বাড়ে, তাই পুরনো সই আবার পাঠিয়ে লাভ নেই।
const crypto = require('crypto');
const { pool } = require('../../db');

// certificate SHA-256: 9b796f0f…7ca574f88 (Actions-এর "signing key" ধাপে দেখায়)। গোপন নয়। পাসওয়ার্ড বদলালে এটাও বদলাতে হয়।
const PUBLIC_KEY = `-----BEGIN PUBLIC KEY-----
MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE7P0CDbVMfqSdxebQetfNQz1cIhDg
T1PYor6lLVSRYmboAf3ukzswENYgZoCdLAk6bHRG6B5n5VQO2+q3Q/TMZg==
-----END PUBLIC KEY-----`;
const MAX_BYTES = 12 * 1024 * 1024;

const signedText = (version, sha256) => `sms-bridge-release\n${version}\n${sha256}`;

/** হেডারের সই ঠিক হলে { version, sha256 }, নইলে null। ফাইল পড়ার আগেই দেখা হয়। */
function verifyHeaders(get, publicKey = module.exports.PUBLIC_KEY) {
  const [version, sha256, sig] = ['x-app-version', 'x-app-sha256', 'x-app-signature'].map((h) => String(get(h) || ''));
  if (!/^[1-9]\d{0,8}$/.test(version) || !/^[0-9a-f]{64}$/.test(sha256) || !/^[A-Za-z0-9+/=]{40,200}$/.test(sig)) return null;
  try {
    return crypto.verify('sha256', Buffer.from(signedText(version, sha256)), publicKey, Buffer.from(sig, 'base64')) ? { version: Number(version), sha256 } : null;
  } catch (_) { return null; }
}

/** @returns 'saved' | 'old' (একই বা আগের ভার্সন) | 'mismatch' (ফাইল সই করা ছাপের সাথে মেলে না) */
async function save({ version, sha256 }, apk) {
  if (!Buffer.isBuffer(apk) || crypto.createHash('sha256').update(apk).digest('hex') !== sha256) return 'mismatch';
  // একটাই সারি থাকে
  const r = await pool.query(
    `INSERT INTO sms_app_release (id, version, sha256, size, apk) VALUES (1, $1, $2, $3, $4)
     ON CONFLICT (id) DO UPDATE SET version = EXCLUDED.version, sha256 = EXCLUDED.sha256, size = EXCLUDED.size, apk = EXCLUDED.apk, created_at = NOW()
      WHERE sms_app_release.version < EXCLUDED.version`, [version, sha256, Buffer.byteLength(apk), apk]);
  return r.rowCount === 1 ? 'saved' : 'old';
}

/** heartbeat-এর উত্তরে যায়; না থাকলে null */
const latest = async () => (await pool.query('SELECT version, sha256, size FROM sms_app_release WHERE id = 1')).rows[0] || null;
const file = async () => (await pool.query('SELECT version, apk FROM sms_app_release WHERE id = 1')).rows[0] || null;

module.exports = { PUBLIC_KEY, MAX_BYTES, signedText, verifyHeaders, save, latest, file };
