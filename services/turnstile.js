// services/turnstile.js
// Cloudflare Turnstile: রেজিস্ট্রেশনে সবসময়, লগইনে সন্দেহ হলে। টোকেন Cloudflare-এ যাচাই হয়, আর উত্তরের hostname ও
// action এই সাইট ও এই ফর্মের সাথে মিলতে হয়। TURNSTILE_SITE_KEY ও TURNSTILE_SECRET_KEY দুটোই না থাকলে
// configured() false, তখন রুটগুলো আগের যাচাই ব্যবহার করে (services/envValidator.js সতর্ক করে)।
const ORIGIN = 'https://challenges.cloudflare.com';
const TIMEOUT_MS = 5000;
const env = (k) => String(process.env[k] || '').trim();

const configured = () => !!(env('TURNSTILE_SITE_KEY') && env('TURNSTILE_SECRET_KEY'));
const siteKey = () => env('TURNSTILE_SITE_KEY');

/** যে হোস্ট থেকে টোকেন গ্রহণ করা হয়: TURNSTILE_HOSTNAMES (কমা দিয়ে), না থাকলে PUBLIC_APP_URL-এর হোস্ট। */
function allowedHostnames() {
  const list = env('TURNSTILE_HOSTNAMES').toLowerCase().split(',').map((h) => h.trim()).filter(Boolean);
  if (list.length) return list;
  try { return [new URL(env('PUBLIC_APP_URL')).hostname.toLowerCase()]; } catch (_) { return []; }
}

/** সত্যি শুধু তখনই, যখন Cloudflare টোকেনটা মেনেছে এবং hostname ও action মেলে। যোগাযোগ ব্যর্থ হলেও false। */
async function verify(token, action) {
  if (typeof token !== 'string' || !token || token.length > 2048) return false;
  try {
    const res = await fetch(`${ORIGIN}/turnstile/v0/siteverify`, { signal: AbortSignal.timeout(TIMEOUT_MS),
      method: 'POST', redirect: 'error',
      body: new URLSearchParams({ secret: env('TURNSTILE_SECRET_KEY'), response: token })
    });
    const r = await res.json();
    if (r.success !== true) {
      console.warn('[turnstile] rejected:', (Array.isArray(r['error-codes']) ? r['error-codes'] : []).join(',') || res.status);
      return false;
    }
    const ok = r.action === action && allowedHostnames().includes(String(r.hostname || '').toLowerCase());
    if (!ok) console.warn('[turnstile] hostname বা action মেলেনি');
    return ok;
  } catch (err) {
    console.error('[turnstile] verify error:', err.message);
    return false;
  }
}

module.exports = { ORIGIN, configured, siteKey, verify };
