// services/passwordHash.js
// সব পাসওয়ার্ড, PIN ও ব্যাকআপ কোডের hash বানানো ও মেলানো শুধু এখানে।
//
// পড়া: পুরনো bcrypt ও নতুন Argon2id দুটোই সবসময় চলে।
// লেখা: ARGON2_WRITE=true হলে Argon2id, নইলে bcrypt। আগে এই কোড চালু করে সব ঠিক দেখে তারপর এটা চালু করতে হয়;
//       তাহলে আগের সংস্করণে ফিরলেও (যেটা দুটোই পড়ে) কেউ আটকায় না। চালু থাকলে সফল লগইনে পুরনো hash চুপচাপ নতুন হয়।
const bcrypt = require('bcryptjs');
const argon2 = require('@node-rs/argon2');
const { pool } = require('../db');
const { BCRYPT_COST } = require('../utils/passwordPolicy');

const ARGON = { algorithm: 2 /* Argon2id */, memoryCost: 19456, timeCost: 2, parallelism: 1 };
const MAX_PARALLEL = 2; // প্রতিটা ১৯ MiB নেয়; ৫১২ MB সার্ভারে মেমরি বাঁধা রাখতে
const LOGIN_FLOOR_MS = 400; // দুই ধরনের hash-এর সময় আলাদা, তাই লগইনের উত্তর অন্তত এতক্ষণে যায়
const writesArgon = () => String(process.env.ARGON2_WRITE || '').toLowerCase() === 'true';
const isArgon = (hash) => typeof hash === 'string' && hash.startsWith('$argon2id$');

let running = 0;
const waiting = [];
async function limited(fn) {
  if (running >= MAX_PARALLEL) await new Promise((r) => waiting.push(r)); // জায়গাটা আগেরজন সরাসরি হাতে দেয়
  else running += 1;
  try { return await fn(); } finally { const next = waiting.shift(); if (next) next(); else running -= 1; }
}

async function hash(plain, bcryptCost = BCRYPT_COST) {
  if (writesArgon()) return limited(() => argon2.hash(String(plain), ARGON));
  return bcrypt.hash(String(plain), bcryptCost);
}

/** মিললে true। hash না থাকলে, ভাঙা হলে বা অচেনা হলে false */
async function verify(plain, stored) {
  if (typeof plain !== 'string' || typeof stored !== 'string' || !stored) return false;
  if (!isArgon(stored)) return bcrypt.compare(plain, stored);
  try { return await limited(() => argon2.verify(stored, plain)); } catch (_) { return false; }
}

const dummy = {};
const dummyHash = () => { const k = writesArgon(); dummy[k] = dummy[k] || hash('dummy-password-for-constant-time-compare'); return dummy[k]; };
dummyHash().catch(() => {}); // আগেই বানানো, যাতে প্রথম অনুরোধ আলাদা সময় না নেয়

/** লগইনের মেলানো: ইউজার না থাকলেও (stored খালি) একই কাজ ও একই সময়, তাই সময় দেখে অ্যাকাউন্ট আছে কি না বোঝা যায় না */
async function verifyLogin(plain, stored) {
  const floor = writesArgon() ? new Promise((r) => setTimeout(r, LOGIN_FLOOR_MS)) : null;
  const ok = await verify(typeof plain === 'string' ? plain : '', stored || await dummyHash());
  if (floor) await floor;
  return !!stored && ok;
}

const needsRehash = (stored) => writesArgon() && !(isArgon(stored) && stored.includes(`$m=${ARGON.memoryCost},t=${ARGON.timeCost},p=${ARGON.parallelism}$`));

// মাঝখানে পাসওয়ার্ড বদলে গেলে পুরনোটা আর মেলে না, তাই নতুন পাসওয়ার্ড কখনো চাপা পড়ে না
const UPGRADE = {
  user: 'UPDATE users SET password = $1 WHERE id = $2 AND password = $3',
  agent: 'UPDATE agents SET password_hash = $1 WHERE id = $2 AND password_hash = $3',
  pin: 'UPDATE users SET withdraw_pin_hash = $1 WHERE id = $2 AND withdraw_pin_hash = $3'
};

/** সফল যাচাইয়ের পর ডাকা হয়; এখন যে hash জমা আছে সেটা ফেরায়। ব্যর্থ হলেও লগইন আটকায় না */
async function upgrade(kind, id, plain, stored) {
  if (!needsRehash(stored)) return stored;
  try {
    const next = await hash(plain);
    return (await pool.query(UPGRADE[kind], [next, id, stored])).rowCount === 1 ? next : stored;
  } catch (e) {
    console.error('password rehash error:', e.message);
    return stored;
  }
}

module.exports = { hash, verify, verifyLogin, upgrade, needsRehash, isArgon, writesArgon, ARGON, MAX_PARALLEL };
