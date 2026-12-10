// utils/ipList.js
// ---------------------------------------------------------------------------
// কমা দিয়ে আলাদা করা IP তালিকা (env ভ্যারিয়েবল) কঠোরভাবে পার্স + ভ্যালিডেট করে।
//
//   DB_LIVE_ALLOWED_IPS=18.166.41.182, 43.198.147.84 ,34.92.128.142
//
// গ্রহণযোগ্য: IPv4, IPv6, IPv4 CIDR (/1–/32), ::ffff:a.b.c.d (IPv4-mapped)।
// ছাঁটাই: আশেপাশের ফাঁকা, কোটেশন ("…" বা '…'), খালি এন্ট্রি (যেমন শেষের কমা), ডুপ্লিকেট।
// প্রত্যাখ্যাত (invalid তালিকায় যায়, rules-এ নয়): ভুল IP (999.1.1.1), ভুল/অসংখ্যা prefix
// (/abc, /33), /0 (সব IP খুলে দেয়), IPv6 CIDR (সমর্থিত নয়), হোস্টনেম।
// ---------------------------------------------------------------------------

const net = require('net');

function normalizeIp(ip) {
  const s = String(ip || '').trim();
  return s.toLowerCase().startsWith('::ffff:') && net.isIPv4(s.slice(7)) ? s.slice(7) : s.toLowerCase();
}

function ipv4ToInt(ip) {
  return ip.split('.').reduce((acc, oct) => (acc << 8) + (parseInt(oct, 10) & 255), 0) >>> 0;
}

function stripQuotes(s) {
  return s.replace(/^["'`]+|["'`]+$/g, '').trim();
}

// → { rules: [{type:'exact',ip}|{type:'cidr4',base,mask}], invalid: ['bad-entry', ...] }
function parseIpList(raw) {
  const rules = [];
  const invalid = [];
  const seen = new Set();

  for (const piece of String(raw == null ? '' : raw).split(',')) {
    const entry = stripQuotes(piece.trim());
    if (!entry) continue;

    const slash = entry.indexOf('/');
    const addr = normalizeIp(slash === -1 ? entry : entry.slice(0, slash));

    let rule = null;
    if (slash === -1) {
      if (net.isIP(addr)) rule = { type: 'exact', ip: addr };
    } else {
      const bitsStr = entry.slice(slash + 1).trim();
      const bits = /^\d{1,2}$/.test(bitsStr) ? parseInt(bitsStr, 10) : NaN;
      if (net.isIPv4(addr) && bits >= 1 && bits <= 32) {
        const mask = (~0 << (32 - bits)) >>> 0;
        rule = { type: 'cidr4', base: (ipv4ToInt(addr) & mask) >>> 0, mask };
      }
    }

    if (!rule) { invalid.push(entry); continue; }
    const key = rule.type === 'exact' ? `e:${rule.ip}` : `c:${rule.base}:${rule.mask}`;
    if (seen.has(key)) continue;
    seen.add(key);
    rules.push(rule);
  }
  return { rules, invalid };
}

function isIpAllowed(ip, rules) {
  const n = normalizeIp(ip);
  if (!n) return false;
  return rules.some((r) => {
    if (r.type === 'exact') return r.ip === n;
    return net.isIPv4(n) && ((ipv4ToInt(n) & r.mask) >>> 0) === r.base;
  });
}

module.exports = { parseIpList, isIpAllowed, normalizeIp };
