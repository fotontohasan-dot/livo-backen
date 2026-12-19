// utils/communityLinks.js
// ---------------------------------------------------------------------------
// অফিসিয়াল টেলিগ্রাম চ্যানেল ও ফেসবুক গ্রুপের লিংক — এক জায়গায় রাখা।
// প্রোফাইল পেজের টাইল, হেল্প সেন্টার পেজ ও সাপোর্ট পপআপ সব এখান থেকেই নেয়
// (app.js-এ res.locals.communityLinks)। লিংক বদলাতে হলে শুধু এই ফাইল,
// অথবা Render-এ COMMUNITY_TELEGRAM_URL / COMMUNITY_FACEBOOK_URL env সেট করুন।
// কোনো লিংক খালি থাকলে সেই বাটন দেখানো হয় না।
// ---------------------------------------------------------------------------

const DEFAULT_TELEGRAM_URL = 'https://t.me/bet420net';
const DEFAULT_FACEBOOK_URL = 'https://www.facebook.com/share/g/1FQEZSAFnS/';

function clean(value, fallback) {
  const v = (value === undefined ? fallback : value) || '';
  const s = String(v).trim();
  // শুধু https লিংক গ্রহণযোগ্য — ভুল env মান থেকে javascript: ইত্যাদি ঢুকতে না পারে।
  return /^https:\/\//i.test(s) ? s : '';
}

function getCommunityLinks(env = process.env) {
  return {
    telegram: clean(env.COMMUNITY_TELEGRAM_URL, DEFAULT_TELEGRAM_URL),
    facebook: clean(env.COMMUNITY_FACEBOOK_URL, DEFAULT_FACEBOOK_URL)
  };
}

module.exports = { getCommunityLinks, DEFAULT_TELEGRAM_URL, DEFAULT_FACEBOOK_URL };
