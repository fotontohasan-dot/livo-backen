// middleware/edgeFirewall.js
// ---------------------------------------------------------------------------
// অ্যাপ-স্তরের ফায়ারওয়াল — হ্যাকারদের স্ক্যানার/প্রোব আটকানো।
//
// হ্যাকার সাধারণত সাইটের গঠন জানতে প্রথমে স্বয়ংক্রিয় স্ক্যানার চালায়:
// /.env, /.git/config, /package.json, /server.js, /wp-admin, *.php, *.map,
// /../../etc/passwd ইত্যাদি। এই মিডলওয়্যার:
//   ১. এমন প্রতিটা রিকোয়েস্টে সাথে সাথে সাধারণ 404 দেয় — কোনো রুট/ভিউ/ডিবি
//      পর্যন্ত পৌঁছায় না, কোনো তথ্য ফাঁস হয় না।
//   ২. প্রতিটা প্রোবকে ওই IP-র "স্ট্রাইক" হিসেবে গোনে; ১০ মিনিটে ১০টা স্ট্রাইক
//      হলে IP ৩০ মিনিটের জন্য পুরো সাইটে ব্লক (403), audit log + Telegram
//      'security' অ্যালার্ট।
//
// সাধারণ ইউজার কখনো এই পাথগুলোতে যায় না, তাই CGNAT-এর (একই IP-তে বহু ইউজার)
// ঝুঁকি কম; তবু ব্যান স্বল্পমেয়াদি। /health ও পেমেন্ট/প্রোভাইডার কলব্যাক পাথ
// কখনো ব্যান হয় না (টাকার কলব্যাক যেন আটকে না যায়)।
//
// FIREWALL_ENABLED=false দিলে পুরোটা বন্ধ। টেস্ট পরিবেশে ব্যান ডিফল্ট বন্ধ
// (একই 127.0.0.1 থেকে শত শত টেস্ট চলে), প্রোব-ব্লক চালু থাকে।
// ---------------------------------------------------------------------------

const cache = require('../services/cache');
const shield = require('../services/securityShield');

// ডটফাইল/ডট-ডিরেক্টরি (/.well-known বাদে) — .env, .git, .aws, .ssh, .vscode, .DS_Store …
const DOTFILE_RE = /(^|\/)\.(?!well-known(\/|$))[^/]+/i;

// সার্ভার-সাইড সোর্স, কনফিগ, ব্যাকআপ, সোর্স-ম্যাপ — পাবলিক সাইটে কখনো থাকে না
const BLOCKED_EXT_RE = /\.(php\d?|phtml|asp|aspx|ashx|jsp|jspx|cgi|pl|py|rb|sh|bash|env|ini|conf|cfg|config|log|sql|sqlite|db|bak|backup|old|orig|save|swp|tmp|map|ts|tsx|yml|yaml|toml|lock|pem|key|crt|p12|pfx|zip|tar|gz|tgz|rar|7z)$/i;

// প্রজেক্টের নিজস্ব সার্ভার ফাইল/ফোল্ডার (static শুধু public/ থেকে সার্ভ হয়, তবু
// স্ক্যানার এগুলো খোঁজে — খুঁজলেই স্ট্রাইক)
const PROJECT_PROBE_RE = /^\/(package(-lock)?\.json|server\.js|app\.js|db\.js|worker\.js|migrations\.js|telegram-bot\.js|reset-admin\.js|dockerfile|docker-compose[^/]*|render(\.staging)?\.yaml|node_modules|routes|services|middleware|migrations|utils|views|scripts|tests|docs|integrations|queues|workers|tools|build)(\/|$)/i;

// সাধারণ CMS/ফ্রেমওয়ার্ক স্ক্যান টার্গেট
const SCANNER_PATH_RE = /^\/(wp-admin|wp-login|wp-content|wp-includes|wp-json|xmlrpc|wordpress|phpmyadmin|pma|myadmin|mysql|adminer|cgi-bin|vendor|actuator|console|server-status|server-info|solr|jenkins|manager\/html|boaform|hnap1|owa|autodiscover|ecp|telescope|_profiler|debug|api\/v1\/pods|containers\/json|\.?aws|config\.json|credentials|secrets?)(\/|$|\.)/i;

// পাথ ট্র্যাভার্সাল / নাল বাইট — ডিকোড করার আগে ও পরে দুইভাবেই
const TRAVERSAL_RE = /(\.\.[/\\])|([/\\]\.\.)|%2e%2e|%252e|%00|\0/i;

// এই পাথগুলো কখনো ব্যান হয় না
const NEVER_BAN_RE = /^\/(health|provider|wallet-callback|webhook|webhooks|telegram|payment\/(callback|ipn|success|fail|cancel))(\/|$)/i;

function safeDecode(p) {
  try { return decodeURIComponent(p); } catch (e) { return p; }
}

/** রিকোয়েস্টটা প্রোব কি না; হলে কারণ (string), নইলে null। */
function classifyProbe(req) {
  const raw = String(req.originalUrl || req.url || '');
  const pathOnly = raw.split('?')[0];
  if (TRAVERSAL_RE.test(raw)) return 'traversal';
  const decoded = safeDecode(pathOnly);
  if (TRAVERSAL_RE.test(decoded)) return 'traversal';
  const p = decoded.replace(/\/{2,}/g, '/');
  if (DOTFILE_RE.test(p)) return 'dotfile';
  if (PROJECT_PROBE_RE.test(p)) return 'source_probe';
  if (SCANNER_PATH_RE.test(p)) return 'scanner_path';
  if (BLOCKED_EXT_RE.test(p)) return 'blocked_extension';
  return null;
}

function createEdgeFirewall(opts = {}) {
  const enabled = opts.enabled !== undefined ? opts.enabled : process.env.FIREWALL_ENABLED !== 'false';
  const banEnabled = opts.banEnabled !== undefined
    ? opts.banEnabled
    : (process.env.FIREWALL_BAN_ENABLED
      ? process.env.FIREWALL_BAN_ENABLED === 'true'
      : process.env.NODE_ENV !== 'test');
  const strikeLimit = opts.strikeLimit || Number(process.env.FIREWALL_STRIKE_LIMIT) || 10;
  const strikeWindowSec = opts.strikeWindowSec || 10 * 60;
  const banSec = opts.banSec || Number(process.env.FIREWALL_BAN_SECONDS) || 30 * 60;
  const onBan = opts.onBan || defaultOnBan;
  // প্রতি রিকোয়েস্টে পড়া হয়: FIREWALL_URL_SCAN=false দিলে URL-স্ক্যান বন্ধ (রুট-স্তরের টেস্টে কাজে লাগে)
  const scanUrl = () => (opts.scanUrl !== undefined ? opts.scanUrl : process.env.FIREWALL_URL_SCAN !== 'false');
  const prefix = opts.prefix || 'fw:';

  // Redis না থাকলে in-memory fallback (প্রতি ইনস্ট্যান্স)
  const memStrikes = new Map(); // ip -> { count, resetAt }
  const memBans = new Map(); // ip -> until(ms)

  function pruneMemory(now) {
    if (memStrikes.size > 20000) for (const [k, v] of memStrikes) if (v.resetAt <= now) memStrikes.delete(k);
    if (memBans.size > 20000) for (const [k, v] of memBans) if (v <= now) memBans.delete(k);
  }

  async function isBanned(ip) {
    const now = Date.now();
    const until = memBans.get(ip);
    if (until && until > now) return true;
    try {
      const v = await cache.get(`${prefix}ban:${ip}`);
      if (v) return true;
    } catch (e) { /* Redis সমস্যা — মেমরির ফলেই চলবে */ }
    return false;
  }

  async function addStrike(ip) {
    const now = Date.now();
    pruneMemory(now);
    let count = null;
    try {
      const r = await cache.incrWithExpiry(`${prefix}strike:${ip}`, strikeWindowSec);
      if (r) count = r.count;
    } catch (e) { /* fallback নিচে */ }
    if (count === null) {
      const rec = memStrikes.get(ip);
      if (!rec || rec.resetAt <= now) {
        memStrikes.set(ip, { count: 1, resetAt: now + strikeWindowSec * 1000 });
        count = 1;
      } else {
        rec.count += 1;
        count = rec.count;
      }
    }
    return count;
  }

  async function ban(ip, reason, req) {
    memBans.set(ip, Date.now() + banSec * 1000);
    try { await cache.set(`${prefix}ban:${ip}`, '1', banSec); } catch (e) { /* মেমরিতে আছে */ }
    try { await onBan({ ip, reason, path: require('../utils/redactUrl').redactUrl(req.originalUrl), banSec, req }); } catch (e) { /* অ্যালার্ট ঐচ্ছিক */ }
  }

  return async function edgeFirewall(req, res, next) {
    if (!enabled) return next();
    const ip = req.ip || (req.socket && req.socket.remoteAddress) || 'unknown';
    const pathOnly = String(req.path || '/');

    const neverBan = NEVER_BAN_RE.test(pathOnly);
    if (banEnabled && !neverBan && (shield.isBlocked(ip) || await isBanned(ip))) {
      res.set('Connection', 'close');
      return res.status(403).end();
    }

    // URL/query-তে SQL injection, XSS, কমান্ড/কোড ইনজেকশন, log4shell ইত্যাদি (services/securityShield.js)
    if (scanUrl() && !neverBan) {
      const attack = shield.classifyUrl(req);
      if (attack) {
        const r = await shield.report(req, { reason: `URL-এ আক্রমণ (${attack.reason})`, severity: attack.severity, detail: require('../utils/redactUrl').redactUrl(req.originalUrl) });
        if (r.banned) res.set('Connection', 'close');
        return res.status(r.banned ? 403 : 404).end();
      }
    }

    const reason = classifyProbe(req);
    if (!reason) return next();

    if (banEnabled) {
      const strikes = await addStrike(ip);
      if (strikes === strikeLimit) await ban(ip, reason, req);
    }
    // খালি 404 — অ্যাপের অন্য 404-গুলোর মতোই, স্ক্যানার কিছুই আলাদা করে চিনতে পারে না
    return res.status(404).end();
  };
}

// ব্লক ডাটাবেসে রাখা, মেয়াদ বাড়ানো, অডিট লগ আর Telegram — সব services/securityShield.js করে
async function defaultOnBan({ reason, req }) {
  await shield.ban(req, { reason: `সাইটের গোপন ফাইল/সোর্স খোঁজার চেষ্টা (${reason})`, severity: 'high' });
}

module.exports = { createEdgeFirewall, classifyProbe, NEVER_BAN_RE };
