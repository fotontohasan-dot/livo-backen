// utils/trustProxy.js
// TRUST_PROXY_HOPS → Express 'trust proxy' hop সংখ্যা (০–৫)। খালি/ভুল মানে ১ ধরা হয় এবং সতর্কবার্তা দেয়;
// কখনো throw করে না, তাই ভুল মানে বুট আটকায় না। `true` কখনো ফেরত যায় না (তাতে X-Forwarded-For জাল করা যেত)।
const DEFAULT_HOPS = 1;
const MAX_HOPS = 5;

function resolveTrustProxyHops(raw, warn = console.warn) {
  const v = raw === undefined || raw === null ? '' : String(raw).trim();
  if (v === '') return DEFAULT_HOPS;
  if (/^\d$/.test(v) && Number(v) <= MAX_HOPS) return Number(v);
  warn(`[config] TRUST_PROXY_HOPS অবৈধ (০–${MAX_HOPS} পূর্ণসংখ্যা লাগবে) — ${DEFAULT_HOPS} ধরা হলো`);
  return DEFAULT_HOPS;
}

module.exports = { resolveTrustProxyHops, DEFAULT_HOPS, MAX_HOPS };
