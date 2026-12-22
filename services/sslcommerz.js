// services/sslcommerz.js
// SSLCommerz পেমেন্ট গেটওয়ে — সেশন তৈরি ও ট্রানজেকশন ভ্যালিডেশন
// native fetch ব্যবহার করা হয়েছে (Node 24+ এ বিল্ট-ইন), আলাদা প্যাকেজ লাগবে না

// যাচাইয়ের বিশুদ্ধ যুক্তি আলাদা মডিউলে — টেস্টে এই গেটওয়ে মডিউলটা jest.mock() দিয়ে
// বদলে ফেলা হয়, তাই যাচাই এখানে রাখলে সেটা টেস্ট-ডাবল দিয়ে নিষ্ক্রিয় হয়ে যেত।
const { storeAmountOf } = require('./paymentVerification');

const STORE_ID = process.env.SSLCZ_STORE_ID;
const STORE_PASSWD = process.env.SSLCZ_STORE_PASSWD;
// live URL কেবল SSLCZ_IS_LIVE === 'true' হলে — এবং কখনো staging-এ নয় (APP_ENV/NODE_ENV=staging)।
// staging-এ env গ্রুপে ভুল করে SSLCZ_IS_LIVE=true বসে গেলেও sandbox ব্যবহার হয় (utils/stagingGuard.js)।
const { resolveSslczMode } = require('../utils/stagingGuard');
const MODE = resolveSslczMode(process.env);
const IS_LIVE = MODE.live;
const BASE_URL = MODE.baseUrl;
if (MODE.blockedLiveInStaging) {
  console.warn('⚠️ staging-এ SSLCZ_IS_LIVE=true উপেক্ষা করা হয়েছে — SSLCommerz sandbox ব্যবহার হচ্ছে।');
}

// গেটওয়ে ধীর হলে বা সাড়া না দিলে fetch() timeout ছাড়া OS-লেভেল TCP timeout
// (৬০-১২০+ সেকেন্ড) পর্যন্ত ঝুলে থাকে — যতক্ষণ /success ও /ipn এই কল await করে,
// ততক্ষণ পেমেন্ট রো-এর row lock ও DB connection ধরে রাখে (services/email.js-এ
// একই কারণে যোগ করা timeout প্যাটার্নটাই এখানে অনুসরণ করা হয়েছে)।
const { integrationFetch } = require('../utils/integrationHttp');
const GATEWAY_TIMEOUT_MS = Number(process.env.SSLCZ_TIMEOUT_MS) || 15000;

// ⚠️ পেমেন্ট কল: circuit breaker-এ ঢোকানো হয় না (breaker:false) ও কোনো অটো-রিট্রাই নেই — validation/IPN
// fast-fail হলে callback হারানো বা ডাবল পেমেন্টের ঝুঁকি থাকে। শুধু timeout + স্ট্যাটাস রেকর্ড।
// ব্যর্থ হলে আগের মতো স্পষ্ট error ছোঁড়া হয়; gatewayReconcile পরে নিজে যাচাই করে।
async function fetchWithTimeout(url, options) {
  try {
    return await integrationFetch('payment:sslcommerz', url, options, { breaker: false, timeoutMs: GATEWAY_TIMEOUT_MS });
  } catch (err) {
    if (err.name === 'AbortError' || /timeout/i.test(err.message || '')) {
      throw new Error('SSLCommerz গেটওয়ে সময়মতো সাড়া দেয়নি (timeout)');
    }
    // যাচাইয়ের ঠিকানায় দোকানের পাসওয়ার্ড থাকে (গেটওয়ের নিয়ম) — এররে সেই ঠিকানা কখনো যায় না
    throw new Error(`SSLCommerz: ${String(err.message || err.name).replace(/https?:\/\/\S+/gi, '[url]').replace(/store_passwd=[^&\s]*/gi, 'store_passwd=[redacted]')}`);
  }
}

// পেমেন্ট সেশন শুরু করে GatewayPageURL রিটার্ন করে
async function initPayment({ amount, tranId, customer, baseUrl }) {
  if (!STORE_ID || !STORE_PASSWD) {
    throw new Error('SSLCZ_STORE_ID / SSLCZ_STORE_PASSWD সেট করা নেই (.env)');
  }

  const params = new URLSearchParams({
    store_id: STORE_ID,
    store_passwd: STORE_PASSWD,
    total_amount: String(amount),
    currency: 'BDT',
    tran_id: tranId,
    success_url: `${baseUrl}/payment/sslcommerz/success`,
    fail_url: `${baseUrl}/payment/sslcommerz/fail`,
    cancel_url: `${baseUrl}/payment/sslcommerz/cancel`,
    ipn_url: `${baseUrl}/payment/sslcommerz/ipn`,
    shipping_method: 'NO',
    product_name: 'Bet420 BDT',
    product_category: 'Gaming',
    product_profile: 'general',
    cus_name: customer.name || 'Bet420 User',
    cus_email: customer.email || 'user@bet420.app',
    cus_add1: 'Dhaka',
    cus_city: 'Dhaka',
    cus_postcode: '1000',
    cus_country: 'Bangladesh',
    cus_phone: customer.phone || '01700000000',
    num_of_item: '1'
  });

  const res = await fetchWithTimeout(`${BASE_URL}/gwprocess/v4/api.php`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
    body: params.toString()
  });

  const data = await res.json();
  if (data.status !== 'SUCCESS') {
    throw new Error(data.failedreason || 'SSLCommerz সেশন শুরু করা যায়নি');
  }
  return data.GatewayPageURL;
}

// val_id দিয়ে ট্রানজেকশন যাচাই করে (সার্ভার-সাইড, স্পুফিং ঠেকাতে বাধ্যতামূলক)
async function validatePayment(valId) {
  if (!STORE_ID || !STORE_PASSWD) {
    throw new Error('SSLCZ_STORE_ID / SSLCZ_STORE_PASSWD সেট করা নেই (.env)');
  }
  const params = new URLSearchParams({
    val_id: valId,
    store_id: STORE_ID,
    store_passwd: STORE_PASSWD,
    format: 'json'
  });
  const res = await fetchWithTimeout(`${BASE_URL}/validator/api/validationserverAPI.php?${params.toString()}`);
  const data = await res.json();
  return data; // data.status === 'VALID' / 'VALIDATED' হলে সফল
}

// tran_id দিয়ে ট্রানজেকশনের বর্তমান অবস্থা যাচাই করে। fail/cancel কলব্যাকে val_id আসে না,
// তাই ওখানে এই এন্ডপয়েন্ট দিয়েই নিশ্চিত হওয়া হয় যে পেমেন্টটা আসলেই সফল হয়নি — তবেই
// রিকোয়েস্ট rejected করা হয় (নাহলে tran_id জানা যে কেউ অন্যের ডিপোজিট বাতিল করতে পারত)।
// রিটার্ন: { status, amount, raw }। কোনো ট্রানজেকশন না পাওয়া গেলে status = 'NOT_FOUND'।
async function validateByTransactionId(tranId) {
  if (!STORE_ID || !STORE_PASSWD) {
    throw new Error('SSLCZ_STORE_ID / SSLCZ_STORE_PASSWD সেট করা নেই (.env)');
  }
  const params = new URLSearchParams({
    tran_id: tranId,
    store_id: STORE_ID,
    store_passwd: STORE_PASSWD,
    format: 'json'
  });
  const res = await fetchWithTimeout(`${BASE_URL}/validator/api/merchantTransIDvalidationAPI.php?${params.toString()}`);
  const data = await res.json();
  const element = Array.isArray(data.element) && data.element.length ? data.element[0] : null;
  if (!element) return { status: 'NOT_FOUND', amount: null, raw: data };
  // স্টোর-কারেন্সির amount-কেই অগ্রাধিকার (আগে currency_amount আগে দেখা হতো, যা ভিন্ন
  // মুদ্রার অঙ্ক হতে পারে এবং BDT-র সাথে তুলনা করলে ভুল ফল দিত)
  return { status: element.status, amount: storeAmountOf(element), currency: element.currency_type || element.currency || null, raw: data };
}

module.exports = { initPayment, validatePayment, validateByTransactionId };
