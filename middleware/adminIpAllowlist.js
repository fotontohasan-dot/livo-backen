// middleware/adminIpAllowlist.js
// ---------------------------------------------------------------------------
// ঐচ্ছিক: অ্যাডমিন প্যানেল শুধু নির্দিষ্ট IP থেকে খোলা যাবে।
//
//   ADMIN_ALLOWED_IPS=103.12.34.56,203.0.113.0/24
//
// সেট করা থাকলে /admin, /payment/admin, /chat/admin, /api/admin-এর যেকোনো রিকোয়েস্ট
// তালিকার বাইরের IP থেকে এলে সাধারণ খালি 404 — প্যানেলটা যে আছে সেটাই বোঝা যায় না।
// পাসওয়ার্ড + 2FA চুরি হলেও অন্য জায়গা থেকে ঢোকা যাবে না।
//
// সেট না থাকলে কিছুই করে না (ডিফল্ট)। মোবাইল ডেটায় IP প্রায়ই বদলায় — তাই শুধু
// স্থির IP (অফিস ব্রডব্যান্ড/VPN) থাকলে চালু করুন, নইলে নিজেই আটকে যেতে পারেন।
// আটকে গেলে Render-এ ভ্যারিয়েবলটা মুছে দিলেই আবার খুলে যায়।
// ---------------------------------------------------------------------------

const net = require('net');

const ADMIN_PATH_RE = /^\/(admin|payment\/admin|chat\/admin|api\/admin)(\/|$)/i;

function normalizeIp(ip) {
  const s = String(ip || '').trim();
  return s.startsWith('::ffff:') ? s.slice(7) : s;
}

function ipv4ToInt(ip) {
  return ip.split('.').reduce((acc, oct) => (acc << 8) + (parseInt(oct, 10) & 255), 0) >>> 0;
}

function parseRules(raw) {
  return String(raw || '').split(',').map((s) => s.trim()).filter(Boolean).map((rule) => {
    const [addr, bitsRaw] = rule.split('/');
    const ip = normalizeIp(addr);
    if (bitsRaw !== undefined && net.isIPv4(ip)) {
      const bits = Math.max(0, Math.min(32, parseInt(bitsRaw, 10) || 0));
      const mask = bits === 0 ? 0 : (~0 << (32 - bits)) >>> 0;
      return { type: 'cidr4', base: (ipv4ToInt(ip) & mask) >>> 0, mask };
    }
    return { type: 'exact', ip: ip.toLowerCase() };
  });
}

function isAllowed(ip, rules) {
  const n = normalizeIp(ip).toLowerCase();
  return rules.some((r) => {
    if (r.type === 'exact') return r.ip === n;
    return net.isIPv4(n) && ((ipv4ToInt(n) & r.mask) >>> 0) === r.base;
  });
}

function createAdminIpAllowlist(raw = process.env.ADMIN_ALLOWED_IPS) {
  const rules = parseRules(raw);
  return function adminIpAllowlist(req, res, next) {
    if (!rules.length) return next();
    if (!ADMIN_PATH_RE.test(req.path || '')) return next();
    if (isAllowed(req.ip, rules)) return next();
    return res.status(404).end();
  };
}

module.exports = { createAdminIpAllowlist, parseRules, isAllowed };
