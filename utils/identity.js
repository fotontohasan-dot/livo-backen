// utils/identity.js
// ইমেইল/ইউজারনেম/ফোন সংরক্ষণ ও খোঁজা — দুটোই একই নিয়মে।
//
// আগে ভ্যালিডেশনে `.trim()` করা হতো কিন্তু INSERT-এ কাঁচা মানটাই যেত, আর সব
// lookup ছিল হুবহু (case-sensitive) মিলে। ফলে:
//   - " Foo@x.com " ভ্যালিডেশন পাস করে স্পেসসহ জমা হতো, পরে লগইনে আর মিলত না;
//   - Foo@x.com আর foo@x.com দুটো আলাদা অ্যাকাউন্ট হয়ে যেত, অথচ একই ইনবক্স;
//   - Google Sign-In (findOrCreateGoogleUser) Google-এর পাঠানো lowercase ইমেইল
//     দিয়ে খুঁজত, তাই মিশ্র-কেসে রেজিস্টার করা অ্যাকাউন্টের সাথে লিঙ্ক না হয়ে
//     একই মানুষের জন্য দ্বিতীয় অ্যাকাউন্ট তৈরি করত;
//   - পাসওয়ার্ড রিসেট `WHERE email = $1`-এর প্রথম রো ধরত — একাধিক ভ্যারিয়েন্ট
//     থাকলে কোনটায় মেইল যাবে তা অনিশ্চিত।
//
// ইমেইলের ডোমেইন অংশ সংজ্ঞা অনুযায়ীই case-insensitive; local অংশ কাগজে-কলমে
// case-sensitive হতে পারলেও বাস্তবে কোনো বড় প্রোভাইডার তা আলাদা করে না, আর
// "একই ইনবক্স = একই অ্যাকাউন্ট" ধরে নেওয়াটাই এখানে নিরাপদ দিক।

function normalizeEmail(value) {
  if (typeof value !== 'string') return null;
  const email = value.trim().toLowerCase();
  return email || null;
}

function normalizeUsername(value) {
  if (typeof value !== 'string') return null;
  const username = value.trim();
  return username || null;
}

const PHONE_CHARS = /^\+?[\d\s().-]+$/;

/** এক ফরম্যাট: শুধু অঙ্ক, বাংলাদেশি নম্বর সবসময় 01XXXXXXXXX। ফোন না হলে মানটা অপরিবর্তিত (কলার যাচাই করে)। */
function normalizePhone(value) {
  if (typeof value !== 'string') return null;
  const raw = value.trim();
  if (!raw) return null;
  if (!PHONE_CHARS.test(raw)) return raw;
  const d = raw.replace(/\D/g, '').replace(/^00/, '');
  if (/^8801[3-9]\d{8}$/.test(d)) return d.slice(2);
  if (/^1[3-9]\d{8}$/.test(d)) return `0${d}`;
  return d || raw;
}

/** normalizePhone()-এর পরের মান গ্রহণযোগ্য ফোন কি না */
const isValidPhone = (phone) => typeof phone === 'string' && /^\d{8,15}$/.test(phone);

/** লগইন/রিসেটের ইনপুট ফোন কি না */
const isPhoneLike = (value) => typeof value === 'string' && PHONE_CHARS.test(value.trim()) && isValidPhone(normalizePhone(value));

/** নতুন ইউজারনেম: ৩–২০ অক্ষর, অন্তত একটা ইংরেজি অক্ষর, আর ফোন নম্বরের মতো দেখতে নয় (01→o1, 1→l লেখা সহ)। */
function isAllowedUsername(username) {
  if (typeof username !== 'string' || !/^[A-Za-z0-9_.]{3,20}$/.test(username) || !/[A-Za-z]/.test(username)) return false;
  const digits = username.toLowerCase().replace(/[_.]/g, '').replace(/o/g, '0').replace(/[il]/g, '1');
  return !/^(00)?(88)?0?1[3-9]\d{8}$/.test(digits);
}

module.exports = { normalizeEmail, normalizeUsername, normalizePhone, isValidPhone, isPhoneLike, isAllowedUsername };
