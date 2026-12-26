// utils/passwordPolicy.js
// পাসওয়ার্ড নীতির একমাত্র সংজ্ঞা।
//
// আগে নিয়ম ছিল শুধু `password.length < 8` — রেজিস্ট্রেশন, রিসেট আর প্রোফাইল
// পরিবর্তন তিন জায়গায় আলাদাভাবে লেখা। কোনো কমপ্লেক্সিটি ছিল না, কমন-পাসওয়ার্ড
// ব্লকলিস্ট ছিল না, তাই `password123` বা `12345678` নির্দ্বিধায় গৃহীত হতো।
// টাকার প্ল্যাটফর্মে অ্যাকাউন্ট টেকওভার মানে সরাসরি উইথড্র, তাই এখানে
// credential stuffing-ই সবচেয়ে সস্তা আক্রমণ।
//
// নিয়ম এক জায়গায় রাখলে তিনটে কপি আলাদা হয়ে যাওয়ার ঝুঁকি থাকে না।

// নিয়ম: ইউজার ও এজেন্টের ইউজার কমপক্ষে ৮ অক্ষর, স্টাফ ও এজেন্ট কমপক্ষে ১৪। সহজে অনুমান করা যায় এমন পাসওয়ার্ড আর
// নিজের নাম, ফোন বা ইমেইল চলে না। বড় হাতের অক্ষর বা চিহ্ন বাধ্যতামূলক নয়। আগের পাসওয়ার্ডে লগইন চলতেই থাকে।
const { call } = require('./rustCore');

const MIN_LENGTH = 8;
const ADMIN_MIN_LENGTH = 14;

// ==================== bcrypt cost ====================
// আগে সব জায়গায় ১০ ছিল। ১২ মানে হ্যাশ প্রতি প্রায় ৪ গুণ বেশি কাজ, অর্থাৎ
// ডাটাবেস ফাঁস হলে অফলাইন ক্র্যাকিং ৪ গুণ ধীর। বিদ্যমান হ্যাশ ভাঙে না —
// bcrypt হ্যাশের ভেতরেই cost লেখা থাকে, তাই পুরনো cost-১০ হ্যাশ যাচাই
// স্বাভাবিকভাবেই চলতে থাকে; পরের সফল লগইনে rehash করে নেওয়া যায়।
const BCRYPT_COST = 12;

// তুলনার নিয়ম Rust-এ: native/src/password.rs, তালিকা: native/data/passwords.json
const COMMON_PASSWORDS = new Set(call('password_constants').COMMON_PASSWORDS);

/**
 * পাসওয়ার্ড নীতির সাথে মেলে কিনা। own = অ্যাকাউন্টের নাম/ফোন/ইমেইল।
 * ফেরত দেয়: { valid: true } অথবা { valid: false, reason: '<locale key>' }
 */
function validatePassword(password, { own = [], minLength = MIN_LENGTH, minLengthReason = 'auth_password_min_length' } = {}) {
  return call('password_validate', {
    password: typeof password === 'string' ? password : '',
    own: own.map((v) => String(v || '')),
    minLength,
    minLengthReason
  });
}

const isStaff = (account) => !!account && (account.role === 'admin' || !!account.role_key);

/** অ্যাডমিন বা যেকোনো স্টাফ-ভূমিকার (role_key) অ্যাকাউন্টে ১৪, বাকি সবার ৮ */
const minLengthFor = (account) => (isStaff(account) ? ADMIN_MIN_LENGTH : MIN_LENGTH);

/** বিদ্যমান অ্যাকাউন্টের নতুন পাসওয়ার্ড; account = users সারির ACCOUNT_COLUMNS */
const ACCOUNT_COLUMNS = 'username, phone, email, full_name, role, role_key';
function validateForAccount(password, account) {
  return validatePassword(password, {
    own: [account.username, account.phone, account.email, account.full_name],
    minLength: minLengthFor(account),
    minLengthReason: isStaff(account) ? 'profile_password_min_length_admin' : 'auth_password_min_length'
  });
}

module.exports = { validatePassword, validateForAccount, ACCOUNT_COLUMNS, minLengthFor, MIN_LENGTH, ADMIN_MIN_LENGTH, BCRYPT_COST, COMMON_PASSWORDS };
