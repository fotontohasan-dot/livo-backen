// utils/providerProxy.js
// ---------------------------------------------------------------------------
// গেম প্রোভাইডারের কল নিজেদের স্থায়ী-IP প্রক্সি দিয়ে পাঠানো।
//
// কেন: Render-এর outbound IP শেয়ার করা /24 রেঞ্জ, আর প্রোভাইডার (DB) একবারে
// সর্বোচ্চ ৩টা IP whitelist করে। তাই প্রোভাইডারের API কল আমাদের নিজের VPN/VPS-এর
// একটা স্থায়ী IP দিয়ে বের হয় — whitelist-এ শুধু সেই IP থাকলেই চলে।
//
// env:
//   PROVIDER_PROXY_URL    http://user:pass@HOST:PORT  (HTTP/HTTPS প্রক্সি, CONNECT সমর্থিত)
//                         খালি = আগের মতো সরাসরি কল (কিছুই বদলায় না)
//   PROVIDER_PROXY_SCOPE  কোন integration প্রক্সি দিয়ে যাবে, কমা দিয়ে।
//                         ডিফল্ট: casino:,live-casino,wallet:live-casino
//                         ("casino:" = যেকোনো casino:<id>; বাকিগুলো হুবহু নাম)
//
// পেমেন্ট, Telegram, SMS ইত্যাদি কখনো প্রক্সিতে যায় না (scope-এর বাইরে)।
// প্রক্সির পাসওয়ার্ড লগে বা error-এ যায় না (masked())।
// ---------------------------------------------------------------------------

const DEFAULT_SCOPE = 'casino:,live-casino,wallet:live-casino';

let cached = { url: null, agent: null };

function scope(env = process.env) {
  return String(env.PROVIDER_PROXY_SCOPE || DEFAULT_SCOPE).split(',').map((s) => s.trim()).filter(Boolean);
}

/** এই integration-এর কল কি প্রক্সি দিয়ে যাবে? */
function inScope(name, env = process.env) {
  if (!env.PROVIDER_PROXY_URL) return false;
  const n = String(name || '');
  return scope(env).some((s) => (s.endsWith(':') ? n.startsWith(s) : n === s));
}

/** লগের জন্য — ইউজার/পাসওয়ার্ড লুকানো */
function masked(url = process.env.PROVIDER_PROXY_URL) {
  try {
    const u = new URL(url);
    if (u.username || u.password) { u.username = '***'; u.password = ''; }
    return u.toString().replace(/\/$/, '');
  } catch (_) { return '(invalid PROVIDER_PROXY_URL)'; }
}

function agent(env = process.env) {
  const url = env.PROVIDER_PROXY_URL;
  if (cached.url === url && cached.agent) return cached.agent;
  const u = new URL(url); // ভুল URL হলে এখানেই throw — কল ব্যর্থ, অ্যালার্ট যায়
  if (!/^https?:$/.test(u.protocol)) throw new Error(`PROVIDER_PROXY_URL must be http:// or https:// (got ${u.protocol})`);
  const { ProxyAgent } = require('undici');
  // proxyTunnel: true — সবসময় CONNECT টানেল (undici ৬-এর আচরণ)। undici ≥৭ এ http:// লক্ষ্যে ডিফল্ট
  // সাধারণ ফরোয়ার্ডিং, যা প্রক্সির স্থির-IP/অথ নিয়ম এড়িয়ে যেতে পারত। প্রোভাইডার https হলে কোনো পার্থক্য নেই।
  cached = { url, agent: new ProxyAgent({ uri: url, proxyTunnel: true }) };
  return cached.agent;
}

/**
 * integration name দেখে প্রক্সি অথবা সাধারণ fetch।
 * undici-র নিজের fetch + ProxyAgent একসাথে (Node-এর global fetch-এর undici ভার্সন আলাদা হতে পারে)।
 */
function fetchFor(name, env = process.env) {
  if (!inScope(name, env)) return fetch;
  const dispatcher = agent(env);
  const { fetch: undiciFetch } = require('undici');
  return (url, options = {}) => undiciFetch(url, { ...options, dispatcher });
}

/** প্রক্সি দিয়ে বাইরে কোন IP দেখা যায় — অ্যাডমিন যাচাইয়ের জন্য। */
async function egressIp({ viaProxy = true, url = 'https://api.ipify.org?format=json', timeoutMs = 10000, env = process.env } = {}) {
  const f = viaProxy && env.PROVIDER_PROXY_URL ? fetchFor('casino:egress-check', { ...env, PROVIDER_PROXY_SCOPE: 'casino:' }) : fetch;
  const res = await f(url, { signal: AbortSignal.timeout(timeoutMs) });
  const body = await res.json();
  return body.ip || null;
}

function _reset() { cached = { url: null, agent: null }; }

module.exports = { inScope, fetchFor, masked, egressIp, DEFAULT_SCOPE, _reset };
