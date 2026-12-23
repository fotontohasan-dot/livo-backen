// utils/secretBox.js
// সংবেদনশীল মান at-rest এনক্রিপ্ট করার সাধারণ হেল্পার (AES-256-GCM)।
//
// `services/telegramConfig.js`-এ ঠিক এই কাজটার একটা কপি ছিল, শুধু বট টোকেনের
// জন্য। TOTP সিক্রেটেও একই সুরক্ষা দরকার, তাই লজিকটা এখানে তুলে আনা হলো —
// একই ফরম্যাট, একই কী-ফলব্যাক, যাতে দুই জায়গায় দুরকম আচরণ না হয়।
//
// তখন দ্বিতীয় ফ্যাক্টর আর দ্বিতীয় থাকে না, পাসওয়ার্ডের মতো একই জায়গায় বসে থাকে।
//
// ফরম্যাট: "v1:<iv>:<authTag>:<ciphertext>" (সবগুলো base64)। GCM ব্যবহার করায়
// ডিক্রিপশনের সময় টেম্পারিং ধরা পড়ে।

const crypto = require('crypto');

const PREFIX = 'v1';

// লেখা হয় তালিকার প্রথম সেট করা কী দিয়ে; পড়ার সময় একে একে সবগুলো চেষ্টা হয়, তাই পরে
// SETTINGS_ENCRYPTION_KEY বসালে আগের কী দিয়ে লেখা মানও খোলে।
const KEY_NAMES = ['SETTINGS_ENCRYPTION_KEY', 'TELEGRAM_SETTINGS_KEY', 'BACKUP_ENCRYPTION_KEY', 'SESSION_SECRET'];
// কী বদলানোর সময় আগের মান এখানে: শুধু পড়া, কখনো লেখা নয় (docs/ENV_RENDER.md)
const PREVIOUS_KEY_NAMES = ['SETTINGS_ENCRYPTION_KEY_PREVIOUS', 'BACKUP_ENCRYPTION_KEY_PREVIOUS'];

function keyring() {
  const seen = new Set();
  const out = [];
  for (const name of [...KEY_NAMES, ...PREVIOUS_KEY_NAMES]) {
    const raw = process.env[name];
    if (!raw || seen.has(raw)) continue;
    seen.add(raw);
    out.push(Object.assign(crypto.createHash('sha256').update(String(raw)).digest(), { keyName: name }));
  }
  return out;
}

const getKey = () => keyring().find((k) => KEY_NAMES.includes(k.keyName)) || null;

function isAvailable() {
  return !!getKey();
}

/** মানটি ইতিমধ্যে এনক্রিপ্ট করা কি না — মাইগ্রেশনে পুরনো প্লেইনটেক্সট চেনার জন্য। */
function isEncrypted(value) {
  return typeof value === 'string' && value.startsWith(PREFIX + ':') && value.split(':').length === 4;
}

function encrypt(plain) {
  const key = getKey();
  if (!key) {
    throw new Error('এনক্রিপশন কী পাওয়া যায়নি — SETTINGS_ENCRYPTION_KEY (বা SESSION_SECRET) সেট করুন।');
  }
  const iv = crypto.randomBytes(12);
  const cipher = crypto.createCipheriv('aes-256-gcm', key, iv);
  const enc = Buffer.concat([cipher.update(String(plain), 'utf8'), cipher.final()]);
  return [PREFIX, iv.toString('base64'), cipher.getAuthTag().toString('base64'), enc.toString('base64')].join(':');
}

/**
 * encrypt()-এর বিপরীত।
 *
 * পুরনো প্লেইনটেক্সট মান (এনক্রিপশন চালুর আগে সেভ হওয়া) হুবহু ফেরত দেওয়া হয়,
 * যাতে ইতিমধ্যে 2FA সেট করা অ্যাডমিনরা রিলিজের সাথে সাথে লক-আউট না হন।
 * কী বদলে গেলে বা ডেটা করাপ্ট হলে null — throw করে না, কারণ কলাররা সাধারণত
 * লগইন পথে থাকে আর সেখানে ক্র্যাশ করার চেয়ে "ভুল কোড" বলা নিরাপদ।
 */
function decrypt(packed) {
  return open(packed).value;
}

/**
 * decrypt()-এর মতোই, সঙ্গে current: এখনকার লেখার কী দিয়েই লেখা কি না
 * (false হলে পরের সেভে নতুন কী দিয়ে আবার লেখা দরকার) এবং keyName: কোন env কী-তে খুলল।
 */
function open(packed) {
  if (!packed || typeof packed !== 'string') return { value: null, current: false };
  if (!isEncrypted(packed)) return { value: packed, current: false }; // পুরনো প্লেইনটেক্সট — ব্যাকওয়ার্ড কম্প্যাটিবল
  const keys = keyring();
  const [, iv, tag, body] = packed.split(':').map((part) => Buffer.from(part, 'base64'));
  for (let i = 0; i < keys.length; i++) {
    try {
      const decipher = crypto.createDecipheriv('aes-256-gcm', keys[i], iv, { authTagLength: 16 });
      decipher.setAuthTag(tag);
      return { value: Buffer.concat([decipher.update(body), decipher.final()]).toString('utf8'), current: i === 0, keyName: keys[i].keyName };
    } catch (_) { /* পরের কী */ }
  }
  if (keys.length) console.error('secretBox: ডিক্রিপ্ট করা যায়নি (এনক্রিপশন কী পরিবর্তিত হয়েছে?)');
  return { value: null, current: false };
}

module.exports = { encrypt, decrypt, open, isEncrypted, isAvailable };
