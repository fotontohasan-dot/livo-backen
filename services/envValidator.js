// services/envValidator.js
// ---------------------------------------------------------------------------
// Environment Variable Validation — সার্ভার বুট হওয়ার আগেই (require('dotenv').config()
// এর ঠিক পরে) কল করা হয়। ক্রিটিক্যাল ভ্যারিয়েবল (DATABASE_URL, SESSION_SECRET) প্রোডাকশনে
// অনুপস্থিত/ভুল ফরম্যাটে থাকলে সার্ভার বুটই হয় না (fail-fast) — যাতে ভুল কনফিগারেশন নিয়ে
// সাইলেন্টলি রান হয়ে ডেটা-লস/সিকিউরিটি সমস্যা তৈরি না হয়। ডেভেলপমেন্টে শুধু warning দেয়,
// বুট আটকায় না (স্থানীয় ডেভেলপমেন্ট অভিজ্ঞতা যেন না ভাঙে)।
//
// ঐচ্ছিক ইন্টিগ্রেশন (Email, SSLCommerz, VAPID, Telegram) আংশিকভাবে
// কনফিগার করা থাকলে (কিছু কী আছে, কিছু নেই) সেটা প্রায় সবসময়ই ভুল কনফিগারেশনের লক্ষণ —
// এক্ষেত্রে সার্ভার বুট আটকানো হয় না (কারণ ওই ফিচারগুলো ঐচ্ছিক), শুধু স্পষ্ট warning দেওয়া হয়।
// ---------------------------------------------------------------------------

const { isProductionEnv } = require('../utils/envMode');

const REQUIRED_ALWAYS = ['DATABASE_URL'];
const REQUIRED_IN_PRODUCTION = ['SESSION_SECRET'];

const OPTIONAL_GROUPS = {
  Email: ['EMAIL_USER', 'EMAIL_PASS'],
  SSLCommerz: ['SSLCZ_STORE_ID', 'SSLCZ_STORE_PASSWD'],
  'Google OAuth': ['GOOGLE_CLIENT_ID', 'GOOGLE_CLIENT_SECRET'],
  'Web Push (VAPID)': ['VAPID_PUBLIC_KEY', 'VAPID_PRIVATE_KEY'],
  Telegram: ['TELEGRAM_BOT_TOKEN', 'TELEGRAM_WEBHOOK_SECRET'],
  Redis: ['REDIS_URL'] // একা থাকলেও যথেষ্ট (REDIS_HOST/PORT ফলব্যাক আছে), তাই গ্রুপ-চেক প্রযোজ্য না — এখানে শুধু তথ্যের জন্য
};

function maskSecret(value) {
  if (!value) return '(not set)';
  if (value.length <= 8) return '***';
  return value.slice(0, 3) + '...' + value.slice(-4);
}

/** DATABASE_URL-এর ফরম্যাট বৈধ কিনা (postgres:// বা postgresql://) যাচাই করে,
 *  কিন্তু কনসোলে কখনো পুরো কানেকশন-স্ট্রিং (পাসওয়ার্ডসহ) প্রিন্ট করে না। */
function validateDatabaseUrl(url) {
  if (!url) return { valid: false, reason: 'সেট করা নেই' };
  if (!/^postgres(ql)?:\/\//i.test(url)) {
    return { valid: false, reason: 'postgres:// অথবা postgresql:// দিয়ে শুরু হতে হবে' };
  }
  return { valid: true };
}

function validateSessionSecret(secret) {
  if (!secret) return { valid: false, reason: 'সেট করা নেই' };
  if (secret.length < 64) return { valid: false, reason: 'অন্তত ৬৪ ক্যারেক্টার লম্বা হতে হবে (openssl rand -hex 32)' };
  return { valid: true };
}

/** PORT: a whole number 1-65535 (unset is fine — the app has a default). Never echoes the value. */
function validatePort(port) {
  if (port === undefined || port === '') return { valid: true };
  if (!/^\d{1,5}$/.test(String(port)) || Number(port) < 1 || Number(port) > 65535) {
    return { valid: false, reason: '১–৬৫৫৩৫ এর মধ্যে পূর্ণসংখ্যা হতে হবে' };
  }
  return { valid: true };
}

/** FEED_API_KEY authenticates the feed with a SHA-256 + timingSafeEqual compare, so strength is all
 *  that protects it: >= 32 chars and not a repeated/trivial string. Never echoes the value. */
function validateFeedKey(key) {
  if (!key) return { valid: true }; // unset = feed endpoint answers 503 (disabled), which is safe
  if (key.length < 32) return { valid: false, reason: 'অন্তত ৩২ ক্যারেক্টার লম্বা হতে হবে (openssl rand -hex 32)' };
  if (new Set(key).size < 8) return { valid: false, reason: 'খুব সরল/পুনরাবৃত্ত — র‍্যান্ডম কী ব্যবহার করুন' };
  return { valid: true };
}

/** @returns {{ok: boolean, errors: string[], warnings: string[]}} */
function validateEnv() {
  const isProd = isProductionEnv();
  const errors = [];
  const warnings = [];

  // ---- সবসময় আবশ্যক ----
  for (const key of REQUIRED_ALWAYS) {
    if (!process.env[key]) {
      errors.push(`${key} সেট করা নেই (আবশ্যক)`);
    }
  }
  const dbCheck = validateDatabaseUrl(process.env.DATABASE_URL);
  if (process.env.DATABASE_URL && !dbCheck.valid) {
    errors.push(`DATABASE_URL ফরম্যাট সঠিক নয় — ${dbCheck.reason}`);
  }

  // ---- শুধু প্রোডাকশনে আবশ্যক ----
  if (isProd) {
    for (const key of REQUIRED_IN_PRODUCTION) {
      if (!process.env[key]) {
        errors.push(`${key} প্রোডাকশনে সেট করা আবশ্যক`);
      }
    }
    const secretCheck = validateSessionSecret(process.env.SESSION_SECRET);
    if (process.env.SESSION_SECRET && !secretCheck.valid) {
      errors.push(`SESSION_SECRET দুর্বল — ${secretCheck.reason}`);
    }
  } else {
    const secretCheck = validateSessionSecret(process.env.SESSION_SECRET);
    if (process.env.SESSION_SECRET && !secretCheck.valid) {
      warnings.push(`SESSION_SECRET দুর্বল — ${secretCheck.reason} (ডেভেলপমেন্টে সতর্কতা মাত্র)`);
    }
  }

  // ---- Encryption keys ----
  // SETTINGS_ENCRYPTION_KEY unset is a warning, not a boot failure: stored
  // provider keys may still be encrypted under the SESSION_SECRET fallback,
  // so forcing a new key at boot could make them undecryptable. A dedicated
  // key is introduced only through the approved re-encryption migration.
  if (isProd && !process.env.SETTINGS_ENCRYPTION_KEY) {
    warnings.push('SETTINGS_ENCRYPTION_KEY সেট করা নেই — provider key SESSION_SECRET fallback দিয়ে encrypt হচ্ছে; SESSION_SECRET বদলালে saved key decrypt নাও হতে পারে');
  }
  for (const key of ['SETTINGS_ENCRYPTION_KEY', 'BACKUP_ENCRYPTION_KEY', 'TELEGRAM_SETTINGS_KEY']) {
    const v = process.env[key];
    if (v && v.length < 32) {
      (isProd ? errors : warnings).push(`${key} দুর্বল — অন্তত ৩২ ক্যারেক্টার লম্বা হতে হবে (openssl rand -hex 32)`);
    }
  }

  // KYC তথ্যের আলাদা কী: না থাকলে বা ছোট হলে শুধু সতর্কতা, বুট কখনো আটকায় না (utils/kycCrypto.js)
  const kycKey = String(process.env.KYC_ENCRYPTION_KEY || '').trim();
  if (isProd && !kycKey) {
    warnings.push('KYC_ENCRYPTION_KEY সেট করা নেই — KYC নম্বর ও জন্মতারিখ এনক্রিপ্ট ছাড়া জমা হচ্ছে (openssl rand -hex 32)');
  } else if (kycKey && kycKey.length < 32) {
    warnings.push('KYC_ENCRYPTION_KEY ৩২ অক্ষরের কম — ব্যবহার হচ্ছে না; KYC নম্বর ও জন্মতারিখ এনক্রিপ্ট ছাড়া জমা হচ্ছে');
  }

  // ---- PORT ও FEED_API_KEY ----
  const portCheck = validatePort(process.env.PORT);
  if (!portCheck.valid) errors.push(`PORT সঠিক নয় — ${portCheck.reason}`);
  const feedCheck = validateFeedKey(process.env.FEED_API_KEY);
  if (!feedCheck.valid) {
    (isProd ? errors : warnings).push(`FEED_API_KEY দুর্বল — ${feedCheck.reason}${isProd ? '' : ' (ডেভেলপমেন্টে সতর্কতা মাত্র)'}`);
  }

  // ---- ঐচ্ছিক ইন্টিগ্রেশন গ্রুপ — আংশিক কনফিগার থাকলে warning ----
  for (const [name, keys] of Object.entries(OPTIONAL_GROUPS)) {
    if (keys.length < 2) continue; // একক-কী গ্রুপে আংশিকতার প্রশ্ন নেই
    const present = keys.filter(k => !!process.env[k]);
    if (present.length > 0 && present.length < keys.length) {
      const missing = keys.filter(k => !process.env[k]);
      warnings.push(`${name}: আংশিক কনফিগার করা — অনুপস্থিত: ${missing.join(', ')} (এই ইন্টিগ্রেশন কাজ নাও করতে পারে)`);
    }
  }

  // ---- প্রোডাকশনে Redis কনফিগার করা না থাকলে warning (fail-fast নয়, শুধু সতর্কতা) ----
  // Redis ছাড়াও অ্যাপ চলবে (cache/rate-limit স্বয়ংক্রিয়ভাবে in-memory/DB ফলব্যাকে যায়),
  // কিন্তু একাধিক ইনস্ট্যান্স/কন্টেইনার চললে rate-limit কাউন্টার শেয়ার্ড থাকে না এবং
  // ক্যাশ প্রতি-ইনস্ট্যান্স আলাদা থাকে — তাই প্রোডাকশন অপারেটরকে সতর্ক করা হয়।
  if (isProd) {
    const redisEnabled = String(process.env.REDIS_ENABLED || 'true').toLowerCase() !== 'false';
    const hasRedisConfig = !!(process.env.CACHE_REDIS_URL || process.env.REDIS_URL || process.env.REDIS_HOST);
    if (!redisEnabled) {
      warnings.push('Redis: REDIS_ENABLED=false — প্রোডাকশনে cache ও rate-limit in-memory/DB ফলব্যাকে চলবে (একাধিক ইনস্ট্যান্স থাকলে rate-limit শেয়ার্ড থাকবে না)');
    } else if (!hasRedisConfig) {
      warnings.push('Redis: REDIS_URL/REDIS_HOST কোনোটাই সেট করা নেই — প্রোডাকশনে cache ও rate-limit in-memory/DB ফলব্যাকে চলবে (একাধিক ইনস্ট্যান্স থাকলে rate-limit শেয়ার্ড থাকবে না)');
    }
  }

  // ---- প্রোডাকশনে Turnstile না থাকলে warning: রেজিস্ট্রেশন ও লগইনে আগের দুর্বল যাচাই চলে ----
  if (isProd && !require('./turnstile').configured()) {
    warnings.push('Turnstile: TURNSTILE_SITE_KEY ও TURNSTILE_SECRET_KEY দুটোই দিন। না থাকলে লগইন ও রেজিস্ট্রেশনে শুধু অঙ্কের প্রশ্ন থাকে');
  }

  // ---- প্রোডাকশনে METRICS_TOKEN না থাকলে warning ----
  // /metrics শুধু অ্যাডমিন সেশন অথবা X-Metrics-Token দিয়ে খোলে (middleware/metricsAuth.js)।
  // Prometheus স্ক্র্যাপার কুকি/সেশন পাঠাতে পারে না, তাই METRICS_TOKEN না থাকলে প্রতিটা স্ক্র্যাপ
  // নীরবে 401 খেতে থাকে — ড্যাশবোর্ড দেখতে "কনফিগার করা" মনে হলেও কোনো ডেটা জমা হয় না।
  if (isProd && !process.env.METRICS_TOKEN) {
    warnings.push('METRICS_TOKEN সেট করা নেই — Prometheus /metrics স্ক্র্যাপ করতে পারবে না (প্রতিটা রিকোয়েস্ট 401 হবে)। মনিটরিং ব্যবহার করলে টোকেন সেট করুন: openssl rand -hex 24');
  }

  return { ok: errors.length === 0, errors, warnings };
}

/** app.js বুটের শুরুতে কল করা হয়। প্রোডাকশনে error থাকলে process.exit(1)। */
function runStartupValidation() {
  require('../utils/envMode').normalizeNodeEnv();
  const isProd = isProductionEnv();
  const { ok, errors, warnings } = validateEnv();

  if (warnings.length > 0) {
    console.warn('⚠️ Environment Variable সতর্কতা:');
    warnings.forEach(w => console.warn('   - ' + w));
  }

  // staging গার্ড: কোন প্রোভাইডার মক নয় (শুধু নাম, কোনো সিক্রেট নয়) — বুট আটকায় না।
  const { isStaging, nonMockProviders, stagingWithoutAppEnvWarning } = require('../utils/stagingGuard');
  const missingAppEnv = stagingWithoutAppEnvWarning();
  if (missingAppEnv) console.warn('⚠️ STAGING সতর্কতা: ' + missingAppEnv);
  if (isStaging()) {
    const real = nonMockProviders();
    if (real.length) {
      console.warn('⚠️ STAGING সতর্কতা: নিচের প্রোভাইডার মক নয়, আসল হোস্টে কল যেতে পারে:');
      real.forEach(r => console.warn('   - ' + r));
    } else {
      console.log('✅ staging: সব কনফিগার্ড প্রোভাইডার মক/নিষ্ক্রিয়');
    }
  }

  if (!ok) {
    console.error('❌ Environment Variable ভ্যালিডেশন ব্যর্থ:');
    errors.forEach(e => console.error('   - ' + e));
    if (isProd) {
      console.error('❌ প্রোডাকশনে এই ত্রুটিগুলো ঠিক না করা পর্যন্ত সার্ভার বুট হবে না।');
      process.exit(1);
    } else {
      console.warn('⚠️ ডেভেলপমেন্ট মোড — সার্ভার তবুও চালু হচ্ছে, কিন্তু উপরের সমস্যাগুলো ঠিক করা উচিত।');
    }
  } else {
    console.log('✅ Environment Variable ভ্যালিডেশন সফল');
  }

  return { ok, errors, warnings };
}

module.exports = { validateSessionSecret, validateDatabaseUrl, validateEnv, runStartupValidation, maskSecret, validatePort, validateFeedKey };
