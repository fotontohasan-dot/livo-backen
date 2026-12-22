// middleware/walletIpWhitelist.js
// ---------------------------------------------------------------------------
// প্রোভাইডারের Single Wallet কলব্যাক IP whitelist — প্রতিটা প্রোভাইডারের কলব্যাক পাথ
// শুধু সেই প্রোভাইডারের outbound IP থেকে গ্রহণ করে:
//
//   /wallet-callback/panda-sports/*  Panda Sports  (env: WALLET_ALLOWED_IPS_PANDA_SPORTS, পুরনো নাম WALLET_ALLOWED_IPS)
//   /wallet-callback/db-live/*       DB Live       (env: DB_LIVE_ALLOWED_IPS; পুরনো নাম WALLET_ALLOWED_IPS_DB_LIVE)
//   /wallet-callback/db-esports/*    DB eSports    (env: DB_ESPORTS_ALLOWED_IPS; পুরনো নাম WALLET_ALLOWED_IPS_DB_ESPORTS)
//   /wallet-callback/db-slots/*      DB Slots      (env: DB_SLOTS_ALLOWED_IPS; পুরনো নাম WALLET_ALLOWED_IPS_DB_SLOTS)
//
// ডিফল্ট IP নিচে PROVIDERS-এ। env-এ মান দিলে (IP বা IPv4 CIDR, কমা দিয়ে) সেটা ডিফল্টের
// জায়গায় চলে — প্রোডাকশনে প্রোভাইডার নতুন IP দিলে কোড না বদলে Render-এ বসান।
// প্রত্যাখ্যাত রিকোয়েস্ট: 403 (WALLET_IP_DENY_STATUS=404 হলে 404)।
//
// IP কীভাবে পড়া হয়: req.ip — অর্থাৎ app.set('trust proxy', TRUST_PROXY_HOPS)
// অনুযায়ী ডান দিক থেকে বিশ্বস্ত প্রক্সি বাদ দিয়ে আসল IP। X-Forwarded-For-এর
// বাঁদিকের মান ইচ্ছাকৃতভাবে ব্যবহার হয় না — ওটা ক্লায়েন্ট নিজেই বসাতে পারে।
// Cloudflare + Render হলে TRUST_PROXY_HOPS=2 থাকতে হবে।
// ---------------------------------------------------------------------------

const { parseIpList, isIpAllowed } = require('../utils/ipList');
const { isProductionEnv } = require('../utils/envMode');

// প্রোভাইডার → (পাথ, ডিফল্ট outbound IP, env override)। IP-গুলো প্রোভাইডারের দেওয়া
// (Panda: গ্রুপ বার্তা — শুধু স্পোর্টস টেস্ট পরিবেশ; বাকিগুলো: DB-র ইমেইল, Dec 2026)।
// env-এ মান দিলে সেটা ডিফল্টের জায়গায় চলে (IP বা IPv4 CIDR, কমা দিয়ে)।
const PROVIDERS = [
  {
    id: 'panda-sports',
    path: /^\/wallet-callback\/panda-sports(\/|$)/i,
    env: ['WALLET_ALLOWED_IPS_PANDA_SPORTS', 'WALLET_ALLOWED_IPS'], // দ্বিতীয়টা আগের নাম
    ips: ['16.163.151.167', '34.150.27.205']
  },
  {
    id: 'db-live',
    path: /^\/wallet-callback\/db-live(\/|$)/i,
    env: ['DB_LIVE_ALLOWED_IPS', 'WALLET_ALLOWED_IPS_DB_LIVE'],
    ips: ['18.166.41.182', '43.198.147.84', '34.92.128.142', '34.150.113.151']
  },
  {
    id: 'db-esports',
    path: /^\/wallet-callback\/db-esports(\/|$)/i,
    env: ['DB_ESPORTS_ALLOWED_IPS', 'WALLET_ALLOWED_IPS_DB_ESPORTS'],
    ips: ['18.166.217.100', '18.167.182.10', '34.80.167.252', '34.81.70.114']
  },
  {
    id: 'db-slots',
    path: /^\/wallet-callback\/db-slots(\/|$)/i,
    env: ['DB_SLOTS_ALLOWED_IPS', 'WALLET_ALLOWED_IPS_DB_SLOTS'],
    ips: ['34.92.22.180', '18.167.201.126']
  }
];

// পুরনো export (Panda-র ডিফল্ট) — টেস্ট/ডক এখনো এই নাম ব্যবহার করে
const DEFAULT_ALLOWED_IPS = PROVIDERS[0].ips;
const PROTECTED_PATH_RE = PROVIDERS[0].path;

// env তালিকা (প্রথম যে নামে মান আছে ও অন্তত একটা বৈধ এন্ট্রি আছে) → rules।
// ভুল এন্ট্রি বাদ পড়ে ও warning লগ হয়। কোনো env থেকেই বৈধ rule না এলে ডিফল্ট IP (সীমাবদ্ধ,
// কখনো "সবাইকে অনুমতি" নয়)।
function resolveRulesWithSource(provider, env = process.env, warn = console.warn) {
  for (const k of provider.env) {
    const v = String(env[k] || '').trim();
    if (!v) continue;
    const { rules, invalid } = parseIpList(v);
    if (invalid.length && env.NODE_ENV !== 'test') {
      warn(JSON.stringify({ svc: 'wallet-ip-whitelist', warn: 'invalid_ip_entries', provider: provider.id, env: k, invalid }));
    }
    if (rules.length) return { rules, explicit: true };
    if (env.NODE_ENV !== 'test') {
      warn(JSON.stringify({ svc: 'wallet-ip-whitelist', warn: 'no_valid_ips_using_defaults', provider: provider.id, env: k }));
    }
  }
  return { rules: parseIpList(provider.ips.join(',')).rules, explicit: false };
}
function resolveRules(provider, env = process.env, warn = console.warn) {
  return resolveRulesWithSource(provider, env, warn).rules;
}

function resolveDenyStatus(env = process.env) {
  return String(env.WALLET_IP_DENY_STATUS || '').trim() === '404' ? 404 : 403;
}

function createWalletIpWhitelist(options = {}) {
  const env = options.env || process.env;
  const denyStatus = options.denyStatus || resolveDenyStatus(env);
  // options.allowedIps (টেস্ট): শুধু Panda-র তালিকা বদলায়
  const table = PROVIDERS.map((p, i) => {
    if (i === 0 && options.allowedIps !== undefined) {
      return { ...p, rules: parseIpList(options.allowedIps).rules, explicit: true };
    }
    const { rules, explicit } = resolveRulesWithSource(p, env);
    return { ...p, rules, explicit };
  });

  return function walletIpWhitelist(req, res, next) {
    const path = req.path || '';
    const hit = table.find((p) => p.path.test(path));
    // শুধু প্রোভাইডারের ওয়ালেট কলব্যাক পাথ; বাকি সাইটে কোনো প্রভাব নেই
    if (!hit) return next();

    // Panda-র ডিফল্ট IP টেস্ট পরিবেশের; production-এ env দিয়ে স্পষ্ট allowlist
    // না দিলে কোনো কলব্যাক গ্রহণ হয় না (fail-closed)।
    const pandaProdUnconfigured = hit.id === 'panda-sports' && isProductionEnv(env) && !hit.explicit;
    if (!pandaProdUnconfigured && hit.rules.length && isIpAllowed(req.ip, hit.rules)) return next();

    if (env.NODE_ENV !== 'test') {
      console.warn(JSON.stringify({
        svc: 'wallet-ip-whitelist', blocked: true, provider: hit.id, ip: req.ip,
        method: req.method, path, status: denyStatus
      }));
    }
    // প্রোভাইডারের কলব্যাক সবসময় POST। GET/HEAD আসে লিংক-প্রিভিউ বট (Telegram/Teams ইত্যাদি) বা ক্রলার থেকে —
    // আটকানো হয়, কিন্তু Telegram সতর্কবার্তা যায় না (ভুল "IP যোগ করুন" বার্তা এড়াতে)।
    if (req.method !== 'GET' && req.method !== 'HEAD') {
      require('../services/gameAlerts').alert('callback_ip_blocked', hit.id, { ip: req.ip, path });
    }
    // কারণ জানানো হয় না — কোন স্তরে আটকেছে সেটা আক্রমণকারীর জন্য তথ্য
    if (denyStatus === 404) return res.status(404).end();
    return res.status(403).json({ success: false, error: 'FORBIDDEN' });
  };
}

module.exports = {
  createWalletIpWhitelist,
  PROVIDERS,
  DEFAULT_ALLOWED_IPS,
  PROTECTED_PATH_RE,
  resolveRulesWithSource
};
